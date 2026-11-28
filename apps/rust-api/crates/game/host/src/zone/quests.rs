//! `CharacterDto` quest rows, done list, flags and PK points ⇄ the sim's `QuestLog` (P15,
//! mmo.md §4.3, §12.3). Quests and flags are keyed by content key in saves (M5): an unknown key
//! (content moved on) is skipped.
//!
//! What `QuestDto` has no field for rides in its existing ones: a quest waiting at its turn-in
//! NPC has bit 15 of `stage` set ([`READY_BIT`]); `counters` holds the 4 objective counters, then
//! a bounty's fill (target, site, need, xp and gold as 16-bit halves) and the chosen branch;
//! an active quest's `available_unix_ms` is its fail time.

use std::collections::BTreeSet;

use rb_game_ticket::mmo::{CharacterDto, QuestDto, QuestState};
use rb_sim_content::ContentDb;
use rb_sim_content::quests::MAX_FLAGS;
use rb_sim_world::zone::NONE;
use rb_sim_world::zone::systems::quests::{Fill, QUEST_SLOTS, QuestLog, QuestSlot, SlotState};

/// `QuestDto.stage` bit of a quest every stage of which is done (it waits for its turn-in).
pub(crate) const READY_BIT: u16 = 0x8000;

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
    log.pk_points = st.pk_points;
    log.realm = c.realm;
    log.world_tier = st.world_tier;
    let id = super::convert::parse_id(&c.character_id).unwrap_or([0; 16]);
    log.seed = u64::from_le_bytes([id[0], id[1], id[2], id[3], id[4], id[5], id[6], id[7]]);
    log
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
