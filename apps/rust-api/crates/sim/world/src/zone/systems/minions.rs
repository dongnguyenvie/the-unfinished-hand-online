//! Minions: what an avatar's creatures hit with (#202). The Tamer's companions, the sketch
//! soldiers (#189) and every later minion go through the same two calls, so a minion's
//! hit carries its owner's build the way the owner's own hits do:
//!
//! - the base is the minion's own damage plus [`WEAPON_SHARE`] of a roll of the owner's weapon,
//!   both times the owner's primary attribute ([`base`]);
//! - the attacker is the owner ([`attacker`]): its totals (damage %, element, vs-elite and the
//!   other circumstance buckets, general aspects), its crit chance and crit damage, and Marked
//!   applies as for the owner's own hits; `petCrit` (Tamer items, #203) adds to the crit chance.
//!
//! The base already carries the owner's primary attribute (`main_mult`; `pets::numbers` puts it
//! in the minion's own number), so the attacker here keeps `main_mult` at 1. On-hit rules and triggers
//! stay the owner's own hits' (a minion's hit fires none). Nothing here allocates.

use rb_sim_content::common::{Element, SkillTag};

use crate::rpg::damage::{AttackerView, DefenderView, HitResult, HitSpec, resolve_hit};
use crate::rpg::stats::StatId;
use crate::zone::state::Avatars;
use crate::zone::systems::combat;
use crate::zone::world::ZoneWorld;

/// The share of a roll of the owner's weapon each minion hit adds to its own damage (tuned
/// against the Warden at levels 30, 60 and 99, `docs/content/variety.md`).
pub const WEAPON_SHARE: f32 = 2.5;

/// The most crit chance a minion hit has, `petCrit` included (the owner's own cap, #203).
pub const CRIT_CAP: f32 = 0.75;

/// The tags of every minion hit (`minion` opens no damage bucket of its own; the owner's
/// `petDamage` is in the minion's own number).
pub const TAGS: [SkillTag; 1] = [SkillTag::Minion];

/// The base of one hit of a minion of avatar `a` whose own damage is `own`: `own` plus
/// `share` (a kind's `weapon_share`) of [`WEAPON_SHARE`] of a roll of the owner's weapon,
/// times the owner's primary attribute
/// (`main_mult`, which `own` already carries). Draws one number from the combat stream.
#[inline]
pub(crate) fn base(w: &mut ZoneWorld, a: usize, own: f32, share: f32) -> f32 {
    let weapon = combat::weapon_roll(w, a) * w.avatars.build[a].derived.main_mult;
    own + WEAPON_SHARE * share * weapon
}

/// The attacker of a hit by a minion of avatar `a` at `hp_frac` of its own life: the owner's
/// totals, crit (plus `petCrit`, the Tamer items' minion crit, #203) and level; Marked applies
/// (`is_player`).
#[inline]
pub(crate) fn attacker(av: &Avatars, a: usize, hp_frac: f32) -> AttackerView<'_> {
    let b = &av.build[a];
    AttackerView {
        level: av.sheet[a].level,
        totals: Some(&b.totals),
        main_mult: 1.0,
        crit_chance: (b.derived.crit_chance + b.totals.add_of(StatId::PetCrit)).min(CRIT_CAP),
        crit_mult: b.derived.crit_mult,
        hp_frac,
        is_player: true,
    }
}

/// Resolves one minion hit of avatar `a` (base from [`base`]) on monster `m` standing `distance`
/// from the minion. The caller applies the damage and its own threat.
pub(crate) fn hit_monster(
    w: &mut ZoneWorld,
    a: usize,
    m: usize,
    base: f32,
    el: Element,
    hp_frac: f32,
    distance: f32,
) -> HitResult {
    let resist = combat::monster_resists(w, m);
    let info = &w.monsters.info[m];
    let ml = &w.monsters.life[m];
    let att = attacker(&w.avatars, a, hp_frac);
    let dv = DefenderView {
        level: info.level,
        armor: info.armor,
        resist,
        taken: 1.0 - info.dr,
        dodge: 0.0,
        block: 0.0,
        statuses: w.monsters.statuses[m].as_slice(),
        hp_frac: if ml.max_hp > 0.0 {
            ml.hp / ml.max_hp
        } else {
            0.0
        },
        elite: info.elite(),
        is_player: true,
        distance,
    };
    let spec = HitSpec::new(base, el, &TAGS, true);
    resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
}
