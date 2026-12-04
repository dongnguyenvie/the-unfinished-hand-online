//! The quest engine (MMO P15, `docs/specs/mmo.md` §12): one test per quest kind the story uses
//! (main, side, chain, explore, bounty, escort, puzzle, co-op, raid, event, daily, weekly, PK,
//! faction, world boss, cargo, treasure), dialogue checks, visibility, and zero allocation.
//!
//! Each test adds its own rows to the sample content (areas around open ground near
//! Hearthmere, NPCs, quests, dialogue, puzzles, events), so it does not depend on the story
//! content of P16.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::common::{MonsterRank, NpcRole};
use rb_sim_content::dialogue::{Choice, DialogueDef, Entry, Goto, Node, Speaker};
use rb_sim_content::events::{
    DailyPoolDef, EventDef, PuzzleDef, PuzzleElement, PuzzleKind, Schedule, ScoreOn, ScoreRule,
    ScoreTier, Solution,
};
use rb_sim_content::ids::{
    AreaId, ClassId, CounterId, DialogueId, EventId, FlagId, LocalId, MaterialId, MonsterId, NpcId,
    PathId, PuzzleId, QuestId, SiteKindId, SpawnGroupId, TextId, ZoneId,
};
use rb_sim_content::quests::{
    Action, Branch, Condition, Giver, Group, ItemRef, KillTarget, Next, ObjectKind, Objective,
    ObjectiveDef, QuestDef, QuestKind, Repeat, Reward, SpawnAt, StageDef, StageMode,
};
use rb_sim_content::world::{
    AreaDef, AreaKind, AreaShape, CounterDef, CounterReset, FlagDef, FlagScope, NpcDef, PathDef,
    SiteKindDef, SpawnGroupDef, SpawnMember, SpawnWho, Visibility,
};
use rb_sim_content::{Content, ContentDb, Table};
use rb_sim_math::{len2, sin_cos, sqrt};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::quests::{
    Ev, Fill, QuestEvent, QuestLog, QuestOp, QuestSlot, SlotState, quest_code, refused,
};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{
    InputFrame, MonsterRef, NONE, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind,
    ZoneWorld,
};

// ---------------------------------------------------------------------------------------------
// Content

fn base() -> &'static ContentDb {
    static C: OnceLock<Content> = OnceLock::new();
    &C.get_or_init(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path)
            .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
        Content::decode(&bytes).expect("valid content.bin")
    })
    .db
}

fn terrain() -> ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| {
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
    })
    .clone()
}

/// A walkable point with walkable ground in a 24-unit box around it (nearest the origin).
fn spot() -> (f32, f32) {
    static S: OnceLock<(f32, f32)> = OnceLock::new();
    *S.get_or_init(|| {
        let t = terrain();
        for r in 0..100 {
            for k in 0..(8 * r.max(1)) {
                let ang = k as f32 / (8 * r.max(1)) as f32 * std::f32::consts::TAU;
                let (s, c) = sin_cos(ang);
                let (x, z) = (c * r as f32 * 2.0, s * r as f32 * 2.0);
                let ok = (-6..=6).all(|i| {
                    (-6..=6).all(|j| t.is_walkable(x + i as f32 * 2.0, z + j as f32 * 2.0))
                });
                if ok {
                    return (x, z);
                }
            }
        }
        panic!("no open ground in the test terrain");
    })
}

fn push<T: rb_sim_content::Keyed + Clone>(t: &mut Table<T>, row: T) -> u16 {
    let mut rows = t.rows().to_vec();
    rows.push(row);
    let id = rows.len() - 1;
    *t = Table::new(rows);
    id as u16
}

/// The sample content plus a test's rows, around open ground `o` in Hearthmere.
struct Lab {
    db: ContentDb,
    o: (f32, f32),
    zone: ZoneId,
}

impl Lab {
    fn new() -> Self {
        let db = base().clone();
        let zone = ZoneId(db.zones.find("hearthmere").unwrap() as u16);
        Self {
            db,
            o: spot(),
            zone,
        }
    }

    /// An area of radius `r` at offset `(dx, dz)` from the open ground.
    fn area(&mut self, key: &str, dx: f32, dz: f32, r: f32) -> AreaId {
        let (x, z) = (self.o.0 + dx, self.o.1 + dz);
        AreaId(push(
            &mut self.db.areas,
            AreaDef {
                key: key.into(),
                zone: self.zone,
                kind: AreaKind::Story,
                shape: AreaShape::Circle { x, z, r },
                pvp: None,
            },
        ))
    }

    fn npc(&mut self, key: &str, area: AreaId, dialogue: Option<DialogueId>) -> NpcId {
        NpcId(push(
            &mut self.db.npcs,
            NpcDef {
                key: key.into(),
                role: NpcRole::QuestGiver,
                area,
                at: [0.0, 0.0],
                dialogue,
                look: "townsfolk".into(),
                ally: None,
            },
        ))
    }

    fn quest(&mut self, q: QuestDef) -> QuestId {
        QuestId(push(&mut self.db.quests, q))
    }

    fn next_quest(&self) -> QuestId {
        QuestId(self.db.quests.len() as u16)
    }

    fn next_dialogue(&self) -> DialogueId {
        DialogueId(self.db.dialogues.len() as u16)
    }

    fn dialogue(&mut self, d: DialogueDef) -> DialogueId {
        DialogueId(push(&mut self.db.dialogues, d))
    }

    fn flag(&mut self, key: &str, scope: FlagScope) -> FlagId {
        FlagId(push(
            &mut self.db.flags,
            FlagDef {
                key: key.into(),
                scope,
            },
        ))
    }

    fn counter(&mut self, key: &str, reset: CounterReset, max: u16) -> CounterId {
        CounterId(push(
            &mut self.db.counters,
            CounterDef {
                key: key.into(),
                scope: FlagScope::Character,
                reset,
                max,
            },
        ))
    }

    fn group(&mut self, key: &str, who: SpawnWho, count: u8) -> SpawnGroupId {
        SpawnGroupId(push(
            &mut self.db.spawn_groups,
            SpawnGroupDef {
                key: key.into(),
                members: vec![SpawnMember { who, count }],
                spread: 0.0,
            },
        ))
    }

    fn puzzle(&mut self, p: PuzzleDef) -> PuzzleId {
        PuzzleId(push(&mut self.db.puzzles, p))
    }

    fn event(&mut self, e: EventDef) -> EventId {
        EventId(push(&mut self.db.events, e))
    }

    fn build(self) -> (&'static ContentDb, ZoneId) {
        (Box::leak(Box::new(self.db)), self.zone)
    }
}

fn obj(kind: Objective, count: u16, area: Option<AreaId>) -> ObjectiveDef {
    ObjectiveDef {
        kind,
        count,
        area,
        show_on_map: false,
    }
}

fn stage(key: &str, objectives: Vec<ObjectiveDef>, next: Next) -> StageDef {
    StageDef {
        key: key.into(),
        objectives,
        mode: StageMode::All,
        requires: Condition::Always,
        on_enter: Vec::new(),
        on_complete: Vec::new(),
        next,
    }
}

fn quest(key: &str, kind: QuestKind, giver: Giver, stages: Vec<StageDef>) -> QuestDef {
    QuestDef {
        key: key.into(),
        kind,
        level: 1,
        chapter: None,
        giver,
        turn_in: None,
        requires: Condition::Always,
        repeat: Repeat::Once,
        group: Group::Solo,
        timer_s: None,
        stages,
        rewards: Vec::new(),
        fail_if: None,
        bounty: None,
    }
}

fn to(stage: u8) -> Next {
    Next::Stage(LocalId(stage))
}

fn node(key: &str, actions: Vec<Action>, choices: Vec<Choice>) -> Node {
    Node {
        key: key.into(),
        speaker: Speaker::Player,
        text: TextId(0),
        actions,
        choices,
    }
}

fn choice(show_if: Condition, actions: Vec<Action>, goto: Goto) -> Choice {
    Choice {
        text: TextId(0),
        show_if,
        actions,
        goto,
    }
}

fn monster(db: &ContentDb, key: &str) -> MonsterId {
    MonsterId(db.monsters.find(key).unwrap() as u16)
}

