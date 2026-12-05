//! Crafting, upgrading, imprinting, rerolling, socketing, codex, no-dupe, and zero-alloc tests
//! (MMO P19, `docs/specs/mmo.md` §13.6).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use allocation_counter::measure;
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{AspectId, ClassId, GemId, ItemBaseId, MaterialId, NpcId, RecipeId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{EquipSlot, add_gem, add_material, gem_count, material_count};
use rb_sim_world::rpg::items::{
    ItemInstance, ItemOrigin, RollOptions, RolledAffix, RolledAspect, armor_of, generate_item,
    item_effects, weapon_of,
};
use rb_sim_world::rpg::stats::StatId;
use rb_sim_world::zone::systems::crafting::{
    CraftOp, CraftProgress, MAX_CRAFT_LEDGER, add_socket_gold_cost, imprint_gold_cost,
    reroll_gold_cost, unsocket_gold_cost, upgrade_gold_cost,
};
use rb_sim_world::zone::systems::vendors::{self, Goods, OP_CRAFTING, OpResult};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld};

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

static RECT: LazyLock<ZoneTerrain> = LazyLock::new(|| {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
});

fn mat(key: &str) -> MaterialId {
    MaterialId(db().materials.find(key).unwrap() as u16)
}

fn gem(key: &str) -> GemId {
    GemId(db().gems.find(key).unwrap() as u16)
}

fn recipe(key: &str) -> RecipeId {
    RecipeId(db().recipes.find(key).unwrap() as u16)
}

fn aspect(key: &str) -> AspectId {
    AspectId(db().aspects.find(key).unwrap() as u16)
}

fn base(key: &str) -> ItemBaseId {
    ItemBaseId(db().item_bases.find(key).unwrap() as u16)
}

fn npc_id(key: &str) -> NpcId {
    NpcId(db().npcs.find(key).unwrap() as u16)
}

fn edit_sheet(w: &mut ZoneWorld, a: u16, f: impl FnOnce(&mut CharacterSheet)) {
    let mut s = w.avatars().sheet[a as usize];
    f(&mut s);
    w.set_sheet(a, &s);
}

fn set_bag(w: &mut ZoneWorld, a: u16, idx: usize, item: Option<ItemInstance>) {
    edit_sheet(w, a, |s| s.inventory.bag[idx] = item);
}

fn give_mat(w: &mut ZoneWorld, a: u16, id: MaterialId, n: u32) {
    edit_sheet(w, a, |s| add_material(&mut s.inventory.materials, id, n));
}

fn give_gem(w: &mut ZoneWorld, a: u16, id: GemId, n: u32) {
    edit_sheet(w, a, |s| add_gem(&mut s.inventory.gems, id, n));
}

struct Rig {
    w: ZoneWorld,
    a: u16,
    smith: u16,
    jeweller: u16,
}

fn setup(gold: u32) -> Rig {
    let mut cfg = ZoneConfig::overworld(DEFAULT_WORLD_SEED as u64);
    cfg.spawning = false;
    let mut w = ZoneWorld::new(cfg, db(), RECT.clone()).unwrap();
    let cid = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut rng = Pcg32::new(7, 1);
    let mut uid = 1;
    let sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid);
    let a = w.join_avatar(&sheet, 0.0, 0.0).unwrap();
    let mut g = Goods::new();
    g.gold = gold;
    w.set_goods(a, &g);
    let smith = w.spawn_npc(npc_id("tamsin"), 1.0, 0.0).unwrap();
    let jeweller = w.spawn_npc(npc_id("vesper"), -1.0, 0.0).unwrap();
    Rig {
        w,
        a,
        smith,
        jeweller,
    }
}

