// The bag, vendor and market panels (mmo.md §13, §17; P29), drawn with the vendored pencil sheets (`.plate`, `.btn`,
// `.offer`) and the `mmo-*` rules of mmo.css. They read only `Economy` signals; item words come from `content` text.
import { useEffect } from 'preact/hooks';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import { BagPanel } from './bag-panel';
import { Economy } from './economy';
import { Btn } from './economy-shared';
import { MarketPanel } from './market-panel';
import { ShopPanel } from './vendor-panel';

export { Btn, Cell, EPanel, ItemLines } from './economy-shared';

/** The one sheet with no button on the HUD's bar: the ladders. */
export function EconomyBar({ e }: { e: Economy }) {
  return (
    <section id="economy-bar" class="mmo-actions" aria-label={t('endgame.ladder.title')}>
      <Btn
        class="btn small"
        id="ladder-button"
        aria-expanded={e.panel.value === 'ladder'}
        onClick={() => e.toggle('ladder')}
      >
        {t('endgame.ladder.title')}
      </Btn>
    </section>
  );
}

/** The panels over the HUD, while a zone is on screen. */
export function EconomyOverlays({ e, content: c }: { e: Economy; content: ContentText }) {
  const panel = e.panel.value;
  useEffect(() => {
    if (panel === 'market') {
      void e.loadMarket();
      void e.loadMail();
    }
  }, [panel, e]);
  if (hud.screen.value !== 'game') return null;
  return (
    <>
      {panel === 'bag' && <BagPanel e={e} c={c} />}
      {panel === 'shop' && <ShopPanel e={e} c={c} />}
      {panel === 'market' && <MarketPanel e={e} c={c} />}
    </>
  );
}