fn material(db: &ContentDb, key: &str) -> MaterialId {
    MaterialId(db.materials.find(key).unwrap() as u16)
}

// ---------------------------------------------------------------------------------------------
// The harness

/// A Monday, 01:00 UTC (1970-01-01 was a Thursday).
fn monday_ms() -> u64 {
    let day = (20_000u64..).find(|d| (d + 3) % 7 == 0).unwrap();
    day * 86_400_000 + 3_600_000
}

struct H {
    w: ZoneWorld,
    t: u64,
    /// `(actor, code, other, a, b, flags)` of every quest event.
    notes: Vec<(u16, u32, u16, f32, f32, u8)>,
}

impl H {
    fn new(db: &'static ContentDb, zone: ZoneId) -> Self {
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(11)
        };
        let mut w = ZoneWorld::new(cfg, db, terrain()).unwrap();
        w.set_zone(zone);
        let t = monday_ms();
        w.set_clock(t);
        Self {
            w,
            t,
            notes: Vec::new(),
        }
    }

    fn db(&self) -> &'static ContentDb {
        self.w.content()
    }

    /// Event `e`'s run in this zone (the shipped content has events of its own here).
    fn running(&self, e: EventId) -> bool {
        self.w
            .quest_runs()
            .iter()
            .any(|r| r.event == e.0 && r.running)
    }

    fn join(&mut self, dx: f32, dz: f32) -> u16 {
        let cid = ClassId(self.db().classes.find("warden").unwrap() as u16);
        let mut rng = Pcg32::new(5, 1);
        let mut uid = 1;
        let s = CharacterSheet::new_starter(self.db(), cid, &mut rng, &mut uid);
        let (x, z) = spot();
        self.w.join_avatar(&s, x + dx, z + dz).unwrap()
    }

    fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.t += 50;
            self.w.set_clock(self.t);
            self.w.tick();
            for e in self.w.events() {
                if e.kind == ZoneEventKind::Quest {
                    self.notes
                        .push((e.actor, e.value, e.other, e.a, e.b, e.flags));
                }
            }
        }
    }

    fn seconds(&mut self, s: u32) {
        self.step(s * 20);
    }

    fn cmd(&mut self, a: u16, kind: ZoneCommandKind) {
        self.w.apply(&[ZoneCommand { avatar: a, kind }]);
        self.step(1);
    }

    fn op(&mut self, a: u16, op: QuestOp) {
        self.cmd(a, ZoneCommandKind::Quest(op));
    }

    /// Walks avatar `a` to `(dx, dz)` from the open ground.
    fn walk(&mut self, a: u16, dx: f32, dz: f32) {
        let (tx, tz) = (spot().0 + dx, spot().1 + dz);
        for _ in 0..400 {
            let mv = &self.w.avatars().mv[a as usize];
            let (ex, ez) = (tx - mv.x, tz - mv.z);
            let d = sqrt(len2(ex, ez));
            if d < 0.3 {
                break;
            }
            self.cmd(
                a,
                ZoneCommandKind::Input(InputFrame {
                    move_x: ex / d,
                    move_z: ez / d,
                    flags: 0,
                }),
            );
        }
        self.cmd(a, ZoneCommandKind::Stop);
    }

    fn slot(&self, a: u16, q: QuestId) -> Option<QuestSlot> {
        let l = self.w.quests(a).unwrap();
        l.slot_of(q.0).map(|s| l.slots[s])
    }

    fn log(&self, a: u16) -> &QuestLog {
        self.w.quests(a).unwrap()
    }

    fn done(&self, a: u16, q: QuestId) -> bool {
        let l = self.log(a);
        l.done.has(q.0 as usize) || l.repeat(q.0).is_some_and(|r| r.completions > 0)
    }

    fn noted(&self, a: u16, code: u32, q: QuestId) -> bool {
        self.notes
            .iter()
            .any(|n| n.0 == a && n.1 == code && n.2 == q.0)
    }

    fn refused(&self, a: u16, why: u8) -> bool {
        self.notes
            .iter()
            .any(|n| n.0 == a && n.1 == quest_code::REFUSED && n.5 == why)
    }

    fn npc_slot(&self, def: NpcId) -> u16 {
        self.w
            .npcs()
            .list
            .iter()
            .position(|n| n.npc == Some(def))
            .expect("the npc is placed") as u16
    }

    fn gold(&self, a: u16) -> u32 {
        self.w.goods(a).unwrap().gold
    }

    fn materials(&self, a: u16, m: MaterialId) -> u32 {
        self.w.avatars().sheet[a as usize].inventory.materials[m.index()]
    }

    fn event(&mut self, e: QuestEvent) {
        self.w.push_quest_event(e);
        self.step(1);
    }

    /// Spawns `m` next to avatar `a` and fights it until it dies.
    fn kill(&mut self, a: u16, m: MonsterId, rank: MonsterRank) -> MonsterRef {
        let mv = self.w.avatars().mv[a as usize];
        let r = self.w.spawn_monster(m, rank, 1, mv.x + 1.2, mv.z).unwrap();
        self.slay(a, r);
        r
    }

    fn slay(&mut self, a: u16, r: MonsterRef) {
        for _ in 0..1200 {
            if self.w.monster_ref(r.slot) != Some(r) {
                return;
            }
            self.cmd(
                a,
                ZoneCommandKind::Target {
                    target: Some(r),
                    pursue: true,
                },
            );
        }
        panic!("the monster did not die");
    }
}

// ---------------------------------------------------------------------------------------------
// Main story: givers, reach, talk, a stage gate, turn-in, rewards, the chain's next quest

#[test]
fn main_quest_chain_gates_stages_and_turns_in() {
    let mut lab = Lab::new();
    let giver_at = lab.area("t_giver", 0.0, 0.0, 2.0);
    let reach = lab.area("t_reach", 6.0, 0.0, 1.5);
    let b_at = lab.area("t_b", 0.0, 6.0, 2.0);
    let seen = lab.flag("t_seen", FlagScope::Character);
    let done_flag = lab.flag("t_term_done", FlagScope::Character);
    let title = TitleIdOf::first(&lab.db);
    let giver = lab.npc("t_giver", giver_at, None);
    let d = lab.next_dialogue();
    let b = lab.npc("t_b", b_at, Some(d));
    lab.dialogue(DialogueDef {
        key: "t_b".into(),
        entries: vec![Entry {
            when: Condition::Always,
            node: LocalId(0),
        }],
        nodes: vec![node(
            "hi",
            Vec::new(),
            vec![choice(
                Condition::Not(Box::new(Condition::Flag(seen))),
                vec![Action::SetFlag(seen)],
                Goto::End,
            )],
        )],
    });
    let mut q1 = quest(
        "t_m1",
        QuestKind::Main,
        Giver::Npc(giver),
        vec![
            stage("walk", vec![obj(Objective::Reach, 1, Some(reach))], to(1)),
            StageDef {
                requires: Condition::Flag(seen),
                ..stage("notice", vec![obj(Objective::Talk(b), 1, None)], Next::Done)
            },
        ],
    );
    q1.turn_in = Some(b);
    q1.rewards = vec![
        Reward::Gold(5),
        Reward::Flag(done_flag),
        Reward::Title(title),
    ];
    let m1 = lab.quest(q1);
    let mut q2 = quest(
        "t_m2",
        QuestKind::Main,
        Giver::Auto(Condition::Flag(done_flag)),
        vec![stage(
            "next",
            vec![obj(Objective::Talk(giver), 1, None)],
            Next::Done,
        )],
    );
    q2.requires = Condition::All(vec![
        Condition::QuestState {
            quest: m1,
            state: rb_sim_content::quests::QuestState::Done,
        },
        Condition::LevelGe(1),
    ]);
    let m2 = lab.quest(q2);
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(-10.0, 0.0);

    // Far from the giver: refused.
    h.op(a, QuestOp::Accept { quest: m1 });
    assert!(h.refused(a, refused::FAR));
    h.walk(a, 0.0, 0.0);
    h.op(a, QuestOp::Accept { quest: m1 });
    assert_eq!(h.slot(a, m1).unwrap().stage, 0);
    assert!(h.noted(a, quest_code::ACCEPTED, m1));

    h.walk(a, 6.0, 0.0);
    assert_eq!(
        h.slot(a, m1).unwrap().stage,
        1,
        "reaching the area ends the first stage"
    );

    // Talk counts, but the stage waits for its condition (C3).
    h.walk(a, 0.0, 5.0);
    let bs = h.npc_slot(b);
    h.op(a, QuestOp::Talk { npc: bs });
    let s = h.slot(a, m1).unwrap();
    assert_eq!((s.stage, s.done, s.state), (1, 1, SlotState::Active));
    assert!(h.w.dialogue(a).unwrap().is_open());
    h.op(a, QuestOp::Choose { node: 0, choice: 0 });
    assert!(
        !h.w.dialogue(a).unwrap().is_open(),
        "the choice ends the talk"
    );
    h.step(1);
    assert_eq!(h.slot(a, m1).unwrap().state, SlotState::Ready);

    // The turn-in pays and opens the next quest of the chain.
    let gold = h.gold(a);
    h.op(a, QuestOp::Talk { npc: bs });
    assert!(h.done(a, m1));
    assert_eq!(h.gold(a), gold + 5);
    assert!(h.log(a).flags.has(done_flag.index()));
    assert!(h.log(a).titles.has(title.index()));
    h.seconds(1);
    assert!(
        h.slot(a, m2).is_some(),
        "an auto giver hands out the next step"
    );
    // A done `once` quest is not taken twice.
    h.walk(a, 0.0, 0.0);
    h.op(a, QuestOp::Accept { quest: m1 });
    assert!(h.refused(a, refused::DONE));
}

