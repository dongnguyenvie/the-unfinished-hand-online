//! Actions and rewards (`docs/specs/mmo.md` §12.1): the closed set a stage, a dialogue node or
//! choice runs, and what a turn-in pays. `a` is the avatar the action runs for, or [`NONE`] for
//! a zone event's own actions (only zone-wide ones apply then).

use crate::zone::systems::economy::{self, GoldReason};
use rb_sim_content::common::{BaseSlot, Rarity, SlotGroup};
use rb_sim_content::ids::{ItemBaseId, ZoneId};
use rb_sim_content::quests::{Action, ItemRef, Reward, SpawnAt, TeleportTo};
use rb_sim_content::world::{FlagScope, SpawnWho, Visibility};

use crate::rpg::inventory::{add_material, add_to_bag, material_count, spend_material};
use crate::rpg::items::{DropSource, ItemOrigin, RollOptions, base_drops, generate_item, is_mount};
use crate::zone::state::{NONE, NpcSlot};
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::{discover, progression, spawner};
use crate::zone::world::ZoneWorld;

use super::log::period_of;
use super::{
    Ev, MAX_REQUESTS, QuestEvent, QuestRequest, areas, dialogue, engine, events, note, now_ms,
    push, quest_code,
};

#[inline]
fn avatar(w: &ZoneWorld, a: u16) -> Option<usize> {
    let i = usize::from(a);
    (i < w.avatars.used.len() && w.avatars.used[i]).then_some(i)
}

/// Runs `actions` for avatar `a` (or the zone) on behalf of `quest` (slot `slot` of `a`).
pub(crate) fn run(
    w: &mut ZoneWorld,
    a: u16,
    quest: u16,
    slot: Option<usize>,
    actions: &'static [Action],
) {
    for act in actions {
        one(w, a, quest, slot, act);
    }
}

/// Only the `spawn` actions of `actions` (a loaded stage: no item or gold is given twice).
pub(crate) fn respawn(w: &mut ZoneWorld, a: u16, quest: u16, actions: &'static [Action]) {
    for act in actions {
        if matches!(act, Action::Spawn { .. }) {
            one(w, a, quest, None, act);
        }
    }
}

fn one(w: &mut ZoneWorld, a: u16, quest: u16, slot: Option<usize>, act: &'static Action) {
    let me = avatar(w, a);
    match act {
        Action::Spawn {
            group,
            at,
            visibility,
        } => spawn(w, a, *group, *at, *visibility),
        Action::Despawn(g) => {
            let owner = if me.is_some() { a } else { NONE };
            despawn_owned(w, owner, g.0);
        }
        Action::GiveItem { item, count } => {
            if let Some(i) = me {
                give(w, i, *item, u32::from(*count));
            }
        }
        Action::TakeItem { item, count } => {
            if let Some(i) = me {
                take(w, i, *item, u32::from(*count));
            }
        }
        Action::GiveGold(n) => {
            if let Some(i) = me {
                gold(w, i, *n);
            }
        }
        Action::Xp(n) => {
            if let Some(i) = me {
                progression::grant_xp(w, i, u64::from(*n), 0);
            }
        }
        Action::SetFlag(f) => set_flag(w, a, f.0, true),
        Action::ClearFlag(f) => set_flag(w, a, f.0, false),
        Action::StartDialogue(d) => {
            if let Some(i) = me {
                dialogue::open(w, i, d.0, NONE);
            }
        }
        Action::StartEvent(e) => {
            events::start(w, *e);
        }
        Action::Teleport(to) => {
            if let Some(i) = me {
                teleport(w, i, *to);
            }
        }
        Action::OpenDoor(ar) => note(w, a, quest_code::OPEN_DOOR, quest, 0, u32::from(ar.0)),
        Action::MarkMap(ar) => note(w, a, quest_code::MARK_MAP, quest, 0, u32::from(ar.0)),
        Action::UnlockWaystone(ar) => {
            note(w, a, quest_code::WAYSTONE, quest, 0, u32::from(ar.0));
        }
        Action::GrantBoon(b) => {
            if let Some(i) = me {
                discover::grant_boon(w, i, *b);
            }
        }
        Action::PlayCue(c) => note(w, a, quest_code::CUE, quest, 0, u32::from(c.0)),
        Action::PkPoints(d) => {
            if let Some(i) = me {
                pk_points(w, i, *d);
            }
        }
        Action::FactionRep(d) => {
            if let Some(i) = me {
                rep(w, i, *d);
            }
        }
        Action::OfferQuest(q) => {
            if let Some(i) = me {
                let list = &mut w.quests.offered[i];
                if !list.contains(&q.0) {
                    let at = list.iter().position(|x| *x == NONE).unwrap_or(0);
                    list[at] = q.0;
                }
                note(w, a, quest_code::OFFER, q.0, 0, 0);
            }
        }
        Action::Signal(q) => {
            if me.is_some() {
                push(w, QuestEvent::new(Ev::Signaled, a, q.0));
            }
        }
        Action::Choose { quest: q, choice } => {
            if let Some(i) = me
                && let Some(s) = w.quests.logs[i].slot_of(q.0)
            {
                w.quests.logs[i].slots[s].branch = *choice;
                w.quests.touched[i] |= 1 << s;
            }
        }
        Action::CounterAdd { counter, n } => counter_add(w, a, counter.index(), *n),
        Action::FailQuest(q) => {
            if let Some(i) = me
                && let Some(s) = w.quests.logs[i].slot_of(q.0)
            {
                engine::fail(w, i, s);
            }
        }
    }
    let _ = slot;
}

