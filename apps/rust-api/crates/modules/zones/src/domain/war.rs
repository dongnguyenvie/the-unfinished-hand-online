//! Territory rules without IO (mmo.md §15.7, P28): who takes a territory when a war is settled.

/// The house keys in `owner` and score order (`content/houses.json`).
pub const HOUSE_KEYS: [&str; 3] = ["sepia", "graphite", "chalk"];
/// A war is settled this long after its end: the last score of every channel has had time to
/// come through the queue.
pub const SETTLE_GRACE_S: i64 = 90;
/// More than any channel can score in a war.
pub const SCORE_MAX: u32 = 100_000_000;

/// The holder after a war with the summed `score`: the one house with the highest score takes
/// the territory. A tie at the top goes to the holder when it is among the tied, and otherwise
/// nobody takes it, so the holder stays; as it does when nobody scored.
pub fn winner(score: [u64; 3], holder: Option<u8>) -> Option<u8> {
    let best = score[0].max(score[1]).max(score[2]);
    let mut top = (0u8..3).filter(|h| score[usize::from(*h)] == best);
    match (top.next(), top.next()) {
        (Some(h), None) if best > 0 => Some(h),
        _ => holder,
    }
}

/// The house the war's cup points go to: the holder after it, when it scored the most.
pub fn cup_winner(score: [u64; 3], owner: Option<u8>) -> Option<u8> {
    let best = score[0].max(score[1]).max(score[2]);
    owner.filter(|h| best > 0 && score.get(usize::from(*h)) == Some(&best))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_score_takes_it_and_ties_go_to_the_holder() {
        assert_eq!(winner([10, 30, 20], None), Some(1));
        assert_eq!(winner([10, 30, 20], Some(0)), Some(1));
        assert_eq!(winner([30, 30, 20], Some(1)), Some(1));
        // Two challengers tie above the holder: nobody took it.
        assert_eq!(winner([30, 30, 20], Some(2)), Some(2));
        assert_eq!(winner([30, 30, 0], None), None);
        assert_eq!(winner([0, 0, 0], Some(2)), Some(2));
        assert_eq!(winner([0, 0, 0], None), None);
        assert_eq!(cup_winner([10, 30, 20], Some(1)), Some(1));
        assert_eq!(cup_winner([30, 30, 20], Some(1)), Some(1));
        assert_eq!(cup_winner([30, 30, 20], Some(2)), None);
        assert_eq!(cup_winner([0, 0, 0], Some(2)), None);
    }
}
