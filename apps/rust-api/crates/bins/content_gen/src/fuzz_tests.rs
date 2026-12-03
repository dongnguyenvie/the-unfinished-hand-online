//! Quest content fuzz (ticket T1, mmo.md §12.7). The sim's quest engine trusts what this
//! compiler accepts, so seeded mutations of the shipped quest, dialogue and event sources must
//! never panic it, and the broken graphs it exists to catch must be refused.
//!
//! With `RB_QUEST_FUZZ_DIR` set, every accepted mutant's `content.bin` is written there, and
//! `rb_sim_world`'s `quest_fuzz` test drives the quest engine over each one
//! (`scripts/fuzz-quests.mjs` runs both). `RB_QUEST_FUZZ_ITERS` and `RB_QUEST_FUZZ_SEED`
//! change the run.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::compile;

const ITERATIONS: u64 = 1500;
const SEED: u64 = 0x5155_4553_5446_555A;

/// The tables a quest reaches: mutations go into these.
const MUTATED: [&str; 13] = [
    "quests",
    "dialogue",
    "events",
    "puzzles",
    "bounties",
    "daily_pools",
    "npcs",
    "areas",
    "spawn_groups",
    "paths",
    "flags",
    "counters",
    "titles",
];

// ---------------------------------------------------------------------------------------------
// A private copy of `content/`

fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../content")
}

fn json_files(dir: &Path, root: &Path, out: &mut BTreeMap<String, String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        // Keys use `/` on every platform: the tests look files up as `quests/side.json`.
        let name = path
            .strip_prefix(root)
            .unwrap()
            .display()
            .to_string()
            .replace('\\', "/");
        if path.is_dir() {
            if name != "gen" {
                json_files(&path, root, out);
            }
        } else if path.extension().is_some_and(|x| x == "json") {
            out.insert(name, fs::read_to_string(&path).unwrap());
        }
    }
}

struct Sources {
    root: PathBuf,
    files: BTreeMap<String, String>,
}

impl Sources {
    fn new(name: &str) -> Self {
        let from = source();
        let mut files = BTreeMap::new();
        json_files(&from, &from, &mut files);
        let root =
            std::env::temp_dir().join(format!("rb_quest_fuzz_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (file, text) in &files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        Self { root, files }
    }

    fn json(&self, file: &str) -> Value {
        serde_json::from_str(&self.files[file]).unwrap()
    }

    /// The table files of [`MUTATED`].
    fn targets(&self) -> Vec<String> {
        self.files
            .keys()
            .filter(|f| {
                let table = f.split(['/', '.']).next().unwrap();
                MUTATED.contains(&table)
            })
            .cloned()
            .collect()
    }

    fn put(&self, file: &str, value: &Value) {
        fs::write(self.root.join(file), value.to_string()).unwrap();
    }

    fn restore(&self, file: &str) {
        fs::write(self.root.join(file), &self.files[file]).unwrap();
    }

    fn compile(&self) -> Result<Vec<u8>, Vec<String>> {
        compile(&self.root).map(|(_, bin, _)| bin)
    }
}

impl Drop for Sources {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

// ---------------------------------------------------------------------------------------------
// Mutations

/// SplitMix64: the compiler crate depends on `rb_sim_content` only.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn pick<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        &list[self.below(list.len())]
    }
}

#[derive(Clone)]
enum Seg {
    Key(String),
    At(usize),
}

fn walk(v: &Value, path: &mut Vec<Seg>, out: &mut Vec<Vec<Seg>>) {
    out.push(path.clone());
    match v {
        Value::Object(map) => {
            for (k, child) in map {
                path.push(Seg::Key(k.clone()));
                walk(child, path, out);
                path.pop();
            }
        }
        Value::Array(items) => {
            for (i, child) in items.iter().enumerate() {
                path.push(Seg::At(i));
                walk(child, path, out);
                path.pop();
            }
        }
        _ => {}
    }
}

fn at<'a>(v: &'a mut Value, path: &[Seg]) -> &'a mut Value {
    path.iter().fold(v, |v, seg| match seg {
        Seg::Key(k) => v.get_mut(k.as_str()).unwrap(),
        Seg::At(i) => v.get_mut(*i).unwrap(),
    })
}

