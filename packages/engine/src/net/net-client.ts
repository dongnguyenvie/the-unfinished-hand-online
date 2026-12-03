// The WebSocket side of the zone client (`mmo.md` §9.4), next to the wasm `ZoneSim` in the sim
// worker (tiers A/B) or on the main thread (tier D). Messages go straight into the wasm inbox;
// after each `advance` the outbox is flushed. The client reaches the wasm through a `NetPort`.
import { ZONE_CHAT_HEAD, ZONE_TRANSFER_WORDS, type ZoneSimHandle } from '@repo/sim-wasm';

import {
  NetState,
  WS_CLOSE_AWAY,
  WS_CLOSE_CONNECT_TIMEOUT,
  WS_CLOSE_SILENT,
  ZONE_CLOSE_TRANSFER,
  emptyZoneStats,
  readZoneStats,
  zoneStatsView,
  type NetConfig,
  type NetListener,
  type ZoneChatLine,
  type ZoneStats,
  type ZoneTransferInfo,
} from './net-types';

/** Inputs are skipped while this much is still buffered (input redundancy covers the gap). */
const MAX_BUFFERED = 16 * 1024;
const INFO_EVERY_MS = 250;
/** What `NetInfo` counts as a silent link and as a late tick (ms). */
const SILENCE_MS = 250;
const LONG_SILENCE_MS = 1000;
const LATE_TICK_MS = 25;
const VERY_LATE_TICK_MS = 100;
/** A silence counts while the loop itself runs: after a longer gap the messages may only be waiting behind it. */
const AWAKE_MS = 150;
/**
 * An open zone socket that brings nothing for this long is dead (mmo.md §9.5): the server sends a
 * `ZoneDelta` every tick and a `Pong` four times a second, so silence means a stalled link (a wifi dip,
 * a sleeping laptop, a half-open TCP after a network change) the browser has not noticed. It is closed,
 * and the page reconnects.
 */
export const SILENT_MS = 6000;
/** A socket still connecting after this long is given up (a black-holed network can hang for a minute). */
export const CONNECT_MS = 8000;
/** `advance` runs every tick while the page is awake; a gap this long means it slept. */
const SLEPT_MS = 1000;
/**
 * After a sleep an open socket gets this long to speak before `SILENT_MS` closes it. What a live link sent meanwhile
 * is delivered the moment the page wakes (a frozen page) or was delivered already (a hidden tab: the socket's events
 * still run, only the tick loop pauses), so a woken link that stays quiet this long is dead (a laptop that slept).
 */
const WAKE_GRACE_MS = 2000;
/**
 * A hidden tab's keepalive (mmo.md §9.5) runs at most this often: a still `Input` and a `Ping`, well inside the
 * server's 10 s idle timeout. It runs from the socket's own messages (the server sends one every tick), not a timer:
 * a hidden page's timers are throttled (on the main thread, tier D, to once a minute after five minutes), its socket
 * events are not.
 */
const KEEPALIVE_MS = 1000;
/**
 * How long a hidden tab keeps its hero in the zone (mmo.md §9.5). Past it the page closes the socket
 * (`WS_CLOSE_AWAY`): the server saves the hero and frees the slot, and the tab shown again reconnects.
 */
export const HIDDEN_HOLD_MS = 15 * 60_000;
let hiddenHoldMs = HIDDEN_HOLD_MS;

/**
 * Debug kit (`__debug.net('hold', ms)`): the hold from now on, the current hidden stretch too; 0 restores
 * `HIDDEN_HOLD_MS`.
 */
export function setHiddenHoldMs(ms: number): void {
  hiddenHoldMs = ms > 0 ? ms : HIDDEN_HOLD_MS;
}
/** Cached outbox views; cleared when full. Steady play sends a handful of (offset, length) pairs. */
const MAX_OUT_VIEWS = 64;

/** How `NetClient` opens its socket. The debug kit's `net/net-fault.ts` swaps in one that fakes network faults. */
export type SocketFactory = (url: string) => WebSocket;
let openSocket: SocketFactory = (url) => new WebSocket(url);

