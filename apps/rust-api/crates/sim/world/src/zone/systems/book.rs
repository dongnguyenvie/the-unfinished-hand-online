//! Achievements and collection book per character (`docs/specs/mmo.md` §12.9).
//!
//! Fixed-size, `Copy`, zero-allocation in ticks. The room saves it inside `JourneyDto::book` by
//! content key (no DB migration). Bots (wanderers and Scrapers) keep no book.
//!
//! - **Monsters:** kills per monster def id; steps are 1 / 25 / 200 (bosses: 1 / 5 / 20). Meeting
//!   every monster of a chapter's zones grants that chapter's collection title (`col_<chapter>`).
//! - **Rare finds:** unique items ticked when first taken; 25%, 50%, and 100% of all uniques
//!   grant `col_uniques_quarter`, `col_uniques_half`, `col_uniques_all`.
//! - **Achievements:** data-driven (`content/achievements.json`), granted at most once with a
//!   title and/or small gold reward. What a character already did (level, quests done, titles
//!   held, zones visited, uniques and upgraded items it carries) counts [`SYNC_S`] after it
//!   joined. Whatever one check reaches is told with one toast.

use rb_sim_content::ContentDb;
use rb_sim_content::ids::{MonsterId, TitleId, UniqueId};
use rb_sim_content::world::{AchievementGoalKind, MAX_ACHIEVEMENTS};

use crate::zone::state::NONE;
use crate::zone::systems::economy::GoldReason;
use crate::zone::systems::quests::quest_code;
use crate::zone::systems::{economy, pvp, quests, vendors};
use crate::zone::world::ZoneWorld;

/// Most monster kinds tracked in [`BookLog::kills`].
pub const MAX_BOOK_MONSTERS: usize = 128;
/// Most unique items tracked in [`BookLog::uniques`] (2 × 64 bits).
pub const MAX_BOOK_UNIQUES: usize = 128;
/// Most chapters tracked in [`BookLog::pages`] (bits 0..8).
pub const MAX_BOOK_CHAPTERS: usize = 8;

/// Monster kill steps: met, known, mastered.
pub const MONSTER_STEPS: [u16; 3] = [1, 25, 200];
/// Boss kill steps: met, known, mastered.
pub const BOSS_STEPS: [u16; 3] = [1, 5, 20];

/// Seconds between a join and the check of what the character already did: the client is in the
/// zone by then and sees the toast.
const SYNC_S: u32 = 3;

/// Bits 8..11 of [`BookLog::pages`] for unique collection milestones (25%, 50%, 100%).
pub const UNIQUE_PAGE_BIT_BASE: u8 = 8;

/// Per-character collection book and achievement completion state. Fixed-size and `Copy`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BookLog {
    /// Kills per `MonsterId` row (capped at `u16::MAX`).
    pub kills: [u16; MAX_BOOK_MONSTERS],
    /// Bit `i`: `UniqueId(i)` was taken by this character at least once.
    pub uniques: [u64; 2],
    /// Bit `i`: achievement `i` (`content/achievements.json`) was completed and rewarded once.
    pub achievements: u64,
    /// Bits `0..8`: chapter `c` monster page rewarded; bits `8..11`: 25%/50%/100% uniques rewarded.
    pub pages: u16,
    /// World or lair bosses killed with credit.
    pub boss_kills: u16,
    /// Real-player duels won (bots excluded).
    pub duel_wins: u16,
    /// Nemeses slain with credit.
    pub nemesis_kills: u16,
    /// Highest item upgrade level reached (`+N`).
    pub max_upgrade: u8,
    /// Highest rift depth cleared.
    pub rift_best: u8,
    /// Distinct zones visited (derived from `journey.zones` on load).
    pub zones_visited: u16,
    /// Bumped on every change.
    pub version: u32,
}

impl Default for BookLog {
    fn default() -> Self {
        Self::new()
    }
}

impl BookLog {
    pub const fn new() -> Self {
        Self {
            kills: [0; MAX_BOOK_MONSTERS],
            uniques: [0; 2],
            achievements: 0,
            pages: 0,
            boss_kills: 0,
            duel_wins: 0,
            nemesis_kills: 0,
            max_upgrade: 0,
            rift_best: 0,
            zones_visited: 0,
            version: 0,
        }
    }

    #[inline]
    pub fn has_unique(&self, idx: usize) -> bool {
        idx < MAX_BOOK_UNIQUES && (self.uniques[idx / 64] & (1u64 << (idx % 64))) != 0
    }

