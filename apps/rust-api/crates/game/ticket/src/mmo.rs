//! MMO DTOs between the API, the worker and game nodes (`docs/specs/mmo.md` M12, §4.3, §4.4):
//! the character a node loads at zone entry ([`CharacterDto`], cache `mmo:char:<id>:<epoch>`), the
//! save a node sends ([`CharacterSaveDto`], job [`SAVE_JOB`] and the handoff record
//! `mmo:hand:<id>`), and the cache keys both sides use. JSON through serde derives only: the API
//! and the worker encode with `serde_json`, a node with its own encoder; this crate has no JSON
//! library (check-structure).
//!
//! Persistence keys are stable strings (M5): content keys (`"strike"`, `"sword"`), never the
//! dense ids of `content.bin`. Character, user and mail ids are hyphenated uuids.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

// ---- Cache keys, channels and job names ---------------------------------------------------------

/// `mmo:char:<character_id>:<epoch>`: the [`CharacterDto`] the API wrote at entry (§4.3).
pub const CHAR_KEY_PREFIX: &str = "mmo:char:";
pub const CHAR_TTL_S: u64 = 120;
/// `mmo:hand:<character_id>`: the newest [`CharacterSaveDto`] of a leaving avatar, written by the
/// node before the client hears of the move (§4.4, §7.2).
pub const HAND_KEY_PREFIX: &str = "mmo:hand:";
pub const HAND_TTL_S: u64 = 120;
/// `mmo:transfer:<token>` → [`TransferDto`], single use (§7.2).
pub const TRANSFER_KEY_PREFIX: &str = "mmo:transfer:";
/// A transfer token lives this long; then the client enters again (`/v1/mmo/enter`).
pub const TRANSFER_TTL_S: u64 = 60;
/// Bytes of a transfer token (hex in the key and the API body: twice as many characters).
pub const TRANSFER_TOKEN_BYTES: usize = 32;
/// `mmo:online:<character_id>` and `mmo:online:acct:<user_id>`: live while a node holds the
/// character (TTL 30 s, refreshed every 10 s; §4.5).
pub const ONLINE_KEY_PREFIX: &str = "mmo:online:";
pub const ONLINE_TTL_S: u64 = 30;
pub const ONLINE_REFRESH_S: u64 = 10;
/// `mmo:roster:<server_id>`: who is in the world on that node, where and in what zone ([`RosterDto`],
/// the online list, §11.6). Written every heartbeat (2 s), TTL [`ROSTER_TTL_S`].
pub const ROSTER_KEY_PREFIX: &str = "mmo:roster:";
pub const ROSTER_TTL_S: u64 = 6;
/// Pubsub channel `mmo:kick:<character_id>` (M11).
pub const KICK_CHANNEL_PREFIX: &str = "mmo:kick:";
/// `mmo:uidblock`: the highest item uid block (24 bits, §8.6) given out, as far as the cache
/// knows. Postgres holds the high-water mark (`item_uid_blocks`); the API copies it here, and
/// the next reservation starts above the greater of the two (a database restored from a backup,
/// and the counter of releases that had no mark in Postgres).
pub const UID_BLOCK_KEY: &str = "mmo:uidblock";
/// `mmo:uidroom:<incarnation>:<instance>`: the block reserved in Postgres for the next build of
/// the room of `instance`, hyphenated (a `rb_infra_cache::supply::IdSupply`). The API makes sure
/// it is there before it mints a ticket for the instance; the game node takes it when it builds
/// the room, so any number of new rooms each have their own.
pub const UID_ROOM_KEY: &str = "mmo:uidroom";
/// `mmo:uidpool:<incarnation>:<slot>`: spare blocks (a `rb_infra_cache::supply::Supply`), for a
/// room that finds none of its own (built again within the life of one ticket). The API fills
/// it before it mints a zone ticket.
pub const UID_POOL_KEY: &str = "mmo:uidpool";
/// Spare blocks of the pool.
pub const UID_POOL_SLOTS: usize = 64;
/// An untaken block, a room's own or a spare, is dropped after this long (and never given out
/// again). Every ticket for a room starts its block's life again.
pub const UID_BLOCK_TTL_S: u64 = 24 * 60 * 60;
/// The counter bits of an item uid: `uid = (block << 40) | counter`.
pub const UID_COUNTER_BITS: u32 = 40;
/// The largest block (24 bits).
pub const UID_BLOCK_MAX: u64 = (1 << 24) - 1;
/// The largest counter inside a block.
pub const UID_COUNTER_MAX: u64 = (1 << UID_COUNTER_BITS) - 1;

/// Job `characters.save`: one [`CharacterSaveDto`], applied by the worker (§4.4).
pub const SAVE_JOB: &str = "characters.save";
/// Job `characters.save-pair`: a trade commit, two saves in one transaction (§4.4, phase P20).
pub const SAVE_PAIR_JOB: &str = "characters.save-pair";
/// Job `characters.flag`: one [`CharacterFlagDto`], what a zone node saw (§16.3, P31).
pub const FLAG_JOB: &str = "characters.flag";
/// `mmo:zone:<realm>:<zone_key>:state`: persistent state of an overworld zone (§5.4, P23).
pub const ZONE_STATE_KEY_PREFIX: &str = "mmo:zone:";
pub const ZONE_STATE_TTL_S: u64 = 24 * 60 * 60;
/// Job `zones.save`: fenced write of [`ZoneStateDto`] to `zone_state` (§5.4, P23).
pub const ZONE_STATE_JOB: &str = "zones.save";

/// A GM's teleport, in metres, inside the zone the character is in (P31).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GmTeleportDto {
    pub x: i32,
    pub z: i32,
}

/// The debug kit's envelope on the `mmo:gm:<character_id>` channel: `{"debug": {"op": ..}}`.
/// It has no `x`/`z`, so a build without the kit reads it as no GM command at all.
#[cfg(feature = "debug-tools")]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebugCmdDto {
    pub debug: DebugOpDto,
}

/// One debug op (`docs/debug-kit.md`), as the API's `/debug/*` routes send it.
#[cfg(feature = "debug-tools")]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum DebugOpDto {
    SetLevel {
        level: u8,
    },
    AddXp {
        xp: u32,
    },
    SetGold {
        gold: u32,
    },
    GiveItem {
        base: String,
        ilvl: Option<u16>,
        rarity: Option<u8>,
        equip: Option<bool>,
        upgrade: Option<u8>,
        ground: Option<bool>,
    },
    GiveMaterial {
        material: String,
        count: u32,
    },
    /// `count` drops of `amount` each, `distance` m before the hero: `kind` is `gold`, `tonic` or a material's id.
    DropLoot {
        kind: String,
        amount: Option<u32>,
        count: Option<u16>,
        distance: Option<u8>,
    },
    SetTier {
        tier: u8,
    },
    SetKeystone {
        level: u8,
    },
    SetFlag {
        flag: String,
        on: bool,
    },
    /// `state`: `clear`, `active` or `done`.
    SetQuest {
        quest: String,
        state: String,
    },
    CompleteObjective {
        quest: String,
    },
    Teleport {
        x: i32,
        z: i32,
    },
    /// To the centre of a named area of the zone the character is in (`content/areas.json`).
    TeleportArea {
        area: String,
    },
    Zone {
        zx: i8,
        zz: i8,
        x: Option<i32>,
        z: Option<i32>,
    },
    Dungeon,
    ExitZone,
    Spawn {
        monster: String,
        rank: Option<u8>,
        level: Option<u8>,
        count: Option<u8>,
        x: Option<i32>,
        z: Option<i32>,
    },
    ClearCooldowns,
    God {
        on: bool,
    },
    Reset,
    /// A finished character by name (`BUILDS` in the sim's debug kit).
    Build {
        build: String,
    },
    Warp {
        ms: i64,
    },
    Heal,
    ClearDrops,
    AgeDrops,
}

