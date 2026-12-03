//! The tamer's companions (`docs/content/variety.md`): summoning, following, attacking the
//! owner's target, tanking, falling and coming back, the leash, the save across a zone transfer,
//! PK modes, duels and safe areas, determinism, zero allocation, the duel balance numbers, and
//! the Tamer aspects (#203): cleave, pierce, burst and shield.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use allocation_counter::measure;
use rb_sim_content::common::{MonsterRank, SkillCategory};
use rb_sim_content::ids::{AspectId, ClassId, MonsterId, PetId, SkillId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::{len2, sqrt};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::EquipSlot;
use rb_sim_world::rpg::items::{ROLL_MAX, RolledAspect};
use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::pets::{PET_SLOTS, PetOrder, PetSave, Pets};
use rb_sim_world::zone::systems::pvp::{self, DuelPhase, PkMode, PvpOp, PvpRestore};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, DungeonTheme, ZONE_SIZE, ZoneTerrain};
use rb_sim_world::zone::{
    CastRequest, InputFrame, MonsterRef, NONE, ZoneCommand, ZoneCommandKind, ZoneConfig,
    ZoneEventKind, ZoneWorld, event_flags,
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

/// Open country (no town in reach).
static OW_1_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));
/// The town zone (a safe ring).
static OW_0_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0));
static CRYPT: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_dungeon(77, DungeonTheme::from_u8(0)));

fn db() -> &'static ContentDb {
    &CONTENT.db
}

fn class(key: &str) -> ClassId {
    ClassId(db().classes.find(key).unwrap() as u16)
}

fn skill(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

fn pet(key: &str) -> PetId {
    PetId(db().pets.find(key).unwrap() as u16)
}

fn monster(key: &str) -> MonsterId {
    MonsterId(db().monsters.find(key).unwrap() as u16)
}

/// The tamer's bar: lash, then these skills in slots 1.. .
const TAMER_BAR: [&str; 5] = ["sketch_mastiff", "sketch_finch", "sic", "heel", "redraw"];

/// A tamer of `level` with every tamer skill learned (two companion slots) and, with
/// `full_page`, a third (`full_page` passive).
fn tamer(level: u8, full_page: bool) -> CharacterSheet {
    let c = class("tamer");
    let mut rng = Pcg32::new(11, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), c, &mut rng, &mut uid);
    s.level = level;
    let tree = build_tree(db(), c);
    s.tree = TreeAllocation::new();
    for k in db().skills.rows().iter().filter(|k| k.class == c) {
        assert!(s.tree.set_by_key(db(), &tree, &k.key, 1), "{}", k.key);
    }
    if full_page {
        assert!(s.tree.set_by_key(db(), &tree, "full_page", 1));
    }
    s.bar = [None; BAR_SIZE];
    s.bar[0] = Some(skill("lash"));
    for (i, k) in TAMER_BAR.iter().enumerate() {
        s.bar[i + 1] = Some(skill(k));
    }
    s
}

/// Joins with the tree and the bar of `s` as they are: every Tamer skill learned, which no choice
/// of a branch would leave.
fn join(w: &mut ZoneWorld, s: &CharacterSheet, x: f32, z: f32) -> u16 {
    let a = w.join_avatar(s, x, z).unwrap();
    w.set_sheet(a, s);
    a
}

fn warden(level: u8) -> CharacterSheet {
    let mut rng = Pcg32::new(12, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), class("warden"), &mut rng, &mut uid);
    s.level = level;
    s
}

fn world_on(t: &ZoneTerrain, seed: u64) -> ZoneWorld {
    let mut w = ZoneWorld::new(
        ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(seed)
        },
        db(),
        t.clone(),
    )
    .unwrap();
    w.set_clock(1_800_000_000_000);
    w
}

