//! Server news gating, duel streaks and machine payloads (mmo.md §11.1). Side runtime only.
//!
//! Each accepted record becomes a `ChatChannel::World` line tagged with [`NEWS_TAG`] whose text
//! holds only content keys and numbers (never prose); the client turns it into a translated line.
//!
//! - **Duel streaks** live in node memory keyed by character id, so a zone change on the same node
//!   keeps the streak; a restart or a move to another node resets it. Every 5th consecutive win
//!   against a real player (5, 10, 15, ...) publishes; any loss to a real player resets the
//!   loser's streak to 0.
//! - **Per-player limit**: at most one line of each [`NewsKind`] per character every
//!   [`PLAYER_WINDOW_MS`] (5 minutes).
//! - **Node burst cap**: at most [`NODE_BURST`] lines per [`NODE_WINDOW_MS`] (1 minute) across the
//!   node, so a simultaneous burst cannot flood World chat.

use std::collections::{HashMap, VecDeque};

use rb_game_room::zone::NewsNotice;
use rb_sim_content::ContentDb;
use rb_sim_content::common::Rarity;
use rb_sim_world::zone::systems::news::{NO_ID, NewsKind};

/// Minimum time between two news lines of the same kind for the same player (5 minutes).
pub const PLAYER_WINDOW_MS: u64 = 5 * 60 * 1_000;
/// Sliding window for the node-wide burst cap (1 minute).
pub const NODE_WINDOW_MS: u64 = 60 * 1_000;
/// Maximum news lines this node publishes within [`NODE_WINDOW_MS`].
pub const NODE_BURST: usize = 6;
/// Announce every N consecutive real-player duel wins (5, 10, 15, ...).
pub const DUEL_STEP: u32 = 5;

const PRUNE_AT: usize = 1_024;

#[derive(Default)]
pub(crate) struct NewsGate {
    duel_streaks: HashMap<[u8; 16], u32>,
    player_last: HashMap<([u8; 16], u8), u64>,
    node_recent: VecDeque<u64>,
}

impl NewsGate {
    /// Applies duel streak state, checks per-player and node-wide limits, and formats the machine
    /// payload (`boss|...`, `rare|...`, `duel|...`). Returns `None` when nothing should publish.
    pub(crate) fn accept(
        &mut self,
        content: &ContentDb,
        notice: &NewsNotice,
        now_ms: u64,
    ) -> Option<String> {
        let streak = if notice.kind == NewsKind::Duel {
            self.duel_streaks.remove(&notice.other_id);
            let s = self.duel_streaks.entry(notice.character_id).or_insert(0);
            *s = s.saturating_add(1);
            let cur = *s;
            if cur == 0 || !cur.is_multiple_of(DUEL_STEP) {
                return None;
            }
            cur
        } else {
            0
        };

        let key = (notice.character_id, notice.kind as u8);
        if let Some(&last) = self.player_last.get(&key)
            && now_ms.saturating_sub(last) < PLAYER_WINDOW_MS
        {
            return None;
        }

        while let Some(&front) = self.node_recent.front() {
            if now_ms.saturating_sub(front) >= NODE_WINDOW_MS {
                self.node_recent.pop_front();
            } else {
                break;
            }
        }
        if self.node_recent.len() >= NODE_BURST {
            return None;
        }

        let payload = format_payload(content, notice, streak)?;

        if self.player_last.len() >= PRUNE_AT {
            self.player_last
                .retain(|_, last| now_ms.saturating_sub(*last) < PLAYER_WINDOW_MS);
        }
        self.player_last.insert(key, now_ms);
        self.node_recent.push_back(now_ms);
        Some(payload)
    }
}

