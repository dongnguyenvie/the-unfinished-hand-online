// Ported from Brushwild (MIT) src/game/rules/rules.test.ts — see THIRD_PARTY_NOTICES.md
//! Parity suite for `rb_sim_world::rpg`:
//! - every test from Brushwild's `src/game/rules/rules.test.ts`;
//! - exact golden values computed by the reference TypeScript implementation;
//! - MMO additions: synthetic allocated-attributes source (`mmo.md` §13.3) and
//!   Sacred/Ancestral item quality + `1.5×` greater affixes (`mmo.md` §13.4, §14.1);
//! - zero-heap-allocation verification across all `rpg` entry points.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::When;
use rb_sim_content::common::{BaseSlot, Difficulty, Element, Rarity, SkillCategory, SkillTag};
use rb_sim_content::ids::{
    AffixId, AspectId, BoonId, ClassId, ItemBaseId, MaterialId, SkillId, StatusId,
};
use rb_sim_content::items::ValueFormat;
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::{
    BuildInput, CharacterSheet, WhenState, compile_build, compile_build_with_tree, conds_changed,
};
use rb_sim_world::rpg::damage::{
    AttackerView, DefenderView, HitSpec, StatusInstance, armor_mitigation, circumstance,
    resolve_hit,
};
use rb_sim_world::rpg::inventory::{
    BAG_SIZE, EquipSlot, Inventory, STASH_TAB_SIZE, add_material, add_to_bag, compare_target,
    equip_from_bag, from_stash, material_count, sort_bag, spend_material, to_stash, unequip,
};
use rb_sim_world::rpg::items::{
    DropRank, ItemInstance, ItemQuality, ROLL_MAX, ResolvedEffect, RollOptions, RolledAffix,
    RolledAspect, WorldTier, affix_value, affix_value_unit, armor_of, aspect_value_unit, can_equip,
    generate_item, item_effects, item_power, required_level, roll_from_unit, salvage_yield,
    sell_value, weapon_of,
};
use rb_sim_world::rpg::loot::{DropContext, LootPayload, roll_drops};
use rb_sim_world::rpg::stats::{
    Attributes, ClassNumbers, ElementResists, HitCircumstance, Mod, POTION_MAX_CHARGES, StatId,
    Totals, damage_buckets, damage_stats, derive, level_at, stat_points_earned, xp_factor,
    xp_to_next,
};
use rb_sim_world::rpg::tree::{
    TreeAllocation, build_tree, can_allocate, can_refund, locked_nodes, points_earned,
    points_spent, refund_cost,
};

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

fn class_id(key: &str) -> ClassId {
    ClassId(db().classes.find(key).unwrap() as u16)
}

fn base_id(key: &str) -> ItemBaseId {
    ItemBaseId(db().item_bases.find(key).unwrap() as u16)
}

fn affix_id(key: &str) -> AffixId {
    AffixId(db().affixes.find(key).unwrap() as u16)
}

fn aspect_id(key: &str) -> AspectId {
    AspectId(db().aspects.find(key).unwrap() as u16)
}

