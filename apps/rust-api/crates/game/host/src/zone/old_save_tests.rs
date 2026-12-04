//! Characters saved by the live version before the class branches (main `2c7c22a1`) on this build
//! (issue 403). `live_saves.json` was written by that version's own `save_of`: each of the five
//! classes at level 1, 14, 15 and 99 with every skill point spent under the trees of then, gear,
//! attribute points, quests, a full bar and two loadouts (at 99 mastery too, the Tamer with its
//! companions), and the Cyborg at 99. Each is loaded and saved, and played in a real zone room.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use bytes::Bytes;
use rb_game_room::zone::{
    AvatarRecord, EntryPoint, SaveReason, SaveTicket, ZoneEffect, ZoneJoin, ZoneRoom,
    ZoneRoomConfig,
};
use rb_game_room::{ModeSpec, Outbox, OutboxError};
use rb_game_ticket::mmo::{
    BAR_SIZE, CharacterDto, CharacterSaveDto, ItemDto, LoadoutDto, tree_version,
};
use rb_sim_content::common::SkillCategory;
use rb_sim_content::ids::{BranchId, ClassId, SkillId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::{Inbound, MatchId, NetMode, SessionId, TickTimeline};
use rb_sim_world::rpg::branch::Branches;
use rb_sim_world::rpg::stats::LEVEL_CAP;
use rb_sim_world::rpg::tree::{
    BAR_SIZE as TREE_BAR, NodeSource, build_tree, can_allocate, points_earned,
};
use rb_sim_world::zone::systems::progression::skill_points;
use rb_sim_world::zone::systems::skills::CastRequest;
use rb_sim_world::zone::systems::vendors::OpResult;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ProgressOp, ZoneCommandKind, ZoneConfig, ZoneEventKind};

use super::convert::{record_of, save_of};
use super::quests::READY_BIT;

const ZONE: &str = "ow:0:0";
const UNIX_MS: u64 = 1_000;
const NO_NPC: u16 = u16::MAX;

static MODE: ModeSpec = ModeSpec {
    id: 5,
    name: "zone",
    net: NetMode::StateSync,
    tick_hz: 20,
    slots: 2,
    byte_budget: 800,
    view_radius_cells: 8,
};

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path)
                .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
            Content::decode(&bytes).expect("valid content.bin")
        })
        .db
}

fn live_saves() -> Vec<CharacterDto> {
    let all: Vec<CharacterDto> = serde_json::from_str(include_str!("live_saves.json")).unwrap();
    assert_eq!(all.len(), 5 * 4 + 1);
    all
}

fn who(c: &CharacterDto) -> String {
    format!("{} {}", c.class, c.state.level)
}

fn class_of(c: &CharacterDto) -> ClassId {
    ClassId(db().classes.find(&c.class).unwrap() as u16)
}

