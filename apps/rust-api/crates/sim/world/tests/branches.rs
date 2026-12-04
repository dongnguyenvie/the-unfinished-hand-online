//! Class branches (`docs/content/class-branches.md`): what is open before and after the choice,
//! what the second branch lends, what a change costs and gives back. The tests give the Warden three
//! made-up branches, so the shipped ones can change.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::combat::{BranchDef, ResourceRule};
use rb_sim_content::ids::{BranchId, ClassId, SkillId};
use rb_sim_content::{Content, ContentDb, Table};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::branch::Branches;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::tree::{NodeIndex, Tree, build_tree, can_refund, points_spent};
use rb_sim_world::zone::systems::progression::{reconcile_branches, respec_cost, skill_points};
use rb_sim_world::zone::systems::vendors::OpResult;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ProgressOp, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneWorld};

const WALL: BranchId = BranchId(0);
const DEBT: BranchId = BranchId(1);
const CINDER: BranchId = BranchId(2);
/// Branch, basic, first skill, the other skills and the key passive. Strike, Cleave, Iron
/// Hide and Charge are the trunk.
type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
);
const ROWS: [Row; 3] = [
    (
        "wall",
        "bash",
        "shieldwall",
        &["rally", "earthsplitter", "laststand"],
        "unbroken",
    ),
    // Its basic is the trunk's Strike, as the Storm-Nib's is Spark.
    ("debt", "strike", "whirl", &["reaping", "leap"], "bloodrage"),
    (
        "cinder",
        "cinderstroke",
        "pyreline",
        &["hauling", "brand", "avalanche"],
        "cinderoath",
    ),
];

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    let mut content = Content::decode(&bytes).expect("valid content.bin");
    branch_the_warden(&mut content.db);
    content
});

fn branch_the_warden(db: &mut ContentDb) {
    let class = ClassId(db.classes.find("warden").unwrap() as u16);
    let (mut skills, mut passives, mut keys) = (
        db.skills.rows().to_vec(),
        db.passives.rows().to_vec(),
        db.key_passives.rows().to_vec(),
    );
    let id = |key: &str| SkillId(db.skills.find(key).unwrap() as u16);
    let mut branches = Vec::new();
    for (b, (key, basic, first, more, key_passive)) in ROWS.into_iter().enumerate() {
        let of = Some(BranchId(b as u16));
        for s in more
            .iter()
            .chain([&first, &basic])
            .filter(|s| **s != "strike")
        {
            skills[id(s).index()].branch = of;
        }
        keys[db.key_passives.find(key_passive).unwrap()].branch = of;
        branches.push(BranchDef {
            key: key.to_owned(),
            class,
            basic: id(basic),
            first: id(first),
            resource_rules: (key == "cinder").then(|| vec![ResourceRule::Regen { per_s: 10.0 }]),
            effects: Vec::new(),
            pvp: Default::default(),
        });
    }
    passives[db.passives.find("shieldarm").unwrap()].branch = Some(WALL);
    db.skills = Table::new(skills);
    db.passives = Table::new(passives);
    db.key_passives = Table::new(keys);
    db.branches = Table::new(branches);
}

fn db() -> &'static ContentDb {
    &CONTENT.db
}

static RECT: LazyLock<ZoneTerrain> = LazyLock::new(|| {
    ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
});

fn skill(key: &str) -> SkillId {
    SkillId(db().skills.find(key).unwrap() as u16)
}

/// The site NPC role that stands in for the sage.
const SAGE: u8 = 1;

struct Hero {
    w: ZoneWorld,
    a: u16,
    sage: u16,
    tree: Tree,
}

impl Hero {
    /// A Warden of `level` beside the sage.
    fn new(level: u8) -> Self {
        let class = ClassId(db().classes.find("warden").unwrap() as u16);
        let (mut rng, mut uid) = (Pcg32::new(3, 1), 1);
        let mut s = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
        s.level = level;
        Self::with(&s)
    }

