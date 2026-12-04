//! The rules of mmo.md §11.9, on open country.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::{Element, PvpPolicy};
use rb_sim_content::ids::{ClassId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;

use super::*;
use crate::rpg::build::CharacterSheet;
use crate::zone::systems::pvp::{self, PvpRestore, can_damage, hit_avatar};
use crate::zone::systems::{pets, skills::CastRequest};
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZONE_SIZE, ZoneTerrain};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, event_flags};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

/// The zone and a spot of it with clear ground to the east, away from every site.
static COUNTRY: LazyLock<Ground> = LazyLock::new(|| ground(1));

/// The same of ow:0:0, which has a town.
static TOWN: LazyLock<Ground> = LazyLock::new(|| ground(0));

type Ground = (ZoneTerrain, f32, f32);

fn ground(zx: i32) -> Ground {
    let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, zx, 0);
    for i in -50..=50 {
        for j in -50..=50 {
            let (x, z) = (
                zx as f32 * ZONE_SIZE as f32 + i as f32 * 8.0,
                j as f32 * 8.0,
            );
            if (0..24).all(|d| t.is_walkable(x + d as f32, z))
                && t.sites()
                    .iter()
                    .all(|s| len2(s.x - x, s.z - z) > 60.0 * 60.0)
            {
                return (t, x, z);
            }
        }
    }
    panic!("no open ground");
}

fn db() -> &'static ContentDb {
    &CONTENT.db
}

#[derive(Clone, Copy, PartialEq)]
enum Who {
    Player,
    Wanderer,
    Scraper,
}
use Who::{Player, Scraper, Wanderer};

fn sheet(class: &str, level: u8) -> CharacterSheet {
    let mut rng = Pcg32::new(3, 1);
    let mut uid = 1;
    let class = ClassId(db().classes.find(class).unwrap() as u16);
    let mut s = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    s.level = level;
    s
}

fn join(w: &mut ZoneWorld, who: Who, class: &str, level: u8, at: (f32, f32), key: u64) -> usize {
    let a = w.join_avatar(&sheet(class, level), at.0, at.1).unwrap();
    w.set_pvp(
        a,
        &PvpRestore {
            key,
            wanderer: who != Player,
            scraper: who == Scraper,
            ..PvpRestore::default()
        },
    );
    usize::from(a)
}

/// Wardens two paces apart, keyed `100 + index`.
fn scene(who: &[(Who, u8)]) -> (ZoneWorld, Vec<usize>) {
    scene_on(&COUNTRY, who)
}

fn scene_on((t, x, z): &Ground, who: &[(Who, u8)]) -> (ZoneWorld, Vec<usize>) {
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(7)
    };
    let mut w = ZoneWorld::new(cfg, db(), t.clone()).unwrap();
    w.set_clock(1_800_000_000_000);
    let slots = who
        .iter()
        .enumerate()
        .map(|(i, &(k, level))| {
            let at = (x + i as f32 * 2.0, *z);
            join(&mut w, k, "warden", level, at, 100 + i as u64)
        })
        .collect();
    w.tick();
    (w, slots)
}

fn send(w: &mut ZoneWorld, a: usize, kind: ZoneCommandKind) {
    w.apply(&[ZoneCommand {
        avatar: a as u16,
        kind,
    }]);
}

fn hunt(w: &mut ZoneWorld, s: usize, p: usize) -> Vec<u32> {
    send(w, s, ZoneCommandKind::Hunt { target: p as u16 });
    run(w, 1)
}

/// The codes of the `Hunt` events of `ticks` ticks.
fn run(w: &mut ZoneWorld, ticks: u32) -> Vec<u32> {
    let mut codes = Vec::new();
    for _ in 0..ticks {
        w.tick();
        codes.extend(
            w.events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Hunt)
                .map(|e| e.value),
        );
    }
    codes
}

fn seconds(w: &ZoneWorld, s: f32) -> u32 {
    (s / w.dt()).ceil() as u32
}

/// An avatar is named, and gone after when `pursue`.
fn name(w: &mut ZoneWorld, a: usize, b: usize, pursue: bool) -> Vec<u32> {
    let target = w.avatar_ref(b as u16);
    assert!(target.is_some());
    send(w, a, ZoneCommandKind::Target { target, pursue });
    run(w, 1)
}

