// Bounty shapes from Brushwild (MIT) src/game/systems/bounties.ts — see THIRD_PARTY_NOTICES.md
//! Repeatable and shared content: world events (and world bosses, faction wars), bounty
//! templates, puzzles and daily pools (mmo.md §12.4, §12.6). Text: `event.<id>.name`,
//! `bounty.<id>.title` / `.track` (with `{n}`, `{name}`, `{place}` slots), `puzzle.<id>.name`.

use serde::{Deserialize, Serialize};

use crate::common::{PvpPolicy, Rarity, SlotGroup, closed};
use crate::ids::{
    AreaId, BoonId, CounterId, EventId, FlagId, MaterialId, MonsterId, QuestId, SiteKindId,
    TitleId, ZoneId,
};
use crate::quests::{Condition, ObjectKind, Repeat, Reward};

closed!(Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun
});

/// When an event starts. A closed set in place of the spec's cron: the scheduler checks these
/// once a minute without parsing, and P15 can add a case when content needs one.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Schedule {
    /// Every `minutes` real minutes, `offset` minutes after 00:00 UTC.
    Every {
        minutes: u16,
        #[serde(default)]
        offset: u16,
    },
    /// Daily at `at` minutes after 00:00 UTC.
    Daily {
        at: u16,
    },
    Weekly {
        day: Weekday,
        at: u16,
    },
    /// Whenever the world clock enters hour `from`; `to` ends it early.
    WorldHour {
        from: u8,
        to: u8,
    },
    /// Only by a `start_event` action (a story beat, a GM).
    Trigger,
    /// When a world counter of the zone reaches `at`; the start resets it to 0 (events.md E3).
    Counter {
        counter: CounterId,
        at: u16,
    },
}

closed!(
    /// What earns event score (the `EventScore` the systems write).
    ScoreOn { Damage, Kill, Heal, Defend, Capture, Deliver, PlayerKill, Objective }
);

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScoreRule {
    pub on: ScoreOn,
    /// Points per unit (per damage, per kill, per second held, …).
    pub points: f32,
}

/// Rewards for a final score of at least `min` (the best matching tier pays).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScoreTier {
    pub min: u32,
    /// Only the best `rank_le` scores of the run (events.md E2: top 1, 3, 5).
    #[serde(default)]
    pub rank_le: Option<u16>,
    /// Extra fraction of the tier's rewards paid per remaining time fraction on early completion
    /// (events.md E2: `1 + time_left_mul × remaining_fraction`).
    #[serde(default)]
    pub time_left_mul: f32,
    pub rewards: Vec<Reward>,
}

closed!(
    /// How a multi-zone event picks where it runs (`all`: every listed zone at once; `by_hour`:
    /// rotates across listed zones by UTC hour, events.md E6).
    ZonePick { All, ByHour }
);

// `closed!` takes no variant attribute, so `#[default]` cannot be derived.
#[allow(clippy::derivable_impls)]
impl Default for ZonePick {
    fn default() -> Self {
        Self::All
    }
}

/// One `(zone, area)` pair of a multi-zone event (events.md E6).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventPlace {
    pub zone: ZoneId,
    pub area: AreaId,
}

/// An instanced event room (events.md E1: Unfinished Gallery, Spill Square, Rub-Out).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventInstance {
    pub theme: u8,
    pub max_players: u8,
}

