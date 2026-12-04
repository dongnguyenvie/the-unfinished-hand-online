//! Beginners, before a branch is chosen (`docs/content/balance.md`): how long a hero of level 5, 10
//! or 14 takes to kill a normal monster of its level, and what the monster does to it meanwhile.
//!
//! Each kit is a basic attack and the skills an unchosen hero can have: the class's starting two, or
//! a branch's basic and first skill beside the class's starting core. The hero wears one rare of its
//! level per slot, as in `class_dps`, has the kit at rank 1 and all stat points on its primary
//! attribute. The numbers are means over [`GEAR_ROLLS`] gear rolls.
//!
//! It uses only what `main` has too, so the file can be copied there to compare: a kit whose skills
//! a tree does not have, or cannot learn at that level, prints no row.
//!
//! Run: `cargo test --release -p rb_sim_world --test class_beginners -- --ignored --nocapture`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fmt::Write as _;
use std::sync::OnceLock;

use rb_sim_content::common::{ItemKind, MonsterRank, Rarity};
use rb_sim_content::ids::{ClassId, ItemBaseId, MonsterId, ParamId, SkillId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sin_cos};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{EquipSlot, Inventory};
use rb_sim_world::rpg::items::{RollOptions, generate_item, usable_by};
use rb_sim_world::rpg::stats::stat_points_earned;
use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::pets::{PET_SLOTS, Pets};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    CastRequest, MonsterRef, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
    event_flags,
};

const WINDOW: f32 = 60.0;
const GEAR_ROLLS: u64 = 32;
const LEVELS: [u8; 3] = [5, 10, 14];
/// Monsters met at once.
const FOES: [usize; 2] = [1, 5];

/// A class, what the kit is called, and its skills: the basic first.
const KITS: [(&str, &str, &[&str]); 28] = [
    ("warden", "starting two", &["strike", "cleave"]),
    ("warden", "Wall's basic", &["bash", "cleave"]),
    (
        "warden",
        "Debt Ledger's",
        &["debt_cut", "reaping", "cleave"],
    ),
    (
        "warden",
        "Cinder Oath's",
        &["cinderstroke", "pyreline", "cleave"],
    ),
    ("emberwright", "starting two", &["spark", "emberbolt"]),
    ("emberwright", "Kiln's basic", &["cinderling", "emberbolt"]),
    (
        "emberwright",
        "Frost-Ink's",
        &["frostshard", "icelance", "emberbolt"],
    ),
    (
        "emberwright",
        "Storm-Nib's",
        &["spark", "chainlightning", "emberbolt"],
    ),
    ("strider", "starting two", &["quickshot", "arrowfan"]),
    (
        "strider",
        "Needle's",
        &["twincut", "shadowfang", "arrowfan"],
    ),
    (
        "strider",
        "Wind-Bow's",
        &["quickshot", "piercingshot", "arrowfan"],
    ),
    (
        "strider",
        "Bramble's",
        &["thornshot", "venomburst", "arrowfan"],
    ),
    ("tamer", "starting two", &["lash", "sketch_mastiff"]),
    ("tamer", "Pack's", &["lash", "sketch_finch"]),
    ("tamer", "Great Beast's", &["lash", "ram", "sketch_mastiff"]),
    (
        "tamer",
        "Lead-Lash's",
        &["lash", "the_lead", "sketch_mastiff"],
    ),
    ("tamer", "with Sic", &["lash", "sic", "sketch_mastiff"]),
    ("glossator", "starting two", &["inkflick", "strikethrough"]),
    (
        "glossator",
        "Sketch-Guard's",
        &["inkflick", "draft_sword", "strikethrough"],
    ),
    (
        "glossator",
        "Red-Pen's",
        &["nibstroke", "rubric", "strikethrough"],
    ),
    (
        "glossator",
        "Blank Page's",
        &["inkflick", "write_word", "strikethrough"],
    ),
    (
        "emberwright",
        "Frost-Ink's basic",
        &["frostshard", "emberbolt"],
    ),
    ("strider", "Bramble's basic", &["thornshot", "arrowfan"]),
    (
        "warden",
        "every open skill",
        &["strike", "reaping", "pyreline", "cleave"],
    ),
    (
        "emberwright",
        "every open skill",
        &["spark", "chainlightning", "icelance", "emberbolt"],
    ),
    (
        "strider",
        "every open skill",
        &[
            "quickshot",
            "shadowfang",
            "venomburst",
            "piercingshot",
            "arrowfan",
        ],
    ),
    (
        "tamer",
        "every open skill",
        &["lash", "sic", "sketch_mastiff"],
    ),
    (
        "glossator",
        "every open skill",
        &[
            "inkflick",
            "rubric",
            "write_word",
            "draft_sword",
            "strikethrough",
        ],
    ),
];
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

/// A walkable point with walkable ground in a 32-unit box around it.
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

