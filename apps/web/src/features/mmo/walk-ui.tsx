// Auto-walk's HUD (docs/specs/client.md §9.6): the "Auto-walking to X" badge with its cancel button, and the choice
// a map pin offers (walk there, only show the way, remove it).
import { t } from '../../shared/i18n';
import type { AutoWalk } from './auto-walk';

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

/** The pin's choice, over the point (x, y) CSS pixels inside the map's canvas box; with `side` (touch mode), inside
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
  if (!walk.pinAsk.value || !walk.pin.value) return null;
  return (
    <div
      class={side ? `plate mmo-pin-choice at-${side} edge-${edge}` : 'plate mmo-pin-choice'}
      role="dialog"
      aria-label={t('walk.pin.title')}
      data-testid="pin-choice"
      style={side ? undefined : { left: `${x}px`, top: `${y}px` }}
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