fn run_craft(w: &mut ZoneWorld, a: u16, op: CraftOp) -> (OpResult, u32) {
    let cmd = ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Craft(op),
    };
    w.apply(&[cmd]);
    w.tick();
    for e in w.events() {
        if e.kind == ZoneEventKind::OpResult && e.actor == a && (e.value as u16) == op.code() {
            let res = match e.flags {
                0 => OpResult::Ok,
                1 => OpResult::NothingThere,
                2 => OpResult::NotNearVendor,
                3 => OpResult::UnknownVendor,
                4 => OpResult::WrongVendor,
                5 => OpResult::NoGold,
                6 => OpResult::BagFull,
                7 => OpResult::NothingWorn,
                8 => OpResult::CannotEquip,
                9 => OpResult::WrongSlot,
                10 => OpResult::NothingToRepair,
                11 => OpResult::NothingToRefill,
                12 => OpResult::AtMaxTier,
                13 => OpResult::MissingMaterials,
                14 => OpResult::NoStock,
                15 => OpResult::BoonActive,
                16 => OpResult::Bound,
                17 => OpResult::NoRoom,
                27 => OpResult::WrongRarity,
                28 => OpResult::NoSockets,
                29 => OpResult::MaxSockets,
                20 => OpResult::Locked,
                33 => OpResult::Busy,
                _ => panic!("unexpected OpResult flag {}", e.flags),
            };
            return (res, e.a as u32);
        }
    }
    panic!("missing OpResult event for {:?}", op);
}

#[test]
fn salvage_unlocks_codex_and_grants_materials() {
    let mut r = setup(0);
    let asp = aspect("bulwark");
    let mut leg = ItemInstance::new(100, base("jerkin"), Rarity::Legendary, 20);
    leg.aspect = Some(RolledAspect { id: asp, roll: 500 });
    set_bag(&mut r.w, r.a, 0, Some(leg));

    let (res, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Salvage {
            npc: r.smith,
            bag: 0,
        },
    );
    assert_eq!(res, OpResult::Ok);
    assert!(r.w.avatars().sheet[r.a as usize].inventory.bag[0].is_none());
    assert!(r.w.craft_progress(r.a).unwrap().codex.has(asp));
    let mats = &r.w.avatars().sheet[r.a as usize].inventory.materials;
    assert!(material_count(mats, mat("inkstone")) >= 1);
    assert!(material_count(mats, mat("thread")) >= 2);
}

#[test]
fn craft_recipe_enforces_chapter_house_and_aspect_gates() {
    let mut r = setup(10_000);
    for key in ["scrap", "thread", "inkstone"] {
        give_mat(&mut r.w, r.a, mat(key), 50);
    }

    // Starter recipe works with no chapter/house.
    let (res, cost) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Craft {
            npc: r.smith,
            recipe: recipe("apprentice_sword"),
            aspect: None,
        },
    );
    assert_eq!(res, OpResult::Ok);
    assert!(cost > 0);
    let crafted = r.w.avatars().sheet[r.a as usize].inventory.bag[0].unwrap();
    assert_eq!(crafted.origin, ItemOrigin::Craft);
    assert_eq!(crafted.rarity, Rarity::Magic);

    // Chapter-gated recipe fails before chapter flag is set.
    let (res, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Craft {
            npc: r.smith,
            recipe: recipe("journeyman_sword"),
            aspect: None,
        },
    );
    assert_eq!(res, OpResult::Locked);

    // House-gated legendary recipe fails without chapter + house + codex aspect.
    let mut prog = CraftProgress::default();
    let ch_flag = db().chapters.get(0).unwrap().done_flag.index();
    prog.flags.set(ch_flag);
    prog.house = Some(db().houses.find("sepia").unwrap() as u8);
    prog.house_rep = 100;
    let asp = aspect("bulwark");
    prog.codex.set(asp);
    r.w.set_craft_progress(r.a, &prog);

    let (res, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Craft {
            npc: r.smith,
            recipe: recipe("sepia_amulet"),
            aspect: Some(asp),
        },
    );
    assert_eq!(res, OpResult::Ok);
    let leg = r.w.avatars().sheet[r.a as usize].inventory.bag[1].unwrap();
    assert_eq!(leg.rarity, Rarity::Legendary);
    assert_eq!(leg.aspect.unwrap().id, asp);
}

