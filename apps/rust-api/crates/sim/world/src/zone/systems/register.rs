//! The Register: daily attendance rewards (`content/register.json`, `docs/story/quests/grind.md`).
//!
//! An avatar is marked "present" once per UTC day after `active_seconds` (10 min) of active play.
//! Active play means movement or a player command within `grace_seconds`; standing still and idle
//! (or meditating) does not count. State is stored in the character's existing quest counters
//! (`present_counter`, `box_counter`, `active_counter`), which save atomically with the reward.
//! Heap-free after [`RegisterState::new`].

use rb_sim_content::ContentDb;
use rb_sim_content::common::{BaseSlot, ItemKind, SlotGroup};
use rb_sim_content::events::{REGISTER_BOXES, RegisterReward};
use rb_sim_content::ids::{GemId, ItemBaseId};
use rb_sim_content::world::CounterReset;

use crate::StateHasher;
use crate::rpg::inventory::{add_gem, add_material, add_to_bag};
use crate::rpg::items::{
    DropSource, ItemOrigin, RollOptions, base_drops, generate_item, usable_by,
};
use crate::zone::state::NONE;
use crate::zone::systems::discover;
use crate::zone::systems::economy::{self, GoldReason};
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::progression::ProgressOp;
use crate::zone::systems::quests::{self, quest_code};
use crate::zone::world::{ZoneCommandKind, ZoneEvent, ZoneEventKind, ZoneWorld};

/// Wire-ready snapshot of an avatar's Register state (`Journal`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RegisterView {
    /// Total boxes ticked across all sheets (0..).
    pub box_count: u16,
    /// True once today's box has been ticked.
    pub present_today: bool,
    /// Whole minutes left until today's box ticks (0 when present today, 1..=N while pending).
    pub mins_left: u8,
}

/// Per-avatar active-play tracking for The Register. Allocated once in [`ZoneWorld::new`].
#[derive(Clone, Debug)]
pub struct RegisterState {
    /// Tick of the avatar's last active input or command (`u64::MAX` = none yet).
    last_active_tick: Vec<u64>,
    /// Sub-second active tick accumulator (`0..tick_hz`).
    sub_ticks: Vec<u16>,
    present_c: Option<u16>,
    box_c: Option<u16>,
    active_c: Option<u16>,
}

impl RegisterState {
    pub fn new(db: &ContentDb, na: usize) -> Self {
        let r = &db.register;
        Self {
            last_active_tick: vec![u64::MAX; na],
            sub_ticks: vec![0; na],
            present_c: r.present_counter.map(|id| id.0),
            box_c: r.box_counter.map(|id| id.0),
            active_c: r.active_counter.map(|id| id.0),
        }
    }
}

/// Clears transient active-play timers when an avatar joins or leaves a slot.
pub(crate) fn reset(w: &mut ZoneWorld, slot: usize) {
    if let Some(t) = w.register.last_active_tick.get_mut(slot) {
        *t = u64::MAX;
    }
    if let Some(s) = w.register.sub_ticks.get_mut(slot) {
        *s = 0;
    }
}

/// Whether `cmd` counts as active play (standing still, stopping, or meditating does not).
#[inline]
pub(crate) fn is_active_command(cmd: &ZoneCommandKind) -> bool {
    match cmd {
        ZoneCommandKind::Input(f) => f.moving(),
        ZoneCommandKind::Stop => false,
        ZoneCommandKind::Target { target, .. } => target.is_some(),
        ZoneCommandKind::Progress(ProgressOp::Meditate { on: true }) => false,
        ZoneCommandKind::Typing { on } => *on,
        ZoneCommandKind::PickUp { .. }
        | ZoneCommandKind::Inventory(_)
        | ZoneCommandKind::Progress(_)
        | ZoneCommandKind::Vendor { .. }
        | ZoneCommandKind::Cast(_)
        | ZoneCommandKind::Evade { .. }
        | ZoneCommandKind::Tonic(_)
        | ZoneCommandKind::Trade(_)
        | ZoneCommandKind::Craft(_)
        | ZoneCommandKind::Market(_)
        | ZoneCommandKind::Mail(_)
        | ZoneCommandKind::Quest(_)
        | ZoneCommandKind::Travel { .. }
        | ZoneCommandKind::Pvp(_)
        | ZoneCommandKind::Endgame(_)
        | ZoneCommandKind::Pet(_)
        | ZoneCommandKind::Hunt { .. } => true,
    }
}

