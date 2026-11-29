// The zone's link while it is down (docs/specs/mmo.md §9.5): a small badge while the reconnect tries, and a modal
// over the stale world when the tries gave up, with Reconnect (a fresh round) and Reload.
import { useEffect, useRef } from 'preact/hooks';

import { t } from '../../shared/i18n';

export type LinkState =
  | { kind: 'up' }
  | { kind: 'trying'; tries: number; max: number }
  /** The tries ran out: the player picks. */
  | { kind: 'lost' };

/** "Reconnecting… (n/24)", top centre; it takes no input. */
export function ReconnectBadge({ state }: { state: { tries: number; max: number } }) {
  return (
    <div class="plate mmo-reconnect" role="status" aria-live="polite">
      <span class="mmo-reconnect-dot" aria-hidden="true" />
      {state.tries > 0 ? t('mmo.zone.reconnecting', { tries: state.tries, max: state.max }) : t('mmo.lost.trying')}
    </div>
  );
}

/**
 * Covers the stale world and takes every key while it is up, so nothing reaches the zone's controls or the chat;
 * Tab stays on its two buttons, Enter and Space press the one in focus.
 */
export function LinkLostModal({ onReconnect, onReload }: { onReconnect: () => void; onReload: () => void }) {
  const card = useRef<HTMLDivElement>(null);
  const first = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    first.current?.focus();
    const onKey = (e: KeyboardEvent): void => {
      const box = card.current;
      e.stopPropagation();
      if (!box) return;
      const inside = e.target instanceof Node && box.contains(e.target);
      if (e.code === 'Tab') {
        e.preventDefault();
        const buttons = box.querySelectorAll('button');
        const at = Array.prototype.indexOf.call(buttons, document.activeElement) as number;
        const next = buttons[(at + (e.shiftKey ? buttons.length - 1 : 1)) % buttons.length];
        next?.focus();
      } else if (!inside) {
        e.preventDefault();
        first.current?.focus();
      }
    };
    // Capture on the window: before the zone's and the chat's own listeners.
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, []);
  return (
    <div class="scrim mmo-lost" role="alertdialog" aria-modal="true" aria-labelledby="mmo-lost-title">
      <div class="plate confirm mmo-lost-card" ref={card}>
        <h2 id="mmo-lost-title">{t('mmo.lost.title')}</h2>
        <p>{t('mmo.lost.body')}</p>
        <div class="mmo-lost-actions">
          <button type="button" class="btn primary" ref={first} onClick={onReconnect}>
            {t('mmo.lost.reconnect')}
          </button>
          <button type="button" class="btn" onClick={onReload}>
            {t('mmo.lost.reload')}
          </button>
        </div>
      </div>
    </div>
  );
}
