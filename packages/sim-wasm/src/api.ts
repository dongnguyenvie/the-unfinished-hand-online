// The part of wasm-bindgen's output the engine uses. Hand-written so `pnpm check` type-checks on a
// fresh clone without a wasm build; `parity.ts` (gates:web, after build:wasm) checks it against pkg/.

export const ZONE_CHUNK_SIZE = 32;
export const ZONE_CHUNK_CELLS = 8;
export const ZONE_CHUNK_HEIGHT_FLOATS = ZONE_CHUNK_SIZE * ZONE_CHUNK_SIZE * 4;
export const ZONE_CHUNK_RGBA_BYTES = ZONE_CHUNK_SIZE * ZONE_CHUNK_SIZE * 4;
export const ZONE_CHUNK_PROPS_FLOATS = ZONE_CHUNK_CELLS * ZONE_CHUNK_CELLS * 4;
export const ZONE_CHUNK_PROPS_BYTES = ZONE_CHUNK_CELLS * ZONE_CHUNK_CELLS * 4;
export const ZONE_CHUNK_BIOME_BYTES = ZONE_CHUNK_SIZE * ZONE_CHUNK_SIZE;
export const ZONE_PROP_STRIDE = 8;
export const ZONE_MAX_CHUNK_PROPS = 128;

export type DungeonThemeName = 'crypt' | 'cave';

/** Words per `ZoneSim.zone_events_ptr` entry: `[kind | flags << 8, actor | other << 16, x (f32),
 * z (f32), a (f32), b (f32), value, tick]`. */
export const ZONE_EVENT_WORDS = 8;
/** Quest slots of a log and the words of each in `zone_owner_ptr` (from `ZONE_OWNER.QUESTS`): `quest |
 *  stage << 16 | state << 24` (quest 0xFFFF: free; state 1: ready to hand in), the done bits,
 *  `counter 0 | counter 1 << 16`, `counter 2 | counter 3 << 16`. */
export const QUEST_SLOTS = 25;
export const ZONE_QUEST_WORDS = 4;
/** Words of `zone_owner_ptr`: 16 vitals (see `ZONE_OWNER`), `(skill, ready tick)` per bar slot, the
 *  PK state (see `ZONE_OWNER.PK_*`), the endgame state (`ZONE_OWNER.TIERS`, `RIFT*`), the
 *  companions (`ZONE_OWNER.PETS`, three words per roster entry), the quest slots, then the
 *  nemeses (`ZONE_OWNER.NEMESES`, two words each), then the ink flood (`ZONE_OWNER.FLOOD*`),
 *  then the tally (`ZONE_OWNER.TALLY`), then the openings (`ZONE_OWNER.OPENINGS`), then the resource switches
 *  (`ZONE_OWNER.SWITCHES`), then golden hour (`ZONE_OWNER.GOLDEN_HOUR_END_TICK`). */
export const ZONE_OWNER_WORDS =
  16 + 2 * 6 + 7 + 3 + 1 + 3 * 3 + 3 + QUEST_SLOTS * ZONE_QUEST_WORDS + 2 * 3 + 2 + 6 + 1 + 10 + 1 + 8 + 4 + 1;
