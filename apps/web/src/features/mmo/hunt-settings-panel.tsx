// The Settings panel's auto hunt rows (hunt-settings.ts, client.md §9.9): per device, like the loot filter.
import { signal } from '@preact/signals';
import { useEffect, useRef } from 'preact/hooks';
import { t, type MessageKey } from '../../shared/i18n';
import { hud } from '../world/hud-store';
import {
  HP_ATS,
  HUNT_AFTER_DEATHS,
  HUNT_AVOIDS,
  HUNT_RANGES,
  HUNT_SKILL_SLOTS,
  HUNT_TIMERS,
  LEVEL_GAPS,
  MANA_ATS,
  huntSettings,
  setHuntSettings,
  type HuntAfterDeath,
  type HuntAvoid,
  type HuntRange,
  type HuntSettings,
} from './hunt-settings';

/** Set by the hunt badge's Settings button: the panel opens scrolled to these rows. */
export const huntSettingsAsked = signal(false);

const RANGE_LABEL = {
  near: 'hunt.set.rangeNear',
  mid: 'hunt.set.rangeMid',
  far: 'hunt.set.rangeFar',
} as const satisfies Record<HuntRange, MessageKey>;

const AVOID_LABEL = {
  none: 'hunt.set.avoidNone',
  boss: 'hunt.set.avoidBoss',
  elite: 'hunt.set.avoidElite',
} as const satisfies Record<HuntAvoid, MessageKey>;

const AFTER_DEATH_LABEL = {
  stop: 'hunt.set.afterDeathStop',
  return: 'hunt.set.afterDeathReturn',
} as const satisfies Record<HuntAfterDeath, MessageKey>;

const minutes = (v: number): string =>
  v === 0 ? t('hunt.set.never') : v % 60 === 0 ? t('hunt.set.hours', { n: v / 60 }) : t('hunt.set.minutes', { n: v });

const pct = (v: number): string => (v === 0 ? t('hunt.set.never') : `${Math.round(v * 100)}%`);

/** One row of chips: `values` named by `label`, the one equal to `now` lit, `pick` on a click. */
function Chips<T>({
  name,
  hint,
  values,
  now,
  label,
  pick,
  id,
}: {
  name: MessageKey;
  hint: MessageKey;
  values: readonly T[];
  now: T;
  label(v: T): string;
  pick(v: T): void;
  id: string;
}) {
  return (
    <div class="setting choice" data-testid={`hunt-${id}`}>
      <div>
        <strong>{t(name)}</strong>
        <small>{t(hint)}</small>
      </div>
      <div class="chips">
        {values.map((v) => (
          <button
            key={String(v)}
            type="button"
            class={`chip ${now === v ? 'on' : ''}`}
            aria-pressed={now === v}
            data-testid={`hunt-${id}-${String(v)}`}
            onClick={() => pick(v)}
          >
            {label(v)}
          </button>
        ))}
      </div>
    </div>
  );
}

const onOff = (v: boolean): string => t(v ? 'mmo.settings.loot.on' : 'mmo.settings.loot.off');

export function HuntRows() {
  const now = huntSettings.value;
  const set = (patch: Partial<HuntSettings>): void => setHuntSettings({ ...huntSettings.peek(), ...patch });
  const head = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!huntSettingsAsked.peek()) return;
    huntSettingsAsked.value = false;
    head.current?.scrollIntoView({ block: 'start' });
  }, []);
  const slots = hud.slots.value;
  return (
    <>
      <div ref={head} class="setting mmo-settings-group" data-testid="hunt-settings">
        <div>
          <strong>{t('hunt.set.title')}</strong>
          <small>{t('hunt.set.hint')}</small>
        </div>
      </div>
      <Chips
        id="range"
        name="hunt.set.range"
        hint="hunt.set.rangeHint"
        values={HUNT_RANGES}
        now={now.range}
        label={(v) => t(RANGE_LABEL[v])}
        pick={(range) => set({ range })}
      />
      <Chips
        id="hp"
        name="hunt.set.hp"
        hint="hunt.set.hpHint"
        values={HP_ATS}
        now={now.hpAt}
        label={pct}
        pick={(hpAt) => set({ hpAt })}
      />
      <Chips
        id="mana"
        name="hunt.set.mana"
        hint="hunt.set.manaHint"
        values={MANA_ATS}
        now={now.manaAt}
        label={pct}
        pick={(manaAt) => set({ manaAt })}
      />
      <div class="setting choice" data-testid="hunt-skills">
        <div>
          <strong>{t('hunt.set.skills')}</strong>
          <small>{t('hunt.set.skillsHint')}</small>
        </div>
        <div class="chips">
          {HUNT_SKILL_SLOTS.map((i) => {
            const on = (now.skills & (1 << i)) !== 0;
            const name = slots[i]?.title ?? '';
            return (
              <button
                key={i}
                type="button"
                class={`chip ${on ? 'on' : ''}`}
                aria-pressed={on}
                title={name}
                data-testid={`hunt-skill-${i + 1}`}
                onClick={() => set({ skills: now.skills ^ (1 << i) })}
              >
                {String(i + 1)}
              </button>
            );
          })}
        </div>
      </div>
      <Chips
        id="loot"
        name="hunt.set.loot"
        hint="hunt.set.lootHint"
        values={[true, false]}
        now={now.loot}
        label={onOff}
        pick={(loot) => set({ loot })}
      />
      <Chips
        id="avoid"
        name="hunt.set.avoid"
        hint="hunt.set.avoidHint"
        values={HUNT_AVOIDS}
        now={now.avoid}
        label={(v) => t(AVOID_LABEL[v])}
        pick={(avoid) => set({ avoid })}
      />
      <Chips
        id="gap"
        name="hunt.set.gap"
        hint="hunt.set.gapHint"
        values={LEVEL_GAPS}
        now={now.levelGap}
        label={(v) => (v === 0 ? t('hunt.set.anyLevel') : `+${v}`)}
        pick={(levelGap) => set({ levelGap })}
      />
      <Chips
        id="no-tonic"
        name="hunt.set.stopNoTonic"
        hint="hunt.set.stopNoTonicHint"
        values={[true, false]}
        now={now.stopNoTonic}
        label={onOff}
        pick={(stopNoTonic) => set({ stopNoTonic })}
      />
      <Chips
        id="bag-full"
        name="hunt.set.stopBagFull"
        hint="hunt.set.stopBagFullHint"
        values={[true, false]}
        now={now.stopBagFull}
        label={onOff}
        pick={(stopBagFull) => set({ stopBagFull })}
      />
      <Chips
        id="after-death"
        name="hunt.set.afterDeath"
        hint="hunt.set.afterDeathHint"
        values={HUNT_AFTER_DEATHS}
        now={now.afterDeath}
        label={(v) => t(AFTER_DEATH_LABEL[v])}
        pick={(afterDeath) => set({ afterDeath })}
      />
      <Chips
        id="timer"
        name="hunt.set.timer"
        hint="hunt.set.timerHint"
        values={HUNT_TIMERS}
        now={now.timer}
        label={minutes}
        pick={(timer) => set({ timer })}
      />
    </>
  );
}