fn set_flag(w: &mut ZoneWorld, a: u16, f: u16, on: bool) {
    let world =
        w.db.flags
            .get(usize::from(f))
            .is_some_and(|d| d.scope == FlagScope::World);
    if world {
        w.quests.world_flags.put(usize::from(f), on);
        w.quests.world_version = w.quests.world_version.wrapping_add(1);
        for b in 0..w.avatars.used.len() {
            if w.avatars.used[b] {
                engine::touch_all(w, b);
            }
        }
    } else if let Some(i) = avatar(w, a) {
        let l = &mut w.quests.logs[i];
        l.flags.put(usize::from(f), on);
        l.version = l.version.wrapping_add(1);
        engine::touch_all(w, i);
    } else {
        return;
    }
    note(w, a, quest_code::FLAG, NONE, u16::from(!on), u32::from(f));
}

pub(crate) fn counter_add(w: &mut ZoneWorld, a: u16, c: usize, n: i16) {
    let Some(d) = w.db.counters.get(c) else {
        return;
    };
    let now = now_ms(w);
    if d.scope == FlagScope::World {
        if c >= w.quests.world_counters.len() {
            return;
        }
        let p = period_of(d.reset, now);
        let cur = if w.quests.world_counter_period[c] == p {
            w.quests.world_counters[c]
        } else {
            0
        };
        w.quests.world_counters[c] =
            (i32::from(cur) + i32::from(n)).clamp(0, i32::from(d.max)) as u16;
        w.quests.world_counter_period[c] = p;
        w.quests.world_version = w.quests.world_version.wrapping_add(1);
    } else if let Some(i) = avatar(w, a) {
        let l = &mut w.quests.logs[i];
        l.counter_add(c, n, d.reset, d.max, now);
        l.version = l.version.wrapping_add(1);
        engine::touch_all(w, i);
    }
}

pub(super) fn add_pk_points(w: &mut ZoneWorld, a: usize, d: i16) {
    pk_points(w, a, d);
}

fn pk_points(w: &mut ZoneWorld, a: usize, d: i16) {
    let l = &mut w.quests.logs[a];
    l.pk_points = l.pk_points.saturating_add(d).max(0);
    l.version = l.version.wrapping_add(1);
    note(w, a as u16, quest_code::PK, NONE, 0, d as u16 as u32);
}

