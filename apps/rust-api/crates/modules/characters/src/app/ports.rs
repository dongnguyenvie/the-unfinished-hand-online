//! What the use cases need from the outside; `infra` implements them.

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use rb_game_ticket::mmo::{
    CharacterStateDto, GmTeleportDto, ItemDto, LedgerEntryDto, ListingStatus, LookDto, MailDto,
    MailKind, MailNoticeDto, OwnerKind, PkKillDto, QuestDto, VendettaDto,
};
use rb_kernel_core::AppError;
use rb_kernel_db::{Conn, DbError, Tx};
pub use rb_mod_admin_port::StaffAction;
use rb_mod_social_port::KickNotice;
use uuid::Uuid;

use crate::domain::{EconomyRow, HourGain, RiftRun};

/// A `characters` row.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub class: String,
    pub look: LookDto,
    pub realm: u16,
    pub state: CharacterStateDto,
    pub lease_epoch: u64,
    pub save_seq: u64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    /// Played by the wanderers service (issue 116); never in a client response.
    pub wanderer: bool,
    /// A wanderer of the Scrapers (§11.9); only with `wanderer`.
    pub scraper: bool,
}

/// A worn item the character select screen draws on its hero (`listCharacters`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WornPiece {
    pub character: Uuid,
    /// The equip slot index (`EQUIP_SLOTS`).
    pub slot: u16,
    /// An `item_bases` key.
    pub base: String,
    /// A `uniques` key.
    pub unique: Option<String>,
    pub rarity: u8,
    pub ilvl: u16,
    pub upgrade: u8,
}

/// A real character that saved or entered lately (the wanderers' demand, issue 116).
#[derive(Debug, Clone, PartialEq)]
pub struct RecentPlayer {
    pub id: Uuid,
    pub realm: u16,
    pub level: u16,
    pub zone_key: String,
    pub pos_x: f32,
    pub pos_z: f32,
}

/// The row of a new character.
#[derive(Debug, Clone)]
pub struct NewCharacter<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: &'a str,
    pub name_key: &'a str,
    pub class: &'a str,
    pub look: &'a LookDto,
    pub realm: u16,
    pub state: &'a CharacterStateDto,
}

/// An item of a save with its owner.
#[derive(Debug, Clone, Copy)]
pub struct OwnedItem<'a> {
    pub owner_kind: OwnerKind,
    pub owner_id: Uuid,
    pub item: &'a ItemDto,
}

/// The fence of a save, from the locked row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lease {
    pub user_id: Uuid,
    pub realm: u16,
    pub lease_epoch: u64,
    pub save_seq: u64,
}

/// How many rows the purge removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Purged {
    pub characters: u64,
    pub items: u64,
}

/// `economy_daily` (P22).
#[async_trait]
pub trait EconomyStore: Send + Sync {
    /// Replaces the rows of `day` (UTC) with the sums of its ledger and market sales; the new
    /// rows.
    async fn roll_up_economy(
        &self,
        tx: &mut Tx<'_>,
        day: NaiveDate,
    ) -> Result<Vec<EconomyRow>, DbError>;
}

/// A row to put on a ladder (§14.6); the character's class and realm come from its own row.
#[derive(Debug, Clone)]
pub struct LadderWrite {
    pub realm: u16,
    /// [`crate::domain::Board::code`].
    pub board: i16,
    pub character: Uuid,
    pub score: i64,
    pub time_ms: Option<u32>,
    pub detail: serde_json::Value,
    pub at: DateTime<Utc>,
}

/// One ladder entry of a live character, as served.
#[derive(Debug, Clone, PartialEq)]
pub struct LadderRow {
    pub character_id: Uuid,
    pub name: String,
    pub class: String,
    pub level: u16,
    pub score: i64,
    pub time_ms: Option<u32>,
    pub detail: serde_json::Value,
    pub at: DateTime<Utc>,
}

