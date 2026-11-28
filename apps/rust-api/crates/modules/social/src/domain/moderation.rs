//! Moderation domain types: reports, sanctions, and chat archive retention (§11.1, §11.5).

use super::SocialError;

/// Chat archive retention in days (`20261128100300_social_core.sql`).
pub const CHAT_RETENTION_DAYS: i64 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ReportReason {
    Harassment = 0,
    Spam = 1,
    Cheating = 2,
    Other = 3,
}

impl ReportReason {
    pub fn from_u8(v: u8) -> Result<Self, SocialError> {
        match v {
            0 => Ok(Self::Harassment),
            1 => Ok(Self::Spam),
            2 => Ok(Self::Cheating),
            3 => Ok(Self::Other),
            _ => Err(SocialError::Validation(
                "body.reason",
                "unknown report reason",
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ReportStatus {
    Open = 0,
    Resolved = 1,
    Dismissed = 2,
}

impl ReportStatus {
    pub fn from_u8(v: u8) -> Result<Self, SocialError> {
        match v {
            0 => Ok(Self::Open),
            1 => Ok(Self::Resolved),
            2 => Ok(Self::Dismissed),
            _ => Err(SocialError::Validation(
                "body.status",
                "unknown report status",
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SanctionKind {
    Mute = 0,
    Ban = 1,
}

impl SanctionKind {
    pub fn from_u8(v: u8) -> Result<Self, SocialError> {
        match v {
            0 => Ok(Self::Mute),
            1 => Ok(Self::Ban),
            _ => Err(SocialError::Validation(
                "body.kind",
                "unknown sanction kind",
            )),
        }
    }
}
