//! Monster and boss variety (`docs/content/variety.md`): each new special on the shipped
//! content, and each boss phase change (barrier, summon, arena bursts, enrage). A teleport and
//! a forced special stand in for the walk: the rules are under test, not the chase.

use std::sync::OnceLock;

use rb_sim_content::common::{Element, MonsterRank};
use rb_sim_content::ids::{ClassId, MonsterId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;

use crate::rpg::build::CharacterSheet;
use crate::zone::state::{AiState, NONE};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::{combat, specials};
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::world::{ZoneConfig, ZoneEventKind, ZoneWorld, telegraph_shape};

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            Content::decode(&std::fs::read(path).unwrap()).unwrap()
        })
        .db
}

/// Open ground in the wilds, away from the town's safe area.
const AT: (f32, f32) = (90.0, 90.0);

fn mid(key: &str) -> MonsterId {
    MonsterId(db().monsters.find(key).unwrap() as u16)
}

struct Arena {
    w: ZoneWorld,
    a: u16,
}

impl Arena {
    fn new() -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
        let mut w = ZoneWorld::new(cfg, db(), t).unwrap();
        w.set_zone(ZoneId(db().zones.find("hearthmere").unwrap() as u16));
        let class = ClassId(db().classes.find("warden").unwrap() as u16);
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
        s.level = 40;
        let a = w.join_avatar(&s, AT.0 + 4.0, AT.1).unwrap();
        let mut me = Self { w, a };
        me.tick(2);
        me
    }

    /// The avatar stays alive and where it stands: a dummy to aim at.
    fn tick(&mut self, n: u32) {
        for _ in 0..n {
            let l = &mut self.w.avatars.life[usize::from(self.a)];
            l.hp = l.max_hp;
            l.invuln = 0.0;
            self.w.tick();
        }
    }

    fn spawn(&mut self, key: &str, rank: MonsterRank, dx: f32, dz: f32) -> usize {
        let r = self
            .w
            .spawn_monster(mid(key), rank, 40, AT.0 + dx, AT.1 + dz)
            .unwrap();
        usize::from(r.slot)
    }

    /// Hands the monster its target and starts its own special at once.
    fn start_special(&mut self, m: usize) {
        let d = db()
            .monsters
            .get(self.w.monsters.info[m].def.index())
            .unwrap();
        self.engage(m);
        self.w.monsters.ai[m].state = AiState::Special;
        specials::begin(&mut self.w, m, &d.special);
    }

    /// The monster has a grudge against the avatar: it keeps its target.
    fn engage(&mut self, m: usize) {
        self.w.monsters.ai[m].target = self.a;
        self.w.monsters.ai[m].provoked = true;
        self.w.monsters.threat[m].add(self.a, 1.0);
    }

    fn avatar_hp(&self) -> f32 {
        let l = &self.w.avatars.life[usize::from(self.a)];
        l.hp
    }

    fn live_with_group(&self, group: &str) -> usize {
        let g = db().spawn_groups.find(group).unwrap() as u16;
        (0..self.w.monsters.used.len())
            .filter(|&i| {
                self.w.monsters.used[i]
                    && !self.w.monsters.life[i].dead
                    && self.w.monsters.info[i].group == g
            })
            .count()
    }

    fn events(&self, kind: ZoneEventKind) -> usize {
        self.w.events().iter().filter(|e| e.kind == kind).count()
    }
}

fn dist(w: &ZoneWorld, m: usize, x: f32, z: f32) -> f32 {
    let p = w.monsters.pos[m];
    rb_sim_math::sqrt((p.x - x) * (p.x - x) + (p.z - z) * (p.z - z))
}

#[test]
fn charge_runs_its_lane_and_is_winded_after() {
    let mut s = Arena::new();
    let m = s.spawn("scrawlhorn", MonsterRank::Normal, -8.0, 0.0);
    let (x0, z0) = (s.w.monsters.pos[m].x, s.w.monsters.pos[m].z);
    s.start_special(m);
    s.tick(80);
    assert!(
        dist(&s.w, m, x0, z0) > 6.0,
        "the scrawlhorn ran at its target"
    );
    assert_ne!(s.w.monsters.ai[m].state, AiState::Special, "and is done");
}

