//! How long a fight with a Scraper of one's own level lasts (`docs/specs/mmo.md` §11.9): each class
//! against each, at levels 10, 15 and 19, in a rare of the level per slot and with the skill points
//! of that level. Both name the other, walk to it and cast what is ready, as a player and the
//! service do; nobody drinks, dodges or runs.
//!
//! A pair is fought twice, with the life of one of them topped up: the time the other one needs to
//! kill through everything done about it. The sooner of the two is how long the fight lasts. The
//! numbers it tunes are `dealt`, `taken`, `blow_cap` and `pace` of `content/scraper_rules.json`.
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
const LEVELS: [u8; 3] = [10, 15, 19];
/// Paces between the two when it starts.
const APART: f32 = 8.0;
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

/// Seconds until the `falls`-th of (player, Scraper) falls, the other one's life topped up.
fn bout(player: usize, scraper: usize, level: u8, roll: u64, falls: usize) -> f32 {
    let (terrain, x, z) = country();
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(7 + roll)
    };
    let mut w = ZoneWorld::new(cfg, db(), terrain.clone()).unwrap();
    let seed = 1000 + u64::from(level) + roll * 7919;
    let kits = [player, scraper];
    let slots = [0, 1].map(|i| {
        let sheet = fighter(kits[i], level, seed + i as u64);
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
fn a_fight_of_equals_lasts_12_to_25_s_and_nobody_falls_under_8() {
    let mut misses = String::new();
    let mut table = String::from(
        "| level | Scraper | player falls: soonest | mean | Scraper falls: soonest | mean | a fight, mean of the classes | shortest, longest pair |\n\
         | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for level in LEVELS {
        for (s, (kit, _)) in KITS.iter().enumerate() {
            let (mut soonest, mut mean) = ([WINDOW; 2], [0.0; 2]);
            let (mut fight, mut range) = (0.0, (WINDOW, 0.0f32));
            for p in 0..KITS.len() {
                let mut pair = 0.0;
                for roll in 0..ROLLS {
                    let t = [0, 1].map(|falls| bout(p, s, level, roll, falls));
                    for i in 0..2 {
                        soonest[i] = soonest[i].min(t[i]);
                        mean[i] += t[i] / (KITS.len() as u64 * ROLLS) as f32;
                    }
                    pair += t[0].min(t[1]) / ROLLS as f32;
                }
                fight += pair / KITS.len() as f32;
                range = (range.0.min(pair), range.1.max(pair));
            }
            let name = kit.split(':').next().unwrap();
            writeln!(
                table,
                "| {level} | {name} | {:.1} s | {:.1} s | {:.1} s | {:.1} s | {fight:.1} s | {:.1} s, {:.1} s |",
                soonest[0], mean[0], soonest[1], mean[1], range.0, range.1
            )
            .unwrap();
            if soonest[0] < 8.0 {
                writeln!(misses, "L{level} {name}: down in {:.1} s", soonest[0]).unwrap();
            }
            if !(12.0..=25.0).contains(&fight) {
                writeln!(misses, "L{level} {name}: a fight of {fight:.1} s").unwrap();
            }
        }
    }
    println!("\nFights of equals, {ROLLS} gear rolls a pair:\n\n{table}");
    assert!(misses.is_empty(), "{misses}");
}
