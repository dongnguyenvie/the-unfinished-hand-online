//! The ink flood (`docs/specs/mmo.md` §14.11) on the shipped content: its schedule, the denser
//! spawning, the ink drops a kill pays, the ink chests and their refusals, and the reset at the
//! end.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::{BaseSlot, MonsterRank};
use rb_sim_content::ids::{ClassId, MonsterId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::endgame::EndgameOp;
use rb_sim_world::zone::systems::flood::{self, step};
use rb_sim_world::zone::systems::loot::DropPayload;
use rb_sim_world::zone::systems::quests::{InkPurse, quest_code};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

fn db() -> &'static ContentDb {
    &CONTENT.db
}

/// Larkmeadow, the first zone of the first band.
static LARKMEADOW: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, -1));

const MIN_MS: u64 = 60_000;
/// 00:00 UTC of day 20 005: occurrence 0 of the first band's rotation falls 15 minutes later.
const MIDNIGHT: u64 = 20_005 * 86_400_000;
const START: u64 = MIDNIGHT + 15 * MIN_MS;

fn zone(key: &str) -> ZoneId {
    ZoneId(db().zones.find(key).expect(key) as u16)
}

struct H {
    w: ZoneWorld,
    t: u64,
    /// `(actor, code, other, a, b)` of every quest note.
    notes: Vec<(u16, u32, u16, u32, u32)>,
}

impl H {
    fn new(spawning: bool, t: u64) -> Self {
        let cfg = ZoneConfig {
            spawning,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db(), LARKMEADOW.clone()).unwrap();
        w.set_zone(zone("larkmeadow"));
        w.set_clock(t);
        Self {
            w,
            t,
            notes: Vec::new(),
        }
    }

    fn join(&mut self, x: f32, z: f32) -> u16 {
        let class = ClassId(db().classes.find("warden").unwrap() as u16);
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
        s.level = 99;
        self.w.join_avatar(&s, x, z).unwrap()
    }

    fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.t += 50;
            self.w.set_clock(self.t);
            self.w.tick();
            for e in self.w.events() {
                if e.kind == ZoneEventKind::Quest {
                    self.notes
                        .push((e.actor, e.value, e.other, e.a as u32, e.b as u32));
                }
            }
        }
    }

    /// Moves the clock to `t` and runs two seconds there.
    fn jump_to(&mut self, t: u64) {
        self.t = t;
        self.step(40);
    }

    fn chests(&self) -> Vec<(f32, f32)> {
        flood::status(&self.w).map_or_else(Vec::new, |f| f.chests().to_vec())
    }

    fn give_ink(&mut self, a: u16, ink: u16) {
        let run = flood::status(&self.w).unwrap().run().unwrap().start_min;
        let mut log = *self.w.quests(a).unwrap();
        log.ink = InkPurse {
            run,
            ink,
            opened: 0,
        };
        self.w.set_quests(a, &log);
    }

    fn open(&mut self, a: u16, chest: u8, slot: BaseSlot) -> (u16, u32, u32) {
        let slot = BaseSlot::ALL.iter().position(|&s| s == slot).unwrap() as u8;
        let from = self.notes.len();
        self.w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Endgame(EndgameOp::InkChest { chest, slot }),
        }]);
        self.step(1);
        self.notes[from..]
            .iter()
            .find(|n| n.0 == a && n.1 == quest_code::INK)
            .map(|n| (n.2, n.3, n.4))
            .expect("the room answers every chest request")
    }

    fn items(&self, a: u16) -> usize {
        self.w
            .drops()
            .iter()
            .filter(|d| d.owner == a && d.payload.is_item())
            .count()
    }

    /// Avatar `a` kills a level 1 sproutling of `rank` beside it.
    fn kill(&mut self, a: u16, rank: MonsterRank) {
        let def = MonsterId(db().monsters.find("sproutling").unwrap() as u16);
        let p = self.w.avatars().mv[usize::from(a)];
        let m = self
            .w
            .spawn_monster(def, rank, 1, p.x + 1.5, p.z)
            .expect("room in the pool");
        for _ in 0..20 * 60 {
            self.w.apply(&[ZoneCommand {
                avatar: a,
                kind: ZoneCommandKind::Target {
                    target: Some(m),
                    pursue: true,
                },
            }]);
            self.step(1);
            let s = usize::from(m.slot);
            if !self.w.monsters().used[s] || self.w.monsters().life[s].dead {
                return;
            }
        }
        panic!("the sproutling outlived a level 99 warden");
    }
}