#[test]
fn frenzy_hastens_its_kin_within_reach_and_not_a_stranger() {
    let mut s = Arena::new();
    let a = s.spawn("hatchhorn", MonsterRank::Normal, -6.0, 0.0);
    let near = s.spawn("hatchhorn", MonsterRank::Normal, -6.0, 3.0);
    let far = s.spawn("hatchhorn", MonsterRank::Normal, -6.0, 40.0);
    let other = s.spawn("scrawlhorn", MonsterRank::Normal, -6.0, -3.0);
    s.start_special(a);
    s.tick(40);
    assert!(s.w.monsters.life[a].frenzy > 0.0, "the caller is in frenzy");
    assert!(s.w.monsters.life[near].frenzy > 0.0, "so is its kin");
    assert_eq!(s.w.monsters.life[far].frenzy, 0.0, "out of reach it is not");
    assert_eq!(s.w.monsters.life[other].frenzy, 0.0, "nor is another kind");
    // It wears off.
    s.tick(20 * 8);
    assert_eq!(s.w.monsters.life[a].frenzy, 0.0);
}

#[test]
fn bulwark_blocks_the_front_and_not_the_back() {
    let mut s = Arena::new();
    let m = s.spawn("mantlet", MonsterRank::Normal, -3.0, 0.0);
    s.start_special(m);
    s.tick(1);
    assert!(s.w.monsters.life[m].shield, "the shield is up");
    // The mantlet faces the avatar (east of it): a blow from the front is mostly blocked.
    let hp = s.w.monsters.life[m].hp;
    combat::damage_monster(&mut s.w, m, 100, Some(s.a), Element::Physical, 0);
    let front = hp - s.w.monsters.life[m].hp;
    assert!(front < 30.0, "front blow {front} is blocked");
    // Walk the avatar round to its back.
    let p = s.w.monsters.pos[m];
    let (bx, bz) = (
        p.x + rb_sim_math::sin(p.yaw) * 3.0,
        p.z - rb_sim_math::cos(p.yaw) * 3.0,
    );
    let v = &mut s.w.avatars.mv[usize::from(s.a)];
    v.x = bx;
    v.z = bz;
    let hp = s.w.monsters.life[m].hp;
    combat::damage_monster(&mut s.w, m, 100, Some(s.a), Element::Physical, 0);
    let back = hp - s.w.monsters.life[m].hp;
    assert!(back > front * 2.0, "back blow {back} goes through");
    // It drops the shield when the hold is over.
    s.tick(20 * 5);
    assert!(!s.w.monsters.life[m].shield);
}

/// Issue #294: a Warded elite's barrier takes a whole hit, so its Damage event has a `value`
/// of 0. Such an event says what the barrier soaked; the client shows that, never a bare 0.
#[test]
fn a_hit_a_barrier_takes_whole_says_what_it_soaked() {
    let mut s = Arena::new();
    let m = s.spawn("mantlet", MonsterRank::Elite, -3.0, 0.0);
    let (hp, max_hp) = (s.w.monsters.life[m].hp, s.w.monsters.life[m].max_hp);
    // The barrier a Warded elite spawns with (spawner.rs).
    s.w.monsters.life[m].barrier = max_hp * 0.3;
    let hit = |s: &mut Arena, amount: u32| {
        let from = s.w.events().len();
        combat::damage_monster(&mut s.w, m, amount, Some(s.a), Element::Physical, 0);
        let e = *s.w.events()[from..]
            .iter()
            .find(|e| e.kind == ZoneEventKind::Damage)
            .unwrap();
        (e.value, e.b)
    };
    let barrier = s.w.monsters.life[m].barrier;
    assert!(barrier > 40.0, "the barrier is bigger than the first hit");
    assert_eq!(hit(&mut s, 40), (0, 40.0), "all of it soaked");
    assert_eq!(s.w.monsters.life[m].hp, hp, "no life lost");
    // The hit that breaks it: the rest reaches its life.
    let left = s.w.monsters.life[m].barrier;
    let over = left.ceil() as u32 + 20;
    let (value, soaked) = hit(&mut s, over);
    assert_eq!(soaked, left);
    assert!(value >= 19, "{value} got through");
    assert!(s.w.monsters.life[m].hp < hp);
    assert_eq!(hit(&mut s, 10), (10, 0.0), "no barrier, nothing soaked");
}

