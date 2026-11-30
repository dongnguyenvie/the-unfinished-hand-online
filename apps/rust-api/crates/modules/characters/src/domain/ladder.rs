//! Ladders (mmo.md §14.3, §14.6): the boards of `ladder_entries` this module writes, and what a
//! `rift.result` job is worth.

use rb_game_ticket::mmo::RiftResultDto;
use uuid::Uuid;

/// The highest keystone level (`rb_sim_content`'s `MAX_RIFT_LEVEL`).
pub const MAX_KEYSTONE: u8 = 150;
/// The level the level race runs to.
pub const RACE_LEVEL: u16 = 99;
/// Entries one ladder serves (§14.6).
pub const LADDER_TOP: i64 = 1000;
/// Characters one rift run records.
pub const RIFT_MEMBERS_MAX: usize = 8;
/// A longer run is no run: a rift closes within half an hour.
const RIFT_TIME_MAX_MS: u32 = 2 * 3600 * 1000;

/// `ladder_entries.board` of week 0 of the weekly rift (#198): week `w` is board `base + w`, a
/// board of its own each week, so the board resets with the week and keeps one best row per
/// character. Smallint holds weeks to 22767 (the year 2406).
pub const WEEKLY_BOARD_BASE: i16 = 10_000;

/// A board of `ladder_entries`. Arena ratings and the house cup are not ladder rows yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Board {
    /// The first characters at [`RACE_LEVEL`].
    LevelRace,
    /// Keystone rifts cleared in time by a run only one character was ever in.
    RiftSolo,
    /// Keystone rifts cleared in time by two or more.
    RiftParty,
    /// Mastery level.
    Mastery,
    /// The weekly rift of this ISO week (`week_of`) cleared solo, ranked by time (#198).
    Weekly(u16),
}

impl Board {
    /// The fixed boards (not [`Self::Weekly`], one per week).
    pub const ALL: [Self; 4] = [
        Self::LevelRace,
        Self::RiftSolo,
        Self::RiftParty,
        Self::Mastery,
    ];

    /// `ladder_entries.board`.
    pub const fn code(self) -> i16 {
        match self {
            Self::LevelRace => 0,
            Self::RiftSolo => 1,
            Self::RiftParty => 2,
            Self::Mastery => 5,
            Self::Weekly(week) => {
                let max = (i16::MAX - WEEKLY_BOARD_BASE) as u16;
                WEEKLY_BOARD_BASE + (if week > max { max } else { week }) as i16
            }
        }
    }

    /// The `{board}` of `GET /v1/mmo/ladders/{board}`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::LevelRace => "level-race",
            Self::RiftSolo => "rift-solo",
            Self::RiftParty => "rift-party",
            Self::Mastery => "mastery",
            Self::Weekly(_) => WEEKLY_NAME,
        }
    }

    /// A fixed board by name; `weekly` needs its week ([`Self::Weekly`]).
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.name() == name)
    }
}

/// The `{board}` of the weekly rift board.
pub const WEEKLY_NAME: &str = "weekly";

/// One checked rift run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiftRun {
    /// The instance: one run each.
    pub instance: Uuid,
    pub realm: u16,
    /// The keystone level, 0 for a normal rift.
    pub level: u8,
    /// The week of a weekly rift, 0 for any other.
    pub week: u16,
    pub time_ms: u32,
    pub success: bool,
    /// Everyone who was ever in, with the class of each.
    pub members: Vec<(Uuid, String)>,
    /// Those who were there when the guardian fell.
    pub present: Vec<Uuid>,
}

