//! Game content (mmo.md M4, §12): the types of every content table, read from `content/*.json`
//! by `rb_bin_content_gen` and from `content.bin` by the sim and the server.
//!
//! One set of types serves both forms. In JSON an id is its string key (resolved by the
//! [`author`] resolver, feature `author`); in `content.bin` (postcard) it is the dense row index.
//! Nothing here allocates after [`ContentDb::decode`], and the sim reads the tables by index.

pub mod author;
pub mod combat;
pub mod common;
pub mod dialogue;
pub mod endgame;
pub mod events;
pub mod ids;
pub mod items;
pub mod num;
pub mod quests;
pub mod scrapers;
pub mod seasons;
pub mod tree;
pub mod world;

use core::marker::PhantomData;

use serde::de::{SeqAccess, Visitor};
use serde::ser::SerializeSeq;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use combat::{
    BoonDef, BranchDef, ClassDef, ClusterDef, CompanionDef, KeyPassiveDef, ParamDef, PassiveDef,
    PetDef, PvpRules, ResourceRule, SkillDef, StatDef, StatusDef,
};
use dialogue::DialogueDef;
use endgame::{BossDef, KeyAffixDef, NemesisRules, RiftRules, WorldTierDef};
use events::{BoardSlot, BountyDef, DailyPoolDef, EventDef, PuzzleDef};
use events::{GoldenHourRules, InkFloodRules, RegisterRules};
use items::{
    AffixDef, AspectDef, EliteAffixDef, GemDef, ItemBaseDef, ItemRules, ItemSetDef, LookDef,
    MaterialDef, MonsterDef, MonsterRules, RecipeDef, TagDef, UniqueDef,
};
use quests::QuestDef;
use scrapers::ScraperRules;
use seasons::SeasonDef;
use world::{
    AchievementDef, AreaDef, ChapterDef, CounterDef, CueDef, FlagDef, HouseDef, MasteryBoardDef,
    MasteryNodeDef, NotebookDef, NpcDef, PathDef, Progression, SiteKindDef, SpawnGroupDef,
    SpotDef, SpotRules, TitleDef, VendorRules, ZoneDef,
};

/// Bumped when the shape of [`ContentDb`] or of any table changes: an old `content.bin` then
/// fails to load instead of decoding into the wrong fields.
pub const CONTENT_FORMAT_VERSION: u32 = 54;

/// The first four bytes of `content.bin`.
pub const MAGIC: [u8; 4] = *b"RBCT";

/// `MAGIC`, the format version (u32 LE) and the hash (u64 LE).
pub const HEADER_LEN: usize = 16;

/// A row with a stable string key: saves and the journal name content by key (mmo.md M5).
pub trait Keyed {
    fn key(&self) -> &str;
}

macro_rules! keyed {
    ($($t:ty),+ $(,)?) => {
        $(impl Keyed for $t {
            #[inline]
            fn key(&self) -> &str {
                &self.key
            }
        })+
    };
}

keyed!(
    StatDef,
    ParamDef,
    ClassDef,
    SkillDef,
    PassiveDef,
    KeyPassiveDef,
    BranchDef,
    StatusDef,
    BoonDef,
    ItemBaseDef,
    AffixDef,
    AspectDef,
    UniqueDef,
    ItemSetDef,
    MaterialDef,
    GemDef,
    RecipeDef,
    MonsterDef,
    TagDef,
    EliteAffixDef,
    LookDef,
    SiteKindDef,
    ZoneDef,
    AreaDef,
    NpcDef,
    SpawnGroupDef,
    PathDef,
    HouseDef,
    ChapterDef,
    FlagDef,
    TitleDef,
    CueDef,
    QuestDef,
    DialogueDef,
    EventDef,
    BountyDef,
    PuzzleDef,
    DailyPoolDef,
    MasteryBoardDef,
    MasteryNodeDef,
    CounterDef,
    SpotDef,
    WorldTierDef,
    KeyAffixDef,
    BossDef,
    SeasonDef,
    PetDef,
    CompanionDef,
    NotebookDef,
    AchievementDef,
);

impl Keyed for String {
    #[inline]
    fn key(&self) -> &str {
        self
    }
}

