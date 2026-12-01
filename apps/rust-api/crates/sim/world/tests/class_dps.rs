//! The class balance gate (issue #206, `docs/content/balance.md`): a headless DPS sim per class.
//!
//! Each class at levels 30, 60 and 99 wears one rare of its level per slot (no aspects), has
//! every class skill learned at rank 1 (no passives, no mastery, all stat points on its primary
//! attribute) and runs a fixed rotation of its starting and core skills against
//!
//! - **single**: a boss-rank monster of the hero's level, for [`WINDOW`] seconds (a new boss
//!   steps up when it dies, so the DPS is sustained, not a burst);
//! - **pack**: eight normal monsters of the hero's level around it, for the same time.
//!
//! The hero's hp is topped up every tick, so the run never ends in a death; the damage the
//! monsters did is counted instead. The table is printed (`--nocapture`). The only assertions
//! are loose: every class deals damage and no class is outside
//! [`LOW`]x to [`HIGH`]x the median of its level. A balance change that moves a class on
//! purpose updates the table in `docs/content/balance.md` and, if it must, the bounds here.
//!
//! Run: `cargo test -p rb_sim_world --test class_dps -- --nocapture` (after `pnpm generate`).
//!
//! The **target band** of the number pass (#266) is tighter and one gear roll is too noisy for it,
//! so it is a second, ignored test over [`GEAR_ROLLS`] rolls. Run it after a balance change:
//! `cargo test -p rb_sim_world --test class_dps -- --ignored --nocapture`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fmt::Write as _;
use std::sync::OnceLock;

use rb_sim_content::common::{ItemKind, MonsterRank, Rarity};
use rb_sim_content::ids::{ClassId, ItemBaseId, MonsterId, SkillId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sin_cos};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{EquipSlot, Inventory, slots_for};
use rb_sim_world::rpg::items::{RollOptions, generate_item, usable_by};
use rb_sim_world::rpg::stats::stat_points_earned;
use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::pets::{PET_SLOTS, Pets};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    CastRequest, MonsterRef, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
    event_flags,
};

/// Seconds a run lasts at most (it ends early when everything is dead).
const WINDOW: f32 = 30.0;
/// Ticks a second (`ZoneConfig::dungeon`).
const HZ: f32 = 20.0;
/// Words the Glossator writes before reading them.
const PAGE: usize = 3;
/// Monsters in the pack.
const PACK: usize = 8;
/// A class's DPS may be this fraction of its level's median, at least.
const LOW: f64 = 0.25;
/// A class's DPS may be this multiple of its level's median, at most.
const HIGH: f64 = 4.0;
/// Gear rolls the target band is measured over (roll 0 is the table's).
const GEAR_ROLLS: u64 = 32;
/// Target band for a creatable class, as the mean over the rolls of its multiple of the
/// creatable classes' median on the same roll: single-target DPS, pack DPS and the time to the
/// first boss kill (0.8 and 1.25 are the same factor either way).
const BAND: (f64, f64) = (0.8, 1.25);
/// No creatable class kills the first boss sooner than this many seconds, on any roll.
const FIRST_KILL_FLOOR: f64 = 0.7;
const LEVELS: [u8; 3] = [30, 60, 99];

