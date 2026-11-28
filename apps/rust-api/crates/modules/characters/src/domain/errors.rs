//! The refusals of the module, mapped to kernel error codes.

use rb_kernel_core::{AppError, FieldError, codes};

use super::NameError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CharactersError {
    NotFound,
    BadName(NameError),
    NameTaken,
    UnknownClass,
    UnknownLook,
    /// [`super::MAX_PER_REALM`] live characters already.
    Limit,
    /// A node holds the character (`mmo:online:<id>`): the API never edits a live one (§16.2).
    Online,
    /// No node holds the character: a GM command has nobody to reach (P31).
    Offline,
    /// The handoff save waits for an earlier save still in the queue (P20, M17): try again
    /// shortly.
    SavePending,
    /// The character's season has ended: it waits for `season.merge` (P26).
    SeasonEnded,
    /// No season is open (P26).
    NoSeason,
    /// A season journey goal the character has not reached.
    NotReached,
    /// A season reward taken before.
    AlreadyClaimed,
}

impl From<CharactersError> for AppError {
    fn from(e: CharactersError) -> Self {
        match e {
            CharactersError::NotFound => AppError::not_found("no such character"),
            CharactersError::BadName(why) => {
                AppError::new(422, codes::INVALID_CHARACTER_NAME, "invalid character name")
                    .with_details([FieldError::new("body.name", why.message())])
            }
            CharactersError::NameTaken => {
                AppError::conflict(codes::NAME_TAKEN, "the name is taken")
            }
            CharactersError::UnknownClass => {
                AppError::new(422, codes::UNKNOWN_CLASS, "unknown or locked class")
                    .with_details([FieldError::new("body.class", "unknown or locked class")])
            }
            CharactersError::UnknownLook => AppError::validation([FieldError::new(
                "body.look",
                "unknown look: tunic, hair, face, hair style or cloak",
            )]),
            CharactersError::Limit => AppError::conflict(
                codes::CHARACTER_LIMIT,
                "the account has the most characters it may have",
            ),
            CharactersError::Online => AppError::conflict(
                codes::CHARACTER_ONLINE,
                "the character is in the world; leave it first",
            ),
            CharactersError::Offline => AppError::conflict(
                codes::CHARACTER_OFFLINE,
                "the character is not in the world",
            ),
            CharactersError::SavePending => AppError::conflict(
                codes::OPERATION_IN_PROGRESS,
                "the last save is still being written; try again in a moment",
            ),
            CharactersError::SeasonEnded => AppError::conflict(
                codes::SEASON_ENDED,
                "the season has ended; the character joins the eternal realm shortly",
            ),
            CharactersError::NoSeason => AppError::conflict(codes::NO_SEASON, "no season is open"),
            CharactersError::NotReached => {
                AppError::conflict(codes::NOT_REACHED, "the goal is not reached yet")
            }
            CharactersError::AlreadyClaimed => {
                AppError::conflict(codes::ALREADY_CLAIMED, "the reward was taken before")
            }
        }
    }
}
