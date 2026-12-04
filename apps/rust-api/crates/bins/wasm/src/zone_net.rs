//! The MMO zone client in the browser (`docs/specs/mmo.md` §9.3, §9.4): a `ZoneClient` (replica,
//! own-avatar prediction) behind the `Sim` surface the engine's runner uses, plus the `zone_*`
//! calls of the TS `NetClient` zone mode. Every buffer is allocated in `new`; `write_snapshot`,
//! `zone_on_message` and `zone_advance` do not allocate (the terrain is built once per welcome).
//!
//! A zone frame uses `zone_slot_layout()`: the instance slot is the entity's wire id, so the
//! static ranges are the wire id blocks. Monster shots and clouds share the hazard block; both
//! ranges cover it and the renderer draws an instance only in the range of its `Meta.kind`.

use rb_sim_contract::{
    Command, CommandKind, EVENT_CAP, FrameHeader, Kind, Layout, Meta, Pose,
    RENDER_CONTRACT_VERSION, SlotLayout, StatsHead, ZONE_INSTANCE_CAP, ZoneMeta, meta_flags,
    registry, zone_slot_layout,
};
use rb_sim_netcode::zone::{
    ActionOp, BAR_SLOTS, BARE, BOND_KINDS, BountyRow, COUNT_SLOTS, CraftAction, DROP_BASE,
    GEAR_CODEX_WORDS, GEAR_RANKS, GEAR_SHEET, GEAR_SLOTS, GEAR_TREE, HAZARD_BASE, ITEM_BYTES,
    InvAction, JOURNAL_WORDS, MONSTER_BASE, MarketAction, NO_PIECE, NPC_BASE, PAGE_WORDS, PET_BASE,
    ProgressAction, PvpAction, TALLIES_ON, TradeAction, VendorAction, ZKind, ZONE_EVENTS_KEPT,
    ZONE_MAX_IDS, ZoneClient,
};
use rb_sim_netcode::{
    CHAT_FROM_MAX, CHAT_TAG_MAX, CHAT_TEXT_BYTES, Chat, ChatChannel, ChatLoc, InputFrame, MsgTag,
    decode_control, peek_tag,
};
use rb_sim_world::rpg::tree::BAR_SIZE;
use rb_sim_world::zone::LOADOUTS;
use rb_sim_world::zone::systems::book::MAX_BOOK_MONSTERS;
use rb_sim_world::zone::systems::flood::INK_CHESTS_MAX;
use rb_sim_world::zone::systems::openings::SEEN as OPENINGS_SEEN;
use rb_sim_world::zone::systems::quests::BOARD_SLOTS;
use rb_sim_world::zone::systems::quests::{NEMESES, QUEST_SLOTS, QuestBits};
use rb_sim_world::zone::systems::tally::TALLY_SLOTS;
use rb_sim_world::zone::terrain::path::PathFinder;
use wasm_bindgen::prelude::*;

use crate::statics::{word, write_ranges};
use crate::{CMD_WORDS, CullRect, EVENT_WORDS, INPUT_STAGE, STATIC_BYTES, ptr};

/// Received messages are copied here by JS before `zone_on_message` / `zone_hello`.
pub const ZONE_INBOX_BYTES: u32 = 16 * 1024;
/// Words of `zone_transfer_ptr`: `[kind, zone_len]`, the 32 token bytes (8 words), the zone
/// key bytes (8 words, `zone_len` used).
pub const ZONE_TRANSFER_WORDS: u32 = 18;
/// Words per entry of `zone_events_ptr`: `[kind | flags << 8, actor | other << 16, x, z, a, b,
/// value, tick]` (x, z world units as f32 bits).
pub const ZONE_EVENT_WORDS: u32 = 8;
/// Words of `zone_gear_words_ptr`: seq, 4 words of touched-slot bits, `COUNT_SLOTS` counts, the
/// 4 attributes, stat points, mastery level, one word per mastery rank, the bonus skill points,
/// one word per skill tree node, the sheet numbers (`f32` bits, `GearProgress::sheet`), per
/// loadout `[saved, items, skill per bar slot]`, then `[meditation flags, seconds today, cap]`,
/// then the aspect codex as `GEAR_CODEX_WORDS` u64 (low, high u32 halves), then the main and the
/// second branch (rows, 0xFF none), then the Sketch button's roster (`PET_KEYS` rows, a byte each,
/// 0xFF none).
pub const ZONE_GEAR_WORDS: u32 = 5
    + COUNT_SLOTS as u32
    + 6
    + GEAR_RANKS as u32
    + 1
    + GEAR_TREE as u32
    + GEAR_SHEET as u32
    + LOADOUTS as u32 * ZONE_LOADOUT_WORDS
    + 3
    + GEAR_CODEX_WORDS as u32 * 2
    + 2
    + 1;
/// Words of one loadout in `zone_gear_words_ptr`.
pub const ZONE_LOADOUT_WORDS: u32 = 2 + BAR_SIZE as u32;
/// Words per quest slot of `zone_owner_ptr`: `quest | stage << 16 | state << 24`, the done bits,
/// `counter 0 | counter 1 << 16`, `counter 2 | counter 3 << 16`.
pub const ZONE_QUEST_WORDS: u32 = 4;
/// Words of `zone_journal_ptr`: seq (0: none yet), the done quests (a bit per quest id), then the
/// quests open to take, the number of board offers and of bounties held, their rows, then the torn
/// pages found (bit `notebook * 8 + page`, issue #195), then the attuned zones (two words, bit
/// `rb_sim_content::zone_bit`, issue #239).
pub const ZONE_JOURNAL_WORDS: u32 = 1
    + 4 * JOURNAL_WORDS as u32
    + 2
    + (BOARD_SLOTS + QUEST_SLOTS) as u32 * ZONE_BOUNTY_WORDS
    + 2 * PAGE_WORDS as u32
    + 2
    + 1;
/// Words of `zone_book_ptr` (§12.8): seq (0: none yet), the achievements reached (two words, bit:
/// row), the uniques taken (four words), `pages | bosses << 16`, `duels | nemeses << 16`,
/// `upgrade | rift << 8 | zones << 16`, the bond level per companion kind (a byte each, 0: none yet),
/// then the kills per monster id, two in a word.
pub const ZONE_BOOK_WORDS: u32 = ZONE_BOOK_KILLS as u32 + MAX_BOOK_MONSTERS as u32 / 2;
const ZONE_BOOK_BONDS: usize = 10;
const ZONE_BOOK_KILLS: usize = ZONE_BOOK_BONDS + BOND_KINDS / 4;
/// Words of one bounty row: `slot | quest << 16`, `target | need << 16`, xp, gold.
pub const ZONE_BOUNTY_WORDS: u32 = 4;
/// Words of `zone_dialogue_ptr`: seq (0: none yet), the NPC's wire id (`0xFFFF`: none), `dialogue
/// id << 8 | node` (`u32::MAX`: closed), the allowed choices.
pub const ZONE_DIALOGUE_WORDS: u32 = 4;
/// Words of `zone_owner_ptr`: 16 vitals words, `(skill, ready tick)` per bar slot, the PK
/// state `[mode | pending << 8, points (i32), channel end, cooldown end, quiet end, duel wire
/// id | phase << 16, duel end]`, then the endgame state `[world tier | highest open tier << 8
/// | keystone << 16, rift level | rift state << 8 | rift percent << 16, rift end tick]`, then
/// the companions `[order | slots << 8]` and per roster entry `[wire id | pet << 16, hp | bond
/// << 8, ready tick]` (wire id and pet `0xFFFF` for none), then the story companion
/// `[flags | role << 8 | picks << 16 | free points << 24, hp | weapon % << 8 | relic % << 16,
/// ready tick]` (flags 0: none), then the quest slots
/// (`ZONE_QUEST_WORDS` each), then per nemesis (§14.10) `[monster | wire id << 16, level |
/// first name << 8 | second name << 16]` (monster `0xFFFF` for none, wire id `0xFFFF` while it
/// is away), then the ink flood here (§14.11): `[end tick (0: none), ink | opened << 16 |
/// chests << 24]` and per chest `[x | z << 16]` (half metres, signed), then the tally (§15.14): its own
/// entries and those on the avatar, `[own | on it << 8]` how many, then a word each, `[wire id | count
/// << 16 | kinds << 24 | fading << 31]`, then the openings (§15.16): `[foes | loaded shot << 8]` and a
/// word a foe, its wire id, then the resource switches (§15.14): `[hot casts | count << 8 | target
/// << 16 | beat element << 24 | vent element << 28, the tick the count is lost, the tick the Freeze
/// may fall again, vented points], then the golden hour end tick (0: none, §14.12).
pub const ZONE_OWNER_WORDS: u32 = ZONE_OWNER_GOLDEN_HOUR + 1;
const ZONE_OWNER_GOLDEN_HOUR: u32 = ZONE_OWNER_SWITCHES + 4;
const ZONE_OWNER_SWITCHES: u32 = ZONE_OWNER_OPENINGS + 1 + OPENINGS_SEEN as u32;
const ZONE_OWNER_OPENINGS: u32 = ZONE_OWNER_TALLY + 1 + (TALLY_SLOTS + TALLIES_ON) as u32;
const ZONE_OWNER_TALLY: u32 = ZONE_OWNER_FLOOD + 2 + INK_CHESTS_MAX as u32;
const ZONE_OWNER_FLOOD: u32 = ZONE_OWNER_NEMESES + 2 * NEMESES as u32;
const ZONE_OWNER_NEMESES: u32 = ZONE_OWNER_QUESTS + QUEST_SLOTS as u32 * ZONE_QUEST_WORDS;
const ZONE_OWNER_COMPANION: u32 = ZONE_OWNER_PETS + 1 + 3 * PET_ENTRIES as u32;
const ZONE_OWNER_QUESTS: u32 = ZONE_OWNER_COMPANION + 3;
const ZONE_OWNER_PVP: u32 = 16 + 2 * BAR_SLOTS as u32;
const ZONE_OWNER_ENDGAME: u32 = ZONE_OWNER_PVP + 7;
const ZONE_OWNER_PETS: u32 = ZONE_OWNER_ENDGAME + 3;
const PET_ENTRIES: usize = 3;
/// Words of `zone_info_ptr`: `[def, level, rank, affix_mask, look, value, radius_q, name_len]`,
/// then the name bytes (UTF-8, up to 24), then four words of worn gear (an avatar's
/// `GearLook`, two pieces a word, `0xFFFF` none), then its `GearUpgrades` (4 bits a drawn piece).
pub const ZONE_INFO_WORDS: u32 = 8 + 6 + 4 + 1;

