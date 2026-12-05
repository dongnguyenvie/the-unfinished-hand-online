//! `content-story.ts`: what the quest, dialogue and skill tree panels of the web client need next
//! to the ids (`content-ids.ts`). Rows are in id order. No prose: the client's text bundle has it,
//! by the keys these rows name.

use std::collections::BTreeMap;

use rb_sim_content::ContentDb;
use rb_sim_content::combat::{Effect, ResourceRule};
use rb_sim_content::events::{RegisterBox, RegisterReward};
use rb_sim_content::ids::{ClassId, QuestId};
use rb_sim_content::quests::{
    Action, Condition, Giver, ItemRef, KillTarget, Objective, ObjectiveDef, QuestDef, Repeat,
    Reward, SpawnAt,
};
use rb_sim_content::tree::{ExclusiveGroup, NodeSource, START_POINTS, class_tree};
use rb_sim_content::world::{AreaKind, AreaShape, CueFocus, SpawnWho};
use serde::Serialize;
use serde_json::{Value, json};

/// The types of the tables below.
const TYPES: &str = "\
export interface StoryObjective {
  kind: string;
  /** The content table of `target`: `monster`, `material`, `skill_tag`, … ('' for none). */
  table: string;
  target: string;
  /** The NPC of a talk, deliver or escort objective, else -1. */
  npc: number;
  /** The area the quest stood that NPC up in, else -1 (they are at home). */
  spawn: number;
  area: number;
  /** Where to look when `area` is -1 and the count is not tied to a place: the area the stage
   * spawns the foes in, else -1. */
  near: number;
  /** The monsters it is about: a kill's target or tag, or the ones that drop a collected or
   * delivered material, nearest first (empty for others). */
  foes: readonly number[];
  count: number;
  /** `ObjectKind` index of an interact objective, else -1. */
  object: number;
  puzzle: number;
  map: boolean;
  /** A `kill_player` that counts only players of another house. */
  enemyHouse: boolean;
}
export interface StoryStage {
  /** The stage id: its optional hint is `quest.<quest>.hint.<id>` (content/README.md). */
  id: string;
  mode: string;
  /** Cue ids played when the stage starts. */
  cues: readonly number[];
  objectives: readonly StoryObjective[];
}
export interface StoryReward {
  kind: string;
  /** xp, gold, points, a share (`xp_pct`: 0..1) or a count. */
  n: number;
  table: string;
  target: string;
  /** Rarity and slot group of a `roll`. */
  rarity: string;
  slot: string;
  /** Percent chance of a `chance` reward, else 100. */
  chance: number;
  choose: readonly StoryReward[];
}
export interface StoryRegisterReward {
  kind: 'gold' | 'material' | 'gem' | 'roll' | 'boon' | 'title';
  /** Gold amount, material/gem count, or 1. */
  n: number;
  /** True when gold scales with the character's level band (1..=5). */
  scaleBand?: boolean;
  /** Content key of the material, boon, or title. */
  target?: string;
  /** Optional higher-level material substitute (`atLevel` and above). */
  atLevel?: number;
  highTarget?: string;
  highN?: number;
  /** Gem grade (1 = Grain, 2 = Chip, …). */
  grade?: number;
  /** Rarity and slot group of a `roll`. */
  rarity?: string;
  slot?: string;
}
export interface StoryRegisterBox {
  rewards: readonly StoryRegisterReward[];
}
export interface StoryRegister {
  activeSeconds: number;
  firstSheet: readonly StoryRegisterBox[];
  repeatSheet: readonly StoryRegisterBox[];
}
export interface StoryQuest {
  kind: string;
  /** The bounty template kind (`cull`, `gather`, `elder`, `scout`, `delve`), else ''. */
  bounty: string;
  level: number;
  /** Chapter id or -1. */
  chapter: number;
  giver: string;
  /** The giving NPC or area, else -1. */
  giverNpc: number;
  giverArea: number;
  /** The level its `requires` asks for (1: none), and the world hours `[from, to)` (empty: any). */
  levelReq: number;
  hours: readonly number[];
  /** The NPC it is handed in to, else -1 (done where the last stage ends). */
  turnIn: number;
  repeat: string;
  /** Class id it is for, else -1. */
  classId: number;
  /** A dialogue or quest action offers it: the giver's conversation leads to it. */
  offered: boolean;
  stages: readonly StoryStage[];
  rewards: readonly StoryReward[];
}
export interface StoryChoice {
  text: string;
  /** The quest the choice offers, else -1. */
  offer: number;
}
export interface StoryNode {
  /** The speaking NPC, -1 for the hero. */
  speaker: number;
  text: string;
  choices: readonly StoryChoice[];
}
export interface StoryNpc {
  area: number;
  /** Offset `[x, z]` from the area's centre. */
  at: readonly number[];
  look: string;
  dialogue: number;
  /** Fights beside the hero: not someone to walk up and talk to. */
  ally: boolean;
}
export interface StoryBeat {
  text: string;
  /** The speaking NPC, -1 for narration. */
  speaker: number;
  /** Where the camera looks: an NPC, else an area, else the hero (both -1). */
  npc: number;
  area: number;
  secs: number;
}
export interface StoryArea {
  zone: number;
  /** World coordinates of the centre, and the radius; `placed` false: the generator places it. */
  placed: boolean;
  x: number;
  z: number;
  r: number;
  /** Compass point from the zone's town (`n`, `ne`, … `nw`; north is -z), '' in or by the town. */
  dir: string;
}
export interface StoryPuzzle {
  area: number;
  /** `[ObjectKind index, dx, dz]` from the area's centre. */
  elements: readonly (readonly [number, number, number])[];
}
export interface StoryTreeNode {
  kind: 'skill' | 'enhance' | 'upgrade' | 'passive' | 'key';
  /** The skill, passive or key passive row. */
  id: number;
  branch: number;
  /** Index into CLUSTERS. */
  cluster: number;
  max: number;
  /** Node index that must have a rank first, else -1. */
  requires: number;
  /** Nodes of one group exclude each other, -1 none. */
  group: number;
  /** The class branch it belongs to (`BRANCHES` row), -1: the class's trunk. */
  owner: number;
}
/** A class branch (`content/branches.json`): its class row, its basic attack and the skill open with it before the
 *  choice (skill rows). `resource` is set when the branch has its own resource rules: the bar's line and the overflow
 *  status, as in `CLASS_RESOURCE`, and what the HUD works out from them: the share of life a cast burns while
 *  overflowing and its growth a cast, the share of life a held overflow ends at (0: it is not held), and the damage a
 *  vented point adds to the next cast of another element, up to `ventMax`. */