fn skill(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

/// The class's starting skills at rank 1: all a refunded tree keeps before a branch is chosen.
fn start_ranks(c: &CharacterDto) -> BTreeMap<String, u8> {
    db().classes
        .get(class_of(c).index())
        .unwrap()
        .start
        .iter()
        .map(|s| (db().skills.get(s.index()).unwrap().key.clone(), 1))
        .collect()
}

fn ticket(c: &AvatarRecord) -> SaveTicket {
    SaveTicket {
        slot: 0,
        character_id: c.character_id,
        epoch: c.epoch,
        seq: 1,
        reason: SaveReason::Periodic,
        requires_seq: 0,
        trade: None,
        transfer: None,
    }
}

/// Load and save with nothing in between.
fn resave(c: &CharacterDto) -> CharacterSaveDto {
    let rec = record_of(c, db(), UNIX_MS, Some(ZONE)).unwrap();
    save_of(c, &rec, &ticket(&rec), db(), 0, Some(ZONE), None)
}

/// The character as the database holds it after `save`.
fn stored(c: &CharacterDto, save: &CharacterSaveDto) -> CharacterDto {
    let mut next = c.clone();
    next.state = save.state.clone();
    next.items.clone_from(&save.items);
    next
}

struct Null;

impl Outbox for Null {
    fn try_send(&mut self, _: Bytes) -> Result<(), OutboxError> {
        Ok(())
    }
}

/// A hero in a zone room of its own, joined as the node joins one.
struct Hero {
    room: Box<ZoneRoom>,
    base: CharacterDto,
    id: [u8; 16],
    avatar: u16,
    casts: u32,
    _input: rtrb::Producer<Inbound>,
}

impl Hero {
    fn join(c: &CharacterDto) -> Hero {
        let record = Box::new(record_of(c, db(), UNIX_MS, Some(ZONE)).unwrap());
        static TERRAIN: OnceLock<ZoneTerrain> = OnceLock::new();
        let terrain = TERRAIN
            .get_or_init(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0))
            .clone();
        let cfg = ZoneRoomConfig::new(
            MatchId([0xCD; 16]),
            &MODE,
            ZoneConfig::overworld(7),
            terrain,
        );
        let mut room = Box::new(
            ZoneRoom::new(cfg, db(), Arc::new(TickTimeline::new(0, 20))).expect("a zone room"),
        );
        let id = record.character_id;
        let epoch = record.epoch;
        let (_input, input) = rtrb::RingBuffer::new(8);
        room.join(ZoneJoin {
            session: SessionId(1),
            character: record,
            epoch,
            entry: EntryPoint::Saved,
            input,
            outbox: Box::new(Null),
        })
        .map_err(|(e, _)| e)
        .unwrap();
        let avatar = room.avatar_of(id).unwrap();
        let mut hero = Hero {
            room,
            base: c.clone(),
            id,
            avatar,
            casts: 0,
            _input,
        };
        hero.step(1);
        hero
    }

    fn step(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.room.step(0, UNIX_MS);
            self.room.publish();
            let me = self.avatar;
            self.casts += self
                .room
                .world()
                .events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::SkillCast && e.actor == me)
                .count() as u32;
            while self.room.peek_effect().is_some() {
                self.room.effect_sent();
            }
        }
    }

    fn sheet(&self) -> &rb_sim_world::rpg::build::CharacterSheet {
        &self.room.world().avatars().sheet[usize::from(self.avatar)]
    }

    fn op(&mut self, op: ProgressOp) -> OpResult {
        assert!(self.room.act(self.id, ZoneCommandKind::Progress(op)));
        self.step(1);
        let (me, code) = (self.avatar, op.code());
        self.room
            .world()
            .outcomes()
            .iter()
            .find(|o| o.avatar == me && o.op == code)
            .unwrap_or_else(|| panic!("no outcome for {op:?}"))
            .result
    }

    /// Spends every skill point the sheet has, deep nodes first.
    fn learn_all(&mut self) {
        let tree = build_tree(db(), self.sheet().class_id);
        loop {
            let mut spent = false;
            for n in tree.nodes().iter().rev() {
                let sheet = self.sheet();
                let left = skill_points(sheet);
                if left == 0 {
                    return;
                }
                // Only what the rules open is sent: a refusal would cost a tick all the same.
                if can_allocate(db(), &tree, &sheet.tree, n.index, left).is_err()
                    || sheet.branches.node_open(db(), n, sheet.level).is_err()
                {
                    continue;
                }
                assert_eq!(
                    self.op(ProgressOp::LearnSkill { node: n.index }),
                    OpResult::Ok
                );
                spent = true;
            }
            if !spent {
                return;
            }
        }
    }

    /// Puts every learned skill on the bar in turn, and casts each at a point beside the hero.
    fn cast_all(&mut self) {
        let tree = build_tree(db(), self.sheet().class_id);
        let learned: Vec<SkillId> = tree
            .nodes()
            .iter()
            .filter(|n| self.sheet().tree.rank(n.index) > 0)
            .filter_map(|n| match n.source {
                NodeSource::Skill(s) => Some(s),
                _ => None,
            })
            .collect();
        for (i, s) in learned.into_iter().enumerate() {
            let slot = (i % TREE_BAR) as u8;
            // A second-branch skill past the lent slots is refused: that is the rule.
            let put = self.op(ProgressOp::SetBar {
                slot,
                skill: Some(s),
            });
            assert!(
                matches!(put, OpResult::Ok | OpResult::SecondFull),
                "{put:?} for {s:?}"
            );
            let at = self.room.world().avatars().mv[usize::from(self.avatar)];
            assert!(self.room.act(
                self.id,
                ZoneCommandKind::Cast(CastRequest {
                    slot,
                    target: None,
                    point: Some((at.x + 2.0, at.z)),
                }),
            ));
            self.step(12);
        }
    }

    /// The last save the room gives out as it drains, written as the node writes it.
    fn leave(mut self) -> CharacterSaveDto {
        let mut buffer = Box::new(record_of(&self.base, db(), UNIX_MS, Some(ZONE)).unwrap());
        let mut last: Option<(SaveTicket, Box<AvatarRecord>)> = None;
        let id = self.id;
        assert!(self.room.drain_final(&mut buffer, |effect, record| {
            if let (ZoneEffect::Save(t), Some(r)) = (effect, record)
                && t.character_id == id
            {
                last = Some((t, Box::new(*r)));
            }
        }));
        let (t, r) = last.expect("a save of the hero");
        save_of(&self.base, &r, &t, db(), UNIX_MS, Some(ZONE), None)
    }
}