/// A character a zone room flagged: repeated rejected actions or inputs (§16.3, P31).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterFlagDto {
    pub character_id: String,
    pub epoch: u64,
    /// `action_spam` or `input_flood` (`character_flags.reason`).
    pub reason: String,
    /// The window the counts are of.
    pub window_s: u32,
    /// Rejections by reason in the window.
    pub counts: BTreeMap<String, u32>,
    pub at_unix_ms: u64,
}

pub fn zone_state_key(realm: u16, zone_key: &str) -> String {
    format!("{ZONE_STATE_KEY_PREFIX}{realm}:{zone_key}:state")
}

pub fn char_key(character_id: &str, epoch: u64) -> String {
    format!("{CHAR_KEY_PREFIX}{character_id}:{epoch}")
}

pub fn hand_key(character_id: &str) -> String {
    format!("{HAND_KEY_PREFIX}{character_id}")
}

pub fn transfer_key(token: &str) -> String {
    format!("{TRANSFER_KEY_PREFIX}{token}")
}

pub fn online_key(character_id: &str) -> String {
    format!("{ONLINE_KEY_PREFIX}{character_id}")
}

pub fn online_account_key(user_id: &str) -> String {
    format!("{ONLINE_KEY_PREFIX}acct:{user_id}")
}

pub fn roster_key(server_id: &str) -> String {
    format!("{ROSTER_KEY_PREFIX}{server_id}")
}

pub fn kick_channel(character_id: &str) -> String {
    format!("{KICK_CHANNEL_PREFIX}{character_id}")
}

// The social bus (M11, P14). The API side names the same topics in `rb_mod_social_port`; the
// game crates may not use a module crate, so both spell them (checked by tests on each side).

/// `mmo:party:<party_id>`: `PartyChanged` and party chat.
pub fn party_channel(party_id: &str) -> String {
    format!("mmo:party:{party_id}")
}

/// `mmo:guild:<guild_id>`: `GuildChanged` and guild chat.
pub fn guild_channel(guild_id: &str) -> String {
    format!("mmo:guild:{guild_id}")
}

/// `mmo:whisper:<character_id>`: whispers and invite notices.
pub fn whisper_channel(character_id: &str) -> String {
    format!("mmo:whisper:{character_id}")
}

/// `mmo:mail:<character_id>`: new mail for an online character (§13.7), a [`MailNoticeDto`].
pub fn mail_channel(character_id: &str) -> String {
    format!("mmo:mail:{character_id}")
}

/// `mmo:gm:<character_id>`: a GM command for an online character (P31), a [`GmTeleportDto`].
pub fn gm_channel(character_id: &str) -> String {
    format!("mmo:gm:{character_id}")
}

/// `mmo:chat:zone:<zone_key>`: zone chat across the zone's channels.
pub fn zone_chat_channel(zone_key: &str) -> String {
    format!("mmo:chat:zone:{zone_key}")
}

/// `mmo:faction:<house>`: house chat.
pub fn faction_channel(house: u8) -> String {
    format!("mmo:faction:{house}")
}

/// `mmo:world`: API and GM announcements, world events.
pub const WORLD_CHANNEL: &str = "mmo:world";

/// `mmo:mute:<user_id>`: set by `rb_mod_social` while the user is muted (TTL = time left).
pub fn mute_key(user_id: &str) -> String {
    format!("mmo:mute:{user_id}")
}

/// The raw kick payload of `/enter` (§4.3 step 2): `Kick{Replaced}`. A ban publishes a JSON
/// `KickNotice` instead (§11.5).
pub const KICK_REPLACED: &[u8] = b"replaced";

/// `KickNotice.reason` of the season end (§14.5, P26): the node kicks with `MatchEnded`, not as a
/// ban.
pub const KICK_SEASON_ENDED: &str = "season_ended";

/// Job `chat.log`: a batch of chat lines for reports (§11.1), run by `rb_mod_social`.
pub const CHAT_LOG_JOB: &str = "chat.log";

// House wars (§15.7) and the arena (§15.8), P28.

/// Job `zones.war-score`: one channel's score of a war, applied by `rb_mod_zones`.
pub const WAR_SCORE_JOB: &str = "zones.war-score";
/// Job `arena.result`: a rated match, applied to `arena_ratings` by `rb_mod_characters`.
pub const ARENA_RESULT_JOB: &str = "arena.result";
/// `mmo:territory:<realm>:<zone_key>`: who holds a territory, written when a war is settled and
/// at placement; a node reads it at each join.
pub fn territory_key(realm: u16, zone_key: &str) -> String {
    format!("mmo:territory:{realm}:{zone_key}")
}
/// Longer than a week: the next war is seven days away.
pub const TERRITORY_TTL_S: u64 = 8 * 24 * 60 * 60;

/// The totals of one room's war so far. A later report of the same room replaces an earlier
/// one (`seq`), so a lost or repeated job changes nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WarScoreDto {
    pub zone_key: String,
    pub realm: u16,
    /// The event's content key.
    pub event: String,
    /// The war's start minute (unix ms / 60 000): the same on every channel.
    pub war: u32,
    pub ends_unix_ms: u64,
    /// The room that scored.
    pub instance: String,
    pub seq: u32,
    /// Per house: sepia, graphite, chalk.
    pub score: [u32; 3],
    /// House cup points the winner of the war gets (content).
    pub cup_points: u32,
}

/// Who holds a territory: the cache entry and the `mmo:world` notice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerritoryDto {
    pub zone_key: String,
    pub realm: u16,
    /// 0 sepia, 1 graphite, 2 chalk; none: unheld.
    pub owner: Option<u8>,
    /// The war that decided it (its start minute); 0 before any war.
    pub war: u32,
    pub score: [u64; 3],
}