/// The field a value sits under (an array item sits under its array's field).
fn field(path: &[Seg]) -> &str {
    path.iter()
        .rev()
        .find_map(|s| match s {
            Seg::Key(k) => Some(k.as_str()),
            Seg::At(_) => None,
        })
        .unwrap_or("")
}

/// Every value in the sources, by the field it sits under, and every action: a swap with a
/// value of the same field often still loads, which is what reaches the validator.
#[derive(Default)]
struct Pool {
    by_field: BTreeMap<String, Vec<Value>>,
    actions: Vec<Value>,
    dialogues: Vec<Value>,
}

impl Pool {
    fn new(sources: &Sources) -> Self {
        let mut pool = Pool::default();
        for file in sources.targets() {
            let mut value = sources.json(&file);
            if file.starts_with("dialogue") {
                let rows = value.as_array().unwrap();
                pool.dialogues.extend(rows.iter().map(|d| d["id"].clone()));
            }
            let mut paths = Vec::new();
            walk(&value, &mut Vec::new(), &mut paths);
            for path in paths {
                let name = field(&path).to_owned();
                let v = at(&mut value, &path).clone();
                if matches!(name.as_str(), "actions" | "on_enter" | "on_complete") && v.is_object()
                {
                    pool.actions.push(v.clone());
                }
                pool.by_field.entry(name).or_default().push(v);
            }
        }
        pool
    }

    /// An action: one the content uses, or one that points the graph somewhere new.
    fn action(&self, rng: &mut Rng) -> Value {
        match rng.below(5) {
            0 | 1 => json!({ "start_dialogue": rng.pick(&self.dialogues).clone() }),
            2 => json!({ "give_gold": rng.below(1000) }),
            _ => rng.pick(&self.actions).clone(),
        }
    }
}

fn odd_value(rng: &mut Rng) -> Value {
    let odd = [
        json!(null),
        json!(0),
        json!(1),
        json!(-1),
        json!(7),
        json!(16),
        json!(17),
        json!(255),
        json!(256),
        json!(65_535),
        json!(4_294_967_295u64),
        json!(1e30),
        json!(-0.5),
        json!(""),
        json!("nope"),
        json!([]),
        json!({}),
        json!(true),
        json!(false),
        json!("done"),
        json!("end"),
        json!("always"),
    ];
    rng.pick(&odd).clone()
}

/// Adds a `start_dialogue` to one node of a dialogue file, often naming the dialogue it is in:
/// the one action that runs more of the graph at once.
fn start_from_a_node(doc: &mut Value, pool: &Pool, rng: &mut Rng) {
    let Some(rows) = doc.as_array_mut().filter(|r| !r.is_empty()) else {
        return;
    };
    let i = rng.below(rows.len());
    let row = &mut rows[i];
    let target = if rng.below(2) == 0 {
        row["id"].clone()
    } else {
        rng.pick(&pool.dialogues).clone()
    };
    let Some(nodes) = row.get_mut("nodes").and_then(Value::as_array_mut) else {
        return;
    };
    let count = nodes.len();
    let Some(node) = nodes
        .get_mut(rng.below(count))
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    node.insert("actions".to_owned(), json!([{ "start_dialogue": target }]));
}

