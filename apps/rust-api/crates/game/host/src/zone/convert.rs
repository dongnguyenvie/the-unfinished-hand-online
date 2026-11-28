//! `CharacterDto` ⇄ `AvatarRecord` on the side runtime (mmo.md §4.3, §4.4).
//!
//! The record holds what the zone simulates (sheet, position, life, xp, tonics, kills); the
//! rest of the character (items, stash, quests, journey, mail) stays in the loaded DTO and is
//! copied into every save. Items reach the sheet in a later phase, so P9 saves never change
//! them.

use std::collections::BTreeMap;

use rb_game_room::zone::{AvatarRecord, SaveReason, SaveTicket};
use rb_game_ticket::mmo::{self, CharacterDto, CharacterSaveDto, EQUIP_SLOTS, LoadoutDto, RestDto};
use rb_sim_content::ContentDb;
use rb_sim_content::ids::{ClassId, MasteryNodeId, SkillId};
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{EQUIP_SLOT_COUNT, Inventory};
use rb_sim_world::rpg::mastery::MasteryAlloc;
use rb_sim_world::rpg::stats::{Attributes, LEVEL_CAP};
use rb_sim_world::rpg::tree::{BAR_SIZE, NodeSource, Tree, TreeAllocation, build_tree};
use rb_sim_world::zone::ProgressState;
use rb_sim_world::zone::systems::progression::{self, LOADOUTS, Loadout};

const ATTRS: [&str; 4] = ["might", "grace", "vigor", "mind"];

pub(crate) fn parse_id(s: &str) -> Result<[u8; 16], String> {
    uuid::Uuid::parse_str(s)
        .map(|u| *u.as_bytes())
        .map_err(|_| format!("bad uuid {s:?}"))
}

fn tree_from(db: &ContentDb, def: &Tree, ranks: &BTreeMap<String, u8>) -> TreeAllocation {
    let mut tree = TreeAllocation::new();
    for (key, &rank) in ranks {
        if let Some(n) = def.find(db, key) {
            let max = def.get(n).map_or(0, |d| d.max);
            tree.set_rank(n, rank.min(max));
        }
    }
    tree
}

fn ranks_of(db: &ContentDb, def: &Tree, alloc: &TreeAllocation) -> BTreeMap<String, u8> {
    let mut ranks = BTreeMap::new();
    for n in def.nodes() {
        let r = alloc.rank(n.index);
        if r > 0
            && let Some(k) = node_key(db, n.source)
        {
            ranks.insert(k, r);
        }
    }
    ranks
}

fn attributes_from(map: &BTreeMap<String, u16>) -> Attributes {
    let attr = |k: &str| map.get(k).copied().unwrap_or(0);
    Attributes {
        might: attr(ATTRS[0]),
        grace: attr(ATTRS[1]),
        vigor: attr(ATTRS[2]),
        mind: attr(ATTRS[3]),
    }
}

/// Writes `a` over `map`; a zero is only written where the key already was.
fn put_attributes(map: &mut BTreeMap<String, u16>, a: Attributes) {
    for (k, v) in ATTRS.into_iter().zip([a.might, a.grace, a.vigor, a.mind]) {
        if v > 0 || map.contains_key(k) {
            map.insert(k.to_owned(), v);
        }
    }
}

fn bar_from(db: &ContentDb, keys: &[Option<String>]) -> [Option<SkillId>; BAR_SIZE] {
    let mut bar = [None; BAR_SIZE];
    for (slot, key) in bar.iter_mut().zip(keys) {
        *slot = key
            .as_deref()
            .and_then(|k| db.skills.find(k))
            .map(|i| SkillId(i as u16));
    }
    bar
}

fn bar_keys(db: &ContentDb, bar: &[Option<SkillId>; BAR_SIZE]) -> Vec<Option<String>> {
    bar.iter()
        .map(|s| s.and_then(|s| db.skills.get(s.index()).map(|d| d.key.clone())))
        .collect()
}

