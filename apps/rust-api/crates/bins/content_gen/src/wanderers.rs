//! The wanderers' pools (issue 116): `content/wanderers/names.json` and one chat line file per
//! language (`vi.json`, `en.json`). They are read only by `rb_bin_wanderers`, never by the web
//! client, so they are not in the text bundles. This checks them and writes `<out>/wanderers.json`:
//! `{"names":[...],"lines":{"<lang>":{"<kind>":[...]}}}`, sorted by language and kind.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The names and lines of one cast `rb_bin_wanderers` plays.
pub struct Cast {
    /// The folder in `content/`, and the name of the compiled file.
    pub dir: &'static str,
    /// The line kinds every language file holds (the service picks from them by name).
    kinds: &'static [&'static str],
    /// At least this many Vietnamese lines.
    vi_min: usize,
}

pub const WANDERERS: Cast = Cast {
    dir: "wanderers",
    kinds: &["say", "world", "greet", "reply", "decline", "bye"],
    vi_min: 150,
};

/// The hostile faction (`docs/specs/mmo.md` §11.9).
pub const SCRAPERS: Cast = Cast {
    dir: "scrapers",
    kinds: &[
        "calm", "hunt", "fled", "won", "losing", "again", "provoked", "ambushed",
    ],
    vi_min: 16,
};

/// The languages with a pool, the first being the default.
const LANGS: [&str; 2] = ["vi", "en"];

/// The chat text limit (`rb_sim_netcode` `CHAT_TEXT_CHARS`).
const LINE_CHARS: usize = 200;

/// Character name rules, as `rb_mod_characters` checks them on create.
const NAME_CHARS: core::ops::RangeInclusive<usize> = 3..=16;
const RESERVED: [&str; 8] = [
    "admin",
    "moderator",
    "support",
    "system",
    "brushwild",
    "gamemaster",
    "official",
    "staff",
];

type Lines = BTreeMap<String, Vec<String>>;

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Names {
    names: Vec<String>,
}

/// A name the character API accepts: letters and single joiners (space, `'`, `-`) between them,
/// no digits, no reserved word, not starting with `gm`.
fn name_error(name: &str) -> Option<&'static str> {
    if !NAME_CHARS.contains(&name.chars().count()) {
        return Some("3 to 16 characters");
    }
    let chars: Vec<char> = name.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        let joiner = matches!(c, ' ' | '\'' | '-');
        if joiner {
            let between = i > 0
                && i + 1 < chars.len()
                && chars[i - 1].is_alphabetic()
                && chars[i + 1].is_alphabetic();
            if !between {
                return Some("a joiner must sit between letters");
            }
        } else if !c.is_ascii_alphabetic() {
            return Some("ASCII letters only (no diacritics, no digits)");
        }
    }
    let squashed: String = name
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if squashed.starts_with("gm") || RESERVED.iter().any(|r| squashed.contains(r)) {
        return Some("holds a reserved word");
    }
    None
}

fn check_lines(cast: &Cast, lang: &str, lines: &Lines, errs: &mut Vec<String>) {
    let dir = cast.dir;
    for kind in lines.keys() {
        if !cast.kinds.contains(&kind.as_str()) {
            errs.push(format!("content/{dir}/{lang}.json: unknown kind {kind:?}"));
        }
    }
    for &kind in cast.kinds {
        let Some(list) = lines.get(kind).filter(|l| !l.is_empty()) else {
            errs.push(format!("content/{dir}/{lang}.json: no {kind:?} lines"));
            continue;
        };
        let mut seen = BTreeSet::new();
        for line in list {
            let n = line.chars().count();
            if n == 0 || n > LINE_CHARS || line.trim() != line {
                errs.push(format!(
                    "content/{dir}/{lang}.json: {kind} {line:?}: 1 to {LINE_CHARS} characters, no outer spaces"
                ));
            }
            if line.chars().any(char::is_control) {
                errs.push(format!(
                    "content/{dir}/{lang}.json: {kind} {line:?}: control character"
                ));
            }
            if !seen.insert(line.as_str()) {
                errs.push(format!("content/{dir}/{lang}.json: {kind} {line:?}: twice"));
            }
        }
    }
    if lang == "vi" {
        let total: usize = lines.values().map(Vec::len).sum();
        if total < cast.vi_min {
            errs.push(format!(
                "content/{dir}/vi.json: {total} lines, at least {} wanted",
                cast.vi_min
            ));
        }
    }
}

/// Checks the folder of `cast` and returns the bytes of its compiled file.
pub fn compile(root: &Path, cast: &Cast) -> Result<String, Vec<String>> {
    let dir = cast.dir;
    let path = root.join(dir);
    let mut errs = Vec::new();
    if let Ok(entries) = fs::read_dir(&path) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let known = name == "names.json"
                || name.ends_with(".md")
                || name.starts_with('.')
                || LANGS.iter().any(|l| name == format!("{l}.json"));
            if !known {
                errs.push(format!(
                    "content/{dir}/{name}: not names.json or a language in {LANGS:?}"
                ));
            }
        }
    }
    let names = match read_json::<Names>(&path.join("names.json")) {
        Ok(n) => n.names,
        Err(e) => {
            errs.push(e);
            Vec::new()
        }
    };
    if names.len() < 2 {
        errs.push(format!("content/{dir}/names.json: at least 2 names"));
    }
    let mut seen = BTreeSet::new();
    for name in &names {
        if let Some(why) = name_error(name) {
            errs.push(format!("content/{dir}/names.json: {name:?}: {why}"));
        }
        if !seen.insert(name.to_ascii_lowercase()) {
            errs.push(format!("content/{dir}/names.json: {name:?}: twice"));
        }
    }
    let mut lines: BTreeMap<&str, Lines> = BTreeMap::new();
    for lang in LANGS {
        match read_json::<Lines>(&path.join(format!("{lang}.json"))) {
            Ok(l) => {
                check_lines(cast, lang, &l, &mut errs);
                lines.insert(lang, l);
            }
            Err(e) => errs.push(e),
        }
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let out = serde_json::json!({ "names": names, "lines": lines });
    serde_json::to_string(&out).map_err(|e| vec![format!("{dir}: {e}")])
}

#[cfg(test)]
mod tests {
    use super::name_error;

    #[test]
    fn names_follow_the_character_rules() {
        assert_eq!(name_error("Minh Khang"), None);
        assert_eq!(name_error("BeoCute"), None);
        assert!(name_error("Ab").is_some());
        assert!(name_error("Bao1").is_some());
        assert!(name_error("Bảo Ngọc").is_some());
        assert!(name_error(" Bao").is_some());
        assert!(name_error("Gm Bao").is_some());
        assert!(name_error("SupportBao").is_some());
    }
}