fn skill_id(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

fn status_id(key: &str) -> StatusId {
    StatusId(db().statuses.find(key).unwrap() as u16)
}

fn mat_id(key: &str) -> MaterialId {
    MaterialId(db().materials.find(key).unwrap() as u16)
}

fn boon_id(key: &str) -> BoonId {
    BoonId(db().boons.find(key).unwrap() as u16)
}

fn assert_close(actual: f32, expected: f32, eps: f32, label: &str) {
    assert!(
        (actual - expected).abs() <= eps,
        "{label}: got {actual}, expected {expected} (eps {eps})"
    );
}

// ---- Ported from Brushwild `rules.test.ts`: stats ----------------------------------------------

#[test]
fn rpg_stats_sums_adds_and_multiplies_mores() {
    let mut t = Totals::new();
    t.apply(Mod::add(StatId::DmgFire, 0.2), 1.0);
    t.apply(Mod::add(StatId::DmgFire, 0.2), 1.0);
    t.apply(Mod::more(StatId::DmgFire, 0.2), 1.0);
    t.apply(Mod::more(StatId::DmgFire, 0.2), 1.0);
    let stats = damage_stats(
        Element::Fire,
        &[SkillTag::Core],
        &HitCircumstance::default(),
    );
    let b = damage_buckets(&t, &stats);
    assert_close(b.inc, 0.4, 1e-6, "inc");
    assert_close(b.more, 1.44, 1e-6, "more");
}

#[test]
fn rpg_stats_level_1_hero_health_and_main_mult() {
    let cls = db().classes.get(class_id("warden").index()).unwrap();
    let d = derive(&Totals::new(), ClassNumbers::from_class(cls), 1, None);
    assert!(
        d.max_life > 120 && d.max_life < 150,
        "max_life={}",
        d.max_life
    );
    assert_eq!(d.max_life, 133);
    assert_close(d.main_mult, 1.1, 1e-6, "main_mult");
}

#[test]
fn rpg_stats_caps_resistances_and_xp_curve_rises() {
    let mut t = Totals::new();
    t.apply(Mod::add(StatId::ResistAll, 2.0), 1.0);
    let cls = db().classes.get(class_id("emberwright").index()).unwrap();
    let d = derive(&t, ClassNumbers::from_class(cls), 10, None);
    assert_close(d.resist.fire, 0.7, 1e-6, "resist.fire cap");
    for l in 1..50u8 {
        assert!(xp_to_next(l + 1) > xp_to_next(l));
    }
}

// ---- Ported from Brushwild `rules.test.ts`: damage ---------------------------------------------

#[test]
fn rpg_damage_vulnerable_enemies_take_20_pct_more() {
    let att = AttackerView {
        level: 10,
        totals: None,
        main_mult: 1.0,
        crit_chance: 0.0,
        crit_mult: 1.5,
        hp_frac: 1.0,
        is_player: true,
    };
    let def = DefenderView {
        level: 10,
        armor: 0.0,
        resist: ElementResists::default(),
        taken: 1.0,
        dodge: 0.0,
        block: 0.0,
        statuses: &[],
        hp_frac: 1.0,
        elite: false,
        is_player: false,
        distance: 2.0,
    };
    let mut rng = Pcg32::new(1, 1);
    let spec = HitSpec::new(100.0, Element::Physical, &[], false);
    let plain = resolve_hit(db(), &att, &def, &spec, &mut rng).amount;

    let vuln_statuses = [StatusInstance::new(status_id("vulnerable"), 2.0, 0.0, 1)];
    let vuln_def = DefenderView {
        statuses: &vuln_statuses,
        ..def
    };
    let vuln = resolve_hit(db(), &att, &vuln_def, &spec, &mut rng).amount;
    assert_eq!(plain, 100);
    assert_eq!(vuln, 120);
}

#[test]
fn rpg_damage_crits_mitigates_by_armor_and_resistance() {
    let att = AttackerView {
        level: 10,
        totals: None,
        main_mult: 1.0,
        crit_chance: 0.0,
        crit_mult: 1.5,
        hp_frac: 1.0,
        is_player: true,
    };
    let def = DefenderView {
        level: 10,
        armor: 0.0,
        resist: ElementResists::default(),
        taken: 1.0,
        dodge: 0.0,
        block: 0.0,
        statuses: &[],
        hp_frac: 1.0,
        elite: false,
        is_player: false,
        distance: 2.0,
    };
    let mut rng = Pcg32::new(2, 1);
    let crit_att = AttackerView {
        crit_chance: 1.0,
        ..att
    };
    let crit = resolve_hit(
        db(),
        &crit_att,
        &def,
        &HitSpec::new(100.0, Element::Fire, &[], true),
        &mut rng,
    );
    assert!(crit.crit);
    assert_eq!(crit.amount, 150);

    let res_def = DefenderView {
        resist: ElementResists::default().with(Element::Fire, 0.5),
        ..def
    };
    let resisted = resolve_hit(
        db(),
        &att,
        &res_def,
        &HitSpec::new(100.0, Element::Fire, &[], false),
        &mut rng,
    );
    assert_eq!(resisted.amount, 50);
    assert_close(armor_mitigation(1e9, 1), 0.8, 1e-6, "armor cap");
}

#[test]
fn rpg_damage_never_crits_or_dodges_dot() {
    let att = AttackerView {
        level: 10,
        totals: None,
        main_mult: 1.0,
        crit_chance: 1.0,
        crit_mult: 1.5,
        hp_frac: 1.0,
        is_player: true,
    };
    let def = DefenderView {
        level: 10,
        armor: 0.0,
        resist: ElementResists::default(),
        taken: 1.0,
        dodge: 1.0,
        block: 0.0,
        statuses: &[],
        hp_frac: 1.0,
        elite: false,
        is_player: true,
        distance: 2.0,
    };
    let mut rng = Pcg32::new(3, 1);
    let mut spec = HitSpec::new(10.0, Element::Poison, &[], true);
    spec.dot = true;
    let r = resolve_hit(db(), &att, &def, &spec, &mut rng);
    assert!(!r.crit);
    assert!(!r.dodged);
    assert_eq!(r.amount, 10);
}

// ---- Ported from Brushwild `rules.test.ts`: items ----------------------------------------------

#[test]
fn rpg_items_rolls_same_item_from_same_seed() {
    let opts = RollOptions {
        ilvl: 20,
        rarity: Some(Rarity::Rare),
        class_id: Some(class_id("warden")),
        ..RollOptions::default()
    };
    let a = generate_item(db(), &mut Pcg32::new(42, 1), 100, &opts);
    let b = generate_item(db(), &mut Pcg32::new(42, 1), 100, &opts);
    assert_eq!(a, b);
}

#[test]
fn rpg_items_rarity_affixes_powers_and_unique_groups() {
    let mut rng = Pcg32::new(7, 1);
    let rarities = [
        Rarity::Common,
        Rarity::Magic,
        Rarity::Rare,
        Rarity::Legendary,
    ];
    let classes = [
        class_id("warden"),
        class_id("emberwright"),
        class_id("strider"),
    ];
    for i in 0..200u16 {
        let it = generate_item(
            db(),
            &mut rng,
            u64::from(i + 1),
            &RollOptions {
                ilvl: 1 + (i % 40),
                rarity: Some(rarities[(i % 4) as usize]),
                class_id: Some(classes[(i % 3) as usize]),
                ..RollOptions::default()
            },
        );
        let n = it.affixes().len();
        match it.rarity {
            Rarity::Common => assert_eq!(n, 0),
            Rarity::Magic => assert!((1..=2).contains(&n)),
            Rarity::Rare => {
                assert!((3..=4).contains(&n));
                assert!(it.rare_name.is_some());
            }
            Rarity::Legendary => {
                assert_eq!(n, 3);
                assert!(it.aspect.is_some());
            }
            Rarity::Unique => {}
        }

        let groups: Vec<&str> = it
            .affixes()
            .iter()
            .filter_map(|r| db().affixes.get(r.id.index())?.group.as_deref())
            .collect();
        for (idx, g) in groups.iter().enumerate() {
            assert!(!groups[..idx].contains(g), "duplicate affix group {g}");
        }
    }
}

#[test]
fn rpg_items_grows_flat_affixes_more_than_percentages() {
    let life = db().affixes.get(affix_id("life").index()).unwrap();
    let crit = db().affixes.get(affix_id("critChance").index()).unwrap();
    assert!(affix_value(life, ROLL_MAX, 50, false) > affix_value(life, ROLL_MAX, 1, false) * 8.0);
    assert!(affix_value(crit, ROLL_MAX, 50, false) < affix_value(crit, ROLL_MAX, 1, false) * 1.5);
}

#[test]
fn rpg_items_every_affix_and_aspect_valid() {
    for a in db().affixes.rows() {
        assert!(a.range[0] <= a.range[1], "affix {}", a.key);
        let stat_row = db().stats.get(a.stat.index()).unwrap();
        assert!(
            stat_row.key == "ranks" || StatId::from_key(&stat_row.key).is_some(),
            "unknown stat {}",
            stat_row.key
        );
    }
    for a in db().aspects.rows() {
        let mid = (a.range[0] + a.range[1]) * 0.5;
        assert!(!a.effects.is_empty(), "aspect {}", a.key);
        for e in &a.effects {
            assert!(
                rb_sim_world::rpg::items::resolve_effect(db(), e, mid).is_some(),
                "aspect {} effect failed to resolve",
                a.key
            );
        }
    }
}

#[test]
fn rpg_items_class_weapons_level_sell_salvage_and_implicits() {
    let warden = db().classes.get(class_id("warden").index()).unwrap();
    let ember = db().classes.get(class_id("emberwright").index()).unwrap();
    let staff = ItemInstance::new(1, base_id("staff"), Rarity::Common, 1);

    assert!(can_equip(db(), warden, &staff, 1).is_err());
    assert!(can_equip(db(), ember, &staff, 1).is_ok());

    let mut high_staff = staff;
    high_staff.ilvl = 30;
    assert!(can_equip(db(), ember, &high_staff, 5).is_err());

    let mut leg_staff = staff;
    leg_staff.rarity = Rarity::Legendary;
    assert!(sell_value(db(), &leg_staff) > sell_value(db(), &staff));
    assert!(
        salvage_yield(db(), &leg_staff)
            .iter()
            .any(|&(id, _)| id == mat_id("inkstone"))
    );
    // Soot for the +1 to +4 re-ink comes from early salvage, not only from level 38 monsters.
    let soot = |item: &ItemInstance| {
        salvage_yield(db(), item)
            .iter()
            .any(|&(id, _)| id == mat_id("soot"))
    };
    let mut magic_staff = staff;
    magic_staff.rarity = Rarity::Magic;
    assert!(soot(&staff) && soot(&magic_staff) && !soot(&leg_staff));
    assert!(item_effects(db(), &staff).iter().any(|e| matches!(
        e,
        ResolvedEffect::Stat {
            stat: StatId::ResourceMax,
            ..
        }
    )));
}

// ---- Ported from Brushwild `rules.test.ts`: skill tree -----------------------------------------

#[test]
fn rpg_tree_opens_branches_by_points_above() {
    let tree = build_tree(db(), class_id("warden"));
    let cleave = tree.find(db(), "cleave").unwrap();
    let rally = tree.find(db(), "rally").unwrap();

    let a1 = TreeAllocation::from_pairs(db(), &tree, &[("strike", 1)]);
    assert!(can_allocate(db(), &tree, &a1, cleave, 1).is_ok());
    assert!(can_allocate(db(), &tree, &a1, rally, 1).is_err());

    let a4 = TreeAllocation::from_pairs(db(), &tree, &[("strike", 3), ("cleave", 1)]);
    assert!(can_allocate(db(), &tree, &a4, rally, 1).is_ok());
    assert!(can_allocate(db(), &tree, &a1, cleave, 0).is_err());
}

#[test]
fn rpg_tree_chains_skill_enhancement_and_exclusive_upgrades() {
    let tree = build_tree(db(), class_id("warden"));
    let up_a = tree.find(db(), "strike:a").unwrap();
    let up_b = tree.find(db(), "strike:b").unwrap();

    let only_skill = TreeAllocation::from_pairs(db(), &tree, &[("strike", 1)]);
    assert!(can_allocate(db(), &tree, &only_skill, up_a, 5).is_err());

    let enhanced = TreeAllocation::from_pairs(db(), &tree, &[("strike", 1), ("strike+", 1)]);
    assert!(can_allocate(db(), &tree, &enhanced, up_a, 5).is_ok());

    let chosen_a = TreeAllocation::from_pairs(
        db(),
        &tree,
        &[("strike", 1), ("strike+", 1), ("strike:a", 1)],
    );
    assert!(can_allocate(db(), &tree, &chosen_a, up_b, 5).is_err());
}

#[test]
fn rpg_tree_refuses_refunds_that_strand_or_remove_last_basic() {
    let tree = build_tree(db(), class_id("warden"));
    let strike = tree.find(db(), "strike").unwrap();
    let cleave = tree.find(db(), "cleave").unwrap();

    let a = TreeAllocation::from_pairs(db(), &tree, &[("strike", 3), ("cleave", 1), ("rally", 1)]);
    assert!(can_refund(db(), &tree, &a, strike, &[]).is_err());

    let with_enh = TreeAllocation::from_pairs(db(), &tree, &[("strike", 1), ("strike+", 1)]);
    assert!(can_refund(db(), &tree, &with_enh, strike, &[]).is_err());

    let two_basic = TreeAllocation::from_pairs(db(), &tree, &[("strike", 2), ("cleave", 1)]);
    assert!(can_refund(db(), &tree, &two_basic, cleave, &[]).is_ok());

    let one_basic = TreeAllocation::from_pairs(db(), &tree, &[("strike", 1), ("cleave", 1)]);
    let locked = locked_nodes(&tree, &one_basic);
    assert!(can_refund(db(), &tree, &one_basic, strike, &locked).is_err());
}

#[test]
fn rpg_tree_allows_only_one_ultimate_and_one_key_passive() {
    let tree = build_tree(db(), class_id("warden"));
    let avalanche = tree.find(db(), "avalanche").unwrap();
    let bloodrage = tree.find(db(), "bloodrage").unwrap();

    let big = TreeAllocation::from_pairs(
        db(),
        &tree,
        &[
            ("strike", 5),
            ("cleave", 5),
            ("whirl", 5),
            ("rally", 1),
            ("leap", 1),
            ("laststand", 1),
        ],
    );
    assert!(can_allocate(db(), &tree, &big, avalanche, 9).is_err());

    let mut with_key = big;
    assert!(with_key.set_by_key(db(), &tree, "unbroken", 1));
    assert!(can_allocate(db(), &tree, &with_key, bloodrage, 9).is_err());
}

#[test]
fn rpg_tree_starts_every_class_with_starting_points_spent() {
    for (idx, cls) in db().classes.rows().iter().enumerate() {
        let cid = ClassId(idx as u16);
        let tree = build_tree(db(), cid);
        let mut rng = Pcg32::new(1, 1);
        let mut next_uid = 1u64;
        let sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut next_uid);

        assert_eq!(sheet.level, cls.start_level.unwrap_or(1));
        assert_eq!(
            points_spent(&sheet.tree),
            points_earned(sheet.level, sheet.bonus_points)
        );
        for &s_id in &cls.start {
            assert!(tree.find_skill_node(s_id).is_some());
        }
        for s_id in sheet.bar.into_iter().flatten() {
            let node = tree.find_skill_node(s_id).unwrap();
            assert!(sheet.tree.rank(node) > 0);
        }
    }
}

