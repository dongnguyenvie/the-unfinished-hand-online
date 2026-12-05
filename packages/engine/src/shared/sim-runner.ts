// One tick of the worker pipeline over the wasm `ZoneSim` (client spec §8.4, mmo.md §9.4). Used by the
// worker (A/B) and the inline host (D).
import { C, Event, content } from '@repo/contract';
import {
  ZONE_EVENT_WORDS,
  ZONE_INFO_WORDS,
  ZONE_OWNER_WORDS,
  ZONE_GEAR_WORDS,
  ZONE_BOOK_WORDS,
  ZONE_JOURNAL_WORDS,
  ZONE_DIALOGUE_WORDS,
  ZONE_GATE_FLOATS,
  ZONE_PATH_REACHED,
  GEAR_SLOTS,
  GEAR_ITEM_BYTES,
  loadSimWasm,
  type SimWasmModule,
  type ZoneSimHandle,
} from '@repo/sim-wasm';

import { NetClient, zonePort } from '../net/net-client';
import type { NetConfig, NetFaultOp, NetListener, ZoneChatLine } from '../net/net-types';
import type { ZoneAction } from './protocol';

export interface ZoneCallbacks {
  onOwner?: (words: Uint32Array) => void;
  /** The bag, gear and progress changed: `words` (`ZONE_GEAR_WORDS`) and the item blocks, both copies. */
  onGear?: (words: Uint32Array, items: Uint8Array) => void;
  /** The quests done and open to take changed: `ZONE_JOURNAL_WORDS`, a copy. */
  onJournal?: (words: Uint32Array) => void;
  /** The achievements and the collection book changed: `ZONE_BOOK_WORDS`, a copy. */
  onBook?: (words: Uint32Array) => void;
  /** The dialogue the server holds open changed (`node` 0xFFFFFFFF: closed). */
  onDialogue?: (npc: number, node: number, choices: number) => void;
  onEvents?: (words: Uint32Array, count: number) => void;
  onInfo?: (id: number, words: Uint32Array) => void;
  onChat?: (line: ZoneChatLine) => void;
  /** A `path` action's route: `count` waypoints as `x, z` pairs (a copy), `reached` when it ends at the goal. */
  onPath?: (id: number, points: Float32Array, count: number, reached: boolean) => void;
  /** The zone's gates, `ZONE_GATE_FLOATS` each (a copy). */
  onGates?: (id: number, gates: Float32Array, count: number, goal: boolean) => void;
}

export interface SimConfig {
  tickHz: 20 | 30 | 60;
  /** The zone room the `ZoneSim` connects to (`mmo.md` §9.4). */
  net: NetConfig;
}

export class SimRunner {
  readonly slotBytes: number;
  readonly staticBytes: number;
  readonly module: SimWasmModule;
  private readonly sim: ZoneSimHandle;
  private readonly memory: WebAssembly.Memory;
  private buffer: ArrayBuffer | SharedArrayBuffer | null = null;
  private input!: Uint32Array;
  private snap!: Uint8Array;
  private events!: Uint32Array;
  private statics!: Uint8Array;
  private readonly net: NetClient;
  private zoneOwner!: Uint32Array;
  private zoneEvents!: Uint32Array;
  private zoneInfo!: Uint32Array;
  private zoneGear!: Uint32Array;
  private zoneGearItems!: Uint8Array;
  private zoneJournal!: Uint32Array;
  private zoneBook!: Uint32Array;
  private bookSeq = 0;
  private zoneDialogue!: Uint32Array;
  private journalSeq = 0;
  private dialogueSeq = 0;
  private gearSeq = -1;
  private readonly prevOwner = new Uint32Array(ZONE_OWNER_WORDS);
  private hasOwner = false;
  private readonly zoneEventScratch = new Uint32Array(64 * ZONE_EVENT_WORDS);
  private readonly zoneInfoScratch = new Uint32Array(ZONE_INFO_WORDS);
  private readonly zoneCb: ZoneCallbacks | undefined;