/// A Warded boss has half the barrier of an elite, at spawn and when it comes back.
#[test]
fn a_warded_boss_has_half_the_barrier_of_an_elite() {
    for (rank, share) in [(MonsterRank::Elite, 0.3), (MonsterRank::Boss, 0.15)] {
        let mut s = Arena::new();
        let m = s.spawn("mantlet", rank, -3.0, 0.0);
        s.w.monsters.info[m].affix_mask = s.w.keys.a.warded;
        s.w.monsters.life[m].barrier = 0.0;
        s.w.monsters.life[m].calm_t = 7.0;
        let mut back = 0.0;
        for _ in 0..20 * 5 {
            s.w.tick();
            let l = &s.w.monsters.life[m];
            back = l.barrier / l.max_hp;
            if back > 0.0 {
                break;
            }
        }
        assert!((back - share).abs() < 0.001, "{rank:?}: {back}");
    }
}

#[test]
fn burrow_is_untouchable_underground_and_hurts_where_it_surfaces() {
    let mut s = Arena::new();
    let m = s.spawn("rubworm", MonsterRank::Normal, -6.0, 0.0);
    s.start_special(m);
    s.tick(1);
    assert!(s.w.monsters.life[m].under, "it went under");
    let hp = s.w.monsters.life[m].hp;
    combat::damage_monster(&mut s.w, m, 500, Some(s.a), Element::Physical, 0);
    assert_eq!(s.w.monsters.life[m].hp, hp, "nothing reaches it down there");
    // It surfaces in the ring, under the avatar, and the avatar was in the ring.
    let before = s.avatar_hp();
    let mut hurt = false;
    for _ in 0..60 {
        s.w.avatars.life[usize::from(s.a)].hp = before;
        s.w.tick();
        if !s.w.monsters.life[m].under {
            hurt = s.w.avatars.life[usize::from(s.a)].hp < before;
            break;
        }
    }
    assert!(!s.w.monsters.life[m].under, "it came up");
    assert!(hurt, "the surfacing struck whoever stood in the ring");
    assert!(dist(&s.w, m, AT.0 + 4.0, AT.1) < 1.5, "at the ring");
}

#[test]
fn volley_fires_a_fan_of_shots() {
    let mut s = Arena::new();
    let m = s.spawn("candlewright", MonsterRank::Normal, -8.0, 0.0);
    s.start_special(m);
    let mut most = 0;
    for _ in 0..40 {
        s.tick(1);
        most = most.max(s.w.hazards.list.len());
    }
    assert_eq!(most, 3, "three shots in the air at once");
}

#[test]
fn summon_calls_its_group_up_to_the_cap() {
    let mut s = Arena::new();
    let m = s.spawn("needlewife", MonsterRank::Normal, -6.0, 0.0);
    s.start_special(m);
    s.tick(40);
    let first = s.live_with_group("needle_blots");
    assert!(first > 0, "blots came");
    // Again and again: never past the cap of 4.
    for _ in 0..5 {
        s.w.monsters.ai[m].state = AiState::Special;
        s.w.monsters.ai[m].scd = 0.0;
        s.start_special(m);
        s.tick(40);
    }
    assert!(s.live_with_group("needle_blots") <= 4, "capped");
}