#[test]
fn rpg_tree_starts_cyborg_at_level_99_with_legal_maxed_tree() {
    let cid = class_id("cyborg");
    let tree = build_tree(db(), cid);
    let mut rng = Pcg32::new(1, 1);
    let mut next_uid = 1u64;
    let sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut next_uid);

    assert_eq!(sheet.level, 99);
    let scaling_law = skill_id("scalinglaw");
    for (i, s) in db().skills.rows().iter().enumerate() {
        if s.class != cid {
            continue;
        }
        let sid = SkillId(i as u16);
        let node = tree.find_skill_node(sid).unwrap();
        let want = if s.category == SkillCategory::Ultimate && sid != scaling_law {
            0
        } else {
            5
        };
        assert_eq!(sheet.tree.rank(node), want, "skill {}", s.key);
    }

    for node in tree.nodes() {
        let r = sheet.tree.rank(node.index);
        if r == 0 {
            continue;
        }
        assert_eq!(r, node.max);
        if let Some(req) = node.requires {
            assert!(sheet.tree.rank(req) > 0);
        }
        if let Some(excl) = node.exclusive {
            let chosen = tree
                .nodes()
                .iter()
                .filter(|o| o.exclusive == Some(excl) && sheet.tree.rank(o.index) > 0)
                .count();
            assert_eq!(chosen, 1);
        }
    }

    let main = sheet
        .inventory
        .equipment
        .get(EquipSlot::Mainhand)
        .expect("cyborg mainhand");
    assert_eq!(main.base, base_id("armcannon"));
}

// ---- Ported from Brushwild `rules.test.ts`: build compiler -------------------------------------

#[test]
fn rpg_build_resolves_skills_with_rank_scaling_and_upgrades() {
    let cid = class_id("emberwright");
    let tree = build_tree(db(), cid);
    let mut rng = Pcg32::new(1, 1);
    let mut next_uid = 1u64;
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut next_uid);

    let b1 = compile_build(db(), &sheet.build_input());
    let eb1 = b1.skill_by_key(db(), "emberbolt").unwrap();
    assert_close(
        eb1.params.get_by_key(db(), "count").unwrap(),
        1.0,
        1e-6,
        "count r1",
    );
    let coef1 = eb1.params.get_by_key(db(), "coef").unwrap();

    assert!(sheet.tree.set_by_key(db(), &tree, "emberbolt", 3));
    assert!(sheet.tree.set_by_key(db(), &tree, "emberbolt+", 1));
    assert!(sheet.tree.set_by_key(db(), &tree, "emberbolt:a", 1));

    let b2 = compile_build(db(), &sheet.build_input());
    let eb2 = b2.skill_by_key(db(), "emberbolt").unwrap();
    // Trefoil, the first fork: three bolts, each for 60%.
    assert_close(
        eb2.params.get_by_key(db(), "count").unwrap(),
        3.0,
        1e-6,
        "count r3",
    );
    assert_close(
        eb2.params.get_by_key(db(), "coef").unwrap(),
        coef1 * 1.2 * 0.6,
        1e-5,
        "coef r3",
    );
}

