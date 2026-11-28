//! Quest engine fuzz (ticket T1, mmo.md §12.7): the engine trusts what the content compiler
//! accepts, so every accepted mutant of the quest content must run without a panic.
//!
//! The corpus is written by `rb_bin_content_gen`'s `mutated_quest_content_never_panics_the_
//! compiler` into `RB_QUEST_FUZZ_DIR` (`scripts/fuzz-quests.mjs` runs both). Without it, only
//! the shipped content is driven. Each quest is driven from every stage and each dialogue from
//! every NPC that holds it, with seeded random quest state, choices, commands and quest events.
//! A mutant is driven where it differs from the shipped content. The name of the mutant being
//! driven is in `<dir>/current.txt`: a stack overflow ends the process without a message.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

use rb_sim_content::ids::{ClassId, DialogueId, NpcId, QuestId, ZoneId};
use rb_sim_content::quests::{Giver, Next, QuestDef};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::quests::{
    Ev, QuestEvent, QuestLog, QuestOp, QuestSlot, quest_code,
};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
};

fn content_bin() -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate:content` first")
}

/// Leaked: a zone takes `&'static` tables. The corpus is a few hundred small databases.
fn decode(bytes: &[u8]) -> &'static ContentDb {
    &Box::leak(Box::new(
        Content::decode(bytes).expect("a valid content.bin"),
    ))
    .db
}

const EVENTS: [Ev; 20] = [
    Ev::Killed,
    Ev::Inventory,
    Ev::Talked,
    Ev::Signaled,
    Ev::Entered,
    Ev::Left,
    Ev::Discovered,
    Ev::Interacted,
    Ev::PuzzleSolved,
    Ev::EscortArrived,
    Ev::WaveCleared,
    Ev::DungeonCleared,
    Ev::RiftCleared,
    Ev::Crafted,
    Ev::LevelUp,
    Ev::Cast,
    Ev::EventScore,
    Ev::RepChanged,
    Ev::PvpKill,
    Ev::QuestDone,
];

#[derive(Default, Debug)]
struct Cover {
    stages_entered: u64,
    ready: u64,
    done: u64,
    accepted: u64,
    dialogue_views: u64,
    choices: u64,
}

struct Drive {
    w: ZoneWorld,
    rng: Pcg32,
    t: u64,
}

impl Drive {
    fn new(db: &'static ContentDb, terrain: &ZoneTerrain, zone: ZoneId, seed: u64) -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db, terrain.clone()).expect("the zone builds");
        w.set_zone(zone);
        // A Monday, 01:00 UTC.
        let t = 20_002 * 86_400_000 + 3_600_000;
        w.set_clock(t);
        Self {
            w,
            rng: Pcg32::new(seed, 7),
            t,
        }
    }

    fn below(&mut self, n: usize) -> usize {
        (self.rng.next_u32() as usize) % n.max(1)
    }

    fn step(&mut self, cover: &mut Cover, ms: u64) {
        self.t += ms;
        self.w.set_clock(self.t);
        self.w.tick();
        for e in self.w.events() {
            if e.kind == ZoneEventKind::Quest {
                match e.value {
                    quest_code::STAGE => cover.stages_entered += 1,
                    quest_code::READY => cover.ready += 1,
                    quest_code::DONE => cover.done += 1,
                    quest_code::ACCEPTED => cover.accepted += 1,
                    _ => {}
                }
            }
        }
    }