/// The first title row, or a new one.
struct TitleIdOf;
impl TitleIdOf {
    fn first(db: &ContentDb) -> rb_sim_content::ids::TitleId {
        assert!(!db.titles.is_empty(), "the sample content has titles");
        rb_sim_content::ids::TitleId(0)
    }
}

// ---------------------------------------------------------------------------------------------
// Side quest: collect (consumed), a reward picked at the turn-in

#[test]
fn side_quest_collects_consumes_and_pays_the_picked_reward() {
    let mut lab = Lab::new();
    let at = lab.area("t_side", 0.0, 0.0, 2.0);
    let npc = lab.npc("t_side", at, None);
    let leaf = material(&lab.db, "sprout_leaf");
    let mut q = quest(
        "t_side",
        QuestKind::Side,
        Giver::Npc(npc),
        vec![StageDef {
            on_enter: vec![Action::GiveItem {
                item: ItemRef::Material(leaf),
                count: 3,
            }],
            ..stage(
                "gather",
                vec![obj(
                    Objective::Collect {
                        item: ItemRef::Material(leaf),
                        consume: true,
                    },
                    3,
                    None,
                )],
                Next::Done,
            )
        }],
    );
    q.turn_in = Some(npc);
    q.rewards = vec![Reward::Choose(vec![Reward::Gold(7), Reward::Gold(11)])];
    let s = lab.quest(q);
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.5, 0.0);
    h.op(a, QuestOp::Accept { quest: s });
    h.step(1);
    assert_eq!(h.slot(a, s).unwrap().state, SlotState::Ready);
    assert_eq!(h.materials(a, leaf), 0, "the goods were handed over");
    // A talk does not turn in a quest whose reward is picked.
    let n = h.npc_slot(npc);
    h.op(a, QuestOp::Talk { npc: n });
    assert!(h.slot(a, s).is_some());
    let gold = h.gold(a);
    h.op(a, QuestOp::TurnIn { quest: s, pick: 1 });
    assert!(h.done(a, s));
    assert_eq!(h.gold(a), gold + 11);
}

// ---------------------------------------------------------------------------------------------
// NPC chain: an offer from dialogue, a branch picked by a choice

#[test]
fn chain_quest_is_offered_in_dialogue_and_branches_on_a_choice() {
    let mut lab = Lab::new();
    let at = lab.area("t_chain", 0.0, 0.0, 2.0);
    let q = lab.next_quest();
    let d = lab.next_dialogue();
    let npc = lab.npc("t_chain", at, Some(d));
    let active = Condition::QuestState {
        quest: q,
        state: rb_sim_content::quests::QuestState::Active,
    };
    lab.dialogue(DialogueDef {
        key: "t_chain".into(),
        entries: vec![
            Entry {
                when: active.clone(),
                node: LocalId(1),
            },
            Entry {
                when: Condition::Always,
                node: LocalId(0),
            },
        ],
        nodes: vec![
            node("offer", vec![Action::OfferQuest(q)], Vec::new()),
            node(
                "verdict",
                Vec::new(),
                vec![
                    choice(
                        active.clone(),
                        vec![
                            Action::Signal(q),
                            Action::Choose {
                                quest: q,
                                choice: 0,
                            },
                        ],
                        Goto::End,
                    ),
                    choice(
                        active,
                        vec![
                            Action::Signal(q),
                            Action::Choose {
                                quest: q,
                                choice: 1,
                            },
                        ],
                        Goto::End,
                    ),
                ],
            ),
        ],
    });
    lab.quest(quest(
        "t_chain",
        QuestKind::Chain,
        Giver::Npc(npc),
        vec![
            stage(
                "decide",
                vec![obj(Objective::Signal, 1, None)],
                Next::ByChoice(vec![
                    Branch {
                        choice: 0,
                        stage: LocalId(1),
                    },
                    Branch {
                        choice: 1,
                        stage: LocalId(2),
                    },
                ]),
            ),
            stage(
                "spare",
                vec![obj(Objective::Talk(npc), 1, None)],
                Next::Done,
            ),
            stage(
                "punish",
                vec![obj(Objective::Talk(npc), 1, None)],
                Next::Done,
            ),
        ],
    ));
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.5, 0.0);
    let n = h.npc_slot(npc);
    h.op(a, QuestOp::Talk { npc: n });
    assert!(h.noted(a, quest_code::OFFER, q));
    // An offer is taken anywhere.
    h.walk(a, 8.0, 0.0);
    h.op(a, QuestOp::Accept { quest: q });
    assert!(h.slot(a, q).is_some());
    h.walk(a, 0.5, 0.0);
    h.op(a, QuestOp::Talk { npc: n });
    assert_eq!(
        h.w.dialogue(a).unwrap().node,
        1,
        "the entry for an active quest"
    );
    // A choice that is not allowed (index 5) is refused; choice 1 picks the second branch.
    h.op(a, QuestOp::Choose { node: 1, choice: 5 });
    assert!(h.refused(a, refused::UNKNOWN));
    h.op(a, QuestOp::Choose { node: 1, choice: 1 });
    assert_eq!(h.slot(a, q).unwrap().stage, 2, "the punish branch");
    h.op(a, QuestOp::Talk { npc: n });
    assert!(h.done(a, q));
}

// ---------------------------------------------------------------------------------------------
// Exploration: an auto-given repeatable discover quest (the Long Walk)

#[test]
fn explore_quest_is_auto_given_and_repeats_after_its_cooldown() {
    let mut lab = Lab::new();
    let cache = SiteKindId(push(
        &mut lab.db.site_kinds,
        SiteKindDef {
            key: "cache".into(),
            discoverable: true,
            story_ring: None,
        },
    ));
    let mut q = quest(
        "t_walk",
        QuestKind::Explore,
        Giver::Auto(Condition::Always),
        vec![stage(
            "find",
            vec![obj(Objective::Discover(cache), 2, None)],
            Next::Done,
        )],
    );
    q.repeat = Repeat::Cooldown(60);
    q.rewards = vec![Reward::Gold(3)];
    let x = lab.quest(q);
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.seconds(1);
    assert!(
        h.slot(a, x).is_some(),
        "given as soon as its condition holds"
    );
    let found = |a: u16| QuestEvent {
        b: NONE,
        ..QuestEvent::new(
            Ev::Discovered,
            a,
            rb_sim_world::zone::systems::discover::found::CACHE as u16,
        )
    };
    h.event(found(a));
    assert_eq!(h.slot(a, x).unwrap().counters[0], 1);
    h.event(found(a));
    assert!(h.done(a, x));
    h.seconds(30);
    assert!(h.slot(a, x).is_none(), "on cooldown");
    h.seconds(31);
    assert!(h.slot(a, x).is_some(), "given again after the cooldown");
}

