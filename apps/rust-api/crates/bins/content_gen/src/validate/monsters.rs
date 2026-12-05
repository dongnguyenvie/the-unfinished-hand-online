//! Monster, rift, nemesis, scraper, and endgame boss/tier checks.

use std::collections::BTreeSet;

use rb_sim_content::common::{ItemKind, Rarity};
use rb_sim_content::endgame::{
    BossRule, KEY_AFFIX_MAX, KEY_AFFIX_ROWS, KeyEffect, MAX_RIFT_GAIN, MAX_RIFT_LEVEL,
    MAX_WORLD_BOSSES, NEMESIS_MAX, SCRAP_MATERIAL, TIERS,
};
use rb_sim_content::ids::{Kind, ParamId};
use rb_sim_content::items::{BossPhaseDef, SpecialKind};
use rb_sim_content::seasons::LADDER_REWARD_TOP_MAX;
use rb_sim_content::world::FlagScope;

use super::Ctx;

pub(super) fn monsters(cx: &mut Ctx) {
    let db = cx.db;
    for (i, m) in db.monsters.rows().iter().enumerate() {
        let specials = std::iter::once(&m.special)
            .chain(m.near_special.as_ref())
            .chain(m.phases.iter().filter_map(|p| p.special.as_ref()));
        for sp in specials {
            if sp.kind == SpecialKind::Summon && sp.group.is_none() {
                cx.err(
                    Kind::Monster,
                    i,
                    &m.key,
                    "a `summon` special needs a `group`",
                );
            }
        }
        if let Some(d) = &m.drop_unique
            && (!(d.chance > 0.0 && d.chance <= 1.0) || d.unique.index() >= db.uniques.len())
        {
            cx.err(
                Kind::Monster,
                i,
                &m.key,
                "`drop_unique` needs an existing unique and a `chance` in (0, 1]",
            );
        }
        let flee = m.special.kind == SpecialKind::Flee;
        if let Some(near) = &m.near_special
            && (flee
                || matches!(near.kind, SpecialKind::Flee | SpecialKind::Bulwark)
                || near.max <= near.min)
        {
            cx.err(
                Kind::Monster,
                i,
                &m.key,
                "a `near_special` is a move with `min` < `max`, not a `flee` or a `bulwark`, and a `flee` monster has none",
            );
        }
        if flee != m.spill.is_some() {
            cx.err(
                Kind::Monster,
                i,
                &m.key,
                "a `flee` special and a `spill` go together (a treasure creature)",
            );
        }
        if flee
            && (!m.phases.is_empty()
                || db
                    .params
                    .find("life")
                    .is_none_or(|k| m.special.params.get(ParamId(k as u16)).is_none()))
        {
            cx.err(
                Kind::Monster,
                i,
                &m.key,
                "a `flee` monster has no phases and sets `life` in its special's params",
            );
        }
        if let Some(sp) = &m.spill
            && !((0.0..=1.0).contains(&sp.chance)
                && (0.0..=1.0).contains(&sp.mat)
                && sp.drips > 0
                && sp.gold[0] <= sp.gold[1]
                && sp.gems[0] <= sp.gems[1])
        {
            cx.err(
                Kind::Monster,
                i,
                &m.key,
                "`spill`: chance and mat are 0..=1, drips above 0, gold and gems are [lo, hi]",
            );
        }
        if m.phases.is_empty() {
            continue;
        }
        if m.phases.len() > 4 {
            cx.err(Kind::Monster, i, &m.key, "at most 4 boss phases");
        }
        if !m.phases.windows(2).all(|w| w[0].hp_pct > w[1].hp_pct) {
            cx.err(
                Kind::Monster,
                i,
                &m.key,
                "boss `phases` descend strictly by `hp_pct`",
            );
        }
        if !m.phases.iter().all(phase_ok) {
            cx.err(Kind::Monster, i, &m.key, PHASE_RULE);
        }
    }
}

