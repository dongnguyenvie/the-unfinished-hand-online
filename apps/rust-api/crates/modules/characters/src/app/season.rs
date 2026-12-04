//! Seasons (mmo.md §14.5, P26): the season journey and its rewards, and job `season.merge`.
//!
//! - **Journey**: a seasonal character takes each goal's reward once, while its season runs, by
//!   mail (`season_rewards` holds one row per reward, so a repeated claim gives nothing).
//! - **Freeze**: from the season's end its ladders take no row (`put_ladder`), and the first run
//!   after the end mails the top of each board its title, once (`frozen_at`).
//! - **Merge**: from [`MERGE_GRACE_MIN`] after the end, one transaction per account moves its
//!   seasonal characters with their items, gold and mail to the eternal realm, cancels their
//!   listings (the items come back by mail) and mails the seasonal stash to a character, eight
//!   items a mail. An online character is kicked and its account waits for a later run. When
//!   nothing is left in the realm, the house cup closes, its winners get the cup title, and
//!   `merged_at` ends the season. Every step reads what is left, so a second run (or two runs
//!   at once, on the row locks of the characters and the stash) changes nothing.
//!
//! What writes into a season's realm while it may be merged reads the realm under a lock: a
//! journey claim and a GM gift under the character's row, a seasonal create under the season's
//! row, which the close takes too before it looks once more for anything left.

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use rb_game_ticket::mmo::{
    KICK_SEASON_ENDED, LedgerEntryDto, LedgerKind, MAIL_TITLE_REF, MailKind, OwnerKind,
};
use rb_kernel_core::AppError;
use rb_kernel_db::Tx;
use rb_mod_social_port::KickNotice;
use uuid::Uuid;

use super::{NewSeasonReward, SeasonRow, UseCases, uuid_of};
use crate::domain::season::{
    CUP_REWARD, MERGE_ACCOUNTS_PER_RUN, MERGE_GRACE_MIN, MERGE_MAIL_ITEMS, journey_reward,
    ladder_item, ladder_reward,
};
use crate::domain::{Board, CLASSES, CharactersError, Progress, SEASONS, Season, season_by_key};

/// A season as served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonInfo {
    pub key: String,
    pub number: u16,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

impl From<&SeasonRow> for SeasonInfo {
    fn from(s: &SeasonRow) -> Self {
        Self {
            key: s.key.clone(),
            number: s.id,
            starts_at: s.starts_at,
            ends_at: s.ends_at,
        }
    }
}

/// One journey goal of a character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalView {
    pub id: &'static str,
    pub kind: &'static str,
    pub target: u32,
    pub progress: u32,
    pub gold: u32,
    pub title: Option<&'static str>,
    pub claimed: bool,
}

/// A seasonal character's journey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonJourney {
    pub season: SeasonInfo,
    /// The season has ended: nothing more can be claimed.
    pub ended: bool,
    pub goals: Vec<GoalView>,
}

/// What one run of `season.merge` did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MergeRun {
    /// Seasons whose ladders froze in this run.
    pub frozen: u32,
    /// Rewards mailed (ladder titles and the cup).
    pub rewards: u32,
    /// Accounts moved to the eternal realm.
    pub accounts: u32,
    pub characters: u64,
    /// Characters kicked (their accounts wait for a later run).
    pub kicked: u32,
    /// Seasons merged for good.
    pub merged: u32,
}

impl MergeRun {
    fn add(&mut self, o: Self) {
        self.frozen += o.frozen;
        self.rewards += o.rewards;
        self.accounts += o.accounts;
        self.characters += o.characters;
        self.kicked += o.kicked;
        self.merged += o.merged;
    }
}

fn time_of(s: &str) -> Result<DateTime<Utc>, AppError> {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|_| AppError::internal("bad season time"))
}

/// The mail reference that grants `title` when the mail is taken.
fn title_ref(title: &str) -> String {
    format!("{MAIL_TITLE_REF}{title}")
}