export interface StoryBranch {
  cls: number;
  basic: number;
  first: number;
  resource: {
    mark: number;
    overflow: number;
    burn: number;
    burnStep: number;
    holdAt: number;
    ventPer: number;
    ventMax: number;
  } | null;
}
/** When branches open, and how many skills of the second one the bar holds. */
export interface StoryBranchRules {
  choose: number;
  ultimate: number;
  key: number;
  secondSlots: number;
}
/** A passive's stat effect for one rank (`value` a fraction below 1, else a flat number). */
export interface StoryStatEffect {
  stat: string;
  value: number;
  more: boolean;
}

/** One effect of a skill's enhancement or upgrade, for the tree's before/after lines. */
export type StorySkillChange =
  | { kind: 'param'; key: string; op: 'add' | 'mul' | 'set'; value: number }
  | { kind: 'stat'; stat: string; value: number; more: boolean }
  | { kind: 'trigger'; on: string };

export interface StorySkill {
  enhance: readonly StorySkillChange[];
  upgrades: readonly (readonly StorySkillChange[])[];
  category: string;
  element: string;
  icon: string;
  params: Readonly<Record<string, number>>;
  /** The companion a `summon` skill sketches (`PET_KEYS` row), -1: none. */
  pet: number;
}
";

fn name<T: Serialize>(v: &T) -> String {
    match serde_json::to_value(v) {
        Ok(Value::String(s)) => s,
        _ => String::new(),
    }
}

fn index_of<T: PartialEq>(all: &[T], v: &T) -> i64 {
    all.iter().position(|x| x == v).map_or(-1, |i| i as i64)
}

fn item(db: &ContentDb, r: ItemRef) -> (&'static str, String) {
    let key = |k: Option<&String>| k.cloned().unwrap_or_default();
    match r {
        ItemRef::Base(b) => (
            "item_base",
            key(db.item_bases.get(b.index()).map(|d| &d.key)),
        ),
        ItemRef::Material(m) => ("material", key(db.materials.get(m.index()).map(|d| &d.key))),
        ItemRef::Unique(u) => ("unique", key(db.uniques.get(u.index()).map(|d| &d.key))),
    }
}

/// Where each NPC the quest has spawned stands, by NPC id.
type Stood = BTreeMap<u16, u16>;

/// Notes the NPCs `actions` stand up in an area.
fn stand(db: &ContentDb, actions: &[Action], stood: &mut Stood) {
    for a in actions {
        let Action::Spawn {
            group,
            at: SpawnAt::Area(area),
            ..
        } = a
        else {
            continue;
        };
        for m in db
            .spawn_groups
            .get(group.index())
            .map_or(&[][..], |g| &g.members)
        {
            if let SpawnWho::Npc { npc } = m.who {
                stood.insert(npc.0, area.0);
            }
        }
    }
}

