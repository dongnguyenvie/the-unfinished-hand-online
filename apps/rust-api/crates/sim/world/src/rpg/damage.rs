// Ported from Brushwild (MIT) src/game/rules/damage.ts — see THIRD_PARTY_NOTICES.md
//! Hit resolution, armor/resistance mitigation, dodge/block/crit rolls, and status circumstances.

use rb_sim_content::ContentDb;
use rb_sim_content::common::{Element, SkillTag};
use rb_sim_content::ids::StatusId;
use rb_sim_rng::Pcg32;

use crate::rpg::rng_chance;
use crate::rpg::stats::{
    ElementResists, HitCircumstance, RESIST_CAP, Totals, damage_buckets, damage_stats,
};

/// Maximum physical damage reduction from armor (`80%`).
pub const ARMOR_CAP: f32 = 0.8;

/// Damage multiplier retained after blocking a hit (`60%` kept = `40%` blocked).
pub const BLOCK_KEEP: f32 = 0.6;

/// Maximum distance for `close` damage bonuses (`<= 3.5`).
pub const CLOSE: f32 = 3.5;

/// Minimum distance for `distant` damage bonuses (`>= 6.0`).
pub const DISTANT: f32 = 6.0;

/// Extra multiplicative damage taken while `vulnerable` (`+20%`).
pub const VULNERABLE_MORE: f32 = 0.2;

/// Fallback `marked` bonus when potency is absent (`+30%`).
pub const DEFAULT_MARK_POTENCY: f32 = 0.3;

/// Active status instance on an actor (`mmo.md` §8.1: up to 8 per actor in `ZoneWorld`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct StatusInstance {
    pub id: StatusId,
    pub left: f32,
    pub dur: f32,
    pub potency: f32,
    pub stacks: u8,
    pub tick: f32,
    pub src: Option<u16>,
}

impl StatusInstance {
    #[inline]
    pub const fn new(id: StatusId, dur: f32, potency: f32, stacks: u8) -> Self {
        Self {
            id,
            left: dur,
            dur,
            potency,
            stacks,
            tick: 0.0,
            src: None,
        }
    }
}

/// Read-only attacker snapshot for [`resolve_hit`].
#[derive(Clone, Copy, Debug)]
pub struct AttackerView<'a> {
    pub level: u8,
    pub totals: Option<&'a Totals>,
    pub main_mult: f32,
    pub crit_chance: f32,
    pub crit_mult: f32,
    pub hp_frac: f32,
    /// A player's hit, or a hit of a player's minion (`zone::systems::minions`): Marked applies.
    pub is_player: bool,
}

/// Read-only defender snapshot for [`resolve_hit`].
#[derive(Clone, Copy, Debug)]
pub struct DefenderView<'a> {
    pub level: u8,
    pub armor: f32,
    pub resist: ElementResists,
    pub taken: f32,
    pub dodge: f32,
    pub block: f32,
    pub statuses: &'a [StatusInstance],
    pub hp_frac: f32,
    pub elite: bool,
    pub is_player: bool,
    pub distance: f32,
}

/// Parameters of a single hit or DoT tick.
#[derive(Clone, Copy, Debug)]
pub struct HitSpec<'a> {
    pub base: f32,
    pub element: Element,
    pub tags: &'a [SkillTag],
    pub can_crit: bool,
    pub crit_bonus: f32,
    pub more: f32,
    pub dot: bool,
}

impl<'a> HitSpec<'a> {
    #[inline]
    pub const fn new(base: f32, element: Element, tags: &'a [SkillTag], can_crit: bool) -> Self {
        Self {
            base,
            element,
            tags,
            can_crit,
            crit_bonus: 0.0,
            more: 0.0,
            dot: false,
        }
    }
}

/// Outcome of [`resolve_hit`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HitResult {
    pub amount: u32,
    pub crit: bool,
    pub dodged: bool,
    pub blocked: bool,
    pub element: Element,
}

