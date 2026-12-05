// Auto-walk's HUD (docs/specs/client.md §9.6): the "Auto-walking to X" badge with its cancel button, and the choice
// a map pin offers (walk there, only show the way, remove it).
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { t } from '../../shared/i18n';
import type { AutoWalk } from './auto-walk';
import { huntOn, huntReturning, huntStats, xpPerHour } from './auto-hunt';
import { huntSettingsAsked } from './hunt-settings-panel';

/** Top centre while the hero is walked or guided; its button ends it. */
export function AutoWalkBadge({ walk }: { walk: AutoWalk }) {
  const s = walk.state.value;
  if (!s) return null;
  // The target's zone and the next gate; a target two or more zones on also says how many gates are left.
  const line =
    s.via && s.zone && s.hops > 1
      ? t('walk.badge.far', { zone: s.zone, next: s.via, hops: s.hops })
      : s.via && s.zone
        ? t('walk.badge.via', { zone: s.zone, next: s.via })
        : s.via
          ? t('walk.badge.gate', { next: s.via })
          : s.zone
            ? t('walk.badge.zone', { zone: s.zone })
            : '';
  return (
    <div
      class="plate mmo-walk"
      role="status"
      aria-live="polite"
      data-testid="auto-walk"
      data-mode={s.mode}
      data-follow={s.follow}
      data-hops={s.hops}
    >
      <span class={`mmo-walk-mark ${s.mode}`} aria-hidden="true" />
      <span class="mmo-walk-words">
        <span>
          {t(
            s.follow === 'following'
              ? 'follow.badge.following'
              : s.follow === 'going'
                ? 'follow.badge.going'
                : s.mode === 'walk'
                  ? 'walk.badge.walking'
                  : 'walk.badge.guiding',
            { name: s.label },
          )}
        </span>
        {line && <small>{line}</small>}
      </span>
      <button type="button" class="btn mmo-walk-cancel" data-act="walk-cancel" onClick={() => walk.stop()}>
        {t(s.follow ? 'online.stop' : 'walk.cancel')}
      </button>
    </div>
  );
}

/** Top centre while the auto hunt is on (auto-hunt.ts); its button, or Z, ends it. Under its name, what the hunt has
 *  brought in so far: kills, experience an hour, gold and items. */
export function AutoHuntBadge({ onSettings }: { onSettings(): void }) {
  if (!huntOn.value) return null;
  return <HuntBadge onSettings={onSettings} />;
}

/** How often (ms) the badge works the hourly rate out again. */
const RATE_MS = 5000;

function HuntBadge({ onSettings }: { onSettings(): void }) {
  // The hourly rate moves with the clock as well as with the counts.
  const [now, setNow] = useState(() => performance.now());
  useEffect(() => {
    const id = setInterval(() => setNow(performance.now()), RATE_MS);
    return () => clearInterval(id);
  }, []);
  const kills = huntStats.kills.value;
  const xp = huntStats.xp.value;
  const gold = huntStats.gold.value;
  const items = huntStats.items.value;
  const rate = xpPerHour(xp, now - huntStats.since.value);
  const line = huntReturning.value
    ? t('hunt.back.badge')
    : kills + gold + items === 0
      ? t('hunt.badgeSub')
      : rate > 0
        ? t('hunt.statsRate', { kills, rate, gold, items })
        : t('hunt.stats', { kills, xp, gold, items });
  return (
    <div class="plate mmo-walk" role="status" aria-live="polite" data-testid="auto-hunt">
      <span class="mmo-walk-mark hunt" aria-hidden="true" />
      <span class="mmo-walk-words">
        <span>{t('hunt.badge')}</span>
        <small data-testid="auto-hunt-stats">{line}</small>
      </span>
      <button
        type="button"
        class="btn mmo-walk-cancel"
        data-act="hunt-settings"
        title={t('hunt.set.title')}
        onClick={() => {
          huntSettingsAsked.value = true;
          onSettings();
        }}
      >
        {t('hunt.settings')}
      </button>
      <button type="button" class="btn mmo-walk-cancel" data-act="hunt-stop" onClick={() => (huntOn.value = false)}>
        {t('hunt.stop')}
      </button>
    </div>
  );
}

/** Gap in CSS px between the pin's point and the choice above it (clears the pin's teardrop), below it, and the map's
 *  edge. */
const PIN_ABOVE = 30;
const PIN_BELOW = 14;
const MAP_EDGE = 6;

/** The pin's choice, over the point (x, y) CSS pixels inside the map's canvas box, or under it when the map has no
 *  room above, and kept inside the box sideways; with `side` (touch mode), inside
 *  the map away from the pin instead: held sideways in the top corner on `side`, upright as a bar along `edge` (mmo.css),
 *  so it covers neither the pin nor the map's buttons and never runs out of the map. Its ✕ only closes it: the pin
 *  stays, and a tap on it (or the side list's pin row) asks again. */
export function PinChoice({
  walk,
  x,
  y,
  side,
  edge,
  onDone,
}: {
  walk: AutoWalk;
  x: number;
  y: number;
  side?: 'left' | 'right' | undefined;
  edge: 'top' | 'bottom';
  onDone(): void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const open = walk.pinAsk.value && walk.pin.value !== null;
  // Placed once laid out (before paint), from the choice's own size and the map box's.
  useLayoutEffect(() => {
    const el = box.current;
    if (!el) return;
    const map = el.offsetParent as HTMLElement | null;
    if (side || !map) {
      el.style.left = '';
      el.style.top = '';
      return;
    }
    const w = el.offsetWidth;
    const h = el.offsetHeight;
    const above = y - PIN_ABOVE - h;
    const top = above >= MAP_EDGE ? above : Math.min(y + PIN_BELOW, map.clientHeight - h - MAP_EDGE);
    const left = Math.min(x - w / 2, map.clientWidth - w - MAP_EDGE);
    el.style.left = `${Math.max(MAP_EDGE, left)}px`;
    el.style.top = `${Math.max(MAP_EDGE, top)}px`;
  }, [x, y, side, open]);
  if (!open) return null;
  return (
    <div
      ref={box}
      class={side ? `plate mmo-pin-choice at-${side} edge-${edge}` : 'plate mmo-pin-choice'}
      role="dialog"
      aria-label={t('walk.pin.title')}
      data-testid="pin-choice"
      onPointerDown={(e) => e.stopPropagation()}
    >
      <div class="pin-head">
        <span class="label">{t('walk.pin.title')}</span>
        <button
          type="button"
          class="btn small pin-close"
          data-act="pin-close"
          aria-label={t('walk.pin.close')}
          title={t('walk.pin.close')}
          onClick={() => {
            walk.pinAsk.value = false;
          }}
        >
          ✕
        </button>
      </div>
      <button
        type="button"
        class="btn primary"
        data-act="pin-walk"
        onClick={() => {
          walk.goPin('walk');
          onDone();
        }}
      >
        {t('walk.pin.walk')}
      </button>
      <button
        type="button"
        class="btn"
        data-act="pin-guide"
        onClick={() => {
          walk.goPin('guide');
          onDone();
        }}
      >
        {t('walk.pin.guide')}
      </button>
      <button type="button" class="btn" data-act="pin-remove" onClick={() => walk.clearPin()}>
        {t('walk.pin.remove')}
      </button>
    </div>
  );
}
