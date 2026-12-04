use rb_sim_netcode::zone::NAME_MAX;
use rb_sim_netcode::{
    CHAT_FROM_MAX, CHAT_TAG_MAX, CHAT_TEXT_BYTES, ChatChannel, Inbound, KickReason, SessionId,
};
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::book::BookLog;
use rb_sim_world::zone::systems::companion::CompanionSave;
use rb_sim_world::zone::systems::discover::Journey;
use rb_sim_world::zone::systems::loot::LootTakes;
use rb_sim_world::zone::systems::mail::{MAX_MAIL_PENDING, MailClaim, MailDelivery, Mailbox};
use rb_sim_world::zone::systems::market::{MAX_MARKET_PENDING, MarketEntry};
use rb_sim_world::zone::systems::news::NewsKind;
use rb_sim_world::zone::systems::pets::PetSave;
use rb_sim_world::zone::systems::pvp::{PvpRestore, VENDETTAS};
use rb_sim_world::zone::systems::quests::QuestLog;
use rb_sim_world::zone::systems::quests::WarReport;
use rb_sim_world::zone::systems::trade::TradeSide;
use rb_sim_world::zone::systems::vendors::Goods;
use rb_sim_world::zone::{
    CraftLedgerEntry, CraftProgress, GoldFlows, MAX_CRAFT_LEDGER, ProgressState, ZoneEntry,
    ZoneTarget,
};

use crate::outbox::Outbox;
use crate::player::SessionParts;
use crate::zone::config::{ARENA_PLAYERS, ZoneStateRecord};
use crate::zone::guard::{FlagKind, RejectCounts};
use crate::zone::rift_roll::RiftOutcome;

/// What a zone room knows of a character (§8.2): the sheet the rules run on (with the bag,
/// the gear and the materials) and the saved values the zone changes. Built from a
/// `CharacterDto` on the side runtime; everything the zone does not simulate (stash) stays
/// on the side runtime and is merged back into each save there. Boxed: it travels as `Box<AvatarRecord>` and through the
/// save pool, never allocated or freed on a shard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AvatarRecord {
    pub character_id: [u8; 16],
    pub user_id: [u8; 16],
    /// The lease epoch of the record (M7); every save carries it.
    pub epoch: u64,
    pub sheet: CharacterSheet,
    /// Xp into the current level.
    pub xp: u32,
    pub x: f32,
    pub z: f32,
    /// ≤ 0 or not finite: full at load.
    pub hp: f32,
    /// < 0 or not finite: the class's start value.
    pub resource: f32,
    /// Seconds played before this room; a save adds the time in the room.
    pub played_s: u64,
    /// Kills and deaths in this room (the side runtime adds them to the saved tally).
    pub kills: u32,
    pub deaths: u32,
    /// Party id in the zone sim (0 = none).
    pub party: u16,
    /// Tonics carried and their tier (`ZoneWorld::set_potions`).
    pub potions: u16,
    pub potion_tier: u8,
    /// Purse (`gold`, the sim counts in `u32`), vendor `stock_key` (stable per character),
    /// today's stock purchases and the buy-back list.
    pub goods: Goods,
    /// What the avatar found in this zone (site and find indices of this zone's terrain).
    pub journey: Journey,
    /// The satchel on the ground in this zone, if any.
    pub satchel: Option<SatchelSpot>,
    /// Mastery xp, the rested pool, loadouts and meditation counters (`ZoneWorld::progression`).
    pub progress: ProgressState,
    /// Quest slots, done and repeat lists, flags, titles, counters (`ZoneWorld::quests`, P15).
    pub quests: QuestLog,
    /// The display name, UTF-8, `name_len` bytes cut on a char boundary (`EntityInfo`).
    pub name: [u8; NAME_MAX],
    pub name_len: u8,
    /// The look word (`rb_sim_content::items::pack_look`).
    pub look: u32,
    /// Crafting unlocks and aspect codex (`ZoneWorld::craft_progress`).
    pub craft: CraftProgress,
    /// Crafting ledger entries accumulated since the previous save (`SavePipe`).
    pub craft_ledger: [CraftLedgerEntry; MAX_CRAFT_LEDGER],
    pub craft_ledger_len: u8,
    /// Gold by reason since the previous save (`SavePipe`, P22).
    pub gold_flows: GoldFlows,
    /// Items of other characters picked up since the previous save (`SavePipe`, M9).
    pub loot_takes: LootTakes,
    /// Overworld zones with an attuned waystone (`zones::zone_bit`), for waystone jumps (P12).
    pub ways: u64,
    /// The unclaimed mail at entry (P21); read at join only.
    pub mailbox: Mailbox,
    /// Open market listings at entry (P21); read at join only.
    pub market_open: u16,
    /// Market operations since the previous save (P21, `SavePipe`).
    pub market: [MarketEntry; MAX_MARKET_PENDING],
    pub market_len: u8,
    /// Mails taken since the previous save (P21, `SavePipe`).
    pub mail_claims: [MailClaim; MAX_MAIL_PENDING],
    pub mail_claims_len: u8,
    /// PK mode, decay, vendettas and the kills since the last save (P27).
    pub pk: PkRecord,
    /// House cup points earned since the last save (§11.4).
    pub cup_points: u32,
    /// The tamer's companions (`ZoneWorld::pet_save`), restored at join: they follow the
    /// character through every transfer.
    pub pets: PetSave,
    /// The story companion (`ZoneWorld::companion_save`); its gear is in the sheet's inventory.
    pub companion: CompanionSave,
    /// Achievements and the collection book (`ZoneWorld::book`, §12.9).
    pub book: BookLog,
}

