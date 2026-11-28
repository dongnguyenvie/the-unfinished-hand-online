//! Quests (mmo.md §12.1): conditions, actions, rewards, stages and objectives. Text:
//! `quest.<id>.title`, `quest.<id>.summary`, and per objective `quest.<id>.<stage>.<n>`
//! (optional: the client can phrase an objective from its kind and target).

use serde::{Deserialize, Serialize};

use crate::common::{MonsterRank, Rarity, SkillTag, SlotGroup, closed};
use crate::ids::{
    AreaId, BoonId, BountyId, ChapterId, ClassId, CounterId, CueId, DialogueId, EventId, FlagId,
    HouseId, ItemBaseId, LocalId, MaterialId, MonsterId, NpcId, PathId, PuzzleId, QuestId,
    SiteKindId, SkillId, SpawnGroupId, TagId, TitleId, UniqueId, ZoneId,
};
use crate::world::Visibility;

/// An item a quest names: a base (rolled as common), a material or a unique.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ItemRef {
    Base(ItemBaseId),
    Material(MaterialId),
    Unique(UniqueId),
}

closed!(QuestState {
    NotStarted,
    Active,
    Done,
    Failed
});

/// A condition (closed set, mmo.md §12.1). Every one is checked on the server from avatar,
/// party, zone or world state. The default is `always`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Condition {
    #[default]
    Always,
    All(Vec<Condition>),
    Any(Vec<Condition>),
    Not(Box<Condition>),
    LevelGe(u8),
    ClassIs(ClassId),
    /// The avatar's house (the spec's `faction_is`).
    HouseIs(HouseId),
    RealmIs(u16),
    WorldTierGe(u8),
    /// The avatar's personal chapter (story phase) is at least this one.
    ChapterGe(ChapterId),
    QuestState {
        quest: QuestId,
        state: QuestState,
    },
    Flag(FlagId),
    ItemCountGe {
        item: ItemRef,
        count: u16,
    },
    PartySizeGe(u8),
    InArea(AreaId),
    /// World clock hours `[from, to)`, wrapping past midnight (night is `[20, 5]`).
    WorldHourIn([u8; 2]),
    PkPointsLe(u16),
    GuildRankGe(u8),
    /// A running world event is in this phase (its quest's stage index).
    EventPhase {
        event: EventId,
        phase: u8,
    },
    /// The avatar's house reputation is at least this level.
    RepGe(u8),
    /// The quest's escort died or was left alone too long (`fail_if`, §12.4).
    EscortLost,
    /// A counter (character or world scope) is at least `n` (grind.md G1, events.md E3).
    CounterGe {
        counter: CounterId,
        n: u16,
    },
    /// A counter is below `n` (a daily limit not yet reached).
    CounterLt {
        counter: CounterId,
        n: u16,
    },
}

impl Condition {
    pub fn is_always(&self) -> bool {
        matches!(self, Condition::Always)
    }
}

/// Where a `spawn` puts its group.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SpawnAt {
    Area(AreaId),
    /// Around the avatar (or party leader) the action runs for.
    Owner,
    PathStart(PathId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum TeleportTo {
    Area(AreaId),
    Zone(ZoneId),
}

/// An action (closed set, mmo.md §12.1): on stage enter or complete, dialogue choices.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Spawn {
        group: SpawnGroupId,
        at: SpawnAt,
        visibility: Visibility,
    },
    Despawn(SpawnGroupId),
    GiveItem {
        item: ItemRef,
        #[serde(default = "one")]
        count: u16,
    },
    TakeItem {
        item: ItemRef,
        #[serde(default = "one")]
        count: u16,
    },
    GiveGold(u32),
    Xp(u32),
    SetFlag(FlagId),
    ClearFlag(FlagId),
    StartDialogue(DialogueId),
    StartEvent(EventId),
    Teleport(TeleportTo),
    OpenDoor(AreaId),
    MarkMap(AreaId),
    UnlockWaystone(AreaId),
    GrantBoon(BoonId),
    PlayCue(CueId),
    PkPoints(i16),
    FactionRep(i16),
    /// Offers a quest (a chain hand-off, an NPC's next step).
    OfferQuest(QuestId),
    /// Counts one for the `signal` objectives of the quest's active stage.
    Signal(QuestId),
    /// Picks the branch of a `by_choice` stage of an active quest.
    Choose {
        quest: QuestId,
        choice: u8,
    },
    /// Adds `n` (negative takes) to a counter, clamped to `0..=max` (grind.md G1).
    CounterAdd {
        counter: CounterId,
        n: i16,
    },
    /// Fails an active quest (a wrong answer, a broken promise).
    FailQuest(QuestId),
}