#[test]
fn rpg_build_adds_ranks_from_gear_and_applies_aspects_after_upgrades() {
    let cid = class_id("emberwright");
    let tree = build_tree(db(), cid);
    let mut rng = Pcg32::new(1, 1);
    let mut next_uid = 1u64;
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut next_uid);

    assert!(sheet.tree.set_by_key(db(), &tree, "emberbolt+", 1));
    assert!(sheet.tree.set_by_key(db(), &tree, "emberbolt:a", 1));

    let mut amulet =
        ItemInstance::new(99, base_id("amulet"), Rarity::Legendary, 10).with_affixes(&[
            RolledAffix::with_skill(affix_id("rank"), 0, skill_id("emberbolt")),
        ]);
    amulet.aspect = Some(RolledAspect {
        id: aspect_id("trefoil"),
        roll: ROLL_MAX,
    });
    sheet
        .inventory
        .equipment
        .set(EquipSlot::Amulet, Some(amulet));

    let b = compile_build(db(), &sheet.build_input());
    let eb = b.skill_by_key(db(), "emberbolt").unwrap();
    assert_eq!(eb.rank, 2);
    assert_close(
        eb.params.get_by_key(db(), "count").unwrap(),
        // The Trefoil fork's three and the aspect's two.
        5.0,
        1e-6,
        "count",
    );
}

#[test]
fn rpg_build_applies_conditional_modifiers_only_when_active() {
    let cid = class_id("emberwright");
    let tree = build_tree(db(), cid);
    let mut rng = Pcg32::new(1, 1);
    let mut next_uid = 1u64;
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut next_uid);
    assert!(sheet.tree.set_by_key(db(), &tree, "conflagration", 1));

    let more = |b: &rb_sim_world::rpg::build::Build| b.totals.more[StatId::DmgFire.index()];
    let mut low = sheet.build_input();
    low.when = WhenState::default().with(When::ResourceFull, false);
    let b_low = compile_build(db(), &low);
    assert_close(more(&b_low), 1.0, 1e-6, "not full");

    let mut high = sheet.build_input();
    high.when = WhenState::default().with(When::ResourceFull, true);
    let b_high = compile_build(db(), &high);
    assert_close(more(&b_high), 1.25, 1e-6, "full");
    assert!(conds_changed(&b_low, high.when));
    assert!(!conds_changed(&b_low, low.when));
}

#[test]
fn rpg_build_shortens_cooldowns_and_costs_from_gear() {
    let cid = class_id("warden");
    let mut rng = Pcg32::new(1, 1);
    let mut next_uid = 1u64;
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut next_uid);

    let helm = ItemInstance::new(10, base_id("hood"), Rarity::Magic, 1).with_affixes(&[
        RolledAffix::new(affix_id("cdr"), ROLL_MAX),
        RolledAffix::new(affix_id("costReduction"), ROLL_MAX),
    ]);
    let amulet = ItemInstance::new(11, base_id("amulet"), Rarity::Magic, 1)
        .with_affixes(&[RolledAffix::new(affix_id("costReduction"), ROLL_MAX)]);
    sheet.inventory.equipment.set(EquipSlot::Helm, Some(helm));
    sheet
        .inventory
        .equipment
        .set(EquipSlot::Amulet, Some(amulet));

    let b = compile_build(db(), &sheet.build_input());
    let cleave_cost = b
        .skill_by_key(db(), "cleave")
        .unwrap()
        .params
        .get_by_key(db(), "cost")
        .unwrap();
    assert!(cleave_cost < 30.0, "cleave_cost={cleave_cost}");
    assert_close(cleave_cost, 25.0, 1e-6, "exact cleave_cost");
}

// ---- Ported from Brushwild `rules.test.ts`: inventory ------------------------------------------

#[test]
fn rpg_inventory_swaps_worn_and_carried_and_evicts_offhand_for_two_hander() {
    let cid = class_id("warden");
    let mut rng = Pcg32::new(1, 1);
    let mut next_uid = 1u64;
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut next_uid);

    let shield = ItemInstance::new(50, base_id("shield"), Rarity::Common, 1);
    let great = ItemInstance::new(51, base_id("greatsword"), Rarity::Common, 1);

    assert_eq!(add_to_bag(&mut sheet.inventory.bag, shield), Some(0));
    assert!(equip_from_bag(db(), cid, sheet.level, &mut sheet.inventory, 0, None).is_ok());
    assert_eq!(
        sheet
            .inventory
            .equipment
            .get(EquipSlot::Offhand)
            .map(|i| i.uid),
        Some(50)
    );

    assert_eq!(add_to_bag(&mut sheet.inventory.bag, great), Some(0));
    assert!(equip_from_bag(db(), cid, sheet.level, &mut sheet.inventory, 0, None).is_ok());
    assert_eq!(
        sheet
            .inventory
            .equipment
            .get(EquipSlot::Mainhand)
            .map(|i| i.uid),
        Some(51)
    );
    assert!(sheet.inventory.equipment.get(EquipSlot::Offhand).is_none());

    let mut bag_bases: Vec<&str> = sheet
        .inventory
        .bag
        .iter()
        .flatten()
        .map(|it| db().item_bases.get(it.base.index()).unwrap().key.as_str())
        .collect();
    bag_bases.sort_unstable();
    assert_eq!(bag_bases, vec!["shield", "sword"]);
}

#[test]
fn rpg_inventory_refuses_when_bag_full_and_sorts_by_kind_and_rarity() {
    let cid = class_id("strider");
    let mut rng = Pcg32::new(1, 1);
    let mut next_uid = 1u64;
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut next_uid);

    for i in 0..BAG_SIZE {
        let base = if i % 2 == 1 {
            base_id("ring")
        } else {
            base_id("boots")
        };
        let rarity = if i % 3 == 0 {
            Rarity::Rare
        } else {
            Rarity::Magic
        };
        sheet.inventory.bag[i] = Some(ItemInstance::new(
            100 + i as u64,
            base,
            rarity,
            (i + 1) as u16,
        ));
    }

    assert!(unequip(&mut sheet.inventory, EquipSlot::Chest, None).is_err());
    sort_bag(db(), &mut sheet.inventory.bag);

    let first = sheet.inventory.bag[0].unwrap();
    assert_eq!(
        db().item_bases.get(first.base.index()).unwrap().slot,
        BaseSlot::Boots
    );
    assert_eq!(first.rarity, Rarity::Rare);
    // Highest ilvl rare boots in 0..33 with i % 2 == 0 && i % 3 == 0 is i = 30 -> ilvl = 31.
    assert_eq!(first.ilvl, 31);
}

