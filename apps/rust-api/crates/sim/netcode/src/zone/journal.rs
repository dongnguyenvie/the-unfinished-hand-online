//! `Journal` (S→C, `docs/specs/mmo.md` §9.1): what the quest log holds beyond the active slots of
//! `OwnerState`: the quests turned in, the quests an NPC would hand out now, the offers of the
//! bounty board the hero stands at, what the board filled into the bounties held and the zones
//! whose waystones are attuned (the map's jumps). Sent whole, only when it changed. `tag · done_len u8 · done_len × u64 · open_len u8 · open_len × u64 ·
//! offers u8 · offers × row · taken u8 · taken × row · pages_len u8 · pages_len × u64 · ways u64`, with the
//! trailing empty words left off; a row is `slot u8 · quest u16 · target u16 · need u16 · xp u32 ·
//! gold u32`. `pages` are the torn pages found (issue #195, `QuestLog::pages`).

use rb_sim_world::zone::ZoneWorld;
use rb_sim_world::zone::systems::quests::{
    self, BOARD_SLOTS, Offer, PageBits, QUEST_SLOTS, QuestBits,
};

use crate::error::{DecodeError, EncodeError};
use crate::msg::MsgTag;

/// Words of one quest set.
pub const JOURNAL_WORDS: usize = QuestBits::BITS / 64;
const _: () = assert!(JOURNAL_WORDS <= u8::MAX as usize);
/// Words of the page set.
pub const PAGE_WORDS: usize = PageBits::BITS / 64;
/// Bytes of one bounty row.
const ROW_BYTES: usize = 1 + 3 * 2 + 2 * 4;
/// The largest message: both sets with every word, a full board, every slot a bounty and Register.
pub const JOURNAL_MAX: usize = 1
    + 2 * (1 + JOURNAL_WORDS * 8)
    + 2
    + (BOARD_SLOTS + QUEST_SLOTS) * ROW_BYTES
    + 1
    + PAGE_WORDS * 8
    + 8
    + 4;

/// One bounty, offered or held.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct BountyRow {
    /// The board's offer slot ([`BOARD_SLOTS`] on a held one).
    pub slot: u8,
    pub quest: u16,
    /// A monster, a material or a terrain site, by the bounty's kind.
    pub target: u16,
    pub need: u16,
    pub xp: u32,
    pub gold: u32,
}

impl BountyRow {
    fn of(slot: u8, o: &Offer) -> Self {
        Self {
            slot,
            quest: o.quest,
            target: o.fill.target,
            need: o.fill.need,
            xp: o.fill.xp,
            gold: o.fill.gold,
        }
    }

    fn put(&self, out: &mut [u8]) {
        out[0] = self.slot;
        out[1..3].copy_from_slice(&self.quest.to_le_bytes());
        out[3..5].copy_from_slice(&self.target.to_le_bytes());
        out[5..7].copy_from_slice(&self.need.to_le_bytes());
        out[7..11].copy_from_slice(&self.xp.to_le_bytes());
        out[11..15].copy_from_slice(&self.gold.to_le_bytes());
    }

    fn get(b: &[u8; ROW_BYTES]) -> Self {
        Self {
            slot: b[0],
            quest: u16::from_le_bytes([b[1], b[2]]),
            target: u16::from_le_bytes([b[3], b[4]]),
            need: u16::from_le_bytes([b[5], b[6]]),
            xp: u32::from_le_bytes([b[7], b[8], b[9], b[10]]),
            gold: u32::from_le_bytes([b[11], b[12], b[13], b[14]]),
        }
    }
}

/// Up to `N` bounty rows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BountyRows<const N: usize> {
    len: u8,
    rows: [BountyRow; N],
}

impl<const N: usize> Default for BountyRows<N> {
    fn default() -> Self {
        Self {
            len: 0,
            rows: [BountyRow::default(); N],
        }
    }
}

impl<const N: usize> BountyRows<N> {
    pub fn as_slice(&self) -> &[BountyRow] {
        &self.rows[..usize::from(self.len)]
    }

    pub fn push(&mut self, row: BountyRow) {
        if let Some(r) = self.rows.get_mut(usize::from(self.len)) {
            *r = row;
            self.len += 1;
        }
    }