impl AvatarRecord {
    /// A record to be overwritten whole (`ZoneRoom::write_save`): for pools and buffers.
    pub fn blank() -> Self {
        use rb_sim_world::rpg::build::CharacterSheet;
        use rb_sim_world::rpg::inventory::Inventory;
        use rb_sim_world::rpg::stats::Attributes;
        use rb_sim_world::rpg::tree::{BAR_SIZE, TreeAllocation};
        Self {
            character_id: [0; 16],
            user_id: [0; 16],
            epoch: 0,
            sheet: CharacterSheet {
                class_id: rb_sim_content::ids::ClassId(0),
                level: 1,
                bonus_points: 0,
                stat_points: 0,
                attributes: Attributes::default(),
                mastery_level: 0,
                mastery: Default::default(),
                tree: TreeAllocation::new(),
                branches: Default::default(),
                bar: [None; BAR_SIZE],
                inventory: Inventory::new(),
                boon: None,
            },
            xp: 0,
            x: 0.0,
            z: 0.0,
            hp: 0.0,
            resource: 0.0,
            played_s: 0,
            kills: 0,
            deaths: 0,
            party: 0,
            potions: 0,
            potion_tier: 0,
            goods: Goods::new(),
            journey: Journey::new(),
            satchel: None,
            progress: Default::default(),
            quests: QuestLog::new(),
            name: [0; NAME_MAX],
            name_len: 0,
            look: 0,
            craft: Default::default(),
            craft_ledger: [Default::default(); MAX_CRAFT_LEDGER],
            craft_ledger_len: 0,
            gold_flows: Default::default(),
            loot_takes: Default::default(),
            mailbox: Mailbox::EMPTY,
            market_open: 0,
            market: [Default::default(); MAX_MARKET_PENDING],
            market_len: 0,
            mail_claims: [Default::default(); MAX_MAIL_PENDING],
            mail_claims_len: 0,
            ways: 0,
            pk: Default::default(),
            cup_points: 0,
            pets: PetSave::EMPTY,
            companion: CompanionSave::EMPTY,
            book: BookLog::new(),
        }
    }
}

/// Player kills one save carries at most; more in one save interval are not recorded.
pub const PK_KILLS_KEPT: usize = 8;

