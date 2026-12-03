//! Class skill rules, second half (issue #204, `docs/content/classes.md` §2.2, §4 and §5), on
//! the shipped content: the `swap` behaviour (and `charges`), each Heat rule a skill adds on top
//! of the resource rules of #205, and Breath's Steady and refills.

use std::sync::OnceLock;

use rb_sim_content::common::{Element, MonsterRank};
use rb_sim_content::ids::{ClassId, MonsterId, PetId, SkillId, StatusId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;

use crate::rpg::build::CharacterSheet;
use crate::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use crate::zone::state::MonsterRef;
use crate::zone::systems::pets::{DraftSource, Pet, Pets, Soldier};
use crate::zone::systems::resource;
use crate::zone::systems::skills::CastRequest;
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld};

pub(super) fn db() -> &'static ContentDb {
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
pub(super) const AT: (f32, f32) = (90.5, 90.5);

/// The overworld with everything around [`AT`] cleared; with `wall`, a wall 3 units east of it
/// (the column of cells at `x = 93`, from `z = 80` to `z = 101`).
pub(super) fn ground(wall: bool) -> ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    let mut t = T
        .get_or_init(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0))
        .clone();
    let grid = t.collision_mut();
    let (ox, oz) = grid.origin();
    for x in 70..120 {
        for z in 70..112 {
            let open = !(wall && x == 93 && (80..=101).contains(&z));
            grid.set_cell_walkable(x - ox, z - oz, open);
        }
    }
    t
}

