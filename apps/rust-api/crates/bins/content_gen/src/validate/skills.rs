//! Class, branch, progression, mastery, rider, branch-mechanic, and tether checks.

use rb_sim_content::combat::Effect;
use rb_sim_content::ids::{Kind, ParamId};
use rb_sim_content::world::{CounterReset, FlagScope, MAX_MASTERY_NODES};

use super::Ctx;
use super::companions::sketch;

pub(super) fn classes(cx: &mut Ctx) {
    let db = cx.db;
    for (i, c) in db.classes.rows().iter().enumerate() {
        for s in c.start.iter().chain(&c.bar) {
            if db
                .skills
                .get(s.index())
                .is_some_and(|k| k.class.index() != i)
            {
                cx.err(
                    Kind::Class,
                    i,
                    &c.key,
                    format!(
                        "skill `{}` belongs to another class",
                        db.skills.rows()[s.index()].key
                    ),
                );
            }
        }
    }
    for (i, p) in db.passives.rows().iter().enumerate() {
        if p.max == 0 {
            cx.err(Kind::Passive, i, &p.key, "`max` is at least 1");
        }
    }
}

/// Class branches (`docs/content/class-branches.md`): a class has none or three, each with its
/// basic and first skill, and nothing of a branch is reachable from the trunk.
pub(super) fn branches(cx: &mut Ctx) {
    use rb_sim_content::common::SkillCategory;
    const PER_CLASS: usize = 3;
    // One wire byte, `rb_sim_netcode::zone::NO_BRANCH` for none.
    const MAX_BRANCHES: usize = 255;
    // A branch is tuned against players, not switched off.
    const DEALT: (f32, f32) = (0.25, 2.0);
    const TAKEN: (f32, f32) = (0.5, 1.0);
    let db = cx.db;
    let r = &db.progression.branches;
    if !(1 < r.choose_level
        && r.choose_level <= r.ultimate_level
        && r.ultimate_level <= r.key_level
        && r.key_level <= db.progression.level_cap)
    {
        cx.errs.push(
            "content/progression.json: branches: 1 < choose_level <= ultimate_level <= key_level <= level_cap"
                .to_owned(),
        );
    }
    if db.branches.len() > MAX_BRANCHES {
        cx.errs.push(format!(
            "content/branches.json: at most {MAX_BRANCHES} rows"
        ));
    }
    let branched = |class: usize| db.branches.rows().iter().any(|b| b.class.index() == class);
    for (i, b) in db.branches.rows().iter().enumerate() {
        let id = Some(i);
        let of = |s: rb_sim_content::ids::SkillId| {
            db.skills
                .get(s.index())
                .map(|k| (k.class == b.class, k.branch.map(|b| b.index()), k.category))
        };
        if !of(b.basic).is_some_and(|(own, branch, cat)| {
            own && cat == SkillCategory::Basic && (branch.is_none() || branch == id)
        }) {
            cx.err(
                Kind::Branch,
                i,
                &b.key,
                "`basic` is a basic skill of the branch or of its class's trunk",
            );
        }
        if !of(b.first).is_some_and(|(_, branch, cat)| {
            branch == id && !matches!(cat, SkillCategory::Basic | SkillCategory::Ultimate)
        }) {
            cx.err(
                Kind::Branch,
                i,
                &b.key,
                "`first` is a skill of the branch, not a basic and not an ultimate",
            );
        }
        // Written so that NaN is refused. A share taken above 1 would pass the cap on one blow.
        for (what, v, (lo, hi)) in [("dealt", b.pvp.dealt, DEALT), ("taken", b.pvp.taken, TAKEN)] {
            if !(lo..=hi).contains(&v) {
                cx.err(
                    Kind::Branch,
                    i,
                    &b.key,
                    format!("`pvp.{what}` is from {lo} to {hi}"),
                );
            }
        }
    }
    for (i, c) in db.classes.rows().iter().enumerate() {
        let n = db
            .branches
            .rows()
            .iter()
            .filter(|b| b.class.index() == i)
            .count();
        if n != 0 && n != PER_CLASS {
            cx.err(
                Kind::Class,
                i,
                &c.key,
                format!("has {n} branches: none or {PER_CLASS}"),
            );
        }
        if n != 0 && c.start_level.is_some() {
            cx.err(
                Kind::Class,
                i,
                &c.key,
                "a class with a `start_level` has no branches",
            );
        }
        for s in c.start.iter().chain(&c.bar) {
            if db.skills.get(s.index()).is_some_and(|k| k.branch.is_some()) {
                cx.err(
                    Kind::Class,
                    i,
                    &c.key,
                    "`start` and `bar` skills are of the trunk",
                );
            }
        }
    }
    // (table, row, key, class, branch, whether a class with branches keeps it out of the trunk)
    let skills = db.skills.rows().iter().enumerate().map(|(i, s)| {
        let top = s.category == SkillCategory::Ultimate;
        (Kind::Skill, i, &s.key, s.class, s.branch, top)
    });
    let passives = db
        .passives
        .rows()
        .iter()
        .enumerate()
        .map(|(i, p)| (Kind::Passive, i, &p.key, p.class, p.branch, false));
    let keys = db
        .key_passives
        .rows()
        .iter()
        .enumerate()
        .map(|(i, k)| (Kind::KeyPassive, i, &k.key, k.class, k.branch, true));
    for (kind, i, key, class, branch, top) in skills.chain(passives).chain(keys) {
        match branch.and_then(|b| db.branches.get(b.index())) {
            Some(b) if b.class != class => {
                cx.err(
                    kind,
                    i,
                    key,
                    format!("branch `{}` is of another class", b.key),
                );
            }
            None if top && branched(class.index()) => cx.err(
                kind,
                i,
                key,
                "an ultimate or key passive of a class with branches names its `branch`",
            ),
            _ => {}
        }
    }
}