/// What a class casts, best first: the first skill that is ready, affordable (its `cost` and
/// `minUnit`) and (for a summon) not yet out is cast each tick. `bar[0]` is the basic attack and the fallback.
struct Plan {
    class: &'static str,
    /// Bar slots 0..: the basic first, then the skills of `rotation`.
    bar: [&'static str; BAR_SIZE],
    /// Slots to try each tick, in order; slot 0 (the basic) is the last resort.
    rotation: &'static [usize],
    /// A passive the class wants (the Tamer's second companion), or "".
    passive: &'static str,
}

const PLANS: [Plan; 6] = [
    Plan {
        class: "warden",
        bar: [
            "strike",
            "cleave",
            "whirl",
            "earthsplitter",
            "brand",
            "rally",
        ],
        rotation: &[4, 3, 1, 2, 0],
        passive: "",
    },
    Plan {
        class: "emberwright",
        bar: [
            "spark",
            "emberbolt",
            "icelance",
            "chainlightning",
            "inkfall",
            "vent",
        ],
        rotation: &[4, 1, 2, 3, 0],
        passive: "",
    },
    Plan {
        class: "strider",
        bar: [
            "quickshot",
            "piercingshot",
            "arrowfan",
            "rainofarrows",
            "huntersmark",
            "tumble",
        ],
        rotation: &[4, 3, 1, 2, 0],
        passive: "",
    },
    Plan {
        class: "cyborg",
        bar: [
            "pulselaser",
            "attentionbeam",
            "gradientdescent",
            "tokenstorm",
            "scalinglaw",
            "firewall",
        ],
        rotation: &[4, 1, 2, 3, 0],
        passive: "",
    },
    Plan {
        class: "tamer",
        bar: [
            "lash",
            "sketch_mastiff",
            "sketch_finch",
            "sic",
            "whipcrack",
            "pounce",
        ],
        rotation: &[1, 2, 5, 4, 3, 0],
        passive: "full_page",
    },
    Plan {
        class: "glossator",
        bar: [
            "inkflick",
            "strikethrough",
            "blot",
            "redline",
            "write_word",
            "read_aloud",
        ],
        rotation: &[5, 2, 1, 3, 4, 0],
        passive: "",
    },
];

// ---------------------------------------------------------------------------------------------
// Harness

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path)
                .expect("content/gen/content.bin missing; run `pnpm generate` first");
            Content::decode(&bytes).expect("valid content.bin")
        })
        .db
}

fn terrain() -> &'static ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| {
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
    })
}

/// A walkable, dry point with walkable ground in a 32-unit box around it.
fn open_ground() -> (f32, f32) {
    static SPOT: OnceLock<(f32, f32)> = OnceLock::new();
    *SPOT.get_or_init(|| {
        let t = terrain();
        for half in [16, 12] {
            for r in 0..100 {
                for k in 0..(8 * r.max(1)) {
                    let ang = k as f32 / (8 * r.max(1)) as f32 * std::f32::consts::TAU;
                    let (s, c) = sin_cos(ang);
                    let (x, z) = (c * r as f32 * 2.0, s * r as f32 * 2.0);
                    let ok = (-half..=half)
                        .all(|i| (-half..=half).all(|j| t.is_walkable(x + i as f32, z + j as f32)));
                    if ok {
                        return (x, z);
                    }
                }
            }
        }
        panic!("no open ground in the test terrain");
    })
}