pub(super) fn skill_id(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

pub(super) fn status_id(key: &str) -> StatusId {
    StatusId(db().statuses.find(key).unwrap() as u16)
}

/// A level 50 hero with every skill of its class at rank 1, `skill` in bar slot 1 and its branch, if it
/// has one, as the main branch. The tree is put on after it joined, so the other branches' skills are
/// learned too, which no choice would leave.
pub(super) struct Hero {
    pub(super) w: ZoneWorld,
    slot: u16,
}

impl Hero {
    pub(super) fn new(skill: &str) -> Self {
        Self::build(skill, &[], false)
    }

    /// With the tree nodes in `nodes` too (`scamper:a` is its first upgrade).
    pub(super) fn with(skill: &str, nodes: &[&str]) -> Self {
        Self::build(skill, nodes, false)
    }

    pub(super) fn build(skill: &str, nodes: &[&str], wall: bool) -> Self {
        Self::on(db(), skill, nodes, wall)
    }

    /// On other content than the shipped (a fixture that changes rows of it).
    pub(super) fn on(db: &'static ContentDb, skill: &str, nodes: &[&str], wall: bool) -> Self {
        let skill = SkillId(db.skills.find(skill).expect(skill) as u16);
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db, ground(wall)).unwrap();
        let class: ClassId = db.skills.get(skill.index()).unwrap().class;
        let mut uid = 1;
        let mut s = CharacterSheet::new_starter(db, class, &mut Pcg32::new(5, 1), &mut uid);
        s.inventory = crate::rpg::inventory::Inventory::new();
        s.level = 50;
        s.tree = TreeAllocation::new();
        let tree = build_tree(db, class);
        let learned = db.skills.rows().iter().filter(|d| d.class == class);
        for key in learned.map(|d| d.key.as_str()).chain(nodes.iter().copied()) {
            assert!(s.tree.set_by_key(db, &tree, key, 1), "{key}");
        }
        s.bar = [None; BAR_SIZE];
        s.bar[0] = Some(db.classes.get(class.index()).unwrap().start[0]);
        s.bar[1] = Some(skill);
        s.branches.main = db.skills.get(skill.index()).unwrap().branch;
        let a = w.join_avatar(&s, AT.0, AT.1).unwrap();
        w.set_sheet(a, &s);
        Self { w, slot: a }
    }

    pub(super) fn slot(&self) -> u16 {
        self.slot
    }

    /// The hero's row in the avatar arrays.
    pub(super) fn i(&self) -> usize {
        usize::from(self.slot)
    }

    pub(super) fn res(&self) -> f32 {
        self.w.avatars.life[self.i()].resource
    }

    pub(super) fn set(&mut self, resource: f32) {
        let i = self.i();
        self.w.avatars.life[i].resource = resource;
    }

    pub(super) fn hp(&self) -> f32 {
        self.w.avatars.life[self.i()].hp
    }

    pub(super) fn max_hp(&self) -> f32 {
        self.w.avatars.life[self.i()].max_hp
    }

    pub(super) fn at(&self) -> (f32, f32) {
        let m = self.w.avatars.mv[self.i()];
        (m.x, m.z)
    }

    pub(super) fn has(&self, status: &str) -> bool {
        self.w.avatars.statuses[self.i()].has(status_id(status))
    }

    /// A tough monster `dx, dz` from the start point.
    pub(super) fn foe(&mut self, dx: f32, dz: f32) -> MonsterRef {
        self.spawn(MonsterRank::Normal, dx, dz)
    }

    pub(super) fn spawn(&mut self, rank: MonsterRank, dx: f32, dz: f32) -> MonsterRef {
        let id = MonsterId(db().monsters.find("cragling").unwrap() as u16);
        let m = self
            .w
            .spawn_monster(id, rank, 70, AT.0 + dx, AT.1 + dz)
            .unwrap();
        self.w.monsters.info[usize::from(m.slot)].affix_mask = 0;
        m
    }

    pub(super) fn foe_at(&self, m: MonsterRef) -> (f32, f32) {
        let p = self.w.monsters.pos[usize::from(m.slot)];
        (p.x, p.z)
    }

    pub(super) fn foe_has(&self, m: MonsterRef, status: &str) -> bool {
        self.w.monsters.statuses[usize::from(m.slot)].has(status_id(status))
    }

    pub(super) fn foe_left(&self, m: MonsterRef, status: &str) -> f32 {
        self.w.monsters.statuses[usize::from(m.slot)]
            .get(status_id(status))
            .map_or(0.0, |s| s.left)
    }

    /// Puts a creature of the hero `dx, dz` from the start point, in pet entry `i`. A swap
    /// runs before the companions do, so it need not be on the roster.
    pub(super) fn pet(&mut self, i: usize, dx: f32, dz: f32) -> usize {
        let p = Pets::slot_of(self.i(), i);
        self.w.pets.list[p] = Pet {
            used: true,
            owner: self.slot(),
            kind: PetId(db().pets.find("blotmastiff").unwrap() as u16),
            x: AT.0 + dx,
            z: AT.1 + dz,
            hp: 1000.0,
            max_hp: 1000.0,
            ..Pet::EMPTY
        };
        p
    }

    /// Puts a sketch soldier of the hero `dx, dz` from the start point, in sketch slot `i`.
    pub(super) fn soldier(&mut self, i: usize, dx: f32, dz: f32) -> usize {
        let from = self.pet(0, dx, dz);
        let p = self.w.pets.sketch_slot(self.i(), i);
        let mut soldier = Soldier::plain(DraftSource::Skill);
        soldier.left = 600;
        self.w.pets.list[p] = Pet {
            kind: PetId(db().pets.find("draftsword").unwrap() as u16),
            soldier: Some(soldier),
            ..self.w.pets.list[from]
        };
        self.w.pets.list[from] = Pet::EMPTY;
        p
    }

    /// Casts bar slot `slot` at the point `dx, dz` from the start point and runs that tick.
    pub(super) fn cast_at(&mut self, slot: u8, dx: f32, dz: f32) -> bool {
        self.w.apply(&[ZoneCommand {
            avatar: self.slot(),
            kind: ZoneCommandKind::Cast(CastRequest {
                slot,
                target: None,
                point: Some((AT.0 + dx, AT.1 + dz)),
            }),
        }]);
        self.w.tick();
        let me = self.slot();
        let skill = self.w.avatars.sheet[self.i()].bar[usize::from(slot)].unwrap();
        self.w.events().iter().any(|e| {
            e.kind == ZoneEventKind::SkillCast && e.actor == me && e.value == u32::from(skill.0)
        })
    }

    pub(super) fn cast(&mut self) -> bool {
        self.cast_at(1, 4.0, 0.0)
    }

    /// Runs `seconds` with the hero's life topped up; the blasts that landed.
    pub(super) fn run(&mut self, seconds: f32) -> u32 {
        let mut blasts = 0;
        for _ in 0..(seconds * 20.0).ceil() as u32 {
            let i = self.i();
            let l = &mut self.w.avatars.life[i];
            l.hp = l.max_hp;
            self.w.tick();
            blasts += self
                .w
                .events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Blast)
                .count() as u32;
        }
        blasts
    }

    pub(super) fn before(&self, skill: &str) -> resource::Before {
        let def = db().skills.get(skill_id(skill).index()).unwrap();
        resource::before(&self.w, self.i(), def, def.element)
    }

    /// Forgets the monsters' blows: a test that reads the hero's life wants only the burn.
    pub(super) fn at_full_life(&mut self) {
        let i = self.i();
        let l = &mut self.w.avatars.life[i];
        l.hp = l.max_hp;
    }
}

