//! PvP and PK in the zone sim (MMO P27, `docs/specs/mmo.md` §15): the `can_damage` table for every
//! pair of modes, safe, pve and war areas, mode switching, PK point decay outside and inside the
//! jail, name colours, the jail door, town guards, duels and vendettas.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::{NpcRole, PvpPolicy};
use rb_sim_content::ids::ClassId;
use rb_sim_content::ids::ZoneId;
use rb_sim_content::world::{AreaKind, AreaShape};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::pvp::{
    self, DECAY_S, DuelPhase, JAIL_DECAY_S, NameColour, PkMode, PvpOp, PvpRestore, VENDETTA_GOLD,
    VENDETTA_MS, refused as pvp_refused,
};
use rb_sim_world::zone::systems::quests::{QuestLog, QuestSlot};
use rb_sim_world::zone::systems::skills::CastRequest;
use rb_sim_world::zone::systems::spawner;
use rb_sim_world::zone::systems::vendors::Goods;
use rb_sim_world::zone::systems::zones::{EXIT_RANGE, entry_point, refused};
use rb_sim_world::zone::terrain::{
    DEFAULT_WORLD_SEED, DungeonRoomKind, DungeonTheme, SiteNpcRole, ZONE_HALF, ZONE_SIZE,
    ZoneTerrain,
};
use rb_sim_world::zone::{
    InputFrame, NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEntry, ZoneEventKind,
    ZoneTarget, ZoneWorld, event_flags,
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

/// The town zone (hearthmere, wardens and a safe ring).
static OW_0_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0));
/// Open country for fights.
static OW_1_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));
/// The jail's crypt (theme 0, like `rb_game_host` builds it).
static JAIL: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_dungeon(0x4A41_494C, DungeonTheme::from_u8(0)));

const NOW_MS: u64 = 1_800_000_000_000;

fn db() -> &'static ContentDb {
    &CONTENT.db
}

fn sheet(level: u8) -> CharacterSheet {
    let mut rng = Pcg32::new(3, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), ClassId(0), &mut rng, &mut uid);
    s.level = level;
    s
}

fn world_with(t: &ZoneTerrain, cfg: ZoneConfig) -> ZoneWorld {
    let mut w = ZoneWorld::new(cfg, db(), t.clone()).unwrap();
    w.set_clock(NOW_MS);
    w
}

fn world(t: &ZoneTerrain) -> ZoneWorld {
    world_with(
        t,
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(7)
        },
    )
}

fn jail_world() -> ZoneWorld {
    world_with(
        &JAIL,
        ZoneConfig {
            jail: true,
            ..ZoneConfig::dungeon(7)
        },
    )
}

/// A walkable point of `t` (ow:1:0, centred on `x = ZONE_SIZE`) with open ground around it, far
/// from every site (no safe ring, no guard).
fn open_ground(t: &ZoneTerrain) -> (f32, f32) {
    let cx = ZONE_SIZE as f32;
    for i in -50..=50 {
        for j in -50..=50 {
            let (x, z) = (cx + i as f32 * 8.0, j as f32 * 8.0);
            let clear = (-3..=3).all(|dx| {
                (-3..=3).all(|dz| t.is_walkable(x + dx as f32 * 2.0, z + dz as f32 * 2.0))
            });
            let far = t
                .sites()
                .iter()
                .all(|s| len2(s.x - x, s.z - z) > 60.0 * 60.0);
            if clear && far {
                return (x, z);
            }
        }
    }
    panic!("no open ground");
}

/// Joins `levels.len()` avatars 2 units apart on open ground of `w` and ticks once.
fn join_open(w: &mut ZoneWorld, levels: &[u8]) -> Vec<u16> {
    let (x, z) = open_ground(w.terrain());
    let slots: Vec<u16> = levels
        .iter()
        .enumerate()
        .map(|(i, &l)| w.join_avatar(&sheet(l), x + i as f32 * 2.0, z).unwrap())
        .collect();
    w.tick();
    for &s in &slots {
        assert_eq!(pvp::policy(w, s as usize), PvpPolicy::Normal);
    }
    slots
}

fn set_mode(w: &mut ZoneWorld, a: u16, mode: PkMode, guild: u32) {
    w.set_pvp(
        a,
        &PvpRestore {
            mode: mode as u8,
            key: u64::from(a) + 100,
            guild,
            guild_house: NONE,
            ..PvpRestore::default()
        },
    );
}

fn set_log(w: &mut ZoneWorld, a: u16, house: u16, points: i16) {
    w.set_quests(
        a,
        &QuestLog {
            house,
            pk_points: points,
            ..QuestLog::default()
        },
    );
}

fn points(w: &ZoneWorld, a: u16) -> i16 {
    w.quests(a).unwrap().pk_points
}

fn op(w: &mut ZoneWorld, a: u16, op: PvpOp) {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Pvp(op),
    }]);
}

fn ticks(w: &mut ZoneWorld, n: u32) {
    for _ in 0..n {
        w.tick();
    }
}

fn events_of(w: &ZoneWorld, kind: ZoneEventKind, a: u16) -> Vec<(u32, u8)> {
    w.events()
        .iter()
        .filter(|e| e.kind == kind && e.actor == a)
        .map(|e| (e.value, e.flags))
        .collect()
}

fn can(w: &ZoneWorld, a: u16, b: u16) -> bool {
    pvp::can_damage(w, a as usize, b as usize)
}

// ---------------------------------------------------------------------------------------------
// The mode table