/// A zone-owned event. Its `quest` (giver `event`, kind `event`, `world_boss` or `faction`)
/// holds the phases as stages; every avatar in `area` joins it while it runs.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventDef {
    #[serde(rename = "id")]
    pub key: String,
    pub zone: ZoneId,
    pub area: AreaId,
    /// Additional `(zone, area)` bindings beyond `(zone, area)` (events.md E6).
    #[serde(default)]
    pub zones: Vec<EventPlace>,
    /// Whether all places run at once (`all`) or one place per UTC hour (`by_hour`).
    #[serde(default)]
    pub zone_pick: ZonePick,
    /// Dedicated event instance settings (`ev:<zx>:<zz>:…`, events.md E1).
    #[serde(default)]
    pub instance: Option<EventInstance>,
    /// Pre-start gate window in seconds before a scheduled start (events.md E8).
    #[serde(default)]
    pub gate_s: u32,
    pub schedule: Schedule,
    /// Ends (fails the running phase) after this long.
    pub duration_s: u32,
    pub quest: QuestId,
    #[serde(default)]
    pub requires: Condition,
    pub scoring: Vec<ScoreRule>,
    pub tiers: Vec<ScoreTier>,
    /// The area's policy while the event runs (world bosses are open PK, §20).
    #[serde(default)]
    pub pvp: Option<PvpPolicy>,
    /// A realm flag set when the event succeeds (server-state story, docs/story layer 1).
    #[serde(default)]
    pub success_flag: Option<FlagId>,
    /// Replayable later as a personal memory (docs/story layer 3).
    #[serde(default)]
    pub memory: bool,
    /// A house war (mmo.md §15.7, P28): every place is a territory, scores are kept per house
    /// and the best one takes the territory.
    #[serde(default)]
    pub war: Option<WarDef>,
}

/// The rules of a house war. The `*_pts` score for the house; the members' own tiers come
/// from the event's `scoring`.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarDef {
    /// Radius of a capture point.
    pub radius: f32,
    /// Seconds a capture takes after the interaction; damage breaks it.
    pub capture_s: u16,
    /// A capture scores only when the point was another house's at least this long, …
    pub retake_s: u16,
    /// … and a point scores a capture at most once per this long.
    pub cooldown_s: u16,
    /// Kills of the same victim inside this window score nothing.
    pub victim_s: u16,
    pub capture_pts: u16,
    /// Per point held for a full minute.
    pub hold_pts: u16,
    pub kill_pts: u16,
    /// Holding every point when the war ends.
    pub full_pts: u16,
    /// House cup points the winning house gets (§11.4).
    pub cup_points: u32,
}

impl EventDef {
    /// Primary `(zone, area)` followed by `zones`.
    pub fn places(&self) -> impl Iterator<Item = EventPlace> + '_ {
        core::iter::once(EventPlace {
            zone: self.zone,
            area: self.area,
        })
        .chain(self.zones.iter().copied())
    }
}

closed!(
    /// The reference bounty kinds. Code picks the objective: `cull` kills, `gather` collects,
    /// `elder` kills an elite at a site, `scout` discovers, `delve` clears a dungeon.
    BountyKind { Cull, Gather, Elder, Scout, Delve }
);

/// Picks from a pool by level: `tier = min(len − back, ⌊level / div⌋)`, then index
/// `(tier + slot + done) mod min(len, tier + width)` (the reference's `offer`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoolPick {
    pub back: u8,
    pub div: u8,
    pub width: u8,
}

/// Sites within `radius` of Hearthmere, nearest first, index `done mod max(1, min(n, base +
/// ⌊level / level_div⌋))` (`level_div` 0: none).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SitePick {
    #[serde(default)]
    pub kind: Option<SiteKindId>,
    /// Only dens (elite lairs).
    #[serde(default)]
    pub den: bool,
    /// Only sites the character has not found.
    #[serde(default)]
    pub unfound: bool,
    /// Only dungeons the character has not cleared.
    #[serde(default)]
    pub uncleared: bool,
    pub radius: f32,
    pub base: u8,
    #[serde(default)]
    pub level_div: u8,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum BountyTarget {
    Monsters {
        pool: Vec<MonsterId>,
        pick: PoolPick,
    },
    Materials {
        pool: Vec<MaterialId>,
        pick: PoolPick,
    },
    Sites(SitePick),
}

/// `base + per_slot·slot + ⌊level / level_div⌋` (`level_div` 0: none).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub base: u16,
    #[serde(default)]
    pub per_slot: u16,
    #[serde(default)]
    pub level_div: u8,
}

/// `round(base + per_need·n + per_far·far + per_level·L + def_need·def·n)`, `def` the target's xp (monsters) or value (materials), `far` the site's distance.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Formula {
    pub base: f32,
    pub per_need: f32,
    pub per_far: f32,
    pub per_level: f32,
    pub def_need: f32,
}

