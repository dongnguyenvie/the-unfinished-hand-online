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
}

impl Board {
    pub const ALL: [Self; 4] = [
        Self::LevelRace,
        Self::RiftSolo,
        Self::RiftParty,
        Self::Mastery,
    ];

    /// `ladder_entries.board`.
    pub const fn code(self) -> u8 {
        match self {
            Self::LevelRace => 0,
            Self::RiftSolo => 1,
            Self::RiftParty => 2,
            Self::Mastery => 5,
        }
    }

    /// The `{board}` of `GET /v1/mmo/ladders/{board}`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::LevelRace => "level-race",
            Self::RiftSolo => "rift-solo",
            Self::RiftParty => "rift-party",
            Self::Mastery => "mastery",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.name() == name)
    }
}

/// One checked rift run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiftRun {
    /// The instance: one run each.
    pub instance: Uuid,
    pub realm: u16,
    /// The keystone level, 0 for a normal rift.
    pub level: u8,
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
            time_ms: r.time_ms,
            success: r.success,
            members,
            present,
        })
    }

    /// The board the run ranks on: only a keystone cleared in time ranks.
    pub fn board(&self) -> Option<Board> {
        if !self.success || self.level == 0 {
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