// ---------------------------------------------------------------------------------------------
// Bounty: the board fills target, need and pay; kills count; the warden pays

#[test]
fn bounty_board_fills_the_offer_and_pays_it() {
    let lab = Lab::new();
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    let offers = h.w.quest_board(a);
    let o = offers[0].expect("slot 0 rotates cull");
    let cull = QuestId(db.quests.find("bounty_cull").unwrap() as u16);
    assert_eq!(o.quest, cull.0);
    let target = MonsterId(o.fill.target);
    assert_eq!(target, monster(db, "sproutling"), "tier 0 at level 1");
    assert_eq!(o.fill.need, 4);
    // The board stands by the warden (Bram, at the square's centre).
    let bram = NpcId(db.npcs.find("bram").unwrap() as u16);
    let n = h.npc_slot(bram);
    let (bx, bz) = (h.w.npcs().list[n as usize].x, h.w.npcs().list[n as usize].z);
    h.walk(a, bx - spot().0 + 1.0, bz - spot().1);
    h.op(a, QuestOp::AcceptBounty { slot: 0 });
    let s = h.slot(a, cull).expect("taken from the board");
    assert_eq!(s.fill.need, 4);
    for _ in 0..4 {
        h.kill(a, target, MonsterRank::Normal);
    }
    h.step(2);
    assert_eq!(h.slot(a, cull).unwrap().state, SlotState::Ready);
    h.walk(a, bx - spot().0 + 1.0, bz - spot().1);
    let gold = h.gold(a);
    h.op(a, QuestOp::Talk { npc: n });
    assert!(h.done(a, cull));
    assert_eq!(h.gold(a), gold + o.fill.gold);
    assert_eq!(h.log(a).bounties_done, 1);
}

/// Sets avatar `a` to `level` with an empty xp bar.
fn set_level(h: &mut H, a: u16, level: u8) {
    let mut s = h.w.avatars().sheet[usize::from(a)];
    s.level = level;
    h.w.leave(a);
    assert_eq!(h.w.join_avatar(&s, spot().0, spot().1).unwrap(), a);
}

fn xp(h: &H, a: u16) -> u32 {
    h.w.avatars().progress[usize::from(a)].xp
}

/// Hands in a ready cull whose fill says `fill_xp`; returns the xp and gold paid.
fn hand_in_cull(h: &mut H, a: u16, fill_xp: u32) -> (u32, u32) {
    let db = h.db();
    let cull = QuestId(db.quests.find("bounty_cull").unwrap() as u16);
    let bram = h.npc_slot(NpcId(db.npcs.find("bram").unwrap() as u16));
    let n = &h.w.npcs().list[usize::from(bram)];
    let (bx, bz) = (n.x - spot().0 + 1.0, n.z - spot().1);
    h.walk(a, bx, bz);
    let mut log = *h.log(a);
    let s = log.free_slot().unwrap();
    log.slots[s] = QuestSlot {
        quest: cull.0,
        state: SlotState::Ready,
        fill: Fill {
            target: monster(db, "sproutling").0,
            site: NONE,
            need: 1,
            xp: fill_xp,
            gold: 7,
        },
        ..QuestSlot::EMPTY
    };
    h.w.set_quests(a, &log);
    let before = (xp(h, a), h.gold(a));
    h.op(a, QuestOp::Talk { npc: bram });
    assert!(h.slot(a, cull).is_none(), "handed in");
    (xp(h, a) - before.0, h.gold(a) - before.1)
}

fn cull_share(db: &ContentDb, level: u8) -> u32 {
    let cull = db.bounties.find("cull").unwrap();
    let p = &db.progression;
    let share = f64::from(db.bounties.get(cull).unwrap().xp_pct);
    let mul = f64::from(p.repeat_xp_mul(level));
    (f64::from(p.xp_to_next(level)) * share * mul).round() as u32
}

#[test]
fn a_bounty_pays_its_share_of_the_level_by_band() {
    let (db, zone) = Lab::new().build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    for (level, mul) in [
        (10, 2.0),
        (20, 2.0),
        (21, 0.7),
        (45, 0.45),
        (84, 0.3),
        (99, 0.15),
    ] {
        assert_eq!(db.progression.repeat_xp_mul(level), mul, "level {level}");
        set_level(&mut h, a, level);
        let o = h.w.quest_board(a)[0].expect("a cull is posted");
        assert_eq!(o.fill.xp, cull_share(db, level), "level {level}");
    }
}

#[test]
fn the_board_pays_xp_for_five_bounties_a_day_and_gold_for_all() {
    let (db, zone) = Lab::new().build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    set_level(&mut h, a, 30);
    let share = cull_share(db, 30);
    for i in 0..5 {
        assert_eq!(hand_in_cull(&mut h, a, share), (share, 7), "bounty {i}");
    }
    assert_eq!(
        h.w.quest_board(a)[0].unwrap().fill.xp,
        0,
        "the board says so"
    );
    assert_eq!(hand_in_cull(&mut h, a, share), (0, 7), "gold only");
    // The log a relogin or a zone change carries keeps the count.
    let log = *h.log(a);
    set_level(&mut h, a, 30);
    h.w.set_quests(a, &log);
    assert_eq!(hand_in_cull(&mut h, a, share), (0, 7));
    h.t += 86_400_000;
    h.step(1);
    assert_eq!(h.w.quest_board(a)[0].unwrap().fill.xp, share);
    assert_eq!(hand_in_cull(&mut h, a, share), (share, 7), "the next day");
}

/// A save can hold a bounty filled by the old formula, worth about a level.
#[test]
fn an_old_bounty_pays_at_most_the_new_share() {
    let (db, zone) = Lab::new().build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    set_level(&mut h, a, 30);
    let old = db.progression.xp_to_next(30);
    assert_eq!(hand_in_cull(&mut h, a, old), (cull_share(db, 30), 7));
    assert_eq!(hand_in_cull(&mut h, a, 3), (3, 7), "a smaller fill stays");
}

/// The band multiplies quest xp: both kinds are doubled to level 20, and above it only the xp of a
/// quest that repeats falls. Gold and materials are never multiplied.
#[test]
fn quest_xp_is_doubled_to_level_20_and_repeatable_xp_falls_above() {
    for (level, once, daily) in [(20, 2.0, 2.0), (21, 1.0, 0.7), (50, 1.0, 0.45)] {
        pays_by_band(level, once, daily);
    }
}

fn pays_by_band(level: u8, once_mul: f64, daily_mul: f64) {
    let mut lab = Lab::new();
    let at = lab.area("t_rep", 0.0, 0.0, 2.0);
    let npc = lab.npc("t_rep", at, None);
    let leaf = material(&lab.db, "sprout_leaf");
    let mk = |key: &str, repeat: Repeat| {
        let mut q = quest(
            key,
            QuestKind::Side,
            Giver::Npc(npc),
            vec![stage(
                "ask",
                vec![obj(Objective::Talk(npc), 1, None)],
                Next::Done,
            )],
        );
        q.repeat = repeat;
        q.rewards = vec![
            Reward::XpPct(0.1),
            Reward::Xp(100),
            Reward::Gold(50),
            Reward::Item {
                item: ItemRef::Material(leaf),
                count: 4,
            },
        ];
        q
    };
    let once = lab.quest(mk("t_once", Repeat::Once));
    let daily = lab.quest(mk("t_daily_xp", Repeat::Daily));
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    set_level(&mut h, a, level);
    let full = f64::from(db.progression.xp_to_next(level)) * 0.1 + 100.0;
    let n = h.npc_slot(npc);
    for (q, want) in [(once, full * once_mul), (daily, full * daily_mul)] {
        let before = (xp(&h, a), h.gold(a), h.materials(a, leaf));
        h.op(a, QuestOp::Accept { quest: q });
        h.op(a, QuestOp::Talk { npc: n });
        assert!(h.done(a, q));
        let got = f64::from(xp(&h, a) - before.0);
        assert!((got - want).abs() <= 1.5, "{got} xp, want {want}");
        assert_eq!(h.gold(a) - before.1, 50);
        assert_eq!(h.materials(a, leaf) - before.2, 4);
    }
}

