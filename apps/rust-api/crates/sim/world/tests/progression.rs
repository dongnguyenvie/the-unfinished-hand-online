//! Progression (MMO P17, `docs/specs/mmo.md` §13.1–§13.3): points per level, the sage's
//! respecs, loadouts, mastery, rested xp, AFK meditation, and zero allocation.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use allocation_counter::measure;
use rb_sim_content::common::{Attr, BaseSlot, MonsterRank};
use rb_sim_content::ids::{ClassId, MasteryNodeId, MonsterId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::EquipSlot;
use rb_sim_world::rpg::items::ItemInstance;
use rb_sim_world::rpg::mastery::{MasteryAlloc, can_allocate_mastery, mastery_valid, node_open_to};
use rb_sim_world::rpg::stats::{Attributes, xp_to_next};
use rb_sim_world::rpg::tree::{NodeIndex, build_tree, can_allocate, points_spent};
use rb_sim_world::zone::systems::progression::{
    self, OUT_OF_COMBAT_S, mastery_points, node_refund_cost, respec_cost, rested_after,
    skill_points,
};
use rb_sim_world::zone::systems::vendors::{InvOp, OpResult, VendorOp};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    InputFrame, ProgressOp, ProgressState, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind,
    ZoneWorld,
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

fn db() -> &'static ContentDb {
    &CONTENT.db
}

/// The 256 × 256 rect around Hearthmere: a safe town with its warden at the origin.
static RECT: LazyLock<ZoneTerrain> = LazyLock::new(|| {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
});

const WARDEN: u8 = 1;
const SMITH: u8 = 2;

fn zone(afk_xp: bool) -> ZoneWorld {
    let cfg = ZoneConfig {
        spawning: false,
        afk_xp,
        ..ZoneConfig::overworld(7)
    };
    ZoneWorld::new(cfg, db(), RECT.clone()).unwrap()
}

fn sheet(level: u8) -> CharacterSheet {
    let cid = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut rng = Pcg32::new(3, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid);
    s.level = level;
    s
}

fn npc(w: &ZoneWorld, role: u8) -> u16 {
    w.npcs()
        .list
        .iter()
        .position(|n| n.role == role)
        .expect("a town npc") as u16
}

/// Joins next to the site NPC with `role`, inside the town.
fn join_at(w: &mut ZoneWorld, sheet: &CharacterSheet, role: u8) -> (u16, u16) {
    let n = npc(w, role);
    let (x, z) = (w.npcs().list[n as usize].x, w.npcs().list[n as usize].z);
    let a = w.join_avatar(sheet, x + 0.5, z).unwrap();
    w.tick();
    assert!(w.avatars().life[a as usize].safe, "the town is safe");
    (a, n)
}

fn send(w: &mut ZoneWorld, a: u16, kind: ZoneCommandKind) {
    w.apply(&[ZoneCommand { avatar: a, kind }]);
    w.tick();
}

fn op(w: &mut ZoneWorld, a: u16, op: ProgressOp) -> (OpResult, u32) {
    send(w, a, ZoneCommandKind::Progress(op));
    let out = w.outcomes().last().copied().expect("one outcome");
    assert_eq!((out.avatar, out.op), (a, op.code()));
    (out.result, out.value)
}

fn sh(w: &ZoneWorld, a: u16) -> CharacterSheet {
    w.avatars().sheet[a as usize]
}

fn state(w: &ZoneWorld, a: u16) -> ProgressState {
    *w.progression(a).unwrap()
}

fn set_gold(w: &mut ZoneWorld, a: u16, gold: u32) {
    let mut g = *w.goods(a).unwrap();
    g.gold = gold;
    w.set_goods(a, &g);
}

fn gold(w: &ZoneWorld, a: u16) -> u32 {
    w.goods(a).unwrap().gold
}

/// The first tree node a point may go into.
fn open_node(w: &ZoneWorld, a: u16) -> NodeIndex {
    let s = sh(w, a);
    let tree = build_tree(db(), s.class_id);
    tree.nodes()
        .iter()
        .find(|n| {
            s.tree.rank(n.index) == 0
                && can_allocate(db(), &tree, &s.tree, n.index, skill_points(&s)).is_ok()
        })
        .expect("an open node")
        .index
}