/// Job `rift.result` (§14.3, §14.6): one rift run, written to `rift_runs` and the ladders by
/// `rb_mod_characters`.
pub const RIFT_RESULT_JOB: &str = "rift.result";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiftMemberDto {
    pub character_id: String,
    /// The `content/classes.json` key.
    pub class: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiftResultDto {
    /// The rift's instance id: one run per instance.
    pub instance: String,
    pub realm: u16,
    /// The keystone level; 0: a normal rift.
    pub level: u8,
    /// The run's clock: from the full halls to the guardian's fall, or to the close.
    pub time_ms: u32,
    /// The guardian fell within the time limit.
    pub success: bool,
    /// Everyone who was ever in the instance, in the order they came.
    pub members: Vec<RiftMemberDto>,
    /// Those of `members` in the instance when the guardian fell: they rank. Empty without a
    /// clear.
    pub present: Vec<String>,
    /// The week of a weekly rift (#198, `week_of`: weeks from Monday 1970-01-05 UTC); 0 (and
    /// left out by an older node): any other rift.
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub week: u16,
}

fn is_zero_u16(v: &u16) -> bool {
    *v == 0
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaPlayerDto {
    pub character_id: String,
    /// 0 or 1.
    pub team: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaResultDto {
    pub match_id: String,
    /// Players per side (1..=3): the rating bracket.
    pub bracket: u8,
    /// The winning side; none: a draw.
    pub winner: Option<u8>,
    pub players: Vec<ArenaPlayerDto>,
}

/// A chat line on the bus (party, guild, house, zone, whisper, world). `channel` is the
/// lower-case channel name (`say`, `party`, `whisper`, `system`, …).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatBusDto {
    pub channel: String,
    /// Empty for system lines.
    #[serde(default)]
    pub from_character: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub guild_tag: String,
    pub text: String,
    /// The whisper target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// The public chat lines kept per scope (§11.1): the newest [`CHAT_HISTORY_KEEP`] of a scope, in
/// the shared cache under [`chat_history_key`], each a [`ChatHistoryDto`]. Whispers are never kept.
/// `rb_mod_social_port` names the same keys for the API that reads them.
pub const CHAT_HISTORY_KEEP: usize = 50;
/// A scope nobody spoke in for this long loses its history (seconds).
pub const CHAT_HISTORY_TTL_S: u64 = 7 * 24 * 3600;

/// `mmo:chat:hist:<scope>`: `world`, `zone:<zone_key>`, `party:<id>` or `guild:<id>`.
pub fn chat_history_key(scope: &str) -> String {
    format!("mmo:chat:hist:{scope}")
}

/// The `guild_tag` of a World line that says a hero came online: `from` is the hero, `text`
/// its level. A control character, so no player can send it; the client words the line.
pub const LOGIN_TAG: &str = "\u{1}online";

/// The `guild_tag` of a World line carrying server news (mmo.md §11.1): `from` is the hero,
/// `text` is a short machine payload of content keys and numbers (never prose), which the
/// client turns into a translated line. A control character, so no player can send it.
pub const NEWS_TAG: &str = "\u{1}news";

/// One kept chat line: the bus line, who sent it (moderation filters on read) and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatHistoryDto {
    #[serde(flatten)]
    pub line: ChatBusDto,
    /// The sender's account; empty for system lines.
    #[serde(default)]
    pub from_user: String,
    pub unix_ms: u64,
}

/// `mmo:mail:<character_id>`, published by the worker after the mail's commit (§13.7, P21).
/// It carries the mail, so the node puts it into the mailbox without asking anyone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MailNoticeDto {
    pub mail_id: String,
    /// `None` from an older worker: the node then ignores the notice (the mail comes at the
    /// next entry).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail: Option<MailDto>,
}

// ---- Marketplace and mail (§13.7, P21) ------------------------------------------------------

/// Market tax on a sale, in percent of the price (a sink, design default 11).
pub const MARKET_TAX_PERCENT: u64 = 8;
/// Open listings one character may have.
pub const MARKET_MAX_LISTINGS: i64 = 20;
/// The highest listing price.
pub const MARKET_MAX_PRICE: u64 = 1_000_000_000;
/// A listing expires after this long and returns by mail.
pub const LISTING_TTL_HOURS: i64 = 48;
/// An unclaimed mail is deleted after this long (§4.2).
pub const MAIL_TTL_DAYS: i64 = 30;
/// Items one mail carries (the sim mailbox, `mail::MAIL_ITEMS`).
pub const MAIL_ITEMS_MAX: usize = 8;
/// `ref` of a mail that grants a title when taken: `title:<titles key>` (season rewards, P26).
pub const MAIL_TITLE_REF: &str = "title:";

/// What the seller gets for a sale at `price`: the price minus the tax.
pub const fn sale_proceeds(price: u64) -> u64 {
    price - price * MARKET_TAX_PERCENT / 100
}

/// The listing id of a sim listing uid (`market::listing_id`): `rbmarket` then the uid.
pub fn listing_uuid_of_uid(uid: u64) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(b"rbmarket");
    b[8..].copy_from_slice(&uid.to_be_bytes());
    b
}

/// One market operation of a save (§13.7, M17), settled by `apply_save` in the save's
/// transaction. Ids are hyphenated uuids.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "op")]
pub enum MarketOpDto {
    /// The item left the bag into escrow and `fee` gold was paid: create the listing.
    List {
        listing: String,
        item: Box<ItemDto>,
        price: u64,
        fee: u64,
        /// `BaseSlot` index of the item's base (the search column, from the content).
        slot_kind: u8,
        /// The item's power score (the search column).
        power: u32,
    },
    /// `price` gold left the purse into hold `hold`: buy the listing, or refund the hold.
    Buy {
        hold: u64,
        listing: String,
        price: u64,
    },
    /// Take the character's listing off the market: the item returns by mail.
    Cancel { listing: String },
}

/// A mail taken at a mailbox (§13.7): its gold and items are in the save's purse and bag.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailClaimDto {
    pub mail_id: String,
    pub gold: u64,
    /// The uids of its items, now in the bag.
    #[serde(default)]
    pub items: Vec<u64>,
}

/// The item uid of `counter` in `block`; `None` when either is out of range.
pub fn item_uid(block: u64, counter: u64) -> Option<u64> {
    (block <= UID_BLOCK_MAX && counter <= UID_COUNTER_MAX)
        .then_some((block << UID_COUNTER_BITS) | counter)
}

// ---- Sizes (reference `state/character.ts`) -----------------------------------------------------

pub const BAG_SIZE: u16 = 33;
/// helm, chest, gloves, legs, boots, amulet, ring1, ring2, mainhand, offhand, mount (mmo.md §13.3).
/// A save from before the mount has 10 rows: its mount slot loads empty.
pub const EQUIP_SLOTS: [&str; 11] = [
    "helm", "chest", "gloves", "legs", "boots", "amulet", "ring1", "ring2", "mainhand", "offhand",
    "mount",
];
pub const STASH_TABS: u16 = 3;
pub const STASH_TAB_SIZE: u16 = 50;
pub const BAR_SIZE: usize = 6;
/// The story companion's gear slots (`Place::Companion`, §13.10).
pub const COMPANION_SLOTS: u16 = 2;
/// `hp` / `resource` that the node clamps to the maximum at load (the reference's `1e9`): a new
/// character, whose derived stats only the sim knows.
pub const FILL_AT_LOAD: i32 = i32::MAX;

// ---- Closed sets (stored as smallint; codes are append-only) ------------------------------------

macro_rules! coded {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $v:ident = $c:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($(#[$vm])* $v = $c),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];

            /// The database code.
            pub const fn code(self) -> i16 {
                self as i16
            }

            pub fn from_code(c: i16) -> Option<Self> {
                Self::ALL.iter().copied().find(|v| v.code() == c)
            }
        }
    };
}

coded!(
    /// `items.owner_kind`.
    OwnerKind {
        Character = 0,
        /// The account stash (`owner_id` = user id), per realm.
        Account = 1,
        /// A market listing in escrow.
        Listing = 2,
        Mail = 3,
    }
);

coded!(
    /// `items.place`.
    Place {
        Bag = 0,
        Equip = 1,
        Stash = 2,
        Escrow = 3,
        /// The story companion's gear (§13.10): slot 0 its weapon, 1 its relic.
        Companion = 4,
    }
);

coded!(
    /// `items.source`.
    ItemSource {
        Drop = 0,
        Vendor = 1,
        Quest = 2,
        Starter = 3,
        PkLoot = 4,
        Trade = 5,
        Gm = 6,
        Craft = 7,
        Market = 8,
    }
);

