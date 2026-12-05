//! Zone netcode (`docs/specs/mmo.md` §9, §10): the messages of the zone modes, the `ZEntity`
//! codec, the per-client interest encoder, and the client's replica and own-avatar prediction.
//!
//! Zone modes speak `ZONE_PROTO_VERSION` (`Hello.proto` picks); arena modes keep
//! `NET_PROTO_VERSION`. The two are numbered apart (`ZONE_PROTO_BIT`). Every buffer is sized in a
//! constructor: encode, publish and the client frame do not allocate.

mod appearance;
mod book;
mod client;
mod delta;
mod encoder;
mod entity;
mod events;
mod gear;
mod info;
mod interp;
mod journal;
mod msg;
mod owner;
mod predict;
mod replica;

pub use appearance::{
    BARE, GEAR_LOOK_SLOTS, GEAR_PIECES, GearLook, GearUpgrades, NO_PIECE, gear_digest, gear_look,
    gear_upgrades,
};
pub use book::{BOND_KINDS, BOOK_EVERY_S, BOOK_MAX, Book, decode_book, encode_book};
pub use client::{
    ZONE_EVENTS_KEPT, ZoneClient, ZoneClientState, ZoneCloseCause, ZoneStats, action_code,
    zone_terrain,
};
pub use delta::{ZDeltaReader, ZDeltaWriter, ZRecord};
pub use encoder::{ZoneClientSync, ZoneEncoder, ZoneSyncConfig};
pub use entity::{
    AVATAR_BASE, DROP_BASE, HAZARD_BASE, IdMap, MONSTER_BASE, NAME_MAX, NPC_BASE, PET_BASE,
    PET_IDS, ZEntity, ZKind, ZONE_MAX_IDS, ZoneFrame, ZoneQuant, avatar_wire, monster_wire,
    pet_wire, zaction, zflags,
};
pub use events::{
    EVENT_BYTES, NEAR_RANGE, NO_WIRE, Scope, WireEvent, ZoneEventsReader, ZoneEventsWriter,
    event_scope,
};
pub use gear::{
    BUYBACK_SLOTS, COUNT_SLOTS, EMPTY_ITEM, GEAR_CODEX_WORDS, GEAR_COUNTS_PER_MSG,
    GEAR_ITEMS_PER_MSG, GEAR_MAX, GEAR_RANKS, GEAR_SHEET, GEAR_SLOTS, GEAR_TREE, GearProgress,
    GearView, GearWriter, ITEM_BYTES, ItemBlock, SHOP_SLOTS, SLOT_BAG, SLOT_BUYBACK,
    SLOT_COMPANION, SLOT_EQUIP, SLOT_SHOP, SLOT_TRADE_MINE, SLOT_TRADE_THEIRS, SavedLoadout,
    TRADE_SLOTS, counts_of, gear_sections, item_at, item_block, item_flags, meditation_flags,
    own_slot,
};
pub use info::{EntityInfo, EntityInfoReader, EntityInfoWriter, INFO_BYTES_MAX};
pub use interp::RenderClock;
pub use journal::{BountyRow, BountyRows, JOURNAL_MAX, JOURNAL_WORDS, Journal, PAGE_WORDS};
pub use msg::{
    Action, ActionCode, ActionOp, ActionResult, CraftAction, Dialogue, InvAction, MarketAction,
    ProgressAction, PvpAction, TerrainKey, TradeAction, VendorAction, ZoneTransfer, ZoneWelcome,
    action_command,
};
pub use owner::{
    BAR_SLOTS, NEMESIS_AWAY, NO_DUEL, NO_MODE, NO_NEMESIS, NO_PET, NO_PURSUIT, NO_QUEST, NO_RIFT,
    NO_SKILL, OWNER_STATUSES, OwnerCompanion, OwnerEndgame, OwnerFlood, OwnerNemesis,
    OwnerOpenings, OwnerPet, OwnerPets, OwnerPursuit, OwnerPvp, OwnerQuest, OwnerState,
    OwnerStatus, OwnerSwitches, OwnerTallies, OwnerTally, TALLIES_ON, companion_flags,
    owner_sections, pet_bits, rift_state,
};
pub use predict::{OwnPredictor, PREDICT_RING, PursuitTrack, zone_input};
pub use replica::{EXTRAP_MAX_S, ZReplica, ZView};

