//! `Book` (S→C, `docs/specs/mmo.md` §12.9): the achievements and the collection book of the own
//! character. Sent whole: at once after a join and when an achievement or a page was reached,
//! else at most every [`BOOK_EVERY_S`] seconds while it changes. `tag · achievements u64 ·
//! uniques 2 × u64 · pages u16 · boss kills u16 · duels u16 · nemeses u16 · upgrade u8 · rift u8 ·
//! zones u16 · bond levels u8 per companion kind (0: never fought beside it) · len u8 · len × u16`
//! kills per monster id, without the trailing zeros. The bonds are those of the companions' own save.

use rb_sim_content::combat::MAX_PET_KINDS;
use rb_sim_world::zone::ZoneWorld;
use rb_sim_world::zone::systems::book::{BookLog, MAX_BOOK_MONSTERS};
use rb_sim_world::zone::systems::pets::Bond;

use crate::error::{DecodeError, EncodeError};
use crate::msg::MsgTag;

/// Seconds between two books while only kills change.
pub const BOOK_EVERY_S: u32 = 5;
const BONDS: usize = 1 + 8 + 2 * 8 + 4 * 2 + 2 + 2;
const HEAD: usize = BONDS + MAX_PET_KINDS + 1;
/// The largest message: every monster killed.
pub const BOOK_MAX: usize = HEAD + MAX_BOOK_MONSTERS * 2;
const _: () = assert!(MAX_BOOK_MONSTERS <= u8::MAX as usize);

/// Companion kinds whose bond the book tells.
pub const BOND_KINDS: usize = MAX_PET_KINDS;

/// What the client holds of its book.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Book {
    pub log: BookLog,
    /// Bond level per `pets.json` row, 0 for a kind that never fought beside the character.
    pub bonds: [u8; MAX_PET_KINDS],
}

impl Book {
    pub fn of(w: &ZoneWorld, avatar: u16, log: &BookLog) -> Self {
        Self {
            log: *log,
            bonds: (w.pet_save(avatar).bonds).map(|b| if b == Bond::START { 0 } else { b.level }),
        }
    }
}

/// Writes `log` into `out`; returns the length.
pub fn encode_book(book: &Book, out: &mut [u8]) -> Result<usize, EncodeError> {
    let log = &book.log;
    let kills = (log.kills.iter())
        .rposition(|n| *n != 0)
        .map_or(0, |i| i + 1);
    let need = HEAD + kills * 2;
    let Some(out) = out.get_mut(..need) else {
        return Err(EncodeError::Overflow);
    };
    out[0] = MsgTag::Book as u8;
    out[1..9].copy_from_slice(&log.achievements.to_le_bytes());
    out[9..17].copy_from_slice(&log.uniques[0].to_le_bytes());
    out[17..25].copy_from_slice(&log.uniques[1].to_le_bytes());
    out[25..27].copy_from_slice(&log.pages.to_le_bytes());
    out[27..29].copy_from_slice(&log.boss_kills.to_le_bytes());
    out[29..31].copy_from_slice(&log.duel_wins.to_le_bytes());
    out[31..33].copy_from_slice(&log.nemesis_kills.to_le_bytes());
    out[33] = log.max_upgrade;
    out[34] = log.rift_best;
    out[35..37].copy_from_slice(&log.zones_visited.to_le_bytes());
    out[BONDS..HEAD - 1].copy_from_slice(&book.bonds);
    out[HEAD - 1] = kills as u8;
    let (pairs, _) = out[HEAD..].as_chunks_mut::<2>();
    for (pair, n) in pairs.iter_mut().zip(&log.kills) {
        *pair = n.to_le_bytes();
    }
    Ok(need)
}

/// Reads a whole message (`BookLog::version` stays 0: it is not on the wire).
pub fn decode_book(msg: &[u8]) -> Result<Book, DecodeError> {
    if msg.first() != Some(&(MsgTag::Book as u8)) {
        return Err(DecodeError::BadTag);
    }
    let Some((head, rest)) = msg.split_first_chunk::<HEAD>() else {
        return Err(DecodeError::Truncated);
    };
    let n = usize::from(head[HEAD - 1]);
    if n > MAX_BOOK_MONSTERS {
        return Err(DecodeError::BadValue);
    }
    if rest.len() != n * 2 {
        return Err(DecodeError::BadLength);
    }
    let u16_at = |i: usize| u16::from_le_bytes([head[i], head[i + 1]]);
    let u64_at = |i: usize| {
        (0..4).fold(0u64, |v, k| {
            v | u64::from(u16_at(i + 2 * k)) << (16 * k as u32)
        })
    };
    let mut log = BookLog {
        achievements: u64_at(1),
        uniques: [u64_at(9), u64_at(17)],
        pages: u16_at(25),
        boss_kills: u16_at(27),
        duel_wins: u16_at(29),
        nemesis_kills: u16_at(31),
        max_upgrade: head[33],
        rift_best: head[34],
        zones_visited: u16_at(35),
        ..BookLog::new()
    };
    for (n, pair) in log.kills.iter_mut().zip(rest.as_chunks::<2>().0) {
        *n = u16::from_le_bytes(*pair);
    }
    let mut bonds = [0; MAX_PET_KINDS];
    bonds.copy_from_slice(&head[BONDS..HEAD - 1]);
    Ok(Book { log, bonds })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_round_trips() {
        let log = BookLog {
            achievements: 1 << 63 | 5,
            uniques: [0x0123_4567_89ab_cdef, 1 << 50],
            pages: 0x0703,
            boss_kills: 300,
            duel_wins: 15,
            nemesis_kills: 3,
            max_upgrade: 9,
            rift_best: 20,
            zones_visited: 25,
            ..BookLog::new()
        };
        let mut book = Book {
            log,
            bonds: [1, 0, 3, 4, 0, 0, 0, 10],
        };
        let mut buf = [0u8; BOOK_MAX];
        let n = encode_book(&book, &mut buf).expect("fits");
        assert_eq!(n, HEAD, "no kills, no bytes for them");
        assert_eq!(decode_book(&buf[..n]), Ok(book));
        book.log.kills[0] = 1;
        book.log.kills[MAX_BOOK_MONSTERS - 1] = u16::MAX;
        let n = encode_book(&book, &mut buf).expect("fits");
        assert_eq!(n, BOOK_MAX);
        assert_eq!(decode_book(&buf[..n]), Ok(book));
        assert!(decode_book(&buf[..n - 1]).is_err());
        assert!(encode_book(&book, &mut buf[..n - 1]).is_err());
    }
}