#[test]
fn imprint_promotes_rare_to_legendary() {
    let mut r = setup(5_000);
    give_mat(&mut r.w, r.a, mat("thread"), 20);
    give_mat(&mut r.w, r.a, mat("inkstone"), 10);

    let rare = ItemInstance::new(200, base("amulet"), Rarity::Rare, 15);
    set_bag(&mut r.w, r.a, 0, Some(rare));

    let asp = aspect("bulwark");
    let mut prog = CraftProgress::default();
    prog.codex.set(asp);
    r.w.set_craft_progress(r.a, &prog);

    let expected = imprint_gold_cost(Rarity::Rare, 15);
    let (res, cost) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Imprint {
            npc: r.smith,
            bag: 0,
            aspect: asp,
        },
    );
    assert_eq!(res, OpResult::Ok);
    assert_eq!(cost, expected);
    let out = r.w.avatars().sheet[r.a as usize].inventory.bag[0].unwrap();
    assert_eq!(out.rarity, Rarity::Legendary);
    assert_eq!(out.aspect.unwrap().id, asp);
}

#[test]
fn reroll_locks_slot_and_doubles_cost() {
    let mut r = setup(50_000);
    give_mat(&mut r.w, r.a, mat("thread"), 50);
    give_mat(&mut r.w, r.a, mat("inkstone"), 10);

    let a0 = db().affixes.find("might").unwrap() as u16;
    let a1 = db().affixes.find("life").unwrap() as u16;
    let item = ItemInstance::new(300, base("jerkin"), Rarity::Rare, 20).with_affixes(&[
        RolledAffix::new(rb_sim_content::ids::AffixId(a0), 1000),
        RolledAffix::new(rb_sim_content::ids::AffixId(a1), 2000),
    ]);
    set_bag(&mut r.w, r.a, 0, Some(item));

    let c1 = reroll_gold_cost(Rarity::Rare, 20, 0);
    let (res, cost1) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Reroll {
            npc: r.smith,
            bag: 0,
            affix: 0,
        },
    );
    assert_eq!(res, OpResult::Ok);
    assert_eq!(cost1, c1);

    // Trying to reroll slot 1 must be refused as Locked.
    let (res_lock, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Reroll {
            npc: r.smith,
            bag: 0,
            affix: 1,
        },
    );
    assert_eq!(res_lock, OpResult::Locked);

    // Rerolling slot 0 again costs double.
    let c2 = reroll_gold_cost(Rarity::Rare, 20, 1);
    assert_eq!(c2, c1 * 2);
    let (res2, cost2) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Reroll {
            npc: r.smith,
            bag: 0,
            affix: 0,
        },
    );
    assert_eq!(res2, OpResult::Ok);
    assert_eq!(cost2, c2);
}

#[test]
fn upgrade_scales_stats_and_ward_scroll_prevents_drop() {
    let mut r = setup(100_000);
    for key in [
        "soot",
        "scrap",
        "oak_gall",
        "thread",
        "lampblack",
        "inkstone",
        "fixative",
    ] {
        give_mat(&mut r.w, r.a, mat(key), 200);
    }

    let sword0 = ItemInstance::new(400, base("sword"), Rarity::Rare, 20);
    let base_dmg = weapon_of(db(), Some(&sword0)).unwrap();
    set_bag(&mut r.w, r.a, 0, Some(sword0));

    // +0 -> +4 are 100% guaranteed.
    for lvl in 1..=4 {
        let (res, cost) = run_craft(
            &mut r.w,
            r.a,
            CraftOp::Upgrade {
                npc: r.smith,
                bag: 0,
                use_ward: false,
            },
        );
        assert_eq!(res, OpResult::Ok);
        assert_eq!(cost, upgrade_gold_cost(lvl, 20));
    }
    let sword4 = r.w.avatars().sheet[r.a as usize].inventory.bag[0].unwrap();
    assert_eq!(sword4.upgrade, 4);
    let dmg4 = weapon_of(db(), Some(&sword4)).unwrap();
    assert!(dmg4.min > base_dmg.min && dmg4.max > base_dmg.max);

    // Set to +9 and attempt with ward scroll: even if it fails, level never drops below 9!
    let mut sword9 = sword4;
    sword9.upgrade = 9;
    set_bag(&mut r.w, r.a, 0, Some(sword9));
    open_upgrade_gate(&mut r.w, r.a);
    let fix_before = material_count(
        &r.w.avatars().sheet[r.a as usize].inventory.materials,
        mat("fixative"),
    );
    let (res, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Upgrade {
            npc: r.smith,
            bag: 0,
            use_ward: true,
        },
    );
    assert_eq!(res, OpResult::Ok);
    let after = r.w.avatars().sheet[r.a as usize].inventory.bag[0].unwrap();
    assert!(after.upgrade >= 9, "ward scroll prevented drop below +9");
    let fix_after = material_count(
        &r.w.avatars().sheet[r.a as usize].inventory.materials,
        mat("fixative"),
    );
    // The ward is used up only by the failure it saved.
    assert_eq!(fix_after, fix_before - u32::from(after.upgrade == 9));

    // Verify armor_of also scales with upgrade.
    let mut chest = ItemInstance::new(401, base("plating"), Rarity::Common, 20);
    let a0 = armor_of(db(), &chest);
    chest.upgrade = 10;
    let a10 = armor_of(db(), &chest);
    assert!(a10 > a0);
}