fn by_uid(items: &[ItemDto]) -> Vec<ItemDto> {
    let mut v = items.to_vec();
    v.sort_by_key(|i| i.uid);
    v
}

/// Nothing the player owns or earned changes. `played`: after time in a zone, where finding the
/// place pays a little xp and a first login the achievements already reached (mmo.md §12.9).
fn assert_kept(c: &CharacterDto, s: &CharacterSaveDto, played: bool) {
    let (was, is, w) = (&c.state, &s.state, who(c));
    assert_eq!(by_uid(&s.items), by_uid(&c.items), "{w}: gear and bag");
    assert_eq!(is.level, was.level, "{w}");
    if played {
        assert!(is.gold >= was.gold, "{w}: gold {} < {}", is.gold, was.gold);
        // At the cap a hero's xp goes to mastery, and the bar under the cap is empty.
        if was.level < u16::from(LEVEL_CAP) {
            assert!(is.xp >= was.xp, "{w}: xp {} < {}", is.xp, was.xp);
        }
        assert!(is.mastery_xp >= was.mastery_xp, "{w}: mastery xp");
    } else {
        assert_eq!(is.gold, was.gold, "{w}: gold");
        assert_eq!((is.xp, is.mastery_xp), (was.xp, was.mastery_xp), "{w}: xp");
    }
    assert_eq!(is.bonus_points, was.bonus_points, "{w}: bonus points");
    assert_eq!(is.stat_points, was.stat_points, "{w}: unspent stat points");
    assert_eq!(is.attributes, was.attributes, "{w}: attributes");
    assert_eq!(
        (is.mastery_level, &is.mastery_board),
        (was.mastery_level, &was.mastery_board),
        "{w}: mastery"
    );
    assert_eq!(is.materials, was.materials, "{w}: materials");
    assert_eq!(is.gems, was.gems, "{w}: gems");
    assert_eq!(
        (is.potions, is.potion_tier),
        (was.potions, was.potion_tier),
        "{w}: tonics"
    );
    assert_eq!(is.flags, was.flags, "{w}: quest flags");
    assert_eq!(is.pk_points, was.pk_points, "{w}");
    // Only rows that changed are written: a load alone leaves the quest log of the database as
    // it is. A zone may mark a quest ready to hand in, and nothing goes back.
    if !played {
        assert!(s.quests.is_empty(), "{w}: quests {:?}", s.quests);
    }
    for row in &s.quests {
        let Some(before) = c.quests.iter().find(|q| q.quest == row.quest) else {
            // A quest the zone gives on arrival: never one already done.
            assert!(!c.done_quests.contains(&row.quest), "{w}: {row:?}");
            continue;
        };
        assert_eq!(
            (row.state, row.completions, &row.counters),
            (before.state, before.completions, &before.counters),
            "{w}: {}",
            row.quest
        );
        assert_eq!(row.stage & !READY_BIT, before.stage, "{w}: {}", row.quest);
    }
    assert_eq!(is.loadouts.len(), was.loadouts.len(), "{w}: loadouts");
    for (a, b) in is.loadouts.iter().zip(&was.loadouts) {
        assert_eq!(a.gear, b.gear, "{w}: loadout gear");
    }
    let pets = |p: &rb_game_ticket::mmo::PetsDto| {
        let roster: Vec<_> = p
            .roster
            .iter()
            .map(|e| e.as_ref().map(|e| e.pet.clone()))
            .collect();
        (roster, p.bonds.clone())
    };
    assert_eq!(
        is.journey.pets.as_ref().map(pets),
        was.journey.pets.as_ref().map(pets),
        "{w}: companions and their bonds"
    );
}

