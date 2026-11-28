//! `Journal` (S→C, `docs/specs/mmo.md` §9.1): what the quest log holds beyond the active slots of
//! `OwnerState`: the quests turned in and the quests an NPC would hand out now. Sent whole, only
//! when it changed. `tag · done_len u8 · done_len × u64 · open_len u8 · open_len × u64`, with the
//! trailing empty words left off.

use rb_sim_world::zone::ZoneWorld;
use rb_sim_world::zone::systems::quests::QuestBits;

use crate::error::{DecodeError, EncodeError};
use crate::msg::MsgTag;

/// Words of one quest set.
pub const JOURNAL_WORDS: usize = QuestBits::BITS / 64;
const _: () = assert!(JOURNAL_WORDS <= u8::MAX as usize);
/// The largest message: both sets with every word.
pub const JOURNAL_MAX: usize = 1 + 2 * (1 + JOURNAL_WORDS * 8);

/// The two quest sets of one avatar (bit `n`: quest id `n`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Journal {
    /// Turned in (a repeatable until it resets).
    pub done: QuestBits,
    /// An NPC or an area would hand it out now.
    pub open: QuestBits,
}

/// Words up to the last one with a bit set.
fn used(bits: &QuestBits) -> usize {
    bits.words
        .iter()
        .rposition(|w| *w != 0)
        .map_or(0, |i| i + 1)
}

impl Journal {
    /// The journal of avatar `slot`. False when the slot is empty.
    pub fn fill(&mut self, w: &ZoneWorld, slot: u16) -> bool {
        w.quest_journal(slot, &mut self.done, &mut self.open)
    }

    pub fn encode(&self, out: &mut [u8]) -> Result<usize, EncodeError> {
        let sets = [&self.done, &self.open];
        let need = 1 + sets.iter().map(|s| 1 + used(s) * 8).sum::<usize>();
        if need > out.len() {
            return Err(EncodeError::Overflow);
        }
        out[0] = MsgTag::Journal as u8;
        let mut at = 1;
        for set in sets {
            let n = used(set);
            out[at] = n as u8;
            at += 1;
            for word in &set.words[..n] {
                out[at..at + 8].copy_from_slice(&word.to_le_bytes());
                at += 8;
            }
        }
        Ok(at)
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
        if !rest.is_empty() {
            return Err(DecodeError::BadLength);
        }
        *self = next;
        Ok(())
    }
}