/// A boss at `pct` of its health, with the avatar in sight.
fn boss_at(s: &mut Arena, key: &str, pct: f32) -> usize {
    let m = s.spawn(key, MonsterRank::Boss, -8.0, 0.0);
    s.engage(m);
    s.w.monsters.ai[m].state = AiState::Chase;
    let l = &mut s.w.monsters.life[m];
    l.hp = l.max_hp * pct;
    m
}

#[test]
fn phase_change_raises_a_barrier_and_calls_adds() {
    let mut s = Arena::new();
    // The Last Frame: phase 1 at 70% summons frame guards, phase 2 at 40% shields it.
    let m = boss_at(&mut s, "the_last_frame", 0.69);
    s.tick(2);
    assert_eq!(s.w.monsters.ai[m].phase, 1);
    assert!(s.live_with_group("frame_guards") > 0, "the guards came");

    s.w.monsters.life[m].hp = s.w.monsters.life[m].max_hp * 0.39;
    s.tick(2);
    assert_eq!(s.w.monsters.ai[m].phase, 2);
    let l = s.w.monsters.life[m];
    assert!(l.barrier >= l.max_hp * 0.14, "a barrier of 15% went up");
}

/// The `(value, flags)` of the Telegraph monster `key` winds its special up with, and its radius.
fn wind_up_of(key: &str) -> (u32, u8, f32) {
    let mut s = Arena::new();
    let m = s.spawn(key, MonsterRank::Normal, -8.0, 0.0);
    s.start_special(m);
    let e =
        s.w.events()
            .iter()
            .find(|e| e.kind == ZoneEventKind::Telegraph)
            .unwrap();
    (e.value, e.flags, s.w.monsters.info[m].radius)
}

#[test]
fn a_lane_is_sent_as_wide_as_its_hit() {
    // A charge reaches its body, an avatar's and 0.3 m to each side, rounded up to a decimetre.
    let (shape, half, radius) = wind_up_of("scrawlhorn");
    assert_eq!(shape, telegraph_shape::LANE);
    assert_eq!(
        f32::from(half),
        ((radius + AVATAR_RADIUS + 0.3) * 10.0).ceil()
    );
    // A shot: its 0.4 m and an avatar's 0.36 m.
    let (shape, half, _) = wind_up_of("wickmoth");
    assert_eq!((shape, half), (telegraph_shape::LANE, 8));
    // A volley of 3 at 0.32 rad: the outer shots 9 m out (2.98 m), and a shot's 0.76 m.
    let (shape, half, _) = wind_up_of("candlewright");
    assert_eq!((shape, half), (telegraph_shape::LANE, 38));
}

/// Whether a Bristlehog's charge down +x hurts an avatar that stands `(ahead, aside)` of its start,
/// and the length and half-width of the lane it was told.
fn roll_hits(ahead: f32, aside: f32) -> (bool, f32, f32) {
    let mut s = Arena::new();
    let m = s.spawn("bristlehog", MonsterRank::Normal, -6.0, 0.0);
    s.start_special(m);
    let e =
        *s.w.events()
            .iter()
            .find(|e| e.kind == ZoneEventKind::Telegraph)
            .unwrap();
    let a = usize::from(s.a);
    let mut hurt = false;
    for _ in 0..60 {
        let mv = &mut s.w.avatars.mv[a];
        (mv.x, mv.z) = (AT.0 - 6.0 + ahead, AT.1 + aside);
        s.tick(1);
        hurt |=
            s.w.events()
                .iter()
                .any(|e| e.kind == ZoneEventKind::Damage && e.other == s.a);
        if s.w.monsters.ai[m].state != AiState::Special || s.w.monsters.sp[m].phase == 2 {
            break;
        }
    }
    (hurt, e.a, f32::from(e.flags) / 10.0)
}

#[test]
fn a_charge_hits_the_lane_it_was_drawn_and_nothing_else() {
    let (hit, len, half) = roll_hits(5.0, 0.0);
    assert!(hit, "in the middle of the lane");
    // The drawn half-width is the hit's, rounded up to a decimetre.
    for (ahead, aside, want) in [
        (len - 0.1, 0.0, true),
        (len + 0.1, 0.0, false),
        (5.0, half - 0.15, true),
        (5.0, 0.15 - half, true),
        (5.0, half + 0.05, false),
        (-0.6, 0.0, false),
    ] {
        assert_eq!(
            roll_hits(ahead, aside).0,
            want,
            "{ahead} m ahead, {aside} m aside of a lane {len} x {half}"
        );
    }
}