const fn one() -> u16 {
    1
}

/// A quest reward (mmo.md §12.1).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Reward {
    Xp(u32),
    /// A share of `xp_to_next` at the avatar's level (repeatables stay worth doing).
    XpPct(f32),
    Gold(u32),
    Item {
        item: ItemRef,
        #[serde(default = "one")]
        count: u16,
    },
    /// A rolled item at the avatar's level, leaning to the avatar's class.
    Roll {
        rarity: Rarity,
        #[serde(default)]
        slot: Option<SlotGroup>,
        #[serde(default = "one_u8")]
        count: u8,
    },
    Flag(FlagId),
    Title(TitleId),
    FactionRep(i16),
    /// Negative clears PK points (penance quests, §15.6).
    PkPoints(i16),
    Boon(BoonId),
    /// The player picks one at turn-in.
    Choose(Vec<Reward>),
    /// Paid with a chance of `pct` % (grind.md G9, events.md E9), rolled on the quest stream.
    Chance {
        pct: u8,
        reward: Box<Reward>,
    },
    /// The amount of `reward` (xp, xp_pct, gold, an item's count) times
    /// `1 + pct / 100 × counter` (grind.md G3: link n of the Errand Roll pays more).
    PerCounter {
        counter: CounterId,
        pct: u16,
        reward: Box<Reward>,
    },
}

const fn one_u8() -> u8 {
    1
}