/** Open foes the owner is told of at most (`openings::SEEN`, mmo.md §15.16). */
export const OPENINGS_SEEN = 8;
/** Entries of the tally (mmo.md §15.14): what we wrote on foes, then what others wrote on us. */
export const TALLY_SLOTS = 6;
export const TALLIES_ON = 4;
/** Ink chests a flood places at most (`INK_CHESTS_MAX`, mmo.md §14.11). */
export const INK_CHEST_SLOTS = 6;
/** Nemeses a character can have at once (mmo.md §14.10). */
export const NEMESIS_SLOTS = 3;
/** `u32` words of one quest set of the journal (bit `n`: quest id `n`). */
export const JOURNAL_SET_WORDS = 128;
/** Offers of one bounty board. */
export const BOARD_SLOTS = 4;
/** Words of one bounty row: `slot | quest << 16`, `target | need << 16`, xp, gold. */
export const ZONE_BOUNTY_WORDS = 4;
/** `u32` words of the torn pages found (bit `notebook * NOTEBOOK_PAGES + page`, issue #195). */
export const JOURNAL_PAGE_WORDS = 8;
/** Pages a notebook may have at most (`NOTEBOOK_PAGES_MAX`): the stride of `JOURNAL_PAGE_WORDS`. */
export const NOTEBOOK_PAGES = 8;
/** Words of the attuned zones (bit `zoneBit`: its waystone, issue #239). */
export const JOURNAL_WAYS_WORDS = 2;
/** Words of The Register state (`box | present << 16 | minsLeft << 24`). */
export const JOURNAL_REGISTER_WORDS = 1;
/** Where each part of `zone_book_ptr` starts (mmo.md §12.8): seq (0: none yet), the achievements reached (2 words) and
 *  the uniques taken (4 words) by row, `pages | bosses << 16`, `duels | nemeses << 16`, `upgrade | rift << 8 | zones
 *  << 16`, a byte of bond level per `pets.json` row (2 words), the kills per `monsters.json` row, two in a word. */
export const ZONE_BOOK = {
  SEQ: 0,
  ACHIEVEMENTS: 1,
  UNIQUES: 3,
  PAGES_BOSSES: 7,
  DUELS_NEMESES: 8,
  UPGRADE_RIFT_ZONES: 9,
  BONDS: 10,
  KILLS: 12,
} as const;
export const ZONE_BOOK_WORDS = ZONE_BOOK.KILLS + 64;
/** Words of `zone_journal_ptr`: seq (0: none yet), the done quests, those open to take, the number
 *  of board offers and of bounties held, then `BOARD_SLOTS` offer rows and `QUEST_SLOTS` held rows,
 *  then the torn pages found (`JOURNAL_PAGE_WORDS`), the attuned zones (`JOURNAL_WAYS_WORDS`),
 *  and The Register (`JOURNAL_REGISTER_WORDS`). */
export const ZONE_JOURNAL_WORDS =
  1 +
  2 * JOURNAL_SET_WORDS +
  2 +
  (BOARD_SLOTS + QUEST_SLOTS) * ZONE_BOUNTY_WORDS +
  JOURNAL_PAGE_WORDS +
  JOURNAL_WAYS_WORDS +
  JOURNAL_REGISTER_WORDS;
/** Words of `zone_dialogue_ptr`: seq (0: none yet), the NPC's wire id (0xFFFF: none), `dialogue id
 *  << 8 | node` (0xFFFFFFFF: closed), the allowed choices (a bit each). */
export const ZONE_DIALOGUE_WORDS = 4;
/** `zone_gear_items_ptr`: `GEAR_SLOTS` item blocks of `GEAR_ITEM_BYTES` (slots: bag 0..33, worn
 *  33..43, buy-back 43..55, open stock 64..80, own trade offer 80..88, the trade partner's 88..96). */
export const GEAR_SLOTS = 96;
export const GEAR_ITEM_BYTES = 96;
export const GEAR_COUNTS = 128;
export const GEAR_RANKS = 128;
export const GEAR_TREE = 128;
export const GEAR_SHEET = 25;
/** Saved loadouts, and the words of one: saved, items, a skill (0xFFFF: empty) per bar slot. */
export const GEAR_LOADOUTS = 2;
/** Words of the aspect codex (the Commonplace Book): 8 u64 sent as 16 u32 (low, high); bit `i`
 *  is aspect `i`. */
export const GEAR_CODEX_WORDS = 16;
export const ZONE_LOADOUT_WORDS = 8;
/** Words of `zone_gear_words_ptr`: seq, four words of touched slot bits, `GEAR_COUNTS` counts
 *  (materials 64, then gems 64), four attributes, stat points, mastery level, `GEAR_RANKS` ranks,
 *  bonus skill points, `GEAR_TREE` skill tree ranks, `GEAR_SHEET` sheet numbers (f32 bits),
 *  `GEAR_LOADOUTS` loadouts, then meditation (flags: 1 allowed, 2 sitting; seconds today; cap), then the codex,
 *  then the main and the second branch (rows, 0xFF none), then the Sketch button's roster (`PET_KEYS`
 *  rows, a byte each, 0xFF none). */
