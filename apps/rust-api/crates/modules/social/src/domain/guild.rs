//! Guild domain rules (`docs/specs/mmo.md` §11.3).

use unicode_normalization::UnicodeNormalization;

use super::SocialError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum GuildRank {
    Leader = 0,
    Officer = 1,
    Member = 2,
    Recruit = 3,
}

impl GuildRank {
    pub fn from_u8(v: u8) -> Result<Self, SocialError> {
        match v {
            0 => Ok(Self::Leader),
            1 => Ok(Self::Officer),
            2 => Ok(Self::Member),
            3 => Ok(Self::Recruit),
            _ => Err(SocialError::Validation("body.rank", "unknown guild rank")),
        }
    }

    pub fn can_invite(self) -> bool {
        matches!(self, Self::Leader | Self::Officer)
    }

    pub fn can_kick(self, target: Self) -> bool {
        match self {
            Self::Leader => target != Self::Leader,
            Self::Officer => matches!(target, Self::Member | Self::Recruit),
            _ => false,
        }
    }
}

/// Validates and normalizes a guild name: 3..=24 chars, returns `(display, name_key)`.
pub fn normalize_guild_name(raw: &str) -> Result<(String, String), SocialError> {
    let display: String = raw.nfkc().collect::<String>().trim().to_owned();
    let len = display.chars().count();
    if !(3..=24).contains(&len) {
        return Err(SocialError::InvalidGuildName(
            "guild name must be 3 to 24 characters",
        ));
    }
    if !display
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '\''))
    {
        return Err(SocialError::InvalidGuildName(
            "guild name may only contain letters, digits, spaces, - and '",
        ));
    }
    let key = display.to_lowercase();
    Ok((display, key))
}

/// Validates a guild tag: 2..=5 ASCII alphanumeric uppercase characters.
pub fn validate_guild_tag(raw: &str) -> Result<String, SocialError> {
    let trimmed = raw.trim();
    if !(2..=5).contains(&trimmed.len()) || !trimmed.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(SocialError::InvalidGuildTag(
            "guild tag must be 2 to 5 ASCII alphanumeric characters",
        ));
    }
    Ok(trimmed.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guild_name_and_tag() {
        let (disp, key) = normalize_guild_name("  Ink Blades ").unwrap();
        assert_eq!(disp, "Ink Blades");
        assert_eq!(key, "ink blades");
        assert!(normalize_guild_name("ab").is_err());
        assert_eq!(validate_guild_tag("ink").unwrap(), "INK");
        assert!(validate_guild_tag("a").is_err());
        assert!(validate_guild_tag("TOOLONG").is_err());
    }
}
