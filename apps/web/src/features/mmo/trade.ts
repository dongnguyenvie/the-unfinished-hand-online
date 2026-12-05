// Direct trade between two heroes of one zone (mmo.md §13.7, §16.2; P20): the ask, the open table and its steps, as
// signals for `trade-ui.tsx`. The table's items come in the gear stream (`Economy.tradeMine`, `tradeTheirs`); the rest
// comes from the `Trade` zone events, which go only to the two sides. Nothing here runs per frame but `frame`, which
// changes a signal at most once a second.
import { batch, signal } from '@preact/signals';
import type { ZoneAction } from '@repo/engine';

import { t, type MessageKey } from '../../shared/i18n';
import { showToast } from '../world/hud-store';

/** `ZoneEventKind::Trade`. */
export const ZEV_TRADE = 28;

/** `trade_event::OPENED`. */
export const TRADE_OPENED = 1;

/** `trade_event` (rb_sim_world::zone::systems::trade). */
const STEP = {
  asked: 0,
  opened: TRADE_OPENED,
  offer: 2,
  locked: 3,
  confirmed: 4,
  done: 5,
  cancelled: 6,
  refused: 7,
} as const;

/** `zone_trade` op codes. */
const OP = { open: 0, offer: 1, withdraw: 2, gold: 3, lock: 4, unlock: 5, confirm: 6, cancel: 7 } as const;

/** `TradeResult` names, by number, for the refusal and cancel lines (`trade.why.*`). */
const WHY = [
  'ok',
  'noPartner',
  'tooFar',
  'busy',
  'notTrading',
  'nothingThere',
  'bound',
  'tableFull',
  'locked',
  'notLocked',
  'noGold',
  'bagFull',
  'changed',
  'cancelled',
] as const;

/** An ask not answered within this long is put away (the server never expires it). */
const ASK_MS = 30_000;
/** Our own ask is withdrawn after this long: past the other side's dialog, with room for the network. */
const ASKED_MS = ASK_MS + 5000;

export interface TradeLink {
  send(action: ZoneAction): void;
  nameOf(slot: number): string;
  ownId(): number;
}

export interface TradeAsk {
  slot: number;
  name: string;
}

/** One side of the open table, as the events told it. */
export interface TradeSide {
  gold: number;
  locked: boolean;
  confirmed: boolean;
}

const IDLE_SIDE: TradeSide = { gold: 0, locked: false, confirmed: false };

export function whyLine(code: number): string {
  return t(`trade.why.${WHY[code] ?? 'cancelled'}` as MessageKey);
}

export class Trade {
  /** Someone asked us to trade, or null. */
  readonly ask = signal<TradeAsk | null>(null);
  readonly askS = signal(0);
  /** The other side of the open table, or null when no table is open. */
  readonly partner = signal<TradeAsk | null>(null);
  readonly mine = signal<TradeSide>(IDLE_SIDE);
  readonly theirs = signal<TradeSide>(IDLE_SIDE);
  /** The gold field, as typed. */
  readonly goldDraft = signal('');
  /** The hero we asked, while no table is open. */
  readonly asked = signal<TradeAsk | null>(null);

  private zone: TradeLink | null = null;
  private askUntil = 0;
  private askedUntil = 0;
  /** Lines for the chat log as well as the toast. */
  notice: (line: string) => void = (line) => showToast(line, '', 3);

  bind(zone: TradeLink): void {
    this.zone = zone;
    this.reset();
    this.ask.value = null;
  }

  unbind(): void {
    this.zone = null;
  }

  private reset(): void {
    batch(() => {
      this.partner.value = null;
      this.asked.value = null;
      this.mine.value = IDLE_SIDE;
      this.theirs.value = IDLE_SIDE;
      this.goldDraft.value = '';
    });
  }

  private send(op: number, value = 0): void {
    this.zone?.send({ kind: 'trade', op, value });
  }

  /** Asks the hero in wire slot `slot` to trade (the player menu). */
  request(slot: number, name: string): void {
    this.send(OP.open, slot);
    this.askedUntil = performance.now() + ASKED_MS;
    this.asked.value = { slot, name };
  }