pub(super) fn progression(cx: &mut Ctx) {
    let p = &cx.db.progression;
    if p.level_cap == 0 || p.xp_base <= 0.0 || p.quest_xp_k <= 0.0 {
        cx.errs.push(
            "content/progression.json: level_cap, xp_base and quest_xp_k must be positive"
                .to_owned(),
        );
    }
    let mut next = 1_u16;
    let ok = p.repeat_xp.bands.iter().all(|b| {
        let [lo, hi] = b.levels.map(u16::from);
        let fits =
            lo == next && hi >= lo && [b.mul, b.once].iter().all(|m| (0.0..=2.0).contains(m));
        next = hi + 1;
        fits
    });
    if !ok || next != u16::from(p.level_cap) + 1 {
        cx.errs.push(format!(
            "content/progression.json: repeat_xp.bands cover levels 1..={} in order, each `mul` and `once` in 0..=2",
            p.level_cap
        ));
    }
    if let Some(b) = &p.repeat_xp.board {
        let daily = cx.db.counters.get(b.counter.index()).is_some_and(|c| {
            c.scope == FlagScope::Character && c.reset == CounterReset::Daily && c.max >= b.per_day
        });
        if b.per_day == 0 || !daily {
            cx.errs.push(
                "content/progression.json: repeat_xp.board names a daily character counter whose max is at least per_day (> 0)"
                    .to_owned(),
            );
        }
    }
    for (i, z) in cx.db.zones.rows().iter().enumerate() {
        if z.band[0] > z.band[1] || z.band[1] > p.level_cap {
            cx.err(
                Kind::Zone,
                i,
                &z.key,
                "band is [min, max] within the level cap",
            );
        }
    }
}

