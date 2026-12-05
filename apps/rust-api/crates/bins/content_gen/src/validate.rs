//! The checks of mmo.md §12.7 that the types cannot express. References to other rows were
//! resolved while loading (an unknown key fails there); this checks the shape of the graph.

use std::collections::{BTreeMap, BTreeSet};

use rb_sim_content::combat::{Effect, TriggerAction, TriggerOn};
use rb_sim_content::common::{BaseSlot, ItemKind, MonsterRank, PvpPolicy, Rarity};
use rb_sim_content::dialogue::{DialogueDef, Goto, MAX_NODES};
use rb_sim_content::endgame::{
    BossRule, KEY_AFFIX_MAX, KEY_AFFIX_ROWS, KeyEffect, MAX_RIFT_GAIN, MAX_RIFT_LEVEL,
    MAX_WORLD_BOSSES, NEMESIS_MAX, SCRAP_MATERIAL, TIERS,
};
use rb_sim_content::events::{
    BountyTarget, INK_CHESTS_MAX, PuzzleKind, REGISTER_BOXES, RegisterBox, RegisterReward,
    Schedule, Solution, ZonePick,
};
use rb_sim_content::ids::{Kind, ParamId, QuestId, ZoneId};
use rb_sim_content::items::{
    BossPhaseDef, CLOAK_SHAPE_MAX, FACE_SHAPE_MAX, HAIR_STYLE_MAX, ItemForm, LookKind,
    MAX_APPEARANCE_ROWS, MAX_ITEM_SETS, MAX_LOOKS, SpecialKind,
};
use rb_sim_content::quests::{
    Action, Condition, Giver, MAX_COUNTERS, MAX_FLAGS, MAX_OBJECTIVES, MAX_PUZZLE_ELEMENTS,
    MAX_QUESTS, MAX_STAGES, MAX_TITLES, MAX_WORLD_COUNTERS, MAX_WORLD_FLAGS, MAX_ZONE_EVENTS, Next,
    Objective, QuestDef, QuestKind, Repeat, Reward,
};
use rb_sim_content::seasons::{LADDER_REWARD_TOP_MAX, SEASON_GOALS_MAX};
use rb_sim_content::world::{
    AreaKind, AreaShape, CounterReset, CueKind, FlagScope, HOUSES, MAX_BEATS, MAX_HOOKS,
    MAX_SPOT_PACK_SIZE, MAX_SPOT_PACKS, MAX_ZONE_SPOTS, SpawnWho, SpotRules,
};
use rb_sim_content::{ContentDb, Keyed};

use crate::load::Loaded;
use crate::text;

use rb_sim_content::world::MAX_MASTERY_NODES;

struct Ctx<'a> {
    db: &'a ContentDb,
    loaded: &'a Loaded,
    errs: Vec<String>,
}

impl Ctx<'_> {
    fn err(&mut self, kind: Kind, index: usize, key: &str, msg: impl AsRef<str>) {
        let file = self
            .loaded
            .files
            .get(&kind)
            .and_then(|f| f.get(index))
            .map_or("content", String::as_str);
        self.errs
            .push(format!("{file}: {kind} `{key}`: {}", msg.as_ref()));
    }
}

pub fn validate(loaded: &Loaded) -> Result<(), Vec<String>> {
    let db = &loaded.db;
    let mut cx = Ctx {
        db,
        loaded,
        errs: Vec::new(),
    };
    texts(&mut cx);
    classes(&mut cx);
    branches(&mut cx);
    progression(&mut cx);
    spot_rules(&mut cx);
    spots(&mut cx);
    vendors(&mut cx);
    mastery(&mut cx);
    pets(&mut cx);
    companions(&mut cx);
    actions(&mut cx);
    quests(&mut cx);
    prerequisites(&mut cx);
    dialogues(&mut cx);
    cues(&mut cx);
    allies(&mut cx);
    events(&mut cx);
    wars(&mut cx);
    monsters(&mut cx);
    endgame(&mut cx);
    rifts(&mut cx);
    nemesis(&mut cx);
    scrapers(&mut cx);
    ink_flood(&mut cx);
    golden_hour(&mut cx);
    player_riders(&mut cx);
    branch_mechanics(&mut cx);
    tethers(&mut cx);
    world_state(&mut cx);
    duel_grounds(&mut cx);
    bounties(&mut cx);
    puzzles(&mut cx);
    daily_pools(&mut cx);
    item_rules(&mut cx);
    looks(&mut cx);
    item_variety(&mut cx);
    gems(&mut cx);
    recipes(&mut cx);
    limits(&mut cx);
    rewards(&mut cx);
    seasons(&mut cx);
    notebooks(&mut cx);
    register(&mut cx);
    achievements(&mut cx);
    if cx.errs.is_empty() {
        Ok(())
    } else {
        Err(cx.errs)
    }
}

fn texts(cx: &mut Ctx) {
    let have: BTreeSet<&str> = cx.db.texts.rows().iter().map(String::as_str).collect();
    for key in text::derived(cx.db) {
        if !have.contains(key.as_str()) {
            cx.errs
                .push(format!("content/text/en.json: missing `{key}`"));
        }
    }
    for (key, line) in &cx.loaded.text {
        if line.trim().is_empty() {
            cx.errs
                .push(format!("content/text/en.json: `{key}` is empty"));
        }
    }
    for (lang, translation) in &cx.loaded.translations {
        cx.errs
            .extend(text::check_translation(lang, &cx.loaded.text, translation));
    }
    // Optional per-stage hints, `quest.<quest>.hint.<stage>`: a typo would never be shown.
    for key in cx.loaded.text.keys() {
        let Some((quest, stage)) = key
            .strip_prefix("quest.")
            .and_then(|rest| rest.split_once(".hint."))
        else {
            continue;
        };
        let known = cx
            .db
            .quests
            .rows()
            .iter()
            .find(|q| q.key == quest)
            .is_some_and(|q| q.stages.iter().any(|s| s.key == stage));
        if !known {
            cx.errs.push(format!(
                "content/text/en.json: `{key}` names no stage `{stage}` of a quest `{quest}`"
            ));
        }
    }
}

