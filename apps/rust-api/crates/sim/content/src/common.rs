//! Closed sets shared by many tables. Code matches on these, so they are enums, not tables.

use serde::{Deserialize, Serialize};

macro_rules! closed {
    ($(#[$m:meta])* $name:ident { $($v:ident),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($v),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];
        }
    };
}
pub(crate) use closed;

closed!(Attr {
    Might,
    Grace,
    Vigor,
    Mind
});
closed!(Element {
    Physical,
    Fire,
    Frost,
    Storm,
    Poison,
    Shadow
});
closed!(Rarity {
    Common,
    Magic,
    Rare,
    Legendary,
    Unique
});
closed!(
    /// Item base slot (the reference's `BaseSlot`).
    BaseSlot { Helm, Chest, Gloves, Legs, Boots, Amulet, Ring, Weapon, Offhand, Mount }
);

impl BaseSlot {
    /// The socket cap of the slot (`mmo.md` §13.4); a two-handed weapon holds one more. The sim
    /// and the client's generated `ITEM_BASE_SOCKETS` both read it.
    #[inline]
    pub const fn sockets(self, two_handed: bool) -> u8 {
        match self {
            Self::Chest => 3,
            Self::Weapon => {
                if two_handed {
                    3
                } else {
                    2
                }
            }
            Self::Helm | Self::Legs | Self::Offhand => 2,
            Self::Gloves | Self::Boots | Self::Amulet | Self::Ring => 1,
            Self::Mount => 0,
        }
    }
}
closed!(
    /// Slot groups an affix or aspect can roll on.
    SlotGroup { Helm, Chest, Gloves, Legs, Boots, Amulet, Ring, Weapon, Offhand, Armor, Jewelry, Any }
);
closed!(ItemKind {
    Weapon,
    Offhand,
    Armor,
    Jewelry,
    Mount
});
closed!(SkillCategory {
    Basic,
    Core,
    Defensive,
    Mobility,
    Mastery,
    Ultimate
});
closed!(
    /// Passive-tree clusters: the categories plus the key passives.
    Cluster { Basic, Core, Defensive, Mobility, Mastery, Ultimate, Key }
);
closed!(
    /// The reference's `SkillTag`: categories, delivery kinds and elements; `minion` marks a tamer
    /// skill that summons, commands or empowers companions.
    SkillTag {
        Basic, Core, Defensive, Mobility, Mastery, Ultimate,
        Melee, Ranged, Projectile, Area, Movement, Shout, Trap, Buff, Heal,
        Physical, Fire, Frost, Storm, Poison, Shadow,
        Minion,
    }
);
closed!(Difficulty {
    Story,
    Normal,
    Veteran,
    Nightmare
});
closed!(MonsterRank {
    Normal,
    Elite,
    Boss
});
closed!(
    /// NPC roles (mmo.md §14): what an NPC's interaction opens.
    NpcRole { Smith, Alchemist, Warden, Stash, Tinker, Sage, Jeweller, MarketClerk, Guard, QuestGiver, Townsfolk }
);
closed!(
    /// PvP policy of a zone or area (mmo.md §15.2). `Duel` is a duel ground: only accepted duels hurt.
    PvpPolicy { Safe, Normal, War, Pve, Arena, Duel }
);

/// sRGB colour, 0..=255 per channel, as the reference writes pencils.
pub type Rgb = [u8; 3];

/// A closed `[lo, hi]` range.
pub type Range = [f32; 2];