/// Who stands next to whom in one row of the table.
#[derive(Clone, Copy, Debug)]
struct Pair {
    same_party: bool,
    same_guild: bool,
    /// The houses of the attacker and the defender (`NONE`: no house).
    houses: (u16, u16),
}

/// §15.1, written from the spec and not from the code.
fn expected(att: PkMode, def: PkMode, p: Pair) -> bool {
    let peace = def == PkMode::Peace;
    match att {
        PkMode::Peace => false,
        PkMode::Party => !peace && !p.same_party,
        PkMode::Guild => !peace && !p.same_guild,
        PkMode::Faction => {
            let (ha, hb) = p.houses;
            !peace && ha != NONE && hb != NONE && ha != hb
        }
        PkMode::FreeKill => !p.same_party,
    }
}

#[test]
fn every_mode_pair_follows_the_table() {
    let pairs = [
        Pair {
            same_party: false,
            same_guild: false,
            houses: (1, 2),
        },
        Pair {
            same_party: true,
            same_guild: false,
            houses: (1, 2),
        },
        Pair {
            same_party: false,
            same_guild: true,
            houses: (1, 1),
        },
        Pair {
            same_party: false,
            same_guild: false,
            houses: (NONE, NONE),
        },
    ];
    let mut w = world(&OW_1_0);
    let s = join_open(&mut w, &[25, 25]);
    let (a, b) = (s[0], s[1]);
    let mut checked = 0;
    for p in pairs {
        w.set_party(a, if p.same_party { 7 } else { 0 });
        w.set_party(b, if p.same_party { 7 } else { 0 });
        set_log(&mut w, a, p.houses.0, 0);
        set_log(&mut w, b, p.houses.1, 0);
        for ma in PkMode::ALL {
            for mb in PkMode::ALL {
                set_mode(&mut w, a, ma, if p.same_guild { 9 } else { 1 });
                set_mode(&mut w, b, mb, if p.same_guild { 9 } else { 2 });
                assert_eq!(
                    can(&w, a, b),
                    expected(ma, mb, p),
                    "{ma:?} → {mb:?} in {p:?}"
                );
                assert_eq!(
                    can(&w, b, a),
                    expected(mb, ma, p),
                    "{mb:?} → {ma:?} in {p:?}"
                );
                checked += 2;
            }
        }
    }
    assert_eq!(checked, 4 * 25 * 2);
}

#[test]
fn players_below_level_20_are_out_of_pvp() {
    let mut w = world(&OW_1_0);
    let s = join_open(&mut w, &[25, 19]);
    let (a, b) = (s[0], s[1]);
    set_mode(&mut w, a, PkMode::FreeKill, 0);
    set_mode(&mut w, b, PkMode::FreeKill, 0);
    // The save's mode is dropped below level 20.
    assert_eq!(w.pvp(b).unwrap().mode, PkMode::Peace);
    assert!(!can(&w, a, b));
    assert!(!can(&w, b, a));
    op(&mut w, b, PvpOp::Mode(PkMode::Party));
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, b),
        vec![(0, pvp_refused::LEVEL)]
    );
}

// ---------------------------------------------------------------------------------------------
// Areas

/// A safe town spot of `t` (a site with a safe ring) and an open point 2 units from it.
fn town(t: &ZoneTerrain) -> (f32, f32) {
    for s in t.sites() {
        if s.safe > 4.0 && t.is_walkable(s.x + 1.0, s.z) && t.is_walkable(s.x + 3.0, s.z) {
            return (s.x + 1.0, s.z);
        }
    }
    panic!("no town");
}

#[test]
fn nobody_is_hurt_in_a_safe_area_and_modes_switch_at_once() {
    let mut w = world(&OW_0_0);
    let (x, z) = town(&OW_0_0);
    let a = w.join_avatar(&sheet(30), x, z).unwrap();
    let b = w.join_avatar(&sheet(30), x + 2.0, z).unwrap();
    w.tick();
    assert!(w.avatars().life[a as usize].safe);
    assert_eq!(pvp::policy(&w, a as usize), PvpPolicy::Safe);
    set_mode(&mut w, a, PkMode::FreeKill, 0);
    set_mode(&mut w, b, PkMode::FreeKill, 0);
    assert!(!can(&w, a, b));
    assert!(!can(&w, b, a));
    // A vendetta does not reach into town either.
    let mut g = Goods::new();
    g.gold = VENDETTA_GOLD;
    w.set_goods(a, &g);
    op(&mut w, a, PvpOp::Vendetta { target: b });
    w.tick();
    assert_eq!(events_of(&w, ZoneEventKind::Vendetta, a).len(), 1);
    assert!(!can(&w, a, b));
    // No channel in town: Peace → Party is instant.
    op(&mut w, b, PvpOp::Mode(PkMode::Peace));
    w.tick();
    op(&mut w, b, PvpOp::Mode(PkMode::Party));
    w.tick();
    assert_eq!(w.pvp(b).unwrap().mode, PkMode::Party);
    assert_eq!(
        events_of(&w, ZoneEventKind::PkMode, b),
        vec![(PkMode::Party as u32, 0)]
    );
    // And a duel is refused: towns are safe (no content zone set, so no zone-wide rule).
    op(&mut w, a, PvpOp::Duel { target: b });
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, a),
        vec![(0, pvp_refused::TOWN)]
    );
}

