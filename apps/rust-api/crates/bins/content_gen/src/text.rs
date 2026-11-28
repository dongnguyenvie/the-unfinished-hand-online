//! Text keys. Content holds no prose: names and descriptions are derived keys
//! (`<table>.<id>.<field>`), dialogue lines are explicit keys. Both must be in `text/en.json`.

use std::collections::BTreeMap;

use rb_sim_content::common::{BaseSlot, Cluster};
use rb_sim_content::{ContentDb, Keyed, Table};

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
    each(o, &db.statuses, "status", &["name", "desc"]);
    each(o, &db.boons, "boon", &["name", "desc"]);
    each(o, &db.item_bases, "item_base", &["name"]);
    each(o, &db.affixes, "affix", &["text", "adj"]);
    each(o, &db.aspects, "aspect", &["name", "desc"]);
    each(o, &db.uniques, "unique", &["name", "flavor", "power"]);
    each(o, &db.materials, "material", &["name", "desc"]);
    each(o, &db.monsters, "monster", &["name"]);
    each(o, &db.tags, "tag", &["name"]);
    each(o, &db.elite_affixes, "elite_affix", &["name", "desc"]);
    each(o, &db.looks, "look", &["name"]);
    each(o, &db.site_kinds, "site_kind", &["name"]);
    each(o, &db.zones, "zone", &["name"]);
    each(o, &db.areas, "area", &["name"]);
    each(o, &db.npcs, "npc", &["name"]);
    each(o, &db.houses, "house", &["name", "motto"]);
    each(o, &db.chapters, "chapter", &["name"]);
    each(o, &db.titles, "title", &["name"]);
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

/// The client bundle: the checked `en.json`, sorted (`TextId` n is the n-th key).
pub fn bundle(text: &BTreeMap<String, String>) -> String {
    let mut s = serde_json::to_string_pretty(text).unwrap_or_else(|_| "{}".to_owned());
    s.push('\n');
    s
}
