//! Arena ratings (mmo.md §15.8, P28): Elo with K = 32. A side is rated at the mean of its
//! members, and each member moves by the side's result.

/// The rating of a character that never fought (`arena_ratings.rating`'s default).
pub const START_RATING: i32 = 1500;
pub const K: f64 = 32.0;

/// How far each side moves: `winner` is side 0 or 1, `None` a draw. The two changes cancel.
pub fn elo_change(side0: &[i32], side1: &[i32], winner: Option<u8>) -> (i32, i32) {
    let mean = |s: &[i32]| {
        if s.is_empty() {
            f64::from(START_RATING)
        } else {
            s.iter().map(|r| f64::from(*r)).sum::<f64>() / s.len() as f64
        }
    };
    let (a, b) = (mean(side0), mean(side1));
    let expected = 1.0 / (1.0 + 10f64.powf((b - a) / 400.0));
    let actual = match winner {
        Some(0) => 1.0,
        Some(_) => 0.0,
        None => 0.5,
    };
    let d = (K * (actual - expected)).round() as i32;
    (d, -d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_sides_move_half_of_k_and_a_draw_nothing() {
        assert_eq!(elo_change(&[1500], &[1500], Some(0)), (16, -16));
        assert_eq!(elo_change(&[1500], &[1500], Some(1)), (-16, 16));
        assert_eq!(elo_change(&[1500], &[1500], None), (0, 0));
    }

    #[test]
    fn an_upset_moves_more_than_the_expected_win() {
        let (favourite, _) = elo_change(&[1900], &[1500], Some(0));
        let (_, outsider) = elo_change(&[1900], &[1500], Some(1));
        assert!(favourite < 16 && outsider > 16, "{favourite} {outsider}");
        // A side is its mean.
        assert_eq!(elo_change(&[1400, 1600], &[1500, 1500], Some(0)), (16, -16));
    }
}