/// A saved build; `None` for an empty slot.
fn loadout_from(db: &ContentDb, def: &Tree, l: &LoadoutDto) -> Option<Loadout> {
    if l.skill_ranks.is_empty() {
        return None;
    }
    let mut gear = [0; EQUIP_SLOT_COUNT];
    for (slot, &uid) in gear.iter_mut().zip(&l.gear) {
        *slot = uid;
    }
    Some(Loadout {
        tree: tree_from(db, def, &l.skill_ranks),
        attributes: attributes_from(&l.attributes),
        bar: bar_from(db, &l.bar),
        gear,
    })
}

fn loadout_dto(db: &ContentDb, def: &Tree, l: Option<&Loadout>) -> LoadoutDto {
    let Some(l) = l else {
        return LoadoutDto::default();
    };
    let mut attributes = BTreeMap::new();
    put_attributes(&mut attributes, l.attributes);
    debug_assert_eq!(EQUIP_SLOTS.len(), EQUIP_SLOT_COUNT);
    LoadoutDto {
        skill_ranks: ranks_of(db, def, &l.tree),
        attributes,
        bar: bar_keys(db, &l.bar),
        gear: l.gear.to_vec(),
    }
}

/// The progression state of a loaded character at `now_unix_ms`: the time since its last save
/// was spent offline and fills the rested pool (§13.1).
fn progress_of(
    c: &CharacterDto,
    db: &ContentDb,
    def: &Tree,
    sheet: &CharacterSheet,
    now_unix_ms: u64,
) -> ProgressState {
    let st = &c.state;
    let offline_ms = match st.rest.saved_unix_ms {
        0 => 0,
        saved => now_unix_ms.saturating_sub(saved),
    };
    let need = progression::xp_needed(db, sheet.level, sheet.mastery_level);
    let mut loadouts = [None; LOADOUTS];
    for (slot, l) in loadouts.iter_mut().zip(&st.loadouts) {
        *slot = loadout_from(db, def, l);
    }
    ProgressState {
        mastery_xp: st.mastery_xp,
        rested_xp: progression::rested_after(db, need, st.rested_xp, offline_ms),
        loadouts,
        meditation_day: st.rest.meditation_day,
        meditation_s: st.rest.meditation_s,
        account_max_level: u8::try_from(c.account_max_level).unwrap_or(u8::MAX),
    }
}

/// The avatar of a loaded character. Unknown skill or node keys are skipped (content moved on
/// since the save); an unknown class is an error.
pub(crate) fn record_of(
    c: &CharacterDto,
    db: &ContentDb,
    now_unix_ms: u64,
) -> Result<AvatarRecord, String> {
    let class = db
        .classes
        .find(&c.class)
        .ok_or_else(|| format!("unknown class {:?}", c.class))?;
    let class_id = ClassId(class as u16);
    let st = &c.state;
    let tree_def = build_tree(db, class_id);
    let mut mastery = MasteryAlloc::new();
    for (key, &rank) in &st.mastery_board {
        if let Some(i) = db.mastery_nodes.find(key) {
            mastery.set_rank(MasteryNodeId(i as u16), rank);
        }
    }
    let mut sheet = CharacterSheet {
        class_id,
        level: st.level.clamp(1, u16::from(LEVEL_CAP)) as u8,
        bonus_points: st.bonus_points,
        stat_points: st.stat_points,
        attributes: attributes_from(&st.attributes),
        mastery_level: st.mastery_level,
        mastery,
        tree: tree_from(db, &tree_def, &st.skill_ranks),
        bar: bar_from(db, &st.bar),
        inventory: Inventory::new(),
        boon: None,
    };
    progression::reconcile(db, &mut sheet);
    let progress = progress_of(c, db, &tree_def, &sheet, now_unix_ms);
    let id = parse_id(&c.character_id)?;
    Ok(AvatarRecord {
        character_id: id,
        user_id: parse_id(&c.user_id)?,
        epoch: c.lease_epoch,
        sheet,
        xp: u32::try_from(st.xp).unwrap_or(u32::MAX),
        x: st.pos_x,
        z: st.pos_z,
        // FILL_AT_LOAD and any value above the maximum are capped by the world.
        hp: st.hp as f32,
        resource: st.resource as f32,
        played_s: st.played_s,
        kills: 0,
        deaths: 0,
        party: 0,
        potions: st.potions,
        potion_tier: st.potion_tier,
        gold: purse(st.gold),
        stock_key: u32::from_le_bytes([id[0], id[1], id[2], id[3]]),
        progress,
    })
}

