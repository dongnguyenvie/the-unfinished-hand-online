//! Username and password rules (docs/specs/mmo.md §3.1): the username shape and its blocked names,
//! the password strength check, the lockout schedule and the cache keys of the password flows.

use std::time::Duration;

use chrono::{DateTime, Utc};

/// A row of `credentials`: the username and the password of a member, either may be missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credential {
    pub user_id: String,
    /// As typed at sign-up (case kept for display).
    pub username: Option<String>,
    pub password_hash: Option<String>,
    pub password_changed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Shortest and longest username.
pub const USERNAME_MIN: usize = 3;
pub const USERNAME_MAX: usize = 20;
/// Shortest and longest password, in characters.
pub const PASSWORD_MIN: usize = 8;
pub const PASSWORD_MAX: usize = 128;

/// Wrong passwords per account (or unknown identifier) before the lockout starts.
pub const FREE_FAILURES: i64 = 5;
/// The failure counter forgets after this long without a failure.
pub const FAILURE_WINDOW: Duration = Duration::from_secs(60 * 60);
/// The first lockout; each further failure doubles it up to [`LOCK_MAX`].
pub const LOCK_BASE: Duration = Duration::from_secs(30);
pub const LOCK_MAX: Duration = Duration::from_secs(15 * 60);
/// `signInWithPassword` calls per client address and window (the per-IP limit).
pub const PASSWORD_SIGN_IN_PER_IP: u32 = 20;
/// Sign-ups (username or email) per client address and hour.
pub const SIGN_UPS_PER_IP_PER_HOUR: u32 = 10;

/// The users.email of a member who signed up with a username alone; never shown (`.invalid`).
pub const USERNAME_EMAIL_SUFFIX: &str = "@username.invalid";

/// Names nobody may take: staff, the game and words a player could mistake for the system.
const RESERVED: &[&str] = &[
    "admin",
    "administrator",
    "root",
    "system",
    "sysadmin",
    "server",
    "support",
    "help",
    "helpdesk",
    "staff",
    "team",
    "official",
    "mod",
    "mods",
    "moderator",
    "gm",
    "gamemaster",
    "game_master",
    "dev",
    "developer",
    "owner",
    "bot",
    "null",
    "undefined",
    "nobody",
    "anonymous",
    "guest",
    "me",
    "you",
    "everyone",
    "here",
    "all",
    "brushwild",
    "security",
    "billing",
    "noreply",
    "no_reply",
    "postmaster",
    "webmaster",
    "abuse",
];

/// Parts that make a username reserved wherever they appear.
const RESERVED_PARTS: &[&str] = &["admin", "brushwild", "moderator", "gamemaster", "official"];

/// Offensive words blocked anywhere in the name (after undoing leetspeak and dropping `_`). Kept to
/// words long or rare enough not to catch innocent names.
const PROFANE_PARTS: &[&str] = &[
    "fuck", "shit", "cunt", "nigg", "fagg", "bitch", "whore", "slut", "nazi", "hitler", "porn",
    "penis", "vagina", "pussy", "dildo", "asshole", "bastard", "retard", "jizz", // English
    "ditme", "dume", "dcm", "dmm", "vcl", "concac", "cailon", "occho", "dmvl",
    "ditbo", // Vietnamese
];

/// Offensive words blocked only as a whole name or a whole `_` part (too short for a substring).
const PROFANE_WORDS: &[&str] = &[
    "ass", "fag", "dick", "cock", "cum", "fuk", "wank", "dit", "lon", "cac", "buoi", "deo", "dm",
    "cl", "vl", "cc", "dkm", "clm",
];

const COMMON_PASSWORDS: &str = include_str!("common_passwords.txt");

/// Why a username is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsernameProblem {
    /// Not 3–20 of `A-Z a-z 0-9 _`.
    Shape,
    Reserved,
    Blocked,
}

impl UsernameProblem {
    /// The `reason` of the `INVALID_USERNAME` answer.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::Reserved => "reserved",
            Self::Blocked => "blocked",
        }
    }
}

