// The zone endpoints of bins/api (mmo.md §4.3, §7.2): `/mmo/enter` and `/mmo/transfer`, written by hand like
// match-api.ts. The P11 client shell joins the ticket these return; on a `ZoneTransfer` close (`NetInfo.transfer`)
// it calls `travel`, which falls back to `/mmo/enter` when the token is refused, so a lost or stale transfer puts the
// character back where its last save left it, never nowhere.
import type { ZoneTransferInfo } from '@repo/engine';

import { t, type MessageKey } from '../../shared/i18n';
import { ApiError, apiError } from './api-error';

/** `ZoneTicketBody` of `rb_mod_zones`. */
export interface ZoneTicket {
  instanceId: string;
  /** The game server's WebSocket URL. */
  serverUrl: string;
  /** Base64url, no padding; sent in the netcode Hello (ticket v2). */
  ticket: string;
  ticketExpiresAt: string;
  zone: { key: string; channel: number; name: string };
  /** The character's lease epoch for this entry. */
  epoch: number;
}

/** How `travel` got its ticket: `transfer` into the target zone, or `enter` back to the saved zone. */
export interface Travelled {
  ticket: ZoneTicket;
  via: 'transfer' | 'enter';
}

/** `TransferRefused` reasons (`rb_sim_world::zone::systems::zones::refused`), as the page shows them. */
const REFUSED: readonly MessageKey[] = [
  'zone.refused.level',
  'zone.refused.chapter',
  'zone.refused.notAttuned',
  'zone.refused.instance',
  'zone.refused.edge',
  'zone.refused.sentence',
  'zone.refused.outlaw',
  'zone.refused.tierLocked',
  'zone.refused.noStatue',
  'zone.refused.badKey',
  'zone.refused.noMaterial',
  'zone.refused.noKeystone',
  'zone.refused.inCombat',
  'zone.refused.noGold',
];

/** The line for a `TransferRefused` event: `flags` the reason, `value` the level, chapter, PK points or fare. */
export function refusedLine(flags: number, value: number): string {
  const key = REFUSED[flags] ?? 'zone.refused.edge';
  return t(key, { level: value, chapter: value, points: value, tier: value, gold: value });
}

/** The wait between `/mmo/transfer` tries while a save is pending. */
const RETRY_PENDING_MS = 500;
/** `/mmo/transfer` answered 409 `OPERATION_IN_PROGRESS` (an earlier save still queued): retries before `/enter`. */
const PENDING_TRIES = 6;

export class ZoneApi {
  /** `renew` gets a fresh access token after a 401; the call is retried once. */
  constructor(
    private readonly base: string,
    private token: string,
    private readonly renew?: () => Promise<string>,
  ) {}

  private send(path: string, body: unknown): Promise<Response> {
    return fetch(`${this.base}${path}`, {
      method: 'POST',
      headers: { Authorization: `Bearer ${this.token}`, 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });
  }

  private async post<T>(path: string, body: unknown): Promise<T> {
    let res = await this.send(path, body);
    if (res.status === 401 && this.renew) {
      this.token = await this.renew();
      res = await this.send(path, body);
    }
    if (!res.ok) throw await apiError(res, 'zones');
    return (await res.json()) as T;
  }

  /** `POST /mmo/enter`: the character's saved zone (a dungeon is left at its door). */
  enter(characterId: string, opts: { region?: string; skipInstance?: string } = {}): Promise<ZoneTicket> {
    return this.post<ZoneTicket>('/mmo/enter', { characterId, ...opts });
  }

  /** `POST /mmo/transfer`: the token is read once; any refusal means `/mmo/enter`. */
  transfer(token: string, region?: string): Promise<ZoneTicket> {
    return this.post<ZoneTicket>('/mmo/transfer', region ? { token, region } : { token });
  }

  /**
   * After a `ZoneTransfer`: the target zone's ticket, else (token gone or stale, level gate, no room) the saved
   * zone's. An earlier save still in flight answers 409; that one is retried with the same token, which the API keeps.
   */
  async travel(characterId: string, tr: ZoneTransferInfo, region?: string): Promise<Travelled> {
    for (let i = 0; ; i++) {
      try {
        return { ticket: await this.transfer(tr.token, region), via: 'transfer' };
      } catch (e) {
        if (e instanceof TypeError) throw e; // offline: the caller shows the line and retries
        const pending = e instanceof ApiError && e.status === 409 && e.message.includes('OPERATION_IN_PROGRESS');
        if (!pending || i + 1 >= PENDING_TRIES) break;
        await new Promise((r) => setTimeout(r, RETRY_PENDING_MS));
      }
    }
    return { ticket: await this.enter(characterId, region ? { region } : {}), via: 'enter' };
  }
}

/** The line shown while `travel` runs, and when it fell back to the saved zone. */
export const travelLines = (): { going: string; back: string; slow: string } => ({
  going: t('zone.travel.going'),
  back: t('zone.travel.back'),
  slow: t('zone.travel.slow'),
});

/**
 * A transfer whose ticket has not come in this long stops waiting and goes the reconnect way: a fresh `/mmo/enter`
 * (the saved zone, which the handoff wrote), the reconnect badge, and the lost-link modal (Reconnect, Reload) when its
 * tries run out. Once the next zone is launched, its own socket watchdog takes over.
 */
export const TRAVEL_MS = 15_000;