#[test]
fn dungeons_and_the_jail_are_pve() {
    for mut w in [world_with(&JAIL, ZoneConfig::dungeon(7)), jail_world()] {
        let r = *w
            .terrain()
            .dungeon_rooms()
            .iter()
            .find(|r| r.kind == DungeonRoomKind::Entrance)
            .unwrap();
        let a = w.join_avatar(&sheet(30), r.x, r.z).unwrap();
        let b = w.join_avatar(&sheet(30), r.x, r.z).unwrap();
        w.tick();
        set_mode(&mut w, a, PkMode::FreeKill, 0);
        set_mode(&mut w, b, PkMode::FreeKill, 0);
        assert_eq!(pvp::policy(&w, a as usize), PvpPolicy::Pve);
        assert!(!can(&w, a, b));
    }
}

#[test]
fn houses_fight_in_a_war_area_whatever_their_mode() {
    // A content area with the `war` policy (a territory during its war reads the same way).
    let (area, (cx, cz, r)) = db()
        .areas
        .rows()
        .iter()
        .find_map(|a| match (a.pvp, &a.shape) {
            (Some(PvpPolicy::War), AreaShape::Circle { x, z, r }) => Some((a, (*x, *z, *r))),
            _ => None,
        })
        .expect("a war area");
    let half = ZONE_HALF as f32;
    let size = ZONE_SIZE as f32;
    let (zx, zz) = (
        ((cx + half) / size).floor() as i32,
        ((cz + half) / size).floor() as i32,
    );
    let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, zx, zz);
    let mut w = world(&t);
    w.set_zone(area.zone);
    // A spot of the circle off every safe ring, with room for three.
    let mut s = Vec::new();
    'find: for i in -8..=8 {
        for j in -8..=8 {
            let (x, z) = (cx + i as f32 * r / 10.0, cz + j as f32 * r / 10.0);
            if len2(x - cx, z - cz) > (r - 6.0) * (r - 6.0)
                || !(0..3).all(|k| t.is_walkable(x + k as f32 * 2.0, z))
            {
                continue;
            }
            s = (0..3)
                .map(|k| w.join_avatar(&sheet(25), x + k as f32 * 2.0, z).unwrap())
                .collect();
            w.tick();
            if s.iter()
                .all(|&a| pvp::policy(&w, a as usize) == PvpPolicy::War)
            {
                break 'find;
            }
            for &a in &s {
                w.leave(a);
            }
            w.tick();
            s.clear();
        }
    }
    assert_eq!(s.len(), 3, "no open spot in the war area");
    set_log(&mut w, s[0], 1, 0);
    set_log(&mut w, s[1], 2, 0);
    set_log(&mut w, s[2], 1, 0);
    assert!(can(&w, s[0], s[1]), "other houses, both in Peace");
    assert!(can(&w, s[1], s[0]));
    assert!(!can(&w, s[0], s[2]), "same house");
}

// ---------------------------------------------------------------------------------------------
// Switching modes

#[test]
fn leaving_peace_takes_a_channel_then_a_cooldown() {
    let mut w = world(&OW_1_0);
    let s = join_open(&mut w, &[25]);
    let a = s[0];
    op(&mut w, a, PvpOp::Mode(PkMode::Party));
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PkMode, a),
        vec![(PkMode::Party as u32, 1)]
    );
    assert_eq!(w.pvp(a).unwrap().mode, PkMode::Peace);
    let hz = 20;
    ticks(&mut w, (pvp::CHANNEL_S as u32) * hz - 2);
    assert_eq!(w.pvp(a).unwrap().mode, PkMode::Peace);
    ticks(&mut w, 3);
    assert_eq!(w.pvp(a).unwrap().mode, PkMode::Party);
    // Another combat mode right away: the 10 s cooldown.
    op(&mut w, a, PvpOp::Mode(PkMode::Guild));
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, a),
        vec![(0, pvp_refused::COOLDOWN)]
    );
    // Faction needs a house.
    ticks(&mut w, pvp::COOLDOWN_S as u32 * hz);
    op(&mut w, a, PvpOp::Mode(PkMode::Faction));
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, a),
        vec![(0, pvp_refused::NO_HOUSE)]
    );
    // No PvP for 60 s: back to Peace at once.
    op(&mut w, a, PvpOp::Mode(PkMode::Peace));
    w.tick();
    assert_eq!(w.pvp(a).unwrap().mode, PkMode::Peace);
}

// ---------------------------------------------------------------------------------------------
// Points, decay and names

#[test]
fn name_colours_follow_points_and_mode() {
    let mut w = world(&OW_1_0);
    let a = join_open(&mut w, &[25])[0];
    assert_eq!(w.name_colour(a), NameColour::White);
    set_mode(&mut w, a, PkMode::FreeKill, 0);
    assert_eq!(w.name_colour(a), NameColour::Orange);
    set_mode(&mut w, a, PkMode::Peace, 0);
    for (p, c) in [
        (1, NameColour::Red),
        (4, NameColour::Red),
        (5, NameColour::DarkRed),
        (9, NameColour::DarkRed),
        (0, NameColour::White),
    ] {
        set_log(&mut w, a, NONE, p);
        assert_eq!(w.name_colour(a), c, "{p} points");
    }
}