impl RiftRun {
    /// `None` for a job that names no run: it is dropped.
    pub fn from_job(r: &RiftResultDto) -> Option<Self> {
        if r.level > MAX_KEYSTONE
            || r.time_ms > RIFT_TIME_MAX_MS
            || !(1..=RIFT_MEMBERS_MAX).contains(&r.members.len())
            || r.present.len() > r.members.len()
        {
            return None;
        }
        let members = r
            .members
            .iter()
            .map(|m| Some((Uuid::parse_str(&m.character_id).ok()?, m.class.clone())))
            .collect::<Option<Vec<_>>>()?;
        let mut present = r
            .present
            .iter()
            .map(|id| Uuid::parse_str(id).ok())
            .collect::<Option<Vec<_>>>()?;
        // One lock order for every run.
        present.sort_unstable();
        present.dedup();
        if present.iter().any(|p| members.iter().all(|m| m.0 != *p)) {
            return None;
        }
        Some(Self {
            instance: Uuid::parse_str(&r.instance).ok()?,
            realm: r.realm,
            level: r.level,
            week: r.week,
            time_ms: r.time_ms,
            success: r.success,
            members,
            present,
        })
    }

    /// The board the run ranks on: only a keystone cleared in time ranks, and of the weekly
    /// rift only a run one character was ever in (its own board, never a keystone board).
    pub fn board(&self) -> Option<Board> {
        if !self.success {
            return None;
        }
        if self.week != 0 {
            return (self.members.len() == 1).then_some(Board::Weekly(self.week));
        }
        if self.level == 0 {
            return None;
        }
        Some(if self.members.len() == 1 {
            Board::RiftSolo
        } else {
            Board::RiftParty
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use rb_game_ticket::mmo::RiftMemberDto;

    fn job(level: u8, success: bool, members: usize) -> RiftResultDto {
        let id = |n: usize| Uuid::from_u128(n as u128 + 1).hyphenated().to_string();
        RiftResultDto {
            instance: id(100),
            realm: 0,
            level,
            week: 0,
            time_ms: 60_000,
            success,
            members: (0..members)
                .map(|n| RiftMemberDto {
                    character_id: id(n),
                    class: "warden".to_owned(),
                })
                .collect(),
            present: (0..members).map(id).collect(),
        }
    }

    #[test]
    fn only_a_keystone_in_time_ranks() {
        let board = |l, s, n| RiftRun::from_job(&job(l, s, n)).unwrap().board();
        assert_eq!(board(4, true, 1), Some(Board::RiftSolo));
        assert_eq!(board(4, true, 3), Some(Board::RiftParty));
        assert_eq!(board(0, true, 1), None);
        assert_eq!(board(4, false, 1), None);
    }

    #[test]
    fn a_weekly_run_ranks_solo_on_its_week() {
        let board = |s, n| {
            let mut j = job(20, s, n);
            j.week = 2970;
            RiftRun::from_job(&j).unwrap().board()
        };
        assert_eq!(board(true, 1), Some(Board::Weekly(2970)));
        // A party clear and a run out of time rank on no board, never on a keystone board.
        assert_eq!(board(true, 2), None);
        assert_eq!(board(false, 1), None);
        // One board per week, apart from the fixed boards and from each other.
        assert_eq!(Board::Weekly(2970).code(), 12_970);
        assert_ne!(Board::Weekly(2971).code(), Board::Weekly(2970).code());
        assert_eq!(Board::Weekly(u16::MAX).code(), i16::MAX);
        assert!(Board::ALL.iter().all(|b| b.code() < WEEKLY_BOARD_BASE));
        assert_eq!(Board::Weekly(1).name(), "weekly");
        assert_eq!(Board::from_name("weekly"), None);
    }

    #[test]
    fn a_broken_job_names_no_run() {
        assert!(RiftRun::from_job(&job(151, true, 1)).is_none());
        assert!(RiftRun::from_job(&job(1, true, 0)).is_none());
        assert!(RiftRun::from_job(&job(1, true, 9)).is_none());
        let mut stranger = job(1, true, 2);
        stranger.members.pop();
        stranger.present.remove(0);
        assert!(RiftRun::from_job(&stranger).is_none());
    }

    #[test]
    fn board_names_round_trip() {
        for b in Board::ALL {
            assert_eq!(Board::from_name(b.name()), Some(b));
        }
        assert_eq!(Board::from_name("arena"), None);
    }
}