/// Blows until one lands (a dodge is a roll): what it dealt.
fn blow_of(w: &mut ZoneWorld, a: usize, b: usize, base: f32) -> f32 {
    for _ in 0..50 {
        let before = w.avatars.life[b].hp;
        hit_avatar(w, a, b, base, Element::Physical, &[], 1.0, 0.0);
        let dealt = before - w.avatars.life[b].hp;
        if dealt > 0.0 {
            return dealt;
        }
    }
    0.0
}

/// As many blows as it takes.
fn kill(w: &mut ZoneWorld, a: usize, b: usize) {
    while !w.avatars.life[b].dead {
        w.avatars.life[b].hp = w.avatars.life[b].hp.min(2.0);
        assert!(blow_of(w, a, b, 1e6) > 0.0);
    }
}

fn apart_by(w: &mut ZoneWorld, a: usize, b: usize, d: f32) {
    let at = w.avatars.mv[a];
    w.avatars.mv[b].x = at.x + d;
    w.avatars.mv[b].z = at.z;
}

#[test]
fn a_calm_scraper_takes_nothing_from_an_area_skill() {
    let (mut w, s) = scene(&[(Player, 15), (Scraper, 12), (Wanderer, 12)]);
    let (p, c) = (s[0], s[1]);
    let full = w.avatars.life[c].hp;
    for slot in [0, 1] {
        let life = w.avatars.life[p];
        w.set_vitals(p as u16, life.max_hp, 1e6);
        let at = w.avatars.mv[c];
        send(
            &mut w,
            p,
            ZoneCommandKind::Cast(CastRequest {
                slot,
                target: None,
                point: Some((at.x, at.z)),
            }),
        );
        assert_eq!(run(&mut w, 40), []);
    }
    assert_eq!(blow_of(&mut w, p, c, 1e6), 0.0);
    assert!(w.avatars.life[c].hp >= full && w.scraper_foe(c as u16).is_none());
    // To look at one is no attack.
    assert_eq!(name(&mut w, p, c, false), []);
    assert_eq!(w.targeted_avatar(p as u16), Some(c as u16));
    assert!(!can_damage(&w, p, c) && !can_damage(&w, c, p));
}

#[test]
fn a_hunt_warns_for_seven_seconds_then_fights() {
    // Level 13 is under the level floor of PvP.
    let (mut w, s) = scene(&[(Scraper, 12), (Player, 13), (Player, 13), (Scraper, 11)]);
    let (c, p) = (s[0], s[1]);
    assert_eq!(hunt(&mut w, c, p), [hunt_code::WARNED]);
    let e = w
        .events()
        .iter()
        .find(|e| e.kind == ZoneEventKind::Hunt)
        .unwrap();
    assert_eq!((e.actor, e.other), (p as u16, c as u16));
    assert!(can_damage(&w, p, c) && !can_damage(&w, c, p));
    let warn = seconds(&w, db().scrapers.warn_s);
    assert_eq!(run(&mut w, warn - 3), []);
    assert_eq!(run(&mut w, 4), [hunt_code::FIGHT]);
    assert!(can_damage(&w, p, c) && can_damage(&w, c, p));
    // Nobody else: another player, another Scraper.
    for other in [s[2], s[3]] {
        assert!(!can_damage(&w, c, other) && !can_damage(&w, other, c));
        assert!(!can_damage(&w, s[3], p) && !can_damage(&w, p, s[3]));
    }
    // No blow takes more than its cap.
    let max = w.avatars.life[p].max_hp;
    let dealt = blow_of(&mut w, c, p, 1e6);
    let cap = max * db().scrapers.blow_cap_player;
    assert!(dealt > 0.0 && dealt <= cap + 0.01);
    // Nor do many at once, whoever deals them: the rest of a life takes time.
    let more: f32 = (0..20).map(|_| blow_of(&mut w, c, p, 1e6)).sum();
    assert!(dealt + more <= cap * 2.0 + 20.0, "{dealt} {more} {max}");
    // A minute without a blow.
    let quiet = seconds(&w, db().scrapers.quiet_s);
    assert_eq!(run(&mut w, quiet + 2), [hunt_code::ESCAPED]);
    assert!(!can_damage(&w, p, c) && !can_damage(&w, c, p));
    assert_eq!(w.scraper_foe(c as u16), None);
}

