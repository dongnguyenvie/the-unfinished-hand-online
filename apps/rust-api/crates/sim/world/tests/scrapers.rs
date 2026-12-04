//! How long a fight with a Scraper lasts (`docs/specs/mmo.md` §11.9), for a player of its level and
//! one three levels above: each class against each, Scrapers of level 4, 7, 10, 15 and 19, in a rare of
//! the level per slot and with the skill points of that level. Both name the other, walk to it and
//! cast what is ready, as a player and the service do; nobody drinks, dodges or runs.
//!
//! A pair is fought twice, with the life of one of them topped up: the time the other one needs to
//! kill through everything done about it. The numbers it tunes are `dealt`, `taken`, `blow_cap_*`,
//! `pace_*` and `per_level` of `content/scraper_rules.json`.
//!
//! Run: `cargo test -p rb_sim_world --test scrapers -- --nocapture` (after `pnpm generate`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fmt::Write as _;
use std::sync::OnceLock;

mod class_plans;

use class_plans::{PLANS, class_id, db, hero, skill_id, wants_summon};
use rb_sim_content::ids::{ParamId, SkillId};
use rb_sim_math::len2;
use rb_sim_world::rpg::branch::Branches;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::tree::{
    BAR_SIZE, TreeAllocation, build_tree, can_allocate, points_earned, points_spent,
};
use rb_sim_world::zone::systems::pvp::PvpRestore;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZONE_SIZE, ZoneTerrain};
use rb_sim_world::zone::{CastRequest, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneWorld};

const WINDOW: f32 = 60.0;
const ROLLS: u64 = 4;
const LEVELS: [u8; 5] = [4, 7, 10, 15, 19];
/// Paces between the two when it starts.
const APART: f32 = 8.0;
/// The player's levels above the Scraper, and the seconds they need to kill it: the mean of each
/// class, of the Scraper and of the player.
const KILLS: [(u8, (f32, f32)); 2] = [(0, (9.0, 16.0)), (3, (6.0, 10.0))];
/// No player and no Scraper falls sooner.
const PLAYER_FALLS: f32 = 8.0;
const SCRAPER_FALLS: f32 = 5.0;
/// The level a branch is chosen at.
const BRANCH: u8 = 15;

/// A class's plan from the branch level on, and what it casts before, the basic first.
const KITS: [(&str, &[&str]); 5] = [
    (
        "warden: debt_ledger",
        &["strike", "reaping", "pyreline", "cleave"],
    ),
    (
        "emberwright: kiln",
        &["spark", "chainlightning", "icelance", "emberbolt"],
    ),
    (
        "strider: wind_bow",
        &[
            "quickshot",
            "shadowfang",
            "venomburst",
            "piercingshot",
            "arrowfan",
        ],
    ),
    ("tamer: pack", &["lash", "sic", "sketch_mastiff"]),
    (
        "glossator: red_pen",
        &[
            "inkflick",
            "rubric",
            "write_word",
            "draft_sword",
            "strikethrough",
        ],
    ),
];

/// A spot of open country, where a Scraper and a player may fight.
fn country() -> &'static (ZoneTerrain, f32, f32) {
    static T: OnceLock<(ZoneTerrain, f32, f32)> = OnceLock::new();
    T.get_or_init(|| {
        let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0);
        for i in -50..=50 {
            for j in -50..=50 {
                let (x, z) = (ZONE_SIZE as f32 + i as f32 * 8.0, j as f32 * 8.0);
                let clear = (-7..=7).all(|dx| {
                    (-7..=7).all(|dz| t.is_walkable(x + dx as f32 * 2.0, z + dz as f32 * 2.0))
                });
                let far = t
                    .sites()
                    .iter()
                    .all(|s| len2(s.x - x, s.z - z) > 60.0 * 60.0);
                if clear && far {
                    return (t, x, z);
                }
            }
        }
        panic!("no open ground");
    })
}

/// The kit's hero with no more than the skill points of `level`: rank 1 of what opens, in order,
/// then one more rank each, round and round.
fn fighter(kit: usize, level: u8, seed: u64) -> CharacterSheet {
    let plan = PLANS.iter().find(|p| p.name == KITS[kit].0).unwrap();
    let mut sheet = hero(plan, level, seed);
    let keys = if level < BRANCH {
        sheet.branches = Branches::default();
        KITS[kit].1
    } else {
        &plan.bar[..]
    };
    let tree = build_tree(db(), class_id(plan.class));
    sheet.tree = TreeAllocation::new();
    let earned = points_earned(level, 0);
    loop {
        let before = points_spent(&sheet.tree);
        for key in keys {
            let node = tree.find(db(), key).unwrap();
            let open = sheet
                .branches
                .node_open(db(), tree.get(node).unwrap(), level)
                .is_ok();
            let left = earned - points_spent(&sheet.tree);
            if open && can_allocate(db(), &tree, &sheet.tree, node, left).is_ok() {
                sheet.tree.set_rank(node, sheet.tree.rank(node) + 1);
            }
        }
        if points_spent(&sheet.tree) == before {
            break;
        }
    }
    sheet.bar = [None; BAR_SIZE];
    let known = keys
        .iter()
        .filter(|k| sheet.tree.rank_by_key(db(), &tree, k) > 0);
    for (slot, key) in sheet.bar.iter_mut().zip(known) {
        *slot = Some(skill_id(key));
    }
    sheet
}