/// Open ground far from the town's safe area, with a monster to kill beside the avatar.
fn wild(w: &ZoneWorld) -> (f32, f32) {
    let t = w.terrain();
    for r in 40..60 {
        for k in 0..64 {
            let (s, c) = rb_sim_math::sin_cos(k as f32 / 64.0 * std::f32::consts::TAU);
            let (x, z) = (c * r as f32 * 2.0, s * r as f32 * 2.0);
            let clear = t.sites().iter().all(|st| {
                st.safe <= 0.0
                    || (st.x - x) * (st.x - x) + (st.z - z) * (st.z - z)
                        > (st.safe + 8.0) * (st.safe + 8.0)
            });
            if clear
                && (-4..=4).all(|i| {
                    (-4..=4).all(|j| t.is_walkable(x + i as f32 * 2.0, z + j as f32 * 2.0))
                })
            {
                return (x, z);
            }
        }
    }
    panic!("no wild ground")
}

/// What killing one level-1 monster did.
#[derive(Default)]
struct Kill {
    xp: u64,
    rested: u64,
    level_ups: usize,
    mastery_ups: usize,
}

/// Joins `sheet` in the wild with `progress` and `xp` into its level, then kills a sproutling.
fn kill_one(sheet: &CharacterSheet, xp: u32, progress: ProgressState) -> (ZoneWorld, u16, Kill) {
    let mut w = zone(false);
    let (x, z) = wild(&w);
    let a = w.join_avatar(sheet, x, z).unwrap();
    w.restore_avatar(a, xp, f32::MAX, 0.0);
    w.set_progression(a, &progress);
    let def = MonsterId(db().monsters.find("sproutling").unwrap() as u16);
    let m = w
        .spawn_monster(def, MonsterRank::Normal, 1, x + 1.2, z)
        .unwrap();
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Target {
            target: Some(m),
            pursue: true,
        },
    }]);
    let mut got = Kill::default();
    for _ in 0..20 * 60 {
        w.tick();
        let mut dead = false;
        for e in w.events() {
            match e.kind {
                ZoneEventKind::Xp => {
                    got.xp += u64::from(e.value);
                    got.rested += e.a as u64;
                }
                ZoneEventKind::LevelUp => got.level_ups += 1,
                ZoneEventKind::MasteryUp => got.mastery_ups += 1,
                ZoneEventKind::Kill => dead = true,
                _ => {}
            }
        }
        if dead {
            return (w, a, got);
        }
    }
    panic!("the monster did not die")
}

#[test]
fn a_level_up_gives_a_skill_point_and_five_stat_points() {
    let s = sheet(1);
    let (w, a, got) = kill_one(&s, xp_to_next(1) - 1, ProgressState::default());
    assert_eq!(got.level_ups, 1);
    let after = sh(&w, a);
    assert_eq!(after.level, 2);
    assert_eq!(after.stat_points, 5);
    assert_eq!(skill_points(&after), skill_points(&s) + 1);
}

#[test]
fn a_loaded_sheet_is_made_legal() {
    let mut s = sheet(10);
    s.stat_points = 999;
    s.attributes.might = 5;
    s.mastery_level = 4;
    progression::reconcile(db(), &mut s);
    assert_eq!((s.stat_points, s.mastery_level), (40, 0));

    // More spent than earned takes everything back.
    s.attributes.might = 46;
    progression::reconcile(db(), &mut s);
    assert_eq!((s.attributes, s.stat_points), (Attributes::ZERO, 45));

    // More board points than mastery levels clears the boards.
    let mut s = sheet(99);
    s.mastery_level = 1;
    s.mastery.set_rank(MasteryNodeId(0), 2);
    progression::reconcile(db(), &mut s);
    assert_eq!((s.mastery_level, s.mastery.spent()), (1, 0));
}