/// Set in every zone protocol version and in no match one, so that a bump of either number
/// cannot reach the other: `Hello.proto` alone tells the node which protocol a client speaks.
pub const ZONE_PROTO_BIT: u16 = 0x8000;
/// `Hello.proto` of a zone mode.
pub const ZONE_PROTO_VERSION: u16 = ZONE_PROTO_BIT | 4;
const _: () = assert!(
    crate::NET_PROTO_VERSION & ZONE_PROTO_BIT == 0,
    "NET_PROTO_VERSION is in the zone range"
);
/// The zone wire layout (tags, records, field widths, flag bits, event kinds). Bump with any
/// layout change (P30: the `PVP` owner section; P21: `ActionOp::Market` and `ActionOp::MailTake`;
/// P29: `ActionOp::Shop` and `OwnerGear`; P24: the world tier, key and summon actions, the key and
/// boss warning quest codes and the transfer refusals 7..=10; P25: `ActionOp::OpenRift`, the
/// `ENDGAME` owner section, the rift quest code and the transfer refusal 11; item variety: the
/// worn gear of an avatar in `EntityInfo`, and its tunic and hair as bytes of `look`; the tamer:
/// `ZKind::Pet` and its id block, the `PETS` owner section, `ActionOp::Pet` and event kinds
/// 42..=46; content variety: 128 mastery ranks in `OwnerGear`, and an avatar's cloak, face and
/// hair style in `EntityInfo` `rank` and `affix_mask`; pursuit prediction: the `PURSUIT` owner
/// section; quest UI: `Journal` and the tree ranks, bonus points and sheet numbers of
/// `OwnerGear`'s progress section; story pieces: bounty rows in `Journal`, and the saved
/// loadouts and meditation of the progress section; chat bubbles: `ActionOp::Typing` and event
/// kind 47; upgrade glow: the weapon's upgrade level in an avatar's `EntityInfo.value` bits
/// 16..24; torn pages: the page bits at the end of `Journal` and the page quest code; weekly
/// rift: the `WEEKLY` bit of `rift_state`, the weekly and chest bits of the rift quest code and
/// `OpenRift` 2; nemeses: three nemesis entries at the end of the `ENDGAME` owner section; mounts: the
/// 11th worn slot of `OwnerGear` and `zflags::MOUNTED` on an avatar; the Commonplace Book: the
/// aspect codex at the end of `OwnerGear`'s progress section; teleport: the attuned zones at the
/// end of `Journal`, event kind 48 and the transfer refusals 12 and 13, with 3 now `INSTANCE`;
/// the ink flood: the flood block at the end of the `ENDGAME` owner section, `ActionOp::InkChest`
/// and the two ink quest codes; the story companion: five `InvAction`s, its
/// block at the end of the `PETS` owner section and gear item slots 56 and 57; sketch soldiers:
/// the companion id block holds 14 slots an avatar, ids `2240..4032`, and a story companion
/// takes its avatar's first one; free respec: bit 2 of the progress section's meditation byte,
/// no layout change; skill effect follow-ups: the half-width of a Telegraph lane in its `flags`
/// and the Word bit of a Blast's `flags`, no layout change; mount looks: the mount as the 8th
/// piece of an avatar's `GearLook`; drop lifetimes: `zflags::EXPIRING` on a drop, no layout change; own-hero smoothing: the input
/// tick in `ActionOp::Evade`; door dwell: event kind 49, no layout change; four new
/// monsters: the sector shape of a Telegraph, no layout change; class branches: the tally at the end
/// of the `PURSUIT` owner section and event kind 50; casting while running: the running cast after it;
/// tethers: event kind 51, no layout change; openings: bit 3 of the tally's counts byte and the
/// openings block at the end of that section; soldier formations: a byte after the slots of the
/// `PETS` owner section; companion orders: the pack's stance in bits 2-3 of that section's order byte,
/// `zflags::GREAT` on a companion, `ProgressAction::SetRoster` and three bytes at the end of
/// `OwnerGear`'s progress section; returning missiles: event kind 52; the companions on the HUD:
/// `pet_bits` in bits 4-6 of the `PETS` order byte, no layout change; resource switches: bit 7 of the
/// running cast's byte and the switches block after it; the Tamer's drawing: event kind 53, no layout
/// change; the Scrapers: `ActionOp::Hunt`, event kind 54 and `zflags::SCRAPER`, no layout change;
/// event gate dwell: `DoorWait` flags 2 and 3, no layout change; every drawn piece's glow: an
/// avatar's `EntityInfo` carries `GearUpgrades` after its gear words; golden hour: `golden_hour_end`
/// u32 at the end of the `ENDGAME` owner section and quest code 30; the achievements and the collection
/// book: message `Book` 0x49 and quest code 32; direct trade UI: `OwnerGear` trade slots 80..96
/// (`GEAR_SLOTS` 96) and `Trade` `OFFER` gold in `a`/`b`).
pub const ZONE_WIRE_FINGERPRINT: u64 = 0x7262_7a6f_6e03_002e;

/// `ZoneDelta` size: the byte budget plus slack for the header.
pub const ZONE_DELTA_MAX: usize = 1024;
/// The per-tick `ZoneDelta` byte budget (§9.1).
pub const ZONE_DELTA_BUDGET: u32 = 800;
pub const ENTITY_INFO_MAX: usize = 2048;
pub const ZONE_EVENTS_MAX: usize = 4 + 1 + MAX_EVENTS_PER_TICK * EVENT_BYTES;
/// Vitals, bar, statuses, every quest slot (25 × 14 bytes), the PK state, the endgame state and
/// the companions with the story companion, the pursuit, the nemeses, the ink flood, the golden
/// hour, the tally, the running cast, the switches and the openings fit (696 bytes).
pub const OWNER_STATE_MAX: usize = 704;
/// `ZoneEvents` per tick per client (§9.1).
pub const MAX_EVENTS_PER_TICK: usize = 64;

/// The `Hello.fingerprint` of a zone mode: render contract, zone wire layout, the arena and zone
/// rules, and the content bundle (`rb_sim_content::Content::hash`). A client with other content
/// is refused at admission.
pub const fn zone_fingerprint(content_hash: u64) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    h = crate::mix(h, rb_sim_contract::CONTRACT_FINGERPRINT);
    h = crate::mix(h, ZONE_WIRE_FINGERPRINT);
    h = crate::mix(h, rb_sim_world::RULES_VERSION as u64);
    h = crate::mix(h, rb_sim_world::zone::ZONE_RULES_VERSION as u64);
    h = crate::mix(h, content_hash);
    h
}
