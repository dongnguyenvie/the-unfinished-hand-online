//! Zone spot rules, spots, vendors, cues, allies, house wars, duel grounds, and world state.

use std::collections::BTreeSet;

use rb_sim_content::common::{ItemKind, MonsterRank, PvpPolicy};
use rb_sim_content::events::Schedule;
use rb_sim_content::ids::Kind;
use rb_sim_content::items::SpecialKind;
use rb_sim_content::quests::{MAX_WORLD_COUNTERS, MAX_WORLD_FLAGS};
use rb_sim_content::world::{
    AreaKind, AreaShape, CueKind, FlagScope, HOUSES, MAX_BEATS, MAX_HOOKS, MAX_SPOT_PACK_SIZE,
    MAX_SPOT_PACKS, MAX_ZONE_SPOTS, SpawnWho, SpotRules,
};

use super::Ctx;

/// The side of an overworld zone in world units (mmo.md §5.1).
const ZONE_SIDE: f32 = 1024.0;
/// The tonic tiers the sim knows (`POTION_TIERS`).
const POTION_TIERS: usize = 5;

/// The pool the sim's `MAX_MONSTERS` gives a zone.
const MONSTER_POOL: u16 = 768;

/// `spot_rules.json`: what the spot system can hold and chances that add up.
pub(super) fn spot_rules(cx: &mut Ctx) {
    let r: SpotRules = cx.db.spot_rules;
    let chance = |c: f32| (0.0..=1.0).contains(&c);
    let checks = [
        (
            r.active_radius > 0.0 && r.despawn_radius > r.active_radius,
            "0 < active_radius < despawn_radius",
        ),
        (
            r.party_step >= 0.0 && r.party_max >= 1.0,
            "party_step is not negative and party_max is at least 1",
        ),
        (
            (1..=MONSTER_POOL).contains(&r.channel_cap),
            "channel_cap is 1..=768",
        ),
        (
            chance(r.elite_chance)
                && chance(r.elite_night_bonus)
                && chance(r.champion_chance)
                && chance(r.champion_chance + r.elite_chance + r.elite_night_bonus),
            "the elite and champion chances are not negative and add up to at most 1",
        ),
        (
            (2..=MAX_SPOT_PACK_SIZE).contains(&usize::from(r.champion_size)),
            "champion_size is 2..=8",
        ),
        (
            r.party_margin >= 0.0
                && r.pack_spread >= 0.0
                && r.spawn_clearance >= 0.0
                && r.ambient_margin >= 0.0,
            "distances are not negative",
        ),
        (
            (0.0..=0.05).contains(&r.treasure_chance)
                && r.treasure_chance + r.champion_chance + r.elite_chance + r.elite_night_bonus
                    <= 1.0,
            "treasure_chance is 0..=0.05 and leaves the elite and champion bands room",
        ),
    ];
    for (ok, msg) in checks {
        if !ok {
            cx.errs.push(format!("content/spot_rules.json: {msg}"));
        }
    }
    // The treasure creature (§13.2): a `flee` monster with a `spill`.
    match r.treasure.and_then(|t| cx.db.monsters.get(t.index())) {
        Some(m) if m.special.kind == SpecialKind::Flee && m.spill.is_some() => {}
        Some(m) => cx.errs.push(format!(
            "content/spot_rules.json: treasure `{}` needs a `flee` special and a `spill`",
            m.key
        )),
        None if r.treasure_chance > 0.0 => cx.errs.push(
            "content/spot_rules.json: a treasure_chance above 0 needs a `treasure` monster".into(),
        ),
        None => {}
    }
}