/// Mastery boards (mmo.md §13.3): what the sim's fixed allocation can hold and apply.
pub(super) fn mastery(cx: &mut Ctx) {
    let db = cx.db;
    let p = &db.progression;
    if !(p.mastery.growth >= 1.0 && p.mastery.cap <= 999) {
        cx.errs.push(
            "content/progression.json: mastery.growth is at least 1 and mastery.cap at most 999"
                .to_owned(),
        );
    }
    if p.rested.period_s == 0
        || p.respec.level_sq_div == 0
        || p.respec.node_div == 0
        || p.meditation.chunk_s == 0
        || p.waystone.cast_s == 0
    {
        cx.errs.push(
            "content/progression.json: rested.period_s, respec.level_sq_div, respec.node_div, meditation.chunk_s and waystone.cast_s must be positive"
                .to_owned(),
        );
    }
    if db.mastery_nodes.len() > MAX_MASTERY_NODES {
        cx.errs.push(format!(
            "content/mastery_nodes.json: at most {MAX_MASTERY_NODES} nodes"
        ));
    }
    for (i, n) in db.mastery_nodes.rows().iter().enumerate() {
        if n.max == 0 || n.effects.is_empty() {
            cx.err(
                Kind::MasteryNode,
                i,
                &n.key,
                "needs `max` of at least 1 and an effect",
            );
        }
        if !n
            .effects
            .iter()
            .all(|e| matches!(e, Effect::Stat { when: None, .. }))
        {
            cx.err(
                Kind::MasteryNode,
                i,
                &n.key,
                "only unconditional `stat` effects",
            );
        }
        // The points the gate asks for must exist elsewhere on the board.
        let others: u32 = db
            .mastery_nodes
            .rows()
            .iter()
            .filter(|o| o.board == n.board && o.key != n.key && o.requires_points == 0)
            .map(|o| u32::from(o.max))
            .sum();
        if u32::from(n.requires_points) > others {
            cx.err(
                Kind::MasteryNode,
                i,
                &n.key,
                "`requires_points` is more than the board's open nodes hold",
            );
        }
    }
}

/// Fights between players (mmo.md §15.13): the scales of `pvp.json`, and `players` only on a
/// skill whose behaviour can reach a player.
pub(super) fn player_riders(cx: &mut Ctx) {
    use rb_sim_content::combat::Behavior;
    // Paces: further than this a missile would take whoever stands beside the one aimed at.
    const REACH_MOST: f32 = 4.0;

    let db = cx.db;
    let r = &db.pvp;
    // NaN is refused too.
    if ![r.dot, r.payout, r.pet]
        .iter()
        .all(|&v| v > 0.0 && v <= 1.0)
    {
        cx.errs.push(
            "content/pvp.json: `dot`, `payout` and `pet` are above 0 and at most 1".to_owned(),
        );
    }
    if !(0.0..=REACH_MOST).contains(&r.reach) {
        cx.errs.push(format!(
            "content/pvp.json: `reach` is from 0 to {REACH_MOST}"
        ));
    }
    let lines = db.params.find("lineDur").map(|i| ParamId(i as u16));
    let order = db.params.find("order").map(|i| ParamId(i as u16));
    let breaks = db.params.find("coefBreak").map(|i| ParamId(i as u16));
    for (i, s) in db.skills.rows().iter().enumerate() {
        let reaches = matches!(
            s.behavior,
            Behavior::Melee
                | Behavior::Projectile
                | Behavior::Nova
                | Behavior::Blast
                | Behavior::Zone
                | Behavior::Dash
                | Behavior::Leap
                | Behavior::Trap
                | Behavior::Mark
                | Behavior::Inscribe
                | Behavior::Brace
                | Behavior::Place
                | Behavior::Beam
                | Behavior::Tether
        ) || lines.is_some_and(|k| s.params.get(k).is_some())
            // A ram (`command` of `order` 3) runs its lane through players too.
            || (s.behavior == Behavior::Command
                && order.and_then(|k| s.params.get(k)) == Some(3.0));
        // A Barrier that bursts when broken reaches them with its burst.
        let bursts = breaks.is_some_and(|k| s.params.get(k).is_some());
        if s.players && !reaches && !bursts {
            cx.err(
                Kind::Skill,
                i,
                &s.key,
                "`players` is for a behaviour that reaches players (not a `chain` or one on allies \
                 and companions)",
            );
        }
    }
}

/// `cast_run` is a share of the run speed, more than a cast keeps without it. Whole percents, as the
/// wire has them.
fn runs(share: f32) -> bool {
    let percent = share * 100.0;
    share > 0.2 && share <= 1.0 && (percent - percent.round()).abs() < 1.0e-3
}
const CAST_RUN: &str = "`cast_run` is above 0.2 and at most 1, in whole percents";