    fn op(&mut self, cover: &mut Cover, a: u16, op: QuestOp) {
        self.w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Quest(op),
        }]);
        // Whole seconds now and then, for timers, `fail_if` and `survive`.
        let ms = if self.below(8) == 0 { 1000 } else { 50 };
        self.step(cover, ms);
    }

    /// A warden of a random level at `(x, z)`.
    fn join(&mut self, x: f32, z: f32) -> u16 {
        let db = self.w.content();
        let class = ClassId(self.below(db.classes.len()) as u16);
        let mut rng = Pcg32::new(u64::from(self.rng.next_u32()), 1);
        let mut uid = 1;
        let mut sheet = CharacterSheet::new_starter(db, class, &mut rng, &mut uid);
        sheet.level = 1 + self.below(usize::from(db.progression.level_cap)) as u8;
        self.w.join_avatar(&sheet, x, z).expect("a free slot")
    }

    /// Random character state, so conditional entries and choices open both ways.
    fn random_log(&mut self) -> QuestLog {
        let db = self.w.content();
        let mut log = QuestLog::new();
        let density = self.below(4);
        for q in 0..db.quests.len() {
            if self.below(4) < density {
                log.done.set(q);
            } else if self.below(16) == 0 {
                log.failed.set(q);
            }
        }
        for f in 0..db.flags.len() {
            if self.below(4) < density {
                log.flags.set(f);
            }
        }
        log.house = if self.below(2) == 0 {
            NONE
        } else {
            self.below(db.houses.len()) as u16
        };
        log.rep = self.below(1200) as i32;
        log.guild_rank = self.below(4) as u8;
        log.pk_points = self.below(20) as i16;
        log.world_tier = self.below(4) as u8;
        log.seed = u64::from(self.rng.next_u32());
        // A few other quests under way.
        for s in 1..1 + self.below(4) {
            let q = self.below(db.quests.len());
            if log.slot_of(q as u16).is_none() {
                let stages = db.quests.rows()[q].stages.len();
                log.slots[s] = QuestSlot {
                    quest: q as u16,
                    stage: self.below(stages) as u8,
                    ..QuestSlot::EMPTY
                };
            }
        }
        log
    }

    /// Clicks through the open dialogue with random allowed choices.
    fn talk_through(&mut self, cover: &mut Cover, a: u16) {
        for _ in 0..40 {
            let Some(view) = self.w.dialogue(a).copied().filter(|v| v.is_open()) else {
                return;
            };
            cover.dialogue_views += 1;
            let mut open = [0u8; 32];
            let mut n = 0;
            for i in 0..32u8 {
                if view.choices & (1 << i) != 0 {
                    open[n] = i;
                    n += 1;
                }
            }
            if n == 0 || self.below(20) == 0 {
                self.op(cover, a, QuestOp::CloseDialogue);
                return;
            }
            let choice = open[self.below(n)];
            cover.choices += 1;
            self.op(
                cover,
                a,
                QuestOp::Choose {
                    node: view.node,
                    choice,
                },
            );
        }
    }

    /// An event about something the content has, or an id past its end.
    fn random_event(&mut self, a: u16) -> QuestEvent {
        let db = self.w.content();
        let kind = EVENTS[self.below(EVENTS.len())];
        let range = match kind {
            Ev::Killed => db.monsters.len(),
            Ev::Talked => db.npcs.len(),
            Ev::Signaled => db.quests.len(),
            Ev::Entered | Ev::Left => db.areas.len(),
            Ev::PuzzleSolved => db.puzzles.len(),
            Ev::EventScore => db.events.len(),
            _ => 16,
        };
        let (x, z) = {
            let mv = &self.w.avatars().mv[usize::from(a)];
            (mv.x, mv.z)
        };
        let mut e = QuestEvent::new(kind, a, self.below(range + 1) as u16);
        e.b = if self.below(2) == 0 {
            NONE
        } else {
            self.below(8) as u16
        };
        e.c = self.below(8) as u16;
        e.amount = 1 + self.below(1000) as u32;
        e.x = x;
        e.z = z;
        e
    }

    /// Anything a client or the zone may send about quest `q`.
    fn poke(&mut self, cover: &mut Cover, a: u16, q: u16) {
        let npcs = self.w.npcs().list.len();
        for _ in 0..6 {
            match self.below(8) {
                0 if npcs > 0 => {
                    let npc = self.below(npcs) as u16;
                    self.op(cover, a, QuestOp::Talk { npc });
                }
                1 => self.op(cover, a, QuestOp::Accept { quest: QuestId(q) }),
                2 => {
                    let pick = self.below(6) as u8;
                    self.op(
                        cover,
                        a,
                        QuestOp::TurnIn {
                            quest: QuestId(q),
                            pick,
                        },
                    );
                }
                3 if self.below(4) == 0 => {
                    self.op(cover, a, QuestOp::Abandon { quest: QuestId(q) });
                }
                4 => {
                    let slot = self.below(8) as u8;
                    self.op(cover, a, QuestOp::AcceptBounty { slot });
                }
                _ => {
                    for _ in 0..4 {
                        let e = self.random_event(a);
                        self.w.push_quest_event(e);
                    }
                    self.step(cover, 1000);
                }
            }
            self.talk_through(cover, a);
        }
    }

    /// Where NPC `npc` stands, if this zone placed it.
    fn npc_at(&self, npc: NpcId) -> Option<(u16, f32, f32)> {
        let list = &self.w.npcs().list;
        let i = list.iter().position(|n| n.npc == Some(npc))?;
        Some((i as u16, list[i].x, list[i].z))
    }

    /// Quest `q` from every stage: objectives done (so the stage completes: its actions, the
    /// next stage's, rewards), then objectives open under random events and commands.
    fn quest(&mut self, cover: &mut Cover, q: u16, def: &QuestDef) {
        let giver = match def.giver {
            Giver::Npc(n) => self.npc_at(n),
            _ => None,
        };
        let (x, z) = giver.map_or((0.0, 0.0), |(_, x, z)| (x, z));
        if let Some((npc, ..)) = giver {
            let a = self.join(x, z);
            self.op(cover, a, QuestOp::Talk { npc });
            self.talk_through(cover, a);
            self.op(cover, a, QuestOp::Accept { quest: QuestId(q) });
            self.talk_through(cover, a);
            self.poke(cover, a, q);
            self.w.leave(a);
            self.step(cover, 50);
        }
        for stage in 0..def.stages.len() as u8 {
            for finished in [true, false] {
                let a = self.join(x, z);
                let mut log = self.random_log();
                log.done.clear(usize::from(q));
                if let Some(s) = log.slot_of(q) {
                    log.slots[s] = QuestSlot::EMPTY;
                }
                let branch = match &def.stages[usize::from(stage)].next {
                    Next::ByChoice(list) if !list.is_empty() => list[self.below(list.len())].choice,
                    _ => 0xFF,
                };
                log.slots[0] = QuestSlot {
                    quest: q,
                    stage,
                    done: if finished { 0x0F } else { 0 },
                    branch,
                    ..QuestSlot::EMPTY
                };
                self.w.set_quests(a, &log);
                for _ in 0..4 {
                    self.step(cover, 1000);
                    self.talk_through(cover, a);
                }
                self.poke(cover, a, q);
                self.w.leave(a);
                self.step(cover, 50);
            }
        }
    }

    /// Dialogue of NPC `npc`, several times over with different character state.
    fn dialogue(&mut self, cover: &mut Cover, npc: NpcId) {
        let Some((slot, x, z)) = self.npc_at(npc) else {
            return;
        };
        for _ in 0..24 {
            let a = self.join(x, z);
            let log = self.random_log();
            self.w.set_quests(a, &log);
            self.step(cover, 50);
            self.op(cover, a, QuestOp::Talk { npc: slot });
            self.talk_through(cover, a);
            self.w.leave(a);
            self.step(cover, 50);
        }
    }

    /// Two days of the world clock with players in the zone: scheduled events start, run and end.
    fn days(&mut self, cover: &mut Cover) {
        let (x, z) = self
            .w
            .npcs()
            .list
            .iter()
            .find(|n| n.npc.is_some())
            .map_or((0.0, 0.0), |n| (n.x, n.z));
        let players: [u16; 3] = std::array::from_fn(|_| self.join(x, z));
        for i in 0..48 * 4 {
            // Fifteen minutes on, then a few seconds of play.
            self.step(cover, 15 * 60_000);
            for _ in 0..3 {
                let a = players[i % players.len()];
                let e = self.random_event(a);
                self.w.push_quest_event(e);
                self.step(cover, 1000);
                self.talk_through(cover, a);
            }
        }
        for a in players {
            self.w.leave(a);
        }
        self.step(cover, 50);
    }
}

