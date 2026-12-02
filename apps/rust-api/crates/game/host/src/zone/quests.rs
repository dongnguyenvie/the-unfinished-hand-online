//! `CharacterDto` quest rows, done list, flags and PK points ⇄ the sim's `QuestLog` (P15,
//! mmo.md §4.3, §12.3). Quests and flags are keyed by content key in saves (M5): an unknown key
//! (content moved on) is skipped.
//!
//! What `QuestDto` has no field for rides in its existing ones: a quest waiting at its turn-in
//! NPC has bit 14 of `stage` set ([`READY_BIT`]: the column is a `smallint`, and the API
//! rejects a whole save whose stage does not fit in an `i16`); `counters` holds the 4 objective counters, then
//! a bounty's fill (target, site, need, xp and gold as 16-bit halves) and the chosen branch;
//! an active quest's `available_unix_ms` is its fail time.

use std::collections::{BTreeMap, BTreeSet};

use rb_game_room::zone::ZoneStateRecord;
use rb_game_ticket::mmo::{
    CharacterDto, InkFloodDto, JourneyDto, KeyDto, NemesisDto, QuestDto, QuestState, ZoneStateDto,
};
use rb_sim_content::ContentDb;
use rb_sim_content::endgame::KEY_AFFIX_ROWS;
use rb_sim_content::quests::{MAX_COUNTERS, MAX_FLAGS, MAX_TITLES};
use rb_sim_content::world::{FlagScope, MAX_NOTEBOOKS, NOTEBOOK_PAGES_MAX};
use rb_sim_world::zone::NONE;
use rb_sim_world::zone::systems::quests::{
    BossClaim, Fill, InkPurse, KEY_STACK, KeySlot, NEMESES, Nemesis, QUEST_SLOTS, QuestLog,
    QuestSlot, SlotState, WorldState, world_counter_ids, world_flag_ids,
};

/// `QuestDto.stage` bit of a quest every stage of which is done (it waits for its turn-in).
/// Bit 14, not 15: `character_quests.stage` is a `smallint` and `validate_save` rejects a stage
/// above `i16::MAX`, which with bit 15 threw away every save of a character holding a ready
/// quest (and the handoff of a zone change with it).
pub(crate) const READY_BIT: u16 = 0x4000;
const _: () =
    assert!(READY_BIT > u8::MAX as u16 && (READY_BIT | u8::MAX as u16) <= i16::MAX as u16);

fn lo(v: u32) -> i16 {
    (v & 0xFFFF) as u16 as i16
}

fn hi(v: u32) -> i16 {
    (v >> 16) as u16 as i16
}

fn word(c: &[i16], i: usize) -> u16 {
    c.get(i).map_or(0, |v| *v as u16)
}