coded!(
    /// `character_quests.state`.
    QuestState {
        Active = 0,
        Done = 1,
        Failed = 2,
        Abandoned = 3,
    }
);

coded!(
    /// `character_ledger.kind` (§16.1). `amount` is signed: gold and xp deltas, or 1 / -1 for an
    /// item in or out.
    LedgerKind {
        Gold = 0,
        ItemIn = 1,
        ItemOut = 2,
        Xp = 3,
        Level = 4,
        PkKill = 5,
        PkDeath = 6,
        QuestReward = 7,
        Vendor = 8,
        /// An item or gold from the other side of a trade commit (§16.2): may move a uid
        /// another character owns.
        Trade = 9,
        /// An item picked up that another character had: thrown out (M9) or a red name's death
        /// drop (§15.5). May move a uid another character owns. `ref` is [`loot_ref`].
        PkLoot = 10,
        Craft = 11,
        Repair = 12,
        MarketList = 13,
        MarketBuy = 14,
        MarketCancel = 15,
        MailClaim = 16,
        Gm = 17,
    }
);

/// The `ref` of a [`LedgerKind::PkLoot`] row: when it was picked up, in digits that sort, and the
/// character that had it, if it is known. The newest pick-up of a uid owns it.
pub fn loot_ref(at_unix_ms: u64, giver: Option<&str>) -> String {
    match giver {
        Some(g) => format!("{at_unix_ms:013} {g}"),
        None => format!("{at_unix_ms:013}"),
    }
}

impl LedgerKind {
    /// Entries that let a save take a uid another character owns (§16.3).
    pub const fn moves_foreign_item(self) -> bool {
        matches!(self, LedgerKind::Trade | LedgerKind::PkLoot)
    }
}

coded!(
    /// `mail.kind` (§4.2).
    MailKind {
        /// Gold for a sold listing (seller).
        MarketSale = 0,
        /// The item of a bought listing (buyer).
        MarketPurchase = 1,
        /// A cancelled, expired or refused listing's item (seller).
        MarketReturn = 2,
        /// Gold or items given back: a buy that lost, a trade that never committed.
        Refund = 3,
        Season = 4,
        Gm = 5,
        EventReward = 6,
    }
);

coded!(
    /// `market_listings.status`.
    ListingStatus {
        Open = 0,
        Sold = 1,
        Cancelled = 2,
        Expired = 3,
    }
);

coded!(
    /// Why a node saved (§16.1); the `zone_save_total{reason}` label.
    SaveReason {
        Periodic = 0,
        Priority = 1,
        Leave = 2,
        Handoff = 3,
        Drain = 4,
    }
);

// ---- Character parts ----------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookDto {
    /// A `looks` key of kind tunic.
    pub tunic: String,
    /// A `looks` key of kind hair.
    pub hair: String,
    /// A `looks` key of kind face; empty is the first face.
    #[serde(default)]
    pub face: String,
    /// A `looks` key of kind hair style; empty is the classic cut.
    #[serde(default)]
    pub hair_style: String,
    /// A `looks` key of kind cloak; empty is no cloak. House cloaks are not saved: the zone
    /// host puts one on a house's member.
    #[serde(default)]
    pub cloak: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WaypointDto {
    pub x: f32,
    pub z: f32,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownSiteDto {
    pub key: String,
    /// Site cell.
    pub cx: i32,
    pub cz: i32,
    /// A `site_kinds` key.
    pub kind: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoonDto {
    pub id: String,
    pub left: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SatchelDto {
    pub x: f32,
    pub z: f32,
    pub n: u32,
    /// The zone it lies in; restored only there. Empty in saves before P20.
    #[serde(default)]
    pub zone: String,
}

/// What a character found in one zone (§8.2 bitsets): site and find indices of that zone's
/// terrain, which the terrain generator keeps stable for a content version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ZoneMarksDto {
    pub sites: Vec<u16>,
    pub finds: Vec<u16>,
    pub known_sites: Vec<u16>,
    pub known_finds: Vec<u16>,
    /// The site whose waystone was attuned last.
    pub attuned: Option<u16>,
}

/// Today's vendor purchases (§13.5): bit `i` of `sold[npc]` = stock row `i` bought on `day`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StockDto {
    /// UTC day number (`unix_ms / 86 400 000`).
    pub day: u32,
    /// Zone key the NPC indices belong to.
    pub zone: String,
    pub sold: Vec<u8>,
}

/// One stack of equal dungeon keys (§14.2): the dungeon theme it opens and its affixes
/// (`content/keys.json` keys).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyDto {
    pub theme: u8,
    pub affixes: Vec<String>,
    pub count: u8,
}

/// An elite that killed the character and hunts it (mmo.md §14.10): its `monsters.json` key,
/// level, `elite_affixes.json` keys, name parts (`nemesis.first.<n>`, `nemesis.second.<n>`), the
/// `zones.json` key where it hunts, when it gives up and how often it killed the character.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NemesisDto {
    pub monster: String,
    pub level: u8,
    pub affixes: Vec<String>,
    pub first: u8,
    pub second: u8,
    pub zone: String,
    pub until_unix_ms: u64,
    pub kills: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DungeonDto {
    pub key: String,
    pub cleared: u32,
}

/// The reference `Journey` with string keys; `bounty` became a quest (§12.6).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct JourneyDto {
    pub found: Vec<String>,
    pub known: Vec<KnownSiteDto>,
    pub ways: Vec<WaypointDto>,
    pub waystone: Option<WaypointDto>,
    pub lands: Vec<String>,
    pub boon: Option<BoonDto>,
    pub satchel: Option<SatchelDto>,
    pub tips: Vec<String>,
    pub bounties_done: u32,
    pub dungeons: Vec<DungeonDto>,
    /// The highest world tier unlocked (§14.1), 1..=4.
    pub tier_unlocked: u8,
    /// Per zone key: what was found there (P20).
    pub zones: BTreeMap<String, ZoneMarksDto>,
    pub stock: Option<StockDto>,
    /// The last sold items, newest first (§13.5). Their rows left `items` with the sale; a
    /// buy-back writes them again.
    pub buy_back: Vec<ItemDto>,
    /// Character and account quest counters: `counter_key -> (value, period)` (P23).
    pub counters: BTreeMap<String, (u16, u32)>,
    /// Earned title keys (P23).
    pub titles: Vec<String>,
    /// The level of the keystone held (P25, §14.3), 0 without one.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub keystone: u8,
    /// The dungeon keys held (P24).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<KeyDto>,
    /// World bosses that paid out: `content/bosses.json` key -> the UTC day (P24, §14.4).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub boss_claims: BTreeMap<String, u32>,
    /// Elites hunting the character (§14.10), at most 3. In the journey JSON, so no column
    /// changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nemeses: Vec<NemesisDto>,
    /// Aspect keys unlocked in the character's codex by salvaging legendaries (§13.6).
    #[serde(default)]
    pub codex: Vec<String>,
    /// The tamer's companions (`docs/content/variety.md`): the roster, the order and every
    /// kind's bond. In the journey JSON, so no column changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pets: Option<PetsDto>,
    /// Torn pages found (issue #195): `<notebook key>.<page key>` of `content/notebooks.json`.
    /// In the journey JSON, so no column changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<String>,
    /// The [`tree_version`] of its class the saved skill ranks were spent under; an older tree is refunded
    /// in full and free at its next load. In the journey JSON, so no column changes.
    #[serde(default)]
    pub tree_version: u16,
    /// That refund happened and no skill was learned since: the skill panel says why.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tree_refunded: bool,
    /// The class branches chosen (`docs/content/class-branches.md`). In the journey JSON, so no
    /// column changes; a save without it chose none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branches: Option<BranchesDto>,
    /// The ink of the ink flood the character last fought in (§14.11); worth nothing once that
    /// flood is over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ink_flood: Option<InkFloodDto>,
    /// Achievements and the collection book (§12.9). In the journey JSON, so no column changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<BookDto>,
}