/// The class branch mechanics (mmo.md §15.14): what a skill needs beside a parameter of theirs. A
/// skill row alone is read, not what a tree node or an item adds to it.
pub(super) fn branch_mechanics(cx: &mut Ctx) {
    use rb_sim_content::combat::{Behavior, Targeting};

    let db = cx.db;
    let param = |p: &rb_sim_content::num::Params, key: &str| {
        db.params.find(key).and_then(|i| p.get(ParamId(i as u16)))
    };
    for (i, s) in db.statuses.rows().iter().enumerate() {
        if s.cast_run.is_some_and(|r| !runs(r.share)) {
            cx.err(Kind::Status, i, &s.key, CAST_RUN);
        }
        let strides = |r: rb_sim_content::combat::Stride| {
            let shoots = |id: rb_sim_content::ids::SkillId| {
                let def = db.skills.get(id.index());
                def.is_some_and(|d| d.behavior == Behavior::Projectile)
            };
            r.every > 0.0
                && r.max > 0
                && (r.cast.is_some() || r.gives.is_some())
                && r.cast.is_none_or(shoots)
                && r.gives.is_none_or(|g| g.duration > 0.0)
        };
        if s.stride.is_some_and(|r| !strides(r)) {
            let text = "a `stride` has `every` and `max` above 0, and a `projectile` to `cast` or a status it `gives`";
            cx.err(Kind::Status, i, &s.key, text);
        }
    }
    for (i, s) in db.skills.rows().iter().enumerate() {
        let get = |key: &str| param(&s.params, key);
        let mut wrong: Vec<&str> = Vec::new();
        if s.cast_run.is_some_and(|v| !runs(v)) {
            wrong.push(CAST_RUN);
        }
        let writes = ["tally", "tallyKind", "tallyNew", "tallyBack", "kindMissing"];
        if writes.iter().any(|k| get(k).is_some())
            && !(get("tallyLife").is_some_and(|v| v > 0.0)
                && get("tallyMax").is_some_and(|v| (1.0..=127.0).contains(&v)))
        {
            wrong.push("a skill that writes a tally has `tallyMax` (1 to 127) and `tallyLife`");
        }
        if get("cash").is_some_and(|v| !(v > 0.0 && v <= 1.0)) {
            wrong.push("`cash` is a share: above 0 and at most 1");
        }
        if get("lineMax").is_some_and(|v| !(1.0..=4.0).contains(&v)) {
            wrong.push("`lineMax` is 1 to 4");
        }
        if get("lineDur").is_some()
            && !(matches!(
                s.behavior,
                Behavior::Beam | Behavior::Place | Behavior::Melee
            ) || get("asBeam").is_some())
        {
            wrong.push("`lineDur` is for a `beam`, a `melee`, a projectile `asBeam` or a `place`");
        }
        for (key, of, msg) in [
            (
                "asBeam",
                Behavior::Projectile,
                "`asBeam` is for a `projectile`",
            ),
            ("asTrap", Behavior::Zone, "`asTrap` is for a `zone`"),
            ("eachRod", Behavior::Zone, "`eachRod` is for a `zone`"),
            ("eachLaid", Behavior::Zone, "`eachLaid` is for a `zone`"),
            (
                "strikeLines",
                Behavior::Melee,
                "`strikeLines` is for a `melee`",
            ),
            ("rodUses", Behavior::Chain, "`rodUses` is for a `chain`"),
            ("rodBounce", Behavior::Chain, "`rodBounce` is for a `chain`"),
            ("rodSwap", Behavior::Dash, "`rodSwap` is for a `dash`"),
            ("rodBring", Behavior::Dash, "`rodBring` is for a `dash`"),
            ("rodLink", Behavior::Place, "`rodLink` is for a `place`"),
            ("crossbar", Behavior::Place, "`crossbar` is for a `place`"),
            ("crossBack", Behavior::Place, "`crossBack` is for a `place`"),
            (
                "springHeld",
                Behavior::Blast,
                "`springHeld` is for a `blast`",
            ),
            ("snagPull", Behavior::Place, "`snagPull` is for a `place`"),
            ("splash", Behavior::Blast, "`splash` is for a `blast`"),
            ("springs", Behavior::Blast, "`springs` is for a `blast`"),
        ] {
            if get(key).is_some() && s.behavior != of {
                wrong.push(msg);
            }
        }
        if get("crossStay").is_some() && !matches!(s.behavior, Behavior::Place | Behavior::Melee) {
            wrong.push("`crossStay` is for a `place` or a `melee` that lays a mark");
        }
        if (get("crossStay").is_some() || get("snagPull").is_some()) && get("crossMax").is_none() {
            wrong.push("`crossStay` and `snagPull` go with `crossMax`");
        }
        if get("crossBack").is_some() && get("crossStay").is_none() {
            wrong.push("`crossBack` goes with `crossStay`");
        }
        if get("springHeld").is_some() && get("springs").is_none() {
            wrong.push("`springHeld` goes with `springs`");
        }
        if ["splash", "layDoses"].iter().any(|k| get(k).is_some())
            && !(get("tallyLife").is_some_and(|v| v > 0.0)
                && get("tallyMax").is_some_and(|v| (1.0..=127.0).contains(&v)))
        {
            wrong.push(
                "`splash` and `layDoses` write a tally: `tallyMax` (1 to 127) and `tallyLife`",
            );
        }
        if s.behavior == Behavior::Place && get("lineDur").is_none() {
            wrong.push("a `place` skill has `lineDur`");
        }
        if s.behavior == Behavior::Brace
            && !(get("duration").is_some_and(|v| v > 0.0)
                && get("less").is_some_and(|v| v > 0.0 && v <= 1.0))
        {
            wrong.push("a `brace` skill has `duration` and `less` (above 0 and at most 1)");
        }
        if s.behavior == Behavior::Brace && s.targeting != Targeting::Direction {
            wrong.push("a `brace` skill turns to the aim: `targeting` is `direction`");
        }
        if get("wave").is_some() && s.behavior != Behavior::Melee {
            wrong.push("a `wave` is thrown by a `melee`");
        }
        let roster = s.pet.is_some_and(|p| !sketch(db, p));
        if (get("sketchButton").is_some() || get("greatSize").is_some())
            && !(s.behavior == Behavior::Summon && roster)
        {
            wrong.push("`sketchButton` and `greatSize` are for a `summon` of a `pet` companion");
        }
        for msg in wrong {
            cx.err(Kind::Skill, i, &s.key, msg);
        }
    }
}