fn rep(w: &mut ZoneWorld, a: usize, d: i16) {
    let l = &mut w.quests.logs[a];
    l.rep = l.rep.saturating_add(i32::from(d));
    l.version = l.version.wrapping_add(1);
    let level = l.rep_level();
    let now_rep = l.rep;
    w.crafting.set_house_rep(a, now_rep);
    note(w, a as u16, quest_code::REP, NONE, 0, d as u16 as u32);
    push(
        w,
        QuestEvent::new(Ev::RepChanged, a as u16, u16::from(level)),
    );
}

pub(crate) fn gold(w: &mut ZoneWorld, a: usize, n: u32) {
    if let Some(g) = w.goods.get_mut(a) {
        let before = g.gold;
        g.gold = g.gold.saturating_add(n);
        let got = i64::from(g.gold - before);
        economy::note(w, a, GoldReason::Quest, got);
    }
}

fn teleport(w: &mut ZoneWorld, a: usize, to: TeleportTo) {
    let (zone, area) = match to {
        TeleportTo::Area(ar) => {
            if let Some(z) = areas::get(w, ar.0) {
                let (x, z) = (z.x, z.z);
                let mv = &mut w.avatars.mv[a];
                mv.x = x;
                mv.z = z;
                return;
            }
            match w.db.areas.get(ar.index()) {
                Some(d) => (d.zone, ar.0),
                None => return,
            }
        }
        TeleportTo::Zone(z) => (z, NONE),
    };
    if w.quests.requests.len() < MAX_REQUESTS {
        w.quests.requests.push(QuestRequest {
            avatar: a as u16,
            zone,
            area,
        });
    }
}

// ---------------------------------------------------------------------------------------------
// Items

/// Gives `n` of `item` (bound quest items, §13.3); what the bag cannot hold lands at the
/// avatar's feet, for it alone.
pub(crate) fn give(w: &mut ZoneWorld, a: usize, item: ItemRef, n: u32) {
    match item {
        ItemRef::Material(m) => add_material(&mut w.avatars.sheet[a].inventory.materials, m, n),
        ItemRef::Base(b) => {
            for _ in 0..n.min(64) {
                let opts = RollOptions {
                    ilvl: u16::from(w.avatars.sheet[a].level),
                    rarity: Some(Rarity::Common),
                    base: Some(b),
                    ..RollOptions::default()
                };
                put_item(w, a, &opts);
            }
        }
        ItemRef::Unique(u) => {
            for _ in 0..n.min(64) {
                let opts = RollOptions {
                    ilvl: u16::from(w.avatars.sheet[a].level),
                    rarity: Some(Rarity::Unique),
                    unique: Some(u),
                    class_id: Some(w.avatars.sheet[a].class_id),
                    ..RollOptions::default()
                };
                put_item(w, a, &opts);
            }
        }
    }
    w.avatars.dirty[a] = true;
    push(w, QuestEvent::new(Ev::Inventory, a as u16, 0));
}

fn put_item(w: &mut ZoneWorld, a: usize, opts: &RollOptions) {
    let uid = loot::take_uid(w);
    let mut it = generate_item(w.db, &mut w.quests.rng, uid, opts);
    it.origin = ItemOrigin::Quest;
    // A mount a quest gives is bound, like the smith's (§13.3): it is not a trade good.
    it.bound |= is_mount(w.db, it.base);
    if add_to_bag(&mut w.avatars.sheet[a].inventory.bag, it).is_none() {
        let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
        loot::scatter_one(w, DropPayload::Item(it), a as u16, x, z);
    }
}

/// Takes up to `n` of `item`.
pub(crate) fn take(w: &mut ZoneWorld, a: usize, item: ItemRef, n: u32) {
    let inv = &mut w.avatars.sheet[a].inventory;
    match item {
        ItemRef::Material(m) => {
            let have = material_count(&inv.materials, m);
            spend_material(&mut inv.materials, m, have.min(n));
        }
        ItemRef::Base(_) | ItemRef::Unique(_) => {
            let mut left = n;
            for slot in inv.bag.iter_mut() {
                if left == 0 {
                    break;
                }
                let hit = slot.is_some_and(|it| match item {
                    ItemRef::Base(b) => it.base == b && it.unique.is_none(),
                    ItemRef::Unique(u) => it.unique == Some(u),
                    ItemRef::Material(_) => false,
                });
                if hit {
                    *slot = None;
                    left -= 1;
                }
            }
        }
    }
    push(w, QuestEvent::new(Ev::Inventory, a as u16, 0));
}