/// The part of the saved gold the zone carries.
fn purse(gold: u64) -> u32 {
    u32::try_from(gold).unwrap_or(u32::MAX)
}

/// The save key of a tree node (`strike`, `strike+`, `strike:a`, a passive key).
fn node_key(db: &ContentDb, src: NodeSource) -> Option<String> {
    let skill = |s: SkillId| db.skills.get(s.index()).map(|d| d.key.as_str());
    Some(match src {
        NodeSource::Skill(s) => skill(s)?.to_owned(),
        NodeSource::Enhance(s) => format!("{}+", skill(s)?),
        NodeSource::Upgrade { skill: s, branch } => {
            format!("{}:{}", skill(s)?, if branch == 0 { 'a' } else { 'b' })
        }
        NodeSource::Passive(p) => db.passives.get(p.index())?.key.clone(),
        NodeSource::Key(k) => db.key_passives.get(k.index())?.key.clone(),
    })
}

fn reason(r: SaveReason) -> mmo::SaveReason {
    match r {
        SaveReason::Periodic => mmo::SaveReason::Periodic,
        SaveReason::Priority => mmo::SaveReason::Priority,
        SaveReason::Leave => mmo::SaveReason::Leave,
        SaveReason::Drain => mmo::SaveReason::Drain,
    }
}