/// The centre of a placed area.
fn centre(db: &ContentDb, area: u16) -> Option<[f32; 2]> {
    match db.areas.get(usize::from(area))?.shape {
        AreaShape::Circle { x, z, .. } => Some([x, z]),
        AreaShape::Rect { x0, z0, x1, z1 } => Some([(x0 + x1) * 0.5, (z0 + z1) * 0.5]),
        _ => None,
    }
}

/// The monsters an objective is about, nearest `place` first: spots or the stage's spawns hold
/// them. A drop source nobody places comes last, the likeliest first.
fn foes(db: &ContentDb, o: &ObjectiveDef, place: Option<u16>, spawned: &[(u16, u16)]) -> Vec<u16> {
    use Objective as O;
    let mut out: Vec<(u16, f32)> = Vec::new();
    let material = |r: &ItemRef| match r {
        ItemRef::Material(m) => Some(*m),
        _ => None,
    };
    for (i, m) in db.monsters.rows().iter().enumerate() {
        let id = i as u16;
        let chance = match &o.kind {
            O::Kill(KillTarget::Monster(t)) => (t.index() == i).then_some(1.0),
            O::Kill(KillTarget::Tag(t)) => m.tags.contains(t).then_some(1.0),
            O::Collect { item, .. } | O::Deliver { item, .. } => material(item)
                .and_then(|want| m.mats.iter().find(|d| d.material == want).map(|d| d.chance)),
            _ => None,
        };
        if let Some(c) = chance {
            out.push((id, c));
        }
    }
    let at = place.and_then(|a| centre(db, a));
    let zone = place
        .and_then(|a| db.areas.get(usize::from(a)))
        .map(|a| a.zone);
    // Distance from the place to the nearest spot or stage spawn that holds the monster.
    let dist = |m: u16| -> f32 {
        let mut best = f32::MAX;
        let mut near = |p: [f32; 2]| {
            let d = at.map_or(0.0, |c| (p[0] - c[0]).hypot(p[1] - c[1]));
            best = best.min(d);
        };
        for s in db.spots.rows() {
            if zone.is_none_or(|z| z == s.zone) && s.pack.iter().any(|p| p.monster.0 == m) {
                near(s.at);
            }
        }
        for (mon, area) in spawned {
            if *mon == m
                && let Some(c) = centre(db, *area)
            {
                near(c);
            }
        }
        best
    };
    let mut keyed: Vec<(f32, f32, u16)> = out.iter().map(|(m, c)| (dist(*m), -c, *m)).collect();
    keyed.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then(a.1.total_cmp(&b.1))
            .then(a.2.cmp(&b.2))
    });
    keyed.into_iter().map(|k| k.2).collect()
}

/// The monsters `actions` spawn, and the area each stands in.
fn spawns(db: &ContentDb, actions: &[Action], out: &mut Vec<(u16, u16)>) {
    for a in actions {
        let Action::Spawn {
            group,
            at: SpawnAt::Area(area),
            ..
        } = a
        else {
            continue;
        };
        for m in db
            .spawn_groups
            .get(group.index())
            .map_or(&[][..], |g| &g.members)
        {
            if let SpawnWho::Monster { monster, .. } = m.who {
                out.push((monster.0, area.0));
            }
        }
    }
}

