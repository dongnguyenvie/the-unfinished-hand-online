//! The world tables quests point at: sites, zones, areas, NPCs, spawn groups, paths, houses,
//! chapters, flags, titles, notebooks, cues and the xp curve. Prose is text: `zone.<id>.name`,
//! `area.<id>.name`, `npc.<id>.name`, `house.<id>.name`, `chapter.<id>.name`, `title.<id>.name`,
//! `site_kind.<id>.name`.

use serde::{Deserialize, Serialize};

use crate::common::{BaseSlot, MonsterRank, NpcRole, PvpPolicy, closed};
use crate::ids::{
    AreaId, ChapterId, DialogueId, ItemBaseId, MasteryBoardId, MaterialId, MonsterId, NpcId,
    SiteKindId, TextId, TitleId, ZoneId,
};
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
    /// The overworld zone coordinates `[zx, zz]` of its `ow:<zx>:<zz>` instances (mmo.md §5.1);
    /// the node finds the content zone of a room by them. None: not placed yet.
    #[serde(default)]
    pub at: Option<[i8; 2]>,
    /// The jail (mmo.md §15.6): the `jail` zone key runs this zone, a dungeon terrain where PK
    /// points decay faster and the way out waits for the sentence. At most one zone sets it.
    #[serde(default)]
    pub jail: bool,
    /// The zone is a territory the houses fight over (mmo.md §15.7, P28).
    #[serde(default)]
    pub territory: Option<TerritoryDef>,
}

/// Academy houses (mmo.md §11.4, §20.2): the rows of `houses.json`, in id order.
pub const HOUSES: usize = 3;
/// Capture points a territory can hold.
pub const MAX_HOOKS: usize = 3;

/// What makes a zone a territory (mmo.md §15.7).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerritoryDef {
    /// `[min, max]` character level that joins its war: each territory has its own bracket.
    pub window: [u8; 2],
    /// The capture points of its war (the story's Hooks), `[x, z]` from the zone's centre.
    pub hooks: Vec<[f32; 2]>,
}

/// One row of `xp_scale.json` (mmo.md §13.1, the grind's tuning knob): monsters of levels
/// `levels[0]..=levels[1]` give their xp times a multiplier going linearly from `scale[0]` to
/// `scale[1]`. The rows cover `1..=level_cap` in order.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XpBand {
    pub levels: [u8; 2],
    pub scale: [f32; 2],
}

/// One monster kind of a spot's packs.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpotMember {
    pub monster: MonsterId,
    #[serde(default = "normal")]
    pub rank: MonsterRank,
    /// Share of the pack's picks.
    pub weight: u8,
}

/// A training spot (mmo.md §13.2): a circle with a level range, packs that respawn fast, and a
/// mark on the map named `spot.<id>.name`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpotDef {
    #[serde(rename = "id")]
    pub key: String,
    pub zone: ZoneId,
    /// `[min, max]` monster level, inside the zone's band.
    pub level: [u8; 2],
    /// World coordinates of the centre, as areas use them.
    pub at: [f32; 2],
    pub r: f32,
    pub pack: Vec<SpotMember>,
    /// `[min, max]` monsters in one pack.
    pub pack_size: [u8; 2],
    /// Packs kept filled for one party.
    pub packs: u8,
    /// Seconds until a cleared pack returns (20–40).
    pub respawn_s: u16,
    /// Only filled at night.
    #[serde(default)]
    pub night: bool,
}

/// What a stocking vendor sells: `size` rows (at most 8, one bought bit each) over `slots`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct StockRules {
    pub size: u8,
    pub slots: Vec<BaseSlot>,
}

/// The stock of one town vendor tier (`zones.json` `vendor_tier`, a story chapter).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VendorTier {
    pub tier: u8,
    /// Stock is rolled at the buyer's level, but never above this.
    pub max_ilvl: u8,
    /// Weights of common, magic and rare.
    pub rarity: [u32; 3],
    /// The item bases these towns carry.
    pub bases: Vec<ItemBaseId>,
}

/// The tinker's price: `base + per_level × level`.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct GamblePrice {
    pub base: u32,
    pub per_level: u32,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialCost {
    pub material: MaterialId,
    pub count: u32,
}

/// One tonic tier: what the alchemist charges and takes to brew it.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PotionTier {
    pub gold: u32,
    #[serde(default)]
    pub needs: Vec<MaterialCost>,
}