    fn encode(&self, out: &mut [u8], at: &mut usize) {
        out[*at] = self.len;
        *at += 1;
        for row in self.as_slice() {
            row.put(&mut out[*at..*at + ROW_BYTES]);
            *at += ROW_BYTES;
        }
    }

    fn decode<'a>(&mut self, rest: &'a [u8]) -> Result<&'a [u8], DecodeError> {
        let Some((&n, tail)) = rest.split_first() else {
            return Err(DecodeError::Truncated);
        };
        if usize::from(n) > N {
            return Err(DecodeError::BadValue);
        }
        let Some((bytes, tail)) = tail.split_at_checked(usize::from(n) * ROW_BYTES) else {
            return Err(DecodeError::Truncated);
        };
        for b in bytes.as_chunks::<ROW_BYTES>().0 {
            self.push(BountyRow::get(b));
        }
        Ok(tail)
    }
}

/// The quest sets (bit `n`: quest id `n`) and bounties of one avatar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Journal {
    /// Turned in (a repeatable until it resets).
    pub done: QuestBits,
    /// An NPC or an area would hand it out now.
    pub open: QuestBits,
    /// What the board the hero stands at offers.
    pub offers: BountyRows<BOARD_SLOTS>,
    /// The bounties held.
    pub taken: BountyRows<QUEST_SLOTS>,
    /// Torn pages found: bit `notebook * NOTEBOOK_PAGES_MAX + page`.
    pub pages: PageBits,
    /// Overworld zones with an attuned waystone: bit `zones::zone_bit`.
    pub ways: u64,
    /// Total Register boxes ticked across all sheets (0..).
    pub register_box: u16,
    /// Bit 0: present today.
    pub register_flags: u8,
    /// Minutes left until today's Register box ticks (0 when present today).
    pub register_mins_left: u8,
}

/// Words up to the last one with a bit set.
fn used(words: &[u64]) -> usize {
    words.iter().rposition(|w| *w != 0).map_or(0, |i| i + 1)
}

impl Journal {
    /// The journal of avatar `slot`. False when the slot is empty.
    pub fn fill(&mut self, w: &ZoneWorld, slot: u16) -> bool {
        if !w.quest_journal(slot, &mut self.done, &mut self.open) {
            return false;
        }
        self.offers = BountyRows::default();
        for (i, o) in quests::board_here(w, slot).iter().enumerate() {
            if let Some(o) = o {
                self.offers.push(BountyRow::of(i as u8, o));
            }
        }
        self.taken = BountyRows::default();
        for o in quests::bounties_taken(w, slot) {
            self.taken.push(BountyRow::of(BOARD_SLOTS as u8, &o));
        }
        self.pages = w.quests(slot).map_or(PageBits::new(), |l| l.pages);
        self.ways = w.transit(slot).map_or(0, |t| t.ways);
        let reg = w.register_view(slot);
        self.register_box = reg.box_count;
        self.register_flags = u8::from(reg.present_today);
        self.register_mins_left = reg.mins_left;
        true
    }

    pub fn encode(&self, out: &mut [u8]) -> Result<usize, EncodeError> {
        let sets = [&self.done, &self.open];
        let rows = self.offers.as_slice().len() + self.taken.as_slice().len();
        let pages = used(&self.pages.words);
        let need = 1
            + sets.iter().map(|s| 1 + used(&s.words) * 8).sum::<usize>()
            + 2
            + rows * ROW_BYTES
            + 1
            + pages * 8
            + 8
            + 4;
        if need > out.len() {
            return Err(EncodeError::Overflow);
        }
        out[0] = MsgTag::Journal as u8;
        let mut at = 1;
        for set in sets {
            let n = used(&set.words);
            out[at] = n as u8;
            at += 1;
            for word in &set.words[..n] {
                out[at..at + 8].copy_from_slice(&word.to_le_bytes());
                at += 8;
            }
        }
        self.offers.encode(out, &mut at);
        self.taken.encode(out, &mut at);
        out[at] = pages as u8;
        at += 1;
        for word in &self.pages.words[..pages] {
            out[at..at + 8].copy_from_slice(&word.to_le_bytes());
            at += 8;
        }
        out[at..at + 8].copy_from_slice(&self.ways.to_le_bytes());
        at += 8;
        out[at..at + 2].copy_from_slice(&self.register_box.to_le_bytes());
        out[at + 2] = self.register_flags;
        out[at + 3] = self.register_mins_left;
        Ok(at + 4)
    }

