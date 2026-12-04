//! Dense ids (mmo.md M5): a `u16` (text: `u32`) index into one table of the [`crate::ContentDb`].
//! Persistence keeps the string key (`ContentDb::<table>.key(id)`); the sim keeps the id.
//!
//! In `content.bin` (postcard) an id is its number. In the JSON sources it is the row's string
//! key, resolved by the author resolver of `rb_bin_content_gen` (feature `author`), so an unknown
//! key fails where it is written.

use core::fmt;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Every keyed namespace. A table's ids, its JSON file and its generated TS table share the name.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    Stat,
    Param,
    Text,
    Class,
    Skill,
    Passive,
    KeyPassive,
    /// One of a class's three branches (`content/branches.json`).
    Branch,
    Status,
    Boon,
    ItemBase,
    Affix,
    Aspect,
    Unique,
    Material,
    Gem,
    Recipe,
    Monster,
    Tag,
    EliteAffix,
    Look,
    SiteKind,
    Zone,
    Area,
    Npc,
    SpawnGroup,
    Path,
    House,
    Chapter,
    Flag,
    Title,
    Cue,
    Quest,
    Dialogue,
    Event,
    Bounty,
    Puzzle,
    DailyPool,
    MasteryBoard,
    MasteryNode,
    Counter,
    Spot,
    WorldTier,
    KeyAffix,
    Boss,
    Season,
    ItemSet,
    /// A tamer companion (`content/pets.json`).
    Pet,
    /// A role of the story companion (`content/companions.json`).
    Companion,
    /// A lore notebook of torn pages (`content/notebooks.json`).
    Notebook,
    /// An achievement (`content/achievements.json`).
    Achievement,
    /// A name local to the row being read: a quest's stage or a dialogue's node.
    Local,
}

impl Kind {
    /// Every kind with a table, in `ContentDb` order (not `Local`).
    pub const TABLES: [Kind; 51] = [
        Kind::Stat,
        Kind::Param,
        Kind::Text,
        Kind::Class,
        Kind::Skill,
        Kind::Passive,
        Kind::KeyPassive,
        Kind::Branch,
        Kind::Status,
        Kind::Boon,
        Kind::ItemBase,
        Kind::Affix,
        Kind::Aspect,
        Kind::Unique,
        Kind::Material,
        Kind::Gem,
        Kind::Recipe,
        Kind::Monster,
        Kind::Tag,
        Kind::EliteAffix,
        Kind::Look,
        Kind::SiteKind,
        Kind::Zone,
        Kind::Area,
        Kind::Npc,
        Kind::SpawnGroup,
        Kind::Path,
        Kind::House,
        Kind::Chapter,
        Kind::Flag,
        Kind::Title,
        Kind::Cue,
        Kind::Quest,
        Kind::Dialogue,
        Kind::Event,
        Kind::Bounty,
        Kind::Puzzle,
        Kind::DailyPool,
        Kind::MasteryBoard,
        Kind::MasteryNode,
        Kind::Counter,
        Kind::Spot,
        Kind::WorldTier,
        Kind::KeyAffix,
        Kind::Boss,
        Kind::Season,
        Kind::ItemSet,
        Kind::Pet,
        Kind::Companion,
        Kind::Notebook,
        Kind::Achievement,
    ];