/// The log of a loaded character.
pub(crate) fn log_of(c: &CharacterDto, db: &ContentDb) -> QuestLog {
    let mut log = QuestLog::new();
    let st = &c.state;
    let mut slot = 0;
    for q in &c.quests {
        let Some(id) = db.quests.find(&q.quest) else {
            continue;
        };
        let id16 = id as u16;
        match q.state {
            QuestState::Active if slot < QUEST_SLOTS => {
                let stages = db.quests.get(id).map_or(1, |d| d.stages.len());
                let stage = (q.stage & !READY_BIT).min(stages.saturating_sub(1) as u16) as u8;
                let k = &q.counters;
                let fill = if k.len() > 4 {
                    Fill {
                        target: word(k, 4),
                        site: word(k, 5),
                        need: word(k, 6),
                        xp: u32::from(word(k, 7)) | u32::from(word(k, 8)) << 16,
                        gold: u32::from(word(k, 9)) | u32::from(word(k, 10)) << 16,
                    }
                } else {
                    Fill::NONE
                };
                let mut counters = [0u16; 4];
                for (o, v) in counters.iter_mut().enumerate() {
                    *v = k.get(o).map_or(0, |v| (*v).max(0) as u16);
                }
                let done = db
                    .quests
                    .get(id)
                    .and_then(|d| d.stages.get(usize::from(stage)))
                    .map_or(0, |s| {
                        let mut m = 0u8;
                        for (o, obj) in s.objectives.iter().enumerate().take(4) {
                            let goal = match &obj.kind {
                                rb_sim_content::quests::Objective::Defend { waves } => {
                                    waves.len().max(1) as u16
                                }
                                rb_sim_content::quests::Objective::Bounty => fill.need.max(1),
                                _ => obj.count.max(1),
                            };
                            if counters[o] >= goal {
                                m |= 1 << o;
                            }
                        }
                        m
                    });
                log.slots[slot] = QuestSlot {
                    quest: id16,
                    stage,
                    state: if q.stage & READY_BIT != 0 {
                        SlotState::Ready
                    } else {
                        SlotState::Active
                    },
                    counters,
                    done,
                    branch: k.get(11).map_or(0xFF, |v| *v as u8),
                    timer_until_ms: q.available_unix_ms.unwrap_or(0),
                    fill,
                    ..QuestSlot::EMPTY
                };
                slot += 1;
            }
            QuestState::Active => {}
            QuestState::Done => match q.available_unix_ms {
                Some(t) => {
                    log.set_repeat(id16, t);
                    if let Some(r) = log.repeats.iter_mut().find(|r| r.quest == id16) {
                        r.completions = q.completions.max(1);
                    }
                }
                None => log.done.set(id),
            },
            QuestState::Failed => log.failed.set(id),
            QuestState::Abandoned => {}
        }
    }
    for key in &c.done_quests {
        if let Some(id) = db.quests.find(key) {
            log.done.set(id);
        }
    }
    for (byte, b) in st.flags.iter().enumerate() {
        for bit in 0..8 {
            if b & (1 << bit) != 0 {
                log.flags.set(byte * 8 + bit);
            }
        }
    }
    log.house = st.faction.map_or(NONE, u16::from);
    log.rep = c.reputation;
    log.pk_points = st.pk_points;
    log.guild_rank = c.guild_rank;
    log.realm = c.realm;
    log.world_tier = st.world_tier;
    log.tier_unlocked = st.journey.tier_unlocked;
    log.keystone = st.journey.keystone;
    let mut slot = 0;
    for k in &st.journey.keys {
        if let Some(mask) = affix_mask(k, db)
            && let Some(s) = log.keys.slots.get_mut(slot)
        {
            *s = KeySlot {
                theme: k.theme,
                affixes: mask,
                count: k.count.min(KEY_STACK),
            };
            slot += 1;
        }
    }
    for (claim, (key, &day)) in log.boss_claims.iter_mut().zip(
        st.journey
            .boss_claims
            .iter()
            .filter(|(key, _)| db.bosses.find(key).is_some()),
    ) {
        if let Some(i) = db.bosses.find(key) {
            *claim = BossClaim {
                boss: i as u16,
                day,
            };
        }
    }
    let mut slot = 0;
    for n in &st.journey.nemeses {
        if let Some(record) = nemesis_of(n, db)
            && let Some(s) = log.nemeses.get_mut(slot)
        {
            *s = record;
            slot += 1;
        }
    }
    if let Some(p) = st.journey.ink_flood {
        log.ink = InkPurse {
            run: p.start_min,
            ink: p.ink,
            opened: p.opened,
        };
    }
    log.bounties_done = st.journey.bounties_done;
    for (key, &(val, period)) in &st.journey.counters {
        if let Some(i) = db.counters.find(key)
            && i < MAX_COUNTERS
        {
            log.counters[i] = val;
            log.counter_period[i] = period;
        }
    }
    for key in &st.journey.titles {
        if let Some(i) = db.titles.find(key)
            && i < MAX_TITLES
        {
            log.titles.set(i);
        }
    }
    for key in &st.journey.pages {
        if let Some(bit) = page_bit(db, key) {
            log.pages.set(bit);
        }
    }
    let id = super::convert::parse_id(&c.character_id).unwrap_or([0; 16]);
    log.seed = u64::from_le_bytes([id[0], id[1], id[2], id[3], id[4], id[5], id[6], id[7]]);
    log
}