/// A walkable point of ow:1:0 with open ground around it, far from every site.
fn open_ground(t: &ZoneTerrain) -> (f32, f32) {
    let cx = ZONE_SIZE as f32;
    for i in -50..=50 {
        for j in -50..=50 {
            let (x, z) = (cx + i as f32 * 8.0, j as f32 * 8.0);
            let clear = (-6..=6).all(|dx| {
                (-6..=6).all(|dz| t.is_walkable(x + dx as f32 * 2.0, z + dz as f32 * 2.0))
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

fn town(t: &ZoneTerrain) -> (f32, f32) {
    for s in t.sites() {
        if s.safe > 4.0 && t.is_walkable(s.x + 1.0, s.z) && t.is_walkable(s.x + 3.0, s.z) {
            return (s.x + 1.0, s.z);
        }
    }
    panic!("no town");
}

fn cmd(w: &mut ZoneWorld, a: u16, kind: ZoneCommandKind) {
    w.apply(&[ZoneCommand { avatar: a, kind }]);
}

fn cast(
    w: &mut ZoneWorld,
    a: u16,
    slot: u8,
    target: Option<MonsterRef>,
    point: Option<(f32, f32)>,
) {
    cmd(
        w,
        a,
        ZoneCommandKind::Cast(CastRequest {
            slot,
            target,
            point,
        }),
    );
}

fn ticks(w: &mut ZoneWorld, n: u32) {
    for _ in 0..n {
        w.tick();
    }
}

/// Ticks until `f` holds (at most `n` ticks); true when it did.
fn until(w: &mut ZoneWorld, n: u32, mut f: impl FnMut(&ZoneWorld) -> bool) -> bool {
    for _ in 0..n {
        w.tick();
        if f(w) {
            return true;
        }
    }
    false
}

/// Live companions of avatar `a`: `(pool slot, kind, x, z, hp)`.
fn live(w: &ZoneWorld, a: u16) -> Vec<(usize, PetId, f32, f32, f32)> {
    (0..PET_SLOTS)
        .map(|i| Pets::slot_of(a as usize, i))
        .filter_map(|p| {
            w.pets()
                .get(p)
                .filter(|x| x.live())
                .map(|x| (p, x.kind, x.x, x.z, x.hp))
        })
        .collect()
}

fn dist_to_owner(w: &ZoneWorld, a: u16, p: usize) -> f32 {
    let x = w.pets().get(p).unwrap();
    let v = &w.avatars().mv[a as usize];
    sqrt(len2(x.x - v.x, x.z - v.z))
}

fn walk(w: &mut ZoneWorld, a: u16, dx: f32, dz: f32) {
    cmd(
        w,
        a,
        ZoneCommandKind::Input(InputFrame {
            move_x: dx,
            move_z: dz,
            ..InputFrame::default()
        }),
    );
}

fn set_mode(w: &mut ZoneWorld, a: u16, mode: PkMode) {
    w.set_pvp(
        a,
        &PvpRestore {
            mode: mode as u8,
            key: u64::from(a) + 100,
            guild: 0,
            guild_house: NONE,
            ..PvpRestore::default()
        },
    );
}

/// Damage avatar `b` took from avatar `a` this tick.
fn pvp_damage(w: &ZoneWorld, a: u16, b: u16) -> u32 {
    w.events()
        .iter()
        .filter(|e| {
            e.kind == ZoneEventKind::Damage
                && e.actor == a
                && e.other == b
                && e.flags & event_flags::FROM_AVATAR != 0
        })
        .map(|e| e.value)
        .sum()
}

// ---------------------------------------------------------------------------------------------
// Summoning, following, the leash

#[test]
fn a_summon_skill_sketches_a_companion_that_follows() {
    let mut w = world_on(&OW_1_0, 1);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    w.tick();
    assert_eq!(w.pet_slots(a), 2);
    assert!(live(&w, a).is_empty());
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    let pets = live(&w, a);
    assert_eq!(pets.len(), 1);
    assert_eq!(pets[0].1, pet("blotmastiff"));
    // A second Sketch: Blot Mastiff re-sketches the same one (its cap is 1).
    ticks(&mut w, 40);
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    assert_eq!(live(&w, a).len(), 1);
    // The owner walks east for 4 seconds; the hound keeps up.
    let p = live(&w, a)[0].0;
    for _ in 0..80 {
        walk(&mut w, a, 1.0, 0.0);
        w.tick();
    }
    walk(&mut w, a, 0.0, 0.0);
    ticks(&mut w, 30);
    let moved = w.avatars().mv[a as usize].x - x;
    assert!(moved > 10.0, "the owner walked {moved}");
    assert!(dist_to_owner(&w, a, p) < 4.0, "{}", dist_to_owner(&w, a, p));
}

#[test]
fn slots_cap_the_roster_and_finches_fill_three() {
    let mut w = world_on(&OW_1_0, 2);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    w.tick();
    assert_eq!(w.pet_slots(a), 2);
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    cast(&mut w, a, 2, None, None);
    ticks(&mut w, 30);
    let kinds: Vec<PetId> = live(&w, a).iter().map(|p| p.1).collect();
    assert_eq!(kinds, vec![pet("blotmastiff"), pet("quillfinch")]);
    // Two more finches: the roster is full, so the oldest other kind (the hound) gives way.
    cast(&mut w, a, 2, None, None);
    ticks(&mut w, 30);
    let kinds: Vec<PetId> = live(&w, a).iter().map(|p| p.1).collect();
    assert_eq!(kinds, vec![pet("quillfinch"), pet("quillfinch")]);
}

/// A level-1 tamer (no points spent) has two slots and keeps a hound and a finch out (#200).
#[test]
fn a_level_one_tamer_keeps_two_companions_out() {
    let mut w = world_on(&OW_1_0, 21);
    let (x, z) = open_ground(&OW_1_0);
    let c = class("tamer");
    let mut rng = Pcg32::new(21, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), c, &mut rng, &mut uid);
    let tree = build_tree(db(), c);
    assert!(s.tree.set_by_key(db(), &tree, "sketch_finch", 1));
    s.bar[1] = Some(skill("sketch_mastiff"));
    s.bar[2] = Some(skill("sketch_finch"));
    assert_eq!(s.level, 1);
    let a = join(&mut w, &s, x, z);
    w.tick();
    assert_eq!(w.pet_slots(a), 2);
    w.set_vitals(a, w.avatars().life[a as usize].max_hp, 100.0);
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    w.set_vitals(a, w.avatars().life[a as usize].max_hp, 100.0);
    cast(&mut w, a, 2, None, None);
    ticks(&mut w, 30);
    let kinds: Vec<PetId> = live(&w, a).iter().map(|p| p.1).collect();
    assert_eq!(kinds, vec![pet("blotmastiff"), pet("quillfinch")]);
    ticks(&mut w, 200);
    assert_eq!(live(&w, a).len(), 2, "both stay out");
}

/// Full Page (a core passive now) opens the third slot; Pack Leader and Crowded Page on top of
/// it add nothing: the cap stays three.
#[test]
fn full_page_opens_the_third_slot_and_the_cap_stays_three() {
    let mut w = world_on(&OW_1_0, 22);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, true), x, z);
    let mut all = tamer(30, true);
    let tree = build_tree(db(), class("tamer"));
    assert!(all.tree.set_by_key(db(), &tree, "pack_leader", 1));
    let crowded = db().mastery_nodes.find("crowded_page").unwrap();
    all.mastery
        .set_rank(rb_sim_content::ids::MasteryNodeId(crowded as u16), 1);
    let b = join(&mut w, &all, x + 3.0, z);
    w.tick();
    assert_eq!(w.pet_slots(a), 3);
    assert_eq!(w.pet_slots(b), 3);
    let core = db()
        .passives
        .rows()
        .iter()
        .find(|p| p.key == "full_page")
        .unwrap();
    assert_eq!(core.cluster, SkillCategory::Core);
}

#[test]
fn a_companion_left_far_behind_is_drawn_back_at_the_owners_side() {
    let mut w = world_on(&OW_1_0, 3);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    let p = live(&w, a)[0].0;
    assert!(w.gm_teleport(a, x + 40.0, z));
    ticks(&mut w, 2);
    assert!(dist_to_owner(&w, a, p) < 4.0, "{}", dist_to_owner(&w, a, p));
}

// ---------------------------------------------------------------------------------------------
// Fighting

#[test]
fn companions_attack_the_owners_target_and_the_owner_gets_the_kill() {
    let mut w = world_on(&OW_1_0, 4);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, true), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    cast(&mut w, a, 2, None, None);
    ticks(&mut w, 30);
    let m = w
        .spawn_monster(monster("sproutling"), MonsterRank::Normal, 20, x + 7.0, z)
        .unwrap();
    // Sic: the companions go for it; the tamer stays out of lash reach.
    cast(&mut w, a, 3, Some(m), None);
    let mut pet_hits = 0;
    let mut killed = false;
    for _ in 0..400 {
        w.tick();
        for e in w.events() {
            if e.kind == ZoneEventKind::Damage
                && e.actor == a
                && e.other == m.slot
                && e.flags & event_flags::TO_MONSTER != 0
            {
                pet_hits += 1;
            }
            if e.kind == ZoneEventKind::Kill && e.actor == a && e.other == m.slot {
                killed = true;
            }
        }
        if killed {
            break;
        }
    }
    assert!(pet_hits >= 2, "{pet_hits} companion hits");
    assert!(killed, "the owner gets the kill credit");
    assert!(w.avatars().progress[a as usize].xp > 0 || w.avatars().sheet[a as usize].level > 30);
    let bond = w.pet_owner(a).unwrap().bonds[pet("quillfinch").index()];
    assert!(bond.xp > 0 || bond.level > 1, "bond xp from the kill");
}

/// Rapport (#205, `on_pet_hit`): companion hits fill it beyond what regen alone gives.
#[test]
fn companion_hits_build_rapport() {
    let mut w = world_on(&OW_1_0, 4);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, true), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    let m = w
        .spawn_monster(monster("cragling"), MonsterRank::Boss, 30, x + 7.0, z)
        .unwrap();
    cast(&mut w, a, 3, Some(m), None);
    w.tick();
    let hp = w.avatars().life[a as usize].max_hp;
    w.set_vitals(a, hp, 0.0);
    let n = 80;
    let mut pet_hits = 0;
    for _ in 0..n {
        w.tick();
        pet_hits += w
            .events()
            .iter()
            .filter(|e| {
                e.kind == ZoneEventKind::Damage
                    && e.actor == a
                    && e.other == m.slot
                    && e.flags & (event_flags::TO_MONSTER | event_flags::DOT)
                        == event_flags::TO_MONSTER
            })
            .count();
    }
    let regen = w.avatars().build[a as usize].derived.resource_regen * 1.6 * n as f32 * w.dt();
    let got = w.avatars().life[a as usize].resource;
    assert!(pet_hits >= 2, "{pet_hits} companion hits");
    assert!(
        got > regen + 2.0,
        "{got} Rapport, regen alone gives {regen:.1}"
    );
}