/// Sets the flag of the chapter before the one that opens `+7` (mmo.md §13.9).
fn open_upgrade_gate(w: &mut ZoneWorld, a: u16) {
    let ch = db()
        .chapters
        .rows()
        .iter()
        .find(|c| c.number + 1 == db().item_rules.crafting.upgrade_gate_chapter)
        .unwrap();
    let mut prog = *w.craft_progress(a).unwrap();
    prog.flags.set(ch.done_flag.index());
    w.set_craft_progress(a, &prog);
}

fn upgrade_mats(w: &mut ZoneWorld, a: u16) {
    for key in [
        "soot",
        "scrap",
        "oak_gall",
        "thread",
        "lampblack",
        "inkstone",
        "fixative",
    ] {
        give_mat(w, a, mat(key), 200);
    }
}

#[test]
fn upgrade_to_plus_seven_waits_for_chapter_three() {
    let mut r = setup(100_000);
    upgrade_mats(&mut r.w, r.a);
    let mut sword = ItemInstance::new(410, base("sword"), Rarity::Rare, 30);
    let gate_at = db().item_rules.crafting.upgrade_gate_at;
    sword.upgrade = gate_at - 1;
    set_bag(&mut r.w, r.a, 0, Some(sword));
    let op = CraftOp::Upgrade {
        npc: r.smith,
        bag: 0,
        use_ward: false,
    };
    let gold = r.w.goods(r.a).unwrap().gold;
    assert_eq!(run_craft(&mut r.w, r.a, op).0, OpResult::Locked);
    assert_eq!(
        r.w.goods(r.a).unwrap().gold,
        gold,
        "a locked upgrade costs nothing"
    );
    assert_eq!(
        r.w.avatars().sheet[r.a as usize].inventory.bag[0]
            .unwrap()
            .upgrade,
        gate_at - 1
    );

    open_upgrade_gate(&mut r.w, r.a);
    assert_eq!(run_craft(&mut r.w, r.a, op).0, OpResult::Ok);
}

#[test]
fn ward_is_kept_when_the_upgrade_holds() {
    let mut r = setup(1_000_000);
    upgrade_mats(&mut r.w, r.a);
    open_upgrade_gate(&mut r.w, r.a);
    let mut sword = ItemInstance::new(420, base("sword"), Rarity::Rare, 30);
    sword.upgrade = 7;
    let fixative = || mat("fixative");
    let mut held = 0;
    let mut failed = 0;
    let mut ledger = [Default::default(); MAX_CRAFT_LEDGER];
    for _ in 0..40 {
        // As a save would: a full ledger refuses the next op.
        r.w.drain_craft_ledger(r.a, &mut ledger);
        set_bag(&mut r.w, r.a, 0, Some(sword));
        let before = material_count(
            &r.w.avatars().sheet[r.a as usize].inventory.materials,
            fixative(),
        );
        let op = CraftOp::Upgrade {
            npc: r.smith,
            bag: 0,
            use_ward: true,
        };
        assert_eq!(run_craft(&mut r.w, r.a, op).0, OpResult::Ok);
        let after = r.w.avatars().sheet[r.a as usize].inventory.bag[0].unwrap();
        let spent = before
            - material_count(
                &r.w.avatars().sheet[r.a as usize].inventory.materials,
                fixative(),
            );
        if after.upgrade == 8 {
            held += 1;
            assert_eq!(spent, 0, "a success keeps the ward");
        } else {
            failed += 1;
            assert_eq!(after.upgrade, 7, "the ward stops the drop");
            assert_eq!(spent, 1, "a saved failure uses the ward");
        }
    }
    assert!(held > 0 && failed > 0, "{held} held, {failed} failed");
}