#[test]
fn a_circle_carries_no_lane_width() {
    let (shape, half, _) = wind_up_of("slaghorn");
    assert_eq!((shape, half), (telegraph_shape::CIRCLE, 0));
}

#[test]
fn a_sector_is_sent_with_its_half_angle() {
    for (key, want) in [
        ("plumb_knight", 75),
        ("lock_box", 35),
        ("sketch_wyvern", 75),
    ] {
        let (shape, half, _) = wind_up_of(key);
        assert_eq!((shape, half), (telegraph_shape::SECTOR, want), "{key}");
    }
    // The Blot-Ogre slams all round it.
    let (shape, half, _) = wind_up_of("blot_ogre");
    assert_eq!((shape, half), (telegraph_shape::CIRCLE, 0));
}

/// Whether the slam of `key`, aimed down +x, hurts an avatar `d` metres from it and `deg` degrees
/// off its aim, and whether that avatar is stunned by it.
fn slam_hits(key: &str, d: f32, deg: f32) -> (bool, bool) {
    let mut s = Arena::new();
    let m = s.spawn(key, MonsterRank::Normal, 0.0, 0.0);
    s.start_special(m);
    let a = usize::from(s.a);
    let t = deg.to_radians();
    let (mut hurt, mut stunned) = (false, false);
    for _ in 0..60 {
        let mv = &mut s.w.avatars.mv[a];
        (mv.x, mv.z) = (
            AT.0 + d * rb_sim_math::cos(t),
            AT.1 + d * rb_sim_math::sin(t),
        );
        s.tick(1);
        hurt |=
            s.w.events()
                .iter()
                .any(|e| e.kind == ZoneEventKind::Damage && e.other == s.a);
        stunned |= s.w.avatars.statuses[a].has(s.w.keys.s.stun);
        if s.w.monsters.ai[m].state != AiState::Special || hurt {
            break;
        }
    }
    (hurt, stunned)
}

#[test]
fn a_slam_hits_the_sector_it_was_drawn_and_nothing_else() {
    // (reach, degrees to each side, stuns)
    for (key, r, half, stuns) in [
        ("plumb_knight", 3.0, 75.0, false),
        ("lock_box", 2.6, 35.0, true),
        ("sketch_wyvern", 3.4, 75.0, false),
    ] {
        for (d, deg, want) in [
            (r - 0.1, 0.0, true),
            (r + 0.1, 0.0, false),
            (r - 0.5, half - 2.0, true),
            (r - 0.5, 2.0 - half, true),
            (r - 0.5, half + 2.0, false),
            (r - 0.5, 180.0, false),
        ] {
            assert_eq!(
                slam_hits(key, d, deg),
                (want, want && stuns),
                "{key}: {d} m away, {deg} degrees aside"
            );
        }
    }
    assert_eq!(slam_hits("blot_ogre", 3.9, 180.0), (true, false));
}

/// The cloud of `key` at an avatar 4 m from it that then stands `d` from its middle: whether its
/// landing hurts, the seconds of its wind-up and of what it leaves, and that cloud's radius over
/// the radius that was drawn.
fn landing(key: &str, rank: MonsterRank, d: f32) -> (bool, f32, f32, f32) {
    let mut s = Arena::new();
    let m = s.spawn(key, rank, 0.0, 0.0);
    s.start_special(m);
    let e =
        *s.w.events()
            .iter()
            .find(|e| e.kind == ZoneEventKind::Telegraph)
            .unwrap();
    assert_eq!(e.value, telegraph_shape::CIRCLE);
    let mut hurt = false;
    let mut lies = (0.0, 0.0);
    for _ in 0..200 {
        let mv = &mut s.w.avatars.mv[usize::from(s.a)];
        (mv.x, mv.z) = (e.x + d, e.z);
        s.tick(1);
        let cloud = s.w.hazards.list.iter().find(|h| h.mult > 0.0);
        if let Some(h) = cloud {
            assert!((h.x - e.x).abs() < 0.01 && (h.z - e.z).abs() < 0.01);
            lies = (h.left, h.r);
            hurt =
                s.w.events()
                    .iter()
                    .any(|e| e.kind == ZoneEventKind::Damage && e.other == s.a);
            break;
        }
    }
    (hurt, e.b, lies.0, lies.1 / e.a)
}

