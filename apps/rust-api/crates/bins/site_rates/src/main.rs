//! Writes the numbers behind the site's crafting and drop-rate page (`/rates/`): the upgrade,
//! socket, imprint and reroll rules, the item drop counts and the rarity weights, read from the very functions and
//! constants the zone sim runs (`rb_sim_world`), so the page cannot drift from the game. The forge's
//! odds and materials are read from `<content>/item_rules.json` `crafting`, as the sim reads them.
//!
//! `rb_bin_site_rates --content <dir> --out <file>`
//!
//! The item levels the page samples are the start of each item tier in `<content>/item_rules.json`.
//! Recipes and gems are content data: the site reads them from `content/` itself. The output is
//! gitignored and written only when its bytes change; `apps/web/test/site-rates.test.ts` checks the
//! page against it and against `content/`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rb_sim_content::common::{BaseSlot, Rarity};
use rb_sim_world::rpg::items::{
    DropRank, MAX_SOCKETS, RarityOdds, WorldTier, rarity_weights, sockets_for_slot,
};
use rb_sim_world::rpg::loot::{BOSS_UNIQUE_CHANCE, SMART_LOOT_CHANCE, item_drops, rarity_floor};
use rb_sim_world::zone::systems::crafting::{
    add_socket_gold_cost, imprint_gold_cost, imprint_materials, reroll_gold_cost, reroll_materials,
    unsocket_gold_cost, upgrade_gold_cost, upgrade_materials,
};
use serde_json::{Map, Value, json};

const USAGE: &str = "usage: rb_bin_site_rates --content <dir> --out <file>";

/// Bumped when the shape of the output changes (the site reads it).
const FORMAT: u32 = 1;

/// Gem grades `1..=5` (Grain to Cake).
const GEM_GRADES: u8 = 5;

/// The item level a rarity roll switches to its full legendary and unique weights.
const RARITY_ILVLS: [u16; 2] = [1, 5];

fn parse_args(mut argv: impl Iterator<Item = String>) -> Result<(PathBuf, PathBuf), String> {
    let (mut content, mut out) = (None, None);
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--content" => content = argv.next().map(PathBuf::from),
            "--out" => out = argv.next().map(PathBuf::from),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    match (content, out) {
        (Some(c), Some(o)) => Ok((c, o)),
        _ => Err(USAGE.to_owned()),
    }
}

