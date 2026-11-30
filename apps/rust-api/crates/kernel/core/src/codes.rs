//! Error codes: the stable strings of the modules plus the transport codes of the HTTP layer.
//! Clients branch on them.

// ---- Transport: produced by the HTTP layer itself, not by a module.
/// `INTERNAL`.
pub const INTERNAL: &str = "INTERNAL";
/// `VALIDATION_FAILED`.
pub const VALIDATION_FAILED: &str = "VALIDATION_FAILED";
/// `BAD_REQUEST`.
pub const BAD_REQUEST: &str = "BAD_REQUEST";
/// `UNAUTHENTICATED`.
pub const UNAUTHENTICATED: &str = "UNAUTHENTICATED";
/// `FORBIDDEN`.
pub const FORBIDDEN: &str = "FORBIDDEN";
/// `METHOD_NOT_ALLOWED`.
pub const METHOD_NOT_ALLOWED: &str = "METHOD_NOT_ALLOWED";
/// `NOT_ACCEPTABLE`.
pub const NOT_ACCEPTABLE: &str = "NOT_ACCEPTABLE";
/// `PAYLOAD_TOO_LARGE`.
pub const PAYLOAD_TOO_LARGE: &str = "PAYLOAD_TOO_LARGE";
/// `UNSUPPORTED_MEDIA_TYPE`.
pub const UNSUPPORTED_MEDIA_TYPE: &str = "UNSUPPORTED_MEDIA_TYPE";

// ---- Generic: any module may refuse with these.
/// `NOT_FOUND`.
pub const NOT_FOUND: &str = "NOT_FOUND";
/// `RATE_LIMITED`.
pub const RATE_LIMITED: &str = "RATE_LIMITED";
/// `TOO_MANY_ATTEMPTS`.
pub const TOO_MANY_ATTEMPTS: &str = "TOO_MANY_ATTEMPTS";
/// `TEMPORARILY_UNAVAILABLE`.
pub const TEMPORARILY_UNAVAILABLE: &str = "TEMPORARILY_UNAVAILABLE";
/// `OPERATION_IN_PROGRESS`.
pub const OPERATION_IN_PROGRESS: &str = "OPERATION_IN_PROGRESS";
/// `PERMISSION_REQUIRED`.
pub const PERMISSION_REQUIRED: &str = "PERMISSION_REQUIRED";
/// `RESOURCE_VERSION_CONFLICT`.
pub const RESOURCE_VERSION_CONFLICT: &str = "RESOURCE_VERSION_CONFLICT";
/// `ONBOARDING_REQUIRED`.
pub const ONBOARDING_REQUIRED: &str = "ONBOARDING_REQUIRED";
/// `TEXT_CONTACT_INFO`.
pub const TEXT_CONTACT_INFO: &str = "TEXT_CONTACT_INFO";