fn format_payload(content: &ContentDb, notice: &NewsNotice, streak: u32) -> Option<String> {
    match notice.kind {
        NewsKind::Boss => {
            let monster = content.monsters.get(notice.a as usize)?;
            Some(format!("boss|{}|{}", monster.key, notice.b))
        }
        NewsKind::Rare => {
            let rarity = if notice.a == Rarity::Legendary as u32 {
                "legendary"
            } else if notice.a == Rarity::Unique as u32 {
                "unique"
            } else {
                return None;
            };
            let unique = if notice.b != NO_ID {
                content.uniques.get(notice.b as usize)?.key.as_str()
            } else {
                ""
            };
            let base_idx = (notice.c >> 16) as usize;
            let aspect_idx = (notice.c & 0xFFFF) as usize;
            let base = content.item_bases.get(base_idx)?.key.as_str();
            let aspect = if aspect_idx != NO_ID as usize {
                content
                    .aspects
                    .get(aspect_idx)
                    .map_or("", |a| a.key.as_str())
            } else {
                ""
            };
            Some(format!("rare|{rarity}|{unique}|{base}|{aspect}"))
        }
        NewsKind::Duel => Some(format!("duel|{streak}")),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use rb_sim_content::Content;

    use super::*;

    static CONTENT: LazyLock<Content> = LazyLock::new(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path).expect("content/gen/content.bin missing");
        Content::decode(&bytes).expect("valid content.bin")
    });

    fn db() -> &'static ContentDb {
        &CONTENT.db
    }

    fn cid(n: u8) -> [u8; 16] {
        [n; 16]
    }

    #[test]
    fn formats_boss_and_rare_payloads() {
        let mut gate = NewsGate::default();
        let boss = NewsNotice {
            kind: NewsKind::Boss,
            character_id: cid(1),
            other_id: [0; 16],
            a: 0,
            b: 3,
            c: 0,
        };
        let p = gate.accept(db(), &boss, 10_000).expect("boss payload");
        assert_eq!(p, format!("boss|{}|3", db().monsters.rows()[0].key));

        let rare_leg = NewsNotice {
            kind: NewsKind::Rare,
            character_id: cid(1),
            other_id: [0; 16],
            a: Rarity::Legendary as u32,
            b: NO_ID,
            c: 0,
        };
        let p2 = gate.accept(db(), &rare_leg, 10_000).expect("legendary");
        assert_eq!(
            p2,
            format!(
                "rare|legendary||{}|{}",
                db().item_bases.rows()[0].key,
                db().aspects.rows()[0].key
            )
        );

        let rare_uniq = NewsNotice {
            kind: NewsKind::Rare,
            character_id: cid(2),
            other_id: [0; 16],
            a: Rarity::Unique as u32,
            b: 0,
            c: NO_ID,
        };
        let p3 = gate.accept(db(), &rare_uniq, 10_000).expect("unique");
        assert_eq!(
            p3,
            format!(
                "rare|unique|{}|{}|",
                db().uniques.rows()[0].key,
                db().item_bases.rows()[0].key
            )
        );
    }

    #[test]
    fn duel_streak_emits_on_multiples_of_five_and_resets_on_loss() {
        let mut gate = NewsGate::default();
        let mut t = 1_000_000;
        let duel = |w: u8, l: u8| NewsNotice {
            kind: NewsKind::Duel,
            character_id: cid(w),
            other_id: cid(l),
            a: 0,
            b: 0,
            c: 0,
        };

        for _ in 0..4 {
            assert!(gate.accept(db(), &duel(1, 2), t).is_none());
            t += 1_000;
        }
        assert_eq!(gate.accept(db(), &duel(1, 2), t).as_deref(), Some("duel|5"));

        // Advance past per-player window so 10-streak can announce.
        t += PLAYER_WINDOW_MS;
        for _ in 0..4 {
            assert!(gate.accept(db(), &duel(1, 2), t).is_none());
            t += 1_000;
        }
        assert_eq!(
            gate.accept(db(), &duel(1, 2), t).as_deref(),
            Some("duel|10")
        );

        // A loss ends player 1's streak.
        t += PLAYER_WINDOW_MS;
        assert!(gate.accept(db(), &duel(2, 1), t).is_none());
        t += 1_000;
        for _ in 0..4 {
            assert!(gate.accept(db(), &duel(1, 2), t).is_none());
            t += 1_000;
        }
        assert_eq!(
            gate.accept(db(), &duel(1, 2), t).as_deref(),
            Some("duel|5"),
            "streak restarted from 0 after a loss"
        );
    }

    #[test]
    fn enforces_per_player_window_and_node_burst_cap() {
        let mut gate = NewsGate::default();
        let boss_for = |c: u8| NewsNotice {
            kind: NewsKind::Boss,
            character_id: cid(c),
            other_id: [0; 16],
            a: 0,
            b: 0,
            c: 0,
        };
        let rare_for = |c: u8| NewsNotice {
            kind: NewsKind::Rare,
            character_id: cid(c),
            other_id: [0; 16],
            a: Rarity::Legendary as u32,
            b: NO_ID,
            c: NO_ID,
        };

        // Per-player per-kind 5-minute limit.
        assert!(gate.accept(db(), &boss_for(1), 10_000).is_some());
        assert!(
            gate.accept(db(), &boss_for(1), 10_000 + PLAYER_WINDOW_MS - 1)
                .is_none()
        );
        // Different kind for the same player is allowed.
        assert!(gate.accept(db(), &rare_for(1), 11_000).is_some());
        // Same kind allowed again once 5 minutes have elapsed.
        assert!(
            gate.accept(db(), &boss_for(1), 10_000 + PLAYER_WINDOW_MS)
                .is_some()
        );

        // Node-wide burst cap across distinct players.
        let mut gate2 = NewsGate::default();
        for i in 0..NODE_BURST {
            assert!(
                gate2
                    .accept(db(), &boss_for(i as u8 + 10), 50_000)
                    .is_some(),
                "slot {i} within burst"
            );
        }
        assert!(
            gate2
                .accept(db(), &boss_for(99), 50_000 + NODE_WINDOW_MS - 1)
                .is_none(),
            "burst cap blocks extra news"
        );
        assert!(
            gate2
                .accept(db(), &boss_for(99), 50_000 + NODE_WINDOW_MS)
                .is_some(),
            "burst cap opens after window"
        );
    }
}
