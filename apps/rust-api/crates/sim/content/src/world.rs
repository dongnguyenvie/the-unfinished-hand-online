//! The world tables quests point at: sites, zones, areas, NPCs, spawn groups, paths, houses,
//! chapters, flags, titles, cues and the xp curve. Prose is text: `zone.<id>.name`,
//! `area.<id>.name`, `npc.<id>.name`, `house.<id>.name`, `chapter.<id>.name`, `title.<id>.name`,
//! `site_kind.<id>.name`.

use serde::{Deserialize, Serialize};

use crate::common::{MonsterRank, NpcRole, PvpPolicy, closed};
use crate::ids::{AreaId, ChapterId, DialogueId, MonsterId, NpcId, SiteKindId, ZoneId};
use crate::quests::Condition;

/// A site kind the world generator places (`cache`, `stones`, `beacon`, `waystone`, `dungeon`,
/// `den`, `board`, and hand-made story sites, the reference's `registerSiteKind`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteKindDef {
    #[serde(rename = "id")]
    pub key: String,
    /// Counts for `Discover` objectives and the journal.
    #[serde(default)]
    pub discoverable: bool,
    /// A story site: placed once per world, in a cell of this ring (distance band from
    /// Hearthmere), by the server seed.
    #[serde(default)]
    pub story_ring: Option<u8>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneDef {
    #[serde(rename = "id")]
    pub key: String,
    /// `[min, max]` monster level.
    pub band: [u8; 2],
    pub min_level: u8,
    #[serde(default)]
    pub chapter: Option<ChapterId>,
    pub pvp: PvpPolicy,
    /// Distance ring from Hearthmere (0 = the hub).
    pub ring: u8,
    #[serde(default)]
    pub vendor_tier: u8,
}

/// Where an area is. The world is generated from the server seed, so most areas are placed
/// relative to a generated site; hand-made ones are fixed.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AreaShape {
    /// A circle at fixed zone coordinates.
    Circle { x: f32, z: f32, r: f32 },
    /// An axis-aligned box at fixed zone coordinates.
    Rect { x0: f32, z0: f32, x1: f32, z1: f32 },
    /// A circle around the nearest site of this kind in the zone (the generator places it).
    Site { kind: SiteKindId, r: f32 },
    /// The whole zone.
    Zone,
}

closed!(AreaKind {
    Town,
    Market,
    Waystone,
    Spot,
    Site,
    War,
    Arena,
    Dungeon,
    Story,
    Wild
});

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AreaDef {
    #[serde(rename = "id")]
    pub key: String,
    pub zone: ZoneId,
    pub kind: AreaKind,
    pub shape: AreaShape,
    /// Overrides the zone's policy here (towns are `safe`).
    #[serde(default)]
    pub pvp: Option<PvpPolicy>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcDef {
    #[serde(rename = "id")]
    pub key: String,
    pub role: NpcRole,
    /// Where the NPC stands.
    pub area: AreaId,
    #[serde(default)]
    pub dialogue: Option<DialogueId>,
    /// A look for the renderer (archetype name).
    pub look: String,
}

closed!(
    /// Who sees and fights a spawned group (mmo.md §12.4).
    Visibility { Instance, Party, Personal }
);

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SpawnWho {
    Monster {
        monster: MonsterId,
        #[serde(default = "normal")]
        rank: MonsterRank,
        /// Level offset from the area's band minimum, or the owner's level when personal.
        #[serde(default)]
        level: i8,
    },
    Npc {
        npc: NpcId,
    },
}

const fn normal() -> MonsterRank {
    MonsterRank::Normal
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpawnMember {
    pub who: SpawnWho,
    pub count: u8,
}

/// A group spawned by an action, an ambush, a defend wave or an event phase.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpawnGroupDef {
    #[serde(rename = "id")]
    pub key: String,
    pub members: Vec<SpawnMember>,
    /// Scatter radius around the spawn point.
    #[serde(default)]
    pub spread: f32,
}

/// A path through a zone (escorts, cargo runs, patrols). Points are offsets from `from`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathDef {
    #[serde(rename = "id")]
    pub key: String,
    pub zone: ZoneId,
    pub from: AreaId,
    pub to: AreaId,
    /// Waypoints `[x, z]` between `from` and `to`, relative to `from`'s centre.
    #[serde(default)]
    pub points: Vec<[f32; 2]>,
    /// `(waypoint index, group)`: an ambush when the escort reaches the waypoint.
    #[serde(default)]
    pub ambush: Vec<(u8, crate::ids::SpawnGroupId)>,
}

/// An academy house (mmo.md §20.2: Sepia, Graphite, Chalk). Text `house.<id>.name`, `.motto`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HouseDef {
    #[serde(rename = "id")]
    pub key: String,
    pub color: crate::common::Rgb,
    /// The faction-mode level that opens the choice.
    pub min_level: u8,
}

/// A story chapter (mmo.md §13.9). Finishing it sets its flag, which opens the next ring.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterDef {
    #[serde(rename = "id")]
    pub key: String,
    pub number: u8,
    pub level: [u8; 2],
    pub zones: Vec<ZoneId>,
    /// Set by the chapter's last quest.
    pub done_flag: crate::ids::FlagId,
    #[serde(default)]
    pub requires: Condition,
}

closed!(
    /// Where a flag lives. `Character` flags persist per hero, `Account` flags across the
    /// account (the Cyborg unlock), `World` flags per realm (server state, set by events).
    FlagScope { Character, Account, World }
);

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlagDef {
    #[serde(rename = "id")]
    pub key: String,
    pub scope: FlagScope,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitleDef {
    #[serde(rename = "id")]
    pub key: String,
}

closed!(CueKind {
    Hint,
    Cutscene,
    Sound,
    Music,
    Camera
});

/// A client cue (`play_cue`): a tutorial hint, cutscene, sound or camera move. The client owns
/// the asset; content only names it.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CueDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: CueKind,
}

/// The xp curve and the quest reward budget (`progression.json`).
/// `xp_to_next(l) = round(base · l^exp)` (the reference's `xpToNext`), written into
/// [`Progression::xp_to_next`] by the compiler so the sim never calls `powf`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Progression {
    pub level_cap: u8,
    pub xp_base: f32,
    pub xp_exp: f32,
    /// A quest's xp reward is at most `quest_xp_k × xp_to_next(quest level)` (mmo.md §12.7).
    pub quest_xp_k: f32,
    /// Filled by the compiler: index `l` is the xp from level `l` to `l + 1` (index 0 unused).
    #[serde(default)]
    pub xp_to_next: Vec<u32>,
}

impl Progression {
    #[inline]
    pub fn xp_to_next(&self, level: u8) -> u32 {
        self.xp_to_next.get(level as usize).copied().unwrap_or(0)
    }
}