#[test]
fn a_hound_draws_the_monster_falls_and_is_sketched_again() {
    let mut w = world_on(&OW_1_0, 5);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(10, false), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    let hound = live(&w, a)[0].0;
    let m = w
        .spawn_monster(monster("cragling"), MonsterRank::Elite, 40, x + 6.0, z)
        .unwrap();
    cast(&mut w, a, 3, Some(m), None);
    let mut hurt_by_monster = false;
    let fell = until(&mut w, 1200, |w| {
        hurt_by_monster |= w.events().iter().any(|e| {
            e.kind == ZoneEventKind::PetHurt
                && e.other as usize == hound
                && e.flags & event_flags::FROM_MONSTER != 0
        });
        w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::PetFell && e.other as usize == hound)
    });
    assert!(hurt_by_monster, "the monster turned on the hound");
    assert!(fell, "the hound fell");
    assert!(
        !w.avatars().life[a as usize].dead,
        "it tanked for its owner"
    );
    // Away from the fight, it comes back after its re-sketch time.
    assert!(w.gm_teleport(a, x - 60.0, z));
    let resummon = db().pets.get(pet("blotmastiff").index()).unwrap().resummon;
    let back = until(&mut w, (resummon * 20.0) as u32 + 40, |w| {
        w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::PetSummoned && e.actor == a)
    });
    assert!(back, "sketched again on its timer");
    assert_eq!(live(&w, a).len(), 1);
}

#[test]
fn the_companions_fall_with_their_owner_and_return_after_the_respawn() {
    let mut w = world_on(&OW_1_0, 6);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(5, false), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    assert_eq!(live(&w, a).len(), 1);
    for k in 0..4 {
        w.spawn_monster(
            monster("cragling"),
            MonsterRank::Elite,
            50,
            x + 2.0,
            z + k as f32,
        );
    }
    assert!(until(&mut w, 2400, |w| w.avatars().life[a as usize].dead));
    assert!(live(&w, a).is_empty(), "companions fall with the owner");
    assert_eq!(
        w.pet_owner(a).unwrap().roster[0].kind,
        Some(pet("blotmastiff"))
    );
    // Respawned at home (away from the elites), the hound comes back on its timer.
    assert!(until(&mut w, 2400, |w| !w.avatars().life[a as usize].dead
        && !live(w, a).is_empty()));
}

#[test]
fn heel_calls_them_back_and_guards() {
    let mut w = world_on(&OW_1_0, 7);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    let m = w
        .spawn_monster(monster("sproutling"), MonsterRank::Normal, 30, x + 10.0, z)
        .unwrap();
    cast(&mut w, a, 3, Some(m), None);
    ticks(&mut w, 30);
    let p = live(&w, a)[0].0;
    assert!(dist_to_owner(&w, a, p) > 4.0);
    cmd(&mut w, a, ZoneCommandKind::Pet(PetOrder::Heel));
    ticks(&mut w, 60);
    assert!(dist_to_owner(&w, a, p) < 4.0, "{}", dist_to_owner(&w, a, p));
    assert_eq!(w.pet_owner(a).unwrap().order, PetOrder::Guard);
}