/// Training spots (mmo.md §13.2): sane packs inside their zone, and 4–8 per placed zone that
/// cover its band by day.
pub(super) fn spots(cx: &mut Ctx) {
    let db = cx.db;
    for (i, s) in db.spots.rows().iter().enumerate() {
        let Some(zone) = db.zones.get(s.zone.index()) else {
            continue;
        };
        let [lo, hi] = s.level;
        if lo > hi || lo < zone.band[0] || hi > zone.band[1] {
            cx.err(
                Kind::Spot,
                i,
                &s.key,
                "level is [min, max] inside the zone band",
            );
        }
        if s.pack.is_empty()
            || s.pack
                .iter()
                .any(|m| m.weight == 0 || m.rank == MonsterRank::Boss)
            || s.pack_size[0] == 0
            || s.pack_size[0] > s.pack_size[1]
            || usize::from(s.pack_size[1]) > MAX_SPOT_PACK_SIZE
            || u16::from(s.pack_size[1]) > db.spot_rules.channel_cap
            || s.packs == 0
        {
            cx.err(
                Kind::Spot,
                i,
                &s.key,
                "needs weighted monsters, a pack size and packs",
            );
        }
        if f32::from(s.packs) * db.spot_rules.party_max > MAX_SPOT_PACKS as f32 {
            cx.err(
                Kind::Spot,
                i,
                &s.key,
                format!("packs × spot_rules.party_max is at most {MAX_SPOT_PACKS}"),
            );
        }
        if !(20..=40).contains(&s.respawn_s) {
            cx.err(Kind::Spot, i, &s.key, "respawn_s is 20..=40");
        }
        let inside = zone.at.is_some_and(|at| {
            (0..2).all(|k| (s.at[k] - f32::from(at[k]) * ZONE_SIDE).abs() + s.r <= ZONE_SIDE / 2.0)
        });
        if s.r <= 0.0 || !inside {
            cx.err(
                Kind::Spot,
                i,
                &s.key,
                "the circle lies inside its placed zone",
            );
        }
    }
    for (z, zone) in db.zones.rows().iter().enumerate() {
        if zone.at.is_none() {
            continue;
        }
        let here = || db.spots.rows().iter().filter(|s| s.zone.index() == z);
        let n = here().count();
        if !(4..=MAX_ZONE_SPOTS).contains(&n) {
            cx.err(
                Kind::Zone,
                z,
                &zone.key,
                format!("has {n} training spots, needs 4..={MAX_ZONE_SPOTS}"),
            );
        }
        let gap = (zone.band[0]..=zone.band[1])
            .find(|l| !here().any(|s| !s.night && (s.level[0]..=s.level[1]).contains(l)));
        if let Some(l) = gap {
            cx.err(
                Kind::Zone,
                z,
                &zone.key,
                format!("no day-time training spot for level {l}"),
            );
        }
    }
}