/// A walkable point far from every chest of `h`.
fn away_from_chests(h: &H) -> (f32, f32) {
    let chests = h.chests();
    let (x, z) = chests[0];
    (1..200)
        .flat_map(|r| [(x + r as f32, z), (x - r as f32, z), (x, z + r as f32)])
        .find(|&(px, pz)| {
            LARKMEADOW.is_walkable(px, pz)
                && chests
                    .iter()
                    .all(|&(cx, cz)| len2(cx - px, cz - pz) > 100.0)
        })
        .unwrap()
}

#[test]
fn a_flood_is_announced_starts_on_schedule_and_ends_in_time() {
    let rules = &db().ink_flood;
    let mut h = H::new(false, START - 11 * MIN_MS);
    h.step(40);
    assert!(flood::status(&h.w).is_none());
    h.jump_to(START - u64::from(rules.warn_min) * MIN_MS);
    let warns: Vec<_> = h
        .notes
        .iter()
        .filter(|n| n.1 == quest_code::INK_WARN)
        .collect();
    assert_eq!(
        warns.as_slice(),
        [&(
            NONE,
            quest_code::INK_WARN,
            zone("larkmeadow").0,
            0,
            u32::from(rules.warn_min)
        )],
        "one announcement, ten minutes ahead, naming the zone"
    );
    h.jump_to(START - MIN_MS);
    assert!(flood::status(&h.w).is_none(), "not before its minute");

    h.jump_to(START);
    let run = flood::status(&h.w).and_then(|f| f.run()).expect("on");
    assert_eq!(u64::from(run.start_min), START / MIN_MS);
    assert_eq!(run.ends_ms, START + u64::from(rules.duration_s) * 1000);
    assert!(
        h.notes
            .iter()
            .any(|n| n.1 == quest_code::INK && n.2 == step::STARTED)
    );
    let chests = h.chests();
    assert_eq!(chests.len(), usize::from(rules.chests.count));
    for (i, &(x, z)) in chests.iter().enumerate() {
        assert!(LARKMEADOW.is_walkable(x, z));
        for &(ox, oz) in &chests[..i] {
            assert!(len2(ox - x, oz - z) >= rules.chests.gap * rules.chests.gap);
        }
    }

    // Another channel made in the middle of it takes up the same flood and the same chests.
    let mut late = H::new(false, START + 12 * MIN_MS);
    late.step(40);
    assert_eq!(late.chests(), chests);

    h.jump_to(run.ends_ms);
    assert!(flood::status(&h.w).is_none(), "over after its duration");
    assert!(
        h.notes
            .iter()
            .any(|n| n.1 == quest_code::INK && n.2 == step::ENDED)
    );
}

#[test]
fn the_band_floods_one_zone_after_another() {
    let f = &db().ink_flood.floods[0];
    let first = START / MIN_MS;
    for (n, &want) in f.zones.iter().enumerate() {
        let start = first + n as u64 * 180;
        assert_eq!(flood::zone_of(f, start), Some(want));
        assert_eq!(
            flood::active_at(db(), want, start * MIN_MS).map(|r| u64::from(r.0)),
            Some(start)
        );
    }
    assert_eq!(
        flood::active_at(db(), zone("kitefield"), START),
        None,
        "only one zone of the band at a time"
    );
    assert_eq!(flood::active_at(db(), zone("larkmeadow"), 0), None);
}