/// The cargo of a fallen carrier: one piece on the ground for anyone (§12.1 `carry`).
pub(crate) fn drop_cargo(w: &mut ZoneWorld, a: usize, cargo: ItemRef) {
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    match cargo {
        ItemRef::Material(m) => {
            take(w, a, cargo, 1);
            loot::scatter_one(w, DropPayload::Material { id: m, count: 1 }, NONE, x, z);
        }
        ItemRef::Base(_) | ItemRef::Unique(_) => {
            let bag = &mut w.avatars.sheet[a].inventory.bag;
            let at = bag.iter().position(|s| {
                s.is_some_and(|it| match cargo {
                    ItemRef::Base(b) => it.base == b && it.unique.is_none(),
                    ItemRef::Unique(u) => it.unique == Some(u),
                    ItemRef::Material(_) => false,
                })
            });
            if let Some(i) = at
                && let Some(it) = bag[i].take()
            {
                loot::scatter_one(w, DropPayload::Item(it), NONE, x, z);
                push(w, QuestEvent::new(Ev::Inventory, a as u16, 0));
            }
        }
    }
}

/// A random base for `slot` among those made for `level` in this zone.
fn base_for(w: &mut ZoneWorld, slot: Option<SlotGroup>, level: u16) -> Option<ItemBaseId> {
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
    let k = BaseSlot::ALL.iter().position(|s| *s == want)?;
    let db = w.db;
    let source = DropSource {
        zone: w.quests.zone,
        monster: None,
    };
    let fits = |b: &&ItemBaseId| {
        db.item_bases
            .get(b.index())
            .is_some_and(|def| base_drops(def, level, source))
    };
    let n = w.quests.bases_by_slot[k].iter().filter(fits).count() as u32;
    if n == 0 {
        return None;
    }
    let i = w.quests.rng.below(n) as usize;
    w.quests.bases_by_slot[k]
        .iter()
        .filter(fits)
        .nth(i)
        .copied()
}