fn objective(db: &ContentDb, o: &ObjectiveDef, stood: &Stood, spawned: &[(u16, u16)]) -> Value {
    use Objective as O;
    let mut table = "";
    let mut target = String::new();
    let mut npc = -1_i64;
    let mut object = -1_i64;
    let mut puzzle = -1_i64;
    let mut enemy_house = false;
    let monster = |i: usize| db.monsters.get(i).map_or(String::new(), |d| d.key.clone());
    let kind = match &o.kind {
        O::Kill(t) => {
            match t {
                KillTarget::Monster(m) => (table, target) = ("monster", monster(m.index())),
                KillTarget::Tag(t) => {
                    table = "tag";
                    target = db
                        .tags
                        .get(t.index())
                        .map_or(String::new(), |d| d.key.clone());
                }
                KillTarget::Rank(r) => (table, target) = ("rank", name(r)),
            }
            "kill"
        }
        O::KillPlayer { enemy_house: other } => {
            enemy_house = *other;
            "kill_player"
        }
        O::Collect { item: r, .. } => {
            (table, target) = item(db, *r);
            "collect"
        }
        O::Deliver { item: r, npc: n } => {
            (table, target) = item(db, *r);
            npc = i64::from(n.0);
            "deliver"
        }
        O::Talk(n) => {
            npc = i64::from(n.0);
            "talk"
        }
        O::Signal => "signal",
        O::Reach => "reach",
        O::Discover(k) => {
            table = "site_kind";
            target = db
                .site_kinds
                .get(k.index())
                .map_or(String::new(), |d| d.key.clone());
            "discover"
        }
        O::Interact { object: k, .. } => {
            object = index_of(rb_sim_content::quests::ObjectKind::ALL, k);
            "interact"
        }
        O::Puzzle(p) => {
            puzzle = i64::from(p.0);
            "puzzle"
        }
        O::Escort { npc: n, .. } => {
            npc = i64::from(n.0);
            "escort"
        }
        O::Defend { .. } => "defend",
        O::Survive => "survive",
        O::ClearDungeon { .. } => "clear_dungeon",
        O::ClearRift { .. } => "clear_rift",
        O::Craft { .. } => "craft",
        O::ReachLevel { level, mastery } => {
            let what = if *mastery { "mastery" } else { "level" };
            (table, target) = (what, level.to_string());
            "reach_level"
        }
        O::UseSkill { skill, tag } => {
            if let Some(s) = skill {
                table = "skill";
                target = db
                    .skills
                    .get(s.index())
                    .map_or(String::new(), |d| d.key.clone());
            } else if let Some(t) = tag {
                (table, target) = ("skill_tag", name(t));
            }
            "use_skill"
        }
        O::Contribute { event } => {
            table = "event";
            target = db
                .events
                .get(event.index())
                .map_or(String::new(), |d| d.key.clone());
            "contribute"
        }
        O::Reputation { level_ge } => {
            (table, target) = ("reputation", level_ge.to_string());
            "reputation"
        }
        O::Hold => "hold",
        O::Carry { cargo, .. } => {
            (table, target) = item(db, *cargo);
            "carry"
        }
        O::Bounty => "bounty",
        O::QuestsDone { .. } => "quests_done",
    };
    let foes = foes(db, o, o.area.map(|a| a.0), spawned);
    let near = match o.area {
        Some(_) => None,
        None => spawned
            .iter()
            .find(|(m, _)| foes.contains(m))
            .map(|(_, a)| *a),
    };
    json!({
        "kind": kind,
        "table": table,
        "target": target,
        "npc": npc,
        "spawn": u16::try_from(npc)
            .ok()
            .and_then(|n| stood.get(&n))
            .map_or(-1, |a| i64::from(*a)),
        "area": o.area.map_or(-1, |a| i64::from(a.0)),
        "near": near.map_or(-1, i64::from),
        "foes": foes,
        "count": o.count,
        "object": object,
        "puzzle": puzzle,
        "map": o.show_on_map,
        "enemyHouse": enemy_house,
    })
}

fn reward(db: &ContentDb, r: &Reward) -> Value {
    let row = |kind: &str, n: f64, table: &str, target: &str| {
        json!({
            "kind": kind, "n": n, "table": table, "target": target,
            "rarity": "", "slot": "", "chance": 100, "choose": [],
        })
    };
    match r {
        Reward::Xp(n) => row("xp", f64::from(*n), "", ""),
        Reward::XpPct(p) => row("xp_pct", (f64::from(*p) * 1000.0).round() / 1000.0, "", ""),
        Reward::Gold(n) => row("gold", f64::from(*n), "", ""),
        Reward::Item { item: i, count } => {
            let (table, target) = item(db, *i);
            row("item", f64::from(*count), table, &target)
        }
        Reward::Roll {
            rarity,
            slot,
            count,
        } => {
            let mut v = row("roll", f64::from(*count), "", "");
            v["rarity"] = json!(name(rarity));
            v["slot"] = json!(slot.as_ref().map_or(String::new(), name));
            v
        }
        Reward::Flag(_) => row("flag", 0.0, "", ""),
        Reward::Title(t) => {
            let key = db
                .titles
                .get(t.index())
                .map_or(String::new(), |d| d.key.clone());
            row("title", 0.0, "title", &key)
        }
        Reward::FactionRep(n) => row("faction_rep", f64::from(*n), "", ""),
        Reward::PkPoints(n) => row("pk_points", f64::from(*n), "", ""),
        Reward::Boon(b) => {
            let key = db
                .boons
                .get(b.index())
                .map_or(String::new(), |d| d.key.clone());
            row("boon", 0.0, "boon", &key)
        }
        Reward::Choose(list) => {
            let mut v = row("choose", 0.0, "", "");
            v["choose"] = list.iter().map(|r| reward(db, r)).collect();
            v
        }
        Reward::Chance { pct, reward: r } => {
            let mut v = reward(db, r);
            v["chance"] = json!(pct);
            v
        }
        Reward::PerCounter { reward: r, .. } => reward(db, r),
    }
}

fn class_of(c: &Condition) -> Option<ClassId> {
    match c {
        Condition::ClassIs(id) => Some(*id),
        Condition::All(all) => all.iter().find_map(class_of),
        _ => None,
    }
}

fn level_of(c: &Condition) -> u8 {
    match c {
        Condition::LevelGe(n) => *n,
        Condition::All(all) => all.iter().map(level_of).max().unwrap_or(1),
        _ => 1,
    }
}

