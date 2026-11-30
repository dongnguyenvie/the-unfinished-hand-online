//! Refusals of `rb_mod_social`, mapped to kernel error codes.

use rb_kernel_core::{AppError, FieldError, codes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocialError {
    NotFound(&'static str),
    Forbidden(&'static str),
    CharacterOnline,
    AlreadyInParty,
    PartyFull,
    InviteExpired,
    AlreadyInGuild,
    InvalidGuildName(&'static str),
    GuildNameTaken,
    InvalidGuildTag(&'static str),
    UnknownHouse,
    HouseAlreadySorted,
    HouseNotSorted,
    HouseLevelTooLow,
    HouseChangeCooldown,
    HouseMismatch,
    /// A seasonal and an eternal character (M16).
    RealmMismatch,
    InsufficientGold,
    AlreadyFriends,
    /// Ours (`true`) or theirs is full.
    FriendLimit(bool),
    FriendRequestsFull,
    FriendRequestPending,
    Validation(&'static str, &'static str),
}

impl From<SocialError> for AppError {
    fn from(e: SocialError) -> Self {
        match e {
            SocialError::NotFound(msg) => AppError::not_found(msg),
            SocialError::Forbidden(msg) => AppError::forbidden(codes::FORBIDDEN, msg),
            SocialError::CharacterOnline => AppError::conflict(
                codes::CHARACTER_ONLINE,
                "the character is in the world; leave it first",
            ),
            SocialError::AlreadyInParty => {
                AppError::conflict(codes::ALREADY_IN_PARTY, "character is already in a party")
            }
            SocialError::PartyFull => {
                AppError::conflict(codes::PARTY_FULL, "party is at maximum capacity")
            }
            SocialError::InviteExpired => {
                AppError::conflict(codes::INVITE_EXPIRED, "invite has expired")
            }
            SocialError::AlreadyInGuild => {
                AppError::conflict(codes::ALREADY_IN_GUILD, "character is already in a guild")
            }
            SocialError::InvalidGuildName(why) => {
                AppError::new(422, codes::INVALID_GUILD_NAME, "invalid guild name")
                    .with_details([FieldError::new("body.name", why)])
            }
            SocialError::GuildNameTaken => {
                AppError::conflict(codes::GUILD_NAME_TAKEN, "the guild name is taken")
            }
            SocialError::InvalidGuildTag(why) => {
                AppError::new(422, codes::INVALID_GUILD_TAG, "invalid guild tag")
                    .with_details([FieldError::new("body.tag", why)])
            }
            SocialError::UnknownHouse => {
                AppError::validation([FieldError::new("body.house", "unknown academy house")])
            }
            SocialError::HouseAlreadySorted => AppError::conflict(
                codes::HOUSE_ALREADY_SORTED,
                "character is already sorted into a house",
            ),
            SocialError::HouseNotSorted => AppError::conflict(
                codes::HOUSE_MISMATCH,
                "character has not been sorted into a house yet",
            ),
            SocialError::HouseLevelTooLow => AppError::conflict(
                codes::HOUSE_LEVEL_TOO_LOW,
                "character must reach level 10 before sorting",
            ),
            SocialError::HouseChangeCooldown => AppError::conflict(
                codes::HOUSE_CHANGE_COOLDOWN,
                "house may only be changed once per season",
            ),
            SocialError::HouseMismatch => AppError::conflict(
                codes::HOUSE_MISMATCH,
                "character belongs to a different academy house",
            ),
            SocialError::RealmMismatch => AppError::conflict(
                codes::REALM_MISMATCH,
                "seasonal and eternal characters cannot party together",
            ),
            SocialError::InsufficientGold => AppError::conflict(
                codes::INSUFFICIENT_GOLD,
                "not enough gold for this operation",
            ),
            SocialError::AlreadyFriends => {
                AppError::conflict(codes::ALREADY_FRIENDS, "the characters are already friends")
            }
            SocialError::FriendLimit(ours) => AppError::conflict(
                codes::FRIEND_LIMIT,
                if ours {
                    "your friend list is full"
                } else {
                    "their friend list is full"
                },
            ),
            SocialError::FriendRequestsFull => AppError::conflict(
                codes::FRIEND_REQUESTS_FULL,
                "too many friend requests are waiting",
            ),
            SocialError::FriendRequestPending => AppError::conflict(
                codes::FRIEND_REQUEST_PENDING,
                "a friend request is already waiting",
            ),
            SocialError::Validation(field, msg) => {
                AppError::validation([FieldError::new(field, msg)])
            }
        }
    }
}