/// `vendors.json` (mmo.md §13.5): stock per vendor tier and the vendor prices.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct VendorRules {
    /// Buy price = sell value × this.
    pub buy_markup: u32,
    pub smith: StockRules,
    pub alchemist: StockRules,
    /// In tier order, starting at tier 1.
    pub tiers: Vec<VendorTier>,
    pub gamble: GamblePrice,
    /// A timed tonic costs one gold per this many seconds.
    pub tonic_seconds_per_gold: u32,
    /// Gold per missing charge of a refill, by tonic tier.
    pub refill_per_charge: Vec<u32>,
    /// `potion_tiers[0]` is the starter tonic.
    pub potion_tiers: Vec<PotionTier>,
    /// The mounts the smith sells (`mmo.md` §13.3), in shelf order after its rolled stock.
    #[serde(default)]
    pub mounts: Vec<MountStock>,
    /// Studio stock (mmo.md §11.4): each tier a sorted character's house reputation reaches pins
    /// one stock row, from the end, to its rarity; the highest tier takes the last row.
    #[serde(default)]
    pub studio_stock: Vec<StudioStock>,
}

/// A mount on a smith's shelf: always in stock, in the listed zones only, bound to the buyer.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MountStock {
    pub base: ItemBaseId,
    pub price: u32,
    /// The level the buyer needs.
    pub level: u8,
    pub zones: Vec<ZoneId>,
}

/// A house reputation tier of the Studio stock.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StudioStock {
    pub min_rep: u32,
    pub rarity: crate::common::Rarity,
}

impl VendorRules {
    /// The stock rules of vendor tier `tier` (1-based), clamped to the table.
    #[inline]
    pub fn tier(&self, tier: u8) -> Option<&VendorTier> {
        let i = usize::from(tier.max(1)) - 1;
        self.tiers.get(i).or_else(|| self.tiers.last())
    }
}

/// Rows of `spots.json` a zone may place (the sim keeps one fixed state per spot).
pub const MAX_ZONE_SPOTS: usize = 8;
/// Packs a spot may keep when contested: `packs × spot_rules.party_max`.
pub const MAX_SPOT_PACKS: usize = 24;
/// Monsters in one spot pack.
pub const MAX_SPOT_PACK_SIZE: usize = 8;

/// `spot_rules.json` (mmo.md §13.2): how the sim fills the training spots of every zone.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SpotRules {
    /// Packs are filled while an avatar is this close to a spot's centre.
    pub active_radius: f32,
    /// Idle spot monsters are removed once no avatar is this close to the centre.
    pub despawn_radius: f32,
    /// Avatars this close to the circle's edge count as hunting there (party scaling).
    pub party_margin: f32,
    /// Extra share of `packs` per party past the first.
    pub party_step: f32,
    /// The most `packs` is multiplied by.
    pub party_max: f32,
    /// Live spot monsters in one zone instance (a channel), over all its spots.
    pub channel_cap: u16,
    /// Chance that a new pack is led by an elite, and what full night adds to it.
    pub elite_chance: f32,
    pub elite_night_bonus: f32,
    /// Chance that a new pack is a champion pack: `champion_size` elites sharing their affixes.
    pub champion_chance: f32,
    pub champion_size: u8,
    /// Packs below this level are never promoted to elites.
    pub elite_min_level: u8,
    /// How far from its anchor a pack member may appear.
    pub pack_spread: f32,
    /// A pack tries to appear at least this far from every avatar.
    pub spawn_clearance: f32,
    /// The ambient spawner keeps this far outside every spot circle, so a spot keeps its levels.
    pub ambient_margin: f32,
    /// Chance that a new pack brings a treasure creature along (issue 191), never with an elite
    /// leader or a champion pack.
    #[serde(default)]
    pub treasure_chance: f32,
    /// The treasure creature: a monster whose special is `flee` and that has a `spill`.
    #[serde(default)]
    pub treasure: Option<MonsterId>,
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
    /// A circle around the start of a dungeon terrain (the entrance room; the jail's desk).
    Entrance { r: f32 },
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
    Wild,
    Duel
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
    /// Offset `[x, z]` from the area's centre, so NPCs of one area do not stand on one point.
    #[serde(default)]
    pub at: [f32; 2],
    #[serde(default)]
    pub dialogue: Option<DialogueId>,
    /// A look for the renderer (archetype name).
    pub look: String,
    /// Fights beside the avatar a quest spawned it for. Such an NPC stands only in a spawn group.
    #[serde(default)]
    pub ally: Option<AllyDef>,
}