// ---------------------------------------------------------------------------------------------
// Escort: walks while its owner is near, arrives; fails when left alone

fn escort_lab(alone_s: u16) -> (&'static ContentDb, ZoneId, QuestId, NpcId) {
    let mut lab = Lab::new();
    let from = lab.area("t_path_from", 0.0, 0.0, 1.0);
    let dest = lab.area("t_path_to", 4.0, 0.0, 1.0);
    let giver = lab.npc("t_escort_giver", from, None);
    let walker = lab.npc("t_walker", dest, None);
    let group = lab.group("t_walker", SpawnWho::Npc { npc: walker }, 1);
    let path = PathId(push(
        &mut lab.db.paths,
        PathDef {
            key: "t_path".into(),
            zone: lab.zone,
            from,
            to: dest,
            points: vec![[2.0, 0.0]],
            ambush: Vec::new(),
        },
    ));
    let mut q = quest(
        "t_escort",
        QuestKind::Escort,
        Giver::Npc(giver),
        vec![StageDef {
            on_enter: vec![Action::Spawn {
                group,
                at: SpawnAt::PathStart(path),
                visibility: Visibility::Party,
            }],
            on_complete: vec![Action::Despawn(group)],
            ..stage(
                "walk",
                vec![obj(
                    Objective::Escort {
                        npc: walker,
                        path,
                        follow_radius: 8.0,
                        alone_s: Some(alone_s),
                    },
                    1,
                    None,
                )],
                Next::Done,
            )
        }],
    );
    q.fail_if = Some(Condition::EscortLost);
    let id = lab.quest(q);
    let (db, zone) = lab.build();
    (db, zone, id, walker)
}

#[test]
fn escort_walks_with_its_owner_and_arrives() {
    let (db, zone, q, walker) = escort_lab(5);
    let mut h = H::new(db, zone);
    let a = h.join(2.0, 0.5);
    let b = h.join(-1.0, 0.0);
    h.op(a, QuestOp::Accept { quest: q });
    let escort =
        h.w.npcs()
            .list
            .iter()
            .position(|n| n.npc == Some(walker) && n.owner == a)
            .expect("a party spawn owned by the taker");
    // Not for anyone else: another avatar cannot talk to it.
    h.op(b, QuestOp::Talk { npc: escort as u16 });
    assert!(h.refused(b, refused::FAR));
    h.seconds(4);
    assert!(h.done(a, q), "arrived");
    assert!(
        h.w.npcs().list[escort].npc.is_none(),
        "the escort despawns with its stage"
    );
}

#[test]
fn escort_left_alone_fails_the_quest() {
    let (db, zone, q, _) = escort_lab(2);
    let mut h = H::new(db, zone);
    let a = h.join(0.5, 0.0);
    h.op(a, QuestOp::Accept { quest: q });
    h.walk(a, -10.0, 0.0);
    h.seconds(4);
    assert!(h.noted(a, quest_code::FAILED, q));
    assert!(h.slot(a, q).is_none());
    assert!(h.log(a).failed.has(q.index()));
    // A failed quest may be taken again.
    h.walk(a, 0.3, 0.0);
    h.op(a, QuestOp::Accept { quest: q });
    assert!(h.slot(a, q).is_some());
}

// ---------------------------------------------------------------------------------------------
// Puzzles: order (reset on a wrong step), toggle, match, plates, seeded answers, quiz

fn puzzle_lab(
    kind: PuzzleKind,
    solution: Solution,
    n: usize,
    bell_s: u16,
    count: u16,
) -> (&'static ContentDb, ZoneId, QuestId, PuzzleId) {
    let mut lab = Lab::new();
    let at = lab.area("t_pz", 0.0, 0.0, 6.0);
    let p = lab.puzzle(PuzzleDef {
        key: "t_pz".into(),
        kind,
        area: at,
        elements: (0..n)
            .map(|i| PuzzleElement {
                object: ObjectKind::Rune,
                at: [i as f32 * 2.0 - 2.0, 2.0],
            })
            .collect(),
        solution,
        reset_on_fail: true,
        bell_s,
    });
    let q = lab.quest(quest(
        "t_pz",
        QuestKind::Puzzle,
        Giver::Area(at),
        vec![stage(
            "solve",
            vec![obj(Objective::Puzzle(p), count, Some(at))],
            Next::Done,
        )],
    ));
    let (db, zone) = lab.build();
    (db, zone, q, p)
}

/// Element `k` at offset `(2k − 2, 2)`.
fn element(k: u8) -> (f32, f32) {
    (f32::from(k) * 2.0 - 2.0, 2.0)
}

fn press(h: &mut H, a: u16, k: u8) {
    let (dx, dz) = element(k);
    h.walk(a, dx, dz - 1.0);
    h.op(
        a,
        QuestOp::Use {
            object: ObjectKind::Rune,
            element: k,
        },
    );
}

#[test]
fn order_puzzle_resets_on_a_wrong_step() {
    let (db, zone, q, _) = puzzle_lab(PuzzleKind::Order, Solution::Fixed(vec![2, 0, 1]), 3, 0, 1);
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.step(2);
    assert!(h.slot(a, q).is_some(), "an area giver");
    press(&mut h, a, 2);
    press(&mut h, a, 1); // wrong: back to the start
    press(&mut h, a, 0);
    assert!(!h.done(a, q));
    for k in [2, 0, 1] {
        press(&mut h, a, k);
    }
    assert!(h.done(a, q));
}

#[test]
fn toggle_and_match_puzzles_solve_on_their_state() {
    let (db, zone, q, _) = puzzle_lab(PuzzleKind::Toggle, Solution::Fixed(vec![0, 2]), 3, 0, 1);
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.step(2);
    press(&mut h, a, 1);
    press(&mut h, a, 0);
    press(&mut h, a, 2);
    assert!(!h.done(a, q), "1 is lit");
    press(&mut h, a, 1);
    assert!(h.done(a, q));

    let (db, zone, q, _) = puzzle_lab(PuzzleKind::Match, Solution::Fixed(vec![1, 0, 2]), 3, 0, 1);
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.step(2);
    press(&mut h, a, 0);
    press(&mut h, a, 2);
    assert!(!h.done(a, q));
    press(&mut h, a, 2);
    assert!(h.done(a, q));
}

#[test]
fn plates_puzzle_needs_the_answer_plates_held() {
    let (db, zone, q, _) = puzzle_lab(PuzzleKind::Plates, Solution::Fixed(vec![1]), 3, 0, 1);
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.step(2);
    let (dx, dz) = element(0);
    h.walk(a, dx, dz);
    h.step(4);
    assert!(!h.done(a, q), "the wrong plate");
    let (dx, dz) = element(1);
    h.walk(a, dx, dz);
    h.step(4);
    assert!(h.done(a, q));
}

#[test]
fn seeded_answers_differ_per_character() {
    let (db, zone, q, _) = puzzle_lab(PuzzleKind::Order, Solution::Seeded { len: 4 }, 4, 0, 1);
    let mut answers = Vec::new();
    for seed in 1..=6u64 {
        let mut h = H::new(db, zone);
        let a = h.join(0.0, 0.0);
        let mut log = QuestLog::new();
        log.seed = seed * 0x9E37;
        h.w.set_quests(a, &log);
        h.step(2);
        assert!(h.slot(a, q).is_some());
        // Brute force the order. A right press advances; a wrong one resets, and the known
        // prefix is pressed again.
        let mut found: Vec<u8> = Vec::new();
        while !h.done(a, q) {
            assert!(found.len() < 8, "the answer is 4 steps");
            let mut advanced = false;
            for k in 0..4u8 {
                let before = h.notes.len();
                press(&mut h, a, k);
                let right = h.notes[before..]
                    .iter()
                    .rev()
                    .find(|n| n.1 == quest_code::PUZZLE)
                    .is_some_and(|n| n.4 == 1.0);
                if right {
                    found.push(k);
                    advanced = true;
                    break;
                }
                for &e in &found.clone() {
                    press(&mut h, a, e);
                }
            }
            assert!(advanced, "no element advanced the seeded order");
        }
        assert!(h.done(a, q));
        answers.push(found);
    }
    answers.sort();
    answers.dedup();
    assert!(
        answers.len() > 1,
        "seeds give their own answers: {answers:?}"
    );
}

