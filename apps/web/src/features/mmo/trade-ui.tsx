// Direct trade (P20): the ask dialog, the "waiting" line and the trade table, drawn with the pencil sheets and the
// bag's cells. They read `Trade` (social) and the bag and table items of `Economy`.
import { useState } from 'preact/hooks';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import type { Economy, GearItem } from './economy';
import { Btn, Cell, ItemLines } from './economy-ui';
import type { Social } from './social';

/** `item_flags::BOUND`: a bound item never trades. */
const ITEM_BOUND = 4;

/** Bag index of the item `uid`, or -1. */
function bagOf(bag: readonly (GearItem | null)[], uid: string): number {
  return bag.findIndex((it) => it?.uid === uid);
}

function SideState({ locked, confirmed }: { locked: boolean; confirmed: boolean }) {
  let key: 'trade.state.confirmed' | 'trade.state.locked' | 'trade.state.open' = 'trade.state.open';
  if (confirmed) key = 'trade.state.confirmed';
  else if (locked) key = 'trade.state.locked';
  return <small class={`mmo-trade-state${locked ? ' locked' : ''}`}>{t(key)}</small>;
}

function TradePanel({ s, e, c }: { s: Social; e: Economy; c: ContentText }) {
  const tr = s.trade;
  const partner = tr.partner.value;
  // The partner's item looked at, by uid: its lines are read from the table as it is now, never from a copy.
  const [viewUid, setViewUid] = useState<string | null>(null);
  if (!partner) return null;
  const mine = tr.mine.value;
  const theirs = tr.theirs.value;
  const view = e.tradeTheirs.value.find((it) => it?.uid === viewUid) ?? null;
  const bag = e.bag.value;
  const onTable = e.tradeMine.value;
  const offered = new Set(onTable.flatMap((it) => (it ? [it.uid] : [])));
  const full = offered.size >= onTable.length && onTable.length > 0;
  const canConfirm = mine.locked && theirs.locked && !mine.confirmed;
  const title = t('trade.title', { name: partner.name });
  return (
    <section class="plate mmo-panel wide mmo-trade" role="dialog" aria-label={title} data-testid="panel-trade">
      <header>
        <h2>{title}</h2>
        <Btn class="btn small" aria-label={t('trade.cancel')} data-act="trade-close" onClick={() => tr.cancel()}>
          ✕
        </Btn>
      </header>
      <div class="body">
        <div class="mmo-trade-sides">
          <div class="mmo-trade-side" data-side="mine">
            <h3>{t('trade.yours')}</h3>
            <SideState locked={mine.locked} confirmed={mine.confirmed} />
            <div class="mmo-grid">
              {onTable.map((it, i) => (
                <Cell
                  key={i}
                  item={it}
                  c={c}
                  on={false}
                  onClick={() => {
                    if (!it) return;
                    const slot = bagOf(bag, it.uid);
                    if (slot >= 0) tr.withdraw(slot);
                  }}
                />
              ))}
            </div>
            <div class="mmo-form">
              <input
                type="number"
                min="0"
                max={e.gold.value}
                class="price"
                data-testid="trade-gold"
                aria-label={t('trade.gold')}
                placeholder={t('trade.gold')}
                disabled={mine.locked}
                value={tr.goldDraft.value}
                onInput={(ev) => (tr.goldDraft.value = (ev.currentTarget as HTMLInputElement).value)}
                onKeyDown={(ev) => {
                  ev.stopPropagation();
                  if (ev.key === 'Enter') tr.setGold();
                }}
              />
              <Btn class="btn small" data-act="trade-gold" disabled={mine.locked} onClick={() => tr.setGold()}>
                {t('trade.setGold')}
              </Btn>
            </div>
            <small>{t('economy.gold', { gold: mine.gold })}</small>
          </div>
          <div class="mmo-trade-side" data-side="theirs">
            <h3>{partner.name}</h3>
            <SideState locked={theirs.locked} confirmed={theirs.confirmed} />
            <div class="mmo-grid">
              {e.tradeTheirs.value.map((it, i) => (
                <Cell
                  key={i}
                  item={it}
                  c={c}
                  on={!!it && viewUid === it.uid}
                  onClick={() => setViewUid(it && viewUid !== it.uid ? it.uid : null)}
                />
              ))}
            </div>
            <strong data-testid="trade-their-gold">{t('economy.gold', { gold: theirs.gold })}</strong>
          </div>
        </div>
        {view && (
          <div class="offer mmo-detail">
            <ItemLines item={view} c={c} worn={e.worn.value} />
          </div>
        )}
        <h3>{t('economy.bag')}</h3>
        <p class="mmo-hint">{t(mine.locked ? 'trade.hint.locked' : 'trade.hint.offer')}</p>
        <div class="mmo-grid">
          {bag.map((it, i) => {
            const bound = !!it && (it.flags & ITEM_BOUND) !== 0;
            const on = !!it && offered.has(it.uid);
            return (
              <Cell
                key={i}
                item={it}
                c={c}
                on={on}
                dim={bound || (full && !on)}
                onClick={() => {
                  if (!it || mine.locked) return;
                  if (on) tr.withdraw(i);
                  else if (!bound) tr.offer(i);
                }}
              />
            );
          })}
        </div>
        <p class="mmo-hint">{t('economy.gold', { gold: e.gold.value })}</p>
        <div class="mmo-actions">
          <Btn class={`btn small${mine.locked ? ' on' : ''}`} data-act="trade-lock" onClick={() => tr.lock()}>
            {t(mine.locked ? 'trade.unlock' : 'trade.lock')}
          </Btn>
          <Btn class="btn small primary" data-act="trade-confirm" disabled={!canConfirm} onClick={() => tr.confirm()}>
            {t('trade.confirm')}
          </Btn>
          <Btn class="btn small" data-act="trade-cancel" onClick={() => tr.cancel()}>
            {t('trade.cancel')}
          </Btn>
        </div>
      </div>
    </section>
  );
}

function AskDialog({ s }: { s: Social }) {
  const ask = s.trade.ask.value;
  if (!ask || s.trade.partner.value) return null;
  const title = t('trade.titleAsk');
  return (
    <div class="mmo-dialog" role="alertdialog" aria-label={title} data-testid="trade-ask">
      <div class="plate mmo-death-card">
        <h2>{title}</h2>
        <p>{t('trade.ask', { name: ask.name, seconds: s.trade.askS.value })}</p>
        <div class="mmo-actions">
          <Btn class="btn primary" data-act="yes" onClick={() => s.trade.answer(true)}>
            {t('trade.accept')}
          </Btn>
          <Btn class="btn" data-act="no" onClick={() => s.trade.answer(false)}>
            {t('trade.decline')}
          </Btn>
        </div>
      </div>
    </div>
  );
}

function Waiting({ s }: { s: Social }) {
  const asked = s.trade.asked.value;
  if (!asked || s.trade.partner.value) return null;
  return (
    <section class="plate small mmo-trade-wait" role="status" data-testid="trade-waiting">
      <span>{t('trade.waiting', { name: asked.name })}</span>
      <Btn class="btn small" data-act="trade-withdraw" onClick={() => s.trade.cancel()}>
        {t('trade.cancel')}
      </Btn>
    </section>
  );
}

/** The trade's dialog and table, while a zone is on screen. */
export function TradeOverlays({ s, e, content: c }: { s: Social; e: Economy; content: ContentText }) {
  if (hud.screen.value !== 'game') return null;
  return (
    <>
      <Waiting s={s} />
      <TradePanel s={s} e={e} c={c} />
      <AskDialog s={s} />
    </>
  );
}