/// Bytes of the head of `zone_chat_ptr`: `channel u8 · from character 16 · from_len u8 ·
/// tag_len u8 · text_len u16 LE`, followed by the three UTF-8 strings.
const ZONE_CHAT_HEAD: usize = 21;
/// Bytes of `zone_chat_ptr`.
pub const ZONE_CHAT_BYTES: u32 =
    (ZONE_CHAT_HEAD + CHAT_FROM_MAX + CHAT_TAG_MAX + CHAT_TEXT_BYTES) as u32;
/// The channels a client sends on, by the number `zone_chat_send` takes.
const CHAT_CHANNELS: [ChatChannel; 8] = [
    ChatChannel::Say,
    ChatChannel::Yell,
    ChatChannel::Zone,
    ChatChannel::Party,
    ChatChannel::Raid,
    ChatChannel::Guild,
    ChatChannel::Faction,
    ChatChannel::Whisper,
];

/// Writes the record of `zone_chat_ptr` into `out`. Returns its length, 0 when a string is
/// over its limit.
fn write_chat(c: &Chat<'_>, out: &mut [u8]) -> usize {
    let (from, tag, text) = (c.from.as_bytes(), c.guild_tag.as_bytes(), c.text.as_bytes());
    if from.len() > CHAT_FROM_MAX || tag.len() > CHAT_TAG_MAX || text.len() > CHAT_TEXT_BYTES {
        return 0;
    }
    out[0] = c.channel as u8;
    out[1..17].copy_from_slice(&c.from_character);
    out[17] = from.len() as u8;
    out[18] = tag.len() as u8;
    out[19..21].copy_from_slice(&(text.len() as u16).to_le_bytes());
    let mut at = ZONE_CHAT_HEAD;
    for s in [from, tag, text] {
        out[at..at + s.len()].copy_from_slice(s);
        at += s.len();
    }
    at
}

const _: () = assert!(ZONE_MAX_IDS as u32 <= ZONE_INSTANCE_CAP);

const N: usize = ZONE_INSTANCE_CAP as usize;
const POSE: usize = Pose::WORDS as usize;
const META: usize = Meta::WORDS as usize;
const ZMETA: usize = ZoneMeta::WORDS as usize;
/// The own avatar's tint, then the tint per `ZKind`.
const OWN_TINT: u32 = 0xF2C1_4EFF;
const KIND_TINT: [u32; 7] = [
    0x4C9B_E8FF,
    0xE457_2EFF,
    0x76B0_41FF,
    0xB45E_E8FF,
    0xF776_8EFF,
    0xA0A4_ABFF,
    0x8CB4_4EFF,
];
const KIND_OF: [Kind; 7] = [
    Kind::ZoneAvatar,
    Kind::ZoneMonster,
    Kind::ZoneNpc,
    Kind::ZoneDrop,
    Kind::ZoneMissile,
    Kind::ZoneArea,
    Kind::ZonePet,
];

fn us(ms: f64) -> u64 {
    if ms <= 0.0 { 0 } else { (ms * 1000.0) as u64 }
}

/// Zone yaw (facing `(-sin, cos)` in x/z) to the contract's rotation (CCW in sim x/y, y = -z).
#[inline]
fn rot_of(yaw: f32) -> f32 {
    -yaw - core::f32::consts::FRAC_PI_2
}

/// The slot ranges of a zone frame, by wire id block.
fn zone_ranges() -> [(u32, u32, u32); 7] {
    let (m, n, d, h, p) = (
        u32::from(MONSTER_BASE),
        u32::from(NPC_BASE),
        u32::from(DROP_BASE),
        u32::from(HAZARD_BASE),
        u32::from(PET_BASE),
    );
    let end = u32::from(ZONE_MAX_IDS);
    [
        (Kind::ZoneAvatar as u32, 0, m),
        (Kind::ZoneMonster as u32, m, n - m),
        (Kind::ZoneNpc as u32, n, d - n),
        (Kind::ZoneDrop as u32, d, h - d),
        (Kind::ZoneMissile as u32, h, p - h),
        (Kind::ZoneArea as u32, h, p - h),
        (Kind::ZonePet as u32, p, end - p),
    ]
}

#[wasm_bindgen]
pub struct ZoneSim {
    client: ZoneClient,
    inbox: Vec<u8>,
    input_words: Vec<u32>,
    /// Input for the next `zone_advance`: the last `Input` command, plus the buttons pressed
    /// since a tick last carried them.
    latched: InputFrame,
    held_buttons: u16,
    pressed: u16,
    layout: SlotLayout,
    snap: Vec<u32>,
    statics: Vec<u32>,
    /// The `Event` block of the `Sim` surface: always empty in a zone (zone events have their own).
    events: Vec<u32>,
    zone_events: Vec<u32>,
    zone_event_count: u32,
    owner: Vec<u32>,
    /// Item blocks (`GEAR_SLOTS` × `ITEM_BYTES`) and the words of `ZONE_GEAR_WORDS`.
    gear_items: Vec<u8>,
    gear_words: Vec<u32>,
    gear_seq: u32,
    /// The words of `ZONE_JOURNAL_WORDS` and `ZONE_DIALOGUE_WORDS`.
    journal: Vec<u32>,
    /// The words of `ZONE_BOOK_WORDS`.
    book: Vec<u32>,
    dialogue: Vec<u32>,
    /// The chat line of the last `zone_on_message` (`chat_len` bytes, 0: it was not chat).
    chat: Vec<u8>,
    chat_len: u32,
    info: Vec<u32>,
    transfer: Vec<u32>,
    /// Per slot: the generation drawn by the last `write_snapshot` plus 1 (0: not drawn).
    shown: Vec<u16>,
    /// Per slot: the `frame` that last drew it.
    seen: Vec<u32>,
    frame: u32,
    /// The slots drawn by the last `write_snapshot` (to hide the ones gone since), and the
    /// ones of this one.
    drawn: Vec<u16>,
    drawing: Vec<u16>,
    /// Auto-walk (`client.md` §9.6): the A* scratch (sized on the first request) and the zone's
    /// gates as `GATE_FLOATS` floats each.
    path: PathFinder,
    gates: Vec<f32>,
}

/// Floats per gate in `zone_gates_ptr`: x, z, radius, target zone x, target zone z, side, and 1 when the ground
/// from the asked point reaches it (0: across water or a wall).
const GATE_FLOATS: usize = 7;
const GATES_KEPT: usize = 16;

impl ZoneSim {
    pub fn client(&self) -> &ZoneClient {
        &self.client
    }

    pub fn snapshot(&self) -> &[u32] {
        &self.snap
    }

    pub fn layout(&self) -> SlotLayout {
        self.layout
    }

