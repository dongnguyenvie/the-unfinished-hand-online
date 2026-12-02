//! Zone rules parity, server (native) against wasm32 (`docs/specs/mmo.md` §19 T1). The scripted
//! runs here are compiled both ways and must give the same text, line for line;
//! `scripts/check-rules-parity.mjs` compares them. Only built with the `parity` feature, so the
//! shipped client wasm carries none of it.
//!
//! - `walk`: the server's `ZoneWorld` moves one avatar while the client's [`OwnPredictor`] gets
//!   the same inputs (over walls, through water, with evades and late reconciles). The two must
//!   agree to the bit on every tick, on each build and so across builds.
//! - `pursue`: the same for the pursuit walk (move to attack): the avatar walks to monsters
//!   that move, stops in reach, kills them, and a stick move ends the walk. The predictor gets
//!   the server's pursuit and the target's position, as a client gets them from `OwnerState`
//!   and its replica; a second one, fed only late deltas, corrects only where a pursuit starts or
//!   ends.
//! - `open` and `rift`: fights with every playable class (casts, statuses, damage, deaths,
//!   loot, levels, spawns, a rift), as one state hash per tick.
//! - `skills`: every skill of the content table, a bar at a time against monsters, as one
//!   state hash per tick (`open` and `rift` cast only the first bar of each class).
//!
//! This is a test tool: it allocates freely and panics on a broken setup.

#![allow(clippy::expect_used, clippy::needless_range_loop)]

use std::fmt::Write as _;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, MonsterId, SkillId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_netcode::InputFrame;
use rb_sim_netcode::zone::{
    OwnPredictor, PursuitTrack, ZEntity, ZoneQuant, monster_wire, zone_input,
};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::Inventory;
use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::movement::{self, WET_DEPTH, water_depth};
use rb_sim_world::zone::systems::zones::entry_point;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, DungeonTheme, ZoneTerrain};
use rb_sim_world::zone::{
    CastRequest, Tonic, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEntry, ZoneEventKind,
    ZoneWorld,
};

const WALK_TICKS: u32 = 1_600;
/// Ticks a delta is late by when the predictor reconciles with it.
const LATE: u32 = 5;
const PURSUE_TICKS: u32 = 1_200;
const OPEN_TICKS: u32 = 1_200;
const RIFT_TICKS: u32 = 1_500;
/// The `skills` runs: ticks between two casts, ticks left after the last one, and the most one
/// bar may take.
const SKILL_BEAT: u32 = 20;
const SKILL_TAIL: u32 = 100;
const SKILL_LIMIT: u32 = 2_000;
const MIDNIGHT_MS: u64 = 1_700_006_400_000;

/// Runs every scenario over `content.bin` bytes and returns the trace. `Err` when the predictor
/// leaves the server, or a scenario did not exercise what it is here for.
pub fn zone_rules_trace(content: &[u8]) -> Result<String, String> {
    let content = Content::decode(content).map_err(|e| format!("content.bin: {e:?}"))?;
    let db: &'static ContentDb = &Box::leak(Box::new(content)).db;
    let mut out = String::new();
    walk(db, &mut out)?;
    pursue(db, &mut out)?;
    open(db, &mut out)?;
    rift(db, &mut out)?;
    skills(db, &mut out)?;
    Ok(out)
}

/// The wasm export of [`zone_rules_trace`].
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn parity_zone_trace(content: &[u8]) -> Result<String, wasm_bindgen::JsError> {
    zone_rules_trace(content).map_err(|e| wasm_bindgen::JsError::new(&e))
}

fn town_terrain() -> ZoneTerrain {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -256, -256, 512, 512)
}

fn class_id(db: &ContentDb, key: &str) -> ClassId {
    ClassId(db.classes.find(key).expect("a class") as u16)
}

/// A character with every skill of its class learned and the first ones on the bar.
fn caster(db: &'static ContentDb, class: ClassId, level: u8) -> CharacterSheet {
    let mut rng = Pcg32::new(7, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db, class, &mut rng, &mut uid);
    if db
        .classes
        .get(class.index())
        .expect("a class")
        .start_level
        .is_some()
    {
        s.inventory = Inventory::new();
    }
    s.level = level;
    s.tree = TreeAllocation::new();
    let tree = build_tree(db, class);
    let mut bar = [None; BAR_SIZE];
    let mut next = 0;
    for (i, skill) in db.skills.rows().iter().enumerate() {
        if skill.class != class {
            continue;
        }
        assert!(
            s.tree.set_by_key(db, &tree, &skill.key, 1),
            "{} has no node",
            skill.key
        );
        if next < BAR_SIZE {
            bar[next] = Some(SkillId(i as u16));
            next += 1;
        }
    }
    s.bar = bar;
    s
}