export const ZONE_GEAR_WORDS =
  5 +
  GEAR_COUNTS +
  6 +
  GEAR_RANKS +
  1 +
  GEAR_TREE +
  GEAR_SHEET +
  GEAR_LOADOUTS * ZONE_LOADOUT_WORDS +
  3 +
  GEAR_CODEX_WORDS +
  2 +
  1;
/** Bytes of `zone_chat_ptr`: `channel u8 · from character 16 · from_len u8 · tag_len u8 ·
 *  text_len u16 LE`, then the three UTF-8 strings. */
export const ZONE_CHAT_HEAD = 21;
/** Word index of each `zone_owner_ptr` field (`f` = f32 bits). */
export const ZONE_OWNER = {
  TICK: 0,
  HP_F: 1,
  MAX_HP_F: 2,
  RESOURCE_F: 3,
  MAX_RESOURCE_F: 4,
  BARRIER_F: 5,
  GOLD: 6,
  XP: 7,
  LEVEL: 8,
  POTIONS: 9,
  POTION_TIER: 10,
  EVADE_READY_TICK: 11,
  TONIC_READY_TICK: 12,
  STAT_POINTS: 13,
  MOVE_SPEED_F: 14,
  RADIUS_F: 15,
  BAR: 16,
  /** `mode | pending mode << 8` (255: no switch on its channel). */
  PK_MODE: 28,
  /** PK points, as an i32. */
  PK_POINTS: 29,
  /** The `PK_*_END` words are the tick a timer ends on, 0 when it is not running. */
  PK_CHANNEL_END: 30,
  PK_COOLDOWN_END: 31,
  PK_QUIET_END: 32,
  /** `other duellist's wire id | phase << 16` (phase 0 none, 1 invited them, 2 countdown, 3 fight). */
  PK_DUEL: 33,
  PK_DUEL_END: 34,
  /** `world tier | highest open tier << 8 | keystone level << 16`. */
  TIERS: 35,
  /** `rift level | rift state << 8 | rift percent << 16`; level 255: not a rift. State: 1 waiting,
   *  2 running, 3 guardian, 4 cleared in time, 5 cleared late. */
  RIFT: 36,
  /** The tick the rift's time limit ends on, or (once cleared) the tick the rift closes on. */
  RIFT_END_TICK: 37,
  /** Tamer companions: `order (0 attack, 1 guard, 2 heel) | stance << 2 | slots open << 8`. */
  PETS: 38,
  /** Per roster entry `i` (0..3) at `PET + i * 3`: `[wire id | pet row << 16, hp 0..255 | bond << 8,
   *  ready tick]`; wire id and pet row 0xffff for none; ready tick 0 while it is out. */
  PET: 39,
  /** The story companion (mmo.md §13.10): `[flags (1 unlocked, 2 stepped back) | role << 8 | picks << 16 |
   *  free points << 24, hp 0..255 | weapon % << 8 | relic % << 16, ready tick]`. */
  COMPANION: 48,
  /** The first quest slot (`ZONE_QUEST_WORDS` each, `QUEST_SLOTS` of them). */
  QUESTS: 51,
  /** Per nemesis `i` (0..3) at `NEMESES + i * 2`: `[monster row | wire id << 16, level | first name
   *  << 8 | second name << 16]`; monster row 0xffff for none, wire id 0xffff while it is away. */
  NEMESES: 151,
  /** The ink flood of this zone: the tick it ends on, 0 without one. */
  FLOOD_END_TICK: 157,
  /** `own ink drops | opened chest bits << 16 | chests << 24`. */
  FLOOD_INK: 158,
  /** Per chest `i` at `FLOOD_CHEST + i`: `x | z << 16`, signed half metres. */
  FLOOD_CHEST: 159,
  /** The tally: how many entries are ours, and `<< 8` how many are on us. Our entry `i` is at `TALLY +
   *  1 + i`, one on us at `TALLY + 1 + TALLY_SLOTS + i`: `wire id | count << 16 | kind bits << 24 |
   *  fading << 31`; the id is the foe's, or the writer's of an entry on us. */
  TALLY: 165,
  /** The openings: `foes | loaded shot << 8`, then at `OPENINGS + 1 + i` the wire id of a foe whose
   *  opening we could take now. */
  OPENINGS: 176,
  /** The resource switches (mmo.md §15.14): `hot casts | count << 8 | target << 16 | beat element << 24 |
   *  vent element << 28` (an element is its number and 1, 0 none; hot casts is 0 without an Overheat that holds,
   *  else the casts burned in it and 1), then the tick the count is lost, the tick the Freeze may fall again,
   *  and the vented points that wait for a cast of another element. */
  SWITCHES: 185,
  /** Golden hour (mmo.md §14.12): the tick it ends on, 0 outside golden hour. */
  GOLDEN_HOUR_END_TICK: 189,
} as const;
/** Words of `zone_info_ptr`: `[def, level, rank, affix_mask, look, value, radius_q, name_len]`, the
 * UTF-8 name (24 bytes), then an avatar's worn gear, two piece words a word (`0xFFFF` none), then the upgrade
 * level of each drawn piece, 4 bits a piece (`GearUpgrades`). */