/// What a character collected (§12.9), by content key: a save keeps the keys a build does not
/// know. The zones visited are the keys of [`JourneyDto::zones`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookDto {
    /// `monsters.json` key -> kills.
    pub kills: BTreeMap<String, u16>,
    /// `uniques.json` keys taken at least once.
    pub uniques: Vec<String>,
    /// `achievements.json` keys reached and rewarded.
    pub achievements: Vec<String>,
    /// Pages rewarded: a `chapters.json` key, or `uniques.quarter`, `uniques.half`, `uniques.all`.
    pub pages: Vec<String>,
    /// World and lair bosses.
    pub bosses: u16,
    /// Duels won against players.
    pub duels: u16,
    pub nemeses: u16,
    pub upgrade: u8,
    pub rift: u8,
}

/// The main and the second branch of a character (`content/branches.json` keys).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BranchesDto {
    pub main: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<String>,
}

/// A character's ink drops and opened chests in one ink flood (§14.11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InkFloodDto {
    /// The flood's start minute (unix ms / 60 000).
    pub start_min: u32,
    pub ink: u16,
    /// Bit `i`: chest `i` is opened.
    pub opened: u8,
}

/// One companion of the roster: its `content/pets.json` key, its life fraction (0: fallen) and
/// the seconds until a fallen one comes back.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PetEntryDto {
    pub pet: String,
    pub hp: f32,
    pub respawn_s: f32,
}

/// A companion kind's bond level and the xp into it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BondDto {
    pub level: u8,
    pub xp: u32,
}

/// The tamer's companions (`journey.pets`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PetsDto {
    /// One entry per roster slot (up to 3); `None` for an empty one.
    pub roster: Vec<Option<PetEntryDto>>,
    /// 0 attack, 1 guard.
    pub order: u8,
    /// Per `content/pets.json` key.
    pub bonds: BTreeMap<String, BondDto>,
    /// The roster of the Sketch button, `content/pets.json` keys (empty: an empty entry).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub picks: Vec<String>,
    /// Seconds until a companion may be drawn again (the pack down, or the beast gone).
    #[serde(skip_serializing_if = "is_zero_f32")]
    pub gone_s: f32,
}

/// The story companion (`characters.companion`, §13.10) beside its gear, which is `items` rows.
/// All default for a character without one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CompanionDto {
    /// A `content/companions.json` key; empty is the first role.
    pub role: String,
    /// Per role key: the node keys taken in its tree.
    pub nodes: BTreeMap<String, Vec<String>>,
    /// Seconds until a fallen one gets up.
    pub down_s: f32,
    /// Its life fraction; 0 is full.
    pub hp: f32,
}

fn is_zero_f32(v: &f32) -> bool {
    *v == 0.0
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TallyDto {
    pub kills: u64,
    pub deaths: u64,
    pub elites: u64,
    pub bosses: u64,
    pub dungeons: u64,
    pub legendaries: u64,
    pub pvp_kills: u64,
    pub pvp_deaths: u64,
}

/// The version of the skill tree of `class`. A change that cuts, merges or moves a skill of a
/// class raises that class's number (give it a row of its own): its characters saved under an
/// older one get their skill points back once, free (`docs/content/classes.md` §2.5), and no
/// other class is touched. Up to 6 the number was one for all classes: the kits of #260 to #265.
pub fn tree_version(class: &str) -> u16 {
    match class {
        "cyborg" => 6,
        // Their three branches (issue #403).
        "warden" | "emberwright" | "strider" | "tamer" | "glossator" => 7,
        _ => 0,
    }
}

/// Saved builds per character (§13.3).
pub const LOADOUT_SLOTS: usize = 2;
/// The highest mastery level a save may carry (§13.3: 300 per season).
pub const MASTERY_LEVEL_MAX: u16 = 300;

/// A saved skill bar and gear set (§13.3); points are the character's, not a loadout's. An empty
/// slot has an empty `bar`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LoadoutDto {
    /// [`BAR_SIZE`] skill keys or null.
    pub bar: Vec<Option<String>>,
    /// The item uid worn in each [`EQUIP_SLOTS`] slot, by index; 0 leaves the slot as it is.
    pub gear: Vec<u64>,
}

/// Rested xp and meditation bookkeeping (§13.1, §13.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestDto {
    /// When the node last saved the character: the offline time rested xp fills from. 0 for a
    /// character that never played.
    pub saved_unix_ms: u64,
    /// The UTC day (days since the Unix epoch) of `meditation_s`.
    pub meditation_day: u32,
    /// Seconds meditated that day.
    pub meditation_s: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AffixDto {
    pub id: String,
    /// 0..=65535 across the affix's range.
    pub roll: u16,
    #[serde(default)]
    pub greater: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AspectDto {
    pub id: String,
    pub roll: u16,
}

/// One item (an `items` row without its owner, which the context gives).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemDto {
    pub uid: u64,
    pub place: Place,
    /// Bag index, equip slot index ([`EQUIP_SLOTS`]) or `tab * 50 + index` in the stash.
    pub slot: u16,
    pub base: String,
    /// Index in `item_rules.rarities` (common 0 … unique 4).
    pub rarity: u8,
    pub ilvl: u16,
    /// 0 normal, 1 sacred, 2 ancestral (§14.1).
    #[serde(default)]
    pub quality: u8,
    #[serde(default)]
    pub affixes: Vec<AffixDto>,
    #[serde(default)]
    pub aspect: Option<AspectDto>,
    #[serde(default)]
    pub unique_id: Option<String>,
    #[serde(default)]
    pub set_id: Option<String>,
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub sockets: Vec<Option<String>>,
    #[serde(default)]
    pub upgrade: u8,
    pub durability: u16,
    pub durability_max: u16,
    #[serde(default)]
    pub bound: bool,
    pub source: ItemSource,
    /// A unique's power roll (0..=65535); `None` = the default middle roll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_roll: Option<u16>,
    /// A rare's two name indices.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rare_name: Option<[u16; 2]>,
    /// Affix slot locked by the first reroll/enchant (§13.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reroll_slot: Option<u8>,
    /// Number of rerolls performed on this item.
    #[serde(default)]
    pub reroll_count: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestDto {
    pub quest: String,
    pub state: QuestState,
    #[serde(default)]
    pub stage: u16,
    #[serde(default)]
    pub counters: Vec<i16>,
    #[serde(default)]
    pub completions: u32,
    /// Repeatables: when it may be taken again.
    #[serde(default)]
    pub available_unix_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntryDto {
    pub kind: LedgerKind,
    pub amount: i64,
    #[serde(default)]
    pub item_uid: Option<u64>,
    /// A reason or a key: vendor id, quest key, listing id, mail id, the other character.
    #[serde(default, rename = "ref")]
    pub reference: Option<String>,
}

/// A player kill (§15.9), from the killer's save.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PkKillDto {
    pub killer: String,
    pub victim: String,
    pub zone_key: String,
    pub lawful: bool,
    pub reason: u8,
    pub at_unix_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VendettaDto {
    pub id: String,
    pub target: String,
    pub until_unix_ms: u64,
}

/// Unclaimed mail at entry (§13.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailDto {
    pub id: String,
    pub kind: u8,
    pub gold: u64,
    pub items: Vec<ItemDto>,
    #[serde(default, rename = "ref")]
    pub reference: Option<String>,
    pub expires_unix_ms: u64,
}

/// The part of a character a save writes: every mutable column of `characters`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterStateDto {
    pub level: u16,
    pub xp: u64,
    pub gold: u64,
    pub skill_ranks: BTreeMap<String, u8>,
    pub bonus_points: u16,
    pub stat_points: u16,
    pub attributes: BTreeMap<String, u16>,
    pub mastery_level: u16,
    pub mastery_xp: u64,
    pub mastery_board: BTreeMap<String, u8>,
    pub loadouts: Vec<LoadoutDto>,
    pub world_tier: u8,
    pub rested_xp: u64,
    #[serde(default)]
    pub rest: RestDto,
    /// [`BAR_SIZE`] skill keys or null.
    pub bar: Vec<Option<String>>,
    pub materials: BTreeMap<String, u32>,
    /// Unsocketed gems (`content/gems.json` key -> count).
    #[serde(default)]
    pub gems: BTreeMap<String, u32>,
    pub potions: u16,
    pub potion_tier: u8,
    pub journey: JourneyDto,
    /// The story companion (§13.10).
    #[serde(default)]
    pub companion: CompanionDto,
    /// Story flags bitset, bit i = content flag i (append-only list).
    pub flags: Vec<u8>,
    pub tally: TallyDto,
    pub faction: Option<u8>,
    pub pk_mode: u8,
    pub pk_points: i16,
    pub pk_decay_s: u32,
    pub zone_key: String,
    pub pos_x: f32,
    pub pos_z: f32,
    pub hp: i32,
    pub resource: i32,
    pub played_s: u64,
}