/// The rules of rifts (mmo.md §14.3).
pub(super) fn rifts(cx: &mut Ctx) {
    let r = &cx.db.rifts;
    let unit = |v: f32| (0.0..=1.0).contains(&v);
    let gain = r.gain.first().is_some_and(|g| g.left_s == 0)
        && r.gain.windows(2).all(|w| w[0].left_s < w[1].left_s)
        && r.gain
            .iter()
            .all(|g| (1..=MAX_RIFT_GAIN).contains(&g.levels));
    if !gain {
        cx.errs.push(format!(
            "content/rifts.json: `gain` ascends by `left_s` from 0, with 1..={MAX_RIFT_GAIN} levels"
        ));
    }
    if !(1..=TIERS).contains(&r.unlock_tier)
        || !(1..=TIERS).contains(&r.tier)
        || r.time_limit_s == 0
        || r.max_s < r.time_limit_s
        || r.close_s == 0
        || !(1.0..=1.2).contains(&r.level_factor)
        || !(1..=12).contains(&r.hall_pack)
        || !unit(r.elite_chance)
        || r.elite_points == 0
        || !(r.need_share > 0.0 && r.need_share <= 1.0)
        || r.key_material.is_none()
        || !unit(r.key_elite)
        || !unit(r.key_boss)
        || !unit(r.rewards.upgrade_chance)
        || !unit(r.rewards.legendary_chance)
        || !unit(r.rewards.legendary_per_level)
        || r.affix_levels.len() > KEY_AFFIX_MAX
        || r.affix_levels.windows(2).any(|w| w[0] >= w[1])
        || r.affix_levels
            .iter()
            .any(|&l| !(1..=MAX_RIFT_LEVEL).contains(&l))
        || (!r.affix_levels.is_empty() && cx.db.key_affixes.is_empty())
    {
        cx.errs
            .push("content/rifts.json: a rift value is out of range".to_owned());
    }
    // The weekly rift (#198): a fixed level, its affixes, a weekly chest counter, a title.
    let wk = &r.weekly;
    let counter = wk
        .counter
        .and_then(|c| cx.db.counters.get(c.index()))
        .is_some_and(|c| {
            c.scope != FlagScope::World
                && c.reset == rb_sim_content::world::CounterReset::Weekly
                && c.max >= 1
        });
    if !(1..=MAX_RIFT_LEVEL).contains(&wk.level)
        || usize::from(wk.affixes) > KEY_AFFIX_MAX
        || (wk.affixes > 0 && cx.db.key_affixes.is_empty())
        || wk.gems > 10
        || !counter
        || !(1..=LADDER_REWARD_TOP_MAX).contains(&wk.top)
        || wk.title.is_none()
    {
        cx.errs.push(
            "content/rifts.json: `weekly` needs a level 1..=150, at most 3 affixes, at most 10 \
             gems, a weekly character counter, `top` 1..=100 and a title"
                .to_owned(),
        );
    }
}

/// The rules of nemeses (mmo.md §14.10).
pub(super) fn nemesis(cx: &mut Ctx) {
    let r = &cx.db.nemesis;
    let counter_ok = r.counter.is_some_and(|c| {
        cx.db
            .counters
            .rows()
            .get(usize::from(c.0))
            .is_some_and(|d| d.scope == FlagScope::Character)
    });
    if !(1..=NEMESIS_MAX).contains(&usize::from(r.max_active))
        || r.levels > 10
        || r.extra_affixes > 2
        || r.days == 0
        || r.respawn_s == 0
        || !(r.near > 0.0 && r.far > r.near && r.far <= 80.0)
        || r.names_first == 0
        || r.names_second == 0
        || !counter_ok
        || r.title.is_none()
        || r.title_at == 0
        || !matches!(r.reward_rarity, Rarity::Rare | Rarity::Legendary)
        || !(0.0..=1.0).contains(&r.legendary_chance)
    {
        cx.errs.push(
            "content/nemesis.json: a nemesis value is out of range (or `counter` is not a character counter)"
                .to_owned(),
        );
    }
}