fn skill_id(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

fn class_id(key: &str) -> ClassId {
    ClassId(db().classes.find(key).unwrap() as u16)
}

/// The best base of `slot` the class can wear at `level`: the one that drops highest, not above
/// the level, among the plain (not regional) bases; weapons of the class's first weapon type,
/// offhands of its first offhand type. A class's own special base (the Cyborg's arm cannon, its
/// only weapon) is kept: without it the class would fight unarmed.
fn best_base(
    class: ClassId,
    level: u8,
    slot: rb_sim_content::common::BaseSlot,
) -> Option<ItemBaseId> {
    let cls = db().classes.get(class.index()).unwrap();
    let mut best: Option<(u8, ItemBaseId)> = None;
    for (i, b) in db().item_bases.rows().iter().enumerate() {
        let id = ItemBaseId(i as u16);
        let own_gear = cls.gear.contains(&id);
        if b.slot != slot
            || !usable_by(cls, id, b)
            || (b.special && !own_gear)
            || !b.zones.is_empty()
        {
            continue;
        }
        match b.kind {
            ItemKind::Weapon if b.weapon_type.as_ref() != cls.weapons.first() => continue,
            ItemKind::Offhand if b.weapon_type.as_ref() != cls.offhands.first() => continue,
            _ => {}
        }
        if b.levels[0] > level {
            continue;
        }
        if best.is_none_or(|(l, _)| b.levels[0] > l) {
            best = Some((b.levels[0], id));
        }
    }
    best.map(|(_, id)| id)
}

/// A `level` hero of the plan's class: the standard gear (a rare of the level per slot), every
/// class skill at rank 1, the stat points on the primary attribute and the plan's bar.
fn hero(plan: &Plan, level: u8, seed: u64) -> CharacterSheet {
    let class = class_id(plan.class);
    let mut rng = Pcg32::new(seed, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    sheet.level = level;
    sheet.inventory = Inventory::new();

    let mut gear_rng = Pcg32::new(seed, 2);
    let mut two_handed = false;
    for slot in EquipSlot::ALL {
        if slot == EquipSlot::Mount {
            continue; // not part of the standard gear: it deals no damage
        }
        let base_slot = [
            rb_sim_content::common::BaseSlot::Helm,
            rb_sim_content::common::BaseSlot::Chest,
            rb_sim_content::common::BaseSlot::Gloves,
            rb_sim_content::common::BaseSlot::Legs,
            rb_sim_content::common::BaseSlot::Boots,
            rb_sim_content::common::BaseSlot::Amulet,
            rb_sim_content::common::BaseSlot::Ring,
            rb_sim_content::common::BaseSlot::Ring,
            rb_sim_content::common::BaseSlot::Weapon,
            rb_sim_content::common::BaseSlot::Offhand,
        ][slot.index()];
        debug_assert!(slots_for(base_slot).contains(&slot));
        let Some(base) = best_base(class, level, base_slot) else {
            continue; // the class has no such piece (the Cyborg's offhand)
        };
        let hands = db().item_bases.get(base.index()).unwrap().hands;
        if slot == EquipSlot::Offhand && two_handed {
            continue;
        }
        two_handed |= slot == EquipSlot::Mainhand && hands == Some(2);
        uid += 1;
        let mut item = generate_item(
            db(),
            &mut gear_rng,
            uid,
            &RollOptions {
                ilvl: u16::from(level),
                rarity: Some(Rarity::Rare),
                base: Some(base),
                class_id: Some(class),
                ..RollOptions::default()
            },
        );
        item.fresh = false;
        sheet.inventory.equipment.set(slot, Some(item));
    }

    sheet.tree = TreeAllocation::new();
    let tree = build_tree(db(), class);
    for s in db().skills.rows().iter().filter(|s| s.class == class) {
        assert!(
            sheet.tree.set_by_key(db(), &tree, &s.key, 1),
            "{} has no node",
            s.key
        );
    }
    if !plan.passive.is_empty() {
        assert!(sheet.tree.set_by_key(db(), &tree, plan.passive, 1));
    }
    let primary = db().classes.get(class.index()).unwrap().primary;
    sheet.attributes.set(primary, stat_points_earned(level));
    sheet.stat_points = 0;

    sheet.bar = [None; BAR_SIZE];
    for (i, key) in plan.bar.iter().enumerate() {
        sheet.bar[i] = Some(skill_id(key));
    }
    sheet
}

/// What one run measured.
#[derive(Clone, Copy, Default, Debug)]
struct Run {
    /// Damage dealt (the hero's, its companions', damage over time), overkill left out.
    dealt: f64,
    /// Seconds the run lasted: until everything was dead, or the window.
    seconds: f64,
    /// Seconds until the last monster (the boss) first died, if it did.
    killed_at: Option<f64>,
    /// Damage the monsters did to the hero.
    taken: f64,
    /// Monsters dead at the end of a pack run.
    dead: usize,
    /// Bosses killed in a single-target run.
    bosses: u32,
}

impl Run {
    fn dps(&self) -> f64 {
        self.dealt / self.seconds.max(0.05)
    }
}

/// Whether hero `a` has room for one more companion of `pet`: a free slot (the Tamer's three)
/// and fewer of the kind out than its cap. A summon never replaces a companion that is out.
fn room_for(w: &ZoneWorld, a: usize, pet: rb_sim_content::ids::PetId) -> bool {
    let (mut kin, mut all) = (0, 0);
    for i in 0..PET_SLOTS {
        if let Some(x) = w.pets().get(Pets::slot_of(a, i)).filter(|x| x.live()) {
            all += 1;
            kin += usize::from(x.kind == pet);
        }
    }
    let cap = db().pets.get(pet.index()).map_or(1, |d| usize::from(d.cap));
    kin < cap && all < PET_SLOTS
}

/// The plan's companions sketched before the clock starts (a Tamer comes to a fight with them
/// out): each tick the first summon of the rotation with room is cast, the resource refilled.
fn sketch_companions(w: &mut ZoneWorld, plan: &Plan, a: u16) {
    let ai = usize::from(a);
    for _ in 0..(10.0 * HZ) as u32 {
        let next = plan.rotation.iter().copied().find(|&s| {
            let id = skill_id(plan.bar[s]);
            let def = db().skills.get(id.index()).unwrap();
            def.pet.is_some_and(|pet| room_for(w, ai, pet)) && w.cooldown_left(a, id) <= 0.0
        });
        let pending = plan.rotation.iter().any(|&s| {
            let def = db().skills.get(skill_id(plan.bar[s]).index()).unwrap();
            def.pet.is_some_and(|pet| room_for(w, ai, pet))
        });
        if !pending {
            return;
        }
        let life = w.avatars().life[ai];
        w.set_vitals(a, life.max_hp, f32::MAX);
        if let Some(slot) = next {
            w.apply(&[ZoneCommand {
                avatar: a,
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: slot as u8,
                    target: None,
                    point: None,
                }),
            }]);
        }
        w.tick();
    }
    panic!(
        "{}: the companions were not all sketched in 10 s",
        plan.class
    );
}

