//! The sage's price and the points a branch change gives back, on the cases the web client runs too
//! (`apps/web/test/skill-rules-parity.test.ts`: `sage-rules.ts`, `branch-rules.ts`). The table has
//! its own small tree: the Warden is cut down to it, so shipped content can change.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use rb_sim_content::combat::BranchDef;
use rb_sim_content::common::{Cluster, SkillCategory};
use rb_sim_content::ids::{BranchId, ClassId, SkillId};
use rb_sim_content::{Content, ContentDb, Table};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::branch::Branches;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::tree::{NodeIndex, NodeSource, Tree, TreeAllocation, build_tree};
use rb_sim_world::zone::systems::progression::{reconcile_branches, respec_cost, skill_points};
use serde_json::Value;

const TABLE: &str = include_str!("fixtures/skill_rules_parity.json");

fn content() -> Content {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
}

fn table() -> Value {
    serde_json::from_str(TABLE).unwrap()
}

fn rows(v: &Value) -> &[Value] {
    v.as_array().unwrap()
}

fn int(v: &Value) -> i64 {
    v.as_i64().unwrap()
}

fn num<T: TryFrom<i64>>(v: &Value) -> T {
    T::try_from(int(v)).ok().unwrap()
}

fn cluster(key: &str) -> Cluster {
    match key {
        "basic" => Cluster::Basic,
        "core" => Cluster::Core,
        "defensive" => Cluster::Defensive,
        "mobility" => Cluster::Mobility,
        "mastery" => Cluster::Mastery,
        "ultimate" => Cluster::Ultimate,
        "key" => Cluster::Key,
        _ => panic!("cluster {key}"),
    }
}

fn category(c: Cluster) -> SkillCategory {
    match c {
        Cluster::Basic => SkillCategory::Basic,
        Cluster::Core => SkillCategory::Core,
        Cluster::Defensive => SkillCategory::Defensive,
        Cluster::Mobility => SkillCategory::Mobility,
        Cluster::Mastery => SkillCategory::Mastery,
        Cluster::Ultimate => SkillCategory::Ultimate,
        Cluster::Key => panic!("a skill is no key passive"),
    }
}

/// The rows of the Warden that stand for the table's, and the other rows of the class given away.
struct Cut {
    skills: Vec<usize>,
    passives: Vec<usize>,
    keys: Vec<usize>,
}

/// Rewrites the Warden of `db` into the table's tree, branches, gates and levels.
fn cut_the_warden(db: &mut ContentDb, t: &Value) -> (ClassId, Cut) {
    let class = ClassId(db.classes.find("warden").unwrap() as u16);
    let other = ClassId(u16::from(class.0 == 0));
    let nodes = rows(&t["tree"]);
    let of_kind = |kind: &'static str| nodes.iter().filter(move |n| n["kind"] == kind);
    let clusters = rows(&t["clusters"]);
    assert_eq!(clusters.len(), db.clusters.len());
    for (have, want) in db.clusters.iter_mut().zip(clusters) {
        assert_eq!(have.id, cluster(want["key"].as_str().unwrap()));
        have.req = num(&want["req"]);
    }
    let branch = |n: &Value| (int(&n["owner"]) >= 0).then(|| BranchId(num(&n["owner"])));
    let at = |n: &Value| db.clusters[num::<usize>(&n["cluster"])].id;

    let mut skills = db.skills.rows().to_vec();
    let mine: Vec<usize> = (0..skills.len())
        .filter(|&i| skills[i].class == class)
        .collect();
    let cut_skills: Vec<usize> = of_kind("skill")
        .map(|n| {
            let i = mine[num::<usize>(&n["id"])];
            skills[i].branch = branch(n);
            skills[i].category = category(at(n));
            i
        })
        .collect();
    for &i in mine.iter().filter(|i| !cut_skills.contains(i)) {
        skills[i].class = other;
    }

    let mut passives = db.passives.rows().to_vec();
    let mine: Vec<usize> = (0..passives.len())
        .filter(|&i| passives[i].class == class)
        .collect();
    let cut_passives: Vec<usize> = of_kind("passive")
        .map(|n| {
            let i = mine[num::<usize>(&n["id"])];
            passives[i].branch = branch(n);
            passives[i].cluster = category(at(n));
            passives[i].max = 5;
            i
        })
        .collect();
    for &i in mine.iter().filter(|i| !cut_passives.contains(i)) {
        passives[i].class = other;
    }

    let mut keys = db.key_passives.rows().to_vec();
    let mine: Vec<usize> = (0..keys.len())
        .filter(|&i| keys[i].class == class)
        .collect();
    let cut_keys: Vec<usize> = of_kind("key")
        .map(|n| {
            let i = mine[num::<usize>(&n["id"])];
            keys[i].branch = branch(n);
            i
        })
        .collect();
    for &i in mine.iter().filter(|i| !cut_keys.contains(i)) {
        keys[i].class = other;
    }

    let branches = rows(&t["branches"])
        .iter()
        .enumerate()
        .map(|(b, row)| BranchDef {
            key: format!("parity_{b}"),
            class,
            basic: SkillId(cut_skills[num::<usize>(&row["basic"])] as u16),
            first: SkillId(cut_skills[num::<usize>(&row["first"])] as u16),
            resource_rules: None,
            effects: Vec::new(),
            pvp: Default::default(),
        })
        .collect();
    db.skills = Table::new(skills);
    db.passives = Table::new(passives);
    db.key_passives = Table::new(keys);
    db.branches = Table::new(branches);
    let rules = &mut db.progression.branches;
    rules.choose_level = num(&t["rules"]["choose"]);
    rules.ultimate_level = num(&t["rules"]["ultimate"]);
    rules.key_level = num(&t["rules"]["key"]);
    let cut = Cut {
        skills: cut_skills,
        passives: cut_passives,
        keys: cut_keys,
    };
    (class, cut)
}