#[test]
fn points_are_spent_and_taken_back_at_the_sage() {
    let mut w = zone(false);
    let (a, sage) = join_at(&mut w, &sheet(30), WARDEN);
    let before = sh(&w, a);
    assert_eq!(before.stat_points, 145);

    let might = ProgressOp::SpendStat {
        attr: Attr::Might,
        points: 100,
    };
    let armor = w.avatars().build[a as usize].derived.armor;
    assert_eq!(op(&mut w, a, might), (OpResult::Ok, 0));
    assert!(w.avatars().build[a as usize].derived.armor > armor);
    assert_eq!(op(&mut w, a, might).0, OpResult::NoPoints);

    let node = open_node(&w, a);
    assert_eq!(
        op(&mut w, a, ProgressOp::LearnSkill { node }).0,
        OpResult::Ok
    );
    assert_eq!(skill_points(&sh(&w, a)), skill_points(&before) - 1);

    // One node, at the sage, for gold; less than a full respec.
    let full = respec_cost(db(), 30);
    let one = node_refund_cost(db(), 30);
    assert_eq!((full, one), (90, 9));
    assert_eq!(respec_cost(db(), 19), 0);
    set_gold(&mut w, a, 0);
    let refund = ProgressOp::RefundSkill { npc: sage, node };
    assert_eq!(op(&mut w, a, refund).0, OpResult::NoGold);
    assert_eq!(sh(&w, a).tree.rank(node), 1, "a refusal changes nothing");
    set_gold(&mut w, a, 1000);
    assert_eq!(op(&mut w, a, refund), (OpResult::Ok, one));
    assert_eq!(sh(&w, a).tree, before.tree);

    assert_eq!(
        op(&mut w, a, ProgressOp::RespecStats { npc: sage }),
        (OpResult::Ok, full)
    );
    assert_eq!(sh(&w, a).stat_points, 145);
    assert_eq!(gold(&w, a), 1000 - one - full);

    let node = open_node(&w, a);
    op(&mut w, a, ProgressOp::LearnSkill { node });
    assert_eq!(
        op(&mut w, a, ProgressOp::RespecSkills { npc: sage }),
        (OpResult::Ok, full)
    );
    let after = sh(&w, a);
    assert!(points_spent(&after.tree) > 0, "the starting skills stay");
    assert!(after.bar.iter().any(Option::is_some));

    // Only next to the sage.
    let mut w = zone(false);
    let (a, smith) = join_at(&mut w, &sheet(30), SMITH);
    assert_eq!(
        op(&mut w, a, ProgressOp::RespecSkills { npc: smith }).0,
        OpResult::WrongVendor
    );
    assert_eq!(
        op(&mut w, a, ProgressOp::RespecSkills { npc: sage }).0,
        OpResult::NotNearVendor
    );
}

#[test]
fn loadouts_hold_the_bar_and_gear_and_never_return_points() {
    let mut s = sheet(30);
    let base = db().classes.get(s.class_id.index()).unwrap().gear[0];
    let mut spare = ItemInstance::new(9_001, base, rb_sim_content::common::Rarity::Common, 1);
    spare.fresh = false;
    s.inventory.bag[0] = Some(spare);
    let (slot, worn) = s
        .inventory
        .equipment
        .iter()
        .find(|(_, i)| i.base == base)
        .map(|(s, i)| (s, i.uid))
        .unwrap();
    assert_eq!(slot, EquipSlot::Mainhand);

    let mut w = zone(false);
    let (a, sage) = join_at(&mut w, &s, WARDEN);
    let save = |slot| ProgressOp::SaveLoadout { slot };
    let switch = |slot| ProgressOp::SwitchLoadout { slot };
    assert_eq!(op(&mut w, a, switch(0)).0, OpResult::NothingThere);
    assert_eq!(op(&mut w, a, save(2)).0, OpResult::WrongSlot);

    // Saved before any point is spent, with a learned skill on the second slot.
    assert_eq!(op(&mut w, a, save(0)).0, OpResult::Ok);
    let first = sh(&w, a);

    let node = open_node(&w, a);
    op(&mut w, a, ProgressOp::LearnSkill { node });
    let might = ProgressOp::SpendStat {
        attr: Attr::Might,
        points: 70,
    };
    op(&mut w, a, might);
    let mut changed = sh(&w, a);
    changed.inventory.equipment.set(slot, Some(spare));
    changed.inventory.bag[0] = first.inventory.equipment.get(slot).copied();
    changed.bar.reverse();
    w.set_sheet(a, &changed);
    assert_eq!(op(&mut w, a, save(1)).0, OpResult::Ok);
    let second = sh(&w, a);

    // Back to the early loadout: bar and gear return, every point stays spent.
    set_gold(&mut w, a, 5);
    assert_eq!(op(&mut w, a, switch(0)), (OpResult::Ok, 0));
    let now = sh(&w, a);
    assert_eq!(now.bar, first.bar);
    assert_eq!(now.inventory.equipment.get(slot).unwrap().uid, worn);
    assert_eq!(
        (now.tree, now.attributes, now.stat_points),
        (second.tree, second.attributes, second.stat_points)
    );
    assert_eq!(skill_points(&now), skill_points(&second));
    assert_eq!(gold(&w, a), 5);
    assert_eq!(op(&mut w, a, switch(1)).0, OpResult::Ok);
    assert_eq!(sh(&w, a).bar, second.bar);
    assert_eq!(sh(&w, a).inventory.equipment.get(slot).unwrap().uid, 9_001);

    // A skill taken back since the save is not put on the bar again.
    set_gold(&mut w, a, 1000);
    op(&mut w, a, ProgressOp::RespecSkills { npc: sage });
    let respecced = sh(&w, a);
    assert_eq!(op(&mut w, a, switch(1)).0, OpResult::Ok);
    let tree = build_tree(db(), respecced.class_id);
    assert_eq!(sh(&w, a).tree, respecced.tree);
    assert!(sh(&w, a).bar.iter().flatten().all(|&skill| {
        let n = tree.find_skill_node(skill).unwrap();
        respecced.tree.rank(n) > 0
    }));
}