/// Runs `plan` at `level` against a boss that is replaced when it dies (`pack` false), or a
/// pack of eight normals (`pack` true). `roll` picks the gear roll.
fn fight(plan: &Plan, level: u8, pack: bool, roll: u64) -> Run {
    let sheet = hero(plan, level, 1000 + u64::from(level) + roll * 7919);
    let (x, z) = open_ground();
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(11), db(), terrain().clone()).unwrap();
    let a = w.join_avatar(&sheet, x, z).unwrap();
    let ai = usize::from(a);
    sketch_companions(&mut w, plan, a);
    let cragling = MonsterId(db().monsters.find("cragling").unwrap() as u16);

    let mut foes: Vec<MonsterRef> = Vec::with_capacity(PACK);
    if pack {
        for k in 0..PACK {
            let ang = k as f32 / PACK as f32 * std::f32::consts::TAU;
            let (s, c) = sin_cos(ang);
            let m = w
                .spawn_monster(
                    cragling,
                    MonsterRank::Normal,
                    level,
                    x + c * 5.0,
                    z + s * 5.0,
                )
                .unwrap();
            foes.push(m);
        }
    } else {
        let m = w
            .spawn_monster(cragling, MonsterRank::Boss, level, x + 5.0, z)
            .unwrap();
        foes.push(m);
    }
    // What each foe has left (overkill is cut off) and its starting hp.
    let mut left: Vec<f64> = foes
        .iter()
        .map(|m| f64::from(w.monsters().life[usize::from(m.slot)].max_hp))
        .collect();
    let mut total: f64 = left.iter().sum();
    let key = |name: &str| {
        db().params
            .find(name)
            .map(|i| rb_sim_content::ids::ParamId(i as u16))
    };
    // What a cast needs in hand: its `cost` and its `minUnit` (#205).
    let (cost_key, min_key) = (key("cost"), key("minUnit"));
    // A channel (`drain`) is started with enough for its whole length, and not again while it
    // runs: a player does not restart a spin every swing.
    let (drain_key, dur_key, tick_key) = (key("drain"), key("duration"), key("tick"));

    let mut run = Run::default();
    let mut current: Option<usize> = None;
    let ticks = (WINDOW * HZ) as u32;
    for tick in 0..ticks {
        // The hero's hp is topped up; the resource is left as it is.
        let life = w.avatars().life[ai];
        w.set_vitals(a, life.max_hp, life.resource);

        // The nearest foe still standing is the target.
        if current.is_none_or(|c| left[c] <= 0.0) {
            let (hx, hz) = {
                let mv = w.avatars().mv[ai];
                (mv.x, mv.z)
            };
            current = (0..foes.len()).filter(|&i| left[i] > 0.0).min_by(|&i, &j| {
                let d = |k: usize| {
                    let p = w.monsters().pos[usize::from(foes[k].slot)];
                    len2(p.x - hx, p.z - hz)
                };
                d(i).total_cmp(&d(j))
            });
            if let Some(c) = current {
                w.apply(&[ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Target {
                        target: Some(foes[c]),
                        pursue: true,
                    },
                }]);
            }
        }
        let Some(c) = current else { break };
        let target = foes[c];
        let p = w.monsters().pos[usize::from(target.slot)];

        // The first skill of the rotation that is ready.
        let resource = w.avatars().life[ai].resource;
        let mut slot = 0;
        for &s in plan.rotation {
            let id = skill_id(plan.bar[s]);
            if s == 0 {
                slot = 0;
                break;
            }
            if w.cooldown_left(a, id) > 0.0 {
                continue;
            }
            let def = db().skills.get(id.index()).unwrap();
            if def.pet.is_some_and(|pet| !room_for(&w, ai, pet)) {
                continue;
            }
            // A page is read when it is full: `PAGE` Words down.
            if plan.bar[s] == "read_aloud"
                && w.skills()
                    .glyphs()
                    .iter()
                    .filter(|g| g.owner() == a)
                    .count()
                    < PAGE
            {
                continue;
            }
            let need = |k: Option<rb_sim_content::ids::ParamId>| {
                w.avatars().build[ai]
                    .skill(id)
                    .and_then(|s| k.and_then(|k| s.params.get(k)))
                    .unwrap_or(0.0)
            };
            let drain = need(drain_key);
            let whole = if drain > 0.0 {
                if w.skills()
                    .areas()
                    .iter()
                    .any(|z| z.follow && z.owner() == a)
                {
                    continue;
                }
                drain * (need(dur_key) / need(tick_key).max(0.05)).ceil()
            } else {
                0.0
            };
            if need(cost_key).max(need(min_key)).max(whole) > resource {
                continue;
            }
            slot = s;
            break;
        }
        w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: slot as u8,
                target: Some(target),
                point: Some((p.x, p.z)),
            }),
        }]);

        w.tick();
        for e in w.events() {
            if e.kind != ZoneEventKind::Damage {
                continue;
            }
            if e.flags & event_flags::TO_MONSTER != 0 {
                if e.actor != a {
                    continue;
                }
                if let Some(i) = foes.iter().position(|m| m.slot == e.other) {
                    let d = f64::from(e.value).min(left[i].max(0.0));
                    left[i] -= d;
                    run.dealt += d;
                }
            } else if e.flags & event_flags::FROM_MONSTER != 0 && e.other == a {
                run.taken += f64::from(e.value);
            }
        }
        run.seconds = f64::from(tick + 1) / f64::from(HZ);
        if left.iter().all(|&l| l <= 0.0) {
            run.killed_at.get_or_insert(run.seconds);
            if pack {
                break;
            }
            // A boss never lasts a window: the next one steps up, so the DPS is the sustained one.
            run.bosses += 1;
            let m = w
                .spawn_monster(cragling, MonsterRank::Boss, level, x + 5.0, z)
                .unwrap();
            left[0] = f64::from(w.monsters().life[usize::from(m.slot)].max_hp);
            total += left[0];
            foes[0] = m;
            current = None;
        }
    }
    run.dead = left.iter().filter(|&&l| l <= 0.0).count();
    assert!(
        run.dealt <= total + 1.0,
        "{} L{level}: dealt more than the monsters had",
        plan.class
    );
    run
}

fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

#[test]
fn class_dps_table_and_sanity_bounds() {
    let mut table = String::new();
    writeln!(
        table,
        "| level | class | DPS single | boss dead in | DPS pack | time to kill the pack | damage taken (single / pack) |"
    )
    .unwrap();
    writeln!(table, "| ---: | --- | ---: | ---: | ---: | ---: | ---: |").unwrap();

    for level in LEVELS {
        let mut singles = Vec::new();
        let mut packs = Vec::new();
        let mut names = Vec::new();
        for plan in &PLANS {
            let single = fight(plan, level, false, 0);
            let pack = fight(plan, level, true, 0);
            let ttk = pack
                .killed_at
                .map_or(format!("> {WINDOW:.0} s"), |t| format!("{t:.1} s"));
            let boss = single
                .killed_at
                .map_or(format!("> {WINDOW:.0} s"), |t| format!("{t:.1} s"));
            writeln!(
                table,
                "| {level} | {} | {:.0} | {boss} | {:.0} | {ttk} | {:.0} / {:.0} |",
                plan.class,
                single.dps(),
                pack.dps(),
                single.taken,
                pack.taken,
            )
            .unwrap();
            singles.push(single.dps());
            packs.push(pack.dps());
            names.push(plan.class);
        }
        // Loose sanity bounds, per level and per scenario.
        for (what, dps) in [("single", &singles), ("pack", &packs)] {
            let med = median(dps);
            for (i, &d) in dps.iter().enumerate() {
                assert!(d > 0.0, "{} L{level} {what}: dealt no damage", names[i]);
                assert!(
                    d >= med * LOW && d <= med * HIGH,
                    "{} L{level} {what}: {d:.0} DPS is outside {LOW}x-{HIGH}x the median {med:.0}",
                    names[i]
                );
            }
        }
    }
    println!("\nClass DPS (window {WINDOW} s, standard rare gear, no aspects):\n\n{table}");
}