/// One random edit of `doc`.
fn mutate(doc: &mut Value, pool: &Pool, rng: &mut Rng) {
    let mut paths = Vec::new();
    walk(doc, &mut Vec::new(), &mut paths);
    paths.retain(|p| !p.is_empty());
    let path = rng.pick(&paths).clone();
    let name = field(&path).to_owned();
    let lists: Vec<&Vec<Seg>> = paths
        .iter()
        .filter(|p| matches!(field(p), "actions" | "on_enter" | "on_complete"))
        .collect();
    match rng.below(10) {
        // A value of the same field from elsewhere: the likeliest to load.
        0..=3 => {
            if let Some(values) = pool.by_field.get(&name) {
                *at(doc, &path) = rng.pick(values).clone();
            }
        }
        4 => *at(doc, &path) = odd_value(rng),
        // Drop a field or an item.
        5 => {
            let (last, parent) = path.split_last().unwrap();
            match (at(doc, parent), last) {
                (Value::Object(map), Seg::Key(k)) => {
                    map.remove(k);
                }
                (Value::Array(items), Seg::At(i)) => {
                    items.remove(*i);
                }
                _ => {}
            }
        }
        // Repeat or reorder items.
        6 => {
            let (last, parent) = path.split_last().unwrap();
            if let (Value::Array(items), Seg::At(i)) = (at(doc, parent), last) {
                if rng.below(2) == 0 {
                    let copy = items[*i].clone();
                    items.push(copy);
                } else {
                    let j = rng.below(items.len());
                    items.swap(*i, j);
                }
            }
        }
        // Add a field another row of this kind has.
        7 => {
            let extra = [
                "requires",
                "fail_if",
                "show_if",
                "when",
                "actions",
                "on_enter",
                "on_complete",
                "choices",
                "turn_in",
                "timer_s",
                "repeat",
                "group",
                "area",
                "count",
                "mode",
                "bounty",
                "dialogue",
                "success_flag",
                "instance",
            ];
            let key = *rng.pick(&extra);
            if let (Value::Object(map), Some(values)) = (at(doc, &path), pool.by_field.get(key)) {
                map.insert(key.to_owned(), rng.pick(values).clone());
            }
        }
        // Add an action: to an action list, or a new list on an object.
        _ => {
            let action = pool.action(rng);
            if !lists.is_empty() && rng.below(2) == 0 {
                let list = (*rng.pick(&lists)).clone();
                match at(doc, &list) {
                    Value::Array(items) => items.push(action),
                    other => *other = action,
                }
            } else if let Value::Object(map) = at(doc, &path) {
                let key = *rng.pick(&["actions", "on_enter", "on_complete"]);
                match map.entry(key).or_insert_with(|| json!([])) {
                    Value::Array(items) => items.push(action),
                    other => *other = json!([action]),
                }
            }
        }
    }
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[test]
fn the_shipped_content_compiles() {
    let sources = Sources::new("shipped");
    sources.compile().expect("content/ compiles");
}

#[test]
fn mutated_quest_content_never_panics_the_compiler() {
    let sources = Sources::new("mutate");
    let base = sources.compile().expect("content/ compiles");
    let pool = Pool::new(&sources);
    let targets = sources.targets();
    // Half the runs edit quests and dialogue, where the graphs are.
    let graphs: Vec<&String> = targets
        .iter()
        .filter(|f| f.starts_with("quests") || f.starts_with("dialogue"))
        .collect();
    let corpus = std::env::var_os("RB_QUEST_FUZZ_DIR").map(PathBuf::from);
    if let Some(dir) = &corpus {
        let _ = fs::remove_dir_all(dir);
        fs::create_dir_all(dir).unwrap();
    }
    let seed = env("RB_QUEST_FUZZ_SEED", SEED);
    let iterations = env("RB_QUEST_FUZZ_ITERS", ITERATIONS);

    let (mut accepted, mut refused) = (0u64, 0u64);
    let mut panics = Vec::new();
    let mut distinct = BTreeSet::new();
    for i in 0..iterations {
        let mut rng = Rng(seed.wrapping_add(i.wrapping_mul(0x2545_F491_4F6C_DD1D)));
        let file = if rng.below(2) == 0 {
            (*rng.pick(&graphs)).clone()
        } else {
            rng.pick(&targets).clone()
        };
        let mut doc = sources.json(&file);
        let edits = [1, 1, 1, 2, 3][rng.below(5)];
        for _ in 0..edits {
            if file.starts_with("dialogue") && rng.below(4) == 0 {
                start_from_a_node(&mut doc, &pool, &mut rng);
            } else if doc.as_array().is_some_and(|a| !a.is_empty()) {
                mutate(&mut doc, &pool, &mut rng);
            }
        }
        sources.put(&file, &doc);
        match catch_unwind(AssertUnwindSafe(|| sources.compile())) {
            Ok(Ok(bin)) => {
                accepted += 1;
                if bin != base
                    && distinct.insert(bin.clone())
                    && let Some(dir) = &corpus
                {
                    fs::write(dir.join(format!("mutant_{i:05}.bin")), &bin).unwrap();
                }
            }
            Ok(Err(errors)) => {
                assert!(
                    !errors.is_empty(),
                    "iteration {i}: refused without a reason"
                );
                refused += 1;
            }
            Err(_) => panics.push(format!("iteration {i} ({file}):\n{doc}")),
        }
        sources.restore(&file);
    }
    println!(
        "quest-fuzz: {iterations} mutations, {accepted} accepted ({} changed content.bin), \
         {refused} refused, {} panics",
        distinct.len(),
        panics.len()
    );
    assert!(
        panics.is_empty(),
        "the compiler panicked (seed {seed}):\n{}",
        panics.join("\n")
    );
    // Both sides of the validator were exercised.
    assert!(refused > iterations / 10, "too few mutants refused");
    assert!(
        distinct.len() as u64 > iterations / 20,
        "too few accepted mutants change the content"
    );
}

// ---------------------------------------------------------------------------------------------
// The broken graphs the validator exists to refuse

const SIDE: &str = "quests/side.json";
const BLOT: &str = "dialogue/blot_that_speaks.json";
const UNDER: &str = "dialogue/under_name.json";

/// Applies `edit` to the first row of each file and expects a refusal mentioning `why`.
#[track_caller]
fn refused(sources: &Sources, files: &[&str], edit: impl Fn(usize, &mut Value), why: &str) {
    for (i, file) in files.iter().enumerate() {
        let mut doc = sources.json(file);
        edit(i, &mut doc[0]);
        sources.put(file, &doc);
    }
    let result = sources.compile();
    for file in files {
        sources.restore(file);
    }
    match result {
        Ok(_) => panic!("accepted content that should be refused: {why}"),
        Err(errors) => assert!(
            errors.iter().any(|e| e.contains(why)),
            "no error mentions `{why}`: {errors:#?}"
        ),
    }
}

#[test]
fn broken_quest_graphs_are_refused() {
    let s = Sources::new("quests");
    let one = |edit: fn(&mut Value), why: &str| refused(&s, &[SIDE], |_, q| edit(q), why);
    one(
        |q| q["stages"][0]["next"] = json!("done"),
        "is not reachable from the first stage",
    );
    one(
        |q| q["stages"][1]["next"] = json!({ "stage": "rats" }),
        "never reaches `done`",
    );
    one(
        |q| q["stages"][1]["next"] = json!({ "stage": "nope" }),
        "nope",
    );
    one(|q| q["stages"][1]["id"] = json!("rats"), "defined twice");
    one(|q| q["stages"] = json!([]), "has 0 stages");
    one(
        |q| q["stages"][0]["objectives"] = json!([]),
        "has 0 objectives",
    );
    one(
        |q| q["stages"][0]["objectives"][0]["count"] = json!(0),
        "count is at least 1",
    );
    one(
        |q| q["stages"][0]["objectives"][0] = json!({ "kind": "reach" }),
        "needs an `area`",
    );
    one(
        |q| q["stages"][0]["objectives"][0] = json!({ "kind": "signal" }),
        "needs a `signal` action",
    );
    one(
        |q| q["requires"] = json!({ "quest_state": { "quest": q["id"], "state": "done" } }),
        "prerequisites form a cycle",
    );
    one(
        |q| q["rewards"] = json!([{ "xp": 100_000_000 }]),
        "over the budget",
    );
    one(
        |q| q["rewards"] = json!([{ "xp_pct": 50.0 }]),
        "over quest_xp_k",
    );
    one(|q| q["level"] = json!(0), "level is 1..=level_cap");
    one(|q| q["kind"] = json!("daily"), "kind daily repeats daily");
    one(
        |q| q["kind"] = json!("weekly"),
        "kind weekly repeats weekly",
    );
    one(|q| q["kind"] = json!("bounty"), "go together");
    one(
        |q| q["giver"] = json!({ "npc": "nobody_here" }),
        "nobody_here",
    );
}

#[test]
fn broken_repeatable_xp_rules_are_refused() {
    let s = Sources::new("repeat_xp");
    let one = |file: &str, edit: fn(&mut Value), why: &str| {
        let mut v = s.json(file);
        edit(&mut v);
        s.put(file, &v);
        let errs = s.compile().expect_err(why);
        s.restore(file);
        assert!(errs.iter().any(|e| e.contains(why)), "{why}: {errs:?}");
    };
    let p = "progression.json";
    let bands = "repeat_xp.bands cover";
    one(
        p,
        |v| v["repeat_xp"]["bands"][1]["levels"] = json!([21, 44]),
        bands,
    );
    one(
        p,
        |v| v["repeat_xp"]["bands"][4]["levels"] = json!([85, 98]),
        bands,
    );
    one(p, |v| v["repeat_xp"]["bands"][0]["mul"] = json!(1.5), bands);
    let board = "repeat_xp.board names a daily character counter";
    one(
        p,
        |v| v["repeat_xp"]["board"]["counter"] = json!("errand_week"),
        board,
    );
    one(p, |v| v["repeat_xp"]["board"]["per_day"] = json!(6), board);
    one(
        "bounties.json",
        |v| v[0]["xp_pct"] = json!(0.7),
        "is not in 0..=quest_xp_k",
    );
}

#[test]
fn broken_dialogue_graphs_are_refused() {
    let s = Sources::new("dialogue");
    let one = |edit: fn(&mut Value), why: &str| refused(&s, &[BLOT], |_, d| edit(d), why);
    one(
        |d| d["entries"][0]["if"] = json!({ "level_ge": 2 }),
        "the last entry has no condition",
    );
    one(|d| d["entries"] = json!([]), "at least one entry");
    one(
        |d| {
            d["nodes"][0]["choices"].as_array_mut().unwrap().remove(1);
        },
        "is not reachable from an entry",
    );
    one(
        |d| d["nodes"][3]["choices"][0]["actions"] = json!([{ "give_gold": 5 }]),
        "grants something",
    );
    one(
        |d| d["nodes"][0]["choices"][0]["goto"] = json!({ "node": "nope" }),
        "nope",
    );
}

/// A node's actions run as the node opens, so `start_dialogue` that leads back to the node it
/// came from recurses in the sim until the stack overflows, which ends the whole process.
#[test]
fn a_dialogue_that_starts_itself_is_refused() {
    let s = Sources::new("cycles");
    let start = |id: &str| json!([{ "start_dialogue": id }]);
    refused(
        &s,
        &[BLOT],
        |_, d| d["nodes"][0]["actions"] = start("blot_that_speaks"),
        "start_dialogue",
    );
    // A node a choice leads to, starting the dialogue at an entry that reaches it again.
    refused(
        &s,
        &[BLOT],
        |_, d| {
            d["entries"] = json!([{ "node": "m110_notname" }, { "node": "m110_blot" }]);
            d["entries"][0]["if"] = json!({ "level_ge": 2 });
            d["nodes"][1]["actions"] = start("blot_that_speaks");
        },
        "start_dialogue",
    );
    // Through a second dialogue.
    refused(
        &s,
        &[BLOT, UNDER],
        |i, d| {
            d["nodes"][0]["actions"] = start(["under_name", "blot_that_speaks"][i]);
        },
        "start_dialogue",
    );
}

#[test]
fn a_dialogue_may_start_another_that_does_not_lead_back() {
    let s = Sources::new("chains");
    let mut doc = s.json(BLOT);
    // A later node (not an entry) may start a dialogue, itself included: the new entry's
    // actions do not run this node again.
    doc[0]["nodes"][1]["actions"] = json!([{ "start_dialogue": "blot_that_speaks" }]);
    doc[0]["nodes"][0]["actions"] = json!([{ "start_dialogue": "under_name" }]);
    s.put(BLOT, &doc);
    if let Err(errors) = s.compile() {
        panic!("refused: {errors:#?}");
    }
}

// ---------------------------------------------------------------------------------------------
// Class branches (docs/content/class-branches.md)

/// The shipped content with three made-up Warden branches, as a class release writes them.
fn branched(s: &Sources) -> BTreeMap<&'static str, Value> {
    let of = |key: &str| match key {
        "bash" | "shieldwall" | "laststand" | "unbroken" | "shieldarm" => "wall",
        "whirl" | "reaping" | "bloodrage" | "wrath" => "debt",
        "cinderstroke" | "pyreline" | "avalanche" | "cinderoath" => "cinder",
        _ => "",
    };
    let mut files = BTreeMap::new();
    for file in ["skills.json", "passives.json", "key_passives.json"] {
        let mut doc = s.json(file);
        for row in doc.as_array_mut().unwrap() {
            let branch = of(row["id"].as_str().unwrap());
            if !branch.is_empty() {
                row["branch"] = json!(branch);
            }
        }
        files.insert(file, doc);
    }
    let row = |id: &str, basic: &str, first: &str| json!({ "id": id, "class": "warden", "basic": basic, "first": first });
    let mut cinder = row("cinder", "cinderstroke", "pyreline");
    cinder["resource_rules"] = json!([{ "on_hurt": { "per_pct": 0.6 } }]);
    files.insert(
        "branches.json",
        // A basic of the trunk serves a branch too.
        json!([
            row("wall", "bash", "shieldwall"),
            row("debt", "strike", "whirl"),
            cinder
        ]),
    );
    let mut text = s.json("text/en.json");
    for b in ["wall", "debt", "cinder"] {
        text[format!("branch.{b}.name")] = json!("A branch");
        text[format!("branch.{b}.line")] = json!("What it plays like.");
    }
    text["branch.cinder.rule"] = json!("How its resource fills.");
    files.insert("text/en.json", text);
    files
}