/// A full ledger refuses the next op (the item stays) instead of doing it without its row;
/// once the save drains the ledger, the op goes through.
#[test]
fn full_ledger_refuses_instead_of_dropping_rows() {
    let mut r = setup(0);
    let salvage = CraftOp::Salvage {
        npc: r.smith,
        bag: 0,
    };
    for k in 0..MAX_CRAFT_LEDGER as u64 {
        set_bag(
            &mut r.w,
            r.a,
            0,
            Some(ItemInstance::new(
                1000 + k,
                base("jerkin"),
                Rarity::Magic,
                5,
            )),
        );
        assert_eq!(run_craft(&mut r.w, r.a, salvage).0, OpResult::Ok);
    }
    let last = ItemInstance::new(2000, base("jerkin"), Rarity::Magic, 5);
    set_bag(&mut r.w, r.a, 0, Some(last));
    assert_eq!(run_craft(&mut r.w, r.a, salvage).0, OpResult::Busy);
    assert_eq!(
        r.w.avatars().sheet[r.a as usize].inventory.bag[0].map(|i| i.uid),
        Some(2000)
    );

    let mut ledger = [Default::default(); MAX_CRAFT_LEDGER];
    assert_eq!(r.w.drain_craft_ledger(r.a, &mut ledger), MAX_CRAFT_LEDGER);
    assert_eq!(run_craft(&mut r.w, r.a, salvage).0, OpResult::Ok);
    assert_eq!(r.w.drain_craft_ledger(r.a, &mut ledger), 1);
    assert_eq!(ledger[0].item_uid, 2000);
}

#[test]
fn salvage_returns_socketed_gems() {
    let mut r = setup(0);
    let grain = gem("vermilion_grain");
    let mut chest = ItemInstance::new(430, base("plating"), Rarity::Rare, 20);
    chest.socket_count = 2;
    chest.sockets[0] = Some(grain);
    chest.sockets[1] = Some(grain);
    set_bag(&mut r.w, r.a, 0, Some(chest));
    let op = CraftOp::Salvage {
        npc: r.smith,
        bag: 0,
    };
    assert_eq!(run_craft(&mut r.w, r.a, op).0, OpResult::Ok);
    assert_eq!(
        gem_count(&r.w.avatars().sheet[r.a as usize].inventory.gems, grain),
        2
    );
}

#[test]
fn imprint_rolls_the_aspect_value() {
    let mut r = setup(1_000_000);
    give_mat(&mut r.w, r.a, mat("thread"), 200);
    give_mat(&mut r.w, r.a, mat("inkstone"), 200);
    let asp = aspect("bulwark");
    let mut prog = CraftProgress::default();
    prog.codex.set(asp);
    r.w.set_craft_progress(r.a, &prog);
    let mut rolls = [0u16; 8];
    for (i, roll) in rolls.iter_mut().enumerate() {
        let rare = ItemInstance::new(440 + i as u64, base("amulet"), Rarity::Rare, 15);
        set_bag(&mut r.w, r.a, 0, Some(rare));
        let op = CraftOp::Imprint {
            npc: r.smith,
            bag: 0,
            aspect: asp,
        };
        assert_eq!(run_craft(&mut r.w, r.a, op).0, OpResult::Ok);
        *roll = r.w.avatars().sheet[r.a as usize].inventory.bag[0]
            .unwrap()
            .aspect
            .unwrap()
            .roll;
    }
    assert!(rolls.iter().any(|&x| x != rolls[0]), "{rolls:?}");
}

#[test]
fn fresh_items_roll_sockets_by_rarity() {
    let mut rng = Pcg32::new(11, 3);
    let mut most = [0u8; 5];
    for uid in 1..400u64 {
        for (i, rarity) in [
            Rarity::Common,
            Rarity::Magic,
            Rarity::Rare,
            Rarity::Legendary,
        ]
        .into_iter()
        .enumerate()
        {
            let item = generate_item(
                db(),
                &mut rng,
                uid * 8 + i as u64,
                &RollOptions {
                    ilvl: 30,
                    rarity: Some(rarity),
                    base: Some(base("plating")),
                    ..RollOptions::default()
                },
            );
            let [lo, hi] = db()
                .item_rules
                .rarities
                .iter()
                .find(|r| r.rarity == rarity)
                .unwrap()
                .sockets;
            assert!((lo..=hi).contains(&item.socket_count), "{rarity:?}");
            assert!(item.sockets.iter().all(Option::is_none));
            most[i] = most[i].max(item.socket_count);
        }
    }
    assert_eq!(most[0], 0, "common items have no socket");
    assert!(most[2] >= 2 && most[3] == 3, "{most:?}");
}