fn classes(cx: &mut Ctx) {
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
fn branches(cx: &mut Ctx) {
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

/// The most weak soldiers one trigger rule keeps out (the sim's sketch pool holds them).
const TRIGGER_SOLDIERS_MAX: u8 = 2;

fn sketch(db: &ContentDb, pet: rb_sim_content::ids::PetId) -> bool {
    db.pets
        .get(pet.index())
        .is_some_and(|p| p.pool == rb_sim_content::combat::PetPool::Sketch)
}

/// Tamer companions (`docs/content/variety.md`): a `summon` skill names one, nothing else does,
/// and every number is in the range the sim's fixed pools hold.
fn pets(cx: &mut Ctx) {
    use rb_sim_content::combat::{Behavior, MAX_PET_KINDS, PetAttack, PetPerk, PetPool};
    let db = cx.db;
    if db.pets.len() > MAX_PET_KINDS {
        cx.errs.push(format!(
            "content/pets.json: at most {MAX_PET_KINDS} companions"
        ));
    }
    for (i, p) in db.pets.rows().iter().enumerate() {
        let positive = [
            p.life[0],
            p.damage[0],
            p.speed,
            p.radius,
            p.attack_time,
            p.cooldown,
            p.scale,
        ];
        let non_negative = [
            p.life[1],
            p.damage[1],
            p.armor[0],
            p.armor[1],
            p.range,
            p.taunt,
            p.resummon,
            p.fade,
            p.weapon_share,
        ];
        if positive.iter().any(|v| !(v.is_finite() && *v > 0.0))
            || non_negative.iter().any(|v| !(v.is_finite() && *v >= 0.0))
        {
            cx.err(Kind::Pet, i, &p.key, "a number is out of range");
        }
        if !(1..=3).contains(&p.cap) {
            cx.err(Kind::Pet, i, &p.key, "`cap` is 1..=3");
        }
        match p.pool {
            PetPool::Pet if p.resummon <= 0.0 || p.fade != 0.0 => cx.err(
                Kind::Pet,
                i,
                &p.key,
                "a `pet` companion has a `resummon` and no `fade`",
            ),
            PetPool::Sketch
                if p.fade <= 0.0
                    || p.resummon != 0.0
                    || p.perk.is_some()
                    || p.attack == PetAttack::Mend =>
            {
                cx.err(
                    Kind::Pet,
                    i,
                    &p.key,
                    "a `sketch` soldier has a `fade`, fights, and has no `resummon` or `perk`",
                )
            }
            _ => {}
        }
        // A perk acts on one attack: a bite cleaves, a shot pierces, a mend shields (#203).
        let fits = match p.perk {
            Some(PetPerk::Cleave) => p.attack == PetAttack::Melee,
            Some(PetPerk::Pierce) => p.attack == PetAttack::Ranged,
            Some(PetPerk::Shield) => p.attack == PetAttack::Mend,
            Some(PetPerk::Burst) | None => true,
        };
        if !fits {
            cx.err(
                Kind::Pet,
                i,
                &p.key,
                "`perk` cleave needs a melee, pierce a ranged, shield a mend companion",
            );
        }
    }
    for (i, s) in db.skills.rows().iter().enumerate() {
        // A command with `eraseSketch` names the soldier it draws over a kill.
        let draws = s.behavior == Behavior::Command
            && db
                .params
                .find("eraseSketch")
                .is_some_and(|k| s.params.get(ParamId(k as u16)).is_some());
        match (s.behavior == Behavior::Summon, s.pet) {
            (true, None) => cx.err(Kind::Skill, i, &s.key, "a `summon` skill names its `pet`"),
            (false, Some(pet)) if !(draws && sketch(db, pet)) => cx.err(
                Kind::Skill,
                i,
                &s.key,
                "only a `summon` skill, or a `command` that draws a sketch soldier, has a `pet`",
            ),
            _ => {}
        }
        if let Some(escort) = s.escort {
            let beside = s.behavior == Behavior::Summon
                && sketch(db, escort)
                && s.pet.is_some_and(|p| sketch(db, p));
            // A rally draws a companion kind as a guest for its time (Overflowing).
            let guest = s.behavior == Behavior::Rally && !sketch(db, escort);
            if !(beside || guest) {
                cx.err(
                    Kind::Skill,
                    i,
                    &s.key,
                    "an `escort` is a sketch soldier beside a sketch `pet` of a `summon` skill, \
                     or a companion a `rally` skill draws",
                );
            }
        }
    }
}

/// Every effect list in the content, with the row that holds it.
fn effect_lists(db: &ContentDb) -> Vec<(Kind, usize, &str, &[Effect])> {
    let mut out = Vec::new();
    for (i, s) in db.skills.rows().iter().enumerate() {
        out.push((Kind::Skill, i, s.key.as_str(), &s.enhance.effects[..]));
        for u in &s.upgrades {
            out.push((Kind::Skill, i, s.key.as_str(), &u.effects[..]));
        }
    }
    for (i, p) in db.passives.rows().iter().enumerate() {
        out.push((Kind::Passive, i, p.key.as_str(), &p.effects[..]));
    }
    for (i, p) in db.key_passives.rows().iter().enumerate() {
        out.push((Kind::KeyPassive, i, p.key.as_str(), &p.effects[..]));
    }
    for (i, b) in db.branches.rows().iter().enumerate() {
        out.push((Kind::Branch, i, b.key.as_str(), &b.effects[..]));
    }
    for (i, a) in db.aspects.rows().iter().enumerate() {
        out.push((Kind::Aspect, i, a.key.as_str(), &a.effects[..]));
    }
    for (i, s) in db.statuses.rows().iter().enumerate() {
        out.push((Kind::Status, i, s.key.as_str(), &s.effects[..]));
    }
    out
}

/// What a trigger's actions need of their trigger: a `spread` reads the foe that died, a
/// `sketch` draws a soldier the sim's pool holds (`near` looks at the spot of a kill), and a
/// free `cast` aims where the cast in progress does.
fn actions(cx: &mut Ctx) {
    let db = cx.db;
    for (kind, i, key, effects) in effect_lists(db) {
        for e in effects {
            let Effect::Trigger { on, actions, .. } = e else {
                continue;
            };
            for action in actions {
                match *action {
                    TriggerAction::Spread { count, radius, .. }
                        if *on != TriggerOn::Kill || count == 0 || radius <= 0.0 =>
                    {
                        cx.err(
                            kind,
                            i,
                            key,
                            "a `spread` action needs an `on: kill` trigger, a `count` and a `radius`",
                        );
                    }
                    TriggerAction::Sketch {
                        pet,
                        count,
                        cap,
                        near,
                        ..
                    } => {
                        if !(sketch(db, pet)
                            && (1..=TRIGGER_SOLDIERS_MAX).contains(&cap)
                            && (1..=cap).contains(&count))
                        {
                            cx.err(
                                kind,
                                i,
                                key,
                                format!(
                                    "a `sketch` action draws a sketch soldier, `count` <= `cap` <= {TRIGGER_SOLDIERS_MAX}"
                                ),
                            );
                        }
                        if near < 0.0 || (near > 0.0 && *on != TriggerOn::Kill) {
                            cx.err(
                                kind,
                                i,
                                key,
                                "a `sketch` with `near` needs an `on: kill` trigger",
                            );
                        }
                    }
                    TriggerAction::Cast { .. } if *on != TriggerOn::Cast => {
                        cx.err(kind, i, key, "a `cast` action needs an `on: cast` trigger");
                    }
                    _ => {}
                }
            }
        }
    }
}

/// The story companion (mmo.md §13.10): exactly one row per role, bodies in the sim's ranges and
/// a small tree whose nodes open from earlier ones.
fn companions(cx: &mut Ctx) {
    use rb_sim_content::combat::{COMPANION_NODES, COMPANION_ROLES, CompanionEffect, PetAttack};
    let db = cx.db;
    if db.companions.is_empty() {
        return;
    }
    if db.companions.len() != COMPANION_ROLES {
        cx.errs.push(format!(
            "content/companions.json: exactly {COMPANION_ROLES} roles"
        ));
    }
    if db.flags.find("companion_corvin").is_none() {
        cx.errs.push(
            "content/companions.json: the `companion_corvin` flag unlocks the companion".to_owned(),
        );
    }
    for (i, c) in db.companions.rows().iter().enumerate() {
        let b = &c.body;
        let positive = [
            b.life[0],
            b.damage[0],
            b.speed,
            b.radius,
            b.attack_time,
            b.cooldown,
            b.resummon,
            b.scale,
        ];
        let non_negative = [
            b.life[1],
            b.damage[1],
            b.armor[0],
            b.armor[1],
            b.range,
            b.taunt,
        ];
        if positive.iter().any(|v| !(v.is_finite() && *v > 0.0))
            || non_negative.iter().any(|v| !(v.is_finite() && *v >= 0.0))
            || b.perk.is_some()
        {
            cx.err(Kind::Companion, i, &c.key, "a body number is out of range");
        }
        if !(3..=COMPANION_NODES).contains(&c.nodes.len()) {
            cx.err(
                Kind::Companion,
                i,
                &c.key,
                format!("a tree has 3..={COMPANION_NODES} nodes"),
            );
        }
        for (n, node) in c.nodes.iter().enumerate() {
            let fits = match node.effect {
                CompanionEffect::Cleave => b.attack == PetAttack::Melee,
                CompanionEffect::Pierce => b.attack == PetAttack::Ranged,
                CompanionEffect::Mend | CompanionEffect::Shield => b.attack == PetAttack::Mend,
                _ => true,
            };
            let ordered = node.requires.iter().all(|&r| usize::from(r) < n);
            let unique = c.nodes[..n].iter().all(|o| o.key != node.key);
            if !fits || !ordered || !unique || !(node.value.is_finite() && node.value > 0.0) {
                cx.err(
                    Kind::Companion,
                    i,
                    &c.key,
                    format!("node `{}` is not valid", node.key),
                );
            }
        }
    }
}

fn progression(cx: &mut Ctx) {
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

/// The side of an overworld zone in world units (mmo.md §5.1).
const ZONE_SIDE: f32 = 1024.0;
/// The tonic tiers the sim knows (`POTION_TIERS`).
const POTION_TIERS: usize = 5;

/// The pool the sim's `MAX_MONSTERS` gives a zone.
const MONSTER_POOL: u16 = 768;

/// `spot_rules.json`: what the spot system can hold and chances that add up.
fn spot_rules(cx: &mut Ctx) {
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
fn spots(cx: &mut Ctx) {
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
fn vendors(cx: &mut Ctx) {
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

/// Mastery boards (mmo.md §13.3): what the sim's fixed allocation can hold and apply.
fn mastery(cx: &mut Ctx) {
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

/// Every action and condition of a quest, for the walks below.
fn quest_actions(q: &QuestDef) -> impl Iterator<Item = &Action> {
    q.stages
        .iter()
        .flat_map(|s| s.on_enter.iter().chain(&s.on_complete))
}

fn walk_conditions<'a>(c: &'a Condition, f: &mut impl FnMut(&'a Condition)) {
    f(c);
    match c {
        Condition::All(list) | Condition::Any(list) => {
            list.iter().for_each(|c| walk_conditions(c, f))
        }
        Condition::Not(c) => walk_conditions(c, f),
        _ => {}
    }
}

/// The most a `per_counter` reward multiplies by: `1 + pct / 100 × max`.
fn counter_mul(db: &ContentDb, counter: rb_sim_content::ids::CounterId, pct: u16) -> f64 {
    let max = db.counters.get(counter.index()).map_or(0, |c| c.max);
    1.0 + f64::from(pct) / 100.0 * f64::from(max)
}

fn reward_xp(db: &ContentDb, r: &Reward) -> u32 {
    match r {
        Reward::Xp(x) => *x,
        Reward::Choose(list) => list.iter().map(|r| reward_xp(db, r)).max().unwrap_or(0),
        Reward::Chance { reward, .. } => reward_xp(db, reward),
        Reward::PerCounter {
            counter,
            pct,
            reward,
        } => (f64::from(reward_xp(db, reward)) * counter_mul(db, *counter, *pct)).round() as u32,
        _ => 0,
    }
}

fn reward_pct(db: &ContentDb, r: &Reward) -> f32 {
    match r {
        Reward::XpPct(p) => *p,
        Reward::Choose(list) => list.iter().map(|r| reward_pct(db, r)).fold(0.0, f32::max),
        Reward::Chance { reward, .. } => reward_pct(db, reward),
        Reward::PerCounter {
            counter,
            pct,
            reward,
        } => (f64::from(reward_pct(db, reward)) * counter_mul(db, *counter, *pct)) as f32,
        _ => 0.0,
    }
}

/// Every `signal` action anywhere in the content, by quest.
fn signals(db: &ContentDb) -> BTreeSet<QuestId> {
    let mut out = BTreeSet::new();
    let mut add = |a: &Action| {
        if let Action::Signal(q) = a {
            out.insert(*q);
        }
    };
    for q in db.quests.rows() {
        quest_actions(q).for_each(&mut add);
    }
    for d in db.dialogues.rows() {
        for n in &d.nodes {
            n.actions.iter().for_each(&mut add);
            n.choices.iter().flat_map(|c| &c.actions).for_each(&mut add);
        }
    }
    out
}

fn quests(cx: &mut Ctx) {
    let db = cx.db;
    let signalled = signals(db);
    let events_of: BTreeMap<usize, usize> = db
        .events
        .rows()
        .iter()
        .enumerate()
        .map(|(e, ev)| (ev.quest.index(), e))
        .collect();
    for (qi, q) in db.quests.rows().iter().enumerate() {
        let key = q.key.as_str();
        let n = q.stages.len();
        if n == 0 || n > usize::from(MAX_STAGES) {
            cx.err(
                Kind::Quest,
                qi,
                key,
                format!("has {n} stages (1..={MAX_STAGES})"),
            );
            continue;
        }
        if q.level == 0 || q.level > db.progression.level_cap {
            cx.err(Kind::Quest, qi, key, "level is 1..=level_cap");
        }
        // Stage graph: every stage reachable from the first, and the end reachable from each.
        let mut edges: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut ends = vec![false; n];
        for (si, s) in q.stages.iter().enumerate() {
            let o = s.objectives.len();
            if o == 0 || o > usize::from(MAX_OBJECTIVES) {
                cx.err(
                    Kind::Quest,
                    qi,
                    key,
                    format!(
                        "stage `{}` has {o} objectives (1..={MAX_OBJECTIVES})",
                        s.key
                    ),
                );
            }
            match &s.next {
                Next::Stage(t) => edges[si].push(t.index()),
                Next::ByChoice(branches) => {
                    let choices: BTreeSet<u8> = branches.iter().map(|b| b.choice).collect();
                    if branches.is_empty() || choices.len() != branches.len() {
                        cx.err(
                            Kind::Quest,
                            qi,
                            key,
                            format!("stage `{}`: by_choice needs distinct choices", s.key),
                        );
                    }
                    edges[si].extend(branches.iter().map(|b| b.stage.index()));
                }
                Next::Done => ends[si] = true,
            }
            for obj in &s.objectives {
                let needs_area = matches!(
                    obj.kind,
                    Objective::Reach
                        | Objective::Survive
                        | Objective::Hold
                        | Objective::Carry { .. }
                );
                if needs_area && obj.area.is_none() {
                    cx.err(
                        Kind::Quest,
                        qi,
                        key,
                        format!("stage `{}`: {:?} needs an `area`", s.key, obj.kind),
                    );
                }
                if obj.count == 0 {
                    cx.err(
                        Kind::Quest,
                        qi,
                        key,
                        format!("stage `{}`: count is at least 1", s.key),
                    );
                }
                match &obj.kind {
                    Objective::Bounty if q.bounty.is_none() => cx.err(
                        Kind::Quest,
                        qi,
                        key,
                        "a `bounty` objective needs the quest's `bounty` template",
                    ),
                    Objective::Signal if !signalled.contains(&QuestId(qi as u16)) => cx.err(
                        Kind::Quest,
                        qi,
                        key,
                        "a `signal` objective needs a `signal` action naming this quest",
                    ),
                    Objective::Escort {
                        alone_s: Some(0), ..
                    } => cx.err(Kind::Quest, qi, key, "an escort's `alone_s` is at least 1"),
                    Objective::Escort { .. } if q.fail_if.is_none() => cx.err(
                        Kind::Quest,
                        qi,
                        key,
                        "an escort needs `fail_if` (escort_lost)",
                    ),
                    Objective::Contribute { event }
                        if events_of.get(&qi) != Some(&event.index()) =>
                    {
                        cx.err(
                            Kind::Quest,
                            qi,
                            key,
                            "`contribute` names the event that owns this quest",
                        )
                    }
                    _ => {}
                }
            }
        }
        let reach = |from: usize, edges: &Vec<Vec<usize>>| {
            let mut seen = vec![false; n];
            let mut stack = vec![from];
            while let Some(s) = stack.pop() {
                if s < n && !seen[s] {
                    seen[s] = true;
                    stack.extend(&edges[s]);
                }
            }
            seen
        };
        let from_start = reach(0, &edges);
        for (si, s) in q.stages.iter().enumerate() {
            if !from_start[si] {
                cx.err(
                    Kind::Quest,
                    qi,
                    key,
                    format!("stage `{}` is not reachable from the first stage", s.key),
                );
            }
            if !reach(si, &edges).iter().zip(&ends).any(|(r, e)| *r && *e) {
                cx.err(
                    Kind::Quest,
                    qi,
                    key,
                    format!("stage `{}` never reaches `done`", s.key),
                );
            }
        }
        // Reward budget (§12.7): xp per quest ≤ k × xp_to_next(level).
        let xp: u64 = q
            .rewards
            .iter()
            .map(|r| u64::from(reward_xp(db, r)))
            .sum::<u64>()
            + quest_actions(q)
                .map(|a| {
                    if let Action::Xp(x) = a {
                        u64::from(*x)
                    } else {
                        0
                    }
                })
                .sum::<u64>();
        let budget =
            f64::from(db.progression.quest_xp_k) * f64::from(db.progression.xp_to_next(q.level));
        if xp as f64 > budget {
            cx.err(
                Kind::Quest,
                qi,
                key,
                format!(
                    "xp {xp} is over the budget {budget:.0} for level {}",
                    q.level
                ),
            );
        }
        let pct: f32 = q.rewards.iter().map(|r| reward_pct(db, r)).sum();
        if pct > db.progression.quest_xp_k {
            cx.err(
                Kind::Quest,
                qi,
                key,
                format!("xp_pct {pct} is over quest_xp_k"),
            );
        }
        // Givers and kinds that only make sense together.
        let event_kind = matches!(
            q.kind,
            QuestKind::Event | QuestKind::WorldBoss | QuestKind::Faction
        );
        match &q.giver {
            Giver::Event(e) => {
                if db
                    .events
                    .get(e.index())
                    .is_some_and(|ev| ev.quest.index() != qi)
                {
                    cx.err(
                        Kind::Quest,
                        qi,
                        key,
                        "giver `event` names an event whose `quest` is another quest",
                    );
                }
                if !event_kind {
                    cx.err(
                        Kind::Quest,
                        qi,
                        key,
                        "an event's quest is kind event, world_boss or faction",
                    );
                }
            }
            _ if events_of.contains_key(&qi) => {
                cx.err(Kind::Quest, qi, key, "an event's quest has giver `event`");
            }
            _ => {}
        }
        if matches!(q.kind, QuestKind::Daily) && !matches!(q.repeat, Repeat::Daily) {
            cx.err(Kind::Quest, qi, key, "kind daily repeats daily");
        }
        if matches!(q.kind, QuestKind::Weekly) && !matches!(q.repeat, Repeat::Weekly) {
            cx.err(Kind::Quest, qi, key, "kind weekly repeats weekly");
        }
        if matches!(q.kind, QuestKind::Bounty) != q.bounty.is_some() {
            cx.err(
                Kind::Quest,
                qi,
                key,
                "kind bounty and a `bounty` template go together",
            );
        }
    }
}

/// No cycles through `quest_state` prerequisites (a quest that needs itself, directly or not).
fn prerequisites(cx: &mut Ctx) {
    let db = cx.db;
    let n = db.quests.len();
    let mut deps: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (qi, q) in db.quests.rows().iter().enumerate() {
        walk_conditions(&q.requires, &mut |c| {
            if let Condition::QuestState { quest, .. } = c {
                deps[qi].push(quest.index());
            }
        });
    }
    // 0 new, 1 on the stack, 2 done.
    let mut mark = vec![0u8; n];
    for start in 0..n {
        if mark[start] != 0 {
            continue;
        }
        let mut stack = vec![(start, 0usize)];
        mark[start] = 1;
        while let Some((q, next)) = stack.pop() {
            if let Some(&d) = deps[q].get(next) {
                stack.push((q, next + 1));
                match mark.get(d).copied() {
                    Some(0) => {
                        mark[d] = 1;
                        stack.push((d, 0));
                    }
                    Some(1) => {
                        let key = db.quests.rows()[q].key();
                        let dep = db.quests.rows()[d].key();
                        cx.err(
                            Kind::Quest,
                            q,
                            key,
                            format!("prerequisites form a cycle through `{dep}`"),
                        );
                    }
                    _ => {}
                }
            } else {
                mark[q] = 2;
            }
        }
    }
}

/// Actions that hand something out: a choice that runs one must be gated by a condition, or a
/// player could repeat the talk for free.
fn grants(a: &Action) -> bool {
    matches!(
        a,
        Action::GiveItem { .. }
            | Action::GiveGold(_)
            | Action::Xp(_)
            | Action::GrantBoon(_)
            | Action::PkPoints(_)
            | Action::FactionRep(_)
    )
}

fn dialogues(cx: &mut Ctx) {
    let db = cx.db;
    for (di, d) in db.dialogues.rows().iter().enumerate() {
        dialogue(cx, di, d);
    }
    start_cycles(cx);
    for (i, npc) in db.npcs.rows().iter().enumerate() {
        if matches!(npc.role, rb_sim_content::common::NpcRole::QuestGiver) && npc.dialogue.is_none()
        {
            cx.err(Kind::Npc, i, &npc.key, "a quest giver has a dialogue");
        }
    }
}

/// A cutscene's beats are short, and only a cutscene or camera cue has them.
fn cues(cx: &mut Ctx) {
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
fn allies(cx: &mut Ctx) {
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

fn dialogue(cx: &mut Ctx, di: usize, d: &DialogueDef) {
    let n = d.nodes.len();
    if n == 0 || n > MAX_NODES || d.entries.is_empty() {
        cx.err(
            Kind::Dialogue,
            di,
            &d.key,
            format!("{n} nodes (1..={MAX_NODES}) and at least one entry"),
        );
        return;
    }
    if !d.entries.last().is_some_and(|e| e.when.is_always()) {
        cx.err(
            Kind::Dialogue,
            di,
            &d.key,
            "the last entry has no condition (the fallback greeting)",
        );
    }
    let mut seen = vec![false; n];
    let mut stack: Vec<usize> = d.entries.iter().map(|e| e.node.index()).collect();
    while let Some(i) = stack.pop() {
        if i < n && !seen[i] {
            seen[i] = true;
            for c in &d.nodes[i].choices {
                if let Goto::Node(t) = c.goto {
                    stack.push(t.index());
                }
            }
        }
    }
    for (i, node) in d.nodes.iter().enumerate() {
        if !seen[i] {
            cx.err(
                Kind::Dialogue,
                di,
                &d.key,
                format!("node `{}` is not reachable from an entry", node.key),
            );
        }
        for (ci, c) in node.choices.iter().enumerate() {
            if c.actions.iter().any(grants) && c.show_if.is_always() {
                cx.err(
                    Kind::Dialogue,
                    di,
                    &d.key,
                    format!(
                        "node `{}` choice {ci} grants something: give it a `show_if`",
                        node.key
                    ),
                );
            }
        }
    }
}

/// No `start_dialogue` cycle through node actions: a node's actions run as it opens, so one that
/// leads back to itself recurses in the sim until the stack overflows (the whole process ends).
/// A started dialogue may open at any of its entries (their conditions are known only at run
/// time); a `goto` waits for the player, so it is no edge.
fn start_cycles(cx: &mut Ctx) {
    let db = cx.db;
    // One vertex per node: node `n` of dialogue `d` is `first[d] + n`.
    let mut first = Vec::with_capacity(db.dialogues.len());
    let mut nodes = Vec::new();
    for (di, d) in db.dialogues.rows().iter().enumerate() {
        first.push(nodes.len());
        nodes.extend((0..d.nodes.len()).map(|n| (di, n)));
    }
    let edges: Vec<Vec<usize>> = nodes
        .iter()
        .map(|&(di, n)| {
            let mut to = Vec::new();
            for a in &db.dialogues.rows()[di].nodes[n].actions {
                if let Action::StartDialogue(t) = a
                    && let Some(target) = db.dialogues.rows().get(t.index())
                {
                    to.extend(
                        target
                            .entries
                            .iter()
                            .filter(|e| e.node.index() < target.nodes.len())
                            .map(|e| first[t.index()] + e.node.index()),
                    );
                }
            }
            to
        })
        .collect();
    // 0 new, 1 on the stack, 2 done.
    let mut mark = vec![0u8; nodes.len()];
    for start in 0..nodes.len() {
        if mark[start] != 0 {
            continue;
        }
        let mut stack = vec![(start, 0usize)];
        mark[start] = 1;
        while let Some((v, next)) = stack.pop() {
            if let Some(&to) = edges[v].get(next) {
                stack.push((v, next + 1));
                match mark[to] {
                    0 => {
                        mark[to] = 1;
                        stack.push((to, 0));
                    }
                    1 => {
                        let (di, n) = nodes[v];
                        let d = &db.dialogues.rows()[di];
                        cx.err(
                            Kind::Dialogue,
                            di,
                            &d.key,
                            format!(
                                "node `{}`: `start_dialogue` in node actions leads back to a \
                                 node already opening, which never ends",
                                d.nodes[n].key
                            ),
                        );
                    }
                    _ => {}
                }
            } else {
                mark[v] = 2;
            }
        }
    }
}

/// House wars and territories (mmo.md §15.7, §15.8, P28).
fn wars(cx: &mut Ctx) {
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

fn events(cx: &mut Ctx) {
    let db = cx.db;
    let mut owner = BTreeMap::new();
    for (i, e) in db.events.rows().iter().enumerate() {
        if let Some(prev) = owner.insert(e.quest.index(), i) {
            let other = db.events.rows()[prev].key.clone();
            cx.err(
                Kind::Event,
                i,
                &e.key,
                format!("shares its quest with `{other}`"),
            );
        }
        let mut seen_zones = BTreeSet::new();
        for p in e.places() {
            if !seen_zones.insert(p.zone.index()) {
                cx.err(Kind::Event, i, &e.key, "lists the same zone twice");
            }
            if db
                .areas
                .get(p.area.index())
                .is_some_and(|a| a.zone != p.zone)
            {
                cx.err(Kind::Event, i, &e.key, "its area is in another zone");
            }
        }
        if e.zone_pick == ZonePick::ByHour && e.zones.is_empty() {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "`by_hour` needs at least one extra entry in `zones`",
            );
        }
        if let Some(inst) = e.instance {
            if inst.theme > 1 || !(1..=20).contains(&inst.max_players) {
                cx.err(
                    Kind::Event,
                    i,
                    &e.key,
                    "`instance` needs theme 0..=1 and max_players 1..=20",
                );
            }
            let clocked = matches!(
                e.schedule,
                Schedule::Every { .. } | Schedule::Daily { .. } | Schedule::Weekly { .. }
            );
            if !clocked || !(1..=1800).contains(&e.gate_s) || !e.zones.is_empty() {
                cx.err(
                    Kind::Event,
                    i,
                    &e.key,
                    "an instanced event needs an `every`, `daily` or `weekly` schedule, `gate_s` 1..=1800 and one zone",
                );
            }
            // An instance saves no zone state, so a world flag set there would be lost.
            if e.success_flag.is_some() {
                cx.err(
                    Kind::Event,
                    i,
                    &e.key,
                    "an instanced event cannot have a `success_flag`",
                );
            }
        }
        if e.gate_s > 0 && e.instance.is_none() {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "`gate_s` is only for instanced events",
            );
        }
        if e.duration_s == 0 || e.tiers.is_empty() {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "needs a duration and at least one score tier",
            );
        }
        if let Schedule::Counter { counter, at } = e.schedule
            && (at == 0
                || db
                    .counters
                    .get(counter.index())
                    .is_some_and(|c| c.scope != FlagScope::World))
        {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "a `counter` schedule needs a world counter and `at` ≥ 1",
            );
        }
        if !e.tiers.windows(2).all(|w| w[0].min <= w[1].min) {
            cx.err(Kind::Event, i, &e.key, "score tiers rise by `min`");
        }
        if e.tiers
            .iter()
            .any(|t| !(0.0..=5.0).contains(&t.time_left_mul))
        {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "a score tier's `time_left_mul` is 0..=5",
            );
        }
        if db
            .quests
            .get(e.quest.index())
            .is_some_and(|q| !matches!(q.giver, Giver::Event(g) if g.index() == i))
        {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "its quest's giver is `{ \"event\": <this event> }`",
            );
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
fn duel_grounds(cx: &mut Ctx) {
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

fn world_state(cx: &mut Ctx) {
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

fn monsters(cx: &mut Ctx) {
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
fn rifts(cx: &mut Ctx) {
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
fn nemesis(cx: &mut Ctx) {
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
fn scrapers(cx: &mut Ctx) {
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

/// Fights between players (mmo.md §15.13): the scales of `pvp.json`, and `players` only on a
/// skill whose behaviour can reach a player.
fn player_riders(cx: &mut Ctx) {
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
fn branch_mechanics(cx: &mut Ctx) {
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
fn tethers(cx: &mut Ctx) {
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

/// The ink flood (mmo.md §14.11). Two floods never run at once, so a flood's start minute names
/// it (the saved ink purse is keyed by it).
fn ink_flood(cx: &mut Ctx) {
    let db = cx.db;
    let r = &db.ink_flood;
    if r.floods.is_empty() {
        return;
    }
    let mut bad = |what: &str| cx.errs.push(format!("content/ink_flood.json: {what}"));
    let d = &r.density;
    let c = &r.chests;
    if r.duration_s < 60 || r.warn_min == 0 {
        bad("`duration_s` is at least 60 and `warn_min` at least 1");
    }
    if !(1.0..=2.0).contains(&d.ambient_cap_mul)
        || d.ambient_pack_add > 4
        || d.spot_pack_add > 4
        || d.spot_extra_packs > 4
        || !(0.0..=0.5).contains(&d.elite_chance)
    {
        bad("a `density` value is out of range");
    }
    if r.ink.normal == 0 || r.ink.elite < r.ink.normal || r.ink.boss < r.ink.elite {
        bad("`ink` pays at least 1, and no rank less than the one below it");
    }
    if !(1..=INK_CHESTS_MAX).contains(&usize::from(c.count))
        || c.cost == 0
        || !(1.0..=8.0).contains(&c.range)
        || !(c.gap >= 0.0 && c.gap <= 200.0)
        || c.legendary_chance < 0.0
        || c.rare_chance < 0.0
        || c.legendary_chance + c.rare_chance > 1.0
    {
        bad("a `chests` value is out of range");
    }
    let mut period = None;
    let mut zones = Vec::new();
    let mut offsets = Vec::new();
    for f in &r.floods {
        match f.schedule {
            Schedule::Every { minutes, offset }
                if minutes > 0 && 1440 % minutes == 0 && offset < minutes =>
            {
                if period.is_some_and(|p| p != minutes) {
                    bad("every flood has the same `minutes`");
                }
                period = Some(minutes);
                offsets.push(u32::from(offset));
            }
            _ => bad("a schedule is `every`, `minutes` divides a day and `offset` is below it"),
        }
        if f.zones.is_empty() {
            bad("a flood names at least one zone");
        }
        for &z in &f.zones {
            let open = db
                .zones
                .get(z.index())
                .is_some_and(|d| d.pvp != PvpPolicy::Safe);
            let spots = db.spots.rows().iter().any(|s| s.zone == z);
            if !open || !spots || zones.contains(&z) {
                bad("a zone floods in one band only, is not `safe` and has training spots");
            }
            zones.push(z);
        }
    }
    if let Some(p) = period {
        let p = u32::from(p);
        let minutes = r.duration_s.div_ceil(60);
        offsets.sort_unstable();
        let overlap = (0..offsets.len()).any(|i| {
            let next = offsets.get(i + 1).copied().unwrap_or(offsets[0] + p);
            next - offsets[i] < minutes
        });
        if overlap {
            bad("two floods would run at once: space the offsets by `duration_s`");
        }
        if u32::from(r.warn_min) >= p {
            bad("`warn_min` is below the schedule's `minutes`");
        }
    }
}

/// Daily golden hour (mmo.md §14.12): daily schedule, duration, XP multiplier and world-boss
/// appearances inside the hour in open normal-PK zones reachable from level 10.
fn golden_hour(cx: &mut Ctx) {
    let db = cx.db;
    let r = &db.golden_hour;
    if r.duration_s == 0 && r.bosses.is_empty() {
        return;
    }
    let mut bad = |what: &str| cx.errs.push(format!("content/golden_hour.json: {what}"));
    let start_min = match r.schedule {
        Schedule::Daily { at } if at < 1440 => Some(u32::from(at)),
        _ => {
            bad("`schedule` must be `daily` with `at` in 0..1440");
            None
        }
    };
    if !(60..86_400).contains(&r.duration_s) {
        bad("`duration_s` must be between 60 and 86399");
    }
    if !(1..=60).contains(&r.warn_min) {
        bad("`warn_min` must be between 1 and 60");
    }
    if !r.xp_mul.is_finite() || !(r.xp_mul > 1.0 && r.xp_mul <= 5.0) {
        bad("`xp_mul` must be finite and in (1.0, 5.0]");
    }
    let dur_min = r.duration_s / 60;
    let mut seen = Vec::new();
    for b in &r.bosses {
        let Some(ev) = db.events.get(b.event.index()) else {
            bad("a boss `event` does not exist");
            continue;
        };
        if ev.instance.is_some() {
            bad("a boss `event` must be in an open zone, not an instance");
        }
        let zone_ok = db
            .zones
            .get(ev.zone.index())
            .is_some_and(|z| z.pvp == PvpPolicy::Normal && z.min_level <= 10);
        let pvp_ok = ev.pvp.is_none_or(|p| p == PvpPolicy::Normal);
        if !zone_ok || !pvp_ok {
            bad("a boss `event` must be in a normal-PK zone reachable from level 10");
        }
        match b.schedule {
            Schedule::Daily { at } if at < 1440 => {
                if let Some(s) = start_min {
                    let offset = (u32::from(at) + 1440 - s) % 1440;
                    if offset >= dur_min {
                        bad("a boss `schedule` must fall inside the golden hour window");
                    }
                }
                let key = (b.event.0, at);
                if seen.contains(&key) {
                    bad("duplicate boss schedule for the same event and minute");
                }
                seen.push(key);
            }
            _ => bad("a boss `schedule` must be `daily` with `at` in 0..1440"),
        }
    }
}

/// World tiers, key affixes, bosses and keyed-dungeon rosters (mmo.md §14).
fn endgame(cx: &mut Ctx) {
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

fn bounties(cx: &mut Ctx) {
    let db = cx.db;
    for (i, b) in db.bounties.rows().iter().enumerate() {
        let empty = match &b.target {
            BountyTarget::Monsters { pool, pick } => {
                pool.is_empty() || pick.width == 0 || usize::from(pick.back) >= pool.len()
            }
            BountyTarget::Materials { pool, pick } => {
                pool.is_empty() || pick.width == 0 || usize::from(pick.back) >= pool.len()
            }
            BountyTarget::Sites(s) => s.radius <= 0.0,
        };
        if empty {
            cx.err(
                Kind::Bounty,
                i,
                &b.key,
                "the target pool is empty (or `back` ≥ its size, or `width` 0)",
            );
        }
        if !(0.0..=db.progression.quest_xp_k).contains(&b.xp_pct) {
            cx.err(
                Kind::Bounty,
                i,
                &b.key,
                format!("xp_pct {} is not in 0..=quest_xp_k", b.xp_pct),
            );
        }
    }
    if db.board.iter().any(|s| s.rotate.is_empty()) {
        cx.errs
            .push("content/board.json: every slot rotates at least one bounty".to_owned());
    }
}

fn puzzles(cx: &mut Ctx) {
    let db = cx.db;
    for (i, p) in db.puzzles.rows().iter().enumerate() {
        let n = p.elements.len();
        let ok = match &p.solution {
            Solution::Fixed(steps) => {
                !steps.is_empty() && steps.iter().all(|s| usize::from(*s) < n)
            }
            Solution::Seeded { len } => *len > 0 && n > 0,
        };
        let steps = match &p.solution {
            Solution::Fixed(s) => s.len(),
            Solution::Seeded { len } => usize::from(*len),
        };
        if n == 0 || n > MAX_PUZZLE_ELEMENTS || steps > MAX_PUZZLE_ELEMENTS || !ok {
            cx.err(
                Kind::Puzzle,
                i,
                &p.key,
                format!(
                    "1..={MAX_PUZZLE_ELEMENTS} elements, and a solution of at most \
                     {MAX_PUZZLE_ELEMENTS} element indexes"
                ),
            );
        }
        if p.kind == PuzzleKind::Match && matches!(&p.solution, Solution::Fixed(s) if s.len() != n)
        {
            cx.err(
                Kind::Puzzle,
                i,
                &p.key,
                "a fixed `match` answer names one state per element",
            );
        }
        if p.kind == PuzzleKind::Quiz {
            if p.bell_s == 0 || !matches!(p.solution, Solution::Fixed(_)) {
                cx.err(
                    Kind::Puzzle,
                    i,
                    &p.key,
                    "a quiz has a `bell_s` and a fixed answer per question",
                );
            }
            for q in 0..steps {
                let k = format!("puzzle.{}.q.{q}", p.key);
                if !cx.loaded.text.contains_key(&k) {
                    cx.err(
                        Kind::Puzzle,
                        i,
                        &p.key,
                        format!("text key `{k}` is missing"),
                    );
                }
            }
        } else if p.bell_s != 0 {
            cx.err(Kind::Puzzle, i, &p.key, "only a quiz has a `bell_s`");
        }
    }
}

fn daily_pools(cx: &mut Ctx) {
    let db = cx.db;
    for (i, p) in db.daily_pools.rows().iter().enumerate() {
        if !matches!(p.period, Repeat::Daily | Repeat::Weekly) {
            cx.err(Kind::DailyPool, i, &p.key, "period is daily or weekly");
        }
        if p.pick == 0 || usize::from(p.pick) > p.quests.len() {
            cx.err(Kind::DailyPool, i, &p.key, "pick is 1..=the pool size");
        }
        for q in &p.quests {
            if db
                .quests
                .get(q.index())
                .is_some_and(|d| d.repeat != p.period)
            {
                let k = db.quests.rows()[q.index()].key.clone();
                cx.err(
                    Kind::DailyPool,
                    i,
                    &p.key,
                    format!("quest `{k}` repeats on another period"),
                );
            }
        }
    }
}

fn item_rules(cx: &mut Ctx) {
    let r = &cx.db.item_rules;
    if !r.tiers.windows(2).all(|w| w[0].min_ilvl < w[1].min_ilvl) {
        cx.errs
            .push("content/item_rules.json: tiers rise by min_ilvl".to_owned());
    }
    let slots: BTreeSet<BaseSlot> = r.rare_second.iter().map(|(s, _)| *s).collect();
    if slots.len() != r.rare_second.len() {
        cx.errs
            .push("content/item_rules.json: rare_second lists a slot twice".to_owned());
    }
    // The forge (mmo.md §13.6). An avatar's drawn pieces carry their upgrade in 4 bits each.
    let f = &r.crafting;
    if !(1..=15).contains(&f.upgrade_chance.len()) || f.upgrade_chance.iter().any(|&c| c > 100) {
        cx.errs.push(
            "content/item_rules.json: crafting.upgrade_chance has 1 to 15 percentages".to_owned(),
        );
    }
    if f.upgrade_drop_at == 0
        || f.upgrade_gate_at == 0
        || f.upgrade_gate_chapter == 0
        || f.gem_combine_count == 0
    {
        cx.errs.push(
            "content/item_rules.json: crafting.upgrade_drop_at, upgrade_gate_at, upgrade_gate_chapter and gem_combine_count are at least 1"
                .to_owned(),
        );
    }
    if !(0.0..=1.0).contains(&f.upgrade_stat_pct) {
        cx.errs
            .push("content/item_rules.json: crafting.upgrade_stat_pct is in [0, 1]".to_owned());
    }
    // Mounts (mmo.md §13.3): a speed per rarity that rises, and rare drops of magic and better.
    let m = &r.mount;
    let rising = m.speed.windows(2).all(|w| w[0] < w[1]);
    if !rising || m.speed[0] <= 0.0 || m.speed[4] > 1.0 {
        cx.errs
            .push("content/item_rules.json: mount.speed rises by rarity, in (0, 1]".to_owned());
    }
    let chance = |c: f32| (0.0..=1.0).contains(&c);
    if !chance(m.elite_chance) || !chance(m.boss_chance) || !chance(m.own_chance) {
        cx.errs.push(
            "content/item_rules.json: mount.elite_chance, boss_chance and own_chance are in [0, 1]"
                .to_owned(),
        );
    }
    if let Some(p) = m.boss_pity {
        let never = cx
            .db
            .counters
            .get(p.counter.index())
            .is_some_and(|c| c.scope == FlagScope::Character && c.reset == CounterReset::Never);
        if !never || !(p.step > 0.0 && p.step <= 1.0) {
            cx.errs.push(
                "content/item_rules.json: mount.boss_pity names a character counter that never resets, and a step in (0, 1]"
                    .to_owned(),
            );
        }
    }
    let rarities: BTreeSet<Rarity> = m.drop_rarity.iter().map(|(r, _)| *r).collect();
    if m.drop_rarity.is_empty()
        || rarities.len() != m.drop_rarity.len()
        || m.drop_rarity
            .iter()
            .any(|&(r, w)| w == 0 || matches!(r, Rarity::Common | Rarity::Unique))
    {
        cx.errs.push(
            "content/item_rules.json: mount.drop_rarity weighs magic, rare and legendary once each"
                .to_owned(),
        );
    }
    // A mount has no combat stat: no damage, armour, implicit or hands, and no unique or set.
    let db = cx.db;
    for (i, b) in db.item_bases.rows().iter().enumerate() {
        let mount = b.kind == ItemKind::Mount;
        if mount != (b.slot == BaseSlot::Mount) {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "a mount has kind and slot `mount`",
            );
        }
        if !mount && b.trim.is_some() {
            cx.err(Kind::ItemBase, i, &b.key, "only a mount has a `trim`");
        }
        if mount
            && (b.dmg.is_some()
                || b.armor.is_some()
                || b.speed.is_some()
                || b.hands.is_some()
                || b.weapon_type.is_some()
                || !b.implicit.is_empty())
        {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "a mount has no type, hands, damage, speed, armor or implicit",
            );
        }
    }
    for (i, u) in db.uniques.rows().iter().enumerate() {
        if db
            .item_bases
            .get(u.base.index())
            .is_some_and(|b| b.kind == ItemKind::Mount)
        {
            cx.err(
                Kind::Unique,
                i,
                &u.key,
                "a unique power never sits on a mount",
            );
        }
    }
}

/// The slot, and for held things the type, that a silhouette family is drawn for.
const fn form_place(form: ItemForm) -> (BaseSlot, Option<&'static str>) {
    use BaseSlot as S;
    use ItemForm as F;
    match form {
        F::Sword | F::Sabre | F::Leafblade | F::Nib => (S::Weapon, Some("sword")),
        F::Axe | F::Hatchet | F::Crescent => (S::Weapon, Some("axe")),
        F::Mace | F::Stamp => (S::Weapon, Some("mace")),
        F::Greatsword | F::Ruler => (S::Weapon, Some("greatsword")),
        F::Greataxe | F::Scraper => (S::Weapon, Some("greataxe")),
        F::Staff | F::Brush | F::Lantern | F::Branch => (S::Weapon, Some("staff")),
        F::Wand | F::Quill | F::Chalkstick => (S::Weapon, Some("wand")),
        F::Shortbow | F::Longbow | F::Recurve => (S::Weapon, Some("bow")),
        F::Dagger | F::Burin => (S::Weapon, Some("dagger")),
        F::Cannon => (S::Weapon, Some("cannon")),
        F::Pinion => (S::Weapon, Some("quill")),
        F::Round | F::Kite | F::Tower | F::Palette => (S::Offhand, Some("shield")),
        F::Orb | F::Inkpot | F::Sketchbook => (S::Offhand, Some("focus")),
        F::Quiver | F::Tube => (S::Offhand, Some("quiver")),
        F::Inkwell => (S::Offhand, Some("inkwell")),
        F::Hood | F::Cap | F::Helm | F::Hat | F::Circlet => (S::Helm, None),
        F::Jerkin | F::Robe | F::Smock | F::Mail | F::Plate | F::Plating => (S::Chest, None),
        F::Gloves | F::Wraps | F::Gauntlets => (S::Gloves, None),
        F::Breeches | F::Greaves | F::Kilt => (S::Legs, None),
        F::Boots | F::Sandals | F::Sabatons => (S::Boots, None),
        F::Pendant | F::Locket | F::Charm => (S::Amulet, None),
        F::Band | F::Signet => (S::Ring, None),
        // The tamer's (docs/content/variety.md, Tamer).
        F::Lash => (S::Weapon, Some("lash")),
        F::Whistle => (S::Offhand, Some("whistle")),
        // Mounts (mmo.md §13.3).
        F::Steed | F::Stag | F::Quillbird => (S::Mount, None),
    }
}

/// Item forms, level bands, drop sources and sets (docs/content/variety.md).
fn item_variety(cx: &mut Ctx) {
    let db = cx.db;
    // A source zone must be able to roll the band at all (its monsters are in `zone.band`).
    let meets = |zone: &ZoneId, lo: u8, hi: u8| {
        db.zones
            .get(zone.index())
            .is_some_and(|z| z.at.is_some() && lo <= z.band[1] && hi >= z.band[0])
    };
    if db.item_bases.len() > MAX_APPEARANCE_ROWS || db.uniques.len() > MAX_APPEARANCE_ROWS {
        cx.errs.push(format!(
            "content: at most {MAX_APPEARANCE_ROWS} item bases and uniques fit an avatar's appearance"
        ));
    }
    for (i, b) in db.item_bases.rows().iter().enumerate() {
        let (slot, kind) = form_place(b.form);
        if b.slot != slot || kind.is_some_and(|k| b.weapon_type.as_deref() != Some(k)) {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "`form` is not for this slot and type",
            );
        }
        let [lo, hi] = b.levels;
        if lo == 0 || lo > hi || hi > 99 {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "`levels` is [min, max] in 1..=99",
            );
        }
        if !b.zones.iter().all(|z| meets(z, lo, hi)) {
            cx.err(
                Kind::ItemBase,
                i,
                &b.key,
                "every source zone is placed and its band meets `levels`",
            );
        }
    }
    for (i, u) in db.uniques.rows().iter().enumerate() {
        if u.min_ilvl == 0 || u.min_ilvl > u.max_ilvl || u.max_ilvl > 99 {
            cx.err(
                Kind::Unique,
                i,
                &u.key,
                "`min_ilvl`..`max_ilvl` is in 1..=99",
            );
        }
        if !u.zones.iter().all(|z| meets(z, u.min_ilvl, u.max_ilvl)) {
            cx.err(
                Kind::Unique,
                i,
                &u.key,
                "every source zone is placed and its band meets the unique's levels",
            );
        }
    }
    if db.item_sets.len() > MAX_ITEM_SETS {
        cx.errs.push(format!(
            "content/item_sets.json: at most {MAX_ITEM_SETS} sets"
        ));
    }
    for (i, set) in db.item_sets.rows().iter().enumerate() {
        let mut slots = Vec::new();
        for u in db.uniques.rows() {
            if u.set.is_some_and(|s| s.index() == i)
                && let Some(b) = db.item_bases.get(u.base.index())
            {
                slots.push(b.slot);
            }
        }
        let rings = slots.iter().filter(|s| **s == BaseSlot::Ring).count();
        let distinct: BTreeSet<BaseSlot> = slots.iter().copied().collect();
        if !(2..=6).contains(&slots.len()) || slots.len() - distinct.len() > usize::from(rings == 2)
        {
            cx.err(
                Kind::ItemSet,
                i,
                &set.key,
                "a set has 2..=6 pieces that can be worn together",
            );
        }
        let mut last = 1;
        let rising = set.bonuses.iter().all(|b| {
            let ok = b.pieces > last && usize::from(b.pieces) <= slots.len();
            last = b.pieces;
            ok && !b.effects.is_empty()
        });
        if set.bonuses.is_empty() || !rising {
            cx.err(
                Kind::ItemSet,
                i,
                &set.key,
                "bonuses rise from 2 pieces up to the set's size, each with an effect",
            );
        }
    }
}

fn gems(cx: &mut Ctx) {
    let db = cx.db;
    for (i, g) in db.gems.rows().iter().enumerate() {
        if !(1..=5).contains(&g.grade) {
            cx.err(Kind::Gem, i, &g.key, "grade must be 1..=5");
        }
        if let Some(next_id) = g.next {
            if let Some(next) = db.gems.get(next_id.index())
                && (next.grade != g.grade + 1 || next.kind != g.kind)
            {
                cx.err(
                    Kind::Gem,
                    i,
                    &g.key,
                    "next gem must be grade + 1 of the same kind",
                );
            }
        } else if g.grade < 5 {
            cx.err(Kind::Gem, i, &g.key, "grades 1..=4 must set `next`");
        }
    }
}

fn recipes(cx: &mut Ctx) {
    let db = cx.db;
    for (i, r) in db.recipes.rows().iter().enumerate() {
        if r.ilvl[0] == 0 || r.ilvl[0] > r.ilvl[1] {
            cx.err(
                Kind::Recipe,
                i,
                &r.key,
                "ilvl must be [min, max] with 1 <= min <= max",
            );
        }
        if r.materials.is_empty() {
            cx.err(
                Kind::Recipe,
                i,
                &r.key,
                "recipe must require at least one material",
            );
        }
        if r.min_rep > 0 && r.house.is_none() {
            cx.err(Kind::Recipe, i, &r.key, "min_rep requires `house`");
        }
    }
}

/// The look word holds 8-bit ids and 3-bit shapes (`items::pack_look`); every house cosmetic
/// is a cloak, and each shape is one the renderer draws.
fn looks(cx: &mut Ctx) {
    let db = cx.db;
    if db.looks.len() > MAX_LOOKS {
        cx.errs.push(format!(
            "content/looks: {} rows, the look word holds {MAX_LOOKS}",
            db.looks.len()
        ));
    }
    let mut house_cloaks = [0u8; HOUSES];
    for (i, l) in db.looks.rows().iter().enumerate() {
        let range = match l.kind {
            LookKind::Tunic | LookKind::Hair => 0..=0,
            LookKind::Face => 0..=FACE_SHAPE_MAX,
            LookKind::HairStyle => 0..=HAIR_STYLE_MAX,
            LookKind::Cloak => 1..=CLOAK_SHAPE_MAX,
        };
        if !range.contains(&l.shape) {
            cx.err(
                Kind::Look,
                i,
                &l.key,
                format!("shape is {}..={}", range.start(), range.end()),
            );
        }
        let Some(house) = l.house else { continue };
        if l.kind != LookKind::Cloak {
            cx.err(Kind::Look, i, &l.key, "a house cosmetic is a cloak");
        } else if let Some(n) = house_cloaks.get_mut(house.index()) {
            *n += 1;
            if *n > 1 {
                cx.err(Kind::Look, i, &l.key, "a house has one cloak");
            }
        }
    }
}

/// The sizes the sim keeps fixed arrays for.
fn limits(cx: &mut Ctx) {
    let db = cx.db;
    let caps = [
        ("quests", db.quests.len(), MAX_QUESTS),
        ("flags", db.flags.len(), MAX_FLAGS),
        ("counters", db.counters.len(), MAX_COUNTERS),
        ("titles", db.titles.len(), MAX_TITLES),
    ];
    for (name, n, cap) in caps {
        if n > cap {
            cx.errs
                .push(format!("content/{name}: {n} rows, the sim holds {cap}"));
        }
    }
    let mut per_zone: BTreeMap<usize, usize> = BTreeMap::new();
    for e in db.events.rows() {
        for p in e.places() {
            *per_zone.entry(p.zone.index()).or_default() += 1;
        }
    }
    for (z, n) in per_zone {
        if n > MAX_ZONE_EVENTS {
            let key = db.zones.get(z).map_or("?", |r| r.key.as_str()).to_owned();
            cx.errs.push(format!(
                "content/events: zone `{key}` has {n} events, the sim runs {MAX_ZONE_EVENTS}"
            ));
        }
    }
    let mut placed = BTreeMap::new();
    for (i, z) in db.zones.rows().iter().enumerate() {
        if let Some(at) = z.at
            && let Some(prev) = placed.insert(at, i)
        {
            let other = db.zones.rows()[prev].key.clone();
            cx.err(
                Kind::Zone,
                i,
                &z.key,
                format!("shares `at` {at:?} with `{other}`"),
            );
        }
    }
    let mut jail = None;
    for (i, z) in db.zones.rows().iter().enumerate() {
        if !z.jail {
            continue;
        }
        if z.at.is_some() {
            cx.err(
                Kind::Zone,
                i,
                &z.key,
                "a jail is not an overworld zone: no `at`",
            );
        }
        if let Some(prev) = jail.replace(i) {
            let other = db.zones.rows()[prev].key.clone();
            cx.err(
                Kind::Zone,
                i,
                &z.key,
                format!("a second jail after `{other}`"),
            );
        }
    }
    for (i, c) in db.counters.rows().iter().enumerate() {
        if c.max == 0 {
            cx.err(Kind::Counter, i, &c.key, "max is at least 1");
        }
    }
}

/// `chance` is 1..=100 % and `per_counter` scales an amount (xp, xp_pct, gold, an item).
fn rewards(cx: &mut Ctx) {
    fn bad(r: &Reward) -> Option<&'static str> {
        match r {
            Reward::Chance { pct, reward } => {
                if *pct == 0 || *pct > 100 {
                    Some("a `chance` is 1..=100")
                } else {
                    bad(reward)
                }
            }
            Reward::PerCounter { reward, .. } => match reward.as_ref() {
                Reward::Xp(_) | Reward::XpPct(_) | Reward::Gold(_) | Reward::Item { .. } => None,
                _ => Some("`per_counter` scales xp, xp_pct, gold or an item"),
            },
            Reward::Choose(list) => list.iter().find_map(bad),
            _ => None,
        }
    }
    let db = cx.db;
    for (qi, q) in db.quests.rows().iter().enumerate() {
        if let Some(m) = q.rewards.iter().find_map(bad) {
            cx.err(Kind::Quest, qi, &q.key, m);
        }
    }
    for (i, e) in db.events.rows().iter().enumerate() {
        if let Some(m) = e.tiers.iter().flat_map(|t| &t.rewards).find_map(bad) {
            cx.err(Kind::Event, i, &e.key, m);
        }
    }
}

/// `YYYY-MM-DDTHH:MM:SSZ` with a real month, day and time: such strings sort as their times.
fn utc_time(t: &str) -> bool {
    let b = t.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Option<u32> {
        t.get(r)
            .filter(|d| d.bytes().all(|c| c.is_ascii_digit()))?
            .parse()
            .ok()
    };
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return false;
    }
    matches!(
        (num(0..4), num(5..7), num(8..10), num(11..13), num(14..16), num(17..19)),
        (Some(y), Some(m), Some(d), Some(h), Some(mi), Some(s))
            if (2000..=2999).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d)
                && h < 24 && mi < 60 && s < 60
    )
}

/// Notebooks (issue #195): at most `MAX_NOTEBOOKS`, each with 3..=8 unique page keys, its own
/// title (two notebooks never share one) and drop chances in 0..=1.
fn notebooks(cx: &mut Ctx) {
    use rb_sim_content::world::{MAX_NOTEBOOKS, NOTEBOOK_PAGES_MAX, NOTEBOOK_PAGES_MIN};
    let db = cx.db;
    if db.notebooks.len() > MAX_NOTEBOOKS {
        cx.errs.push(format!(
            "content/notebooks.json: at most {MAX_NOTEBOOKS} notebooks"
        ));
    }
    let mut titles = BTreeSet::new();
    for (i, nb) in db.notebooks.rows().iter().enumerate() {
        if !(NOTEBOOK_PAGES_MIN..=NOTEBOOK_PAGES_MAX).contains(&nb.pages.len()) {
            cx.err(
                Kind::Notebook,
                i,
                &nb.key,
                format!("{NOTEBOOK_PAGES_MIN}..={NOTEBOOK_PAGES_MAX} pages"),
            );
        }
        let mut pages = BTreeSet::new();
        for p in &nb.pages {
            let key_ok = p.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !key_ok || !pages.insert(p.as_str()) {
                cx.err(
                    Kind::Notebook,
                    i,
                    &nb.key,
                    format!("page `{p}`: a unique key"),
                );
            }
        }
        if !titles.insert(nb.title.index()) {
            cx.err(
                Kind::Notebook,
                i,
                &nb.key,
                "another notebook gives this title",
            );
        }
        if [nb.elite, nb.chest]
            .iter()
            .any(|c| !(c.is_finite() && (0.0..=1.0).contains(c)))
        {
            cx.err(Kind::Notebook, i, &nb.key, "`elite` and `chest` are 0..=1");
        }
    }
}

/// Achievements (`content/achievements.json`, mmo.md §12.8): at most `MAX_ACHIEVEMENTS`, each
/// with a positive target, at least one reward (title or gold <= `ACHIEVEMENT_GOLD_MAX`), and no
/// two achievements sharing a title.
fn achievements(cx: &mut Ctx) {
    use rb_sim_content::world::{
        ACHIEVEMENT_GOLD_MAX, AchievementGoalKind, MAX_ACHIEVEMENTS, MAX_BOOK_CHAPTERS,
        MAX_BOOK_MONSTERS, MAX_BOOK_UNIQUES,
    };
    let db = cx.db;
    for (table, rows, most) in [
        ("monsters", db.monsters.len(), MAX_BOOK_MONSTERS),
        ("uniques", db.uniques.len(), MAX_BOOK_UNIQUES),
        ("chapters", db.chapters.len(), MAX_BOOK_CHAPTERS),
    ] {
        if rows > most {
            cx.errs.push(format!(
                "content/{table}: the collection book tracks at most {most} rows"
            ));
        }
    }
    if db.achievements.len() > MAX_ACHIEVEMENTS {
        cx.errs.push(format!(
            "content/achievements.json: at most {MAX_ACHIEVEMENTS} achievements"
        ));
    }
    let mut titles = BTreeSet::new();
    for (i, a) in db.achievements.rows().iter().enumerate() {
        let target = a.goal.target();
        if target == 0 {
            cx.err(Kind::Achievement, i, &a.key, "goal target must be > 0");
        }
        if a.goal.kind == AchievementGoalKind::Level && target > 99 {
            cx.err(Kind::Achievement, i, &a.key, "level target must be <= 99");
        }
        if a.goal.kind == AchievementGoalKind::UpgradeLevel && target > 15 {
            cx.err(
                Kind::Achievement,
                i,
                &a.key,
                "upgrade_level target must be <= 15",
            );
        }
        if a.title.is_none() && a.gold == 0 {
            cx.err(
                Kind::Achievement,
                i,
                &a.key,
                "achievement needs a title or gold reward",
            );
        }
        if a.gold > ACHIEVEMENT_GOLD_MAX {
            cx.err(
                Kind::Achievement,
                i,
                &a.key,
                format!("gold reward exceeds {ACHIEVEMENT_GOLD_MAX}"),
            );
        }
        if let Some(t) = a.title
            && !titles.insert(t.index())
        {
            cx.err(
                Kind::Achievement,
                i,
                &a.key,
                "another achievement gives this title",
            );
        }
    }
}

/// Seasons (§14.5, P26): numbered 1, 2, … in row order, in time order without overlap, goals
/// unique and rewarded, ladder rewards one per board.
fn seasons(cx: &mut Ctx) {
    let db = cx.db;
    let mut last_end: Option<&str> = None;
    for (i, s) in db.seasons.rows().iter().enumerate() {
        if usize::from(s.number) != i + 1 {
            cx.err(
                Kind::Season,
                i,
                &s.key,
                "`number` is the row's position plus one",
            );
        }
        if !utc_time(&s.starts) || !utc_time(&s.ends) {
            cx.err(
                Kind::Season,
                i,
                &s.key,
                "`starts` and `ends` are YYYY-MM-DDTHH:MM:SSZ",
            );
        } else if s.starts >= s.ends {
            cx.err(Kind::Season, i, &s.key, "`starts` is before `ends`");
        } else if last_end.is_some_and(|e| s.starts.as_str() < e) {
            cx.err(Kind::Season, i, &s.key, "seasons overlap");
        }
        last_end = Some(&s.ends);
        if s.journey.len() > SEASON_GOALS_MAX {
            cx.err(
                Kind::Season,
                i,
                &s.key,
                format!("at most {SEASON_GOALS_MAX} journey goals"),
            );
        }
        let mut goals = BTreeSet::new();
        for g in &s.journey {
            let key_ok = g.id.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && g.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !key_ok || !goals.insert(g.id.as_str()) {
                cx.err(
                    Kind::Season,
                    i,
                    &s.key,
                    format!("journey goal `{}`: a unique key", g.id),
                );
            }
            if g.gold == 0 && g.title.is_none() {
                cx.err(
                    Kind::Season,
                    i,
                    &s.key,
                    format!("journey goal `{}` has no reward", g.id),
                );
            }
        }
        let mut boards = BTreeSet::new();
        for l in &s.ladder {
            if !boards.insert(format!("{:?}", l.board)) {
                cx.err(Kind::Season, i, &s.key, "one ladder reward per board");
            }
            if let Some(item) = l.item
                && !db
                    .item_bases
                    .get(item.index())
                    .is_some_and(|b| b.kind == ItemKind::Mount)
            {
                cx.err(Kind::Season, i, &s.key, "a ladder `item` is a mount base");
            }
            if !(1..=LADDER_REWARD_TOP_MAX).contains(&l.top) {
                cx.err(
                    Kind::Season,
                    i,
                    &s.key,
                    format!("ladder `top` is 1..={LADDER_REWARD_TOP_MAX}"),
                );
            }
        }
    }
}

fn register(cx: &mut Ctx) {
    let db = cx.db;
    let r = &db.register;
    let mut err = |msg: String| cx.errs.push(format!("content/register.json: {msg}"));
    if r.active_seconds == 0 || r.active_seconds > 3600 {
        err("`active_seconds` must be in 1..=3600".into());
    }
    if r.grace_seconds == 0 || r.grace_seconds > 300 {
        err("`grace_seconds` must be in 1..=300".into());
    }
    let check_counter = |id: Option<rb_sim_content::ids::CounterId>,
                         field: &str,
                         reset: CounterReset,
                         min_max: u16,
                         errs: &mut Vec<String>| {
        let Some(c) = id.and_then(|id| db.counters.get(id.index())) else {
            errs.push(format!("content/register.json: `{field}` is not a counter"));
            return;
        };
        if c.scope != FlagScope::Character {
            errs.push(format!(
                "content/register.json: `{field}` counter `{}` must have character scope",
                c.key
            ));
        }
        if c.reset != reset {
            errs.push(format!(
                "content/register.json: `{field}` counter `{}` has wrong reset",
                c.key
            ));
        }
        if c.max < min_max {
            errs.push(format!(
                "content/register.json: `{field}` counter `{}` max {} < {min_max}",
                c.key, c.max
            ));
        }
    };
    check_counter(
        r.present_counter,
        "present_counter",
        CounterReset::Daily,
        1,
        &mut cx.errs,
    );
    check_counter(
        r.box_counter,
        "box_counter",
        CounterReset::Never,
        REGISTER_BOXES as u16,
        &mut cx.errs,
    );
    check_counter(
        r.active_counter,
        "active_counter",
        CounterReset::Daily,
        r.active_seconds.max(1),
        &mut cx.errs,
    );
    let check_sheet = |name: &str, boxes: &[RegisterBox], errs: &mut Vec<String>| {
        if boxes.len() != REGISTER_BOXES {
            errs.push(format!(
                "content/register.json: `{name}` must have {REGISTER_BOXES} boxes, found {}",
                boxes.len()
            ));
        }
        for (i, b) in boxes.iter().enumerate() {
            let day = i + 1;
            if b.rewards.is_empty() {
                errs.push(format!(
                    "content/register.json: `{name}` box {day} has no rewards"
                ));
            }
            for rw in &b.rewards {
                match rw {
                    RegisterReward::Gold { amount, .. } => {
                        if *amount == 0 {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: gold amount must be > 0"
                            ));
                        }
                    }
                    RegisterReward::Material {
                        count,
                        at_level,
                        high_material,
                        high_count,
                        ..
                    } => {
                        if *count == 0 {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: material count must be > 0"
                            ));
                        }
                        let any_high =
                            at_level.is_some() || high_material.is_some() || high_count.is_some();
                        let all_high =
                            at_level.is_some() && high_material.is_some() && high_count.is_some();
                        if any_high && !all_high {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: `at_level`, `high_material`, and `high_count` must all be set together"
                            ));
                        }
                        if high_count == &Some(0) {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: `high_count` must be > 0"
                            ));
                        }
                    }
                    RegisterReward::Gem { grade, count } => {
                        if *count == 0 {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: gem count must be > 0"
                            ));
                        }
                        if !db.gems.rows().iter().any(|g| g.grade == *grade) {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: no gem of grade {grade}"
                            ));
                        }
                    }
                    RegisterReward::Roll { .. }
                    | RegisterReward::Boon(_)
                    | RegisterReward::Title(_) => {}
                }
            }
        }
    };
    check_sheet("first_sheet", &r.first_sheet, &mut cx.errs);
    check_sheet("repeat_sheet", &r.repeat_sheet, &mut cx.errs);
    if let Some(last) = r.first_sheet.last()
        && !last
            .rewards
            .iter()
            .any(|rw| matches!(rw, RegisterReward::Title(_)))
    {
        cx.errs
            .push("content/register.json: `first_sheet` box 28 must grant a title".into());
    }
}