/// A switch right after damage is refused until `OUT_OF_COMBAT_S` passed: `last` is the tick of
/// the last damage and the world's next tick is `last + 1`.
fn switch_waits_out_combat(w: &mut ZoneWorld, a: u16, last: u64) {
    let switch = ProgressOp::SwitchLoadout { slot: 0 };
    let ready = last + OUT_OF_COMBAT_S * 20;
    while w.tick_count() < ready - 1 {
        w.tick();
    }
    assert_eq!(op(w, a, switch).0, OpResult::InCombat);
    assert_eq!(op(w, a, switch).0, OpResult::Ok);
}

#[test]
fn switching_loadouts_waits_five_seconds_after_damage() {
    // Damage dealt (the sproutling dies before it can matter), outside any safe area.
    let (mut w, a, _) = kill_one(&sheet(30), 0, ProgressState::default());
    assert!(!w.avatars().life[a as usize].safe);
    assert_eq!(
        op(&mut w, a, ProgressOp::SaveLoadout { slot: 0 }).0,
        OpResult::Ok
    );
    let last = w.tick_count() - 2;
    switch_waits_out_combat(&mut w, a, last);

    // Damage taken by an avatar that does nothing.
    let mut w = zone(false);
    let (x, z) = wild(&w);
    let a = w.join_avatar(&sheet(30), x, z).unwrap();
    assert_eq!(
        op(&mut w, a, ProgressOp::SaveLoadout { slot: 0 }).0,
        OpResult::Ok
    );
    assert_eq!(
        op(&mut w, a, ProgressOp::SwitchLoadout { slot: 0 }).0,
        OpResult::Ok,
        "a fresh join is not in combat"
    );
    // A sproutling waits to be hit; a bristlehog does not.
    let def = MonsterId(db().monsters.find("bristlehog").unwrap() as u16);
    w.spawn_monster(def, MonsterRank::Normal, 30, x + 1.2, z)
        .unwrap();
    let hit = (0..20 * 30).any(|_| {
        w.tick();
        w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::Damage && e.other == a)
    });
    assert!(hit, "the monster never hit");
    assert_eq!(
        op(&mut w, a, ProgressOp::SwitchLoadout { slot: 0 }).0,
        OpResult::InCombat
    );
}

#[test]
fn every_operation_has_its_own_code() {
    let slot = EquipSlot::Helm;
    let mut codes: Vec<u16> = Vec::new();
    codes.extend(
        [
            InvOp::Equip { bag: 0, slot: None },
            InvOp::Unequip { slot, to: None },
            InvOp::Move { from: 0, to: 1 },
            InvOp::Sort,
            InvOp::Junk { bag: 0, junk: true },
            InvOp::Discard { bag: 0 },
        ]
        .map(|o| o.code()),
    );
    codes.extend(
        [
            VendorOp::Buy { item: 0 },
            VendorOp::Sell { bag: 0 },
            VendorOp::SellJunk,
            VendorOp::SellMaterials,
            VendorOp::BuyBack { item: 0 },
            VendorOp::Repair { slot },
            VendorOp::RepairAll,
            VendorOp::Salvage { bag: 0 },
            VendorOp::Refill,
            VendorOp::BrewTonic,
            VendorOp::Gamble {
                slot: BaseSlot::Helm,
            },
            VendorOp::Tonic { boon: 0 },
        ]
        .map(|o| o.code()),
    );
    let node = NodeIndex(0);
    let npc = 0;
    codes.extend(
        [
            ProgressOp::LearnSkill { node },
            ProgressOp::SpendStat {
                attr: Attr::Mind,
                points: 1,
            },
            ProgressOp::SetBar {
                slot: 0,
                skill: None,
            },
            ProgressOp::SpendMastery {
                node: MasteryNodeId(0),
            },
            ProgressOp::RefundSkill { npc, node },
            ProgressOp::RespecSkills { npc },
            ProgressOp::RespecStats { npc },
            ProgressOp::RespecMastery { npc },
            ProgressOp::SaveLoadout { slot: 0 },
            ProgressOp::SwitchLoadout { slot: 0 },
            ProgressOp::Meditate { on: true },
        ]
        .map(|o| o.code()),
    );
    let n = codes.len();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), n, "two operations share a code");
}