    /// The inbox, for native callers (JS writes it at `zone_inbox_ptr`).
    pub fn inbox_mut(&mut self) -> &mut [u8] {
        &mut self.inbox
    }

    pub fn statics(&self) -> &[u32] {
        &self.statics
    }

    fn copy_events(&mut self) {
        let origin = self.client.welcome().origin;
        let (ox, oz) = (origin.0 as f32, origin.1 as f32);
        let evs = self.client.events();
        let n = evs.len().min(ZONE_EVENTS_KEPT);
        let w = ZONE_EVENT_WORDS as usize;
        for (i, e) in evs[..n].iter().enumerate() {
            let (lx, lz) = e.local_pos();
            let at = i * w;
            self.zone_events[at] = u32::from(e.kind) | (u32::from(e.flags) << 8);
            self.zone_events[at + 1] = u32::from(e.actor) | (u32::from(e.other) << 16);
            self.zone_events[at + 2] = (ox + lx).to_bits();
            self.zone_events[at + 3] = (oz + lz).to_bits();
            self.zone_events[at + 4] = e.a.to_bits();
            self.zone_events[at + 5] = e.b.to_bits();
            self.zone_events[at + 6] = e.value;
            self.zone_events[at + 7] = self.client.event_tick(i);
        }
        self.zone_event_count = n as u32;
        self.client.clear_events();
    }

    fn copy_owner(&mut self) {
        let o = self.client.owner();
        let w = &mut self.owner;
        w[0] = o.tick;
        w[1] = o.hp.to_bits();
        w[2] = o.max_hp.to_bits();
        w[3] = o.resource.to_bits();
        w[4] = o.max_resource.to_bits();
        w[5] = o.barrier.to_bits();
        w[6] = o.gold;
        w[7] = o.xp;
        w[8] = u32::from(o.level);
        w[9] = u32::from(o.potions);
        w[10] = u32::from(o.potion_tier);
        w[11] = o.evade_ready_tick;
        w[12] = o.tonic_ready_tick;
        w[13] = u32::from(o.stat_points);
        w[14] = o.move_speed.to_bits();
        w[15] = o.radius.to_bits();
        for (i, (skill, ready)) in o.bar.iter().enumerate() {
            w[16 + i * 2] = u32::from(*skill);
            w[17 + i * 2] = *ready;
        }
        let p = &o.pvp;
        let w = &mut w[ZONE_OWNER_PVP as usize..];
        w[0] = u32::from(p.mode) | (u32::from(p.pending) << 8);
        w[1] = i32::from(p.points) as u32;
        w[2] = p.channel_end;
        w[3] = p.cooldown_end;
        w[4] = p.quiet_end;
        w[5] = u32::from(p.duel_with) | (u32::from(p.duel_phase) << 16);
        w[6] = p.duel_end;
        let e = &o.endgame;
        let w = &mut self.owner[ZONE_OWNER_ENDGAME as usize..];
        w[0] =
            u32::from(e.world_tier) | (u32::from(e.tier_open) << 8) | (u32::from(e.keystone) << 16);
        w[1] = u32::from(e.rift_level)
            | (u32::from(e.rift_state) << 8)
            | (u32::from(e.rift_percent) << 16);
        w[2] = e.rift_end;
        let p = &o.pets;
        let w = &mut self.owner[ZONE_OWNER_PETS as usize..];
        w[0] = u32::from(p.order) | (u32::from(p.slots) << 8) | (u32::from(p.formation) << 16);
        for (i, e) in p.entries.iter().enumerate().take(PET_ENTRIES) {
            w[1 + i * 3] = u32::from(e.id) | (u32::from(e.pet) << 16);
            w[2 + i * 3] = u32::from(e.hp) | (u32::from(e.bond) << 8);
            w[3 + i * 3] = e.ready;
        }
        let c = &p.companion;
        let w = &mut self.owner[ZONE_OWNER_COMPANION as usize..];
        w[0] = u32::from_le_bytes([c.flags, c.role, c.picks, c.free]);
        w[1] = u32::from_le_bytes([c.hp, c.weapon, c.relic, 0]);
        w[2] = c.ready;
        let slots = &mut self.owner[ZONE_OWNER_QUESTS as usize..];
        let (slots, _) = slots.as_chunks_mut::<{ ZONE_QUEST_WORDS as usize }>();
        for (w, q) in slots.iter_mut().zip(o.quests.iter()) {
            w[0] = u32::from(q.quest) | (u32::from(q.stage) << 16) | (u32::from(q.state) << 24);
            w[1] = u32::from(q.done);
            w[2] = u32::from(q.counters[0]) | (u32::from(q.counters[1]) << 16);
            w[3] = u32::from(q.counters[2]) | (u32::from(q.counters[3]) << 16);
        }
        let w = &mut self.owner[ZONE_OWNER_NEMESES as usize..];
        for (i, n) in o.endgame.nemeses.iter().enumerate() {
            w[i * 2] = u32::from(n.monster) | (u32::from(n.id) << 16);
            w[1 + i * 2] =
                u32::from(n.level) | (u32::from(n.first) << 8) | (u32::from(n.second) << 16);
        }
        let f = &o.endgame.flood;
        let w = &mut self.owner[ZONE_OWNER_FLOOD as usize..];
        w[0] = f.end;
        w[1] = u32::from(f.ink) | (u32::from(f.opened) << 16) | (u32::from(f.chests) << 24);
        for (out, &(x, z)) in w[2..].iter_mut().zip(&f.at) {
            *out = u32::from(x as u16) | (u32::from(z as u16) << 16);
        }
        let t = &o.tallies;
        let w = &mut self.owner[ZONE_OWNER_TALLY as usize..];
        w[0] = u32::from(t.mine_len) | (u32::from(t.on_me_len) << 8);
        for (out, e) in w[1..].iter_mut().zip(t.mine.iter().chain(&t.on_me)) {
            *out = u32::from(e.id)
                | (u32::from(e.count) << 16)
                | (u32::from(e.kinds) << 24)
                | (u32::from(e.fading) << 31);
        }
        let n = &o.openings;
        let w = &mut self.owner[ZONE_OWNER_OPENINGS as usize..];
        w[0] = u32::from(n.len) | (u32::from(n.loaded) << 8);
        for (out, &id) in w[1..].iter_mut().zip(&n.foes) {
            *out = u32::from(id);
        }
        let s = &o.switches;
        let w = &mut self.owner[ZONE_OWNER_SWITCHES as usize..];
        w[0] = u32::from(s.hot_casts)
            | (u32::from(s.count) << 8)
            | (u32::from(s.target) << 16)
            | (u32::from(s.element) << 24)
            | (u32::from(s.vent_element) << 28);
        w[1] = s.window_end;
        w[2] = s.ready_end;
        w[3] = u32::from(s.vent);
        self.owner[ZONE_OWNER_GOLDEN_HOUR as usize] = o.endgame.golden_hour_end;
    }

    /// Copies the achievements and the collection book when a message came.
    fn copy_book(&mut self) {
        let (book, seq) = self.client.book();
        let b = &book.log;
        let w = &mut self.book;
        if seq == w[0] {
            return;
        }
        w[0] = seq;
        for (pair, word) in (w[1..7].as_chunks_mut::<2>().0.iter_mut()).zip([
            b.achievements,
            b.uniques[0],
            b.uniques[1],
        ]) {
            *pair = [word as u32, (word >> 32) as u32];
        }
        w[7] = u32::from(b.pages) | (u32::from(b.boss_kills) << 16);
        w[8] = u32::from(b.duel_wins) | (u32::from(b.nemesis_kills) << 16);
        w[9] = u32::from(b.max_upgrade)
            | (u32::from(b.rift_best) << 8)
            | (u32::from(b.zones_visited) << 16);
        for (out, four) in (w[ZONE_BOOK_BONDS..].iter_mut()).zip(book.bonds.as_chunks::<4>().0) {
            *out = u32::from_le_bytes(*four);
        }
        for (out, pair) in (w[ZONE_BOOK_KILLS..].iter_mut()).zip(b.kills.as_chunks::<2>().0) {
            *out = u32::from(pair[0]) | (u32::from(pair[1]) << 16);
        }
    }