#[test]
fn red_names_lose_a_point_per_two_hours_online() {
    let mut w = world(&OW_1_0);
    let a = join_open(&mut w, &[25])[0];
    set_log(&mut w, a, NONE, 2);
    // One second short of a point, as the save left it.
    w.set_pvp(
        a,
        &PvpRestore {
            decay_s: DECAY_S - 1,
            ..PvpRestore::default()
        },
    );
    ticks(&mut w, 15);
    assert_eq!(points(&w, a), 2);
    assert_eq!(w.pk_decay_s(a), DECAY_S - 1);
    ticks(&mut w, 10);
    assert_eq!(points(&w, a), 1);
    assert_eq!(w.name_colour(a), NameColour::Red);
    // The jail's 10 minutes do not count out here.
    w.set_pvp(
        a,
        &PvpRestore {
            decay_s: JAIL_DECAY_S,
            ..PvpRestore::default()
        },
    );
    ticks(&mut w, 40);
    assert_eq!(points(&w, a), 1);
    // A clean name does not count.
    set_log(&mut w, a, NONE, 0);
    ticks(&mut w, 2);
    assert_eq!(w.pk_decay_s(a), 0);
}

#[test]
fn the_jail_takes_a_point_every_ten_minutes() {
    let mut w = jail_world();
    let r = *w
        .terrain()
        .dungeon_rooms()
        .iter()
        .find(|r| r.kind == DungeonRoomKind::Entrance)
        .unwrap();
    let a = w.join_avatar(&sheet(25), r.x, r.z).unwrap();
    set_log(&mut w, a, NONE, 2);
    w.set_pvp(
        a,
        &PvpRestore {
            decay_s: JAIL_DECAY_S - 1,
            ..PvpRestore::default()
        },
    );
    ticks(&mut w, 25);
    assert_eq!(points(&w, a), 1);
    ticks(&mut w, JAIL_DECAY_S * 20 + 5);
    assert_eq!(points(&w, a), 0);
}

#[test]
fn waystones_refuse_red_names_of_three_points() {
    let mut w = world(&OW_0_0);
    let (x, z) = town(&OW_0_0);
    let a = w.join_avatar(&sheet(25), x, z).unwrap();
    w.tick();
    set_log(&mut w, a, NONE, 3);
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Travel { zx: 1, zz: 0 },
    }]);
    w.tick();
    let refusals: Vec<(u32, u8)> = events_of(&w, ZoneEventKind::TransferRefused, a);
    assert_eq!(refusals, vec![(3, refused::OUTLAW)]);
    assert!(w.transfers().is_empty());
}

// ---------------------------------------------------------------------------------------------
// The jail door

/// Where a jailed avatar arrives (`ZoneEntry::Start`, south of the entrance) and the entrance.
fn arrival_and_door(w: &ZoneWorld) -> ((f32, f32), (f32, f32)) {
    let t = w.terrain();
    let r = t
        .dungeon_rooms()
        .iter()
        .find(|r| r.kind == DungeonRoomKind::Entrance)
        .unwrap();
    let at = entry_point(t, ZoneEntry::Start, 0);
    assert!(len2(at.0 - r.x, at.1 - r.z) > EXIT_RANGE * EXIT_RANGE);
    (at, (r.x, r.z))
}

/// Walks avatar `a` onto `(tx, tz)` until it is refused, leaves or `n` ticks ran.
fn walk_to(w: &mut ZoneWorld, a: u16, (tx, tz): (f32, f32), n: u32) {
    for _ in 0..n {
        let mv = w.avatars().mv[a as usize];
        let (dx, dz) = (tx - mv.x, tz - mv.z);
        let l = len2(dx, dz).max(1e-6);
        let inv = 1.0 / rb_sim_math::sqrt(l);
        w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Input(InputFrame {
                move_x: dx * inv,
                move_z: dz * inv,
                flags: 0,
            }),
        }]);
        w.tick();
        if !w.transfers().is_empty() || !events_of(w, ZoneEventKind::TransferRefused, a).is_empty()
        {
            return;
        }
    }
}

