//! Ladders and rift runs (mmo.md §14.3, §14.6, P25): job `rift.result`, the level race and
//! mastery rows a save adds, and the ladder reads.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rb_game_ticket::mmo::{CharacterStateDto, RiftResultDto};
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use serde_json::json;
use uuid::Uuid;

use super::{LadderRow, LadderWrite, UseCases};
use crate::domain::{Board, LADDER_TOP, RACE_LEVEL, RiftRun};

/// How long a ladder is served from memory (§14.6: cached 60 s).
const LADDER_TTL: Duration = Duration::from_secs(60);
/// Ladders kept; the cache is cleared when it grows past this.
const LADDERS_KEPT: usize = 128;

/// `(realm, board, class)`.
type Key = (u16, Board, Option<String>);
/// A ladder and when it was read.
type Page = (Instant, Arc<Vec<LadderRow>>);

/// The ladders served lately.
#[derive(Default)]
pub struct LadderCache {
    pages: Mutex<HashMap<Key, Page>>,
}

impl UseCases {
    /// Job `rift.result`: records the run in `rift_runs` and ranks a keystone cleared in
    /// time, in one transaction. False when the run was applied before, or is none.
    pub async fn apply_rift_result(&self, result: &RiftResultDto) -> Result<bool, AppError> {
        let Some(run) = RiftRun::from_job(result) else {
            tracing::warn!(instance = %result.instance, "rift_result_dropped");
            return Ok(false);
        };
        let at = self.clock.now();
        let mut tx = self.db.begin().await?;
        if !self.store.insert_rift_run(&mut tx, &run, at).await? {
            return Ok(false);
        }
        if let Some(board) = run.board() {
            let classes: Vec<&str> = run.members.iter().map(|m| m.1.as_str()).collect();
            let members: Vec<Uuid> = run.members.iter().map(|m| m.0).collect();
            for &character in &run.present {
                self.store
                    .put_ladder(
                        &mut tx,
                        &LadderWrite {
                            realm: run.realm,
                            board: board.code(),
                            character,
                            score: i64::from(run.level),
                            time_ms: Some(run.time_ms),
                            detail: json!({
                                "instance": run.instance,
                                "classes": classes,
                                "members": members,
                            }),
                            at,
                        },
                    )
                    .await?;
            }
        }
        tx.commit().await?;
        tracing::info!(metric = "rift_runs_total", success = run.success, level = run.level,
            time_ms = run.time_ms, members = run.members.len(), instance = %run.instance,
            "rift_run");
        Ok(true)
    }

    /// The rows a save adds, in its transaction: the level race on reaching the cap, the
    /// mastery ladder on a mastery level. Nothing on every other save.
    pub(crate) async fn record_ladders(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        realm: u16,
        old: &CharacterStateDto,
        new: &CharacterStateDto,
    ) -> Result<(), AppError> {
        let at = self.clock.now();
        let entry = |board: Board, score: i64| LadderWrite {
            realm,
            board: board.code(),
            character,
            score,
            time_ms: None,
            detail: json!({ "playedS": new.played_s }),
            at,
        };
        if old.level < RACE_LEVEL && new.level >= RACE_LEVEL {
            let row = entry(Board::LevelRace, i64::from(RACE_LEVEL));
            self.store.put_ladder(tx, &row).await?;
        }
        if new.mastery_level > old.mastery_level {
            let row = entry(Board::Mastery, i64::from(new.mastery_level));
            self.store.put_ladder(tx, &row).await?;
        }
        Ok(())
    }

    /// `GET /v1/mmo/ladders/{board}`: the top of a board, of one class if named.
    pub async fn ladder(
        &self,
        realm: u16,
        board: Board,
        class: Option<&str>,
    ) -> Result<Arc<Vec<LadderRow>>, AppError> {
        let key: Key = (realm, board, class.map(str::to_owned));
        let now = Instant::now();
        {
            let pages = self
                .ladders
                .pages
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if let Some((at, page)) = pages.get(&key)
                && now.duration_since(*at) < LADDER_TTL
            {
                return Ok(page.clone());
            }
        }
        let rows = self
            .store
            .ladder(self.db.conn(), realm, board.code(), class, LADDER_TOP)
            .await?;
        let page = Arc::new(rows);
        let mut pages = self
            .ladders
            .pages
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if pages.len() >= LADDERS_KEPT {
            pages.retain(|_, (at, _)| now.duration_since(*at) < LADDER_TTL);
            if pages.len() >= LADDERS_KEPT {
                pages.clear();
            }
        }
        pages.insert(key, (now, page.clone()));
        Ok(page)
    }
}