  /** Answers the ask: accepting opens the table (our own `Open` back to them). */
  answer(accept: boolean): void {
    const a = this.ask.value;
    this.ask.value = null;
    if (a && accept) this.send(OP.open, a.slot);
  }

  offer(bag: number): void {
    this.send(OP.offer, bag);
  }

  withdraw(bag: number): void {
    this.send(OP.withdraw, bag);
  }

  /** Puts the typed gold on the table (empty or bad: 0). */
  setGold(): void {
    const n = Math.floor(Number(this.goldDraft.value));
    const gold = Number.isFinite(n) && n > 0 ? Math.min(n, 0xffffffff) : 0;
    if (gold !== this.mine.value.gold) this.send(OP.gold, gold);
  }

  lock(): void {
    this.send(this.mine.value.locked ? OP.unlock : OP.lock);
  }

  confirm(): void {
    this.send(OP.confirm);
  }

  /** Closes the table, or withdraws our ask. The panel goes at once: a table the server closed while the link was
   *  down sends no event again, and would otherwise stay up for good. */
  cancel(): void {
    this.send(OP.cancel);
    this.reset();
  }

  /** Per frame: the ask's countdown, and our own unanswered ask running out. */
  frame(now: number): void {
    const asked = this.asked.value;
    if (asked && !this.partner.value && now >= this.askedUntil) {
      this.notice(t('trade.noAnswer', { name: asked.name }));
      this.cancel();
    }
    if (!this.ask.value) return;
    const s = Math.ceil((this.askUntil - now) / 1000);
    if (s > 0) {
      if (this.askS.value !== s) this.askS.value = s;
    } else this.ask.value = null;
  }

  /** A `Trade` zone event; `a`, `b` carry an offer's gold (low and high 16 bits). */
  onEvent(flags: number, actor: number, other: number, value: number, a: number, b: number): void {
    const zone = this.zone;
    if (!zone) return;
    const own = zone.ownId();
    if (actor !== own && other !== own) return;
    const mine = actor === own;
    const name = zone.nameOf(mine ? other : actor);
    switch (value) {
      case STEP.asked:
        if (mine) {
          this.notice(t('trade.youAsked', { name }));
        } else {
          this.askUntil = performance.now() + ASK_MS;
          this.askS.value = ASK_MS / 1000;
          this.ask.value = { slot: actor, name };
          this.notice(t('trade.askedYou', { name }));
        }
        break;
      case STEP.opened:
        // One event per side; ours names the partner as `other`.
        if (!mine) break;
        this.reset();
        if (this.ask.value?.slot === other) this.ask.value = null;
        this.partner.value = { slot: other, name };
        this.notice(t('trade.opened', { name }));
        break;
      case STEP.offer: {
        const gold = (a & 0xffff) + (b & 0xffff) * 0x10000;
        batch(() => {
          // Any offer change unlocks both sides.
          const m = { ...this.mine.value, locked: false, confirmed: false };
          const o = { ...this.theirs.value, locked: false, confirmed: false };
          if (mine) m.gold = gold;
          else o.gold = gold;
          this.mine.value = m;
          this.theirs.value = o;
          if (mine) this.goldDraft.value = gold > 0 ? String(gold) : '';
        });
        break;
      }
      case STEP.locked:
        if (mine) this.mine.value = { ...this.mine.value, locked: true };
        else this.theirs.value = { ...this.theirs.value, locked: true };
        break;
      case STEP.confirmed:
        if (mine) this.mine.value = { ...this.mine.value, confirmed: true };
        else this.theirs.value = { ...this.theirs.value, confirmed: true };
        break;
      case STEP.done:
        if (!mine) break;
        this.reset();
        this.notice(t('trade.done', { name }));
        break;
      case STEP.cancelled:
        if (!mine) break;
        this.reset();
        this.notice(t('trade.cancelled', { name, why: whyLine(flags) }));
        break;
      case STEP.refused:
        if (!mine) break;
        // An ask to a hero already trading, or out of reach: nothing waits any more. And a table the server no
        // longer has (it closed while the link was down) goes.
        if (!this.partner.value) this.asked.value = null;
        else if (WHY[flags] === 'notTrading') this.reset();
        this.notice(t('trade.refused', { why: whyLine(flags) }));
        break;
    }
  }
}