/// The first skill past the basic that is ready, affordable and (a summon) not out, else the basic.
fn choose(w: &ZoneWorld, a: u16, kit: usize) -> usize {
    let ai = usize::from(a);
    let plan = PLANS.iter().find(|p| p.name == KITS[kit].0).unwrap();
    let need = |id: SkillId, k: &str| {
        let param = db().params.find(k).map(|i| ParamId(i as u16));
        w.avatars().build[ai]
            .skill(id)
            .and_then(|x| param.and_then(|p| x.params.get(p)))
            .unwrap_or(0.0)
    };
    let ready = |slot: &usize| {
        w.avatars().sheet[ai].bar[*slot].is_some_and(|id| {
            let def = db().skills.get(id.index()).unwrap();
            w.cooldown_left(a, id) <= 0.0
                && need(id, "cost").max(need(id, "minUnit")) <= w.avatars().life[ai].resource
                && (def.pet.is_none() || wants_summon(w, plan, a, id))
        })
    };
    (1..BAR_SIZE).find(ready).unwrap_or(0)
}

/// `levels` are the player's and the Scraper's. Seconds until the `falls`-th of (player, Scraper) falls, the other one's life topped up.
fn bout(player: usize, scraper: usize, levels: [u8; 2], roll: u64, falls: usize) -> f32 {
    let (terrain, x, z) = country();
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(7 + roll)
    };
    let mut w = ZoneWorld::new(cfg, db(), terrain.clone()).unwrap();
    let seed = 1000 + u64::from(levels[1]) + roll * 7919;
    let kits = [player, scraper];
    let slots = [0, 1].map(|i| {
        let sheet = fighter(kits[i], levels[i], seed + i as u64);
        let a = w.join_avatar(&sheet, x + APART * i as f32, *z).unwrap();
        w.set_pvp(
            a,
            &PvpRestore {
                key: 100 + i as u64,
                wanderer: i == 1,
                scraper: i == 1,
                ..PvpRestore::default()
            },
        );
        a
    });
    w.tick();
    for tick in 0..(WINDOW / w.dt()) as u32 {
        let up = slots[1 - falls];
        let l = w.avatars().life[usize::from(up)];
        w.set_vitals(up, l.max_hp, l.resource);
        for i in 0..2 {
            let (me, foe) = (slots[i], slots[1 - i]);
            let target = w.avatar_ref(foe);
            let at = w.avatars().mv[usize::from(foe)];
            if w.targeted_avatar(me) != Some(foe) || tick % 30 == 0 {
                w.apply(&[ZoneCommand {
                    avatar: me,
                    kind: ZoneCommandKind::Target {
                        target,
                        pursue: true,
                    },
                }]);
            }
            w.apply(&[ZoneCommand {
                avatar: me,
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: choose(&w, me, kits[i]) as u8,
                    target,
                    point: Some((at.x, at.z)),
                }),
            }]);
        }
        w.tick();
        if w.avatars().life[usize::from(slots[falls])].dead {
            return tick as f32 * w.dt();
        }
        assert_eq!(w.scraper_foe(slots[1]), Some(slots[0]), "still engaged");
    }
    WINDOW
}

#[test]
fn a_scraper_is_no_sponge_and_no_player_falls_fast() {
    let n = KITS.len();
    let name = |i: usize| KITS[i].0.split(':').next().unwrap();
    let mut misses = String::new();
    let mut table = String::from(
        "| Scraper | player | class | player falls: soonest | mean | Scraper of the class falls: soonest | mean | by a player of the class: mean |\n\
         | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for level in LEVELS {
        for (above, kills) in KILLS {
            // By the Scraper's class: the player's fall, the Scraper's, and by the player's class.
            let (mut soonest, mut mean) = ([[WINDOW; 5]; 2], [[0.0f32; 5]; 3]);
            for s in 0..n {
                for p in 0..n {
                    for roll in 0..ROLLS {
                        let t = [0, 1].map(|f| bout(p, s, [level + above, level], roll, f));
                        for i in 0..2 {
                            soonest[i][s] = soonest[i][s].min(t[i]);
                            mean[i][s] += t[i] / (n as u64 * ROLLS) as f32;
                        }
                        mean[2][p] += t[1] / (n as u64 * ROLLS) as f32;
                    }
                }
            }
            for c in 0..n {
                writeln!(
                    table,
                    "| {level} | {} | {} | {:.1} s | {:.1} s | {:.1} s | {:.1} s | {:.1} s |",
                    level + above,
                    name(c),
                    soonest[0][c],
                    mean[0][c],
                    soonest[1][c],
                    mean[1][c],
                    mean[2][c]
                )
                .unwrap();
                let who = format!("L{level} {} +{above}", name(c));
                if soonest[0][c] < PLAYER_FALLS {
                    writeln!(misses, "{who}: a player down in {:.1} s", soonest[0][c]).unwrap();
                }
                if soonest[1][c] < SCRAPER_FALLS {
                    writeln!(misses, "{who}: a Scraper down in {:.1} s", soonest[1][c]).unwrap();
                }
                for (what, t) in [("falls in", mean[1][c]), ("kills in", mean[2][c])] {
                    if !(kills.0..=kills.1).contains(&t) {
                        writeln!(misses, "{who}: {what} {t:.1} s").unwrap();
                    }
                }
            }
        }
    }
    println!("\n{ROLLS} gear rolls a pair:\n\n{table}");
    assert!(misses.is_empty(), "{misses}");
}