#[test]
fn xp_over_the_cap_fills_mastery() {
    let p = &db().progression;
    assert_eq!(p.mastery_xp_to_next(0), u64::from(xp_to_next(99)));
    let ten = (0..10)
        .fold(f64::from(xp_to_next(99)), |x, _| x * 1.05)
        .round() as u64;
    assert!(p.mastery_xp_to_next(10).abs_diff(ten) <= 1);
    assert_eq!(p.mastery_xp_to_next(300), 0);

    // The last level carries what is left over into mastery.
    let (w, a, got) = kill_one(&sheet(98), xp_to_next(98) - 1, ProgressState::default());
    assert_eq!(got.level_ups, 1);
    assert_eq!(sh(&w, a).level, 99);
    assert_eq!(state(&w, a).mastery_xp, got.xp - 1);

    let near = ProgressState {
        mastery_xp: u64::MAX,
        ..ProgressState::default()
    };
    let (w, a, got) = kill_one(&sheet(99), 0, near);
    assert_eq!(got.mastery_ups, 1);
    assert_eq!(sh(&w, a).mastery_level, 1);

    // At the mastery cap there is nothing left to gain, and the rested pool is kept.
    let mut capped = sheet(99);
    capped.mastery_level = 300;
    let rested = ProgressState {
        rested_xp: 50,
        ..ProgressState::default()
    };
    let (w, a, got) = kill_one(&capped, 0, rested);
    assert_eq!((got.xp, state(&w, a).rested_xp), (0, 50));
}

#[test]
fn mastery_points_go_on_the_boards() {
    let node = |k: &str| MasteryNodeId(db().mastery_nodes.find(k).unwrap() as u16);
    let boards = &db().mastery_boards;
    // Four shared boards; a class board is open to its class only, one per creatable class.
    assert_eq!(
        boards.rows().iter().filter(|b| b.class.is_none()).count(),
        4
    );
    assert_eq!(boards.len(), 9);
    let capacity: u32 = db()
        .mastery_nodes
        .rows()
        .iter()
        .map(|n| u32::from(n.max))
        .sum();
    assert!(capacity > 300, "the cap leaves a choice");

    let mut s = sheet(99);
    s.mastery_level = 32;
    let mut w = zone(false);
    let (a, sage) = join_at(&mut w, &s, WARDEN);
    let spend = |n| ProgressOp::SpendMastery { node: n };
    assert_eq!(
        op(&mut w, a, spend(node("final_draft"))).0,
        OpResult::Locked
    );
    // A warden cannot spend on the tamer's board.
    assert_eq!(op(&mut w, a, spend(node("heavy_inks"))).0, OpResult::Locked);
    let damage = w.avatars().build[a as usize].totals;
    for _ in 0..15 {
        assert_eq!(op(&mut w, a, spend(node("keen_point"))).0, OpResult::Ok);
    }
    assert_ne!(w.avatars().build[a as usize].totals, damage);
    assert_eq!(
        op(&mut w, a, spend(node("keen_point"))).0,
        OpResult::MaxRank
    );
    for _ in 0..15 {
        assert_eq!(op(&mut w, a, spend(node("fine_nib"))).0, OpResult::Ok);
    }
    assert_eq!(op(&mut w, a, spend(node("final_draft"))).0, OpResult::Ok);
    assert_eq!(op(&mut w, a, spend(node("deep_stroke"))).0, OpResult::Ok);
    assert_eq!(mastery_points(&sh(&w, a)), 0);
    assert_eq!(
        op(&mut w, a, spend(node("deep_stroke"))).0,
        OpResult::NoPoints
    );

    set_gold(&mut w, a, 10_000);
    assert_eq!(
        op(&mut w, a, ProgressOp::RespecMastery { npc: sage }),
        (OpResult::Ok, respec_cost(db(), 99))
    );
    assert_eq!(mastery_points(&sh(&w, a)), 32);
}

