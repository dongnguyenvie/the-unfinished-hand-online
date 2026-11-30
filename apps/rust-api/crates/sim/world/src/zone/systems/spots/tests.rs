//! Training spots: filling, the respawn timer, level bands, party scaling, the channel cap, night
//! spots, elite and champion packs, the treasure creature, and determinism. Reads `content/gen/content.bin`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::OnceLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, ZoneId};
use rb_sim_content::world::{SpotDef, SpotRules};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;

use super::*;
use crate::rpg::build::CharacterSheet;
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::world::{ZoneConfig, ZoneWorld};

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

/// The content with other spot rules.
fn db_with(change: impl FnOnce(&mut SpotRules)) -> &'static ContentDb {
    let mut db = db().clone();
    change(&mut db.spot_rules);
    Box::leak(Box::new(db))
}

fn spot(key: &str) -> &'static SpotDef {
    db().spots.rows().iter().find(|s| s.key == key).unwrap()
}

/// The ground within 48 units of a spot.
fn ground(def: &SpotDef) -> ZoneTerrain {
    let [zx, zz] = db().zones.get(def.zone.index()).unwrap().at.unwrap();
    ZoneTerrain::generate_overworld_rect(
        DEFAULT_WORLD_SEED,
        i32::from(zx),
        i32::from(zz),
        def.at[0] as i32 - 48,
        def.at[1] as i32 - 48,
        96,
        96,
    )
}

/// A zone with spots and no ambient packs.
fn zone_on(db: &'static ContentDb, terrain: ZoneTerrain, zone: ZoneId, seed: u64) -> ZoneWorld {
    let mut cfg = ZoneConfig::overworld(seed);
    cfg.ambient_cap = 0;
    let mut w = ZoneWorld::new(cfg, db, terrain).unwrap();
    w.set_zone(zone);
    w
}

fn join(w: &mut ZoneWorld, x: f32, z: f32) -> u16 {
    let cid = ClassId(w.db.classes.find("warden").unwrap() as u16);
    let mut uid = 1;
    let sheet = CharacterSheet::new_starter(w.db, cid, &mut Pcg32::new(1, 1), &mut uid);
    w.join_avatar(&sheet, x, z).unwrap()
}

/// A world around `key` with one avatar at its centre.
fn at_spot(db: &'static ContentDb, key: &str, seed: u64) -> (ZoneWorld, &'static SpotDef) {
    let def = spot(key);
    let mut w = zone_on(db, ground(def), def.zone, seed);
    join(&mut w, def.at[0], def.at[1]);
    (w, def)
}

/// Ticks `seconds`, with avatars no monster can kill.
fn run_for(w: &mut ZoneWorld, seconds: f32) {
    for _ in 0..(seconds * f32::from(w.cfg.tick_hz)).round() as u32 {
        for life in &mut w.avatars.life {
            (life.hp, life.max_hp) = (1.0e9, 1.0e9);
        }
        w.tick();
    }
}

fn state<'a>(w: &'a ZoneWorld, key: &str) -> &'a Spot {
    w.training_spots()
        .iter()
        .find(|s| w.db.spots.rows()[s.def()].key == key)
        .unwrap()
}

/// The live monster slots of each pack that is out.
fn packs(w: &ZoneWorld, key: &str) -> Vec<Vec<usize>> {
    state(w, key)
        .packs()
        .iter()
        .map(|p| {
            p.members()
                .iter()
                .filter(|&&r| monster_ref_live(w, r))
                .map(|r| usize::from(r.slot))
                .collect::<Vec<_>>()
        })
        .filter(|p| !p.is_empty())
        .collect()
}

fn kill(w: &mut ZoneWorld, slots: &[usize]) {
    for &m in slots {
        w.monsters.life[m].dead = true;
        w.monsters.life[m].hp = 0.0;
    }
}

fn live_monsters(w: &ZoneWorld) -> usize {
    (0..w.monsters.used.len())
        .filter(|&m| w.monsters.used[m] && !w.monsters.life[m].dead)
        .count()
}