#[test]
fn a_class_with_three_branches_compiles_and_broken_ones_are_refused() {
    let s = Sources::new("branches");
    let good = branched(&s);
    let compile = |files: &BTreeMap<&'static str, Value>| {
        for (file, doc) in files {
            s.put(file, doc);
        }
        s.compile()
    };
    let content = rb_sim_content::Content::decode(&compile(&good).unwrap()).unwrap();
    let db = &content.db;
    assert_eq!(db.branches.len(), 3);
    let bash = db.skills.get(db.skills.find("bash").unwrap()).unwrap();
    assert_eq!(bash.branch.map(|b| b.index()), db.branches.find("wall"));

    let refused = |file: &'static str, edit: &dyn Fn(&mut Value), why: &str| {
        let mut files = good.clone();
        edit(files.get_mut(file).unwrap());
        let errors = compile(&files).expect_err(why);
        assert!(errors.iter().any(|e| e.contains(why)), "{why}: {errors:?}");
    };
    let b = "branches.json";
    fn row<'a>(doc: &'a mut Value, id: &str) -> &'a mut Value {
        let rows = doc.as_array_mut().unwrap();
        rows.iter_mut().find(|r| r["id"] == id).unwrap()
    }
    refused(
        b,
        &|d| d[0]["basic"] = json!("shieldwall"),
        "`basic` is a basic skill",
    );
    refused(
        b,
        &|d| d[0]["basic"] = json!("cinderstroke"),
        "`basic` is a basic skill",
    );
    refused(
        b,
        &|d| d[0]["first"] = json!("laststand"),
        "`first` is a skill of the branch",
    );
    refused(
        b,
        &|d| d[0]["first"] = json!("cleave"),
        "`first` is a skill of the branch",
    );
    let spark = |d: &mut Value| row(d, "spark")["branch"] = json!("wall");
    refused("skills.json", &spark, "is of another class");
    let cleave = |d: &mut Value| row(d, "cleave")["branch"] = json!("debt");
    refused("skills.json", &cleave, "are of the trunk");
    let trunk = |d: &mut Value| {
        row(d, "wrath").as_object_mut().unwrap().remove("branch");
    };
    refused("key_passives.json", &trunk, "names its `branch`");
    let fourth = |d: &mut Value| {
        let mut more = d[0].clone();
        more["id"] = json!("fourth");
        d.as_array_mut().unwrap().push(more);
    };
    refused(b, &fourth, "has 4 branches: none or 3");
    let wordless = |d: &mut Value| {
        d.as_object_mut().unwrap().remove("branch.cinder.rule");
    };
    refused("text/en.json", &wordless, "missing `branch.cinder.rule`");
}