/// Records active play for avatar `slot` on the current tick.
#[inline]
pub(crate) fn mark_active(w: &mut ZoneWorld, slot: usize) {
    if let Some(t) = w.register.last_active_tick.get_mut(slot) {
        *t = w.tick;
    }
}

/// Advances active-play timers and ticks today's Register box when ready.
pub(crate) fn run(w: &mut ZoneWorld) {
    if w.cfg.arena {
        return;
    }
    let rules = &w.db.register;
    if rules.active_seconds == 0
        || rules.first_sheet.len() != REGISTER_BOXES
        || rules.repeat_sheet.len() != REGISTER_BOXES
    {
        return;
    }
    let (Some(present_c), Some(box_c), Some(active_c)) =
        (w.register.present_c, w.register.box_c, w.register.active_c)
    else {
        return;
    };
    let (present_c, box_c, active_c) = (
        usize::from(present_c),
        usize::from(box_c),
        usize::from(active_c),
    );
    let hz = w.cfg.tick_hz.max(1);
    let grace_ticks = u64::from(rules.grace_seconds) * u64::from(hz);
    let active_need = rules.active_seconds;
    let now = quests::now_ms(w);
    let tick = w.tick;
    let na = w.avatars.used.len();

    for a in 0..na {
        if !w.avatars.used[a] || w.avatars.life[a].dead {
            continue;
        }
        if w.avatars.act[a].input.moving() {
            w.register.last_active_tick[a] = tick;
        }
        if w.quests.logs[a].counter(present_c, CounterReset::Daily, now) >= 1 {
            w.register.sub_ticks[a] = 0;
            continue;
        }
        let last = w.register.last_active_tick[a];
        if last == u64::MAX || tick.saturating_sub(last) > grace_ticks {
            continue;
        }
        let sub = w.register.sub_ticks[a] + 1;
        if sub < hz {
            w.register.sub_ticks[a] = sub;
            continue;
        }
        w.register.sub_ticks[a] = 0;
        w.quests.logs[a].counter_add(active_c, 1, CounterReset::Daily, active_need, now);
        let active_s = w.quests.logs[a].counter(active_c, CounterReset::Daily, now);
        if active_s >= active_need {
            tick_box(w, a, present_c, box_c, now);
        }
    }
}

/// Marks avatar `a` present today, advances its box counter, pays the box's rewards, and emits
/// `quest_code::REGISTER`.
fn tick_box(w: &mut ZoneWorld, a: usize, present_c: usize, box_c: usize, now: u64) {
    let total = w.quests.logs[a].counter(box_c, CounterReset::Never, now);
    let is_first = usize::from(total) < REGISTER_BOXES;
    let box_idx = usize::from(total) % REGISTER_BOXES;

    // Update counters before granting rewards so state is consistent even if a hook inspects it.
    let box_max = w.db.counters.get(box_c).map_or(u16::MAX, |c| c.max);
    let next_total = if usize::from(total) >= REGISTER_BOXES * 1001 {
        total - (REGISTER_BOXES as u16) * 1000 + 1
    } else {
        total.saturating_add(1).min(box_max)
    };
    {
        let log = &mut w.quests.logs[a];
        log.counter_add(present_c, 1, CounterReset::Daily, 1, now);
        if box_c < log.counters.len() {
            log.counters[box_c] = next_total;
            log.counter_period[box_c] = 0;
        }
        log.version = log.version.wrapping_add(1);
    }

    let sheet = if is_first {
        &w.db.register.first_sheet
    } else {
        &w.db.register.repeat_sheet
    };
    let Some(box_def) = sheet.get(box_idx) else {
        return;
    };
    for rw in &box_def.rewards {
        pay_reward(w, a, rw);
    }
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Quest, a as u16, box_idx as u16)
            .at(x, z)
            .value(quest_code::REGISTER)
            .ab(if is_first { 0.0 } else { 1.0 }, 0.0),
    );
}