// ---- Ported from Brushwild `rules.test.ts`: loot -----------------------------------------------

#[test]
fn rpg_loot_always_gives_boss_special_first_drop() {
    let mut rng = Pcg32::new(9, 1);
    let mut next_uid = 1u64;
    let ctx = DropContext {
        rank: DropRank::Boss,
        level: 12,
        class_id: class_id("strider"),
        magic_find: 1.0,
        gold_find: 1.0,
        difficulty: Difficulty::Normal,
        tier: WorldTier::I,
        night: 0.0,
        monster: None,
        zone: None,
    };
    for _ in 0..30 {
        let drops = roll_drops(db(), &mut rng, &mut next_uid, &ctx);
        let first_item = drops.iter().find_map(|d| match d {
            LootPayload::Item(it) => Some(it),
            _ => None,
        });
        let it = first_item.expect("boss always drops items");
        assert!(matches!(it.rarity, Rarity::Legendary | Rarity::Unique));
    }
}

// ---- Exact golden-value parity against Brushwild TypeScript ------------------------------------

#[test]
fn rpg_golden_xp_curve_and_progression() {
    const GOLDEN_XP_1_TO_99: [u32; 99] = [
        36, 105, 198, 309, 436, 579, 735, 904, 1085, 1277, 1481, 1694, 1918, 2152, 2395, 2647,
        2907, 3177, 3454, 3740, 4034, 4336, 4645, 4962, 5286, 5617, 5955, 6301, 6653, 7012, 7378,
        7750, 8128, 8513, 8904, 9302, 9705, 10115, 10531, 10952, 11379, 11812, 12251, 12696, 13146,
        13601, 14062, 14529, 15001, 15478, 15960, 16448, 16941, 17439, 17942, 18450, 18963, 19481,
        20004, 20532, 21065, 21603, 22145, 22692, 23244, 23801, 24362, 24928, 25499, 26074, 26653,
        27238, 27826, 28419, 29017, 29619, 30225, 30835, 31450, 32069, 32693, 33321, 33953, 34589,
        35229, 35874, 36522, 37175, 37832, 38493, 39158, 39827, 40500, 41177, 41858, 42542, 43231,
        43924, 44621,
    ];
    for (idx, &want) in GOLDEN_XP_1_TO_99.iter().enumerate() {
        let lvl = (idx + 1) as u8;
        assert_eq!(xp_to_next(lvl), want, "xp_to_next({lvl})");
        assert_eq!(db().progression.xp_to_next(lvl), want, "progression({lvl})");
    }

    assert_close(xp_factor(10, 10), 1.2, 1e-6, "xp_factor(10,10)");
    assert_close(xp_factor(10, 8), 1.0, 1e-6, "xp_factor(10,8)");
    assert_close(xp_factor(10, 12), 1.2, 1e-6, "xp_factor(10,12)");
    assert_close(xp_factor(20, 5), 0.1, 1e-6, "xp_factor(20,5)");
    assert_close(xp_factor(5, 20), 1.2, 1e-6, "xp_factor(5,20)");

    for (dist, want) in [
        (0.0, 1),
        (59.0, 1),
        (60.0, 1),
        (154.0, 1),
        (155.0, 2),
        (250.0, 3),
        (1000.0, 10),
        (3500.0, 37),
    ] {
        assert_eq!(level_at(dist), want, "level_at({dist})");
    }
}

#[test]
fn rpg_golden_derived_stats_all_classes_and_weapons() {
    let l1_cases = [
        (
            "warden",
            [10, 7, 7, 7],
            6.0,
            0.0105,
            0.014,
            0.0556,
            100,
            0.0,
        ),
        (
            "emberwright",
            [7, 7, 7, 10],
            4.5,
            0.015,
            0.014,
            0.0556,
            100,
            // Heat is a fill (#205): no `regen` rule, casts add to it.
            0.0,
        ),
        (
            "strider",
            [7, 10, 7, 7],
            4.5,
            0.0105,
            0.02,
            0.058,
            100,
            12.0,
        ),
        (
            "cyborg",
            [7, 7, 7, 10],
            4.5,
            0.015,
            0.014,
            0.0556,
            400,
            80.0,
        ),
    ];
    for (key, attrs, armor, res, dodge, crit, max_res, res_regen) in l1_cases {
        let cls = db().classes.get(class_id(key).index()).unwrap();
        let d = derive(&Totals::new(), ClassNumbers::from_class(cls), 1, None);
        assert_eq!(
            [d.attrs.might, d.attrs.grace, d.attrs.vigor, d.attrs.mind],
            attrs,
            "{key} attrs"
        );
        assert_eq!(d.max_life, 133);
        assert_close(d.life_regen, 1.06, 1e-6, key);
        assert_close(d.armor, armor, 1e-6, key);
        assert_close(d.resist.fire, res, 1e-6, key);
        assert_close(d.dodge, dodge, 1e-6, key);
        assert_close(d.crit_chance, crit, 1e-6, key);
        assert_eq!(d.max_resource, max_res);
        assert_close(d.resource_regen, res_regen, 1e-6, key);
        assert_close(d.main_mult, 1.1, 1e-6, key);
        assert_close(d.potion_power, 1.0, 1e-6, key);
        assert_eq!(d.potion_charges, 4);
    }

    // Tonic charges: +1 adds, but the belt never holds more than six.
    let cls = db().classes.get(class_id("warden").index()).unwrap();
    let charges = |bonus: f32| {
        let mut totals = Totals::new();
        totals.apply(Mod::add(StatId::PotionCharges, bonus), 1.0);
        derive(&totals, ClassNumbers::from_class(cls), 1, None).potion_charges
    };
    assert_eq!(charges(1.0), 5);
    assert_eq!(charges(2.0), POTION_MAX_CHARGES);
    assert_eq!(charges(10.0), 6);

    // Level 50 Warden wielding an ilvl-50 greatsword.
    let warden = db().classes.get(class_id("warden").index()).unwrap();
    let gs50 = ItemInstance::new(1, base_id("greatsword"), Rarity::Rare, 50);
    let w50 = weapon_of(db(), Some(&gs50));
    let d50 = derive(&Totals::new(), ClassNumbers::from_class(warden), 50, w50);
    assert_eq!(
        [
            d50.attrs.might,
            d50.attrs.grace,
            d50.attrs.vigor,
            d50.attrs.mind
        ],
        [108, 56, 56, 56]
    );
    assert_eq!(d50.max_life, 1064);
    assert_close(d50.life_regen, 4.98, 1e-5, "l50 life_regen");
    assert_close(d50.armor, 104.0, 1e-5, "l50 armor");
    assert_close(d50.resist.fire, 0.084, 1e-6, "l50 resist");
    assert_close(d50.dodge, 0.112, 1e-6, "l50 dodge");
    assert_close(d50.weapon.min, 265.0, 1e-6, "gs50 min");
    assert_close(d50.weapon.max, 383.0, 1e-6, "gs50 max");
    assert_close(d50.weapon.speed, 0.95, 1e-6, "gs50 speed");
    assert_close(d50.crit_chance, 0.0948, 1e-6, "l50 crit");
    assert_close(d50.main_mult, 2.08, 1e-6, "l50 main_mult");
}

