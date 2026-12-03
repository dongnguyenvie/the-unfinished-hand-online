// Net state codes and the `ZoneStats` view (mmo.md §9.4). The field order mirrors
// `rb_sim_netcode::zone::ZoneStats` (#[repr(C)], every field 4 bytes); hand-written until
// contract_gen emits it (decisions.md).

export const NetState = {
  Idle: 0,
  AwaitWelcome: 1,
  Loading: 2,
  Running: 3,
  Resyncing: 4,
  Closed: 5,
} as const;
export type NetState = (typeof NetState)[keyof typeof NetState];

function readStats<F extends string>(
  v: DataView,
  fields: readonly F[],
  i32: ReadonlySet<F>,
  f32: ReadonlySet<F>,
  out: Record<F, number>,
): Record<F, number> {
  for (let i = 0; i < fields.length; i++) {
    const f = fields[i] as F;
    out[f] = f32.has(f) ? v.getFloat32(i * 4, true) : i32.has(f) ? v.getInt32(i * 4, true) : v.getUint32(i * 4, true);
  }
  return out;
}

/** The zone client's stats (`rb_sim_netcode::zone::ZoneStats`, #[repr(C)], every field 4 bytes;
 *  `mmo.md` §9.4). `close`: 1 protocol, 2 transfer, 100 + reject code, 200 + kick code. */
export const ZONE_STATS_FIELDS = [
  'state',
  'close',
  'ownId',
  'tickHz',
  'rttUs',
  'jitterUs',
  'leadUs',
  'rate',
  'serverTick',
  'inputTick',
  'renderQ8',
  'entities',
  'corrections',
  'correction',
  'resyncs',
  'snaps',
  'bytesIn',
  'bytesOut',
  'msgsIn',
  'msgsOut',
  'droppedOut',
  'eventsDropped',
  'ownerSeq',
  'actionSeq',
  'actionCode',
  'worldDayMs',
  'terrain',
  'terrainSeed',
  'interpUs',
  'snapJitterUs',
  'extrapolated',
  'held',
] as const;
export type ZoneStatsField = (typeof ZONE_STATS_FIELDS)[number];
export type ZoneStats = Record<ZoneStatsField, number>;

const ZONE_I32: ReadonlySet<ZoneStatsField> = new Set(['leadUs', 'terrainSeed']);
const ZONE_F32: ReadonlySet<ZoneStatsField> = new Set(['rate', 'correction']);

export function zoneStatsView(buf: ArrayBufferLike, ptr: number): DataView {
  return new DataView(buf, ptr, ZONE_STATS_FIELDS.length * 4);
}

export function readZoneStats(v: DataView, out: ZoneStats): ZoneStats {
  return readStats(v, ZONE_STATS_FIELDS, ZONE_I32, ZONE_F32, out);
}

export function emptyZoneStats(): ZoneStats {
  const s = {} as ZoneStats;
  for (const f of ZONE_STATS_FIELDS) s[f] = 0;
  return s;
}

/**
 * Debug kit only (`__debug.net`, `net/net-fault.ts`): a faked network fault.
 * `stall`: the network goes silent both ways for `ms` and then comes back, as TCP does: nothing is lost, what was
 * held arrives late and in order (a close the server sent meanwhile too). Past the server's 10 s idle timeout the
 * session is closed. `drop`: the browser sees the socket die now (code 1006, a wifi switch); the server finds out
 * only by its own timeout. `offline`: `drop`, and every socket opened in the next `ms` fails. `refuse`: the same on the
 * socket alone, while `fetch` still works (the API answers, the game server does not: a restart, a blocked port).
 * `lag`: from now on each message takes `ms / 2` more each way and up to a quarter of `ms` of jitter, in order, as a slow
 * link does (0: none again).
 * `hold`: not a fault; a hidden tab keeps its socket `ms` (0: `HIDDEN_HOLD_MS` again), so the hold's end can be driven.
 */
export type NetFaultOp = 'stall' | 'drop' | 'offline' | 'refuse' | 'lag' | 'hold';

/** Posted to the page (worker → main, or directly in tier D) on state changes and at 4 Hz. */
export interface NetInfo {
  state: NetState;
  /** The WebSocket close code once closed (0 while open). */
  wsClose: number;
  /** The zone client's stats. */
  zone: ZoneStats;
  /**
   * Since this client began, for the performance report: the times the open link brought nothing for over `SILENCE_MS`
   * and `LONG_SILENCE_MS`, and the ticks that ran over `LATE_TICK_MS` and `VERY_LATE_TICK_MS` after they were due.
   */
  silences: number;
  longSilences: number;
  lateTicks: number;
  veryLateTicks: number;
  /** Set once the zone server sent `ZoneTransfer` (close code 2, `mmo.md` §7.2): the page trades
   *  the token at `/v1/mmo/transfer` and joins the ticket it gets. */
  transfer?: ZoneTransferInfo;
}

/**
 * `NetInfo.wsClose` when the client gave up on a socket itself (mmo.md §9.5): nothing came for
 * `SILENT_MS` on an open socket, or it did not open within `CONNECT_MS`. Both mean the link is gone.
 */
export const WS_CLOSE_SILENT = 4000;
export const WS_CLOSE_CONNECT_TIMEOUT = 4001;
/**
 * `NetInfo.wsClose` when a tab stayed hidden past `HIDDEN_HOLD_MS` (mmo.md §9.5): the page let go of its place in the
 * zone. It is a loss like the network's: the tab shown again reconnects.
 */
export const WS_CLOSE_AWAY = 4002;

/** `ZoneStats.close` after a `ZoneTransfer`. */
export const ZONE_CLOSE_TRANSFER = 2;

/** A `ZoneTransfer` message: where the avatar went and the one-time token to get there. */
export interface ZoneTransferInfo {
  /** 32 lowercase hex chars, read once by the API (TTL 60 s). */
  token: string;
  /** The target zone key (`ow:<zx>:<zz>`, `dg:…`, `rd:…`). */
  zoneKey: string;
  /** `zone_instances.kind`: 0 overworld, 1 dungeon, 2 raid. */
  kind: number;
}

export type NetListener = (info: NetInfo) => void;

/** What the page passes in `SimConfig.net` (structured-cloneable: it goes to the worker). */
export interface NetConfig {
  url: string;
  /** The raw zone ticket bytes (base64url-decoded `ticket` from `/mmo/enter`). */
  ticket: Uint8Array;
}

/** One received chat line (`Chat`, mmo.md §11.1). */
export interface ZoneChatLine {
  /** The `ChatChannel` number. */
  channel: number;
  /** The speaker's character id (all zeros for a system line). For the "offline" channel, the
   *  whisper target. */
  from: string;
  name: string;
  guildTag: string;
  text: string;
}