/// The PK side of a record (mmo.md §15.9). Points live in `quests.pk_points`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PkRecord {
    /// What `ZoneWorld::set_pvp` restores; a save reads mode, decay and vendettas back.
    pub restore: PvpRestore,
    /// The character id of the target of `restore.vendettas[i]` (zero: none).
    pub vendetta_targets: [[u8; 16]; VENDETTAS],
    /// Kills this character made since the last save (`pk_kills` rows; the killer saves them).
    pub kills: [PkKillRow; PK_KILLS_KEPT],
    pub kill_count: u8,
}

impl PkRecord {
    pub fn kills(&self) -> &[PkKillRow] {
        &self.kills[..usize::from(self.kill_count).min(PK_KILLS_KEPT)]
    }
}

/// One `pk_kills` row of the killer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PkKillRow {
    pub victim: [u8; 16],
    pub lawful: bool,
    pub reason: u8,
    pub at_unix_ms: u64,
}

impl AvatarRecord {
    pub fn name(&self) -> &[u8] {
        &self.name[..usize::from(self.name_len).min(NAME_MAX)]
    }
}

/// Gold a death dropped (`stakes::Satchel` without its drop id).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SatchelSpot {
    pub x: f32,
    pub z: f32,
    pub n: u32,
}

/// The trade half of a save (P20): the side runtime joins the two halves with the same `id`
/// into one `characters.save-pair` job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradeTicket {
    /// The commit id (unique: from the zone's uid counter).
    pub id: u64,
    /// The other character.
    pub partner: [u8; 16],
    /// What this side gave and what it got (`avatar` is the world slot at the commit).
    pub gave: TradeSide,
    pub got: TradeSide,
}

/// Why a save was taken (`rb_game_ticket::mmo::SaveReason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveReason {
    /// Every `save_every_ticks`.
    Periodic,
    /// Level up (and later rare loot): taken at once.
    Priority,
    /// The avatar left the world (after the reconnect grace, or the room closed).
    Leave,
    /// The node shuts down.
    Drain,
    /// The avatar left through a gate, door or waystone, or the drain moved it (§7.2): the
    /// side runtime writes the handoff and a transfer token, then answers with
    /// [`TransferCtl`].
    Handoff,
}

/// Where a transferring avatar goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransferTo {
    /// A gate, door, dungeon exit or waystone jump of the sim.
    Zone(ZoneTarget),
    /// The same zone on another channel (the drain, §7.4).
    Channel,
}

/// The transfer half of a `Handoff` save.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransferTicket {
    pub to: TransferTo,
    /// Where the avatar appears in the target (`Door { site: 0 }` of a dungeon exit: the side
    /// runtime fills the site from the dungeon's key).
    pub entry: EntryPoint,
}

/// The side runtime's answer to a `Handoff` save (§7.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferCtl {
    /// `mmo:hand` and `mmo:transfer:<token>` are written: the room sends `ZoneTransfer` and
    /// lets the session go.
    Ready {
        character_id: [u8; 16],
        epoch: u64,
        token: [u8; 32],
        zone: [u8; 32],
        zone_len: u8,
        kind: u8,
    },
    /// No token (the store failed): the session is kicked and the client enters again
    /// (`/v1/mmo/enter`), which applies the handoff.
    Failed { character_id: [u8; 16], epoch: u64 },
}

/// One save to take: the shard fills a pooled `AvatarRecord` from the room
/// ([`crate::zone::ZoneRoom::write_save`]) when it forwards this, so the record leaves the shard
/// without an allocation (§4.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaveTicket {
    /// The room's avatar slot (valid until the effect is sent).
    pub slot: u16,
    pub character_id: [u8; 16],
    pub epoch: u64,
    /// 1, 2, … within the epoch.
    pub seq: u64,
    pub reason: SaveReason,
    /// The seq of the earlier save of this lease that must be applied first (0 = none): the
    /// last trade save (`docs/decisions.md`, P20) or the last save with rows sent only once
    /// (market ops, mail claims, PK kills, cup points), whichever is later. Complete only
    /// after [`crate::zone::ZoneRoom::write_save`].
    pub requires_seq: u64,
    /// Set on the two saves of a trade commit.
    pub trade: Option<TradeTicket>,
    /// Set on a `Handoff` save.
    pub transfer: Option<TransferTicket>,
}

