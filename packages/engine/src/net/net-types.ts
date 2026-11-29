// Net state codes and the `NetStats` view (server spec §5.10.5). The field order mirrors
// `rb_sim_netcode::client::NetStats` (#[repr(C)], every field 4 bytes); hand-written until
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

/** u32 unless listed in `I32`/`F32`. */
export const NET_STATS_FIELDS = [
  'state',
  'close',
  'slot',
  'tickHz',
  'rttUs',
  'jitterUs',
  'leadUs',
  'leadTargetUs',
  'rate',
  'confirmedTick',
  'predictedTick',
  'rollbacks',
  'rollbackTicks',
  'maxDepth',
  'stalls',
  'resyncs',
  'snaps',
  'bytesIn',
  'bytesOut',
  'msgsIn',
  'msgsOut',
  'droppedOut',
  'ended',
  'winner',
  'inputDelay',
  'window',
] as const;
export type NetStatsField = (typeof NET_STATS_FIELDS)[number];
export type NetStats = Record<NetStatsField, number>;

const I32: ReadonlySet<NetStatsField> = new Set(['leadUs', 'leadTargetUs', 'winner']);
const F32: ReadonlySet<NetStatsField> = new Set(['rate']);

/** The stats block at `ptr`, for `readNetStats`. */
export function netStatsView(buf: ArrayBufferLike, ptr: number): DataView {
  return new DataView(buf, ptr, NET_STATS_FIELDS.length * 4);
}

/** Reads the stats block into `out`. */
export function readNetStats(v: DataView, out: NetStats): NetStats {
  return readStats(v, NET_STATS_FIELDS, I32, F32, out);
}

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
] as const;
export type ZoneStatsField = (typeof ZONE_STATS_FIELDS)[number];
export type ZoneStats = Record<ZoneStatsField, number>;

const ZONE_I32: ReadonlySet<ZoneStatsField> = new Set(['leadUs']);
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

export function emptyNetStats(): NetStats {
  const s = {} as NetStats;
  for (const f of NET_STATS_FIELDS) s[f] = 0;
  return s;
}

/** Posted to the page (worker → main, or directly in tier D) on state changes and at 4 Hz. */
export interface NetInfo {
  state: NetState;
  /** The WebSocket close code once closed (0 while open). */
  wsClose: number;
  /** The arena session's stats (all 0 in a zone). */
  stats: NetStats;
  /** The zone client's stats, in zone mode only. */
  zone?: ZoneStats;
  /** Set once the zone server sent `ZoneTransfer` (close code 2, `mmo.md` §7.2): the page trades
   *  the token at `/v1/mmo/transfer` and joins the ticket it gets. */
  transfer?: ZoneTransferInfo;
}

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
  /** The raw ticket bytes (base64url-decoded `ticket` from the API). */
  ticket: Uint8Array;
  /** Caps `Welcome.max_predict` (the largest prediction window); 0 = 48. */
  maxPredict?: number;
  /** An MMO zone (`mmo.md` §9): the sim is a `ZoneSim` (replica + own prediction) and the ticket
   *  is a zone ticket from `/mmo/enter`. */
  zone?: boolean;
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