/// How an ally NPC fights (quest companions, mmo.md §12.4). It takes no damage.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllyDef {
    /// Damage of one blow, times the owner's level.
    pub damage: f32,
    /// How near a monster must be to be struck.
    pub reach: f32,
    /// Seconds between blows.
    pub every_s: f32,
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
    /// The status a member of the house carries in a territory the house holds (§15.7).
    pub holding: crate::ids::StatusId,
    /// Percent off repairs for a member in a territory the house holds.
    #[serde(default)]
    pub holding_repair_off: u8,
    /// In a territory the house holds, a member's first stock row of a smith or alchemist is a
    /// First-Draft piece: a legendary (the ghost-shop).
    #[serde(default)]
    pub holding_ghost_stock: bool,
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

/// The most notebooks `content/notebooks.json` holds (the sim keeps one page bitset per
/// character, [`MAX_NOTEBOOKS`] × [`NOTEBOOK_PAGES_MAX`] bits).
pub const MAX_NOTEBOOKS: usize = 32;
/// The most pages one notebook has.
pub const NOTEBOOK_PAGES_MAX: usize = 8;
/// The fewest pages one notebook has.
pub const NOTEBOOK_PAGES_MIN: usize = 3;

/// A lore notebook (issue #195): torn pages found one by one in dungeons, rifts and on elites.
/// Text: `notebook.<id>.name`, `notebook.<id>.place` and `notebook.<id>.page.<page>` per page.
/// A character holds a page by `<id>.<page>` in its save, so pages may be added at the end
/// but never renamed.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotebookDef {
    #[serde(rename = "id")]
    pub key: String,
    /// The pages in reading order, local keys ([`NOTEBOOK_PAGES_MIN`]..=[`NOTEBOOK_PAGES_MAX`]).
    pub pages: Vec<String>,
    /// The title a character earns when it holds every page.
    pub title: TitleId,
    /// Chance of a page per earning avatar on an elite or boss kill, anywhere.
    pub elite: f32,
    /// Chance of a page per avatar from a dungeon clear or a rift clear (the end chest).
    pub chest: f32,
}

/// The most achievements `content/achievements.json` holds (1 `u64` bitset per character).
pub const MAX_ACHIEVEMENTS: usize = 64;
/// The most `monsters.json`, `uniques.json` and `chapters.json` rows the collection book tracks.
pub const MAX_BOOK_MONSTERS: usize = 128;
pub const MAX_BOOK_UNIQUES: usize = 128;
pub const MAX_BOOK_CHAPTERS: usize = 8;
/// The highest gold reward an achievement may grant (small gold, never power).
pub const ACHIEVEMENT_GOLD_MAX: u32 = 50_000;

/// What kind of progress an achievement tracks (`content/achievements.json`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AchievementGoalKind {
    /// Character reaches level `target`.
    Level,
    /// Character completes `target` distinct quests.
    QuestsDone,
    /// Character holds `target` titles.
    TitlesHeld,
    /// Total monster kills in the collection book reach `target`.
    MonstersKilled,
    /// World or lair bosses killed reach `target`.
    BossesKilled,
    /// Real-player duels won reach `target` (bots excluded).
    DuelsWon,
    /// Highest rift depth cleared reaches `target`.
    RiftDepth,
    /// Nemeses beaten reach `target`.
    NemesesBeaten,
    /// Highest item upgrade level reached (`+target`).
    UpgradeLevel,
    /// Distinct zones visited reach `target`.
    ZonesVisited,
    /// Distinct unique items found in the collection book reach `target`.
    UniquesFound,
    /// Distinct monster kinds met (kills >= 1) in the collection book reach `target`.
    MonstersMet,
    /// Distinct monster kinds mastered (200 kills; 20 for bosses) reach `target`.
    MonstersMastered,
}

impl AchievementGoalKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Level => "level",
            Self::QuestsDone => "quests_done",
            Self::TitlesHeld => "titles_held",
            Self::MonstersKilled => "monsters_killed",
            Self::BossesKilled => "bosses_killed",
            Self::DuelsWon => "duels_won",
            Self::RiftDepth => "rift_depth",
            Self::NemesesBeaten => "nemeses_beaten",
            Self::UpgradeLevel => "upgrade_level",
            Self::ZonesVisited => "zones_visited",
            Self::UniquesFound => "uniques_found",
            Self::MonstersMet => "monsters_met",
            Self::MonstersMastered => "monsters_mastered",
        }
    }
}

/// What an achievement checks (`content/achievements.json`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AchievementGoal {
    pub kind: AchievementGoalKind,
    pub target: u32,
}

impl AchievementGoal {
    pub const fn target(self) -> u32 {
        self.target
    }

    pub const fn kind_name(self) -> &'static str {
        self.kind.name()
    }
}