/// A content table: rows in id order, and an index sorted by key for [`Table::find`].
/// Serializes as its rows only; the index is rebuilt on load.
#[derive(Clone, PartialEq, Debug)]
pub struct Table<T> {
    rows: Vec<T>,
    by_key: Vec<u32>,
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            by_key: Vec::new(),
        }
    }
}

impl<T: Keyed> Table<T> {
    pub fn new(rows: Vec<T>) -> Self {
        let mut by_key: Vec<u32> = (0..rows.len() as u32).collect();
        by_key.sort_unstable_by(|a, b| rows[*a as usize].key().cmp(rows[*b as usize].key()));
        Self { rows, by_key }
    }

    /// The row of a dense id (`SkillId::index()` and so on). Ids come from the same
    /// `content.bin`, so a miss is a bug; it returns `None` rather than panicking.
    #[inline]
    pub fn get(&self, index: usize) -> Option<&T> {
        self.rows.get(index)
    }

    /// The id of a key (a save, a GM command), by binary search.
    pub fn find(&self, key: &str) -> Option<usize> {
        self.by_key
            .binary_search_by(|i| self.rows[*i as usize].key().cmp(key))
            .ok()
            .map(|i| self.by_key[i] as usize)
    }

    #[inline]
    pub fn rows(&self) -> &[T] {
        &self.rows
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

impl<T: Serialize> Serialize for Table<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(self.rows.len()))?;
        for row in &self.rows {
            seq.serialize_element(row)?;
        }
        seq.end()
    }
}

impl<'de, T: Deserialize<'de> + Keyed> Deserialize<'de> for Table<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Rows<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Rows<T> {
            type Value = Vec<T>;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("a list of rows")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<T>, A::Error> {
                let mut rows = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(4096));
                while let Some(row) = seq.next_element()? {
                    rows.push(row);
                }
                Ok(rows)
            }
        }
        d.deserialize_seq(Rows(PhantomData)).map(Table::new)
    }
}

/// Every table, in [`ids::Kind::TABLES`] order, plus the rule blocks that are not rows.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct ContentDb {
    pub stats: Table<StatDef>,
    pub params: Table<ParamDef>,
    /// Text keys in [`ids::TextId`] order (sorted); the prose is the client bundle.
    pub texts: Table<String>,
    pub classes: Table<ClassDef>,
    pub skills: Table<SkillDef>,
    pub passives: Table<PassiveDef>,
    pub key_passives: Table<KeyPassiveDef>,
    /// Class branches (`docs/content/class-branches.md`); a class without rows has none.
    pub branches: Table<BranchDef>,
    pub statuses: Table<StatusDef>,
    pub boons: Table<BoonDef>,
    pub item_bases: Table<ItemBaseDef>,
    pub affixes: Table<AffixDef>,
    pub aspects: Table<AspectDef>,
    pub uniques: Table<UniqueDef>,
    pub materials: Table<MaterialDef>,
    pub gems: Table<GemDef>,
    pub recipes: Table<RecipeDef>,
    pub monsters: Table<MonsterDef>,
    pub tags: Table<TagDef>,
    pub elite_affixes: Table<EliteAffixDef>,
    pub looks: Table<LookDef>,
    pub site_kinds: Table<SiteKindDef>,
    pub zones: Table<ZoneDef>,
    pub areas: Table<AreaDef>,
    pub npcs: Table<NpcDef>,
    pub spawn_groups: Table<SpawnGroupDef>,
    pub paths: Table<PathDef>,
    pub houses: Table<HouseDef>,
    pub chapters: Table<ChapterDef>,
    pub flags: Table<FlagDef>,
    pub titles: Table<TitleDef>,
    pub cues: Table<CueDef>,
    pub quests: Table<QuestDef>,
    pub dialogues: Table<DialogueDef>,
    pub events: Table<EventDef>,
    pub bounties: Table<BountyDef>,
    pub puzzles: Table<PuzzleDef>,
    pub daily_pools: Table<DailyPoolDef>,
    pub mastery_boards: Table<MasteryBoardDef>,
    pub mastery_nodes: Table<MasteryNodeDef>,
    pub counters: Table<CounterDef>,
    pub spots: Table<SpotDef>,
    pub world_tiers: Table<WorldTierDef>,
    pub key_affixes: Table<KeyAffixDef>,
    pub bosses: Table<BossDef>,
    pub seasons: Table<SeasonDef>,
    pub item_sets: Table<ItemSetDef>,
    /// Tamer companions (`docs/content/variety.md`).
    pub pets: Table<PetDef>,
    /// The story companion's roles (mmo.md §13.10).
    pub companions: Table<CompanionDef>,
    /// Lore notebooks of torn pages (issue #195).
    pub notebooks: Table<NotebookDef>,
    /// Achievements (`content/achievements.json`, mmo.md §12.9).
    pub achievements: Table<AchievementDef>,
    pub clusters: Vec<ClusterDef>,
    pub item_rules: ItemRules,
    pub monster_rules: MonsterRules,
    pub progression: Progression,
    /// The warden's board: one entry per offer slot.
    pub board: Vec<BoardSlot>,
    /// Vendor stock and prices.
    pub vendors: VendorRules,
    /// How training spots fill.
    pub spot_rules: SpotRules,
    /// The rules of rifts.
    pub rifts: RiftRules,
    /// The rules of nemeses.
    pub nemesis: NemesisRules,
    /// The ink flood.
    pub ink_flood: InkFloodRules,
    /// Daily golden hour.
    pub golden_hour: GoldenHourRules,
    /// The scales and switches of fights between players.
    pub pvp: PvpRules,
    /// The hostile faction.
    pub scrapers: ScraperRules,
    /// The Register: 28-box daily attendance rewards (`content/register.json`).
    pub register: RegisterRules,
}