/// `ladder_entries` and `rift_runs` (§14.3, §14.6, P25).
#[async_trait]
pub trait LadderStore: Send + Sync {
    /// Records a rift run; false when its instance was recorded before.
    async fn insert_rift_run(
        &self,
        tx: &mut Tx<'_>,
        run: &RiftRun,
        at: DateTime<Utc>,
    ) -> Result<bool, DbError>;
    /// The character's one row on the board keeps the best entry: the higher score, then the
    /// shorter time. A deleted character or one of another realm gets none, and so does a
    /// season's ladder once the season ended or froze (P26).
    async fn put_ladder(&self, tx: &mut Tx<'_>, entry: &LadderWrite) -> Result<(), DbError>;
    /// The best `limit` entries: score, then time, then who was there first.
    async fn ladder(
        &self,
        conn: Conn<'_>,
        realm: u16,
        board: i16,
        class: Option<&str>,
        limit: i64,
    ) -> Result<Vec<LadderRow>, DbError>;
    /// The realms with an entry on the board (the weekly rewards go to each).
    async fn ladder_realms(&self, conn: Conn<'_>, board: i16) -> Result<Vec<u16>, DbError>;
}

/// A `seasons` row (§14.5, P26).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonRow {
    /// The realm.
    pub id: u16,
    /// The content key (`seasons.name`).
    pub key: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    /// The ladders are frozen and their rewards mailed.
    pub frozen_at: Option<DateTime<Utc>>,
    /// Everything of the realm is in the eternal realm and the house cup is closed.
    pub merged_at: Option<DateTime<Utc>>,
}

/// A seasonal character of an account being merged (`FOR UPDATE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RealmCharacter {
    pub id: Uuid,
    pub deleted: bool,
}

/// A season reward granted once (`season_rewards`).
#[derive(Debug, Clone)]
pub struct NewSeasonReward<'a> {
    pub season: u16,
    pub reward: &'a str,
    pub character: Uuid,
    pub rank: Option<u32>,
    pub mail: Uuid,
    pub at: DateTime<Utc>,
}