#[test]
fn sockets_gems_combine_and_build_stats() {
    let mut r = setup(50_000);
    give_mat(&mut r.w, r.a, mat("burin_point"), 5);
    let grain = gem("vermilion_grain");
    let chip = gem("vermilion_chip");
    give_gem(&mut r.w, r.a, grain, 4);

    let helm = ItemInstance::new(500, base("hood"), Rarity::Rare, 15);
    set_bag(&mut r.w, r.a, 0, Some(helm));

    // Combine 3 grains -> 1 chip.
    let (res, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::CombineGem {
            npc: r.jeweller,
            gem: grain,
        },
    );
    assert_eq!(res, OpResult::Ok);
    let gems = &r.w.avatars().sheet[r.a as usize].inventory.gems;
    assert_eq!(gem_count(gems, grain), 1);
    assert_eq!(gem_count(gems, chip), 1);

    // Add socket to helm.
    let (res, cost) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::AddSocket {
            npc: r.jeweller,
            bag: 0,
        },
    );
    assert_eq!(res, OpResult::Ok);
    assert_eq!(cost, add_socket_gold_cost(15));

    // Socket chip (free).
    let (res, cost) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::SocketGem {
            npc: r.jeweller,
            bag: 0,
            socket: 0,
            gem: chip,
        },
    );
    assert_eq!(res, OpResult::Ok);
    assert_eq!(cost, 0);
    let helm_socketed = r.w.avatars().sheet[r.a as usize].inventory.bag[0].unwrap();
    assert!(item_effects(db(), &helm_socketed).iter().any(|e| matches!(
        e,
        rb_sim_world::rpg::items::ResolvedEffect::Stat {
            stat: StatId::Might,
            value,
            ..
        } if (*value - 9.0).abs() < 0.01
    )));

    // Unsocket returns the chip for gold.
    let (res, cost) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::UnsocketGem {
            npc: r.jeweller,
            bag: 0,
            socket: 0,
        },
    );
    assert_eq!(res, OpResult::Ok);
    assert_eq!(cost, unsocket_gold_cost(2));
    assert_eq!(
        gem_count(&r.w.avatars().sheet[r.a as usize].inventory.gems, chip),
        1
    );
}

#[test]
fn no_material_or_gem_dupe_on_rejected_ops() {
    let mut r = setup(10); // Not enough gold for anything expensive.
    give_mat(&mut r.w, r.a, mat("burin_point"), 1);
    give_mat(&mut r.w, r.a, mat("soot"), 2);
    let grain = gem("vermilion_grain");
    give_gem(&mut r.w, r.a, grain, 3);

    let sword = ItemInstance::new(600, base("sword"), Rarity::Rare, 20);
    set_bag(&mut r.w, r.a, 0, Some(sword));

    // Rejected AddSocket (NoGold) must NOT consume burin_point.
    let (res, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::AddSocket {
            npc: r.jeweller,
            bag: 0,
        },
    );
    assert_eq!(res, OpResult::NoGold);
    assert_eq!(
        material_count(
            &r.w.avatars().sheet[r.a as usize].inventory.materials,
            mat("burin_point")
        ),
        1
    );

    // Rejected CombineGem (NoGold) must NOT consume grains.
    let (res, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::CombineGem {
            npc: r.jeweller,
            gem: grain,
        },
    );
    assert_eq!(res, OpResult::NoGold);
    assert_eq!(
        gem_count(&r.w.avatars().sheet[r.a as usize].inventory.gems, grain),
        3
    );

    // Rejected Upgrade (WrongVendor: at jeweller instead of smith) must NOT consume soot or gold.
    let (res, _) = run_craft(
        &mut r.w,
        r.a,
        CraftOp::Upgrade {
            npc: r.jeweller,
            bag: 0,
            use_ward: false,
        },
    );
    assert_eq!(res, OpResult::WrongVendor);
    assert_eq!(
        material_count(
            &r.w.avatars().sheet[r.a as usize].inventory.materials,
            mat("soot")
        ),
        2
    );
    assert_eq!(r.w.goods(r.a).unwrap().gold, 10);

    // Ledger must be empty since no op succeeded.
    let mut ledger = [Default::default(); 8];
    assert_eq!(r.w.drain_craft_ledger(r.a, &mut ledger), 0);
    assert_eq!(OP_CRAFTING, 0x0400);
    assert_eq!(vendors::OP_CRAFTING, 0x0400);
}

