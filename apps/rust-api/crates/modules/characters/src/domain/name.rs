//! Character names (mmo.md §4.1): unique, case-folded (`name_key`), checked after NFKC.
//!
//! Rules: 3–16 letters after NFKC; one space, `'` or `-` may join two letters; no digits, no
//! symbols, no names that contain a staff word.

use unicode_normalization::UnicodeNormalization;

pub const NAME_MIN: usize = 3;
pub const NAME_MAX: usize = 16;

/// Words no name may contain (checked on the key with the joiners removed).
const RESERVED: &[&str] = &[
    "admin",
    "moderator",
    "support",
    "system",
    "brushwild",
    "gamemaster",
    "official",
    "staff",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    Length,
    Characters,
    Joiners,
    Reserved,
}

impl NameError {
    pub fn message(self) -> &'static str {
        match self {
            NameError::Length => "3 to 16 letters",
            NameError::Characters => "letters only, with one space, ' or - between two letters",
            NameError::Joiners => "a space, ' or - must sit between two letters",
            NameError::Reserved => "the name contains a reserved word",
        }
    }
}

fn joiner(c: char) -> bool {
    matches!(c, ' ' | '\'' | '-')
}

/// The name as stored: NFKC, trimmed, checked.
pub fn normalize_name(raw: &str) -> Result<String, NameError> {
    let name: String = raw.nfkc().collect::<String>().trim().to_owned();
    let n = name.chars().count();
    if !(NAME_MIN..=NAME_MAX).contains(&n) {
        return Err(NameError::Length);
    }
    let mut prev_letter = false;
    for c in name.chars() {
        if c.is_alphabetic() {
            prev_letter = true;
        } else if joiner(c) {
            if !prev_letter {
                return Err(NameError::Joiners);
            }
            prev_letter = false;
        } else {
            return Err(NameError::Characters);
        }
    }
    if !prev_letter {
        return Err(NameError::Joiners);
    }
    let bare: String = name_key(&name).chars().filter(|c| !joiner(*c)).collect();
    if RESERVED.iter().any(|w| bare.contains(w)) || bare.starts_with("gm") {
        return Err(NameError::Reserved);
    }
    Ok(name)
}

/// `characters.name_key`: the case-folded NFKC name (`lower(NFKC(name))`).
pub fn name_key(name: &str) -> String {
    name.nfkc().collect::<String>().trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(normalize_name("  Mira ").as_deref(), Ok("Mira"));
        assert_eq!(normalize_name("O'Brien").as_deref(), Ok("O'Brien"));
        assert_eq!(
            normalize_name("Anne-Lise Vo").as_deref(),
            Ok("Anne-Lise Vo")
        );
        assert_eq!(normalize_name("Đông").as_deref(), Ok("Đông"));
        // Fullwidth letters fold to ASCII under NFKC.
        assert_eq!(normalize_name("Ｍｉｒａ").as_deref(), Ok("Mira"));
        assert_eq!(normalize_name("Mo"), Err(NameError::Length));
        assert_eq!(normalize_name("Abcdefghijklmnopq"), Err(NameError::Length));
        assert_eq!(normalize_name("Mira2"), Err(NameError::Characters));
        assert_eq!(normalize_name("Mi__ra"), Err(NameError::Characters));
        assert_eq!(normalize_name("Mi  ra"), Err(NameError::Joiners));
        assert_eq!(normalize_name("-Mira"), Err(NameError::Joiners));
        assert_eq!(normalize_name("Mira'"), Err(NameError::Joiners));
        assert_eq!(normalize_name("Ad-Min"), Err(NameError::Reserved));
        assert_eq!(normalize_name("GMBob"), Err(NameError::Reserved));
    }

    #[test]
    fn keys_fold_case() {
        assert_eq!(name_key("MiRa"), name_key("mira"));
        assert_eq!(name_key("Ｍｉｒａ"), "mira");
    }
}
