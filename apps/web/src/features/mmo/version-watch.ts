// Tells a release in progress from a dropped network (docs/specs/client.md §9.8). The server and the web switch a
// few minutes apart, so for a while the client and the game node disagree (CONTENT_HASH, the zone wire fingerprint)
// and entering the world fails. On a failed entry or a zone drop, and once right after sign-in, this reads the
// server's `GET /v1/mmo/version` and the web's `/version.json` (both `no-store`) and decides: reload, wait for the
// release (polling both every 10 s, a 5:00 estimate) or leave it to the existing reconnect. Nothing runs while the
// versions match and nothing runs per frame.

/** What a build carries: the content bundle hash and a build id (every web build has its own). */
export interface WebVersion {
  contentHash: string;
  build: string;
}

/** What the game node accepts; `'none'` when no zone node is up (the API answered with no versions). `null`: no answer. */
export type ServerSeen = { contentHash: string; zoneFingerprint: string } | 'none' | null;

export type Verdict = 'match' | 'reload' | 'wait';

export interface DecideInput {
  /** This page's own build. */
  own: WebVersion;
  /** `/version.json` as the web serves it now; `null` when it could not be read. */
  web: WebVersion | null;
  server: ServerSeen;
  /** The zone refused the hello for a version reason (close code 1, 100 or 101). */
  rejected: boolean;
  /** The server's zone fingerprint when the wait began (only for a reject that the hashes do not explain). */
  baseline: string | undefined;
  /** Waiting already: a server that does not answer is not yet a match. */
  polling: boolean;
}

/**
 * `reload`: the web already serves the server's version. `wait`: one side has not switched yet. `match`: nothing
 * shows a mismatch (a plain network drop), or, while polling, the wait is over.
 */
export function decide(i: DecideInput): Verdict {
  const { own, web, server } = i;
  if (server === null) return i.polling ? 'wait' : 'match';
  if (server === 'none') return 'wait';
  if (web !== null && web.build !== own.build) return web.contentHash === server.contentHash ? 'reload' : 'wait';
  if (server.contentHash !== own.contentHash) return 'wait';
  // Same content, yet the node refused: its wire layout moved. It is over when its fingerprint changes.
  if (i.rejected) return i.baseline === undefined || i.baseline === server.zoneFingerprint ? 'wait' : 'match';
  return 'match';
}

/** The estimate of a release shown to the player, in seconds. */
export const RELEASE_ESTIMATE_S = 300;
export const POLL_S = 10;

export type WatchState =
  | { kind: 'idle' }
  | { kind: 'reloading' }
  /** `left` seconds of the estimate remain. */
  | { kind: 'waiting'; left: number }
  /** The estimate ran out and the versions still differ. */
  | { kind: 'slow' };

type Storage = Pick<globalThis.Storage, 'getItem' | 'setItem'>;

export interface WatchDeps {
  own: WebVersion;
  fetchWeb(): Promise<WebVersion | null>;
  fetchServer(): Promise<ServerSeen>;
  reload(): void;
  /** The versions match again after a wait: the zone entry that failed is tried once more. */
  retryEnter(): void;
  onState(s: WatchState): void;
  /** `sessionStorage`; `null` when the browser refuses it. */
  storage: Storage | null;
  now(): number;
  setInterval(fn: () => void, ms: number): number;
  clearInterval(id: number): void;
}

const RELOAD_KEY = 'mmo.versionReload';

/** `sessionStorage`, or null when the browser refuses it. */
export function tabStorage(): Storage | null {
  try {
    return sessionStorage;
  } catch {
    return null;
  }
}

/** Marks that this tab reloads for that build; false when it did already, or cannot tell (a reload could then loop). */
export function markReload(storage: Storage | null, build: string): boolean {
  try {
    if (!storage || storage.getItem(RELOAD_KEY) === build) return false;
    storage.setItem(RELOAD_KEY, build);
    return true;
  } catch {
    return false;
  }
}

export class VersionWatch {
  private state: WatchState = { kind: 'idle' };
  private timer = 0;
  private started = 0;
  private polls = 0;
  private busy = false;
  private rejected = false;
  private baseline: string | undefined;

  private readonly d: WatchDeps;

  constructor(deps: WatchDeps) {
    this.d = deps;
  }

  get current(): WatchState {
    return this.state;
  }

