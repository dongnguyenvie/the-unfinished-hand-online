// The graphics' own screens (issue 119): the loading screen while the renderer's programs compile (a first visit on
// Windows, where ANGLE's D3D11 compiler takes seconds), and the notice when the WebGL context is lost (the GPU process
// restarted or the driver reset), with Reload: never a white or frozen page.
import { useEffect, useRef } from 'preact/hooks';

import { t } from '../../shared/i18n';

/**
 * Covers the page until the first world frame is drawn. The pencil and the bar move by CSS transforms, which the
 * browser animates off the main thread; `progress` is the share of programs linked (0 to 1).
 */
export function GraphicsLoading({ progress }: { progress: number }) {
  const share = Math.round(Math.min(1, Math.max(0, progress)) * 100);
  return (
    <div class="mmo-gfx-loading" role="status" aria-live="polite">
      <div class="plate mmo-gfx-card">
        <h2>{t('mmo.gfx.loading')}</h2>
        <p class="dim">{t('mmo.gfx.loadingHint')}</p>
        <div class="mmo-gfx-track" aria-hidden="true">
          <span class="mmo-gfx-pencil" />
        </div>
        <div
          class="mmo-gfx-bar"
          role="progressbar"
          aria-label={t('mmo.gfx.loading')}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={share}
        >
          <span style={{ transform: `scaleX(${share / 100})` }} />
        </div>
      </div>
    </div>
  );
}

/** Over everything once the context is lost: the game cannot draw again without a reload. */
export function GraphicsLost() {
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    button.current?.focus();
    // Capture on the window: no key reaches the zone's controls or the chat behind it.
    const onKey = (e: KeyboardEvent): void => {
      e.stopPropagation();
      if (e.code === 'Tab') {
        e.preventDefault();
        button.current?.focus();
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, []);
  return (
    <div class="scrim mmo-lost mmo-gfx-lost" role="alertdialog" aria-modal="true" aria-labelledby="mmo-gfx-lost-title">
      <div class="plate confirm mmo-lost-card">
        <h2 id="mmo-gfx-lost-title">{t('mmo.gfx.lost.title')}</h2>
        <p>{t('mmo.gfx.lost.body')}</p>
        <div class="mmo-lost-actions">
          <button type="button" class="btn primary" ref={button} onClick={() => location.reload()}>
            {t('fatal.reload')}
          </button>
        </div>
      </div>
    </div>
  );
}
