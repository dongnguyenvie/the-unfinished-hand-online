// The bag panel, paper doll, item compare, and shared bag grid / detail views.
import { content } from '@repo/contract';
import { useEffect, useRef, useState } from 'preact/hooks';

import { lang, t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import { askDoll, attachDoll, detachDoll, DOLL_STEP, dragDoll, resetDoll, turnDoll } from './doll-portrait';
import { Economy, ROLE, SHEET, type GearItem } from './economy';
import {
  Btn,
  Cell,
  EPanel,
  GemLine,
  ITEM_BOUND,
  ItemLines,
  MaterialList,
  MOUNT_SLOT,
  text,
  WORN_AT,
} from './economy-shared';
import { compareItems, EQUIP, fitsSlot, hasPower, isBroken, targetSlot, verdict, type StatDiff } from './item-compare';
import { formatValue } from './item-values';
import { touchMode } from './touch-mode';

export function Detail({
  e,
  c,
  shop,
  compare = false,
}: {
  e: Economy;
  c: ContentText;
  shop: boolean;
  compare?: boolean;
}) {
  const slot = e.picked.value;
  const item = slot < 0 ? null : slot < WORN_AT ? e.bag.value[slot] : e.worn.value[slot - WORN_AT];
  if (!item) {
    // An empty worn slot names itself in the touch sheet too: there is no hover to read the slot's name from.
    const empty = compare && slot >= WORN_AT;
    return (
      <p class={empty && touchMode.value ? 'mmo-hint mmo-detail mmo-sheet' : 'mmo-hint'}>
        {empty ? t('economy.doll.empty', { slot: slotName(slot - WORN_AT) }) : t('economy.bag.pick')}
      </p>
    );
  }
  const inBag = slot < WORN_AT;
  // On a touch screen the bag's detail is a sheet held to the bottom of the panel, so a tap shows it without a scroll.
  const sheet = compare && touchMode.value;
  return (
    <div
      class={sheet ? 'offer mmo-detail mmo-sheet' : 'offer mmo-detail'}
      data-testid={sheet ? 'bag-sheet' : undefined}
    >
      {compare && inBag ? <Compare e={e} c={c} item={item} /> : <ItemLines item={item} c={c} worn={e.worn.value} />}
      <div class="mmo-actions">
        {inBag ? (
          <>
            <Btn class="btn small primary" data-act="equip" onClick={() => e.equip(slot)}>
              {t('economy.equip')}
            </Btn>
            {!shop && (
              <>
                <Btn class="btn small" onClick={() => e.junk(slot, (item.flags & 2) === 0)}>
                  {t((item.flags & 2) === 0 ? 'economy.junk' : 'economy.unjunk')}
                </Btn>
                <Btn
                  class="btn small"
                  data-act="discard"
                  title={t((item.flags & ITEM_BOUND) !== 0 ? 'economy.discardBound' : 'economy.discardHint')}
                  onClick={() => e.discard(slot)}
                >
                  {t('economy.discard')}
                </Btn>
              </>
            )}
            {shop && e.role.value !== ROLE.jeweller && (
              <Btn class="btn small" data-act="sell" onClick={() => e.vendor(1, slot)}>
                {t('economy.sell', { gold: item.price })}
              </Btn>
            )}
          </>
        ) : (
          <Btn class="btn small" data-act="unequip" onClick={() => e.unequip(slot)}>
            {t('economy.unequip')}
          </Btn>
        )}
        {sheet && (
          <Btn class="btn small mmo-sheet-x" aria-label={t('social.close')} onClick={() => (e.picked.value = -1)}>
            ✕
          </Btn>
        )}
      </div>
    </div>
  );
}

// ---- Paper doll and compare (the bag panel) ---------------------------------------------------------

/** The worn slots down the doll's left and right sides (`EQUIP` rows); the mount sits under the figure, level with the
 *  boots and the weapon. */
const DOLL_LEFT = [EQUIP.helm, EQUIP.chest, EQUIP.gloves, EQUIP.legs, EQUIP.boots];
const DOLL_RIGHT = [EQUIP.amulet, EQUIP.ring1, EQUIP.ring2, EQUIP.offhand, EQUIP.mainhand];
const SLOT_WORD = [
  'helm',
  'chest',
  'gloves',
  'legs',
  'boots',
  'amulet',
  'ring1',
  'ring2',
  'mainhand',
  'offhand',
] as const;

function slotName(slot: number): string {
  const word = SLOT_WORD[slot];
  return word ? t(`economy.slot.${word}`) : t('economy.slot.mount');
}

/** The faint outline an empty worn slot shows, one per slot (24 × 24, stroked). */
const GHOST: readonly string[] = [
  'M5 16a7 7 0 0 1 14 0v3H5zM10 19v-4h4v4M12 6v3',
  'M8 4 4 8l3 3v9h10v-9l3-3-4-4h-2a2 2 0 0 1-4 0z',
  'M8 20v-7l-2-3 1-1 2 2V5h1.5v6V4H12v7V4.5h1.5V11V6H15v9l-2 5z',
  'M7 3h10l1 18h-4l-2-11-2 11H6z',
  'M8 3h5v10l6 3v4H6l1-4z',
  'M6 3c0 5 3 8 6 9 3-1 6-4 6-9M12 12l-3 4 3 5 3-5z',
  'M6 14a6 6 0 1 0 12 0a6 6 0 1 0-12 0M10 6l2-3 2 3-2 2z',
  'M6 14a6 6 0 1 0 12 0a6 6 0 1 0-12 0M10 6l2-3 2 3-2 2z',
  'M5 19 17 7l2-4-4 2L3 17zM4 14l6 6',
  'M12 3l7 3v6c0 5-4 8-7 9-3-1-7-4-7-9V6z',
];

function DollSlot({ e, c, slot, target }: { e: Economy; c: ContentText; slot: number; target: boolean }) {
  const item = e.worn.value[slot] ?? null;
  const at = WORN_AT + slot;
  const on = e.picked.value === at;
  const pick = (): void => {
    e.picked.value = on ? -1 : at;
  };
  if (item) {
    return (
      <span class={target ? 'mmo-doll-slot target' : 'mmo-doll-slot'}>
        <Cell item={item} c={c} on={on} onClick={pick} />
      </span>
    );
  }
  const name = slot === EQUIP.mount ? t('economy.slot.mount') : slotName(slot);
  return (
    <span class={target ? 'mmo-doll-slot target' : 'mmo-doll-slot'}>
      <Btn
        class={`mmo-cell empty mmo-ghost${slot === EQUIP.mount ? ' mmo-mount-slot' : ''}${on ? ' on' : ''}`}
        aria-pressed={on}
        aria-label={name}
        title={name}
        onClick={pick}
      >
        {GHOST[slot] && (
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d={GHOST[slot]} />
          </svg>
        )}
      </Btn>
    </span>
  );
}

/**
 * The hero as the world draws it, in the gear it wears (a picture the zone draws into the canvas, doll-portrait.ts).
 * Until the first picture, and where none can be drawn, a pencil sketch holding what the weapon and off-hand slots hold.
 */
function DollFigure({ worn }: { worn: readonly (GearItem | null)[] }) {
  const box = useRef<HTMLDivElement>(null);
  const [painted, setPainted] = useState(false);
  useEffect(() => {
    const el = box.current;
    const cv = el?.querySelector('canvas');
    if (!el || !cv) return;
    const fit = (): void => {
      const r = el.getBoundingClientRect();
      const dpr = Math.min(2, devicePixelRatio || 1);
      const w = Math.round(r.width * dpr);
      const h = Math.round(r.height * dpr);
      if (w < 1 || h < 1 || (cv.width === w && cv.height === h)) return;
      cv.width = w;
      cv.height = h;
      askDoll();
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(el);
    attachDoll(cv, () => setPainted(true));
    return () => {
      ro.disconnect();
      detachDoll(cv);
    };
  }, []);
  // The bag changed what is worn: the zone asks again when the hero's new look arrives.
  useEffect(askDoll, [worn]);
  // A drag across the picture turns the hero; a double click faces it back.
  const drag = useRef({ id: -1, x: 0 });
  const down = (ev: PointerEvent): void => {
    if (!painted || ev.button !== 0) return;
    drag.current.id = ev.pointerId;
    drag.current.x = ev.clientX;
    (ev.currentTarget as HTMLElement).setPointerCapture(ev.pointerId);
  };
  const move = (ev: PointerEvent): void => {
    const d = drag.current;
    if (ev.pointerId !== d.id) return;
    dragDoll(ev.clientX - d.x);
    d.x = ev.clientX;
  };
  const up = (ev: PointerEvent): void => {
    if (ev.pointerId === drag.current.id) drag.current.id = -1;
  };
  return (
    <div ref={box} class={painted ? 'mmo-doll-figure painted' : 'mmo-doll-figure'}>
      <DollSketch worn={worn} />
      <canvas
        width={0}
        height={0}
        aria-hidden="true"
        title={painted ? t('economy.doll.drag') : undefined}
        onPointerDown={down}
        onPointerMove={move}
        onPointerUp={up}
        onPointerCancel={up}
        onDblClick={resetDoll}
      />
      {painted && (
        <div class="turn">
          <button
            type="button"
            aria-label={t('economy.doll.left')}
            title={t('economy.doll.left')}
            onClick={() => turnDoll(-DOLL_STEP)}
          >
            ◀
          </button>
          <button
            type="button"
            aria-label={t('economy.doll.right')}
            title={t('economy.doll.right')}
            onClick={() => turnDoll(DOLL_STEP)}
          >
            ▶
          </button>
        </div>
      )}
    </div>
  );
}

function DollSketch({ worn }: { worn: readonly (GearItem | null)[] }) {
  return (
    <svg viewBox="0 0 120 170" aria-hidden="true">
      <ellipse class="shade" cx="60" cy="162" rx="34" ry="5" />
      <circle cx="60" cy="30" r="13" />
      {worn[EQUIP.helm] && <path d="M45 28a15 14 0 0 1 30 0z" />}
      <path class="hatch" d="M44 50q16-7 32 0l6 54H38z" />
      <path d="M44 53 32 88M76 53l10 32M47 104l-4 52M73 104l4 52" />
      {worn[EQUIP.offhand] && <ellipse cx="30" cy="92" rx="10" ry="13" />}
      {worn[EQUIP.mainhand] && <path class="weapon" d="M84 88l22-34M102 50l8 6-5 4z" />}
    </svg>
  );
}

function DollTotals({ e }: { e: Economy }) {
  const s = e.sheet.value;
  const n = (i: number): number => s[i] ?? 0;
  const pct = (v: number): string => formatValue(v, 'pct', lang, (x) => x);
  return (
    <dl class="mmo-doll-totals">
      <dt>{t('sheet.weapon')}</dt>
      <dd>
        {Math.round(n(SHEET.weaponMin))}–{Math.round(n(SHEET.weaponMax))}
      </dd>
      <dt>{t('sheet.armor')}</dt>
      <dd>{Math.round(n(SHEET.armor))}</dd>
      <dt>{t('sheet.critChance')}</dt>
      <dd>{pct(n(SHEET.critChance))}</dd>
      <dt>{t('hud.health')}</dt>
      <dd>{hud.maxHp.value}</dd>
    </dl>
  );
}

/** Worn gear placed on the body, Diablo style: a slot is where the piece is worn, the totals under the figure. */
function PaperDoll({ e, c }: { e: Economy; c: ContentText }) {
  const picked = e.picked.value;
  const bagItem = picked >= 0 && picked < WORN_AT ? e.bag.value[picked] : null;
  const target = bagItem ? targetSlot(bagItem, e.worn.value) : -1;
  const side = (slots: readonly number[]) =>
    slots.map((s) => <DollSlot key={s} e={e} c={c} slot={s} target={s === target} />);
  return (
    <div class="mmo-doll" data-testid="paper-doll">
      <div class="mmo-doll-side">{side(DOLL_LEFT)}</div>
      <div class="mmo-doll-mid">
        <DollFigure worn={e.worn.value} />
        <DollTotals e={e} />
      </div>
      <div class="mmo-doll-side">{side(DOLL_RIGHT)}</div>
      <div class="mmo-doll-mount">
        <DollSlot e={e} c={c} slot={EQUIP.mount} target={target === EQUIP.mount} />
      </div>
    </div>
  );
}

function diffName(f: StatDiff, c: ContentText): string {
  if (f.key === 'weapon') return t('economy.forge.damage');
  if (f.key === 'mount') return t('economy.compare.mount');
  const named = c[`stat.${f.key}.name`];
  if (named) return named;
  const affix = content.AFFIX_KEYS[f.affix];
  return affix
    ? text(c, `affix.${affix}.text`)
        .replace('{v}', '')
        .replace(/^\s*\+\s*/, '')
        .trim()
    : f.key;
}

function diffValue(f: StatDiff): string {
  const sign = (f.d[0] ?? 0) + (f.d[1] ?? 0) < 0 ? '−' : '+';
  const abs = f.d.map(Math.abs);
  if (f.key === 'weapon') return `${sign}${abs[0] ?? 0}–${abs[1] ?? 0}`;
  return sign + formatValue(abs[0] ?? 0, f.pct ? 'pct' : f.key === 'armor' ? 'int' : 'num', lang, (x) => x);
}

/** A bag item beside the worn one it would replace, and what changes, line by line. */
function Compare({ e, c, item }: { e: Economy; c: ContentText; item: GearItem }) {
  const slot = targetSlot(item, e.worn.value);
  const worn = slot >= 0 ? (e.worn.value[slot] ?? null) : null;
  const diffs = compareItems(item, worn);
  return (
    <>
      <div class="mmo-compare">
        <div>
          <small class="mmo-compare-tag">{t('economy.compare.bag')}</small>
          <ItemLines item={item} c={c} worn={e.worn.value} />
        </div>
        <div>
          <small class="mmo-compare-tag">{t('economy.compare.worn', { slot: slotName(slot) })}</small>
          {worn ? (
            <ItemLines item={worn} c={c} worn={e.worn.value} />
          ) : (
            <small class="mmo-hint">{t('economy.compare.empty')}</small>
          )}
        </div>
      </div>
      <div class="mmo-diff">
        <small class="mmo-compare-tag">{t('economy.compare.title')}</small>
        {worn && isBroken(worn) && <small class="down">{t('economy.compare.brokenWorn')}</small>}
        {diffs.length === 0 && <small>{t('economy.compare.same')}</small>}
        {diffs.map((f) => {
          const up = (f.d[0] ?? 0) + (f.d[1] ?? 0) > 0;
          return (
            <small key={f.key} class={up ? 'up' : 'down'}>
              {up ? '▲' : '▼'} {diffName(f, c)} {diffValue(f)}
            </small>
          );
        })}
        {(hasPower(item) || hasPower(worn)) && <small>{t('economy.compare.power')}</small>}
      </div>
    </>
  );
}

export function BagGrid({ e, c, doll = false }: { e: Economy; c: ContentText; doll?: boolean }) {
  const bag = e.bag.value;
  const worn = e.worn.value;
  const picked = e.picked.value;
  if (doll) {
    const filter = picked >= WORN_AT ? picked - WORN_AT : -1;
    return (
      <div class="mmo-doll-bag">
        <div>
          <h3>{t('economy.worn')}</h3>
          <PaperDoll e={e} c={c} />
        </div>
        <div>
          <h3>{t('economy.bag')}</h3>
          <div class="mmo-grid">
            {bag.map((it, i) => (
              <Cell
                key={i}
                item={it}
                c={c}
                on={picked === i}
                onClick={() => (e.picked.value = picked === i ? -1 : i)}
                onDblClick={() => it && e.equip(i)}
                dim={!!it && filter >= 0 && !fitsSlot(it, filter)}
                mark={it ? bagMark(it, worn) : 0}
              />
            ))}
          </div>
          <small class="mmo-hint">{t(touchMode.value ? 'economy.doll.hintTouch' : 'economy.doll.hint')}</small>
        </div>
      </div>
    );
  }
  return (
    <>
      <h3>{t('economy.worn')}</h3>
      <div class="mmo-grid">
        {worn.map((it, i) =>
          !it && i === MOUNT_SLOT ? (
            <span key={i} class="mmo-cell empty mmo-mount-slot" title={t('economy.slot.mount')} />
          ) : (
            <Cell key={i} item={it} c={c} on={picked === WORN_AT + i} onClick={() => (e.picked.value = WORN_AT + i)} />
          ),
        )}
      </div>
      <h3>{t('economy.bag')}</h3>
      <div class="mmo-grid">
        {bag.map((it, i) => (
          <Cell key={i} item={it} c={c} on={picked === i} onClick={() => (e.picked.value = i)} />
        ))}
      </div>
    </>
  );
}

/** ▲ or ▼ on a bag item when every number it changes goes the same way; nothing when mixed or a power is involved. */
function bagMark(item: GearItem, worn: readonly (GearItem | null)[]): -1 | 0 | 1 {
  const slot = targetSlot(item, worn);
  const on = slot >= 0 ? (worn[slot] ?? null) : null;
  // A unique power or an aspect is not a number: the mark would only weigh half of it.
  if (slot < 0 || hasPower(item) || hasPower(on)) return 0;
  return verdict(compareItems(item, on));
}

export function BagPanel({ e, c }: { e: Economy; c: ContentText }) {
  return (
    <EPanel e={e} title={t('economy.bag.title')} kind="bag">
      <p class="mmo-hint" id="gold-line">
        {t('economy.gold', { gold: e.gold.value })}
      </p>
      <BagGrid e={e} c={c} doll />
      <Detail e={e} c={c} shop={false} compare />
      <MaterialList e={e} c={c} />
      <GemLine e={e} c={c} />
      <div class="mmo-actions">
        <Btn class="btn small" data-act="sort" onClick={() => e.sort()}>
          {t('economy.sort')}
        </Btn>
      </div>
    </EPanel>
  );
}
