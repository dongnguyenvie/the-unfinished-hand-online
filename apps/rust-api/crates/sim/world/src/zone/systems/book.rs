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
//!   title and/or small gold reward. Derived goals (level, quests done, titles held, zones
//!   visited, rift depth, item upgrade) sync at login with at most one toast.

use rb_sim_content::ContentDb;
use rb_sim_content::ids::{MonsterId, UniqueId};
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
    /// Avatar reached a milestone this tick and should trigger a priority save.
    pub(crate) priority: Vec<bool>,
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
    /// Re-entrancy guard while `check_achievements` runs (e.g. `grant_title` -> `on_progress`).
    checking: bool,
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
            db.titles.find("col_uniques_half").map_or(NONE, |t| t as u16),
            db.titles.find("col_uniques_all").map_or(NONE, |t| t as u16),
        ];

        Self {
            logs: vec![BookLog::new(); avatars],
            priority: vec![false; avatars],
            boss_monsters,
            chapter_masks,
            chapter_titles,
            unique_titles,
            unique_total: db.uniques.len().min(MAX_BOOK_UNIQUES) as u16,
            chapter_count: chapter_count as u8,
            checking: false,
        }
    }

    #[inline]
    pub(crate) fn is_boss_monster(&self, monster_idx: usize) -> bool {
        monster_idx < MAX_BOOK_MONSTERS
            && (self.boss_monsters[monster_idx / 64] & (1u64 << (monster_idx % 64))) != 0
    }
}

/// Clears per-tick priority flags at the start of a tick.
pub(crate) fn begin(w: &mut ZoneWorld) {
    w.book.priority.fill(false);
}

/// Resets an avatar's book slot when it leaves.
pub(crate) fn clear(w: &mut ZoneWorld, a: usize) {
    if a < w.book.logs.len() {
        w.book.logs[a] = BookLog::new();
        w.book.priority[a] = false;
    }
}

/// Restores `book` for avatar `a` and evaluates derived goals (level, quests done, titles held,
/// zones visited, rift depth, max upgrade) with at most one toast.
pub(crate) fn restore(w: &mut ZoneWorld, a: usize, book: &BookLog) {
    if a >= w.book.logs.len() || pvp::wanderer(w, a) {
        return;
    }
    w.book.logs[a] = *book;
    sync_derived(w, a);
}

/// Syncs derived stats on login and awards newly reached achievements with at most one toast.
pub(crate) fn sync_derived(w: &mut ZoneWorld, a: usize) {
    if a >= w.book.logs.len() || !w.avatars.used[a] || pvp::wanderer(w, a) {
        return;
    }
    let keystone = w.quests.logs[a].keystone;
    let mut best_up = w.book.logs[a].max_upgrade;
    for (_, item) in w.avatars.sheet[a].inventory.equipment.iter() {
        if item.upgrade > best_up {
            best_up = item.upgrade;
        }
    }
    for item in w.avatars.sheet[a].inventory.bag.iter().flatten() {
        if item.upgrade > best_up {
            best_up = item.upgrade;
        }
    }
    let log = &mut w.book.logs[a];
    if keystone > log.rift_best {
        log.rift_best = keystone;
        log.version = log.version.wrapping_add(1);
    }
    if best_up > log.max_upgrade {
        log.max_upgrade = best_up;
        log.version = log.version.wrapping_add(1);
    }
    check_pages(w, a);
    check_achievements(w, a, true);
}

/// Avatar `a` earned kill credit for monster `def` (same credit as kill quests, party included).
pub(crate) fn on_kill(w: &mut ZoneWorld, a: usize, def: MonsterId, is_boss_kill: bool) {
    if a >= w.book.logs.len() || !w.avatars.used[a] || pvp::wanderer(w, a) {
        return;
    }
    let idx = def.index();
    let mut milestone = false;
    if idx < MAX_BOOK_MONSTERS {
        let is_boss = w.book.is_boss_monster(idx);
        let prev = w.book.logs[a].kills[idx];
        let next = prev.saturating_add(1);
        w.book.logs[a].kills[idx] = next;
        if BookLog::kill_step(next, is_boss) > BookLog::kill_step(prev, is_boss) {
            milestone = true;
        }
    }
    if is_boss_kill {
        w.book.logs[a].boss_kills = w.book.logs[a].boss_kills.saturating_add(1);
        milestone = true;
    }
    w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
    if milestone {
        w.book.priority[a] = true;
    }
    check_pages(w, a);
    check_achievements(w, a, false);
}