/// Level band (1..=5) matching `progression.json` `repeat_xp.bands`.
#[inline]
pub(crate) fn level_band(level: u8) -> u32 {
    match level {
        0..=20 => 1,
        21..=44 => 2,
        45..=69 => 3,
        70..=84 => 4,
        _ => 5,
    }
}

fn pay_reward(w: &mut ZoneWorld, a: usize, rw: &RegisterReward) {
    let level = w.avatars.sheet[a].level.max(1);
    match rw {
        RegisterReward::Gold { amount, scale_band } => {
            let mul = if *scale_band { level_band(level) } else { 1 };
            let add = amount.saturating_mul(mul);
            if let Some(g) = w.goods.get_mut(a) {
                let before = g.gold;
                g.gold = g.gold.saturating_add(add);
                let got = i64::from(g.gold - before);
                economy::note(w, a, GoldReason::Quest, got);
            }
        }
        RegisterReward::Material {
            material,
            count,
            at_level,
            high_material,
            high_count,
        } => {
            let (mat, cnt) = if let (Some(lv), Some(hm), Some(hc)) =
                (at_level, high_material, high_count)
                && level >= *lv
            {
                (*hm, *hc)
            } else {
                (*material, *count)
            };
            add_material(
                &mut w.avatars.sheet[a].inventory.materials,
                mat,
                u32::from(cnt),
            );
            w.avatars.dirty[a] = true;
        }
        RegisterReward::Gem { grade, count } => {
            let mut matches = 0u32;
            for g in w.db.gems.rows() {
                if g.grade == *grade {
                    matches += 1;
                }
            }
            if matches > 0 {
                let pick = w.quests.rng.below(matches);
                let mut seen = 0u32;
                let mut chosen = None;
                for (i, g) in w.db.gems.rows().iter().enumerate() {
                    if g.grade == *grade {
                        if seen == pick {
                            chosen = Some(GemId(i as u16));
                            break;
                        }
                        seen += 1;
                    }
                }
                if let Some(gem) = chosen {
                    add_gem(
                        &mut w.avatars.sheet[a].inventory.gems,
                        gem,
                        u32::from(*count),
                    );
                    w.avatars.dirty[a] = true;
                }
            }
        }
        RegisterReward::Roll { rarity, slot } => {
            let ilvl = u16::from(level);
            let class_id = w.avatars.sheet[a].class_id;
            let base = pick_class_base(w, class_id, *slot, ilvl);
            let opts = RollOptions {
                ilvl,
                source: DropSource {
                    zone: w.quests.zone,
                    monster: None,
                },
                rarity: Some(*rarity),
                base,
                class_id: Some(class_id),
                ..RollOptions::default()
            };
            let uid = loot::take_uid(w);
            let mut it = generate_item(w.db, &mut w.quests.rng, uid, &opts);
            it.origin = ItemOrigin::Quest;
            it.bound = true;
            if add_to_bag(&mut w.avatars.sheet[a].inventory.bag, it).is_none() {
                let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
                loot::scatter_one(w, DropPayload::Item(it), a as u16, x, z);
            }
            w.avatars.dirty[a] = true;
        }
        RegisterReward::Boon(b) => {
            discover::grant_boon(w, a, *b);
        }
        RegisterReward::Title(t) => {
            let l = &mut w.quests.logs[a];
            l.titles.set(t.index());
            l.version = l.version.wrapping_add(1);
            let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
            w.events.push(
                ZoneEvent::new(ZoneEventKind::Quest, a as u16, NONE)
                    .at(x, z)
                    .value(quest_code::TITLE)
                    .ab(0.0, f32::from(t.0)),
            );
        }
    }
}