export function setSocketFactory(f: SocketFactory): void {
  openSocket = f;
}

export interface NetClientOptions extends NetConfig {
  onInfo: NetListener;
  onChat?: (line: ZoneChatLine) => void;
}

/** The wasm side of a `NetClient`: inbox, outbox, ticks and stats. */
export interface NetPort {
  inboxPtr(): number;
  inboxCap(): number;
  /** The ticket is in the inbox. */
  hello(len: number, nowMs: number): void;
  onMessage(len: number, nowMs: number): void;
  advance(nowMs: number): number;
  /** A hidden page's step in place of `advance`: a still `Input` and a `Ping`. False when not running. */
  keepalive(nowMs: number): boolean;
  outboxPtr(): number;
  outboxLen(): number;
  outboxClear(): void;
  nextWakeupMs(): number;
  state(): number;
  statsPtr(): number;
  /** Reads the stats block (a view made by `statsView`) into the info's stats. */
  statsView(buf: ArrayBufferLike, ptr: number): DataView;
  readStats(v: DataView, zone: ZoneStats): void;
  /** The chat line the last message carried, or null (allocates per line). */
  chat(buf: ArrayBufferLike): ZoneChatLine | null;
  /** The `ZoneTransfer` the zone client closed on, or null (allocates, once). */
  transfer(buf: ArrayBufferLike): ZoneTransferInfo | null;
}

/** Reads `zone_transfer_ptr` (`ZONE_TRANSFER_WORDS`) after `zone_transfer()` filled it. */
export function readZoneTransfer(sim: ZoneSimHandle, buf: ArrayBufferLike): ZoneTransferInfo | null {
  if (!sim.zone_transfer()) return null;
  const at = sim.zone_transfer_ptr();
  const words = new Uint32Array(buf, at, ZONE_TRANSFER_WORDS);
  const bytes = new Uint8Array(buf, at + 8, 64);
  const ascii = (from: number, n: number): string => String.fromCharCode(...bytes.subarray(from, from + n));
  return { kind: words[0] as number, token: ascii(0, 32), zoneKey: ascii(32, Math.min(words[1] as number, 32)) };
}

const utf8 = new TextDecoder();

/** Reads `zone_chat_ptr` after a message; null when it was not a chat line. */
export function readZoneChat(sim: ZoneSimHandle, buf: ArrayBufferLike): ZoneChatLine | null {
  const len = sim.zone_chat_len();
  if (len === 0) return null;
  // A copy: `TextDecoder` refuses views of shared memory. Chat is rare.
  const b = new Uint8Array(buf, sim.zone_chat_ptr(), len).slice();
  let from = '';
  for (let i = 1; i <= 16; i++) from += (b[i] as number).toString(16).padStart(2, '0');
  const nameEnd = ZONE_CHAT_HEAD + (b[17] as number);
  const tagEnd = nameEnd + (b[18] as number);
  const textEnd = tagEnd + ((b[19] as number) | ((b[20] as number) << 8));
  return {
    channel: b[0] as number,
    from: `${from.slice(0, 8)}-${from.slice(8, 12)}-${from.slice(12, 16)}-${from.slice(16, 20)}-${from.slice(20)}`,
    name: utf8.decode(b.subarray(ZONE_CHAT_HEAD, nameEnd)),
    guildTag: utf8.decode(b.subarray(nameEnd, tagEnd)),
    text: utf8.decode(b.subarray(tagEnd, textEnd)),
  };
}