/// `seasons`, `season_rewards` and the season merge (§14.5, P26). The merge writes run in one
/// transaction per account.
#[async_trait]
pub trait SeasonStore: Send + Sync {
    /// Inserts or updates the row of a content season; a frozen or merged season keeps its
    /// row.
    async fn sync_season(
        &self,
        tx: &mut Tx<'_>,
        id: u16,
        key: &str,
        starts_at: DateTime<Utc>,
        ends_at: DateTime<Utc>,
    ) -> Result<(), DbError>;
    async fn season(&self, conn: Conn<'_>, id: u16) -> Result<Option<SeasonRow>, DbError>;
    /// The season running at `now` (started, not ended, not merged); the lowest id first.
    async fn live_season(
        &self,
        conn: Conn<'_>,
        now: DateTime<Utc>,
    ) -> Result<Option<SeasonRow>, DbError>;
    /// [`Self::live_season`], `FOR SHARE`: until the commit the season cannot close. A
    /// season that closes while this waits is not returned.
    async fn lock_live_season(
        &self,
        tx: &mut Tx<'_>,
        now: DateTime<Utc>,
    ) -> Result<Option<SeasonRow>, DbError>;
    /// Seasons past their end and not merged yet.
    async fn ended_seasons(
        &self,
        conn: Conn<'_>,
        now: DateTime<Utc>,
    ) -> Result<Vec<SeasonRow>, DbError>;
    /// `FOR UPDATE`: the season row.
    async fn lock_season(&self, tx: &mut Tx<'_>, id: u16) -> Result<Option<SeasonRow>, DbError>;
    async fn set_frozen(&self, tx: &mut Tx<'_>, id: u16, at: DateTime<Utc>) -> Result<(), DbError>;
    async fn set_merged(&self, tx: &mut Tx<'_>, id: u16, at: DateTime<Utc>) -> Result<(), DbError>;
    /// Up to `limit` accounts with characters (or the stash of a character's account) left in
    /// `realm`.
    async fn realm_accounts(
        &self,
        conn: Conn<'_>,
        realm: u16,
        limit: i64,
    ) -> Result<Vec<Uuid>, DbError>;
    /// `FOR UPDATE`: every character of the account in `realm`, deleted ones too, oldest
    /// first.
    async fn lock_realm_characters(
        &self,
        tx: &mut Tx<'_>,
        user: Uuid,
        realm: u16,
    ) -> Result<Vec<RealmCharacter>, DbError>;
    /// The account's oldest live character of the eternal realm.
    async fn oldest_eternal(&self, conn: Conn<'_>, user: Uuid) -> Result<Option<Uuid>, DbError>;
    /// Cancels the open listings of `sellers` in `realm`: `(listing, seller, item uid)`.
    async fn cancel_realm_listings(
        &self,
        tx: &mut Tx<'_>,
        sellers: &[Uuid],
        realm: u16,
    ) -> Result<Vec<(Uuid, Uuid, u64)>, DbError>;
    /// Moves `characters` of `realm`, their items and their mail (with its items) to the
    /// eternal realm and fences their leases (the epoch goes up): the count of characters
    /// moved.
    async fn move_to_eternal(
        &self,
        tx: &mut Tx<'_>,
        characters: &[Uuid],
        realm: u16,
    ) -> Result<u64, DbError>;
    /// The uids of the account's stash in `realm`, in slot order, their rows locked: a second
    /// merge of the account waits, then finds them gone. Call it in a transaction.
    async fn stash_uids(&self, conn: Conn<'_>, user: Uuid, realm: u16)
    -> Result<Vec<u64>, DbError>;
    /// Sets the realm of item rows `uids`.
    async fn set_items_realm(
        &self,
        tx: &mut Tx<'_>,
        uids: &[u64],
        realm: u16,
    ) -> Result<(), DbError>;
    /// False when the reward was granted before (or the character is gone).
    async fn insert_season_reward(
        &self,
        tx: &mut Tx<'_>,
        r: &NewSeasonReward<'_>,
    ) -> Result<bool, DbError>;
    /// Whether anyone was granted `reward` of `season`.
    async fn season_reward_granted(
        &self,
        conn: Conn<'_>,
        season: u16,
        reward: &str,
    ) -> Result<bool, DbError>;
    /// The rewards of `season` granted to the character.
    async fn season_rewards_of(
        &self,
        conn: Conn<'_>,
        season: u16,
        character: Uuid,
    ) -> Result<Vec<String>, DbError>;
    /// The highest keystone the character cleared in time in `realm` (the rift ladders); 0
    /// with none.
    async fn keystone_best(
        &self,
        conn: Conn<'_>,
        character: Uuid,
        realm: u16,
    ) -> Result<u16, DbError>;
    /// Whether characters, or the stash of an account that has a character, remain in
    /// `realm`.
    async fn left_in_realm(&self, conn: Conn<'_>, realm: u16) -> Result<bool, DbError>;
}

#[async_trait]
pub trait CharacterStore:
    MarketStore + EconomyStore + OpsStore + LadderStore + SeasonStore + Send + Sync
{
    /// Live characters of the account in the realm.
    async fn count_live(&self, conn: Conn<'_>, user: Uuid, realm: u16) -> Result<i64, DbError>;
    /// The highest level among the account's live characters of the realm; 0 with none.
    async fn max_level(&self, conn: Conn<'_>, user: Uuid, realm: u16) -> Result<u16, DbError>;
    /// A unique violation on `characters_name` means the name is taken.
    async fn insert(&self, tx: &mut Tx<'_>, c: &NewCharacter<'_>) -> Result<(), DbError>;
    /// The live characters of the account, oldest first.
    async fn list(&self, conn: Conn<'_>, user: Uuid) -> Result<Vec<CharacterRow>, DbError>;
    /// The drawn worn items (weapons and armour, not jewels or the mount) of the account's
    /// live characters.
    async fn worn(&self, conn: Conn<'_>, user: Uuid) -> Result<Vec<WornPiece>, DbError>;
    /// A live character of the account.
    async fn get(
        &self,
        conn: Conn<'_>,
        id: Uuid,
        user: Uuid,
    ) -> Result<Option<CharacterRow>, DbError>;
    /// Every character of the account, deleted ones too (the data export).
    async fn all_of(&self, conn: Conn<'_>, user: Uuid) -> Result<Vec<CharacterRow>, DbError>;
    /// `FOR UPDATE`: a live character of the account.
    async fn lock(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        user: Uuid,
    ) -> Result<Option<CharacterRow>, DbError>;
    /// `FOR UPDATE`: the fence of a live character.
    async fn lock_lease(&self, tx: &mut Tx<'_>, id: Uuid) -> Result<Option<Lease>, DbError>;
    /// Sets `deleted_at`; false when it is not a live character of the account.
    async fn soft_delete(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        user: Uuid,
        now: DateTime<Utc>,
    ) -> Result<bool, DbError>;
    /// No live character has the key.
    async fn name_free(&self, conn: Conn<'_>, name_key: &str) -> Result<bool, DbError>;
    /// The fenced write (M7): `WHERE lease_epoch = epoch AND save_seq < seq`; false when it
    /// matched no row (a stale save). With no `seq` (a GM edit under the row lock) only the
    /// epoch fences and `save_seq` stays.
    async fn write_state(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        epoch: u64,
        seq: Option<u64>,
        state: &CharacterStateDto,
    ) -> Result<bool, DbError>;
    /// `lease_epoch += 1, save_seq = 0`; the new epoch.
    async fn bump_epoch(&self, tx: &mut Tx<'_>, id: Uuid) -> Result<u64, DbError>;
    /// Inserts or updates `items` in `realm`. A row is updated only when the stored one belongs
    /// to the character or the account stash, or its uid is in `take` (a trade or PK-loot
    /// entry): those owned by others are left alone. The uids written.
    async fn upsert_items(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        user: Uuid,
        realm: u16,
        items: &[OwnedItem<'_>],
        take: &[u64],
    ) -> Result<Vec<u64>, DbError>;
    /// Locks the rows of the uids in `takes` (each with when it was got, as a `pk-loot` `ref`
    /// begins) and returns those another character picked up later: that pick-up stands.
    async fn taken_later(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        takes: &[(u64, String)],
    ) -> Result<Vec<u64>, DbError>;
    /// The rows of `list` that other characters or stashes hold become the character's: picked up
    /// and no longer in its bag, they are listed or deleted by the same save.
    async fn adopt_items(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        realm: u16,
        list: &[u64],
    ) -> Result<(), DbError>;
    /// The uids of `list` the character lost on the ground: another one holds it by a pick-up, or
    /// picked it up from this one (its `pk-loot` row says so or names nobody), wherever it is now.
    async fn looted_by_others(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        list: &[u64],
    ) -> Result<Vec<u64>, DbError>;
    /// Deletes the character's items and the realm stash rows not in `keep`; the count.
    async fn delete_missing_items(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        user: Uuid,
        realm: u16,
        keep: &[u64],
    ) -> Result<u64, DbError>;
    /// Inserts `items` owned by `owner` (starter kit).
    async fn insert_items(
        &self,
        tx: &mut Tx<'_>,
        realm: u16,
        owner_kind: OwnerKind,
        owner: Uuid,
        items: &[ItemDto],
    ) -> Result<(), DbError>;
    async fn upsert_quests(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        quests: &[QuestDto],
    ) -> Result<(), DbError>;
    async fn append_ledger(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        epoch: u64,
        seq: u64,
        entries: &[LedgerEntryDto],
    ) -> Result<(), DbError>;
    async fn insert_pk_kills(&self, tx: &mut Tx<'_>, kills: &[PkKillDto]) -> Result<(), DbError>;
    /// The hunter's live vendettas (P27): upserted by id; its other live rows are done.
    async fn put_vendettas(
        &self,
        tx: &mut Tx<'_>,
        hunter: Uuid,
        live: &[VendettaDto],
    ) -> Result<(), DbError>;
    /// The save of `epoch` at `seq` (1 or more) was refused for review: it left a
    /// `character_flags` row. Node flags and the reviews use seq 0.
    async fn save_refused(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        epoch: u64,
        seq: u64,
    ) -> Result<bool, DbError>;
    /// The trade aborts of `character`'s lease `epoch` (P20).
    async fn trade_aborts(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        epoch: u64,
    ) -> Result<Vec<TradeAbort>, DbError>;
    /// Records `abort`, and gives back what the side gave (`gave` uids it still owns, `gold_out`)
    /// in one refund mail, claimable like any mail (P21). `Err` aside: `None` when the abort
    /// was already recorded (a replayed job), else `Some(mail)` (`None` inside when nothing
    /// was given).
    async fn abort_trade(
        &self,
        tx: &mut Tx<'_>,
        abort: &TradeAbort,
        realm: u16,
        gave: &[u64],
        gold_out: u64,
        reason: &str,
    ) -> Result<Option<Option<Uuid>>, DbError>;
    /// Which of `uids` are rows of `character` (bag or gear) right now.
    async fn owned_of(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        uids: &[u64],
    ) -> Result<Vec<u64>, DbError>;
    /// A `character_flags` row.
    async fn flag(
        &self,
        conn: Conn<'_>,
        character: Uuid,
        epoch: u64,
        seq: u64,
        reason: &str,
        detail: serde_json::Value,
    ) -> Result<(), DbError>;
    async fn items_of(&self, conn: Conn<'_>, character: Uuid) -> Result<Vec<ItemDto>, DbError>;
    async fn stash_of(
        &self,
        conn: Conn<'_>,
        user: Uuid,
        realm: u16,
    ) -> Result<Vec<ItemDto>, DbError>;
    async fn quests_of(&self, conn: Conn<'_>, character: Uuid) -> Result<Vec<QuestDto>, DbError>;
    async fn open_mail(&self, conn: Conn<'_>, character: Uuid) -> Result<Vec<MailDto>, DbError>;
    /// Unclaimed, unexpired mails (the mail badge).
    async fn count_open_mail(&self, conn: Conn<'_>, character: Uuid) -> Result<i64, DbError>;
    async fn vendettas_of(
        &self,
        conn: Conn<'_>,
        character: Uuid,
    ) -> Result<Vec<VendettaDto>, DbError>;
    /// The character's PK kills, as killer or victim, oldest first (the data export).
    async fn pk_history(&self, conn: Conn<'_>, character: Uuid) -> Result<Vec<PkKillDto>, DbError>;
    /// Marks an arena match applied; false when it already was (§15.8).
    async fn insert_arena_result(
        &self,
        tx: &mut Tx<'_>,
        match_id: Uuid,
        bracket: u8,
        winner: Option<u8>,
    ) -> Result<bool, DbError>;
    /// The character's rating in `bracket`, creating the row at [`crate::domain::START_RATING`]
    /// and locking it; `None` for no live character.
    async fn lock_arena_rating(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        bracket: u8,
    ) -> Result<Option<i32>, DbError>;
    /// Writes the rating and counts the match: `won` is `None` for a draw.
    async fn write_arena_rating(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        bracket: u8,
        rating: i32,
        won: Option<bool>,
    ) -> Result<(), DbError>;
    /// `(rating, wins, losses)` of the character in `bracket`.
    async fn arena_rating(
        &self,
        conn: Conn<'_>,
        character: Uuid,
        bracket: u8,
    ) -> Result<Option<(i32, i32, i32)>, DbError>;
    /// Deletes every row of the account and its characters (§3 purge).
    async fn purge_user(&self, tx: &mut Tx<'_>, user: Uuid) -> Result<Purged, DbError>;
    /// A live character by id (for social lookups).
    async fn get_by_id(&self, conn: Conn<'_>, id: Uuid) -> Result<Option<CharacterRow>, DbError>;
    /// The live characters of `ids` (for a friend list), in no order; missing ones are left out.
    async fn get_by_ids(&self, conn: Conn<'_>, ids: &[Uuid]) -> Result<Vec<CharacterRow>, DbError>;
    /// A live character by normalized `name_key` (for social invites).
    async fn get_by_name_key(
        &self,
        conn: Conn<'_>,
        name_key: &str,
    ) -> Result<Option<CharacterRow>, DbError>;
    /// Wanderers (issue 116): live real characters whose row changed since `since` (a save or
    /// a zone entry), newest first.
    async fn recent_players(
        &self,
        conn: Conn<'_>,
        since: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<RecentPlayer>, DbError>;
    /// Marks a live character as a wanderer, of the Scrapers or not.
    async fn mark_wanderer(&self, tx: &mut Tx<'_>, id: Uuid, scraper: bool) -> Result<(), DbError>;
    /// Sets the item level of the character's equipped items; the equip slots in use.
    async fn level_equipped(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        ilvl: u16,
    ) -> Result<Vec<u16>, DbError>;
    /// Updates `characters.faction`.
    async fn set_faction(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        faction: Option<i16>,
    ) -> Result<(), DbError>;
    /// Deducts `amount` gold if `gold >= amount`; returns `true` when deducted.
    async fn deduct_gold(&self, tx: &mut Tx<'_>, id: Uuid, amount: i64) -> Result<bool, DbError>;
}

/// Item uids (§8.6), from blocks no loss of the cache brings back.
#[async_trait]
pub trait UidSource: Send + Sync {
    /// `n` uids for items the API makes.
    async fn take(&self, n: usize) -> Result<Vec<u64>, AppError>;
    /// Makes sure the zone room of `instance` has a block of its own for the game node that
    /// builds it. Called before every ticket into the instance, outside any transaction.
    async fn supply_room(&self, instance: Uuid) -> Result<(), AppError>;
    /// Tops up the spare blocks of the game nodes. Outside any transaction.
    async fn supply_spares(&self) -> Result<(), AppError>;
}

/// `mmo:online:<character_id>` (§4.5, §16.2).
#[async_trait]
pub trait Presence: Send + Sync {
    async fn online(&self, character: Uuid) -> Result<bool, AppError>;
    /// [`Presence::online`] of each of `characters`, in their order.
    async fn online_many(&self, characters: &[Uuid]) -> Result<Vec<bool>, AppError> {
        let mut out = Vec::with_capacity(characters.len());
        for c in characters {
            out.push(self.online(*c).await?);
        }
        Ok(out)
    }
}

/// Party, guild and house reputation access for zone lease and saves (`rb_mod_social`, P13/P23).
#[async_trait]
pub trait SocialMembership: Send + Sync {
    async fn membership(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<rb_mod_social_port::CharacterSocial, AppError>;

    async fn set_reputation(
        &self,
        _tx: &mut Tx<'_>,
        _character_id: Uuid,
        _house: u8,
        _reputation: i32,
        _now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        Ok(())
    }

    /// House cup points of one save (§11.4, P28).
    async fn add_cup_points(
        &self,
        _tx: &mut Tx<'_>,
        _character_id: Uuid,
        _points: u32,
        _now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        Ok(())
    }

    /// Closes the house cup of `season` (P26) and returns the winning house's characters that
    /// scored; `None` when the cup of that season was closed before (or there is no social
    /// module).
    async fn close_cup(
        &self,
        _tx: &mut Tx<'_>,
        _season: u16,
        _now: DateTime<Utc>,
    ) -> Result<Option<Vec<Uuid>>, AppError> {
        Ok(None)
    }
}

/// Default no-op social membership when `characters` is constructed standalone.
pub struct NoopSocialMembership;

#[async_trait]
impl SocialMembership for NoopSocialMembership {
    async fn membership(
        &self,
        _conn: Conn<'_>,
        _character_id: Uuid,
    ) -> Result<rb_mod_social_port::CharacterSocial, AppError> {
        Ok(rb_mod_social_port::CharacterSocial::default())
    }
}

/// A trade of a lease that will never commit (`trade_aborts`, P20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TradeAbort {
    pub character: Uuid,
    pub epoch: u64,
    /// The seq of this side's trade save: later saves that require it apply anyway.
    pub trade_seq: u64,
    pub trade_id: u64,
    /// Uids this side got: taken out of its later saves.
    pub strip: Vec<u64>,
    /// Gold this side got: taken off its later saves.
    pub gold_in: u64,
}

// ---- Marketplace and mail (§13.7, P21) ------------------------------------------------------

/// A listing row, locked for a buy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListingRow {
    pub id: Uuid,
    pub realm: u16,
    pub seller: Uuid,
    pub item_uid: u64,
    pub price: u64,
    pub status: ListingStatus,
    pub expires_at: DateTime<Utc>,
}

/// A new listing (`market_listings`), its search columns copied from the item.
#[derive(Debug, Clone)]
pub struct NewListing<'a> {
    pub id: Uuid,
    pub realm: u16,
    pub seller: Uuid,
    pub item: &'a ItemDto,
    pub price: u64,
    pub fee: u64,
    pub slot_kind: u8,
    pub power: u32,
    pub expires_at: DateTime<Utc>,
}

/// A new mail (`mail`).
#[derive(Debug, Clone)]
pub struct NewMail<'a> {
    pub id: Uuid,
    pub realm: u16,
    pub character: Uuid,
    pub kind: MailKind,
    pub gold: u64,
    pub reference: &'a str,
    pub expires_at: DateTime<Utc>,
}

/// The filters of `GET /v1/mmo/market`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct MarketQuery {
    pub realm: u16,
    pub slot_kind: Option<u8>,
    pub rarity: Option<u8>,
    pub ilvl_min: Option<u16>,
    pub affix: Option<String>,
    pub class: Option<String>,
    pub sort: MarketSort,
    pub limit: u16,
    pub offset: u32,
}

/// The order of a market page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum MarketSort {
    /// Newest first.
    #[default]
    New,
    PriceAsc,
    PriceDesc,
    /// Strongest first.
    Power,
}

/// One open listing as the market shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListingView {
    pub id: Uuid,
    pub seller_name: String,
    pub price: u64,
    pub power: u32,
    pub slot_kind: u8,
    pub item: ItemDto,
    pub expires_at: DateTime<Utc>,
}

/// A listing the expiry job closed: its item goes back to the seller by mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expired {
    pub id: Uuid,
    pub realm: u16,
    pub seller: Uuid,
    pub item_uid: u64,
}

/// What the market and the mailbox need from Postgres. Every write runs on the save's (or
/// the job's) transaction (M17).
#[async_trait]
pub trait MarketStore: Send + Sync {
    /// Marks mail `mail` of `character` claimed by `(epoch, seq)` when it is still unclaimed,
    /// and moves its items to the character (they take their bag slot in the save's item
    /// upsert, or are deleted with the rows the save does not list). Its gold and item uids;
    /// `None` when it is gone, taken or someone else's.
    async fn claim_mail(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        mail: Uuid,
        epoch: u64,
        seq: u64,
    ) -> Result<Option<(u64, Vec<u64>)>, DbError>;
    /// Inserts a mail without items.
    async fn insert_mail(&self, tx: &mut Tx<'_>, m: &NewMail<'_>) -> Result<(), DbError>;
    /// Moves item rows `uids` (escrow or someone's) into mail `mail`: the count moved.
    async fn move_to_mail(&self, tx: &mut Tx<'_>, mail: Uuid, uids: &[u64])
    -> Result<u64, DbError>;
    /// Writes `item` as owned by `owner` (a listing in escrow, or a mail) when its row is new
    /// or belongs to `character` in `realm` and is not bound. False otherwise (someone else's
    /// item: the save is refused).
    async fn escrow_item(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        realm: u16,
        item: &ItemDto,
        owner_kind: OwnerKind,
        owner: Uuid,
    ) -> Result<bool, DbError>;
    /// Open listings of `seller`.
    async fn open_listings(&self, conn: Conn<'_>, seller: Uuid) -> Result<u16, DbError>;
    /// Inserts a listing; false when the id exists (a replay).
    async fn insert_listing(&self, tx: &mut Tx<'_>, l: &NewListing<'_>) -> Result<bool, DbError>;
    /// `FOR UPDATE`: the listing.
    async fn lock_listing(&self, tx: &mut Tx<'_>, id: Uuid) -> Result<Option<ListingRow>, DbError>;
    /// Sets the listing sold to `buyer`.
    async fn mark_sold(&self, tx: &mut Tx<'_>, id: Uuid, buyer: Uuid) -> Result<(), DbError>;
    /// Cancels the open listing `id` of `seller`: its realm and item uid.
    async fn cancel_listing(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        seller: Uuid,
    ) -> Result<Option<(u16, u64)>, DbError>;
    /// Closes up to `limit` open listings past their `expires_at` (`SKIP LOCKED`).
    async fn expire_listings(
        &self,
        tx: &mut Tx<'_>,
        now: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<Expired>, DbError>;
    /// Up to `limit` unclaimed mails past their `expires_at`: `(mail, character)`.
    async fn expired_mail(
        &self,
        conn: Conn<'_>,
        now: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<(Uuid, Uuid)>, DbError>;
    /// Deletes the unclaimed mails `ids` and their items: the count of mails.
    async fn delete_mail(&self, tx: &mut Tx<'_>, ids: &[Uuid]) -> Result<u64, DbError>;
    /// One unclaimed mail with its items: `(recipient, mail)`.
    async fn mail_by_id(
        &self,
        conn: Conn<'_>,
        id: Uuid,
    ) -> Result<Option<(Uuid, MailDto)>, DbError>;
    /// A page of open listings.
    async fn browse(&self, conn: Conn<'_>, q: &MarketQuery) -> Result<Vec<ListingView>, DbError>;
}

/// `mmo:mail:<character_id>` (§13.7): tells the node of an online character about new mail.
/// At most once: a lost notice leaves the mail for the next entry.
#[async_trait]
pub trait MailBus: Send + Sync {
    async fn mail(&self, character: Uuid, notice: &MailNoticeDto) -> Result<(), AppError>;
}

/// No bus (a standalone `UseCases`): mail waits for the next entry.
pub struct NoMailBus;

#[async_trait]
impl MailBus for NoMailBus {
    async fn mail(&self, _character: Uuid, _notice: &MailNoticeDto) -> Result<(), AppError> {
        Ok(())
    }
}

// ---- Anti-cheat and ops (§16.4, P31) --------------------------------------------------------

/// A finished hour of one character, taken for its review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HourRow {
    pub character: Uuid,
    pub hour: DateTime<Utc>,
    pub level: u16,
    pub gain: HourGain,
}

/// One PK kill as the kill-trading check reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KillRow {
    pub killer: Uuid,
    pub victim: Uuid,
}

/// A character with unreviewed flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlaggedRow {
    pub character: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub open: i64,
    /// The distinct reasons of the open flags, sorted.
    pub reasons: Vec<String>,
    pub last_at: DateTime<Utc>,
}

/// A `character_flags` row.
#[derive(Debug, Clone, PartialEq)]
pub struct FlagRow {
    pub id: i64,
    pub epoch: u64,
    pub seq: u64,
    pub reason: String,
    pub detail: serde_json::Value,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub at: DateTime<Utc>,
}

#[async_trait]
pub trait OpsStore: Send + Sync {
    /// How many of `uids` are item rows already.
    async fn count_items(&self, tx: &mut Tx<'_>, uids: &[u64]) -> Result<u64, DbError>;
    /// Adds `gain` to the character's row of `hour`.
    async fn add_hourly(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        hour: DateTime<Utc>,
        level: u16,
        gain: &HourGain,
    ) -> Result<(), DbError>;
    /// Marks up to `limit` unchecked hours before `before` checked, and returns them.
    async fn check_hours(
        &self,
        tx: &mut Tx<'_>,
        before: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<HourRow>, DbError>;
    /// Deletes hours before `before`.
    async fn prune_hours(&self, tx: &mut Tx<'_>, before: DateTime<Utc>) -> Result<(), DbError>;
    /// The kills since `since` of every unordered pair with at least `min` of them, pair by
    /// pair, each in time order.
    async fn busy_pairs(
        &self,
        tx: &mut Tx<'_>,
        since: DateTime<Utc>,
        min: usize,
    ) -> Result<Vec<KillRow>, DbError>;
    /// A flag `reason` of the character with `detail.other = other` since `since`.
    async fn flagged_with_since(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        reason: &str,
        other: Uuid,
        since: DateTime<Utc>,
    ) -> Result<bool, DbError>;
    /// Live characters with unreviewed flags, the latest flagged first.
    async fn flagged(
        &self,
        conn: Conn<'_>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FlaggedRow>, DbError>;
    /// The character's flags, newest first.
    async fn flags_of(
        &self,
        conn: Conn<'_>,
        character: Uuid,
        limit: i64,
    ) -> Result<Vec<FlagRow>, DbError>;
    /// Sets `reviewed_at` on the character's open flags up to id `up_to`; the count.
    async fn review_flags(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        up_to: i64,
        now: DateTime<Utc>,
    ) -> Result<u64, DbError>;
}

/// The audit log (`admin_audit_events`), in the caller's transaction; `rb_app` adapts the
/// admin module's recorder to it.
#[async_trait]
pub trait Audit: Send + Sync {
    async fn record(&self, tx: &mut Tx<'_>, action: StaffAction) -> Result<(), AppError>;
}

/// No node to command.
pub struct NoGmBus;

#[async_trait]
impl GmBus for NoGmBus {
    async fn teleport(&self, _character: Uuid, _to: &GmTeleportDto) -> Result<(), AppError> {
        Err(AppError::internal("characters: no gm bus"))
    }

    async fn kick(&self, _character: Uuid, _notice: &KickNotice) -> Result<(), AppError> {
        Err(AppError::internal("characters: no gm bus"))
    }
}

/// GM commands for the node that holds a character: `mmo:gm:<id>` and `mmo:kick:<id>`.
/// At most once.
#[async_trait]
pub trait GmBus: Send + Sync {
    async fn teleport(&self, character: Uuid, to: &GmTeleportDto) -> Result<(), AppError>;
    async fn kick(&self, character: Uuid, notice: &KickNotice) -> Result<(), AppError>;
}
