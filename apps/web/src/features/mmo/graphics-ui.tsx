// The graphics' own notice, with a button that reloads: never a white or frozen page. `lost` (issue 119): the WebGL context
// is gone (the GPU process restarted or the driver reset); `draw` (issue 338): the game cannot be drawn here any more. While the programs first compile, the first-load screen covers the page
// (app/boot-loader, client.md §12.3).
import { useEffect, useRef } from 'preact/hooks';

import { t } from '../../shared/i18n';

export type GraphicsEnd = 'lost' | 'draw';

/** Over everything: the game cannot draw again without a reload. */
export function GraphicsLost({ why }: { why: GraphicsEnd }) {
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
        <h2 id="mmo-gfx-lost-title">{t(why === 'lost' ? 'mmo.gfx.lost.title' : 'boot.draw.title')}</h2>
        <p>{t(why === 'lost' ? 'mmo.gfx.lost.body' : 'boot.reason.draw')}</p>
        <div class="mmo-lost-actions">
          <button type="button" class="btn primary" ref={button} onClick={() => location.reload()}>
            {t(why === 'lost' ? 'fatal.reload' : 'boot.again')}
          </button>
        </div>
      </div>
    </div>
  );
}
