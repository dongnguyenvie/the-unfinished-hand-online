//! `CharacterDto` ⇄ `AvatarRecord` on the side runtime (mmo.md §4.3, §4.4).
//!
//! The record holds what the zone simulates (sheet, position, life, xp, tonics, kills); the
//! rest of the character (items, stash, quests, journey, mail) stays in the loaded DTO and is
//! copied into every save. Items reach the sheet in a later phase, so P9 saves never change
//! them.

use std::collections::BTreeMap;

use rb_game_room::zone::{AvatarRecord, SaveReason, SaveTicket};
use rb_game_ticket::mmo::{self, CharacterDto, CharacterSaveDto};
use rb_sim_content::ContentDb;
use rb_sim_content::ids::{ClassId, SkillId};
use rb_sim_netcode::zone::NAME_MAX;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::Inventory;
use rb_sim_world::rpg::stats::{Attributes, LEVEL_CAP};
use rb_sim_world::rpg::tree::{BAR_SIZE, NodeSource, TreeAllocation, build_tree};

const ATTRS: [&str; 4] = ["might", "grace", "vigor", "mind"];

pub(crate) fn parse_id(s: &str) -> Result<[u8; 16], String> {
    uuid::Uuid::parse_str(s)
        .map(|u| *u.as_bytes())
        .map_err(|_| format!("bad uuid {s:?}"))
}

/// The avatar of a loaded character. Unknown skill or node keys are skipped (content moved on
/// since the save); an unknown class is an error.
pub(crate) fn record_of(c: &CharacterDto, db: &ContentDb) -> Result<AvatarRecord, String> {
    let class = db
        .classes
        .find(&c.class)
        .ok_or_else(|| format!("unknown class {:?}", c.class))?;
    let class_id = ClassId(class as u16);
    let st = &c.state;
    let tree_def = build_tree(db, class_id);
    let mut tree = TreeAllocation::new();
    for (key, &rank) in &st.skill_ranks {
        if let Some(n) = tree_def.find(db, key) {
            let max = tree_def.get(n).map_or(0, |d| d.max);
            tree.set_rank(n, rank.min(max));
        }
    }
    let attr = |k: &str| st.attributes.get(k).copied().unwrap_or(0);
    let mut bar = [None; BAR_SIZE];
    for (slot, key) in bar.iter_mut().zip(&st.bar) {
        *slot = key
            .as_deref()
            .and_then(|k| db.skills.find(k))
            .map(|i| SkillId(i as u16));
    }
    let sheet = CharacterSheet {
        class_id,
        level: st.level.clamp(1, u16::from(LEVEL_CAP)) as u8,
        bonus_points: st.bonus_points,
        stat_points: st.stat_points,
        attributes: Attributes {
            might: attr(ATTRS[0]),
            grace: attr(ATTRS[1]),
            vigor: attr(ATTRS[2]),
            mind: attr(ATTRS[3]),
        },
        tree,
        bar,
        inventory: Inventory::new(),
        boon: None,
    };
    let id = parse_id(&c.character_id)?;
    let (name, name_len) = name_bytes(&c.name);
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
        name,
        name_len,
        look: look_of(db, &c.look.tunic) | look_of(db, &c.look.hair) << 16,
    })
}

/// A `looks` key's id (0 for an unknown key: the default look).
fn look_of(db: &ContentDb, key: &str) -> u32 {
    db.looks.find(key).map_or(0, |i| i as u32 & 0xFFFF)
}

/// `name` cut at `NAME_MAX` bytes on a char boundary.
fn name_bytes(name: &str) -> ([u8; NAME_MAX], u8) {
    let mut n = name.len().min(NAME_MAX);
    while !name.is_char_boundary(n) {
        n -= 1;
    }
    let mut out = [0; NAME_MAX];
    out[..n].copy_from_slice(&name.as_bytes()[..n]);
    (out, n as u8)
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
    let a = sh.attributes;
    for (k, v) in ATTRS.into_iter().zip([a.might, a.grace, a.vigor, a.mind]) {
        if v > 0 || state.attributes.contains_key(k) {
            state.attributes.insert(k.to_owned(), v);
        }
    }
    let tree_def = build_tree(db, sh.class_id);
    let mut ranks = BTreeMap::new();
    for n in tree_def.nodes() {
        let r = sh.tree.rank(n.index);
        if r > 0
            && let Some(k) = node_key(db, n.source)
        {
            ranks.insert(k, r);
        }
    }
    state.skill_ranks = ranks;
    state.bar = sh
        .bar
        .iter()
        .map(|s| s.and_then(|s| db.skills.get(s.index()).map(|d| d.key.clone())))
        .collect();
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