/// The full save of `rec` on top of the loaded `base` (§4.4). The room counts kills and deaths
/// since the load, so the tally is the loaded one plus the room's.
pub(crate) fn save_of(
    base: &CharacterDto,
    rec: &AvatarRecord,
    t: &SaveTicket,
    db: &ContentDb,
    now_unix_ms: u64,
) -> CharacterSaveDto {
    let mut state = base.state.clone();
    let sh = &rec.sheet;
    state.level = u16::from(sh.level);
    state.xp = u64::from(rec.xp);
    state.bonus_points = sh.bonus_points;
    state.stat_points = sh.stat_points;
    put_attributes(&mut state.attributes, sh.attributes);
    let tree_def = build_tree(db, sh.class_id);
    state.skill_ranks = ranks_of(db, &tree_def, &sh.tree);
    state.bar = bar_keys(db, &sh.bar);
    state.mastery_level = sh.mastery_level;
    state.mastery_board = db
        .mastery_nodes
        .rows()
        .iter()
        .zip(sh.mastery.ranks)
        .filter(|(_, r)| *r > 0)
        .map(|(n, r)| (n.key.clone(), r))
        .collect();
    let p = &rec.progress;
    state.mastery_xp = p.mastery_xp;
    state.rested_xp = p.rested_xp;
    // A character without a saved build keeps the empty list.
    let used = p.loadouts.iter().rposition(Option::is_some);
    state.loadouts = p.loadouts[..used.map_or(0, |i| i + 1)]
        .iter()
        .map(|l| loadout_dto(db, &tree_def, l.as_ref()))
        .collect();
    state.rest = RestDto {
        saved_unix_ms: now_unix_ms,
        meditation_day: p.meditation_day,
        meditation_s: p.meditation_s,
    };
    state.tally.kills = base.state.tally.kills + u64::from(rec.kills);
    state.tally.deaths = base.state.tally.deaths + u64::from(rec.deaths);
    state.pos_x = rec.x;
    state.pos_z = rec.z;
    state.hp = rec.hp as i32;
    state.resource = rec.resource as i32;
    state.played_s = rec.played_s;
    state.potions = rec.potions;
    state.potion_tier = rec.potion_tier;
    // The sim's purse is `u32`: gold above it stays out of the zone and is kept.
    state.gold = base.state.gold - u64::from(purse(base.state.gold)) + u64::from(rec.gold);
    CharacterSaveDto {
        character_id: base.character_id.clone(),
        epoch: t.epoch,
        seq: t.seq,
        reason: reason(t.reason),
        state,
        items: base.items.clone(),
        stash: base.stash.clone(),
        quests: base.quests.clone(),
        ledger: Vec::new(),
        pk_kills: Vec::new(),
        saved_unix_ms: now_unix_ms,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use rb_game_ticket::mmo::{CharacterStateDto, JourneyDto, LookDto, TallyDto};
    use rb_sim_content::Content;
    use rb_sim_content::common::Attr;

    use super::*;

    fn content() -> Content {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        Content::decode(&std::fs::read(path).expect("run `pnpm generate` first")).unwrap()
    }

    /// What progression changes survives a save and the next load, and the time in between
    /// fills the rested pool.
    #[test]
    fn progression_round_trips_and_rests_offline() {
        let content = content();
        let db = &content.db;
        let id = "00000000-0000-4000-8000-000000000001".to_owned();
        let dto = CharacterDto {
            character_id: id.clone(),
            user_id: id,
            name: "Wren".into(),
            class: db.classes.get(0).unwrap().key.clone(),
            look: LookDto::default(),
            realm: 0,
            account_max_level: 99,
            lease_epoch: 1,
            state: CharacterStateDto {
                level: 99,
                xp: 0,
                gold: 1,
                skill_ranks: BTreeMap::new(),
                bonus_points: 0,
                stat_points: 0,
                attributes: BTreeMap::new(),
                mastery_level: 3,
                mastery_xp: 5,
                mastery_board: BTreeMap::from([("keen_point".to_owned(), 2)]),
                loadouts: Vec::new(),
                world_tier: 1,
                rested_xp: 0,
                rest: RestDto::default(),
                bar: vec![None; BAR_SIZE],
                materials: BTreeMap::new(),
                potions: 0,
                potion_tier: 0,
                journey: JourneyDto::default(),
                flags: Vec::new(),
                tally: TallyDto::default(),
                faction: None,
                pk_mode: 0,
                pk_points: 0,
                pk_decay_s: 0,
                zone_key: "ow:0:0".into(),
                pos_x: 0.0,
                pos_z: 0.0,
                hp: 1,
                resource: 0,
                played_s: 0,
            },
            items: Vec::new(),
            stash: Vec::new(),
            quests: Vec::new(),
            done_quests: Vec::new(),
            vendettas: Vec::new(),
            party_id: None,
            guild_id: None,
            mail: Vec::new(),
        };
        let saved_at = 1_000_000;
        let mut rec = record_of(&dto, db, saved_at).unwrap();
        // Never saved before: nothing rested. 98 levels of points are unspent.
        assert_eq!(rec.progress.rested_xp, 0);
        assert_eq!(rec.sheet.stat_points, 490);
        rec.sheet.attributes.set(Attr::Grace, 7);
        rec.sheet.stat_points -= 7;
        let class = rec.sheet.class_id;
        let start = db.classes.get(class.index()).unwrap().start[0];
        let node = build_tree(db, class).find_skill_node(start).unwrap();
        rec.sheet.tree.set_rank(node, 1);
        let mut gear = [0; EQUIP_SLOT_COUNT];
        gear[8] = 42;
        // Only the second slot is used.
        rec.progress.loadouts[1] = Some(Loadout {
            tree: rec.sheet.tree,
            attributes: rec.sheet.attributes,
            bar: rec.sheet.bar,
            gear,
        });
        rec.progress.meditation_day = 9;
        rec.progress.meditation_s = 600;

        let ticket = SaveTicket {
            slot: 0,
            character_id: rec.character_id,
            epoch: 1,
            seq: 1,
            reason: SaveReason::Leave,
        };
        let save = save_of(&dto, &rec, &ticket, db, saved_at);
        let mut next = dto.clone();
        next.state = save.state;
        let eight_hours = 8 * 3_600_000;
        let back = record_of(&next, db, saved_at + eight_hours).unwrap();
        assert_eq!(back.sheet, rec.sheet);
        let rested = progression::xp_needed(db, 99, 3) * 5 / 100;
        assert_eq!(
            back.progress,
            ProgressState {
                rested_xp: rested,
                ..rec.progress
            }
        );
    }
}