fn command(avatar: u16, kind: ZoneCommandKind) -> ZoneCommand {
    ZoneCommand { avatar, kind }
}

// ---------------------------------------------------------------------------------------------
// Walk: the server's movement against the client's prediction

fn evade_tick(t: u32) -> bool {
    t % 97 == 1
}

#[derive(Clone, Copy, Default)]
struct ServerAt {
    x: f32,
    z: f32,
    yaw: f32,
}

fn walk(db: &'static ContentDb, out: &mut String) -> Result<(), String> {
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(41)
    };
    let terrain = town_terrain();
    // A start on dry ground that the quantized wire position can hold exactly.
    let site = *terrain.sites().first().ok_or("walk: no site")?;
    let (sx, sz) = walkable_near(&terrain, site.x + 3.0, site.z + 3.0);
    let (sx, sz) = ((sx * 64.0).round() / 64.0, (sz * 64.0).round() / 64.0);
    let mut server = ZoneWorld::new(cfg, db, terrain.clone()).map_err(|e| format!("{e:?}"))?;
    let class = class_id(db, "strider");
    let a = server
        .join_avatar(&caster(db, class, 30), sx, sz)
        .ok_or("walk: no slot")?;
    let i = usize::from(a);
    let origin = (-1024, -1024);
    let q = ZoneQuant::new(origin);

    let mut client = OwnPredictor::new(server.dt());
    let mut late = OwnPredictor::new(server.dt());
    let mut history = vec![ServerAt::default(); WALK_TICKS as usize + 1];
    let mut rng = Pcg32::new(0x7a1c, 3);
    let mut stick = (0_i16, 0_i16);
    let mut hold = 0_u32;
    let mut goal = (sx, sz);
    let (mut blocked, mut wet, mut evades, mut stood) = (0_u32, 0_u32, 0_u32, 0_u32);
    let mut distance = 0.0_f32;

    for t in 1..=WALK_TICKS {
        if hold == 0 {
            hold = 5 + rng.next_u32() % 25;
            stick = (
                (rng.next_u32() % 65_535) as i32 as i16,
                (rng.next_u32() % 65_535) as i32 as i16,
            );
            // Every so often: head for water or back to the buildings, so both are met.
            match rng.next_u32() % 4 {
                0 => goal = (sx, sz),
                1 => goal = nearest_water(&terrain, sx, sz),
                _ => {}
            }
        }
        hold -= 1;
        let mv = server.avatars().mv[i];
        let steer = (t / 200) % 2 == 1;
        let (move_x, move_y) = if steer {
            let (dx, dz) = (goal.0 - mv.x, goal.1 - mv.z);
            let l = rb_sim_math::sqrt(len2(dx, dz)).max(1.0);
            ((dx / l * 32_767.0) as i16, (dz / l * 32_767.0) as i16)
        } else {
            stick
        };
        let stand = rng.next_u32().is_multiple_of(40);
        let frame = InputFrame {
            move_x,
            move_y,
            buttons: u16::from(stand),
            ..InputFrame::default()
        };
        // Beyond the 4 s cooldown, so that both sides take it. The first one also
        // sets a yaw both sides hold exactly (a wire yaw is quantized).
        let evade = evade_tick(t).then(|| {
            let k = rng.next_u32() % 4;
            [(0.0, 0.0), (1.0, 0.0), (-0.6, 0.8), (0.3, -1.0)][k as usize]
        });

        if t == 1 {
            let own = ZEntity {
                x: q.pos(sx, 0),
                y: q.pos(sz, 1),
                yaw: q.yaw(mv.yaw),
                ..ZEntity::default()
            };
            // The server's speed for this build, which a client gets in `OwnerState`.
            let speed = rb_sim_world::zone::systems::movement::AVATAR_SPEED
                * server.avatars().build[i].derived.move_speed;
            client.reset(&q, &own, 0, speed, mv.radius);
            late.reset(&q, &own, 0, speed, mv.radius);
        }

        server.apply(&[command(a, ZoneCommandKind::Input(zone_input(&frame)))]);
        if let Some((dir_x, dir_z)) = evade {
            server.apply(&[command(a, ZoneCommandKind::Evade { dir_x, dir_z })]);
        }
        server.tick();
        client.step(&terrain, t, &frame, evade, None);
        late.step(&terrain, t, &frame, evade, None);

        let s = server.avatars().mv[i];
        let c = *client.state();
        let dashed = server
            .events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::Evade);
        if dashed != evade.is_some() {
            return Err(format!("walk tick {t}: the server did not take the evade"));
        }
        evades += u32::from(dashed);
        if let Some((x, z)) = evade {
            late.evade_started(t, x, z);
        }
        stood += u32::from(stand);
        let moved = rb_sim_math::sqrt(len2(s.x - mv.x, s.z - mv.z));
        distance += moved;
        let pushing = !stand && (move_x.unsigned_abs() > 8_000 || move_y.unsigned_abs() > 8_000);
        blocked += u32::from(pushing && moved < mv.speed * server.dt() * 0.2);
        wet += u32::from(water_depth(&terrain, s.x, s.z) > WET_DEPTH);

        writeln!(
            out,
            "walk {t} {:08x} {:08x} {:08x}",
            s.x.to_bits(),
            s.z.to_bits(),
            s.yaw.to_bits()
        )
        .map_err(|e| e.to_string())?;
        if (s.x.to_bits(), s.z.to_bits(), s.yaw.to_bits())
            != (c.x.to_bits(), c.z.to_bits(), c.yaw.to_bits())
        {
            return Err(format!(
                "walk tick {t}: predicted ({}, {}, {}) but the server is at ({}, {}, {})",
                c.x, c.z, c.yaw, s.x, s.z, s.yaw
            ));
        }

        history[t as usize] = ServerAt {
            x: s.x,
            z: s.z,
            yaw: s.yaw,
        };
        // A quantized delta, LATE ticks old: the replay on top of it must not need a visible
        // correction.
        if t > LATE && t % 3 == 0 {
            let at = t - LATE;
            let h = history[at as usize];
            // A delta that shows a dash in progress is covered by the evade ticks' own replay.
            let dash_near = (at.saturating_sub(8)..=t).any(evade_tick);
            if !dash_near {
                let own = ZEntity {
                    x: q.pos(h.x, 0),
                    y: q.pos(h.z, 1),
                    yaw: q.yaw(h.yaw),
                    ..ZEntity::default()
                };
                let err = late.reconcile(&terrain, &q, &own, at, None);
                let l = late.state();
                writeln!(
                    out,
                    "walk-late {t} {:08x} {:08x} {:08x}",
                    err.to_bits(),
                    l.x.to_bits(),
                    l.z.to_bits()
                )
                .map_err(|e| e.to_string())?;
            }
        }
    }
    writeln!(
        out,
        "walk-cover distance={distance:.0} blocked={blocked} wet={wet} evades={evades} \
         stood={stood} corrections={}",
        late.corrections()
    )
    .map_err(|e| e.to_string())?;
    if blocked < 10 || wet < 10 || evades < 10 || stood < 5 || distance < 100.0 {
        return Err(format!(
            "walk met too little: distance={distance} blocked={blocked} wet={wet} \
             evades={evades} stood={stood}"
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Pursue: the server's pursuit walk against the client's prediction

/// The monster `slot` after the last tick, moving at `vel`, as of `tick`.
fn track_of(w: &ZoneWorld, slot: u16, vel: (f32, f32), tick: u32) -> PursuitTrack {
    let p = w.monsters().pos[usize::from(slot)];
    PursuitTrack {
        x: p.x,
        z: p.z,
        vx: vel.0,
        vz: vel.1,
        tick,
    }
}

fn pursue(db: &'static ContentDb, out: &mut String) -> Result<(), String> {
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(43)
    };
    let terrain = town_terrain();
    // Room to walk: the site nearest the middle of the map.
    let site = *terrain
        .sites()
        .iter()
        .min_by(|a, b| len2(a.x, a.z).total_cmp(&len2(b.x, b.z)))
        .ok_or("pursue: no site")?;
    let (sx, sz) = walkable_near(&terrain, site.x + 6.0, site.z - 4.0);
    let (sx, sz) = ((sx * 64.0).round() / 64.0, (sz * 64.0).round() / 64.0);
    let mut server = ZoneWorld::new(cfg, db, terrain.clone()).map_err(|e| format!("{e:?}"))?;
    // A melee basic attack (an empty bar), which the pursuit walks in for. Its casts slow the
    // stick, not the pursuit, so the stick moves only between casts.
    let mut sheet = caster(db, class_id(db, "warden"), 30);
    sheet.bar = [None; BAR_SIZE];
    let a = server
        .join_avatar(&sheet, sx, sz)
        .ok_or("pursue: no slot")?;
    let i = usize::from(a);
    let q = ZoneQuant::new((-1024, -1024));
    let hog = MonsterId(
        db.monsters
            .find("bristlehog")
            .ok_or("pursue: no bristlehog")? as u16,
    );

    let mut client = OwnPredictor::new(server.dt());
    let mut late = OwnPredictor::new(server.dt());
    let dt = server.dt();
    let mut starts = 0_u32;
    // The server's pursuit after each tick and its target's track (as the `OwnerState` and the
    // delta of that tick give them), for the late reconciles.
    let mut after = vec![(None, None); PURSUE_TICKS as usize + 1];
    let mut history = vec![ServerAt::default(); PURSUE_TICKS as usize + 1];
    let mut rng = Pcg32::new(0x9e7, 5);
    let mut target: Option<rb_sim_world::zone::MonsterRef> = None;
    let mut stick_left = 0_u32;
    let mut resume = false;
    let mut stick = (0_i16, 0_i16);
    let (mut chased, mut reached, mut cancelled, mut targets) = (0_u32, 0_u32, 0_u32, 0_u32);
    let mut distance = 0.0_f32;

    for t in 1..=PURSUE_TICKS {
        let mv = server.avatars().mv[i];
        if t == 1 {
            let own = ZEntity {
                x: q.pos(sx, 0),
                y: q.pos(sz, 1),
                yaw: q.yaw(mv.yaw),
                ..ZEntity::default()
            };
            let speed = movement::AVATAR_SPEED * server.avatars().build[i].derived.move_speed;
            client.reset(&q, &own, 0, speed, mv.radius);
            late.reset(&q, &own, 0, speed, mv.radius);
        }
        // A new monster to walk to every so often, a few units off in a random direction.
        // The walk comes back with a new click once the stick is idle.
        let mut start = core::mem::take(&mut resume)
            && target.is_some_and(|r| server.monster_ref(r.slot) == Some(r));
        if stick_left == 0 && (target.is_none() || t % 150 == 0) {
            let ang = (rng.next_u32() % 628) as f32 / 100.0;
            let (sn, cs) = rb_sim_math::sin_cos(ang);
            let d = 5.0 + (rng.next_u32() % 40) as f32 / 10.0;
            let (mx, mz) = walkable_near(&terrain, mv.x + cs * d, mv.z + sn * d);
            if let Some(r) = server.spawn_monster(hog, MonsterRank::Normal, 1, mx, mz) {
                target = Some(r);
                start = true;
                targets += 1;
            }
        }
        // Now and then the stick: it ends the walk on both sides.
        if stick_left == 0 && t % 61 == 30 && server.avatars().act[i].cast.is_none() {
            stick_left = 4 + rng.next_u32() % 8;
            stick = (
                (rng.next_u32() % 65_535) as i32 as i16,
                (rng.next_u32() % 65_535) as i32 as i16,
            );
        }
        let frame = if stick_left > 0 {
            stick_left -= 1;
            resume = stick_left == 0;
            InputFrame {
                move_x: stick.0,
                move_y: stick.1,
                ..InputFrame::default()
            }
        } else {
            InputFrame::default()
        };
        server.apply(&[command(a, ZoneCommandKind::Input(zone_input(&frame)))]);
        starts += u32::from(start);
        if start && let Some(r) = target {
            server.apply(&[command(
                a,
                ZoneCommandKind::Target {
                    target: Some(r),
                    pursue: true,
                },
            )]);
        }
        // The client: the server's pursuit (its `OwnerState`), and the target where the
        // server's walk of this tick reads it (the replica's newest frame).
        let pursuit = movement::pursuit(&server, i).map(|(slot, stop)| (monster_wire(slot), stop));
        let track = movement::pursuit(&server, i)
            .map(|(slot, _)| track_of(&server, slot, (0.0, 0.0), t - 1));
        // `client` takes a new pursuit at once, so it stays exact; `late` only from the late
        // deltas, as a real client does (one correction per pursuit start).
        client.set_pursuit(pursuit);
        if start {
            client.follow_pursuit();
        }
        cancelled += u32::from(frame.move_x != 0 && client.chasing().is_some());
        let before = server.monsters().pos.clone();
        server.tick();
        client.step(&terrain, t, &frame, None, track.as_ref());
        late.step(&terrain, t, &frame, None, track.as_ref());

        let s = server.avatars().mv[i];
        let c = *client.state();
        let moved = rb_sim_math::sqrt(len2(s.x - mv.x, s.z - mv.z));
        distance += moved;
        let walking = frame.move_x == 0 && pursuit.is_some();
        chased += u32::from(walking && moved > 0.0);
        reached += u32::from(walking && moved == 0.0);
        after[t as usize] = movement::pursuit(&server, i).map_or((None, None), |(slot, stop)| {
            let (b, p) = (
                before[usize::from(slot)],
                server.monsters().pos[usize::from(slot)],
            );
            let vel = ((p.x - b.x) / dt, (p.z - b.z) / dt);
            (
                Some((monster_wire(slot), stop)),
                Some(track_of(&server, slot, vel, t)),
            )
        });
        writeln!(
            out,
            "pursue {t} {:08x} {:08x} {}",
            s.x.to_bits(),
            s.z.to_bits(),
            u8::from(pursuit.is_some())
        )
        .map_err(|e| e.to_string())?;
        if (s.x.to_bits(), s.z.to_bits()) != (c.x.to_bits(), c.z.to_bits()) {
            return Err(format!(
                "pursue tick {t}: predicted ({}, {}) but the server is at ({}, {})",
                c.x, c.z, s.x, s.z
            ));
        }
        history[t as usize] = ServerAt {
            x: s.x,
            z: s.z,
            yaw: s.yaw,
        };
        // A late, quantized delta, its target moved on by its velocity: the replay is traced
        // (not exact: the wire position is quantized, and the velocity is a guess).
        if t > LATE && t % 3 == 0 {
            let at = t - LATE;
            let h = history[at as usize];
            let own = ZEntity {
                x: q.pos(h.x, 0),
                y: q.pos(h.z, 1),
                yaw: q.yaw(h.yaw),
                ..ZEntity::default()
            };
            let (pursuit, track) = after[at as usize];
            late.set_pursuit(pursuit);
            let err = late.reconcile(&terrain, &q, &own, at, track.as_ref());
            let l = late.state();
            writeln!(
                out,
                "pursue-late {t} {:08x} {:08x} {:08x}",
                err.to_bits(),
                l.x.to_bits(),
                l.z.to_bits()
            )
            .map_err(|e| e.to_string())?;
        }
    }
    writeln!(
        out,
        "pursue-cover distance={distance:.0} targets={targets} chased={chased} \
         reached={reached} cancelled={cancelled} starts={starts} corrections={}",
        late.corrections()
    )
    .map_err(|e| e.to_string())?;
    // What the late deltas cannot know: when a pursuit starts (the server applies the click)
    // and when its target dies (damage is not predicted). Two each, with room for one more; the
    // walk between them needs none.
    if late.corrections() > starts * 3 {
        return Err(format!(
            "pursue: {} late corrections for {starts} pursuit starts",
            late.corrections()
        ));
    }
    if targets < 6 || chased < 100 || reached < 100 || cancelled < 5 || distance < 50.0 {
        return Err(format!(
            "pursue met too little: distance={distance} targets={targets} chased={chased} \
             reached={reached} cancelled={cancelled}"
        ));
    }
    Ok(())
}

fn walkable_near(t: &ZoneTerrain, x: f32, z: f32) -> (f32, f32) {
    for r in 0..64 {
        for dx in -r..=r {
            for dz in -r..=r {
                let (px, pz) = (x + dx as f32, z + dz as f32);
                if t.is_walkable(px, pz) && water_depth(t, px, pz) <= 0.0 {
                    return (px, pz);
                }
            }
        }
    }
    (x, z)
}

/// The closest wadeable water on a coarse ring search.
fn nearest_water(t: &ZoneTerrain, x: f32, z: f32) -> (f32, f32) {
    for r in 1..60 {
        let r = r as f32 * 4.0;
        for k in 0..32 {
            let (s, c) = rb_sim_math::sin_cos(k as f32 / 32.0 * core::f32::consts::TAU);
            let (px, pz) = (x + c * r, z + s * r);
            if t.is_walkable(px, pz) && water_depth(t, px, pz) > WET_DEPTH {
                return (px, pz);
            }
        }
    }
    (x, z)
}

// ---------------------------------------------------------------------------------------------
// Fights

/// What a fight must have shown, so a trace that exercised nothing cannot pass.
#[derive(Default)]
struct Cover {
    events: Vec<(ZoneEventKind, u32)>,
}

impl Cover {
    fn add(&mut self, w: &ZoneWorld) {
        for e in w.events() {
            match self.events.iter_mut().find(|(k, _)| *k == e.kind) {
                Some((_, n)) => *n += 1,
                None => self.events.push((e.kind, 1)),
            }
        }
    }

    fn count(&self, kind: ZoneEventKind) -> u32 {
        self.events
            .iter()
            .find(|(k, _)| *k == kind)
            .map_or(0, |(_, n)| *n)
    }

    fn finish(&self, name: &str, need: &[ZoneEventKind], out: &mut String) -> Result<(), String> {
        let mut sorted = self.events.clone();
        sorted.sort_by_key(|(k, _)| *k as u32);
        write!(out, "{name}-cover").map_err(|e| e.to_string())?;
        for (k, n) in &sorted {
            write!(out, " {k:?}={n}").map_err(|e| e.to_string())?;
        }
        out.push('\n');
        match need.iter().find(|k| self.count(**k) == 0) {
            Some(k) => Err(format!("{name}: no {k:?} event happened")),
            None => Ok(()),
        }
    }
}

fn nearest(w: &ZoneWorld, a: u16, range: f32) -> Option<usize> {
    let v = w.avatars().mv[usize::from(a)];
    let m = w.monsters();
    let mut best = None;
    let mut bd = range * range;
    for i in 0..m.used.len() {
        if !m.used[i] || m.life[i].dead {
            continue;
        }
        let d = len2(m.pos[i].x - v.x, m.pos[i].z - v.z);
        if d < bd {
            bd = d;
            best = Some(i);
        }
    }
    best
}

/// One avatar's command for this tick: walk, evade, loot, drink or cast along the bar.
fn act(w: &ZoneWorld, a: u16, beat: u32) -> ZoneCommandKind {
    let target = nearest(w, a, 60.0);
    let at = target.and_then(|t| w.monster_ref(t as u16));
    let point = target.map(|t| (w.monsters().pos[t].x, w.monsters().pos[t].z));
    match beat % 40 {
        0..=5 => {
            let v = w.avatars().mv[usize::from(a)];
            let (dx, dz) = point.map_or((1.0, 0.0), |(x, z)| (x - v.x, z - v.z));
            let l = rb_sim_math::sqrt(len2(dx, dz)).max(0.01);
            ZoneCommandKind::Input(rb_sim_world::zone::InputFrame {
                move_x: dx / l,
                move_z: dz / l,
                flags: 0,
            })
        }
        6 => ZoneCommandKind::Input(rb_sim_world::zone::InputFrame::default()),
        7 => ZoneCommandKind::Evade {
            dir_x: 0.6,
            dir_z: -0.8,
        },
        8 => ZoneCommandKind::PickUp {
            drop: w.drops().first().map_or(0, |d| d.id),
        },
        9 => ZoneCommandKind::Tonic(Tonic::Healing),
        n if n % 3 == 0 => ZoneCommandKind::Cast(CastRequest {
            slot: ((beat / 40 + n / 3) % BAR_SIZE as u32) as u8,
            target: at,
            point,
        }),
        _ if at.is_some() => ZoneCommandKind::Target {
            target: at,
            pursue: true,
        },
        _ => ZoneCommandKind::Stop,
    }
}

/// Playable classes in table order.
fn classes(db: &ContentDb) -> Vec<ClassId> {
    (0..db.classes.rows().len())
        .map(|i| ClassId(i as u16))
        .filter(|&c| db.skills.rows().iter().any(|s| s.class == c))
        .collect()
}

fn open(db: &'static ContentDb, out: &mut String) -> Result<(), String> {
    let mut w = ZoneWorld::new(ZoneConfig::overworld(5), db, town_terrain())
        .map_err(|e| format!("{e:?}"))?;
    w.set_zone(ZoneId(db.zones.find("hearthmere").ok_or("no zone")? as u16));
    w.set_clock(MIDNIGHT_MS);
    w.set_night(1.0);
    let home = walkable_near(w.terrain(), 120.0, 120.0);
    let classes = classes(db);
    let mut party = Vec::new();
    for (k, &c) in classes.iter().cycle().take(classes.len() * 2).enumerate() {
        // One of each at a high level with every skill, one of each early in its life.
        let level = if k < classes.len() { 60 } else { 4 };
        let at = walkable_near(
            w.terrain(),
            home.0 + (k % 4) as f32,
            home.1 + (k / 4) as f32,
        );
        let a = w
            .join_avatar(&caster(db, c, level), at.0, at.1)
            .ok_or("open: no slot")?;
        w.set_party(a, 1 + k as u16 / 4);
        party.push(a);
    }
    let foes: Vec<MonsterId> = ["bristlehog", "puffcap", "inkblot", "cragling"]
        .iter()
        .map(|k| MonsterId(db.monsters.find(k).expect("a monster") as u16))
        .collect();
    let mut cover = Cover::default();
    for t in 0..OPEN_TICKS {
        if t % 200 == 0 {
            for k in 0..10 {
                let rank = match k {
                    0 if t % 400 == 0 => MonsterRank::Boss,
                    k if k % 3 == 0 => MonsterRank::Elite,
                    _ => MonsterRank::Normal,
                };
                let (x, z) = walkable_near(
                    w.terrain(),
                    home.0 + 5.0 + (k % 5) as f32,
                    home.1 - 4.0 + (k / 5) as f32 * 3.0,
                );
                w.spawn_monster(foes[k as usize % foes.len()], rank, 12 + k as u8, x, z);
            }
        }
        for (k, &a) in party.iter().enumerate() {
            // The high levels hit hard enough on their own; the others are propped up now and
            // then, and left to die in between so respawns are covered.
            let life = w.avatars().life[usize::from(a)];
            if k < classes.len() && !life.dead && life.hp < life.max_hp * 0.3 {
                w.set_vitals(a, life.max_hp, 1.0e9);
            }
            let kind = act(&w, a, t + k as u32 * 7);
            w.apply(&[command(a, kind)]);
        }
        w.tick();
        cover.add(&w);
        writeln!(out, "open {t} {:016x}", w.state_hash()).map_err(|e| e.to_string())?;
    }
    use ZoneEventKind as K;
    cover.finish(
        "open",
        &[
            K::SkillCast,
            K::Damage,
            K::MonsterDied,
            K::AvatarDied,
            K::Evade,
            K::LootDropped,
            K::LevelUp,
        ],
        out,
    )
}

fn rift(db: &'static ContentDb, out: &mut String) -> Result<(), String> {
    let cfg = ZoneConfig {
        rift: Some(3),
        world_tier: db.rifts.tier,
        ..ZoneConfig::dungeon(9)
    };
    let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
    let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
    let mut w = ZoneWorld::new(cfg, db, terrain).map_err(|e| format!("{e:?}"))?;
    let mut party = Vec::new();
    for (k, &c) in classes(db).iter().enumerate() {
        let a = w
            .join_avatar(&caster(db, c, 99), start.0 + k as f32 * 0.5, start.1)
            .ok_or("rift: no slot")?;
        w.set_party(a, 1);
        party.push(a);
    }
    let mut cover = Cover::default();
    for t in 0..RIFT_TICKS {
        // The party stays up and goes together to the strongest monster left.
        let target = {
            let m = w.monsters();
            (0..m.used.len())
                .filter(|&i| m.used[i] && !m.life[i].dead)
                .max_by(|&x, &y| m.life[x].max_hp.total_cmp(&m.life[y].max_hp))
        };
        if let Some(m) = target {
            let p = w.monsters().pos[m];
            let lead = w.avatars().mv[usize::from(party[0])];
            if len2(lead.x - p.x, lead.z - p.z) > 100.0 {
                let (x, z) = walkable_near(w.terrain(), p.x + 2.0, p.z);
                for &a in &party {
                    w.gm_teleport(a, x, z);
                }
            }
        }
        for (k, &a) in party.iter().enumerate() {
            let life = w.avatars().life[usize::from(a)];
            if !life.dead {
                w.set_vitals(a, life.max_hp, 1.0e9);
            }
            let kind = act(&w, a, t + k as u32 * 7);
            w.apply(&[command(a, kind)]);
        }
        w.tick();
        cover.add(&w);
        writeln!(out, "rift {t} {:016x}", w.state_hash()).map_err(|e| e.to_string())?;
    }
    use ZoneEventKind as K;
    cover.finish(
        "rift",
        &[K::SkillCast, K::Damage, K::MonsterDied, K::LootDropped],
        out,
    )
}

/// The Glossator's Read Aloud is refused with no Word on the ground (docs/content/classes.md §8) and each bar
/// is a new world: Write Word, whose Word stays until it is read (a Footnote goes off under the first foe that
/// steps on it), and then Read Aloud open the class's first bar.
fn read_after_writing(db: &ContentDb, all: &mut [SkillId]) {
    for (front, key) in ["write_word", "read_aloud"].into_iter().enumerate() {
        let found = all
            .iter()
            .position(|s| db.skills.rows()[s.index()].key == key);
        if let Some(from) = found {
            all[front..=from].rotate_right(1);
        }
    }
}

/// Each class's skills, a bar at a time: every slot is cast, then what the bar left behind
/// (zones, traps, statuses, companions) plays out.
fn skills(db: &'static ContentDb, out: &mut String) -> Result<(), String> {
    let mut cover = Cover::default();
    for class in classes(db) {
        let mut all: Vec<SkillId> = (0..db.skills.rows().len())
            .filter(|&i| db.skills.rows()[i].class == class)
            .map(|i| SkillId(i as u16))
            .collect();
        read_after_writing(db, &mut all);
        for (n, load) in all.chunks(BAR_SIZE).enumerate() {
            let mut w = ZoneWorld::new(ZoneConfig::overworld(5), db, town_terrain())
                .map_err(|e| format!("{e:?}"))?;
            w.set_zone(ZoneId(db.zones.find("hearthmere").ok_or("no zone")? as u16));
            w.set_clock(MIDNIGHT_MS);
            w.set_night(1.0);
            let home = walkable_near(w.terrain(), 120.0, 120.0);
            let mut sheet = caster(db, class, 99);
            sheet.bar = [None; BAR_SIZE];
            for (slot, &skill) in sheet.bar.iter_mut().zip(load) {
                *slot = Some(skill);
            }
            let a = w
                .join_avatar(&sheet, home.0, home.1)
                .ok_or("skills: no slot")?;
            for k in 0..8 {
                let (x, z) = walkable_near(
                    w.terrain(),
                    home.0 + 4.0 + (k % 4) as f32,
                    home.1 - 1.0 + (k / 4) as f32 * 2.0,
                );
                // Every other one is weak, so that kills happen too.
                let (rank, level) = if k % 2 == 0 {
                    (MonsterRank::Elite, 99)
                } else {
                    (MonsterRank::Normal, 1)
                };
                w.spawn_monster(
                    MonsterId(db.monsters.find("bristlehog").ok_or("no monster")? as u16),
                    rank,
                    level,
                    x,
                    z,
                );
            }
            // The bar in order, each slot tried until it casts: a dash or a stun refuses one.
            let (mut slot, mut next, mut end, mut t) = (0, 0, SKILL_LIMIT, 0);
            while t < end {
                let max = w.avatars().life[usize::from(a)].max_hp;
                w.set_vitals(a, max, 1.0e9);
                let foe = nearest(&w, a, 60.0);
                let at = foe.and_then(|m| w.monster_ref(m as u16));
                let kind = if slot < load.len() && t >= next && t % 4 == 0 {
                    ZoneCommandKind::Cast(CastRequest {
                        slot: slot as u8,
                        target: at,
                        point: foe.map(|m| (w.monsters().pos[m].x, w.monsters().pos[m].z)),
                    })
                } else if at.is_some() {
                    ZoneCommandKind::Target {
                        target: at,
                        pursue: true,
                    }
                } else {
                    ZoneCommandKind::Stop
                };
                w.apply(&[command(a, kind)]);
                w.tick();
                cover.add(&w);
                let landed = load.get(slot).is_some_and(|skill| {
                    w.events().iter().any(|e| {
                        e.kind == ZoneEventKind::SkillCast
                            && e.actor == a
                            && e.value == u32::from(skill.0)
                    })
                });
                if landed {
                    slot += 1;
                    next = t + SKILL_BEAT;
                    if slot == load.len() {
                        end = t + SKILL_TAIL;
                    }
                }
                writeln!(out, "skills {} {n} {t} {:016x}", class.0, w.state_hash())
                    .map_err(|e| e.to_string())?;
                t += 1;
            }
            if let Some(skill) = load.get(slot) {
                let key = &db.skills.rows()[skill.index()].key;
                return Err(format!("skills: {key} was never cast"));
            }
        }
    }
    use ZoneEventKind as K;
    cover.finish("skills", &[K::SkillCast, K::Damage, K::MonsterDied], out)
}
