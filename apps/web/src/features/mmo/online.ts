// The online list (mmo.md §11.6, issue 115): heroes in the world, read from the API every few seconds while the panel
// is open or a "Go to" runs, and the feed of a followed hero's position while their avatar is out of sight. The walk
// itself is auto-walk's (`AutoWalk.goTo`, client spec §9.6).
import { signal } from '@preact/signals';

import { t } from '../../shared/i18n';
import { showToast } from '../world/hud-store';
import { zoneLabel, type ContentText } from '../../shared/i18n/content-text';
import { FOLLOW_NEAR, type AutoWalk } from './auto-walk';
import type { Social } from './social';
import type { OnlinePlayer, SocialApi } from './social-api';

/** The switches of issue 115: the online list (its buttons and panel) and Follow in the player menu. */
export const ONLINE_LIST = true;
export const FOLLOW = true;

/** How often the list is read while it is open or a walk to a hero runs (ms). The nodes write it every 2 s. */
export const ONLINE_POLL_MS = 3_000;

/** "Go to" can reach a hero in our zone instance, or in another overworld zone by its road gates. */
export function canGoTo(p: OnlinePlayer, ownZone: string): boolean {
  if (p.sameZone) return p.x !== undefined && p.z !== undefined;
  return p.zoneKey !== ownZone && p.zoneKey.startsWith('ow:') && ownZone.startsWith('ow:');
}

export class Online {
  readonly players = signal<readonly OnlinePlayer[]>([]);
  readonly zoneKey = signal('');
  /** The first read is done (an empty list then means nobody else is on). */
  readonly loaded = signal(false);

  private timer = 0;
  private busy = false;
  private last = 0;
  private disposed = false;

  constructor(
    private readonly api: SocialApi,
    private readonly social: Social,
    private readonly walk: AutoWalk,
    private readonly text: () => ContentText,
  ) {
    this.timer = window.setInterval(() => this.tick(), 1_000);
  }

  dispose(): void {
    this.disposed = true;
    window.clearInterval(this.timer);
  }

  get open(): boolean {
    return this.social.panel.peek() === 'online';
  }

  /** Opens or closes the panel; opening reads the list at once. */
  toggle(): void {
    const open = !this.open;
    this.social.panel.value = open ? 'online' : '';
    if (open) void this.refresh();
  }

  /** "Go to": walks to the hero and follows them (in another overworld zone: to the gate towards it first). */
  goTo(p: OnlinePlayer): void {
    if (!canGoTo(p, this.zoneKey.peek())) return;
    this.walk.goTo(p.name, p.x ?? 0, p.z ?? 0, p.sameZone ? '' : p.zoneKey);
  }

  /** The party frame's "Go to" for a member out of sight: their newest row, then the same walk as the list's. */
  async goToName(name: string): Promise<void> {
    await this.refresh();
    const p = this.players.peek().find((r) => r.name === name);
    if (!p) {
      showToast(t('follow.toast.offline', { name }), '', 3);
    } else if (!canGoTo(p, this.zoneKey.peek())) {
      showToast(t('online.noWay', { zone: zoneLabel(this.text(), p.zoneKey, p.zoneKey) }), '', 3);
    } else {
      this.goTo(p);
    }
  }

  /** The Details card's "Go to" on a hero out of sight in our zone instance: to their place in the newest list, and
   *  stop there (no follow). */
  async walkToName(name: string): Promise<void> {
    await this.refresh();
    const p = this.players.peek().find((r) => r.name === name);
    if (!p) {
      showToast(t('follow.toast.offline', { name }), '', 3);
    } else if (!p.sameZone || p.x === undefined || p.z === undefined) {
      showToast(t('online.noWay', { zone: zoneLabel(this.text(), p.zoneKey, p.zoneKey) }), '', 3);
    } else {
      this.walk.go({ x: p.x, z: p.z, reach: FOLLOW_NEAR, label: name, zone: -1, quest: -1, pin: false }, 'walk');
    }
  }

  async refresh(): Promise<void> {
    if (this.busy || this.disposed) return;
    this.busy = true;
    this.last = performance.now();
    try {
      const list = await this.api.online(this.social.characterId);
      if (this.disposed) return;
      this.players.value = list.players;
      this.zoneKey.value = list.zoneKey;
      this.loaded.value = true;
      this.track(list.players);
    } catch {
      // Between zones, or the API is away: the next read tries again.
    } finally {
      this.busy = false;
    }
  }

  private tick(): void {
    if (this.disposed) return;
    const wanted = this.open || this.walk.following !== '' || this.walk.resume() !== '';
    if (wanted && performance.now() - this.last >= ONLINE_POLL_MS) void this.refresh();
  }

  /** The walk's hero: their newest row, gone from this zone, or arrived through the same gate. */
  private track(players: readonly OnlinePlayer[]): void {
    const resume = this.walk.resume();
    if (resume) {
      const p = players.find((r) => r.name === resume);
      if (p?.sameZone && p.x !== undefined && p.z !== undefined) this.walk.goTo(p.name, p.x, p.z, '');
      return;
    }
    const name = this.walk.following;
    if (!name) return;
    const p = players.find((r) => r.name === name);
    if (!p) {
      this.walk.lost(t('follow.toast.offline', { name }));
    } else if (p.sameZone) {
      if (p.x === undefined || p.z === undefined) return;
      // They came over to us while we walked to the gate: walk to them here instead.
      if (this.walk.viaGate) this.walk.goTo(p.name, p.x, p.z, '');
      else this.walk.seeFar(p.x, p.z);
    } else if (!this.walk.viaGate) {
      this.walk.lost(t('follow.toast.left', { name, zone: zoneLabel(this.text(), p.zoneKey, p.zoneKey) }));
    }
  }

  /** For the debug kit's probe. */
  debugState(): Record<string, unknown> {
    return {
      open: this.open,
      zoneKey: this.zoneKey.peek(),
      players: this.players.peek().map((p) => ({ name: p.name, zoneKey: p.zoneKey, sameZone: p.sameZone })),
    };
  }
}