/// `vendors.json`: what the sim's stock bits and tonic tiers can hold, and a stock for every
/// class at every tier.
pub(super) fn vendors(cx: &mut Ctx) {
    let db = cx.db;
    let v = &db.vendors;
    let mut bad = Vec::new();
    if v.buy_markup == 0 || v.tonic_seconds_per_gold == 0 {
        bad.push("buy_markup and tonic_seconds_per_gold are positive".to_owned());
    }
    if v.potion_tiers.len() != POTION_TIERS || v.refill_per_charge.len() != POTION_TIERS {
        bad.push(format!(
            "potion_tiers and refill_per_charge hold {POTION_TIERS} rows"
        ));
    }
    let numbered = v
        .tiers
        .iter()
        .enumerate()
        .all(|(i, t)| usize::from(t.tier) == i + 1);
    if v.tiers.is_empty() || !numbered {
        bad.push("tiers are numbered 1, 2, … in order".to_owned());
    }
    for (i, m) in v.mounts.iter().enumerate() {
        let base = db.item_bases.get(m.base.index());
        if !base.is_some_and(|b| b.kind == ItemKind::Mount && !b.special) {
            bad.push(format!("mounts[{i}].base is a mount that is not special"));
        }
        if m.price == 0 || m.level == 0 || m.zones.is_empty() {
            bad.push(format!(
                "mounts[{i}] has a price, a level and at least one zone"
            ));
        }
        if v.mounts[..i].iter().any(|o| o.base == m.base) {
            bad.push(format!("mounts[{i}].base is sold twice"));
        }
    }
    let stocks = [&v.smith, &v.alchemist];
    if stocks
        .iter()
        .any(|s| s.size == 0 || s.size > 8 || s.slots.is_empty())
    {
        bad.push("a stock has 1..=8 rows and at least one slot".to_owned());
    }
    let rising = v
        .studio_stock
        .windows(2)
        .all(|p| p[0].min_rep < p[1].min_rep);
    if !rising || v.studio_stock.first().is_some_and(|t| t.min_rep == 0) {
        bad.push("studio_stock min_rep is positive and rises".to_owned());
    }
    if stocks
        .iter()
        .any(|s| v.studio_stock.len() > usize::from(s.size))
    {
        bad.push("studio_stock has no more tiers than a stock has rows".to_owned());
    }
    for t in &v.tiers {
        if t.max_ilvl == 0 || t.rarity.iter().sum::<u32>() == 0 {
            bad.push(format!(
                "tier {}: max_ilvl and a rarity weight are positive",
                t.tier
            ));
        }
        for class in db.classes.rows() {
            for stock in stocks {
                // The sim's `usable_by`, over the bases this tier carries everywhere: a regional base
                // is only stocked in its own zones, so it does not count.
                let any = t.bases.iter().any(|id| {
                    db.item_bases
                        .get(id.index())
                        .filter(|b| b.zones.is_empty())
                        .is_some_and(|b| {
                            let held = |list: &[String]| {
                                b.weapon_type.as_ref().is_some_and(|w| list.contains(w))
                            };
                            stock.slots.contains(&b.slot)
                                && (!b.special || class.gear.contains(id))
                                && match b.kind {
                                    ItemKind::Weapon => held(&class.weapons),
                                    ItemKind::Offhand => held(&class.offhands),
                                    ItemKind::Armor | ItemKind::Jewelry => true,
                                    ItemKind::Mount => false,
                                }
                        })
                });
                if !any {
                    bad.push(format!(
                        "tier {}: a stock has nothing for class `{}`",
                        t.tier, class.key
                    ));
                }
            }
        }
    }
    // A regional base in a tier's list is stocked in a town of that tier, or never.
    for t in &v.tiers {
        for id in &t.bases {
            let Some(b) = db.item_bases.get(id.index()) else {
                continue;
            };
            let sold = b.zones.is_empty()
                || b.levels[0] <= t.max_ilvl
                    && b.zones.iter().any(|z| {
                        db.zones
                            .get(z.index())
                            .is_some_and(|z| z.vendor_tier == t.tier)
                    });
            if !sold {
                bad.push(format!(
                    "tier {}: `{}` is made for no town of this tier",
                    t.tier, b.key
                ));
            }
        }
    }
    for (i, z) in db.zones.rows().iter().enumerate() {
        if usize::from(z.vendor_tier) > v.tiers.len() {
            cx.err(
                Kind::Zone,
                i,
                &z.key,
                "vendor_tier has no row in vendors.json",
            );
        }
    }
    cx.errs.extend(
        bad.into_iter()
            .map(|m| format!("content/vendors.json: {m}")),
    );
}

/// A cutscene's beats are short, and only a cutscene or camera cue has them.
pub(super) fn cues(cx: &mut Ctx) {
    let db = cx.db;
    for (i, cue) in db.cues.rows().iter().enumerate() {
        if cue.beats.is_empty() {
            continue;
        }
        if !matches!(cue.kind, CueKind::Cutscene | CueKind::Camera) {
            cx.err(
                Kind::Cue,
                i,
                &cue.key,
                "only a cutscene or camera cue has beats",
            );
        }
        if cue.beats.len() > MAX_BEATS || cue.beats.iter().any(|b| !(1..=12).contains(&b.secs)) {
            cx.err(
                Kind::Cue,
                i,
                &cue.key,
                format!("at most {MAX_BEATS} beats of 1..=12 seconds"),
            );
        }
    }
}