    /// Reads a whole message into `self`; a bad one leaves `self` as it was.
    pub fn apply(&mut self, msg: &[u8]) -> Result<(), DecodeError> {
        if msg.len() > JOURNAL_MAX {
            return Err(DecodeError::BadLength);
        }
        let Some((&tag, mut rest)) = msg.split_first() else {
            return Err(DecodeError::Truncated);
        };
        if tag != MsgTag::Journal as u8 {
            return Err(DecodeError::BadTag);
        }
        let mut next = Journal::default();
        for set in [&mut next.done, &mut next.open] {
            let Some((&n, tail)) = rest.split_first() else {
                return Err(DecodeError::Truncated);
            };
            let n = usize::from(n);
            if n > JOURNAL_WORDS {
                return Err(DecodeError::BadValue);
            }
            let Some((words, tail)) = tail.split_at_checked(n * 8) else {
                return Err(DecodeError::Truncated);
            };
            for (word, b) in set.words.iter_mut().zip(words.as_chunks::<8>().0) {
                *word = u64::from_le_bytes(*b);
            }
            rest = tail;
        }
        rest = next.offers.decode(rest)?;
        rest = next.taken.decode(rest)?;
        let Some((&n, tail)) = rest.split_first() else {
            return Err(DecodeError::Truncated);
        };
        let n = usize::from(n);
        if n > PAGE_WORDS {
            return Err(DecodeError::BadValue);
        }
        let Some((words, tail)) = tail.split_at_checked(n * 8) else {
            return Err(DecodeError::Truncated);
        };
        for (word, b) in next.pages.words.iter_mut().zip(words.as_chunks::<8>().0) {
            *word = u64::from_le_bytes(*b);
        }
        let Some((ways, tail)) = tail.split_first_chunk::<8>() else {
            return Err(DecodeError::Truncated);
        };
        next.ways = u64::from_le_bytes(*ways);
        let Some((reg, tail)) = tail.split_first_chunk::<4>() else {
            return Err(DecodeError::Truncated);
        };
        next.register_box = u16::from_le_bytes([reg[0], reg[1]]);
        next.register_flags = reg[2];
        next.register_mins_left = reg[3];
        rest = tail;
        if !rest.is_empty() {
            return Err(DecodeError::BadLength);
        }
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the room writes, the client reads back, at the largest size too.
    #[test]
    fn journal_round_trips_with_its_bounties() {
        let mut j = Journal::default();
        j.done.words[0] = 0b101;
        j.open.words[JOURNAL_WORDS - 1] = 1;
        let row = |slot: u8| BountyRow {
            slot,
            quest: 40 + u16::from(slot),
            target: 3,
            need: 6,
            xp: 120_000,
            gold: 70_000,
        };
        for i in 0..BOARD_SLOTS as u8 {
            j.offers.push(row(i));
        }
        for _ in 0..QUEST_SLOTS {
            j.taken.push(row(BOARD_SLOTS as u8));
        }
        j.pages.words[PAGE_WORDS - 1] = 1 << 63;
        j.pages.set(3);
        j.ways = 1 << 48 | 1 << 24;
        j.register_box = 14;
        j.register_flags = 1;
        j.register_mins_left = 0;
        let mut buf = [0u8; JOURNAL_MAX];
        let n = j.encode(&mut buf).expect("fits");
        assert!(n <= JOURNAL_MAX);
        let mut got = Journal::default();
        got.apply(&buf[..n]).expect("apply");
        assert_eq!(got, j);
        // A cut message changes nothing.
        let before = got;
        assert!(got.apply(&buf[..n - 1]).is_err());
        assert_eq!(got, before);
    }

    /// A journal without pages still ends with its (empty) page count, and the pages come back.
    #[test]
    fn journal_pages_round_trip() {
        let mut j = Journal::default();
        let mut buf = [0u8; JOURNAL_MAX];
        let n = j.encode(&mut buf).expect("fits");
        assert_eq!(n, 1 + 1 + 1 + 1 + 1 + 1 + 8 + 4);
        j.pages.set(8);
        j.pages.set(17);
        let n = j.encode(&mut buf).expect("fits");
        let mut got = Journal::default();
        got.apply(&buf[..n]).expect("apply");
        assert!(got.pages.has(8) && got.pages.has(17) && !got.pages.has(9));
    }
}