#[test]
fn the_player_may_strike_first() {
    let (mut w, s) = scene(&[(Scraper, 12), (Player, 14)]);
    let (c, p) = (s[0], s[1]);
    assert_eq!(hunt(&mut w, c, p), [hunt_code::WARNED]);
    assert!(blow_of(&mut w, p, c, 5.0) > 0.0);
    assert!(can_damage(&w, c, p));
    assert_eq!(w.avatars.life[p].hp, w.avatars.life[p].max_hp);
    // It gives up when the service says so, and leaves the player alone then.
    let none = ZoneCommandKind::Hunt { target: NONE };
    send(&mut w, c, none);
    assert_eq!(run(&mut w, 1), [hunt_code::ESCAPED]);
    assert_eq!(hunt(&mut w, c, p), []);
    let rest = (db().scrapers.rest_s / w.dt()) as u64;
    w.tick += rest;
    assert_eq!(hunt(&mut w, c, p), [hunt_code::WARNED]);
}

#[test]
fn a_dialogue_left_open_is_no_shelter() {
    let (mut w, s) = scene(&[(Scraper, 12), (Player, 14)]);
    let (c, p) = (s[0], s[1]);
    let at = w.avatars.mv[p];
    let n = w.npcs.list.len() as u16;
    w.npcs.list.push(crate::zone::state::NpcSlot {
        role: 0,
        x: at.x + 3.0,
        z: at.z,
        ..crate::zone::state::NpcSlot::FREE
    });
    w.quests.dialog[p].dialogue = 0;
    w.quests.dialog[p].npc = n;
    assert_eq!(hunt(&mut w, c, p), []);
    // They walked off, and nothing closed it.
    w.avatars.mv[p].x = at.x - 10.0;
    assert_eq!(hunt(&mut w, c, p), [hunt_code::WARNED]);
}

#[test]
fn hunts_are_refused() {
    let none: [u32; 0] = [];
    let (mut w, s) = scene(&[
        (Scraper, 12),
        (Player, 12),
        (Wanderer, 15),
        (Player, 15),
        (Scraper, 12),
        (Scraper, 12),
        (Scraper, 20),
        (Player, 25),
    ]);
    let (c, p) = (s[0], s[3]);
    // Of the same level, a wanderer, a Scraper, nobody; by a player; above the band.
    for t in [s[1], s[2], s[6], 40, 60_000] {
        assert_eq!(hunt(&mut w, c, t), none, "{t}");
    }
    assert_eq!(hunt(&mut w, s[7], p), none);
    assert_eq!(hunt(&mut w, s[6], s[7]), none);
    // At half life.
    let life = w.avatars.life[p];
    w.avatars.life[p].hp = life.max_hp * 0.4;
    assert_eq!(hunt(&mut w, c, p), none);
    w.avatars.life[p].hp = life.max_hp;
    // Too far.
    let at = w.avatars.mv[p];
    apart_by(&mut w, c, p, db().scrapers.hunt_range + 1.0);
    assert_eq!(hunt(&mut w, c, p), none);
    w.avatars.mv[p] = at;
    // Under respawn protection.
    w.pvp.per[p].protect = 5.0;
    assert_eq!(hunt(&mut w, c, p), none);
    w.pvp.per[p].protect = 0.0;
    assert_eq!(hunt(&mut w, c, p), [hunt_code::WARNED]);
    // Hunted just now; and an engaged one has its foe already.
    assert_eq!(hunt(&mut w, s[4], p), none);
    assert_eq!(hunt(&mut w, c, s[7]), none);
    // With the rest over, the second is the last.
    w.tick += (db().scrapers.rest_s / w.dt()) as u64;
    assert_eq!(hunt(&mut w, s[4], p), [hunt_code::WARNED]);
    w.tick += (db().scrapers.rest_s / w.dt()) as u64;
    assert_eq!(hunt(&mut w, s[5], p), none);
}