    /// Copies the journal when one came, and the dialogue view when it moved.
    fn copy_quests(&mut self) {
        let (journal, seq) = self.client.journal();
        if seq != self.journal[0] {
            self.journal[0] = seq;
            let put = |out: &mut [u32], bits: &QuestBits| {
                for (pair, word) in out.as_chunks_mut::<2>().0.iter_mut().zip(bits.words.iter()) {
                    pair[0] = *word as u32;
                    pair[1] = (*word >> 32) as u32;
                }
            };
            let (done, rest) = self.journal[1..].split_at_mut(2 * JOURNAL_WORDS);
            let (open, rest) = rest.split_at_mut(2 * JOURNAL_WORDS);
            put(done, &journal.done);
            put(open, &journal.open);
            let offers = journal.offers.as_slice();
            let taken = journal.taken.as_slice();
            rest[0] = offers.len() as u32;
            rest[1] = taken.len() as u32;
            let (held, bounties) = rest[2..].split_at_mut(BOARD_SLOTS * ZONE_BOUNTY_WORDS as usize);
            let (bounties, pages) = bounties.split_at_mut(QUEST_SLOTS * ZONE_BOUNTY_WORDS as usize);
            let (pages, tail) = pages.split_at_mut(2 * PAGE_WORDS);
            tail[0] = journal.ways as u32;
            tail[1] = (journal.ways >> 32) as u32;
            tail[2] = u32::from(journal.register_box)
                | (u32::from(journal.register_flags) << 16)
                | (u32::from(journal.register_mins_left) << 24);
            for (pair, word) in (pages.as_chunks_mut::<2>().0.iter_mut()).zip(&journal.pages.words)
            {
                pair[0] = *word as u32;
                pair[1] = (*word >> 32) as u32;
            }
            let row = |w: &mut [u32; ZONE_BOUNTY_WORDS as usize], r: &BountyRow| {
                w[0] = u32::from(r.slot) | (u32::from(r.quest) << 16);
                w[1] = u32::from(r.target) | (u32::from(r.need) << 16);
                w[2] = r.xp;
                w[3] = r.gold;
            };
            let words = held.as_chunks_mut::<{ ZONE_BOUNTY_WORDS as usize }>().0;
            for (w, r) in words.iter_mut().zip(offers) {
                row(w, r);
            }
            let words = bounties.as_chunks_mut::<{ ZONE_BOUNTY_WORDS as usize }>().0;
            for (w, r) in words.iter_mut().zip(taken) {
                row(w, r);
            }
        }
        if let Some(d) = self.client.take_dialogue() {
            self.dialogue[0] = self.dialogue[0].wrapping_add(1).max(1);
            self.dialogue[1] = u32::from(d.npc);
            self.dialogue[2] = d.node;
            self.dialogue[3] = d.choices;
        }
    }

    /// Copies the gear view when a message changed it (the web reads on `gear_words[0]`).
    fn copy_gear(&mut self) {
        let g = self.client.gear();
        if g.seq == self.gear_seq && g.touched == 0 {
            return;
        }
        self.gear_seq = g.seq;
        let w = &mut self.gear_words;
        w[0] = g.seq;
        for k in 0..4 {
            // Bits accumulate until the web clears them (`zone_gear_ack`).
            w[1 + k] |= (g.touched >> (32 * k)) as u32;
        }
        for (i, b) in g.items.iter().enumerate() {
            if g.touched >> i & 1 != 0 {
                self.gear_items[i * ITEM_BYTES..(i + 1) * ITEM_BYTES].copy_from_slice(b);
            }
        }
        let c = 5;
        w[c..c + COUNT_SLOTS].copy_from_slice(&g.counts);
        let p = &g.progress;
        let at = c + COUNT_SLOTS;
        for (k, a) in p.attrs.iter().enumerate() {
            w[at + k] = u32::from(*a);
        }
        w[at + 4] = u32::from(p.stat_points);
        w[at + 5] = u32::from(p.mastery_level);
        for (k, r) in p.ranks.iter().enumerate() {
            w[at + 6 + k] = u32::from(*r);
        }
        let at = at + 6 + GEAR_RANKS;
        w[at] = u32::from(p.bonus_points);
        for (k, r) in p.tree.iter().enumerate() {
            w[at + 1 + k] = u32::from(*r);
        }
        let at = at + 1 + GEAR_TREE;
        w[at..at + GEAR_SHEET].copy_from_slice(&p.sheet);
        let mut at = at + GEAR_SHEET;
        for lo in &p.loadouts {
            w[at] = u32::from(lo.saved);
            w[at + 1] = u32::from(lo.items);
            for (k, skill) in lo.bar.iter().enumerate() {
                w[at + 2 + k] = u32::from(*skill);
            }
            at += ZONE_LOADOUT_WORDS as usize;
        }
        w[at] = u32::from(p.meditation);
        w[at + 1] = p.meditation_s;
        w[at + 2] = p.meditation_cap_s;
        let at = at + 3;
        for (k, word) in p.codex.iter().enumerate() {
            w[at + 2 * k] = *word as u32;
            w[at + 2 * k + 1] = (*word >> 32) as u32;
        }
        let at = at + GEAR_CODEX_WORDS * 2;
        w[at] = u32::from(p.branches[0]);
        w[at + 1] = u32::from(p.branches[1]);
        let [x, y, z] = p.roster;
        w[at + 2] = u32::from_le_bytes([x, y, z, 0]);
        self.client.gear_mut().touched = 0;
    }

    fn act(&mut self, op: ActionOp) -> u32 {
        u32::from(self.client.send_action(op))
    }
}

#[wasm_bindgen]
impl ZoneSim {
    /// `content_hash` (in u32 halves) is the client's content bundle hash (`CONTENT_HASH`): the
    /// zone server must run the same.
    #[wasm_bindgen(constructor)]
    pub fn new(content_hash_lo: u32, content_hash_hi: u32) -> ZoneSim {
        let hash = u64::from(content_hash_lo) | (u64::from(content_hash_hi) << 32);
        let layout = zone_slot_layout();
        let mut snap = vec![0u32; (layout.slot_bytes / 4) as usize];
        snap[word!(FrameHeader, contract_version)] = RENDER_CONTRACT_VERSION;
        snap[word!(FrameHeader, fingerprint_lo)] = registry::fingerprint_lo();
        snap[word!(FrameHeader, fingerprint_hi)] = registry::fingerprint_hi();
        snap[word!(FrameHeader, tick_hz)] = 20;
        snap[word!(FrameHeader, instance_cap)] = layout.instance_cap;
        snap[word!(FrameHeader, pose_offset)] = layout.pose_offset;
        snap[word!(FrameHeader, meta_offset)] = layout.meta_offset;
        snap[word!(FrameHeader, stats_offset)] = layout.stats_offset;
        snap[word!(FrameHeader, slot_bytes)] = layout.slot_bytes;
        snap[word!(FrameHeader, zone_offset)] = layout.zone_offset;
        snap[word!(FrameHeader, static_version)] = 1;
        // Every slot's kind and tint from its wire id block (hazards are set per frame).
        let meta_at = (layout.meta_offset / 4) as usize;
        for (kind, start, count) in zone_ranges() {
            let z = KIND_OF.iter().position(|k| *k as u32 == kind).unwrap_or(0);
            for s in start..start + count {
                let at = meta_at + s as usize * META;
                snap[at + word!(Meta, kind)] = kind;
                snap[at + word!(Meta, tint)] = KIND_TINT[z];
            }
        }
        let mut statics = vec![0u32; (STATIC_BYTES / 4) as usize];
        write_ranges(&mut statics, 1, 0.0, &zone_ranges());
        ZoneSim {
            client: ZoneClient::new(hash),
            inbox: vec![0; ZONE_INBOX_BYTES as usize],
            input_words: vec![0; INPUT_STAGE as usize * CMD_WORDS],
            latched: InputFrame::default(),
            held_buttons: 0,
            pressed: 0,
            layout,
            snap,
            statics,
            events: vec![0; EVENT_CAP as usize * EVENT_WORDS],
            zone_events: vec![0; ZONE_EVENTS_KEPT * ZONE_EVENT_WORDS as usize],
            zone_event_count: 0,
            owner: vec![0; ZONE_OWNER_WORDS as usize],
            gear_items: vec![0; GEAR_SLOTS * ITEM_BYTES],
            gear_words: vec![0; ZONE_GEAR_WORDS as usize],
            gear_seq: 0,
            journal: vec![0; ZONE_JOURNAL_WORDS as usize],
            book: vec![0; ZONE_BOOK_WORDS as usize],
            dialogue: vec![0; ZONE_DIALOGUE_WORDS as usize],
            chat: vec![0; ZONE_CHAT_BYTES as usize],
            chat_len: 0,
            info: vec![0; ZONE_INFO_WORDS as usize],
            transfer: vec![0; ZONE_TRANSFER_WORDS as usize],
            shown: vec![0; N],
            seen: vec![0; N],
            frame: 0,
            drawn: Vec::with_capacity(N),
            drawing: Vec::with_capacity(N),
            path: PathFinder::new(),
            gates: vec![0.0; GATES_KEPT * GATE_FLOATS],
        }
    }