#[test]
fn rpg_golden_damage_mitigation_marked_block_and_circumstances() {
    assert_close(armor_mitigation(0.0, 10), 0.0, 1e-6, "armor 0");
    assert_close(armor_mitigation(65.0, 10), 1.0 / 3.0, 1e-6, "armor 65");
    assert_close(armor_mitigation(130.0, 10), 0.5, 1e-6, "armor 130");
    assert_close(
        armor_mitigation(500.0, 50),
        500.0 / 990.0,
        1e-6,
        "armor 500",
    );

    let mut totals = Totals::new();
    totals.apply(Mod::add(StatId::DmgVsMarked, 0.15), 1.0);
    totals.apply(Mod::add(StatId::DmgVsClose, 0.10), 1.0);
    totals.apply(Mod::add(StatId::DmgWhileHealthy, 0.25), 1.0);

    let att = AttackerView {
        level: 20,
        totals: Some(&totals),
        main_mult: 1.0,
        crit_chance: 0.0,
        crit_mult: 1.5,
        hp_frac: 0.9,
        is_player: true,
    };
    let statuses = [StatusInstance::new(status_id("marked"), 8.0, 0.3, 1)];
    let def = DefenderView {
        level: 20,
        armor: 0.0,
        resist: ElementResists::default(),
        taken: 1.0,
        dodge: 0.0,
        block: 1.0,
        statuses: &statuses,
        hp_frac: 0.5,
        elite: false,
        is_player: false,
        distance: 2.5,
    };

    let circ = circumstance(db(), &att, &def, false);
    assert!(circ.marked && circ.close && circ.healthy && !circ.distant && !circ.injured);

    // Base 100 * (1 + 0.15 + 0.10 + 0.25 = 1.5) * (1 + 0.3 mark) * 0.6 block = 117.
    let res = resolve_hit(
        db(),
        &att,
        &def,
        &HitSpec::new(100.0, Element::Physical, &[], false),
        &mut Pcg32::new(5, 1),
    );
    assert!(res.blocked);
    assert_eq!(res.amount, 117);
}

#[test]
fn rpg_golden_items_affix_aspect_sell_salvage_and_refund_costs() {
    let life = db().affixes.get(affix_id("life").index()).unwrap();
    let might = db().affixes.get(affix_id("might").index()).unwrap();
    let crit = db().affixes.get(affix_id("critChance").index()).unwrap();
    let rmax = db().affixes.get(affix_id("resourceMax").index()).unwrap();

    assert_close(
        affix_value_unit(life, 0.0, 1, false),
        10.0,
        1e-6,
        "life_min_1",
    );
    assert_close(
        affix_value_unit(life, 1.0, 1, false),
        20.0,
        1e-6,
        "life_max_1",
    );
    assert_close(
        affix_value_unit(life, 1.0, 50, false),
        216.0,
        1e-6,
        "life_max_50",
    );
    assert_close(
        affix_value_unit(might, 0.5, 20, false),
        15.0,
        1e-6,
        "might_half_20",
    );
    assert_close(
        affix_value_unit(crit, 1.0, 50, false),
        0.0696,
        1e-6,
        "crit_max_50",
    );
    assert_close(
        affix_value_unit(rmax, 1.0, 40, false),
        12.0,
        1e-6,
        "rmax_max_40",
    );

    let bulwark = db().aspects.get(aspect_id("bulwark").index()).unwrap();
    let trefoil = db().aspects.get(aspect_id("trefoil").index()).unwrap();
    assert_close(
        aspect_value_unit(bulwark.range, bulwark.format, 0.0, 1),
        0.1,
        1e-6,
        "bulwark_0_1",
    );
    assert_close(
        aspect_value_unit(bulwark.range, bulwark.format, 1.0, 50),
        0.2392,
        1e-6,
        "bulwark_1_50",
    );
    assert_close(
        aspect_value_unit(trefoil.range, trefoil.format, 0.0, 10),
        1.0,
        1e-6,
        "trefoil_0",
    );
    assert_close(
        aspect_value_unit(trefoil.range, trefoil.format, 1.0, 10),
        2.0,
        1e-6,
        "trefoil_1",
    );
    assert_close(
        aspect_value_unit([0.8, 1.5], ValueFormat::Sec, 0.5, 25),
        1.2604,
        1e-5,
        "seconds_0.5",
    );

    let sword25 = ItemInstance::new(1, base_id("sword"), Rarity::Common, 25);
    let w25 = weapon_of(db(), Some(&sword25)).unwrap();
    assert_eq!((w25.min as i32, w25.max as i32), (77, 108));
    assert_close(w25.speed, 1.25, 1e-6, "sword speed");
    let jerkin25 = ItemInstance::new(2, base_id("jerkin"), Rarity::Common, 25);
    assert_eq!(armor_of(db(), &jerkin25), 75);

    let rarity_goldens = [
        (Rarity::Common, 300, 28, 70),
        (Rarity::Magic, 305, 28, 140),
        (Rarity::Rare, 310, 28, 280),
        (Rarity::Legendary, 320, 28, 560),
        (Rarity::Unique, 325, 28, 700),
    ];
    for (rarity, pwr, req, sell) in rarity_goldens {
        let it = ItemInstance::new(3, base_id("sword"), rarity, 30);
        assert_eq!(item_power(&it), pwr);
        assert_eq!(required_level(&it), req);
        assert_eq!(sell_value(db(), &it), sell);
    }

    for (lvl, cost) in [(1, 0), (7, 0), (8, 24), (20, 54), (50, 129), (99, 252)] {
        assert_eq!(refund_cost(lvl), cost, "refund_cost({lvl})");
    }

    // Skills of four nodes each (18; the Emberwright's 17, the Warden's 22, the Glossator's 23), then the class's
    // passives and key passives (the Strider's keys are 3 since Ambusher merged into Night
    // Walker).
    for (key, nodes) in [
        ("warden", 110),
        ("emberwright", 85),
        ("strider", 87),
        ("cyborg", 86),
        ("glossator", 112),
    ] {
        assert_eq!(
            build_tree(db(), class_id(key)).len(),
            nodes,
            "{key} tree nodes"
        );
    }
}