/// The zone quest `q` plays in: its giver's, an objective's, its event's, else the first.
fn zone_of(db: &ContentDb, q: usize) -> ZoneId {
    let def = &db.quests.rows()[q];
    let npc_zone = |n: NpcId| {
        db.npcs
            .get(n.index())
            .and_then(|n| db.areas.get(n.area.index()))
            .map(|a| a.zone)
    };
    let by_giver = match def.giver {
        Giver::Npc(n) => npc_zone(n),
        Giver::Area(a) => db.areas.get(a.index()).map(|a| a.zone),
        Giver::Event(e) => db.events.get(e.index()).map(|e| e.zone),
        _ => None,
    };
    by_giver
        .or_else(|| {
            def.stages
                .iter()
                .flat_map(|s| &s.objectives)
                .find_map(|o| o.area)
                .and_then(|a| db.areas.get(a.index()).map(|a| a.zone))
        })
        .unwrap_or(ZoneId(0))
}

/// Drives what `db` changed from `base` (all of it when `base` is `None`).
fn drive(
    db: &'static ContentDb,
    base: Option<&ContentDb>,
    terrain: &ZoneTerrain,
    seed: u64,
    cover: &mut Cover,
) {
    let mut quests: Vec<usize> = (0..db.quests.len())
        .filter(|&q| base.is_none_or(|b| b.quests.get(q) != db.quests.get(q)))
        .collect();
    let mut dialogues: Vec<usize> = (0..db.dialogues.len())
        .filter(|&d| base.is_none_or(|b| b.dialogues.get(d) != db.dialogues.get(d)))
        .collect();
    // A change elsewhere (an NPC, an area, an event): a sample of everything.
    if quests.is_empty() && dialogues.is_empty() {
        let mut rng = Pcg32::new(seed, 3);
        quests = (0..6)
            .map(|_| rng.next_u32() as usize % db.quests.len())
            .collect();
        dialogues = (0..6)
            .map(|_| rng.next_u32() as usize % db.dialogues.len())
            .collect();
    }
    let mut zones: Vec<(ZoneId, Vec<usize>, Vec<NpcId>)> = Vec::new();
    let at = |zones: &mut Vec<(ZoneId, Vec<usize>, Vec<NpcId>)>, z: ZoneId| match zones
        .iter()
        .position(|(x, ..)| *x == z)
    {
        Some(i) => i,
        None => {
            zones.push((z, Vec::new(), Vec::new()));
            zones.len() - 1
        }
    };
    for q in quests {
        let i = at(&mut zones, zone_of(db, q));
        zones[i].1.push(q);
    }
    for d in dialogues {
        for (n, npc) in db.npcs.rows().iter().enumerate() {
            if npc.dialogue == Some(DialogueId(d as u16))
                && let Some(area) = db.areas.get(npc.area.index())
            {
                let i = at(&mut zones, area.zone);
                zones[i].2.push(NpcId(n as u16));
            }
        }
    }
    for (zone, quests, npcs) in zones {
        let mut d = Drive::new(db, terrain, zone, seed ^ u64::from(zone.0));
        for npc in npcs {
            d.dialogue(cover, npc);
        }
        for q in quests {
            d.quest(cover, q as u16, &db.quests.rows()[q]);
        }
        if base.is_none() || base.is_some_and(|b| b.events != db.events) {
            d.days(cover);
        }
    }
}