/// What a zone room hands the side runtime (besides retired boxes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ZoneEffect {
    /// A character entered the world (presence: `mmo:online:*`).
    Entered {
        character_id: [u8; 16],
        user_id: [u8; 16],
        epoch: u64,
    },
    Save(SaveTicket),
    /// The avatar is out of the world; its `Leave` save was queued before this.
    Left {
        character_id: [u8; 16],
        epoch: u64,
    },
    /// The zone state (§5.4), with its seq within the instance epoch.
    ZoneStateSave {
        state: ZoneStateRecord,
        seq: u64,
    },
    /// This channel's score of a house war (§15.7): the totals so far, at most every
    /// [`crate::zone::WAR_REPORT_S`] and once more when the war ends or the room closes. `seq`
    /// grows within the room.
    WarScore {
        war: WarReport,
        seq: u32,
    },
    /// A rated arena match ended (§15.8).
    ArenaResult(ArenaOutcome),
    /// A rift run ended (§14.3): once per rift instance.
    RiftResult(RiftOutcome),
    /// A character whose client keeps sending what the room refuses (§16.3, P31): the node
    /// files it as a `character_flags` row. At most once per kind and window.
    Flag {
        character_id: [u8; 16],
        epoch: u64,
        kind: FlagKind,
        /// The rejections of the window so far, by [`Reject`](super::Reject).
        counts: RejectCounts,
    },
    /// Where a live avatar is and its level, every [`crate::zone::SEEN_EVERY`] ticks (the online
    /// list, mmo.md §11.6). Dropped when the queue is half full.
    Seen {
        character_id: [u8; 16],
        epoch: u64,
        x: f32,
        z: f32,
        level: u8,
    },
    /// Server news of this tick (mmo.md §11.1): boss kill, rare find, or duel result.
    /// Dropped when the queue is half full.
    News(NewsNotice),
    /// The room closed (empty, or aborted); the last effect of a room.
    Closed,
}

/// One server news record handed off the room loop (`ZoneWorld::news`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewsNotice {
    pub kind: NewsKind,
    pub character_id: [u8; 16],
    /// The loser in a `Duel`, `[0; 16]` otherwise.
    pub other_id: [u8; 16],
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

/// How a rated arena match ended and who played it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArenaOutcome {
    /// The winning side; `None` is a draw.
    pub winner: Option<u8>,
    /// Players per side.
    pub team_size: u8,
    /// The first `len` entries: each character that played, and its side.
    pub players: [([u8; 16], u8); ARENA_PLAYERS],
    pub len: u8,
}

/// Where a joining avatar appears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EntryPoint {
    /// The saved position of the record.
    Saved,
    /// A gate point (zone transfer, §7), moved to walkable ground.
    At { x: f32, z: f32 },
    /// The waystone the character attuned in this zone (else the town's).
    Waystone,
    /// The dungeon door of overworld site `site` (out of a dungeon).
    Door { site: u16 },
    /// A dungeon's entrance room.
    Start,
}

impl EntryPoint {
    /// The room form of a sim entry.
    pub const fn of(e: ZoneEntry) -> Self {
        match e {
            ZoneEntry::At { x, z } => Self::At { x, z },
            ZoneEntry::Waystone => Self::Waystone,
            ZoneEntry::Door { site } => Self::Door { site },
            ZoneEntry::Start => Self::Start,
        }
    }
}