/// `mmo:char:<id>:<epoch>`: everything a node needs to build the avatar (§4.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterDto {
    pub character_id: String,
    pub user_id: String,
    pub name: String,
    pub class: String,
    pub look: LookDto,
    pub realm: u16,
    /// The highest level among the account's live characters of the realm (§13.2: meditation
    /// is for characters catching up).
    #[serde(default)]
    pub account_max_level: u16,
    /// The lease this record belongs to: every save of the node carries it (M7).
    pub lease_epoch: u64,
    pub state: CharacterStateDto,
    /// Bag and equipment.
    pub items: Vec<ItemDto>,
    /// The account stash of the realm (M8).
    pub stash: Vec<ItemDto>,
    /// Every quest row except the done ones without a repeat timer.
    pub quests: Vec<QuestDto>,
    /// Keys of every done quest.
    pub done_quests: Vec<String>,
    pub vendettas: Vec<VendettaDto>,
    pub party_id: Option<String>,
    pub guild_id: Option<String>,
    /// The house the guild declared (§11.3), for the Guild PK mode (§15.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_house: Option<u8>,
    /// Academy house reputation points (`character_houses.reputation`, P23).
    #[serde(default)]
    pub reputation: i32,
    /// Guild member rank (`guild_members.rank`, P23).
    #[serde(default)]
    pub guild_rank: u8,
    pub mail: Vec<MailDto>,
    /// Open market listings of the character (§13.7: at most 20).
    #[serde(default)]
    pub market_open: u16,
    /// Where the avatar appears when the node's zone is `state.zone_key` (§7.2): set by
    /// `/v1/mmo/transfer` and by `/enter` out of a dungeon; none = the saved position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<ZoneEntryDto>,
    /// Set by `/enter` when the hero comes into the game (not a reconnect, a zone change or a
    /// transfer) and `MMO_LOGIN_ANNOUNCE` is on: the node says so on the World channel (§11.1).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub announce_login: bool,
    /// Played by the wanderers service (issue 116): the node keeps the avatar out of trades,
    /// the market and mail, and of PvP but Free-kill on it and duels it takes. Never on the wire to a client.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub wanderer: bool,
    /// A wanderer of the hostile faction, the Scrapers (§11.9). Set only with `wanderer`. Clients
    /// learn it from `zflags::SCRAPER`.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub scraper: bool,
}

/// A parsed zone key (§5.1): `ow:<zx>:<zz>`, a dungeon `dg:<zx>:<zz>:<site>:<theme>`, a raid
/// `rd:<zx>:<zz>:<site>:<theme>`, an instanced event `ev:<zx>:<zz>:<event>:<bucket>:<theme>:<cap>`,
/// a boss lair `lr:<zx>:<zz>:<boss>:<nonce>`, or a rift `rf:<zx>:<zz>:<level>:<nonce>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneKey {
    Overworld {
        zx: i32,
        zz: i32,
    },
    Dungeon {
        zx: i32,
        zz: i32,
        site: u16,
        theme: u8,
        raid: bool,
    },
    Event {
        zx: i32,
        zz: i32,
        event: u16,
        bucket: u32,
        theme: u8,
        max_players: u8,
    },
    /// The jail (P27, mmo.md §15.5): one zone for the whole world, key `jail`.
    Jail,
    /// An arena match (P28, §15.8): `ar:<players per side>`.
    Arena {
        team_size: u8,
    },
    /// A boss lair (P24, mmo.md §14.4) summoned from the town of `(zx, zz)`: `boss` is a
    /// `content/bosses.json` row and `nonce` tells one summon from the next.
    Lair {
        zx: i32,
        zz: i32,
        boss: u16,
        nonce: u32,
    },
    /// A rift (P25, mmo.md §14.3) opened at the obelisk of the town of `(zx, zz)`: `level` is
    /// the keystone level (0 a normal rift) and `nonce` tells one opening from the next.
    /// `week` is the week of a weekly rift (#198, `wr:<zx>:<zz>:<week>:<level>:<nonce>`), 0 for
    /// any other (`rf:<zx>:<zz>:<level>:<nonce>`).
    Rift {
        zx: i32,
        zz: i32,
        level: u8,
        nonce: u32,
        week: u16,
    },
}

/// Players per side of the arena queues (`arena1`, `arena2`, `arena3`).
pub const ARENA_TEAM_MAX: u8 = 3;
/// Mixed into the world seed for the arena's one layout.
const ARENA_SEED: u32 = 0x4152_454E;

/// Mixed into the world seed for the jail's one layout.
const JAIL_SEED: u32 = 0x4A41_494C;

