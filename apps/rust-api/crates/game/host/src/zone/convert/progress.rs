//! Skill trees, branches, attributes, bars, loadouts, and offline progression (§13.1).

use std::collections::BTreeMap;

use rb_game_ticket::mmo::{BranchesDto, CharacterDto, EQUIP_SLOTS, LoadoutDto};
use rb_sim_content::ContentDb;
use rb_sim_content::ids::{BranchId, ClassId, SkillId};
use rb_sim_world::rpg::branch::Branches;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::EQUIP_SLOT_COUNT;
use rb_sim_world::rpg::stats::Attributes;
use rb_sim_world::rpg::tree::{BAR_SIZE, NodeSource, Tree, TreeAllocation};
use rb_sim_world::zone::ProgressState;
use rb_sim_world::zone::systems::progression::{self, LOADOUTS, Loadout};

const ATTRS: [&str; 4] = ["might", "grace", "vigor", "mind"];

/// The saved ranks hold more than the class's starting skills and the chosen branch's `basic` at
/// rank 1, so a refund gives
/// points back. Read from the keys: ranks of a skill the content no longer has count too.
pub(super) fn spent_beyond_start(
    db: &ContentDb,
    class: ClassId,
    basic: Option<SkillId>,
    ranks: &BTreeMap<String, u8>,
) -> bool {
    let start = db
        .classes
        .get(class.index())
        .map_or(&[][..], |c| c.start.as_slice());
    ranks.iter().any(|(key, &rank)| {
        let starts = start
            .iter()
            .chain(&basic)
            .any(|s| db.skills.get(s.index()).is_some_and(|d| d.key == *key));
        rank > u8::from(starts)
    })
}

/// Branches the content no longer has are no choice.
pub(super) fn branches_from(db: &ContentDb, d: Option<&BranchesDto>) -> Branches {
    let id = |key: &str| db.branches.find(key).map(|i| BranchId(i as u16));
    d.map_or_else(Branches::default, |d| Branches {
        main: id(&d.main),
        second: d.second.as_deref().and_then(id),
    })
}

pub(super) fn branches_dto(db: &ContentDb, b: Branches) -> Option<BranchesDto> {
    let key = |b: BranchId| db.branches.get(b.index()).map(|d| d.key.clone());
    Some(BranchesDto {
        main: key(b.main?)?,
        second: b.second.and_then(key),
    })
}

