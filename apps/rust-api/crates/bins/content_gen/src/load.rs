//! Reads `content/` into a `ContentDb`.
//!
//! A table `<name>` is `content/<name>.json` and/or every `content/<name>/*.json` (in file name
//! order), each a JSON array of rows; a missing table is empty. Row order is id order. First
//! every row's `id` is collected, so rows may point at any table, in any order; then each row is
//! read through the author resolver, which turns string keys into dense ids.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use rb_sim_content::author::{Keys, set_local_scope, with_keys};
use rb_sim_content::ids::Kind;
use rb_sim_content::world::XpBand;
use rb_sim_content::{ContentDb, Keyed, Table};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::text;

pub struct Row {
    pub file: String,
    pub value: Value,
}

pub struct Loaded {
    pub db: ContentDb,
    pub keys: Keys,
    pub text: BTreeMap<String, String>,
    /// `(lang, text/<lang>.json)` for each of [`text::LANGS`]; empty when the file is absent.
    pub translations: Vec<(&'static str, BTreeMap<String, String>)>,
    /// The source file of each row, per table (error messages).
    pub files: BTreeMap<Kind, Vec<String>>,
}

/// The file and folder name of each keyed table (its `ContentDb` field).
pub const fn file_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Stat => "stats",
        Kind::Param => "params",
        Kind::Text => "text",
        Kind::Class => "classes",
        Kind::Skill => "skills",
        Kind::Passive => "passives",
        Kind::KeyPassive => "key_passives",
        Kind::Branch => "branches",
        Kind::Status => "statuses",
        Kind::Boon => "boons",
        Kind::ItemBase => "item_bases",
        Kind::Affix => "affixes",
        Kind::Aspect => "aspects",
        Kind::Unique => "uniques",
        Kind::Material => "materials",
        Kind::Gem => "gems",
        Kind::Recipe => "recipes",
        Kind::Monster => "monsters",
        Kind::Tag => "tags",
        Kind::EliteAffix => "elite_affixes",
        Kind::Look => "looks",
        Kind::SiteKind => "site_kinds",
        Kind::Zone => "zones",
        Kind::Area => "areas",
        Kind::Npc => "npcs",
        Kind::SpawnGroup => "spawn_groups",
        Kind::Path => "paths",
        Kind::House => "houses",
        Kind::Chapter => "chapters",
        Kind::Flag => "flags",
        Kind::Title => "titles",
        Kind::Cue => "cues",
        Kind::Quest => "quests",
        Kind::Dialogue => "dialogue",
        Kind::Event => "events",
        Kind::Bounty => "bounties",
        Kind::Puzzle => "puzzles",
        Kind::DailyPool => "daily_pools",
        Kind::MasteryBoard => "mastery_boards",
        Kind::MasteryNode => "mastery_nodes",
        Kind::Counter => "counters",
        Kind::Spot => "spots",
        Kind::WorldTier => "tiers",
        Kind::KeyAffix => "keys",
        Kind::Boss => "bosses",
        Kind::Season => "seasons",
        Kind::ItemSet => "item_sets",
        Kind::Pet => "pets",
        Kind::Companion => "companions",
        Kind::Notebook => "notebooks",
        Kind::Achievement => "achievements",
        Kind::Local => "",
    }
}

fn read_json(path: &Path, root: &Path) -> Result<(String, Value), String> {
    let name = path
        .strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
        .replace('\\', "/");
    let text = fs::read_to_string(path).map_err(|e| format!("content/{name}: {e}"))?;
    let value = serde_json::from_str(&text).map_err(|e| format!("content/{name}: {e}"))?;
    Ok((format!("content/{name}"), value))
}

/// Every row of a table, from `<name>.json` and `<name>/*.json`.
fn read_rows(root: &Path, name: &str, errs: &mut Vec<String>) -> Vec<Row> {
    let mut files = Vec::new();
    let single = root.join(format!("{name}.json"));
    if single.is_file() {
        files.push(single);
    }
    let dir = root.join(name);
    if dir.is_dir() {
        match fs::read_dir(&dir) {
            Ok(entries) => {
                let mut more: Vec<_> = entries
                    .filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "json"))
                    .collect();
                more.sort();
                files.extend(more);
            }
            Err(e) => errs.push(format!("{}: {e}", dir.display())),
        }
    }
    let mut rows = Vec::new();
    for path in files {
        match read_json(&path, root) {
            Ok((file, Value::Array(items))) => {
                rows.extend(items.into_iter().map(|value| Row {
                    file: file.clone(),
                    value,
                }));
            }
            Ok((file, _)) => errs.push(format!("{file}: a table file is a JSON array of rows")),
            Err(e) => errs.push(e),
        }
    }
    rows
}

