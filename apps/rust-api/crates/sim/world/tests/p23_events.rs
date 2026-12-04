//! MMO P23 (`docs/specs/mmo.md` §12.6, §14.4) on the shipped content: the daily reset, an event
//! gate and its instance run, a multi-zone event, the Spill counter, and a boss's phase changes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use std::sync::OnceLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::events::EventDef;
use rb_sim_content::ids::{ClassId, EventId, ZoneId};
use rb_sim_content::{Content, ContentDb, Table};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::pvp::can_damage;
use rb_sim_world::zone::systems::quests::{Ev, QuestEvent, QuestOp, quest_code, world_counter_ids};
use rb_sim_world::zone::systems::vendors::VENDOR_RANGE;
use rb_sim_world::zone::systems::zones::{GATE_STILL_S, ZoneTarget, door_wait};
use rb_sim_world::zone::terrain::sites::SiteKind;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, DungeonRoomKind, DungeonTheme, ZoneTerrain};
use rb_sim_world::zone::{
    InputFrame, NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
};

fn db() -> &'static ContentDb {
    static C: OnceLock<Content> = OnceLock::new();
    &C.get_or_init(|| {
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

fn event_id(key: &str) -> EventId {
    EventId(db().events.find(key).expect(key) as u16)
}

fn event(key: &str) -> &'static EventDef {
    &db().events.rows()[event_id(key).index()]
}

fn material(key: &str) -> usize {
    db().materials.find(key).expect(key)
}

fn monster(key: &str) -> u16 {
    db().monsters.find(key).expect(key) as u16
}

fn zone(key: &str) -> ZoneId {
    ZoneId(db().zones.find(key).expect(key) as u16)
}

fn area(key: &str) -> u16 {
    db().areas.find(key).expect(key) as u16
}

fn world_slot(key: &str) -> usize {
    let id = db().counters.find(key).expect(key);
    world_counter_ids(db()).position(|i| i == id).expect(key)
}

const DAY_MS: u64 = 86_400_000;
const MIN_MS: u64 = 60_000;

/// 00:00 UTC of a Tuesday.
const fn midnight() -> u64 {
    20_005 * DAY_MS
}

/// The overworld around `(x, z)` of zone `(zx, zz)`.
fn overworld(zx: i32, zz: i32, x: i32, z: i32) -> ZoneTerrain {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, zx, zz, x - 96, z - 96, 192, 192)
}

struct H {
    w: ZoneWorld,
    t: u64,
    notes: Vec<(u16, u32, u16)>,
}

impl H {
    fn new(w: ZoneWorld, t: u64) -> Self {
        let mut h = Self {
            w,
            t,
            notes: Vec::new(),
        };
        h.w.set_clock(t);
        h
    }

    fn over(content: &'static ContentDb, terrain: ZoneTerrain, at: ZoneId, t: u64) -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, content, terrain).unwrap();
        w.set_zone(at);
        Self::new(w, t)
    }

    fn join(&mut self, x: f32, z: f32, level: u8) -> u16 {
        let content = self.w.content();
        let class = ClassId(content.classes.find("warden").unwrap() as u16);
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(content, class, &mut Pcg32::new(5, 1), &mut uid);
        s.level = level;
        self.w.join_avatar(&s, x, z).unwrap()
    }

    fn give(&mut self, a: u16, key: &str, n: u32) {
        let mut s = self.w.avatars().sheet[a as usize];
        s.inventory.materials[material(key)] += n;
        self.w.set_sheet(a, &s);
    }

    fn count(&self, a: u16, key: &str) -> u32 {
        self.w.avatars().sheet[a as usize].inventory.materials[material(key)]
    }

    fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.t += 50;
            self.w.set_clock(self.t);
            self.w.tick();
            for e in self.w.events() {
                if e.kind == ZoneEventKind::Quest {
                    self.notes.push((e.actor, e.value, e.other));
                }
            }
        }
    }

    fn seconds(&mut self, s: u32) {
        self.step(s * 20);
    }

    /// Moves the world clock to `t` and runs two seconds there.
    fn jump_to(&mut self, t: u64) {
        self.t = t;
        self.seconds(2);
    }

    fn op(&mut self, a: u16, op: QuestOp) {
        self.w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Quest(op),
        }]);
        self.step(1);
    }

    fn running(&self, key: &str) -> bool {
        let id = event_id(key).0;
        self.w
            .quest_runs()
            .iter()
            .any(|r| r.event == id && r.running)
    }

    fn noted(&self, a: u16, code: u32, id: u16) -> bool {
        self.notes.contains(&(a, code, id))
    }

    fn alive(&self, def: u16) -> usize {
        let m = self.w.monsters();
        (0..m.used.len())
            .filter(|&i| m.used[i] && !m.life[i].dead && m.info[i].def.0 == def)
            .count()
    }

    fn counter(&self, key: &str) -> u16 {
        self.w.world_state().counters[world_slot(key)]
    }
}

