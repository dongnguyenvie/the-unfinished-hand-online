//! Academy houses: the 3 Studios Sepia, Graphite, and Chalk (`docs/specs/mmo.md` §11.4, §20.2).

use super::SocialError;

/// Minimum character level required for the sorting quest (§11.4, `content/houses.json`).
pub const HOUSE_MIN_LEVEL: u8 = 10;

/// Gold cost to change academy house once per season (§11.4).
pub const HOUSE_CHANGE_COST: i64 = 5_000;

/// The 3 Academy Houses (Studios). Persisted as `smallint` (`0..=2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum House {
    Sepia = 0,
    Graphite = 1,
    Chalk = 2,
}

impl House {
    pub const ALL: [House; 3] = [House::Sepia, House::Graphite, House::Chalk];

    pub fn parse(s: &str) -> Result<Self, SocialError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "sepia" => Ok(Self::Sepia),
            "graphite" => Ok(Self::Graphite),
            "chalk" => Ok(Self::Chalk),
            _ => Err(SocialError::UnknownHouse),
        }
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Sepia),
            1 => Some(Self::Graphite),
            2 => Some(Self::Chalk),
            _ => None,
        }
    }

    pub fn id(self) -> u8 {
        self as u8
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Sepia => "sepia",
            Self::Graphite => "graphite",
            Self::Chalk => "chalk",
        }
    }
}

/// House reputation tiers (§11.4: neutral -> honoured -> exalted).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepTier {
    Neutral,
    Honoured,
    Exalted,
}

impl RepTier {
    pub fn from_reputation(rep: i32) -> Self {
        if rep >= 5_000 {
            Self::Exalted
        } else if rep >= 1_000 {
            Self::Honoured
        } else {
            Self::Neutral
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Honoured => "honoured",
            Self::Exalted => "exalted",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn house_roundtrip() {
        for h in House::ALL {
            assert_eq!(House::parse(h.key()).unwrap(), h);
            assert_eq!(House::from_u8(h.id()), Some(h));
        }
        assert!(House::parse("obsidian").is_err());
        assert_eq!(House::from_u8(9), None);
    }

    #[test]
    fn rep_tiers() {
        assert_eq!(RepTier::from_reputation(0), RepTier::Neutral);
        assert_eq!(RepTier::from_reputation(999), RepTier::Neutral);
        assert_eq!(RepTier::from_reputation(1000), RepTier::Honoured);
        assert_eq!(RepTier::from_reputation(4999), RepTier::Honoured);
        assert_eq!(RepTier::from_reputation(5000), RepTier::Exalted);
    }
}