fn row_key(row: &Row) -> Option<&str> {
    row.value.get("id").and_then(Value::as_str)
}

/// The `id`s of a list field (a quest's stages, a dialogue's nodes): the row's local scope.
fn local_keys(row: &Row, field: &str) -> Vec<String> {
    row.value
        .get(field)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|i| i.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn table<T: DeserializeOwned + Keyed>(
    kind: Kind,
    rows: &[Row],
    local: Option<&str>,
    errs: &mut Vec<String>,
) -> Table<T> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let key = row_key(row).unwrap_or("?");
        if let Some(field) = local {
            let names = local_keys(row, field);
            let mut seen = std::collections::BTreeSet::new();
            for n in &names {
                if !seen.insert(n) {
                    errs.push(format!(
                        "{}: {kind} `{key}`: `{n}` is defined twice in {field}",
                        row.file
                    ));
                }
            }
            set_local_scope(names);
        }
        match T::deserialize(&row.value) {
            Ok(v) => out.push(v),
            Err(e) => errs.push(format!("{}: {kind} `{key}`: {e}", row.file)),
        }
    }
    Table::new(out)
}

fn single<T: DeserializeOwned + Default>(root: &Path, name: &str, errs: &mut Vec<String>) -> T {
    let path = root.join(format!("{name}.json"));
    if !path.is_file() {
        errs.push(format!("content/{name}.json is missing"));
        return T::default();
    }
    match read_json(&path, root) {
        Ok((file, value)) => T::deserialize(&value).unwrap_or_else(|e| {
            errs.push(format!("{file}: {e}"));
            T::default()
        }),
        Err(e) => {
            errs.push(e);
            T::default()
        }
    }
}