impl ContentDb {
    /// The resource rules of a character: its main branch's own, else its class's.
    pub fn resource_rules(
        &self,
        class: ids::ClassId,
        main: Option<ids::BranchId>,
    ) -> &[ResourceRule] {
        main.and_then(|b| self.branches.get(b.index()))
            .and_then(|b| b.resource_rules.as_deref())
            .or_else(|| {
                self.classes
                    .get(class.index())
                    .map(|c| c.resource.rules.as_slice())
            })
            .unwrap_or(&[])
    }
}

/// What went wrong loading `content.bin`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum DecodeError {
    Short,
    Magic,
    /// The file was built for another [`CONTENT_FORMAT_VERSION`]: run `pnpm generate`.
    Version(u32),
    /// The body does not match the header hash (a torn or edited file).
    Hash,
    Body,
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DecodeError::Short => f.write_str("content.bin is shorter than its header"),
            DecodeError::Magic => f.write_str("not a content.bin (bad magic)"),
            DecodeError::Version(v) => write!(
                f,
                "content.bin has format {v}, this build reads {CONTENT_FORMAT_VERSION}: run `pnpm generate`"
            ),
            DecodeError::Hash => f.write_str("content.bin body does not match its hash"),
            DecodeError::Body => f.write_str("content.bin body does not decode"),
        }
    }
}

/// FNV-1a, 64 bit: the content hash (`CONTENT_HASH`). Stable across platforms and builds.
pub const fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    h
}

/// Puts the header in front of a postcard body: the bytes of `content.bin`.
pub fn frame(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN + body.len());
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&CONTENT_FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&fnv1a64(body).to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// A loaded `content.bin`: the tables and the hash the client must match (`Hello`).
#[derive(Clone, PartialEq, Debug)]
pub struct Content {
    pub db: ContentDb,
    pub hash: u64,
}

impl Content {
    pub fn decode(bytes: &[u8]) -> Result<Content, DecodeError> {
        let (head, body) = bytes
            .split_at_checked(HEADER_LEN)
            .ok_or(DecodeError::Short)?;
        if head[0..4] != MAGIC {
            return Err(DecodeError::Magic);
        }
        let word = |i: usize| -> [u8; 4] { [head[i], head[i + 1], head[i + 2], head[i + 3]] };
        let version = u32::from_le_bytes(word(4));
        if version != CONTENT_FORMAT_VERSION {
            return Err(DecodeError::Version(version));
        }
        let (lo, hi) = (word(8), word(12));
        let hash = u64::from_le_bytes([lo[0], lo[1], lo[2], lo[3], hi[0], hi[1], hi[2], hi[3]]);
        if hash != fnv1a64(body) {
            return Err(DecodeError::Hash);
        }
        let db = postcard::from_bytes(body).map_err(|_| DecodeError::Body)?;
        Ok(Content { db, hash })
    }
}