    /// snake_case name: error messages, the text-key prefix and the generated TS table name.
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Stat => "stat",
            Kind::Param => "param",
            Kind::Text => "text",
            Kind::Class => "class",
            Kind::Skill => "skill",
            Kind::Passive => "passive",
            Kind::KeyPassive => "key_passive",
            Kind::Branch => "branch",
            Kind::Status => "status",
            Kind::Boon => "boon",
            Kind::ItemBase => "item_base",
            Kind::Affix => "affix",
            Kind::Aspect => "aspect",
            Kind::Unique => "unique",
            Kind::Material => "material",
            Kind::Gem => "gem",
            Kind::Recipe => "recipe",
            Kind::Monster => "monster",
            Kind::Tag => "tag",
            Kind::EliteAffix => "elite_affix",
            Kind::Look => "look",
            Kind::SiteKind => "site_kind",
            Kind::Zone => "zone",
            Kind::Area => "area",
            Kind::Npc => "npc",
            Kind::SpawnGroup => "spawn_group",
            Kind::Path => "path",
            Kind::House => "house",
            Kind::Chapter => "chapter",
            Kind::Flag => "flag",
            Kind::Title => "title",
            Kind::Cue => "cue",
            Kind::Quest => "quest",
            Kind::Dialogue => "dialogue",
            Kind::Event => "event",
            Kind::Bounty => "bounty",
            Kind::Puzzle => "puzzle",
            Kind::DailyPool => "daily_pool",
            Kind::MasteryBoard => "mastery_board",
            Kind::MasteryNode => "mastery_node",
            Kind::Counter => "counter",
            Kind::Spot => "spot",
            Kind::WorldTier => "world_tier",
            Kind::KeyAffix => "key_affix",
            Kind::Boss => "boss",
            Kind::Season => "season",
            Kind::ItemSet => "item_set",
            Kind::Pet => "pet",
            Kind::Companion => "companion",
            Kind::Notebook => "notebook",
            Kind::Achievement => "achievement",
            Kind::Local => "local",
        }
    }

    /// The largest id a table may hold.
    pub const fn max_id(self) -> u32 {
        match self {
            Kind::Text => u32::MAX,
            Kind::Local => u8::MAX as u32,
            _ => u16::MAX as u32,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Reads an id: its number in postcard, its key (through the author resolver) in JSON.
pub(crate) fn de_id<'de, D: Deserializer<'de>>(d: D, kind: Kind) -> Result<u32, D::Error> {
    if !d.is_human_readable() {
        return if kind.max_id() > u16::MAX as u32 {
            u32::deserialize(d)
        } else if kind == Kind::Local {
            u8::deserialize(d).map(u32::from)
        } else {
            u16::deserialize(d).map(u32::from)
        };
    }
    let key = String::deserialize(d)?;
    crate::author::resolve(kind, &key).map_err(D::Error::custom)
}

pub(crate) fn ser_id<S: Serializer>(s: S, kind: Kind, id: u32) -> Result<S::Ok, S::Error> {
    if s.is_human_readable() {
        return match crate::author::key_of(kind, id) {
            Some(key) => s.serialize_str(&key),
            None => s.serialize_u32(id),
        };
    }
    if kind.max_id() > u16::MAX as u32 {
        s.serialize_u32(id)
    } else if kind == Kind::Local {
        s.serialize_u8(id as u8)
    } else {
        s.serialize_u16(id as u16)
    }
}

macro_rules! content_id {
    ($(#[$m:meta])* $name:ident($int:ty) = $kind:expr) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        pub struct $name(pub $int);

        impl $name {
            pub const KIND: Kind = $kind;
            /// The row index in its table.
            #[inline]
            pub const fn index(self) -> usize {
                self.0 as usize
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                // The resolver and the postcard path both check the range.
                de_id(d, $kind).map(|v| Self(v as $int))
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                ser_id(s, $kind, u32::from(self.0))
            }
        }
    };
}

content_id!(StatId(u16) = Kind::Stat);
content_id!(
    /// A skill or monster-special parameter name (`coef`, `castTime`, …): `content/params.json`.
    ParamId(u16) = Kind::Param
);
content_id!(
    /// A key of `content/text/en.json`. The server holds keys, never prose.
    TextId(u32) = Kind::Text
);
content_id!(ClassId(u16) = Kind::Class);
content_id!(SkillId(u16) = Kind::Skill);
content_id!(PassiveId(u16) = Kind::Passive);
content_id!(KeyPassiveId(u16) = Kind::KeyPassive);
content_id!(
    /// A class branch (`content/branches.json`).
    BranchId(u16) = Kind::Branch
);
content_id!(StatusId(u16) = Kind::Status);
content_id!(BoonId(u16) = Kind::Boon);
content_id!(ItemBaseId(u16) = Kind::ItemBase);
content_id!(AffixId(u16) = Kind::Affix);
content_id!(AspectId(u16) = Kind::Aspect);
content_id!(UniqueId(u16) = Kind::Unique);
content_id!(ItemSetId(u16) = Kind::ItemSet);
content_id!(MaterialId(u16) = Kind::Material);
content_id!(GemId(u16) = Kind::Gem);
content_id!(RecipeId(u16) = Kind::Recipe);
content_id!(MonsterId(u16) = Kind::Monster);
content_id!(
    /// A monster family or role quests can target (`beast`, `inkbound`, `elder`): `content/tags.json`.
    TagId(u16) = Kind::Tag
);
content_id!(EliteAffixId(u16) = Kind::EliteAffix);
content_id!(LookId(u16) = Kind::Look);
content_id!(SiteKindId(u16) = Kind::SiteKind);
content_id!(ZoneId(u16) = Kind::Zone);
content_id!(SpotId(u16) = Kind::Spot);
content_id!(WorldTierId(u16) = Kind::WorldTier);
content_id!(KeyAffixId(u16) = Kind::KeyAffix);
content_id!(BossId(u16) = Kind::Boss);
content_id!(SeasonId(u16) = Kind::Season);
content_id!(
    /// A tamer companion kind (`content/pets.json`).
    PetId(u16) = Kind::Pet
);
content_id!(
    /// A lore notebook (`content/notebooks.json`).
    NotebookId(u16) = Kind::Notebook
);
content_id!(
    /// An achievement (`content/achievements.json`).
    AchievementId(u16) = Kind::Achievement
);
content_id!(AreaId(u16) = Kind::Area);
content_id!(NpcId(u16) = Kind::Npc);
content_id!(SpawnGroupId(u16) = Kind::SpawnGroup);
content_id!(PathId(u16) = Kind::Path);
content_id!(HouseId(u16) = Kind::House);
content_id!(ChapterId(u16) = Kind::Chapter);
content_id!(FlagId(u16) = Kind::Flag);
content_id!(TitleId(u16) = Kind::Title);
content_id!(CueId(u16) = Kind::Cue);
content_id!(QuestId(u16) = Kind::Quest);
content_id!(DialogueId(u16) = Kind::Dialogue);
content_id!(EventId(u16) = Kind::Event);
content_id!(BountyId(u16) = Kind::Bounty);
content_id!(PuzzleId(u16) = Kind::Puzzle);
content_id!(DailyPoolId(u16) = Kind::DailyPool);
content_id!(MasteryBoardId(u16) = Kind::MasteryBoard);
content_id!(MasteryNodeId(u16) = Kind::MasteryNode);
content_id!(
    /// A tally with a reset (`content/counters.json`): errand links today, open Spills.
    CounterId(u16) = Kind::Counter
);
content_id!(
    /// A quest stage or dialogue node, by its index in its row (≤ 255).
    LocalId(u8) = Kind::Local
);