    #[inline]
    pub fn set_unique(&mut self, idx: usize) -> bool {
        if idx >= MAX_BOOK_UNIQUES {
            return false;
        }
        let bit = 1u64 << (idx % 64);
        if self.uniques[idx / 64] & bit != 0 {
            return false;
        }
        self.uniques[idx / 64] |= bit;
        true
    }

    #[inline]
    pub fn unique_count(&self) -> u32 {
        self.uniques[0].count_ones() + self.uniques[1].count_ones()
    }

    #[inline]
    pub fn has_achievement(&self, idx: usize) -> bool {
        idx < MAX_ACHIEVEMENTS && (self.achievements & (1u64 << idx)) != 0
    }

    #[inline]
    pub fn set_achievement(&mut self, idx: usize) -> bool {
        if idx >= MAX_ACHIEVEMENTS {
            return false;
        }
        let bit = 1u64 << idx;
        if self.achievements & bit != 0 {
            return false;
        }
        self.achievements |= bit;
        true
    }

    #[inline]
    pub fn has_page(&self, bit: u8) -> bool {
        bit < 16 && (self.pages & (1u16 << bit)) != 0
    }

    #[inline]
    pub fn set_page(&mut self, bit: u8) -> bool {
        if bit >= 16 {
            return false;
        }
        let mask = 1u16 << bit;
        if self.pages & mask != 0 {
            return false;
        }
        self.pages |= mask;
        true
    }

    /// Kill count step (0..=3): 0 none, 1 met, 2 known, 3 mastered.
    #[inline]
    pub fn kill_step(count: u16, is_boss: bool) -> u8 {
        let steps = if is_boss { BOSS_STEPS } else { MONSTER_STEPS };
        if count >= steps[2] {
            3
        } else if count >= steps[1] {
            2
        } else if count >= steps[0] {
            1
        } else {
            0
        }
    }
}

/// Precomputed content lookup tables + per-avatar book state. Allocates only in `new`.
#[derive(Clone, Debug)]
pub(crate) struct BookState {
    pub(crate) logs: Vec<BookLog>,
    /// Ticks until the check that follows a join (0: none waits).
    sync_in: Vec<u32>,
    /// Bit `m`: monster `m` is a boss (`content/bosses.json`).
    boss_monsters: [u64; 2],
    /// Bit `m`: monster `m` spawns in chapter `c`'s zones.
    chapter_masks: [[u64; 2]; MAX_BOOK_CHAPTERS],
    /// Title id for completing chapter `c`'s monster page (`NONE` if none).
    chapter_titles: [u16; MAX_BOOK_CHAPTERS],
    /// Title ids for 25%, 50%, and 100% unique collection (`NONE` if none).
    unique_titles: [u16; 3],
    unique_total: u16,
    chapter_count: u8,
}

impl BookState {
    pub(crate) fn new(db: &ContentDb, avatars: usize) -> Self {
        let mut boss_monsters = [0u64; 2];
        for b in db.bosses.rows() {
            let idx = b.monster.index();
            if idx < MAX_BOOK_MONSTERS {
                boss_monsters[idx / 64] |= 1u64 << (idx % 64);
            }
        }

        let mut chapter_masks = [[0u64; 2]; MAX_BOOK_CHAPTERS];
        let mut chapter_titles = [NONE; MAX_BOOK_CHAPTERS];
        let chapter_count = db.chapters.len().min(MAX_BOOK_CHAPTERS);
        for ch_idx in 0..chapter_count {
            for sp in db.spots.rows() {
                if db
                    .zones
                    .get(sp.zone.index())
                    .is_some_and(|z| z.chapter.is_some_and(|c| c.index() == ch_idx))
                {
                    for p in &sp.pack {
                        let m = p.monster.index();
                        if m < MAX_BOOK_MONSTERS {
                            chapter_masks[ch_idx][m / 64] |= 1u64 << (m % 64);
                        }
                    }
                }
            }
            if let Some(ch) = db.chapters.get(ch_idx) {
                let mut key = String::with_capacity(4 + ch.key.len());
                key.push_str("col_");
                key.push_str(&ch.key);
                if let Some(t) = db.titles.find(&key) {
                    chapter_titles[ch_idx] = t as u16;
                }
            }
        }

        let unique_titles = [
            db.titles
                .find("col_uniques_quarter")
                .map_or(NONE, |t| t as u16),
            db.titles
                .find("col_uniques_half")
                .map_or(NONE, |t| t as u16),
            db.titles.find("col_uniques_all").map_or(NONE, |t| t as u16),
        ];

        Self {
            logs: vec![BookLog::new(); avatars],
            sync_in: vec![0; avatars],
            boss_monsters,
            chapter_masks,
            chapter_titles,
            unique_titles,
            unique_total: db.uniques.len().min(MAX_BOOK_UNIQUES) as u16,
            chapter_count: chapter_count as u8,
        }
    }