fn hours_of(c: &Condition) -> Option<[u8; 2]> {
    match c {
        Condition::WorldHourIn(h) => Some(*h),
        Condition::All(all) => all.iter().find_map(hours_of),
        _ => None,
    }
}

/// The quests some dialogue choice, dialogue node or stage action offers.
fn offered(db: &ContentDb) -> Vec<bool> {
    let mut out = vec![false; db.quests.len()];
    let mut mark = |actions: &[Action]| {
        for a in actions {
            if let Action::OfferQuest(q) = a
                && let Some(o) = out.get_mut(q.index())
            {
                *o = true;
            }
        }
    };
    for d in db.dialogues.rows() {
        for n in &d.nodes {
            mark(&n.actions);
            for c in &n.choices {
                mark(&c.actions);
            }
        }
    }
    for q in db.quests.rows() {
        for s in &q.stages {
            mark(&s.on_enter);
            mark(&s.on_complete);
        }
    }
    out
}

fn quest(db: &ContentDb, q: &QuestDef, offered: bool) -> Value {
    let (giver, giver_npc, giver_area) = match &q.giver {
        Giver::Npc(n) => ("npc", i64::from(n.0), -1),
        Giver::Board(_) => ("board", -1, -1),
        Giver::Auto(_) => ("auto", -1, -1),
        Giver::Area(a) => ("area", -1, i64::from(a.0)),
        Giver::Item(_) => ("item", -1, -1),
        Giver::Event(_) => ("event", -1, -1),
    };
    let hours = hours_of(&q.requires).map_or(Vec::new(), |h| h.to_vec());
    let repeat = match q.repeat {
        Repeat::Once => "once",
        Repeat::Daily => "daily",
        Repeat::Weekly => "weekly",
        Repeat::Cooldown(_) => "cooldown",
    };
    let mut stood = Stood::new();
    let mut stages = Vec::with_capacity(q.stages.len());
    for st in &q.stages {
        stand(db, &st.on_enter, &mut stood);
        let cues: Vec<u16> = st
            .on_enter
            .iter()
            .filter_map(|a| match a {
                Action::PlayCue(c) => Some(c.0),
                _ => None,
            })
            .collect();
        let mut spawned = Vec::new();
        spawns(db, &st.on_enter, &mut spawned);
        let objectives: Vec<Value> = st
            .objectives
            .iter()
            .map(|o| objective(db, o, &stood, &spawned))
            .collect();
        stages.push(json!({
            "id": st.key,
            "mode": name(&st.mode),
            "cues": cues,
            "objectives": objectives,
        }));
        stand(db, &st.on_complete, &mut stood);
    }
    json!({
        "kind": name(&q.kind),
        "bounty": q
            .bounty
            .and_then(|b| db.bounties.get(b.index()))
            .map_or_else(String::new, |b| name(&b.kind)),
        "level": q.level,
        "chapter": q.chapter.map_or(-1, |c| i64::from(c.0)),
        "giver": giver,
        "giverNpc": giver_npc,
        "giverArea": giver_area,
        "levelReq": level_of(&q.requires),
        "hours": hours,
        "turnIn": q.turn_in.map_or(-1, |n| i64::from(n.0)),
        "repeat": repeat,
        "classId": class_of(&q.requires).map_or(-1, |c| i64::from(c.0)),
        "offered": offered,
        "stages": stages,
        "rewards": q.rewards.iter().map(|r| reward(db, r)).collect::<Vec<_>>(),
    })
}

fn dialogues(db: &ContentDb) -> Value {
    let text = |i: usize| db.texts.get(i).cloned().unwrap_or_default();
    db.dialogues
        .rows()
        .iter()
        .map(|d| {
            d.nodes
                .iter()
                .map(|n| {
                    let speaker = match n.speaker {
                        rb_sim_content::dialogue::Speaker::Npc(id) => i64::from(id.0),
                        rb_sim_content::dialogue::Speaker::Player => -1,
                    };
                    let choices: Vec<Value> = n
                        .choices
                        .iter()
                        .map(|c| {
                            let offer = c.actions.iter().find_map(|a| match a {
                                Action::OfferQuest(QuestId(q)) => Some(i64::from(*q)),
                                _ => None,
                            });
                            json!({ "text": text(c.text.index()), "offer": offer.unwrap_or(-1) })
                        })
                        .collect();
                    json!({ "speaker": speaker, "text": text(n.text.index()), "choices": choices })
                })
                .collect::<Value>()
        })
        .collect()
}

