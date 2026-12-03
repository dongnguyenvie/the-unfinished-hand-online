//! The Glossator's sketch soldiers (#189): drawing them, their caps, fading, falling, The
//! First Draft outside the caps, the Rough Sketch aspect, what removes them, the save and
//! determinism and zero allocation.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use allocation_counter::measure;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{AspectId, BranchId, ClassId, MonsterId, PetId, SkillId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::EquipSlot;
use rb_sim_world::rpg::items::{ROLL_MAX, RolledAspect};
use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::pets::{DraftSource, POOL_PER_AVATAR, PetSave};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZONE_SIZE, ZoneTerrain};
use rb_sim_world::zone::{
    CastRequest, MonsterRef, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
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

static OW_1_0: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0));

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

/// A glossator with every glossator skill learned and the three drafts in bar slots 1..=3.
fn glossator() -> CharacterSheet {
    let c = class("glossator");
    let mut rng = Pcg32::new(11, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), c, &mut rng, &mut uid);
    s.level = 60;
    s.branches.main = Some(BranchId(db().branches.find("sketch_guard").unwrap() as u16));
    let tree = build_tree(db(), c);
    s.tree = TreeAllocation::new();
    for k in db().skills.rows().iter().filter(|k| k.class == c) {
        assert!(s.tree.set_by_key(db(), &tree, &k.key, 1), "{}", k.key);
    }
    s.bar = [None; BAR_SIZE];
    s.bar[0] = Some(skill("inkflick"));
    for (i, k) in ["draft_sword", "draft_archer", "first_draft"]
        .iter()
        .enumerate()
    {
        s.bar[i + 1] = Some(skill(k));
    }
    s
}

/// Live soldiers of avatar `a`: `(pool slot, kind, source)`.
fn soldiers(w: &ZoneWorld, a: u16) -> Vec<(usize, PetId, DraftSource)> {
    (0..POOL_PER_AVATAR)
        .map(|i| w.pets().owned_slot(a as usize, i))
        .filter_map(|p| {
            let x = w.pets().get(p).filter(|x| x.live())?;
            Some((p, x.kind, x.soldier?.source))
        })
        .collect()
}

fn count(w: &ZoneWorld, a: u16, kind: &str, source: DraftSource) -> usize {
    let kind = pet(kind);
    soldiers(w, a)
        .iter()
        .filter(|s| s.1 == kind && s.2 == source)
        .count()
}

/// Full life and a full well of Wet Ink (a fill starts empty).
fn refill(w: &mut ZoneWorld, a: u16) {
    let hp = w.avatars().life[a as usize].max_hp;
    w.set_vitals(a, hp, 1.0e9);
}

/// Casts bar slot `slot` with the ink for it and waits out the cast.
fn draw(w: &mut ZoneWorld, a: u16, slot: u8) {
    refill(w, a);
    cast(w, a, slot, None, None);
    ticks(w, 30);
}

fn seconds(w: &ZoneWorld, s: f32) -> u32 {
    (s / w.dt()).round() as u32
}

fn wait(w: &mut ZoneWorld, s: f32) {
    let n = seconds(w, s);
    ticks(w, n);
}

fn start(seed: u64) -> (ZoneWorld, u16) {
    let mut w = world_on(&OW_1_0, seed);
    let (x, z) = open_ground(&OW_1_0);
    // The tree is put on after joining, as a save is: a join would settle the branches' tree.
    let sheet = glossator();
    let a = w.join_avatar(&sheet, x, z).unwrap();
    w.set_sheet(a, &sheet);
    w.tick();
    (w, a)
}

#[test]
fn a_draft_draws_a_soldier_up_to_its_cap() {
    let (mut w, a) = start(1);
    assert_eq!(w.pet_slots(a), 0, "a glossator has no companion roster");
    draw(&mut w, a, 1);
    assert_eq!(count(&w, a, "draftsword", DraftSource::Skill), 1);
    for _ in 0..3 {
        draw(&mut w, a, 1);
    }
    assert_eq!(count(&w, a, "draftsword", DraftSource::Skill), 3, "cap 3");
    for _ in 0..3 {
        draw(&mut w, a, 2);
    }
    assert_eq!(count(&w, a, "draftbow", DraftSource::Skill), 2, "cap 2");
    assert_eq!(count(&w, a, "draftsword", DraftSource::Skill), 3);
}