#[test]
fn quiz_counts_right_answers_on_the_bell() {
    let (db, zone, q, _) = puzzle_lab(PuzzleKind::Quiz, Solution::Fixed(vec![1, 0]), 3, 2, 2);
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.step(2);
    let (dx, dz) = element(1);
    h.walk(a, dx, dz);
    h.seconds(2);
    let (dx, dz) = element(0);
    h.walk(a, dx, dz);
    h.seconds(2);
    assert!(h.done(a, q), "two right answers");
}

// ---------------------------------------------------------------------------------------------
// Co-op and raid

#[test]
fn coop_quest_needs_its_party_and_shares_credit() {
    let mut lab = Lab::new();
    let at = lab.area("t_coop", 0.0, 0.0, 4.0);
    let npc = lab.npc("t_coop", at, None);
    let mut q = quest(
        "t_coop",
        QuestKind::Coop,
        Giver::Npc(npc),
        vec![stage(
            "pull",
            vec![obj(
                Objective::Interact {
                    object: ObjectKind::Lever,
                    site: None,
                },
                1,
                Some(at),
            )],
            Next::Done,
        )],
    );
    q.group = Group::Party {
        min: 2,
        max: 5,
        shared_credit: true,
    };
    let id = lab.quest(q);
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.5, 0.0);
    let b = h.join(-0.5, 0.0);
    h.op(a, QuestOp::Accept { quest: id });
    assert!(h.refused(a, refused::PARTY));
    h.w.set_party(a, 9);
    h.w.set_party(b, 9);
    h.op(a, QuestOp::Accept { quest: id });
    h.op(b, QuestOp::Accept { quest: id });
    assert!(h.slot(a, id).is_some() && h.slot(b, id).is_some());
    h.op(
        a,
        QuestOp::Use {
            object: ObjectKind::Lever,
            element: 0xFF,
        },
    );
    assert!(
        h.done(a, id) && h.done(b, id),
        "one pull counts for the party"
    );
}

#[test]
fn raid_quest_counts_a_cleared_instance_of_its_tier() {
    let mut lab = Lab::new();
    let mut q = quest(
        "t_raid",
        QuestKind::Raid,
        Giver::Auto(Condition::Always),
        vec![stage(
            "clear",
            vec![obj(
                Objective::ClearDungeon {
                    site: None,
                    tier_ge: 2,
                    key_affixes_ge: 0,
                },
                1,
                None,
            )],
            Next::Done,
        )],
    );
    q.group = Group::Raid { min: 1 };
    q.repeat = Repeat::Weekly;
    q.kind = QuestKind::Raid;
    let id = lab.quest(q);
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.seconds(1);
    let cleared = |tier: u16| QuestEvent {
        b: tier,
        c: NONE,
        ..QuestEvent::new(Ev::DungeonCleared, a, NONE)
    };
    h.event(cleared(1));
    assert!(!h.done(a, id), "tier I does not count");
    h.event(cleared(2));
    assert!(h.done(a, id));
    // Weekly: back on Monday.
    let r = *h.log(a).repeat(id.0).unwrap();
    assert_eq!(r.available_ms % (7 * 86_400_000), 4 * 86_400_000);
}

// ---------------------------------------------------------------------------------------------
// World event: phases shared by the area, waves, score, tiers by rank, the success flag

#[test]
fn world_event_runs_its_phases_and_pays_by_score_and_rank() {
    let mut lab = Lab::new();
    let at = lab.area("t_event", 0.0, 0.0, 12.0);
    let won = lab.flag("t_event_won", FlagScope::World);
    let low = lab.flag("t_tier_low", FlagScope::Character);
    let top = lab.flag("t_tier_top", FlagScope::Character);
    let wave = lab.group(
        "t_wave",
        SpawnWho::Monster {
            monster: monster(&lab.db, "sproutling"),
            rank: MonsterRank::Normal,
            level: 0,
        },
        1,
    );
    let e = EventId(lab.db.events.len() as u16);
    let q = lab.quest(quest(
        "t_event",
        QuestKind::Event,
        Giver::Event(e),
        vec![
            stage(
                "hold",
                vec![obj(Objective::Defend { waves: vec![wave] }, 1, Some(at))],
                to(1),
            ),
            stage(
                "close",
                vec![obj(Objective::Contribute { event: e }, 5, Some(at))],
                Next::Done,
            ),
        ],
    ));
    lab.event(EventDef {
        key: "t_event".into(),
        zone: lab.zone,
        area: at,
        zones: Vec::new(),
        zone_pick: Default::default(),
        instance: None,
        gate_s: 0,
        schedule: Schedule::Trigger,
        duration_s: 600,
        quest: q,
        requires: Condition::Always,
        scoring: vec![
            ScoreRule {
                on: ScoreOn::Kill,
                points: 10.0,
            },
            ScoreRule {
                on: ScoreOn::Defend,
                points: 0.0,
            },
        ],
        tiers: vec![
            ScoreTier {
                min: 0,
                rank_le: None,
                time_left_mul: 0.0,
                rewards: vec![Reward::Flag(low)],
            },
            ScoreTier {
                min: 10,
                rank_le: Some(1),
                time_left_mul: 0.0,
                rewards: vec![Reward::Flag(top), Reward::XpPct(0.1), Reward::Gold(9)],
            },
        ],
        pvp: None,
        success_flag: Some(won),
        memory: false,
        war: None,
    });
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    let b = h.join(1.0, 1.0);
    set_level(&mut h, a, 60);
    assert!(h.w.start_event(e));
    assert!(!h.w.start_event(e), "already running");
    h.seconds(1);
    assert!(
        h.slot(a, q).is_some() && h.slot(b, q).is_some(),
        "both joined in the area"
    );
    let m = (0..h.w.monsters().used.len() as u16)
        .find_map(|m| h.w.monster_ref(m))
        .expect("the wave spawned");
    assert_eq!(
        h.w.monsters().info[m.slot as usize].personal_to,
        NONE,
        "for everyone"
    );
    let gold = h.gold(a);
    h.slay(a, m);
    h.seconds(2);
    assert!(!h.running(e), "the kill's score closed the second phase");
    // A world event comes back, so its tier xp is multiplied by the band too; gold is not.
    let tier = (f64::from(db.progression.xp_to_next(60)) * 0.1 * 0.45).round() as u32;
    let kill_at_most = 200;
    assert!(
        (tier..tier + kill_at_most).contains(&xp(&h, a)),
        "{}",
        xp(&h, a)
    );
    assert!(h.gold(a) >= gold + 9);
    assert!(h.w.world_flag(won.0));
    let has = |h: &H, x: u16, f: FlagId| h.log(x).flags.has(f.index());
    assert!(
        has(&h, a, top) && !has(&h, a, low),
        "rank 1 with 10 points: the best tier"
    );
    assert!(has(&h, b, low) && !has(&h, b, top));
    assert!(h.slot(a, q).is_none());
}