/// The beats of every cue, by cue id (empty for hints, sounds and music).
fn cue_beats(db: &ContentDb) -> Value {
    db.cues
        .rows()
        .iter()
        .map(|c| {
            c.beats
                .iter()
                .map(|b| {
                    let (npc, area) = match b.focus {
                        CueFocus::Hero => (-1, -1),
                        CueFocus::Npc(n) => (i64::from(n.0), -1),
                        CueFocus::Area(a) => (-1, i64::from(a.0)),
                    };
                    json!({
                        "text": db.texts.get(b.text.index()).cloned().unwrap_or_default(),
                        "speaker": b.speaker.map_or(-1, |n| i64::from(n.0)),
                        "npc": npc,
                        "area": area,
                        "secs": b.secs,
                    })
                })
                .collect::<Value>()
        })
        .collect()
}

/// The compass point of `[dx, dz]` (north is -z), '' within `r`.
fn compass(dx: f32, dz: f32, r: f32) -> &'static str {
    if dx.hypot(dz) <= r {
        return "";
    }
    const POINTS: [&str; 8] = ["e", "se", "s", "sw", "w", "nw", "n", "ne"];
    let turn = dz.atan2(dx).rem_euclid(std::f32::consts::TAU) / std::f32::consts::FRAC_PI_4;
    POINTS[(turn.round() as usize) % 8]
}

fn areas(db: &ContentDb) -> Value {
    // Each zone's first placed town: where directions are told from.
    let town = |zone| {
        db.areas.rows().iter().find_map(|a| match a.shape {
            AreaShape::Circle { x, z, r } if a.zone == zone && a.kind == AreaKind::Town => {
                Some((x, z, r))
            }
            _ => None,
        })
    };
    db.areas
        .rows()
        .iter()
        .map(|a| {
            let (placed, x, z, r) = match a.shape {
                AreaShape::Circle { x, z, r } => (true, x, z, r),
                AreaShape::Rect { x0, z0, x1, z1 } => (
                    true,
                    (x0 + x1) * 0.5,
                    (z0 + z1) * 0.5,
                    // The inscribed circle: the client never marks ground the server rejects.
                    (x1 - x0).abs().min((z1 - z0).abs()) * 0.5,
                ),
                _ => (false, 0.0, 0.0, 0.0),
            };
            // In the town or a step outside it: no direction.
            let dir = match town(a.zone) {
                Some((tx, tz, tr)) if placed => compass(x - tx, z - tz, tr * 1.5),
                _ => "",
            };
            json!({ "zone": a.zone.0, "placed": placed, "x": x, "z": z, "r": r, "dir": dir })
        })
        .collect()
}

fn trees(db: &ContentDb) -> Value {
    (0..db.classes.len())
        .map(|class| {
            let mut groups: Vec<ExclusiveGroup> = Vec::new();
            let mut nodes: Vec<Value> = Vec::new();
            class_tree(db, ClassId(class as u16), |row| {
                let (kind, id, branch) = match row.source {
                    NodeSource::Skill(s) => ("skill", s.0, 0),
                    NodeSource::Enhance(s) => ("enhance", s.0, 0),
                    NodeSource::Upgrade { skill, branch } => ("upgrade", skill.0, branch),
                    NodeSource::Passive(p) => ("passive", p.0, 0),
                    NodeSource::Key(k) => ("key", k.0, 0),
                };
                let group = row.exclusive.map_or(-1, |g| {
                    let at = groups.iter().position(|x| *x == g).unwrap_or_else(|| {
                        groups.push(g);
                        groups.len() - 1
                    });
                    at as i64
                });
                nodes.push(json!({
                    "kind": kind,
                    "id": id,
                    "branch": branch,
                    "cluster": db.clusters.iter().position(|c| c.id == row.cluster).unwrap_or(0),
                    "max": row.max,
                    "requires": row.requires.map_or(-1, i64::from),
                    "group": group,
                    "owner": row.branch.map_or(-1, |b| i64::from(b.0)),
                }));
                true
            });
            Value::Array(nodes)
        })
        .collect()
}

fn skills(db: &ContentDb) -> Value {
    db.skills
        .rows()
        .iter()
        .map(|s| {
            let params: serde_json::Map<String, Value> = s
                .params
                .iter()
                .filter_map(|(id, v)| {
                    let key = db.params.get(id.index())?.key.clone();
                    Some((key, json!((f64::from(v) * 1000.0).round() / 1000.0)))
                })
                .collect();
            json!({
                "enhance": skill_changes(db, &s.enhance.effects),
                "upgrades": s.upgrades.iter().map(|u| skill_changes(db, &u.effects)).collect::<Value>(),
                "category": name(&s.category),
                "element": name(&s.element),
                "icon": s.icon,
                "params": params,
                "pet": s.pet.map_or(-1, |p| i64::from(p.0)),
            })
        })
        .collect()
}