#[test]
fn rpg_golden_build_emberbolt_and_cyborg_scaling_law() {
    let cid = class_id("emberwright");
    let tree = build_tree(db(), cid);
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(1, 1), &mut 1);
    assert!(sheet.tree.set_by_key(db(), &tree, "emberbolt", 3));
    assert!(sheet.tree.set_by_key(db(), &tree, "emberbolt+", 1));
    assert!(sheet.tree.set_by_key(db(), &tree, "emberbolt:a", 1));
    let mut amulet =
        ItemInstance::new(77, base_id("amulet"), Rarity::Legendary, 10).with_affixes(&[
            RolledAffix::with_skill(affix_id("rank"), 0, skill_id("emberbolt")),
        ]);
    amulet.aspect = Some(RolledAspect {
        id: aspect_id("trefoil"),
        roll: ROLL_MAX,
    });
    sheet
        .inventory
        .equipment
        .set(EquipSlot::Amulet, Some(amulet));

    let b = compile_build(db(), &sheet.build_input());
    let eb = b.skill_by_key(db(), "emberbolt").unwrap();
    assert_eq!(eb.rank, 4);
    assert_close(
        eb.params.get_by_key(db(), "coef").unwrap(),
        // 2.34 at rank 4, at the Trefoil fork's 60%.
        1.404,
        1e-5,
        "eb coef",
    );
    // A fill skill (#205): no cost; it adds Heat, whatever its rank, and has a cooldown.
    assert_eq!(eb.params.get_by_key(db(), "cost"), None, "eb cost");
    assert_close(
        eb.params.get_by_key(db(), "fill").unwrap(),
        15.0,
        1e-5,
        "eb fill",
    );
    assert_close(
        eb.params.get_by_key(db(), "cooldown").unwrap(),
        3.0,
        1e-5,
        "eb cooldown",
    );
    assert_close(
        eb.params.get_by_key(db(), "count").unwrap(),
        // The Trefoil fork's three and the aspect's two.
        5.0,
        1e-5,
        "eb count",
    );
    assert_close(
        eb.params.get_by_key(db(), "explode").unwrap(),
        2.6,
        1e-5,
        "eb explode",
    );
    assert_close(
        eb.params.get_by_key(db(), "explodeCoef").unwrap(),
        0.975,
        1e-5,
        "eb explodeCoef",
    );

    // Cyborg scalinglaw skill numbers (independent of random starter gear affixes except cdr).
    let cy_id = class_id("cyborg");
    let cy_tree = build_tree(db(), cy_id);
    let cy_alloc = TreeAllocation::maxed(&cy_tree);
    let cy_equip = rb_sim_world::rpg::inventory::Equipment::new();
    let cy_build = compile_build(db(), &BuildInput::new(cy_id, 99, &cy_alloc, &cy_equip));
    let sl = cy_build.skill_by_key(db(), "scalinglaw").unwrap();
    assert_eq!(sl.rank, 5);
    assert_close(
        sl.params.get_by_key(db(), "coef").unwrap(),
        6.72,
        1e-4,
        "sl coef",
    );
    assert_close(
        sl.params.get_by_key(db(), "orbital").unwrap(),
        2.0,
        1e-5,
        "sl orbital",
    );
    assert_close(
        sl.params.get_by_key(db(), "echo").unwrap(),
        0.5,
        1e-5,
        "sl echo",
    );
}

// ---- MMO additions: allocated attributes (§13.3) & quality / greater affixes (§13.4) -----------

#[test]
fn rpg_mmo_attributes_source_feeds_totals_and_derive() {
    assert_eq!(stat_points_earned(1), 0);
    assert_eq!(stat_points_earned(10), 45);
    assert_eq!(stat_points_earned(99), 490);

    let cid = class_id("warden");
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(1, 1), &mut 1);
    sheet.level = 11;
    let base_build = compile_build(db(), &sheet.build_input());

    sheet.attributes = Attributes {
        might: 15,
        grace: 10,
        vigor: 20,
        mind: 5,
    };
    assert_eq!(sheet.attributes.spent(), 50);

    let alloc_build = compile_build(db(), &sheet.build_input());
    assert_eq!(
        alloc_build.derived.attrs.might,
        base_build.derived.attrs.might + 15
    );
    assert_eq!(
        alloc_build.derived.attrs.grace,
        base_build.derived.attrs.grace + 10
    );
    assert_eq!(
        alloc_build.derived.attrs.vigor,
        base_build.derived.attrs.vigor + 20
    );
    assert_eq!(
        alloc_build.derived.attrs.mind,
        base_build.derived.attrs.mind + 5
    );
    // +20 vigor => +180 life; +15 might => +7.5 armor and +0.15 main_mult.
    assert_eq!(
        alloc_build.derived.max_life,
        base_build.derived.max_life + 180
    );
    assert_close(
        alloc_build.derived.armor,
        base_build.derived.armor + 7.5,
        1e-5,
        "allocated might armor",
    );
    assert_close(
        alloc_build.derived.main_mult,
        base_build.derived.main_mult + 0.15,
        1e-5,
        "allocated might main_mult",
    );
}

#[test]
fn rpg_mmo_quality_and_greater_affixes_by_world_tier() {
    // Tier I & II never roll Sacred/Ancestral or greater affixes.
    let mut rng = Pcg32::new(101, 1);
    for tier in [WorldTier::I, WorldTier::II] {
        for i in 0..80u64 {
            let it = generate_item(
                db(),
                &mut rng,
                i + 1,
                &RollOptions {
                    ilvl: 50,
                    rarity: Some(Rarity::Legendary),
                    class_id: Some(class_id("warden")),
                    tier,
                    ..RollOptions::default()
                },
            );
            assert_eq!(it.quality, ItemQuality::Normal);
            assert_eq!(it.ilvl, 50);
            assert_eq!(it.greater_affix_count(), 0);
        }
    }

    // Tier III rolls Sacred (+5 ilvl band) and greater affixes; Tier IV rolls Ancestral (+10 ilvl band) and more greater affixes.
    let mut sacred_ga = 0u32;
    let mut ancestral_ga = 0u32;
    for i in 0..200u64 {
        let s = generate_item(
            db(),
            &mut rng,
            1000 + i,
            &RollOptions {
                ilvl: 75,
                rarity: Some(Rarity::Legendary),
                class_id: Some(class_id("warden")),
                tier: WorldTier::III,
                ..RollOptions::default()
            },
        );
        assert_eq!(s.quality, ItemQuality::Sacred);
        assert_eq!(s.ilvl, 80);
        sacred_ga += u32::from(s.greater_affix_count());

        let a = generate_item(
            db(),
            &mut rng,
            2000 + i,
            &RollOptions {
                ilvl: 99,
                rarity: Some(Rarity::Legendary),
                class_id: Some(class_id("warden")),
                tier: WorldTier::IV,
                ..RollOptions::default()
            },
        );
        assert_eq!(a.quality, ItemQuality::Ancestral);
        assert_eq!(a.ilvl, 109);
        assert_eq!(required_level(&a), 99);
        ancestral_ga += u32::from(a.greater_affix_count());
    }
    assert!(
        sacred_ga > 0,
        "Tier III Sacred items must roll greater affixes"
    );
    assert!(
        ancestral_ga > sacred_ga,
        "Tier IV Ancestral greater-affix rate ({ancestral_ga}) should exceed Tier III ({sacred_ga})"
    );

    // Greater affix multiplies rolled affix value by 1.5x (including whole/rank affixes).
    let life_def = db().affixes.get(affix_id("life").index()).unwrap();
    let normal_life = affix_value(life_def, ROLL_MAX, 50, false);
    let greater_life = affix_value(life_def, ROLL_MAX, 50, true);
    assert_close(
        greater_life,
        (normal_life * 1.5).round(),
        1e-6,
        "1.5x greater life",
    );

    let crit_def = db().affixes.get(affix_id("critChance").index()).unwrap();
    let half = roll_from_unit(0.5);
    let normal_crit = affix_value(crit_def, half, 40, false);
    let greater_crit = affix_value(crit_def, half, 40, true);
    assert_close(greater_crit, normal_crit * 1.5, 1e-6, "1.5x greater pct");

    // Greater rankCore ([1, 1] whole) scales 1 * 1.5 -> round -> 2 ranks!
    let rank_core_id = affix_id("rankCore");
    let mut ga_amulet = ItemInstance::new(3000, base_id("amulet"), Rarity::Rare, 50)
        .with_affixes(&[RolledAffix::new_greater(rank_core_id, ROLL_MAX)]);
    ga_amulet.quality = ItemQuality::Sacred;
    let fx = item_effects(db(), &ga_amulet);
    assert!(fx.iter().any(|e| matches!(
        e,
        ResolvedEffect::Ranks {
            category: Some(SkillCategory::Core),
            value,
            ..
        } if (*value - 2.0).abs() < 1e-6
    )));
}