    #[inline]
    pub(crate) fn is_boss_monster(&self, monster_idx: usize) -> bool {
        monster_idx < MAX_BOOK_MONSTERS
            && (self.boss_monsters[monster_idx / 64] & (1u64 << (monster_idx % 64))) != 0
    }
}

/// Runs the check that follows a join once its wait is over.
pub(crate) fn run(w: &mut ZoneWorld) {
    for a in 0..w.book.sync_in.len() {
        match w.book.sync_in[a] {
            0 => {}
            1 => {
                w.book.sync_in[a] = 0;
                sync_held(w, a);
            }
            _ => w.book.sync_in[a] -= 1,
        }
    }
}

/// An empty book for avatar slot `a`, which joins or leaves.
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if a < w.book.logs.len() {
        w.book.logs[a] = BookLog::new();
        w.book.sync_in[a] = 0;
    }
}

/// Restores the saved `book` of avatar `a` (after its quests, goods and PvP state).
pub(crate) fn restore(w: &mut ZoneWorld, a: usize, book: &BookLog) {
    if !keeps_book(w, a) {
        return;
    }
    w.book.logs[a] = *book;
    w.book.sync_in[a] = SYNC_S * u32::from(w.cfg.tick_hz.max(1));
}

/// A player's avatar: bots keep no book.
fn keeps_book(w: &ZoneWorld, a: usize) -> bool {
    a < w.book.logs.len() && w.avatars.used[a] && !pvp::wanderer(w, a)
}

/// Counts the uniques and upgraded items avatar `a` carries, then checks every goal.
fn sync_held(w: &mut ZoneWorld, a: usize) {
    if !keeps_book(w, a) {
        return;
    }
    let log = &mut w.book.logs[a];
    let before = (log.uniques, log.max_upgrade);
    let inv = &w.avatars.sheet[a].inventory;
    let worn = inv.equipment.iter().map(|(_, item)| item);
    for item in worn.chain(inv.bag.iter().flatten()) {
        log.max_upgrade = log.max_upgrade.max(item.upgrade);
        if let Some(u) = item.unique {
            log.set_unique(u.index());
        }
    }
    if (log.uniques, log.max_upgrade) != before {
        log.version = log.version.wrapping_add(1);
    }
    check(w, a);
}

/// Avatar `a` earned kill credit for monster `def` (same credit as kill quests, party included).
pub(crate) fn on_kill(w: &mut ZoneWorld, a: usize, def: MonsterId, is_boss_kill: bool) {
    if !keeps_book(w, a) {
        return;
    }
    let idx = def.index();
    let log = &mut w.book.logs[a];
    if let Some(n) = log.kills.get_mut(idx) {
        *n = n.saturating_add(1);
    }
    if is_boss_kill {
        log.boss_kills = log.boss_kills.saturating_add(1);
    }
    log.version = log.version.wrapping_add(1);
    check(w, a);
}

/// Avatar `a` took a unique item for the first time.
pub(crate) fn on_unique(w: &mut ZoneWorld, a: usize, unique: UniqueId) {
    if !keeps_book(w, a) {
        return;
    }
    if !w.book.logs[a].set_unique(unique.index()) {
        return;
    }
    w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
    check(w, a);
}

/// `winner` beat `loser` in a duel; bots on either side change nothing.
pub(crate) fn on_duel(w: &mut ZoneWorld, winner: usize, loser: usize) {
    if !keeps_book(w, winner) || pvp::wanderer(w, loser) {
        return;
    }
    w.book.logs[winner].duel_wins = w.book.logs[winner].duel_wins.saturating_add(1);
    w.book.logs[winner].version = w.book.logs[winner].version.wrapping_add(1);
    check(w, winner);
}

/// Avatar `a` cleared a rift at `depth`.
pub(crate) fn on_rift(w: &mut ZoneWorld, a: usize, depth: u8) {
    if !keeps_book(w, a) {
        return;
    }
    if depth > w.book.logs[a].rift_best {
        w.book.logs[a].rift_best = depth;
        w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
    }
    check(w, a);
}