// ---------------------------------------------------------------------------------------------
// Daily reset

#[test]
fn mottram_hands_out_one_kit_a_day_and_the_reset_is_at_midnight_utc() {
    let mut h = H::over(
        db(),
        overworld(0, 0, 0, 0),
        zone("hearthmere"),
        midnight() - 10 * MIN_MS,
    );
    let a = h.join(10.0, -6.0, 15);
    h.step(2);
    let mottram = db().npcs.find("clerk_mottram").unwrap() as u16;
    let npc =
        h.w.npcs()
            .list
            .iter()
            .position(|n| n.npc.is_some_and(|d| d.0 == mottram))
            .expect("Mottram stands in the front hall") as u16;
    // The kit is the second choice of the greeting.
    let kit_open = |h: &mut H| {
        h.op(a, QuestOp::Talk { npc });
        let view = *h.w.dialogue(a).expect("the dialogue is open");
        assert!(view.is_open());
        (view.node, view.choices & 0b10 != 0)
    };
    let (node, open) = kit_open(&mut h);
    assert!(open, "not taken today");
    h.op(a, QuestOp::Choose { node, choice: 1 });
    for key in [
        "gallery_pass_i",
        "square_ticket_i",
        "eraser_stub",
        "sitting_slip",
    ] {
        assert_eq!(h.count(a, key), 1, "{key}");
    }
    assert!(!kit_open(&mut h).1, "once a day");
    // Still the same day a minute before midnight.
    h.jump_to(midnight() - MIN_MS);
    assert!(!kit_open(&mut h).1);
    h.jump_to(midnight() + MIN_MS);
    let (node, open) = kit_open(&mut h);
    assert!(open, "the daily counter reset");
    h.op(a, QuestOp::Choose { node, choice: 1 });
    assert_eq!(h.count(a, "gallery_pass_i"), 2);
}

// ---------------------------------------------------------------------------------------------
// The gate in the overworld

#[test]
fn an_instance_gate_opens_before_the_start_and_closes_at_it() {
    let gallery = event("unfinished_gallery_i");
    let inst = gallery.instance.expect("instanced");
    // 00:30 UTC, one of its starts.
    let start = midnight() + 30 * MIN_MS;
    let mut h = H::over(
        db(),
        overworld(0, 0, 0, 0),
        zone("hearthmere"),
        start - u64::from(gallery.gate_s) * 1000 - 60_000,
    );
    let a = h.join(26.0, -16.0, 15);
    h.give(a, "gallery_pass_i", 1);
    h.seconds(3);
    assert!(h.w.transfers().is_empty(), "the gate is shut");

    let mut sent = None;
    h.t = start - 4 * MIN_MS;
    // It goes in after standing still there for `GATE_STILL_S`.
    for _ in 0..(GATE_STILL_S as u32 + 2) * 20 {
        h.step(1);
        if let Some(out) = h.w.transfers().first() {
            sent = Some(*out);
            break;
        }
    }
    let out = sent.expect("the open gate takes a pass holder");
    assert_eq!(out.avatar, a);
    assert_eq!(
        out.target,
        ZoneTarget::Event {
            event: event_id("unfinished_gallery_i").0,
            bucket: (start / MIN_MS) as u32,
            theme: inst.theme,
            max_players: inst.max_players,
        }
    );
    assert_eq!(
        h.count(a, "gallery_pass_i"),
        1,
        "the instance takes the pass"
    );

    // At the start the gate shuts; the overworld never runs an instanced event.
    h.jump_to(start + 1000);
    let late = h.join(26.0, -16.0, 15);
    h.give(late, "gallery_pass_i", 1);
    for _ in 0..100 {
        h.step(1);
        assert!(h.w.transfers().iter().all(|o| o.avatar != late));
    }
    assert!(!h.running("unfinished_gallery_i"));
    assert!(!h.w.start_event(event_id("unfinished_gallery_i")));
}

