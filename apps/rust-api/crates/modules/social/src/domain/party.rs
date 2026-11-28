//! Party and raid domain rules (`docs/specs/mmo.md` §11.2).

use super::SocialError;

/// Maximum members in a standard party (§11.2).
pub const PARTY_MAX: usize = 5;

/// Maximum members in a raid (§11.2).
pub const RAID_MAX: usize = 20;

/// Invite lifetime in seconds (5 minutes).
pub const INVITE_TTL_SECS: i64 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PartyKind {
    Party = 0,
    Raid = 1,
}

impl PartyKind {
    pub fn from_u8(v: u8) -> Result<Self, SocialError> {
        match v {
            0 => Ok(Self::Party),
            1 => Ok(Self::Raid),
            _ => Err(SocialError::Validation("body.kind", "unknown party kind")),
        }
    }

    pub fn max_members(self) -> usize {
        match self {
            Self::Party => PARTY_MAX,
            Self::Raid => RAID_MAX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LootRule {
    FreeForAll = 0,
    RoundRobin = 1,
    MasterLooter = 2,
}

impl LootRule {
    pub fn from_u8(v: u8) -> Result<Self, SocialError> {
        match v {
            0 => Ok(Self::FreeForAll),
            1 => Ok(Self::RoundRobin),
            2 => Ok(Self::MasterLooter),
            _ => Err(SocialError::Validation(
                "body.lootRule",
                "unknown loot rule",
            )),
        }
    }
}
