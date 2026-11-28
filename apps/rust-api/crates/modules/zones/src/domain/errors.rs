//! The refusals of the module, mapped to kernel error codes.

use rb_kernel_core::{AppError, FieldError, codes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZonesError {
    /// No such character of the member.
    NotFound,
    BadRegion,
    /// No instance had room and no game server could take a new one.
    NoRoom,
    /// The transfer token is unknown, expired, already used or not the member's (§7.2): the
    /// client enters through `/enter`.
    TransferGone,
    /// The character changed lease since the node wrote the transfer (another entry won).
    TransferStale,
    /// No arena match of that id has the member on its roster (§15.8).
    NoMatch,
    /// The target zone needs a higher level (§13.9).
    LevelGate {
        min_level: u16,
    },
}

impl From<ZonesError> for AppError {
    fn from(e: ZonesError) -> Self {
        match e {
            ZonesError::NotFound => AppError::not_found("no such character"),
            ZonesError::BadRegion => AppError::validation([FieldError::new(
                "body.region",
                "expected 1..32 chars [a-z0-9-]",
            )]),
            ZonesError::NoRoom => AppError::new(
                503,
                codes::TEMPORARILY_UNAVAILABLE,
                "no zone instance available",
            )
            .with_extra("retryAfterSeconds", 1),
            ZonesError::TransferGone => AppError::not_found("no such transfer"),
            ZonesError::NoMatch => AppError::not_found("no such arena match"),
            ZonesError::TransferStale => AppError::new(
                409,
                codes::RESOURCE_VERSION_CONFLICT,
                "the character entered elsewhere",
            ),
            ZonesError::LevelGate { min_level } => {
                AppError::new(403, codes::FORBIDDEN, "the zone needs a higher level")
                    .with_extra("minLevel", min_level)
            }
        }
    }
}