/// A bounty template: the board fills a `bounty` quest's objective and rewards from it.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BountyDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: BountyKind,
    pub target: BountyTarget,
    pub need: Need,
    /// The share of `xp_to_next` at the character's level it pays, before
    /// [`Progression::repeat_xp_mul`](crate::world::Progression::repeat_xp_mul).
    pub xp_pct: f32,
    pub gold: Formula,
    /// Takes the gathered goods at turn-in.
    #[serde(default)]
    pub consume: bool,
}

/// One board slot: offer `rotate[done mod len]`, else the first fallback that has a target.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardSlot {
    pub rotate: Vec<crate::ids::BountyId>,
    #[serde(default)]
    pub fallback: Vec<crate::ids::BountyId>,
}

closed!(
    /// `order`: interact in the answer's order. `toggle`: the lit set is the answer. `plates`:
    /// the owners stand on the answer's elements at once. `match`: each element cycles through
    /// `elements.len()` states to the answer's. `quiz`: every `bell_s` the element an owner
    /// stands on is its answer to the next question (events.md E4).
    PuzzleKind { Order, Toggle, Plates, Match, Quiz }
);

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PuzzleElement {
    pub object: ObjectKind,
    /// Offset from the puzzle area's centre.
    pub at: [f32; 2],
}

/// The answer, never sent to the client. `seeded` draws `len` element indices from
/// `hash(owner, puzzle)`, so every player or party gets its own answer.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Solution {
    Fixed(Vec<u8>),
    Seeded { len: u8 },
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PuzzleDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: PuzzleKind,
    pub area: AreaId,
    pub elements: Vec<PuzzleElement>,
    pub solution: Solution,
    /// A wrong step resets the puzzle (else it is ignored).
    #[serde(default)]
    pub reset_on_fail: bool,
    /// Quiz only: seconds between two questions (the bell).
    #[serde(default)]
    pub bell_s: u16,
}

/// A pool of repeatables: each character is offered `pick` of them per period, chosen by
/// `hash(character, period)`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DailyPoolDef {
    #[serde(rename = "id")]
    pub key: String,
    pub quests: Vec<QuestId>,
    pub pick: u8,
    /// `daily` or `weekly`: when the offer changes.
    pub period: Repeat,
    #[serde(default)]
    pub requires: Condition,
}

/// Ink chests one flood places, at most (the owner state carries this many places).
pub const INK_CHESTS_MAX: usize = 6;

/// How a flooded zone spawns. The monster pool and the training spots' `channel_cap` still
/// bound it.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FloodDensity {
    /// The ambient monsters kept around each avatar, times this.
    pub ambient_cap_mul: f32,
    /// Monsters added to each ambient pack.
    pub ambient_pack_add: u8,
    /// Monsters added to each training spot pack.
    pub spot_pack_add: u8,
    /// Packs added to what each training spot keeps.
    pub spot_extra_packs: u8,
    /// Added to the chance a pack is led by an elite.
    pub elite_chance: f32,
}

/// Ink drops a kill pays to each hero with credit, by rank. A champion counts as an elite.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FloodInk {
    pub normal: u16,
    pub elite: u16,
    pub boss: u16,
}

/// The ink chests of a flooded zone. Each hero opens each chest once per flood.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FloodChests {
    /// Chests placed (1..=[`INK_CHESTS_MAX`]).
    pub count: u8,
    /// Ink drops one opening costs.
    pub cost: u16,
    /// How near a hero stands to open one.
    pub range: f32,
    /// The least distance between two chests.
    pub gap: f32,
    /// The chances of a legendary and of a rare item; the rest is magic.
    pub legendary_chance: f32,
    pub rare_chance: f32,
}

/// One band's flood: each occurrence of `schedule` floods the next zone of the list.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloodDef {
    /// `every` only: occurrence `n` floods `zones[n % len]`.
    pub schedule: Schedule,
    pub zones: Vec<ZoneId>,
}