/// The steps of `DoorWait` events avatar `a` heard while the world ran `ticks` ticks, and whether
/// it was sent away.
fn gate_steps(h: &mut H, a: u16, ticks: u32) -> (Vec<u8>, bool) {
    let mut steps = Vec::new();
    for _ in 0..ticks {
        h.step(1);
        for e in h.w.events() {
            if e.kind == ZoneEventKind::DoorWait && e.actor == a {
                steps.push(e.flags);
            }
        }
        if h.w.transfers().iter().any(|o| o.avatar == a) {
            return (steps, true);
        }
    }
    (steps, false)
}

fn walk(h: &mut H, a: u16, move_x: f32, move_z: f32) {
    h.w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Input(InputFrame {
            move_x,
            move_z,
            flags: 0,
        }),
    }]);
}

#[test]
fn an_event_gate_takes_only_an_avatar_that_stands_still_in_it() {
    let gallery = event("unfinished_gallery_i");
    let start = midnight() + 30 * MIN_MS;
    let mut h = H::over(
        db(),
        overworld(0, 0, 0, 0),
        zone("hearthmere"),
        start - 4 * MIN_MS,
    );
    assert!(gallery.gate_s >= 240, "the gate is open four minutes ahead");
    // Walks across the gate (r 5) and out of it: told, then cancelled, never sent.
    let a = h.join(20.0, -16.0, 15);
    h.give(a, "gallery_pass_i", 1);
    h.seconds(1);
    walk(&mut h, a, 1.0, 0.0);
    let (steps, sent) = gate_steps(&mut h, a, 6 * 20);
    assert!(!sent, "walking through is no way in: {steps:?}");
    walk(&mut h, a, 0.0, 0.0);
    // Stands still in it: told after a second, in after GATE_STILL_S.
    let b = h.join(26.0, -16.0, 15);
    h.give(b, "gallery_pass_i", 1);
    let (steps, sent) = gate_steps(&mut h, b, (GATE_STILL_S as u32 + 2) * 20);
    assert!(sent, "standing still goes in: {steps:?}");
    assert_eq!(steps, [door_wait::EVENT_STARTED]);
    // Told, then steps away before the count ends: cancelled, still here.
    let c = h.join(26.0, -16.0, 15);
    h.give(c, "gallery_pass_i", 1);
    let (steps, _) = gate_steps(&mut h, c, 2 * 20 + 5);
    assert_eq!(steps, [door_wait::EVENT_STARTED]);
    walk(&mut h, c, 0.0, 1.0);
    let (steps, sent) = gate_steps(&mut h, c, 2 * 20);
    assert!(!sent);
    assert_eq!(steps, [door_wait::EVENT_CANCELLED]);
    // A lost link in the gate: it waits for the avatar to move.
    let d = h.join(27.0, -15.0, 15);
    h.give(d, "gallery_pass_i", 1);
    h.w.unattended(d);
    let (_, sent) = gate_steps(&mut h, d, (GATE_STILL_S as u32 + 3) * 20);
    assert!(!sent, "nobody plays it");
}