/// An achievement (`content/achievements.json`, mmo.md §12.9).
/// Text: `achievement.<id>.name`, `achievement.<id>.desc`.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AchievementDef {
    #[serde(rename = "id")]
    pub key: String,
    pub goal: AchievementGoal,
    /// Optional title awarded once on completion.
    #[serde(default)]
    pub title: Option<TitleId>,
    /// Optional small gold reward awarded once on completion.
    #[serde(default)]
    pub gold: u32,
}

closed!(CueKind {
    Hint,
    Cutscene,
    Sound,
    Music,
    Camera
});

/// A client cue (`play_cue`): a tutorial hint, cutscene, sound or camera move. The client owns
/// the asset; content only names it, and writes a cutscene as its beats.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CueDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: CueKind,
    /// A cutscene's lines, in order (empty: the cue has nothing to play).
    #[serde(default)]
    pub beats: Vec<CueBeat>,
}

/// Where the camera looks during a cutscene beat.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CueFocus {
    #[default]
    Hero,
    Npc(NpcId),
    Area(AreaId),
}

/// One beat of a cutscene: a line, who says it (none: narration) and where the camera looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CueBeat {
    pub text: TextId,
    #[serde(default)]
    pub speaker: Option<NpcId>,
    #[serde(default)]
    pub focus: CueFocus,
    /// Seconds it stays before the next comes by itself.
    #[serde(default = "beat_secs")]
    pub secs: u8,
}

const fn beat_secs() -> u8 {
    5
}

pub const MAX_BEATS: usize = 8;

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
    #[serde(default)]
    pub repeat_xp: RepeatXp,
    /// Filled by the compiler: index `l` is the xp from level `l` to `l + 1` (index 0 unused).
    #[serde(default)]
    pub xp_to_next: Vec<u32>,
    pub mastery: MasteryRules,
    pub rested: RestedRules,
    pub respec: RespecRules,
    pub branches: BranchRules,
    pub meditation: MeditationRules,
    pub waystone: WaystoneRules,
    pub cup: CupRules,
    pub arena: ArenaRules,
    /// Filled by the compiler: index `m` is the xp from mastery level `m` to `m + 1`
    /// (`round(xp_to_next(level_cap) · growth^m)`), for `m < mastery.cap`.
    #[serde(default)]
    pub mastery_xp_to_next: Vec<u64>,
    /// Filled by the compiler from `xp_scale.json`: index `l` is the multiplier on the xp of a
    /// level-`l` monster (index 0 unused).
    #[serde(default)]
    pub monster_xp_scale: Vec<f32>,
}

/// What quest xp pays by the character's level (mmo.md §12.6b): a `mul` for what comes back (the
/// bounties of the board, quests with a `repeat` and the tiers of world events) and a `once` for
/// one-time quests. Gold and items are never multiplied.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RepeatXp {
    /// The multiplier by the character's level; the rows cover `1..=level_cap` in order.
    pub bands: Vec<RepeatXpBand>,
    /// `None` (hand-built content): the board has no daily limit.
    #[serde(default)]
    pub board: Option<BoardXp>,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepeatXpBand {
    pub levels: [u8; 2],
    /// On repeatable xp.
    pub mul: f32,
    /// On the xp of one-time quests.
    #[serde(default = "one")]
    pub once: f32,
}

const fn one() -> f32 {
    1.0
}

/// The first `per_day` bounties finished in a day pay xp, counted in the daily character
/// counter `counter`; later ones pay gold only.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardXp {
    pub per_day: u16,
    pub counter: crate::ids::CounterId,
}

/// House cup points a character earns for its house (mmo.md §11.4). Reputation rises add their
/// own amount on top.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct CupRules {
    /// A finished quest.
    pub quest: u16,
    /// A world event in which the member reached a score tier.
    pub event: u16,
    /// A cleared rift.
    pub rift: u16,
    /// A lawful kill of another house during a war.
    pub war_kill: u16,
}

/// Arena matches (mmo.md §15.8).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ArenaRules {
    /// Every worn item fights at this item level, without upgrades.
    pub ilvl: u16,
    /// How long the room waits for the rostered players.
    pub wait_s: u16,
    pub countdown_s: u16,
    /// A fight undecided after this long goes to the side with more standing, else with more
    /// life left.
    pub fight_s: u16,
}

impl Progression {
    #[inline]
    pub fn xp_to_next(&self, level: u8) -> u32 {
        self.xp_to_next.get(level as usize).copied().unwrap_or(0)
    }