/** An MMO zone's `ZoneSim` (`mmo.md` §9.4): the fingerprint is the zone one, inside the client. */
export function zonePort(sim: ZoneSimHandle): NetPort {
  return {
    inboxPtr: () => sim.zone_inbox_ptr(),
    inboxCap: () => sim.zone_inbox_cap(),
    hello: (len, nowMs) => sim.zone_hello(len, nowMs),
    onMessage: (len, nowMs) => void sim.zone_on_message(len, nowMs),
    advance: (nowMs) => sim.zone_advance(nowMs),
    keepalive: (nowMs) => sim.zone_keepalive(nowMs),
    outboxPtr: () => sim.zone_outbox_ptr(),
    outboxLen: () => sim.zone_outbox_len(),
    outboxClear: () => sim.zone_outbox_clear(),
    nextWakeupMs: () => sim.zone_next_wakeup_ms(),
    state: () => sim.zone_state(),
    statsPtr: () => sim.zone_stats_ptr(),
    statsView: zoneStatsView,
    readStats: (v, zone) => void readZoneStats(v, zone),
    transfer: (buf) => readZoneTransfer(sim, buf),
    chat: (buf) => readZoneChat(sim, buf),
  };
}

export class NetClient {
  private ws: WebSocket | null = null;
  /** The wasm memory the views below were made over (a new object after the memory grows). */
  private buffer: ArrayBufferLike | null = null;
  private inbox!: Uint8Array;
  private bytes!: Uint8Array;
  private statsView!: DataView;
  /** One view per outbox message position and length, so a send allocates nothing. */
  private readonly outViews = new Map<number, Uint8Array>();
  private outPtr = 0;
  private readonly zoneStats: ZoneStats = emptyZoneStats();
  private lastState = -1;
  private transfer: ZoneTransferInfo | null = null;
  private lastInfoMs = 0;
  private wsClose = 0;
  /** `performance.now()` of the socket's open call, and of the last message on it. */
  private openedMs = 0;
  private heardMs = 0;
  private lastWatchMs = 0;
  /** The silence going on is counted in `silences` (1) and in `longSilences` too (2). */
  private silent = 0;
  private silences = 0;
  private longSilences = 0;
  private lateTicks = 0;
  private veryLateTicks = 0;
  /** The wakeup the last `advance` asked for; 0 before the first. */
  private askedMs = 0;
  /** A `reconnect` whose socket has not opened yet. */
  private resuming = false;
  /** `performance.now()` the page was hidden at (0 while shown), and of the last keepalive. */
  private hiddenMs = 0;
  private keptMs = 0;
  private url: string;
  private ticket: Uint8Array;

  constructor(
    private readonly sim: NetPort,
    private readonly memory: WebAssembly.Memory,
    private readonly opts: NetClientOptions,
  ) {
    this.url = opts.url;
    this.ticket = opts.ticket;
  }

  /**
   * A new socket with a fresh ticket after the old one was lost (mmo.md §9.5). The new `Hello` is a fresh
   * join: the welcome resets the replica, prediction and clock, and the room sends everything in interest in
   * full, so the world is rebuilt from nothing. Until the new socket opens the state reads `AwaitWelcome`.
   */
  reconnect(url: string, ticket: Uint8Array): void {
    const old = this.ws;
    this.ws = null;
    if (old) {
      old.onopen = old.onmessage = old.onclose = null;
      if (old.readyState <= WebSocket.OPEN) old.close(1000);
    }
    this.url = url;
    this.ticket = ticket;
    this.wsClose = 0;
    this.lastState = -1;
    this.resuming = true;
    this.connect();
    // Told now, in order after the old socket's last reports: the page takes every close after this one for the new
    // socket's. A tick loop paused in a hidden tab sends no other report before the new socket opens or fails.
    this.report(performance.now(), true);
  }

  /**
   * The page hidden or shown (mmo.md §9.5). While hidden the tick loop is paused and `advance` does not run; the
   * socket's messages run `keepalive` instead, until the tab has been hidden `HIDDEN_HOLD_MS`.
   */
  setHidden(hidden: boolean, nowMs: number): void {
    this.hiddenMs = hidden ? nowMs || 1 : 0;
    // The first message after the hide sends the still input at once: nothing held is repeated meanwhile.
    this.keptMs = 0;
  }

