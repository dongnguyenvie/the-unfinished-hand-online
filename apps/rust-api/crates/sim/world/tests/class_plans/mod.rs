//! What each class, and each branch of a class that has them, plays in the fights of `class_dps` and
//! `class_pvp`: its bar, its order of casts with the few conditions a player keeps in mind, and the
//! standard hero that plays it.

#![allow(dead_code)]

use std::sync::OnceLock;

use rb_sim_content::combat::PetPool;
use rb_sim_content::common::{ItemKind, Rarity};
use rb_sim_content::ids::{BranchId, ClassId, ItemBaseId, ParamId, PetId, SkillId, StatusId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sin_cos, sqrt};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::branch::Branches;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{EquipSlot, Inventory, slots_for};
use rb_sim_world::rpg::items::{RollOptions, generate_item, usable_by};
use rb_sim_world::rpg::stats::stat_points_earned;
use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::pets::orders::Stance;
use rb_sim_world::zone::systems::pets::{PET_SLOTS, PetSave, Pets, SKETCH_SLOTS};
use rb_sim_world::zone::systems::tally::Debtor;
use rb_sim_world::zone::systems::tether::Tied;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{AiState, MonsterRef, ZoneWorld};

/// Words the Glossator writes before reading them.
const PAGE: usize = 3;

/// What a class casts, best first: the first skill that is ready, affordable (its `cost` and
/// `minUnit`) and (for a summon) not yet out is cast each tick. `bar[0]` is the basic attack and the fallback.
pub struct Plan {
    /// Its line in the tables: the class, or the branch.
    pub name: &'static str,
    pub class: &'static str,
    /// Bar slots 0..: the basic first, then the skills of `rotation`.
    pub bar: [&'static str; BAR_SIZE],
    /// Slots to try each tick, in order; slot 0 (the basic) is the last resort.
    pub rotation: &'static [usize],
    /// The main branch, or "" for a class without branches.
    pub branch: &'static str,
    /// A passive the class wants (the Pack's third companion), or "".
    pub passive: &'static str,
    /// The companions its Sketch button draws, or none.
    pub roster: &'static [&'static str],
    /// It circles its foe: its resource comes from running (the Wind-Bow).
    pub runs: bool,
}