/// The tethers (mmo.md §15.14): what a `tether` skill needs. The skill row alone is read.
pub(super) fn tethers(cx: &mut Ctx) {
    use rb_sim_content::combat::{Behavior, Targeting};

    let db = cx.db;
    for (i, s) in db.skills.rows().iter().enumerate() {
        let get = |key: &str| {
            let id = db.params.find(key)?;
            s.params.get(ParamId(id as u16))
        };
        let tether = s.behavior == Behavior::Tether;
        let rule = get("tether");
        let mut wrong: Vec<&str> = Vec::new();
        if rule.is_some() && !tether {
            wrong.push("`tether` is for the `tether` behaviour");
        }
        if tether && rule.is_none() {
            if !get("setOn").is_some_and(|v| v > 0.0) || !get("setOnBlow").is_some_and(|v| v > 0.0)
            {
                wrong.push("a `tether` skill has `tether`, or `setOn` and `setOnBlow` (above 0)");
            }
        } else if tether {
            if !rule.is_some_and(|v| v == 1.0 || v == 2.0 || v == 3.0) {
                wrong.push("`tether` is 1 (share), 2 (drag) or 3 (slow)");
            }
            if !get("tetherBreak").is_some_and(|v| v > 0.0) {
                wrong.push("a line has `tetherBreak`");
            }
            if !["duration", "drain"]
                .iter()
                .any(|k| get(k).is_some_and(|v| v > 0.0))
            {
                wrong.push("a line ends: it has a `duration` or a `drain`");
            }
            if rule == Some(1.0) && s.targeting != Targeting::Own {
                wrong.push("a shared line goes to the caster's companion: `targeting` is `self`");
            }
            if rule == Some(3.0) && !s.players {
                wrong.push("a line that slows is for players: the skill has `players`");
            }
            if get("tetherCount").is_some_and(|v| !(1.0..=5.0).contains(&v)) {
                wrong.push("`tetherCount` is 1 to 5");
            }
        }
        for msg in wrong {
            cx.err(Kind::Skill, i, &s.key, msg);
        }
    }
}