#[test]
fn the_jail_door_stays_shut_until_the_sheet_is_clean() {
    for (pts, open) in [(2, false), (0, true)] {
        let mut w = jail_world();
        let ((x, z), door) = arrival_and_door(&w);
        let a = w.join_avatar(&sheet(25), x, z).unwrap();
        set_log(&mut w, a, NONE, pts);
        w.tick();
        walk_to(&mut w, a, door, 120);
        if open {
            let out = w.transfers().first().copied().expect("left the jail");
            assert_eq!(out.target, ZoneTarget::Exit);
        } else {
            assert!(w.transfers().is_empty());
            assert_eq!(
                events_of(&w, ZoneEventKind::TransferRefused, a),
                vec![(2, refused::SENTENCE)]
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Guards

/// A point 3 units from a town guard (a content guard or a site warden) inside a safe ring.
fn by_a_guard(w: &ZoneWorld) -> (f32, f32) {
    let spots: Vec<(f32, f32)> = w
        .npcs()
        .list
        .iter()
        .filter(|n| match n.npc {
            Some(id) => db().npcs.get(id.index()).unwrap().role == NpcRole::Guard,
            None => n.role == SiteNpcRole::Warden as u8,
        })
        .map(|n| (n.x, n.z))
        .collect();
    for (nx, nz) in spots {
        for (dx, dz) in [(3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)] {
            let (x, z) = (nx + dx, nz + dz);
            if !w.terrain().is_walkable(x, z) {
                continue;
            }
            let in_town = w
                .terrain()
                .sites()
                .iter()
                .any(|s| s.safe > 0.0 && len2(s.x - x, s.z - z) < s.safe * s.safe);
            if in_town {
                return (x, z);
            }
        }
    }
    panic!("no guard in a safe ring");
}

/// Ticks until avatar `a` leaves or `n` ticks ran; whether a guard killed it on the way.
fn wait_for_guard(w: &mut ZoneWorld, a: u16, n: u32) -> bool {
    let mut killed = false;
    for _ in 0..n {
        w.tick();
        killed |= w.events().iter().any(|e| {
            e.kind == ZoneEventKind::AvatarDied
                && e.actor == a
                && e.flags & event_flags::FROM_GUARD != 0
        });
        if !w.transfers().is_empty() {
            break;
        }
    }
    killed
}

#[test]
fn guards_strike_red_names_and_jail_dark_red_ones() {
    for (pts, killed, jailed) in [(2, false, false), (3, true, false), (5, true, true)] {
        let mut w = world(&OW_0_0);
        let (x, z) = by_a_guard(&w);
        let a = w.join_avatar(&sheet(25), x, z).unwrap();
        set_log(&mut w, a, NONE, pts);
        let got = wait_for_guard(&mut w, a, 20 * 40);
        assert_eq!(got, killed, "{pts} points");
        match w.transfers().first() {
            Some(out) => {
                assert!(jailed, "{pts} points");
                assert_eq!(out.target, ZoneTarget::Jail);
            }
            None => assert!(!jailed, "{pts} points"),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Duels and vendettas

#[test]
fn a_duel_lets_two_peace_players_fight() {
    let mut w = world(&OW_1_0);
    let s = join_open(&mut w, &[25, 25, 25]);
    let (a, b, c) = (s[0], s[1], s[2]);
    assert!(!can(&w, a, b));
    op(&mut w, a, PvpOp::Duel { target: b });
    w.tick();
    // C cannot answer an invite to B.
    op(
        &mut w,
        c,
        PvpOp::DuelAnswer {
            from: a,
            accept: true,
        },
    );
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, c),
        vec![(0, pvp_refused::TARGET)]
    );
    op(
        &mut w,
        b,
        PvpOp::DuelAnswer {
            from: a,
            accept: true,
        },
    );
    w.tick();
    assert_eq!(w.pvp(a).unwrap().duel.phase, DuelPhase::Countdown);
    assert!(!can(&w, a, b), "not during the countdown");
    ticks(&mut w, pvp::DUEL_COUNTDOWN_S as u32 * 20 + 2);
    assert_eq!(w.pvp(a).unwrap().duel.phase, DuelPhase::Fight);
    assert!(can(&w, a, b));
    assert!(can(&w, b, a));
    assert!(!can(&w, c, a), "the duel is theirs");
}

#[test]
fn a_declined_duel_ends() {
    let mut w = world(&OW_1_0);
    let s = join_open(&mut w, &[25, 25]);
    op(&mut w, s[0], PvpOp::Duel { target: s[1] });
    w.tick();
    op(
        &mut w,
        s[1],
        PvpOp::DuelAnswer {
            from: s[0],
            accept: false,
        },
    );
    w.tick();
    assert_eq!(w.pvp(s[0]).unwrap().duel.phase, DuelPhase::None);
    assert!(!can(&w, s[0], s[1]));
}

#[test]
fn a_vendetta_hunts_one_target_for_thirty_minutes() {
    let mut w = world(&OW_1_0);
    let s = join_open(&mut w, &[30, 25, 25, 25, 25, 29]);
    let hunter = s[0];
    for &x in &s {
        set_mode(&mut w, x, PkMode::Peace, 0);
    }
    let mut g = Goods::new();
    g.gold = VENDETTA_GOLD * 4;
    w.set_goods(hunter, &g);
    w.set_goods(s[5], &g);
    // Level 29 cannot declare one.
    op(&mut w, s[5], PvpOp::Vendetta { target: s[1] });
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, s[5]),
        vec![(0, pvp_refused::VENDETTA_LEVEL)]
    );
    op(&mut w, hunter, PvpOp::Vendetta { target: s[1] });
    w.tick();
    assert_eq!(w.goods(hunter).unwrap().gold, VENDETTA_GOLD * 3);
    assert!(can(&w, hunter, s[1]), "the hunter reaches a Peace target");
    assert!(
        !can(&w, s[1], hunter),
        "the target cannot hit back in Peace"
    );
    assert!(!can(&w, hunter, s[2]));
    // Three a day.
    for &t in &s[2..4] {
        op(&mut w, hunter, PvpOp::Vendetta { target: t });
        w.tick();
    }
    op(&mut w, hunter, PvpOp::Vendetta { target: s[4] });
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, hunter),
        vec![(0, pvp_refused::LIMIT)]
    );
    assert_eq!(w.goods(hunter).unwrap().gold, VENDETTA_GOLD);
    // Thirty minutes later it is over.
    w.set_clock(NOW_MS + VENDETTA_MS + 1000);
    w.tick();
    assert!(!can(&w, hunter, s[1]));
}

// ---------------------------------------------------------------------------------------------
// The duel ground (§15.2)

fn zone_id(key: &str) -> ZoneId {
    ZoneId(db().zones.find(key).unwrap() as u16)
}

/// Hearthmere's duel ground: `(x, z, r)` of the content circle.
fn duel_ground() -> (f32, f32, f32) {
    let hearthmere = zone_id("hearthmere");
    db().areas
        .rows()
        .iter()
        .find_map(|a| match a.shape {
            AreaShape::Circle { x, z, r } if a.kind == AreaKind::Duel && a.zone == hearthmere => {
                Some((x, z, r))
            }
            _ => None,
        })
        .expect("Hearthmere has a duel ground")
}

/// Hearthmere (ow:0:0) placed as its content zone, as the room places it.
fn hearthmere() -> ZoneWorld {
    let mut w = world(&OW_0_0);
    w.set_zone(zone_id("hearthmere"));
    w
}

fn invite_and_accept(w: &mut ZoneWorld, a: u16, b: u16) {
    op(w, a, PvpOp::Duel { target: b });
    w.tick();
    op(
        w,
        b,
        PvpOp::DuelAnswer {
            from: a,
            accept: true,
        },
    );
    w.tick();
}

#[test]
fn hearthmere_lets_duels_and_nothing_else_hurt_inside_its_duel_ground() {
    let mut w = hearthmere();
    let (gx, gz, _) = duel_ground();
    // Two new characters (a level 1 player reaches it) and two red-handed level 30s.
    let a = w.join_avatar(&sheet(1), gx - 2.0, gz).unwrap();
    let b = w.join_avatar(&sheet(1), gx + 2.0, gz).unwrap();
    let c = w.join_avatar(&sheet(30), gx, gz - 2.0).unwrap();
    let d = w.join_avatar(&sheet(30), gx, gz + 2.0).unwrap();
    w.tick();
    for x in [a, b, c, d] {
        assert!(!w.avatars().life[x as usize].safe, "no safe ring here");
        assert_eq!(pvp::policy(&w, x as usize), PvpPolicy::Duel);
    }
    // Open PK is off inside: Free-kill against Free-kill hurts nobody.
    set_mode(&mut w, c, PkMode::FreeKill, 0);
    set_mode(&mut w, d, PkMode::FreeKill, 0);
    assert!(!can(&w, c, d));
    assert!(!can(&w, d, c));
    // A vendetta can be declared but does not reach in.
    let mut g = Goods::new();
    g.gold = VENDETTA_GOLD;
    w.set_goods(c, &g);
    op(&mut w, c, PvpOp::Vendetta { target: d });
    w.tick();
    assert_eq!(events_of(&w, ZoneEventKind::Vendetta, c).len(), 1);
    assert!(!can(&w, c, d));
    // A duel between the two level 1s is accepted and lets only them fight.
    invite_and_accept(&mut w, a, b);
    assert_eq!(w.pvp(a).unwrap().duel.phase, DuelPhase::Countdown);
    assert!(w.pvp(a).unwrap().duel.ground);
    ticks(&mut w, pvp::DUEL_COUNTDOWN_S as u32 * 20 + 2);
    assert_eq!(w.pvp(a).unwrap().duel.phase, DuelPhase::Fight);
    assert!(can(&w, a, b));
    assert!(can(&w, b, a));
    // An area skill spares everyone else: the same check gates it.
    assert!(!can(&w, a, c));
    assert!(!can(&w, c, a), "a Free-kill bystander cannot join in");
    // A fight inside leaves no aggressor flag and no PK point.
    assert_eq!(points(&w, a), 0);
    assert!(w.pvp(a).unwrap().aggressor <= 0.0);
}

#[test]
fn hearthmere_stays_safe_outside_its_duel_ground() {
    let mut w = hearthmere();
    let (x, z) = town(&OW_0_0);
    let a = w.join_avatar(&sheet(30), x, z).unwrap();
    let b = w.join_avatar(&sheet(30), x + 2.0, z).unwrap();
    w.tick();
    assert_eq!(pvp::policy(&w, a as usize), PvpPolicy::Safe);
    set_mode(&mut w, a, PkMode::FreeKill, 0);
    set_mode(&mut w, b, PkMode::FreeKill, 0);
    assert!(!can(&w, a, b));
    // The refusal names the zone-wide rule and the way out (the ground, or the next zones).
    op(&mut w, a, PvpOp::Duel { target: b });
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, a),
        vec![(0, pvp_refused::SAFE_ZONE)]
    );
    // Open country of Hearthmere, far from town and ground, is safe too.
    let (gx, gz, gr) = duel_ground();
    let (ox, oz) = (gx + gr + 30.0, gz);
    let o = w.join_avatar(&sheet(30), ox, oz).unwrap();
    w.tick();
    assert!(!w.avatars().life[o as usize].safe);
    assert_eq!(pvp::policy(&w, o as usize), PvpPolicy::Safe);
}