#[inline]
fn find_status<'a>(
    db: &ContentDb,
    statuses: &'a [StatusInstance],
    key: &str,
) -> Option<&'a StatusInstance> {
    statuses
        .iter()
        .find(|s| db.statuses.get(s.id.index()).is_some_and(|d| d.key == key))
}

#[inline]
fn has_status(db: &ContentDb, statuses: &[StatusInstance], key: &str) -> bool {
    find_status(db, statuses, key).is_some()
}

/// Builds the [`HitCircumstance`] flags for `att` striking `def`.
pub fn circumstance(
    db: &ContentDb,
    att: &AttackerView<'_>,
    def: &DefenderView<'_>,
    dot: bool,
) -> HitCircumstance {
    let s = def.statuses;
    let frozen = has_status(db, s, "freeze");
    HitCircumstance {
        vs_elite: def.elite,
        vulnerable: has_status(db, s, "vulnerable"),
        cc: has_status(db, s, "stun") || frozen,
        burning: has_status(db, s, "burn"),
        chilled: has_status(db, s, "chill") || frozen,
        frozen,
        poisoned: has_status(db, s, "poison"),
        bleeding: has_status(db, s, "bleed"),
        marked: has_status(db, s, "marked"),
        close: def.distance <= CLOSE,
        distant: def.distance >= DISTANT,
        injured: def.hp_frac < 0.35,
        healthy: att.hp_frac > 0.8,
        dot,
    }
}

/// Physical damage mitigation from `armor` against an attacker of `attacker_level`.
#[inline]
pub fn armor_mitigation(armor: f32, attacker_level: u8) -> f32 {
    if armor <= 0.0 {
        return 0.0;
    }
    (armor / (armor + 40.0 + 9.0 * f32::from(attacker_level))).clamp(0.0, ARMOR_CAP)
}

/// Resolves a hit or DoT tick (`damage.ts` `resolveHit`).
pub fn resolve_hit(
    db: &ContentDb,
    att: &AttackerView<'_>,
    def: &DefenderView<'_>,
    spec: &HitSpec<'_>,
    rng: &mut Pcg32,
) -> HitResult {
    let element = spec.element;
    let c = circumstance(db, att, def, spec.dot);
    if def.is_player && !spec.dot && def.dodge > 0.0 && rng_chance(rng, def.dodge) {
        return HitResult {
            amount: 0,
            crit: false,
            dodged: true,
            blocked: false,
            element,
        };
    }

    let mut dmg = spec.base * att.main_mult * (1.0 + spec.more);
    if let Some(totals) = att.totals {
        let stats = damage_stats(element, spec.tags, &c);
        let buckets = damage_buckets(totals, &stats);
        dmg *= (1.0 + buckets.inc) * buckets.more;
    }
    if c.vulnerable {
        dmg *= 1.0 + VULNERABLE_MORE;
    }
    if att.is_player && c.marked {
        let potency = find_status(db, def.statuses, "marked")
            .map_or(DEFAULT_MARK_POTENCY, |mark| mark.potency);
        dmg *= 1.0 + potency;
    }

    let crit = !spec.dot && spec.can_crit && rng_chance(rng, att.crit_chance + spec.crit_bonus);
    if crit {
        dmg *= att.crit_mult;
    }

    let mit = if element == Element::Physical {
        armor_mitigation(def.armor, att.level)
    } else {
        def.resist.get(element).min(RESIST_CAP)
    };
    dmg *= (1.0 - mit) * def.taken;

    let blocked = !spec.dot && def.block > 0.0 && rng_chance(rng, def.block);
    if blocked {
        dmg *= BLOCK_KEEP;
    }

    let rounded = dmg.round();
    let amount = if rounded >= 1.0 { rounded as u32 } else { 1 };
    HitResult {
        amount,
        crit,
        dodged: false,
        blocked,
        element,
    }
}