    /// The `Hello` fingerprint (wire layout, render contract, content hash), in u32 halves.
    pub fn zone_fingerprint_lo(&self) -> u32 {
        self.client.fingerprint() as u32
    }

    pub fn zone_fingerprint_hi(&self) -> u32 {
        (self.client.fingerprint() >> 32) as u32
    }

    pub fn zone_inbox_ptr(&self) -> u32 {
        ptr(&self.inbox)
    }

    pub fn zone_inbox_cap(&self) -> u32 {
        ZONE_INBOX_BYTES
    }

    /// The ticket bytes are in the inbox.
    pub fn zone_hello(&mut self, len: u32, now_ms: f64) {
        let n = len.min(ZONE_INBOX_BYTES) as usize;
        self.client.hello(&self.inbox[..n], us(now_ms));
    }

    /// The message bytes are in the inbox. Returns the state code (0 Idle, 1 AwaitWelcome,
    /// 3 Running, 4 Resyncing, 5 Closed); a decode error is handled by the client.
    pub fn zone_on_message(&mut self, len: u32, now_ms: f64) -> u32 {
        let n = len.min(ZONE_INBOX_BYTES) as usize;
        self.chat_len = 0;
        let msg = &self.inbox[..n];
        if self.client.on_message(msg, us(now_ms)).is_ok()
            && matches!(peek_tag(msg), Ok(MsgTag::Chat))
            && let Ok(c) = decode_control::<Chat<'_>>(msg)
        {
            self.chat_len = write_chat(&c, &mut self.chat) as u32;
        }
        self.client.state().code()
    }

    /// Runs the due local ticks with the latched input (own prediction, `Input` messages).
    /// Returns ticks run; the events received since the last call are in `zone_events_ptr`.
    pub fn zone_advance(&mut self, now_ms: f64) -> u32 {
        let sent = self.client.stats().input_tick;
        let ran = self.client.advance(us(now_ms), self.latched);
        if self.client.stats().input_tick != sent {
            self.latched.buttons = self.held_buttons;
            self.pressed = 0;
        }
        self.copy_events();
        self.copy_owner();
        self.copy_gear();
        self.copy_quests();
        self.copy_book();
        ran
    }

    /// A hidden page's step in place of `zone_advance` (mmo.md §9.5): the input clock moves on,
    /// one still `Input` and a `Ping` go out, no prediction and no events. The input held for the
    /// next tick is dropped, so nothing pressed before the page hid is sent after it. False when
    /// the zone is not running.
    pub fn zone_keepalive(&mut self, now_ms: f64) -> bool {
        self.latched = InputFrame {
            aim: self.latched.aim,
            ..InputFrame::default()
        };
        self.held_buttons = 0;
        self.pressed = 0;
        self.zone_event_count = 0;
        self.client.keepalive(us(now_ms))
    }

    pub fn zone_outbox_ptr(&self) -> u32 {
        ptr(self.client.outgoing())
    }

    pub fn zone_outbox_len(&self) -> u32 {
        self.client.outgoing().len() as u32
    }

    pub fn zone_outbox_clear(&mut self) {
        self.client.clear_outgoing();
    }

    pub fn zone_next_wakeup_ms(&self) -> f64 {
        self.client.next_wakeup_us() as f64 / 1000.0
    }

    /// `ZoneStats` (`#[repr(C)]`, every field 4 bytes).
    pub fn zone_stats_ptr(&self) -> u32 {
        self.client.stats() as *const _ as usize as u32
    }

    pub fn zone_state(&self) -> u32 {
        self.client.state().code()
    }

    pub fn zone_own_id(&self) -> u32 {
        u32::from(self.client.welcome().own_id)
    }

    pub fn zone_events_ptr(&self) -> u32 {
        ptr(&self.zone_events)
    }

    pub fn zone_event_count(&self) -> u32 {
        self.zone_event_count
    }

    pub fn zone_gear_items_ptr(&self) -> u32 {
        ptr(&self.gear_items)
    }

    pub fn zone_gear_words_ptr(&self) -> u32 {
        ptr(&self.gear_words)
    }

    /// The web read the touched bits: clears them.
    pub fn zone_gear_ack(&mut self) {
        self.gear_words[1..5].fill(0);
    }

    pub fn zone_owner_ptr(&self) -> u32 {
        ptr(&self.owner)
    }

    pub fn zone_journal_ptr(&self) -> u32 {
        ptr(&self.journal)
    }

    pub fn zone_book_ptr(&self) -> u32 {
        ptr(&self.book)
    }

    pub fn zone_dialogue_ptr(&self) -> u32 {
        ptr(&self.dialogue)
    }

    /// The chat line the last `zone_on_message` received: `zone_chat_len` bytes (0: none).
    pub fn zone_chat_ptr(&self) -> u32 {
        ptr(&self.chat)
    }

    pub fn zone_chat_len(&self) -> u32 {
        self.chat_len
    }

    /// Sends a chat line. The inbox holds the whisper target's 16-byte character id (zeros
    /// without `has_target`), then `len` bytes of UTF-8 text. `channel` is the `ChatChannel`
    /// number. `share` attaches the hero's position (`x`, `z`, whole metres; issue 305). False
    /// when it was not queued.
    pub fn zone_chat_send(
        &mut self,
        channel: u8,
        has_target: bool,
        len: u32,
        share: bool,
        x: i32,
        z: i32,
    ) -> bool {
        let Some(&channel) = CHAT_CHANNELS.get(usize::from(channel)) else {
            return false;
        };
        let end = 16 + len.min(ZONE_INBOX_BYTES - 16) as usize;
        let Ok(text) = core::str::from_utf8(&self.inbox[16..end]) else {
            return false;
        };
        let mut target = [0u8; 16];
        target.copy_from_slice(&self.inbox[..16]);
        self.client.send_chat(
            channel,
            has_target.then_some(target),
            text,
            share.then_some(ChatLoc { x, z }),
        )
    }

    pub fn zone_info_ptr(&self) -> u32 {
        ptr(&self.info)
    }

    /// Fills `zone_info_ptr` with the `EntityInfo` of wire id `id`; false when none is held.
    pub fn zone_info(&mut self, id: u32) -> bool {
        let Ok(id) = u16::try_from(id) else {
            return false;
        };
        let Some(e) = self.client.replica().info(id) else {
            return false;
        };
        let w = &mut self.info;
        w[0] = u32::from(e.def);
        w[1] = u32::from(e.level);
        w[2] = u32::from(e.rank);
        w[3] = u32::from(e.affix_mask);
        w[4] = e.look;
        w[5] = e.value;
        w[6] = u32::from(e.radius_q);
        let name = e.name();
        w[7] = name.len() as u32;
        for (i, c) in w[8..14].chunks_mut(1).enumerate() {
            let mut b = [0u8; 4];
            for (k, v) in b.iter_mut().enumerate() {
                *v = name.get(i * 4 + k).copied().unwrap_or(0);
            }
            c[0] = u32::from_le_bytes(b);
        }
        // Worn gear, two pieces a word; no piece (and no gear at all) reads 0xFFFF.
        let gear = e.gear.unwrap_or(BARE);
        for (i, out) in w[14..18].iter_mut().enumerate() {
            let piece = |k: usize| u32::from(gear.get(k).copied().unwrap_or(NO_PIECE));
            *out = piece(i * 2) | (piece(i * 2 + 1) << 16);
        }
        w[18] = e.upgrades;
        true
    }

    /// Auto-walk (`client.md` §9.6): an A* route over the zone's collision grid from `(fx, fz)` to
    /// `(tx, tz)`, world units. Returns the waypoint count (`x, z` pairs at `zone_path_ptr`), bit 31
    /// set when it ends at the goal; 0 before the zone's terrain is built. One search per call.
    pub fn zone_path(&mut self, fx: f32, fz: f32, tx: f32, tz: f32) -> u32 {
        let Some(terrain) = self.client.terrain() else {
            return 0;
        };
        self.path.find(terrain.collision(), fx, fz, tx, tz)
    }

    pub fn zone_path_ptr(&self) -> u32 {
        ptr(self.path.points())
    }