#[test]
fn the_heel_skill_recalls_the_companions_at_once() {
    let mut w = world_on(&OW_1_0, 7);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    let m = w
        .spawn_monster(monster("cragling"), MonsterRank::Normal, 70, x + 11.0, z)
        .unwrap();
    cast(&mut w, a, 3, Some(m), None);
    cmd(&mut w, a, ZoneCommandKind::Stop);
    let p = live(&w, a)[0].0;
    assert!(until(&mut w, 60, |w| dist_to_owner(w, a, p) > 7.0));
    cast(&mut w, a, 4, None, None);
    // The cast takes 0.3 s: too short to walk that far back.
    ticks(&mut w, 7);
    assert!(dist_to_owner(&w, a, p) < 3.0, "{}", dist_to_owner(&w, a, p));
    assert!(w.avatars().life[a as usize].barrier > 0.0);
    assert!(w.pets().get(p).unwrap().barrier > 0.0);
}

// ---------------------------------------------------------------------------------------------
// The save and the zone transfer

#[test]
fn companions_ride_the_save_across_a_zone_transfer() {
    let mut w = world_on(&OW_1_0, 8);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, true), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    cast(&mut w, a, 2, None, None);
    ticks(&mut w, 30);
    cmd(&mut w, a, ZoneCommandKind::Pet(PetOrder::Guard));
    ticks(&mut w, 2);
    let before = live(&w, a);
    assert_eq!(before.len(), 2);
    let save: PetSave = w.pet_save(a);
    assert_eq!(save.order, PetOrder::Guard);
    assert_eq!(save.roster[0].map(|r| r.0), Some(pet("blotmastiff")));
    assert_eq!(save.roster[1].map(|r| r.0), Some(pet("quillfinch")));
    // The character leaves this zone and joins a dungeon: the room hands the save over.
    let sheet = w.avatars().sheet[a as usize];
    w.leave(a);
    assert!(live(&w, a).is_empty());
    let mut d = ZoneWorld::new(ZoneConfig::dungeon(9), db(), CRYPT.clone()).unwrap();
    let (ex, ez) = rb_sim_world::zone::systems::zones::entry_point(
        d.terrain(),
        rb_sim_world::zone::ZoneEntry::Start,
        0,
    );
    let b = join(&mut d, &sheet, ex, ez);
    d.set_pets(b, &save);
    let after = live(&d, b);
    assert_eq!(after.len(), 2, "both companions came along");
    assert_eq!(after[0].1, pet("blotmastiff"));
    assert_eq!(after[1].1, pet("quillfinch"));
    for p in &after {
        assert!(dist_to_owner(&d, b, p.0) < 3.0, "drawn at the owner's side");
    }
    assert_eq!(d.pet_owner(b).unwrap().order, PetOrder::Guard);
    assert_eq!(d.pet_save(b), save);
}

#[test]
fn a_fallen_companion_in_the_save_comes_back_on_its_timer() {
    let mut w = world_on(&OW_1_0, 10);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    let mut save = PetSave::EMPTY;
    save.roster[0] = Some((pet("hatchbeetle"), 0.0, 2.0));
    save.bonds[pet("hatchbeetle").index()].level = 7;
    w.set_pets(a, &save);
    assert!(live(&w, a).is_empty());
    assert!(until(&mut w, 60, |w| !live(w, a).is_empty()));
    let p = live(&w, a)[0];
    assert_eq!(p.1, pet("hatchbeetle"));
    assert_eq!(w.pets().get(p.0).unwrap().bond, 7);
}

// ---------------------------------------------------------------------------------------------
// PvP: PK modes, duels, safe areas