// ---- Stash, materials, compare_target, boons, status mods & zero-allocation gate ---------------

#[test]
fn rpg_inventory_stash_materials_and_compare_target() {
    let mut inv = Inventory::new();
    let mut stash = [None; STASH_TAB_SIZE];

    let ring_low = ItemInstance::new(1, base_id("ring"), Rarity::Magic, 5);
    let ring_high = ItemInstance::new(2, base_id("ring"), Rarity::Rare, 20);
    let ring_cand = ItemInstance::new(3, base_id("ring"), Rarity::Legendary, 25);

    // One empty ring slot => compare_target returns None (free finger available).
    inv.equipment.set(EquipSlot::Ring1, Some(ring_high));
    assert!(compare_target(db(), &inv.equipment, &ring_cand).is_none());

    // Both ring slots worn => compare_target returns the lower item_power ring.
    inv.equipment.set(EquipSlot::Ring2, Some(ring_low));
    assert_eq!(
        compare_target(db(), &inv.equipment, &ring_cand).map(|i| i.uid),
        Some(1)
    );

    // Stash round-trip.
    assert_eq!(add_to_bag(&mut inv.bag, ring_cand), Some(0));
    assert!(to_stash(&mut inv.bag, &mut stash, 0).is_ok());
    assert!(inv.bag[0].is_none());
    assert_eq!(stash[0].map(|i| i.uid), Some(3));
    assert!(from_stash(&mut inv.bag, &mut stash, 0).is_ok());
    assert_eq!(inv.bag[0].map(|i| i.uid), Some(3));
    assert!(stash[0].is_none());

    // Materials.
    let scrap = mat_id("scrap");
    assert_eq!(material_count(&inv.materials, scrap), 0);
    add_material(&mut inv.materials, scrap, 12);
    assert_eq!(material_count(&inv.materials, scrap), 12);
    assert!(!spend_material(&mut inv.materials, scrap, 20));
    assert!(spend_material(&mut inv.materials, scrap, 7));
    assert_eq!(material_count(&inv.materials, scrap), 5);
}

#[test]
fn rpg_build_applies_boons_and_status_mods() {
    let cid = class_id("warden");
    let sheet = CharacterSheet::new_starter(db(), cid, &mut Pcg32::new(1, 1), &mut 1);
    let base = compile_build(db(), &sheet.build_input());

    let statuses = [
        StatusInstance::new(status_id("bloodrage"), 6.0, 0.0, 4),
        StatusInstance::new(status_id("haste"), 3.0, 0.2, 1),
    ];
    let mut buffed = sheet.build_input();
    buffed.boon = Some(boon_id("steady_hand"));
    buffed.statuses = &statuses;
    let compiled = compile_build(db(), &buffed);

    assert_close(
        compiled.derived.crit_chance,
        base.derived.crit_chance + 0.05,
        1e-6,
        "steady_hand boon +5% crit",
    );
    assert_close(
        compiled.derived.move_speed,
        1.2,
        1e-6,
        "haste +20% move speed",
    );
    // 4 stacks of bloodrage => +20% more damage.
    assert_close(
        compiled.totals.more_of(StatId::Damage),
        1.2,
        1e-6,
        "bloodrage 4 stacks",
    );
}

#[test]
fn rpg_no_heap_allocations_in_hot_paths() {
    let content = db();
    let warden_id = class_id("warden");
    let mut rng = Pcg32::new(77, 1);
    let mut next_uid = 1u64;
    let mut sheet = CharacterSheet::new_starter(content, warden_id, &mut rng, &mut next_uid);
    sheet.attributes = Attributes {
        might: 10,
        grace: 5,
        vigor: 10,
        mind: 5,
    };

    let statuses = [StatusInstance::new(status_id("vulnerable"), 3.0, 0.0, 1)];
    let drop_ctx = DropContext {
        rank: DropRank::Boss,
        level: 80,
        class_id: warden_id,
        magic_find: 1.2,
        gold_find: 1.1,
        difficulty: Difficulty::Nightmare,
        tier: WorldTier::III,
        night: 1.0,
        monster: Some(rb_sim_content::ids::MonsterId(0)),
        zone: None,
    };

    let info = measure(|| {
        let rebuilt_tree = build_tree(content, warden_id);
        let strike = rebuilt_tree.nodes()[0].index;
        let _ = can_allocate(content, &rebuilt_tree, &sheet.tree, strike, 2);
        let locked = locked_nodes(&rebuilt_tree, &sheet.tree);
        let _ = can_refund(content, &rebuilt_tree, &sheet.tree, strike, &locked);

        let mut input = sheet.build_input();
        input.statuses = &statuses;
        let build = compile_build_with_tree(content, &rebuilt_tree, &input);

        let att = AttackerView {
            level: sheet.level,
            totals: Some(&build.totals),
            main_mult: build.derived.main_mult,
            crit_chance: build.derived.crit_chance,
            crit_mult: build.derived.crit_mult,
            hp_frac: 1.0,
            is_player: true,
        };
        let def = DefenderView {
            level: 20,
            armor: 120.0,
            resist: ElementResists::default(),
            taken: 1.0,
            dodge: 0.0,
            block: 0.2,
            statuses: &statuses,
            hp_frac: 0.5,
            elite: true,
            is_player: false,
            distance: 2.0,
        };
        let hit = resolve_hit(
            content,
            &att,
            &def,
            &HitSpec::new(
                50.0,
                Element::Physical,
                &[SkillTag::Basic, SkillTag::Melee],
                true,
            ),
            &mut rng,
        );
        std::hint::black_box(hit);

        let drops = roll_drops(content, &mut rng, &mut next_uid, &drop_ctx);
        for d in drops.iter() {
            if let LootPayload::Item(it) = *d {
                let _ = add_to_bag(&mut sheet.inventory.bag, it);
            }
        }
        sort_bag(content, &mut sheet.inventory.bag);
    });

    assert_eq!(
        info.count_total, 0,
        "rpg hot paths must perform zero heap allocations: {info:?}"
    );
}