#[test]
fn a_class_board_is_open_only_to_its_class() {
    let node = |k: &str| MasteryNodeId(db().mastery_nodes.find(k).unwrap() as u16);
    let class = |k: &str| ClassId(db().classes.find(k).unwrap() as u16);
    let boards = &db().mastery_boards;
    let mut owners = Vec::new();
    for (i, n) in db().mastery_nodes.rows().iter().enumerate() {
        let Some(owner) = boards.get(n.board.index()).unwrap().class else {
            for c in 0..db().classes.len() {
                assert!(node_open_to(db(), i, ClassId(c as u16)), "{}", n.key);
            }
            continue;
        };
        owners.push(owner);
        for c in 0..db().classes.len() {
            let c = ClassId(c as u16);
            assert_eq!(node_open_to(db(), i, c), c == owner, "{}", n.key);
        }
    }
    owners.sort_unstable_by_key(|c| c.0);
    owners.dedup();
    assert_eq!(
        owners.len(),
        5,
        "the Bestiary and the four boards of content variety"
    );

    // Every class board can be filled from an empty one, gate by gate.
    for (b, board) in boards.rows().iter().enumerate() {
        if board.class.is_none() {
            continue;
        }
        let mut alloc = MasteryAlloc::new();
        let own: Vec<usize> = (0..db().mastery_nodes.len())
            .filter(|&i| db().mastery_nodes.rows()[i].board.index() == b)
            .collect();
        let mut spent = 0u32;
        loop {
            let next = own
                .iter()
                .map(|&i| MasteryNodeId(i as u16))
                .find(|&n| can_allocate_mastery(db(), &alloc, n, 300).is_ok());
            let Some(n) = next else { break };
            alloc.set_rank(n, alloc.rank(n) + 1);
            spent += 1;
        }
        let full: u32 = own
            .iter()
            .map(|&i| u32::from(db().mastery_nodes.rows()[i].max))
            .sum();
        assert_eq!(spent, full, "{}", board.key);
        assert!(mastery_valid(db(), &alloc, spent as u16));
        assert!(!mastery_valid(db(), &alloc, spent as u16 - 1));
    }

    // A warden spends on its own board through the zone, and not on the Glossator's.
    let mine = db()
        .mastery_nodes
        .rows()
        .iter()
        .position(|n| {
            n.requires_points == 0
                && boards.get(n.board.index()).unwrap().class == Some(class("warden"))
        })
        .unwrap();
    let theirs = db()
        .mastery_nodes
        .rows()
        .iter()
        .position(|n| {
            n.requires_points == 0
                && boards.get(n.board.index()).unwrap().class == Some(class("glossator"))
        })
        .unwrap();
    let mut s = sheet(99);
    s.mastery_level = 4;
    let mut w = zone(false);
    let (a, _) = join_at(&mut w, &s, WARDEN);
    let spend = |n: usize| ProgressOp::SpendMastery {
        node: MasteryNodeId(n as u16),
    };
    assert_eq!(op(&mut w, a, spend(mine)).0, OpResult::Ok);
    assert_ne!(op(&mut w, a, spend(theirs)).0, OpResult::Ok);
    assert_eq!(sh(&w, a).mastery.spent(), 1);

    // A load drops the ranks on another class's board and keeps the rest.
    let mut s = sheet(99);
    s.mastery_level = 4;
    s.mastery.set_rank(MasteryNodeId(theirs as u16), 1);
    s.mastery.set_rank(node("keen_point"), 1);
    progression::reconcile(db(), &mut s);
    assert_eq!(s.mastery.rank(MasteryNodeId(theirs as u16)), 0);
    assert_eq!(s.mastery.spent(), 1);
}