/// An ally strikes, and stands only where a quest spawns it.
pub(super) fn allies(cx: &mut Ctx) {
    let db = cx.db;
    for (i, npc) in db.npcs.rows().iter().enumerate() {
        let Some(a) = npc.ally else {
            continue;
        };
        if !(a.damage > 0.0 && a.reach > 0.0 && a.every_s >= 0.2) {
            cx.err(
                Kind::Npc,
                i,
                &npc.key,
                "an ally has damage, reach and every_s >= 0.2",
            );
        }
        let spawned = db.spawn_groups.rows().iter().any(|g| {
            g.members
                .iter()
                .any(|m| matches!(m.who, SpawnWho::Npc { npc } if npc.index() == i))
        });
        if !spawned {
            cx.err(
                Kind::Npc,
                i,
                &npc.key,
                "an ally is brought on by a spawn group",
            );
        }
    }
}

/// House wars and territories (mmo.md §15.7, §15.8, P28).
pub(super) fn wars(cx: &mut Ctx) {
    let db = cx.db;
    let p = &db.progression;
    if db.houses.len() != HOUSES {
        cx.errs.push(format!(
            "content/houses.json: {} houses, the game has {HOUSES}",
            db.houses.len()
        ));
    }
    for (i, h) in db.houses.rows().iter().enumerate() {
        if h.holding_repair_off > 100 {
            cx.err(
                Kind::House,
                i,
                &h.key,
                "holding_repair_off is a percent (0..=100)",
            );
        }
    }
    let a = p.arena;
    if a.ilvl == 0 || a.wait_s == 0 || a.fight_s == 0 {
        cx.errs
            .push("content/progression.json: arena needs ilvl, wait_s and fight_s".to_owned());
    }
    for (i, z) in db.zones.rows().iter().enumerate() {
        let Some(t) = &z.territory else {
            continue;
        };
        let [min, max] = t.window;
        if z.at.is_none() || min > max || max > p.level_cap {
            cx.err(
                Kind::Zone,
                i,
                &z.key,
                "a territory is a placed zone with a `window` [min, max] within the level cap",
            );
        }
        let half = ZONE_SIDE / 2.0;
        if !(1..=MAX_HOOKS).contains(&t.hooks.len())
            || t.hooks.iter().flatten().any(|v| v.abs() >= half)
        {
            cx.err(
                Kind::Zone,
                i,
                &z.key,
                format!("a territory has 1..={MAX_HOOKS} hooks inside the zone"),
            );
        }
    }
    let mut at_war = BTreeSet::new();
    for (i, e) in db.events.rows().iter().enumerate() {
        let Some(war) = e.war else {
            continue;
        };
        let clocked = matches!(e.schedule, Schedule::Daily { .. } | Schedule::Weekly { .. });
        if !clocked || e.instance.is_some() || e.pvp != Some(PvpPolicy::War) || e.duration_s < 60 {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "a war needs a `daily` or `weekly` schedule, `pvp: war`, no instance and at least 60 s",
            );
        }
        if war.radius <= 0.0 || war.capture_s == 0 {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "`war` needs a radius and a capture_s",
            );
        }
        for place in e.places() {
            if db
                .zones
                .get(place.zone.index())
                .is_some_and(|z| z.territory.is_none())
            {
                cx.err(
                    Kind::Event,
                    i,
                    &e.key,
                    "a war runs only in territories (`zones.json` `territory`)",
                );
            }
            if !at_war.insert(place.zone.index()) {
                cx.err(Kind::Event, i, &e.key, "a territory has one war event");
            }
        }
    }
}

/// A zone saves its world flags and counters in a fixed record (§5.4).
/// Smallest and largest radius of a duel ground: room for two fighters, small enough to stay one place.
const DUEL_GROUND_R: [f32; 2] = [6.0, 24.0];

