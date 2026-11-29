// The way back into the zone after the network drops (docs/specs/mmo.md §9.5). The zone page reports a lost
// socket (`onLost`); this asks `/mmo/enter` for a fresh ticket (the old one is spent, and a long outage outlives
// it), hands it to the zone, and waits for the zone to run again (`onBack`) or to be lost again. The tries back off
// from half a second to five and cover an outage of about two minutes; the network coming back (`online`) or the
// tab waking (`visibilitychange`) tries at once. A hidden tab does not try: its tries wait for the player to look
// again, so a night in the background spends none of them. When the tries run out the page asks the player
// (`giveUp(null)`): `retry` starts a fresh round.
import { ApiError } from './api-error';
import type { ZoneTicket } from './zone-travel';

/** The waits before each try, ms; the last one repeats. */
const BACKOFF_MS: readonly number[] = [500, 1000, 2000, 4000, 5000];
/** Tries before giving up: about two minutes with the waits above and the time each try takes. */
export const RECONNECT_TRIES = 24;
/**
 * An outage older than this (the tab slept or sat hidden meanwhile) gives up after `LATE_TRIES` failed tries in view,
 * so a player back after an hour waits seconds for the verdict, not two more minutes.
 */
export const RECONNECT_LIMIT_MS = 120_000;
const LATE_TRIES = 3;
/**
 * A ticket handed to the zone whose socket neither runs nor is lost in this long is counted lost: the socket
 * watchdog (8 s to open, 6 s of silence) should have spoken by then, so silence here is a report that went missing.
 */
export const JOIN_MS = 20_000;

export interface ReconnectDeps {
  /** A fresh ticket for the character (`/mmo/enter`). */
  enter(): Promise<ZoneTicket>;
  /** Joins the ticket on the zone that is up; false when it is for another instance. */
  resume(ticket: ZoneTicket): boolean;
  /** Starts the zone afresh on the ticket (another instance or server). */
  relaunch(ticket: ZoneTicket): Promise<void>;
  /** Try `tries` of `max` is under way (0 before the first one). */
  trying(tries: number, max: number): void;
  /** The zone runs again. */
  back(): void;
  /** No way back: the error (the session or the hero is gone), or null when the tries ran out. */
  giveUp(e: unknown): void;
}

type Phase = 'idle' | 'waiting' | 'entering' | 'joining';

export class ZoneReconnect {
  private phase: Phase = 'idle';
  private tries = 0;
  /** `Date.now()` when the zone was lost (wall time: it keeps counting while the machine sleeps). */
  private since = 0;
  /** The backoff wait, or in `joining` the `JOIN_MS` watchdog. */
  private timer: ReturnType<typeof setTimeout> | null = null;
  /** Bumped by `cancel`: a try still in flight then drops its result. */
  private run = 0;
  /** Times the zone came back (the debug kit's `probe().reconnects`). */
  count = 0;
  /** Times the tries gave up (the debug kit's `probe().link`). */
  gaveUp = 0;
  /** Tries per round: `RECONNECT_TRIES`; the debug kit lowers it (`__debug.reconnectTries`) to reach the modal fast. */
  max = RECONNECT_TRIES;

  constructor(private readonly deps: ReconnectDeps) {
    window.addEventListener('online', this.now);
    document.addEventListener('visibilitychange', this.now);
  }

  get active(): boolean {
    return this.phase !== 'idle';
  }

  /** The zone lost its socket: the first try, or the next one after a try whose socket was lost too. */
  lost(): void {
    if (this.phase === 'waiting' || this.phase === 'entering') return;
    if (this.phase === 'idle') this.begin();
    this.schedule();
  }

  /** The player asked for a fresh round after the tries gave up: the first try goes now. */
  retry(): void {
    this.cancel();
    this.begin();
    void this.attempt();
  }

  /** The zone runs. */
  running(): void {
    if (this.phase !== 'joining') return;
    this.clearTimer();
    this.phase = 'idle';
    this.tries = 0;
    this.count++;
    this.deps.back();
  }

  /** Stops trying (the hero left the zone, or travels). */
  cancel(): void {
    this.run++;
    this.clearTimer();
    this.phase = 'idle';
    this.tries = 0;
  }

  dispose(): void {
    this.cancel();
    window.removeEventListener('online', this.now);
    document.removeEventListener('visibilitychange', this.now);
  }

  private begin(): void {
    this.tries = 0;
    this.since = Date.now();
    this.deps.trying(0, this.max);
  }

  /** The network or the tab is back: a waiting try goes now. */
  private readonly now = (): void => {
    if (this.phase !== 'waiting' || document.visibilityState === 'hidden') return;
    this.clearTimer();
    void this.attempt();
  };

  private schedule(): void {
    const late = Date.now() - this.since > RECONNECT_LIMIT_MS && this.tries >= LATE_TRIES;
    if (this.tries >= this.max || late) {
      this.cancel();
      this.gaveUp++;
      this.deps.giveUp(null);
      return;
    }
    this.phase = 'waiting';
    this.clearTimer();
    const wait = BACKOFF_MS[Math.min(this.tries, BACKOFF_MS.length - 1)] as number;
    this.timer = setTimeout(() => {
      this.timer = null;
      // Hidden: the try waits for `visibilitychange` (`now`).
      if (document.visibilityState !== 'hidden') void this.attempt();
    }, wait);
  }

  private async attempt(): Promise<void> {
    const run = this.run;
    this.phase = 'entering';
    this.tries++;
    this.deps.trying(this.tries, this.max);
    let ticket: ZoneTicket;
    try {
      ticket = await this.deps.enter();
    } catch (e) {
      if (run !== this.run) return;
      // Offline (`TypeError`), the server busy or restarting (5xx, 429, a save still in flight): try again. The
      // session gone, the hero gone or barred from the world: no ticket will come.
      if (e instanceof ApiError && (e.status === 401 || e.status === 403 || e.status === 404)) {
        this.cancel();
        this.deps.giveUp(e);
        return;
      }
      this.schedule();
      return;
    }
    if (run !== this.run) return;
    this.phase = 'joining';
    if (!this.deps.resume(ticket)) {
      try {
        await this.deps.relaunch(ticket);
      } catch {
        if (run === this.run) this.schedule();
        return;
      }
    }
    // Still joining (neither back nor lost yet): watch for a report that never comes.
    if (run !== this.run || this.phase !== 'joining') return;
    this.clearTimer();
    this.timer = setTimeout(() => {
      this.timer = null;
      if (run === this.run && this.phase === 'joining') this.schedule();
    }, JOIN_MS);
  }

  private clearTimer(): void {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = null;
  }
}