    /// The `xp_scale.json` multiplier of a monster of `level`; levels past the table use its
    /// last entry, and an empty table (hand-built content) scales nothing.
    #[inline]
    pub fn monster_xp_scale(&self, level: u8) -> f32 {
        self.monster_xp_scale
            .get(usize::from(level))
            .or_else(|| self.monster_xp_scale.last())
            .copied()
            .unwrap_or(1.0)
    }

    /// The multiplier on repeatable xp of a character of `level`; levels past the table use its
    /// last row, and an empty table (hand-built content) scales nothing.
    #[inline]
    pub fn repeat_xp_mul(&self, level: u8) -> f32 {
        self.xp_band(level).map_or(1.0, |b| b.mul)
    }

    /// The multiplier on the xp of a one-time quest handed in by a character of `level`.
    #[inline]
    pub fn once_xp_mul(&self, level: u8) -> f32 {
        self.xp_band(level).map_or(1.0, |b| b.once)
    }

    fn xp_band(&self, level: u8) -> Option<&RepeatXpBand> {
        let bands = &self.repeat_xp.bands;
        bands
            .iter()
            .find(|b| level <= b.levels[1])
            .or_else(|| bands.last())
    }

    /// Xp from mastery level `m` to `m + 1`; 0 at the mastery cap.
    #[inline]
    pub fn mastery_xp_to_next(&self, m: u16) -> u64 {
        self.mastery_xp_to_next
            .get(m as usize)
            .copied()
            .unwrap_or(0)
    }
}

/// Mastery after the level cap (mmo.md §13.3).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct MasteryRules {
    /// The highest mastery level (per season).
    pub cap: u16,
    pub growth: f32,
}

/// Rested xp (§13.1): every `period_s` offline fills `pct_per_period` % of the level's xp, up to
/// `cap_pct` %.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RestedRules {
    pub pct_per_period: u16,
    pub period_s: u32,
    pub cap_pct: u16,
}

/// Respec prices (§13.3): free below `free_below_level`, then `level² / level_sq_div` gold for a
/// full respec; one tree node costs that divided by `node_div`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RespecRules {
    pub free_below_level: u8,
    pub level_sq_div: u32,
    pub node_div: u32,
}

/// When a class's branches open (`docs/content/class-branches.md`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct BranchRules {
    /// The level the main branch is chosen at.
    pub choose_level: u8,
    /// The levels a branch's ultimates and key passives open at.
    pub ultimate_level: u8,
    pub key_level: u8,
    /// Skills of the second branch the bar holds at most.
    pub second_slots: u8,
}

/// The jump from away from a waystone (mmo.md §13.8): its fare is `fare_per_zone × zone
/// distance × level` gold, paid after a channel of `cast_s` seconds. At a waystone a jump is free.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct WaystoneRules {
    pub fare_per_zone: u32,
    pub cast_s: u32,
}

/// AFK meditation (§13.2, only with `MMO_AFK_XP`): `pct` % of a level per `chunk_s`, at most
/// `daily_cap_s` a day, for characters more than `below_account_max` levels under the account's
/// highest.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct MeditationRules {
    pub pct: u16,
    pub chunk_s: u32,
    pub daily_cap_s: u32,
    pub below_account_max: u8,
}

/// One paragon-style board of the mastery tree (§13.3).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasteryBoardDef {
    #[serde(rename = "id")]
    pub key: String,
    /// The class that may spend points here; none: every class (`docs/content/variety.md`).
    #[serde(default)]
    pub class: Option<crate::ids::ClassId>,
}

/// The most mastery nodes all boards hold together (the sim's allocation is a fixed array).
pub const MAX_MASTERY_NODES: usize = 128;

closed!(MasteryNodeKind { Small, Rare });

/// One node of a mastery board. Saves name it by key, which is unique across boards.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasteryNodeDef {
    #[serde(rename = "id")]
    pub key: String,
    pub board: MasteryBoardId,
    pub kind: MasteryNodeKind,
    /// Ranks; each costs one point and applies the effects once more.
    pub max: u8,
    /// Points to spend elsewhere on the same board first.
    #[serde(default)]
    pub requires_points: u16,
    /// Unconditional stat effects.
    pub effects: Vec<crate::combat::Effect>,
}

closed!(
    /// When a counter goes back to 0: 00:00 UTC, Monday 00:00 UTC, the season's end, or never.
    CounterReset { Never, Daily, Weekly, Season }
);

/// A tally quests read and write (grind.md G1, events.md E3): errand links today, open Spills
/// in a zone. `scope` says where it lives (`account` counts as `character` in the sim, like
/// account flags); `max` caps it.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CounterDef {
    #[serde(rename = "id")]
    pub key: String,
    pub scope: FlagScope,
    pub reset: CounterReset,
    pub max: u16,
}