  private constructor(module: SimWasmModule, sim: ZoneSimHandle, net: NetClient, zoneCb?: ZoneCallbacks) {
    this.module = module;
    this.sim = sim;
    this.net = net;
    this.zoneCb = zoneCb;
    this.memory = module.memory();
    this.slotBytes = sim.snapshot_len();
    this.staticBytes = sim.static_len();
    this.refreshViews();
  }

  /** `onNet` receives the connection state and stats. */
  static async create(cfg: SimConfig, onNet?: NetListener, zoneCb?: ZoneCallbacks): Promise<SimRunner> {
    const module = await loadSimWasm();
    const sim = module.createZoneSim(content.CONTENT_HASH);
    const onChat = zoneCb?.onChat;
    const net = new NetClient(zonePort(sim), module.memory(), {
      ...cfg.net,
      onInfo: onNet ?? ((): void => {}),
      ...(onChat && { onChat }),
    });
    const runner = new SimRunner(module, sim, net, zoneCb);
    if (import.meta.env.VITE_DEBUG_TOOLS === '1') (await import('../net/net-fault')).installNetFaults();
    net.connect();
    return runner;
  }

  /** Rebuilds the views when wasm memory grew (the buffer object changes identity). */
  private refreshViews(): void {
    const buf = this.memory.buffer;
    if (buf === this.buffer) return;
    this.buffer = buf;
    const s = this.sim;
    this.input = new Uint32Array(buf, s.input_ptr(), s.input_cap() * 4);
    this.snap = new Uint8Array(buf, s.snapshot_ptr(), this.slotBytes);
    this.events = new Uint32Array(buf, s.events_ptr(), C.EVENT_CAP * Event.WORDS);
    this.statics = new Uint8Array(buf, s.static_ptr(), this.staticBytes);
    this.zoneOwner = new Uint32Array(buf, s.zone_owner_ptr(), ZONE_OWNER_WORDS);
    this.zoneGear = new Uint32Array(buf, s.zone_gear_words_ptr(), ZONE_GEAR_WORDS);
    this.zoneGearItems = new Uint8Array(buf, s.zone_gear_items_ptr(), GEAR_SLOTS * GEAR_ITEM_BYTES);
    this.zoneEvents = new Uint32Array(buf, s.zone_events_ptr(), 64 * ZONE_EVENT_WORDS);
    this.zoneJournal = new Uint32Array(buf, s.zone_journal_ptr(), ZONE_JOURNAL_WORDS);
    this.zoneBook = new Uint32Array(buf, s.zone_book_ptr(), ZONE_BOOK_WORDS);
    this.zoneDialogue = new Uint32Array(buf, s.zone_dialogue_ptr(), ZONE_DIALOGUE_WORDS);
    this.zoneInfo = new Uint32Array(buf, s.zone_info_ptr(), ZONE_INFO_WORDS);
  }

  inputView(): Uint32Array {
    this.refreshViews();
    return this.input;
  }

  inputCap(): number {
    return this.sim.input_cap();
  }

  snapshotBytes(): Uint8Array {
    this.refreshViews();
    return this.snap;
  }

  eventsView(): Uint32Array {
    this.refreshViews();
    return this.events;
  }

  eventCount(): number {
    return this.sim.event_count();
  }

  staticBytesView(): Uint8Array {
    this.refreshViews();
    return this.statics;
  }

  staticVersion(): number {
    return this.sim.static_version();
  }

  /** push_inputs(n); step(); and when `snapshot`, write_snapshot(cam, flags). Returns the tick. */
  tick(nInputs: number, cam: Float32Array, flags: number, snapshot: boolean): number {
    const s = this.sim;
    if (nInputs > 0) s.push_inputs(nInputs);
    // The session runs its own due ticks (prediction); the returned tick may jump, and TickLoop
    // re-epochs on a jump.
    this.net.advance(performance.now());
    this.emitZone();
    if (snapshot) s.write_snapshot(cam[0] as number, cam[1] as number, cam[2] as number, cam[3] as number, flags);
    return s.tick();
  }