/// The tree the sim builds is the table's, node for node.
fn assert_same_tree(db: &ContentDb, tree: &Tree, t: &Value, cut: &Cut) {
    let nodes = rows(&t["tree"]);
    assert_eq!(tree.len(), nodes.len());
    for (have, want) in tree.nodes().iter().zip(nodes) {
        let row = |list: &[usize], i: usize| list.iter().position(|&x| x == i).unwrap() as i64;
        let (kind, id) = match have.source {
            NodeSource::Skill(s) => ("skill", row(&cut.skills, s.index())),
            NodeSource::Enhance(s) => ("enhance", row(&cut.skills, s.index())),
            NodeSource::Upgrade { skill, .. } => ("upgrade", row(&cut.skills, skill.index())),
            NodeSource::Passive(p) => ("passive", row(&cut.passives, p.index())),
            NodeSource::Key(k) => ("key", row(&cut.keys, k.index())),
        };
        assert_eq!(want["kind"], kind);
        assert_eq!(int(&want["id"]), id);
        assert_eq!(db.clusters[num::<usize>(&want["cluster"])].id, have.cluster);
        assert_eq!(
            int(&want["owner"]),
            have.branch.map_or(-1, |b| i64::from(b.0))
        );
        assert_eq!(
            int(&want["requires"]),
            have.requires.map_or(-1, |r| r.index() as i64)
        );
    }
}

#[test]
fn the_respec_price_is_the_web_clients_on_every_case() {
    let mut content = content();
    for c in rows(&table()["respec"]) {
        let rules = &mut content.db.progression.respec;
        rules.free_below_level = num(&c["freeBelow"]);
        rules.level_sq_div = num(&c["levelSqDiv"]);
        let level = num(&c["level"]);
        assert_eq!(
            respec_cost(&content.db, level),
            num::<u32>(&c["cost"]),
            "level {level}"
        );
    }
}

#[test]
fn a_branch_change_gives_back_the_points_the_web_client_shows() {
    let t = table();
    let mut content = content();
    let (class, cut) = cut_the_warden(&mut content.db, &t);
    let db = &content.db;
    let tree = build_tree(db, class);
    assert_same_tree(db, &tree, &t, &cut);
    let choice = |v: &Value| {
        let of = |v: &Value| (int(v) >= 0).then(|| BranchId(num(v)));
        Branches {
            main: of(&v[0]),
            second: of(&v[1]),
        }
    };
    let (mut rng, mut uid) = (Pcg32::new(3, 1), 1);
    for c in rows(&t["refunds"]) {
        let mut sheet = CharacterSheet::new_starter(db, class, &mut rng, &mut uid);
        sheet.level = num(&c["level"]);
        sheet.branches = choice(&c["now"]);
        sheet.tree = TreeAllocation::new();
        for r in rows(&c["ranks"]) {
            sheet.tree.set_rank(NodeIndex(num(&r[0])), num(&r[1]));
        }
        let before = skill_points(&sheet);
        sheet.branches = choice(&c["to"]);
        reconcile_branches(db, &tree, &mut sheet);
        assert_eq!(
            skill_points(&sheet).saturating_sub(before),
            num::<u16>(&c["back"]),
            "{}",
            c["name"]
        );
    }
}