    fn with(s: &CharacterSheet) -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(7)
        };
        let mut w = ZoneWorld::new(cfg, db(), RECT.clone()).unwrap();
        let sage = w.npcs().list.iter().position(|n| n.role == SAGE).unwrap() as u16;
        let n = &w.npcs().list[usize::from(sage)];
        let (x, z) = (n.x + 0.5, n.z);
        let a = w.join_avatar(s, x, z).unwrap();
        w.tick();
        Self {
            w,
            a,
            sage,
            tree: build_tree(db(), s.class_id),
        }
    }

    fn sheet(&self) -> CharacterSheet {
        self.w.avatars().sheet[usize::from(self.a)]
    }

    fn op(&mut self, op: ProgressOp) -> (OpResult, u32) {
        let kind = ZoneCommandKind::Progress(op);
        self.w.apply(&[ZoneCommand {
            avatar: self.a,
            kind,
        }]);
        self.w.tick();
        let out = self.w.outcomes().last().copied().expect("one outcome");
        assert_eq!((out.avatar, out.op), (self.a, op.code()));
        (out.result, out.value)
    }

    fn choose(&mut self, npc: u16, main: BranchId, second: Option<BranchId>) -> (OpResult, u32) {
        self.op(ProgressOp::ChooseBranch { npc, main, second })
    }

    fn node(&self, key: &str) -> NodeIndex {
        self.tree.find(db(), key).unwrap()
    }

    fn learn(&mut self, key: &str) -> OpResult {
        let node = self.node(key);
        self.op(ProgressOp::LearnSkill { node }).0
    }

    fn learn_all(&mut self, keys: &[&str]) {
        for k in keys {
            assert_eq!(self.learn(k), OpResult::Ok, "{k}");
        }
    }

    fn rank(&self, key: &str) -> u8 {
        self.sheet().tree.rank(self.node(key))
    }

    fn set_gold(&mut self, gold: u32) {
        let mut g = *self.w.goods(self.a).unwrap();
        g.gold = gold;
        self.w.set_goods(self.a, &g);
    }

    fn gold(&self) -> u32 {
        self.w.goods(self.a).unwrap().gold
    }

    /// Every point is on the tree, unspent, or the free rank of the main branch's basic.
    fn check_points(&self) {
        let s = self.sheet();
        let free = u16::from(s.branches.main.is_some());
        assert_eq!(
            points_spent(&s.tree) + skill_points(&s),
            u16::from(s.level) + 1 + free
        );
    }
}

const NOWHERE: u16 = u16::MAX;

#[test]
fn before_the_choice_the_trunk_and_each_branchs_basic_and_first_skill_are_open() {
    let mut h = Hero::new(14);
    h.learn_all(&[
        "strike",
        "strike+",
        "strike:a",
        "bash",
        "bash+",
        "cinderstroke",
    ]);
    h.learn_all(&["shieldwall", "whirl", "pyreline", "ironhide", "pyreline+"]);
    // Forks belong to the main branch.
    for shut in ["bash:a", "reaping", "rally", "shieldarm"] {
        assert_eq!(h.learn(shut), OpResult::Locked, "{shut}");
    }
    assert_eq!(h.choose(h.sage, WALL, None), (OpResult::TooLow, 0));
    assert_eq!(h.sheet().branches, Branches::default());
    h.check_points();
}

#[test]
fn the_choice_is_free_gives_the_basic_and_returns_the_points_of_the_others() {
    let mut h = Hero::new(15);
    h.set_gold(0);
    h.learn_all(&["strike", "cleave"]);
    h.learn_all(&[
        "cinderstroke",
        "cinderstroke",
        "shieldwall",
        "whirl",
        "whirl+",
        "pyreline",
    ]);
    h.learn_all(&["ironhide"]);
    let left = skill_points(&h.sheet());
    assert_eq!(h.choose(NOWHERE, WALL, None), (OpResult::Ok, 0));
    assert_eq!(h.rank("bash"), 1, "the basic comes with the branch");
    assert_eq!((h.rank("shieldwall"), h.rank("ironhide")), (1, 1));
    for gone in ["cinderstroke", "whirl", "whirl+", "pyreline"] {
        assert_eq!(h.rank(gone), 0, "{gone}");
    }
    assert_eq!(skill_points(&h.sheet()), left + 5);
    h.check_points();
    let bar = h.sheet().bar;
    assert_eq!(bar[0], Some(skill("bash")), "the attack is the branch's");
    assert!(!bar.contains(&Some(skill("whirl"))));
    // The same choice again, another class's branch, the same branch twice.
    assert_eq!(h.choose(NOWHERE, WALL, None).0, OpResult::NothingToRefund);
    assert_eq!(
        h.choose(NOWHERE, BranchId(9), None).0,
        OpResult::NothingThere
    );
    assert_eq!(
        h.choose(NOWHERE, DEBT, Some(DEBT)).0,
        OpResult::NothingThere
    );
}