/// `<content>/item_rules.json`.
fn item_rules(content: &Path) -> Result<Value, String> {
    let path = content.join("item_rules.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The start of each item tier.
fn tier_ilvls(rules: &Value) -> Result<Vec<u16>, String> {
    let tiers = rules["tiers"]
        .as_array()
        .ok_or("item_rules.json: no tiers")?;
    tiers
        .iter()
        .map(|t| small(&t["min_ilvl"], "tiers.min_ilvl"))
        .collect()
}

fn small<T: TryFrom<u64>>(v: &Value, name: &str) -> Result<T, String> {
    v.as_u64()
        .and_then(|v| T::try_from(v).ok())
        .ok_or_else(|| format!("item_rules.json: bad {name}"))
}

fn text(v: &Value, name: &str) -> Result<String, String> {
    v.as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("item_rules.json: bad {name}"))
}

/// The forge's numbers, from `crafting` (`rb_sim_content::items::CraftingRules`).
struct Forge {
    upgrade_chance: Vec<u8>,
    upgrade_drop_at: u8,
    upgrade_stat_pct: f64,
    ward_material: String,
    socket_material: String,
    gem_combine_count: u8,
}

fn forge(rules: &Value) -> Result<Forge, String> {
    let c = &rules["crafting"];
    let chance = c["upgrade_chance"]
        .as_array()
        .ok_or("item_rules.json: no crafting.upgrade_chance")?;
    Ok(Forge {
        upgrade_chance: chance
            .iter()
            .map(|v| small(v, "crafting.upgrade_chance"))
            .collect::<Result<_, _>>()?,
        upgrade_drop_at: small(&c["upgrade_drop_at"], "crafting.upgrade_drop_at")?,
        upgrade_stat_pct: c["upgrade_stat_pct"]
            .as_f64()
            .ok_or("item_rules.json: bad crafting.upgrade_stat_pct")?,
        ward_material: text(&c["ward_material"], "crafting.ward_material")?,
        socket_material: text(&c["socket_material"], "crafting.socket_material")?,
        gem_combine_count: small(&c["gem_combine_count"], "crafting.gem_combine_count")?,
    })
}

fn mats(list: &[(&'static str, u32)]) -> Value {
    Value::Array(
        list.iter()
            .filter(|(_, n)| *n > 0)
            .map(|(m, n)| json!({ "material": m, "count": n }))
            .collect(),
    )
}

const fn rarity_key(r: Rarity) -> &'static str {
    match r {
        Rarity::Common => "common",
        Rarity::Magic => "magic",
        Rarity::Rare => "rare",
        Rarity::Legendary => "legendary",
        Rarity::Unique => "unique",
    }
}

const fn slot_key(s: BaseSlot) -> &'static str {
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

/// Percent, rounded to two decimals so the JSON stays stable.
fn pct(part: f32, total: f32) -> f64 {
    if total <= 0.0 {
        return 0.0;
    }
    (f64::from(part / total) * 10_000.0).round() / 100.0
}

fn upgrade(ilvls: &[u16], forge: &Forge) -> Value {
    let levels: Vec<Value> = (1u8..)
        .zip(&forge.upgrade_chance)
        .map(|(next, &chance)| {
            let from = next - 1;
            json!({
                "to": next,
                "chance": chance,
                "drops_on_fail": from >= forge.upgrade_drop_at,
                "gold": ilvls.iter().map(|&i| upgrade_gold_cost(next, i)).collect::<Vec<_>>(),
                "materials": mats(&upgrade_materials(next)),
            })
        })
        .collect();
    json!({
        "max": forge.upgrade_chance.len(),
        "drop_at": forge.upgrade_drop_at,
        "stat_pct": (forge.upgrade_stat_pct * 1000.0).round() / 10.0,
        "ward": forge.ward_material,
        "levels": levels,
    })
}

fn sockets(ilvls: &[u16], forge: &Forge) -> Value {
    let mut slots: Vec<Value> = BaseSlot::ALL
        .iter()
        .map(|&s| json!({ "slot": slot_key(s), "sockets": sockets_for_slot(s, false) }))
        .collect();
    slots.push(json!({ "slot": "weapon_2h", "sockets": sockets_for_slot(BaseSlot::Weapon, true) }));
    json!({
        "max": MAX_SOCKETS,
        "slots": slots,
        "add_material": forge.socket_material,
        "add_gold": ilvls.iter().map(|&i| add_socket_gold_cost(i)).collect::<Vec<_>>(),
        "unsocket_gold": (1..=GEM_GRADES).map(unsocket_gold_cost).collect::<Vec<_>>(),
        "combine_count": forge.gem_combine_count,
    })
}

fn imprint(ilvls: &[u16]) -> Value {
    let row = |r: Rarity| {
        json!({
            "rarity": rarity_key(r),
            "gold": ilvls.iter().map(|&i| imprint_gold_cost(r, i)).collect::<Vec<_>>(),
            "materials": ilvls.iter().map(|&i| mats(&imprint_materials(r, i))).collect::<Vec<_>>(),
        })
    };
    Value::Array(vec![row(Rarity::Rare), row(Rarity::Legendary)])
}

fn reroll(ilvls: &[u16]) -> Value {
    let row = |r: Rarity| {
        json!({
            "rarity": rarity_key(r),
            // The first reroll; each later one on the same item doubles the gold.
            "gold": ilvls.iter().map(|&i| reroll_gold_cost(r, i, 0)).collect::<Vec<_>>(),
            "second_gold": ilvls.iter().map(|&i| reroll_gold_cost(r, i, 1)).collect::<Vec<_>>(),
            "materials": mats(&reroll_materials(r, 0)),
        })
    };
    Value::Array(vec![
        row(Rarity::Magic),
        row(Rarity::Rare),
        row(Rarity::Legendary),
    ])
}

fn rarity() -> Value {
    let ranks = [
        ("normal", DropRank::Normal),
        ("elite", DropRank::Elite),
        ("boss", DropRank::Boss),
        ("chest", DropRank::Chest),
    ];
    let tiers = [WorldTier::I, WorldTier::II, WorldTier::III, WorldTier::IV];
    let mut rows = Vec::new();
    for &ilvl in &RARITY_ILVLS {
        for &(rank_key, rank) in &ranks {
            for &tier in &tiers {
                let odds = RarityOdds {
                    magic_find: 1.0,
                    rank,
                    ilvl,
                    tier,
                };
                // The weights of one roll, then the rank's floor (a Common from a chest is Magic).
                let mut folded = [0.0f32; 5];
                let mut total = 0.0f32;
                for &(r, w) in &rarity_weights(&odds) {
                    let w = w.max(0.0);
                    folded[rarity_floor(rank, r) as usize] += w;
                    total += w;
                }
                let mut pcts = Map::new();
                for &r in Rarity::ALL {
                    pcts.insert(
                        rarity_key(r).to_owned(),
                        json!(pct(folded[r as usize], total)),
                    );
                }
                rows.push(json!({
                    "min_ilvl": ilvl,
                    "rank": rank_key,
                    "tier": tier as u8,
                    "pct": pcts,
                }));
            }
        }
    }
    let drops: Vec<Value> = ranks
        .iter()
        .map(|&(key, rank)| {
            let (sure, extra) = item_drops(rank, 1.0);
            json!({ "rank": key, "sure": sure, "extra_pct": pct(extra, 1.0) })
        })
        .collect();
    json!({
        "ilvls": RARITY_ILVLS,
        "rows": rows,
        "drops": drops,
        "boss_unique_pct": pct(BOSS_UNIQUE_CHANCE, 1.0),
        "smart_loot_pct": pct(SMART_LOOT_CHANCE, 1.0),
    })
}

fn build(content: &Path) -> Result<Value, String> {
    let rules = item_rules(content)?;
    let ilvls = tier_ilvls(&rules)?;
    let forge = forge(&rules)?;
    Ok(json!({
        "format": FORMAT,
        "ilvls": ilvls,
        "upgrade": upgrade(&ilvls, &forge),
        "sockets": sockets(&ilvls, &forge),
        "imprint": imprint(&ilvls),
        "reroll": reroll(&ilvls),
        "rarity": rarity(),
    }))
}

fn run() -> Result<(), String> {
    let (content, out) = parse_args(std::env::args().skip(1))?;
    let value = build(&content)?;
    let mut bytes = serde_json::to_vec_pretty(&value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    if fs::read(&out).is_ok_and(|old| old == bytes) {
        return Ok(());
    }
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(&out, bytes).map_err(|e| format!("{}: {e}", out.display()))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("site-rates: {e}");
            ExitCode::FAILURE
        }
    }
}
