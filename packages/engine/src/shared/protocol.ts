// Worker messages (§8.4), discriminated on `t`. M2 implements the tier-A subset; the tier-B messages
// are typed now so the worker and host switch on one union.
import type { NetConfig, NetFaultOp, NetInfo, ZoneChatLine } from '../net/net-types';
import type { SabLayout } from './sab-layout';

export interface ContractInfo {
  version: number;
  lo: number;
  hi: number;
}

export type ZoneAction =
  | { kind: 'cast'; slot: number; target: number; generation: number; hasPoint: boolean; x: number; z: number }
  | { kind: 'evade'; dirX: number; dirZ: number }
  | { kind: 'potion'; tonic: number }
  | { kind: 'pickUp'; drop: number }
  | { kind: 'target'; entity: number; generation: number; pursue: boolean }
  | { kind: 'stop' }
  | { kind: 'moveTo'; x: number; z: number }
  | { kind: 'interact'; entity: number }
  | { kind: 'respawn' }
  /** Quests (§12): a dialogue choice, closing it, using an object (`ObjectKind` index, puzzle
   *  element or 0xFF), and a quest step (0 accept, 1 abandon, 2 turn in with reward `pick`). */
  | { kind: 'choose'; node: number; choice: number }
  | { kind: 'closeDialogue' }
  | { kind: 'useObject'; object: number; element: number }
  | { kind: 'quest'; op: number; quest: number; pick: number }
  | { kind: 'boardTake'; slot: number }
  /** Waystone travel (§7.1) to the attuned waystone of zone `ow:<zx>:<zz>`, `ZoneSim::zone_travel`. */
  | { kind: 'travel'; zx: number; zz: number }
  | { kind: 'emote'; id: number }
  /** PK step (§15): 0 mode (`a` the mode), 1 duel invite, 2 accept, 3 decline, 4 vendetta
   *  (`a` the other avatar's wire id). */
  | { kind: 'pvp'; op: number; a: number }
  /** Direct trade step (P20), `ZoneSim::zone_trade`: 0 open (`value` the other avatar's wire id), 1 offer and
   *  2 withdraw (`value` a bag slot), 3 gold (`value` the amount), 4 lock, 5 unlock, 6 confirm, 7 cancel. */
  | { kind: 'trade'; op: number; value: number }
  /** A chat line (§11.1). `channel` is the `ChatChannel` number; `target` is the whisper
   *  target's character id. `loc` shares the hero's position in whole metres (issue 305): the
   *  node writes the location token, and `text` may then be empty. */
  | { kind: 'chat'; channel: number; target: string | null; text: string; loc?: { x: number; z: number } | null }
  | { kind: 'info'; id: number }
  /** Inventory (P29): 0 equip, 1 unequip, 2 move, 3 sort, 4 junk, 5 discard (`ZoneSim::zone_inventory`). */
  | { kind: 'inventory'; op: number; a: number; b: number }
  /** Vendor at `npc` (wire id) (P29), `ZoneSim::zone_vendor`. */
  | { kind: 'vendor'; npc: number; op: number; a: number }
  /** Crafting at `npc` (P29), `ZoneSim::zone_craft`. */
  | { kind: 'craft'; npc: number; op: number; a: number; b: number; c: number }
  /** Opens the vendor stock in the gear stream (0xFFFF closes). */
  | { kind: 'shop'; npc: number }
  /** Progression (P17), `ZoneSim::zone_progress`. */
  | { kind: 'progress'; op: number; a: number; b: number }
  /** Endgame (P24, P25), `ZoneSim::zone_endgame`: 2 ink chest (`a` chest | slot << 8, mmo.md §14.11),
   *  0 world tier `a`, 1 open a rift (`a` 0 key,
   *  1 keystone). */
  | { kind: 'endgame'; op: number; a: number }
  /** An order to the own companions (tamer), `ZoneSim::zone_pet`: 0 attack, 1 guard, 2 heel. */
  | { kind: 'pet'; order: number }
  /** The chat typing flag (`ZoneSim::zone_typing`): the room shows a bubble over the avatar until it ends. */
  | { kind: 'typing'; on: boolean }
  /** Market (P21): `id` is the listing's uuid as four LE words. */
  | { kind: 'market'; op: number; npc: number; a: number; price: number; id: readonly [number, number, number, number] }
  | { kind: 'mailTake'; npc: number; id: readonly [number, number, number, number] }
  /** Auto-walk (client spec §9.6): an A* route over the zone's collision grid, answered by `onPath` with `id`. */
  | { kind: 'path'; id: number; fx: number; fz: number; tx: number; tz: number }
  /** The zone's gates, and which of them and of `(tx, tz)` the ground from `(fx, fz)` reaches; `onGates` answers with `id`. */
  | { kind: 'gates'; id: number; fx: number; fz: number; tx: number; tz: number };

export type ToWorker =
  | {
      t: 'init';
      tier: 'A' | 'B';
      tickHz: 20 | 30 | 60;
      net: NetConfig;
    }
  | { t: 'visibility'; hidden: boolean }
  /** A new socket and ticket for the same `ZoneSim` (session resume). */
  | { t: 'net-reconnect'; url: string; ticket: Uint8Array }
  /** Debug kit only: a faked network fault (`net/net-fault.ts`). */
  | { t: 'net-fault'; op: NetFaultOp; ms: number }
  | { t: 'zone-action'; action: ZoneAction }
  | { t: 'input'; words: Uint32Array; count: number; cam: Float32Array }
  | { t: 'return'; buf: ArrayBuffer }
  | { t: 'stop' };

export type FromWorker =
  | {
      t: 'ready';
      timeOrigin: number;
      sab: SharedArrayBuffer | null;
      layout: SabLayout;
      staticBuf: ArrayBuffer | null;
      contract: ContractInfo;
      slotBytes: number;
    }
  | { t: 'frame'; buf: ArrayBuffer; tick: number; eventCount: number }
  | { t: 'epoch'; epochMs: number; epochTick: number }
  | { t: 'net'; info: NetInfo }
  | { t: 'zone-owner'; words: Uint32Array }
  | { t: 'zone-gear'; words: Uint32Array; items: Uint8Array }
  | { t: 'zone-journal'; words: Uint32Array }
  | { t: 'zone-book'; words: Uint32Array }
  | { t: 'zone-dialogue'; npc: number; node: number; choices: number }
  | { t: 'zone-events'; words: Uint32Array; count: number }
  | { t: 'zone-info'; id: number; words: Uint32Array }
  | { t: 'zone-chat'; line: ZoneChatLine }
  | { t: 'zone-path'; id: number; points: Float32Array; count: number; reached: boolean }
  | { t: 'zone-gates'; id: number; gates: Float32Array; count: number; goal: boolean }
  | { t: 'fatal'; message: string; stack: string };