/// Points that opened a cluster may come back with a branch: what stood on them comes back too.
#[test]
fn a_returned_point_never_leaves_a_shut_cluster_learned() {
    let mut h = Hero::new(15);
    // Iron Hide needs four points above it; only the whirl and pyreline points make them.
    h.learn_all(&["whirl", "pyreline", "ironhide"]);
    assert_eq!(h.choose(NOWHERE, WALL, None).0, OpResult::Ok);
    assert_eq!(h.rank("ironhide"), 0);
    h.check_points();
    let s = h.sheet();
    let cleave = h.node("cleave");
    assert_eq!(can_refund(db(), &h.tree, &s.tree, cleave, &[]), Ok(()));
}

#[test]
fn the_second_branch_lends_two_skills_without_forks_ultimate_or_key_passive() {
    let mut h = Hero::new(60);
    assert_eq!(h.choose(NOWHERE, WALL, Some(CINDER)), (OpResult::Ok, 0));
    h.learn_all(&[
        "cleave", "cleave", "cleave", "cleave", "ironhide", "ironhide",
    ]);
    h.learn_all(&[
        "bash+",
        "bash:a",
        "bash",
        "bash",
        "shieldwall",
        "shieldwall",
        "shieldwall",
    ]);
    h.learn_all(&["pyreline", "pyreline+", "cinderstroke"]);
    h.learn_all(&["hauling"]);
    let on_bar = |h: &Hero, key: &str| h.sheet().bar.contains(&Some(skill(key)));
    assert!(on_bar(&h, "pyreline") && on_bar(&h, "cinderstroke"));
    assert!(!on_bar(&h, "hauling"), "a third one is learned, not seated");
    for shut in [
        "pyreline:a",
        "avalanche",
        "cinderoath",
        "whirl",
        "reaping",
        "bloodrage",
    ] {
        assert_eq!(h.learn(shut), OpResult::Locked, "{shut}");
    }
    // A third takes the place of one of the two, never of another slot.
    let at = |h: &Hero, key: &str| {
        let bar = h.sheet().bar;
        bar.iter().position(|s| *s == Some(skill(key))).unwrap() as u8
    };
    let put = |slot: u8, key: &str| ProgressOp::SetBar {
        slot,
        skill: Some(skill(key)),
    };
    let cleave = at(&h, "cleave");
    assert_eq!(h.op(put(cleave, "hauling")).0, OpResult::SecondFull);
    let pyre = at(&h, "pyreline");
    assert_eq!(h.op(put(pyre, "hauling")).0, OpResult::Ok);
    assert_eq!(
        h.op(put(cleave, "hauling")).0,
        OpResult::Ok,
        "it only moves"
    );
    // The main branch's own.
    h.learn_all(&["shieldwall", "shieldarm", "laststand", "unbroken"]);
    h.check_points();
}

#[test]
fn the_ultimate_opens_at_30_and_the_key_passive_at_40() {
    for (level, ultimate, key) in [
        (29, OpResult::TooLow, OpResult::TooLow),
        (30, OpResult::Ok, OpResult::TooLow),
        (40, OpResult::Ok, OpResult::Ok),
    ] {
        let mut h = Hero::new(level);
        assert_eq!(h.choose(NOWHERE, WALL, None).0, OpResult::Ok);
        h.learn_all(&[
            "strike", "strike", "strike", "strike", "bash", "bash", "bash", "bash",
        ]);
        h.learn_all(&[
            "cleave",
            "cleave",
            "cleave",
            "cleave",
            "shieldwall",
            "shieldwall",
        ]);
        h.learn_all(&["ironhide", "ironhide", "ironhide", "ironhide", "ironhide"]);
        assert_eq!(h.learn("laststand"), ultimate, "level {level}");
        assert_eq!(h.learn("unbroken"), key, "level {level}");
    }
}