    /// Writes the zone's gates at `zone_gates_ptr` (`GATE_FLOATS` each) and returns how many. Each says
    /// whether a walker at `(fx, fz)` can reach it: a gate on ground cut off by water leads nowhere from
    /// there. One flood of the zone per call (once per zone a walk crosses, not per frame).
    pub fn zone_gates(&mut self, fx: f32, fz: f32) -> u32 {
        let Some(terrain) = self.client.terrain() else {
            return 0;
        };
        let grid = terrain.collision();
        let flooded = self.path.flood(grid, fx, fz);
        let mut n = 0;
        for (g, out) in terrain
            .gates()
            .iter()
            .zip(self.gates.as_chunks_mut::<GATE_FLOATS>().0)
        {
            out[0] = g.x;
            out[1] = g.z;
            out[2] = g.radius;
            out[3] = g.target_zx as f32;
            out[4] = g.target_zz as f32;
            out[5] = f32::from(g.side as u8);
            // A start off the ground (no flood) knows nothing: every gate counts as reachable.
            out[6] = if !flooded || self.path.reached(grid, g.x, g.z) {
                1.0
            } else {
                0.0
            };
            n += 1;
        }
        n
    }

    /// After [`Self::zone_gates`]: whether its ground also leads to `(x, z)`. A later `zone_path` forgets it.
    pub fn zone_reached(&self, x: f32, z: f32) -> bool {
        self.client
            .terrain()
            .is_some_and(|t| self.path.reached(t.collision(), x, z))
    }

    pub fn zone_gates_ptr(&self) -> u32 {
        ptr(&self.gates)
    }

    pub fn zone_transfer_ptr(&self) -> u32 {
        ptr(&self.transfer)
    }

    /// After a close with code 2 (`ZoneTransfer`, §7.2): fills `zone_transfer_ptr`; false when
    /// no transfer came. The page trades the token at `/v1/mmo/transfer`.
    pub fn zone_transfer(&mut self) -> bool {
        let Some(t) = self.client.transfer() else {
            return false;
        };
        let w = &mut self.transfer;
        w[0] = u32::from(t.kind);
        w[1] = u32::from(t.zone_len.min(32));
        for (i, c) in t.token.as_chunks::<4>().0.iter().enumerate() {
            w[2 + i] = u32::from_le_bytes(*c);
        }
        for (i, c) in t.zone.as_chunks::<4>().0.iter().enumerate() {
            w[10 + i] = u32::from_le_bytes(*c);
        }
        true
    }

    // ---- Actions (`mmo.md` §9.1). Each returns its `seq` (0 when not running). ----

    /// Bar slot `slot` at monster `target` (`0xFFFF` = none) and/or a world point (`has_point`).
    pub fn zone_cast(
        &mut self,
        slot: u8,
        target: u32,
        generation: u8,
        has_point: bool,
        x: f32,
        z: f32,
    ) -> u32 {
        let target = u16::try_from(target)
            .ok()
            .filter(|t| *t != u16::MAX)
            .map(|t| (t, generation));
        let point = has_point.then_some((x, z));
        self.act(ActionOp::Cast {
            slot,
            target,
            point,
        })
    }

    /// Rolls on the first tick the hero may (`ZoneClient::send_action`), so it has no `seq` yet: 0.
    pub fn zone_evade(&mut self, dir_x: f32, dir_z: f32) -> u32 {
        self.act(ActionOp::Evade {
            dir_x,
            dir_z,
            tick: 0,
        })
    }

    pub fn zone_potion(&mut self, tonic: u8) -> u32 {
        self.act(ActionOp::Potion { tonic })
    }

    /// `drop` is the drop's `EntityInfo.value`.
    pub fn zone_pick_up(&mut self, drop: u32) -> u32 {
        self.act(ActionOp::PickUp { drop })
    }

    /// `entity` `0xFFFF` clears the target.
    pub fn zone_target(&mut self, entity: u32, generation: u8, pursue: bool) -> u32 {
        let entity = u16::try_from(entity).unwrap_or(u16::MAX);
        self.act(ActionOp::Target {
            entity,
            generation,
            pursue,
        })
    }

    pub fn zone_stop(&mut self) -> u32 {
        self.act(ActionOp::Stop)
    }

    pub fn zone_move_to(&mut self, x: f32, z: f32) -> u32 {
        self.act(ActionOp::MoveTo { x, z })
    }

    pub fn zone_interact(&mut self, entity: u32) -> u32 {
        let entity = u16::try_from(entity).unwrap_or(u16::MAX);
        self.act(ActionOp::Interact { entity })
    }

    /// Picks choice `choice` of node `node` of the open dialogue (`mmo.md` §12.2).
    pub fn zone_choose(&mut self, node: u8, choice: u8) -> u32 {
        self.act(ActionOp::Choose { node, choice })
    }

    pub fn zone_close_dialogue(&mut self) -> u32 {
        self.act(ActionOp::CloseDialogue)
    }

    /// Uses an object of kind `object` (`ObjectKind` index) where the hero stands; `element` a
    /// puzzle element or `0xFF`.
    pub fn zone_use_object(&mut self, object: u8, element: u8) -> u32 {
        self.act(ActionOp::UseObject { object, element })
    }

    /// A quest step: 0 accept, 1 abandon, 2 turn in (`pick` chooses a `choose` reward). Unknown
    /// ops return `u32::MAX` (nothing sent).
    pub fn zone_quest(&mut self, op: u8, quest: u32, pick: u8) -> u32 {
        let Ok(quest) = u16::try_from(quest) else {
            return u32::MAX;
        };
        let action = match op {
            0 => ActionOp::QuestAccept { quest },
            1 => ActionOp::QuestAbandon { quest },
            2 => ActionOp::QuestTurnIn { quest, pick },
            _ => return u32::MAX,
        };
        self.act(action)
    }

    /// Takes offer `slot` of the bounty board the hero stands at.
    pub fn zone_board_take(&mut self, slot: u8) -> u32 {
        self.act(ActionOp::BoardTake { slot })
    }

    pub fn zone_respawn(&mut self) -> u32 {
        self.act(ActionOp::Respawn)
    }

    pub fn zone_emote(&mut self, id: u8) -> u32 {
        self.act(ActionOp::Emote { id })
    }

    /// A trade step (P20): `op` 0 open (`value` the other avatar's wire id), 1 offer and
    /// 2 withdraw (`value` a bag slot), 3 gold (`value` the amount), 4 lock, 5 unlock, 6 confirm,
    /// 7 cancel. Unknown ops return `u32::MAX` (nothing sent).
    pub fn zone_trade(&mut self, op: u8, value: u32) -> u32 {
        let v16 = u16::try_from(value).unwrap_or(u16::MAX);
        let t = match op {
            0 => TradeAction::Open { with: v16 },
            1 => TradeAction::Offer { bag: v16 },
            2 => TradeAction::Withdraw { bag: v16 },
            3 => TradeAction::Gold { amount: value },
            4 => TradeAction::Lock,
            5 => TradeAction::Unlock,
            6 => TradeAction::Confirm,
            7 => TradeAction::Cancel,
            _ => return u32::MAX,
        };
        self.act(ActionOp::Trade(t))
    }

    /// A market step at clerk `npc` (wire id) (P21): `op` 0 list (`a` bag slot), 1 buy and
    /// 2 cancel (`id0..id3` the listing's uuid bytes as four little-endian words). `price` is
    /// the asking price (list) or the price seen (buy). Unknown ops return `u32::MAX`.
    #[allow(clippy::too_many_arguments)]
    pub fn zone_market(
        &mut self,
        op: u8,
        npc: u32,
        a: u32,
        price: u32,
        id0: u32,
        id1: u32,
        id2: u32,
        id3: u32,
    ) -> u32 {
        let npc = u16::try_from(npc).unwrap_or(u16::MAX);
        let listing = uuid_words(id0, id1, id2, id3);
        let m = match op {
            0 => MarketAction::List {
                npc,
                bag: u16::try_from(a).unwrap_or(u16::MAX),
                price,
            },
            1 => MarketAction::Buy {
                npc,
                listing,
                price,
            },
            2 => MarketAction::Cancel { npc, listing },
            _ => return u32::MAX,
        };
        self.act(ActionOp::Market(m))
    }

    /// Takes the mail with uuid bytes `id0..id3` (four little-endian words) at the mailbox NPC
    /// `npc` (wire id) (P21).
    pub fn zone_mail_take(&mut self, npc: u32, id0: u32, id1: u32, id2: u32, id3: u32) -> u32 {
        let npc = u16::try_from(npc).unwrap_or(u16::MAX);
        self.act(ActionOp::MailTake {
            npc,
            mail: uuid_words(id0, id1, id2, id3),
        })
    }