/// The ink flood (`content/ink_flood.json`, mmo.md §14.11): a timed takeover of one
/// overworld zone of each band. One block, not rows; no `floods` turns it off.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InkFloodRules {
    pub duration_s: u32,
    /// Minutes before a flood that it is announced.
    pub warn_min: u8,
    pub density: FloodDensity,
    pub ink: FloodInk,
    pub chests: FloodChests,
    pub floods: Vec<FloodDef>,
}

/// One scheduled world-boss appearance during golden hour (`content/golden_hour.json`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoldenHourBoss {
    /// The world-boss event to start (`events.json`, e.g. `the_inkwell`).
    pub event: EventId,
    /// `daily` only: minute of the UTC day when the boss appears (inside golden hour).
    pub schedule: Schedule,
}

/// Daily golden hour (`content/golden_hour.json`, mmo.md §14.12): a shared peak hour with
/// boosted kill XP and scheduled world-boss appearances. One block, not rows; `duration_s == 0`
/// turns it off.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GoldenHourRules {
    /// `daily` only: minute of the UTC day when golden hour starts (780 = 13:00 UTC).
    pub schedule: Schedule,
    /// Length in seconds (3600 = 1 hour). `0` turns golden hour off.
    pub duration_s: u32,
    /// Minutes before the start that every zone announces it.
    pub warn_min: u8,
    /// Kill XP multiplier while golden hour runs (1.5 = +50% kill XP).
    pub xp_mul: f32,
    /// World bosses that appear during golden hour.
    pub bosses: Vec<GoldenHourBoss>,
}

impl Default for GoldenHourRules {
    fn default() -> Self {
        Self {
            schedule: Schedule::Daily { at: 780 },
            duration_s: 0,
            warn_min: 10,
            xp_mul: 1.0,
            bosses: Vec::new(),
        }
    }
}

/// Boxes on one sheet of The Register (`content/register.json`, docs/story/quests/grind.md).
pub const REGISTER_BOXES: usize = 28;

const fn one_u16() -> u16 {
    1
}

/// One reward paid by a Register box.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RegisterReward {
    /// Gold, optionally multiplied by the character's level band (1..=5).
    Gold {
        amount: u32,
        #[serde(default)]
        scale_band: bool,
    },
    /// A stack of an existing material, with an optional higher-level substitute.
    Material {
        material: MaterialId,
        #[serde(default = "one_u16")]
        count: u16,
        #[serde(default)]
        at_level: Option<u8>,
        #[serde(default)]
        high_material: Option<MaterialId>,
        #[serde(default)]
        high_count: Option<u16>,
    },
    /// A gem of `grade` (1 = Grain, 2 = Chip, …), picked uniformly from existing gems of that grade.
    Gem {
        grade: u8,
        #[serde(default = "one_u16")]
        count: u16,
    },
    /// A bound rolled piece of gear for the hero's class and level.
    Roll {
        rarity: Rarity,
        #[serde(default)]
        slot: Option<SlotGroup>,
    },
    /// An existing boon.
    Boon(BoonId),
    /// A title.
    Title(TitleId),
}

/// One box of The Register (1..=28).
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisterBox {
    pub rewards: Vec<RegisterReward>,
}

/// The Register: 28-box daily attendance sheet (`content/register.json`).
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RegisterRules {
    /// Active play seconds required to be "present" today (600 = 10 min).
    pub active_seconds: u16,
    /// Seconds an avatar stays "active" after its last movement or command.
    pub grace_seconds: u16,
    /// Daily character counter (0 or 1): whether today's box has been ticked.
    pub present_counter: Option<CounterId>,
    /// Never-resetting character counter: total boxes ever ticked (0..).
    pub box_counter: Option<CounterId>,
    /// Daily character counter (0..=active_seconds): active seconds accumulated today.
    pub active_counter: Option<CounterId>,
    /// First sheet (boxes 1..=28): boxes 1–7 are the welcome week, box 28 grants a title.
    pub first_sheet: Vec<RegisterBox>,
    /// Later sheets (sheet 2+, boxes 1..=28).
    pub repeat_sheet: Vec<RegisterBox>,
}