/// A session joining a zone room. On an error it comes back whole (D1).
pub struct ZoneJoin {
    pub session: SessionId,
    pub character: Box<AvatarRecord>,
    /// The lease epoch of the ticket (equals `character.epoch`).
    pub epoch: u64,
    pub entry: EntryPoint,
    pub input: rtrb::Consumer<Inbound>,
    pub outbox: Box<dyn Outbox>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ZoneJoinError {
    /// Every avatar slot (the mode's hard cap) is taken.
    #[error("the zone is full")]
    Full,
    /// The character is here with a newer lease: this ticket is stale.
    #[error("the character is already here with a newer lease")]
    Duplicate,
    #[error("the zone room is closed")]
    Closed,
    /// An arena match the account is not rostered in, or has already left.
    #[error("not a player of this match")]
    NotInMatch,
}

/// Memory a zone room gives back, freed on the side runtime (D1).
pub enum Retired {
    Session(SessionParts),
    Record(Box<AvatarRecord>),
}

/// What the node's social bus hands a zone room (M11, P14): party changes, kicks, local chat
/// and mail notices. Plain data with inline text, so it crosses the shard queue without an
/// allocation. Guild, house and mute live on the node (chat routing and the mute check).
// Inline text keeps it off the heap: a box built on the side runtime would be freed on the
// shard (D1). The shard queue holds `CTL_QUEUE` of them (about 0.9 MB per shard).
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SocialCtl {
    /// 0 = no party. The id is the node's local number for the party (`mmo:party:<id>`).
    Party { character_id: [u8; 16], party: u16 },
    /// `mmo:kick:<character_id>`: every lease of the character up to `max_epoch` is kicked
    /// with `reason`, saved (`Leave`, handoff) and leaves the world at the next step.
    Kick {
        character_id: [u8; 16],
        max_epoch: u64,
        reason: KickReason,
    },
    /// A say or yell line, checked by the node (length, normalised, mute, rate).
    Chat(LocalChat),
    /// The house holding this territory (§15.7), from `mmo:world` and at each join; `None`
    /// unheld.
    Territory { owner: Option<u8> },
    /// `mmo:gm:<character_id>` (P31): a GM moves the character within this zone.
    Teleport {
        character_id: [u8; 16],
        x: f32,
        z: f32,
    },
    /// Debug kit: a `/debug` op for the character (`docs/debug-kit.md`).
    #[cfg(feature = "debug-tools")]
    Debug {
        character_id: [u8; 16],
        op: rb_sim_world::zone::systems::debug::DebugOp,
    },
    /// `mmo:mail:<character_id>`: new mail for an online character, with its gold and items
    /// (P21): the room puts it into the avatar's mailbox.
    Mail {
        character_id: [u8; 16],
        mail: MailDelivery,
    },
}

/// A say (30 units) or yell (the instance) line for the room to fan out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalChat {
    /// Say or Yell; anything else is dropped.
    pub channel: ChatChannel,
    pub from_character: [u8; 16],
    pub from: InlineStr<CHAT_FROM_MAX>,
    pub guild_tag: InlineStr<CHAT_TAG_MAX>,
    pub text: InlineStr<CHAT_TEXT_BYTES>,
}

impl LocalChat {
    pub const EMPTY: LocalChat = LocalChat {
        channel: ChatChannel::Say,
        from_character: [0; 16],
        from: InlineStr::EMPTY,
        guild_tag: InlineStr::EMPTY,
        text: InlineStr::EMPTY,
    };
}

/// A string of at most `N` bytes stored inline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InlineStr<const N: usize> {
    len: u16,
    bytes: [u8; N],
}

impl<const N: usize> InlineStr<N> {
    pub const EMPTY: Self = Self {
        len: 0,
        bytes: [0; N],
    };

    /// `s` cut to at most `N` bytes at a character boundary.
    pub fn new(s: &str) -> Self {
        let mut end = s.len().min(N);
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        let mut bytes = [0; N];
        bytes[..end].copy_from_slice(&s.as_bytes()[..end]);
        Self {
            len: end as u16,
            bytes,
        }
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or("")
    }
}