/// The highest-dropping plain base of `slot` the class wears at `level`.
fn best_base(class: ClassId, level: u8, slot: EquipSlot) -> Option<ItemBaseId> {
    use rb_sim_content::common::BaseSlot;
    let base_slot = [
        BaseSlot::Helm,
        BaseSlot::Chest,
        BaseSlot::Gloves,
        BaseSlot::Legs,
        BaseSlot::Boots,
        BaseSlot::Amulet,
        BaseSlot::Ring,
        BaseSlot::Ring,
        BaseSlot::Weapon,
        BaseSlot::Offhand,
    ][slot.index()];
    let cls = db().classes.get(class.index()).unwrap();
    let mut best: Option<(u8, ItemBaseId)> = None;
    for (i, b) in db().item_bases.rows().iter().enumerate() {
        let id = ItemBaseId(i as u16);
        let own = cls.gear.contains(&id);
        if b.slot != base_slot
            || !usable_by(cls, id, b)
            || (b.special && !own)
            || !b.zones.is_empty()
            || b.levels[0] > level
        {
            continue;
        }
        match b.kind {
            ItemKind::Weapon if b.weapon_type.as_ref() != cls.weapons.first() => continue,
            ItemKind::Offhand if b.weapon_type.as_ref() != cls.offhands.first() => continue,
            _ => {}
        }
        if best.is_none_or(|(l, _)| b.levels[0] > l) {
            best = Some((b.levels[0], id));
        }
    }
    best.map(|(_, id)| id)
}