/// The effects of an enhancement or upgrade the tree can put in numbers. A `param` effect changes
/// the skill's own params; other effect kinds are left to the node's text.
fn skill_changes(db: &ContentDb, effects: &[Effect]) -> Value {
    let round = |v: f32| (f64::from(v) * 1000.0).round() / 1000.0;
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Param { key, op, value, .. } => Some(json!({
                "kind": "param",
                "key": db.params.get(key.index())?.key,
                "op": name(op),
                "value": round(value.eval(0.0, 0.0)),
            })),
            Effect::Stat {
                stat, value, more, ..
            } => Some(json!({
                "kind": "stat",
                "stat": db.stats.get(stat.index())?.key,
                "value": round(value.eval(0.0, 0.0)),
                "more": more,
            })),
            Effect::Trigger { on, .. } => Some(json!({ "kind": "trigger", "on": name(on) })),
            _ => None,
        })
        .collect()
}

/// Per passive: its stat effects. The build multiplies each by the passive's rank (`gather_effects`
/// in `rb_sim_world::rpg::build`); other effect kinds do not scale and are left out.
fn passive_effects(db: &ContentDb) -> Value {
    db.passives
        .rows()
        .iter()
        .map(|p| {
            p.effects
                .iter()
                .filter_map(|e| match e {
                    Effect::Stat {
                        stat, value, more, ..
                    } => Some(json!({
                        "stat": db.stats.get(stat.index())?.key,
                        "value": (f64::from(value.eval(0.0, 0.0)) * 1000.0).round() / 1000.0,
                        "more": more,
                    })),
                    _ => None,
                })
                .collect::<Value>()
        })
        .collect()
}

pub fn emit(db: &ContentDb) -> String {
    let offered = offered(db);
    let quests: Value = db
        .quests
        .rows()
        .iter()
        .zip(offered)
        .map(|(q, o)| quest(db, q, o))
        .collect();
    let npcs: Value = db
        .npcs
        .rows()
        .iter()
        .map(|n| {
            json!({
                "area": n.area.0,
                "at": n.at,
                "look": n.look,
                "dialogue": n.dialogue.map_or(-1, |d| i64::from(d.0)),
                "ally": n.ally.is_some(),
            })
        })
        .collect();
    let zones: Value = db.zones.rows().iter().map(|z| json!(z.at)).collect();
    // The level gate of each zone (mmo.md §13.9), as the sim reads it (`zones::min_level`): the
    // web auto-walk plans its route of gates around the zones the hero cannot enter yet.
    let zone_levels: Value = db
        .zones
        .rows()
        .iter()
        .map(|z| json!(z.min_level.max(1)))
        .collect();
    let puzzles: Value = db
        .puzzles
        .rows()
        .iter()
        .map(|p| {
            let elements: Vec<Value> = p
                .elements
                .iter()
                .map(|e| {
                    let object = index_of(rb_sim_content::quests::ObjectKind::ALL, &e.object);
                    json!([object, e.at[0], e.at[1]])
                })
                .collect();
            json!({ "area": p.area.0, "elements": elements })
        })
        .collect();
    let chapters: Value = db.chapters.rows().iter().map(|c| json!(c.number)).collect();
    let clusters: Value = db
        .clusters
        .iter()
        .map(|c| json!({ "key": name(&c.id), "req": c.req }))
        .collect();

    let mut s = String::from(
        "// GENERATED by rb_bin_content_gen from content/. Do not edit.\n// Rows are in id order \
         (content-ids.ts): valid for its CONTENT_HASH only.\n\n",
    );
    s.push_str(TYPES);
    let mut table = |name: &str, ty: &str, v: &Value| {
        s.push_str(&format!("\nexport const {name}: {ty} = {v};\n"));
    };
    table("QUESTS", "readonly StoryQuest[]", &quests);
    table(
        "DIALOGUES",
        "readonly (readonly StoryNode[])[]",
        &dialogues(db),
    );
    table("NPCS", "readonly StoryNpc[]", &npcs);
    table("CUES", "readonly (readonly StoryBeat[])[]", &cue_beats(db));
    table("AREAS", "readonly StoryArea[]", &areas(db));
    table(
        "ZONE_CELLS",
        "readonly (readonly number[] | null)[]",
        &zones,
    );
    table("ZONE_MIN_LEVELS", "readonly number[]", &zone_levels);
    // The paid waystone jump (mmo.md §13.8): the map shows the fare `zones::waystone_fare` takes.
    let fare = &db.progression.waystone;
    table(
        "WAYSTONE_FARE_PER_ZONE",
        "number",
        &json!(fare.fare_per_zone),
    );
    table("WAYSTONE_CAST_S", "number", &json!(fare.cast_s));
    table("PUZZLES", "readonly StoryPuzzle[]", &puzzles);
    table("CHAPTER_NUMBERS", "readonly number[]", &chapters);
    table(
        "CLUSTERS",
        "readonly { key: string; req: number }[]",
        &clusters,
    );
    table("START_POINTS", "number", &json!(START_POINTS));
    table(
        "SKILL_TREES",
        "readonly (readonly StoryTreeNode[])[]",
        &trees(db),
    );
    let branches: Value = db
        .branches
        .rows()
        .iter()
        .map(|b| {
            let resource = b.resource_rules.as_deref().map(|rules| {
                let (mark, overflow) = crate::ts::resource_marks(rules);
                let (mut burn, mut step, mut hold, mut per, mut max) = (0.0, 0.0, 0.0, 0.0, 0.0);
                for rule in rules {
                    match *rule {
                        ResourceRule::Overflow { burn: of, .. } => burn = of,
                        ResourceRule::OverheatHold {
                            end_at_hp,
                            burn_step,
                            ..
                        } => (hold, step) = (end_at_hp, burn_step),
                        ResourceRule::VentBoost {
                            per_point,
                            max: most,
                        } => (per, max) = (per_point, most),
                        _ => {}
                    }
                }
                let round = |v: f32| (f64::from(v) * 1000.0).round() / 1000.0;
                json!({
                    "mark": mark,
                    "overflow": overflow,
                    "burn": round(burn),
                    "burnStep": round(step),
                    "holdAt": round(hold),
                    "ventPer": round(per),
                    "ventMax": round(max),
                })
            });
            json!({
                "cls": b.class.0,
                "basic": b.basic.0,
                "first": b.first.0,
                "resource": resource,
            })
        })
        .collect();
    table("BRANCHES", "readonly StoryBranch[]", &branches);
    let r = &db.progression.branches;
    table(
        "BRANCH_RULES",
        "StoryBranchRules",
        &json!({
            "choose": r.choose_level,
            "ultimate": r.ultimate_level,
            "key": r.key_level,
            "secondSlots": r.second_slots,
        }),
    );
    table("SKILLS", "readonly StorySkill[]", &skills(db));
    let icons: Value = db.passives.rows().iter().map(|p| json!(p.icon)).collect();
    table("PASSIVE_ICONS", "readonly string[]", &icons);
    table(
        "PASSIVE_EFFECTS",
        "readonly (readonly StoryStatEffect[])[]",
        &passive_effects(db),
    );
    let icons: Value = db
        .key_passives
        .rows()
        .iter()
        .map(|p| json!(p.icon))
        .collect();
    table("KEY_PASSIVE_ICONS", "readonly string[]", &icons);
    let primary: Value = db
        .classes
        .rows()
        .iter()
        .map(|c| json!(index_of(rb_sim_content::common::Attr::ALL, &c.primary)))
        .collect();
    table("CLASS_PRIMARY", "readonly number[]", &primary);
    table("REGISTER", "StoryRegister", &register(db));
    s
}