/// Avatar `a` defeated one of their nemeses.
pub(crate) fn on_nemesis(w: &mut ZoneWorld, a: usize) {
    if !keeps_book(w, a) {
        return;
    }
    w.book.logs[a].nemesis_kills = w.book.logs[a].nemesis_kills.saturating_add(1);
    w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
    check(w, a);
}

/// Avatar `a` upgraded an item to `+level`.
pub(crate) fn on_upgrade(w: &mut ZoneWorld, a: usize, level: u8) {
    if !keeps_book(w, a) {
        return;
    }
    if level > w.book.logs[a].max_upgrade {
        w.book.logs[a].max_upgrade = level;
        w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
    }
    check(w, a);
}

/// Re-checks achievements after level up, quest completion, or title grant.
pub(crate) fn on_progress(w: &mut ZoneWorld, a: usize) {
    if !keeps_book(w, a) {
        return;
    }
    check(w, a);
}

/// What one [`check`] gave: it is told with one note.
#[derive(Default)]
struct Gained {
    achievement: Option<(u16, u32)>,
    title: Option<u16>,
    n: u16,
}

/// Gives the reward of every page and achievement avatar `a` reached and did not have, once.
fn check(w: &mut ZoneWorld, a: usize) {
    if w.book.sync_in[a] > 0 {
        // The check that follows the join counts it with the rest.
        return;
    }
    let mut got = Gained::default();
    loop {
        let before = got.n;
        check_pages(w, a, &mut got);
        check_achievements(w, a, &mut got);
        // A title gained may reach a `titles_held` goal.
        if got.n == before {
            break;
        }
    }
    if got.n == 0 {
        return;
    }
    let log = &mut w.book.logs[a];
    log.version = log.version.wrapping_add(1);
    if let Some((row, gold)) = got.achievement {
        quests::note(w, a as u16, quest_code::ACHIEVEMENT, row, got.n - 1, gold);
    } else if let Some(title) = got.title {
        quests::note(w, a as u16, quest_code::TITLE, NONE, 0, u32::from(title));
    }
}

/// Adds title `t` to the log without a note of its own. False when the character had it.
fn give_title(w: &mut ZoneWorld, a: usize, t: u16) -> bool {
    let log = &mut w.quests.logs[a];
    if t == NONE || log.titles.has(usize::from(t)) {
        return false;
    }
    log.titles.set(usize::from(t));
    log.version = log.version.wrapping_add(1);
    true
}

/// The chapters' monster pages (all met) and the unique pages (a quarter, half, all).
fn check_pages(w: &mut ZoneWorld, a: usize, got: &mut Gained) {
    let mut met = [0u64; 2];
    for (i, _) in (w.book.logs[a].kills.iter().enumerate()).filter(|(_, n)| **n > 0) {
        met[i / 64] |= 1u64 << (i % 64);
    }
    let mut page = |w: &mut ZoneWorld, bit: u8, title: u16| {
        if w.book.logs[a].set_page(bit) {
            got.n += 1;
            if give_title(w, a, title) {
                got.title.get_or_insert(title);
            }
        }
    };
    for c in 0..usize::from(w.book.chapter_count) {
        let mask = w.book.chapter_masks[c];
        if mask != [0; 2] && met[0] & mask[0] == mask[0] && met[1] & mask[1] == mask[1] {
            let title = w.book.chapter_titles[c];
            page(w, c as u8, title);
        }
    }
    let total = u32::from(w.book.unique_total);
    let found = w.book.logs[a].unique_count();
    let needs = [total.div_ceil(4), total.div_ceil(2), total];
    for (k, need) in needs.into_iter().enumerate() {
        if total > 0 && found >= need {
            let title = w.book.unique_titles[k];
            page(w, UNIQUE_PAGE_BIT_BASE + k as u8, title);
        }
    }
}

/// The achievements of `content/achievements.json`.
fn check_achievements(w: &mut ZoneWorld, a: usize, got: &mut Gained) {
    let db = w.db;
    for (i, def) in db.achievements.rows().iter().enumerate() {
        if w.book.logs[a].has_achievement(i)
            || progress_of(w, a, def.goal.kind) < def.goal.target
            || !w.book.logs[a].set_achievement(i)
        {
            continue;
        }
        got.n += 1;
        got.achievement.get_or_insert((i as u16, def.gold));
        if def.gold > 0 {
            let g = vendors::goods_mut(w, a);
            let before = g.gold;
            g.gold = g.gold.saturating_add(def.gold);
            let paid = i64::from(g.gold - before);
            economy::note(w, a, GoldReason::Quest, paid);
        }
        give_title(w, a, def.title.map_or(NONE, |TitleId(t)| t));
    }
}

