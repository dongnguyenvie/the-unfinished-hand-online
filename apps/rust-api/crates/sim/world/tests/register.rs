//! The Register: daily attendance rewards (`content/register.json`, `docs/story/quests/grind.md`).
//!
//! Covers: 10 active minutes tick once a day, idle does not count, a missed day keeps the place,
//! paid once across save and reload on the same day, full bag drops the reward at feet, and sheet
//! wrap after box 28.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use std::sync::OnceLock;

use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{ClassId, ItemBaseId, MaterialId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{BAG_SIZE, material_count};
use rb_sim_world::rpg::items::{ItemInstance, usable_by};
use rb_sim_world::zone::systems::loot::DropPayload;
use rb_sim_world::zone::systems::progression::ProgressOp;
use rb_sim_world::zone::systems::quests::{QuestLog, quest_code};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    InputFrame, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
};

const DAY_MS: u64 = 86_400_000;
/// 00:00 UTC on an arbitrary day (day 20_000).
const DAY0_MS: u64 = 20_000 * DAY_MS;

fn db() -> &'static ContentDb {
    static C: OnceLock<Content> = OnceLock::new();
    &C.get_or_init(|| {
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

fn mat(key: &str) -> MaterialId {
    MaterialId(db().materials.find(key).expect(key) as u16)
}

fn new_world(unix_ms: u64) -> (ZoneWorld, u16, u64) {
    let mut cfg = ZoneConfig::overworld(77);
    cfg.spawning = false;
    let terrain =
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -96, -96, 192, 192);
    let mut w = ZoneWorld::new(cfg, db(), terrain).expect("world");
    w.set_clock(unix_ms);
    let mut rng = Pcg32::new(77, 1);
    let mut uid = 1;
    let sheet = CharacterSheet::new_starter(db(), ClassId(0), &mut rng, &mut uid);
    let a = w.join_avatar(&sheet, 0.0, 0.0).expect("join");
    (w, a, unix_ms)
}

fn cmd(avatar: u16, kind: ZoneCommandKind) -> ZoneCommand {
    ZoneCommand { avatar, kind }
}

fn gold(w: &ZoneWorld, a: u16) -> u32 {
    w.goods(a).map_or(0, |g| g.gold)
}

fn sheet(w: &ZoneWorld, a: u16) -> &CharacterSheet {
    &w.avatars().sheet[usize::from(a)]
}

/// Steps `seconds` of active play (walking input latched), advancing `now` in lockstep.
/// Returns the number of `quest_code::REGISTER` events seen.
fn step_active(w: &mut ZoneWorld, a: u16, now: &mut u64, seconds: u32) -> u32 {
    let hz = u32::from(w.config().tick_hz);
    let dt_ms = 1000 / u64::from(hz);
    w.apply(&[cmd(
        a,
        ZoneCommandKind::Input(InputFrame {
            move_x: 1.0,
            move_z: 0.0,
            flags: 0,
        }),
    )]);
    let mut ticks_seen = 0;
    for _ in 0..(seconds * hz) {
        *now += dt_ms;
        w.set_clock(*now);
        w.tick();
        ticks_seen += w
            .events()
            .iter()
            .filter(|e| {
                e.kind == ZoneEventKind::Quest && e.actor == a && e.value == quest_code::REGISTER
            })
            .count() as u32;
    }
    ticks_seen
}

/// Steps `seconds` while standing still (no active input).
fn step_idle(w: &mut ZoneWorld, a: u16, now: &mut u64, seconds: u32) -> u32 {
    let hz = u32::from(w.config().tick_hz);
    let dt_ms = 1000 / u64::from(hz);
    w.apply(&[cmd(a, ZoneCommandKind::Stop)]);
    let mut ticks_seen = 0;
    for _ in 0..(seconds * hz) {
        *now += dt_ms;
        w.set_clock(*now);
        w.tick();
        ticks_seen += w
            .events()
            .iter()
            .filter(|e| {
                e.kind == ZoneEventKind::Quest && e.actor == a && e.value == quest_code::REGISTER
            })
            .count() as u32;
    }
    ticks_seen
}

#[test]
fn ten_active_minutes_tick_once_a_day() {
    let (mut w, a, mut now) = new_world(DAY0_MS + 3_600_000);
    let gold0 = gold(&w, a);
    let v0 = w.register_view(a);
    assert_eq!(v0.box_count, 0);
    assert!(!v0.present_today);
    assert_eq!(v0.mins_left, 10);

    // 9 minutes active: not yet present, 1 minute left.
    assert_eq!(step_active(&mut w, a, &mut now, 540), 0);
    let v9 = w.register_view(a);
    assert_eq!(v9.box_count, 0);
    assert!(!v9.present_today);
    assert_eq!(v9.mins_left, 1);

    // 10th minute completes: ticks box 1 once and pays welcome week box 1 (3 tonic_minor + 30 gold).
    assert_eq!(step_active(&mut w, a, &mut now, 60), 1);
    let v10 = w.register_view(a);
    assert_eq!(v10.box_count, 1);
    assert!(v10.present_today);
    assert_eq!(v10.mins_left, 0);
    assert_eq!(gold(&w, a) - gold0, 30);
    assert_eq!(
        material_count(&sheet(&w, a).inventory.materials, mat("tonic_minor")),
        3
    );

    // Another 15 active minutes on the same day must NOT tick a second box.
    assert_eq!(step_active(&mut w, a, &mut now, 900), 0);
    assert_eq!(w.register_view(a).box_count, 1);
    assert_eq!(gold(&w, a) - gold0, 30);
}

#[test]
fn idle_and_meditation_do_not_count() {
    let (mut w, a, mut now) = new_world(DAY0_MS + 3_600_000);

    // 15 minutes completely idle from join: 0 active seconds, no tick.
    assert_eq!(step_idle(&mut w, a, &mut now, 900), 0);
    let v = w.register_view(a);
    assert_eq!(v.box_count, 0);
    assert!(!v.present_today);
    assert_eq!(v.mins_left, 10);

    // Meditating is also idle and must not mark active.
    w.apply(&[cmd(
        a,
        ZoneCommandKind::Progress(ProgressOp::Meditate { on: true }),
    )]);
    assert_eq!(step_idle(&mut w, a, &mut now, 900), 0);
    assert_eq!(w.register_view(a).box_count, 0);

    // Brief 2-second move followed by 15 minutes idle: only counts during the grace window,
    // never reaches 10 minutes.
    assert_eq!(step_active(&mut w, a, &mut now, 2), 0);
    assert_eq!(step_idle(&mut w, a, &mut now, 900), 0);
    assert_eq!(w.register_view(a).box_count, 0);
    assert!(!w.register_view(a).present_today);
}

#[test]
fn missed_days_keep_the_place() {
    let (mut w, a, mut now) = new_world(DAY0_MS + 3_600_000);

    // Day 0: ticks box 1.
    assert_eq!(step_active(&mut w, a, &mut now, 600), 1);
    assert_eq!(w.register_view(a).box_count, 1);

    // Skip days 1 and 2; return on day 3.
    now = DAY0_MS + 3 * DAY_MS + 3_600_000;
    w.set_clock(now);
    let v = w.register_view(a);
    assert_eq!(v.box_count, 1);
    assert!(!v.present_today);
    assert_eq!(v.mins_left, 10);

    // Day 3: ticks box 2 (not reset to 1!), paying soot x4 and scrap x6.
    assert_eq!(step_active(&mut w, a, &mut now, 600), 1);
    assert_eq!(w.register_view(a).box_count, 2);
    assert!(w.register_view(a).present_today);
    assert_eq!(
        material_count(&sheet(&w, a).inventory.materials, mat("soot")),
        4
    );
    assert_eq!(
        material_count(&sheet(&w, a).inventory.materials, mat("scrap")),
        6
    );
}

#[test]
fn paid_once_across_save_and_reload_on_same_day() {
    let (mut w1, a1, mut now) = new_world(DAY0_MS + 7_200_000);
    let gold0 = gold(&w1, a1);

    // Play 6 active minutes in zone 1, then save and reload into zone 2 on the same day.
    assert_eq!(step_active(&mut w1, a1, &mut now, 360), 0);
    let saved_sheet = *sheet(&w1, a1);
    let saved_log = *w1.quests(a1).unwrap();
    let saved_goods = *w1.goods(a1).unwrap();

    let (mut w2, a2, _) = new_world(now);
    w2.leave(a2);
    let a2 = w2.join_avatar(&saved_sheet, 0.0, 0.0).expect("rejoin");
    w2.set_goods(a2, &saved_goods);
    w2.set_quests(a2, &saved_log);

    // Remaining 4 active minutes finish box 1.
    assert_eq!(w2.register_view(a2).mins_left, 4);
    assert_eq!(step_active(&mut w2, a2, &mut now, 240), 1);
    assert_eq!(w2.register_view(a2).box_count, 1);
    assert!(w2.register_view(a2).present_today);
    assert_eq!(gold(&w2, a2) - gold0, 30);

    // Save again after payout, reload into zone 3 on the same day, play 15 more active minutes.
    let saved_sheet2 = *sheet(&w2, a2);
    let saved_log2 = *w2.quests(a2).unwrap();
    let saved_goods2 = *w2.goods(a2).unwrap();

    let (mut w3, a3, _) = new_world(now);
    w3.leave(a3);
    let a3 = w3.join_avatar(&saved_sheet2, 0.0, 0.0).expect("rejoin 2");
    w3.set_goods(a3, &saved_goods2);
    w3.set_quests(a3, &saved_log2);

    assert!(w3.register_view(a3).present_today);
    assert_eq!(step_active(&mut w3, a3, &mut now, 900), 0);
    assert_eq!(w3.register_view(a3).box_count, 1);
    assert_eq!(gold(&w3, a3) - gold0, 30);
    assert_eq!(
        material_count(&sheet(&w3, a3).inventory.materials, mat("tonic_minor")),
        3
    );
}

#[test]
fn full_bag_drops_bound_class_weapon_at_feet() {
    let (mut w, a, mut now) = new_world(DAY0_MS + 3_600_000);
    let mut s = *sheet(&w, a);
    // Fill every bag slot.
    for slot in 0..BAG_SIZE {
        s.inventory.bag[slot] = Some(ItemInstance::new(
            10_000 + slot as u64,
            ItemBaseId(0),
            Rarity::Common,
            1,
        ));
    }
    w.leave(a);
    let a = w.join_avatar(&s, 0.0, 0.0).expect("rejoin");

    // Advance counter to 6 boxes done so today is box 7 (welcome week Rare weapon).
    let mut log = QuestLog::new();
    let box_c = db().register.box_counter.unwrap().index();
    log.counters[box_c] = 6;
    w.set_quests(a, &log);

    let drops_before = w.drops().len();
    assert_eq!(step_active(&mut w, a, &mut now, 600), 1);
    assert_eq!(w.register_view(a).box_count, 7);

    // Bag was full, so the rolled Rare weapon must land on the ground as a personal drop for `a`.
    assert_eq!(w.drops().len(), drops_before + 1);
    let drop = w.drops().last().expect("drop on ground");
    assert_eq!(drop.owner, a);
    match drop.payload {
        DropPayload::Item(it) => {
            assert_eq!(it.rarity, Rarity::Rare);
            assert!(it.bound, "Register gear reward must be bound");
            let cls = db().classes.get(s.class_id.index()).unwrap();
            let base = db().item_bases.get(it.base.index()).unwrap();
            assert!(
                usable_by(cls, it.base, base),
                "Box 7 weapon must be usable by hero's class"
            );
        }
        other => panic!("expected rolled item drop, got {other:?}"),
    }
}

#[test]
fn sheet_wraps_after_box_28_and_grants_first_sheet_title() {
    let (mut w, a, mut now) = new_world(DAY0_MS + 3_600_000);
    let mut log = QuestLog::new();
    let box_c = db().register.box_counter.unwrap().index();
    log.counters[box_c] = 27;
    w.set_quests(a, &log);

    // Day 0: box 28 of first sheet -> grants title `on_the_register` and 1 fixative.
    assert_eq!(step_active(&mut w, a, &mut now, 600), 1);
    assert_eq!(w.register_view(a).box_count, 28);
    assert!(w.register_view(a).present_today);
    let title_idx = db().titles.find("on_the_register").unwrap();
    assert!(
        w.quests(a).unwrap().titles.has(title_idx),
        "Box 28 of first sheet must grant the title"
    );
    assert_eq!(
        material_count(&sheet(&w, a).inventory.materials, mat("fixative")),
        1
    );

    // Next day: wraps to box 1 of repeat sheet (gold 40 x band 1 = 40).
    now = DAY0_MS + DAY_MS + 3_600_000;
    w.set_clock(now);
    let v_next = w.register_view(a);
    assert_eq!(v_next.box_count, 28);
    assert!(!v_next.present_today);
    assert_eq!(v_next.mins_left, 10);

    let gold_before = gold(&w, a);
    assert_eq!(step_active(&mut w, a, &mut now, 600), 1);
    assert_eq!(w.register_view(a).box_count, 29);
    assert!(w.register_view(a).present_today);
    assert_eq!(gold(&w, a) - gold_before, 40);
}
