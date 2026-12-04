//! Text keys. Content holds no prose: names and descriptions are derived keys
//! (`<table>.<id>.<field>`), dialogue lines are explicit keys. Both must be in `text/en.json`. The
//! other languages of [`LANGS`] translate the same keys; a key they lack falls back to English.

use std::collections::{BTreeMap, BTreeSet};

use rb_sim_content::common::{BaseSlot, Cluster};
use rb_sim_content::endgame::BossRule;
use rb_sim_content::{ContentDb, Keyed, Table};

/// The source language: it holds every key, and `TextId`s are its sorted keys.
pub const SOURCE_LANG: &str = "en";

/// Every other language the game ships: `text/<lang>.json`, one client bundle each.
pub const LANGS: &[&str] = &["vi"];

/// A language's bundle and the number of keys it took from English.
pub struct Merged {
    pub text: BTreeMap<String, String>,
    pub missing: usize,
}

/// `translation` laid over `en`: the result has exactly `en`'s keys, so `TextId`s hold in every
/// language.
pub fn with_fallback(
    en: &BTreeMap<String, String>,
    translation: &BTreeMap<String, String>,
) -> Merged {
    let mut missing = 0;
    let text = en
        .iter()
        .map(|(key, english)| {
            let line = translation.get(key).unwrap_or_else(|| {
                missing += 1;
                english
            });
            (key.clone(), line.clone())
        })
        .collect();
    Merged { text, missing }
}

/// The `{slot}` names of a line.
fn slots(line: &str) -> BTreeSet<&str> {
    line.split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
        .collect()
}

/// What is wrong in a translation: a key English does not have (a typo would be dropped unnoticed),
/// an empty line, or `{slots}` that differ from the English line's (the client could not fill them).
pub fn check_translation(
    lang: &str,
    en: &BTreeMap<String, String>,
    translation: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut errs = Vec::new();
    for (key, line) in translation {
        let at = format!("content/text/{lang}.json");
        match en.get(key) {
            None => errs.push(format!("{at}: `{key}` is not in {SOURCE_LANG}.json")),
            Some(_) if line.trim().is_empty() => errs.push(format!("{at}: `{key}` is empty")),
            Some(english) if slots(english) != slots(line) => errs.push(format!(
                "{at}: `{key}` must keep the {{slots}} of {SOURCE_LANG}.json"
            )),
            Some(_) => {}
        }
    }
    errs
}

fn each<T: Keyed>(out: &mut Vec<String>, table: &Table<T>, prefix: &str, fields: &[&str]) {
    for row in table.rows() {
        for f in fields {
            out.push(format!("{prefix}.{}.{f}", row.key()));
        }
    }
}

fn cluster_name(c: Cluster) -> &'static str {
    match c {
        Cluster::Basic => "basic",
        Cluster::Core => "core",
        Cluster::Defensive => "defensive",
        Cluster::Mobility => "mobility",
        Cluster::Mastery => "mastery",
        Cluster::Ultimate => "ultimate",
        Cluster::Key => "key",
    }
}

fn slot_name(s: BaseSlot) -> &'static str {
    match s {
        BaseSlot::Helm => "helm",
        BaseSlot::Chest => "chest",
        BaseSlot::Gloves => "gloves",
        BaseSlot::Legs => "legs",
        BaseSlot::Boots => "boots",
        BaseSlot::Amulet => "amulet",
        BaseSlot::Ring => "ring",
        BaseSlot::Weapon => "weapon",
        BaseSlot::Offhand => "offhand",
        BaseSlot::Mount => "mount",
    }
}