#[test]
fn both_duellists_stand_inside_the_ground_to_invite_and_to_accept() {
    let mut w = hearthmere();
    let (gx, gz, gr) = duel_ground();
    let inside = w.join_avatar(&sheet(5), gx + gr - 2.0, gz).unwrap();
    let outside = w.join_avatar(&sheet(5), gx + gr + 3.0, gz).unwrap();
    w.tick();
    assert_eq!(pvp::policy(&w, inside as usize), PvpPolicy::Duel);
    assert_eq!(pvp::policy(&w, outside as usize), PvpPolicy::Safe);
    // Inside asking outside: the ground holds only one of them.
    op(&mut w, inside, PvpOp::Duel { target: outside });
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, inside),
        vec![(0, pvp_refused::GROUND)]
    );
    // Outside asking inside: its own place speaks first.
    op(&mut w, outside, PvpOp::Duel { target: inside });
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, outside),
        vec![(0, pvp_refused::SAFE_ZONE)]
    );
    // Invited inside, the answer comes from outside: refused, and the invite stays open.
    let mate = w.join_avatar(&sheet(5), gx + gr - 5.0, gz).unwrap();
    w.tick();
    op(&mut w, mate, PvpOp::Duel { target: inside });
    w.tick();
    assert_eq!(w.pvp(mate).unwrap().duel.phase, DuelPhase::Invited);
    walk_out(&mut w, inside, (gx + gr + 2.0, gz));
    assert_eq!(pvp::policy(&w, inside as usize), PvpPolicy::Safe);
    op(
        &mut w,
        inside,
        PvpOp::DuelAnswer {
            from: mate,
            accept: true,
        },
    );
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, inside),
        vec![(0, pvp_refused::SAFE_ZONE)]
    );
    assert_eq!(w.pvp(mate).unwrap().duel.phase, DuelPhase::Invited);
}