/// Picks a non-special item base usable by `class_id` matching `slot` at `ilvl`, falling back to
/// any usable base of that slot if none matches the level band.
fn pick_class_base(
    w: &mut ZoneWorld,
    class_id: rb_sim_content::ids::ClassId,
    slot: Option<SlotGroup>,
    ilvl: u16,
) -> Option<ItemBaseId> {
    let want = match slot? {
        SlotGroup::Helm => BaseSlot::Helm,
        SlotGroup::Chest => BaseSlot::Chest,
        SlotGroup::Gloves => BaseSlot::Gloves,
        SlotGroup::Legs => BaseSlot::Legs,
        SlotGroup::Boots => BaseSlot::Boots,
        SlotGroup::Amulet => BaseSlot::Amulet,
        SlotGroup::Ring => BaseSlot::Ring,
        SlotGroup::Weapon => BaseSlot::Weapon,
        SlotGroup::Offhand => BaseSlot::Offhand,
        SlotGroup::Armor | SlotGroup::Jewelry | SlotGroup::Any => return None,
    };
    let cls = w.db.classes.get(class_id.index())?;
    let source = DropSource {
        zone: w.quests.zone,
        monster: None,
    };
    let rows = w.db.item_bases.rows();
    for strict in [true, false] {
        let mut count = 0u32;
        for (i, def) in rows.iter().enumerate() {
            if !def.special
                && def.kind != ItemKind::Mount
                && def.slot == want
                && usable_by(cls, ItemBaseId(i as u16), def)
                && (!strict || base_drops(def, ilvl, source))
            {
                count += 1;
            }
        }
        if count == 0 {
            continue;
        }
        let pick = w.quests.rng.below(count);
        let mut seen = 0u32;
        for (i, def) in rows.iter().enumerate() {
            if !def.special
                && def.kind != ItemKind::Mount
                && def.slot == want
                && usable_by(cls, ItemBaseId(i as u16), def)
                && (!strict || base_drops(def, ilvl, source))
            {
                if seen == pick {
                    return Some(ItemBaseId(i as u16));
                }
                seen += 1;
            }
        }
    }
    None
}

/// Read-only view of avatar `slot`'s Register progress for `Journal`.
pub fn view(w: &ZoneWorld, slot: u16) -> RegisterView {
    let a = usize::from(slot);
    if !w.avatars.used.get(a).copied().unwrap_or(false) {
        return RegisterView::default();
    }
    let (Some(present_c), Some(box_c), Some(active_c)) =
        (w.register.present_c, w.register.box_c, w.register.active_c)
    else {
        return RegisterView::default();
    };
    let (present_c, box_c, active_c) = (
        usize::from(present_c),
        usize::from(box_c),
        usize::from(active_c),
    );
    let now = quests::now_ms(w);
    let log = &w.quests.logs[a];
    let present_today = log.counter(present_c, CounterReset::Daily, now) >= 1;
    let box_count = log.counter(box_c, CounterReset::Never, now);
    let mins_left = if present_today {
        0
    } else {
        let active_s = log.counter(active_c, CounterReset::Daily, now);
        let rem_s = w.db.register.active_seconds.saturating_sub(active_s);
        rem_s.div_ceil(60).clamp(1, u16::from(u8::MAX)) as u8
    };
    RegisterView {
        box_count,
        present_today,
        mins_left,
    }
}

/// Deterministic state hash contribution.
pub(crate) fn hash_state(h: &mut StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if w.avatars.used[a] {
            h.u64(w.register.last_active_tick[a]);
            h.u32(u32::from(w.register.sub_ticks[a]));
        }
    }
}
