// Daily golden hour (mmo.md §14.12): the owner word says when it ends (0 outside the hour), and the quest notes
// announce the 10-minute warning, the start, the end and each world-boss appearance. `onOwner` runs every owner
// message and writes primitive signals only (zero allocations).
import { content } from '@repo/contract';
import { ZONE_OWNER } from '@repo/engine';
import { batch, signal } from '@preact/signals';

import rules from '../../../../../content/golden_hour.json';
import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { showToast } from '../world/hud-store';

/** `rb_sim_world::zone::systems::golden_hour::step`: the `other` of a `GOLDEN_HOUR` quest event. */
const STEP = { warn: 0, started: 1, ended: 2, boss: 3 } as const;

export const GOLDEN_HOUR_START_MIN = rules.schedule.daily.at;
export const GOLDEN_HOUR_DURATION_S = rules.duration_s;
export const GOLDEN_HOUR_XP_MUL = rules.xp_mul;
export const GOLDEN_HOUR_BOSSES = rules.bosses;

/** Formats a UTC minute of the day (0..1440) as `HH:MM` in the player's local time zone. */
export function localClockOfUtcMin(utcMin: number, now = new Date()): string {
  const d = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate(), 0, utcMin));
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
}

/** Today's golden hour window in the player's local time (`HH:MM`). */
export function goldenHourLocalWindow(now = new Date()): { start: string; end: string } {
  const endMin = (GOLDEN_HOUR_START_MIN + Math.floor(GOLDEN_HOUR_DURATION_S / 60)) % 1440;
  return {
    start: localClockOfUtcMin(GOLDEN_HOUR_START_MIN, now),
    end: localClockOfUtcMin(endMin, now),
  };
}

/** Today's golden hour boss times in the player's local time, joined with `, `. */
export function goldenHourBossLocalTimes(now = new Date()): string {
  return GOLDEN_HOUR_BOSSES.map((b) => localClockOfUtcMin(b.schedule.daily.at, now)).join(', ');
}

export class GoldenHour {
  /** Golden hour is running right now. */
  readonly active = signal(false);
  /** Whole seconds left. */
  readonly seconds = signal(0);

  private text: ContentText = {};
  private announce: (line: string) => void = () => {};

  bind(text: ContentText, announce: (line: string) => void): void {
    this.text = text;
    this.announce = announce;
    this.clear();
  }

  dispose(): void {
    this.announce = () => {};
    this.clear();
  }

  onOwner(w: Uint32Array, tickHz: number): void {
    const end = w[ZONE_OWNER.GOLDEN_HOUR_END_TICK] ?? 0;
    this.active.value = end !== 0;
    this.seconds.value = end === 0 ? 0 : Math.max(0, Math.ceil((end - (w[ZONE_OWNER.TICK] ?? 0)) / tickHz));
  }

  /** A `GOLDEN_HOUR` quest event, heard in every zone. */
  onNote(step: number, a: number, b: number): void {
    if (step === STEP.warn) {
      const { start } = goldenHourLocalWindow();
      const line = t('golden.warn', { minutes: b, time: start });
      showToast(line, t('golden.warnSub', { mul: GOLDEN_HOUR_XP_MUL }), 6);
      this.announce(line);
    } else if (step === STEP.started) {
      const { end } = goldenHourLocalWindow();
      const line = t('golden.started', { end });
      showToast(line, t('golden.startedSub', { mul: GOLDEN_HOUR_XP_MUL }), 6);
      this.announce(line);
    } else if (step === STEP.ended) {
      showToast(t('golden.ended'), '', 5);
    } else if (step === STEP.boss) {
      const boss = this.text[`event.${content.EVENT_KEYS[a] ?? ''}.name`] ?? '';
      const zone = this.text[`zone.${content.ZONE_KEYS[b] ?? ''}.name`] ?? '';
      const line = t('golden.boss', { boss, zone });
      showToast(line, t('golden.bossSub'), 6);
      this.announce(line);
    }
  }

  private clear(): void {
    batch(() => {
      this.active.value = false;
      this.seconds.value = 0;
    });
  }
}
