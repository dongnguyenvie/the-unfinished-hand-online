//! The checks of mmo.md §12.7 that the types cannot express. References to other rows were
//! resolved while loading (an unknown key fails there); this checks the shape of the graph.

mod companions;
mod events;
mod items;
mod monsters;
mod quests;
mod skills;
mod world;

use std::collections::{BTreeMap, BTreeSet};

use rb_sim_content::ContentDb;
use rb_sim_content::ids::Kind;
use rb_sim_content::quests::{MAX_COUNTERS, MAX_FLAGS, MAX_QUESTS, MAX_TITLES, MAX_ZONE_EVENTS};

use crate::load::Loaded;
use crate::text;

pub(super) struct Ctx<'a> {
    pub(super) db: &'a ContentDb,
    pub(super) loaded: &'a Loaded,
    pub(super) errs: Vec<String>,
}

impl Ctx<'_> {
    pub(super) fn err(&mut self, kind: Kind, index: usize, key: &str, msg: impl AsRef<str>) {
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
    skills::classes(&mut cx);
    skills::branches(&mut cx);
    skills::progression(&mut cx);
    world::spot_rules(&mut cx);
    world::spots(&mut cx);
    world::vendors(&mut cx);
    skills::mastery(&mut cx);
    companions::pets(&mut cx);
    companions::companions(&mut cx);
    companions::actions(&mut cx);
    quests::quests(&mut cx);
    quests::prerequisites(&mut cx);
    quests::dialogues(&mut cx);
    world::cues(&mut cx);
    world::allies(&mut cx);
    events::events(&mut cx);
    world::wars(&mut cx);
    monsters::monsters(&mut cx);
    monsters::endgame(&mut cx);
    monsters::rifts(&mut cx);
    monsters::nemesis(&mut cx);
    monsters::scrapers(&mut cx);
    events::ink_flood(&mut cx);
    events::golden_hour(&mut cx);
    skills::player_riders(&mut cx);
    skills::branch_mechanics(&mut cx);
    skills::tethers(&mut cx);
    world::world_state(&mut cx);
    world::duel_grounds(&mut cx);
    events::bounties(&mut cx);
    events::puzzles(&mut cx);
    events::daily_pools(&mut cx);
    items::item_rules(&mut cx);
    items::looks(&mut cx);
    items::item_variety(&mut cx);
    items::gems(&mut cx);
    items::recipes(&mut cx);
    limits(&mut cx);
    items::rewards(&mut cx);
    events::seasons(&mut cx);
    items::notebooks(&mut cx);
    events::register(&mut cx);
    items::achievements(&mut cx);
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