fn register(db: &ContentDb) -> Value {
    let pack_reward = |rw: &RegisterReward| -> Value {
        match rw {
            RegisterReward::Gold { amount, scale_band } => {
                if *scale_band {
                    json!({ "kind": "gold", "n": amount, "scaleBand": true })
                } else {
                    json!({ "kind": "gold", "n": amount })
                }
            }
            RegisterReward::Material {
                material,
                count,
                at_level,
                high_material,
                high_count,
            } => {
                let target = db
                    .materials
                    .get(material.index())
                    .map_or("", |m| m.key.as_str());
                if let (Some(lv), Some(hm), Some(hc)) = (at_level, high_material, high_count) {
                    let high_target = db.materials.get(hm.index()).map_or("", |m| m.key.as_str());
                    json!({
                        "kind": "material",
                        "n": count,
                        "target": target,
                        "atLevel": lv,
                        "highTarget": high_target,
                        "highN": hc,
                    })
                } else {
                    json!({ "kind": "material", "n": count, "target": target })
                }
            }
            RegisterReward::Gem { grade, count } => {
                json!({ "kind": "gem", "n": count, "grade": grade })
            }
            RegisterReward::Roll { rarity, slot } => {
                let slot_s = slot.as_ref().map_or_else(|| "any".to_string(), name);
                json!({ "kind": "roll", "n": 1, "rarity": name(rarity), "slot": slot_s })
            }
            RegisterReward::Boon(b) => {
                let target = db.boons.get(b.index()).map_or("", |x| x.key.as_str());
                json!({ "kind": "boon", "n": 1, "target": target })
            }
            RegisterReward::Title(t) => {
                let target = db.titles.get(t.index()).map_or("", |x| x.key.as_str());
                json!({ "kind": "title", "n": 1, "target": target })
            }
        }
    };
    let pack_sheet = |boxes: &[RegisterBox]| -> Value {
        boxes
            .iter()
            .map(|b| json!({ "rewards": b.rewards.iter().map(pack_reward).collect::<Vec<_>>() }))
            .collect()
    };
    json!({
        "activeSeconds": db.register.active_seconds,
        "firstSheet": pack_sheet(&db.register.first_sheet),
        "repeatSheet": pack_sheet(&db.register.repeat_sheet),
    })
}