export const ZONE_INFO_WORDS = 8 + 6 + 4 + 1;
/** Words of `zone_transfer_ptr`: `[kind, zone_len]`, the 32 token bytes (ASCII hex), then the zone
 * key bytes (32, `zone_len` used). */
export const ZONE_TRANSFER_WORDS = 2 + 8 + 8;
/** Auto-walk (`client.md` §9.6): most waypoints of `zone_path`, and its flag for a route that ends at the goal. */
export const ZONE_PATH_MAX_POINTS = 256;
export const ZONE_PATH_REACHED = 0x80000000;
/**
 * Floats per gate of `zone_gates_ptr`: `[x, z, radius, target zone x, target zone z, side, reached]` (`reached` 1 when
 * the ground from the asked point leads to it), and the most kept.
 */
export const ZONE_GATE_FLOATS = 7;
export const ZONE_GATES_KEPT = 16;

/** The frame surface of the wasm `ZoneSim`. Pointers are byte addresses into `memory().buffer`. */
export interface SimHandle {
  input_ptr(): number;
  input_cap(): number;
  push_inputs(n: number): void;
  step(): void;
  write_snapshot(camX: number, camY: number, halfW: number, halfH: number, flags: number): void;
  snapshot_ptr(): number;
  snapshot_len(): number;
  static_ptr(): number;
  static_len(): number;
  static_version(): number;
  events_ptr(): number;
  event_count(): number;
  tick(): number;
  state_hash_lo(): number;
  state_hash_hi(): number;
  free(): void;
}

/** Raw `ZoneChunks` wasm handle (`mmo.md` §5.3, §9.4). */
export interface ZoneChunksHandle {
  zone_chunk(cx: number, cz: number): number;
  zone_open_site(i: number, j: number): void;
  zone_open_find(i: number, j: number): void;
  zone_open_hoard(): void;
  height_at(x: number, z: number): number;
  zone_exit_x(): number;
  zone_exit_z(): number;
  height_ptr(): number;
  color_ptr(): number;
  mat_ptr(): number;
  props_a_ptr(): number;
  props_b_ptr(): number;
  biome_ptr(): number;
  props_ptr(): number;
  prop_count(): number;
  min_h(): number;
  max_h(): number;
  chunk_hash_lo(): number;
  chunk_hash_hi(): number;
  free(): void;
}

/**
 * Reusable output buffers for `zoneChunk(cx, cz, out)`, laid out identically to `WorldTextures` in
 * `@repo/renderer-three/pencil` so the renderer can upload them without repackaging.
 */
export interface ZoneChunkOut {
  cx: number;
  cz: number;
  minH: number;
  maxH: number;
  propCount: number;
  height: Float32Array;
  color: Uint8Array;
  mat: Uint8Array;
  propsA: Float32Array;
  propsB: Uint8Array;
  biome: Uint8Array;
  props: Float32Array;
}