fn terrain() -> ZoneTerrain {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
}

#[test]
fn the_quest_engine_runs_every_shipped_quest_and_dialogue() {
    let db = decode(&content_bin());
    let mut cover = Cover::default();
    drive(db, None, &terrain(), 1, &mut cover);
    println!("quest-fuzz shipped: {cover:?}");
    assert!(
        cover.stages_entered > db.quests.len() as u64
            && cover.done > db.quests.len() as u64 / 2
            && cover.ready > 0
            && cover.accepted > 0
            && cover.dialogue_views > db.dialogues.len() as u64
            && cover.choices > db.dialogues.len() as u64,
        "the drive reached too little: {cover:?}"
    );
}

#[test]
fn the_quest_engine_runs_every_accepted_mutant() {
    let Some(dir) = std::env::var_os("RB_QUEST_FUZZ_DIR").map(PathBuf::from) else {
        println!("quest-fuzz: RB_QUEST_FUZZ_DIR is not set; no corpus to drive");
        return;
    };
    let base = decode(&content_bin());
    let terrain = terrain();
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("the corpus directory")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "bin"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "the corpus is empty");
    let mut cover = Cover::default();
    let mut panics = Vec::new();
    for (i, path) in files.iter().enumerate() {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        std::fs::write(dir.join("current.txt"), &name).unwrap();
        let db = decode(&std::fs::read(path).unwrap());
        let ran = catch_unwind(AssertUnwindSafe(|| {
            drive(db, Some(base), &terrain, i as u64, &mut cover);
        }));
        if ran.is_err() {
            panics.push(name);
        }
    }
    println!(
        "quest-fuzz corpus: {} mutants, {} panicked: {cover:?}",
        files.len(),
        panics.len()
    );
    assert!(panics.is_empty(), "the engine panicked on: {panics:?}");
}