#[test]
fn a_cloud_with_a_burst_lands_in_its_circle_and_stays_there() {
    // (what, its radius, wind-up and the seconds it lies)
    for (key, rank, r, wind, life) in [
        ("ink_drake", MonsterRank::Normal, 2.5, 1.2, 4.0),
        ("tatter_cloak", MonsterRank::Elite, 3.0, 1.2, 3.0),
    ] {
        let (inside, warn, left, share) = landing(key, rank, r - 0.1);
        assert!(inside, "{key}: inside {r}");
        assert!(!landing(key, rank, r + 0.1).0, "{key}: outside {r}");
        assert!((warn - wind).abs() < 0.02, "{key}: {warn} s to step out");
        assert!((left - life).abs() < 0.1, "{key}: it lies for {left} s");
        assert!(
            (share - 1.0).abs() < 0.001,
            "{key}: as wide as it was drawn"
        );
    }
    // Without a burst a cloud only lies there, as it did.
    assert!(!landing("chalkworm", MonsterRank::Normal, 0.5).0);
}

#[test]
fn a_tatter_cloak_throws_its_quill_at_whoever_is_near() {
    let mut s = Arena::new();
    let m = s.spawn("tatter_cloak", MonsterRank::Elite, 0.0, 0.0);
    s.engage(m);
    let (mut darts, mut seals) = (0, 0);
    for i in 0..20 * 40 {
        // Near for the first half, then out of the quill's reach.
        let p = s.w.monsters.pos[m];
        let mv = &mut s.w.avatars.mv[usize::from(s.a)];
        (mv.x, mv.z) = (p.x + if i < 400 { 3.0 } else { 7.0 }, p.z);
        s.tick(1);
        for e in s.w.events() {
            if e.kind == ZoneEventKind::Special {
                if i < 400 {
                    assert_eq!(e.value, 3, "a shot");
                    darts += 1;
                } else {
                    seals += u32::from(e.value == 2);
                }
            }
        }
    }
    assert!(darts >= 3 && seals >= 2, "{darts} darts, {seals} seals");
}

#[test]
fn a_lock_box_stays_where_it_stands_until_somebody_comes() {
    let mut s = Arena::new();
    let m = s.spawn("lock_box", MonsterRank::Normal, -20.0, 0.0);
    let (x, z) = (s.w.monsters.pos[m].x, s.w.monsters.pos[m].z);
    s.tick(20 * 30);
    assert!(dist(&s.w, m, x, z) < 0.05, "it did not wander");
    assert_eq!(s.w.monsters.ai[m].state, AiState::Idle);
    let mv = &mut s.w.avatars.mv[usize::from(s.a)];
    (mv.x, mv.z) = (x + 3.0, z);
    s.tick(2);
    assert_ne!(s.w.monsters.ai[m].state, AiState::Idle, "now it has");
}

#[test]
fn phase_bursts_mark_the_floor_before_they_hit() {
    let mut s = Arena::new();
    // The Undermarker: three circles from 33%... the phase below it brings four.
    let m = boss_at(&mut s, "undermarker", 0.32);
    s.tick(1);
    assert_eq!(s.w.monsters.ai[m].phase, 2);
    let mut telegraphs = 0;
    let mut most = 0;
    for _ in 0..30 {
        s.tick(1);
        telegraphs += s.events(ZoneEventKind::Telegraph);
        most = most.max(s.w.hazards.list.len());
    }
    assert!(
        telegraphs >= 4,
        "four circles were drawn ahead: {telegraphs}"
    );
    assert!(most >= 4, "and they lie on the floor: {most}");
}