/** The MMO zone client (`ZoneSim`, `mmo.md` §9.4): the `Sim` surface (a zone frame) plus the
 * `zone_*` calls. Actions return their `seq` (0 when not running). */
export interface ZoneSimHandle extends SimHandle {
  zone_fingerprint_lo(): number;
  zone_fingerprint_hi(): number;
  zone_inbox_ptr(): number;
  zone_inbox_cap(): number;
  zone_hello(len: number, nowMs: number): void;
  zone_on_message(len: number, nowMs: number): number;
  zone_advance(nowMs: number): number;
  /** A hidden page's step in place of `zone_advance` (mmo.md §9.5): a still `Input` and a `Ping`. */
  zone_keepalive(nowMs: number): boolean;
  zone_outbox_ptr(): number;
  zone_outbox_len(): number;
  zone_outbox_clear(): void;
  zone_next_wakeup_ms(): number;
  zone_stats_ptr(): number;
  zone_state(): number;
  /** The chat line the last `zone_on_message` received (`zone_chat_len` bytes, 0: none). */
  zone_chat_ptr(): number;
  zone_chat_len(): number;
  /** The inbox holds 16 bytes of whisper target id, then `len` bytes of UTF-8 text. `share` attaches the
   *  position (`x`, `z`, whole metres; issue 305). */
  zone_chat_send(channel: number, hasTarget: boolean, len: number, share: boolean, x: number, z: number): boolean;
  /** PK step (P27): 0 mode, 1 duel invite, 2 accept, 3 decline, 4 vendetta; see `ZoneSim::zone_pvp`. */
  zone_pvp(op: number, a: number): number;
  zone_own_id(): number;
  zone_events_ptr(): number;
  zone_event_count(): number;
  zone_owner_ptr(): number;
  zone_journal_ptr(): number;
  zone_book_ptr(): number;
  zone_dialogue_ptr(): number;
  /** Picks choice `choice` of node `node` of the open dialogue. */
  zone_choose(node: number, choice: number): number;
  zone_close_dialogue(): number;
  /** Uses an object (`ObjectKind` index) where the hero stands; `element` a puzzle element or 0xFF. */
  zone_use_object(object: number, element: number): number;
  /** Quest step: 0 accept, 1 abandon, 2 turn in (`pick` a `choose` reward). */
  zone_quest(op: number, quest: number, pick: number): number;
  /** Takes offer `slot` of the bounty board the hero stands at. */
  zone_board_take(slot: number): number;
  zone_gear_items_ptr(): number;
  zone_gear_words_ptr(): number;
  /** The web read the touched bits. */
  zone_gear_ack(): void;
  /** Inventory step (P29); see `ZoneSim::zone_inventory`. */
  zone_inventory(op: number, a: number, b: number): number;
  /** Vendor step (P29); see `ZoneSim::zone_vendor`. */
  zone_vendor(npc: number, op: number, a: number): number;
  /** Crafting step (P29); see `ZoneSim::zone_craft`. */
  zone_craft(npc: number, op: number, a: number, b: number, c: number): number;
  /** Opens (or, with 0xFFFF, closes) the vendor stock in the gear stream. */
  zone_shop(npc: number): number;
  /** Market step (P21); see `ZoneSim::zone_market`. */
  zone_market(
    op: number,
    npc: number,
    a: number,
    price: number,
    id0: number,
    id1: number,
    id2: number,
    id3: number,
  ): number;
  zone_mail_take(npc: number, id0: number, id1: number, id2: number, id3: number): number;
  zone_info_ptr(): number;
  zone_info(id: number): boolean;
  /** An A* route over the zone's collision grid: the waypoint count (`x, z` f32 pairs at `zone_path_ptr`), bit 31
   *  (`ZONE_PATH_REACHED`) set when it ends at the goal. */
  zone_path(fx: number, fz: number, tx: number, tz: number): number;
  zone_path_ptr(): number;
  /** Writes the zone's gates at `zone_gates_ptr` (`ZONE_GATE_FLOATS` each), reach from `(fx, fz)`; returns how many. */
  zone_gates(fx: number, fz: number): number;
  zone_gates_ptr(): number;
  /** After `zone_gates`: whether the ground it flooded also leads to (x, z). */
  zone_reached(x: number, z: number): boolean;
  zone_transfer_ptr(): number;
  /** After a close with code 2: fills `zone_transfer_ptr` (`ZONE_TRANSFER_WORDS`); false when none came. */
  zone_transfer(): boolean;
  zone_cast(slot: number, target: number, generation: number, hasPoint: boolean, x: number, z: number): number;
  /** Rolls on the first tick the hero may, within a short buffer; it has no `seq` yet: always 0. */
  zone_evade(dirX: number, dirZ: number): number;
  zone_potion(tonic: number): number;
  zone_pick_up(drop: number): number;
  zone_target(entity: number, generation: number, pursue: boolean): number;
  zone_stop(): number;
  zone_move_to(x: number, z: number): number;
  zone_interact(entity: number): number;
  zone_respawn(): number;
  zone_emote(id: number): number;
  /** Trade step (P20): op 0 open (value = other avatar wire id) … 7 cancel; see `ZoneSim::zone_trade`. */
  zone_trade(op: number, value: number): number;
  /** Progression step (P17), `ProgressOp` order; see `ZoneSim::zone_progress`. */
  zone_progress(op: number, a: number, b: number): number;
  /** Waystone travel (P12) to zone `ow:<zx>:<zz>`: free from a waystone, else a gold fare after a channel (`Recall`
   *  events); ends in a transfer, a move inside the zone or a `TransferRefused` event. */
  zone_travel(zx: number, zz: number): number;
  /** Endgame step (P24, P25); see `ZoneSim::zone_endgame`. */
  zone_endgame(op: number, a: number): number;
  /** Companion order (tamer): 0 attack, 1 guard, 2 heel; see `ZoneSim::zone_pet`. */
  zone_pet(order: number): number;
  /** The chat typing flag: 1 typing, 0 stopped; see `ZoneSim::zone_typing`. */
  zone_typing(on: number): number;
}