#[test]
fn a_draft_spends_its_wet_ink_and_needs_it() {
    let (mut w, a) = start(8);
    let ink = |w: &ZoneWorld| w.avatars().life[a as usize].resource;
    assert_eq!(ink(&w), 0.0, "a fill starts empty");
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    assert!(soldiers(&w, a).is_empty(), "no ink, no draft");
    let hp = w.avatars().life[a as usize].max_hp;
    w.set_vitals(a, hp, 23.0);
    cast(&mut w, a, 1, None, None);
    ticks(&mut w, 30);
    assert!(soldiers(&w, a).is_empty(), "23 is not enough");
    // Too little time passes for the idle decay to start.
    w.set_vitals(a, hp, 100.0);
    cast(&mut w, a, 1, None, None);
    assert!(until(&mut w, 30, |w| soldiers(w, a).len() == 1));
    // 24 spent.
    assert!((ink(&w) - 76.0).abs() < 1.0e-3, "{}", ink(&w));
}

#[test]
fn a_soldier_fades_when_its_time_is_up_and_does_not_come_back() {
    let (mut w, a) = start(2);
    draw(&mut w, a, 1);
    let p = soldiers(&w, a)[0].0;
    let left = w.pets().get(p).unwrap().soldier.unwrap().left;
    assert!(
        left > seconds(&w, 18.0) && left <= seconds(&w, 20.0),
        "{left}"
    );
    ticks(&mut w, left - 1);
    assert_eq!(soldiers(&w, a).len(), 1, "one tick to go");
    w.tick();
    assert!(soldiers(&w, a).is_empty());
    assert!(w.events().iter().any(|e| e.kind == ZoneEventKind::PetFell));
    wait(&mut w, 30.0);
    assert!(soldiers(&w, a).is_empty());
    assert!(
        (0..POOL_PER_AVATAR).all(|i| w.pets().get(w.pets().owned_slot(a as usize, i)).is_none()),
        "the corpse is cleared"
    );
}

#[test]
fn a_slain_soldier_is_gone_and_the_skill_draws_a_new_one() {
    let (mut w, a) = start(3);
    draw(&mut w, a, 1);
    let first = soldiers(&w, a)[0].0;
    let generation = w.pets().get(first).unwrap().generation;
    let x = w.pets().get(first).unwrap();
    let (x, z) = (x.x, x.z);
    w.spawn_monster(monster("cragling"), MonsterRank::Elite, 60, x + 1.5, z)
        .unwrap();
    // Well before its 20 s are up.
    let long = seconds(&w, 15.0);
    assert!(
        until(&mut w, long, |w| soldiers(w, a).is_empty()),
        "the monster never felled the soldier"
    );
    assert!(!w.avatars().life[a as usize].dead, "the owner stands");
    refill(&mut w, a);
    cast(&mut w, a, 1, None, None);
    // The monsters are still there: look at the tick it is drawn.
    assert!(until(&mut w, 40, |w| soldiers(w, a).len() == 1));
    let again = soldiers(&w, a)[0].0;
    assert!(again != first || w.pets().get(again).unwrap().generation != generation);
}

#[test]
fn the_first_draft_stands_outside_the_caps() {
    let (mut w, a) = start(4);
    for _ in 0..3 {
        draw(&mut w, a, 1);
    }
    wait(&mut w, 12.0);
    draw(&mut w, a, 2);
    draw(&mut w, a, 2);
    assert_eq!(soldiers(&w, a).len(), 5);
    wait(&mut w, 3.0);
    // The three swordsmen, two archers and the ultimate's six: the whole sketch block.
    cast(&mut w, a, 3, None, None);
    ticks(&mut w, 30);
    // The first swordsmen may have faded by now; the ultimate's six never count a cap.
    assert_eq!(count(&w, a, "draftsword", DraftSource::Extra), 4);
    assert_eq!(count(&w, a, "draftbow", DraftSource::Extra), 2);
    for _ in 0..3 {
        wait(&mut w, 1.0);
        draw(&mut w, a, 1);
    }
    assert!(count(&w, a, "draftsword", DraftSource::Skill) <= 3);
    assert_eq!(count(&w, a, "draftsword", DraftSource::Extra), 4);
    // They last 12 s, not the kind's 20.
    wait(&mut w, 12.0);
    assert_eq!(count(&w, a, "draftsword", DraftSource::Extra), 0);
    assert_eq!(count(&w, a, "draftbow", DraftSource::Extra), 0);
}