pub fn load(root: &Path) -> Result<Loaded, Vec<String>> {
    let mut errs = Vec::new();
    if !root.is_dir() {
        return Err(vec![format!("{}: not a directory", root.display())]);
    }

    // Text: flat key → prose maps. TextId n is the n-th key of en.json in sorted order.
    let text = read_text(root, text::SOURCE_LANG, &mut errs);
    let translations = text::LANGS
        .iter()
        .map(|lang| {
            let has_file = root.join(format!("text/{lang}.json")).is_file();
            let map = if has_file {
                read_text(root, lang, &mut errs)
            } else {
                BTreeMap::new()
            };
            (*lang, map)
        })
        .collect();

    stray_text_files(root, &mut errs);
    stray_files(root, &mut errs);

    let mut keys = Keys::default();
    if let Err(e) = keys.add(Kind::Text, text.keys().cloned().collect()) {
        errs.push(e);
    }
    let mut rows: BTreeMap<Kind, Vec<Row>> = BTreeMap::new();
    let mut files = BTreeMap::new();
    for kind in Kind::TABLES {
        if kind == Kind::Text {
            continue;
        }
        let list = read_rows(root, file_name(kind), &mut errs);
        let mut names = Vec::with_capacity(list.len());
        for (i, row) in list.iter().enumerate() {
            match row_key(row) {
                Some(k) if valid_key(k) => names.push(k.to_owned()),
                Some(k) => {
                    errs.push(format!(
                        "{}: {kind} `{k}`: ids are [A-Za-z0-9_], starting with a letter",
                        row.file
                    ));
                    names.push(k.to_owned());
                }
                None => {
                    errs.push(format!("{}: {kind} row {i} has no string `id`", row.file));
                    names.push(format!("#{i}"));
                }
            }
        }
        if let Err(e) = keys.add(kind, names) {
            errs.push(e);
        }
        files.insert(kind, list.iter().map(|r| r.file.clone()).collect());
        rows.insert(kind, list);
    }
    if !errs.is_empty() {
        return Err(errs);
    }

    let (db, keys) = with_keys(keys, || {
        let empty = Vec::new();
        let r = |k: Kind| rows.get(&k).unwrap_or(&empty);
        let e = &mut errs;
        let mut db = ContentDb {
            stats: table(Kind::Stat, r(Kind::Stat), None, e),
            params: table(Kind::Param, r(Kind::Param), None, e),
            texts: Table::new(text.keys().cloned().collect()),
            classes: table(Kind::Class, r(Kind::Class), None, e),
            skills: table(Kind::Skill, r(Kind::Skill), None, e),
            passives: table(Kind::Passive, r(Kind::Passive), None, e),
            key_passives: table(Kind::KeyPassive, r(Kind::KeyPassive), None, e),
            branches: table(Kind::Branch, r(Kind::Branch), None, e),
            statuses: table(Kind::Status, r(Kind::Status), None, e),
            boons: table(Kind::Boon, r(Kind::Boon), None, e),
            item_bases: table(Kind::ItemBase, r(Kind::ItemBase), None, e),
            affixes: table(Kind::Affix, r(Kind::Affix), None, e),
            aspects: table(Kind::Aspect, r(Kind::Aspect), None, e),
            uniques: table(Kind::Unique, r(Kind::Unique), None, e),
            materials: table(Kind::Material, r(Kind::Material), None, e),
            gems: table(Kind::Gem, r(Kind::Gem), None, e),
            recipes: table(Kind::Recipe, r(Kind::Recipe), None, e),
            monsters: table(Kind::Monster, r(Kind::Monster), None, e),
            tags: table(Kind::Tag, r(Kind::Tag), None, e),
            elite_affixes: table(Kind::EliteAffix, r(Kind::EliteAffix), None, e),
            looks: table(Kind::Look, r(Kind::Look), None, e),
            site_kinds: table(Kind::SiteKind, r(Kind::SiteKind), None, e),
            zones: table(Kind::Zone, r(Kind::Zone), None, e),
            areas: table(Kind::Area, r(Kind::Area), None, e),
            npcs: table(Kind::Npc, r(Kind::Npc), None, e),
            spawn_groups: table(Kind::SpawnGroup, r(Kind::SpawnGroup), None, e),
            paths: table(Kind::Path, r(Kind::Path), None, e),
            houses: table(Kind::House, r(Kind::House), None, e),
            chapters: table(Kind::Chapter, r(Kind::Chapter), None, e),
            flags: table(Kind::Flag, r(Kind::Flag), None, e),
            titles: table(Kind::Title, r(Kind::Title), None, e),
            cues: table(Kind::Cue, r(Kind::Cue), None, e),
            quests: table(Kind::Quest, r(Kind::Quest), Some("stages"), e),
            dialogues: table(Kind::Dialogue, r(Kind::Dialogue), Some("nodes"), e),
            events: table(Kind::Event, r(Kind::Event), None, e),
            bounties: table(Kind::Bounty, r(Kind::Bounty), None, e),
            puzzles: table(Kind::Puzzle, r(Kind::Puzzle), None, e),
            daily_pools: table(Kind::DailyPool, r(Kind::DailyPool), None, e),
            mastery_boards: table(Kind::MasteryBoard, r(Kind::MasteryBoard), None, e),
            mastery_nodes: table(Kind::MasteryNode, r(Kind::MasteryNode), None, e),
            counters: table(Kind::Counter, r(Kind::Counter), None, e),
            spots: table(Kind::Spot, r(Kind::Spot), None, e),
            world_tiers: table(Kind::WorldTier, r(Kind::WorldTier), None, e),
            key_affixes: table(Kind::KeyAffix, r(Kind::KeyAffix), None, e),
            bosses: table(Kind::Boss, r(Kind::Boss), None, e),
            seasons: table(Kind::Season, r(Kind::Season), None, e),
            item_sets: table(Kind::ItemSet, r(Kind::ItemSet), None, e),
            pets: table(Kind::Pet, r(Kind::Pet), None, e),
            companions: table(Kind::Companion, r(Kind::Companion), None, e),
            notebooks: table(Kind::Notebook, r(Kind::Notebook), None, e),
            achievements: table(Kind::Achievement, r(Kind::Achievement), None, e),
            clusters: single(root, SINGLES[0], e),
            item_rules: single(root, SINGLES[1], e),
            monster_rules: single(root, SINGLES[2], e),
            progression: single(root, SINGLES[3], e),
            board: single(root, SINGLES[4], e),
            vendors: single(root, SINGLES[5], e),
            spot_rules: single(root, SINGLES[7], e),
            rifts: single(root, SINGLES[8], e),
            nemesis: single(root, SINGLES[9], e),
            ink_flood: single(root, SINGLES[10], e),
            golden_hour: single(root, SINGLES[13], e),
            pvp: single(root, SINGLES[11], e),
            scrapers: single(root, SINGLES[12], e),
            register: single(root, SINGLES[14], e),
        };
        let xp_bands: Vec<XpBand> = single(root, SINGLES[6], e);
        set_local_scope(Vec::new());
        fill_xp(&mut db);
        fill_xp_scale(&mut db, &xp_bands, e);
        db
    });
    if !errs.is_empty() {
        return Err(errs);
    }
    Ok(Loaded {
        db,
        keys,
        text,
        translations,
        files,
    })
}