#[test]
fn scheduled_event_starts_on_its_minute_and_ends_in_time() {
    let mut lab = Lab::new();
    let at = lab.area("t_sched", 0.0, 0.0, 6.0);
    let e = EventId(lab.db.events.len() as u16);
    let q = lab.quest(quest(
        "t_sched",
        QuestKind::WorldBoss,
        Giver::Event(e),
        vec![stage(
            "boss",
            vec![obj(
                Objective::Kill(KillTarget::Rank(MonsterRank::Boss)),
                1,
                None,
            )],
            Next::Done,
        )],
    ));
    lab.event(EventDef {
        key: "t_sched".into(),
        zone: lab.zone,
        area: at,
        zones: Vec::new(),
        zone_pick: Default::default(),
        instance: None,
        gate_s: 0,
        schedule: Schedule::Every {
            minutes: 2,
            offset: 0,
        },
        duration_s: 30,
        quest: q,
        requires: Condition::Always,
        scoring: vec![ScoreRule {
            on: ScoreOn::Objective,
            points: 1.0,
        }],
        tiers: vec![ScoreTier {
            min: 1,
            rank_le: None,
            time_left_mul: 0.0,
            rewards: vec![Reward::Gold(9)],
        }],
        pvp: None,
        success_flag: None,
        memory: false,
        war: None,
    });
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    // 01:00 is on a 2-minute boundary: it starts within the first seconds.
    h.seconds(2);
    assert!(h.running(e));
    assert!(h.slot(a, q).is_some());
    h.seconds(30);
    assert!(!h.running(e), "ended by its duration");
    assert!(h.noted(a, quest_code::FAILED, q));
    // The next start, two minutes on; a boss kill by a member ends it with success.
    h.seconds(90);
    assert!(h.running(e));
    h.seconds(1);
    let gold = h.gold(a);
    h.event(QuestEvent {
        b: 2,
        c: NONE,
        ..QuestEvent::new(Ev::Killed, a, monster(db, "inkwell").0)
    });
    h.step(2);
    assert!(!h.running(e));
    assert_eq!(h.gold(a), gold + 9);
}

// ---------------------------------------------------------------------------------------------
// Dailies and weeklies: pools, counters with a daily reset, scaled and chance rewards,
// quests-done objectives

#[test]
fn daily_quest_resets_counts_and_scales_its_pay() {
    let mut lab = Lab::new();
    let at = lab.area("t_daily", 0.0, 0.0, 2.0);
    let npc = lab.npc("t_daily", at, None);
    let links = lab.counter("t_links", CounterReset::Daily, 20);
    let mk = |key: &str| {
        let mut q = quest(
            key,
            QuestKind::Daily,
            Giver::Npc(npc),
            vec![StageDef {
                on_complete: vec![Action::CounterAdd {
                    counter: links,
                    n: 1,
                }],
                ..stage("ask", vec![obj(Objective::Talk(npc), 1, None)], Next::Done)
            }],
        );
        q.repeat = Repeat::Daily;
        q.requires = Condition::CounterLt {
            counter: links,
            n: 3,
        };
        q.rewards = vec![
            Reward::PerCounter {
                counter: links,
                pct: 50,
                reward: Box::new(Reward::Gold(10)),
            },
            Reward::Chance {
                pct: 100,
                reward: Box::new(Reward::Gold(1)),
            },
        ];
        q
    };
    let d1 = lab.quest(mk("t_d1"));
    let d2 = lab.quest(mk("t_d2"));
    let mut w = quest(
        "t_week",
        QuestKind::Weekly,
        Giver::Npc(npc),
        vec![stage(
            "week",
            vec![obj(
                Objective::QuestsDone {
                    kind: Some(QuestKind::Daily),
                },
                2,
                None,
            )],
            Next::Done,
        )],
    );
    w.repeat = Repeat::Weekly;
    let wk = lab.quest(w);
    push(
        &mut lab.db.daily_pools,
        DailyPoolDef {
            key: "t_pool".into(),
            quests: vec![d1, d2],
            pick: 2,
            period: Repeat::Daily,
            requires: Condition::Always,
        },
    );
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.5, 0.0);
    let n = h.npc_slot(npc);
    h.op(a, QuestOp::Accept { quest: wk });
    h.op(a, QuestOp::Accept { quest: d1 });
    let gold = h.gold(a);
    h.op(a, QuestOp::Talk { npc: n });
    assert!(h.done(a, d1));
    assert_eq!(
        h.gold(a),
        gold + 15 + 1,
        "10 × (1 + 0.5 × 1 link), and the sure chance"
    );
    h.op(a, QuestOp::Accept { quest: d1 });
    assert!(h.refused(a, refused::COOLDOWN), "once a day");
    h.op(a, QuestOp::Accept { quest: d2 });
    let gold = h.gold(a);
    h.op(a, QuestOp::Talk { npc: n });
    assert_eq!(h.gold(a), gold + 20 + 1, "the second link pays more");
    assert!(h.done(a, wk), "two dailies done this week");
    // The next day: the counter is back to 0 and the daily is offered again.
    h.t += 86_400_000;
    h.step(1);
    h.op(a, QuestOp::Accept { quest: d1 });
    assert!(h.slot(a, d1).is_some());
    let gold = h.gold(a);
    h.op(a, QuestOp::Talk { npc: n });
    assert_eq!(h.gold(a), gold + 16);
}

#[test]
fn daily_pool_picks_per_character() {
    let mut lab = Lab::new();
    let at = lab.area("t_pool", 0.0, 0.0, 2.0);
    let npc = lab.npc("t_pool", at, None);
    let ids: Vec<QuestId> = (0..6)
        .map(|i| {
            let mut q = quest(
                &format!("t_p{i}"),
                QuestKind::Daily,
                Giver::Npc(npc),
                vec![stage(
                    "x",
                    vec![obj(Objective::Talk(npc), 1, None)],
                    Next::Done,
                )],
            );
            q.repeat = Repeat::Daily;
            lab.quest(q)
        })
        .collect();
    push(
        &mut lab.db.daily_pools,
        DailyPoolDef {
            key: "t_pool".into(),
            quests: ids.clone(),
            pick: 2,
            period: Repeat::Daily,
            requires: Condition::Always,
        },
    );
    let (db, zone) = lab.build();
    let mut picks = Vec::new();
    for seed in 1..=8u64 {
        let mut h = H::new(db, zone);
        let a = h.join(0.5, 0.0);
        let mut log = QuestLog::new();
        log.seed = seed.wrapping_mul(0xA5A5_1234);
        h.w.set_quests(a, &log);
        let mut taken = Vec::new();
        for q in &ids {
            h.op(a, QuestOp::Accept { quest: *q });
            if h.slot(a, *q).is_some() {
                taken.push(q.0);
            }
        }
        assert_eq!(taken.len(), 2, "pick 2 of the pool");
        picks.push(taken);
    }
    picks.sort();
    picks.dedup();
    assert!(picks.len() > 1, "characters get their own picks");
}

// ---------------------------------------------------------------------------------------------
// PK penance and faction hold

#[test]
fn pk_penance_clears_points_for_a_lawful_kill() {
    let mut lab = Lab::new();
    let mut q = quest(
        "t_wash",
        QuestKind::Pk,
        Giver::Auto(Condition::Not(Box::new(Condition::PkPointsLe(0)))),
        vec![stage(
            "hunt",
            vec![obj(Objective::KillPlayer { enemy_house: false }, 1, None)],
            Next::Done,
        )],
    );
    q.rewards = vec![Reward::PkPoints(-5)];
    let id = lab.quest(q);
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.seconds(1);
    assert!(h.slot(a, id).is_none(), "no points, no penance");
    let mut log = *h.log(a);
    log.pk_points = 8;
    h.w.set_quests(a, &log);
    h.seconds(1);
    assert!(h.slot(a, id).is_some());
    h.event(QuestEvent::new(Ev::PvpKill, a, NONE));
    assert!(h.done(a, id));
    assert_eq!(h.log(a).pk_points, 3);
}

#[test]
fn faction_hold_counts_only_uncontested_seconds() {
    let mut lab = Lab::new();
    let at = lab.area("t_hold", 0.0, 0.0, 3.0);
    let mut q = quest(
        "t_hold",
        QuestKind::Faction,
        Giver::Area(at),
        vec![stage(
            "hold",
            vec![obj(Objective::Hold, 4, Some(at))],
            Next::Done,
        )],
    );
    q.rewards = vec![Reward::FactionRep(150)];
    let id = lab.quest(q);
    let gate = lab.quest(quest(
        "t_rep_gate",
        QuestKind::Side,
        Giver::Auto(Condition::RepGe(1)),
        vec![stage(
            "x",
            vec![obj(Objective::Reach, 1, Some(at))],
            Next::Done,
        )],
    ));
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    let b = h.join(-12.0, 0.0);
    let mut la = QuestLog::new();
    la.house = 0;
    h.w.set_quests(a, &la);
    let mut lb = QuestLog::new();
    lb.house = 1;
    h.w.set_quests(b, &lb);
    h.seconds(2);
    let held = h.slot(a, id).unwrap().counters[0];
    assert!(held >= 1);
    h.walk(b, 1.0, 0.0);
    let before = h.slot(a, id).map_or(9, |s| s.counters[0]);
    h.seconds(2);
    assert_eq!(
        h.slot(a, id).map_or(9, |s| s.counters[0]),
        before,
        "contested"
    );
    h.walk(b, -12.0, 0.0);
    h.seconds(5);
    assert!(h.done(a, id));
    assert_eq!(h.log(a).rep, 150);
    h.seconds(1);
    assert!(
        h.slot(a, gate).is_some() || h.done(a, gate),
        "rep_ge opens the next quest"
    );
}