#[cfg(test)]
mod golden_hour_tests {
    use std::path::Path;

    use rb_sim_content::events::{GoldenHourBoss, Schedule};
    use rb_sim_content::ids::EventId;

    use crate::{load, validate};

    fn load_content() -> load::Loaded {
        let root = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content"
        ));
        load::load(root).expect("shipped content loads")
    }

    fn gh_errors(loaded: &load::Loaded) -> Vec<String> {
        validate::validate(loaded)
            .err()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.starts_with("content/golden_hour.json:"))
            .collect()
    }

    #[test]
    fn golden_hour_validation_accepts_shipped_and_refuses_bad_rows() {
        let base = load_content();
        assert!(
            gh_errors(&base).is_empty(),
            "shipped golden_hour.json must be valid: {:?}",
            gh_errors(&base)
        );

        // Bad multiplier (<= 1.0 or > 5.0 or NaN)
        for bad_mul in [0.0, 1.0, -1.5, 6.0, f32::NAN] {
            let mut l = load_content();
            l.db.golden_hour.xp_mul = bad_mul;
            assert!(
                !gh_errors(&l).is_empty(),
                "expected xp_mul={bad_mul} to be refused"
            );
        }

        // Bad duration (< 60 or >= 86400)
        for bad_dur in [30, 86_400] {
            let mut l = load_content();
            l.db.golden_hour.duration_s = bad_dur;
            assert!(
                !gh_errors(&l).is_empty(),
                "expected duration_s={bad_dur} to be refused"
            );
        }

        // Bad schedule (at >= 1440 or non-Daily)
        let mut l = load_content();
        l.db.golden_hour.schedule = Schedule::Daily { at: 1440 };
        assert!(!gh_errors(&l).is_empty(), "at=1440 must be refused");

        let mut l = load_content();
        l.db.golden_hour.schedule = Schedule::Every {
            minutes: 60,
            offset: 0,
        };
        assert!(
            !gh_errors(&l).is_empty(),
            "non-daily schedule must be refused"
        );

        // Boss outside the golden hour window
        let mut l = load_content();
        l.db.golden_hour.bosses[0].schedule = Schedule::Daily { at: 900 };
        assert!(
            !gh_errors(&l).is_empty(),
            "boss outside golden hour window must be refused"
        );

        // Duplicate boss minute
        let mut l = load_content();
        l.db.golden_hour.bosses[1].schedule = l.db.golden_hour.bosses[0].schedule;
        assert!(
            !gh_errors(&l).is_empty(),
            "duplicate boss schedule must be refused"
        );

        // Safe-PK event refused
        let mut l = load_content();
        let safe_ev =
            l.db.events
                .find("grandmother_blot_event")
                .expect("grandmother_blot_event");
        l.db.golden_hour.bosses = vec![GoldenHourBoss {
            event: EventId(safe_ev as u16),
            schedule: Schedule::Daily { at: 795 },
        }];
        assert!(
            !gh_errors(&l).is_empty(),
            "safe-PK boss event must be refused"
        );
    }

    #[test]
    fn season_ladder_item_must_be_a_mount_base() {
        let base = load_content();
        assert!(
            validate::validate(&base).is_ok(),
            "shipped seasons.json with quillwing must validate"
        );
        let mut bad = load_content();
        let sword =
            rb_sim_content::ids::ItemBaseId(bad.db.item_bases.find("sword").expect("sword") as u16);
        let mut rows = bad.db.seasons.rows().to_vec();
        rows[0].ladder[0].item = Some(sword);
        bad.db.seasons = rb_sim_content::Table::new(rows);
        let errs = validate::validate(&bad).err().unwrap_or_default();
        assert!(
            errs.iter()
                .any(|e| e.contains("a ladder `item` is a mount base")),
            "non-mount ladder item must be refused: {errs:?}"
        );
    }

    #[test]
    fn achievements_validation_refuses_bad_rows() {
        use rb_sim_content::Table;
        use rb_sim_content::world::{
            ACHIEVEMENT_GOLD_MAX, AchievementDef, AchievementGoal, AchievementGoalKind,
        };

        let ach_errors = |l: &load::Loaded| -> Vec<String> {
            validate::validate(l)
                .err()
                .unwrap_or_default()
                .into_iter()
                .filter(|e| e.contains("achievement"))
                .collect()
        };

        let with_row = |row: AchievementDef| -> crate::load::Loaded {
            let mut l = load_content();
            let mut rows = l.db.achievements.rows().to_vec();
            rows.push(row);
            l.db.achievements = Table::new(rows);
            l
        };

        let l = load_content();
        assert!(ach_errors(&l).is_empty(), "shipped achievements are valid");

        // Zero target refused.
        let l = with_row(AchievementDef {
            key: "bad_zero".to_owned(),
            goal: AchievementGoal {
                kind: AchievementGoalKind::Level,
                target: 0,
            },
            title: None,
            gold: 100,
        });
        assert!(!ach_errors(&l).is_empty(), "target=0 must be refused");

        // No reward refused.
        let l = with_row(AchievementDef {
            key: "bad_unrewarded".to_owned(),
            goal: AchievementGoal {
                kind: AchievementGoalKind::Level,
                target: 5,
            },
            title: None,
            gold: 0,
        });
        assert!(!ach_errors(&l).is_empty(), "no reward must be refused");

        // Excessive gold refused.
        let l = with_row(AchievementDef {
            key: "bad_gold".to_owned(),
            goal: AchievementGoal {
                kind: AchievementGoalKind::Level,
                target: 5,
            },
            title: None,
            gold: ACHIEVEMENT_GOLD_MAX + 1,
        });
        assert!(!ach_errors(&l).is_empty(), "excess gold must be refused");
    }
}