#[test]
fn soldiers_go_with_their_owner_and_are_never_saved() {
    let (mut w, a) = start(5);
    draw(&mut w, a, 1);
    draw(&mut w, a, 2);
    assert_eq!(soldiers(&w, a).len(), 2);
    let save = w.pet_save(a);
    assert_eq!(save, PetSave::EMPTY, "nothing of a soldier is saved");
    let sheet = w.avatars().sheet[a as usize];
    w.leave(a);
    assert!(soldiers(&w, a).is_empty());
    let (x, z) = open_ground(&OW_1_0);
    let b = w.join_avatar(&sheet, x, z).unwrap();
    w.set_sheet(b, &sheet);
    w.set_pets(b, &save);
    ticks(&mut w, 5);
    assert!(soldiers(&w, b).is_empty(), "a rejoin brings none back");
}

/// A warden with the Rough Sketch aspect on their weapon.
fn warden_with_rough_sketch() -> CharacterSheet {
    let mut s = warden(60);
    let id = AspectId(db().aspects.find("roughsketch").unwrap() as u16);
    let mut item = *s.inventory.equipment.get(EquipSlot::Mainhand).unwrap();
    item.aspect = Some(RolledAspect { id, roll: ROLL_MAX });
    s.inventory.equipment.set(EquipSlot::Mainhand, Some(item));
    s
}

#[test]
fn the_rough_sketch_aspect_lets_any_class_call_two_weak_soldiers() {
    let mut w = world_on(&OW_1_0, 6);
    let (x, z) = open_ground(&OW_1_0);
    let a = w.join_avatar(&warden_with_rough_sketch(), x, z).unwrap();
    w.tick();
    let mut most = 0;
    for _ in 0..60 {
        let m: MonsterRef = w
            .spawn_monster(monster("sproutling"), MonsterRank::Normal, 1, x + 1.5, z)
            .unwrap();
        // The basic attack until it dies (kill triggers come from the owner's own hits).
        for _ in 0..40 {
            cast(&mut w, a, 0, Some(m), None);
            w.tick();
            most = most.max(soldiers(&w, a).len());
            if w.monsters().life[m.slot as usize].dead {
                break;
            }
        }
        ticks(&mut w, 10);
        if most == 2 {
            break;
        }
    }
    assert_eq!(most, 2, "the aspect draws, and stops at two");
    for (p, kind, source) in soldiers(&w, a) {
        assert_eq!((kind, source), (pet("draftsword"), DraftSource::Aspect));
        let s = w.pets().get(p).unwrap().soldier.unwrap();
        assert!(s.power < 1.0, "weaker than a draft: {}", s.power);
        let at = w.pets().get(p).unwrap();
        let v = &w.avatars().mv[a as usize];
        assert!(len2(at.x - v.x, at.z - v.z) < 30.0 * 30.0);
    }
    wait(&mut w, 9.0);
    assert!(soldiers(&w, a).is_empty(), "they last 8 s");
}

#[test]
fn soldiers_replay_alike_and_allocate_nothing() {
    let run = |seed| {
        let (mut w, a) = start(seed);
        let (x, z) = open_ground(&OW_1_0);
        for i in 0..6 {
            w.spawn_monster(
                monster("cragling"),
                MonsterRank::Elite,
                60,
                x + 6.0 + i as f32,
                z,
            )
            .unwrap();
        }
        cast(&mut w, a, 3, None, None);
        ticks(&mut w, 30);
        (w, a)
    };
    let (mut one, a) = run(7);
    let (mut two, _) = run(7);
    assert!(!soldiers(&one, a).is_empty());
    // Drawing, redrawing at the caps, taking places, fading and falling, all measured.
    let play = |w: &mut ZoneWorld| {
        for tick in 0..1200u32 {
            if tick % 40 == 0 {
                w.set_vitals(a, 1.0e9, 1.0e9);
                cast(w, a, 1 + ((tick / 40) % 2) as u8, None, None);
            }
            w.tick();
        }
    };
    let info = measure(|| play(&mut one));
    assert_eq!(info.count_total, 0, "{info:?}");
    play(&mut two);
    assert_eq!(one.state_hash(), two.state_hash());
}
