//! Journey marks, lands, boons, and waystone attunements.

use rb_game_ticket::mmo::{self, ZoneKey, ZoneMarksDto};
use rb_sim_content::ContentDb;
use rb_sim_content::ids::BoonId;
use rb_sim_world::zone::NONE;
use rb_sim_world::zone::systems::discover::{BITS, Bitset, BoonState, Journey};
use rb_sim_world::zone::systems::zones::zone_bit;
use rb_sim_world::zone::terrain::biomes::BIOMES;

fn bits(set: &[u16], out: &mut Bitset) {
    for &i in set {
        out.set(usize::from(i));
    }
}

fn list(set: &Bitset) -> Vec<u16> {
    (0..BITS)
        .filter(|&i| set.has(i))
        .map(|i| i as u16)
        .collect()
}

pub(super) fn journey_of(j: &mmo::JourneyDto, zone_key: Option<&str>, db: &ContentDb) -> Journey {
    let mut out = Journey::new();
    if let Some(m) = zone_key.and_then(|k| j.zones.get(k)) {
        bits(&m.sites, &mut out.sites);
        bits(&m.finds, &mut out.finds);
        bits(&m.known_sites, &mut out.known_sites);
        bits(&m.known_finds, &mut out.known_finds);
        out.attuned = m.attuned.unwrap_or(NONE);
    }
    for land in &j.lands {
        if let Some(i) = BIOMES.iter().position(|b| b.key == land) {
            out.lands |= 1 << i;
        }
    }
    out.boon = j.boon.as_ref().and_then(|b| {
        Some(BoonState {
            id: BoonId(db.boons.find(&b.id)? as u16),
            left: b.left as f32,
        })
    });
    out
}

pub(super) fn marks_of(j: &Journey) -> ZoneMarksDto {
    ZoneMarksDto {
        sites: list(&j.sites),
        finds: list(&j.finds),
        known_sites: list(&j.known_sites),
        known_finds: list(&j.known_finds),
        attuned: (j.attuned != NONE).then_some(j.attuned),
    }
}

/// Bit [`zone_bit`] of every overworld zone where the character attuned a waystone (§5.4).
pub(super) fn ways_of(j: &mmo::JourneyDto) -> u64 {
    let mut ways = 0;
    for (key, marks) in &j.zones {
        if marks.attuned.is_none() {
            continue;
        }
        if let Some(ZoneKey::Overworld { zx, zz }) = ZoneKey::parse(key)
            && let Some(bit) = zone_bit(zx, zz)
        {
            ways |= 1 << bit;
        }
    }
    ways
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::BTreeMap;

    use super::super::test_support::{ZONE, character, db, ticket};
    use super::super::{record_of, save_of};

    /// Quest rows, the done list, flags and PK points load into the quest log; an unchanged log
    /// writes no rows; a ready quest and a new turn-in come back as rows (P15).
    #[test]
    fn the_quest_log_round_trips() {
        use rb_game_ticket::mmo::{QuestDto, QuestState};
        use rb_sim_world::zone::systems::quests::SlotState;
        let keys: Vec<String> = db().quests.rows().iter().map(|q| q.key.clone()).collect();
        let (q0, q1, q2) = (keys[0].clone(), keys[1].clone(), keys[2].clone());
        let mut c = character();
        c.quests = vec![QuestDto {
            quest: q0.clone(),
            state: QuestState::Active,
            stage: 0,
            counters: vec![1, 0, 0, 0],
            completions: 0,
            available_unix_ms: None,
        }];
        c.done_quests = vec![q1.clone()];
        c.state.flags = vec![0b101];
        c.state.pk_points = 7;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let log = &rec.quests;
        let id0 = db().quests.find(&q0).unwrap() as u16;
        assert_eq!(log.slots[0].quest, id0);
        assert_eq!(log.slots[0].counters[0], 1);
        assert!(log.done.has(db().quests.find(&q1).unwrap()));
        assert!(log.flags.has(0) && !log.flags.has(1) && log.flags.has(2));
        assert_eq!(log.pk_points, 7);
        assert_ne!(log.seed, 0, "seeded from the character id");

        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert!(save.quests.is_empty(), "nothing changed: {:?}", save.quests);
        assert_eq!(save.state.flags, c.state.flags);
        assert_eq!(save.state.pk_points, 7);

        let mut rec2 = rec;
        rec2.quests.slots[0].state = SlotState::Ready;
        rec2.quests.done.set(db().quests.find(&q2).unwrap());
        rec2.quests.flags.set(1);
        let save = save_of(&c, &rec2, &ticket(2), db(), 0, Some(ZONE), None);
        assert!(save.quests.iter().any(|r| r.quest == q0
            && r.state == QuestState::Active
            && r.stage & crate::zone::quests::READY_BIT != 0));
        // The API stores `stage` in a `smallint` and rejects the whole save otherwise.
        assert!(save.quests.iter().all(|r| r.stage <= i16::MAX as u16));
        // The row loads back as a ready quest (a zone change reads the saved rows).
        let mut c2 = c.clone();
        c2.quests.clone_from(&save.quests);
        let back = record_of(&c2, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(back.quests.slots[0].state, SlotState::Ready);
        assert!(
            save.quests
                .iter()
                .any(|r| r.quest == q2 && r.state == QuestState::Done)
        );
        assert_eq!(save.state.flags, vec![0b111]);

        // Loaded again: still ready.
        let mut again = c.clone();
        again.quests = save.quests.clone();
        let rec3 = record_of(&again, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec3.quests.slots[0].state, SlotState::Ready);
    }

    /// The collection book (§12.8) is saved by content key and comes back as it was; keys this
    /// build does not know stay, and a character from before it starts empty.
    #[test]
    fn the_collection_book_round_trips() {
        use rb_game_ticket::mmo::BookDto;
        let mut c = character();
        c.state.journey.book = None;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let zones = rec.book.zones_visited;
        assert!(zones >= 1, "the zone it enters counts");
        assert!(rec.book.kills.iter().all(|n| *n == 0));
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.journey.book, None, "nothing collected");

        c.state.journey.book = Some(BookDto {
            kills: BTreeMap::from([("inkblot".into(), 25), ("gone_beast".into(), 7)]),
            uniques: vec!["hearthkeeper".into(), "gone_ring".into()],
            achievements: vec!["wet_ink".into(), "gone_deed".into()],
            pages: vec![
                "first_term".into(),
                "uniques.quarter".into(),
                "gone_page".into(),
            ],
            bosses: 4,
            duels: 3,
            nemeses: 2,
            upgrade: 9,
            rift: 12,
        });
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let inkblot = db().monsters.find("inkblot").unwrap();
        assert_eq!(rec.book.kills[inkblot], 25);
        assert!(
            rec.book
                .has_achievement(db().achievements.find("wet_ink").unwrap())
        );
        assert!(
            rec.book
                .has_unique(db().uniques.find("hearthkeeper").unwrap())
        );
        assert_eq!(rec.book.pages.count_ones(), 2);
        let save = save_of(&c, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.journey.book, c.state.journey.book);

        // Another zone: the one left is in the save, the one entered counts too.
        let mut moved = c.clone();
        moved.state.journey = save.state.journey;
        let there = record_of(&moved, db(), 0, Some("ow:3:3")).unwrap();
        assert_eq!(there.book.zones_visited, rec.book.zones_visited + 1);
        assert_eq!(there.book.achievements, rec.book.achievements);
    }
}