/// Avatar `a` took a unique item for the first time.
pub(crate) fn on_unique(w: &mut ZoneWorld, a: usize, unique: UniqueId) {
    if a >= w.book.logs.len() || !w.avatars.used[a] || pvp::wanderer(w, a) {
        return;
    }
    if !w.book.logs[a].set_unique(unique.index()) {
        return;
    }
    w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
    w.book.priority[a] = true;
    check_pages(w, a);
    check_achievements(w, a, false);
}

/// `winner` beat `loser` in a duel; bots on either side change nothing.
pub(crate) fn on_duel(w: &mut ZoneWorld, winner: usize, loser: usize) {
    if winner >= w.book.logs.len()
        || !w.avatars.used[winner]
        || pvp::wanderer(w, winner)
        || pvp::wanderer(w, loser)
    {
        return;
    }
    w.book.logs[winner].duel_wins = w.book.logs[winner].duel_wins.saturating_add(1);
    w.book.logs[winner].version = w.book.logs[winner].version.wrapping_add(1);
    check_achievements(w, winner, false);
}

/// Avatar `a` cleared a rift at `depth`.
pub(crate) fn on_rift(w: &mut ZoneWorld, a: usize, depth: u8) {
    if a >= w.book.logs.len() || !w.avatars.used[a] || pvp::wanderer(w, a) {
        return;
    }
    if depth > w.book.logs[a].rift_best {
        w.book.logs[a].rift_best = depth;
        w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
        w.book.priority[a] = true;
    }
    check_achievements(w, a, false);
}

/// Avatar `a` defeated one of their nemeses.
pub(crate) fn on_nemesis(w: &mut ZoneWorld, a: usize) {
    if a >= w.book.logs.len() || !w.avatars.used[a] || pvp::wanderer(w, a) {
        return;
    }
    w.book.logs[a].nemesis_kills = w.book.logs[a].nemesis_kills.saturating_add(1);
    w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
    w.book.priority[a] = true;
    check_achievements(w, a, false);
}

/// Avatar `a` upgraded an item to `+level`.
pub(crate) fn on_upgrade(w: &mut ZoneWorld, a: usize, level: u8) {
    if a >= w.book.logs.len() || !w.avatars.used[a] || pvp::wanderer(w, a) {
        return;
    }
    if level > w.book.logs[a].max_upgrade {
        w.book.logs[a].max_upgrade = level;
        w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
    }
    check_achievements(w, a, false);
}

/// Re-checks achievements after level up, quest completion, or title grant.
pub(crate) fn on_progress(w: &mut ZoneWorld, a: usize) {
    if a >= w.book.logs.len() || !w.avatars.used[a] || pvp::wanderer(w, a) {
        return;
    }
    check_achievements(w, a, false);
}

/// Checks chapter monster pages (all monsters met) and unique milestones (25% / 50% / 100%).
fn check_pages(w: &mut ZoneWorld, a: usize) {
    let ch_count = usize::from(w.book.chapter_count);
    // Build met bitset from kills[0..MAX_BOOK_MONSTERS] on the stack (no allocation).
    let mut met = [0u64; 2];
    for i in 0..MAX_BOOK_MONSTERS {
        if w.book.logs[a].kills[i] > 0 {
            met[i / 64] |= 1u64 << (i % 64);
        }
    }
    for c in 0..ch_count {
        let mask = w.book.chapter_masks[c];
        if (mask[0] == 0 && mask[1] == 0) || w.book.logs[a].has_page(c as u8) {
            continue;
        }
        if (met[0] & mask[0]) == mask[0] && (met[1] & mask[1]) == mask[1] {
            w.book.logs[a].set_page(c as u8);
            w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
            w.book.priority[a] = true;
            let title = w.book.chapter_titles[c];
            if title != NONE {
                quests::grant_title(w, a, title);
            }
        }
    }

    let total = u32::from(w.book.unique_total);
    if total > 0 {
        let found = w.book.logs[a].unique_count();
        let thresholds = [total.div_ceil(4), total.div_ceil(2), total];
        for (k, &need) in thresholds.iter().enumerate() {
            let bit = UNIQUE_PAGE_BIT_BASE + k as u8;
            if found >= need && w.book.logs[a].set_page(bit) {
                w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
                w.book.priority[a] = true;
                let title = w.book.unique_titles[k];
                if title != NONE {
                    quests::grant_title(w, a, title);
                }
            }
        }
    }
}