// ---- Accounts: member sign-in and the account itself.
/// `INVALID_EMAIL`.
pub const INVALID_EMAIL: &str = "INVALID_EMAIL";
/// `INVALID_PHONE`.
pub const INVALID_PHONE: &str = "INVALID_PHONE";
/// `PHONE_COUNTRY_NOT_ALLOWED`.
pub const PHONE_COUNTRY_NOT_ALLOWED: &str = "PHONE_COUNTRY_NOT_ALLOWED";
/// `OTP_EXPIRED`.
pub const OTP_EXPIRED: &str = "OTP_EXPIRED";
/// `OTP_INVALID`.
pub const OTP_INVALID: &str = "OTP_INVALID";
/// `OTP_LOCKED`.
pub const OTP_LOCKED: &str = "OTP_LOCKED";
/// `OTP_COOLDOWN`.
pub const OTP_COOLDOWN: &str = "OTP_COOLDOWN";
/// `INVALID_ID_TOKEN`.
pub const INVALID_ID_TOKEN: &str = "INVALID_ID_TOKEN";
/// `IDENTITY_IN_USE`.
pub const IDENTITY_IN_USE: &str = "IDENTITY_IN_USE";
/// `CONSENT_REQUIRED`.
pub const CONSENT_REQUIRED: &str = "CONSENT_REQUIRED";
/// `CONSENT_OUTDATED`.
pub const CONSENT_OUTDATED: &str = "CONSENT_OUTDATED";
/// `SESSION_REVOKED`.
pub const SESSION_REVOKED: &str = "SESSION_REVOKED";
/// `ACCOUNT_SUSPENDED`.
pub const ACCOUNT_SUSPENDED: &str = "ACCOUNT_SUSPENDED";
/// `ACCOUNT_BANNED`.
pub const ACCOUNT_BANNED: &str = "ACCOUNT_BANNED";
/// `ACCOUNT_PENDING_DELETION`.
pub const ACCOUNT_PENDING_DELETION: &str = "ACCOUNT_PENDING_DELETION";
/// `INVALID_FIRST_NAME`.
pub const INVALID_FIRST_NAME: &str = "INVALID_FIRST_NAME";
/// `ONBOARDING_INCOMPLETE`.
pub const ONBOARDING_INCOMPLETE: &str = "ONBOARDING_INCOMPLETE";
/// `LAST_IDENTITY`.
pub const LAST_IDENTITY: &str = "LAST_IDENTITY";
/// `RESTORE_UNAVAILABLE`.
pub const RESTORE_UNAVAILABLE: &str = "RESTORE_UNAVAILABLE";
/// `EXPORT_RATE_LIMITED`.
pub const EXPORT_RATE_LIMITED: &str = "EXPORT_RATE_LIMITED";
/// `EXPORT_NOT_READY`.
pub const EXPORT_NOT_READY: &str = "EXPORT_NOT_READY";
/// `EXPORT_EXPIRED`.
pub const EXPORT_EXPIRED: &str = "EXPORT_EXPIRED";
/// `INVALID_USERNAME`: a username that breaks the rules, is reserved or is blocked.
pub const INVALID_USERNAME: &str = "INVALID_USERNAME";
/// `USERNAME_TAKEN`.
pub const USERNAME_TAKEN: &str = "USERNAME_TAKEN";
/// `INVALID_CREDENTIALS`.
pub const INVALID_CREDENTIALS: &str = "INVALID_CREDENTIALS";
/// `ADMIN_LOCKED`.
pub const ADMIN_LOCKED: &str = "ADMIN_LOCKED";
/// `INVALID_TOTP`.
pub const INVALID_TOTP: &str = "INVALID_TOTP";
/// `CHALLENGE_EXPIRED`.
pub const CHALLENGE_EXPIRED: &str = "CHALLENGE_EXPIRED";
/// `TOTP_ALREADY_ENROLLED`.
pub const TOTP_ALREADY_ENROLLED: &str = "TOTP_ALREADY_ENROLLED";
/// `TOTP_SETUP_REQUIRED`.
pub const TOTP_SETUP_REQUIRED: &str = "TOTP_SETUP_REQUIRED";
/// `WEAK_PASSWORD`.
pub const WEAK_PASSWORD: &str = "WEAK_PASSWORD";
/// `EMAIL_IN_USE`.
pub const EMAIL_IN_USE: &str = "EMAIL_IN_USE";
/// `SELF_CHANGE`.
pub const SELF_CHANGE: &str = "SELF_CHANGE";
/// `LAST_ADMIN`.
pub const LAST_ADMIN: &str = "LAST_ADMIN";
/// `INVALID_ROLE`.
pub const INVALID_ROLE: &str = "INVALID_ROLE";
/// `PASSWORD_CHANGE_REQUIRED`.
pub const PASSWORD_CHANGE_REQUIRED: &str = "PASSWORD_CHANGE_REQUIRED";
/// `INVALID_RANGE`.
pub const INVALID_RANGE: &str = "INVALID_RANGE";
/// `UPGRADE_REQUIRED`.
pub const UPGRADE_REQUIRED: &str = "UPGRADE_REQUIRED";
/// `MAINTENANCE`.
pub const MAINTENANCE: &str = "MAINTENANCE";
/// `INVALID_VERSION`.
pub const INVALID_VERSION: &str = "INVALID_VERSION";
/// `VERSION_EXISTS`.
pub const VERSION_EXISTS: &str = "VERSION_EXISTS";
/// `INVALID_CURSOR`.
pub const INVALID_CURSOR: &str = "INVALID_CURSOR";