/// `text/<lang>.json`: a flat map of key to prose.
fn read_text(root: &Path, lang: &str, errs: &mut Vec<String>) -> BTreeMap<String, String> {
    let name = format!("text/{lang}.json");
    match read_json(&root.join(&name), root) {
        Ok((_, value)) => serde_json::from_value(value).unwrap_or_else(|e| {
            errs.push(format!("content/{name}: a flat map of key to text: {e}"));
            BTreeMap::new()
        }),
        Err(e) => {
            errs.push(e);
            BTreeMap::new()
        }
    }
}

/// A file in `text/` that no language reads is an error (`vn.json` for `vi.json`).
fn stray_text_files(root: &Path, errs: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root.join("text")) else {
        return;
    };
    let mut stray: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| {
            let known = name
                .strip_suffix(".json")
                .is_some_and(|stem| stem == text::SOURCE_LANG || text::LANGS.contains(&stem));
            !known && !name.starts_with('.')
        })
        .collect();
    stray.sort();
    for name in stray {
        errs.push(format!(
            "content/text/{name}: not a language in LANGS (content_gen/src/text.rs)"
        ));
    }
}

/// The files that are one block each, not rows (in `ContentDb` field order).
const SINGLES: [&str; 15] = [
    "clusters",
    "item_rules",
    "monster_rules",
    "progression",
    "board",
    "vendors",
    "xp_scale",
    "spot_rules",
    "rifts",
    "nemesis",
    "ink_flood",
    "pvp",
    "scraper_rules",
    "golden_hour",
    "register",
];

/// A file or folder in `content/` that no table reads is an error, so a misspelt table name
/// (`quest.json`) cannot drop its rows unnoticed. `gen/` (the output) and `*.md` are allowed.
fn stray_files(root: &Path, errs: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let mut stray: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry.path().is_dir();
        let known = if is_dir {
            name == "gen"
                || name == "text"
                || name == crate::wanderers::WANDERERS.dir
                || name == crate::wanderers::SCRAPERS.dir
                || Kind::TABLES
                    .iter()
                    .any(|k| *k != Kind::Text && file_name(*k) == name)
        } else {
            name.ends_with(".md")
                || name.strip_suffix(".json").is_some_and(|stem| {
                    SINGLES.contains(&stem)
                        || Kind::TABLES
                            .iter()
                            .any(|k| *k != Kind::Text && file_name(*k) == stem)
                })
        };
        if !known && !name.starts_with('.') {
            stray.push(name);
        }
    }
    stray.sort();
    for name in stray {
        errs.push(format!(
            "content/{name}: no table reads this (a typo in a table name?)"
        ));
    }
}

/// Ids are snake_case; stat and parameter ids keep the reference's camelCase (`lifePct`).
fn valid_key(k: &str) -> bool {
    k.starts_with(|c: char| c.is_ascii_alphabetic())
        && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Writes `xp_scale.json` as one multiplier per level, so the sim reads a table. The rows must
/// cover `1..=level_cap` in order, with positive multipliers.
fn fill_xp_scale(db: &mut ContentDb, bands: &[XpBand], errs: &mut Vec<String>) {
    let cap = u16::from(db.progression.level_cap);
    let mut table = vec![1.0_f32];
    let mut next = 1_u16;
    for band in bands {
        let [lo, hi] = band.levels.map(u16::from);
        if lo != next || hi < lo || hi > cap || band.scale.iter().any(|s| *s <= 0.0) {
            errs.push(format!(
                "content/xp_scale.json: levels [{lo}, {hi}]: rows cover 1..={cap} in order, with positive scales"
            ));
            return;
        }
        let [from, to] = band.scale;
        for l in lo..=hi {
            let t = f32::from(l - lo) / f32::from((hi - lo).max(1));
            table.push(from + (to - from) * t);
        }
        next = hi + 1;
    }
    if next != cap + 1 {
        errs.push(format!(
            "content/xp_scale.json: the rows stop at level {}, the cap is {cap}",
            next - 1
        ));
    }
    db.progression.monster_xp_scale = table;
}

/// `xp_to_next(l) = round(base · l^exp)` for 1..=cap (the reference's `xpToNext`), so the sim
/// reads a table and never calls `powf`.
fn fill_xp(db: &mut ContentDb) {
    let p = &mut db.progression;
    let (base, exp) = (f64::from(p.xp_base), f64::from(p.xp_exp));
    p.xp_to_next = (0..=u32::from(p.level_cap))
        .map(|l| {
            if l == 0 {
                0
            } else {
                (base * f64::from(l).powf(exp)).round() as u32
            }
        })
        .collect();
    let at_cap = f64::from(p.xp_to_next.last().copied().unwrap_or(0));
    let growth = f64::from(p.mastery.growth);
    p.mastery_xp_to_next = (0..p.mastery.cap)
        .map(|m| (at_cap * growth.powi(i32::from(m))).round() as u64)
        .collect();
}