#[test]
fn no_npc_stands_in_reach_of_an_event_gate() {
    // Talking to one, or walking up to it, must not stand the avatar in the gate.
    let mut bad = Vec::new();
    for d in db().events.rows() {
        if d.instance.is_none() {
            continue;
        }
        let def = &db().areas.rows()[d.area.index()];
        let rb_sim_content::world::AreaShape::Circle { x, z, r } = def.shape else {
            panic!("{} has a circle for a gate", d.key);
        };
        let [zx, zz] = db().zones.rows()[def.zone.index()]
            .at
            .expect("a placed zone");
        let h = H::over(
            db(),
            overworld(i32::from(zx), i32::from(zz), x as i32, z as i32),
            def.zone,
            midnight(),
        );
        let reach = r + VENDOR_RANGE + 1.0;
        for n in &h.w.npcs().list {
            let dist = ((n.x - x) * (n.x - x) + (n.z - z) * (n.z - z)).sqrt();
            if dist < reach {
                let key = n
                    .npc
                    .map_or("?", |id| db().npcs.rows()[id.index()].key.as_str());
                bad.push(format!(
                    "{}: {key} stands {dist:.1} from the gate's centre",
                    d.key
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

// ---------------------------------------------------------------------------------------------
// An event run, in its instance

#[test]
fn the_gallery_instance_runs_its_phases_once_and_pays_for_the_delivery() {
    let id = event_id("unfinished_gallery_i");
    let gallery = event("unfinished_gallery_i");
    let q = gallery.quest.0;
    let start = midnight() + 30 * MIN_MS;
    let terrain = ZoneTerrain::generate_dungeon(77, DungeonTheme::from_u8(0));
    let entrance = *terrain
        .dungeon_rooms()
        .iter()
        .find(|r| r.kind == DungeonRoomKind::Entrance)
        .unwrap();
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(77), db(), terrain).unwrap();
    // As the room does: the instance is set before the clock ever is.
    w.set_event_instance(id, (start / MIN_MS) as u32);
    let mut h = H::new(w, start - 2 * MIN_MS);
    let a = h.join(entrance.x + 5.0, entrance.z, 15);
    h.give(a, "gallery_pass_i", 1);
    h.seconds(3);
    assert!(
        !h.running("unfinished_gallery_i"),
        "it waits for its minute"
    );

    h.jump_to(start + 1000);
    assert!(h.running("unfinished_gallery_i"));
    let slot = h.w.quests(a).unwrap().slot_of(q);
    assert!(slot.is_some(), "everyone in the instance joins");
    assert_eq!(h.count(a, "gallery_pass_i"), 0, "the pass is taken once");
    assert!(h.alive(monster("frame_hanger")) >= 8, "the hangers spawned");

    let killed = |h: &mut H, m: u16, rank: MonsterRank| {
        let rank = MonsterRank::ALL.iter().position(|r| *r == rank).unwrap() as u16;
        h.w.push_quest_event(QuestEvent {
            b: rank,
            c: NONE,
            ..QuestEvent::new(Ev::Killed, a, m)
        });
        h.step(2);
    };
    for _ in 0..8 {
        killed(&mut h, monster("frame_hanger"), MonsterRank::Normal);
    }
    assert_eq!(h.w.quest_runs()[0].stage, 1, "the shroud");
    assert_eq!(h.alive(monster("shroud_of_varnam")), 1);
    killed(&mut h, monster("shroud_of_varnam"), MonsterRank::Boss);
    assert_eq!(h.w.quest_runs()[0].stage, 2, "the brush");

    let gold = h.w.goods(a).unwrap().gold;
    h.give(a, "gallery_brush", 1);
    h.w.push_quest_event(QuestEvent::new(Ev::Entered, a, area("gallery_exit")));
    h.step(3);
    assert!(!h.running("unfinished_gallery_i"), "delivered");
    assert_eq!(h.count(a, "gallery_brush"), 0, "handed over");
    assert!(h.noted(a, quest_code::DONE, q));
    // 500 for the delivery reaches the top tier: 160 gold, plus half of the time left.
    let paid = h.w.goods(a).unwrap().gold - gold;
    assert!(paid > 200 && paid <= 240, "paid {paid}");

    h.seconds(5);
    assert!(!h.running("unfinished_gallery_i"), "one run per instance");
}

#[test]
fn an_instance_built_after_its_run_stays_idle() {
    let start = midnight() + 30 * MIN_MS;
    let terrain = ZoneTerrain::generate_dungeon(77, DungeonTheme::from_u8(0));
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(77), db(), terrain).unwrap();
    w.set_event_instance(event_id("unfinished_gallery_i"), (start / MIN_MS) as u32);
    let mut h = H::new(w, start + 20 * MIN_MS);
    h.seconds(3);
    assert!(!h.running("unfinished_gallery_i"));
}

#[test]
fn the_rub_out_instance_is_an_arena_only_while_its_run_is_on() {
    let id = event_id("the_rub_out");
    let q = event("the_rub_out").quest.0;
    // 01:00 UTC, one of its starts.
    let start = midnight() + 60 * MIN_MS;
    let terrain = ZoneTerrain::generate_dungeon(77, DungeonTheme::from_u8(1));
    let at = *terrain
        .dungeon_rooms()
        .iter()
        .find(|r| r.kind == DungeonRoomKind::Entrance)
        .unwrap();
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(77), db(), terrain).unwrap();
    w.set_event_instance(id, (start / MIN_MS) as u32);
    let mut h = H::new(w, start - MIN_MS);
    let a = h.join(at.x + 5.0, at.z, 40);
    let b = h.join(at.x + 6.0, at.z, 40);
    for p in [a, b] {
        h.give(p, "eraser_stub", 1);
    }
    h.seconds(5);
    let hits = |h: &H| can_damage(&h.w, usize::from(a), usize::from(b));
    assert!(!hits(&h), "a dungeon is pve before the run");
    h.jump_to(start + 10_000);
    assert!(h.w.quests(a).unwrap().slot_of(q).is_some());
    assert!(hits(&h), "every player may hit every other");

    // A kill scores for the killer.
    let kill = QuestEvent {
        b: 0,
        ..QuestEvent::new(Ev::PvpKill, a, b)
    };
    let before = h.w.quest_runs()[0].score[usize::from(a)];
    h.w.push_quest_event(kill);
    h.step(1);
    let gained = h.w.quest_runs()[0].score[usize::from(a)] - before;
    assert!((gained - 40.0).abs() < 0.01, "gained {gained}");

    h.jump_to(start + u64::from(event("the_rub_out").duration_s) * 1000 + 2000);
    assert!(!h.running("the_rub_out"));
    assert!(!hits(&h), "peace again after the run");
}

// ---------------------------------------------------------------------------------------------
// Multi-zone events, world counters

#[test]
fn the_sweep_changes_zone_by_the_hour_and_the_gilding_runs_in_both() {
    let lark = || overworld(0, -1, 130, -1084);
    let hoar = || overworld(2, -1, 1968, -964);
    let mut l = H::over(db(), lark(), zone("larkmeadow"), midnight() - MIN_MS);
    let mut r = H::over(db(), hoar(), zone("hoarwood"), midnight() - MIN_MS);
    // 00:00 UTC: hour 0 is the first place's.
    for h in [&mut l, &mut r] {
        h.jump_to(midnight() + 1000);
    }
    assert!(l.running("scraper_sweep") && !r.running("scraper_sweep"));
    assert!(l.running("the_gilding"), "`all`: every listed zone");
    // 05:00 UTC: hour 5 is the second place's.
    let at = midnight() + 300 * MIN_MS;
    let mut l = H::over(db(), lark(), zone("larkmeadow"), at - MIN_MS);
    let mut r = H::over(db(), hoar(), zone("hoarwood"), at - MIN_MS);
    for h in [&mut l, &mut r] {
        h.jump_to(at + 1000);
    }
    assert!(!l.running("scraper_sweep") && r.running("scraper_sweep"));
    let kite = H::over(
        db(),
        overworld(1, -1, 1100, -1060),
        zone("kitefield"),
        midnight() - MIN_MS,
    );
    let mut kite = kite;
    kite.jump_to(midnight() + 1000);
    assert!(kite.running("the_gilding"));
    assert!(kite.alive(monster("gilt_kite")) >= 4, "its own pack");
}

#[test]
fn open_spills_pile_up_in_the_saved_zone_state_until_spill_night() {
    let terrain = overworld(0, -1, -60, -980);
    // `open_spill` starts at 02:30 UTC.
    let at = midnight() + 150 * MIN_MS;
    let mut h = H::over(db(), terrain, zone("larkmeadow"), at - MIN_MS);
    // What the zone state held: 14 Spills left open (one short of Spill Night).
    let mut saved = h.w.world_state();
    saved.counters[world_slot("open_spills")] = 14;
    h.w.set_world_state(&saved);
    h.seconds(2);
    assert!(!h.running("spill_night"));
    let version = h.w.world_state_version();
    h.jump_to(at + 1000);
    assert!(h.running("open_spill"));
    assert!(h.running("spill_night"), "the counter reached 15");
    assert_eq!(h.counter("open_spills"), 5, "reset, then five pour back");
    assert_ne!(h.w.world_state_version(), version, "the room saves it");
}

/// The overworld circles P23's events and quests stand on.
const AREAS: [&str; 16] = [
    "front_hall",
    "ink_post",
    "long_gallery_door",
    "spill_square_cellar",
    "slate_yard_cellar",
    "town_plaza",
    "life_room",
    "lark_gilt_field",
    "spill_basin",
    "lark_sweep_green",
    "lark_barrows",
    "odette_spill_mouth",
    "kite_gilt_field",
    "reed_shallows",
    "hoar_sweep_clearing",
    "cinder_wall_gate",
];

#[test]
fn the_overworld_areas_lie_in_their_zone_on_open_ground() {
    let mut bad = Vec::new();
    for key in AREAS {
        let def = &db().areas.rows()[usize::from(area(key))];
        let rb_sim_content::world::AreaShape::Circle { x, z, .. } = def.shape else {
            panic!("{key} is a circle");
        };
        let [zx, zz] = db().zones.rows()[def.zone.index()]
            .at
            .expect("a placed zone");
        let (zx, zz) = (i32::from(zx), i32::from(zz));
        if (x - (zx * 1024) as f32).abs() > 500.0 || (z - (zz * 1024) as f32).abs() > 500.0 {
            bad.push(format!("{key}: ({x}, {z}) is outside ow:{zx}:{zz}"));
            continue;
        }
        // The centre is where waves, bosses and puzzle plates are placed.
        let t = overworld(zx, zz, x as i32, z as i32);
        let open = (-3..=3)
            .flat_map(|i| (-3..=3).map(move |j| (i, j)))
            .filter(|(i, j)| t.is_walkable(x + *i as f32, z + *j as f32))
            .count();
        if open < 25 {
            bad.push(format!(
                "{key}: only {open} of 49 points around the centre are walkable"
            ));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_deep_cellar_raid_has_a_dungeon_site_to_stand_on() {
    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 2, -1);
    assert!(
        terrain.sites().iter().any(|s| s.kind == SiteKind::Dungeon),
        "`slate_cellar_deep` is Hoarwood's dungeon site"
    );
}

// ---------------------------------------------------------------------------------------------
// Boss phases

#[test]
fn the_inkwell_warns_twenty_minutes_ahead_and_rises_in_the_basin_at_its_window() {
    // Every 240 minutes from minute 120; the clock is the room's world clock (the debug kit moves it).
    let start = midnight() + 120 * MIN_MS;
    // The whole zone: the basin is a site somewhere in it.
    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, -1);
    let mut h = H::over(db(), terrain, zone("larkmeadow"), midnight());
    // A jump straight to the warning minute: the minute that carries the warning is landed on.
    h.jump_to(start - 20 * MIN_MS + 5_000);
    assert!(
        h.notes.iter().any(|n| n.1 == 24),
        "the 20 minute warning: {:?}",
        h.notes
    );
    assert!(!h.running("the_inkwell"));
    assert_eq!(h.alive(monster("inkwell")), 0);
    h.jump_to(start + 5_000);
    assert!(h.running("the_inkwell"));
    assert_eq!(h.alive(monster("inkwell")), 1, "the boss rose");
}

#[test]
fn a_boss_changes_phase_as_its_health_falls() {
    // The shipped phases of Varnam's Shroud, on a body a starter can wear down in the test.
    let mut content = db().clone();
    let boss = monster("shroud_of_varnam");
    let mut rows = content.monsters.rows().to_vec();
    rows[usize::from(boss)].hp = 90.0;
    rows[usize::from(boss)].atk = 0.01;
    let thresholds: Vec<f32> = rows[usize::from(boss)]
        .phases
        .iter()
        .map(|p| p.hp_pct)
        .collect();
    assert_eq!(thresholds, [0.65, 0.3]);
    content.monsters = Table::new(rows);
    let content: &'static ContentDb = Box::leak(Box::new(content));

    let mut h = H::over(
        content,
        overworld(0, 0, 0, 0),
        zone("hearthmere"),
        midnight(),
    );
    let a = h.join(0.0, 0.0, 1);
    let r =
        h.w.spawn_monster(
            rb_sim_content::ids::MonsterId(boss),
            MonsterRank::Boss,
            1,
            1.5,
            0.0,
        )
        .unwrap();
    let m = usize::from(r.slot);
    let hangers = monster("frame_hanger");
    assert_eq!(h.w.monsters().ai[m].phase, 0);
    assert_eq!(h.alive(hangers), 0);

    let mut changes: Vec<(u32, f32)> = Vec::new();
    for _ in 0..4000 {
        if h.w.monster_ref(r.slot) != Some(r) {
            break;
        }
        h.w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Target {
                target: Some(r),
                pursue: true,
            },
        }]);
        h.step(1);
        let life = h.w.monsters().life[m];
        for e in h.w.events() {
            if e.kind == ZoneEventKind::Enraged && e.actor == r.slot {
                changes.push((e.value, life.hp / life.max_hp));
                if e.value == 1 {
                    assert_eq!(h.w.monsters().ai[m].phase, 1);
                }
            }
        }
        if changes.len() == 1 {
            assert!(h.alive(hangers) > 0, "phase 1 brings its adds");
        }
    }
    let phases: Vec<u32> = changes.iter().map(|c| c.0).collect();
    assert_eq!(phases, [1, 2], "each phase once, in order");
    assert!(changes[0].1 <= 0.65 && changes[0].1 > 0.3, "{changes:?}");
    assert!(changes[1].1 <= 0.3, "{changes:?}");
}