/// Walks avatar `a` toward `to` until it stands there (at most 10 s).
fn walk_out(w: &mut ZoneWorld, a: u16, to: (f32, f32)) {
    for _ in 0..200 {
        let mv = w.avatars().mv[a as usize];
        if len2(to.0 - mv.x, to.1 - mv.z) < 0.5 {
            break;
        }
        step_toward(w, a, to);
    }
}

fn step_toward(w: &mut ZoneWorld, a: u16, (tx, tz): (f32, f32)) {
    let mv = w.avatars().mv[a as usize];
    let (dx, dz) = (tx - mv.x, tz - mv.z);
    let inv = 1.0 / rb_sim_math::sqrt(len2(dx, dz).max(1e-6));
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Input(InputFrame {
            move_x: dx * inv,
            move_z: dz * inv,
            flags: 0,
        }),
    }]);
    w.tick();
}

#[test]
fn a_duellist_who_leaves_the_duel_ground_loses() {
    let mut w = hearthmere();
    let (gx, gz, gr) = duel_ground();
    let a = w.join_avatar(&sheet(1), gx - 1.0, gz).unwrap();
    let b = w.join_avatar(&sheet(1), gx + 1.0, gz).unwrap();
    w.tick();
    invite_and_accept(&mut w, a, b);
    ticks(&mut w, pvp::DUEL_COUNTDOWN_S as u32 * 20 + 2);
    assert_eq!(w.pvp(a).unwrap().duel.phase, DuelPhase::Fight);
    // A steps out of the ground, well inside the 20-unit duel ring: the ground rule ends it.
    let to = (gx + gr + 4.0, gz);
    assert!(gr + 4.0 < pvp::DUEL_RING);
    let mut won = false;
    for _ in 0..200 {
        step_toward(&mut w, a, to);
        if events_of(&w, ZoneEventKind::Duel, b).contains(&(pvp::duel_code::WON, 0)) {
            won = true;
            break;
        }
    }
    assert!(won, "B wins when A leaves the ground");
    let mv = w.avatars().mv[a as usize];
    assert!(len2(mv.x - gx, mv.z - gz) > gr * gr, "A is just outside");
    assert_eq!(w.pvp(a).unwrap().duel.phase, DuelPhase::None);
    assert_eq!(w.pvp(b).unwrap().duel.phase, DuelPhase::None);
    assert!(!can(&w, a, b));
    assert!(!can(&w, b, a));
    assert_eq!(points(&w, a), 0);
    assert_eq!(points(&w, b), 0);
}

#[test]
fn no_monster_spawns_in_the_duel_ground() {
    let w = hearthmere();
    let (gx, gz, gr) = duel_ground();
    for (x, z) in [(gx, gz), (gx + gr - 1.0, gz), (gx, gz - gr - 2.0)] {
        assert!(
            !spawner::clear(&w, x, z),
            "({x}, {z}) is in or by the ground"
        );
    }
}

#[test]
fn towns_dungeons_and_the_jail_each_say_why() {
    // A town of a zone that fights outside it (Larkmeadow, ow:0:-1).
    let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, -1);
    let mut w = world(&t);
    w.set_zone(zone_id("larkmeadow"));
    let (x, z) = town(&t);
    let a = w.join_avatar(&sheet(5), x, z).unwrap();
    let b = w.join_avatar(&sheet(5), x + 2.0, z).unwrap();
    w.tick();
    op(&mut w, a, PvpOp::Duel { target: b });
    w.tick();
    assert_eq!(
        events_of(&w, ZoneEventKind::PvpRefused, a),
        vec![(0, pvp_refused::TOWN)]
    );
    for (mut w, why) in [
        (
            world_with(&JAIL, ZoneConfig::dungeon(7)),
            pvp_refused::DUNGEON,
        ),
        (jail_world(), pvp_refused::JAIL),
    ] {
        let r = *w
            .terrain()
            .dungeon_rooms()
            .iter()
            .find(|r| r.kind == DungeonRoomKind::Entrance)
            .unwrap();
        let a = w.join_avatar(&sheet(30), r.x, r.z).unwrap();
        let b = w.join_avatar(&sheet(30), r.x + 1.0, r.z).unwrap();
        w.tick();
        op(&mut w, a, PvpOp::Duel { target: b });
        w.tick();
        assert_eq!(events_of(&w, ZoneEventKind::PvpRefused, a), vec![(0, why)]);
    }
}

// ---------------------------------------------------------------------------------------------
// Allocation