fn hero(class: &str, kit: &[&str], level: u8, seed: u64) -> Option<CharacterSheet> {
    let class = ClassId(db().classes.find(class).unwrap() as u16);
    let mut rng = Pcg32::new(seed, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    sheet.level = level;
    sheet.inventory = Inventory::new();
    let mut gear = Pcg32::new(seed, 2);
    let mut two_handed = false;
    for slot in EquipSlot::ALL {
        if slot == EquipSlot::Mount || (slot == EquipSlot::Offhand && two_handed) {
            continue;
        }
        let Some(base) = best_base(class, level, slot) else {
            continue;
        };
        two_handed |= slot == EquipSlot::Mainhand
            && db().item_bases.get(base.index()).unwrap().hands == Some(2);
        uid += 1;
        let mut item = generate_item(
            db(),
            &mut gear,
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
    sheet.bar = [None; BAR_SIZE];
    for (i, key) in kit.iter().enumerate() {
        db().skills.find(key)?;
        if !sheet.tree.set_by_key(db(), &tree, key, 1) {
            return None;
        }
        sheet.bar[i] = Some(SkillId(db().skills.find(key).unwrap() as u16));
    }
    // No ranks are added to open a later group: a kit the tree refuses at this level has no row.
    let primary = db().classes.get(class.index()).unwrap().primary;
    sheet.attributes.set(primary, stat_points_earned(level));
    sheet.stat_points = 0;
    Some(sheet)
}

fn pets_out(w: &ZoneWorld, a: usize) -> usize {
    (0..PET_SLOTS)
        .filter(|&i| w.pets().get(Pets::slot_of(a, i)).is_some_and(|p| p.live()))
        .count()
}

fn skill(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

/// The slots of the kit that draw a companion which stays out: not the sketch soldier, which is
/// drawn in the fight.
fn companions(kit: &[&str]) -> impl Iterator<Item = usize> {
    kit.iter()
        .enumerate()
        .skip(1)
        .filter(|(_, key)| {
            **key != "draft_sword" && db().skills.get(skill(key).index()).unwrap().pet.is_some()
        })
        .map(|(slot, _)| slot)
}

/// The bar slot to cast: the first skill past the basic that is ready and affordable, else the
/// basic. A summon is cast while its companion is not out.
fn choose(w: &ZoneWorld, a: u16, kit: &[&str]) -> usize {
    let ai = usize::from(a);
    let param = |name: &str| db().params.find(name).map(|i| ParamId(i as u16));
    let kin = companions(kit).count();
    for (slot, key) in kit.iter().enumerate().skip(1) {
        let id = skill(key);
        if w.cooldown_left(a, id) > 0.0 {
            continue;
        }
        if companions(kit).any(|s| s == slot) && pets_out(w, ai) >= kin {
            continue;
        }
        let need = |k: &str| {
            w.avatars().build[ai]
                .skill(id)
                .and_then(|x| param(k).and_then(|k| x.params.get(k)))
                .unwrap_or(0.0)
        };
        if need("cost").max(need("minUnit")) > w.avatars().life[ai].resource {
            continue;
        }
        return slot;
    }
    0
}

#[derive(Clone, Copy, Default)]
struct Run {
    seconds: f64,
    /// The monsters' damage, as a share of the hero's life.
    taken: f64,
}

fn fight(class: &str, kit: &[&str], level: u8, foes: usize, roll: u64) -> Option<Run> {
    let seed = 1000 + u64::from(level) + roll * 7919;
    let (x, z) = open_ground();
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(11), db(), terrain().clone()).unwrap();
    let sheet = hero(class, kit, level, seed)?;
    let a = w.join_avatar(&sheet, x, z).unwrap();
    let ai = usize::from(a);
    for (slot, key) in kit.iter().enumerate() {
        let id = SkillId(db().skills.find(key).unwrap() as u16);
        if w.avatars().sheet[ai].bar[slot] != Some(id) {
            return None;
        }
    }
    // The companions stand out before the clock.
    for slot in companions(kit) {
        let life = w.avatars().life[ai];
        w.set_vitals(a, life.max_hp, f32::MAX);
        w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: slot as u8,
                target: None,
                point: None,
            }),
        }]);
        for _ in 0..60 {
            w.tick();
        }
    }
    // The resource starts as a fresh hero's does.
    let fresh = {
        let mut f = ZoneWorld::new(ZoneConfig::dungeon(11), db(), terrain().clone()).unwrap();
        let b = f.join_avatar(&sheet, x, z).unwrap();
        f.avatars().life[usize::from(b)].resource
    };
    let life = w.avatars().life[ai];
    w.set_vitals(a, life.max_hp, fresh);

    let cragling = MonsterId(db().monsters.find("cragling").unwrap() as u16);
    let monsters: Vec<MonsterRef> = (0..foes)
        .map(|k| {
            let (s, c) = sin_cos(k as f32 / foes as f32 * std::f32::consts::TAU);
            w.spawn_monster(
                cragling,
                MonsterRank::Normal,
                level,
                x + c * 5.0,
                z + s * 5.0,
            )
            .unwrap()
        })
        .collect();
    let mut left: Vec<f64> = monsters
        .iter()
        .map(|m| f64::from(w.monsters().life[usize::from(m.slot)].max_hp))
        .collect();
    let full = f64::from(w.avatars().life[ai].max_hp);
    let dt = f64::from(w.dt());
    let mut run = Run::default();
    let mut current: Option<usize> = None;
    for _ in 0..(f64::from(WINDOW) / dt) as u32 {
        let l = w.avatars().life[ai];
        w.set_vitals(a, l.max_hp, l.resource);
        if current.is_none_or(|c| left[c] <= 0.0) {
            let mv = w.avatars().mv[ai];
            current = (0..foes).filter(|&i| left[i] > 0.0).min_by(|&i, &j| {
                let d = |k: usize| {
                    let p = w.monsters().pos[usize::from(monsters[k].slot)];
                    len2(p.x - mv.x, p.z - mv.z)
                };
                d(i).total_cmp(&d(j))
            });
            if let Some(c) = current {
                w.apply(&[ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Target {
                        target: Some(monsters[c]),
                        pursue: true,
                    },
                }]);
            }
        }
        let Some(c) = current else { break };
        let target = monsters[c];
        let p = w.monsters().pos[usize::from(target.slot)];
        let slot = choose(&w, a, kit);
        w.apply(&[ZoneCommand {
            avatar: a,
            kind: ZoneCommandKind::Cast(CastRequest {
                slot: slot as u8,
                target: Some(target),
                point: Some((p.x, p.z)),
            }),
        }]);
        w.tick();
        run.seconds += dt;
        for e in w.events() {
            if e.kind != ZoneEventKind::Damage {
                continue;
            }
            if e.flags & event_flags::TO_MONSTER != 0 {
                if e.actor == a
                    && let Some(i) = monsters.iter().position(|m| m.slot == e.other)
                {
                    left[i] -= f64::from(e.value);
                }
            } else if e.flags & event_flags::FROM_MONSTER != 0 && e.other == a {
                run.taken += f64::from(e.value) / full;
            }
        }
        if left.iter().all(|&l| l <= 0.0) {
            break;
        }
    }
    Some(run)
}

#[test]
#[ignore = "beginners before a branch (docs/content/balance.md); compare with main"]
fn beginners_before_a_branch() {
    let mut table = String::from(
        "| level | class | kit | one: killed in | damage taken | five: killed in | damage taken |\n\
         | ---: | --- | --- | ---: | ---: | ---: | ---: |\n",
    );
    for level in LEVELS {
        for (class, name, kit) in KITS {
            let mut cells = String::new();
            for foes in FOES {
                let mut sum = Run::default();
                for roll in 0..GEAR_ROLLS {
                    let Some(r) = fight(class, kit, level, foes, roll) else {
                        break;
                    };
                    sum.seconds += r.seconds / GEAR_ROLLS as f64;
                    sum.taken += r.taken / GEAR_ROLLS as f64;
                }
                if sum.seconds > 0.0 {
                    write!(
                        cells,
                        " {:.2} s | {:.0} % |",
                        sum.seconds,
                        sum.taken * 100.0
                    )
                    .unwrap();
                }
            }
            if !cells.is_empty() {
                writeln!(table, "| {level} | {class} | {name} |{cells}").unwrap();
            }
        }
    }
    println!("\nBeginners, mean of {GEAR_ROLLS} gear rolls:\n\n{table}");
}