/// The [`QuestLog::pages`] bit of a saved page key `<notebook>.<page>`; `None` for a notebook or
/// page this content does not have (the save keeps it as it is).
fn page_bit(db: &ContentDb, key: &str) -> Option<usize> {
    let (notebook, page) = key.split_once('.')?;
    let n = db.notebooks.find(notebook).filter(|&n| n < MAX_NOTEBOOKS)?;
    let nb = db.notebooks.get(n)?;
    let p = (nb.pages.iter().take(NOTEBOOK_PAGES_MAX)).position(|k| k == page)?;
    Some(n * NOTEBOOK_PAGES_MAX + p)
}

/// A saved nemesis in the sim's form; `None` when its monster or zone left the content.
fn nemesis_of(n: &NemesisDto, db: &ContentDb) -> Option<Nemesis> {
    let monster = db.monsters.find(&n.monster)? as u16;
    let zone = db.zones.find(&n.zone)? as u16;
    let mut out = Nemesis {
        monster,
        level: n.level.clamp(1, 99),
        first: n.first,
        second: n.second,
        zone,
        until_ms: n.until_unix_ms,
        kills: n.kills,
        ..Nemesis::EMPTY
    };
    // Rows past the eighth are never rolled (the sim's affix mask is 8 bits).
    for i in n
        .affixes
        .iter()
        .filter_map(|k| db.elite_affixes.find(k).filter(|&i| i < 8))
    {
        let len = usize::from(out.affix_len);
        if len < out.affixes.len() && !out.affixes[..len].contains(&(i as u8)) {
            out.affixes[len] = i as u8;
            out.affix_len += 1;
        }
    }
    Some(out)
}

/// A saved key's affixes as `keys.json` row bits. `None` when the stack is empty or names an
/// affix this content does not have: the sim cannot hold it, so the save keeps it as it is.
fn affix_mask(k: &KeyDto, db: &ContentDb) -> Option<u16> {
    if k.count == 0 || k.affixes.is_empty() {
        return None;
    }
    k.affixes.iter().try_fold(0u16, |mask, key| {
        let i = db.key_affixes.find(key).filter(|&i| i < KEY_AFFIX_ROWS)?;
        Some(mask | (1 << i))
    })
}

/// The quest rows of a save: every row that differs from the loaded record (the API upserts
/// them, §4.4), with a quest the load had active and the log no longer holds written as
/// abandoned or failed.
pub(crate) fn rows_of(log: &QuestLog, base: &CharacterDto, db: &ContentDb) -> Vec<QuestDto> {
    let key = |q: u16| db.quests.get(usize::from(q)).map(|d| d.key.clone());
    let mut out: Vec<QuestDto> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for s in &log.slots {
        if s.is_free() {
            continue;
        }
        let Some(d) = db.quests.get(usize::from(s.quest)) else {
            continue;
        };
        // Event slots belong to the zone's run, not the character.
        if matches!(d.giver, rb_sim_content::quests::Giver::Event(_)) {
            continue;
        }
        let f = s.fill;
        let mut counters: Vec<i16> = s.counters.iter().map(|v| *v as i16).collect();
        if f.target != NONE || f.need != 0 || s.branch != 0xFF {
            counters.extend([
                f.target as i16,
                f.site as i16,
                f.need as i16,
                lo(f.xp),
                hi(f.xp),
                lo(f.gold),
                hi(f.gold),
                i16::from(s.branch),
            ]);
        }
        let ready = if s.state == SlotState::Ready {
            READY_BIT
        } else {
            0
        };
        out.push(QuestDto {
            quest: d.key.clone(),
            state: QuestState::Active,
            stage: u16::from(s.stage) | ready,
            counters,
            completions: log.repeat(s.quest).map_or(0, |r| r.completions),
            available_unix_ms: (s.timer_until_ms != 0).then_some(s.timer_until_ms),
        });
        seen.insert(d.key.clone());
    }
    for r in &log.repeats {
        if r.quest == NONE || log.slot_of(r.quest).is_some() {
            continue;
        }
        let Some(k) = key(r.quest) else {
            continue;
        };
        out.push(QuestDto {
            quest: k.clone(),
            state: QuestState::Done,
            stage: 0,
            counters: Vec::new(),
            completions: r.completions,
            available_unix_ms: Some(r.available_ms),
        });
        seen.insert(k);
    }
    let done_before: BTreeSet<&str> = base.done_quests.iter().map(String::as_str).collect();
    for q in 0..db.quests.len().min(rb_sim_content::quests::MAX_QUESTS) {
        if !log.done.has(q) && !log.failed.has(q) {
            continue;
        }
        let Some(d) = db.quests.get(q) else {
            continue;
        };
        if seen.contains(&d.key) || (log.done.has(q) && done_before.contains(d.key.as_str())) {
            continue;
        }
        let state = if log.done.has(q) {
            QuestState::Done
        } else {
            QuestState::Failed
        };
        out.push(QuestDto {
            quest: d.key.clone(),
            state,
            stage: 0,
            counters: Vec::new(),
            completions: 1,
            available_unix_ms: None,
        });
        seen.insert(d.key.clone());
    }
    // Active at load, gone now and not done or failed: abandoned.
    for q in &base.quests {
        if q.state == QuestState::Active && !seen.contains(&q.quest) {
            out.push(QuestDto {
                state: QuestState::Abandoned,
                ..q.clone()
            });
        }
    }
    // Rows equal to the loaded ones need no write.
    out.retain(|r| !base.quests.contains(r));
    out
}