#[test]
fn a_safe_area_ends_a_hunt_and_lets_none_begin() {
    let (mut w, s) = scene_on(&TOWN, &[(Scraper, 12), (Player, 14)]);
    let (c, p) = (s[0], s[1]);
    assert_eq!(hunt(&mut w, c, p), [hunt_code::WARNED]);
    let t = &TOWN.0;
    let town = t
        .sites()
        .iter()
        .find(|s| s.safe > 4.0 && t.is_walkable(s.x + 1.0, s.z))
        .expect("a safe site");
    let (x, z) = (town.x + 1.0, town.z);
    for a in [c, p] {
        w.avatars.mv[a].x = x;
        w.avatars.mv[a].z = z;
    }
    assert_eq!(run(&mut w, 2), [hunt_code::ESCAPED]);
    assert!(!can_damage(&w, p, c) && !can_damage(&w, c, p));
    w.tick += (db().scrapers.rest_s / w.dt()) as u64;
    assert_eq!(hunt(&mut w, c, p), []);
    assert_eq!(name(&mut w, p, c, true), []);
    assert!(!w.avatars.act[p].pursue);
}

#[test]
fn hearthmere_is_open_to_a_hunt_beyond_its_town() {
    let (mut w, s) = scene_on(&TOWN, &[(Scraper, 4), (Player, 6), (Player, 20)]);
    let (c, p, q) = (s[0], s[1], s[2]);
    w.set_zone(ZoneId(db().zones.find("hearthmere").unwrap() as u16));
    // Safe among players, as before.
    assert_eq!(pvp::policy(&w, p), PvpPolicy::Safe);
    assert!(!can_damage(&w, q, p) && !can_damage(&w, p, q));
    assert_eq!(hunt(&mut w, c, p), [hunt_code::WARNED]);
    // Its duel ground keeps its own rule.
    let (x, z) = (-36.0, -64.0);
    for a in [c, p] {
        w.avatars.mv[a].x = x;
        w.avatars.mv[a].z = z;
    }
    assert_eq!(run(&mut w, 2), [hunt_code::ESCAPED]);
}

#[test]
fn the_player_gets_away() {
    let (mut w, s) = scene(&[(Scraper, 12), (Player, 14)]);
    let (c, p) = (s[0], s[1]);
    hunt(&mut w, c, p);
    blow_of(&mut w, p, c, 5.0);
    let far = db().scrapers.escape_range + 5.0;
    let wait = seconds(&w, db().scrapers.escape_s);
    run(&mut w, 1);
    // Nearly, and back in reach: the count starts again.
    apart_by(&mut w, p, c, far);
    assert_eq!(run(&mut w, wait - 5), []);
    apart_by(&mut w, p, c, 10.0);
    assert_eq!(run(&mut w, 1), []);
    apart_by(&mut w, p, c, far);
    assert_eq!(run(&mut w, wait - 5), []);
    assert_eq!(run(&mut w, 10), [hunt_code::ESCAPED]);
}

#[test]
fn who_only_runs_is_let_go() {
    let (mut w, s) = scene(&[(Scraper, 12), (Player, 14)]);
    let (c, p) = (s[0], s[1]);
    hunt(&mut w, c, p);
    let step = db().scrapers.retreat_range * 0.6;
    // The Scraper keeps at their heels all the way.
    let flee = |w: &mut ZoneWorld| {
        w.avatars.mv[p].x += step;
        w.avatars.mv[c].x += step;
        run(w, 1)
    };
    assert_eq!(flee(&mut w), []);
    // A blow on the way: they are fighting, and it counts from here.
    assert!(blow_of(&mut w, p, c, 5.0) > 0.0);
    assert_eq!(flee(&mut w), []);
    assert_eq!(flee(&mut w), [hunt_code::ESCAPED]);
}

#[test]
fn a_kill_pays_and_is_no_pk() {
    let (mut w, s) = scene(&[(Scraper, 12), (Player, 14)]);
    let (c, p) = (s[0], s[1]);
    hunt(&mut w, c, p);
    kill(&mut w, p, c);
    assert!(w.avatars.life[c].dead);
    let at = |k: ZoneEventKind| w.events().iter().filter(move |e| e.kind == k);
    let codes: Vec<u32> = at(ZoneEventKind::Hunt).map(|e| e.value).collect();
    assert!(codes.contains(&hunt_code::SLAIN), "{codes:?}");
    assert_eq!(at(ZoneEventKind::Kill).count(), 1);
    assert!(at(ZoneEventKind::Xp).any(|e| e.actor == p as u16 && e.value > 0));
    assert!(w.drops().iter().count() > 0);
    assert_eq!((w.pk_points(p as u16), w.pk_kills().len()), (0, 0));
    assert!(w.pvp.per[p].aggressor <= 0.0);
    // The body is gone with the tick.
    w.tick();
    assert_eq!(w.monster_count(), 0);
    // A Scraper that falls unhurt by its foe pays nobody.
    let (mut w, s) = scene(&[(Scraper, 12), (Player, 14)]);
    hunt(&mut w, s[0], s[1]);
    w.avatars.life[s[0]].hp = 0.0;
    crate::zone::systems::combat::fall(&mut w, s[0], NONE, 0);
    assert!(w.events().iter().all(|e| e.kind != ZoneEventKind::Kill));
}