#[test]
fn a_burst_hurts_whoever_stays_in_it() {
    let mut s = Arena::new();
    let m = boss_at(&mut s, "old_hog", 0.69);
    s.tick(1);
    assert_eq!(s.w.monsters.ai[m].phase, 1);
    // The first circle lands under the avatar, and it stands still.
    let before = s.avatar_hp();
    let mut lowest = before;
    for _ in 0..60 {
        s.w.tick();
        lowest = lowest.min(s.w.avatars.life[usize::from(s.a)].hp);
    }
    assert!(lowest < before, "the burst under it hurt");
}

#[test]
fn the_enrage_timer_hastens_the_boss() {
    let mut s = Arena::new();
    let m = boss_at(&mut s, "old_hog", 0.14);
    s.tick(2);
    assert_eq!(s.w.monsters.ai[m].phase, 3, "the last phase");
    assert!(s.live_with_group("hog_litter") > 0, "the litter came");
    // Past its enrage seconds the boss is faster still (45 s on).
    s.w.monsters.ai[m].phase_t = 44.9;
    let x0 = s.w.monsters.pos[m].x;
    s.tick(1);
    let early = (s.w.monsters.pos[m].x - x0).abs();
    s.w.monsters.ai[m].state = AiState::Chase;
    s.w.monsters.ai[m].phase_t = 46.0;
    let x1 = s.w.monsters.pos[m].x;
    s.tick(1);
    let late = (s.w.monsters.pos[m].x - x1).abs();
    assert!(late > early * 1.2, "enraged {late} vs {early}");
}

#[test]
fn a_new_phase_drops_a_held_stance() {
    let mut s = Arena::new();
    let m = boss_at(&mut s, "the_last_frame", 0.9);
    s.start_special(m);
    s.tick(1);
    assert!(s.w.monsters.life[m].shield);
    s.w.monsters.life[m].hp = s.w.monsters.life[m].max_hp * 0.5;
    s.tick(1);
    assert_eq!(s.w.monsters.ai[m].phase, 1);
    assert!(
        !s.w.monsters.life[m].shield,
        "the stance did not outlive its phase"
    );
    assert_ne!(s.w.monsters.ai[m].target, NONE);
}

#[test]
fn every_new_special_and_phase_is_in_the_content() {
    use rb_sim_content::items::SpecialKind::*;
    let mut seen = [false; 5];
    for m in db().monsters.rows() {
        let kinds = std::iter::once(&m.special)
            .chain(m.near_special.as_ref())
            .chain(m.phases.iter().filter_map(|p| p.special.as_ref()))
            .map(|s| s.kind);
        for k in kinds {
            match k {
                Volley => seen[0] = true,
                Summon => seen[1] = true,
                Burrow => seen[2] = true,
                Frenzy => seen[3] = true,
                Bulwark => seen[4] = true,
                _ => {}
            }
        }
    }
    assert_eq!(seen, [true; 5]);
}

/// The kinds of the specials a Bristlehog makes by itself in `s` seconds at an avatar that is `d`
/// metres from it whenever it makes none, the damage it dealt a second, and the world's hash.
/// Without `specials` it has its bite alone.
fn hog_fight(d: f32, s: u32, rank: MonsterRank, specials: bool) -> (Vec<u32>, f32, u64) {
    let mut a = Arena::new();
    let m = a.spawn("bristlehog", rank, -6.0, 0.0);
    let (mut kinds, mut dealt) = (Vec::new(), 0.0);
    for _ in 0..s * 20 {
        if a.w.monsters.ai[m].state != AiState::Special {
            let p = &mut a.w.monsters.pos[m];
            (p.x, p.z) = (AT.0 - 6.0, AT.1);
            let mv = &mut a.w.avatars.mv[usize::from(a.a)];
            (mv.x, mv.z) = (AT.0 - 6.0 + d, AT.1);
        }
        if !specials {
            a.w.monsters.ai[m].scd = 1.0;
        }
        a.engage(m);
        a.tick(1);
        for e in a.w.events() {
            match e.kind {
                ZoneEventKind::Special => kinds.push(e.value),
                ZoneEventKind::Damage if e.other == a.a => dealt += e.value as f32,
                _ => {}
            }
        }
    }
    (kinds, dealt / s as f32, a.w.state_hash())
}