    /// An inventory step (P29): 0 equip (`a` bag, `b` slot or `0xFF` for the default), 1 unequip
    /// (`a` slot, `b` bag or `0xFFFF` for the first free), 2 move (`a` from, `b` to), 3 sort,
    /// 4 junk mark (`a` bag, `b` 1 on), 5 discard (`a` bag); the story companion: 6 role (`a`),
    /// 7 learn tree node (`a`), 8 reset the tree, 9 give it the bag item `a`, 10 take back its
    /// gear slot `a`. Unknown ops return `u32::MAX`.
    pub fn zone_inventory(&mut self, op: u8, a: u32, b: u32) -> u32 {
        let (a8, a16) = (
            u8::try_from(a).unwrap_or(u8::MAX),
            u16::try_from(a).unwrap_or(u16::MAX),
        );
        let (b8, b16) = (
            u8::try_from(b).unwrap_or(u8::MAX),
            u16::try_from(b).unwrap_or(u16::MAX),
        );
        let i = match op {
            0 => InvAction::Equip {
                bag: a16,
                slot: (b8 != u8::MAX).then_some(b8),
            },
            1 => InvAction::Unequip {
                slot: a8,
                to: (b16 != u16::MAX).then_some(b16),
            },
            2 => InvAction::Move { from: a16, to: b16 },
            3 => InvAction::Sort,
            4 => InvAction::Junk {
                bag: a16,
                junk: b != 0,
            },
            5 => InvAction::Discard { bag: a16 },
            6 => InvAction::CompanionRole { role: a8 },
            7 => InvAction::CompanionLearn { node: a8 },
            8 => InvAction::CompanionReset,
            9 => InvAction::CompanionEquip { bag: a16 },
            10 => InvAction::CompanionUnequip { slot: a8 },
            _ => return u32::MAX,
        };
        self.act(ActionOp::Inventory(i))
    }

    /// A vendor step at NPC `npc` (wire id) (P29): 0 buy (`a` stock slot), 1 sell (`a` bag),
    /// 2 sell junk, 3 sell materials, 4 buy back (`a` slot), 5 repair (`a` equip slot),
    /// 6 repair all, 7 salvage (`a` bag), 8 refill, 9 brew tonic, 10 gamble (`a` base slot),
    /// 11 tonic (`a` boon). Unknown ops return `u32::MAX`.
    pub fn zone_vendor(&mut self, npc: u32, op: u8, a: u32) -> u32 {
        let npc = u16::try_from(npc).unwrap_or(u16::MAX);
        let (a8, a16) = (
            u8::try_from(a).unwrap_or(u8::MAX),
            u16::try_from(a).unwrap_or(u16::MAX),
        );
        let v = match op {
            0 => VendorAction::Buy { item: a8 },
            1 => VendorAction::Sell { bag: a16 },
            2 => VendorAction::SellJunk,
            3 => VendorAction::SellMaterials,
            4 => VendorAction::BuyBack { item: a8 },
            5 => VendorAction::Repair { slot: a8 },
            6 => VendorAction::RepairAll,
            7 => VendorAction::Salvage { bag: a16 },
            8 => VendorAction::Refill,
            9 => VendorAction::BrewTonic,
            10 => VendorAction::Gamble { slot: a8 },
            11 => VendorAction::Tonic { boon: a8 },
            _ => return u32::MAX,
        };
        self.act(ActionOp::Vendor { npc, op: v })
    }

    /// A crafting step at the smith NPC `npc` (wire id) (P29): 0 salvage (`a` bag), 1 craft
    /// (`a` recipe, `b` aspect or `0xFFFF`), 2 imprint (`a` bag, `b` aspect), 3 reroll (`a` bag,
    /// `b` affix), 4 upgrade (`a` bag, `b` 1 uses a ward), 5 add socket (`a` bag), 6 socket gem
    /// (`a` bag, `b` socket, `c` gem), 7 unsocket (`a` bag, `b` socket), 8 combine gems (`a` gem).
    /// Unknown ops return `u32::MAX`.
    pub fn zone_craft(&mut self, npc: u32, op: u8, a: u32, b: u32, c: u32) -> u32 {
        let npc = u16::try_from(npc).unwrap_or(u16::MAX);
        let (a16, b16, c16) = (
            u16::try_from(a).unwrap_or(u16::MAX),
            u16::try_from(b).unwrap_or(u16::MAX),
            u16::try_from(c).unwrap_or(u16::MAX),
        );
        let b8 = u8::try_from(b).unwrap_or(u8::MAX);
        let k = match op {
            0 => CraftAction::Salvage { npc, bag: a16 },
            1 => CraftAction::Craft {
                npc,
                recipe: a16,
                aspect: (b16 != u16::MAX).then_some(b16),
            },
            2 => CraftAction::Imprint {
                npc,
                bag: a16,
                aspect: b16,
            },
            3 => CraftAction::Reroll {
                npc,
                bag: a16,
                affix: b8,
            },
            4 => CraftAction::Upgrade {
                npc,
                bag: a16,
                use_ward: b != 0,
            },
            5 => CraftAction::AddSocket { npc, bag: a16 },
            6 => CraftAction::SocketGem {
                npc,
                bag: a16,
                socket: b8,
                gem: c16,
            },
            7 => CraftAction::UnsocketGem {
                npc,
                bag: a16,
                socket: b8,
            },
            8 => CraftAction::CombineGem { npc, gem: a16 },
            _ => return u32::MAX,
        };
        self.act(ActionOp::Craft(k))
    }

    /// Opens the stock of the vendor NPC `npc` (wire id) in the gear stream; `0xFFFF` closes it.
    pub fn zone_shop(&mut self, npc: u32) -> u32 {
        self.act(ActionOp::Shop {
            npc: u16::try_from(npc).unwrap_or(u16::MAX),
        })
    }

    /// A progression step (P17), `ProgressOp` order: 0 learn skill (`a` tree node), 1 spend stat
    /// (`a` attribute, `b` points), 2 set bar (`a` slot, `b` skill index or `0xFFFF` to clear),
    /// 3 spend mastery (`a` node), 4 refund skill (`a` sage wire id, `b` tree node), 5..=7 respec
    /// skills, stats, mastery (`a` sage wire id), 8 save and 9 switch loadout (`a` slot),
    /// 10 meditate (`a` 1 on, 0 off), 11 choose branches (`a` sage wire id or `0xFFFF`, `b` main
    /// row | second row << 16, `0xFFFF` for no second), 12 set the Sketch button's roster (`a`
    /// three `PET_KEYS` rows, a byte each, 0xFF none). Unknown ops return `u32::MAX` (nothing sent).
    pub fn zone_progress(&mut self, op: u8, a: u32, b: u32) -> u32 {
        let (a8, a16) = (
            u8::try_from(a).unwrap_or(u8::MAX),
            u16::try_from(a).unwrap_or(u16::MAX),
        );
        let (b8, b16) = (
            u8::try_from(b).unwrap_or(u8::MAX),
            u16::try_from(b).unwrap_or(u16::MAX),
        );
        let p = match op {
            0 => ProgressAction::LearnSkill { node: a8 },
            1 => ProgressAction::SpendStat {
                attr: a8,
                points: b16,
            },
            2 => ProgressAction::SetBar {
                slot: a8,
                skill: (b16 != u16::MAX).then_some(b16),
            },
            3 => ProgressAction::SpendMastery { node: a16 },
            4 => ProgressAction::RefundSkill { npc: a16, node: b8 },
            5 => ProgressAction::RespecSkills { npc: a16 },
            6 => ProgressAction::RespecStats { npc: a16 },
            7 => ProgressAction::RespecMastery { npc: a16 },
            8 => ProgressAction::SaveLoadout { slot: a8 },
            9 => ProgressAction::SwitchLoadout { slot: a8 },
            10 => ProgressAction::Meditate { on: a != 0 },
            11 => {
                let second = (b >> 16) as u16;
                ProgressAction::ChooseBranch {
                    npc: a16,
                    main: b as u16,
                    second: (second != u16::MAX).then_some(second),
                }
            }
            12 => {
                let [x, y, z, _] = a.to_le_bytes();
                ProgressAction::SetRoster { roster: [x, y, z] }
            }
            _ => return u32::MAX,
        };
        self.act(ActionOp::Progress(p))
    }

    /// Travel to the attuned waystone of zone `ow:<zx>:<zz>` (P12): free at once from a
    /// waystone in reach, else after a channel for a gold fare (`Recall` events). The server
    /// answers with a `ZoneTransfer` (a move inside the room for the own zone), or a
    /// `TransferRefused` event.
    pub fn zone_travel(&mut self, zx: i32, zz: i32) -> u32 {
        let (Ok(zx), Ok(zz)) = (i8::try_from(zx), i8::try_from(zz)) else {
            return u32::MAX;
        };
        self.act(ActionOp::Travel { zx, zz })
    }