  /**
   * A zone entry failed or the zone dropped (`rejected`: for a version reason), or the hero list just opened. True
   * when the watch took over (reloading or waiting): the caller drops its own error line.
   */
  async check(rejected: boolean): Promise<boolean> {
    if (this.state.kind !== 'idle') return true;
    if (this.busy) return false;
    this.busy = true;
    try {
      const [web, server] = await Promise.all([this.d.fetchWeb(), this.d.fetchServer()]);
      // Taken over while the reads were out.
      if (this.state.kind !== 'idle') return true;
      this.rejected = rejected;
      this.baseline = server !== null && server !== 'none' ? server.zoneFingerprint : undefined;
      const verdict = decide({ own: this.d.own, web, server, rejected, baseline: undefined, polling: false });
      if (verdict === 'match') return false;
      if (verdict === 'reload' && web && this.tryReload(web.build)) return true;
      // A reload this page already did for that build, or a side that has not switched: wait, or ask the player.
      this.begin(verdict === 'reload');
      return true;
    } finally {
      this.busy = false;
    }
  }

  /** Back to idle: signed out, or the player left. */
  cancel(): void {
    this.stop();
    this.set({ kind: 'idle' });
  }

  /** The Retry button: a new estimate and a read now. A reload that was held back goes ahead. */
  retry(): void {
    this.started = this.d.now();
    this.set({ kind: 'waiting', left: RELEASE_ESTIMATE_S });
    void this.poll(true);
  }

  private begin(stuck: boolean): void {
    this.started = this.d.now();
    this.polls = 0;
    // Held back from reloading (once per version): nothing will change by waiting, so the button is shown at once.
    this.set(stuck ? { kind: 'slow' } : { kind: 'waiting', left: RELEASE_ESTIMATE_S });
    this.timer = this.d.setInterval(() => this.tick(), 1000);
  }

  private tick(): void {
    const elapsed = Math.floor((this.d.now() - this.started) / 1000);
    if (this.state.kind === 'waiting') {
      const left = Math.max(0, RELEASE_ESTIMATE_S - elapsed);
      if (left === 0) this.set({ kind: 'slow' });
      else if (left !== this.state.left) this.set({ kind: 'waiting', left });
    }
    this.polls++;
    if (this.polls % POLL_S === 0) void this.poll(false);
  }

  private async poll(force: boolean): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const [web, server] = await Promise.all([this.d.fetchWeb(), this.d.fetchServer()]);
      if (this.state.kind === 'idle' || this.state.kind === 'reloading') return;
      const verdict = decide({
        own: this.d.own,
        web,
        server,
        rejected: this.rejected,
        baseline: this.baseline,
        polling: true,
      });
      if (verdict === 'reload' && web) {
        // Held back (this tab reloaded for that build already): the button is the way on.
        if (!this.tryReload(web.build, force) && this.state.kind === 'waiting') this.set({ kind: 'slow' });
      } else if (verdict === 'match') {
        this.stop();
        this.set({ kind: 'idle' });
        this.d.retryEnter();
      } else if (!this.timer) {
        this.timer = this.d.setInterval(() => this.tick(), 1000);
      }
    } finally {
      this.busy = false;
    }
  }

  /** Reloads, at most once per web build unless `force`: false when this tab did already (or cannot tell). */
  private tryReload(build: string, force = false): boolean {
    // Without the mark only the player's own press goes ahead.
    if (!markReload(this.d.storage, build) && !force) return false;
    this.stop();
    this.set({ kind: 'reloading' });
    this.d.reload();
    return true;
  }

  private stop(): void {
    if (this.timer) this.d.clearInterval(this.timer);
    this.timer = 0;
  }

  private set(s: WatchState): void {
    this.state = s;
    this.d.onState(s);
  }
}

/** `/version.json` as the build writes it, or `null`. */
export async function fetchWebVersion(url: string): Promise<WebVersion | null> {
  try {
    const r = await fetch(url, { cache: 'no-store', signal: AbortSignal.timeout(5000) });
    if (!r.ok) return null;
    const j = (await r.json()) as Partial<WebVersion>;
    return typeof j.contentHash === 'string' && typeof j.build === 'string'
      ? { contentHash: j.contentHash, build: j.build }
      : null;
  } catch {
    return null;
  }
}

/** `GET /v1/mmo/version` (`base` ends in `/v1`). */
export async function fetchServerVersion(base: string): Promise<ServerSeen> {
  try {
    const r = await fetch(`${base}/mmo/version`, { cache: 'no-store', signal: AbortSignal.timeout(5000) });
    if (!r.ok) return null;
    const j = (await r.json()) as { contentHash?: string; zoneFingerprint?: string };
    if (typeof j.contentHash !== 'string' || typeof j.zoneFingerprint !== 'string') return 'none';
    return { contentHash: j.contentHash, zoneFingerprint: j.zoneFingerprint };
  } catch {
    return null;
  }
}

/** `ZoneStats.close` codes of a version refusal: 1 protocol (a welcome of other content), 100 `ProtoMismatch`, 101 `FingerprintMismatch`. */
export function versionClose(code: number): boolean {
  return code === 1 || code === 100 || code === 101;
}

/** The mm:ss of the countdown. */
export function clock(seconds: number): string {
  const s = Math.max(0, Math.ceil(seconds));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}