/// A tamer (with a hound out) and a warden two units apart on open ground.
fn pvp_pair(seed: u64) -> (ZoneWorld, u16, u16) {
    let mut w = world_on(&OW_1_0, seed);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    let b = join(&mut w, &warden(30), x + 2.0, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    (w, a, b)
}

/// The tamer lashes toward the warden once, then only its companions act for `n` ticks; the
/// damage the warden took in those ticks.
fn pets_damage_after_a_lash(w: &mut ZoneWorld, a: u16, b: u16, n: u32) -> u32 {
    let v = w.avatars().mv[b as usize];
    cast(w, a, 0, None, Some((v.x, v.z)));
    ticks(w, 15);
    let mut total = 0;
    for _ in 0..n {
        w.tick();
        total += pvp_damage(w, a, b);
    }
    total
}

#[test]
fn companions_leave_a_peaceful_player_alone() {
    let (mut w, a, b) = pvp_pair(20);
    set_mode(&mut w, a, PkMode::Peace);
    set_mode(&mut w, b, PkMode::Peace);
    assert!(!pvp::can_damage(&w, a as usize, b as usize));
    assert_eq!(pets_damage_after_a_lash(&mut w, a, b, 200), 0);
    // A combat mode on a Peace target is no licence either (Party, Guild, Faction).
    set_mode(&mut w, a, PkMode::Party);
    assert_eq!(pets_damage_after_a_lash(&mut w, a, b, 200), 0);
}

#[test]
fn companions_fight_under_free_kill_and_flag_their_owner() {
    let (mut w, a, b) = pvp_pair(21);
    set_mode(&mut w, a, PkMode::FreeKill);
    set_mode(&mut w, b, PkMode::Peace);
    assert!(pvp::can_damage(&w, a as usize, b as usize));
    let dmg = pets_damage_after_a_lash(&mut w, a, b, 120);
    assert!(dmg > 0, "the hound joins its owner's fight");
    assert!(
        w.pvp(a).unwrap().aggressor > 0.0,
        "the owner carries the flag"
    );
}

#[test]
fn companions_join_a_duel_and_stop_at_one_life() {
    let (mut w, a, b) = pvp_pair(22);
    cmd(&mut w, a, ZoneCommandKind::Pvp(PvpOp::Duel { target: b }));
    w.tick();
    cmd(
        &mut w,
        b,
        ZoneCommandKind::Pvp(PvpOp::DuelAnswer {
            from: a,
            accept: true,
        }),
    );
    ticks(&mut w, pvp::DUEL_COUNTDOWN_S as u32 * 20 + 4);
    assert_eq!(w.pvp(a).unwrap().duel.phase, DuelPhase::Fight);
    let dmg = pets_damage_after_a_lash(&mut w, a, b, 200);
    assert!(dmg > 0);
    assert!(!w.avatars().life[b as usize].dead, "a duel never kills");
    assert!(w.pvp(a).unwrap().aggressor <= 0.0, "a duel flags nobody");
}

#[test]
fn companions_never_fight_in_a_safe_area() {
    let mut w = world_on(&OW_0_0, 23);
    let (x, z) = town(&OW_0_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    let b = join(&mut w, &warden(30), x + 2.0, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    set_mode(&mut w, a, PkMode::FreeKill);
    set_mode(&mut w, b, PkMode::FreeKill);
    assert!(w.avatars().life[a as usize].safe);
    assert_eq!(pets_damage_after_a_lash(&mut w, a, b, 200), 0);
}

#[test]
fn players_can_hurt_an_enemy_companion_only_when_they_may_hurt_its_owner() {
    let (mut w, a, b) = pvp_pair(24);
    let hound = live(&w, a)[0];
    // The warden swings at the hound: in Peace nothing lands.
    set_mode(&mut w, a, PkMode::Peace);
    set_mode(&mut w, b, PkMode::Peace);
    let hurt = |w: &ZoneWorld| {
        w.events()
            .iter()
            .filter(|e| e.kind == ZoneEventKind::PetHurt && e.other as usize == hound.0)
            .count()
    };
    let mut n = 0;
    for _ in 0..3 {
        let p = w.pets().get(hound.0).unwrap();
        let (px, pz) = (p.x, p.z);
        cast(&mut w, b, 0, None, Some((px, pz)));
        for _ in 0..20 {
            w.tick();
            n += hurt(&w);
        }
    }
    assert_eq!(n, 0);
    set_mode(&mut w, b, PkMode::FreeKill);
    let mut n = 0;
    for _ in 0..6 {
        let Some(p) = w.pets().get(hound.0).filter(|p| p.live()) else {
            break;
        };
        let (px, pz) = (p.x, p.z);
        // The tamer steps away (a swing takes the player in its arc first), the warden closes in
        // on the hound from the side it will run to, and swings.
        let o = w.avatars().mv[a as usize];
        assert!(w.gm_teleport(a, o.x - 8.0, o.z));
        assert!(w.gm_teleport(b, px - 1.0, pz));
        cast(&mut w, b, 0, None, Some((px, pz)));
        for _ in 0..20 {
            w.tick();
            n += hurt(&w);
        }
    }
    assert!(n > 0, "the warden's swings land on the hound");
}

// ---------------------------------------------------------------------------------------------
// Determinism and allocation

/// Four tamers with full rosters fighting a wave of craglings, ordering and re-sketching.
fn menagerie(seed: u64) -> (ZoneWorld, Vec<u16>) {
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(seed), db(), OW_1_0.clone()).unwrap();
    let (x, z) = open_ground(&OW_1_0);
    let mut av = Vec::new();
    for i in 0..4 {
        let a = join(
            &mut w,
            &tamer(20 + i as u8 * 5, true),
            x + i as f32 * 1.5,
            z,
        );
        av.push(a);
    }
    wave(&mut w, x, z);
    (w, av)
}

fn wave(w: &mut ZoneWorld, x: f32, z: f32) {
    for k in 0..10 {
        let ang = k as f32 * 0.628;
        let (s, c) = rb_sim_math::sin_cos(ang);
        w.spawn_monster(
            monster("cragling"),
            MonsterRank::Normal,
            25,
            x + c * 8.0,
            z + s * 8.0,
        );
    }
}

/// Commands without allocating: summons, sic, heel, redraw, the HUD orders, lashes.
fn drive(w: &mut ZoneWorld, av: &[u16], t: u32) {
    let (x, z) = open_ground(&OW_1_0);
    if t.is_multiple_of(300) && w.monster_count() < 6 {
        wave(w, x, z);
    }
    for (i, &a) in av.iter().enumerate() {
        let k = (t + i as u32 * 7) % 90;
        let kind = match k {
            0 => ZoneCommandKind::Cast(CastRequest {
                slot: 1 + (t / 90 % 2) as u8,
                target: None,
                point: None,
            }),
            30 => ZoneCommandKind::Cast(CastRequest {
                slot: 3,
                target: None,
                point: None,
            }),
            50 => ZoneCommandKind::Pet(PetOrder::from_u8((t / 50 % 3) as u8).unwrap()),
            60 => ZoneCommandKind::Cast(CastRequest {
                slot: 5,
                target: None,
                point: None,
            }),
            75 => ZoneCommandKind::Cast(CastRequest {
                slot: 4,
                target: None,
                point: None,
            }),
            _ if k % 10 == 5 => ZoneCommandKind::Cast(CastRequest {
                slot: 0,
                target: None,
                point: Some((x + 4.0, z)),
            }),
            _ => continue,
        };
        w.apply(&[ZoneCommand { avatar: a, kind }]);
    }
}

#[test]
fn the_menagerie_is_deterministic() {
    let (mut a, av) = menagerie(31);
    let (mut b, _) = menagerie(31);
    for t in 0..900 {
        drive(&mut a, &av, t);
        drive(&mut b, &av, t);
        a.tick();
        b.tick();
        assert_eq!(a.state_hash(), b.state_hash(), "tick {t}");
    }
}

#[test]
fn companions_do_not_allocate() {
    let (mut w, av) = menagerie(32);
    for t in 0..60 {
        drive(&mut w, &av, t);
        w.tick();
    }
    let (mut summoned, mut fell, mut hurt, mut pet_hits) = (0, 0, 0, 0);
    let info = measure(|| {
        for t in 60..2460 {
            drive(&mut w, &av, t);
            w.tick();
            for e in w.events() {
                match e.kind {
                    ZoneEventKind::PetSummoned => summoned += 1,
                    ZoneEventKind::PetFell => fell += 1,
                    ZoneEventKind::PetHurt => hurt += 1,
                    ZoneEventKind::Damage
                        if e.flags & event_flags::TO_MONSTER != 0 && av.contains(&e.actor) =>
                    {
                        pet_hits += 1;
                    }
                    _ => {}
                }
            }
            std::hint::black_box(w.state_hash());
            for &a in &av {
                std::hint::black_box(w.pet_save(a));
            }
        }
    });
    assert_eq!(
        info.count_total, 0,
        "the companion tick allocated: {info:?}"
    );
    assert!(
        summoned > 4 && hurt > 0 && pet_hits > 0,
        "{summoned} {fell} {hurt} {pet_hits}"
    );
}

// ---------------------------------------------------------------------------------------------
// Duel balance (docs/content/variety.md)

/// A tamer (hound out, lash) against a warden (strike) of the same level in a duel, each
/// walking at the other and swinging. The ticks until one is at 1 life and who it was.
fn duel(level: u8, seed: u64) -> Duel {
    let mut w = world_on(&OW_1_0, seed);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(level, false), x, z);
    let b = join(&mut w, &warden(level), x + 2.0, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    cmd(&mut w, a, ZoneCommandKind::Pvp(PvpOp::Duel { target: b }));
    w.tick();
    cmd(
        &mut w,
        b,
        ZoneCommandKind::Pvp(PvpOp::DuelAnswer {
            from: a,
            accept: true,
        }),
    );
    ticks(&mut w, pvp::DUEL_COUNTDOWN_S as u32 * 20 + 4);
    let mut dealt = [0u32; 2];
    for t in 0..20 * 120 {
        for (me, them) in [(a, b), (b, a)] {
            let (m, o) = (w.avatars().mv[me as usize], w.avatars().mv[them as usize]);
            let (dx, dz) = (o.x - m.x, o.z - m.z);
            let d = sqrt(len2(dx, dz));
            let reach = if me == a { 2.2 } else { 1.5 };
            if d > reach {
                walk(&mut w, me, dx / d, dz / d);
            } else {
                walk(&mut w, me, 0.0, 0.0);
                if t % 4 == 0 {
                    cast(&mut w, me, 0, None, Some((o.x, o.z)));
                }
            }
        }
        w.tick();
        dealt[0] += pvp_damage(&w, a, b);
        dealt[1] += pvp_damage(&w, b, a);
        let won = w
            .events()
            .iter()
            .find(|e| e.kind == ZoneEventKind::Duel && e.value == pvp::duel_code::WON);
        if let Some(e) = won {
            return Duel {
                ticks: t,
                tamer_won: e.actor == a,
                tamer_dealt: dealt[0],
                warden_dealt: dealt[1],
            };
        }
    }
    Duel {
        ticks: u32::MAX,
        tamer_won: false,
        tamer_dealt: dealt[0],
        warden_dealt: dealt[1],
    }
}

#[derive(Debug)]
#[allow(dead_code)]
struct Duel {
    ticks: u32,
    tamer_won: bool,
    tamer_dealt: u32,
    warden_dealt: u32,
}

#[test]
fn a_starter_tamer_does_not_out_duel_a_starter_warden() {
    let mut wins = 0;
    let mut report = Vec::new();
    for level in [20u8, 30, 40] {
        for seed in 0..4 {
            let d = duel(level, 100 + seed + u64::from(level));
            assert!(d.ticks != u32::MAX, "the duel ended: {d:?}");
            wins += u32::from(d.tamer_won);
            report.push((level, d));
        }
    }
    eprintln!("duels: {report:#?}");
    // The numbers in docs/content/variety.md come from this run (4 of 12 at 0.17 of `pvp.json` `pet`):
    // a tamer and its hound are an even match for a warden at most, never the favourite.
    assert!(wins <= 6, "the tamer won {wins} of 12: {report:?}");
}

/// A strider (quickshot) four units past the hound on the line from its owner, aiming at it:
/// the companion is the first thing the arrow meets.
fn arrow_at_hound(seed: u64, strider_mode: PkMode) -> usize {
    let mut w = world_on(&OW_1_0, seed);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, false), x, z);
    let mut rng = Pcg32::new(13, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), class("strider"), &mut rng, &mut uid);
    s.level = 30;
    let b = join(&mut w, &s, x, z - 12.0);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    set_mode(&mut w, a, PkMode::Peace);
    set_mode(&mut w, b, strider_mode);
    cmd(&mut w, a, ZoneCommandKind::Pet(PetOrder::Guard));
    ticks(&mut w, 30);
    let hound = live(&w, a)[0].0;
    let mut hits = 0;
    for _ in 0..4 {
        let p = *w.pets().get(hound).unwrap();
        let o = w.avatars().mv[a as usize];
        let (dx, dz) = (p.x - o.x, p.z - o.z);
        let d = sqrt(len2(dx, dz)).max(0.1);
        assert!(w.gm_teleport(b, p.x + dx / d * 4.0, p.z + dz / d * 4.0));
        w.tick();
        cast(&mut w, b, 0, None, Some((p.x, p.z)));
        for _ in 0..25 {
            w.tick();
            hits += w
                .events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::PetHurt
                        && e.other as usize == hound
                        && e.flags & event_flags::FROM_AVATAR != 0
                        && e.actor == b
                })
                .count();
        }
        if w.pets().get(hound).is_none_or(|p| !p.live()) {
            break;
        }
    }
    hits
}