impl ZoneKey {
    pub fn parse(key: &str) -> Option<Self> {
        if key == "jail" {
            return Some(Self::Jail);
        }
        if let Some(n) = key.strip_prefix("ar:") {
            let team_size: u8 = n.parse().ok()?;
            return (1..=ARENA_TEAM_MAX)
                .contains(&team_size)
                .then_some(Self::Arena { team_size });
        }
        let mut it = key.split(':');
        let tag = it.next()?;
        let zx = it.next()?.parse().ok()?;
        let zz = it.next()?.parse().ok()?;
        let k = match tag {
            "ow" => Self::Overworld { zx, zz },
            "dg" | "rd" => Self::Dungeon {
                zx,
                zz,
                site: it.next()?.parse().ok()?,
                theme: it.next()?.parse().ok()?,
                raid: tag == "rd",
            },
            "rf" => Self::Rift {
                zx,
                zz,
                level: it.next()?.parse().ok()?,
                nonce: it.next()?.parse().ok()?,
                week: 0,
            },
            "wr" => {
                let week: u16 = it.next()?.parse().ok()?;
                if week == 0 {
                    return None;
                }
                Self::Rift {
                    zx,
                    zz,
                    week,
                    level: it.next()?.parse().ok()?,
                    nonce: it.next()?.parse().ok()?,
                }
            }
            "lr" => Self::Lair {
                zx,
                zz,
                boss: it.next()?.parse().ok()?,
                nonce: it.next()?.parse().ok()?,
            },
            "ev" => {
                let event = it.next()?.parse().ok()?;
                let bucket = it.next()?.parse().ok()?;
                let theme = it.next()?.parse().ok()?;
                let max_players: u8 = it.next()?.parse().ok()?;
                if !(1..=120).contains(&max_players) {
                    return None;
                }
                Self::Event {
                    zx,
                    zz,
                    event,
                    bucket,
                    theme,
                    max_players,
                }
            }
            _ => return None,
        };
        it.next().is_none().then_some(k)
    }

    /// `zone_instances.kind`: 0 overworld, 1 dungeon, 2 raid, 3 arena, 4 jail, 5 rift,
    /// 6 boss lair, 7 event.
    pub const fn kind(self) -> u8 {
        match self {
            Self::Overworld { .. } => 0,
            Self::Dungeon { raid: false, .. } => 1,
            Self::Dungeon { raid: true, .. } => 2,
            Self::Event { .. } => 7,
            Self::Jail => 4,
            Self::Arena { .. } => 3,
            Self::Lair { .. } => 6,
            Self::Rift { .. } => 5,
        }
    }

    /// The overworld zone this key is in or behind (the jail: Hearthmere's, `ow:0:0`).
    pub const fn overworld(self) -> (i32, i32) {
        match self {
            Self::Overworld { zx, zz }
            | Self::Dungeon { zx, zz, .. }
            | Self::Event { zx, zz, .. }
            | Self::Lair { zx, zz, .. }
            | Self::Rift { zx, zz, .. } => (zx, zz),
            Self::Jail | Self::Arena { .. } => (0, 0),
        }
    }

    /// The terrain seed of a dungeon: one layout per door or scheduled event run (§5.3).
    pub const fn dungeon_seed(self, world_seed: i32) -> i32 {
        match self {
            Self::Overworld { .. } => world_seed,
            Self::Dungeon { zx, zz, site, .. } => {
                let h = (world_seed as u32)
                    .wrapping_mul(0x9E37_79B1)
                    .wrapping_add((zx as u32).wrapping_mul(0x85EB_CA77))
                    .wrapping_add((zz as u32).wrapping_mul(0xC2B2_AE3D))
                    .wrapping_add(site as u32);
                (h ^ (h >> 15)) as i32 & i32::MAX
            }
            Self::Event {
                zx,
                zz,
                event,
                bucket,
                ..
            } => {
                let h = (world_seed as u32)
                    .wrapping_mul(0x9E37_79B1)
                    .wrapping_add((zx as u32).wrapping_mul(0x85EB_CA77))
                    .wrapping_add((zz as u32).wrapping_mul(0xC2B2_AE3D))
                    .wrapping_add((event as u32).wrapping_mul(0x27D4_EB2F))
                    .wrapping_add(bucket);
                (h ^ (h >> 15)) as i32 & i32::MAX
            }
            Self::Jail => (world_seed as u32 ^ JAIL_SEED) as i32 & i32::MAX,
            Self::Arena { .. } => (world_seed as u32 ^ ARENA_SEED) as i32 & i32::MAX,
            Self::Lair {
                zx,
                zz,
                boss,
                nonce,
            } => {
                let h = (world_seed as u32)
                    .wrapping_mul(0x9E37_79B1)
                    .wrapping_add((zx as u32).wrapping_mul(0x85EB_CA77))
                    .wrapping_add((zz as u32).wrapping_mul(0xC2B2_AE3D))
                    .wrapping_add((boss as u32).wrapping_mul(0x27D4_EB2F))
                    .wrapping_add(nonce);
                (h ^ (h >> 15)) as i32 & i32::MAX
            }
            // A weekly rift's layout is the sim's (`rift::weekly`, from the week alone); the
            // host builds it from that, not from this hash.
            Self::Rift {
                zx,
                zz,
                level,
                nonce,
                week: _,
            } => {
                let h = (world_seed as u32)
                    .wrapping_mul(0x9E37_79B1)
                    .wrapping_add((zx as u32).wrapping_mul(0x85EB_CA77))
                    .wrapping_add((zz as u32).wrapping_mul(0xC2B2_AE3D))
                    .wrapping_add((level as u32).wrapping_mul(0x27D4_EB2F))
                    .wrapping_add(nonce.wrapping_mul(0x1656_67B1));
                (h ^ (h >> 15)) as i32 & i32::MAX
            }
        }
    }
}

impl std::fmt::Display for ZoneKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::Overworld { zx, zz } => write!(f, "ow:{zx}:{zz}"),
            Self::Dungeon {
                zx,
                zz,
                site,
                theme,
                raid,
            } => {
                let tag = if raid { "rd" } else { "dg" };
                write!(f, "{tag}:{zx}:{zz}:{site}:{theme}")
            }
            Self::Event {
                zx,
                zz,
                event,
                bucket,
                theme,
                max_players,
            } => write!(f, "ev:{zx}:{zz}:{event}:{bucket}:{theme}:{max_players}"),
            Self::Arena { team_size } => write!(f, "ar:{team_size}"),
            Self::Jail => f.write_str("jail"),
            Self::Lair {
                zx,
                zz,
                boss,
                nonce,
            } => write!(f, "lr:{zx}:{zz}:{boss}:{nonce}"),
            Self::Rift {
                zx,
                zz,
                level,
                nonce,
                week: 0,
            } => write!(f, "rf:{zx}:{zz}:{level}:{nonce}"),
            Self::Rift {
                zx,
                zz,
                level,
                nonce,
                week,
            } => write!(f, "wr:{zx}:{zz}:{week}:{level}:{nonce}"),
        }
    }
}

/// Where a transferred avatar appears (§7.1 `EntryPoint`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum ZoneEntryDto {
    /// The saved position (a drain to another channel).
    Saved,
    /// A world point: the mirrored gate point.
    Point { x: f32, z: f32 },
    /// The waystone the character attuned in the zone.
    Waystone,
    /// The dungeon door of overworld site `site` of the zone.
    Door { site: u16 },
    /// A dungeon's entrance room.
    Start,
}

/// `mmo:transfer:<token>`: written by zone A's node with the handoff, before the client hears
/// of the transfer; read once (deleted) by `/v1/mmo/transfer` (§7.2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransferDto {
    pub character_id: String,
    pub user_id: String,
    /// The lease and seq of the handoff save (`mmo:hand`).
    pub epoch: u64,
    pub seq: u64,
    /// Zone A's instance id.
    pub from_instance: String,
    /// Zone A's key.
    pub from_zone: String,
    /// The target zone key (§5.1).
    pub zone_key: String,
    /// `zone_instances.kind` of the target ([`ZoneKey::kind`]).
    pub kind: u8,
    pub entry: ZoneEntryDto,
    /// The target's minimum level (§13.9); the API checks it again.
    pub min_level: u16,
    /// The zone party id (dungeon and raid instances belong to the party).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<String>,
    /// The drain: never place on this instance (§7.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_instance: Option<String>,
    /// The affixes of the dungeon key this door spent (`content/keys.json` keys, §14.2).
    /// Empty: no key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_affixes: Vec<String>,
}