/// Every derived text key the content needs.
pub fn derived(db: &ContentDb) -> Vec<String> {
    let mut out = Vec::new();
    let o = &mut out;
    each(o, &db.stats, "stat", &["name"]);
    each(
        o,
        &db.classes,
        "class",
        &["name", "tagline", "about", "resource"],
    );
    each(
        o,
        &db.skills,
        "skill",
        &[
            "name",
            "desc",
            "enhance",
            "upgrade.0.name",
            "upgrade.0.desc",
            "upgrade.1.name",
            "upgrade.1.desc",
        ],
    );
    each(o, &db.passives, "passive", &["name", "desc"]);
    each(o, &db.key_passives, "key_passive", &["name", "desc"]);
    each(o, &db.branches, "branch", &["name", "line"]);
    for b in db.branches.rows() {
        if b.resource_rules.is_some() {
            o.push(format!("branch.{}.rule", b.key));
        }
    }
    each(o, &db.statuses, "status", &["name", "desc"]);
    each(o, &db.boons, "boon", &["name", "desc"]);
    each(o, &db.item_bases, "item_base", &["name"]);
    each(o, &db.affixes, "affix", &["text", "adj"]);
    each(o, &db.aspects, "aspect", &["name", "desc"]);
    each(o, &db.uniques, "unique", &["name", "flavor", "power"]);
    each(o, &db.item_sets, "item_set", &["name"]);
    for set in db.item_sets.rows() {
        for n in 0..set.bonuses.len() {
            o.push(format!("item_set.{}.bonus.{n}", set.key));
        }
    }
    each(o, &db.materials, "material", &["name", "desc"]);
    each(o, &db.gems, "gem", &["name", "desc"]);
    each(o, &db.recipes, "recipe", &["name"]);
    each(o, &db.monsters, "monster", &["name"]);
    for m in db.monsters.rows() {
        if m.drop_unique.is_some() {
            o.push(format!("monster.{}.lore", m.key));
        }
    }
    each(o, &db.tags, "tag", &["name"]);
    each(o, &db.elite_affixes, "elite_affix", &["name", "desc"]);
    each(o, &db.looks, "look", &["name"]);
    each(o, &db.site_kinds, "site_kind", &["name"]);
    each(o, &db.zones, "zone", &["name"]);
    each(o, &db.areas, "area", &["name"]);
    each(o, &db.npcs, "npc", &["name"]);
    each(o, &db.houses, "house", &["name", "motto"]);
    each(o, &db.chapters, "chapter", &["name"]);
    each(o, &db.spots, "spot", &["name"]);
    each(o, &db.world_tiers, "world_tier", &["name", "desc"]);
    each(o, &db.key_affixes, "key_affix", &["name", "desc"]);
    each(o, &db.bosses, "boss", &["name"]);
    each(o, &db.pets, "pet", &["name", "desc"]);
    each(o, &db.companions, "companion", &["name", "desc"]);
    for c in db.companions.rows() {
        for n in &c.nodes {
            for f in ["name", "desc"] {
                o.push(format!("companion.{}.node.{}.{f}", c.key, n.key));
            }
        }
    }
    if !db.companions.is_empty() {
        o.push("companion.corvin.name".to_owned());
    }
    for b in db.bosses.rows() {
        if matches!(b.rule, BossRule::World { .. }) {
            o.push(format!("boss.{}.warn", b.key));
        }
    }
    each(o, &db.titles, "title", &["name"]);
    each(o, &db.notebooks, "notebook", &["name", "place"]);
    for nb in db.notebooks.rows() {
        for page in &nb.pages {
            o.push(format!("notebook.{}.page.{page}", nb.key));
        }
    }
    each(o, &db.achievements, "achievement", &["name", "desc"]);
    each(o, &db.seasons, "season", &["name", "theme"]);
    for s in db.seasons.rows() {
        for g in &s.journey {
            o.push(format!("season.{}.goal.{}", s.key, g.id));
        }
    }
    each(o, &db.quests, "quest", &["title", "summary"]);
    each(o, &db.events, "event", &["name"]);
    each(o, &db.bounties, "bounty", &["title", "track"]);
    each(o, &db.puzzles, "puzzle", &["name"]);
    each(o, &db.mastery_boards, "mastery_board", &["name"]);
    each(o, &db.mastery_nodes, "mastery_node", &["name"]);
    for c in &db.clusters {
        o.push(format!("cluster.{}.name", cluster_name(c.id)));
    }
    for n in 0..db.item_rules.tiers.len() {
        o.push(format!("tier.{n}.name"));
    }
    for n in 0..db.nemesis.names_first {
        o.push(format!("nemesis.first.{n}"));
    }
    for n in 0..db.nemesis.names_second {
        o.push(format!("nemesis.second.{n}"));
    }
    for n in 0..db.item_rules.rare_first {
        o.push(format!("rare.first.{n}"));
    }
    for (slot, count) in &db.item_rules.rare_second {
        for n in 0..*count {
            o.push(format!("rare.{}.{n}", slot_name(*slot)));
        }
    }
    out
}

/// A client bundle: one language's checked text, sorted (`TextId` n is the n-th key).
pub fn bundle(text: &BTreeMap<String, String>) -> String {
    let mut s = serde_json::to_string_pretty(text).unwrap_or_else(|_| "{}".to_owned());
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(rows: &[(&str, &str)]) -> BTreeMap<String, String> {
        rows.iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn vi_falls_back_to_en_per_missing_key() {
        let en = map(&[("npc.a.name", "Sage"), ("quest.q.title", "The Road")]);
        let vi = map(&[("quest.q.title", "Con Đường")]);
        let merged = with_fallback(&en, &vi);
        assert_eq!(merged.missing, 1);
        assert_eq!(
            merged.text,
            map(&[("npc.a.name", "Sage"), ("quest.q.title", "Con Đường")])
        );
        assert_eq!(with_fallback(&en, &BTreeMap::new()).text, en);
        assert!(check_translation("vi", &en, &vi).is_empty());
    }

    #[test]
    fn translation_errors() {
        let en = map(&[("a", "Hit {n} of {name}"), ("b", "Bee")]);
        let ok = map(&[("a", "{name}: {n}")]);
        assert!(check_translation("vi", &en, &ok).is_empty());
        let bad = map(&[("a", "Đánh {n}"), ("b", " "), ("c", "Xê")]);
        assert_eq!(check_translation("vi", &en, &bad).len(), 3);
    }
}