/// The unique form of a username: lower case.
pub fn username_key(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

/// Undoes common leetspeak and drops `_`, for the blocked-word check.
fn deleet(key: &str) -> String {
    key.chars()
        .filter(|c| *c != '_')
        .map(|c| match c {
            '0' => 'o',
            '1' => 'i',
            '3' => 'e',
            '4' => 'a',
            '5' => 's',
            '7' => 't',
            '8' => 'b',
            '9' => 'g',
            c => c,
        })
        .collect()
}

/// Checks a username: the trimmed name when it may be taken.
pub fn check_username(raw: &str) -> Result<String, UsernameProblem> {
    let name = raw.trim();
    let n = name.chars().count();
    if !(USERNAME_MIN..=USERNAME_MAX).contains(&n)
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(UsernameProblem::Shape);
    }
    let key = username_key(name);
    let flat = deleet(&key);
    if RESERVED.contains(&key.as_str())
        || RESERVED.contains(&flat.as_str())
        || RESERVED_PARTS.iter().any(|p| flat.contains(p))
    {
        return Err(UsernameProblem::Reserved);
    }
    let words = key.split('_').filter(|w| !w.is_empty()).map(deleet);
    if PROFANE_PARTS.iter().any(|p| flat.contains(p))
        || PROFANE_WORDS.contains(&flat.as_str())
        || words
            .into_iter()
            .any(|w| PROFANE_WORDS.contains(&w.as_str()))
    {
        return Err(UsernameProblem::Blocked);
    }
    Ok(name.to_owned())
}

/// Why a password is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordProblem {
    TooShort,
    TooLong,
    /// On the common-password list.
    Common,
    /// The username or the email (or its local part) itself.
    Personal,
}

impl PasswordProblem {
    /// The `reason` of the `WEAK_PASSWORD` answer.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TooShort => "too_short",
            Self::TooLong => "too_long",
            Self::Common => "common",
            Self::Personal => "personal",
        }
    }
}

/// Whether `password` is on the common list (case-insensitive).
pub fn is_common_password(password: &str) -> bool {
    let p = password.to_lowercase();
    COMMON_PASSWORDS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .any(|l| l.trim() == p)
}

/// Checks a new password against the length rule, the common list and the account's own names.
pub fn check_password(password: &str, personal: &[&str]) -> Result<(), PasswordProblem> {
    let n = password.chars().count();
    if n < PASSWORD_MIN {
        return Err(PasswordProblem::TooShort);
    }
    if n > PASSWORD_MAX {
        return Err(PasswordProblem::TooLong);
    }
    if is_common_password(password) {
        return Err(PasswordProblem::Common);
    }
    let p = password.to_lowercase();
    for s in personal {
        let s = s.trim().to_lowercase();
        let local = s.split_once('@').map_or(s.as_str(), |(l, _)| l);
        if !s.is_empty() && (p == s || (local.chars().count() >= 3 && p == local)) {
            return Err(PasswordProblem::Personal);
        }
    }
    Ok(())
}

/// The lockout after `failures` wrong passwords in the window: none for the first
/// [`FREE_FAILURES`], then [`LOCK_BASE`] doubled per further failure, at most [`LOCK_MAX`].
pub fn lock_for(failures: i64) -> Option<Duration> {
    if failures < FREE_FAILURES {
        return None;
    }
    let doublings = u32::try_from(failures - FREE_FAILURES)
        .unwrap_or(u32::MAX)
        .min(10);
    let secs = LOCK_BASE.as_secs().saturating_mul(1u64 << doublings);
    Some(Duration::from_secs(secs.min(LOCK_MAX.as_secs())))
}

/// The users.email of a username-only member.
pub fn username_user_email(user_id: &str) -> String {
    format!("user-{user_id}{USERNAME_EMAIL_SUFFIX}")
}

fn digest(v: &str) -> String {
    rb_infra_security::sha256_hex(v.as_bytes())
}