  /** A hidden page's step, from a socket message: keeps the place, or lets go of it after the hold. */
  private keepalive(nowMs: number): void {
    if (nowMs - this.keptMs < KEEPALIVE_MS) return;
    this.keptMs = nowMs;
    if (nowMs - this.hiddenMs >= hiddenHoldMs) return this.close(WS_CLOSE_AWAY);
    this.sim.keepalive(nowMs);
  }

  connect(): void {
    const ws = (this.ws = openSocket(this.url));
    ws.binaryType = 'arraybuffer';
    this.silent = 0;
    this.openedMs = this.heardMs = performance.now();
    ws.onopen = (): void => {
      const t = this.ticket;
      if (t.length > this.sim.inboxCap()) return this.close(1009);
      this.refreshViews();
      this.inbox.set(t);
      this.heardMs = performance.now();
      this.resuming = false;
      this.sim.hello(t.length, this.heardMs);
      this.flush(true);
      this.report(performance.now(), true);
    };
    ws.onmessage = (ev: MessageEvent<ArrayBuffer>): void => {
      if (this.ws !== ws) return;
      if (!(ev.data instanceof ArrayBuffer)) return this.close(1003);
      // The one allocation of ours per message: the socket hands over a fresh ArrayBuffer, and only
      // a view of it can be copied into wasm memory.
      const src = new Uint8Array(ev.data);
      if (src.length > this.sim.inboxCap()) return this.close(1009);
      this.refreshViews();
      this.inbox.set(src);
      const now = performance.now();
      this.heardMs = now;
      this.silent = 0;
      this.sim.onMessage(src.length, now);
      if (this.opts.onChat) {
        const line = this.sim.chat(this.memory.buffer);
        if (line) this.opts.onChat(line);
      }
      if (this.hiddenMs !== 0) {
        this.keepalive(now);
        if (this.ws !== ws) return;
      }
      // Pongs, resync requests, acks queued while handling the message.
      this.flush(true);
      this.report(now, false);
    };
    ws.onclose = (ev: CloseEvent): void => {
      if (this.ws !== ws) return;
      this.wsClose = ev.code || 1006;
      this.ws = null;
      this.report(performance.now(), true);
    };
  }

  /** The session's next tick deadline (ms, the `performance.now` clock); 0 while not running. */
  nextWakeupMs(): number {
    return this.sim.nextWakeupMs();
  }

  /** `zone_advance` + flush. Returns the ticks stepped. */
  advance(nowMs: number): number {
    this.watch(nowMs);
    // Not late: a page that slept (`SLEPT_MS`), and a tick due in the past because a message since then set the clock forward.
    const dueMs = this.askedMs > 0 ? Math.max(this.askedMs, this.sim.nextWakeupMs()) : 0;
    if (dueMs > 0 && nowMs - dueMs > LATE_TICK_MS && nowMs - dueMs < SLEPT_MS) {
      this.lateTicks++;
      if (nowMs - dueMs > VERY_LATE_TICK_MS) this.veryLateTicks++;
    }
    const n = this.sim.advance(nowMs);
    this.askedMs = this.sim.nextWakeupMs();
    this.flush(false);
    this.report(nowMs, false);
    return n;
  }

  close(code = 1000): void {
    const ws = this.ws;
    this.ws = null;
    // A page may only close with 1000 or 3000-4999; our other codes (1003, 1009) are for `wsClose` alone.
    if (ws && ws.readyState <= WebSocket.OPEN) ws.close(code === 1000 || code >= 3000 ? code : 1000);
    this.wsClose = code;
    this.report(performance.now(), true);
  }