/// Duel grounds (mmo.md §15.2): a `duel` area is a placed circle with the `duel` policy, and only such an
/// area has that policy; it overlaps no other placed area or training spot of its zone (no story spot, road
/// stop or monster pack lies inside); and a zone that is `safe` everywhere has one, so its refusal can send a
/// player there.
pub(super) fn duel_grounds(cx: &mut Ctx) {
    let db = cx.db;
    for (i, z) in db.zones.rows().iter().enumerate() {
        if z.pvp == PvpPolicy::Duel {
            cx.err(
                Kind::Zone,
                i,
                &z.key,
                "`duel` is an area policy, not a zone's",
            );
        }
        let has_ground = db
            .areas
            .rows()
            .iter()
            .any(|a| a.zone.index() == i && a.kind == AreaKind::Duel);
        if z.pvp == PvpPolicy::Safe && !has_ground {
            cx.err(Kind::Zone, i, &z.key, "a `safe` zone needs a `duel` area");
        }
    }
    for (i, e) in db.events.rows().iter().enumerate() {
        if e.pvp == Some(PvpPolicy::Duel) {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "`duel` is an area policy, not an event's",
            );
        }
    }
    for (i, a) in db.areas.rows().iter().enumerate() {
        let duel_pvp = a.pvp == Some(PvpPolicy::Duel);
        if (a.kind == AreaKind::Duel) != duel_pvp {
            cx.err(
                Kind::Area,
                i,
                &a.key,
                "a `duel` area has `pvp: duel`, and only it",
            );
        }
        if a.kind != AreaKind::Duel {
            continue;
        }
        let AreaShape::Circle { x, z, r } = a.shape else {
            cx.err(Kind::Area, i, &a.key, "a `duel` area is a `circle`");
            continue;
        };
        if !(DUEL_GROUND_R[0]..=DUEL_GROUND_R[1]).contains(&r) {
            cx.err(
                Kind::Area,
                i,
                &a.key,
                format!(
                    "a `duel` area's `r` is {}–{}",
                    DUEL_GROUND_R[0], DUEL_GROUND_R[1]
                ),
            );
        }
        for b in db.areas.rows() {
            if b.zone != a.zone || std::ptr::eq(a, b) {
                continue;
            }
            let near = match b.shape {
                AreaShape::Circle {
                    x: bx,
                    z: bz,
                    r: br,
                } => (bx - x).hypot(bz - z) < r + br,
                AreaShape::Rect { x0, z0, x1, z1 } => {
                    let cx_ = x.clamp(x0.min(x1), x0.max(x1));
                    let cz = z.clamp(z0.min(z1), z0.max(z1));
                    (cx_ - x).hypot(cz - z) < r
                }
                _ => false,
            };
            if near {
                cx.err(
                    Kind::Area,
                    i,
                    &a.key,
                    format!("overlaps the area `{}`", b.key),
                );
            }
        }
        for s in db.spots.rows() {
            if s.zone == a.zone && (s.at[0] - x).hypot(s.at[1] - z) < r + s.r {
                cx.err(
                    Kind::Area,
                    i,
                    &a.key,
                    format!("overlaps the spot `{}`", s.key),
                );
            }
        }
    }
}

pub(super) fn world_state(cx: &mut Ctx) {
    let flags = cx.db.flags.rows().iter();
    if flags.filter(|f| f.scope == FlagScope::World).count() > MAX_WORLD_FLAGS {
        cx.errs
            .push(format!("flags: at most {MAX_WORLD_FLAGS} world flags"));
    }
    let counters = cx.db.counters.rows().iter();
    if counters.filter(|c| c.scope == FlagScope::World).count() > MAX_WORLD_COUNTERS {
        cx.errs.push(format!(
            "counters: at most {MAX_WORLD_COUNTERS} world counters"
        ));
    }
}