  private emitZone(): void {
    const z = this.sim;
    const cb = this.zoneCb;
    if (!cb) return;
    this.refreshViews();
    if (cb.onOwner) {
      let changed = !this.hasOwner;
      const o = this.zoneOwner;
      const p = this.prevOwner;
      for (let i = 0; i < ZONE_OWNER_WORDS; i++) {
        if (o[i] !== p[i]) {
          p[i] = o[i] as number;
          changed = true;
        }
      }
      if (changed) {
        this.hasOwner = true;
        cb.onOwner(p);
      }
    }
    if (cb.onGear) {
      const g = this.zoneGear;
      // Changed when a message was applied (seq) or slot bits wait for the web. Copies are made
      // only then: a change is a player's action, not a frame.
      if (g[0] !== this.gearSeq || (g[1]! | g[2]! | g[3]! | g[4]!) !== 0) {
        this.gearSeq = g[0] as number;
        const words = g.slice();
        const items = this.zoneGearItems.slice();
        z.zone_gear_ack();
        cb.onGear(words, items);
      }
    }
    // The journal and the dialogue before the events: a quest event then finds the state it speaks of.
    const j = this.zoneJournal;
    if (cb.onJournal && j[0] !== this.journalSeq) {
      this.journalSeq = j[0] as number;
      cb.onJournal(j.slice());
    }
    const b = this.zoneBook;
    if (cb.onBook && b[0] !== this.bookSeq) {
      this.bookSeq = b[0] as number;
      cb.onBook(b.slice());
    }
    const d = this.zoneDialogue;
    if (cb.onDialogue && d[0] !== this.dialogueSeq) {
      this.dialogueSeq = d[0] as number;
      cb.onDialogue(d[1] as number, d[2] as number, d[3] as number);
    }
    const n = z.zone_event_count();
    if (n > 0 && cb.onEvents) {
      const words = n * ZONE_EVENT_WORDS;
      const src = this.zoneEvents;
      const dst = this.zoneEventScratch;
      for (let i = 0; i < words; i++) dst[i] = src[i] as number;
      cb.onEvents(dst, n);
    }
  }