/// Current progress value for `kind` on avatar `a`.
pub(crate) fn progress_of(w: &ZoneWorld, a: usize, kind: AchievementGoalKind) -> u32 {
    let log = &w.book.logs[a];
    match kind {
        AchievementGoalKind::Level => u32::from(w.avatars.sheet[a].level),
        AchievementGoalKind::QuestsDone => w.quests.logs[a].done.count(),
        AchievementGoalKind::TitlesHeld => w.quests.logs[a].titles.count(),
        AchievementGoalKind::MonstersKilled => log.kills.iter().map(|&k| u32::from(k)).sum(),
        AchievementGoalKind::BossesKilled => u32::from(log.boss_kills),
        AchievementGoalKind::DuelsWon => u32::from(log.duel_wins),
        AchievementGoalKind::RiftDepth => u32::from(log.rift_best),
        AchievementGoalKind::NemesesBeaten => u32::from(log.nemesis_kills),
        AchievementGoalKind::UpgradeLevel => u32::from(log.max_upgrade),
        AchievementGoalKind::ZonesVisited => u32::from(log.zones_visited),
        AchievementGoalKind::UniquesFound => log.unique_count(),
        AchievementGoalKind::MonstersMet => log.kills.iter().filter(|&&k| k > 0).count() as u32,
        AchievementGoalKind::MonstersMastered => {
            let mut mastered = 0u32;
            for (idx, &k) in log.kills.iter().enumerate() {
                if BookLog::kill_step(k, w.book.is_boss_monster(idx)) >= 3 {
                    mastered += 1;
                }
            }
            mastered
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use rb_sim_content::common::MonsterRank;
    use rb_sim_content::ids::{ClassId, MonsterId, UniqueId};
    use rb_sim_content::{Content, ContentDb};
    use rb_sim_rng::Pcg32;

    use super::*;
    use crate::rpg::build::CharacterSheet;
    use crate::zone::systems::combat;
    use crate::zone::systems::pvp::PvpRestore;
    use crate::zone::systems::quests::QuestLog;
    use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
    use crate::zone::world::{ZoneConfig, ZoneEventKind};

    static CONTENT: LazyLock<Content> = LazyLock::new(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path).expect("content/gen/content.bin missing");
        Content::decode(&bytes).expect("valid content.bin")
    });

    static TERRAIN: LazyLock<ZoneTerrain> =
        LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));

    fn db() -> &'static ContentDb {
        &CONTENT.db
    }

    fn sheet(level: u8) -> CharacterSheet {
        let mut rng = Pcg32::new(7, 1);
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db(), ClassId(0), &mut rng, &mut uid);
        s.level = level;
        s
    }

    fn make_world(levels: &[(u8, bool, u16)]) -> (ZoneWorld, Vec<usize>) {
        let mut w = ZoneWorld::new(
            ZoneConfig {
                spawning: false,
                ..ZoneConfig::overworld(19)
            },
            db(),
            TERRAIN.clone(),
        )
        .expect("zone world");
        let mut ids = Vec::new();
        for (i, &(lvl, bot, party)) in levels.iter().enumerate() {
            let slot = w
                .join_avatar(&sheet(lvl), 10.0 + i as f32 * 2.0, 10.0)
                .expect("avatar slot");
            w.set_pvp(
                slot,
                &PvpRestore {
                    key: 100 + i as u64,
                    wanderer: bot,
                    ..PvpRestore::default()
                },
            );
            if party != 0 {
                w.set_party(slot, party);
            }
            ids.push(slot as usize);
        }
        (w, ids)
    }

    #[test]
    fn kill_count_steps_for_normal_and_boss_monsters() {
        assert_eq!(BookLog::kill_step(0, false), 0);
        assert_eq!(BookLog::kill_step(1, false), 1);
        assert_eq!(BookLog::kill_step(24, false), 1);
        assert_eq!(BookLog::kill_step(25, false), 2);
        assert_eq!(BookLog::kill_step(199, false), 2);
        assert_eq!(BookLog::kill_step(200, false), 3);

        assert_eq!(BookLog::kill_step(0, true), 0);
        assert_eq!(BookLog::kill_step(1, true), 1);
        assert_eq!(BookLog::kill_step(4, true), 1);
        assert_eq!(BookLog::kill_step(5, true), 2);
        assert_eq!(BookLog::kill_step(19, true), 2);
        assert_eq!(BookLog::kill_step(20, true), 3);
    }

    #[test]
    fn party_kill_credit_updates_nearby_party_member_and_excludes_bots() {
        // 0: real in party 7, 1: real nearby in party 7, 2: bot in party 7
        let (mut w, ids) = make_world(&[(10, false, 7), (10, false, 7), (10, true, 7)]);
        let def = MonsterId(0);
        let r = w
            .spawn_monster(def, MonsterRank::Normal, 10, 11.0, 10.0)
            .expect("monster");
        let m = usize::from(r.slot);
        // Only avatar 0 hits the monster; avatar 1 is in the same party nearby.
        w.monsters.threat[m].add(ids[0] as u16, 100.0);
        w.monsters.threat[m].credit(ids[0] as u16);
        combat::slay(&mut w, m, Some(ids[0] as u16));

        assert_eq!(w.book(ids[0] as u16).kills[0], 1, "killer gets credit");
        assert_eq!(
            w.book(ids[1] as u16).kills[0],
            1,
            "nearby party member gets credit"
        );
        assert_eq!(w.book(ids[2] as u16).kills[0], 0, "bot keeps no book");
    }

    #[test]
    fn derived_achievements_sync_at_login_with_at_most_one_toast_and_reward_once() {
        let (mut w, ids) = make_world(&[(45, false, 0)]);
        let a = ids[0];
        let mut qlog = QuestLog::new();
        for q in 0..20 {
            qlog.done.set(q);
        }
        w.set_quests(a as u16, &qlog);
        let gold_before = w.goods(a as u16).unwrap().gold;

        let mut saved = BookLog::new();
        saved.zones_visited = 10;
        w.set_book(a as u16, &saved);
        let toasts = |w: &mut ZoneWorld| -> usize {
            (0..=SYNC_S * u32::from(w.config().tick_hz))
                .map(|_| {
                    w.tick();
                    w.events()
                        .iter()
                        .filter(|e| {
                            e.kind == ZoneEventKind::Quest
                                && (e.value == quest_code::ACHIEVEMENT
                                    || e.value == quest_code::TITLE)
                        })
                        .count()
                })
                .sum()
        };
        let shown = toasts(&mut w);

        let book = w.book(a as u16);
        // Level 5, 15, 40 + Quests 3, 15 + Zones 5 -> at least 6 achievements earned at once.
        assert!(book.achievements.count_ones() >= 6);
        let gold_after_first = w.goods(a as u16).unwrap().gold;
        assert!(gold_after_first > gold_before, "gold rewarded");

        assert_eq!(shown, 1, "one toast for everything, titles included");

        // The saved book and quest log in another world (a reload or a zone change): nothing is
        // paid, given or told again.
        let goods = *w.goods(a as u16).unwrap();
        let log = *w.quests(a as u16).unwrap();
        let (mut w2, ids2) = make_world(&[(45, false, 0)]);
        let b = ids2[0];
        w2.set_goods(b as u16, &goods);
        w2.set_quests(b as u16, &log);
        w2.set_book(b as u16, &book);
        assert_eq!(toasts(&mut w2), 0, "no repeat toast after a reload");
        assert_eq!(w2.goods(b as u16).unwrap().gold, gold_after_first);
        assert_eq!(w2.book(b as u16), book);
    }

    #[test]
    fn unique_collection_milestones_award_titles_once() {
        let (mut w, ids) = make_world(&[(25, false, 0)]);
        let a = ids[0];
        let quarter = db().uniques.len().div_ceil(4);
        for i in 0..quarter {
            on_unique(&mut w, a, UniqueId(i as u16));
        }
        let t_q = db()
            .titles
            .find("col_uniques_quarter")
            .expect("quarter title");
        assert!(
            w.quests(a as u16).unwrap().titles.has(t_q),
            "quarter unique title granted"
        );
        // Taking the same unique again is a no-op.
        let v_before = w.book(a as u16).version;
        on_unique(&mut w, a, UniqueId(0));
        assert_eq!(w.book(a as u16).version, v_before);
    }
}