#[test]
fn a_players_arrow_hits_an_enemy_companion_only_under_the_pk_rules() {
    assert_eq!(
        arrow_at_hound(40, PkMode::Peace),
        0,
        "Peace: the arrow passes"
    );
    assert!(
        arrow_at_hound(41, PkMode::FreeKill) > 0,
        "FreeKill: the arrow lands"
    );
}

// ---------------------------------------------------------------------------------------------
// Tamer aspects (#203)

/// A tamer of `level` with `bar` in slots 1.. and, with `aspect`, that Tamer aspect at its top
/// roll on the weapon.
fn tamer_with(level: u8, bar: [&str; 5], aspect: Option<&str>) -> CharacterSheet {
    let mut s = tamer(level, false);
    for (i, k) in bar.iter().enumerate() {
        s.bar[i + 1] = Some(skill(k));
    }
    if let Some(key) = aspect {
        let id = AspectId(db().aspects.find(key).unwrap() as u16);
        let mut item = *s.inventory.equipment.get(EquipSlot::Mainhand).unwrap();
        item.aspect = Some(RolledAspect { id, roll: ROLL_MAX });
        s.inventory.equipment.set(EquipSlot::Mainhand, Some(item));
    }
    s
}

/// Whether avatar `a` damaged monster `m` this tick.
fn hit(w: &ZoneWorld, a: u16, m: MonsterRef) -> bool {
    w.events().iter().any(|e| {
        e.kind == ZoneEventKind::Damage
            && e.actor == a
            && e.other == m.slot
            && e.flags & event_flags::TO_MONSTER != 0
    })
}

