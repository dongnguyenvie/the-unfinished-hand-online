// The graphics' own notice (issue 119) when the WebGL context is lost (the GPU process restarted or the driver reset),
// with Reload: never a white or frozen page. While the programs first compile, the first-load screen covers the page
// (app/boot-loader, client.md §12.3).
import { useEffect, useRef } from 'preact/hooks';

import { t } from '../../shared/i18n';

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