pub(super) fn tree_from(
    db: &ContentDb,
    def: &Tree,
    ranks: &BTreeMap<String, u8>,
) -> TreeAllocation {
    let mut tree = TreeAllocation::new();
    for (key, &rank) in ranks {
        if let Some(n) = def.find(db, key) {
            let max = def.get(n).map_or(0, |d| d.max);
            tree.set_rank(n, rank.min(max));
        }
    }
    tree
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

pub(super) fn ranks_of(db: &ContentDb, def: &Tree, alloc: &TreeAllocation) -> BTreeMap<String, u8> {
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

pub(super) fn attributes_from(map: &BTreeMap<String, u16>) -> Attributes {
    let attr = |k: &str| map.get(k).copied().unwrap_or(0);
    Attributes {
        might: attr(ATTRS[0]),
        grace: attr(ATTRS[1]),
        vigor: attr(ATTRS[2]),
        mind: attr(ATTRS[3]),
    }
}

/// Writes `a` over `map`; a zero is only written where the key already was.
pub(super) fn put_attributes(map: &mut BTreeMap<String, u16>, a: Attributes) {
    for (k, v) in ATTRS.into_iter().zip([a.might, a.grace, a.vigor, a.mind]) {
        if v > 0 || map.contains_key(k) {
            map.insert(k.to_owned(), v);
        }
    }
}

pub(super) fn bar_from(db: &ContentDb, keys: &[Option<String>]) -> [Option<SkillId>; BAR_SIZE] {
    let mut bar = [None; BAR_SIZE];
    for (slot, key) in bar.iter_mut().zip(keys) {
        *slot = key
            .as_deref()
            .and_then(|k| db.skills.find(k))
            .map(|i| SkillId(i as u16));
    }
    bar
}

pub(super) fn bar_keys(db: &ContentDb, bar: &[Option<SkillId>; BAR_SIZE]) -> Vec<Option<String>> {
    bar.iter()
        .map(|s| s.and_then(|s| db.skills.get(s.index()).map(|d| d.key.clone())))
        .collect()
}

/// A saved loadout; `None` for an empty slot.
fn loadout_from(db: &ContentDb, l: &LoadoutDto) -> Option<Loadout> {
    if l.bar.is_empty() {
        return None;
    }
    let mut gear = [0; EQUIP_SLOT_COUNT];
    for (slot, &uid) in gear.iter_mut().zip(&l.gear) {
        *slot = uid;
    }
    Some(Loadout {
        bar: bar_from(db, &l.bar),
        gear,
    })
}

pub(super) fn loadout_dto(db: &ContentDb, l: Option<&Loadout>) -> LoadoutDto {
    let Some(l) = l else {
        return LoadoutDto::default();
    };
    debug_assert_eq!(EQUIP_SLOTS.len(), EQUIP_SLOT_COUNT);
    LoadoutDto {
        bar: bar_keys(db, &l.bar),
        gear: l.gear.to_vec(),
    }
}

/// The progression state of a loaded character at `now_unix_ms`: the time since its last save
/// was spent offline and fills the rested pool (§13.1).
pub(super) fn progress_of(
    c: &CharacterDto,
    db: &ContentDb,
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
        *slot = loadout_from(db, l);
    }
    ProgressState {
        mastery_xp: st.mastery_xp,
        rested_xp: progression::rested_after(db, need, st.rested_xp, offline_ms),
        loadouts,
        meditation_day: st.rest.meditation_day,
        meditation_s: st.rest.meditation_s,
        account_max_level: u8::try_from(c.account_max_level).unwrap_or(u8::MAX),
        tree_refunded: st.journey.tree_refunded,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use rb_game_room::zone::{SaveReason, SaveTicket};
    use rb_game_ticket::mmo::{
        BondDto, CharacterStateDto, JourneyDto, LookDto, PetEntryDto, PetsDto, RestDto, TallyDto,
        tree_version,
    };
    use rb_sim_content::common::Attr;
    use rb_sim_world::rpg::tree::build_tree;

    use super::super::test_support::{ZONE, character, db, keys, ranks, ticket};
    use super::super::{record_of, save_of};
    use super::*;

    /// What progression changes survives a save and the next load, and the time in between
    /// fills the rested pool.
    #[test]
    fn progression_round_trips_and_rests_offline() {
        let db = db();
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
                gems: BTreeMap::new(),
                potions: 0,
                potion_tier: 0,
                companion: Default::default(),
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
            guild_house: None,
            reputation: 0,
            guild_rank: 0,
            mail: Vec::new(),
            market_open: 0,
            entry: None,
            announce_login: false,
            wanderer: false,
            scraper: false,
        };
        let saved_at = 1_000_000;
        let mut rec = record_of(&dto, db, saved_at, None).unwrap();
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
        // The loadout names an item the character owns (a save clears unowned uids).
        rec.sheet.inventory.bag[0] = Some(rb_sim_world::rpg::items::ItemInstance::new(
            42,
            rb_sim_content::ids::ItemBaseId(0),
            rb_sim_content::common::Rarity::Common,
            1,
        ));
        // Only the second slot is used.
        rec.progress.loadouts[1] = Some(Loadout {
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
            requires_seq: 0,
            trade: None,
            transfer: None,
        };
        let save = save_of(&dto, &rec, &ticket, db, saved_at, None, None);
        let mut next = dto.clone();
        next.state = save.state;
        next.items = save.items;
        let eight_hours = 8 * 3_600_000;
        let back = record_of(&next, db, saved_at + eight_hours, None).unwrap();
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

    /// A tree saved before the skills changed (`tree_version`, classes.md §2.5) comes back in
    /// full: the starting skills stay, the bar and the loadouts lose the rest, and the reason
    /// is kept for the skill panel. Only once.
    #[test]
    fn an_older_tree_is_refunded_once_and_free() {
        let mut c = character();
        assert_eq!(c.class, "warden");
        c.state.journey.tree_version = tree_version("warden") - 1;
        // `gash` is no longer a skill: its ranks count as spent all the same.
        c.state.skill_ranks = ranks(&[("strike", 3), ("cleave", 1), ("whirl", 2), ("gash", 1)]);
        c.state.bar = keys(&["gash", "cleave", "whirl"]);
        c.state.loadouts = vec![LoadoutDto {
            bar: keys(&["strike", "whirl", "cleave"]),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("strike", 1), ("cleave", 1)])
        );
        assert_eq!(save.state.bar, keys(&["strike", "cleave"]));
        assert_eq!(
            save.state.loadouts[0].bar,
            vec![
                Some("strike".to_owned()),
                None,
                Some("cleave".to_owned()),
                None,
                None,
                None
            ]
        );
        assert_eq!(save.state.gold, gold);
        assert_eq!(save.state.journey.tree_version, tree_version("warden"));
        assert!(save.state.journey.tree_refunded && rec.progress.tree_refunded);

        // Points spent after the refund stay, and the reason waits for them.
        let mut again = c.clone();
        again.items = save.items.clone();
        again.state = save.state.clone();
        again.state.skill_ranks.insert("strike".to_owned(), 2);
        let rec = record_of(&again, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&again, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("strike", 2), ("cleave", 1)])
        );
        assert!(save.state.journey.tree_refunded);
    }

    /// A character with nothing but its starting skills gets no refund and no reason line.
    #[test]
    fn an_untouched_tree_gets_no_refund_line() {
        let mut c = character();
        c.state.journey.tree_version = 0;
        c.state.skill_ranks = ranks(&[("strike", 1), ("cleave", 1)]);
        c.state.bar = keys(&["cleave", "strike"]);
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.bar, keys(&["cleave", "strike"]));
        assert!(!save.state.journey.tree_refunded);
        assert_eq!(save.state.journey.tree_version, tree_version("warden"));
    }

    /// A Warden of before its branches (issue 403), with ranks in what moved to a branch, what is gone
    /// and what stayed: every point comes back once, nothing of the old build is left on the bar or in
    /// a loadout, and its gold is its own. A class that did not change keeps its tree.
    #[test]
    fn an_old_warden_loads_with_its_points_back_and_a_legal_bar() {
        let old: &[(&str, u8)] = &[
            ("strike", 5),
            ("strike+", 1),
            ("strike:a", 1),
            ("cleave", 5),
            ("whirl", 5),
            ("reaping", 3),
            ("reaping:b", 1),
            ("ironhide", 1),
            ("leap", 1),
            ("earthsplitter", 3),
            ("laststand", 1),
            ("bloodletter", 3),
            ("openveins", 3),
            ("wrath", 1),
        ];
        let mut c = character();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(old);
        c.state.bar = keys(&[
            "strike",
            "cleave",
            "whirl",
            "reaping",
            "earthsplitter",
            "laststand",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let start = ranks(&[("strike", 1), ("cleave", 1)]);
        assert_eq!(save.state.skill_ranks, start);
        assert_eq!(save.state.bar, keys(&["strike", "cleave"]));
        assert_eq!(
            save.state.loadouts[0].bar,
            keys(&["strike", "cleave"]),
            "the loadout has no more"
        );
        assert_eq!(save.state.gold, gold);
        assert!(save.state.journey.tree_refunded);
        // All but the two starting points are free again.
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // It is loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("strike", 3), ("cleave", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);

        // A class that did not change keeps its tree.
        let mut other = character();
        other.class = "cyborg".into();
        other.state.level = 99;
        other.state.journey.tree_version = 6;
        other.state.skill_ranks = ranks(&[("pulselaser", 3), ("attentionbeam", 5)]);
        other.state.bar = keys(&["pulselaser", "attentionbeam"]);
        let rec = record_of(&other, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&other, &rec, &ticket(3), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, other.state.skill_ranks);
        assert_eq!(save.state.bar, other.state.bar);
        assert!(!save.state.journey.tree_refunded);
    }

    /// An Emberwright of before its branches (issue 403), with ranks in all three schools, a fork
    /// and the key that is gone: as the Warden's, every point comes back once.
    #[test]
    fn an_old_emberwright_loads_with_its_points_back_and_a_legal_bar() {
        let old: &[(&str, u8)] = &[
            ("spark", 5),
            ("spark+", 1),
            ("spark:a", 1),
            ("emberbolt", 5),
            ("frostshard", 3),
            ("chainlightning", 5),
            ("chainlightning:b", 1),
            ("flamewreath", 3),
            ("galestep", 1),
            ("inkfall", 2),
            ("firestorm", 3),
            ("overflow", 1),
        ];
        let mut c = character();
        c.class = "emberwright".into();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(old);
        c.state.bar = keys(&[
            "spark",
            "emberbolt",
            "chainlightning",
            "flamewreath",
            "inkfall",
            "firestorm",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let start = ranks(&[("spark", 1), ("emberbolt", 1)]);
        assert_eq!(save.state.skill_ranks, start);
        assert_eq!(save.state.bar, keys(&["spark", "emberbolt"]));
        assert_eq!(save.state.loadouts[0].bar, keys(&["spark", "emberbolt"]));
        assert_eq!(save.state.gold, gold);
        assert!(save.state.journey.tree_refunded);
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // It is loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("spark", 3), ("emberbolt", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);
    }

    /// A Strider of before its branches (issue 403), with ranks in what moved to each branch, a fork
    /// and a key that changed: as the Warden's, every point comes back once.
    #[test]
    fn an_old_strider_loads_with_its_points_back_and_a_legal_bar() {
        let old: &[(&str, u8)] = &[
            ("quickshot", 5),
            ("quickshot+", 1),
            ("twincut", 3),
            ("arrowfan", 5),
            ("arrowfan:a", 1),
            ("venomburst", 5),
            ("venomburst:b", 1),
            ("shadowfang", 3),
            ("tumble", 1),
            ("longdraw", 2),
            ("hundredarrows", 3),
            ("toxicology", 3),
            ("venomous", 1),
        ];
        let mut c = character();
        c.class = "strider".into();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(old);
        c.state.bar = keys(&[
            "quickshot",
            "arrowfan",
            "venomburst",
            "shadowfang",
            "longdraw",
            "hundredarrows",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let start = ranks(&[("quickshot", 1), ("arrowfan", 1)]);
        assert_eq!(save.state.skill_ranks, start);
        assert_eq!(save.state.bar, keys(&["quickshot", "arrowfan"]));
        assert_eq!(save.state.loadouts[0].bar, keys(&["quickshot", "arrowfan"]));
        assert_eq!(save.state.gold, gold);
        assert!(save.state.journey.tree_refunded);
        assert_eq!(save.state.journey.tree_version, tree_version("strider"));
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // It is loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("quickshot", 3), ("arrowfan", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);
    }

    /// A Glossator of before its branches (issue 403), with ranks in all three and a key passive:
    /// every point comes back once, and the bar and the loadout are left with the starting skills.
    #[test]
    fn an_old_glossator_loads_with_its_points_back_and_a_legal_bar() {
        let old: &[(&str, u8)] = &[
            ("inkflick", 5),
            ("inkflick+", 1),
            ("strikethrough", 5),
            ("strikethrough:a", 1),
            ("nibstroke", 5),
            ("nibstroke:b", 1),
            ("rubric", 3),
            ("circle", 3),
            ("redline", 3),
            ("write_word", 5),
            ("write_word:a", 1),
            ("read_aloud", 1),
            ("draft_sword", 3),
            ("closereading", 3),
            ("scholiast", 1),
        ];
        let mut c = character();
        c.class = "glossator".into();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(old);
        c.state.bar = keys(&[
            "nibstroke",
            "strikethrough",
            "circle",
            "redline",
            "write_word",
            "read_aloud",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let gold = c.state.gold;
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("inkflick", 1), ("strikethrough", 1)])
        );
        assert_eq!(save.state.bar, keys(&["inkflick", "strikethrough"]));
        // A loadout only loses what is gone: nothing takes the free slots.
        assert_eq!(
            save.state.loadouts[0].bar[1].as_deref(),
            Some("strikethrough")
        );
        assert_eq!(save.state.loadouts[0].bar.iter().flatten().count(), 1);
        assert_eq!(save.state.gold, gold);
        assert!(save.state.journey.tree_refunded);
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // Loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("inkflick", 3), ("strikethrough", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);
    }

    /// A Tamer of before its branches (issue 403): every point comes back once, the bar and the
    /// loadouts keep what is still learned, and the companions are the same animals with the same
    /// bonds, the third one too though the passive that gave it a place was refunded.
    #[test]
    fn an_old_tamer_keeps_its_companions_and_gets_its_points_back() {
        let mut c = character();
        c.class = "tamer".into();
        c.state.level = 60;
        c.state.journey.tree_version = 6;
        c.state.skill_ranks = ranks(&[
            ("lash", 5),
            ("sketch_mastiff", 5),
            ("sic", 3),
            ("sketch_finch", 5),
            ("sketch_beetle", 2),
            ("whipcrack", 5),
            ("pounce", 3),
            ("heel", 2),
            ("redraw", 1),
            ("sketch_moth", 3),
            ("great_sketch", 1),
            ("full_page", 1),
            ("pack_leader", 1),
        ]);
        c.state.bar = keys(&[
            "lash",
            "sketch_mastiff",
            "sketch_finch",
            "whipcrack",
            "pounce",
            "great_sketch",
        ]);
        c.state.loadouts = vec![LoadoutDto {
            bar: c.state.bar.clone(),
            gear: vec![0; EQUIP_SLOT_COUNT],
        }];
        let entry = |pet: &str, hp: f32| {
            Some(PetEntryDto {
                pet: pet.into(),
                hp,
                respawn_s: 0.0,
            })
        };
        let pets = PetsDto {
            roster: vec![
                entry("blotmastiff", 1.0),
                entry("quillfinch", 0.5),
                entry("hatchbeetle", 1.0),
            ],
            order: 1,
            bonds: [("hatchbeetle".to_owned(), BondDto { level: 9, xp: 4 })].into(),
            ..PetsDto::default()
        };
        c.state.journey.pets = Some(pets.clone());
        let rec = record_of(&c, db(), 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default(), "nothing is chosen");
        let save = save_of(&c, &rec, &ticket(1), db(), 0, Some(ZONE), None);
        let start = ranks(&[("lash", 1), ("sketch_mastiff", 1)]);
        assert_eq!(save.state.skill_ranks, start);
        assert_eq!(save.state.bar, keys(&["lash", "sketch_mastiff"]));
        assert_eq!(
            save.state.loadouts[0].bar,
            keys(&["lash", "sketch_mastiff"])
        );
        assert_eq!(save.state.journey.pets, Some(pets));
        assert!(save.state.journey.tree_refunded);
        assert_eq!(save.state.journey.tree_version, tree_version("tamer"));
        let free = progression::skill_points(&rec.sheet);
        let earned = rb_sim_world::rpg::tree::points_earned(60, rec.sheet.bonus_points);
        assert_eq!(u32::from(free) + 2, u32::from(earned));

        // It is loaded again as it was saved: nothing more comes back.
        let mut next = c.clone();
        next.state = save.state.clone();
        next.state.skill_ranks = ranks(&[("lash", 3), ("sketch_mastiff", 4)]);
        let rec = record_of(&next, db(), 0, Some(ZONE)).unwrap();
        let save = save_of(&next, &rec, &ticket(2), db(), 0, Some(ZONE), None);
        assert_eq!(save.state.skill_ranks, next.state.skill_ranks);
    }

    /// The chosen branches come back from a save by key; a save from before them chose none,
    /// and one branch the content has dropped is no choice.
    #[test]
    fn the_chosen_branches_round_trip_through_a_save() {
        let db = db();
        let mut c = character();
        c.state.level = 20;
        c.state.journey.tree_version = tree_version("warden");
        c.state.skill_ranks = ranks(&[("strike", 1), ("cleave", 1), ("reaping", 2)]);
        c.state.bar = keys(&["strike", "cleave", "reaping"]);

        // An old save: no field, no choice, and the first skill it learned stays.
        let old = serde_json::to_value(&c.state.journey).unwrap();
        assert!(old.get("branches").is_none());
        c.state.journey = serde_json::from_value(old).unwrap();
        let rec = record_of(&c, db, 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default());
        let save = save_of(&c, &rec, &ticket(1), db, 0, Some(ZONE), None);
        assert_eq!(save.state.journey.branches, None);
        assert_eq!(save.state.skill_ranks, c.state.skill_ranks);

        let chosen = |main: &str, second: Option<&str>| {
            Some(BranchesDto {
                main: main.to_owned(),
                second: second.map(str::to_owned),
            })
        };
        c.state.journey.branches = chosen("wall", Some("debt_ledger"));
        let json = serde_json::to_string(&c.state.journey).unwrap();
        c.state.journey = serde_json::from_str(&json).unwrap();
        let rec = record_of(&c, db, 0, Some(ZONE)).unwrap();
        let save = save_of(&c, &rec, &ticket(2), db, 0, Some(ZONE), None);
        assert_eq!(
            save.state.journey.branches,
            chosen("wall", Some("debt_ledger"))
        );
        // The free rank of the main branch's basic, on the attack slot.
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("bash", 1), ("strike", 1), ("cleave", 1), ("reaping", 2)])
        );
        assert_eq!(save.state.bar, keys(&["bash", "cleave", "reaping"]));

        // The refund of a class release keeps the choice, its basic and the lent slots' rules.
        let mut older = c.clone();
        older.state.journey.tree_version -= 1;
        let rec = record_of(&older, db, 0, Some(ZONE)).unwrap();
        let save = save_of(&older, &rec, &ticket(3), db, 0, Some(ZONE), None);
        assert_eq!(
            save.state.journey.branches,
            chosen("wall", Some("debt_ledger"))
        );
        assert_eq!(
            save.state.skill_ranks,
            ranks(&[("bash", 1), ("strike", 1), ("cleave", 1)])
        );

        // A second that is gone, then a main that is gone.
        c.state.journey.branches = chosen("wall", Some("gone"));
        let rec = record_of(&c, db, 0, Some(ZONE)).unwrap();
        assert_eq!(
            (rec.sheet.branches.main, rec.sheet.branches.second),
            (Some(BranchId(0)), None)
        );
        c.state.journey.branches = chosen("gone", Some("debt_ledger"));
        let rec = record_of(&c, db, 0, Some(ZONE)).unwrap();
        assert_eq!(rec.sheet.branches, Branches::default());
    }
}