#[test]
fn a_near_special_is_for_a_target_the_own_one_is_too_far_for() {
    use rb_sim_content::items::SpecialKind::{Charge, Slam};
    let (near, _, hash) = hog_fight(1.2, 40, MonsterRank::Normal, true);
    assert!(
        near.len() >= 4 && near.iter().all(|&k| k == Slam as u32),
        "{near:?}"
    );
    assert_eq!(hash, hog_fight(1.2, 40, MonsterRank::Normal, true).2);
    let (far, _, _) = hog_fight(6.0, 40, MonsterRank::Normal, true);
    assert!(
        far.len() >= 3 && far.iter().all(|&k| k == Charge as u32),
        "{far:?}"
    );
}

/// Whether a Bristlehog's burst hurts an avatar that stands `d` from it, the radius it was drawn
/// with and the seconds it was drawn for.
fn burst_hits(rank: MonsterRank, d: f32) -> (bool, f32, f32) {
    let mut s = Arena::new();
    let m = s.spawn("bristlehog", rank, -1.5, 0.0);
    s.engage(m);
    let def = db().monsters.get(s.w.monsters.info[m].def.index()).unwrap();
    let ai = &mut s.w.monsters.ai[m];
    ai.state = AiState::Special;
    ai.near = true;
    specials::begin(&mut s.w, m, def.near_special.as_ref().unwrap());
    let e =
        *s.w.events()
            .iter()
            .find(|e| e.kind == ZoneEventKind::Telegraph)
            .unwrap();
    assert_eq!(e.value, telegraph_shape::CIRCLE);
    let mut hurt = false;
    for t in 0..40 {
        // A blow pushes the body: the hit stays in the circle as it was drawn.
        if t == 5 {
            s.w.monsters.pos[m].z += 0.8;
        }
        let mv = &mut s.w.avatars.mv[usize::from(s.a)];
        (mv.x, mv.z) = (e.x + d, e.z);
        s.tick(1);
        if s.w.monsters.ai[m].state != AiState::Special {
            break;
        }
        hurt |=
            s.w.events()
                .iter()
                .any(|e| e.kind == ZoneEventKind::Damage && e.other == s.a);
    }
    (hurt, e.a, e.b)
}

#[test]
fn a_burst_hits_the_circle_it_was_drawn_and_nothing_else() {
    let (_, r, warn) = burst_hits(MonsterRank::Normal, 1.0);
    let (_, elder, _) = burst_hits(MonsterRank::Elite, 1.0);
    assert!((0.7..=0.9).contains(&warn), "{warn} s to step out");
    assert!(elder > r * 1.2, "an elder's is bigger: {elder} over {r}");
    for (rank, r) in [(MonsterRank::Normal, r), (MonsterRank::Elite, elder)] {
        assert!(burst_hits(rank, r - 0.1).0, "inside {r}");
        assert!(!burst_hits(rank, r + 0.1).0, "outside {r}");
    }
}

/// The burst takes the place of bites, it is no share on top: who stands still in it takes about
/// what the bites alone would do.
#[test]
fn a_burst_adds_no_damage_to_a_fight() {
    for rank in [MonsterRank::Normal, MonsterRank::Elite] {
        let bites = hog_fight(1.2, 150, rank, false).1;
        let both = hog_fight(1.2, 150, rank, true).1;
        assert!(
            (0.88..=1.12).contains(&(both / bites)),
            "{rank:?}: {both} a second over {bites}"
        );
    }
}
