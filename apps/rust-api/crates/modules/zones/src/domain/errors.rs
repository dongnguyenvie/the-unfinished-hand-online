//! The refusals of the module, mapped to kernel error codes.

use rb_kernel_core::{AppError, FieldError, codes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZonesError {
    /// No such character of the member.
    NotFound,
    BadRegion,
    /// No instance had room and no game server could take a new one.
    NoRoom,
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
        }
    }
}
