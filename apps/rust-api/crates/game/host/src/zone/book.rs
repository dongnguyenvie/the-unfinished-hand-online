//! The achievements and the collection book of a character (`journey.book`, mmo.md §12.8)
//! between its saved form (content keys) and the sim's (row ids).

use rb_game_ticket::mmo::{BookDto, JourneyDto, ZoneKey};
use rb_sim_content::world::MAX_ACHIEVEMENTS;
use rb_sim_content::{ContentDb, Keyed, Table};
use rb_sim_world::zone::systems::book::{
    BookLog, MAX_BOOK_CHAPTERS, MAX_BOOK_MONSTERS, MAX_BOOK_UNIQUES, UNIQUE_PAGE_BIT_BASE,
};

/// The saved names of the unique pages, in the order of their bits.
const UNIQUE_PAGES: [&str; 3] = ["uniques.quarter", "uniques.half", "uniques.all"];

fn row<T: Keyed>(table: &Table<T>, key: &str, most: usize) -> Option<usize> {
    table.find(key).filter(|&i| i < most)
}

fn page_bit(db: &ContentDb, key: &str) -> Option<u8> {
    (UNIQUE_PAGES.iter().position(|k| *k == key))
        .map(|i| UNIQUE_PAGE_BIT_BASE + i as u8)
        .or_else(|| row(&db.chapters, key, MAX_BOOK_CHAPTERS).map(|i| i as u8))
}

/// The book of a loaded character that enters `zone_key`.
pub(crate) fn book_of(j: &JourneyDto, zone_key: Option<&str>, db: &ContentDb) -> BookLog {
    let mut log = BookLog::new();
    let overworld = |k: &&str| matches!(ZoneKey::parse(k), Some(ZoneKey::Overworld { .. }));
    let seen = j.zones.keys().map(String::as_str);
    let here = zone_key.filter(|k| !j.zones.contains_key(*k));
    log.zones_visited = seen.chain(here).filter(overworld).count() as u16;
    let Some(b) = &j.book else {
        return log;
    };
    for (key, &n) in &b.kills {
        if let Some(i) = row(&db.monsters, key, MAX_BOOK_MONSTERS) {
            log.kills[i] = n;
        }
    }
    for i in (b.uniques.iter()).filter_map(|k| row(&db.uniques, k, MAX_BOOK_UNIQUES)) {
        log.set_unique(i);
    }
    for i in (b.achievements.iter()).filter_map(|k| row(&db.achievements, k, MAX_ACHIEVEMENTS)) {
        log.set_achievement(i);
    }
    for bit in b.pages.iter().filter_map(|k| page_bit(db, k)) {
        log.set_page(bit);
    }
    log.boss_kills = b.bosses;
    log.duel_wins = b.duels;
    log.nemesis_kills = b.nemeses;
    log.max_upgrade = b.upgrade;
    log.rift_best = b.rift;
    log
}

/// The keys of `table` that `has`, then those of `prior` this build does not know.
fn keys<T: Keyed>(
    table: &Table<T>,
    most: usize,
    has: impl Fn(usize) -> bool,
    prior: &[String],
) -> Vec<String> {
    let mine = (table.rows().iter().take(most).enumerate())
        .filter(|(i, _)| has(*i))
        .map(|(_, r)| r.key().to_owned());
    let kept = (prior.iter())
        .filter(|k| row(table, k, most).is_none())
        .cloned();
    mine.chain(kept).collect()
}

/// `journey.book` of a save; `None` for a character that collected nothing yet.
pub(crate) fn book_dto(log: &BookLog, prior: Option<&BookDto>, db: &ContentDb) -> Option<BookDto> {
    let none = BookDto::default();
    let prior = prior.unwrap_or(&none);
    let mut kills: std::collections::BTreeMap<String, u16> = (prior.kills.iter())
        .filter(|(k, _)| row(&db.monsters, k, MAX_BOOK_MONSTERS).is_none())
        .map(|(k, n)| (k.clone(), *n))
        .collect();
    for (m, &n) in db.monsters.rows().iter().zip(&log.kills) {
        if n > 0 {
            kills.insert(m.key.clone(), n);
        }
    }
    let mut pages = keys(
        &db.chapters,
        MAX_BOOK_CHAPTERS,
        |i| log.has_page(i as u8),
        &[],
    );
    for (i, key) in UNIQUE_PAGES.iter().enumerate() {
        if log.has_page(UNIQUE_PAGE_BIT_BASE + i as u8) {
            pages.push((*key).to_owned());
        }
    }
    pages.extend(
        (prior.pages.iter())
            .filter(|k| page_bit(db, k).is_none())
            .cloned(),
    );
    let out = BookDto {
        kills,
        uniques: keys(
            &db.uniques,
            MAX_BOOK_UNIQUES,
            |i| log.has_unique(i),
            &prior.uniques,
        ),
        achievements: keys(
            &db.achievements,
            MAX_ACHIEVEMENTS,
            |i| log.has_achievement(i),
            &prior.achievements,
        ),
        pages,
        bosses: log.boss_kills,
        duels: log.duel_wins,
        nemeses: log.nemesis_kills,
        upgrade: log.max_upgrade,
        rift: log.rift_best,
    };
    (out != none).then_some(out)
}