/// The rules of the Scrapers (mmo.md §11.9).
pub(super) fn scrapers(cx: &mut Ctx) {
    let r = &cx.db.scrapers;
    let cap = cx.db.progression.level_cap;
    let mut bad = |ok: bool, what: &str| {
        if !ok {
            cx.errs.push(format!("content/scraper_rules.json: {what}"));
        }
    };
    bad(
        r.levels[0] >= 1 && r.levels[0] <= r.levels[1] && r.levels[1] <= cap,
        "`levels` is the first and last level, from 1 to the level cap",
    );
    bad(
        r.monster.is_some(),
        "`monster` is the row a slain Scraper pays as",
    );
    // A cast names nobody further away than 40 m. NaN is refused in each of these.
    bad(
        r.hunt_range > 0.0 && r.hunt_range <= 40.0 && r.join_range > 0.0,
        "`hunt_range` is above 0 and at most 40, `join_range` above 0",
    );
    bad(
        r.escape_range > r.hunt_range && r.retreat_range > 0.0 && r.outmatched_range > 0.0,
        "`escape_range` is above `hunt_range`, `retreat_range` and `outmatched_range` above 0",
    );
    bad(
        [r.warn_s, r.rest_s, r.escape_s, r.quiet_s]
            .iter()
            .all(|&s| s > 0.0 && s <= 3600.0),
        "`warn_s`, `rest_s`, `escape_s` and `quiet_s` are above 0 and at most 3600",
    );
    bad(
        (0.0..1.0).contains(&r.target_life) && r.hunters <= 4,
        "`target_life` is from 0 and below 1, `hunters` at most 4",
    );
    bad(
        [r.dealt, r.taken].iter().all(|&s| s > 0.0 && s <= 2.0),
        "`dealt` and `taken` are above 0 and at most 2",
    );
    bad(
        [
            r.blow_cap_player,
            r.blow_cap_scraper,
            r.pace_player,
            r.pace_scraper,
        ]
        .iter()
        .all(|&s| s > 0.0 && s <= 1.0)
            && (0.0..=1.0).contains(&r.per_level),
        "`blow_cap_*` and `pace_*` are above 0 and at most 1, `per_level` from 0 to 1",
    );
}

