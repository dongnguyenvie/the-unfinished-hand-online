//! `arena.result` (mmo.md §15.8, P28): the ratings of a rated match, once per match.

use rb_game_ticket::mmo::ArenaResultDto;
use rb_kernel_core::AppError;
use uuid::Uuid;

use super::UseCases;
use crate::domain::elo_change;

impl UseCases {
    /// Applies a match to `arena_ratings`. False when it was applied before, or is no match.
    pub async fn apply_arena_result(&self, r: &ArenaResultDto) -> Result<bool, AppError> {
        let Ok(match_id) = Uuid::parse_str(&r.match_id) else {
            return Ok(false);
        };
        if !(1..=3).contains(&r.bracket) || r.winner.is_some_and(|w| w > 1) {
            return Ok(false);
        }
        let mut players: Vec<(Uuid, u8)> = r
            .players
            .iter()
            .filter(|p| p.team <= 1)
            .filter_map(|p| Some((Uuid::parse_str(&p.character_id).ok()?, p.team)))
            .collect();
        // One lock order for every match.
        players.sort_unstable();
        players.dedup_by_key(|p| p.0);

        let mut tx = self.db.begin().await?;
        if !self
            .store
            .insert_arena_result(&mut tx, match_id, r.bracket, r.winner)
            .await?
        {
            return Ok(false);
        }
        let mut rated = Vec::with_capacity(players.len());
        for (id, team) in players {
            if let Some(rating) = self.store.lock_arena_rating(&mut tx, id, r.bracket).await? {
                rated.push((id, team, rating));
            }
        }
        let side = |t: u8| -> Vec<i32> { rated.iter().filter(|p| p.1 == t).map(|p| p.2).collect() };
        let change = elo_change(&side(0), &side(1), r.winner);
        for &(id, team, rating) in &rated {
            let delta = if team == 0 { change.0 } else { change.1 };
            let won = r.winner.map(|w| w == team);
            self.store
                .write_arena_rating(&mut tx, id, r.bracket, (rating + delta).max(0), won)
                .await?;
        }
        tx.commit().await?;
        Ok(true)
    }

    /// `(rating, wins, losses)` of a character in `bracket` (players per side).
    pub async fn arena_rating(
        &self,
        character: Uuid,
        bracket: u8,
    ) -> Result<Option<(i32, i32, i32)>, AppError> {
        Ok(self
            .store
            .arena_rating(self.db.conn(), character, bracket)
            .await?)
    }
}
