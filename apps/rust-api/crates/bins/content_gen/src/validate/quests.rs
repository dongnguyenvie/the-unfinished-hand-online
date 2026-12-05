//! Quest, prerequisite, and dialogue graph checks.

use std::collections::{BTreeMap, BTreeSet};

use rb_sim_content::dialogue::{DialogueDef, Goto, MAX_NODES};
use rb_sim_content::ids::{Kind, QuestId};
use rb_sim_content::quests::{
    Action, Condition, Giver, MAX_OBJECTIVES, MAX_STAGES, Next, Objective, QuestDef, QuestKind,
    Repeat, Reward,
};
use rb_sim_content::{ContentDb, Keyed};

use super::Ctx;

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

pub(super) fn quests(cx: &mut Ctx) {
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
pub(super) fn prerequisites(cx: &mut Ctx) {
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

pub(super) fn dialogues(cx: &mut Ctx) {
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