/// A tamer sends the companion of bar slot 1 at a target with a second foe at `(dx, dz)` from
/// it; true when the second foe is hit on the tick the target first is.
fn second_foe_hit(aspect: Option<&str>, bar: [&str; 5], target_dx: f32, dx: f32, dz: f32) -> bool {
    let mut w = world_on(&OW_1_0, 21);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer_with(30, bar, aspect), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    assert_eq!(live(&w, a).len(), 1);
    let (tx, tz) = (x + target_dx, z);
    let m = w
        .spawn_monster(monster("cragling"), MonsterRank::Elite, 40, tx, tz)
        .unwrap();
    let m2 = w
        .spawn_monster(
            monster("cragling"),
            MonsterRank::Elite,
            40,
            tx + dx,
            tz + dz,
        )
        .unwrap();
    cast(&mut w, a, 3, Some(m), None);
    assert!(
        until(&mut w, 600, |w| hit(w, a, m)),
        "the companion hits its target"
    );
    hit(&w, a, m2)
}

#[test]
fn kennelbite_makes_the_mastiff_cleave_a_foe_beside_its_target() {
    let bar = TAMER_BAR;
    assert!(second_foe_hit(Some("kennelbite"), bar, 6.0, 0.0, 1.2));
    assert!(!second_foe_hit(None, bar, 6.0, 0.0, 1.2));
}

#[test]
fn fletchwing_makes_the_finch_pierce_a_foe_behind_its_target() {
    let bar = ["sketch_finch", "sketch_mastiff", "sic", "heel", "redraw"];
    assert!(second_foe_hit(Some("fletchwing"), bar, 5.0, 2.0, 0.0));
    assert!(!second_foe_hit(None, bar, 5.0, 2.0, 0.0));
}

/// A beetle meets an elite until it falls: whether it burst as it fell, and whether the
/// monster took a hit on that tick.
fn beetle_bursts(aspect: Option<&str>) -> (bool, bool) {
    let bar = ["sketch_beetle", "sketch_finch", "sic", "heel", "redraw"];
    let mut w = world_on(&OW_1_0, 22);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer_with(10, bar, aspect), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 20);
    let beetle = live(&w, a)[0].0;
    let m = w
        .spawn_monster(monster("cragling"), MonsterRank::Elite, 40, x + 6.0, z)
        .unwrap();
    cast(&mut w, a, 3, Some(m), None);
    let fell = until(&mut w, 1200, |w| {
        w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::PetFell && e.other as usize == beetle)
    });
    assert!(fell, "the beetle fell");
    let blast = w
        .events()
        .iter()
        .any(|e| e.kind == ZoneEventKind::Blast && e.actor == a);
    (blast, hit(&w, a, m))
}

#[test]
fn broodburst_makes_a_falling_beetle_burst_on_its_foes() {
    assert_eq!(beetle_bursts(Some("broodburst")), (true, true));
    assert!(!beetle_bursts(None).0, "no burst without the aspect");
}

/// A moth sent at a monster mends its hurt owner instead; the owner's barrier after the first
/// mend.
fn moth_barrier(aspect: Option<&str>) -> f32 {
    let bar = ["sketch_moth", "sketch_finch", "sic", "heel", "redraw"];
    let mut w = world_on(&OW_1_0, 23);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer_with(30, bar, aspect), x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    assert_eq!(live(&w, a).len(), 1);
    let m = w
        .spawn_monster(monster("cragling"), MonsterRank::Elite, 40, x + 8.0, z)
        .unwrap();
    cast(&mut w, a, 3, Some(m), None);
    let max = w.avatars().life[a as usize].max_hp;
    w.set_vitals(a, max * 0.3, 0.0);
    let mended = until(&mut w, 400, |w| {
        w.events().iter().any(|e| e.kind == ZoneEventKind::PetMend)
    });
    assert!(mended, "the moth mends its owner");
    w.avatars().life[a as usize].barrier
}