  /** Closes a socket that stopped talking, or never opened (`SILENT_MS`, `CONNECT_MS`). */
  private watch(nowMs: number): void {
    // A long gap between two calls is the page asleep (a hidden or frozen tab), not the link. A socket still opening
    // gets its full time from now; an open one `WAKE_GRACE_MS` to show it is alive.
    if (nowMs - this.lastWatchMs > SLEPT_MS) {
      this.openedMs = nowMs;
      const grace = nowMs - SILENT_MS + WAKE_GRACE_MS;
      if (this.heardMs < grace) this.heardMs = grace;
      this.silent = 2;
    }
    const awake = nowMs - this.lastWatchMs < AWAKE_MS;
    this.lastWatchMs = nowMs;
    const ws = this.ws;
    if (!ws) return;
    if (ws.readyState === WebSocket.CONNECTING) {
      if (nowMs - this.openedMs > CONNECT_MS) this.close(WS_CLOSE_CONNECT_TIMEOUT);
    } else if (ws.readyState === WebSocket.OPEN) {
      const quiet = nowMs - this.heardMs;
      if (awake && this.silent < 1 && quiet > SILENCE_MS) {
        this.silent = 1;
        this.silences++;
      } else if (awake && this.silent === 1 && quiet > LONG_SILENCE_MS) {
        this.silent = 2;
        this.longSilences++;
      }
      if (quiet > SILENT_MS) this.close(WS_CLOSE_SILENT);
    }
  }

  /** Rebuilds the views when wasm memory grew. The inbox and stats blocks never move otherwise. */
  private refreshViews(): void {
    const buf = this.memory.buffer;
    if (buf === this.buffer) return;
    this.buffer = buf;
    this.inbox = new Uint8Array(buf, this.sim.inboxPtr(), this.sim.inboxCap());
    this.statsView = this.sim.statsView(buf, this.sim.statsPtr());
    this.bytes = new Uint8Array(buf);
    this.outViews.clear();
  }

  /** The `len` outbox bytes at `at`. `send` copies them before it returns, so the view is reused. */
  private outView(at: number, len: number): Uint8Array {
    // Both fit 16 bits: the outbox is a few KB and a message length is a u16.
    const key = at * 0x10000 + len;
    let view = this.outViews.get(key);
    if (!view) {
      if (this.outViews.size >= MAX_OUT_VIEWS) this.outViews.clear();
      view = this.bytes.subarray(this.outPtr + at, this.outPtr + at + len);
      this.outViews.set(key, view);
    }
    return view;
  }

  /** Sends the queued `[len u16][msg]…` and clears the outbox. */
  flush(force = true): void {
    const ws = this.ws;
    const len = this.sim.outboxLen();
    if (len === 0) return;
    if (!ws || ws.readyState !== WebSocket.OPEN || (!force && ws.bufferedAmount > MAX_BUFFERED)) {
      this.sim.outboxClear();
      return;
    }
    this.refreshViews();
    const ptr = this.sim.outboxPtr();
    if (ptr !== this.outPtr) {
      this.outPtr = ptr;
      this.outViews.clear();
    }
    const bytes = this.bytes;
    let at = 0;
    while (at + 2 <= len) {
      const n = (bytes[ptr + at] as number) | ((bytes[ptr + at + 1] as number) << 8);
      if (at + 2 + n > len) break;
      ws.send(this.outView(at + 2, n) as Uint8Array<ArrayBuffer>);
      at += 2 + n;
    }
    this.sim.outboxClear();
  }

  private report(nowMs: number, force: boolean): void {
    const state = this.sim.state();
    if (!force && state === this.lastState && nowMs - this.lastInfoMs < INFO_EVERY_MS) return;
    this.lastState = state;
    this.lastInfoMs = nowMs;
    this.refreshViews();
    this.sim.readStats(this.statsView, this.zoneStats);
    const closed = this.wsClose !== 0 ? NetState.Closed : this.resuming ? NetState.AwaitWelcome : (state as NetState);
    const zone = { ...this.zoneStats };
    if (!this.transfer && zone.close === ZONE_CLOSE_TRANSFER && this.buffer) {
      this.transfer = this.sim.transfer(this.buffer);
    }
    const transfer = this.transfer ?? undefined;
    this.opts.onInfo({
      state: closed,
      wsClose: this.wsClose,
      zone,
      silences: this.silences,
      longSilences: this.longSilences,
      lateTicks: this.lateTicks,
      veryLateTicks: this.veryLateTicks,
      ...(transfer && { transfer }),
    });
  }
}