#[test]
fn class_dps_is_deterministic() {
    let plan = &PLANS[0];
    let a = fight(plan, 30, true, 0);
    let b = fight(plan, 30, true, 0);
    assert_eq!(a.dealt.to_bits(), b.dealt.to_bits());
    assert_eq!(a.taken.to_bits(), b.taken.to_bits());
}

#[test]
#[ignore = "the target band over many gear rolls (docs/content/balance.md); run after a balance change"]
fn class_dps_target_band_over_gear_rolls() {
    // The Cyborg is locked and stays overpowered on purpose: it is not in the band.
    let creatable: Vec<&Plan> = PLANS
        .iter()
        .filter(|p| {
            let def = db().classes.get(class_id(p.class).index()).unwrap();
            def.unlock.is_none()
        })
        .collect();
    assert_eq!(creatable.len(), PLANS.len() - 1);

    let mut table = String::from(
        "| level | class | DPS single | DPS pack | boss dead in | fastest first kill |\n\
         | ---: | --- | ---: | ---: | ---: | ---: |\n",
    );
    let mut misses = String::new();
    for level in LEVELS {
        // Per class: the sums of its three ratios and its fastest first kill.
        let mut sums = vec![[0.0f64; 3]; creatable.len()];
        let mut fastest = vec![f64::from(WINDOW); creatable.len()];
        for roll in 0..GEAR_ROLLS {
            let runs: Vec<[f64; 3]> = creatable
                .iter()
                .map(|plan| {
                    let single = fight(plan, level, false, roll);
                    let pack = fight(plan, level, true, roll);
                    let kill = single.killed_at.unwrap_or(f64::from(WINDOW));
                    [single.dps(), pack.dps(), kill]
                })
                .collect();
            for k in 0..3 {
                let med = median(&runs.iter().map(|r| r[k]).collect::<Vec<_>>());
                for (i, r) in runs.iter().enumerate() {
                    sums[i][k] += r[k] / med;
                }
            }
            for (i, r) in runs.iter().enumerate() {
                fastest[i] = fastest[i].min(r[2]);
            }
        }
        for (i, plan) in creatable.iter().enumerate() {
            let [single, pack, kill] = sums[i].map(|v| v / GEAR_ROLLS as f64);
            let class = plan.class;
            writeln!(
                table,
                "| {level} | {class} | {single:.2}x | {pack:.2}x | {kill:.2}x | {:.2} s |",
                fastest[i]
            )
            .unwrap();
            let (lo, hi) = BAND;
            for (what, v) in [
                ("single DPS", single),
                ("pack DPS", pack),
                ("first kill time", kill),
            ] {
                if v < lo || v > hi {
                    writeln!(
                        misses,
                        "{class} L{level} {what}: {v:.2}x is outside {lo}x-{hi}x"
                    )
                    .unwrap();
                }
            }
            if fastest[i] < FIRST_KILL_FLOOR {
                writeln!(
                    misses,
                    "{class} L{level}: a first boss died in {:.2} s",
                    fastest[i]
                )
                .unwrap();
            }
        }
    }
    println!("\nMean over {GEAR_ROLLS} gear rolls, against the creatable median:\n\n{table}");
    assert!(misses.is_empty(), "outside the target band:\n{misses}");
}