/// The points came back, or there was nothing to give back, and the class's number is today's.
fn assert_refund(c: &CharacterDto, s: &CharacterSaveDto) {
    let w = who(c);
    assert_eq!(c.state.journey.tree_version, 6, "{w}: a live save");
    assert_eq!(
        s.state.journey.tree_version,
        tree_version(&c.class),
        "{w}: the version"
    );
    assert_eq!(s.state.journey.branches, None, "{w}: nothing is chosen");
    // The Cyborg's tree did not change; a hero of level 1 has only its starting skills.
    let untouched = c.class == "cyborg" || c.state.skill_ranks == start_ranks(c);
    assert_eq!(untouched, c.class == "cyborg" || c.state.level == 1, "{w}");
    assert_eq!(s.state.journey.tree_refunded, !untouched, "{w}: the line");
    if untouched {
        assert_eq!(s.state.skill_ranks, c.state.skill_ranks, "{w}: ranks");
        assert_eq!(s.state.bar, c.state.bar, "{w}: bar");
    } else {
        assert_eq!(s.state.skill_ranks, start_ranks(c), "{w}: ranks");
        // Every point but the starting skills' own is free again, none made up.
        let rec = record_of(c, db(), UNIX_MS, Some(ZONE)).unwrap();
        let earned = points_earned(rec.sheet.level, rec.sheet.bonus_points);
        assert_eq!(
            usize::from(skill_points(&rec.sheet)) + start_ranks(c).len(),
            usize::from(earned),
            "{w}: points"
        );
    }
    if c.class == "cyborg" {
        assert_eq!(s.state.loadouts, c.state.loadouts, "{w}: loadouts");
    }
}

/// Every skill on a bar is learned and there once.
fn assert_bar(w: &str, ranks: &BTreeMap<String, u8>, bar: &[Option<String>]) {
    assert_eq!(bar.len(), BAR_SIZE, "{w}: {bar:?}");
    let on: Vec<&String> = bar.iter().flatten().collect();
    for (i, key) in on.iter().enumerate() {
        assert!(
            ranks.contains_key(*key),
            "{w}: {key} is not learned: {bar:?}"
        );
        assert!(!on[..i].contains(key), "{w}: {key} twice: {bar:?}");
    }
}

fn assert_bars(c: &CharacterDto, s: &CharacterSaveDto) {
    let w = who(c);
    assert_bar(&w, &s.state.skill_ranks, &s.state.bar);
    for LoadoutDto { bar, .. } in &s.state.loadouts {
        assert_bar(&w, &s.state.skill_ranks, bar);
    }
    // The hero can fight at once: an attack in the attack slot and, after a refund, the
    // starting skills on keys. The Cyborg's bar is its own.
    let first = s.state.bar[0].as_deref().expect("an attack");
    assert_eq!(
        db().skills.get(skill(first).index()).unwrap().category,
        SkillCategory::Basic,
        "{w}: {first}"
    );
    if c.class == "cyborg" {
        assert_eq!(s.state.bar, c.state.bar, "{w}: bar");
        return;
    }
    for key in start_ranks(c).keys() {
        assert!(
            s.state.bar.contains(&Some(key.clone())),
            "{w}: {key} left the bar {:?}",
            s.state.bar
        );
    }
}

#[test]
fn every_live_save_loads_with_nothing_lost() {
    for c in live_saves() {
        // Straight through, and after five seconds in a zone.
        let direct = resave(&c);
        let mut hero = Hero::join(&c);
        hero.step(100);
        let played = hero.leave();
        for (s, in_zone) in [(&direct, false), (&played, true)] {
            assert_kept(&c, s, in_zone);
            assert_refund(&c, s);
            assert_bars(&c, s);
        }
        assert_eq!(
            direct.state.journey.pets,
            c.state.journey.pets,
            "{}",
            who(&c)
        );
        assert_eq!(direct.state.companion, c.state.companion, "{}", who(&c));
        assert_eq!(
            direct.state.journey.codex,
            c.state.journey.codex,
            "{}",
            who(&c)
        );
    }
}