/// Monsters and elites alive after a minute at a training spot.
fn crowd(at: u64) -> (usize, usize) {
    let mut h = H::new(true, at);
    let spot = db()
        .spots
        .rows()
        .iter()
        .find(|s| s.zone == zone("larkmeadow"))
        .unwrap();
    h.join(spot.at[0], spot.at[1]);
    // The flood is taken up in the first second, before the packs fill.
    let (mut all, mut elites) = (0, 0);
    for _ in 0..60 {
        h.step(20);
        let m = h.w.monsters();
        let live = (0..m.used.len()).filter(|&i| m.used[i] && !m.life[i].dead);
        all = all.max(live.clone().count());
        elites = elites.max(
            live.filter(|&i| m.info[i].rank != MonsterRank::Normal)
                .count(),
        );
    }
    (all, elites)
}

#[test]
fn a_flooded_zone_holds_denser_packs_and_more_elites_inside_the_cap() {
    let (calm, calm_elites) = crowd(START - 5 * MIN_MS);
    let (flooded, flooded_elites) = crowd(START + MIN_MS);
    assert!(
        flooded * 10 >= calm * 13,
        "at least 30% more monsters: {flooded} against {calm}"
    );
    assert!(
        flooded_elites > calm_elites,
        "more elites: {flooded_elites} against {calm_elites}"
    );
    let cap = usize::from(db().spot_rules.channel_cap) + 2 * 26;
    assert!(flooded <= cap, "inside today's caps: {flooded}");
}

#[test]
fn kills_pay_ink_only_while_flooded() {
    let pay = db().ink_flood.ink;
    let mut h = H::new(false, START - 5 * MIN_MS);
    h.step(40);
    let mut probe = H::new(false, START);
    probe.step(40);
    let (x, z) = away_from_chests(&probe);
    let a = h.join(x, z);
    h.kill(a, MonsterRank::Normal);
    assert_eq!(h.w.quests(a).unwrap().ink, InkPurse::EMPTY);

    h.jump_to(START);
    h.kill(a, MonsterRank::Normal);
    assert_eq!(flood::purse(&h.w, usize::from(a)), (pay.normal, 0));
    h.kill(a, MonsterRank::Elite);
    assert_eq!(
        flood::purse(&h.w, usize::from(a)),
        (pay.normal + pay.elite, 0)
    );
}

#[test]
fn a_chest_takes_ink_for_an_item_of_the_picked_slot_once_per_hero() {
    let rules = db().ink_flood.chests;
    let mut h = H::new(false, START);
    h.step(40);
    let (cx, cz) = h.chests()[0];
    let a = h.join(cx + 1.0, cz);

    h.give_ink(a, rules.cost - 1);
    assert_eq!(
        h.open(a, 0, BaseSlot::Helm),
        (step::NO_INK, 0, u32::from(rules.cost))
    );
    assert_eq!(h.items(a), 0, "refused without the ink");
    assert_eq!(flood::purse(&h.w, usize::from(a)), (rules.cost - 1, 0));

    h.give_ink(a, rules.cost * 2 + 5);
    assert_eq!(h.open(a, 1, BaseSlot::Helm).0, step::FAR);
    assert_eq!(h.open(a, 99, BaseSlot::Helm).0, step::NOTHING);
    assert_eq!(
        h.open(a, 0, BaseSlot::Helm),
        (step::OPENED, 0, u32::from(rules.cost))
    );
    assert_eq!(flood::purse(&h.w, usize::from(a)), (rules.cost + 5, 1));
    let item =
        h.w.drops()
            .iter()
            .find_map(|d| match d.payload {
                DropPayload::Item(i) if d.owner == a => Some(i),
                _ => None,
            })
            .expect("the chest drops its owner an item");
    assert_eq!(
        db().item_bases.get(item.base.index()).unwrap().slot,
        BaseSlot::Helm
    );
    assert_eq!(h.open(a, 0, BaseSlot::Helm).0, step::ALREADY);
    assert_eq!(flood::purse(&h.w, usize::from(a)), (rules.cost + 5, 1));
}