  dispatchZoneAction(a: ZoneAction): void {
    const z = this.sim;
    switch (a.kind) {
      case 'cast':
        z.zone_cast(a.slot, a.target, a.generation, a.hasPoint, a.x, a.z);
        break;
      case 'evade':
        z.zone_evade(a.dirX, a.dirZ);
        break;
      case 'potion':
        z.zone_potion(a.tonic);
        break;
      case 'pickUp':
        z.zone_pick_up(a.drop);
        break;
      case 'target':
        z.zone_target(a.entity, a.generation, a.pursue);
        break;
      case 'stop':
        z.zone_stop();
        break;
      case 'moveTo':
        z.zone_move_to(a.x, a.z);
        break;
      case 'interact':
        z.zone_interact(a.entity);
        break;
      case 'respawn':
        z.zone_respawn();
        break;
      case 'choose':
        z.zone_choose(a.node, a.choice);
        break;
      case 'closeDialogue':
        z.zone_close_dialogue();
        break;
      case 'useObject':
        z.zone_use_object(a.object, a.element);
        break;
      case 'quest':
        z.zone_quest(a.op, a.quest, a.pick);
        break;
      case 'boardTake':
        z.zone_board_take(a.slot);
        break;
      case 'travel':
        z.zone_travel(a.zx, a.zz);
        break;
      case 'emote':
        z.zone_emote(a.id);
        break;
      case 'pvp':
        z.zone_pvp(a.op, a.a);
        break;
      case 'trade':
        z.zone_trade(a.op, a.value >>> 0);
        break;
      case 'inventory':
        z.zone_inventory(a.op, a.a, a.b);
        break;
      case 'vendor':
        z.zone_vendor(a.npc, a.op, a.a);
        break;
      case 'craft':
        z.zone_craft(a.npc, a.op, a.a, a.b, a.c);
        break;
      case 'shop':
        z.zone_shop(a.npc);
        break;
      case 'endgame':
        z.zone_endgame(a.op, a.a);
        break;
      case 'pet':
        z.zone_pet(a.order);
        break;
      case 'typing':
        z.zone_typing(a.on ? 1 : 0);
        break;
      case 'progress':
        z.zone_progress(a.op, a.a, a.b);
        break;
      case 'market':
        z.zone_market(a.op, a.npc, a.a, a.price, a.id[0], a.id[1], a.id[2], a.id[3]);
        break;
      case 'mailTake':
        z.zone_mail_take(a.npc, a.id[0], a.id[1], a.id[2], a.id[3]);
        break;
      case 'chat':
        this.sendChat(z, a.channel, a.target, a.text, a.loc ?? null);
        break;
      case 'path': {
        // Once per request, not per frame: the copy is what the answer carries.
        const r = z.zone_path(a.fx, a.fz, a.tx, a.tz);
        const count = (r & ~ZONE_PATH_REACHED) >>> 0;
        const points = new Float32Array(this.memory.buffer, z.zone_path_ptr(), count * 2).slice();
        this.zoneCb?.onPath?.(a.id, points, count, (r & ZONE_PATH_REACHED) !== 0);
        return;
      }
      case 'gates': {
        const count = z.zone_gates(a.fx, a.fz);
        const gates = new Float32Array(this.memory.buffer, z.zone_gates_ptr(), count * ZONE_GATE_FLOATS).slice();
        this.zoneCb?.onGates?.(a.id, gates, count, z.zone_reached(a.tx, a.tz));
        return;
      }
      case 'info': {
        if (z.zone_info(a.id) && this.zoneCb?.onInfo) {
          this.refreshViews();
          this.zoneInfoScratch.set(this.zoneInfo);
          this.zoneCb.onInfo(a.id, this.zoneInfoScratch);
        }
        break;
      }
    }
    this.net.flush(true);
  }

  /** Puts the target id and the text in the zone inbox (free between socket messages) and sends. */
  private sendChat(
    z: ZoneSimHandle,
    channel: number,
    target: string | null,
    text: string,
    loc: { x: number; z: number } | null,
  ): void {
    const bytes = new TextEncoder().encode(text);
    if (16 + bytes.length > z.zone_inbox_cap()) return;
    const box = new Uint8Array(this.memory.buffer, z.zone_inbox_ptr(), 16 + bytes.length);
    const hex = target?.replaceAll('-', '') ?? '';
    for (let i = 0; i < 16; i++) box[i] = Number.parseInt(hex.slice(i * 2, i * 2 + 2) || '0', 16);
    box.set(bytes, 16);
    z.zone_chat_send(channel, target !== null, bytes.length, loc !== null, loc?.x ?? 0, loc?.z ?? 0);
  }

  /** The net session's next tick deadline (ms); 0 while not running. */
  netWakeMs(): number {
    return this.net.nextWakeupMs();
  }

  /** write_snapshot without a tick (the initial frame). */
  snapshot(cam: Float32Array, flags: number): void {
    this.sim.write_snapshot(cam[0] as number, cam[1] as number, cam[2] as number, cam[3] as number, flags);
  }

  /** The tab hidden or shown: a hidden tab's socket keeps its place with keepalives (mmo.md §9.5). */
  setHidden(hidden: boolean): void {
    this.net.setHidden(hidden, performance.now());
  }

  /** Reconnect the same session (the room resumes it or sends full state). */
  netReconnect(url: string, ticket: Uint8Array): void {
    this.net.reconnect(url, ticket);
  }

  /** Debug kit: fakes a network fault on the socket (`net/net-fault.ts`). */
  netFault(op: NetFaultOp, ms: number): void {
    if (import.meta.env.VITE_DEBUG_TOOLS === '1') void import('../net/net-fault').then((m) => m.netFault(op, ms));
  }

  dispose(): void {
    this.net.close();
    this.sim.free();
  }
}