/// A full save of one character (§4.4): job [`SAVE_JOB`] and the handoff record. Applied only
/// when `epoch` is the character's lease and `seq` is newer than the last applied one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterSaveDto {
    pub character_id: String,
    pub epoch: u64,
    /// 1, 2, … within the epoch.
    pub seq: u64,
    /// Apply only once the save with this seq is applied: until then the worker retries. The
    /// node names the character's last trade save (P20) or the last save with market ops,
    /// mail claims, PK kills or cup points (M17), whichever is later. 0 = no condition.
    #[serde(default)]
    pub requires_seq: u64,
    pub reason: SaveReason,
    pub state: CharacterStateDto,
    /// Bag and equipment: every item the character owns. Rows of the character not listed are
    /// deleted.
    pub items: Vec<ItemDto>,
    /// The realm stash of the account: rows not listed are deleted.
    pub stash: Vec<ItemDto>,
    /// Upserted; rows not listed are kept.
    pub quests: Vec<QuestDto>,
    /// The changes since the previous save, appended to `character_ledger`.
    pub ledger: Vec<LedgerEntryDto>,
    pub pk_kills: Vec<PkKillDto>,
    /// House cup points earned since the previous save (§11.4), added to
    /// `character_houses.points`.
    #[serde(default)]
    pub cup_points: u32,
    /// Updated academy house reputation when it changed during the session (`character_houses`, P23).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reputation: Option<i32>,
    /// The character's live vendettas (P27): upserted by id; live rows of the hunter not
    /// listed are done (the kill, or a save after they ran out).
    #[serde(default)]
    pub vendettas: Vec<VendettaDto>,
    pub saved_unix_ms: u64,
    /// Market operations since the previous save, in order (§13.7, P21).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub market: Vec<MarketOpDto>,
    /// Mails taken since the previous save (§13.7, P21).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mail_claims: Vec<MailClaimDto>,
}

/// One character in the world on a node ([`RosterDto`]). Ids are hyphenated uuids.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RosterEntryDto {
    pub character_id: String,
    pub user_id: String,
    pub name: String,
    /// The `content/classes.json` key.
    pub class: String,
    pub level: u16,
    pub realm: u16,
    /// The zone (`ow:<zx>:<zz>`, `dg:…`, …) and the instance of it.
    pub zone_key: String,
    pub instance: String,
    /// Where the avatar was at most a few seconds ago (the saved spot until the room reports).
    pub x: f32,
    pub z: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub guild_tag: String,
}

/// `mmo:roster:<server_id>` (§11.6): every character in the world on the node.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RosterDto {
    pub server_id: String,
    pub players: Vec<RosterEntryDto>,
    pub updated_unix_ms: u64,
}

/// Persistent state of an overworld zone (§5.4, P23): cache `mmo:zone:<realm>:<zone_key>:state`
/// and job [`ZONE_STATE_JOB`]. Content flags and counters are stored by stable key (M5).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ZoneStateDto {
    pub zone_key: String,
    pub realm: u16,
    pub epoch: u64,
    pub seq: u64,
    pub owner_house: Option<u8>,
    pub war_score: i32,
    pub flags: u64,
    pub world_flags: Vec<String>,
    /// `counter_key -> (value, period)`.
    pub world_counters: BTreeMap<String, (u16, u32)>,
}

/// Job [`SAVE_PAIR_JOB`]: a trade commit (§16.2). Both saves are applied in one transaction,
/// or neither: each carries `Trade` ledger entries for the uids and gold it got and gave.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterSavePairDto {
    /// The commit id (unique, from the room's uid space).
    pub trade_id: u64,
    pub a: CharacterSaveDto,
    pub b: CharacterSaveDto,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_uids() {
        assert_eq!(char_key("c", 3), "mmo:char:c:3");
        assert_eq!(hand_key("c"), "mmo:hand:c");
        assert_eq!(transfer_key("ab"), "mmo:transfer:ab");
        for k in [
            "ow:0:0",
            "ow:-3:2",
            "dg:1:-2:7:0",
            "rd:0:0:3:1",
            "ev:0:0:2:30000:0:10",
            "jail",
            "lr:0:0:2:30000",
            "rf:0:0:12:30000",
            "wr:0:0:2970:20:30000",
        ] {
            assert_eq!(ZoneKey::parse(k).map(|z| z.to_string()).as_deref(), Some(k));
        }
        assert_eq!(ZoneKey::parse("dg:1:2:3:0").map(ZoneKey::kind), Some(1));
        assert_eq!(ZoneKey::parse("rd:1:2:3:0").map(ZoneKey::kind), Some(2));
        assert_eq!(
            ZoneKey::parse("ev:0:0:2:30000:0:10").map(ZoneKey::kind),
            Some(7)
        );
        assert_eq!(ZoneKey::parse("jail").map(ZoneKey::kind), Some(4));
        assert_eq!(ZoneKey::parse("lr:0:0:2:30000").map(ZoneKey::kind), Some(6));
        assert_eq!(ZoneKey::parse("rf:0:0:0:7").map(ZoneKey::kind), Some(5));
        assert_eq!(
            ZoneKey::parse("wr:0:0:2970:20:7"),
            Some(ZoneKey::Rift {
                zx: 0,
                zz: 0,
                level: 20,
                nonce: 7,
                week: 2970
            })
        );
        assert_eq!(ZoneKey::parse("wr:0:0:0:20:7"), None);
        assert_eq!(zone_state_key(1, "ow:0:0"), "mmo:zone:1:ow:0:0:state");
        for k in [
            "ow:1",
            "ow:1:2:3",
            "dg:1:2:3",
            "ev:0:0:1:2:0:0",
            "ev:0:0:1:2:0:121",
            "rift",
            "jail:0:0",
            "ow:a:0",
        ] {
            assert_eq!(ZoneKey::parse(k), None, "{k}");
        }
        assert_eq!(online_key("c"), "mmo:online:c");
        assert_eq!(online_account_key("u"), "mmo:online:acct:u");
        assert_eq!(kick_channel("c"), "mmo:kick:c");
        // The same topics as `rb_mod_social_port` (P13).
        assert_eq!(party_channel("p"), "mmo:party:p");
        assert_eq!(guild_channel("g"), "mmo:guild:g");
        assert_eq!(whisper_channel("c"), "mmo:whisper:c");
        assert_eq!(zone_chat_channel("ow:0:0"), "mmo:chat:zone:ow:0:0");
        assert_eq!(faction_channel(2), "mmo:faction:2");
        assert_eq!(mute_key("u"), "mmo:mute:u");
        assert_eq!(item_uid(1, 5), Some((1 << 40) | 5));
        assert_eq!(item_uid(UID_BLOCK_MAX + 1, 0), None);
        assert_eq!(item_uid(0, UID_COUNTER_MAX + 1), None);
        assert_eq!(EQUIP_SLOTS.len(), 11);
    }

    #[test]
    fn codes_round_trip() {
        for k in LedgerKind::ALL {
            assert_eq!(LedgerKind::from_code(k.code()), Some(*k));
        }
        assert_eq!(OwnerKind::from_code(9), None);
        assert!(LedgerKind::PkLoot.moves_foreign_item());
        assert!(!LedgerKind::ItemIn.moves_foreign_item());
    }
}