#[test]
fn a_flood_starts_pays_opens_and_ends_without_allocating() {
    let ends = START + u64::from(db().ink_flood.duration_s) * 1000;
    let mut h = H::new(false, START - 2000);
    h.step(1);
    let mut probe = H::new(false, START);
    probe.step(40);
    let (cx, cz) = probe.chests()[0];
    let a = h.join(cx + 1.0, cz);
    h.step(20);
    let helm = BaseSlot::ALL
        .iter()
        .position(|&s| s == BaseSlot::Helm)
        .unwrap() as u8;
    let mut t = START - 500;
    let allocations = allocation_counter::measure(|| {
        for i in 0..200_u32 {
            // Across the start, then across the end.
            t = if i == 100 { ends - 500 } else { t + 50 };
            h.w.set_clock(t);
            if i == 60 {
                let mut log = *h.w.quests(a).unwrap();
                log.ink = InkPurse {
                    run: (START / MIN_MS) as u32,
                    ink: 500,
                    opened: 0,
                };
                h.w.set_quests(a, &log);
                h.w.apply(&[ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Endgame(EndgameOp::InkChest {
                        chest: 0,
                        slot: helm,
                    }),
                }]);
            }
            h.w.tick();
        }
    });
    assert_eq!(allocations.count_total, 0);
    assert!(h.items(a) > 0, "the chest opened inside the measured ticks");
    assert!(flood::status(&h.w).is_none());
}

#[test]
fn the_ink_is_gone_when_the_flood_ends() {
    let mut h = H::new(false, START);
    h.step(40);
    let (cx, cz) = h.chests()[0];
    let a = h.join(cx + 1.0, cz);
    h.give_ink(a, 500);
    let old = *h.w.quests(a).unwrap();
    let ends = flood::status(&h.w).unwrap().run().unwrap().ends_ms;
    h.jump_to(ends);
    assert_eq!(h.w.quests(a).unwrap().ink, InkPurse::EMPTY);
    assert_eq!(flood::purse(&h.w, usize::from(a)), (0, 0));
    assert_eq!(h.open(a, 0, BaseSlot::Helm).0, step::NOTHING);

    // A save from the old flood buys nothing in the next one here (a band's eighth zone is
    // eight periods on).
    h.w.set_quests(a, &old);
    h.jump_to(START + 8 * 180 * MIN_MS);
    assert!(flood::status(&h.w).is_some());
    assert_eq!(flood::purse(&h.w, usize::from(a)), (0, 0));
    // The next flood's chests stand elsewhere, so it asks from where it stands.
    assert_eq!(h.open(a, 0, BaseSlot::Helm).0, step::FAR);
}

/// Every zone that can flood places every chest. It generates every one of those zones: run it
/// with `--release -- --ignored` after a change to the flood's zones, spots or chest rules.
#[test]
#[ignore = "generates 48 zones"]
fn every_flooding_zone_places_all_its_chests() {
    let rules = &db().ink_flood;
    for (row, f) in rules.floods.iter().enumerate() {
        for (n, &z) in f.zones.iter().enumerate() {
            let rb_sim_content::events::Schedule::Every { minutes, offset } = f.schedule else {
                panic!("flood {row}");
            };
            // Occurrence `n` of the day after midnight of day 0 floods `zones[n]`.
            let period = u64::from(minutes);
            let first = MIDNIGHT / MIN_MS / period;
            let len = f.zones.len() as u64;
            let k = first + (len + n as u64 - first % len) % len;
            let start = k * period + u64::from(offset);
            assert_eq!(flood::zone_of(f, start), Some(z));
            let at = db().zones.rows()[z.index()]
                .at
                .expect("a place in the world");
            let terrain = ZoneTerrain::generate_overworld(
                DEFAULT_WORLD_SEED,
                i32::from(at[0]),
                i32::from(at[1]),
            );
            let cfg = ZoneConfig {
                spawning: false,
                ..ZoneConfig::overworld(11)
            };
            let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
            w.set_zone(z);
            w.set_clock(start * MIN_MS);
            for _ in 0..40 {
                w.tick();
            }
            let placed = flood::status(&w).map_or(0, |s| s.chests().len());
            assert_eq!(
                placed,
                usize::from(rules.chests.count),
                "{}",
                db().zones.rows()[z.index()].key
            );
        }
    }
}