#[test]
fn a_spot_fills_to_its_cap_and_stays_there() {
    let (mut w, def) = at_spot(db(), "commons_hedges", 7);
    run_for(&mut w, 5.0);
    let out = packs(&w, "commons_hedges");
    assert_eq!(out.len(), usize::from(def.packs));
    for p in &out {
        assert!((usize::from(def.pack_size[0])..=usize::from(def.pack_size[1])).contains(&p.len()));
        for &m in p {
            let home = &w.monsters.ai[m];
            assert!(
                len2(home.hx - def.at[0], home.hz - def.at[1]) <= (def.r + 4.0) * (def.r + 4.0)
            );
        }
    }
    let n = live_monsters(&w);
    run_for(&mut w, 60.0);
    assert_eq!(packs(&w, "commons_hedges").len(), usize::from(def.packs));
    assert_eq!(live_monsters(&w), n);
}

#[test]
fn a_cleared_pack_comes_back_after_its_timer() {
    let (mut w, def) = at_spot(db(), "commons_hedges", 8);
    run_for(&mut w, 5.0);
    let full = usize::from(def.packs);
    let victim = packs(&w, "commons_hedges")[0].clone();
    // One member left: the pack is still out and no timer runs.
    kill(&mut w, &victim[1..]);
    run_for(&mut w, f32::from(def.respawn_s) + 5.0);
    assert_eq!(packs(&w, "commons_hedges").len(), full);
    kill(&mut w, &victim[..1]);
    run_for(&mut w, 1.0);
    assert_eq!(packs(&w, "commons_hedges").len(), full - 1);
    run_for(&mut w, f32::from(def.respawn_s) - 2.0);
    assert_eq!(
        packs(&w, "commons_hedges").len(),
        full - 1,
        "back too early"
    );
    run_for(&mut w, 2.0);
    assert_eq!(packs(&w, "commons_hedges").len(), full);
}

/// Every spot of the content, on its own ground: it reaches its cap, with monsters of its table,
/// inside its level range, which is inside the zone band.
#[test]
fn every_spot_fills_inside_its_band() {
    for def in db().spots.rows() {
        let (mut w, _) = at_spot(db(), &def.key, 11);
        w.set_night(if def.night { 1.0 } else { 0.0 });
        run_for(&mut w, 6.0);
        let out = packs(&w, &def.key);
        assert_eq!(out.len(), usize::from(def.packs), "{}", def.key);
        let band = db().zones.get(def.zone.index()).unwrap().band;
        for &m in out.iter().flatten() {
            let info = &w.monsters.info[m];
            assert!(
                (def.level[0]..=def.level[1]).contains(&info.level)
                    && (band[0]..=band[1]).contains(&info.level),
                "{}: level {}",
                def.key,
                info.level
            );
            assert!(
                def.pack.iter().any(|p| p.monster == info.def),
                "{}",
                def.key
            );
        }
    }
}

#[test]
fn a_spot_waits_for_an_avatar_and_empties_when_everyone_leaves() {
    let def = spot("commons_hedges");
    let mut w = zone_on(db(), ground(def), def.zone, 9);
    run_for(&mut w, 3.0);
    assert_eq!(live_monsters(&w), 0);
    let a = usize::from(join(&mut w, def.at[0], def.at[1]));
    run_for(&mut w, 5.0);
    assert!(!packs(&w, "commons_hedges").is_empty());
    (w.avatars.mv[a].x, w.avatars.mv[a].z) = (def.at[0] + 500.0, def.at[1]);
    // Packs that were after the avatar walk home first.
    run_for(&mut w, 30.0);
    assert!(packs(&w, "commons_hedges").is_empty());
    assert_eq!(live_monsters(&w), 0);
}