#[test]
fn the_points_of_a_live_save_come_back_once_only() {
    for c in live_saves() {
        let w = who(&c);
        let first = stored(&c, &resave(&c));
        // Loaded again with nothing spent: the same character.
        let again = resave(&first);
        assert_eq!(again.state.skill_ranks, first.state.skill_ranks, "{w}");
        assert_eq!(again.state.bar, first.state.bar, "{w}");
        assert_eq!(again.state.loadouts, first.state.loadouts, "{w}");
        assert_eq!(again.state.journey, first.state.journey, "{w}");
        assert_eq!(by_uid(&again.items), by_uid(&first.items), "{w}");

        // Points spent after the refund stay spent through the next loads.
        let mut hero = Hero::join(&first);
        if skill_points(hero.sheet()) == 0 {
            continue;
        }
        hero.learn_all();
        let spent = stored(&first, &hero.leave());
        assert!(!spent.state.journey.tree_refunded, "{w}: acted on");
        if c.class != "cyborg" {
            assert!(
                spent
                    .state
                    .skill_ranks
                    .values()
                    .map(|&r| u32::from(r))
                    .sum::<u32>()
                    > start_ranks(&c).len() as u32,
                "{w}: something was learned"
            );
        }
        let reloaded = resave(&spent);
        assert_eq!(reloaded.state.skill_ranks, spent.state.skill_ranks, "{w}");
        assert_eq!(reloaded.state.bar, spent.state.bar, "{w}");
        assert!(!reloaded.state.journey.tree_refunded, "{w}");
    }
}

#[test]
fn every_live_hero_plays_on_after_the_load() {
    for c in live_saves() {
        let w = who(&c);
        let class = class_of(&c);
        let own: Vec<BranchId> = (0..db().branches.len())
            .map(|i| BranchId(i as u16))
            .filter(|b| db().branches.get(b.index()).unwrap().class == class)
            .collect();
        assert_eq!(own.len(), if c.class == "cyborg" { 0 } else { 3 }, "{w}");
        let loaded = stored(&c, &resave(&c));
        // The old loadouts, as they came through the load.
        let mut hero = Hero::join(&loaded);
        for slot in 0..2 {
            assert_eq!(
                hero.op(ProgressOp::SwitchLoadout { slot }),
                OpResult::Ok,
                "{w}"
            );
            hero.step(5);
        }
        hero.learn_all();
        hero.cast_all();
        assert!(hero.casts > 0, "{w}: nothing was cast");
        let s = hero.leave();
        let next = stored(&loaded, &s);
        assert_bar(&w, &s.state.skill_ranks, &s.state.bar);
        assert_eq!(resave(&next).state.skill_ranks, s.state.skill_ranks, "{w}");

        for (i, &main) in own.iter().enumerate() {
            let second = own[(i + 1) % own.len()];
            let mut hero = Hero::join(&loaded);
            let choose = ProgressOp::ChooseBranch {
                npc: NO_NPC,
                main,
                second: Some(second),
            };
            let got = hero.op(choose);
            if c.state.level < u16::from(db().progression.branches.choose_level) {
                assert_eq!(got, OpResult::TooLow, "{w}");
                assert_eq!(hero.sheet().branches, Branches::default(), "{w}");
                continue;
            }
            // The first choice is free and made anywhere.
            assert_eq!(got, OpResult::Ok, "{w}");
            hero.learn_all();
            hero.cast_all();
            assert!(hero.casts > 0, "{w}: nothing was cast");
            hero.op(ProgressOp::SaveLoadout { slot: 0 });
            let s = hero.leave();
            assert_bar(&w, &s.state.skill_ranks, &s.state.bar);
            let key = |b: BranchId| db().branches.get(b.index()).unwrap().key.clone();
            let saved = s.state.journey.branches.clone().expect("a choice");
            assert_eq!(
                (saved.main, saved.second),
                (key(main), Some(key(second))),
                "{w}"
            );
            // No second refund takes the new build back.
            let again = resave(&stored(&loaded, &s));
            assert_eq!(again.state.skill_ranks, s.state.skill_ranks, "{w}");
            assert_eq!(again.state.bar, s.state.bar, "{w}");
            assert_eq!(
                again.state.journey.branches, s.state.journey.branches,
                "{w}"
            );
        }
    }
}