#[test]
fn mothlight_makes_the_moths_mend_shield_as_well() {
    let shielded = moth_barrier(Some("mothlight"));
    assert!(shielded > 0.0, "barrier {shielded}");
    assert_eq!(moth_barrier(None), 0.0);
}

#[test]
fn companion_takes_marked_junk_to_town_sells_it_and_returns() {
    use rb_sim_content::common::Rarity;
    use rb_sim_content::ids::ItemBaseId;
    use rb_sim_world::rpg::items::{ItemInstance, sell_value};
    use rb_sim_world::zone::systems::economy::GoldReason;
    use rb_sim_world::zone::systems::pets::TOWN_TIME;

    let (x, z) = open_ground(&OW_1_0);
    let mut w = world_on(&OW_1_0, 99);
    let mut s = tamer(20, false);
    let base = ItemBaseId(0);
    let mut junk = ItemInstance::new(100, base, Rarity::Common, 20);
    junk.junk = true;
    junk.bound = false;
    let expected_gold = sell_value(db(), &junk);
    assert!(expected_gold > 0);
    let mut keep = ItemInstance::new(101, base, Rarity::Magic, 20);
    keep.junk = false;
    s.inventory.bag[0] = Some(junk);
    s.inventory.bag[1] = Some(keep);

    let a = join(&mut w, &s, x, z);
    w.tick();
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 25);
    assert_eq!(live(&w, a).len(), 1);

    let m = w
        .spawn_monster(monster("sproutling"), MonsterRank::Normal, 20, x + 2.0, z)
        .expect("sproutling");
    let gold_before = w.goods(a).unwrap().gold;

    // Issue the town order: companion leaves immediately and does not fight while away.
    cmd(&mut w, a, ZoneCommandKind::Pet(PetOrder::Town));
    w.tick();
    assert!(live(&w, a).is_empty(), "companion should be away in town");
    assert!(
        w.pet_owner(a).unwrap().roster[0].town > 0,
        "town timer should be running"
    );
    assert_eq!(w.pet_owner(a).unwrap().order, PetOrder::Attack);

    let monster_hp_before = w.monsters().life[m.slot as usize].hp;
    let half_ticks = ((TOWN_TIME * 0.5) / w.dt()) as u32;
    ticks(&mut w, half_ticks);
    assert!(live(&w, a).is_empty(), "still away at halfway");
    assert_eq!(
        w.monsters().life[m.slot as usize].hp,
        monster_hp_before,
        "companion does not fight while in town"
    );

    // Finish the ~60 s trip: companion returns, junk is sold, gold + VendorSell ledger recorded.
    let rest_ticks = ((TOWN_TIME * 0.6) / w.dt()) as u32;
    ticks(&mut w, rest_ticks);
    assert_eq!(live(&w, a).len(), 1, "companion returned from town");
    assert_eq!(w.pet_owner(a).unwrap().roster[0].town, 0);
    assert!(
        w.avatars().sheet[a as usize].inventory.bag[0].is_none(),
        "marked junk should be sold"
    );
    assert!(
        w.avatars().sheet[a as usize].inventory.bag[1].is_some(),
        "unmarked item should remain in bag"
    );
    assert_eq!(w.goods(a).unwrap().gold, gold_before + expected_gold);
    let flows = w.take_gold_flows(a);
    let sold: i64 = flows
        .moved()
        .find(|(r, _)| *r == GoldReason::VendorSell)
        .map_or(0, |(_, v)| v);
    assert_eq!(sold, i64::from(expected_gold));
}

/// A refund or a choice that leaves fewer places benches the companions past them (issue 403): a
/// save in between keeps them, the same animals come back with the place, and a kind drawn again
/// meanwhile is not doubled past its cap.
#[test]
fn a_companion_past_the_places_waits_for_one() {
    let mut w = world_on(&OW_1_0, 31);
    let (x, z) = open_ground(&OW_1_0);
    let a = join(&mut w, &tamer(30, true), x, z);
    w.tick();
    // The finch (slot 2) twice, then the hound (slot 1): the hound is the third entry.
    for slot in [2, 2, 1] {
        w.set_vitals(a, w.avatars().life[a as usize].max_hp, 100.0);
        cast(&mut w, a, slot, None, None);
        ticks(&mut w, 60);
    }
    let kinds = |w: &ZoneWorld, a| live(w, a).iter().map(|p| p.1).collect::<Vec<PetId>>();
    let all = vec![pet("quillfinch"), pet("quillfinch"), pet("blotmastiff")];
    assert_eq!(kinds(&w, a), all);

    w.set_sheet(a, &tamer(30, false));
    ticks(&mut w, 400);
    assert_eq!(kinds(&w, a), all[..2]);
    let saved = w.pet_save(a);
    assert_eq!(
        saved.roster.map(|e| e.map(|e| e.0)),
        [0, 1, 2].map(|i| Some(all[i]))
    );
    assert!(
        saved.roster[2].is_some_and(|e| e.1 > 0.0),
        "it left standing"
    );

    // Loaded elsewhere with two places, then given the third again.
    let mut v = world_on(&OW_1_0, 32);
    let b = join(&mut v, &tamer(30, false), x, z);
    v.set_pets(b, &saved);
    ticks(&mut v, 30);
    assert_eq!(kinds(&v, b), all[..2]);
    v.set_sheet(b, &tamer(30, true));
    ticks(&mut v, 30);
    assert_eq!(kinds(&v, b), all);

    // A second hound sketched while the first waits: only one comes back.
    v.set_sheet(b, &tamer(30, false));
    ticks(&mut v, 5);
    v.set_vitals(b, v.avatars().life[b as usize].max_hp, 100.0);
    cast(&mut v, b, 1, None, None);
    ticks(&mut v, 60);
    v.set_sheet(b, &tamer(30, true));
    ticks(&mut v, 60);
    let hounds = kinds(&v, b)
        .iter()
        .filter(|&&k| k == pet("blotmastiff"))
        .count();
    assert_eq!(hounds, 1);
}
