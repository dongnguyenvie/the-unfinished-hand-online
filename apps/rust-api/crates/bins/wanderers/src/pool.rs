//! The names and chat lines of a cast (`content/wanderers/` and `content/scrapers/`, compiled by
//! `rb_bin_content_gen` into `wanderers.json` and `scrapers.json`): data, never code.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

/// A wanderer's chat language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Vi,
    En,
}

impl Lang {
    fn key(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
        }
    }
}

/// What a line is for (the keys of a language file).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Near the speaker (Say).
    Say,
    /// The zone's channel (the web client's World tab).
    World,
    Greet,
    Reply,
    Decline,
    Bye,
    // The Scrapers' kinds (`content/scrapers/`, mmo.md §11.9).
    Calm,
    Hunt,
    Fled,
    Won,
    Losing,
    Again,
    Provoked,
    Ambushed,
}

impl Kind {
    /// How many kinds there are.
    pub const COUNT: usize = Self::Ambushed as usize + 1;

    fn key(self) -> &'static str {
        match self {
            Self::Say => "say",
            Self::World => "world",
            Self::Greet => "greet",
            Self::Reply => "reply",
            Self::Decline => "decline",
            Self::Bye => "bye",
            Self::Calm => "calm",
            Self::Hunt => "hunt",
            Self::Fled => "fled",
            Self::Won => "won",
            Self::Losing => "losing",
            Self::Again => "again",
            Self::Provoked => "provoked",
            Self::Ambushed => "ambushed",
        }
    }
}

#[derive(Deserialize)]
pub struct Pool {
    pub names: Vec<String>,
    lines: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

impl Pool {
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path)
            .map_err(|e| format!("{}: {e} (run `pnpm generate`)", path.display()))?;
        let pool: Self =
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        if pool.names.is_empty() {
            return Err(format!("{}: no names", path.display()));
        }
        Ok(pool)
    }

    /// Line `pick` (any number: it wraps) of `kind` in `lang`, or in Vietnamese when `lang` has
    /// none.
    pub fn line(&self, lang: Lang, kind: Kind, pick: u64) -> Option<&str> {
        let list = self.lines(lang, kind);
        let i = pick.checked_rem(list.len() as u64)? as usize;
        list.get(i).map(String::as_str)
    }

    /// The lines of `kind` that [`Self::line`] picks from.
    pub fn lines(&self, lang: Lang, kind: Kind) -> &[String] {
        let of = |l: Lang| {
            self.lines
                .get(l.key())
                .and_then(|k| k.get(kind.key()))
                .filter(|v| !v.is_empty())
        };
        of(lang).or_else(|| of(Lang::Vi)).map_or(&[], Vec::as_slice)
    }

    /// How many lines `kind` has in `lang` (to avoid saying one twice in a row).
    pub fn len(&self, lang: Lang, kind: Kind) -> usize {
        self.lines
            .get(lang.key())
            .and_then(|k| k.get(kind.key()))
            .map_or(0, Vec::len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_wrap_and_fall_back() {
        let p: Pool = serde_json::from_str(
            r#"{"names":["Bao"],"lines":{"vi":{"say":["a","b"],"bye":["c"]},"en":{"say":["x"]}}}"#,
        )
        .unwrap_or_else(|_| Pool {
            names: Vec::new(),
            lines: BTreeMap::new(),
        });
        assert_eq!(p.line(Lang::Vi, Kind::Say, 3), Some("b"));
        assert_eq!(p.line(Lang::En, Kind::Say, 7), Some("x"));
        assert_eq!(p.line(Lang::En, Kind::Bye, 0), Some("c"));
        assert_eq!(p.line(Lang::En, Kind::Greet, 0), None);
        assert_eq!(p.len(Lang::Vi, Kind::Say), 2);
    }
}