#[test]
fn a_player_it_kills_loses_what_a_monster_costs() {
    let (mut w, s) = scene(&[(Player, 14), (Scraper, 12)]);
    let (p, c) = (s[0], s[1]);
    name(&mut w, p, c, true);
    kill(&mut w, c, p);
    assert!(w.avatars.life[p].dead);
    let ends = |c: u32| {
        let hunts = w.events().iter().filter(|e| e.kind == ZoneEventKind::Hunt);
        hunts.filter(|e| e.value == c).count()
    };
    assert_eq!((ends(hunt_code::FELL), ends(hunt_code::ESCAPED)), (1, 0));
    assert_eq!((w.pk_points(c as u16), w.pk_kills().len()), (0, 0));
    assert!(w.drops().iter().all(|d| d.satchel), "only the purse falls");
    assert_eq!(w.scraper_foe(c as u16), None);
}

#[test]
fn provoking_names_it() {
    // A higher level fights back too, and stops 25 m away.
    let (mut w, s) = scene(&[(Player, 8), (Scraper, 12), (Player, 14), (Scraper, 11)]);
    let (p, c) = (s[0], s[1]);
    assert_eq!(name(&mut w, p, c, true), [hunt_code::PROVOKED]);
    assert!(can_damage(&w, p, c) && can_damage(&w, c, p));
    // Somebody else's fight: no name for it, and no provoking.
    let target = w.avatar_ref(c as u16);
    send(
        &mut w,
        s[2],
        ZoneCommandKind::Target {
            target,
            pursue: true,
        },
    );
    assert_eq!(run(&mut w, 1), []);
    assert_eq!(w.targeted_avatar(s[2] as u16), None);
    apart_by(&mut w, p, c, db().scrapers.outmatched_range + 1.0);
    assert_eq!(run(&mut w, 1), [hunt_code::ESCAPED]);
    assert_eq!(w.targeted_avatar(p as u16), None);

    // A cast that names it; and one calm Scraper of a lower level joins without a warning.
    let (mut w, s) = scene(&[(Player, 14), (Scraper, 12), (Scraper, 11), (Scraper, 10)]);
    let (p, c) = (s[0], s[1]);
    let target = w.avatar_ref(c as u16);
    send(
        &mut w,
        p,
        ZoneCommandKind::Cast(CastRequest {
            slot: 0,
            target,
            point: None,
        }),
    );
    assert_eq!(run(&mut w, 1), [hunt_code::PROVOKED]);
    assert_eq!(hunt(&mut w, s[2], p), [hunt_code::FIGHT]);
    assert!(can_damage(&w, s[2], p));
    assert_eq!(hunt(&mut w, s[3], p), []);
}

#[test]
fn both_walk_to_the_other_and_strike() {
    let (mut w, s) = scene(&[(Player, 14), (Scraper, 12)]);
    let (p, c) = (s[0], s[1]);
    apart_by(&mut w, p, c, 12.0);
    let full = (w.avatars.life[p].hp, w.avatars.life[c].hp);
    name(&mut w, p, c, true);
    name(&mut w, c, p, true);
    let hits = (0..seconds(&w, 8.0))
        .map(|_| {
            w.tick();
            let hit = |e: &&crate::zone::world::ZoneEvent| {
                e.kind == ZoneEventKind::Damage
                    && e.flags & (event_flags::TO_MONSTER | event_flags::FROM_MONSTER) == 0
            };
            let ev = w.events().iter().filter(hit);
            ev.fold((0, 0), |n, e| {
                if e.actor == p as u16 {
                    (n.0 + 1, n.1)
                } else {
                    (n.0, n.1 + 1)
                }
            })
        })
        .fold((0, 0), |n: (u32, u32), m| (n.0 + m.0, n.1 + m.1));
    assert!(hits.0 >= 3 && hits.1 >= 3, "{hits:?}");
    assert!(w.avatars.life[p].hp < full.0 && w.avatars.life[c].hp < full.1);
    assert!(apart(&w, p, c) < 4.0);
}