/// Pays one reward at quest level `level`; `pick` chooses a `choose` reward. Amounts are times
/// `mul_pct` / 100 (`per_counter`, `time_left_mul`), and xp alone is also times `xp_mul`
/// (repeatable xp, `Progression::repeat_xp_mul`; 1 for a one-time quest).
pub(crate) fn reward_scaled(
    w: &mut ZoneWorld,
    a: usize,
    r: &'static Reward,
    level: u8,
    pick: u8,
    mul_pct: u64,
    xp_mul: f32,
) {
    let scale = |n: u64| n * mul_pct / 100;
    match r {
        Reward::Xp(n) => {
            let n = scale(u64::from(*n)) as f64 * f64::from(xp_mul);
            progression::grant_xp(w, a, n.round() as u64, 0);
        }
        Reward::XpPct(p) => {
            let need = f64::from(w.db.progression.xp_to_next(w.avatars.sheet[a].level));
            let n = need * f64::from(*p) * mul_pct as f64 / 100.0 * f64::from(xp_mul);
            progression::grant_xp(w, a, n.round() as u64, 0);
        }
        Reward::Gold(n) => gold(w, a, scale(u64::from(*n)).min(u64::from(u32::MAX)) as u32),
        Reward::Item { item, count } => give(w, a, *item, scale(u64::from(*count)) as u32),
        Reward::Roll {
            rarity,
            slot,
            count,
        } => {
            for _ in 0..*count {
                let ilvl = u16::from(w.avatars.sheet[a].level.max(level));
                let base = base_for(w, *slot, ilvl);
                let opts = RollOptions {
                    ilvl,
                    source: DropSource {
                        zone: w.quests.zone,
                        monster: None,
                    },
                    rarity: Some(*rarity),
                    base,
                    class_id: Some(w.avatars.sheet[a].class_id),
                    ..RollOptions::default()
                };
                put_item(w, a, &opts);
            }
            w.avatars.dirty[a] = true;
            push(w, QuestEvent::new(Ev::Inventory, a as u16, 0));
        }
        Reward::Flag(f) => set_flag(w, a as u16, f.0, true),
        Reward::Title(t) => {
            let l = &mut w.quests.logs[a];
            l.titles.set(t.index());
            l.version = l.version.wrapping_add(1);
            note(w, a as u16, quest_code::TITLE, NONE, 0, u32::from(t.0));
        }
        Reward::FactionRep(d) => rep(w, a, *d),
        Reward::PkPoints(d) => pk_points(w, a, *d),
        Reward::Boon(b) => discover::grant_boon(w, a, *b),
        Reward::Choose(list) => {
            if let Some(r) = list.get(usize::from(pick)).or_else(|| list.first()) {
                reward_scaled(w, a, r, level, 0, mul_pct, xp_mul);
            }
        }
        Reward::Chance { pct, reward } => {
            if w.quests.rng.below(100) < u32::from(*pct) {
                reward_scaled(w, a, reward, level, pick, mul_pct, xp_mul);
            }
        }
        Reward::PerCounter {
            counter,
            pct,
            reward,
        } => {
            let c = u64::from(super::cond::counter(w, a, counter.index()));
            let mul = mul_pct * (100 + u64::from(*pct) * c) / 100;
            reward_scaled(w, a, reward, level, pick, mul, xp_mul);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Spawns

/// The level a spawn of `a` (or the zone) is built at.
fn spawn_level(w: &ZoneWorld, a: u16) -> u8 {
    match avatar(w, a) {
        Some(i) => w.avatars.sheet[i].level,
        None => w
            .quests
            .zone
            .and_then(|z| w.db.zones.get(z.index()))
            .map_or(1, |z| z.band[0].max(1)),
    }
}

/// A live monster or NPC of `group` for this owner and party already stands (no double spawn).
fn group_alive(w: &ZoneWorld, group: u16, owner: u16, party: u16) -> bool {
    let mine = |o: u16, p: u16| {
        if party != 0 { p == party } else { o == owner }
    };
    (0..w.monsters.used.len()).any(|m| {
        w.monsters.used[m]
            && !w.monsters.life[m].dead
            && w.monsters.info[m].group == group
            && mine(w.monsters.info[m].personal_to, w.monsters.info[m].party_to)
    }) || w
        .npcs
        .list
        .iter()
        .any(|n| n.npc.is_some() && n.group == group && mine(n.owner, n.party))
}

/// Spawns `group` for `a` with `visibility` (§12.4).
pub(crate) fn spawn(
    w: &mut ZoneWorld,
    a: u16,
    group: rb_sim_content::ids::SpawnGroupId,
    at: SpawnAt,
    visibility: Visibility,
) {
    let me = avatar(w, a);
    let (owner, party) = match (visibility, me) {
        (Visibility::Instance, _) | (_, None) => (NONE, 0),
        (Visibility::Personal, Some(_)) => (a, 0),
        (Visibility::Party, Some(i)) => (a, w.avatars.party[i]),
    };
    let pos = match at {
        SpawnAt::Area(ar) => areas::get(w, ar.0).map(|z| (z.x, z.z)),
        SpawnAt::Owner => me.map(|i| (w.avatars.mv[i].x, w.avatars.mv[i].z)),
        SpawnAt::PathStart(p) => {
            w.db.paths
                .get(p.index())
                .and_then(|d| areas::get(w, d.from.0))
                .map(|z| (z.x, z.z))
        }
    };
    let Some((x, z)) = pos else {
        return;
    };
    if group_alive(w, group.0, owner, party) {
        return;
    }
    let level = spawn_level(w, a);
    spawner::spawn_group_owned(w, group.index(), x, z, level, owner, party);
}

/// Avatar `a` leaves the zone: what a `party` spawn made for it (a co-op pack) passes to a member
/// of that party still here, so the rest of the party keeps fighting it (§12.4). With nobody
/// left it stays `a`'s and [`despawn_owned`] removes it.
pub(crate) fn hand_over(w: &mut ZoneWorld, a: u16) {
    // Not a hot loop: once per leave, avatars × spawned slots.
    let heir = |w: &ZoneWorld, party: u16| -> u16 {
        (0..w.avatars.used.len())
            .find(|&b| b != a as usize && w.avatars.used[b] && w.avatars.party[b] == party)
            .map_or(NONE, |b| b as u16)
    };
    for m in 0..w.monsters.used.len() {
        let info = &w.monsters.info[m];
        if !w.monsters.used[m] || info.group == NONE || info.personal_to != a || info.party_to == 0
        {
            continue;
        }
        let to = heir(w, info.party_to);
        if to != NONE {
            w.monsters.info[m].personal_to = to;
        }
    }
    for n in 0..w.npcs.list.len() {
        let slot = &w.npcs.list[n];
        if slot.npc.is_none() || slot.group == NONE || slot.owner != a || slot.party == 0 {
            continue;
        }
        let to = heir(w, slot.party);
        if to != NONE {
            w.npcs.list[n].owner = to;
        }
    }
}

/// Removes the monsters and NPCs of `group` (`NONE`: every group) spawned for `owner` (`NONE`:
/// the zone's own).
pub(crate) fn despawn_owned(w: &mut ZoneWorld, owner: u16, group: u16) {
    for m in 0..w.monsters.used.len() {
        let info = &w.monsters.info[m];
        if w.monsters.used[m]
            && info.group != NONE
            && (group == NONE || info.group == group)
            && info.personal_to == owner
        {
            spawner::free_monster(w, m);
        }
    }
    for n in &mut w.npcs.list {
        if n.npc.is_some()
            && n.group != NONE
            && (group == NONE || n.group == group)
            && n.owner == owner
        {
            *n = NpcSlot::FREE;
        }
    }
}

/// Removes what quest `q`'s stages spawned for `a` (it ended).
pub(crate) fn despawn_quest(w: &mut ZoneWorld, a: u16, q: u16) {
    let Some(d) = w.db.quests.get(usize::from(q)) else {
        return;
    };
    for st in &d.stages {
        for act in st.on_enter.iter().chain(&st.on_complete) {
            if let Action::Spawn {
                group, visibility, ..
            } = act
            {
                let owner = if *visibility == Visibility::Instance {
                    NONE
                } else {
                    a
                };
                // The zone's own spawns of a player quest stay (others may be fighting them).
                if owner != NONE || a == NONE {
                    despawn_owned(w, owner, group.0);
                }
            }
        }
    }
}

/// Places the content NPCs that stand in this zone (givers, turn-ins), once. An NPC that a
/// spawn group brings on stands only where a quest spawns it.
pub(crate) fn place_npcs(w: &mut ZoneWorld, zone: ZoneId) {
    for (i, def) in w.db.npcs.rows().iter().enumerate() {
        if w.db
            .areas
            .get(def.area.index())
            .is_none_or(|ar| ar.zone != zone)
        {
            continue;
        }
        let spawned = w.db.spawn_groups.rows().iter().any(|g| {
            g.members
                .iter()
                .any(|m| matches!(m.who, SpawnWho::Npc { npc, .. } if npc.index() == i))
        });
        if spawned {
            continue;
        }
        if w.npcs
            .list
            .iter()
            .any(|n| n.npc.is_some_and(|d| d.index() == i) && n.owner == NONE)
        {
            continue;
        }
        let at = def.at;
        let Some((x, z)) = areas::get(w, def.area.0).map(|ar| (ar.x + at[0], ar.z + at[1])) else {
            continue;
        };
        let slot = NpcSlot {
            npc: Some(rb_sim_content::ids::NpcId(i as u16)),
            x,
            z,
            ..NpcSlot::FREE
        };
        if let Some(free) = w.npcs.list.iter().position(NpcSlot::is_free) {
            w.npcs.list[free] = slot;
        } else if w.npcs.list.len() < crate::zone::world::MAX_NPCS {
            w.npcs.list.push(slot);
        }
    }
}