pub const PLANS: [Plan; 16] = [
    Plan {
        name: "warden: wall",
        class: "warden",
        branch: "wall",
        bar: [
            "bash",
            "cleave",
            "earthsplitter",
            "shieldwall",
            "keep_door",
            "rally",
        ],
        rotation: &[5, 3, 2, 4, 1, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "warden: debt_ledger",
        class: "warden",
        branch: "debt_ledger",
        bar: ["debt_cut", "cleave", "reaping", "call_in", "whirl", "leap"],
        rotation: &[5, 2, 3, 4, 1, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "warden: cinder_oath",
        class: "warden",
        branch: "cinder_oath",
        bar: [
            "cinderstroke",
            "cleave",
            "pyreline",
            "hauling",
            "brand",
            "take_fire",
        ],
        rotation: &[4, 3, 2, 5, 1, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "emberwright: kiln",
        class: "emberwright",
        branch: "kiln",
        bar: [
            "cinderling",
            "emberbolt",
            "crackle_glaze",
            "inkfall",
            "vent",
            "flamewreath",
        ],
        rotation: &[4, 5, 3, 2, 1, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "emberwright: frost_ink",
        class: "emberwright",
        branch: "frost_ink",
        bar: [
            "frostshard",
            "emberbolt",
            "icelance",
            "frost_rule",
            "hammer_tap",
            "frostward",
        ],
        rotation: &[4, 2, 1, 5, 3, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "emberwright: storm_nib",
        class: "emberwright",
        branch: "storm_nib",
        bar: [
            "spark",
            "set_nib",
            "ruled_bolt",
            "chainlightning",
            "stormring",
            "emberbolt",
        ],
        rotation: &[3, 4, 2, 5, 1, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "strider: needle",
        class: "strider",
        branch: "needle",
        bar: [
            "twincut",
            "shadowfang",
            "thread_through",
            "smokepouch",
            "grapple",
            "huntersmark",
        ],
        rotation: &[5, 3, 1, 2, 4, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "strider: wind_bow",
        class: "strider",
        branch: "wind_bow",
        bar: [
            "quickshot",
            "folded_arrow",
            "arrowfan",
            "piercingshot",
            "longdraw",
            "run_wind",
        ],
        rotation: &[1, 4, 5, 2, 3, 0],
        passive: "",
        roster: &[],
        runs: true,
    },
    Plan {
        name: "strider: bramble",
        class: "strider",
        branch: "bramble",
        bar: [
            "thornshot",
            "snaretrap",
            "trip_cord",
            "venomburst",
            "rainofarrows",
            "huntersmark",
        ],
        rotation: &[1, 5, 3, 4, 2, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "cyborg",
        class: "cyborg",
        branch: "",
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
        roster: &[],
        runs: false,
    },
    Plan {
        name: "tamer: pack",
        class: "tamer",
        branch: "pack",
        bar: [
            "lash",
            "sketch_mastiff",
            "fan_out",
            "pounce",
            "sic",
            "bound",
        ],
        rotation: &[1, 2, 3, 4, 5, 0],
        passive: "full_page",
        roster: &["blotmastiff", "quillfinch", "quillfinch"],
        runs: false,
    },
    Plan {
        name: "tamer: great_beast",
        class: "tamer",
        branch: "great_beast",
        bar: [
            "lash",
            "sketch_mastiff",
            "ram",
            "bold_strokes",
            "sic",
            "redraw",
        ],
        rotation: &[1, 5, 2, 3, 4, 0],
        passive: "",
        roster: &["blotmastiff"],
        runs: false,
    },
    Plan {
        name: "tamer: lead_lash",
        class: "tamer",
        branch: "lead_lash",
        bar: [
            "lash",
            "the_lead",
            "whipcrack",
            "set_them_on",
            "sic",
            "sketch_mastiff",
        ],
        rotation: &[5, 1, 3, 2, 4, 0],
        passive: "",
        roster: &["blotmastiff"],
        runs: false,
    },
    Plan {
        name: "glossator: sketch_guard",
        class: "glossator",
        branch: "sketch_guard",
        bar: [
            "inkflick",
            "draft_sword",
            "draft_archer",
            "rub_out",
            "strikethrough",
            "blot",
        ],
        rotation: &[3, 5, 4, 1, 2, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "glossator: red_pen",
        class: "glossator",
        branch: "red_pen",
        bar: [
            "nibstroke",
            "rubric",
            "circle",
            "strikethrough",
            "hand_back",
            "redline",
        ],
        rotation: &[3, 1, 2, 4, 5, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
    Plan {
        name: "glossator: blank_page",
        class: "glossator",
        branch: "blank_page",
        bar: [
            "inkflick",
            "write_word",
            "read_aloud",
            "word_mending",
            "strikethrough",
            "footnote",
        ],
        rotation: &[2, 5, 1, 3, 4, 0],
        passive: "",
        roster: &[],
        runs: false,
    },
];

// ---------------------------------------------------------------------------------------------
// Harness

pub fn db() -> &'static ContentDb {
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

pub fn terrain() -> &'static ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| {
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
    })
}

/// A walkable, dry point with walkable ground in a 32-unit box around it.
pub fn open_ground() -> (f32, f32) {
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

pub fn skill_id(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

fn chill() -> StatusId {
    StatusId(db().statuses.find("chill").unwrap() as u16)
}

pub fn class_id(key: &str) -> ClassId {
    ClassId(db().classes.find(key).unwrap() as u16)
}

pub fn branch_id(key: &str) -> BranchId {
    BranchId(db().branches.find(key).unwrap() as u16)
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

/// A `level` hero of the plan's class and branch: the standard gear (a rare of the level per slot),
/// every skill the choice opens at that level at rank 1, the stat points on the primary attribute and the plan's bar.
pub fn hero(plan: &Plan, level: u8, seed: u64) -> CharacterSheet {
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
    sheet.branches = Branches {
        main: (!plan.branch.is_empty()).then(|| branch_id(plan.branch)),
        second: None,
    };
    for s in db().skills.rows().iter().filter(|s| s.class == class) {
        let node = tree.nodes().iter().find(|n| n.matches_key(db(), &s.key));
        let node = node.unwrap_or_else(|| panic!("{} has no node", s.key));
        if sheet.branches.node_open(db(), node, level).is_err() {
            continue;
        }
        assert!(
            sheet.tree.set_by_key(db(), &tree, &s.key, 1),
            "{} has no node",
            s.key
        );
    }
    // The groups of a class with branches are opened for real when it joins: ranks in the trunk
    // skills no plan slot holds open them without making anything stronger.
    if !plan.branch.is_empty() {
        let trunk = db()
            .skills
            .rows()
            .iter()
            .filter(|d| d.class == class && d.branch.is_none());
        for d in trunk.filter(|d| !plan.bar.contains(&d.key.as_str())) {
            let node = tree.nodes().iter().find(|n| n.matches_key(db(), &d.key));
            let max = node.unwrap().max;
            assert!(sheet.tree.set_by_key(db(), &tree, &d.key, max));
        }
    }
    // The running archer casts all it has of the low groups: a passive that deals no damage opens
    // the high ones for it.
    if plan.runs {
        let node = tree.find(db(), "lightfeet").unwrap();
        let max = tree.nodes()[node.index()].max;
        assert!(sheet.tree.set_by_key(db(), &tree, "lightfeet", max));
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

/// Joining settles a tree and its bar: a plan whose gates the standard hero does not meet would
/// fight without some of its skills.
pub fn check_bar(w: &ZoneWorld, a: u16, plan: &Plan) {
    let bar = w.avatars().sheet[usize::from(a)].bar;
    for (slot, key) in plan.bar.iter().enumerate() {
        assert_eq!(
            bar[slot],
            Some(skill_id(key)),
            "{}: {key} fell off the bar",
            plan.name
        );
    }
}

/// Whether hero `a` has room for one more companion of `pet`: a free slot (the Tamer's three)
/// and fewer of the kind out than its cap. A summon never replaces a companion that is out.
pub fn room_for(w: &ZoneWorld, a: usize, pet: PetId) -> bool {
    let def = db().pets.get(pet.index());
    let cap = def.map_or(1, |d| usize::from(d.cap));
    // A sketch soldier counts in its own pool, by kind.
    if def.is_some_and(|d| d.pool == PetPool::Sketch) {
        let out = (0..SKETCH_SLOTS)
            .filter_map(|j| w.pets().get(w.pets().sketch_slot(a, j)))
            .filter(|x| x.live() && x.kind == pet)
            .count();
        return out < cap;
    }
    let (mut kin, mut all) = (0, 0);
    for i in 0..PET_SLOTS {
        if let Some(x) = w.pets().get(Pets::slot_of(a, i)).filter(|x| x.live()) {
            all += 1;
            kin += usize::from(x.kind == pet);
        }
    }
    kin < cap && all < PET_SLOTS
}

/// Whether a cast of the summon `skill` would add a companion to hero `a`: its kind has room, or
/// for the Sketch button the plan's roster is not all out. Never while nothing may be drawn.
pub fn wants_summon(w: &ZoneWorld, plan: &Plan, a: u16, skill: SkillId) -> bool {
    let def = db().skills.get(skill.index()).unwrap();
    let Some(pet) = def.pet else {
        return false;
    };
    if w.pet_squad(a).is_some_and(|s| s.gone > 0) {
        return false;
    }
    let button = db()
        .params
        .find("sketchButton")
        .is_some_and(|i| def.params.get(ParamId(i as u16)).is_some());
    if button && !plan.roster.is_empty() {
        return companions(w, usize::from(a)) < plan.roster.len().min(w.pet_slots(a));
    }
    room_for(w, usize::from(a), pet)
}

/// The companions of hero `a` that stand.
fn companions(w: &ZoneWorld, a: usize) -> usize {
    (0..PET_SLOTS)
        .filter(|&i| w.pets().get(Pets::slot_of(a, i)).is_some_and(|x| x.live()))
        .count()
}

/// A companion of hero `a` is below half its life or down.
fn hurt_pack(w: &ZoneWorld, a: u16) -> bool {
    let ai = usize::from(a);
    let low = (0..PET_SLOTS).any(|i| {
        w.pets()
            .get(Pets::slot_of(ai, i))
            .is_some_and(|x| x.live() && x.hp < x.max_hp * 0.5)
    });
    low || companions(w, ai) < w.pet_slots(a).min(1)
}

/// Joins the plan's hero at `(x, z)`, its Sketch button's roster chosen.
pub fn join(w: &mut ZoneWorld, plan: &Plan, level: u8, seed: u64, x: f32, z: f32) -> u16 {
    let a = w.join_avatar(&hero(plan, level, seed), x, z).unwrap();
    if !plan.roster.is_empty() {
        let mut save = PetSave::EMPTY;
        for (pick, key) in save.picks.iter_mut().zip(plan.roster) {
            *pick = Some(PetId(db().pets.find(key).unwrap() as u16));
        }
        w.set_pets(a, &save);
    }
    a
}

/// Who a hero fights.
#[derive(Clone, Copy)]
pub enum Foe {
    Monster(MonsterRef),
    Avatar(u16),
}

impl Foe {
    pub fn pos(self, w: &ZoneWorld) -> (f32, f32) {
        match self {
            Self::Monster(m) => {
                let p = w.monsters().pos[usize::from(m.slot)];
                (p.x, p.z)
            }
            Self::Avatar(b) => {
                let p = w.avatars().mv[usize::from(b)];
                (p.x, p.z)
            }
        }
    }

    fn debtor(self) -> Debtor {
        match self {
            Self::Monster(m) => Debtor::Monster(m),
            Self::Avatar(b) => Debtor::Avatar(b),
        }
    }
}

/// What a player keeps in mind between two casts.
#[derive(Clone, Copy, Default)]
pub struct Mind {
    /// It fights a pack of small foes, which fall before much Debt is on them.
    pub pack: bool,
    /// Ticks since the brace began, while it holds.
    pub brace: Option<u32>,
    /// Ticks until the foe can be set on its neighbours again, past the skill's own cooldown.
    pub turned: u32,
}

/// Paces a running archer keeps to its foe.
const ORBIT: f32 = 6.5;

/// The stick of a hero that circles `foe`: round it, bent in or out toward [`ORBIT`] paces.
pub fn circle(w: &ZoneWorld, a: u16, foe: Foe) -> (f32, f32) {
    let (mv, at) = (w.avatars().mv[usize::from(a)], foe.pos(w));
    let (dx, dz) = (at.0 - mv.x, at.1 - mv.z);
    let far = sqrt(len2(dx, dz)).max(0.01);
    let (ux, uz) = (dx / far, dz / far);
    let bend = ((far - ORBIT) * 0.5).clamp(-1.0, 1.0);
    let (x, z) = (-uz + ux * bend, ux + uz * bend);
    let len = sqrt(len2(x, z)).max(0.01);
    (x / len, z / len)
}

/// Seconds before a player tries to set the same foe on its neighbours again, and the cooldown of
/// the skill, which runs inside them.
const SET_ON_S: f32 = 10.0;
const SET_ON_COOLDOWN_S: f32 = 6.0;

/// Seconds a player holds a brace that meets no heavy blow.
const BRACE_HOLD_S: f32 = 1.0;

/// The life share of each sketch soldier of hero `a`.
fn soldiers(w: &ZoneWorld, a: usize) -> impl Iterator<Item = f32> {
    (0..SKETCH_SLOTS)
        .filter_map(move |j| w.pets().get(w.pets().sketch_slot(a, j)))
        .filter(|x| x.live())
        .map(|x| x.hp / x.max_hp.max(1.0))
}

/// The bar slot hero `a` casts this tick at `foe`, one of `foes` near: the first skill of the plan's
/// rotation that is ready, affordable and worth it, else the basic attack. `None`: it waits.
pub fn pick(
    w: &ZoneWorld,
    plan: &Plan,
    a: u16,
    foe: Foe,
    foes: usize,
    mind: &mut Mind,
) -> Option<usize> {
    let ai = usize::from(a);
    let key = |name: &str| db().params.find(name).map(|i| ParamId(i as u16));
    let resource = w.avatars().life[ai].resource;
    let owed = |who: Debtor| {
        w.tally(a)
            .find(|e| e.who == who)
            .map_or(0, |e| u32::from(e.count))
    };
    mind.turned = mind.turned.saturating_sub(1);
    if let Some(&key) = plan.bar.iter().find(|k| **k == "set_them_on") {
        let cooling = w.cooldown_left(a, skill_id(key));
        if cooling > 0.0 {
            mind.turned = ((cooling + SET_ON_S - SET_ON_COOLDOWN_S) / w.dt()) as u32;
        }
    }
    let tied = match foe {
        Foe::Monster(m) => Tied::Monster(m),
        Foe::Avatar(b) => Tied::Avatar(b),
    };
    let held = w.tethered(a).any(|t| t == tied);
    let stance = w.pet_squad(a).map(|s| s.stance).unwrap_or_default();
    let mine = owed(foe.debtor());
    // The corrections on the foe, a bit each.
    let marks = w
        .tally(a)
        .find(|e| e.who == foe.debtor())
        .map_or(0, |e| e.kinds);
    let (mv, at) = (w.avatars().mv[ai], foe.pos(w));
    let far = sqrt(len2(at.0 - mv.x, at.1 - mv.z));
    if let Some(since) = &mut mind.brace {
        // Still asked for: another cast is winding up.
        if w.cooldown_left(a, skill_id("keep_door")) <= 0.0 {
            return plan.bar.iter().position(|k| *k == "keep_door");
        }
        *since += 1;
        if *since as f32 * w.dt() < BRACE_HOLD_S {
            return None;
        }
        mind.brace = None;
        // The second tap ends it in its shove.
        return plan.bar.iter().position(|k| *k == "keep_door");
    }
    for &s in plan.rotation {
        if s == 0 {
            break;
        }
        let id = skill_id(plan.bar[s]);
        if w.cooldown_left(a, id) > 0.0 {
            continue;
        }
        let def = db().skills.get(id.index()).unwrap();
        if def.pet.is_some() && !wants_summon(w, plan, a, id) {
            continue;
        }
        let need = |k: &str| {
            w.avatars().build[ai]
                .skill(id)
                .and_then(|s| key(k).and_then(|k| s.params.get(k)))
                .unwrap_or(0.0)
        };
        // A channel (`drain` on a zone) is started with enough for its whole length, and not again
        // while it runs: a player does not restart a spin every swing.
        let drain = need("drain");
        let mut whole = 0.0;
        if plan.bar[s] == "keep_door" {
            whole = drain * BRACE_HOLD_S;
        } else if drain > 0.0 {
            if w.skills()
                .areas()
                .iter()
                .any(|z| z.follow && z.owner() == a)
            {
                continue;
            }
            // The ledger spins for what the turns write, so three are enough to start.
            let turns = (need("duration") / need("tick").max(0.05)).ceil();
            whole = drain * if plan.branch.is_empty() { turns } else { 3.0 };
        }
        // What a cast needs in hand: its `cost` and its `minUnit` (#205).
        if need("cost").max(need("minUnit")).max(whole) > resource {
            continue;
        }
        let open = || w.openings_of(a).as_slice().contains(&foe.debtor());
        let swinging = match foe {
            Foe::Monster(m) => w.monsters().ai[usize::from(m.slot)].action,
            Foe::Avatar(_) => true,
        };
        let worth = match plan.bar[s] {
            // A chain seeks monsters only: at a player it is a cast thrown away.
            "chainlightning" => matches!(foe, Foe::Monster(_)),
            // The Needle waits for the seam: the cuts go on an opening, or before the Breath spills.
            "shadowfang" => plan.branch.is_empty() || mind.pack || open() || resource >= 90.0,
            "thread_through" => swinging,
            // The fan is for a pack, the long shot for one foe.
            "arrowfan" if plan.runs => foes >= 2,
            "longdraw" if plan.runs => !mind.pack,
            // A cord is for a pack that walks: a boss at arm's length crosses none.
            "trip_cord" => mind.pack && w.placed(a).count() < 2,
            // The smoke is for a foe that will not open by itself, and for the Breath.
            "smokepouch" => !open() && resource <= 60.0,
            // Doses are popped when there are some on the foe, or a pack carries them.
            "venomburst" if plan.branch == "bramble" => mind.pack || mine >= 2,
            "rainofarrows" if plan.branch == "bramble" => mine >= 1,
            // The Mark is laid on a foe that has none of the hero's, on a boss or the one aimed at.
            "huntersmark" if !plan.branch.is_empty() => !mind.pack,
            // What lies still lies: a new one only while fewer than three do.
            "snaretrap" => {
                w.skills().traps().iter().filter(|t| t.owner() == a).count() + w.placed(a).count()
                    < 3
            }
            // A page is read when it is full: `PAGE` Words down.
            // At a pack two Words are a page: it does not stand together for long.
            "read_aloud" => {
                let page = if mind.pack { PAGE - 1 } else { PAGE };
                w.skills()
                    .glyphs()
                    .iter()
                    .filter(|g| g.owner() == a)
                    .count()
                    >= page
            }
            // Struck through when the set is full; at a pack, two are enough.
            "strikethrough" if plan.branch == "red_pen" => {
                marks == 7 || (mind.pack && marks.count_ones() >= 2)
            }
            // A correction the foe has is worth writing again only where others stand near.
            "rubric" => marks & 2 == 0 || foes >= 3,
            "circle" => marks & 4 == 0 || foes >= 3,
            "hand_back" => marks != 7,
            // Words are written where the pack has come together; a binding one goes under it.
            "write_word" | "word_mending" if mind.pack => foes >= 2,
            "footnote" => foes >= 3,
            // A line opens the fight; later the ink goes to the army, and spills over into lines.
            "strikethrough" if plan.branch == "sketch_guard" => {
                !mind.pack && (soldiers(w, ai).count() == 0 && resource >= 20.0 || resource >= 70.0)
            }
            // A soldier is erased before it falls, or when the inkwell holds too little to draw.
            // At a pack the burst is worth a sound soldier too: its ink comes back for the next.
            "rub_out" => {
                soldiers(w, ai).any(|share| share < 0.35)
                    || (mind.pack && foes >= 3 && soldiers(w, ai).count() >= 2)
            }
            // The words come first: the line takes the ink only when no page is being filled.
            "strikethrough" if plan.branch == "blank_page" => resource >= 90.0,
            // Debt is collected when it is worth it, and the dash when half of it makes it come back.
            "reaping" => mind.pack || mine >= 8,
            "call_in" => mine >= 9 || far > 3.0,
            // While a foe has room on its page, the cuts write; Resolve goes into packs and full pages.
            "whirl" => foes >= 3,
            "cleave" if plan.branch == "debt_ledger" => mind.pack || mine >= 9,
            // A pull is for a pack, and for the lines it goes over.
            "hauling" => foes >= 2 && w.placed(a).count() > 0,
            // The fire goes on the blade when it lies no longer where the fight is.
            "take_fire" => false,
            // Two nibs make the circuit; a Frost Rule is for a pack, or under a foe.
            "set_nib" => w.placed(a).count() < 2,
            "frost_rule" => foes >= 2 && w.placed(a).count() < 2,
            // The hammer falls where the foe is, on one that holds the cold.
            "hammer_tap" => {
                far <= 3.5
                    && match foe {
                        Foe::Monster(m) => w.monsters().statuses[usize::from(m.slot)].has(chill()),
                        Foe::Avatar(b) => w.avatars().statuses[usize::from(b)].has(chill()),
                    }
            }
            // The door is opened before the fire eats too much.
            "vent" => {
                let l = &w.avatars().life[ai];
                l.overflow > 0.0 && l.hp < l.max_hp * 0.6
            }
            // The rings are cast with the foe inside them, or about to be.
            "frostward" => far <= 3.5,
            "flamewreath" => far <= 3.6,
            // A line lies until it burns down: the Resolve left goes elsewhere.
            "pyreline" => w.placed(a).count() < if foes >= 2 { 2 } else { 1 } || resource >= 70.0,
            // It answers a blow on its way, and the small ones only from several at once.
            "keep_door" => match foe {
                Foe::Monster(m) => {
                    (!mind.pack || foes >= 3)
                        && matches!(
                            w.monsters().ai[usize::from(m.slot)].state,
                            AiState::Special | AiState::Attack
                        )
                }
                Foe::Avatar(_) => true,
            },
            // The pack goes out once; its Lash calls it in when enough Rapport is held.
            "fan_out" => stance == Stance::Free,
            // Against a pack it spends as it goes, which keeps the companions out, each on its own
            // foe; against one foe it saves until the Lash calls them in.
            "pounce" => {
                matches!(foe, Foe::Monster(_))
                    && (mind.pack || stance == Stance::Close || resource >= 65.0)
            }
            "sic" if plan.branch == "pack" => {
                mind.pack || stance == Stance::Close || resource >= 60.0
            }
            "bound" => matches!(foe, Foe::Monster(_)) || far > 2.0,
            "bold_strokes" => resource >= 60.0 && companions(w, ai) > 0,
            "ram" => companions(w, ai) > 0,
            "redraw" => hurt_pack(w, a),
            "the_lead" => !held,
            // Never on players, and once in ten seconds a foe.
            "set_them_on" => matches!(foe, Foe::Monster(_)) && held && mind.turned == 0,
            "reel_in" => held && far > 3.5,
            _ => true,
        };
        if !worth {
            continue;
        }
        if plan.bar[s] == "keep_door" {
            mind.brace = Some(0);
        }
        return Some(s);
    }
    Some(0)
}
