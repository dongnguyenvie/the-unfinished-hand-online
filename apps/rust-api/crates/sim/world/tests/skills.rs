//! Skills and behaviours (MMO P6, `docs/specs/mmo.md` §8): one test per class skill, then the
//! cast rules, evade, tonics, triggers, determinism and zero allocation.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, MonsterId, SkillId, StatusId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sin_cos, sqrt};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::Inventory;
use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::tally::Debtor;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    CastRequest, InputFrame, MonsterRef, TONIC_COOLDOWN, TONIC_HEAL, TONIC_MEND,
    TONIC_MEND_SECONDS, TONIC_RESOURCE, TONIC_TIER_STEP, Tonic, ZoneCommand, ZoneCommandKind,
    ZoneConfig, ZoneEventKind, ZoneWorld, event_flags,
};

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
                .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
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

fn status_id(key: &str) -> StatusId {
    StatusId(db().statuses.find(key).unwrap() as u16)
}

/// A level 50 character of the skill's class with every class skill learned at rank 1, the
/// class basic in slot 0 and `skill` in slot 1 (or slot 0 when it is a basic).
fn sheet_for(skill: &str) -> (CharacterSheet, u8) {
    let id = skill_id(skill);
    let def = db().skills.get(id.index()).unwrap();
    let class: ClassId = def.class;
    let mut rng = Pcg32::new(7, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    // The Cyborg starts with upgrades and legendary gear that change the skills under test.
    if db()
        .classes
        .get(class.index())
        .unwrap()
        .start_level
        .is_some()
    {
        sheet.inventory = Inventory::new();
    }
    sheet.tree = TreeAllocation::new();
    sheet.level = sheet.level.max(50);
    let tree = build_tree(db(), class);
    for s in db().skills.rows().iter().filter(|s| s.class == class) {
        assert!(
            sheet.tree.set_by_key(db(), &tree, &s.key, 1),
            "{} has no node",
            s.key
        );
    }
    let basic = db().classes.get(class.index()).unwrap().start[0];
    sheet.branches.main = def.branch;
    sheet.bar = [None; BAR_SIZE];
    sheet.bar[0] = Some(basic);
    if def.tags.contains(&rb_sim_content::common::SkillTag::Basic) {
        sheet.bar[0] = Some(id);
        (sheet, 0)
    } else {
        sheet.bar[1] = Some(id);
        (sheet, 1)
    }
}

/// What happened over some ticks.
#[derive(Default, Debug)]
struct Log {
    /// Direct (not over time) hits of the avatar per monster slot.
    hits: Vec<(u16, u32)>,
    dots: u32,
    casts: u32,
    blasts: u32,
    chains: u32,
    evades: u32,
    tonics: u32,
}

impl Log {
    fn hits_on(&self, m: MonsterRef) -> u32 {
        self.hits.iter().filter(|h| h.0 == m.slot).count() as u32
    }

    fn monsters_hit(&self) -> usize {
        let mut slots: Vec<u16> = self.hits.iter().map(|h| h.0).collect();
        slots.sort_unstable();
        slots.dedup();
        slots.len()
    }
}

struct Arena {
    w: ZoneWorld,
    a: u16,
    /// Bar slot of the skill under test.
    slot: u8,
    x: f32,
    z: f32,
}

impl Arena {
    fn new(skill: &str) -> Self {
        let (sheet, slot) = sheet_for(skill);
        let (x, z) = open_ground();
        let mut w = ZoneWorld::new(ZoneConfig::dungeon(11), db(), terrain().clone()).unwrap();
        let a = w.join_avatar(&sheet, x, z).unwrap();
        // The tree as it is: joining would leave a class with branches only what its choice opens.
        w.set_sheet(a, &sheet);
        let mut arena = Arena { w, a, slot, x, z };
        arena.top_up();
        arena
    }

    /// [`Arena::new`] with a tree node bought too (`charge:b` is its second upgrade).
    fn with(skill: &str, node: &str) -> Self {
        let mut t = Arena::new(skill);
        let (mut sheet, _) = sheet_for(skill);
        let tree = build_tree(db(), sheet.class_id);
        assert!(sheet.tree.set_by_key(db(), &tree, node, 1), "{node}");
        t.w.set_sheet(t.a, &sheet);
        t.top_up();
        t
    }

    /// A second avatar of the same sheet, `dx, dz` from the start point.
    fn friend(&mut self, dx: f32, dz: f32) -> u16 {
        let (sheet, _) = sheet_for("shieldwall");
        let b = self
            .w
            .join_avatar(&sheet, self.x + dx, self.z + dz)
            .unwrap();
        let max = self.w.avatars().life[b as usize].max_hp;
        self.w.set_vitals(b, max, 1.0e9);
        b
    }

    fn target_of(&self, m: MonsterRef) -> u16 {
        self.w.monsters().ai[m.slot as usize].target
    }

    /// Runs until the avatar has lost life, at most `seconds`.
    fn gets_hurt(&mut self, seconds: f32) -> bool {
        let mut log = Log::default();
        for _ in 0..(seconds * 20.0).ceil() as u32 {
            self.step(&mut log);
            if self.hp() < self.w.avatars().life[self.i()].max_hp {
                return true;
            }
        }
        false
    }

    fn top_up(&mut self) {
        let max = self.w.avatars().life[self.i()].max_hp;
        self.w.set_vitals(self.a, max, 1.0e9);
    }

    fn i(&self) -> usize {
        self.a as usize
    }

    /// A tough monster `dx, dz` from the start point.
    fn foe(&mut self, dx: f32, dz: f32) -> MonsterRef {
        let id = MonsterId(db().monsters.find("cragling").unwrap() as u16);
        self.w
            .spawn_monster(id, MonsterRank::Normal, 70, self.x + dx, self.z + dz)
            .unwrap()
    }

    fn send(&mut self, kind: ZoneCommandKind) {
        self.w.apply(&[ZoneCommand {
            avatar: self.a,
            kind,
        }]);
    }

    /// Casts the skill under test toward `dx, dz` from the start point, at `target` if given.
    fn cast(&mut self, target: Option<MonsterRef>, dx: f32, dz: f32) {
        let point = Some((self.x + dx, self.z + dz));
        self.send(ZoneCommandKind::Cast(CastRequest {
            slot: self.slot,
            target,
            point,
        }));
    }

    fn step(&mut self, log: &mut Log) {
        self.w.tick();
        for e in self.w.events() {
            match e.kind {
                ZoneEventKind::Damage
                    if e.flags & event_flags::TO_MONSTER != 0 && e.actor == self.a =>
                {
                    if e.flags & event_flags::DOT != 0 {
                        log.dots += 1;
                    } else {
                        log.hits.push((e.other, e.value));
                    }
                }
                ZoneEventKind::SkillCast => log.casts += 1,
                ZoneEventKind::Blast => log.blasts += 1,
                ZoneEventKind::Chain => log.chains += 1,
                ZoneEventKind::Evade => log.evades += 1,
                ZoneEventKind::Tonic => log.tonics += 1,
                _ => {}
            }
        }
    }

    fn run(&mut self, seconds: f32) -> Log {
        let mut log = Log::default();
        for _ in 0..(seconds * 20.0).ceil() as u32 {
            self.step(&mut log);
        }
        log
    }

    /// Casts, then runs for `seconds`; the cast must happen.
    fn cast_and_run(&mut self, target: Option<MonsterRef>, dx: f32, dz: f32, seconds: f32) -> Log {
        self.cast(target, dx, dz);
        let log = self.run(seconds);
        assert!(log.casts >= 1, "the skill was not cast: {log:?}");
        log
    }

    /// The Debt `m` has with the avatar.
    fn owed(&self, m: MonsterRef) -> u8 {
        let mut all = self.w.tally(self.a);
        all.find(|e| e.who == Debtor::Monster(m))
            .map_or(0, |e| e.count)
    }

    fn me(&self, status: &str) -> bool {
        self.w.avatars().statuses[self.i()].has(status_id(status))
    }

    fn on(&self, m: MonsterRef, status: &str) -> bool {
        self.w.monsters().statuses[m.slot as usize].has(status_id(status))
    }

    /// Runs until monster `m` has `status`, at most `seconds`.
    fn sees(&mut self, m: MonsterRef, status: &str, seconds: f32) -> bool {
        let mut log = Log::default();
        for _ in 0..(seconds * 20.0).ceil() as u32 {
            self.step(&mut log);
            if self.on(m, status) {
                return true;
            }
        }
        false
    }

    fn moved(&self) -> f32 {
        let mv = self.w.avatars().mv[self.i()];
        sqrt(len2(mv.x - self.x, mv.z - self.z))
    }

    fn resource(&self) -> f32 {
        self.w.avatars().life[self.i()].resource
    }

    fn hp(&self) -> f32 {
        self.w.avatars().life[self.i()].hp
    }

    fn cooldown(&self, skill: &str) -> f32 {
        self.w.cooldown_left(self.a, skill_id(skill))
    }
}

// ---------------------------------------------------------------------------------------------
// Warden

#[test]
fn warden_strike_hits_one_foe_and_builds_fury() {
    let mut t = Arena::new("strike");
    let m = t.foe(1.4, 0.0);
    let other = t.foe(1.4, 0.7);
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    let log = t.cast_and_run(Some(m), 1.4, 0.0, 0.5);
    assert!(log.hits_on(m) >= 1, "{log:?}");
    assert_eq!(log.hits_on(other), 0, "strike has one target");
    assert!(t.resource() > 0.0);
}

#[test]
fn warden_bash_knocks_its_foe_back() {
    let mut t = Arena::new("bash");
    let m = t.foe(1.4, 0.0);
    t.cast(Some(m), 1.4, 0.0);
    let mut log = Log::default();
    let mut pushed = false;
    for _ in 0..12 {
        t.step(&mut log);
        pushed |= t.w.monsters().ai[m.slot as usize].push_x > 0.0;
    }
    assert!(log.hits_on(m) >= 1 && pushed, "{log:?}");
}

#[test]
fn warden_cleave_costs_fury_and_hits_the_arc() {
    let mut t = Arena::new("cleave");
    let front = [t.foe(2.0, -1.2), t.foe(2.2, 0.0), t.foe(2.0, 1.2)];
    let behind = t.foe(-2.4, 0.0);
    let before = t.resource();
    t.cast(Some(front[1]), 2.2, 0.0);
    t.w.tick();
    assert!(t.resource() <= before - 25.0, "no cost paid");
    // Drop the target, so the automatic basic attack cannot add hits of its own.
    t.send(ZoneCommandKind::Stop);
    let log = t.run(0.5);
    for m in front {
        assert_eq!(log.hits_on(m), 1, "{log:?}");
    }
    assert_eq!(log.hits_on(behind), 0);
}

#[test]
fn warden_whirl_hits_all_around() {
    let mut t = Arena::new("whirl");
    let all = [
        t.foe(2.0, 0.0),
        t.foe(-2.0, 0.0),
        t.foe(0.0, 2.0),
        t.foe(0.0, -2.0),
    ];
    let log = t.cast_and_run(None, 2.0, 0.0, 0.5);
    for m in all {
        assert_eq!(log.hits_on(m), 1, "{log:?}");
    }
}

#[test]
fn warden_rally_buffs_and_cools_down() {
    let mut t = Arena::new("rally");
    t.cast_and_run(None, 1.0, 0.0, 0.5);
    assert!(t.me("warcry"));
    assert!(t.cooldown("rally") > 10.0);
}

#[test]
fn warden_ironhide_raises_a_barrier() {
    let mut t = Arena::new("ironhide");
    t.cast_and_run(None, 1.0, 0.0, 0.5);
    let life = t.w.avatars().life[t.i()];
    assert!(life.barrier >= life.max_hp * 0.2, "{life:?}");
    assert!(t.me("warded"));
    t.run(5.5);
    assert_eq!(
        t.w.avatars().life[t.i()].barrier,
        0.0,
        "the barrier expires"
    );
}

#[test]
fn warden_ironhide_reflects_what_its_barrier_soaks() {
    let mut t = Arena::new("ironhide");
    let m = t.foe(1.2, 0.0);
    t.cast(None, 1.0, 0.0);
    let log = t.run(4.0);
    assert!(log.hits_on(m) >= 1, "nothing came back: {log:?}");

    // Tempered trades the reflection for a bigger barrier.
    let mut t = Arena::with("ironhide", "ironhide:b");
    let m = t.foe(1.2, 0.0);
    t.cast(None, 1.0, 0.0);
    let log = t.run(4.0);
    assert_eq!(log.hits_on(m), 0, "{log:?}");
}

#[test]
fn warden_leap_lands_on_its_foes() {
    let mut t = Arena::new("leap");
    let m = t.foe(7.0, 0.0);
    let log = t.cast_and_run(None, 7.0, 0.0, 1.0);
    assert!(t.moved() > 4.5, "moved {}", t.moved());
    assert_eq!(log.blasts, 1);
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn warden_charge_runs_through_its_foes() {
    let mut t = Arena::new("charge");
    let on_path = [t.foe(3.0, 0.4), t.foe(6.0, -0.4)];
    let aside = t.foe(4.0, 6.0);
    let log = t.cast_and_run(None, 9.0, 0.0, 0.7);
    assert!(t.moved() > 6.0, "moved {}", t.moved());
    for m in on_path {
        assert_eq!(log.hits_on(m), 1, "{log:?}");
    }
    assert_eq!(log.hits_on(aside), 0);
}

#[test]
fn warden_charge_taunts_and_the_ram_carries_its_foes() {
    let mut t = Arena::with("charge", "charge:b");
    let m = t.foe(3.0, 0.2);
    t.cast_and_run(None, 9.0, 0.0, 0.45);
    assert!(t.on(m, "taunted"));
    let at = t.w.monsters().pos[m.slot as usize];
    assert!(at.x - t.x > 6.0, "carried only to {}", at.x - t.x);
}

#[test]
fn warden_earthsplitter_blasts_after_a_delay() {
    let mut t = Arena::new("earthsplitter");
    let m = t.foe(5.0, 0.0);
    t.cast(None, 5.0, 0.0);
    let early = t.run(0.45);
    assert_eq!((early.blasts, early.hits.len()), (0, 0));
    assert_eq!(t.w.skills().blasts().len(), 1);
    let late = t.run(0.6);
    assert_eq!(late.blasts, 1);
    assert!(late.hits_on(m) >= 1, "{late:?}");
}

#[test]
fn warden_brand_sets_weapons_alight() {
    let mut t = Arena::new("brand");
    t.cast_and_run(None, 1.0, 0.0, 0.5);
    assert!(t.me("brand"));
    // A melee hit under the brand leaves a burn.
    let m = t.foe(1.4, 0.0);
    t.send(ZoneCommandKind::Target {
        target: Some(m),
        pursue: true,
    });
    assert!(t.sees(m, "burn", 2.0));
}

#[test]
fn warden_laststand_buffs() {
    let mut t = Arena::new("laststand");
    t.cast_and_run(None, 1.0, 0.0, 0.5);
    assert!(t.me("laststand"));
    assert!(t.cooldown("laststand") > 40.0);
}

#[test]
fn warden_avalanche_rains_five_blasts() {
    let mut t = Arena::new("avalanche");
    for k in 0..8 {
        let (s, c) = sin_cos(k as f32 * 0.785);
        t.foe(c * 3.5, s * 3.5);
    }
    let log = t.cast_and_run(None, 1.0, 0.0, 2.5);
    assert_eq!(log.blasts, 5);
    assert!(!log.hits.is_empty());
}

// ---------------------------------------------------------------------------------------------
// Emberwright

#[test]
fn emberwright_spark_flies_to_its_foe() {
    let mut t = Arena::new("spark");
    let m = t.foe(9.0, 0.0);
    t.cast(Some(m), 9.0, 0.0);
    let mut log = Log::default();
    let mut flew = false;
    for _ in 0..20 {
        t.step(&mut log);
        flew |= !t.w.skills().shots().is_empty();
    }
    assert!(flew && log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn emberwright_frostshard_chills() {
    let mut t = Arena::new("frostshard");
    let m = t.foe(6.0, 0.0);
    t.cast(Some(m), 6.0, 0.0);
    assert!(t.sees(m, "chill", 1.5));
}

#[test]
fn emberwright_emberbolt_explodes_and_burns() {
    let mut t = Arena::new("emberbolt");
    let m = t.foe(7.0, 0.0);
    let beside = t.foe(7.2, 1.2);
    t.cast(Some(m), 7.0, 0.0);
    let log = t.run(1.0);
    assert!(
        log.blasts >= 1 && log.hits_on(m) >= 1 && log.hits_on(beside) >= 1,
        "{log:?}"
    );
    assert!(t.on(m, "burn"));
}

#[test]
fn emberwright_icelance_pierces_a_line() {
    let mut t = Arena::new("icelance");
    let line = [t.foe(4.0, 0.0), t.foe(7.0, 0.0), t.foe(10.0, 0.0)];
    let log = t.cast_and_run(Some(line[0]), 4.0, 0.0, 1.2);
    for m in line {
        assert!(log.hits_on(m) >= 1, "{log:?}");
    }
}

#[test]
fn emberwright_chainlightning_jumps() {
    let mut t = Arena::new("chainlightning");
    let line = [
        t.foe(5.0, 0.0),
        t.foe(7.0, 3.0),
        t.foe(9.0, -1.0),
        t.foe(11.0, 2.0),
    ];
    t.cast(Some(line[0]), 5.0, 0.0);
    let log = t.run(1.0);
    assert!(log.chains >= 4, "{log:?}");
    for m in line {
        assert!(log.hits_on(m) >= 1, "{log:?}");
    }
}

#[test]
fn emberwright_mend_cauterizes_over_time_from_its_heat() {
    let mut t = Arena::new("mend");
    t.w.set_vitals(t.a, 10.0, 60.0);
    t.cast_and_run(None, 1.0, 0.0, 0.5);
    assert!(t.me("mending"));
    let half = t.hp();
    t.run(3.0);
    let max = t.w.avatars().life[t.i()].max_hp;
    assert!(
        half > 10.0 && t.hp() > half && t.hp() >= 10.0 + max * 0.4,
        "{}",
        t.hp()
    );
}

#[test]
fn emberwright_frostward_freezes_and_shields() {
    let mut t = Arena::new("frostward");
    let m = t.foe(2.0, 0.0);
    t.cast(None, 1.0, 0.0);
    assert!(t.sees(m, "freeze", 1.0));
    assert!(t.w.avatars().life[t.i()].barrier > 0.0);
}

#[test]
fn emberwright_crackle_glaze_shields() {
    let mut t = Arena::new("crackle_glaze");
    t.cast(None, 1.0, 0.0);
    t.run(0.6);
    assert!(t.w.avatars().life[t.i()].barrier > 0.0);
}

#[test]
fn emberwright_galestep_dashes() {
    let mut t = Arena::new("galestep");
    let log = t.cast_and_run(None, 6.0, 0.0, 0.5);
    assert!((t.moved() - 6.0).abs() < 0.2, "moved {}", t.moved());
    assert!(log.hits.is_empty());
}

#[test]
fn emberwright_inkfall_leaves_fire() {
    let mut t = Arena::new("inkfall");
    let m = t.foe(5.0, 0.0);
    t.cast(None, 5.0, 0.0);
    let log = t.run(1.6);
    assert_eq!(log.blasts, 2);
    assert_eq!(t.w.skills().areas().len(), 2);
    assert!(t.on(m, "burn"));
    let burning = t.run(3.5);
    assert!(burning.hits_on(m) >= 2, "{burning:?}");
    assert!(t.w.skills().areas().is_empty());
}

#[test]
fn emberwright_vent_dumps_its_heat_around_it() {
    let mut t = Arena::new("vent");
    let near = [t.foe(3.0, 0.0), t.foe(-3.0, 0.0)];
    let log = t.cast_and_run(None, 1.0, 0.0, 0.8);
    for m in near {
        assert!(log.hits_on(m) >= 1, "{log:?}");
    }
    assert!(t.resource() < 1.0e-3, "{}", t.resource());
}

#[test]
fn emberwright_firestorm_follows_its_caster() {
    let mut t = Arena::new("firestorm");
    let m = t.foe(3.0, 0.0);
    let log = t.cast_and_run(None, 1.0, 0.0, 1.5);
    assert!(log.hits_on(m) >= 2, "{log:?}");
    t.send(ZoneCommandKind::Input(InputFrame {
        move_x: -1.0,
        move_z: 0.0,
        flags: 0,
    }));
    t.run(1.0);
    let area = t.w.skills().areas()[0];
    let mv = t.w.avatars().mv[t.i()];
    assert!(t.moved() > 2.0);
    assert_eq!((area.x, area.z), (mv.x, mv.z));
}

#[test]
fn emberwright_deepfreeze_freezes_wide() {
    let mut t = Arena::new("deepfreeze");
    let near = t.foe(3.0, 0.0);
    let far = t.foe(-6.0, 1.0);
    t.cast(None, 1.0, 0.0);
    let mut log = Log::default();
    let (mut a, mut b) = (false, false);
    for _ in 0..20 {
        t.step(&mut log);
        a |= t.on(near, "freeze");
        b |= t.on(far, "freeze");
    }
    assert!(a && b && log.monsters_hit() == 2, "{log:?}");
}

// ---------------------------------------------------------------------------------------------
// Strider

#[test]
fn strider_quickshot_shoots_an_arrow() {
    let mut t = Arena::new("quickshot");
    let m = t.foe(9.0, 0.0);
    t.cast(Some(m), 9.0, 0.0);
    let mut log = Log::default();
    let mut arrow = false;
    for _ in 0..20 {
        t.step(&mut log);
        arrow |= t.w.skills().shots().iter().any(|s| s.arrow);
    }
    assert!(arrow && log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn strider_twincut_cuts_twice() {
    let mut t = Arena::new("twincut");
    let m = t.foe(1.4, 0.0);
    t.cast(Some(m), 1.4, 0.0);
    let mut log = Log::default();
    for _ in 0..7 {
        t.step(&mut log);
    }
    assert_eq!(log.hits_on(m), 2, "{log:?}");
}

#[test]
fn strider_arrowfan_looses_five() {
    let mut t = Arena::new("arrowfan");
    for dz in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        t.foe(6.0, dz);
    }
    t.cast(None, 6.0, 0.0);
    let mut log = Log::default();
    let mut most = 0;
    for _ in 0..20 {
        t.step(&mut log);
        most = most.max(t.w.skills().shots().len());
    }
    assert_eq!(most, 5);
    assert!(log.monsters_hit() >= 3, "{log:?}");
}

#[test]
fn strider_piercingshot_pierces() {
    let mut t = Arena::new("piercingshot");
    let line = [t.foe(4.0, 0.0), t.foe(7.5, 0.0), t.foe(11.0, 0.0)];
    let log = t.cast_and_run(Some(line[0]), 4.0, 0.0, 1.2);
    for m in line {
        assert!(log.hits_on(m) >= 1, "{log:?}");
    }
}

#[test]
fn strider_longdraw_looses_one_late_arrow() {
    let mut t = Arena::new("longdraw");
    let m = t.foe(10.0, 0.0);
    t.cast(None, 10.0, 0.0);
    assert!(t.w.skills().shots().is_empty(), "still drawing");
    let log = t.run(1.6);
    assert!(log.hits_on(m) >= 1, "{log:?}");
    assert!(t.cooldown("longdraw") > 5.0);
}

#[test]
fn strider_smokepouch_stuns_and_gives_breath_back() {
    let mut t = Arena::new("smokepouch");
    let m = t.foe(2.0, 0.0);
    t.cast(None, 1.0, 0.0);
    assert!(t.w.skills().traps().is_empty());
    assert!(t.sees(m, "stun", 1.0));
    // The Haste is the enhancement's now.
    assert!(!t.me("haste"));
}

#[test]
fn strider_smokepouch_drop_threat_clears_aggro() {
    let mut t = Arena::new("smokepouch");
    let m = t.foe(2.0, 0.0);
    t.run(1.0);
    assert_eq!(t.target_of(m), t.a);
    t.cast_and_run(None, 1.0, 0.0, 0.5);
    assert!(t.on(m, "stun"));
    assert_ne!(t.target_of(m), t.a, "the monster still remembers");
}

#[test]
fn strider_snaretrap_springs() {
    let mut t = Arena::new("snaretrap");
    t.cast_and_run(None, 8.0, 0.0, 0.5);
    assert_eq!(t.w.skills().traps().len(), 1);
    let m = t.foe(8.0, 0.0);
    let mut log = Log::default();
    let mut rooted = false;
    for _ in 0..30 {
        t.step(&mut log);
        rooted |= t.on(m, "rooted");
    }
    assert!(rooted && log.hits_on(m) == 1 && log.blasts == 1, "{log:?}");
    assert!(t.w.skills().traps().is_empty());
}

#[test]
fn strider_tumble_rolls() {
    let mut t = Arena::new("tumble");
    t.cast_and_run(None, 5.5, 0.0, 0.5);
    assert!((t.moved() - 5.5).abs() < 0.2, "moved {}", t.moved());
    assert!(t.cooldown("tumble") > 3.0);
}

#[test]
fn strider_rainofarrows_keeps_falling() {
    let mut t = Arena::new("rainofarrows");
    let m = t.foe(7.0, 0.0);
    let log = t.cast_and_run(None, 7.0, 0.0, 3.5);
    assert!(log.hits_on(m) >= 6, "{log:?}");
    assert!(t.w.skills().areas().is_empty());
}

#[test]
fn strider_huntersmark_marks_its_prey() {
    let mut t = Arena::new("huntersmark");
    let m = t.foe(8.0, 0.0);
    t.cast(Some(m), 8.0, 0.0);
    assert!(t.sees(m, "marked", 1.0));
}

#[test]
fn strider_hundredarrows_hits_the_first_foe_in_its_radius() {
    let mut t = Arena::new("hundredarrows");
    // An arrow's hit radius is the area's 10, so slot order decides, not distance or aim.
    let first = t.foe(8.0, 3.0);
    t.foe(3.0, 0.0);
    t.foe(-4.0, -4.0);
    let log = t.cast_and_run(None, 1.0, 0.0, 3.5);
    assert!(log.hits_on(first) >= 10, "{log:?}");
    assert_eq!(log.monsters_hit(), 1, "{log:?}");
}

#[test]
fn strider_hawkseye_sharpens() {
    let mut t = Arena::new("hawkseye");
    t.cast_and_run(None, 1.0, 0.0, 0.5);
    assert!(t.me("hawkeye") && t.me("steady"));
}

// ---------------------------------------------------------------------------------------------
// Cyborg

#[test]
fn cyborg_pulselaser_fires_three_beams() {
    let mut t = Arena::new("pulselaser");
    let m = t.foe(10.0, 0.0);
    let behind = t.foe(14.0, 0.0);
    t.cast(Some(m), 10.0, 0.0);
    let mut log = Log::default();
    let mut most = 0;
    for _ in 0..12 {
        t.step(&mut log);
        most = most.max(t.w.skills().shots().len());
    }
    assert_eq!(most, 3);
    assert!(log.hits_on(m) >= 1 && log.hits_on(behind) >= 1, "{log:?}");
}

#[test]
fn cyborg_rocketfist_punches_twice() {
    let mut t = Arena::new("rocketfist");
    let m = t.foe(3.0, 0.0);
    t.cast(Some(m), 3.0, 0.0);
    let mut log = Log::default();
    for _ in 0..6 {
        t.step(&mut log);
    }
    assert_eq!(log.hits_on(m), 2, "{log:?}");
}

#[test]
fn cyborg_attentionbeam_burns_a_long_line() {
    let mut t = Arena::new("attentionbeam");
    let far = t.foe(15.0, 0.0);
    t.cast(None, 15.0, 0.0);
    let log = t.run(0.9);
    assert!(log.hits_on(far) >= 2, "{log:?}");
}

#[test]
fn cyborg_gradientdescent_drops_nine() {
    let mut t = Arena::new("gradientdescent");
    let m = t.foe(8.0, 0.0);
    let log = t.cast_and_run(None, 8.0, 0.0, 1.5);
    assert_eq!(log.blasts, 9);
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn cyborg_tokenstorm_arcs_through_a_crowd() {
    let mut t = Arena::new("tokenstorm");
    let first = t.foe(5.0, 0.0);
    for k in 0..7 {
        t.foe(6.0 + k as f32, if k % 2 == 0 { 2.5 } else { -2.5 });
    }
    t.cast(Some(first), 5.0, 0.0);
    let log = t.run(1.6);
    assert!(log.monsters_hit() >= 7, "{log:?}");
}

#[test]
fn cyborg_firewall_shields_and_scorches() {
    let mut t = Arena::new("firewall");
    let m = t.foe(3.0, 0.0);
    let log = t.cast_and_run(None, 1.0, 0.0, 0.3);
    assert!(t.w.avatars().life[t.i()].barrier > 0.0);
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn cyborg_hallucination_confuses() {
    let mut t = Arena::new("hallucination");
    let m = t.foe(5.0, 0.0);
    t.cast(None, 1.0, 0.0);
    assert!(t.sees(m, "stun", 1.0));
    assert!(t.on(m, "vulnerable"));
}

#[test]
fn cyborg_phaseshift_jumps_far() {
    let mut t = Arena::new("phaseshift");
    let m = t.foe(13.0, 0.0);
    let log = t.cast_and_run(None, 13.0, 0.0, 0.6);
    assert!(t.moved() > 10.0, "moved {}", t.moved());
    assert!(log.blasts == 1 && log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn cyborg_droneswarm_lasers_pierce_anything_in_their_radius() {
    let mut t = Arena::new("droneswarm");
    // Not in a line: a laser's hit radius is the area's 14, and `pierce` 2 reaches three foes
    // in slot order.
    let first = [t.foe(8.0, 0.0), t.foe(-6.0, 3.0), t.foe(0.0, -7.0)];
    let fourth = t.foe(4.0, 4.0);
    let log = t.cast_and_run(None, 1.0, 0.0, 1.0);
    for m in first {
        assert!(log.hits_on(m) >= 5, "{log:?}");
    }
    assert_eq!(log.hits_on(fourth), 0, "{log:?}");
}

#[test]
fn cyborg_overclock_buffs() {
    let mut t = Arena::new("overclock");
    t.cast_and_run(None, 1.0, 0.0, 0.5);
    assert!(t.me("overclocked"));
    assert!(t.cooldown("overclock") > 10.0);
}

#[test]
fn cyborg_singularity_pulls_then_implodes() {
    let mut t = Arena::new("singularity");
    let m = t.foe(10.0, 5.0);
    t.cast(None, 10.0, 0.0);
    t.run(1.5);
    let p = t.w.monsters().pos[m.slot as usize];
    let off = sqrt(len2(p.x - (t.x + 10.0), p.z - t.z));
    assert!(off < 2.0, "pulled to {off}");
    let end = t.run(3.0);
    assert_eq!(end.blasts, 1, "{end:?}");
    assert!(t.w.skills().areas().is_empty());
}

#[test]
fn cyborg_scalinglaw_lands_one_huge_blast() {
    let mut t = Arena::new("scalinglaw");
    let group = [t.foe(10.0, 0.0), t.foe(16.0, 4.0), t.foe(6.0, -5.0)];
    t.cast(None, 12.0, 0.0);
    let early = t.run(1.1);
    assert_eq!(early.blasts, 0);
    let late = t.run(1.0);
    assert_eq!(late.blasts, 1);
    for m in group {
        assert!(late.hits_on(m) >= 1, "{late:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// Content variety: the second set of class skills (docs/content/variety.md)

/// A weapon basic: hits the foe in front, builds resource and leaves `status` when given.
fn basic_hits_and_builds(skill: &str, dx: f32, status: Option<&str>) {
    let mut t = Arena::new(skill);
    let m = t.foe(dx, 0.0);
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    t.cast(Some(m), dx, 0.0);
    let mut log = Log::default();
    let mut seen = status.is_none();
    for _ in 0..24 {
        t.step(&mut log);
        seen |= status.is_some_and(|s| t.on(m, s));
    }
    assert!(log.casts >= 1 && log.hits_on(m) >= 1, "{skill}: {log:?}");
    assert!(seen, "{skill} never left {status:?}");
    assert!(t.resource() > 0.0, "{skill} builds no resource");
}

/// Casts at nothing in particular and reports which of `statuses` each foe ever had.
fn cast_watching(t: &mut Arena, m: MonsterRef, dx: f32, statuses: &[&str]) -> (Log, Vec<bool>) {
    t.cast(Some(m), dx, 0.0);
    let mut log = Log::default();
    let mut seen = vec![false; statuses.len()];
    for _ in 0..60 {
        t.step(&mut log);
        for (k, s) in statuses.iter().enumerate() {
            seen[k] |= t.on(m, s);
        }
    }
    assert!(log.casts >= 1, "the skill was not cast: {log:?}");
    (log, seen)
}

#[test]
fn warden_strikes_pommel_fork_slows_with_the_third() {
    let mut t = Arena::with("strike", "strike:a");
    let m = t.foe(1.4, 0.0);
    t.send(ZoneCommandKind::Target {
        target: Some(m),
        pursue: true,
    });
    assert!(t.sees(m, "slow", 4.0));
}

#[test]
fn warden_cinderstroke_burns() {
    basic_hits_and_builds("cinderstroke", 1.4, Some("burn"));
}

#[test]
fn warden_reaping_collects_the_debt_in_its_arc() {
    let mut t = Arena::new("reaping");
    let front = [t.foe(2.0, 0.0), t.foe(2.0, 1.2)];
    let behind = t.foe(-2.0, 0.0);
    let log = t.cast_and_run(None, 2.0, 0.0, 0.5);
    for m in front {
        assert!(log.hits_on(m) >= 1, "{log:?}");
    }
    assert_eq!(log.hits_on(behind), 0);
    assert!(t.cooldown("reaping") > 3.0);
}

#[test]
fn warden_debt_cut_writes_two_and_builds_resolve() {
    let mut t = Arena::new("debt_cut");
    let m = t.foe(1.4, 0.0);
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    let log = t.cast_and_run(Some(m), 1.4, 0.0, 0.4);
    assert!(log.hits_on(m) >= 2, "{log:?}");
    assert!(t.owed(m) >= 2 && t.resource() > 0.0);
}

#[test]
fn warden_call_in_dashes_through_a_debtor() {
    let mut t = Arena::new("call_in");
    let m = t.foe(3.0, 0.2);
    let log = t.cast_and_run(None, 8.0, 0.0, 0.6);
    assert!(t.moved() > 5.0, "moved {}", t.moved());
    assert_eq!(log.hits_on(m), 1);
}

#[test]
fn warden_page_ripper_tears_a_long_cone() {
    let mut t = Arena::new("page_ripper");
    let cone = [t.foe(3.0, 0.0), t.foe(8.0, 0.5)];
    let aside = t.foe(0.0, 4.0);
    let log = t.cast_and_run(None, 8.0, 0.0, 0.6);
    for m in cone {
        assert!(log.hits_on(m) >= 1, "{log:?}");
    }
    assert_eq!(log.hits_on(aside), 0);
    assert!(t.cooldown("page_ripper") > 40.0);
}

#[test]
fn warden_take_fire_puts_out_the_lines_it_touches() {
    let mut t = Arena::new("pyreline");
    t.cast_and_run(None, 6.0, 0.0, 0.8);
    assert_eq!(t.w.placed(t.a).count(), 1);
    let mut sheet = t.w.avatars().sheet[t.i()];
    sheet.bar[1] = Some(skill_id("take_fire"));
    t.w.set_sheet(t.a, &sheet);
    t.cast_and_run(None, 6.0, 0.0, 0.6);
    assert_eq!(t.w.placed(t.a).count(), 0);
    assert!(t.moved() > 5.0, "moved {}", t.moved());
}

#[test]
fn warden_keep_door_braces_and_shoves() {
    let mut t = Arena::new("keep_door");
    let m = t.foe(1.4, 0.0);
    t.cast(Some(m), 1.4, 0.0);
    let early = t.run(1.2);
    assert_eq!(early.hits_on(m), 0, "it only holds: {early:?}");
    let late = t.run(2.0);
    assert!(late.hits_on(m) >= 1, "{late:?}");
    assert!(t.cooldown("keep_door") > 5.0);
}

#[test]
fn warden_pyreline_burns_a_line() {
    let mut t = Arena::new("pyreline");
    let line = [t.foe(2.0, 0.0), t.foe(4.0, 0.0), t.foe(6.0, 0.0)];
    let (log, seen) = cast_watching(&mut t, line[0], 2.0, &["burn"]);
    for m in line {
        assert!(log.hits_on(m) >= 2, "{log:?}");
    }
    assert!(seen[0]);
}

#[test]
fn warden_shieldwall_shields_and_stuns() {
    let mut t = Arena::new("shieldwall");
    let m = t.foe(2.0, 0.0);
    t.cast(None, 1.0, 0.0);
    assert!(t.sees(m, "stun", 1.0));
    assert!(t.w.avatars().life[t.i()].barrier > 0.0);
}

#[test]
fn warden_shieldwall_taunt_retargets_a_monster() {
    let mut t = Arena::new("shieldwall");
    let m = t.foe(2.4, 0.0);
    let b = t.friend(3.8, 0.0);
    t.w.apply(&[ZoneCommand {
        avatar: b,
        kind: ZoneCommandKind::Target {
            target: Some(m),
            pursue: true,
        },
    }]);
    t.run(3.0);
    assert_eq!(t.target_of(m), b, "the friend holds it first");
    t.w.apply(&[ZoneCommand {
        avatar: b,
        kind: ZoneCommandKind::Stop,
    }]);
    t.cast_and_run(None, 1.0, 0.0, 1.5);
    assert!(t.on(m, "taunted"));
    assert_eq!(t.target_of(m), t.a);
}

#[test]
fn warden_shieldwall_covers_the_party_and_holds_fast() {
    let mut t = Arena::with("shieldwall", "shieldwall:b");
    // The cast does not turn the caster: "behind" follows the way it already faces.
    let (s, fz) = sin_cos(t.w.avatars().mv[t.i()].yaw);
    let fx = -s;
    let behind = t.friend(-3.0 * fx, -3.0 * fz);
    let ahead = t.friend(3.0 * fx, 3.0 * fz);
    let stranger = t.friend(-4.0 * fx, -4.0 * fz);
    for a in [t.a, behind, ahead] {
        t.w.set_party(a, 5);
    }
    t.cast_and_run(None, 5.0, 0.0, 0.5);
    let barrier = |w: &ZoneWorld, a: u16| w.avatars().life[a as usize].barrier;
    let sheltered =
        |w: &ZoneWorld, a: u16| w.avatars().statuses[a as usize].has(status_id("sheltered"));
    assert!(barrier(&t.w, behind) > 0.0 && barrier(&t.w, ahead) > 0.0);
    assert_eq!(barrier(&t.w, stranger), 0.0, "not in the party");
    assert!(sheltered(&t.w, behind) && !sheltered(&t.w, ahead));
}

#[test]
fn warden_hauling_drags_its_foes_in() {
    let mut t = Arena::new("hauling");
    let m = t.foe(7.0, 1.0);
    let log = t.cast_and_run(None, 6.0, 0.0, 0.9);
    let p = t.w.monsters().pos[m.slot as usize];
    let off = sqrt(len2(p.x - t.x, p.z - t.z));
    assert!(off < 3.5, "dragged to {off}");
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn emberwright_cinderling_flies_and_burns() {
    basic_hits_and_builds("cinderling", 6.0, Some("burn"));
}

#[test]
fn emberwright_flamewreath_burns_and_raises_no_barrier() {
    let mut t = Arena::new("flamewreath");
    let m = t.foe(2.0, 0.0);
    t.cast(None, 1.0, 0.0);
    let mut log = Log::default();
    let (mut shielded, mut burnt) = (false, false);
    for _ in 0..12 {
        t.step(&mut log);
        shielded |= t.w.avatars().life[t.i()].barrier > 0.0;
        burnt |= t.on(m, "burn");
    }
    assert!(log.hits_on(m) >= 1 && !shielded && burnt, "{log:?}");
}

#[test]
fn emberwright_emberstep_leaps_and_leaves_fire() {
    let mut t = Arena::new("emberstep");
    let m = t.foe(7.0, 0.0);
    let log = t.cast_and_run(None, 7.0, 0.0, 0.5);
    assert!(t.moved() > 5.0, "moved {}", t.moved());
    assert!(log.hits_on(m) >= 1, "{log:?}");
    assert_eq!(t.w.skills().areas().len(), 1);
}

#[test]
fn emberwright_stormcall_strikes_ten_times() {
    let mut t = Arena::new("stormcall");
    // With no Heat held: each 20 would add a bolt.
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    let log = t.cast_and_run(None, 1.0, 0.0, 3.0);
    assert_eq!(log.blasts, 10, "{log:?}");
}

#[test]
fn emberwright_set_nib_pins_a_nib_that_stays_down() {
    let mut t = Arena::new("set_nib");
    t.cast_and_run(None, 3.0, 0.0, 0.5);
    assert_eq!(t.w.placed(t.a).count(), 1);
    t.run(3.0);
    assert_eq!(t.w.placed(t.a).count(), 1, "it lasts 14 s");
}

#[test]
fn emberwright_ruled_bolt_hits_a_foe_in_line() {
    let mut t = Arena::new("ruled_bolt");
    let m = t.foe(8.0, 0.0);
    let log = t.cast_and_run(None, 8.0, 0.0, 2.0);
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn emberwright_back_to_nib_dashes_only_to_a_nib() {
    let mut t = Arena::new("back_to_nib");
    let before = t.w.avatars().mv[t.i()].x;
    t.cast(None, 4.0, 0.0);
    t.run(1.0);
    assert!(
        (t.w.avatars().mv[t.i()].x - before).abs() < 0.5,
        "no nib, no dash"
    );
}

#[test]
fn emberwright_frost_rule_lays_a_line() {
    let mut t = Arena::new("frost_rule");
    t.cast(None, 4.0, 0.0);
    t.run(0.5);
    assert_eq!(t.w.placed(t.i() as u16).count(), 1);
}

#[test]
fn emberwright_hammer_tap_strikes_in_front() {
    let mut t = Arena::new("hammer_tap");
    let m = t.foe(1.5, 0.0);
    t.cast(None, 1.5, 0.0);
    let log = t.run(1.5);
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn emberwright_stormring_follows_and_strikes() {
    let mut t = Arena::new("stormring");
    let m = t.foe(2.0, 0.0);
    let log = t.cast_and_run(None, 1.0, 0.0, 2.0);
    assert!(log.hits_on(m) >= 3, "{log:?}");
    assert_eq!(t.w.skills().areas().len(), 1);
}

#[test]
fn strider_thornshot_poisons() {
    basic_hits_and_builds("thornshot", 6.0, Some("poison"));
}

#[test]
fn strider_venomburst_bursts_where_aimed_and_leaves_no_cloud() {
    let mut t = Arena::new("venomburst");
    let m = t.foe(8.0, 0.0);
    let log = t.cast_and_run(None, 8.0, 0.0, 1.0);
    assert!(log.hits_on(m) >= 1, "{log:?}");
    assert!(t.w.skills().areas().is_empty());
}

#[test]
fn strider_shadowfang_spreads_its_three_cuts_over_foes_that_are_not_open() {
    let mut t = Arena::new("shadowfang");
    let near = [t.foe(1.6, 0.0), t.foe(1.6, 0.8), t.foe(1.6, -0.8)];
    let log = t.cast_and_run(Some(near[0]), 1.6, 0.0, 0.5);
    let cuts: u32 = near.iter().map(|&m| log.hits_on(m)).sum();
    assert_eq!(cuts, 3, "{log:?}");
}

#[test]
fn strider_grapple_lands_past_its_foe() {
    let mut t = Arena::new("grapple");
    let m = t.foe(6.0, 0.0);
    let log = t.cast_and_run(Some(m), 6.0, 0.0, 0.9);
    assert!(log.hits_on(m) >= 1, "{log:?}");
    assert!(t.moved() > 6.5, "moved {}", t.moved());
}

#[test]
fn strider_caltrops_slow_what_walks_them() {
    let mut t = Arena::new("caltrops");
    t.cast_and_run(None, 6.0, 0.0, 0.4);
    // Dropped at the feet, wherever the cast was aimed.
    let m = t.foe(1.5, 0.0);
    assert!(t.sees(m, "slow", 1.5));
    assert_eq!(t.w.skills().areas().len(), 1);
}

#[test]
fn strider_nightfall_stuns_and_hides_its_caster() {
    let mut t = Arena::new("nightfall");
    let m = t.foe(4.0, 0.0);
    let (log, seen) = cast_watching(&mut t, m, 1.0, &["stun", "vulnerable"]);
    assert!(log.hits_on(m) >= 1 && seen[0] && seen[1], "{log:?}");
    assert!(t.me("haste"));
}

#[test]
fn cyborg_backprop_explodes() {
    let mut t = Arena::new("backprop");
    let m = t.foe(8.0, 0.0);
    let beside = t.foe(8.0, 1.4);
    let (log, seen) = cast_watching(&mut t, m, 8.0, &["burn"]);
    assert!(log.hits_on(m) >= 1 && log.hits_on(beside) >= 1, "{log:?}");
    assert!(seen[0]);
}

#[test]
fn cyborg_quantize_freezes_the_room() {
    let mut t = Arena::new("quantize");
    let m = t.foe(4.0, 0.0);
    t.cast(None, 1.0, 0.0);
    assert!(t.sees(m, "freeze", 1.0));
}

#[test]
fn cyborg_finetune_heals() {
    let mut t = Arena::new("finetune");
    t.w.set_vitals(t.a, 10.0, 1.0e9);
    t.cast_and_run(None, 1.0, 0.0, 3.5);
    let max = t.w.avatars().life[t.i()].max_hp;
    assert!(t.hp() > max * 0.25, "{}", t.hp());
}

#[test]
fn cyborg_rollout_runs_through() {
    let mut t = Arena::new("rollout");
    let m = t.foe(5.0, 0.0);
    let log = t.cast_and_run(None, 12.0, 0.0, 0.7);
    assert!(t.moved() > 9.0, "moved {}", t.moved());
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn cyborg_regularize_marks_a_crowd() {
    let mut t = Arena::new("regularize");
    let m = t.foe(8.0, 0.0);
    let near = t.foe(8.0, 5.0);
    t.cast(Some(m), 8.0, 0.0);
    assert!(t.sees(m, "marked", 1.0));
    assert!(t.on(near, "marked"));
}

#[test]
fn cyborg_benchmark_keeps_burning() {
    let mut t = Arena::new("benchmark");
    let m = t.foe(5.0, 0.0);
    let log = t.cast_and_run(None, 1.0, 0.0, 2.0);
    assert!(log.hits_on(m) >= 1, "{log:?}");
    assert_eq!(t.w.skills().areas().len(), 1);
}

#[test]
fn glossator_inkflick_flicks_a_drop() {
    basic_hits_and_builds("inkflick", 6.0, None);
}

#[test]
fn glossator_nibstroke_cuts_twice() {
    basic_hits_and_builds("nibstroke", 1.5, None);
    let mut t = Arena::new("nibstroke");
    let m = t.foe(1.5, 0.0);
    t.cast(Some(m), 1.5, 0.0);
    let mut log = Log::default();
    t.step(&mut log);
    t.send(ZoneCommandKind::Stop);
    let log = t.run(0.6);
    assert_eq!(log.hits_on(m), 2, "{log:?}");
}

#[test]
fn glossator_rubric_writes_red_and_builds_ink() {
    basic_hits_and_builds("rubric", 1.5, None);
}

#[test]
fn glossator_strikethrough_crosses_out_a_line() {
    let mut t = Arena::new("strikethrough");
    let line = [t.foe(3.0, 0.0), t.foe(5.5, 0.0), t.foe(8.0, 0.0)];
    let log = t.cast_and_run(Some(line[0]), 3.0, 0.0, 1.0);
    for m in line {
        assert!(log.hits_on(m) >= 1, "{log:?}");
    }
}

#[test]
fn glossator_blot_lands_and_spreads() {
    let mut t = Arena::new("blot");
    let m = t.foe(8.0, 0.0);
    let log = t.cast_and_run(None, 8.0, 0.0, 1.2);
    assert!(log.blasts == 1 && log.hits_on(m) >= 1, "{log:?}");
    assert_eq!(t.w.skills().areas().len(), 1);
}

#[test]
fn glossator_form_up_toggles_the_formation_and_its_cooldown_is_short() {
    let mut t = Arena::new("form_up");
    t.cast_and_run(None, 4.0, 0.0, 0.3);
    assert!(t.cooldown("form_up") > 0.0 && t.cooldown("form_up") <= 1.0);
}

#[test]
fn glossator_rub_out_erases_a_soldier_and_takes_its_cooldown() {
    let mut t = Arena::new("rub_out");
    t.cast_and_run(None, 0.0, 0.0, 0.8);
    assert!(t.cooldown("rub_out") > 0.0);
}

#[test]
fn glossator_redline_strikes_the_foe_it_is_aimed_at() {
    let mut t = Arena::new("redline");
    let first = t.foe(6.0, 0.0);
    let log = t.cast_and_run(Some(first), 6.0, 0.0, 1.5);
    assert!(log.hits_on(first) >= 1, "{log:?}");
}

#[test]
fn glossator_stet_rewind_restores_the_life_lost() {
    let mut t = Arena::new("stet");
    t.foe(1.2, 0.0);
    assert!(t.gets_hurt(8.0), "the foe never struck");
    let hurt = t.hp();
    // Stet takes 0.25 s to write: no second blow lands in that time.
    t.cast_and_run(None, 1.0, 0.0, 0.3);
    assert!(t.hp() > hurt, "{} after {hurt}", t.hp());
    assert_eq!(t.w.avatars().life[t.i()].barrier, 0.0);
    assert!(t.cooldown("stet") > 10.0);
}

#[test]
fn glossator_footnote_waits_for_a_reader() {
    let mut t = Arena::new("footnote");
    t.cast_and_run(None, 0.0, 0.0, 0.8);
    assert_eq!(t.w.skills().glyphs().len(), 1);
    let m = t.foe(0.8, 0.0);
    assert!(t.sees(m, "rooted", 1.5));
    assert!(t.w.skills().glyphs().is_empty());
}

#[test]
fn glossator_write_word_waits_to_be_read() {
    let mut t = Arena::new("write_word");
    let log = t.cast_and_run(None, 7.0, 0.0, 0.8);
    assert_eq!(log.blasts, 0);
    assert_eq!(t.w.skills().glyphs().len(), 1);
}

#[test]
fn glossator_word_mending_waits_to_be_read() {
    let mut t = Arena::new("word_mending");
    let log = t.cast_and_run(None, 7.0, 0.0, 0.8);
    assert_eq!(log.blasts, 0);
    assert_eq!(t.w.skills().glyphs().len(), 1);
}

#[test]
fn glossator_stet_other_shields_the_caster_when_alone() {
    let mut t = Arena::new("stet_other");
    t.cast_and_run(None, 0.0, 0.0, 0.5);
    assert!(t.w.avatars().life[t.i()].barrier > 0.0);
    assert!(t.cooldown("stet_other") > 12.0);
}

#[test]
fn glossator_read_aloud_needs_something_written() {
    let mut t = Arena::new("read_aloud");
    t.cast(None, 1.0, 0.0);
    assert_eq!(t.run(0.5).casts, 0);
    assert_eq!(t.cooldown("read_aloud"), 0.0);
}

#[test]
fn glossator_turnpage_slips_away() {
    let mut t = Arena::new("turnpage");
    t.cast_and_run(None, 7.0, 0.0, 0.5);
    assert!((t.moved() - 7.0).abs() < 0.3, "moved {}", t.moved());
}

#[test]
fn glossator_turnpage_trail_slows_foes() {
    let mut t = Arena::new("turnpage");
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    t.cast_and_run(None, 7.0, 0.0, 0.4);
    assert!(t.resource() >= 10.0, "{}", t.resource());
    assert!(t.w.skills().areas().len() >= 2);
    let m = t.foe(3.5, 0.0);
    assert!(t.sees(m, "slow", 1.0));
    t.run(3.5);
    assert!(t.w.skills().areas().is_empty());
}

#[test]
fn glossator_transpose_trades_places_with_a_foe() {
    let mut t = Arena::new("transpose");
    let m = t.foe(8.0, 0.0);
    let log = t.cast_and_run(None, 8.0, 0.0, 0.1);
    assert!(t.moved() > 7.0, "moved {}", t.moved());
    let p = t.w.monsters().pos[m.slot as usize];
    assert!(len2(p.x - t.x, p.z - t.z) < 4.0, "{} {}", p.x, p.z);
    assert!(log.hits.is_empty());
}

#[test]
fn glossator_circle_rings_the_foes_in_its_area() {
    let mut t = Arena::new("circle");
    let m = t.foe(9.0, 0.0);
    let near = t.foe(9.0, 2.0);
    let log = t.cast_and_run(Some(m), 9.0, 0.0, 1.0);
    assert!(log.hits_on(m) >= 1 && log.hits_on(near) >= 1, "{log:?}");
}

#[test]
fn glossator_palimpsest_writes_six_times() {
    let mut t = Arena::new("palimpsest");
    let log = t.cast_and_run(None, 1.0, 0.0, 3.0);
    assert_eq!(log.blasts, 6, "{log:?}");
}

#[test]
fn glossator_redpen_sweeps_the_foe_in_front() {
    let mut t = Arena::new("redpen");
    let m = t.foe(2.0, 0.0);
    let log = t.cast_and_run(Some(m), 2.0, 0.0, 1.0);
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn glossator_hand_back_dashes_past_and_writes() {
    let mut t = Arena::new("hand_back");
    let m = t.foe(1.5, 0.0);
    let log = t.cast_and_run(Some(m), 1.5, 0.0, 1.0);
    assert!(log.hits_on(m) >= 1 && t.resource() > 0.0, "{log:?}");
}

// The drafts (#189): sketch soldiers; `tests/sketch_soldiers.rs` has their rules.

impl Arena {
    /// The kinds of the live sketch soldiers of the avatar under test, sorted.
    fn soldiers(&self) -> Vec<rb_sim_content::ids::PetId> {
        use rb_sim_world::zone::systems::pets::POOL_PER_AVATAR;
        let mut kinds: Vec<_> = (0..POOL_PER_AVATAR)
            .filter_map(|i| {
                self.w
                    .pets()
                    .get(self.w.pets().owned_slot(self.i(), i))
                    .filter(|x| x.live() && x.soldier.is_some())
                    .map(|x| x.kind)
            })
            .collect();
        kinds.sort_by_key(|k| k.0);
        kinds
    }
}

#[test]
fn glossator_draft_sword_draws_a_swordsman() {
    let mut t = Arena::new("draft_sword");
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    assert_eq!(t.soldiers(), vec![pet_id("draftsword")]);
}

#[test]
fn glossator_draft_archer_draws_an_archer() {
    let mut t = Arena::new("draft_archer");
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    assert_eq!(t.soldiers(), vec![pet_id("draftbow")]);
}

#[test]
fn glossator_first_draft_draws_four_swordsmen_and_two_archers() {
    let mut t = Arena::new("first_draft");
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    let mut want = vec![pet_id("draftsword"); 4];
    want.extend([pet_id("draftbow"); 2]);
    assert_eq!(t.soldiers(), want);
}

// The Tamer (docs/content/variety.md): companions do the work, so most tests read the pool.

fn pet_id(key: &str) -> rb_sim_content::ids::PetId {
    rb_sim_content::ids::PetId(db().pets.find(key).unwrap() as u16)
}

impl Arena {
    /// Live companions of the avatar under test: `(pool slot, kind)`.
    fn pets(&self) -> Vec<(usize, rb_sim_content::ids::PetId)> {
        use rb_sim_world::zone::systems::pets::{PET_SLOTS, Pets};
        (0..PET_SLOTS)
            .map(|i| Pets::slot_of(self.i(), i))
            .filter_map(|p| {
                self.w
                    .pets()
                    .get(p)
                    .filter(|x| x.live())
                    .map(|x| (p, x.kind))
            })
            .collect()
    }

    /// Puts `kind` in the first roster entry: out at once, or fallen with `left` seconds to go.
    fn give_pet(&mut self, kind: &str, out: bool, left: f32) {
        let mut save = rb_sim_world::zone::systems::pets::PetSave::EMPTY;
        save.roster[0] = Some((pet_id(kind), if out { 1.0 } else { 0.0 }, left));
        self.w.set_pets(self.a, &save);
    }
}

#[test]
fn tamer_lash_cracks_a_foe_in_reach() {
    let mut t = Arena::new("lash");
    let m = t.foe(2.2, 0.0);
    let log = t.cast_and_run(Some(m), 2.2, 0.0, 0.6);
    assert_eq!(log.hits_on(m), 1, "{log:?}");
}

#[test]
fn tamer_sic_sends_the_companions_in_a_frenzy() {
    let mut t = Arena::new("sic");
    t.give_pet("blotmastiff", true, 0.0);
    let m = t.foe(6.0, 0.0);
    let log = t.cast_and_run(Some(m), 6.0, 0.0, 0.2);
    assert_eq!(log.hits_on(m), 0, "Sic itself does not hit");
    let rush = t.w.pet_owner(t.a).unwrap().rush;
    assert!(rush.haste > 0.0 && rush.left > 3.0, "{rush:?}");
    let later = t.run(3.0);
    assert!(later.hits_on(m) >= 1, "the hound bites: {later:?}");
}

#[test]
fn tamer_sketch_mastiff_draws_one_hound() {
    let mut t = Arena::new("sketch_mastiff");
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    assert_eq!(
        t.pets().iter().map(|p| p.1).collect::<Vec<_>>(),
        vec![pet_id("blotmastiff")]
    );
}

#[test]
fn tamer_sketch_finch_draws_a_finch() {
    let mut t = Arena::new("sketch_finch");
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    assert_eq!(
        t.pets().iter().map(|p| p.1).collect::<Vec<_>>(),
        vec![pet_id("quillfinch")]
    );
}

#[test]
fn tamer_heel_calls_the_companions_back_with_a_barrier() {
    let mut t = Arena::new("heel");
    t.give_pet("blotmastiff", true, 0.0);
    t.cast_and_run(None, 0.0, 2.0, 0.3);
    let (p, _) = t.pets()[0];
    assert!(t.w.pets().get(p).unwrap().barrier > 0.0);
    let order = t.w.pet_owner(t.a).unwrap().order;
    assert_ne!(order, rb_sim_world::zone::systems::pets::PetOrder::Attack);
}

#[test]
fn tamer_sketch_beetle_draws_a_beetle() {
    let mut t = Arena::new("sketch_beetle");
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    assert_eq!(
        t.pets().iter().map(|p| p.1).collect::<Vec<_>>(),
        vec![pet_id("hatchbeetle")]
    );
}

#[test]
fn tamer_redraw_brings_a_fallen_companion_back_at_once() {
    let mut t = Arena::new("redraw");
    t.give_pet("blotmastiff", false, 30.0);
    assert!(t.pets().is_empty());
    t.cast_and_run(None, 0.0, 2.0, 0.6);
    assert_eq!(t.pets().len(), 1);
}

#[test]
fn tamer_scamper_trades_places_with_a_companion() {
    let mut t = Arena::new("scamper");
    t.give_pet("blotmastiff", true, 0.0);
    // The hound steps out to its place beside the hero first.
    t.run(1.0);
    let (p, _) = t.pets()[0];
    let at = t.w.pets().get(p).map(|x| (x.x, x.z)).unwrap();
    t.cast_and_run(None, 5.0, 0.0, 0.05);
    let me = t.w.avatars().mv[t.i()];
    assert!(len2(me.x - at.0, me.z - at.1) < 0.1, "{} {}", me.x, me.z);
    assert!(t.moved() > 0.5, "moved {}", t.moved());
}

#[test]
fn tamer_sketch_moth_draws_a_moth() {
    let mut t = Arena::new("sketch_moth");
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    assert_eq!(
        t.pets().iter().map(|p| p.1).collect::<Vec<_>>(),
        vec![pet_id("smudgemoth")]
    );
}

#[test]
fn tamer_bold_strokes_boosts_every_companion() {
    let mut t = Arena::new("bold_strokes");
    t.give_pet("quillfinch", true, 0.0);
    t.cast_and_run(None, 0.0, 2.0, 0.5);
    let b = t.w.pet_owner(t.a).unwrap().boost;
    assert!(b.more >= 0.5 && b.left > 5.0, "{b:?}");
    assert!(t.resource() < 3.0, "it spends all the Rapport");
}

#[test]
fn tamer_whipcrack_cracks_a_foe_in_reach() {
    let mut t = Arena::new("whipcrack");
    let m = t.foe(2.2, 0.0);
    let log = t.cast_and_run(Some(m), 2.2, 0.0, 0.8);
    assert_eq!(log.hits_on(m), 1, "{log:?}");
}

#[test]
fn tamer_pounce_leaps_the_companions_onto_the_target() {
    let mut t = Arena::new("pounce");
    t.give_pet("blotmastiff", true, 0.0);
    t.run(1.0);
    let m = t.foe(8.0, 0.0);
    let log = t.cast_and_run(Some(m), 8.0, 0.0, 0.9);
    assert!(log.hits_on(m) >= 1, "{log:?}");
    let (p, _) = t.pets()[0];
    let at = t.w.pets().get(p).map(|x| (x.x, x.z)).unwrap();
    let foe = t.w.monsters().pos[m.slot as usize];
    assert!(len2(foe.x - at.0, foe.z - at.1) < 3.0, "{at:?}");
}

#[test]
fn tamer_bound_leaps_with_the_companions() {
    let mut t = Arena::new("bound");
    t.give_pet("blotmastiff", true, 0.0);
    t.run(1.0);
    t.cast_and_run(None, 7.0, 0.0, 0.7);
    assert!(t.moved() > 5.0, "moved {}", t.moved());
    let (p, _) = t.pets()[0];
    let at = t.w.pets().get(p).map(|x| (x.x, x.z)).unwrap();
    let me = t.w.avatars().mv[t.i()];
    assert!(len2(me.x - at.0, me.z - at.1) < 3.0, "{at:?}");
}

#[test]
fn tamer_crowded_margin_redraws_the_fallen_and_boosts_the_pack() {
    let mut t = Arena::new("crowded_margin");
    t.give_pet("hatchbeetle", false, 30.0);
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    assert_eq!(t.pets().len(), 1);
    assert!(t.w.pet_owner(t.a).unwrap().boost.more >= 0.5);
}

#[test]
fn tamer_great_sketch_boosts_the_first_companion_only() {
    let mut t = Arena::new("great_sketch");
    t.give_pet("blotmastiff", true, 0.0);
    t.cast_and_run(None, 0.0, 2.0, 0.8);
    let o = t.w.pet_owner(t.a).unwrap();
    assert!(o.solo.more >= 1.0, "{:?}", o.solo);
    assert_eq!(o.boost.more, 0.0);
}

impl Arena {
    /// Puts The Lead in bar slot 2 and hooks `m` with it.
    fn lead(&mut self, m: MonsterRef) {
        let mut sheet = self.w.avatars().sheet[self.i()];
        sheet.bar[2] = Some(skill_id("the_lead"));
        self.w.set_sheet(self.a, &sheet);
        let under = std::mem::replace(&mut self.slot, 2);
        let at = self.w.monsters().pos[usize::from(m.slot)];
        self.cast_and_run(Some(m), at.x - self.x, at.z - self.z, 0.4);
        self.slot = under;
        assert_eq!(self.lines(), 1, "the lead is laid");
    }

    fn lines(&self) -> usize {
        self.w.tethered(self.a).count()
    }
}

#[test]
fn tamer_fan_out_sends_the_pack_out() {
    use rb_sim_world::zone::systems::pets::orders::Stance;
    let mut t = Arena::new("fan_out");
    t.give_pet("blotmastiff", true, 0.0);
    t.cast_and_run(None, 0.0, 2.0, 0.6);
    assert_eq!(t.w.pet_squad(t.a).unwrap().stance, Stance::Fan);
}

#[test]
fn tamer_ram_runs_the_hound_down_a_lane() {
    let mut t = Arena::new("ram");
    t.give_pet("blotmastiff", true, 0.0);
    t.run(1.0);
    let m = t.foe(6.0, 0.0);
    let log = t.cast_and_run(Some(m), 6.0, 0.0, 1.2);
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn tamer_back_to_back_ties_the_hound_to_its_owner() {
    let mut t = Arena::new("back_to_back");
    t.give_pet("blotmastiff", true, 0.0);
    t.run(1.0);
    t.cast_and_run(None, 0.0, 2.0, 0.4);
    assert_eq!(t.lines(), 1);
}

#[test]
fn tamer_the_lead_hooks_a_foe_that_fights() {
    let mut t = Arena::new("the_lead");
    let m = t.foe(4.0, 0.0);
    t.run(0.5);
    t.cast_and_run(Some(m), 4.0, 0.0, 0.4);
    assert_eq!(t.lines(), 1);
}

#[test]
fn tamer_set_them_on_turns_the_held_foe_on_its_neighbour() {
    let mut t = Arena::new("set_them_on");
    let (m, _) = (t.foe(4.0, 0.0), t.foe(4.0, 1.5));
    t.run(0.5);
    t.lead(m);
    t.cast_and_run(Some(m), 4.0, 0.0, 0.5);
    assert!(t.on(m, "miraged"));
}

#[test]
fn tamer_reel_in_leaps_along_the_lead() {
    let mut t = Arena::new("reel_in");
    let m = t.foe(4.0, 0.0);
    t.run(0.5);
    t.lead(m);
    let log = t.cast_and_run(None, 4.0, 0.0, 0.8);
    assert!(log.hits_on(m) >= 1, "{log:?}");
}

#[test]
fn tamer_the_string_holds_several_foes() {
    let mut t = Arena::new("the_string");
    for dz in [-1.5, 0.0, 1.5] {
        t.foe(4.0, dz);
    }
    t.run(0.5);
    t.cast_and_run(None, 4.0, 0.0, 0.8);
    assert!(t.lines() >= 3, "{}", t.lines());
}

#[test]
fn strider_thread_through_dashes_past_its_foe() {
    let mut t = Arena::new("thread_through");
    let m = t.foe(2.0, 0.0);
    let log = t.cast_and_run(Some(m), 2.0, 0.0, 0.5);
    assert!(log.hits_on(m) >= 1, "{log:?}");
    assert!(t.moved() > 3.0, "moved {}", t.moved());
}

#[test]
fn strider_folded_arrow_goes_out_and_comes_back() {
    let mut t = Arena::new("folded_arrow");
    let m = t.foe(5.0, 0.0);
    let log = t.cast_and_run(None, 5.0, 0.0, 2.5);
    assert_eq!(log.hits_on(m), 2, "{log:?}");
}

#[test]
fn strider_run_wind_holds_its_caster() {
    let mut t = Arena::new("run_wind");
    t.cast_and_run(None, 0.0, 0.0, 0.4);
    assert!(t.me("runwind"));
}

#[test]
fn strider_trip_cord_runs_from_its_foe_to_the_feet() {
    let mut t = Arena::new("trip_cord");
    let m = t.foe(8.0, 0.0);
    t.cast_and_run(Some(m), 8.0, 0.0, 0.5);
    assert_eq!(t.w.placed(t.a).count(), 1);
}

#[test]
fn strider_dead_end_is_cast_on_its_own_and_cools_down() {
    let mut t = Arena::new("dead_end");
    t.cast_and_run(None, 0.0, 0.0, 0.6);
    assert!(t.cooldown("dead_end") > 40.0);
}

#[test]
fn every_class_skill_has_a_test_above() {
    let source = include_str!("skills.rs");
    for s in db().skills.rows() {
        let class = &db().classes.get(s.class.index()).unwrap().key;
        let name = format!("fn {class}_{}_", s.key);
        assert!(source.contains(&name), "no test starts `{name}`");
    }
}

// ---------------------------------------------------------------------------------------------
// Cast rules

#[test]
fn a_cooldown_blocks_a_second_cast() {
    let mut t = Arena::new("rally");
    t.cast_and_run(None, 1.0, 0.0, 1.0);
    t.cast(None, 1.0, 0.0);
    assert_eq!(t.run(1.0).casts, 0);
    t.run(18.0);
    t.cast(None, 1.0, 0.0);
    assert_eq!(t.run(0.2).casts, 1);
}

#[test]
fn a_cast_without_the_resource_is_refused() {
    let mut t = Arena::new("cleave");
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    t.cast(None, 2.0, 0.0);
    assert_eq!(t.run(0.5).casts, 0);
}

#[test]
fn an_unlearned_or_empty_slot_does_nothing() {
    let mut t = Arena::new("cleave");
    for slot in [4, 200] {
        t.slot = slot;
        t.cast(None, 2.0, 0.0);
        assert_eq!(t.run(0.3).casts, 0, "slot {slot}");
    }
}

#[test]
fn a_cast_during_a_wind_up_is_buffered() {
    let mut t = Arena::new("cleave");
    t.cast(None, 2.0, 0.0);
    t.w.tick();
    t.slot = 0;
    t.cast(None, 2.0, 0.0);
    let log = t.run(0.6);
    assert_eq!(log.casts, 1, "the buffered strike follows: {log:?}");
}

/// Cleave on target `m`, a second cleave pressed during its wind-up (buffered), then `then` on the next tick:
/// how many more cleaves follow.
fn buffered_cleave_after(then: impl Fn(MonsterRef, MonsterRef) -> ZoneCommandKind) -> u32 {
    let mut t = Arena::new("cleave");
    let m = t.foe(1.5, 0.0);
    let other = t.foe(-1.5, 0.0);
    t.send(ZoneCommandKind::Target {
        target: Some(m),
        pursue: false,
    });
    t.w.tick();
    t.cast(Some(m), 1.5, 0.0);
    t.w.tick();
    let cast = t.w.avatars().act[t.i()].cast.expect("cleave winds up");
    assert!(cast.t < cast.hit_at, "still winding up");
    t.cast(Some(m), 1.5, 0.0);
    t.w.tick();
    t.send(then(m, other));
    let cleave = u32::from(skill_id("cleave").0);
    let mut more = 0;
    for _ in 0..20 {
        t.w.tick();
        more += t
            .w
            .events()
            .iter()
            .filter(|e| e.kind == ZoneEventKind::SkillCast && e.actor == t.a && e.value == cleave)
            .count() as u32;
    }
    more
}

#[test]
fn clicking_the_same_target_keeps_a_buffered_cast() {
    let same = |m: MonsterRef, _| ZoneCommandKind::Target {
        target: Some(m),
        pursue: true,
    };
    assert_eq!(
        buffered_cleave_after(same),
        1,
        "the buffered cleave still follows"
    );
}

#[test]
fn a_new_target_or_a_stop_drops_a_buffered_cast() {
    let new = |_, o: MonsterRef| ZoneCommandKind::Target {
        target: Some(o),
        pursue: true,
    };
    assert_eq!(buffered_cleave_after(new), 0, "a new target");
    assert_eq!(
        buffered_cleave_after(|_, _| ZoneCommandKind::Stop),
        0,
        "a stop"
    );
    let none = |_, _| ZoneCommandKind::Target {
        target: None,
        pursue: false,
    };
    assert_eq!(buffered_cleave_after(none), 0, "no target");
}

#[test]
fn an_enemy_skill_out_of_reach_walks_in_first() {
    let mut t = Arena::new("chainlightning");
    let m = t.foe(15.0, 0.0);
    t.cast(Some(m), 15.0, 0.0);
    t.w.tick();
    assert!(
        t.w.events()
            .iter()
            .all(|e| e.kind != ZoneEventKind::SkillCast)
    );
    assert!(t.w.avatars().act[t.i()].pursue);
    let mut chain_cast = false;
    for _ in 0..60 {
        t.w.tick();
        chain_cast |= t.w.events().iter().any(|e| {
            e.kind == ZoneEventKind::SkillCast && e.value == u32::from(skill_id("chainlightning").0)
        });
    }
    assert!(chain_cast && t.moved() > 1.0);
}

#[test]
fn a_queued_skill_on_cooldown_gives_way_to_the_basic_attack() {
    let mut t = Arena::new("huntersmark");
    let near = t.foe(6.0, 0.0);
    t.cast_and_run(Some(near), 6.0, 0.0, 0.6);
    let far = t.foe(-20.0, 0.0);
    t.cast(Some(far), -20.0, 0.0);
    let log = t.run(5.0);
    assert!(log.hits_on(far) >= 1, "{log:?}");
}

#[test]
fn bad_commands_are_harmless() {
    let mut t = Arena::new("leap");
    t.send(ZoneCommandKind::Cast(CastRequest {
        slot: 1,
        target: Some(MonsterRef {
            slot: 9999,
            generation: 0,
        }),
        point: Some((f32::NAN, f32::INFINITY)),
    }));
    t.run(1.0);
    t.send(ZoneCommandKind::Cast(CastRequest {
        slot: 1,
        target: None,
        point: Some((3.0e30, -3.0e30)),
    }));
    t.send(ZoneCommandKind::Evade {
        dir_x: f32::NAN,
        dir_z: 1.0,
    });
    t.run(1.0);
    let mv = t.w.avatars().mv[t.i()];
    assert!(mv.x.is_finite() && mv.z.is_finite());
}

// ---------------------------------------------------------------------------------------------
// Evade and tonics

#[test]
fn evade_dashes_with_invulnerability_and_a_cooldown() {
    let mut t = Arena::new("cleave");
    let evade = ZoneCommandKind::Evade {
        dir_x: 1.0,
        dir_z: 0.0,
    };
    t.send(evade);
    t.w.tick();
    assert!(t.w.avatars().life[t.i()].invuln > 0.2);
    let log = t.run(0.4);
    assert!((t.moved() - 4.2).abs() < 0.2, "moved {}", t.moved());
    assert_eq!(log.evades, 0, "the event was on the first tick");
    t.send(evade);
    assert_eq!(t.run(1.0).evades, 0, "on cooldown");
    t.run(3.0);
    t.send(evade);
    assert_eq!(t.run(0.1).evades, 1);
}

/// Ticks until the next evade starts (the tick itself counted), up to 200.
fn ticks_to_evade(t: &mut Arena, mut each: impl FnMut(&mut Arena, u32)) -> u32 {
    for k in 1..=200 {
        each(t, k);
        t.w.tick();
        if t.w.events().iter().any(|e| e.kind == ZoneEventKind::Evade) {
            return k;
        }
    }
    panic!("no evade in 200 ticks");
}

#[test]
fn an_early_evade_is_taken_and_paid_for() {
    let mut t = Arena::new("cleave");
    let evade = ZoneCommandKind::Evade {
        dir_x: 1.0,
        dir_z: 0.0,
    };
    let mut total = 0;
    ticks_to_evade(&mut t, |t, _| t.send(evade));
    // Pressed every tick: each starts the grace (3 ticks) early and owes it to the next one, so
    // ten cooldowns of 80 ticks stay ten cooldowns.
    for _ in 0..10 {
        total += ticks_to_evade(&mut t, |t, _| t.send(evade));
    }
    assert_eq!(total, 10 * 80 - 3);
}

#[test]
fn an_evade_pressed_shortly_before_it_may_start_waits() {
    let mut t = Arena::new("cleave");
    let evade = ZoneCommandKind::Evade {
        dir_x: 1.0,
        dir_z: 0.0,
    };
    ticks_to_evade(&mut t, |t, _| t.send(evade));
    // 8 ticks early: 3 of grace and 5 of waiting. 9 is too early, and the press is lost.
    let press_at = |at: u32| {
        move |t: &mut Arena, k: u32| {
            if k == at {
                t.send(evade)
            }
        }
    };
    assert_eq!(ticks_to_evade(&mut t, press_at(72)), 77);
    // It owes 3 ticks, and the next one may start 3 early: 80 ticks apart.
    t.send(evade);
    assert_eq!(t.run(79.0 / 20.0).evades, 0, "long before it");
    t.send(evade);
    assert_eq!(t.run(0.1).evades, 1);
}

#[test]
fn evade_cancels_the_cast_in_progress() {
    let mut t = Arena::new("cleave");
    let m = t.foe(2.0, 0.0);
    t.cast(Some(m), 2.0, 0.0);
    t.w.tick();
    t.send(ZoneCommandKind::Stop);
    t.send(ZoneCommandKind::Evade {
        dir_x: -1.0,
        dir_z: 0.0,
    });
    assert!(t.run(0.6).hits.is_empty());
}

#[test]
fn the_healing_tonic_heals_and_runs_out() {
    let mut t = Arena::new("cleave");
    let full = t.w.potions(t.a);
    assert!(full >= 4);
    t.w.set_vitals(t.a, 5.0, 0.0);
    t.send(ZoneCommandKind::Tonic(Tonic::Healing));
    t.w.tick();
    let max = t.w.avatars().life[t.i()].max_hp;
    assert!(t.hp() >= 5.0 + max * 0.3, "{}", t.hp());
    assert!(t.me("mending"));
    assert_eq!(t.w.potions(t.a), full - 1);

    t.w.set_vitals(t.a, 5.0, 0.0);
    t.send(ZoneCommandKind::Tonic(Tonic::Healing));
    assert_eq!(t.run(0.5).tonics, 0, "still on its cooldown");
    t.run(1.0);
    t.w.set_potions(t.a, 0, 0);
    t.send(ZoneCommandKind::Tonic(Tonic::Healing));
    assert_eq!(t.run(0.2).tonics, 0, "none left");
    assert!(t.w.add_potion(t.a));
    assert_eq!(t.w.potions(t.a), 1);
}

#[test]
fn the_resource_tonic_restores_the_resource() {
    let mut t = Arena::new("cleave");
    let full = t.w.potions(t.a);
    t.send(ZoneCommandKind::Tonic(Tonic::Resource));
    assert_eq!(t.run(0.1).tonics, 0, "already full");
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    t.send(ZoneCommandKind::Tonic(Tonic::Resource));
    assert_eq!(t.run(0.1).tonics, 1);
    assert!(t.resource() > 30.0);
    assert_eq!(t.w.potions(t.a), full - 1);
}

#[test]
fn a_better_tonic_tier_heals_more() {
    let healed = |tier: u8| {
        let mut t = Arena::new("cleave");
        t.w.set_potions(t.a, 1, tier);
        t.w.set_vitals(t.a, 1.0, 0.0);
        t.send(ZoneCommandKind::Tonic(Tonic::Healing));
        t.w.tick();
        t.hp()
    };
    assert!(healed(2) > healed(0));
}

/// Hit points the healing tonic gives at `tier`: (instant after one tick, total after the mend), each measured
/// against the same arena left alone, so life regen cancels out.
fn tonic_heal(tier: u8) -> (f32, f32, f32) {
    let start = |drink: bool| {
        let mut t = Arena::new("cleave");
        t.w.set_potions(t.a, 1, tier);
        t.w.set_vitals(t.a, 1.0, 0.0);
        if drink {
            t.send(ZoneCommandKind::Tonic(Tonic::Healing));
        }
        t
    };
    let (mut with, mut without) = (start(true), start(false));
    with.w.tick();
    without.w.tick();
    let instant = with.hp() - without.hp();
    with.run(TONIC_MEND_SECONDS + 0.5);
    without.run(TONIC_MEND_SECONDS + 0.5);
    let total = with.hp() - without.hp();
    let unit =
        with.w.avatars().life[with.i()].max_hp * with.w.avatars().build[with.i()].derived.healing;
    (
        instant / unit,
        total / unit,
        TONIC_MEND / TONIC_MEND_SECONDS * 0.1,
    )
}

#[test]
fn the_healing_tonic_heals_a_third_at_once_and_half_in_all() {
    // Tier 0: 35 % at once (plus at most one mend tick), 50 % once the mend has run.
    let (instant, total, tick) = tonic_heal(0);
    assert!(
        instant >= TONIC_HEAL - 1e-3 && instant <= TONIC_HEAL + tick + 1e-3,
        "{instant}"
    );
    assert!((total - (TONIC_HEAL + TONIC_MEND)).abs() < 0.01, "{total}");
    assert!((total - 0.50).abs() < 0.01, "{total}");
}

#[test]
fn the_top_tonic_tier_heals_seventy_percent() {
    // Tier 4 is x1.4: 49 % at once, 70 % in all.
    let (instant, total, tick) = tonic_heal(4);
    let mul = 1.0 + 4.0 * TONIC_TIER_STEP;
    assert!(
        instant >= TONIC_HEAL * mul - 1e-3 && instant <= (TONIC_HEAL + tick) * mul + 1e-3,
        "{instant}"
    );
    assert!((total - 0.70).abs() < 0.01, "{total}");
}

#[test]
fn the_resource_tonic_gives_half_the_resource() {
    let mut t = Arena::new("cleave");
    let max = t.w.avatars().build[t.i()].derived.max_resource as f32;
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    t.send(ZoneCommandKind::Tonic(Tonic::Resource));
    t.w.tick();
    let got = t.resource() / max;
    assert!((TONIC_RESOURCE - 0.50).abs() < 1e-6);
    // One tick of resource regen (or decay, for a rage class) either way.
    assert!((0.49..=0.55).contains(&got), "{got}");
}

#[test]
fn a_second_tonic_waits_two_seconds() {
    assert!((TONIC_COOLDOWN - 2.0).abs() < 1e-6);
    let mut t = Arena::new("cleave");
    t.w.set_potions(t.a, 4, 0);
    t.w.set_vitals(t.a, 1.0, 0.0);
    t.send(ZoneCommandKind::Tonic(Tonic::Healing));
    assert_eq!(t.run(0.05).tonics, 1);
    t.run(1.8);
    t.w.set_vitals(t.a, 1.0, 0.0);
    t.send(ZoneCommandKind::Tonic(Tonic::Healing));
    assert_eq!(
        t.run(0.05).tonics,
        0,
        "1.85 s after the first: still on its cooldown"
    );
    assert_eq!(t.w.potions(t.a), 3);
    t.run(0.2);
    t.w.set_vitals(t.a, 1.0, 0.0);
    t.send(ZoneCommandKind::Tonic(Tonic::Healing));
    assert_eq!(t.run(0.05).tonics, 1, "after 2 s it drinks");
    assert_eq!(t.w.potions(t.a), 2);
}

// ---------------------------------------------------------------------------------------------
// Triggers and cast bonuses

/// The `flags` of the `SkillCast` of one cast: the fork, and the delay in 10 ms steps.
fn cast_flags(mut t: Arena) -> (u8, u8) {
    t.foe(1.0, 0.0);
    t.cast(None, 1.0, 0.0);
    for _ in 0..20 {
        t.w.tick();
        let cast =
            t.w.events()
                .iter()
                .find(|e| e.kind == ZoneEventKind::SkillCast);
        if let Some(e) = cast {
            return (e.flags & 3, e.flags >> 2);
        }
    }
    panic!("the skill was not cast");
}

#[test]
fn a_skill_cast_event_carries_the_fork_and_the_hit_delay() {
    let (fork, delay) = cast_flags(Arena::new("charge"));
    assert_eq!((fork, delay), (0, 0), "a dash fires at once");
    assert_eq!(cast_flags(Arena::with("charge", "charge:a")).0, 1);
    assert_eq!(cast_flags(Arena::with("charge", "charge:b")).0, 2);
    let (fork, delay) = cast_flags(Arena::new("rally"));
    assert_eq!(fork, 0);
    assert!(delay > 0, "a buff lands after its wind-up");
}

#[test]
fn a_cast_trigger_of_an_upgrade_runs() {
    // Last Stand's second upgrade fills the resource on cast.
    let mut t = Arena::with("laststand", "laststand:b");
    t.w.set_vitals(t.a, 1.0e9, 0.0);
    t.cast(None, 1.0, 0.0);
    t.w.tick();
    assert!(t.resource() > 90.0, "{}", t.resource());
}

#[test]
fn leaving_takes_the_missiles_and_areas_away() {
    let mut t = Arena::new("rainofarrows");
    t.foe(5.0, 0.0);
    t.cast_and_run(None, 5.0, 0.0, 1.0);
    assert_eq!(t.w.skills().areas().len(), 1);
    t.w.leave(t.a);
    assert!(t.w.skills().areas().is_empty());
    assert_eq!(t.w.skills().pending_len(), 0);
    t.run(1.0);
}

// ---------------------------------------------------------------------------------------------
// Determinism and allocation

/// Sixteen avatars across the classes in a ring of monsters, each casting down its bar,
/// evading and drinking. `loadout` picks which of each class's skills they carry.
fn brawl(seed: u64, loadout: usize) -> ZoneWorld {
    let (x, z) = open_ground();
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(seed), db(), terrain().clone()).unwrap();
    let skills = db().skills.rows();
    for i in 0..16usize {
        let class = ClassId((i % db().classes.len()) as u16);
        let own: Vec<SkillId> = (0..skills.len())
            .filter(|&s| skills[s].class == class)
            .map(|s| SkillId(s as u16))
            .collect();
        let (mut sheet, _) = sheet_for(&skills[own[0].index()].key);
        // Avatars of the same class carry different skills, and so does each loadout. A class
        // may have only one fully trained avatar, so the blocks of consecutive loadouts adjoin.
        let group = i / db().classes.len() + loadout;
        for slot in 1..BAR_SIZE {
            sheet.bar[slot] = Some(own[(slot + group * (BAR_SIZE - 1)) % own.len()]);
        }
        // Read Aloud is refused with nothing written: a writer takes the basic's slot.
        if sheet.bar.contains(&Some(skill_id("read_aloud"))) {
            sheet.bar[0] = Some(skill_id("write_word"));
        }
        // Back to the Nib dashes to a rod in reach, so its avatar also sets one (in slot 0).
        if sheet.bar.contains(&Some(skill_id("back_to_nib"))) {
            sheet.bar[0] = Some(skill_id("set_nib"));
        }
        // Reel In leaps along a lead, so its avatar also throws one.
        if sheet.bar.contains(&Some(skill_id("reel_in"))) {
            sheet.bar[0] = Some(skill_id("the_lead"));
        }
        // The second half of the avatars has every enhancement, upgrade and passive.
        if i >= 8 {
            let tree = build_tree(db(), class);
            sheet.tree = TreeAllocation::maxed(&tree);
            // A maxed tree learns one ultimate; the bar may carry another.
            for id in sheet.bar.into_iter().flatten() {
                let key = &skills[id.index()].key;
                sheet.tree.set_by_key(db(), &tree, key, 1);
            }
        }
        let (s, c) = sin_cos(i as f32 * 0.4);
        let a = w.join_avatar(&sheet, x + c * 3.0, z + s * 3.0).unwrap();
        w.set_sheet(a, &sheet);
    }
    spawn_wave(&mut w);
    w
}

fn spawn_wave(w: &mut ZoneWorld) {
    let (x, z) = open_ground();
    let id = MonsterId(db().monsters.find("cragling").unwrap() as u16);
    for k in 0..24 {
        let (s, c) = sin_cos(k as f32 * 0.2618);
        let r = 5.0 + (k % 3) as f32 * 2.0;
        w.spawn_monster(id, MonsterRank::Normal, 30, x + c * r, z + s * r);
    }
}

/// One tick of commands for every living avatar, without allocating.
fn drive(w: &mut ZoneWorld, t: u32) {
    if t.is_multiple_of(100) && w.monster_count() < 30 {
        spawn_wave(w);
    }
    for a in 0..16u16 {
        let i = usize::from(a);
        if w.avatars().life[i].dead {
            continue;
        }
        let max = w.avatars().life[i].max_hp;
        if t.is_multiple_of(40) {
            w.set_vitals(a, max * 0.8, 1.0e9);
            w.set_potions(a, 4, 0);
        }
        let phase = t + u32::from(a) * 7;
        let mut target = None;
        for m in 0..w.monsters().used.len() {
            if let Some(r) = w.monster_ref(m as u16) {
                target = Some(r);
                if m % 16 == i {
                    break;
                }
            }
        }
        let kind = match phase % 61 {
            0 => ZoneCommandKind::Evade {
                dir_x: 0.0,
                dir_z: 0.0,
            },
            1 => ZoneCommandKind::Tonic(Tonic::Healing),
            2 => ZoneCommandKind::Tonic(Tonic::Resource),
            3 => ZoneCommandKind::Target {
                target,
                pursue: true,
            },
            p if p % 9 == 4 => ZoneCommandKind::Cast(CastRequest {
                slot: ((phase / 9) % BAR_SIZE as u32) as u8,
                target,
                point: None,
            }),
            _ => continue,
        };
        w.apply(&[ZoneCommand { avatar: a, kind }]);
    }
}

#[test]
fn the_brawl_is_deterministic() {
    let (mut a, mut b) = (brawl(5, 0), brawl(5, 0));
    for t in 0..600 {
        drive(&mut a, t);
        drive(&mut b, t);
        a.tick();
        b.tick();
        assert_eq!(a.state_hash(), b.state_hash(), "tick {t}");
    }
}

#[test]
fn casting_every_skill_does_not_allocate() {
    let mut cast = vec![false; db().skills.len()];
    let (mut shots, mut areas, mut blasts, mut pending) = (0, 0, 0, 0);
    // Six adjoining blocks of `BAR_SIZE - 1` cover the longest skill list (the Emberwright's 23).
    for loadout in 0..6 {
        let mut w = brawl(9, loadout);
        let info = measure(|| {
            for t in 0..2400 {
                drive(&mut w, t);
                w.tick();
                for e in w.events() {
                    if e.kind == ZoneEventKind::SkillCast {
                        cast[e.value as usize] = true;
                    }
                }
                shots = shots.max(w.skills().shots().len());
                areas = areas.max(w.skills().areas().len());
                blasts = blasts.max(w.skills().blasts().len());
                pending = pending.max(w.skills().pending_len());
            }
        });
        assert_eq!(info.count_total, 0, "loadout {loadout} allocated: {info:?}");
    }
    let missed: Vec<&str> = (0..cast.len())
        .filter(|&s| !cast[s])
        .map(|s| db().skills.rows()[s].key.as_str())
        .collect();
    assert!(missed.is_empty(), "never cast in a brawl: {missed:?}");
    assert!(shots > 0 && areas > 0 && blasts > 0 && pending > 0);
}