#[test]
fn changing_a_branch_needs_the_sage_and_is_free_below_20_then_costs_a_respec() {
    for level in [19, 20, 45] {
        let mut h = Hero::new(level);
        h.set_gold(10_000);
        assert_eq!(h.choose(NOWHERE, WALL, None), (OpResult::Ok, 0));
        // The empty second place is filled for free, anywhere.
        assert_eq!(h.choose(NOWHERE, WALL, Some(DEBT)), (OpResult::Ok, 0));
        h.learn_all(&["bash", "bash+", "shieldwall", "whirl"]);
        for (main, second) in [(CINDER, Some(DEBT)), (WALL, None), (WALL, Some(CINDER))] {
            let no = h.choose(NOWHERE, main, second).0;
            assert_eq!(no, OpResult::UnknownVendor);
        }
        let price = respec_cost(db(), level);
        assert_eq!(price == 0, level < 20);
        // The second branch becomes the main one.
        assert_eq!(h.choose(h.sage, DEBT, Some(WALL)), (OpResult::Ok, price));
        assert_eq!(h.gold(), 10_000 - price);
        assert_eq!(
            (h.rank("whirl"), h.rank("shieldwall"), h.rank("bash+")),
            (1, 1, 1)
        );
        assert_eq!(
            h.rank("strike"),
            1,
            "a basic of the trunk gives no second rank"
        );
        h.check_points();
        if price > 0 {
            h.set_gold(price - 1);
            assert_eq!(h.choose(h.sage, WALL, None).0, OpResult::NoGold);
            assert_eq!(h.sheet().branches.main, Some(DEBT));
        }
    }
}

/// The second branch can be given up at the sage, as any change: its points come back and its
/// skills leave the bar; the main branch stays whole.
#[test]
fn the_second_branch_is_given_up_at_the_sage() {
    for level in [19, 45] {
        let mut h = Hero::new(level);
        h.set_gold(10_000);
        assert_eq!(h.choose(NOWHERE, WALL, Some(CINDER)), (OpResult::Ok, 0));
        h.learn_all(&["pyreline", "pyreline+", "cinderstroke"]);
        let left = skill_points(&h.sheet());
        assert_eq!(
            h.choose(NOWHERE, WALL, None).0,
            OpResult::UnknownVendor,
            "only the sage takes it back"
        );
        let price = respec_cost(db(), level);
        assert_eq!(h.choose(h.sage, WALL, None), (OpResult::Ok, price));
        assert_eq!(h.sheet().branches.second, None);
        assert_eq!(h.gold(), 10_000 - price);
        for gone in ["pyreline", "pyreline+", "cinderstroke"] {
            assert_eq!(h.rank(gone), 0, "{gone}");
        }
        for gone in ["pyreline", "cinderstroke"] {
            assert!(!h.sheet().bar.contains(&Some(skill(gone))), "{gone}");
        }
        assert_eq!(skill_points(&h.sheet()), left + 3);
        assert_eq!(h.rank("bash"), 1, "the main branch keeps its basic");
        h.check_points();
    }
}

#[test]
fn a_respec_keeps_the_choice_and_the_basic_which_cannot_be_refunded() {
    let mut h = Hero::new(18);
    assert_eq!(h.choose(NOWHERE, WALL, Some(CINDER)).0, OpResult::Ok);
    h.learn_all(&["bash", "bash", "shieldwall", "pyreline"]);
    let refund = |h: &mut Hero, key: &str| {
        let (npc, node) = (h.sage, h.node(key));
        h.op(ProgressOp::RefundSkill { npc, node }).0
    };
    assert_eq!(refund(&mut h, "bash"), OpResult::Ok);
    assert_eq!(
        h.op(ProgressOp::RespecSkills { npc: h.sage }).0,
        OpResult::Ok
    );
    let s = h.sheet();
    assert_eq!(s.branches.main, Some(WALL));
    assert_eq!((h.rank("bash"), points_spent(&s.tree)), (1, 3));
    assert_eq!(skill_points(&s), 17);
    assert_eq!(refund(&mut h, "bash"), OpResult::Locked);
    assert_eq!(
        refund(&mut h, "strike"),
        OpResult::Ok,
        "the trunk's basic may go"
    );
}