#[test]
fn crafting_ops_and_tick_allocate_zero_bytes() {
    let mut r = setup(50_000);
    give_mat(&mut r.w, r.a, mat("soot"), 20);
    give_mat(&mut r.w, r.a, mat("scrap"), 20);
    give_mat(&mut r.w, r.a, mat("burin_point"), 2);
    let grain = gem("vermilion_grain");
    give_gem(&mut r.w, r.a, grain, 4);
    let sword = ItemInstance::new(700, base("sword"), Rarity::Rare, 10);
    set_bag(&mut r.w, r.a, 0, Some(sword));

    let cmds = [
        ZoneCommand {
            avatar: r.a,
            kind: ZoneCommandKind::Craft(CraftOp::Upgrade {
                npc: r.smith,
                bag: 0,
                use_ward: false,
            }),
        },
        ZoneCommand {
            avatar: r.a,
            kind: ZoneCommandKind::Craft(CraftOp::AddSocket {
                npc: r.jeweller,
                bag: 0,
            }),
        },
        ZoneCommand {
            avatar: r.a,
            kind: ZoneCommandKind::Craft(CraftOp::SocketGem {
                npc: r.jeweller,
                bag: 0,
                socket: 0,
                gem: grain,
            }),
        },
        ZoneCommand {
            avatar: r.a,
            kind: ZoneCommandKind::Craft(CraftOp::CombineGem {
                npc: r.jeweller,
                gem: grain,
            }),
        },
    ];

    let info = measure(|| {
        r.w.apply(&cmds);
        r.w.tick();
    });
    assert_eq!(info.count_total, 0, "crafting tick allocated: {info:?}");
    let _ = EquipSlot::Mainhand;
}

/// Every regional recipe makes its base once its chapter is done, and is locked before.
#[test]
fn regional_recipes_craft_their_bases() {
    let regional: Vec<(RecipeId, usize)> = db()
        .recipes
        .rows()
        .iter()
        .enumerate()
        .filter(|(_, r)| r.key.starts_with("make_"))
        .map(|(i, r)| (RecipeId(i as u16), r.base.index()))
        .collect();
    assert_eq!(regional.len(), 35);
    for (id, base) in regional {
        let def = db().recipes.get(id.index()).unwrap();
        let mut r = setup(100_000);
        for m in &def.materials {
            give_mat(&mut r.w, r.a, m.material, m.count);
        }
        let op = CraftOp::Craft {
            npc: r.smith,
            recipe: id,
            aspect: None,
        };
        if let Some(chapter) = def.chapter {
            assert_eq!(
                run_craft(&mut r.w, r.a, op).0,
                OpResult::Locked,
                "{}",
                def.key
            );
            let mut progress = CraftProgress::default();
            progress.flags.set(
                db().chapters
                    .get(chapter.index())
                    .unwrap()
                    .done_flag
                    .index(),
            );
            r.w.set_craft_progress(r.a, &progress);
        }
        let (res, cost) = run_craft(&mut r.w, r.a, op);
        assert_eq!((res, cost), (OpResult::Ok, def.gold), "{}", def.key);
        let item = r.w.avatars().sheet[r.a as usize].inventory.bag[0].unwrap();
        assert_eq!(item.base.index(), base, "{}", def.key);
        assert_eq!(item.rarity, def.rarity, "{}", def.key);
        assert!(
            (def.ilvl[0]..=def.ilvl[1]).contains(&item.ilvl),
            "{}: ilvl {}",
            def.key,
            item.ilvl
        );
    }
}
