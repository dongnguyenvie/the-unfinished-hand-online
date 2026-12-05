// The market panel (browse, list, own listings and mailbox tab).
import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { BagGrid } from './bag-panel';
import { Economy, type MarketTab } from './economy';
import type { ListingView } from './economy-api';
import { Btn, EPanel, ItemLines, ViewLines, WORN_AT } from './economy-shared';
import { MailTab } from './mail-panel';

function Browse({ e, c }: { e: Economy; c: ContentText }) {
  const rows = e.listings.value.filter((l) => l.seller !== e.ownName);
  return (
    <>
      {rows.length === 0 && <p class="mmo-hint">{t('economy.market.empty')}</p>}
      {rows.map((l: ListingView) => (
        <div class="offer" key={l.id}>
          <ViewLines item={l.item} c={c} />
          <small>{t('economy.market.seller', { name: l.seller })}</small>
          <Btn class="btn small primary" data-act="buy-listing" data-id={l.id} onClick={() => e.buy(l)}>
            {t('economy.buy', { gold: l.price })}
          </Btn>
        </div>
      ))}
    </>
  );
}

function Mine({ e, c }: { e: Economy; c: ContentText }) {
  const rows = e.listings.value.filter((l) => l.seller.toLowerCase() === e.ownName.toLowerCase());
  return (
    <>
      {rows.length === 0 && <p class="mmo-hint">{t('economy.market.noneMine')}</p>}
      {rows.map((l) => (
        <div class="offer" key={l.id}>
          <ViewLines item={l.item} c={c} />
          <small>{t('economy.market.price', { gold: l.price })}</small>
          <Btn class="btn small" data-act="cancel-listing" onClick={() => e.cancel(l)}>
            {t('economy.market.cancel')}
          </Btn>
        </div>
      ))}
    </>
  );
}

function ListTab({ e, c }: { e: Economy; c: ContentText }) {
  const slot = e.picked.value;
  const item = slot >= 0 && slot < WORN_AT ? e.bag.value[slot] : null;
  return (
    <>
      <BagGrid e={e} c={c} />
      {item ? (
        <div class="offer mmo-detail">
          <ItemLines item={item} c={c} worn={e.worn.value} />
          <div class="mmo-form">
            <input
              type="number"
              min="1"
              class="price"
              aria-label={t('economy.market.price', { gold: '' })}
              placeholder={t('economy.market.pricePlaceholder')}
              value={e.price.value}
              onInput={(ev) => (e.price.value = (ev.currentTarget as HTMLInputElement).value)}
            />
            <Btn class="btn small primary" data-act="list" onClick={() => e.list(slot)}>
              {t('economy.market.list')}
            </Btn>
          </div>
        </div>
      ) : (
        <p class="mmo-hint">{t('economy.bag.pick')}</p>
      )}
    </>
  );
}

const MARKET_TABS: MarketTab[] = ['browse', 'sell', 'mine', 'mail'];

export function MarketPanel({ e, c }: { e: Economy; c: ContentText }) {
  const tab = e.marketTab.value;
  return (
    <EPanel e={e} title={e.npcName() || t('economy.market.title')}>
      <p class="mmo-hint">{t('economy.gold', { gold: e.gold.value })}</p>
      <div class="mmo-tabs">
        {MARKET_TABS.map((k) => (
          <Btn
            key={k}
            class={`btn small ${k === tab ? 'on' : ''}`}
            data-tab={k}
            onClick={() => {
              e.marketTab.value = k;
              void e.loadMarket();
              void e.loadMail();
            }}
          >
            {t(`economy.market.tab.${k}` as 'economy.market.tab.browse')}
            {k === 'mail' && e.mailCount.value > 0 && <b class="mmo-badge">{e.mailCount.value}</b>}
          </Btn>
        ))}
      </div>
      {tab === 'browse' && <Browse e={e} c={c} />}
      {tab === 'sell' && <ListTab e={e} c={c} />}
      {tab === 'mine' && <Mine e={e} c={c} />}
      {tab === 'mail' && <MailTab e={e} c={c} />}
    </EPanel>
  );
}