// ---- Matchmaking (docs/specs/server.md §5.9).
/// `ALREADY_QUEUED`.
pub const ALREADY_QUEUED: &str = "ALREADY_QUEUED";
/// `UNKNOWN_MODE`.
pub const UNKNOWN_MODE: &str = "UNKNOWN_MODE";
/// `NOT_QUEUED`.
pub const NOT_QUEUED: &str = "NOT_QUEUED";
/// `MATCH_NOT_LIVE`.
pub const MATCH_NOT_LIVE: &str = "MATCH_NOT_LIVE";

// ---- Characters (docs/specs/mmo.md §4).
/// `INVALID_CHARACTER_NAME`.
pub const INVALID_CHARACTER_NAME: &str = "INVALID_CHARACTER_NAME";
/// `NAME_TAKEN`.
pub const NAME_TAKEN: &str = "NAME_TAKEN";
/// `UNKNOWN_CLASS`.
pub const UNKNOWN_CLASS: &str = "UNKNOWN_CLASS";
/// `CHARACTER_LIMIT`.
pub const CHARACTER_LIMIT: &str = "CHARACTER_LIMIT";
/// `CHARACTER_ONLINE`.
pub const CHARACTER_ONLINE: &str = "CHARACTER_ONLINE";
/// `CHARACTER_OFFLINE`.
pub const CHARACTER_OFFLINE: &str = "CHARACTER_OFFLINE";
/// `REALM_MISMATCH`: a seasonal and an eternal character may not meet (M16).
pub const REALM_MISMATCH: &str = "REALM_MISMATCH";
/// `SEASON_ENDED`: the character's season has ended; it moves to the eternal realm shortly.
pub const SEASON_ENDED: &str = "SEASON_ENDED";
/// `NO_SEASON`: no season is open.
pub const NO_SEASON: &str = "NO_SEASON";
/// `NOT_REACHED`: a season journey goal the character has not reached.
pub const NOT_REACHED: &str = "NOT_REACHED";
/// `ALREADY_CLAIMED`.
pub const ALREADY_CLAIMED: &str = "ALREADY_CLAIMED";

// ---- Social (docs/specs/mmo.md §11).
/// `ALREADY_IN_PARTY`.
pub const ALREADY_IN_PARTY: &str = "ALREADY_IN_PARTY";
/// `PARTY_FULL`.
pub const PARTY_FULL: &str = "PARTY_FULL";
/// `ALREADY_IN_GUILD`.
pub const ALREADY_IN_GUILD: &str = "ALREADY_IN_GUILD";
/// `INVALID_GUILD_NAME`.
pub const INVALID_GUILD_NAME: &str = "INVALID_GUILD_NAME";
/// `GUILD_NAME_TAKEN`.
pub const GUILD_NAME_TAKEN: &str = "GUILD_NAME_TAKEN";
/// `INVALID_GUILD_TAG`.
pub const INVALID_GUILD_TAG: &str = "INVALID_GUILD_TAG";
/// `HOUSE_ALREADY_SORTED`.
pub const HOUSE_ALREADY_SORTED: &str = "HOUSE_ALREADY_SORTED";
/// `HOUSE_LEVEL_TOO_LOW`.
pub const HOUSE_LEVEL_TOO_LOW: &str = "HOUSE_LEVEL_TOO_LOW";
/// `HOUSE_CHANGE_COOLDOWN`.
pub const HOUSE_CHANGE_COOLDOWN: &str = "HOUSE_CHANGE_COOLDOWN";
/// `HOUSE_MISMATCH`.
pub const HOUSE_MISMATCH: &str = "HOUSE_MISMATCH";
/// `INSUFFICIENT_GOLD`.
pub const INSUFFICIENT_GOLD: &str = "INSUFFICIENT_GOLD";
/// `INVITE_EXPIRED`.
pub const INVITE_EXPIRED: &str = "INVITE_EXPIRED";
/// `ALREADY_FRIENDS`.
pub const ALREADY_FRIENDS: &str = "ALREADY_FRIENDS";
/// `FRIEND_LIMIT`: one of the two lists is full.
pub const FRIEND_LIMIT: &str = "FRIEND_LIMIT";
/// `FRIEND_REQUESTS_FULL`: too many requests are waiting.
pub const FRIEND_REQUESTS_FULL: &str = "FRIEND_REQUESTS_FULL";
/// `FRIEND_REQUEST_PENDING`: the same request is already waiting.
pub const FRIEND_REQUEST_PENDING: &str = "FRIEND_REQUEST_PENDING";