/// A loadout saved under another choice comes back without what is shut now, and never with more
/// than the second branch's slots.
#[test]
fn a_loadout_follows_the_choice() {
    let mut h = Hero::new(40);
    h.set_gold(10_000);
    assert_eq!(h.choose(NOWHERE, CINDER, Some(WALL)).0, OpResult::Ok);
    h.learn_all(&[
        "cinderstroke",
        "pyreline",
        "pyreline",
        "cleave",
        "cleave",
        "cleave",
    ]);
    h.learn_all(&["ironhide", "ironhide", "ironhide", "hauling", "brand"]);
    let mut s = h.sheet();
    s.bar = [
        "cinderstroke",
        "pyreline",
        "hauling",
        "brand",
        "cleave",
        "ironhide",
    ]
    .map(|k| Some(skill(k)));
    h.w.set_sheet(h.a, &s);
    assert_eq!(h.op(ProgressOp::SaveLoadout { slot: 0 }).0, OpResult::Ok);
    assert_eq!(h.choose(h.sage, WALL, Some(CINDER)).0, OpResult::Ok);
    assert_eq!(h.op(ProgressOp::SwitchLoadout { slot: 0 }).0, OpResult::Ok);
    let bar = h.sheet().bar;
    let lent = |s: &SkillId| db().skills.get(s.index()).unwrap().branch == Some(CINDER);
    assert_eq!(bar.iter().flatten().filter(|s| lent(s)).count(), 2);
    assert!(bar.contains(&Some(skill("cleave"))));
}

/// Only the main branch's resource rules count, and only while it is the main one.
#[test]
fn the_main_branch_brings_its_resource_rules() {
    let mut h = Hero::new(20);
    h.set_gold(10_000);
    let after_a_second = |h: &mut Hero| {
        let from = h.w.avatars().life[usize::from(h.a)].resource;
        for _ in 0..20 {
            h.w.tick();
        }
        h.w.avatars().life[usize::from(h.a)].resource - from
    };
    assert!(
        after_a_second(&mut h) <= 0.0,
        "the Warden's own rules do not regenerate"
    );
    assert_eq!(h.choose(NOWHERE, WALL, Some(CINDER)).0, OpResult::Ok);
    assert!(
        after_a_second(&mut h) <= 0.0,
        "a second branch lends no rule"
    );
    assert_eq!(h.choose(h.sage, CINDER, None).0, OpResult::Ok);
    assert!(after_a_second(&mut h) >= 9.0);
}

/// What a save or a join may bring that the rules would never make.
#[test]
fn a_loaded_sheet_is_made_legal() {
    let h = Hero::new(50);
    let mut s = h.sheet();
    s.branches = Branches {
        main: Some(WALL),
        second: Some(WALL),
    };
    let set = |s: &mut CharacterSheet, key: &str, rank| s.tree.set_rank(h.node(key), rank);
    for (key, rank) in [("cleave", 5), ("whirl", 3), ("avalanche", 1), ("bash:a", 1)] {
        set(&mut s, key, rank);
    }
    s.bar[2] = Some(skill("whirl"));
    let joined = Hero::with(&s);
    let now = joined.sheet();
    assert_eq!((now.branches.main, now.branches.second), (Some(WALL), None));
    assert_eq!((joined.rank("cleave"), joined.rank("bash")), (5, 1));
    for gone in ["whirl", "avalanche", "bash:a"] {
        assert_eq!(joined.rank(gone), 0, "{gone}");
    }
    assert_eq!(now.bar[2], None);

    // Below the level of the choice there is none.
    s.level = 14;
    reconcile_branches(db(), &h.tree, &mut s);
    assert_eq!(s.branches, Branches::default());
}

/// A class without branches is not touched, whatever its sheet says.
#[test]
fn a_class_without_branches_stays_as_it_is() {
    let id = ClassId(db().classes.find("cyborg").unwrap() as u16);
    let (mut rng, mut uid) = (Pcg32::new(3, 1), 1);
    let before = CharacterSheet::new_starter(db(), id, &mut rng, &mut uid);
    let mut s = before;
    s.level = 60;
    s.branches.main = Some(WALL);
    reconcile_branches(db(), &build_tree(db(), id), &mut s);
    assert_eq!(
        (s.branches, s.tree, s.bar),
        (Branches::default(), before.tree, before.bar)
    );
}