/// The failure counter of an account (`user:<id>`) or an unknown identifier (`id:<identifier>`).
pub fn password_failures_key(subject: &str) -> String {
    format!("pwd:fail:{}", digest(subject))
}

/// The end of a lockout, as unix seconds.
pub fn password_lock_key(subject: &str) -> String {
    format!("pwd:lock:{}", digest(subject))
}

/// The password hash an email sign-up sets once its code is verified.
pub fn pending_password_key(challenge_id: &str) -> String {
    format!("pwd:pending:{challenge_id}")
}

/// The member a password-reset challenge belongs to.
pub fn reset_member_key(challenge_id: &str) -> String {
    format!("pwd:reset:{challenge_id}")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn username_rules() {
        assert_eq!(check_username(" Ann_92 ").unwrap(), "Ann_92");
        assert_eq!(check_username("abc").unwrap(), "abc");
        assert_eq!(check_username("a_very_long_name_20c").unwrap().len(), 20);
        for bad in [
            "ab",
            "a_very_long_name_21ch",
            "ann-92",
            "ann 92",
            "ánh",
            "a@b",
            "",
        ] {
            assert_eq!(check_username(bad), Err(UsernameProblem::Shape), "{bad}");
        }
        for reserved in [
            "Admin",
            "GM_",
            "Mod",
            "brushwild",
            "Brushwild_Team",
            "x_adm1n_x",
            "SuperAdmin",
        ] {
            assert_eq!(
                check_username(reserved),
                Err(UsernameProblem::Reserved),
                "{reserved}"
            );
        }
        for blocked in [
            "fuckface", "Sh1tLord", "big_ass", "dit_me", "concac99", "dume_x",
        ] {
            assert_eq!(
                check_username(blocked),
                Err(UsernameProblem::Blocked),
                "{blocked}"
            );
        }
        // innocent names that hold a short blocked word inside another word
        for ok in [
            "classic",
            "passion",
            "Dickens",
            "London",
            "cactus",
            "document",
            "therapist",
        ] {
            assert!(check_username(ok).is_ok(), "{ok}");
        }
        assert_eq!(username_key(" Ann_92 "), "ann_92");
    }

    #[test]
    fn password_rules() {
        assert_eq!(check_password("short", &[]), Err(PasswordProblem::TooShort));
        assert_eq!(
            check_password(&"x".repeat(129), &[]),
            Err(PasswordProblem::TooLong)
        );
        assert!(check_password(&"x".repeat(128), &[]).is_ok());
        assert_eq!(
            check_password("Password123", &[]),
            Err(PasswordProblem::Common)
        );
        assert_eq!(
            check_password("QWERTYUIOP", &[]),
            Err(PasswordProblem::Common)
        );
        assert_eq!(
            check_password("Ann_lover", &["ann_lover"]),
            Err(PasswordProblem::Personal)
        );
        assert_eq!(
            check_password("myhandle", &["MyHandle@mail.com"]),
            Err(PasswordProblem::Personal)
        );
        assert!(check_password("pencil-and-ink-42", &["ann", "ann@x.io"]).is_ok());
        // 8 characters count as characters, not bytes
        assert!(check_password("đường-mực", &[]).is_ok());
        assert!(is_common_password("iloveyou1"));
    }

    #[test]
    fn lockout_schedule() {
        assert_eq!(lock_for(0), None);
        assert_eq!(lock_for(4), None);
        assert_eq!(lock_for(5), Some(Duration::from_secs(30)));
        assert_eq!(lock_for(6), Some(Duration::from_secs(60)));
        assert_eq!(lock_for(8), Some(Duration::from_secs(240)));
        assert_eq!(lock_for(10), Some(LOCK_MAX));
        assert_eq!(lock_for(1000), Some(LOCK_MAX));
    }

    #[test]
    fn keys_hide_the_subject() {
        assert!(!password_failures_key("id:ann").contains("ann"));
        assert_ne!(password_failures_key("a"), password_lock_key("a"));
        assert!(username_user_email("u1").ends_with(".invalid"));
    }
}