    /// A PvP step (P27): 0 PK mode (`a` the `PkMode` index), 1 duel invite, 2 accept and 3
    /// decline a duel, 4 vendetta (`a` the avatar's wire id). Unknown ops return `u32::MAX`.
    pub fn zone_pvp(&mut self, op: u8, a: u32) -> u32 {
        let id = u16::try_from(a).unwrap_or(u16::MAX);
        let p = match op {
            0 => PvpAction::Mode {
                mode: u8::try_from(a).unwrap_or(u8::MAX),
            },
            1 => PvpAction::Duel { target: id },
            2 | 3 => PvpAction::DuelAnswer {
                from: id,
                accept: op == 2,
            },
            4 => PvpAction::Vendetta { target: id },
            _ => return u32::MAX,
        };
        self.act(ActionOp::Pvp(p))
    }

    /// An endgame step (P24, P25) in a town: 0 move to world tier `a`, 1 open a rift (`a` 0
    /// with a rift key, 1 with the keystone, 2 the weekly rift). Unknown ops return `u32::MAX` (nothing sent).
    pub fn zone_endgame(&mut self, op: u8, a: u32) -> u32 {
        let byte = u8::try_from(a).unwrap_or(u8::MAX);
        let action = match op {
            0 => ActionOp::WorldTier { tier: byte },
            1 => ActionOp::OpenRift { how: byte },
            // Ink chest `a & 0xff`, for slot `a >> 8` (§14.11).
            2 => ActionOp::InkChest {
                chest: a as u8,
                slot: (a >> 8) as u8,
            },
            _ => return u32::MAX,
        };
        self.act(action)
    }

    /// An order to the own companions: 0 attack the target, 1 guard, 2 heel. Unknown orders
    /// return `u32::MAX` (nothing sent).
    pub fn zone_pet(&mut self, order: u8) -> u32 {
        if order > 2 {
            return u32::MAX;
        }
        self.act(ActionOp::Pet { order })
    }

    /// The chat typing flag (§11.1): 1 typing, 0 stopped. The room rate-limits and times it out.
    pub fn zone_typing(&mut self, on: u8) -> u32 {
        self.act(ActionOp::Typing { on: on != 0 })
    }

    // ---- The `Sim` surface the engine's SimRunner uses ----

    pub fn input_ptr(&self) -> u32 {
        ptr(&self.input_words)
    }

    pub fn input_cap(&self) -> u32 {
        INPUT_STAGE
    }

    /// Latches the newest `Input` command of the `n` staged ones (buttons OR-ed until a tick
    /// carried them).
    pub fn push_inputs(&mut self, n: u32) {
        let n = n.min(INPUT_STAGE) as usize;
        for c in self.input_words[..n * CMD_WORDS].as_chunks::<CMD_WORDS>().0 {
            let cmd = Command {
                head: c[0],
                buttons: c[1],
                move_xy: c[2],
                aim: c[3],
            };
            if cmd.kind() == Some(CommandKind::Input) {
                let f = InputFrame::from_command(&cmd);
                self.held_buttons = f.buttons;
                self.pressed |= f.buttons;
                self.latched = InputFrame {
                    buttons: self.pressed,
                    ..f
                };
            }
        }
    }

    /// No-op: zone ticks run in `zone_advance`.
    pub fn step(&mut self) {}

    /// Packs the replica at the render tick, the own avatar at its prediction. Cull rect in the
    /// contract's ground plane (x, y = -z). Nothing before the first `ZoneDelta`.
    pub fn write_snapshot(&mut self, cam_x: f32, cam_y: f32, half_w: f32, half_h: f32, flags: u32) {
        let cull = CullRect {
            cx: cam_x,
            cy: cam_y,
            half_w,
            half_h,
        };
        let own = self.client.welcome().own_id;
        let tick_hz = self.client.stats().tick_hz.max(1);
        let tick = self.client.stats().input_tick;
        self.client.sample();
        let l = self.layout;
        let (pose_at, meta_at, zone_at) = (
            (l.pose_offset / 4) as usize,
            (l.meta_offset / 4) as usize,
            (l.zone_offset / 4) as usize,
        );
        let mf = word!(Meta, flags);
        self.frame = self.frame.wrapping_add(1).max(1);
        let frame = self.frame;
        self.drawing.clear();
        let client = &self.client;
        let terrain = client.terrain();
        let views = client.replica().views();
        let mut visible = 0u32;
        for v in views {
            let slot = usize::from(v.id);
            if slot >= N {
                continue;
            }
            let (x, y) = (v.x, -v.z);
            let h = terrain.map_or(0.0, |t| t.height_at(v.x, v.z));
            let p = pose_at + slot * POSE;
            self.snap[p] = x.to_bits();
            self.snap[p + 1] = y.to_bits();
            self.snap[p + 2] = h.to_bits();
            self.snap[p + 3] = rot_of(v.yaw).to_bits();
            let m = meta_at + slot * META;
            let zk = usize::from(v.kind).min(KIND_OF.len() - 1);
            if v.id >= HAZARD_BASE && v.id < PET_BASE {
                self.snap[m + word!(Meta, kind)] = KIND_OF[zk] as u32;
                self.snap[m + word!(Meta, tint)] = KIND_TINT[zk];
            } else if v.id == own {
                self.snap[m + word!(Meta, tint)] = OWN_TINT;
            } else if v.kind == ZKind::Avatar as u8 {
                self.snap[m + word!(Meta, tint)] = KIND_TINT[0];
            }
            self.snap[m + word!(Meta, anim)] = u32::from(v.action);
            self.seen[slot] = frame;
            let spawned = self.shown[slot] != u16::from(v.generation) + 1;
            self.shown[slot] = u16::from(v.generation) + 1;
            let on = cull.contains(x, y);
            visible += u32::from(on);
            let tp = if spawned { meta_flags::TELEPORT } else { 0 };
            let vis = if on { meta_flags::VISIBLE } else { 0 };
            self.snap[m + mf] = vis | tp | (u32::from(v.generation) << meta_flags::GEN_SHIFT);
            let z = zone_at + slot * ZMETA;
            let (archetype, look) = client.replica().info(v.id).map_or((0, 0), |i| {
                (
                    u32::from(i.def) | (u32::from(i.level) << 16) | (u32::from(i.rank) << 24),
                    i.look,
                )
            });
            self.snap[z + word!(ZoneMeta, archetype)] = archetype;
            self.snap[z + word!(ZoneMeta, look)] = look;
            self.snap[z + word!(ZoneMeta, action)] = u32::from(v.action)
                | (((v.action_t * 255.0) as u32).min(255) << 8)
                | (u32::from(v.status) << 16);
            self.snap[z + word!(ZoneMeta, state)] =
                ((v.hp * 255.0) as u32).min(255) | (u32::from(v.flags) << 16);
            self.drawing.push(v.id);
        }
        // Slots drawn last time and gone now: hidden, and a later reuse is a teleport.
        for &id in &self.drawn {
            let slot = usize::from(id);
            if self.seen[slot] != frame {
                self.snap[meta_at + slot * META + mf] = 0;
                self.shown[slot] = 0;
            }
        }
        core::mem::swap(&mut self.drawn, &mut self.drawing);
        let s = &mut self.snap;
        s[word!(FrameHeader, tick)] = tick;
        s[word!(FrameHeader, sim_time)] = (tick as f32 / tick_hz as f32).to_bits();
        s[word!(FrameHeader, tick_hz)] = tick_hz;
        s[word!(FrameHeader, visible_count)] = visible;
        s[word!(FrameHeader, flags)] = flags;
        let st = (l.stats_offset / 4) as usize;
        s[st + word!(StatsHead, entity_total)] = views.len() as u32;
    }

    pub fn snapshot_ptr(&self) -> u32 {
        ptr(&self.snap)
    }

    pub fn snapshot_len(&self) -> u32 {
        (self.snap.len() * 4) as u32
    }

    pub fn static_ptr(&self) -> u32 {
        ptr(&self.statics)
    }

    pub fn static_len(&self) -> u32 {
        STATIC_BYTES
    }

    pub fn static_version(&self) -> u32 {
        1
    }

    pub fn events_ptr(&self) -> u32 {
        ptr(&self.events)
    }

    pub fn event_count(&self) -> u32 {
        0
    }

    /// The local (input) tick.
    pub fn tick(&self) -> u32 {
        self.client.stats().input_tick
    }

    /// No world state hash on the client: the zone is not lockstep.
    pub fn state_hash_lo(&self) -> u32 {
        0
    }

    pub fn state_hash_hi(&self) -> u32 {
        0
    }
}

/// Sixteen uuid bytes from four little-endian words (the order the client splits them).
fn uuid_words(a: u32, b: u32, c: u32, d: u32) -> [u8; 16] {
    let mut out = [0; 16];
    for (i, w) in [a, b, c, d].iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
    }
    out
}