#[test]
fn more_parties_raise_the_pack_count_up_to_the_cap() {
    let (mut w, def) = at_spot(db(), "commons_hedges", 10);
    let base = usize::from(def.packs);
    let count = |w: &ZoneWorld| packs(w, "commons_hedges").len();
    // Two avatars of one party are one party.
    join(&mut w, def.at[0] + 1.0, def.at[1]);
    w.set_party(0, 1);
    w.set_party(1, 1);
    run_for(&mut w, 8.0);
    assert_eq!(count(&w), base);
    // A second party: × 1.5.
    w.set_party(1, 2);
    run_for(&mut w, 8.0);
    assert_eq!(count(&w), base * 3 / 2);
    // Seven parties: capped at × 3.
    for k in 2..7_u16 {
        let a = join(&mut w, def.at[0], def.at[1] + f32::from(k));
        w.set_party(a, 0);
    }
    run_for(&mut w, 20.0);
    assert_eq!(count(&w), base * 3);
}

#[test]
fn the_extra_packs_do_not_skip_the_respawn_timer() {
    let (mut w, def) = at_spot(db(), "commons_hedges", 12);
    run_for(&mut w, 5.0);
    let victim = packs(&w, "commons_hedges")[0].clone();
    kill(&mut w, &victim);
    run_for(&mut w, 10.0);
    assert_eq!(
        packs(&w, "commons_hedges").len(),
        usize::from(def.packs) - 1
    );
}

#[test]
fn the_channel_cap_bounds_the_spot_monsters() {
    let (mut w, _) = at_spot(db_with(|r| r.channel_cap = 11), "commons_hedges", 13);
    run_for(&mut w, 30.0);
    let n = live_monsters(&w);
    assert!((7..=11).contains(&n), "{n}");
}

#[test]
fn night_spots_fill_only_after_dark() {
    let def = db().spots.rows().iter().find(|s| s.night).unwrap();
    let (mut w, _) = at_spot(db(), &def.key, 14);
    w.set_night(0.0);
    run_for(&mut w, 5.0);
    assert!(packs(&w, &def.key).is_empty());
    w.set_night(1.0);
    run_for(&mut w, 5.0);
    assert!(!packs(&w, &def.key).is_empty());
}

#[test]
fn champion_packs_are_one_kind_with_shared_affixes() {
    let content = db_with(|r| {
        r.champion_chance = 1.0;
        r.elite_min_level = 1;
    });
    let (mut w, _) = at_spot(content, "commons_hedges", 15);
    run_for(&mut w, 5.0);
    let size = usize::from(content.spot_rules.champion_size);
    for p in packs(&w, "commons_hedges") {
        let elites: Vec<_> = p
            .iter()
            .map(|&m| w.monsters.info[m])
            .filter(|i| i.rank == MonsterRank::Elite)
            .collect();
        assert_eq!(elites.len(), size.min(p.len()));
        assert!(elites[0].affix_len > 0);
        for e in &elites {
            assert_eq!(
                (e.def, e.affixes, e.affix_mask),
                (elites[0].def, elites[0].affixes, elites[0].affix_mask)
            );
        }
    }
}

#[test]
fn the_elite_chance_decides_the_pack_leader() {
    let elites = |w: &ZoneWorld| -> Vec<usize> {
        packs(w, "commons_hedges")
            .iter()
            .map(|p| p.iter().filter(|&&m| w.monsters.info[m].elite()).count())
            .collect()
    };
    for (chance, want) in [(0.0, 0), (1.0, 1)] {
        let content = db_with(|r| {
            r.champion_chance = 0.0;
            r.elite_chance = chance;
            r.elite_night_bonus = 0.0;
            r.elite_min_level = 1;
        });
        let (mut w, _) = at_spot(content, "commons_hedges", 16);
        run_for(&mut w, 5.0);
        assert!(elites(&w).iter().all(|&n| n == want), "{:?}", elites(&w));
    }
}