// ---------------------------------------------------------------------------------------------
// Cargo and treasure

#[test]
fn cargo_is_handed_over_at_the_destination_and_fragile_cargo_breaks_on_evade() {
    let mut lab = Lab::new();
    let from = lab.area("t_cargo_from", 0.0, 0.0, 2.0);
    let dest = lab.area("t_cargo_to", 8.0, 0.0, 1.5);
    let npc = lab.npc("t_cargo", from, None);
    let crate_ = material(&lab.db, "crag_shard");
    let mk = |key: &str, fragile: bool| {
        quest(
            key,
            QuestKind::Cargo,
            Giver::Npc(npc),
            vec![StageDef {
                on_enter: vec![Action::GiveItem {
                    item: ItemRef::Material(crate_),
                    count: 1,
                }],
                ..stage(
                    "carry",
                    vec![obj(
                        Objective::Carry {
                            cargo: ItemRef::Material(crate_),
                            fragile,
                        },
                        1,
                        Some(dest),
                    )],
                    Next::Done,
                )
            }],
        )
    };
    let sturdy = lab.quest(mk("t_cargo", false));
    let fragile = lab.quest(mk("t_candle", true));
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.5, 0.0);
    h.op(a, QuestOp::Accept { quest: sturdy });
    assert_eq!(h.materials(a, crate_), 1);
    h.walk(a, 8.0, 0.0);
    assert!(h.done(a, sturdy));
    assert_eq!(h.materials(a, crate_), 0, "handed over");

    h.walk(a, 0.5, 0.0);
    h.op(a, QuestOp::Accept { quest: fragile });
    h.cmd(
        a,
        ZoneCommandKind::Evade {
            dir_x: 1.0,
            dir_z: 0.0,
        },
    );
    h.step(2);
    assert!(
        h.noted(a, quest_code::FAILED, fragile),
        "the candle went out"
    );
    assert_eq!(h.materials(a, crate_), 0);
}

#[test]
fn treasure_map_starts_from_an_item_digs_and_times_out() {
    let mut lab = Lab::new();
    let dig = lab.area("t_dig", 5.0, 0.0, 1.5);
    let piece = material(&lab.db, "wisp_ember");
    let mut q = quest(
        "t_map",
        QuestKind::Treasure,
        Giver::Item(ItemRef::Material(piece)),
        vec![stage(
            "dig",
            vec![obj(
                Objective::Interact {
                    object: ObjectKind::Dig,
                    site: None,
                },
                1,
                Some(dig),
            )],
            Next::Done,
        )],
    );
    q.timer_s = Some(5);
    q.repeat = Repeat::Cooldown(0);
    q.rewards = vec![Reward::Roll {
        rarity: rb_sim_content::common::Rarity::Rare,
        slot: None,
        count: 1,
    }];
    let id = lab.quest(q);
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.op(a, QuestOp::Accept { quest: id });
    assert!(h.refused(a, refused::FAR), "no map piece");
    let mut sheet = h.w.avatars().sheet[a as usize];
    sheet.inventory.materials[piece.index()] = 1;
    h.w.set_sheet(a, &sheet);
    h.op(a, QuestOp::Accept { quest: id });
    assert!(h.slot(a, id).is_some());
    let dig_here = QuestOp::Use {
        object: ObjectKind::Dig,
        element: 0xFF,
    };
    h.op(a, dig_here);
    assert!(!h.done(a, id), "not at the spot");
    h.walk(a, 5.0, 0.0);
    let bag = h.w.avatars().sheet[a as usize]
        .inventory
        .bag
        .iter()
        .flatten()
        .count();
    h.op(a, dig_here);
    assert!(h.done(a, id));
    let after = h.w.avatars().sheet[a as usize]
        .inventory
        .bag
        .iter()
        .flatten()
        .count();
    assert_eq!(after, bag + 1, "a rolled rare");
    // Again, and too slow: the timer fails it.
    h.op(a, QuestOp::Accept { quest: id });
    assert!(h.slot(a, id).is_some());
    h.seconds(6);
    assert!(h.slot(a, id).is_none());
    assert!(h.noted(a, quest_code::FAILED, id));
}

// ---------------------------------------------------------------------------------------------
// Visibility, dialogue checks, abandon, determinism and allocation

#[test]
fn personal_and_party_spawns_belong_to_their_owner() {
    let mut lab = Lab::new();
    let at = lab.area("t_vis", 0.0, 0.0, 4.0);
    let boss = lab.group(
        "t_story_boss",
        SpawnWho::Monster {
            monster: monster(&lab.db, "bristlehog"),
            rank: MonsterRank::Elite,
            level: 0,
        },
        1,
    );
    let mk = |key: &str, v: Visibility| {
        let mut q = quest(
            key,
            QuestKind::Main,
            Giver::Area(at),
            vec![StageDef {
                on_enter: vec![Action::Spawn {
                    group: boss,
                    at: SpawnAt::Area(at),
                    visibility: v,
                }],
                ..stage(
                    "fight",
                    vec![obj(
                        Objective::Kill(KillTarget::Rank(MonsterRank::Elite)),
                        1,
                        None,
                    )],
                    Next::Done,
                )
            }],
        );
        q.group = Group::Party {
            min: 1,
            max: 5,
            shared_credit: false,
        };
        q
    };
    let id = lab.quest(mk("t_vis", Visibility::Party));
    let (db, zone) = lab.build();
    let mut h = H::new(db, zone);
    let a = h.join(0.0, 0.0);
    h.w.set_party(a, 3);
    h.step(2);
    assert!(h.slot(a, id).is_some());
    let m = (0..h.w.monsters().used.len())
        .find(|&m| h.w.monsters().used[m] && !h.w.monsters().life[m].dead)
        .expect("the spawn");
    let info = h.w.monsters().info[m];
    assert_eq!((info.personal_to, info.party_to), (a, 3));
    // Abandoning removes what the quest spawned.
    h.op(a, QuestOp::Abandon { quest: id });
    assert!(h.noted(a, quest_code::ABANDONED, id));
    assert!(!h.w.monsters().used[m], "despawned");
}

#[test]
fn quest_ticks_are_deterministic_and_do_not_allocate() {
    let (db, zone, q, _) = escort_lab(30);
    let run = |check: bool| {
        let mut h = H::new(db, zone);
        let a = h.join(2.0, 0.5);
        let b = h.join(-1.0, 0.0);
        h.w.set_party(a, 4);
        h.w.set_party(b, 4);
        h.step(20);
        let ops = [
            ZoneCommand {
                avatar: a,
                kind: ZoneCommandKind::Quest(QuestOp::Accept { quest: q }),
            },
            ZoneCommand {
                avatar: b,
                kind: ZoneCommandKind::Quest(QuestOp::Talk { npc: 0 }),
            },
        ];
        let mut t = h.t;
        let w = &mut h.w;
        // Warm up once (the first accept fills the listener index).
        w.apply(&ops);
        w.tick();
        let mut go = || {
            for i in 0..200u64 {
                t += 50;
                w.set_clock(t);
                if i % 20 == 0 {
                    w.apply(&ops);
                }
                w.tick();
            }
        };
        if check {
            let info = measure(&mut go);
            assert_eq!(info.count_total, 0, "quest ticks allocated: {info:?}");
        } else {
            go();
        }
        w.state_hash()
    };
    assert_eq!(run(true), run(false));
}