/** Typed wrapper over `ZoneChunksHandle` that copies wasm buffers into caller-owned `ZoneChunkOut`. */
export interface ZoneChunkGenerator {
  readonly raw: ZoneChunksHandle;
  zoneChunk(cx: number, cz: number, out: ZoneChunkOut): void;
  openSite(i: number, j: number): void;
  openFind(i: number, j: number): void;
  openHoard(): void;
  heightAt(x: number, z: number): number;
  /** A dungeon's way out (the entrance room's centre), or `null` on the overworld. */
  exit(): { x: number; z: number } | null;
  chunkHashLo(): number;
  chunkHashHi(): number;
  free(): void;
}

export interface SimWasmModule {
  /** The zone client; `contentHash` is `CONTENT_HASH` (16 hex digits) of `@repo/contract`. */
  createZoneSim(contentHash: string): ZoneSimHandle;
  /** Overworld chunk generator (`mmo.md` §5.3). `seed` is signed 32-bit (e.g. `20261123`). */
  createZoneChunks(seed: number): ZoneChunkGenerator;
  /** Dungeon chunk generator (`crypt` or `cave`). */
  createDungeonChunks(seed: number, theme: DungeonThemeName): ZoneChunkGenerator;
  memory(): WebAssembly.Memory;
  contractVersion(): number;
  fingerprintLo(): number;
  fingerprintHi(): number;
}

/** The raw wasm-bindgen module (`pkg/sim.js`) as `index.ts` uses it. */
export interface SimWasmRaw {
  default(input?: {
    module_or_path: string | URL | Request | Response | BufferSource | WebAssembly.Module;
  }): Promise<unknown>;
  ZoneSim: new (contentHashLo: number, contentHashHi: number) => ZoneSimHandle;
  ZoneChunks: {
    new (seed: number): ZoneChunksHandle;
    new_dungeon(seed: number, theme: number): ZoneChunksHandle;
  };
  wasm_memory(): unknown;
  contract_version(): number;
  contract_fingerprint_lo(): number;
  contract_fingerprint_hi(): number;
}