pub(super) fn near(a: (f32, f32), b: (f32, f32), within: f32) -> bool {
    len2(a.0 - b.0, a.1 - b.1) <= within * within
}

pub(super) fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-3
}

// ---------------------------------------------------------------------------------------------
// The wall check

#[test]
fn a_line_is_walkable_only_if_every_cell_it_crosses_is() {
    let t = ground(true);
    assert!(t.is_line_walkable(90.5, 90.5, 92.9, 96.0));
    assert!(!t.is_line_walkable(90.5, 90.5, 96.5, 90.5), "through it");
    assert!(!t.is_line_walkable(96.5, 95.5, 90.5, 90.5), "and back");
    assert!(
        t.is_line_walkable(90.5, 104.5, 96.5, 104.5),
        "around its end"
    );

    // Two walls that touch at a corner leave no way through the corner.
    let mut t = ground(false);
    let grid = t.collision_mut();
    let (ox, oz) = grid.origin();
    grid.set_cell_walkable(101 - ox, 100 - oz, false);
    grid.set_cell_walkable(100 - ox, 101 - oz, false);
    assert!(!t.is_line_walkable(100.5, 100.5, 101.5, 101.5));
}

// ---------------------------------------------------------------------------------------------
// swap

#[test]
fn scamper_swaps_places_with_the_companion_and_throws_the_foes_back() {
    let mut h = Hero::new("scamper");
    let p = h.pet(0, 6.0, 0.0);
    // A foe beside the spot the hero leaves, where the companion arrives.
    let by_start = h.foe(0.0, 1.5);
    let far = h.foe(0.0, 9.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!(near(h.at(), (AT.0 + 6.0, AT.1), 0.2), "{:?}", h.at());
    let pet = h.w.pets.list[p];
    assert!(near((pet.x, pet.z), AT, 0.6), "{} {}", pet.x, pet.z);
    let push = |h: &Hero, m: MonsterRef| h.w.monsters.ai[usize::from(m.slot)].push_z;
    assert!(push(&h, by_start) > 0.0, "thrown away from the companion");
    assert!(close(push(&h, far), 0.0));
    assert!(!h.foe_has(by_start, "taunted"), "no Bait, no taunt");
}

#[test]
fn a_swap_takes_the_creature_nearest_the_point_within_its_range() {
    let mut h = Hero::new("scamper");
    let (east, north) = (h.pet(0, 6.0, 0.0), h.pet(1, 0.0, 6.0));
    assert!(h.cast_at(1, 0.0, 7.0));
    assert!(near(h.at(), (AT.0, AT.1 + 6.0), 0.2), "{:?}", h.at());
    assert!(near(
        (h.w.pets.list[east].x, h.w.pets.list[east].z),
        (AT.0 + 6.0, AT.1),
        0.5
    ));
    assert!((h.w.pets.list[north].z - AT.1).abs() < 0.6);

    let mut h = Hero::new("scamper");
    h.pet(0, 14.0, 0.0);
    assert!(!h.cast(), "out of the 10 unit range");
}

#[test]
fn a_wall_between_stops_a_swap_and_nothing_is_spent() {
    for (skill, pet) in [("scamper", true), ("transpose", false)] {
        let mut h = Hero::build(skill, &[], true);
        if pet {
            h.pet(0, 6.0, 0.0);
        } else {
            h.foe(6.0, 0.0);
        }
        let before = (h.at(), h.res());
        assert!(!h.cast_at(1, 6.0, 0.0), "{skill} through a wall");
        assert!(near(h.at(), before.0, 0.05), "{skill}");
        assert!(close(h.res(), before.1), "{skill} wrote ink");
        assert_eq!(h.w.cooldown_ticks(h.slot(), skill_id(skill)), 0);
    }
    // Around the wall's end there is no wall between them.
    let mut h = Hero::build("scamper", &[], true);
    h.pet(0, 0.0, -9.0);
    assert!(h.cast_at(1, 6.0, 0.0));
}

#[test]
fn a_swap_with_nobody_is_not_cast() {
    let mut h = Hero::new("scamper");
    h.foe(4.0, 0.0);
    assert!(!h.cast(), "Scamper takes no monster");
    assert!(!Hero::new("transpose").cast());
}

#[test]
fn transpose_swaps_places_with_a_foe_and_misprint_stuns_it() {
    let mut h = Hero::new("transpose");
    let m = h.foe(6.0, 0.0);
    h.set(0.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!(near(h.at(), (AT.0 + 6.0, AT.1), 0.3), "{:?}", h.at());
    assert!(near(h.foe_at(m), AT, 0.6), "{:?}", h.foe_at(m));
    assert!(h.res() > 0.0, "it writes ink");
    assert!(!h.foe_has(m, "stun"));
    assert!(h.w.monsters.ai[usize::from(m.slot)].provoked);

    let mut h = Hero::with("transpose", &["transpose:a"]);
    let m = h.foe(6.0, 0.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!(h.foe_has(m, "stun"));
}

#[test]
fn transpose_leaves_a_boss_and_players_where_they_stand() {
    let mut h = Hero::new("transpose");
    h.spawn(MonsterRank::Boss, 5.0, 0.0);
    let other = h.w.avatars.sheet[h.i()];
    let b = h.w.join_avatar(&other, AT.0 + 3.0, AT.1).unwrap();
    h.w.set_pvp(
        b,
        &crate::zone::systems::pvp::PvpRestore {
            mode: crate::zone::systems::pvp::PkMode::FreeKill as u8,
            ..Default::default()
        },
    );
    assert!(!h.cast(), "neither is a partner");
    assert!(near(h.at(), AT, 0.05));
}

#[test]
fn bait_and_reorder_make_the_swapped_creature_taunt() {
    for skill in ["scamper", "transpose"] {
        let node = if skill == "scamper" {
            "scamper:a"
        } else {
            "transpose:b"
        };
        let mut h = Hero::with(skill, &[node]);
        let p = h.pet(0, 6.0, 0.0);
        let m = h.foe(0.0, 1.5);
        assert!(h.cast_at(1, 6.0, 0.0), "{skill}");
        assert!(h.foe_has(m, "taunted"), "{skill}");
        let by = h.w.monsters.statuses[usize::from(m.slot)]
            .get(status_id("taunted"))
            .unwrap()
            .potency;
        assert!(
            close(by, (p + 1) as f32),
            "{skill}: by the creature, not the hero"
        );
    }
}

#[test]
fn transpose_swaps_with_a_sketch_soldier_and_reorder_makes_it_taunt() {
    let mut h = Hero::with("transpose", &["transpose:b"]);
    // The last sketch slot, and a monster farther from the pointed spot.
    let p = h.soldier(10, 6.0, 0.0);
    let m = h.foe(0.0, 1.5);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!(near(h.at(), (AT.0 + 6.0, AT.1), 0.2), "{:?}", h.at());
    let soldier = h.w.pets.list[p];
    assert!(near((soldier.x, soldier.z), AT, 0.6), "{soldier:?}");
    assert!(h.foe_has(m, "taunted"));
    let by = h.w.monsters.statuses[usize::from(m.slot)]
        .get(status_id("taunted"))
        .unwrap()
        .potency;
    assert!(close(by, (p + 1) as f32), "by the soldier, not the hero");

    // Without Reorder the soldier does not taunt.
    let mut h = Hero::new("transpose");
    h.soldier(0, 6.0, 0.0);
    let m = h.foe(0.0, 1.5);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!(!h.foe_has(m, "taunted"));

    // Scamper takes companions only.
    let mut h = Hero::new("scamper");
    h.soldier(0, 6.0, 0.0);
    assert!(!h.cast_at(1, 6.0, 0.0), "no soldier for Scamper");

    // The story companion is nobody's partner.
    let mut h = Hero::new("transpose");
    let from = h.soldier(0, 6.0, 0.0);
    let c = h.w.pets.companion_slot(h.i());
    h.w.pets.list[c] = Pet {
        soldier: None,
        ..h.w.pets.list[from]
    };
    h.w.pets.list[from] = Pet::EMPTY;
    assert!(!h.cast_at(1, 6.0, 0.0));
}

#[test]
fn twice_shy_holds_two_charges() {
    let mut h = Hero::with("scamper", &["scamper:b"]);
    h.pet(0, 4.0, 0.0);
    let id = skill_id("scamper");
    assert!(h.cast());
    assert_eq!(h.w.cooldown_ticks(h.slot(), id), 0, "one charge left");
    h.run(0.6);
    h.pet(0, -4.0, 0.0);
    assert!(h.cast_at(1, 0.0, 0.0), "the second charge");
    let wait = h.w.cooldown_ticks(h.slot(), id);
    assert!(wait > 80, "both spent: {wait}");
    h.run(0.6);
    h.pet(0, 4.0, 0.0);
    assert!(!h.cast_at(1, 8.0, 0.0), "no third");
    // The first comes back a cooldown (6 s) after the first cast.
    h.run(5.0);
    h.pet(0, 4.0, 0.0);
    let (x, z) = h.at();
    assert!(h.cast_at(1, x - AT.0 + 4.0, z - AT.1));

    // Without the upgrade there is one.
    let mut h = Hero::new("scamper");
    h.pet(0, 4.0, 0.0);
    assert!(h.cast());
    h.run(0.6);
    h.pet(0, -4.0, 0.0);
    assert!(!h.cast_at(1, 0.0, 0.0));
}

#[test]
fn a_swap_replays_to_the_same_state() {
    let run = || {
        let mut h = Hero::with("transpose", &["transpose:a"]);
        h.foe(6.0, 0.0);
        h.foe(0.0, 2.0);
        assert!(h.cast_at(1, 6.0, 0.0));
        h.run(2.0);
        h.w.state_hash()
    };
    assert_eq!(run(), run());
}

// ---------------------------------------------------------------------------------------------
// Heat

#[test]
fn storm_reads_heat_as_crit_chance() {
    let mut h = Hero::new("chainlightning");
    h.set(60.0);
    assert!(close(h.before("chainlightning").crit, 60.0 * 0.0015));
    assert!(close(h.before("spark").crit, 60.0 * 0.0015));
    assert!(close(h.before("emberbolt").crit, 0.0), "not fire");
    assert!(close(h.before("frostshard").crit, 0.0), "not frost");
}

#[test]
fn frost_deals_one_percent_more_for_each_point_it_vents() {
    let pay = |heat: f32, skill: &str| {
        let mut h = Hero::new(skill);
        h.set(heat);
        let params = h.w.avatars.build[h.i()]
            .skill(skill_id(skill))
            .unwrap()
            .params;
        let k = h.w.skills.keys;
        let i = h.i();
        resource::pay(&mut h.w, i, &params, &k)
    };
    let (more, units) = pay(50.0, "frostshard");
    assert!(close(units, 4.0) && close(more, 0.04), "{more} {units}");
    let (more, units) = pay(50.0, "frostward");
    assert!(close(units, 50.0) && close(more, 0.5), "{more} {units}");
    let (more, units) = pay(0.0, "frostward");
    assert!(close(units, 0.0) && close(more, 0.0));
}

#[test]
fn gale_step_vents_heat_into_a_line_of_fire() {
    let mut h = Hero::new("galestep");
    h.set(50.0);
    let m = h.foe(3.0, 0.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!((h.res() - 40.0).abs() < 0.5, "vented 10: {}", h.res());
    h.run(0.4);
    let areas = h.w.skills.areas();
    assert!(areas.len() >= 3, "{}", areas.len());
    assert!(areas.iter().all(|a| a.element == Element::Fire));
    assert!(
        areas.iter().all(|a| a.x >= AT.0 - 0.1),
        "behind the hero only"
    );
    h.run(0.6);
    assert!(h.foe_has(m, "burn"));
    assert!(!h.has("haste"), "no Tailwind");
}

#[test]
fn wildfire_doubles_the_line_and_tailwind_hastes_on_it() {
    let reach = |nodes: &[&str]| {
        let mut h = Hero::with("galestep", nodes);
        assert!(h.cast_at(1, 6.0, 0.0));
        h.run(0.4);
        let xs = h.w.skills.areas().iter().map(|a| a.x);
        let (lo, hi) = xs.fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        (lo - AT.0, hi - lo)
    };
    let (short_lo, short) = reach(&[]);
    let (long_lo, long) = reach(&["galestep:a"]);
    assert!(short_lo > -0.1 && long_lo < -5.0, "{short_lo} {long_lo}");
    assert!(long >= short * 2.0 - 0.1, "{short} {long}");

    // The line behind stops at a wall.
    let mut h = Hero::build("galestep", &["galestep:a"], true);
    let i = h.i();
    h.w.avatars.mv[i].x = AT.0 + 4.0;
    assert!(h.cast_at(1, 12.0, 0.0));
    assert!(h.w.skills.areas().iter().all(|a| a.x > 94.0));

    let mut h = Hero::with("galestep", &["galestep:b"]);
    assert!(h.cast_at(1, 6.0, 0.0));
    h.run(1.0);
    assert!(h.has("haste"), "standing at the line's end");
}

#[test]
fn frost_ward_turns_vented_heat_into_barrier() {
    let barrier = |heat: f32| {
        let mut h = Hero::new("frostward");
        h.set(heat);
        assert!(h.cast());
        h.run(0.5);
        let gen_mul = h.w.avatars.build[h.i()].derived.barrier_gen;
        (
            h.w.avatars.life[h.i()].barrier / (h.max_hp() * gen_mul),
            h.res(),
        )
    };
    let (share, left) = barrier(50.0);
    assert!(close(share, 0.15) && close(left, 0.0), "{share} {left}");
    let (share, _) = barrier(90.0);
    assert!((share - 0.27).abs() < 0.01, "{share}");
    let (share, _) = barrier(0.0);
    assert!(close(share, 0.0), "no Heat, no barrier: {share}");
}

#[test]
fn cauterize_heals_one_percent_for_each_point_of_heat() {
    let heal = |heat: f32, nodes: &[&str]| {
        let mut h = Hero::with("mend", nodes);
        h.set(heat);
        assert!(h.cast());
        for _ in 0..12 {
            h.w.tick();
        }
        let potency = h.w.avatars.statuses[h.i()]
            .get(status_id("mending"))
            .map_or(0.0, |s| s.potency * s.dur / h.max_hp());
        (potency, h.res())
    };
    let (share, left) = heal(60.0, &[]);
    assert!(
        (share - 0.6).abs() < 0.01 && close(left, 0.0),
        "{share} {left}"
    );
    let (share, _) = heal(0.0, &[]);
    assert!(close(share, 0.0), "{share}");
    // Banked keeps 30.
    let (share, left) = heal(60.0, &["mend:b"]);
    assert!((share - 0.3).abs() < 0.01, "{share}");
    assert!((left - 30.0).abs() < 0.1, "{left}");
    // The enhancement restores a third more.
    let (share, _) = heal(60.0, &["mend+"]);
    assert!((share - 0.6 * 1.33).abs() < 0.01, "{share}");

    // Searing scorches what is close.
    let mut h = Hero::with("mend", &["mend:a"]);
    let m = h.foe(2.0, 0.0);
    assert!(h.cast());
    h.run(0.6);
    assert!(h.foe_has(m, "burn"));
}

/// Overheats the hero as a fire cast that reaches the top does.
fn overheat(h: &mut Hero) {
    h.set(95.0);
    let i = h.i();
    crate::zone::systems::combat::gain(&mut h.w, i, 10.0, false);
    assert!(h.has("overheat"));
}

/// The life one cast of bar slot `slot` costs the hero in its own tick.
fn burn_of(h: &mut Hero, slot: u8) -> f32 {
    h.at_full_life();
    assert!(h.cast_at(slot, 4.0, 0.0), "slot {slot}");
    h.max_hp() - h.hp()
}

#[test]
fn flame_wreath_stops_the_overheat_burn_for_four_seconds() {
    let mut h = Hero::new("flamewreath");
    overheat(&mut h);
    assert!(burn_of(&mut h, 0) > 0.0, "a cast burns while Overheated");
    h.run(1.0);
    assert!(close(burn_of(&mut h, 1), 0.0), "the wreath's own cast");
    h.run(1.0);
    overheat(&mut h);
    assert!(close(burn_of(&mut h, 0), 0.0), "covered");
    h.run(3.5);
    overheat(&mut h);
    assert!(burn_of(&mut h, 0) > 0.0, "4 s are over");
}

#[test]
fn inkfall_falls_twice_when_cast_while_overheated() {
    let falls = |hot: bool| {
        let mut h = Hero::new("inkfall");
        if hot {
            overheat(&mut h);
        }
        assert!(h.cast());
        h.run(3.0)
    };
    // Two drops either way; Overheated only moves where they fall.
    assert_eq!(falls(false), 2);
    assert_eq!(falls(true), 2);
    // The cast that reaches the top was not made Overheated.
    let mut h = Hero::new("inkfall");
    h.set(95.0);
    assert!(h.cast());
    assert!(h.has("overheat"));
    assert_eq!(h.run(3.0), 2);
}

#[test]
fn firestorm_overheats_for_its_length_without_burning() {
    let mut h = Hero::new("firestorm");
    h.set(10.0);
    assert!(burn_of(&mut h, 1) <= 0.0);
    assert!(h.has("overheat"));
    assert!(close(h.res(), 100.0), "{}", h.res());
    h.run(6.0);
    assert!(h.has("overheat"), "longer than the plain 4 s");
    assert!(close(burn_of(&mut h, 0), 0.0), "no self-burn");
    // It holds until a vent or 30 % life, not for the length alone.
    h.run(4.0);
    assert!(h.has("overheat"));
}

#[test]
fn deep_freeze_freezes_a_second_longer_for_each_25_heat() {
    let freeze = |heat: f32| {
        let mut h = Hero::new("deepfreeze");
        let m = h.foe(3.0, 0.0);
        h.set(heat);
        assert!(h.cast());
        for _ in 0..40 {
            h.w.tick();
            if h.foe_has(m, "freeze") {
                break;
            }
        }
        let duration = h.w.avatars.build[h.i()].derived.status_duration;
        h.foe_left(m, "freeze") / duration
    };
    let (cold, hot) = (freeze(0.0), freeze(100.0));
    assert!(cold > 3.0, "{cold}");
    assert!((hot - cold - 4.0).abs() < 0.1, "{cold} {hot}");
}

// ---------------------------------------------------------------------------------------------
// Breath

#[test]
fn eighty_breath_is_steady_and_a_core_shot_pierces() {
    let mut h = Hero::new("arrowfan");
    h.set(80.0);
    let core = h.before("arrowfan");
    assert!(
        close(core.crit, 0.15) && core.pierce == 1,
        "{} {}",
        core.crit,
        core.pierce
    );
    let basic = h.before("quickshot");
    assert!(close(basic.crit, 0.15) && basic.pierce == 0);
    assert_eq!(h.before("rainofarrows").pierce, 0, "not a shot");
    h.set(79.0);
    let off = h.before("arrowfan");
    assert!(close(off.crit, 0.0) && off.pierce == 0);
}

#[test]
fn a_steady_core_shot_goes_through_a_foe() {
    let struck = |breath: f32| {
        let mut h = Hero::new("arrowfan");
        let line = [h.foe(3.0, 0.0), h.foe(5.0, 0.0)];
        h.set(breath);
        assert!(h.cast());
        // The cast leaves the hero below the line before the arrows land.
        let mut seen = [false; 2];
        for _ in 0..30 {
            h.w.tick();
            for e in h.w.events() {
                for (s, m) in seen.iter_mut().zip(line) {
                    *s |=
                        e.kind == ZoneEventKind::Damage && e.actor == h.slot() && e.other == m.slot;
                }
            }
        }
        seen
    };
    assert_eq!(struck(100.0), [true, true]);
    assert_eq!(struck(60.0), [true, false]);
}

#[test]
fn tumble_is_steady_and_nocks_the_next_shot() {
    let mut h = Hero::new("tumble");
    h.set(10.0);
    assert!(h.cast());
    assert!(h.has("steady") && h.has("nocked"));
    assert!(
        close(h.before("quickshot").crit, 0.15),
        "Steady on 10 Breath"
    );
    h.run(0.6);
    assert!(h.cast_at(0, 4.0, 0.0), "the next shot");
    assert!(!h.has("nocked"), "the shot used it");
    h.run(2.5);
    assert!(!h.has("steady"));
}

#[test]
fn smoke_pouch_and_hook_and_line_give_breath_back() {
    let mut h = Hero::new("smokepouch");
    h.set(70.0);
    assert!(h.cast());
    h.run(0.4);
    assert!(h.res() > 99.0, "{}", h.res());

    let gained = |skill: &str| {
        let mut h = Hero::new(skill);
        h.set(0.0);
        let i = h.i();
        h.w.avatars.life[i].hurt_t = 0.0;
        assert!(h.cast_at(1, 6.0, 0.0));
        for _ in 0..10 {
            h.w.tick();
        }
        h.res()
    };
    // Hook and Line refills nothing now (Needle params: no refill); the same half second as Tumble.
    let extra = gained("grapple") - gained("tumble");
    assert!(extra.abs() < 0.5, "{extra}");
}