/// Evaluates all achievements for avatar `a`. When `batch_toast` is true (login sync), emits at
/// most one `quest_code::ACHIEVEMENT` note even if multiple achievements complete at once.
fn check_achievements(w: &mut ZoneWorld, a: usize, batch_toast: bool) {
    if w.book.checking {
        return;
    }
    w.book.checking = true;
    let n = w.db.achievements.len().min(MAX_ACHIEVEMENTS);
    let mut toasted = false;
    loop {
        let mut gained_any = false;
        for i in 0..n {
            if w.book.logs[a].has_achievement(i) {
                continue;
            }
            let Some(def) = w.db.achievements.get(i) else {
                continue;
            };
            let cur = progress_of(w, a, def.goal.kind);
            if cur < def.goal.target {
                continue;
            }
            w.book.logs[a].set_achievement(i);
            w.book.logs[a].version = w.book.logs[a].version.wrapping_add(1);
            w.book.priority[a] = true;
            gained_any = true;

            if def.gold > 0 {
                let g = vendors::goods_mut(w, a);
                let before = g.gold;
                g.gold = g.gold.saturating_add(def.gold);
                let got = i64::from(g.gold - before);
                economy::note(w, a, GoldReason::Quest, got);
            }
            if let Some(title) = def.title {
                quests::grant_title(w, a, title.0);
            }
            if !batch_toast || !toasted {
                toasted = true;
                quests::note(w, a as u16, quest_code::ACHIEVEMENT, i as u16, 0, def.gold);
            }
        }
        if !gained_any {
            break;
        }
    }
    w.book.checking = false;
}

/// Current progress value for `kind` on avatar `a`.
pub(crate) fn progress_of(w: &ZoneWorld, a: usize, kind: AchievementGoalKind) -> u32 {
    let log = &w.book.logs[a];
    match kind {
        AchievementGoalKind::Level => u32::from(w.avatars.sheet[a].level),
        AchievementGoalKind::QuestsDone => w.quests.logs[a].done.count(),
        AchievementGoalKind::TitlesHeld => w.quests.logs[a].titles.count(),
        AchievementGoalKind::MonstersKilled => {
            log.kills.iter().map(|&k| u32::from(k)).sum()
        }
        AchievementGoalKind::BossesKilled => u32::from(log.boss_kills),
        AchievementGoalKind::DuelsWon => u32::from(log.duel_wins),
        AchievementGoalKind::RiftDepth => u32::from(log.rift_best.max(w.quests.logs[a].keystone)),
        AchievementGoalKind::NemesesBeaten => u32::from(log.nemesis_kills),
        AchievementGoalKind::UpgradeLevel => u32::from(log.max_upgrade),
        AchievementGoalKind::ZonesVisited => u32::from(log.zones_visited),
        AchievementGoalKind::UniquesFound => log.unique_count(),
        AchievementGoalKind::MonstersMet => {
            log.kills.iter().filter(|&&k| k > 0).count() as u32
        }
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
        let before_events = w.events().len();
        w.set_book(a as u16, &saved);

        let book = w.book(a as u16);
        // Level 5, 15, 40 + Quests 3, 15 + Zones 5 -> at least 6 achievements earned at once.
        assert!(book.achievements.count_ones() >= 6);
        let gold_after_first = w.goods(a as u16).unwrap().gold;
        assert!(gold_after_first > gold_before, "gold rewarded");

        let ach_toasts = w.events()[before_events..]
            .iter()
            .filter(|e| e.kind == ZoneEventKind::Quest && e.value == quest_code::ACHIEVEMENT)
            .count();
        assert_eq!(ach_toasts, 1, "at most one toast on derived login sync");

        // Re-restoring the saved book (simulating save + reload / zone change) never pays twice.
        let mid_events = w.events().len();
        w.set_book(a as u16, &book);
        assert_eq!(
            w.goods(a as u16).unwrap().gold,
            gold_after_first,
            "gold never paid twice"
        );
        let second_toasts = w.events()[mid_events..]
            .iter()
            .filter(|e| e.kind == ZoneEventKind::Quest && e.value == quest_code::ACHIEVEMENT)
            .count();
        assert_eq!(second_toasts, 0, "no repeat toast after reload");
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