/// Story flags as the save's bitset (bit i = content flag i), trailing zero bytes cut.
pub(crate) fn flag_bytes(log: &QuestLog, db: &ContentDb) -> Vec<u8> {
    let n = db.flags.len().min(MAX_FLAGS);
    let mut out = vec![0u8; n.div_ceil(8)];
    for i in 0..n {
        if log.flags.has(i) {
            out[i / 8] |= 1 << (i % 8);
        }
    }
    while out.last() == Some(&0) {
        out.pop();
    }
    out
}

/// Writes quest counters, earned titles, the bounty tally, dungeon keys, world boss claims and
/// the unlocked world tier into `out` while keeping unknown keys from `prior` (M5).
pub(crate) fn write_journey(
    log: &QuestLog,
    prior: &JourneyDto,
    out: &mut JourneyDto,
    db: &ContentDb,
) {
    out.bounties_done = log.bounties_done;
    out.tier_unlocked = log.tier_unlocked.max(prior.tier_unlocked);
    // Not a maximum: opening a rift costs the keystone a level (§14.3).
    out.keystone = log.keystone;

    let mut keys: Vec<KeyDto> = (log.keys.slots.iter())
        .filter(|s| s.count > 0)
        .map(|s| KeyDto {
            theme: s.theme,
            affixes: (0..db.key_affixes.len().min(KEY_AFFIX_ROWS))
                .filter(|i| s.affixes & (1 << i) != 0)
                .filter_map(|i| db.key_affixes.get(i).map(|a| a.key.clone()))
                .collect(),
            count: s.count,
        })
        .collect();
    keys.extend(
        (prior.keys.iter())
            .filter(|k| k.count > 0 && affix_mask(k, db).is_none())
            .cloned(),
    );
    out.keys = keys;

    let mut claims: BTreeMap<String, u32> = (prior.boss_claims.iter())
        .filter(|(k, _)| db.bosses.find(k).is_none())
        .map(|(k, &day)| (k.clone(), day))
        .collect();
    for c in &log.boss_claims {
        if let Some(d) = db.bosses.get(usize::from(c.boss)) {
            claims.insert(d.key.clone(), c.day);
        }
    }
    out.boss_claims = claims;

    let mut nemeses: Vec<NemesisDto> = (log.nemeses.iter())
        .filter(|n| n.used())
        .filter_map(|n| {
            Some(NemesisDto {
                monster: db.monsters.get(usize::from(n.monster))?.key.clone(),
                level: n.level,
                affixes: (n.affixes[..usize::from(n.affix_len)].iter())
                    .filter_map(|&i| db.elite_affixes.get(usize::from(i)).map(|a| a.key.clone()))
                    .collect(),
                first: n.first,
                second: n.second,
                zone: db.zones.get(usize::from(n.zone))?.key.clone(),
                until_unix_ms: n.until_ms,
                kills: n.kills,
            })
        })
        .collect();
    // A nemesis whose monster or zone this build does not know stays for a build that does.
    nemeses.extend(
        (prior.nemeses.iter())
            .filter(|n| nemesis_of(n, db).is_none())
            .cloned(),
    );
    nemeses.truncate(NEMESES);
    out.nemeses = nemeses;
    out.ink_flood = (log.ink != InkPurse::EMPTY).then_some(InkFloodDto {
        start_min: log.ink.run,
        ink: log.ink.ink,
        opened: log.ink.opened,
    });
    let mut counters = BTreeMap::new();
    for (k, &v) in &prior.counters {
        if db.counters.find(k).is_none() {
            counters.insert(k.clone(), v);
        }
    }
    for i in 0..db.counters.len().min(MAX_COUNTERS) {
        if let Some(d) = db.counters.get(i)
            && d.scope != FlagScope::World
            && log.counters[i] > 0
        {
            counters.insert(d.key.clone(), (log.counters[i], log.counter_period[i]));
        }
    }
    out.counters = counters;

    let mut titles = Vec::new();
    for i in 0..db.titles.len().min(MAX_TITLES) {
        if log.titles.has(i)
            && let Some(d) = db.titles.get(i)
        {
            titles.push(d.key.clone());
        }
    }
    for k in &prior.titles {
        if db.titles.find(k).is_none() && !titles.contains(k) {
            titles.push(k.clone());
        }
    }
    out.titles = titles;

    let mut pages = Vec::new();
    for (n, nb) in db.notebooks.rows().iter().enumerate().take(MAX_NOTEBOOKS) {
        for (p, page) in nb.pages.iter().enumerate().take(NOTEBOOK_PAGES_MAX) {
            if log.pages.has(n * NOTEBOOK_PAGES_MAX + p) {
                pages.push(format!("{}.{page}", nb.key));
            }
        }
    }
    for k in &prior.pages {
        if page_bit(db, k).is_none() && !pages.contains(k) {
            pages.push(k.clone());
        }
    }
    out.pages = pages;
}