#[test]
fn rested_fills_offline_and_doubles_kill_xp() {
    const HOUR: u64 = 3_600_000;
    // 5 % of the level per 8 h, at most 150 % of it.
    assert_eq!(rested_after(db(), 1000, 0, 8 * HOUR), 50);
    assert_eq!(rested_after(db(), 1000, 10, 4 * HOUR), 35);
    assert_eq!(rested_after(db(), 1000, 0, 10_000 * HOUR), 1500);
    assert_eq!(rested_after(db(), 1000, 2000, 8 * HOUR), 2000);
    assert_eq!(rested_after(db(), 0, 7, u64::MAX), 7);

    let (_, _, plain) = kill_one(&sheet(5), 0, ProgressState::default());
    let rested = |pool| ProgressState {
        rested_xp: pool,
        ..ProgressState::default()
    };
    let (w, a, full) = kill_one(&sheet(5), 0, rested(1000));
    assert_eq!((full.xp, full.rested), (plain.xp * 2, plain.xp));
    assert_eq!(state(&w, a).rested_xp, 1000 - plain.xp);
    let (w, a, last) = kill_one(&sheet(5), 0, rested(1));
    assert_eq!((last.xp, state(&w, a).rested_xp), (plain.xp + 1, 0));
}

#[test]
fn meditation_is_off_unless_the_node_allows_it() {
    let on = ProgressOp::Meditate { on: true };
    let alt = ProgressState {
        account_max_level: 60,
        ..ProgressState::default()
    };
    let mut w = zone(false);
    let (a, _) = join_at(&mut w, &sheet(10), WARDEN);
    w.set_progression(a, &alt);
    assert_eq!(op(&mut w, a, on).0, OpResult::Disabled);

    // Only more than 5 levels under the account's highest.
    let mut w = zone(true);
    let (a, _) = join_at(&mut w, &sheet(55), WARDEN);
    w.set_progression(a, &alt);
    assert_eq!(op(&mut w, a, on).0, OpResult::TooHigh);

    let mut w = zone(true);
    let (a, _) = join_at(&mut w, &sheet(10), WARDEN);
    w.set_progression(a, &alt);
    // The town's own discovery xp comes first.
    for _ in 0..200 {
        w.tick();
    }
    let before = w.avatars().progress[a as usize].xp;
    assert_eq!(op(&mut w, a, on).0, OpResult::Ok);
    for _ in 0..20 * 600 {
        w.tick();
    }
    assert_eq!(state(&w, a).meditation_s, 600);
    assert_eq!(
        w.avatars().progress[a as usize].xp - before,
        xp_to_next(10) / 100
    );

    // Walking ends it.
    send(
        &mut w,
        a,
        ZoneCommandKind::Input(InputFrame {
            move_x: 1.0,
            move_z: 0.0,
            flags: 0,
        }),
    );
    assert!(
        w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::Meditation && e.value == 0)
    );
    for _ in 0..40 {
        w.tick();
    }
    assert!(state(&w, a).meditation_s <= 601);

    // The day's cap.
    let mut w = zone(true);
    let (a, _) = join_at(&mut w, &sheet(10), WARDEN);
    w.set_progression(
        a,
        &ProgressState {
            meditation_s: 14_400,
            ..alt
        },
    );
    assert_eq!(op(&mut w, a, on).0, OpResult::DailyCap);
}

#[test]
fn progression_does_not_allocate() {
    let mut s = sheet(99);
    s.mastery_level = 40;
    let mut w = zone(true);
    let (a, sage) = join_at(&mut w, &s, WARDEN);
    set_gold(&mut w, a, 100_000);
    let node = open_node(&w, a);
    let ops = [
        ProgressOp::SpendStat {
            attr: Attr::Mind,
            points: 5,
        },
        ProgressOp::LearnSkill { node },
        ProgressOp::SpendMastery {
            node: MasteryNodeId(0),
        },
        ProgressOp::SaveLoadout { slot: 0 },
        ProgressOp::RefundSkill { npc: sage, node },
        ProgressOp::RespecSkills { npc: sage },
        ProgressOp::RespecStats { npc: sage },
        ProgressOp::RespecMastery { npc: sage },
        ProgressOp::SwitchLoadout { slot: 0 },
        ProgressOp::SetBar {
            slot: 1,
            skill: None,
        },
    ];
    // Warm up the event and outcome buffers.
    w.tick();
    let info = measure(|| {
        for o in ops {
            w.apply(&[ZoneCommand {
                avatar: a,
                kind: ZoneCommandKind::Progress(o),
            }]);
            w.tick();
        }
    });
    assert_eq!(info.count_total, 0);
}