closed!(
    /// The spec's 14 kinds plus `world_boss`, `cargo` and `treasure` (docs/story quest types).
    QuestKind {
        Main, Side, Chain, Explore, Bounty, Escort, Puzzle, Coop, Raid, Event, Daily, Weekly, Pk, Faction,
        WorldBoss, Cargo, Treasure,
    }
);

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Giver {
    Npc(NpcId),
    /// A board at a site of this kind (the warden's bounty board).
    Board(SiteKindId),
    /// Given as soon as the condition holds (tutorial, Long Walk).
    Auto(Condition),
    /// Given on entering the area.
    Area(AreaId),
    /// Given by using an item (a treasure map piece).
    Item(ItemRef),
    /// Joined by being in a running world event's area.
    Event(EventId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Repeat {
    Once,
    /// Resets 00:00 UTC.
    Daily,
    /// Resets Monday 00:00 UTC.
    Weekly,
    Cooldown(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Group {
    Solo,
    Party {
        min: u8,
        max: u8,
        #[serde(default)]
        shared_credit: bool,
    },
    Raid {
        min: u8,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum KillTarget {
    Monster(MonsterId),
    /// A monster tag (`beast`, `inkbound`, `elder`, …).
    Tag(TagId),
    Rank(MonsterRank),
}

closed!(
    /// A thing in the world a player interacts with.
    ObjectKind { Lever, Rune, Altar, Door, Plate, Mirror, Lamp, Stone, Dig, Chest, Banner, Board, Book, Bell, Easel, Painting, Rope, Bed, Grave }
);
closed!(CraftKind {
    Salvage,
    Recipe,
    Imprint,
    Reroll,
    Upgrade,
    Socket,
    Combine
});
closed!(StageMode { All, Any, InOrder });

/// What an objective listens for (mmo.md §12.1 table), with its target.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Objective {
    Kill(KillTarget),
    KillPlayer {
        /// Only players of another house count.
        #[serde(default)]
        enemy_house: bool,
    },
    Collect {
        item: ItemRef,
        #[serde(default)]
        consume: bool,
    },
    Deliver {
        item: ItemRef,
        npc: NpcId,
    },
    /// Talking to the NPC counts.
    Talk(NpcId),
    /// Counts when a `signal` action of this quest runs: a dialogue node or choice that must be
    /// reached ("tell Bram the truth"), an event phase, another quest's stage.
    Signal,
    /// The objective's `area` (required).
    Reach,
    Discover(SiteKindId),
    Interact {
        object: ObjectKind,
        #[serde(default)]
        site: Option<SiteKindId>,
    },
    Puzzle(PuzzleId),
    Escort {
        npc: NpcId,
        path: PathId,
        follow_radius: f32,
        /// Seconds alone (no owner in `follow_radius`) before the escort is lost; 60 by
        /// default (§12.4).
        #[serde(default)]
        alone_s: Option<u16>,
    },
    Defend {
        waves: Vec<SpawnGroupId>,
    },
    /// `count` seconds in the objective's `area`.
    Survive,
    ClearDungeon {
        #[serde(default)]
        site: Option<SiteKindId>,
        #[serde(default)]
        tier_ge: u8,
        #[serde(default)]
        key_affixes_ge: u8,
    },
    ClearRift {
        level_ge: u8,
        #[serde(default)]
        time_le_s: Option<u16>,
    },
    Craft {
        what: CraftKind,
        #[serde(default)]
        level_ge: u8,
    },
    ReachLevel {
        level: u8,
        #[serde(default)]
        mastery: bool,
    },
    UseSkill {
        #[serde(default)]
        skill: Option<SkillId>,
        #[serde(default)]
        tag: Option<SkillTag>,
    },
    Contribute {
        event: EventId,
    },
    Reputation {
        level_ge: u8,
    },
    /// Hold the objective's `area` for `count` seconds while no enemy house is in it (faction
    /// war sites; an addition to the spec's table).
    Hold,
    /// Carry cargo to the objective's `area`. The cargo drops on death, for anyone to pick up
    /// (cargo runs; an addition to the spec's table).
    Carry {
        cargo: ItemRef,
        /// An evade breaks it: the cargo is lost and the quest fails (class-threads C1).
        #[serde(default)]
        fragile: bool,
    },
    /// Filled at offer time by the quest's bounty template (§12.6).
    Bounty,
    /// Turn in `count` quests (of `kind`, or any) while the stage is active (grind.md G10).
    QuestsDone {
        #[serde(default)]
        kind: Option<QuestKind>,
    },
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectiveDef {
    pub kind: Objective,
    #[serde(default = "one")]
    pub count: u16,
    #[serde(default)]
    pub area: Option<AreaId>,
    #[serde(default)]
    pub show_on_map: bool,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Branch {
    pub choice: u8,
    pub stage: LocalId,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Next {
    Stage(LocalId),
    ByChoice(Vec<Branch>),
    Done,
}

pub const MAX_STAGES: u8 = 16;
pub const MAX_OBJECTIVES: u8 = 4;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageDef {
    /// Stable within the quest: saved progress keeps the key (M5).
    #[serde(rename = "id")]
    pub key: String,
    pub objectives: Vec<ObjectiveDef>,
    #[serde(default = "all")]
    pub mode: StageMode,
    /// The stage completes only while this holds (class-threads C3: a step that waits on a
    /// later main quest); its objectives count either way.
    #[serde(default)]
    pub requires: Condition,
    #[serde(default)]
    pub on_enter: Vec<Action>,
    #[serde(default)]
    pub on_complete: Vec<Action>,
    pub next: Next,
}

const fn all() -> StageMode {
    StageMode::All
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: QuestKind,
    /// The level the quest is written for: the reward budget (§12.7) and the journal colour.
    pub level: u8,
    #[serde(default)]
    pub chapter: Option<ChapterId>,
    pub giver: Giver,
    /// Where the quest is handed in; none completes it where the last stage ends.
    #[serde(default)]
    pub turn_in: Option<NpcId>,
    #[serde(default)]
    pub requires: Condition,
    #[serde(default = "once")]
    pub repeat: Repeat,
    #[serde(default = "solo")]
    pub group: Group,
    #[serde(default)]
    pub timer_s: Option<u32>,
    pub stages: Vec<StageDef>,
    #[serde(default)]
    pub rewards: Vec<Reward>,
    #[serde(default)]
    pub fail_if: Option<Condition>,
    /// A bounty quest's template: it fills the `bounty` objectives and the rewards at offer time.
    #[serde(default)]
    pub bounty: Option<BountyId>,
}

const fn once() -> Repeat {
    Repeat::Once
}

const fn solo() -> Group {
    Group::Solo
}

/// Quests the done bitset holds (mmo.md §8.2: 4 096 bits).
pub const MAX_QUESTS: usize = 4096;
/// Story flags per character and per world (4 096 bits each).
pub const MAX_FLAGS: usize = 4096;
/// Counters (both scopes share the id space).
pub const MAX_COUNTERS: usize = 64;
/// World-scoped flags and counters a zone saves (§5.4). The save travels inline in the room's
/// effect queue, so both stay small.
pub const MAX_WORLD_FLAGS: usize = 64;
pub const MAX_WORLD_COUNTERS: usize = 16;
/// Titles a character can hold.
pub const MAX_TITLES: usize = 256;
/// Elements of one puzzle and steps of its answer.
pub const MAX_PUZZLE_ELEMENTS: usize = 32;
/// World events of one zone.
pub const MAX_ZONE_EVENTS: usize = 16;
/// The seconds an escort may be alone when its objective names none (§12.4).
pub const ESCORT_ALONE_S: u16 = 60;