/// The PvP step allocates nothing in the tick (`docs/specs/server.md` §7): guard strikes, a red
/// name's death and its jail transfer, a duel, a mode channel and a vendetta.
#[test]
fn the_pvp_step_does_not_allocate() {
    let mut town = world(&OW_0_0);
    let (x, z) = by_a_guard(&town);
    let red = town.join_avatar(&sheet(25), x, z).unwrap();
    set_log(&mut town, red, NONE, 6);
    let mut open = world(&OW_1_0);
    let s = join_open(&mut open, &[30, 25, 25]);
    for &x in &s {
        set_mode(&mut open, x, PkMode::Peace, 0);
    }
    let mut g = Goods::new();
    g.gold = VENDETTA_GOLD;
    open.set_goods(s[0], &g);
    // Warm up: first ticks may size nothing, but keep them out of the count anyway.
    town.tick();
    open.tick();
    let ops = [
        ZoneCommand {
            avatar: s[0],
            kind: ZoneCommandKind::Pvp(PvpOp::Vendetta { target: s[1] }),
        },
        ZoneCommand {
            avatar: s[1],
            kind: ZoneCommandKind::Pvp(PvpOp::Duel { target: s[2] }),
        },
    ];
    // One PvP op per avatar and tick: the mode switch goes in with the answer.
    let answer = [
        ZoneCommand {
            avatar: s[2],
            kind: ZoneCommandKind::Pvp(PvpOp::DuelAnswer {
                from: s[1],
                accept: true,
            }),
        },
        ZoneCommand {
            avatar: s[0],
            kind: ZoneCommandKind::Pvp(PvpOp::Mode(PkMode::Guild)),
        },
    ];
    let info = allocation_counter::measure(|| {
        open.apply(&ops);
        open.tick();
        open.apply(&answer);
        for _ in 0..20 * 12 {
            open.tick();
        }
        for _ in 0..20 * 30 {
            town.tick();
            if !town.transfers().is_empty() {
                break;
            }
        }
    });
    assert_eq!(info.count_total, 0, "{info:?}");
    assert_eq!(town.transfers()[0].target, ZoneTarget::Jail);
    assert_eq!(open.pvp(s[0]).unwrap().mode, PkMode::Guild);
    assert_eq!(open.pvp(s[1]).unwrap().duel.phase, DuelPhase::Fight);
    assert!(can(&open, s[0], s[1]));
}

// ---------------------------------------------------------------------------------------------
// The Critique Notice's reply (pk.json `critique_notice`)

/// Avatar `a` casts its skills at `b` until `b` falls (at most 60 s).
fn fell(w: &mut ZoneWorld, a: u16, b: u16) {
    for i in 0..1200_u32 {
        let mv = w.avatars().mv[b as usize];
        w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: (i % 5) as u8,
                target: None,
                point: Some((mv.x, mv.z)),
            }),
        }]);
        w.tick();
        if !events_of(w, ZoneEventKind::PkKill, a).is_empty() {
            return;
        }
    }
    panic!("the victim never fell");
}

#[test]
fn the_critique_reply_counts_only_kills_inside_the_standing_stones() {
    let quest = db().quests.find("critique_notice").expect("the quest") as u16;
    let def = db().quests.get(usize::from(quest)).unwrap();
    let reply = def.stages.iter().position(|s| s.key == "reply").unwrap() as u8;
    let stones = db().areas.find("standing_stones").unwrap();
    let area = db().areas.get(stones).unwrap();
    let AreaShape::Circle { x: cx, z: cz, r } = area.shape else {
        panic!("a circle");
    };
    let half = ZONE_HALF as f32;
    let size = ZONE_SIZE as f32;
    let t = ZoneTerrain::generate_overworld(
        DEFAULT_WORLD_SEED,
        ((cx + half) / size).floor() as i32,
        ((cz + half) / size).floor() as i32,
    );
    // Open ground for two, inside the Stones or well outside them and every site.
    let spot = |inside: bool| {
        for i in -40..=40 {
            for j in -40..=40 {
                let (x, z) = (cx + i as f32 * 3.0, cz + j as f32 * 3.0);
                let d = len2(x - cx, z - cz);
                let placed = if inside {
                    d < (r - 8.0) * (r - 8.0)
                } else {
                    d > (r + 20.0) * (r + 20.0)
                };
                let open = (-2..=3)
                    .all(|dx| (-2..=2).all(|dz| t.is_walkable(x + dx as f32, z + dz as f32)));
                let wild = t
                    .sites()
                    .iter()
                    .all(|s| len2(s.x - x, s.z - z) > 50.0 * 50.0);
                if placed && open && (inside || wild) {
                    return (x, z);
                }
            }
        }
        panic!("no open ground");
    };
    for (inside, counted) in [(true, 1), (false, 0)] {
        let mut w = world(&t);
        w.set_zone(area.zone);
        let (x, z) = spot(inside);
        let a = w.join_avatar(&sheet(60), x, z).unwrap();
        let b = w.join_avatar(&sheet(25), x + 1.5, z).unwrap();
        w.tick();
        let mut log = QuestLog {
            house: 0,
            ..QuestLog::default()
        };
        log.slots[0] = QuestSlot {
            quest,
            stage: reply,
            ..QuestSlot::EMPTY
        };
        w.set_quests(a, &log);
        set_log(&mut w, b, 1, 0);
        // Inside, both stay in Peace: the war area is enough. Outside, both fight freely, so the
        // kill is lawful there too (the victim was hostile).
        let mode = if inside {
            PkMode::Peace
        } else {
            PkMode::FreeKill
        };
        set_mode(&mut w, a, mode, 0);
        set_mode(&mut w, b, mode, 0);
        fell(&mut w, a, b);
        // War inside, a hostile victim outside: lawful either way.
        let why = if inside {
            pvp::kill_reason::WAR
        } else {
            pvp::kill_reason::HOSTILE
        };
        assert_eq!(events_of(&w, ZoneEventKind::PkKill, a), vec![(0, why)]);
        w.tick();
        let slot = w.quests(a).unwrap().slots[0];
        assert_eq!((slot.quest, slot.stage), (quest, reply));
        assert_eq!(slot.counters[0], counted, "inside: {inside}");
        assert_eq!(points(&w, a), 0);
    }
}