#[test]
fn a_companion_fights_only_the_engaged_one() {
    let (mut w, s) = scene(&[(Scraper, 12)]);
    let c = s[0];
    let p = join(
        &mut w,
        Player,
        "tamer",
        14,
        (COUNTRY.1 + 2.0, COUNTRY.2),
        200,
    );
    w.tick();
    let slot = (0..w.avatars.sheet[p].bar.len())
        .find(|&i| {
            w.avatars.sheet[p].bar[i]
                .and_then(|id| db().skills.get(id.index()))
                .is_some_and(|d| d.pet.is_some())
        })
        .expect("a companion");
    send(
        &mut w,
        p,
        ZoneCommandKind::Cast(CastRequest {
            slot: slot as u8,
            target: None,
            point: None,
        }),
    );
    run(&mut w, 60);
    let pet = (0..pets::PET_SLOTS)
        .map(|i| pets::Pets::slot_of(p, i))
        .find(|&i| w.pets.get(i).is_some_and(|x| x.live()))
        .expect("it stands out");
    let full = w.avatars.life[c].max_hp;
    run(&mut w, 90);
    assert!(w.avatars.life[c].hp >= full);
    // Its hunter is fair game at once, and the Scraper's blows reach the companion in the fight.
    name(&mut w, p, c, true);
    let mut bitten = false;
    for _ in 0..seconds(&w, 10.0) {
        // Its master only stands there.
        w.avatars.act[p].pursue = false;
        w.tick();
        bitten |= w.avatars.life[c].hp < full;
    }
    assert!(bitten, "pet {pet} never struck");
}

#[test]
fn a_reused_slot_inherits_nothing() {
    let (mut w, s) = scene(&[(Player, 14), (Scraper, 12)]);
    let (p, c) = (s[0], s[1]);
    name(&mut w, p, c, true);
    name(&mut w, c, p, true);
    let (old_p, old_c) = (w.avatar_ref(p as u16), w.avatar_ref(c as u16));
    let (x, z) = (COUNTRY.1, COUNTRY.2);
    // The player leaves; another takes the slot.
    w.leave(p as u16);
    assert_eq!(join(&mut w, Player, "warden", 14, (x, z), 300), p);
    assert_eq!(w.scraper_foe(c as u16), None);
    assert!(!can_damage(&w, p, c) && !can_damage(&w, c, p));
    assert_eq!(w.targeted_avatar(c as u16), None);
    assert_eq!(name(&mut w, p, c, true), [hunt_code::PROVOKED]);
    assert_ne!(w.avatar_ref(p as u16), old_p);
    // The Scraper leaves; another takes its slot.
    w.leave(c as u16);
    assert_eq!(join(&mut w, Scraper, "warden", 12, (x + 2.0, z), 301), c);
    w.tick();
    assert!(!can_damage(&w, p, c) && !can_damage(&w, c, p));
    assert_eq!(w.scraper_foe(c as u16), None);
    assert_ne!(w.avatar_ref(c as u16), old_c);
    assert_eq!(w.targeted_avatar(p as u16), None);
    // A relog is no way out of the rest.
    assert_eq!(hunt(&mut w, c, p), [hunt_code::WARNED]);
    w.leave(p as u16);
    assert_eq!(join(&mut w, Player, "warden", 14, (x, z), 300), p);
    w.tick();
    assert_eq!(hunt(&mut w, c, p), []);
}

#[test]
fn plain_wanderers_and_scrapers_leave_each_other_alone() {
    let (mut w, s) = scene(&[(Wanderer, 25), (Wanderer, 25), (Player, 25), (Scraper, 12)]);
    for &a in &s {
        w.pvp.per[a].mode = pvp::PkMode::FreeKill;
    }
    let none: [u32; 0] = [];
    assert_eq!(hunt(&mut w, s[0], s[2]), none);
    assert_eq!(hunt(&mut w, s[3], s[0]), none);
    assert!(w.avatar_ref(s[0] as u16).is_none());
    for &a in &s {
        for &b in &s {
            // The player's Free-kill is the only fight (pvp/tests.rs).
            assert_eq!(
                can_damage(&w, a, b),
                a == s[2] && (b == s[0] || b == s[1]),
                "{a} {b}"
            );
        }
    }
}