/// Builds the room's [`ZoneStateRecord`] from a stored [`ZoneStateDto`] (P23). A key this
/// build does not know, or that is no longer world-scoped, is skipped.
pub(crate) fn zone_state_record(dto: &ZoneStateDto, db: &ContentDb) -> ZoneStateRecord {
    let mut world = WorldState::default();
    for (n, id) in world_flag_ids(db).enumerate() {
        if db
            .flags
            .get(id)
            .is_some_and(|d| dto.world_flags.contains(&d.key))
        {
            world.flags |= 1 << n;
        }
    }
    for (n, id) in world_counter_ids(db).enumerate() {
        if let Some(&(value, period)) = db
            .counters
            .get(id)
            .and_then(|d| dto.world_counters.get(&d.key))
        {
            world.counters[n] = value;
            world.periods[n] = period;
        }
    }
    ZoneStateRecord {
        epoch: dto.epoch,
        owner_house: dto.owner_house,
        war_score: dto.war_score,
        flags: dto.flags,
        world,
    }
}

/// Builds the stored [`ZoneStateDto`] from the room's [`ZoneStateRecord`] (P23).
pub(crate) fn zone_state_dto(
    zone_key: &str,
    realm: u16,
    state: &ZoneStateRecord,
    seq: u64,
    db: &ContentDb,
) -> ZoneStateDto {
    let world_flags = world_flag_ids(db)
        .enumerate()
        .filter(|(n, _)| state.world.flags & (1 << n) != 0)
        .filter_map(|(_, id)| db.flags.get(id).map(|d| d.key.clone()))
        .collect();
    let world_counters = world_counter_ids(db)
        .enumerate()
        .filter(|(n, _)| state.world.counters[*n] > 0)
        .filter_map(|(n, id)| {
            let value = (state.world.counters[n], state.world.periods[n]);
            db.counters.get(id).map(|d| (d.key.clone(), value))
        })
        .collect();
    ZoneStateDto {
        zone_key: zone_key.to_owned(),
        realm,
        epoch: state.epoch,
        seq,
        owner_house: state.owner_house,
        war_score: state.war_score,
        flags: state.flags,
        world_flags,
        world_counters,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use rb_sim_content::Content;
    use rb_sim_content::world::CounterReset;

    use super::*;

    fn content() -> Content {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        Content::decode(&std::fs::read(path).expect("run `pnpm generate` first")).unwrap()
    }

    /// A daily counter and a title survive the journey record (P23): the same day it reads
    /// back, after 00:00 UTC it reads 0. Keys this build does not know are kept (M5).
    #[test]
    fn counters_and_titles_survive_a_save_and_the_daily_reset() {
        const DAY_MS: u64 = 86_400_000;
        let content = content();
        let db = &content.db;
        let kit = db.counters.find("mottram_kit_today").unwrap();
        // The board's daily xp limit (`progression.json`) rides in the same record.
        let board = db.progression.repeat_xp.board.unwrap();
        let paid = board.counter.index();
        let title = db.titles.find("errand_runner").unwrap();
        let noon = 20_005 * DAY_MS + DAY_MS / 2;
        let mut log = QuestLog::new();
        log.counter_add(kit, 1, CounterReset::Daily, 1, noon);
        log.counter_add(paid, 5, CounterReset::Daily, board.per_day, noon);
        log.titles.set(title);

        let mut prior = JourneyDto::default();
        prior.counters.insert("a_later_counter".into(), (4, 7));
        prior.titles.push("a_later_title".into());
        let mut saved = JourneyDto::default();
        write_journey(&log, &prior, &mut saved, db);
        assert_eq!(saved.counters["a_later_counter"], (4, 7));
        assert_eq!(saved.titles, ["errand_runner", "a_later_title"]);

        assert_eq!(saved.counters["board_xp_today"].0, board.per_day);
        let (value, period) = saved.counters["mottram_kit_today"];
        let mut loaded = QuestLog::new();
        loaded.counters[kit] = value;
        loaded.counter_period[kit] = period;
        assert_eq!(loaded.counter(kit, CounterReset::Daily, noon), 1);
        let next_day = 20_006 * DAY_MS;
        assert_eq!(loaded.counter(kit, CounterReset::Daily, next_day - 1), 1);
        assert_eq!(loaded.counter(kit, CounterReset::Daily, next_day), 0);
    }

    /// Torn pages (issue #195) go to the journey by `<notebook>.<page>` key and load back into
    /// the same bits; a page this build does not know is kept (M5).
    #[test]
    fn torn_pages_survive_a_save_round_trip() {
        let content = content();
        let db = &content.db;
        let nb = db.notebooks.get(1).unwrap();
        let mut log = QuestLog::new();
        log.pages.set(NOTEBOOK_PAGES_MAX);
        log.pages.set(NOTEBOOK_PAGES_MAX + 3);
        let mut prior = JourneyDto::default();
        prior.pages.push("a_later_notebook.p1".into());
        let mut saved = JourneyDto::default();
        write_journey(&log, &prior, &mut saved, db);
        assert_eq!(
            saved.pages,
            [
                format!("{}.{}", nb.key, nb.pages[0]),
                format!("{}.{}", nb.key, nb.pages[3]),
                "a_later_notebook.p1".to_string(),
            ]
        );
        // Through JSON and back into a fresh log.
        let json = serde_json::to_string(&saved).unwrap();
        let back: JourneyDto = serde_json::from_str(&json).unwrap();
        assert_eq!(back.pages, saved.pages);
        let mut loaded = QuestLog::new();
        for k in &back.pages {
            if let Some(bit) = page_bit(db, k) {
                loaded.pages.set(bit);
            }
        }
        assert_eq!(loaded.pages, log.pages);
        // An old save without the field reads as no pages.
        let old: JourneyDto = serde_json::from_str("{}").unwrap();
        assert!(old.pages.is_empty());
    }

    /// World flags and counters go to the zone state by key and come back (§5.4); character
    /// flags and counters never do.
    #[test]
    fn the_zone_state_keeps_world_flags_and_counters_by_key() {
        let content = content();
        let db = &content.db;
        let wall = db.flags.find("wall_held").unwrap();
        let spills = db.counters.find("open_spills").unwrap();
        let wall_bit = world_flag_ids(db).position(|i| i == wall).unwrap();
        let spill_slot = world_counter_ids(db).position(|i| i == spills).unwrap();
        let mut record = ZoneStateRecord {
            epoch: 3,
            ..ZoneStateRecord::default()
        };
        record.world.flags = 1 << wall_bit;
        record.world.counters[spill_slot] = 9;

        let dto = zone_state_dto("ow:0:-1", 0, &record, 2, db);
        assert_eq!(dto.world_flags, ["wall_held"]);
        assert_eq!(
            dto.world_counters.keys().collect::<Vec<_>>(),
            ["open_spills"]
        );
        assert_eq!(zone_state_record(&dto, db), record);

        // A key from another build, or a character flag, is not loaded.
        let mut other = dto.clone();
        other.world_flags = vec!["gone".into(), "met_the_clerk".into()];
        assert_eq!(zone_state_record(&other, db).world.flags, 0);
    }

    #[test]
    fn the_ink_of_a_flood_survives_a_save() {
        let db = &content().db;
        let mut log = QuestLog::new();
        let write = |log: &QuestLog, prior: &JourneyDto| {
            let mut out = prior.clone();
            write_journey(log, prior, &mut out, db);
            out
        };
        assert_eq!(write(&log, &JourneyDto::default()).ink_flood, None);
        log.ink = InkPurse {
            run: 28_807_215,
            ink: 75,
            opened: 0b101,
        };
        let saved = write(&log, &JourneyDto::default());
        assert_eq!(
            saved.ink_flood,
            Some(InkFloodDto {
                start_min: 28_807_215,
                ink: 75,
                opened: 0b101,
            })
        );
        // The flood ended: nothing is kept.
        log.ink = InkPurse::EMPTY;
        assert_eq!(write(&log, &saved).ink_flood, None);
    }

    /// A nemesis is saved by content key and loads back the same (§14.10); one whose monster
    /// this build does not know is kept for a build that does (M5).
    #[test]
    fn nemeses_survive_a_save() {
        let content = content();
        let db = &content.db;
        let mut log = QuestLog::new();
        log.nemeses[0] = Nemesis {
            monster: db.monsters.find("bristlehog").unwrap() as u16,
            level: 14,
            affixes: [2, 0, 5, 0],
            affix_len: 3,
            first: 3,
            second: 6,
            zone: db.zones.find("hearthmere").unwrap() as u16,
            until_ms: 1_800_000_000_000,
            kills: 2,
        };
        let later = NemesisDto {
            monster: "a_later_monster".into(),
            zone: "hearthmere".into(),
            ..NemesisDto::default()
        };
        let prior = JourneyDto {
            nemeses: vec![later.clone()],
            ..JourneyDto::default()
        };
        let mut saved = JourneyDto::default();
        write_journey(&log, &prior, &mut saved, db);
        assert_eq!(saved.nemeses.len(), 2);
        assert_eq!(saved.nemeses[0].monster, "bristlehog");
        assert_eq!(saved.nemeses[0].zone, "hearthmere");
        assert_eq!(saved.nemeses[0].affixes.len(), 3);
        assert_eq!(saved.nemeses[1], later);
        assert_eq!(nemesis_of(&saved.nemeses[0], db), Some(log.nemeses[0]));
        assert_eq!(nemesis_of(&later, db), None);
        let mut none = JourneyDto::default();
        write_journey(&QuestLog::new(), &JourneyDto::default(), &mut none, db);
        assert!(none.nemeses.is_empty());
    }
}
