// The way back into the zone after the network drops (docs/specs/mmo.md §9.5). The zone page reports a lost
// socket (`onLost`); this asks `/mmo/enter` for a fresh ticket (the old one is spent, and a long outage outlives
// it), hands it to the zone, and waits for the zone to run again (`onBack`) or to be lost again. The tries back off
// from half a second to five and cover an outage of about two minutes; the network coming back (`online`) or the
// tab waking (`visibilitychange`) tries at once.
import { ApiError } from './api-error';
import type { ZoneTicket } from './zone-travel';

/** The waits before each try, ms; the last one repeats. */
const BACKOFF_MS: readonly number[] = [500, 1000, 2000, 4000, 5000];
/** Tries before giving up: about two minutes with the waits above and the time each try takes. */
export const RECONNECT_TRIES = 24;

export interface ReconnectDeps {
  /** A fresh ticket for the character (`/mmo/enter`). */
  enter(): Promise<ZoneTicket>;
  /** Joins the ticket on the zone that is up; false when it is for another instance. */
  resume(ticket: ZoneTicket): boolean;
  /** Starts the zone afresh on the ticket (another instance or server). */
  relaunch(ticket: ZoneTicket): Promise<void>;
  /** Try `tries` of `max` is under way. */
  trying(tries: number, max: number): void;
  /** The zone runs again. */
  back(): void;
  /** No way back: the error, or null when the tries ran out. */
  giveUp(e: unknown): void;
}

type Phase = 'idle' | 'waiting' | 'entering' | 'joining';

export class ZoneReconnect {
  private phase: Phase = 'idle';
  private tries = 0;
  private timer: ReturnType<typeof setTimeout> | null = null;
  /** Bumped by `cancel`: a try still in flight then drops its result. */
  private run = 0;
  /** Times the zone came back (the debug kit's `probe().reconnects`). */
  count = 0;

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
    if (this.phase === 'idle') this.tries = 0;
    this.schedule();
  }

  /** The zone runs. */
  running(): void {
    if (this.phase !== 'joining') return;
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

  /** The network or the tab is back: a waiting try goes now. */
  private readonly now = (): void => {
    if (this.phase !== 'waiting' || document.visibilityState === 'hidden') return;
    this.clearTimer();
    void this.attempt();
  };

  private schedule(): void {
    if (this.tries >= RECONNECT_TRIES) {
      this.cancel();
      this.deps.giveUp(null);
      return;
    }
    this.phase = 'waiting';
    this.clearTimer();
    const wait = BACKOFF_MS[Math.min(this.tries, BACKOFF_MS.length - 1)] as number;
    this.timer = setTimeout(() => {
      this.timer = null;
      void this.attempt();
    }, wait);
  }

  private async attempt(): Promise<void> {
    const run = this.run;
    this.phase = 'entering';
    this.tries++;
    this.deps.trying(this.tries, RECONNECT_TRIES);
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
    if (this.deps.resume(ticket)) return;
    try {
      await this.deps.relaunch(ticket);
    } catch {
      if (run === this.run) this.schedule();
    }
  }

  private clearTimer(): void {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = null;
  }
}