#[test]
fn the_top_of_the_pack_roll_brings_a_treasure_creature() {
    let thief = db()
        .spot_rules
        .treasure
        .expect("content names a treasure creature");
    assert!(db().spot_rules.treasure_chance > 0.0 && db().spot_rules.treasure_chance <= 0.01);
    let thieves = |w: &ZoneWorld| -> Vec<usize> {
        packs(w, "commons_hedges")
            .iter()
            .map(|p| {
                p.iter()
                    .filter(|&&m| w.monsters.info[m].def == thief)
                    .count()
            })
            .collect()
    };
    for (chance, want) in [(0.0, 0), (1.0, 1)] {
        let content = db_with(|r| {
            r.champion_chance = 0.0;
            r.elite_chance = 0.0;
            r.elite_night_bonus = 0.0;
            r.treasure_chance = chance;
        });
        let (mut w, _) = at_spot(content, "commons_hedges", 16);
        run_for(&mut w, 2.0);
        let got = thieves(&w);
        assert!(!got.is_empty());
        assert!(got.iter().all(|&n| n == want), "{got:?}");
    }
    assert!(treasure(0.999, 0.005) && !treasure(0.99, 0.005) && !treasure(0.9999, 0.0));
}

#[test]
fn ambient_packs_stay_out_of_a_spot() {
    let def = spot("commons_hedges");
    let mut w = ZoneWorld::new(ZoneConfig::overworld(17), db(), ground(def)).unwrap();
    w.set_zone(def.zone);
    // Within sight of the spot but too far to wake it: only the ambient spawner runs.
    join(&mut w, def.at[0] + 61.0, def.at[1]);
    let keep_out = def.r + db().spot_rules.ambient_margin - 3.6;
    for _ in 0..40 {
        run_for(&mut w, 1.0);
        for m in 0..w.monsters.used.len() {
            if w.monsters.used[m] && w.monsters.info[m].ambient {
                let ai = &w.monsters.ai[m];
                assert!(len2(ai.hx - def.at[0], ai.hz - def.at[1]) > keep_out * keep_out);
            }
        }
    }
}

/// Ambient and den monsters outside the circles take the zone's levels, not `level_at` (1 or 2
/// around Hearthmere, about 25 in Rimeholt, which the content bands 30–32).
#[test]
fn ambient_and_den_monsters_stay_inside_the_zone_band() {
    let mut dens_seen = 0;
    for key in ["commons_hedges", "cellar_steps", "rime_frost_wood"] {
        let def = spot(key);
        let band = db().zones.get(def.zone.index()).unwrap().band;
        let [zx, zz] = db().zones.get(def.zone.index()).unwrap().at.unwrap();
        let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, zx.into(), zz.into());
        let den = terrain.sites().iter().find(|s| s.den).map(|s| (s.x, s.z));
        let mut w = ZoneWorld::new(ZoneConfig::overworld(19), db(), terrain).unwrap();
        w.set_zone(def.zone);
        // Out of reach of the spot, then beside a den when the zone has one.
        let a = usize::from(join(&mut w, def.at[0] + 61.0, def.at[1]));
        let (mut ambient, mut dens) = (0, 0);
        for step in 0..2 {
            if step == 1 {
                let Some((x, z)) = den else { break };
                (w.avatars.mv[a].x, w.avatars.mv[a].z) = (x + 40.0, z);
            }
            run_for(&mut w, 30.0);
            for m in 0..w.monsters.used.len() {
                let info = &w.monsters.info[m];
                if !w.monsters.used[m] || !(info.ambient || info.resident) {
                    continue;
                }
                assert!(
                    (band[0]..=band[1]).contains(&info.level),
                    "{key}: level {} outside {band:?}",
                    info.level
                );
                ambient += usize::from(info.ambient);
                dens += usize::from(info.resident);
            }
        }
        assert!(ambient > 0, "{key}: no ambient monsters");
        assert!(den.is_none() || dens > 0, "{key}: den not stocked");
        dens_seen += dens;
    }
    assert!(dens_seen > 0, "no den was tried");
}

#[test]
fn the_same_seed_fills_the_same_spot() {
    let hash = || {
        let (mut w, _) = at_spot(db(), "commons_hedges", 18);
        run_for(&mut w, 5.0);
        let victim = packs(&w, "commons_hedges")[1].clone();
        kill(&mut w, &victim);
        run_for(&mut w, 40.0);
        w.state_hash()
    };
    assert_eq!(hash(), hash());
}