/// World tiers, key affixes, bosses and keyed-dungeon rosters (mmo.md §14).
pub(super) fn endgame(cx: &mut Ctx) {
    let db = cx.db;
    let tiers = db.world_tiers.rows();
    if tiers.len() != usize::from(TIERS)
        || tiers
            .iter()
            .enumerate()
            .any(|(i, t)| usize::from(t.tier) != i + 1)
    {
        cx.errs.push(format!(
            "tiers: exactly {TIERS} rows, `tier` 1..={TIERS} in order"
        ));
    }
    for (i, t) in tiers.iter().enumerate() {
        let drops = [
            t.drops.key_elite,
            t.drops.key_boss,
            t.drops.scrap_elite,
            t.drops.scrap_boss,
        ];
        if t.monster_hp <= 0.0
            || t.monster_atk <= 0.0
            || t.elite_affix_mul < 1.0
            || !(0.0..=1.0).contains(&t.elite_chance)
            || t.level > 99
            || t.level_floor > 99
            || drops.iter().any(|d| !(0.0..=1.0).contains(d))
        {
            cx.err(
                Kind::WorldTier,
                i,
                &t.key,
                "a multiplier or chance is out of range",
            );
        }
        if let Some(p) = &t.boss_phase
            && !phase_ok(p)
        {
            cx.err(Kind::WorldTier, i, &t.key, PHASE_RULE);
        }
    }
    if tiers
        .first()
        .is_some_and(|t| t.level != 0 || !t.flags.is_empty())
    {
        cx.errs.push("tiers: tier 1 has no unlock".to_owned());
    }
    if tiers
        .iter()
        .any(|t| t.drops.scrap_elite > 0.0 || t.drops.scrap_boss > 0.0)
        && db.materials.find(SCRAP_MATERIAL).is_none()
    {
        cx.errs.push(format!(
            "tiers: no `{SCRAP_MATERIAL}` material for the scrap drops"
        ));
    }
    if db.key_affixes.len() > KEY_AFFIX_ROWS {
        cx.errs
            .push(format!("keys: at most {KEY_AFFIX_ROWS} key affixes"));
    }
    for (i, k) in db.key_affixes.rows().iter().enumerate() {
        let ok = match k.effect {
            KeyEffect::Overdraw { hp_mul, .. } => hp_mul > 0.0,
            KeyEffect::DeathPatch {
                r, life_s, mult, ..
            } => r > 0.0 && life_s > 0.0 && mult > 0.0,
            KeyEffect::Grudge {
                r,
                atk_mul,
                speed_mul,
            } => r > 0.0 && atk_mul >= 1.0 && speed_mul >= 1.0,
            KeyEffect::FloorBursts {
                every_s,
                warn_s,
                count,
                r,
                mult,
                ..
            } => {
                every_s > warn_s
                    && warn_s > 0.0
                    && (1..=8).contains(&count)
                    && r > 0.0
                    && mult > 0.0
            }
            KeyEffect::Erasure { heal_cut } => heal_cut > 0.0 && heal_cut < 1.0,
        };
        if !ok || !(0.0..=2.0).contains(&k.loot_bonus) {
            cx.err(
                Kind::KeyAffix,
                i,
                &k.key,
                "a key affix value is out of range",
            );
        }
    }
    let mut met = BTreeSet::new();
    let mut world = 0;
    for (i, b) in db.bosses.rows().iter().enumerate() {
        if !(1..=99).contains(&b.level) {
            cx.err(Kind::Boss, i, &b.key, "`level` is 1..=99");
        }
        if !met.insert(b.monster) {
            cx.err(Kind::Boss, i, &b.key, "two bosses use one monster");
        }
        if let Some(mb) = b.mount {
            let ok = db
                .item_bases
                .get(mb.index())
                .is_some_and(|ib| ib.kind == ItemKind::Mount && ib.special);
            if !ok {
                cx.err(Kind::Boss, i, &b.key, "`mount` names a special mount base");
            }
        }
        match b.rule {
            BossRule::World {
                contribution,
                hp_per_player,
                max_players,
                warn_min,
                ..
            } => {
                world += 1;
                if !(contribution > 0.0 && contribution <= 1.0)
                    || hp_per_player < 0.0
                    || max_players == 0
                    || !(1..1440).contains(&warn_min)
                {
                    cx.err(Kind::Boss, i, &b.key, "a world boss value is out of range");
                }
            }
            BossRule::Lair {
                tier_min,
                count,
                unique_chance,
                theme,
                ..
            } => {
                if !(1..=TIERS).contains(&tier_min)
                    || count == 0
                    || !(0.0..=1.0).contains(&unique_chance)
                    || theme > 1
                {
                    cx.err(Kind::Boss, i, &b.key, "a lair value is out of range");
                }
            }
        }
    }
    if world > MAX_WORLD_BOSSES {
        cx.errs
            .push(format!("bosses: at most {MAX_WORLD_BOSSES} world bosses"));
    }
    for r in &db.monster_rules.delves {
        if r.theme > 1 || r.trash.is_empty() {
            cx.errs.push(
                "content/monster_rules.json: a delve roster has a theme 0..=1 and trash".to_owned(),
            );
        }
    }
    for theme in 0..2 {
        let n = db
            .monster_rules
            .delves
            .iter()
            .filter(|r| r.theme == theme)
            .count();
        if n != 1 {
            cx.errs.push(format!(
                "content/monster_rules.json: dungeon theme {theme} needs exactly one delve roster"
            ));
        }
    }
}

const PHASE_RULE: &str = "a boss phase needs `hp_pct` in (0, 1), positive speed/atk multipliers, and matching hazard radius/duration, `barrier_pct` in [0, 1], and bursts with a radius and a multiplier";

fn phase_ok(p: &BossPhaseDef) -> bool {
    p.hp_pct > 0.0
        && p.hp_pct < 1.0
        && p.speed_mul > 0.0
        && p.atk_mul > 0.0
        && p.hazard_r >= 0.0
        && p.hazard_s >= 0.0
        && p.enrage_s >= 0.0
        && (p.hazard_r > 0.0) == (p.hazard_s > 0.0)
        && (0.0..=1.0).contains(&p.barrier_pct)
        && (p.bursts == 0 || (p.burst_r > 0.0 && p.burst_warn >= 0.0 && p.burst_mult > 0.0))
        && p.burst_every >= 0.0
}