impl UseCases {
    /// Writes the content seasons into `seasons` (a frozen or merged one keeps its row).
    pub async fn sync_seasons(&self) -> Result<(), AppError> {
        let mut tx = self.db.begin().await?;
        for s in SEASONS {
            let (starts, ends) = (time_of(s.starts)?, time_of(s.ends)?);
            self.store
                .sync_season(&mut tx, s.number, s.key, starts, ends)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// `GET /v1/mmo/seasons/current`: the season running now.
    pub async fn current_season(&self) -> Result<Option<SeasonInfo>, AppError> {
        let now = self.clock.now();
        let s = self.store.live_season(self.db.conn(), now).await?;
        Ok(s.as_ref().map(SeasonInfo::from))
    }

    /// `GET /v1/mmo/characters/{id}/season`: the journey of one of my seasonal characters.
    pub async fn season_journey(&self, user_id: &str, id: &str) -> Result<SeasonJourney, AppError> {
        let (user, id) = (uuid_of(user_id)?, uuid_of(id)?);
        let (row, content) = self.seasonal(user, id).await?;
        let c = self
            .store
            .get(self.db.conn(), id, user)
            .await?
            .ok_or(CharactersError::NotFound)?;
        let p = Progress {
            level: c.state.level,
            world_tier: c.state.world_tier,
            mastery: c.state.mastery_level,
            keystone: self.store.keystone_best(self.db.conn(), id, row.id).await?,
        };
        let taken = self
            .store
            .season_rewards_of(self.db.conn(), row.id, id)
            .await?;
        let goals = content
            .journey
            .iter()
            .map(|g| GoalView {
                id: g.id,
                kind: g.goal.kind(),
                target: g.goal.target(),
                progress: g.goal.progress(&p),
                gold: g.gold,
                title: g.title,
                claimed: taken.contains(&journey_reward(g.id)),
            })
            .collect();
        Ok(SeasonJourney {
            ended: row.ends_at <= self.clock.now() || row.merged_at.is_some(),
            season: SeasonInfo::from(&row),
            goals,
        })
    }

    /// `POST /v1/mmo/characters/{id}/season/claim`: mails a reached goal's reward, once.
    pub async fn claim_season_goal(
        &self,
        user_id: &str,
        id: &str,
        goal: &str,
    ) -> Result<SeasonJourney, AppError> {
        let journey = self.season_journey(user_id, id).await?;
        if journey.ended {
            return Err(CharactersError::SeasonEnded.into());
        }
        let Some(g) = journey.goals.iter().find(|g| g.id == goal) else {
            return Err(AppError::not_found("no such goal"));
        };
        if g.claimed {
            return Err(CharactersError::AlreadyClaimed.into());
        }
        if g.progress < g.target {
            return Err(CharactersError::NotReached.into());
        }
        let (user, character) = (uuid_of(user_id)?, uuid_of(id)?);
        let realm = journey.season.number;
        let reward = journey_reward(g.id);
        let reference = g.title.map_or_else(|| reward.clone(), title_ref);
        let now = self.clock.now();
        let mut tx = self.db.begin().await?;
        // The journey above was read without a lock, and the season may have been merged
        // since. Under the character's lock either this mail commits first and the merge moves
        // it, or the merge did and the character is no longer in the season.
        let row = self
            .store
            .lock(&mut tx, character, user)
            .await?
            .ok_or(CharactersError::NotFound)?;
        if row.realm != realm {
            return Err(CharactersError::SeasonEnded.into());
        }
        let m = self.new_mail(
            realm,
            character,
            MailKind::Season,
            u64::from(g.gold),
            &reference,
        );
        let r = NewSeasonReward {
            season: realm,
            reward: &reward,
            character,
            rank: None,
            mail: m.id,
            at: now,
        };
        if !self.store.insert_season_reward(&mut tx, &r).await? {
            return Err(CharactersError::AlreadyClaimed.into());
        }
        self.store.insert_mail(&mut tx, &m).await?;
        self.notify_after_commit(&mut tx, vec![(character, m.id)]);
        tx.commit().await?;
        tracing::info!(character_id = %character, season = realm, goal,
            metric = "season_rewards_total", reward = "journey", "season goal claimed");
        self.season_journey(user_id, id).await
    }

    /// A live seasonal character of the account, its season row and content.
    async fn seasonal(
        &self,
        user: Uuid,
        id: Uuid,
    ) -> Result<(SeasonRow, &'static Season), AppError> {
        let c = self
            .store
            .get(self.db.conn(), id, user)
            .await?
            .ok_or(CharactersError::NotFound)?;
        let row = self
            .store
            .season(self.db.conn(), c.realm)
            .await?
            .filter(|s| s.id == c.realm && c.realm != 0)
            .ok_or(CharactersError::NoSeason)?;
        let content = season_by_key(&row.key).ok_or(CharactersError::NoSeason)?;
        Ok((row, content))
    }

    /// Job `season.merge` (every 5 minutes on the worker): syncs the content seasons, then
    /// freezes and merges every season past its end.
    pub async fn merge_seasons(&self) -> Result<MergeRun, AppError> {
        self.sync_seasons().await?;
        let now = self.clock.now();
        let mut run = MergeRun::default();
        for s in self.store.ended_seasons(self.db.conn(), now).await? {
            run.add(self.merge_season(s.id).await?);
        }
        if run != MergeRun::default() {
            tracing::info!(
                frozen = run.frozen,
                rewards = run.rewards,
                accounts = run.accounts,
                characters = run.characters,
                kicked = run.kicked,
                merged = run.merged,
                metric = "season_merge_total",
                "season merge"
            );
        }
        Ok(run)
    }

    /// One season's step of `season.merge`; nothing before its end or after its merge.
    pub async fn merge_season(&self, season: u16) -> Result<MergeRun, AppError> {
        let now = self.clock.now();
        let mut run = MergeRun::default();
        let Some(row) = self.store.season(self.db.conn(), season).await? else {
            return Ok(run);
        };
        if season == 0 || row.ends_at > now || row.merged_at.is_some() {
            return Ok(run);
        }
        let Some(content) = season_by_key(&row.key) else {
            tracing::warn!(season, key = row.key, "season_merge_unknown_season");
            return Ok(run);
        };
        if row.frozen_at.is_none() {
            run.add(self.freeze_season(season, content).await?);
        }
        let merging = now >= row.ends_at + ChronoDuration::minutes(MERGE_GRACE_MIN);
        let accounts = self
            .store
            .realm_accounts(self.db.conn(), season, MERGE_ACCOUNTS_PER_RUN)
            .await?;
        for user in accounts {
            run.add(self.merge_account(season, user, merging).await?);
        }
        if merging && !self.store.left_in_realm(self.db.conn(), season).await? {
            run.add(self.close_season(season, content).await?);
        }
        Ok(run)
    }

    /// Mails the ladder titles and optional unique items of the season (once) and marks its
    /// ladders frozen.
    async fn freeze_season(&self, season: u16, content: &Season) -> Result<MergeRun, AppError> {
        let now = self.clock.now();
        let mut run = MergeRun::default();
        // Reserve global item UIDs before opening the transaction so a block refill never nests
        // a pool checkout inside the season lock.
        let item_slots: usize = content
            .ladder
            .iter()
            .filter(|r| r.item.is_some())
            .map(|r| {
                usize::from(r.top)
                    * if r.board == Board::RiftSolo {
                        CLASSES.len()
                    } else {
                        1
                    }
            })
            .sum();
        let mut uids = if item_slots == 0 {
            Vec::new()
        } else {
            self.uids.take(item_slots).await?
        };
        let mut tx = self.db.begin().await?;
        let Some(row) = self.store.lock_season(&mut tx, season).await? else {
            return Ok(run);
        };
        if row.frozen_at.is_some() {
            return Ok(run);
        }
        // No mail notice: the characters are being kicked, and the mail moves with them.
        for reward in content.ladder {
            let key = ladder_reward(reward.board);
            // The solo rift ladder ranks each class on its own (§14.6).
            let classes: Vec<Option<&str>> = if reward.board == Board::RiftSolo {
                CLASSES.iter().map(|c| Some(c.id)).collect()
            } else {
                vec![None]
            };
            for class in classes {
                let top = self
                    .store
                    .ladder(
                        tx.conn(),
                        season,
                        reward.board.code(),
                        class,
                        i64::from(reward.top),
                    )
                    .await?;
                for (rank, entry) in top.iter().enumerate() {
                    let rank = u32::try_from(rank + 1).unwrap_or(u32::MAX);
                    if self
                        .reward_mail(
                            &mut tx,
                            season,
                            &key,
                            entry.character_id,
                            Some(rank),
                            reward.title,
                            reward.item,
                            &mut uids,
                        )
                        .await?
                    {
                        run.rewards += 1;
                    }
                }
            }
        }
        self.store.set_frozen(&mut tx, season, now).await?;
        tx.commit().await?;
        run.frozen = 1;
        Ok(run)
    }

    /// A title (and optional unique item) reward of the season by mail, once: false when it was
    /// granted before or the character no longer exists.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn reward_mail(
        &self,
        tx: &mut Tx<'_>,
        season: u16,
        reward: &str,
        character: Uuid,
        rank: Option<u32>,
        title: &str,
        item: Option<&str>,
        uids: &mut Vec<u64>,
    ) -> Result<bool, AppError> {
        let reference = title_ref(title);
        let m = self.new_mail(season, character, MailKind::Season, 0, &reference);
        let r = NewSeasonReward {
            season,
            reward,
            character,
            rank,
            mail: m.id,
            at: self.clock.now(),
        };
        if !self.store.insert_season_reward(tx, &r).await? {
            return Ok(false);
        }
        self.store.insert_mail(tx, &m).await?;
        if let Some(base) = item {
            let uid = uids
                .pop()
                .ok_or_else(|| AppError::internal("missing season reward uid"))?;
            let it = ladder_item(base, uid);
            self.store
                .insert_items(tx, season, OwnerKind::Mail, m.id, &[it])
                .await?;
            let ledger = LedgerEntryDto {
                kind: LedgerKind::ItemIn,
                amount: 1,
                item_uid: Some(uid),
                reference: Some(format!("season:{season}:{reward}")),
            };
            self.store
                .append_ledger(tx, character, 0, 0, &[ledger])
                .await?;
        }
        Ok(true)
    }

    /// Moves one account's part of the season to the eternal realm, unless one of its
    /// seasonal characters is online (kicked, the account waits) or it is still the grace.
    async fn merge_account(
        &self,
        season: u16,
        user: Uuid,
        merging: bool,
    ) -> Result<MergeRun, AppError> {
        let mut run = MergeRun::default();
        let mut tx = self.db.begin().await?;
        let chars = self
            .store
            .lock_realm_characters(&mut tx, user, season)
            .await?;
        let mut online = false;
        for c in chars.iter().filter(|c| !c.deleted) {
            if self.presence.online(c.id).await? {
                online = true;
                let notice = KickNotice {
                    character_id: c.id.hyphenated().to_string(),
                    reason: KICK_SEASON_ENDED.to_owned(),
                };
                if let Err(e) = self.gm_bus.kick(c.id, &notice).await {
                    tracing::warn!(character_id = %c.id, error = %e, "season_kick_failed");
                }
                run.kicked += 1;
            }
        }
        if online || !merging {
            return Ok(run);
        }
        let ids: Vec<Uuid> = chars.iter().map(|c| c.id).collect();
        let mut notices = Vec::new();
        // Listings close in the season's realm; their items come back with the mail below.
        for (listing, seller, uid) in self
            .store
            .cancel_realm_listings(&mut tx, &ids, season)
            .await?
        {
            let reference = listing.hyphenated().to_string();
            let m = self.new_mail(season, seller, MailKind::MarketReturn, 0, &reference);
            self.store.insert_mail(&mut tx, &m).await?;
            self.store.move_to_mail(&mut tx, m.id, &[uid]).await?;
            notices.push((seller, m.id));
        }
        run.characters = self.store.move_to_eternal(&mut tx, &ids, season).await?;
        // The seasonal stash cannot join the eternal one (its slots are taken): it comes by
        // mail to the oldest live seasonal character, else the oldest eternal one.
        let stash = self.store.stash_uids(tx.conn(), user, season).await?;
        if !stash.is_empty() {
            let to = match chars.iter().find(|c| !c.deleted) {
                Some(c) => Some(c.id),
                None => match self.store.oldest_eternal(tx.conn(), user).await? {
                    Some(id) => Some(id),
                    None => chars.first().map(|c| c.id),
                },
            };
            if let Some(to) = to {
                let reference = format!("season:{season}:stash");
                for part in stash.chunks(MERGE_MAIL_ITEMS) {
                    let m = self.new_mail(0, to, MailKind::Season, 0, &reference);
                    self.store.insert_mail(&mut tx, &m).await?;
                    self.store.set_items_realm(&mut tx, part, 0).await?;
                    self.store.move_to_mail(&mut tx, m.id, part).await?;
                    notices.push((to, m.id));
                }
            }
        }
        self.notify_after_commit(&mut tx, notices);
        tx.commit().await?;
        run.accounts = 1;
        tracing::info!(user_id = %user, season, characters = run.characters,
            stash = stash.len(), "season account merged");
        Ok(run)
    }

    /// Closes the house cup, mails its title to the winners and ends the season.
    async fn close_season(&self, season: u16, content: &Season) -> Result<MergeRun, AppError> {
        let now = self.clock.now();
        let mut run = MergeRun::default();
        let mut tx = self.db.begin().await?;
        let Some(row) = self.store.lock_season(&mut tx, season).await? else {
            return Ok(run);
        };
        if row.merged_at.is_some() {
            return Ok(run);
        }
        // A seasonal create holds the season's row until it commits, so its character may
        // have arrived since the caller looked. A later run moves it.
        if self.store.left_in_realm(tx.conn(), season).await? {
            return Ok(run);
        }
        if let Some(winners) = self.social.close_cup(&mut tx, season, now).await?
            && let Some(title) = content.cup_title
        {
            // The winners are in the eternal realm by now: the mail goes there.
            for character in winners {
                let reference = title_ref(title);
                let m = self.new_mail(0, character, MailKind::Season, 0, &reference);
                let r = NewSeasonReward {
                    season,
                    reward: CUP_REWARD,
                    character,
                    rank: None,
                    mail: m.id,
                    at: now,
                };
                if self.store.insert_season_reward(&mut tx, &r).await? {
                    self.store.insert_mail(&mut tx, &m).await?;
                    run.rewards += 1;
                }
            }
        }
        self.store.set_merged(&mut tx, season, now).await?;
        tx.commit().await?;
        run.merged = 1;
        tracing::info!(season, rewards = run.rewards, "season merged");
        Ok(run)
    }
}
