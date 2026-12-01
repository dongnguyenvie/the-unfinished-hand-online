// The bag, vendor and market panels (mmo.md §13, §17; P29), drawn with the vendored pencil sheets (`.plate`, `.btn`,
// `.offer`) and the `mmo-*` rules of mmo.css. They read only `Economy` signals; item words come from `content` text.
import { content, story } from '@repo/contract';
import { isWeapon, rarityClass, tierOf, upgradeGlow, type ItemRef } from '@repo/renderer-three/gear';
import type { ComponentChildren, JSX } from 'preact';
import { useEffect, useState } from 'preact/hooks';

import { lang, t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { hud } from '../world/hud-store';
import { itemIcon } from '../world/icons';
import { BAG_SLOTS, Economy, RARITY_CLASS, ROLE, type GearItem, type MarketTab, type ShopTab } from './economy';
import type { ItemView, ListingView, MailView } from './economy-api';
import { affixValue, formatValue, uniquePower, VALUE_FORMATS, type ValueFormat } from './item-values';
import {
  addSocketCost,
  affords,
  type Cost,
  GEM_COMBINE_COUNT,
  imprintCost,
  MAX_UPGRADE,
  rerollCost,
  unsocketGold,
  UPGRADE_CHANCE,
  UPGRADE_DROP_AT,
  UPGRADE_GATE_AT,
  UPGRADE_GATE_CHAPTER,
  UPGRADE_STAT_PCT,
  upgradeCost,
  upgradeGains,
  type UpgradeGain,
  wardId,
} from './forge-costs';

const NONE16 = 0xffff;
const MATERIAL_ROWS = 24;
const WORN_AT = BAG_SLOTS;
/** `EquipSlot::Mount`: the last worn slot. */
const MOUNT_SLOT = 10;

const blurAfterClick = (e: JSX.TargetedMouseEvent<HTMLButtonElement>): void => {
  // A focused button would take the next Space or Enter meant for the game.
  if (e.detail) e.currentTarget.blur();
};

export function Btn({ children, onClick, ...rest }: JSX.ButtonHTMLAttributes<HTMLButtonElement> & { onClick(): void }) {
  return (
    <button
      type="button"
      {...rest}
      onClick={(e) => {
        blurAfterClick(e);
        onClick();
      }}
    >
      {children}
    </button>
  );
}

// ---- Words --------------------------------------------------------------------------------------

function text(c: ContentText, key: string): string {
  return c[key] ?? key;
}

function itemName(i: GearItem, c: ContentText): string {
  const unique = i.unique !== NONE16 ? content.UNIQUE_KEYS[i.unique] : undefined;
  const base = unique
    ? text(c, `unique.${unique}.name`)
    : text(c, `item_base.${content.ITEM_BASE_KEYS[i.base] ?? ''}.name`);
  return i.upgrade > 0 ? `${base} +${i.upgrade}` : base;
}

function affixLine(a: { id: number; value: number }, c: ContentText): string {
  const key = content.AFFIX_KEYS[a.id] ?? '';
  return text(c, `affix.${key}.text`).replace('{v}', affixValue(a.id, a.value, lang));
}

function gemName(id: number, c: ContentText): string {
  return id === NONE16 ? t('economy.socket.empty') : text(c, `gem.${content.GEM_KEYS[id] ?? ''}.name`);
}

function rarityName(r: number): string {
  return t(`economy.rarity.${Math.min(4, r)}` as 'economy.rarity.0');
}

// ---- Items ----------------------------------------------------------------------------------------

/** What the icon and the mesh of a bag, worn or stock item are drawn from. */
function refOf(i: GearItem): ItemRef {
  return { base: i.base, unique: i.unique === NONE16 ? -1 : i.unique, tier: tierOf(i.ilvl) };
}

/** The same for a market or mail item, which names its rows by key. */
function viewRef(i: ItemView): ItemRef {
  const unique = i.uniqueId ? ((content.UNIQUE as Readonly<Record<string, number>>)[i.uniqueId] ?? -1) : -1;
  const base = (content.ITEM_BASE as Readonly<Record<string, number>>)[i.base] ?? -1;
  return { base, unique, tier: tierOf(i.ilvl) };
}

/** A set piece reads green, whatever its rarity. */
function rarityStyle(rarity: number, unique: number): string {
  return rarityClass(rarity, unique) > 4 ? 'rar-set' : `rar-${RARITY_CLASS[Math.min(4, rarity)]}`;
}

function ItemIcon({ item, rarity, upgrade = 0 }: { item: ItemRef; rarity: number; upgrade?: number }) {
  // A weapon from +5 glows as it does in the hero's hand (gear/pass.ts): `glow-1` faint, `glow-2` strong.
  const glow = upgrade > 0 && isWeapon(item) ? upgradeGlow(upgrade) : 0;
  // Built once per look (icons.ts keeps them); the markup is ours, never a player's text.
  return (
    <span
      class={glow ? `mmo-icon glow-${glow}` : 'mmo-icon'}
      dangerouslySetInnerHTML={{ __html: itemIcon(item, rarity) }}
    />
  );
}

/** A unique's power in words, its value filled in. */
function powerLine(unique: string, value: number, format: ValueFormat, c: ContentText): string {
  const seconds = (n: string): string => t('economy.item.seconds', { n });
  return text(c, `unique.${unique}.power`).replace('{v}', formatValue(value, format, lang, seconds));
}

/** A set: its name, the pieces worn, and each bonus, bright when reached. */
function SetLines({ unique, worn, c }: { unique: number; worn: readonly (GearItem | null)[]; c: ContentText }) {
  const set = content.UNIQUE_ART[unique]?.set ?? -1;
  const art = content.ITEM_SET_ART[set];
  if (!art) return null;
  const key = content.ITEM_SET_KEYS[set] ?? '';
  const have = art.pieces.filter((u) => worn.some((w) => w && w.unique === u && w.durability > 0)).length;
  return (
    <>
      <small class="rar-set">
        {t('economy.set.line', { name: text(c, `item_set.${key}.name`), have, total: art.pieces.length })}
      </small>
      {art.bonuses.map((need, n) => (
        <small key={need} class={have >= need ? 'rar-set' : 'off'}>
          {t('economy.set.bonus', { n: need })} {text(c, `item_set.${key}.bonus.${n}`)}
        </small>
      ))}
    </>
  );
}

/** Whether the item is a mount (§13.3): its line is the speed bonus, out of combat only. */
function isMount(i: GearItem): boolean {
  return content.ITEM_BASE_ART[i.base]?.slot === 'mount';
}

function mountPct(i: GearItem): number {
  return Math.round((content.MOUNT_SPEED[i.rarity] ?? 0) * 100);
}

function gainName(g: UpgradeGain, c: ContentText): string {
  if (g.stat === 'dmg') return t('economy.forge.damage');
  return text(c, `stat.${g.stat === 'armor' ? 'armor' : (content.STAT_KEYS[g.stat] ?? '')}.name`);
}

function gainNumber(g: UpgradeGain, v: number): string {
  return formatValue(v, g.pct ? 'pct' : g.stat === 'armor' ? 'int' : 'num', lang, (n) => n);
}

function gainValues(g: UpgradeGain, vals: readonly number[]): string {
  if (g.stat === 'dmg') return `${vals[0] ?? 0}–${vals[1] ?? 0}`;
  return gainNumber(g, vals[0] ?? 0);
}

/** What `to` adds over `from`, in points: `+15–23`, `+3,2 %`. */
function gainDiff(g: UpgradeGain, from: readonly number[], to: readonly number[]): string {
  const d = (i: number): number => (to[i] ?? 0) - (from[i] ?? 0);
  const signed = (v: number, s: string): string => (v < 0 ? s : `+${s}`);
  if (g.stat === 'dmg') return signed(d(0), `${d(0)}–${d(1)}`);
  return signed(d(0), gainNumber(g, d(0)));
}

/**
 * The base numbers the item's level and upgrade scale (weapon damage, armor, implicits), each with what the upgrade
 * adds in points; hovering a line shows its value at +0.
 */
function BaseLines({ item, c }: { item: GearItem; c: ContentText }) {
  const gains = upgradeGains(item.base, item.ilvl, item.upgrade);
  if (gains.length === 0) return null;
  const up = item.upgrade;
  return (
    <>
      {up > 0 && (
        <small class="mmo-upgrade">
          {t('economy.item.upgrade', { n: up, p: Math.round(UPGRADE_STAT_PCT * 100 * up) })}
        </small>
      )}
      {gains.map((g) => (
        <small
          key={String(g.stat)}
          class="mmo-base"
          title={up > 0 ? t('economy.item.atZero', { v: gainValues(g, g.base) }) : undefined}
        >
          {gainName(g, c)} {gainValues(g, g.now)}
          {up > 0 && <b> ({gainDiff(g, g.base, g.now)})</b>}
        </small>
      ))}
    </>
  );
}

export function ItemLines({ item, c, worn }: { item: GearItem; c: ContentText; worn: readonly (GearItem | null)[] }) {
  const unique = item.unique !== NONE16 ? content.UNIQUE_KEYS[item.unique] : undefined;
  return (
    <div class="mmo-item">
      <ItemIcon item={refOf(item)} rarity={item.rarity} upgrade={item.upgrade} />
      <strong class={rarityStyle(item.rarity, refOf(item).unique)}>{itemName(item, c)}</strong>
      <small>
        {rarityName(item.rarity)} · {t('economy.item.level', { n: item.ilvl })}
        {item.quality > 0 ? ` · ${t(`economy.quality.${item.quality}` as 'economy.quality.1')}` : ''}
      </small>
      <BaseLines item={item} c={c} />
      {item.affixes.map((a, i) => (
        <small key={i} class={a.greater ? 'greater' : ''}>
          {affixLine(a, c)}
        </small>
      ))}
      {item.aspect !== NONE16 && <small>{text(c, `aspect.${content.ASPECT_KEYS[item.aspect] ?? ''}.name`)}</small>}
      {unique && (
        <>
          <small>{powerLine(unique, item.aspectValue, VALUE_FORMATS[item.valueFormat] ?? 'num', c)}</small>
          <small class="flavor">{text(c, `unique.${unique}.flavor`)}</small>
          <SetLines unique={item.unique} worn={worn} c={c} />
        </>
      )}
      {item.sockets > 0 && (
        <small>
          {t('economy.item.sockets')}: {item.gems.map((g) => gemName(g, c)).join(' · ')}
        </small>
      )}
      {isMount(item) ? (
        <small class="mmo-mount">{t('economy.item.mount', { pct: mountPct(item) })}</small>
      ) : (
        <small>{t('economy.item.durability', { n: item.durability })}</small>
      )}
    </div>
  );
}

export function Cell({
  item,
  c,
  on,
  onClick,
}: {
  item: GearItem | null;
  c: ContentText;
  on: boolean;
  onClick(): void;
}) {
  if (!item) return <span class="mmo-cell empty" aria-hidden="true" />;
  return (
    <Btn
      class={`btn small mmo-cell ${rarityStyle(item.rarity, refOf(item).unique)} ${on ? 'on' : ''}`}
      aria-pressed={on}
      aria-label={itemName(item, c)}
      title={itemName(item, c)}
      onClick={onClick}
    >
      <ItemIcon item={refOf(item)} rarity={item.rarity} upgrade={item.upgrade} />
      {item.sockets > 0 && <i class="mmo-pip">{item.sockets}</i>}
      {(item.flags & 2) !== 0 && <i class="mmo-junk">✕</i>}
    </Btn>
  );
}

export function EPanel({
  e,
  title,
  id,
  children,
}: {
  e: Economy;
  title: string;
  id?: string;
  children: ComponentChildren;
}) {
  return (
    <section class="plate mmo-panel wide" role="dialog" aria-label={title} data-testid={id ? `panel-${id}` : undefined}>
      <header>
        <h2>{title}</h2>
        <Btn class="btn small" aria-label={t('social.close')} onClick={() => e.close()}>
          ✕
        </Btn>
      </header>
      <div class="body">{children}</div>
    </section>
  );
}

// ---- Bag --------------------------------------------------------------------------------------------

function Detail({ e, c, shop }: { e: Economy; c: ContentText; shop: boolean }) {
  const slot = e.picked.value;
  const item = slot < 0 ? null : slot < WORN_AT ? e.bag.value[slot] : e.worn.value[slot - WORN_AT];
  if (!item) return <p class="mmo-hint">{t('economy.bag.pick')}</p>;
  const inBag = slot < WORN_AT;
  return (
    <div class="offer mmo-detail">
      <ItemLines item={item} c={c} worn={e.worn.value} />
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
                <Btn class="btn small" onClick={() => e.discard(slot)}>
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
      </div>
    </div>
  );
}

function BagGrid({ e, c }: { e: Economy; c: ContentText }) {
  const bag = e.bag.value;
  const worn = e.worn.value;
  const picked = e.picked.value;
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

function BagPanel({ e, c }: { e: Economy; c: ContentText }) {
  return (
    <EPanel e={e} title={t('economy.bag.title')}>
      <p class="mmo-hint" id="gold-line">
        {t('economy.gold', { gold: e.gold.value })}
      </p>
      <BagGrid e={e} c={c} />
      <MaterialList e={e} c={c} />
      <GemLine e={e} c={c} />
      <Detail e={e} c={c} shop={false} />
      <div class="mmo-actions">
        <Btn class="btn small" data-act="sort" onClick={() => e.sort()}>
          {t('economy.sort')}
        </Btn>
      </div>
    </EPanel>
  );
}

// ---- Vendor and crafting ------------------------------------------------------------------------------

const SHOP_TABS: ShopTab[] = ['buy', 'sell', 'craft'];

function Stock({ e, c }: { e: Economy; c: ContentText }) {
  const stock = e.stock.value;
  const back = e.buyback.value;
  const rows = stock.flatMap((it, i) => (it ? [{ it, i }] : []));
  return (
    <>
      {rows.length === 0 && <p class="mmo-hint">{t('economy.shop.empty')}</p>}
      {rows.map(({ it, i }) => (
        <div class="offer" key={i}>
          <ItemLines item={it} c={c} worn={e.worn.value} />
          <Btn class="btn small primary" data-act="buy" data-slot={i} onClick={() => e.vendor(0, i)}>
            {t('economy.buy', { gold: it.price })}
          </Btn>
        </div>
      ))}
      {back.some(Boolean) && <h3>{t('economy.buyback')}</h3>}
      {back.flatMap((it, i) =>
        it
          ? [
              <div class="offer" key={`b${i}`}>
                <ItemLines item={it} c={c} worn={e.worn.value} />
                <Btn class="btn small" onClick={() => e.vendor(4, i)}>
                  {t('economy.buy', { gold: it.price })}
                </Btn>
              </div>,
            ]
          : [],
      )}
    </>
  );
}

function SellTab({ e, c }: { e: Economy; c: ContentText }) {
  return (
    <>
      <BagGrid e={e} c={c} />
      <Detail e={e} c={c} shop />
      <div class="mmo-actions">
        <Btn class="btn small" data-act="sell-junk" onClick={() => e.vendor(2)}>
          {t('economy.sellJunk')}
        </Btn>
        <Btn class="btn small" onClick={() => e.vendor(3)}>
          {t('economy.sellMaterials')}
        </Btn>
        <Btn class="btn small" data-act="repair-all" onClick={() => e.vendor(6)}>
          {t('economy.repairAll')}
        </Btn>
      </div>
    </>
  );
}

// ---- Forge (smith) and gems (jeweller), mmo.md §13.6 --------------------------------------------------

function matName(id: number, c: ContentText): string {
  return text(c, `material.${content.MATERIAL_KEYS[id] ?? ''}.name`);
}

/** A price in gold and materials, each part marked short when the purse or the bag lacks it. */
function CostLine({ cost, e, c }: { cost: Cost; e: Economy; c: ContentText }) {
  const have = e.counts.value.materials;
  const parts = cost.mats.filter((m) => m.n > 0);
  return (
    <small class="mmo-cost">
      <span class={e.gold.value < cost.gold ? 'short' : ''}>{t('economy.cost.gold', { gold: cost.gold })}</span>
      {parts.map((m) => (
        <span key={m.id} class={(have[m.id] ?? 0) < m.n ? 'short' : ''}>
          {matName(m.id, c)} {have[m.id] ?? 0}/{m.n}
        </span>
      ))}
    </small>
  );
}

/** Rarity rows that take an imprint (Rare, Legendary), as the server's `run_imprint`. */
const RARE = 2;
const LEGENDARY = 3;

/** Whether codex aspect `aspect` fits item base `base` for class row `cls` (the server's slot and class checks). */
function aspectFits(aspect: number, base: number, cls: number): boolean {
  const fit = content.ASPECT_FIT[aspect];
  const slot = content.ITEM_BASE_ART[base]?.slot;
  return !!fit && !!slot && fit.slots.includes(slot) && (fit.classes.length === 0 || fit.classes.includes(cls));
}

function aspectName(aspect: number, c: ContentText): string {
  return text(c, `aspect.${content.ASPECT_KEYS[aspect] ?? ''}.name`);
}

/** The bag item the forge works on; a worn pick asks to take it off first. */
function forgeItem(e: Economy): { slot: number; item: GearItem | null; worn: boolean } {
  const slot = e.picked.value;
  if (slot >= WORN_AT) return { slot, item: null, worn: true };
  return { slot, item: slot >= 0 ? (e.bag.value[slot] ?? null) : null, worn: false };
}

/** Whether this character finished chapter row `chapter`: the quest that sets its done flag is in the journal. */
function chapterDone(e: Economy, chapter: number): boolean {
  const quest = content.CHAPTER_DONE_QUEST[chapter] ?? -1;
  return quest >= 0 && e.storyDone.value.has(quest);
}

/** The chapter row whose done flag opens re-inking to `UPGRADE_GATE_AT`, or -1 (then the gate is open, as the sim). */
const UPGRADE_GATE_ROW = story.CHAPTER_NUMBERS.indexOf(UPGRADE_GATE_CHAPTER - 1);

/** What the next level adds: each level scales the base numbers (damage, armor, implicits), not the affixes. */
function UpgradeGains({ c, item }: { c: ContentText; item: GearItem }) {
  const gains = upgradeGains(item.base, item.ilvl, item.upgrade);
  if (gains.length === 0) return null;
  return (
    <>
      <small>{t('economy.forge.gainHint', { p: Math.round(UPGRADE_STAT_PCT * 100) })}</small>
      <ul class="mmo-forge-gains">
        {gains.map((g) => (
          <li key={String(g.stat)}>
            <small>
              {gainName(g, c)}
              {': '}
              {gainValues(g, g.now)} → <b>{gainValues(g, g.next)}</b> ({gainDiff(g, g.now, g.next)})
            </small>
          </li>
        ))}
      </ul>
    </>
  );
}

function UpgradeBox({ e, c, slot, item }: { e: Economy; c: ContentText; slot: number; item: GearItem }) {
  const note = e.forgeNote.value;
  const last = note && note.uid === item.uid ? note : null;
  const lastLine = last
    ? t(
        last.after > last.before
          ? 'economy.forge.held'
          : last.after < last.before
            ? 'economy.forge.dropped'
            : 'economy.forge.failed',
        {
          n: last.after,
        },
      )
    : '';
  if (item.upgrade >= MAX_UPGRADE) {
    return (
      <div class="mmo-forge-box">
        <h4>{t('economy.upgrade')}</h4>
        {last && <small class="mmo-forge-note held">{lastLine}</small>}
        <small>{t('economy.forge.max')}</small>
      </div>
    );
  }
  const next = item.upgrade + 1;
  const cost = upgradeCost(next, item.ilvl);
  const risky = item.upgrade >= UPGRADE_DROP_AT;
  const ward = wardId();
  const wards = e.counts.value.materials[ward] ?? 0;
  const gated = next >= UPGRADE_GATE_AT && UPGRADE_GATE_ROW >= 0 && !chapterDone(e, UPGRADE_GATE_ROW);
  const can = !gated && affords(cost, e.gold.value, e.counts.value.materials);
  return (
    <div class="mmo-forge-box">
      <h4>
        {t('economy.forge.upgradeTo', { n: next })}{' '}
        <span class={`mmo-chance ${(UPGRADE_CHANCE[item.upgrade] ?? 0) < 100 ? 'risk' : ''}`}>
          {t('economy.forge.chance', { p: UPGRADE_CHANCE[item.upgrade] ?? 0 })}
        </span>
      </h4>
      {last && <small class={`mmo-forge-note ${last.after > last.before ? 'held' : 'lost'}`}>{lastLine}</small>}
      <UpgradeGains c={c} item={item} />
      <CostLine cost={cost} e={e} c={c} />
      {gated && <small class="mmo-warn">{t('economy.forge.gate')}</small>}
      {risky && <small class="mmo-warn">{t('economy.forge.dropWarn', { n: item.upgrade - 1 })}</small>}
      {risky && <small>{t('economy.forge.wardHint', { name: matName(ward, c), n: wards })}</small>}
      <div class="mmo-actions">
        <Btn class="btn small primary" data-act="upgrade" disabled={!can} onClick={() => e.craft(4, slot, 0)}>
          {t('economy.upgrade')}
        </Btn>
        {risky && (
          <Btn
            class="btn small"
            data-act="upgrade-ward"
            disabled={!can || wards < 1}
            onClick={() => e.craft(4, slot, 1)}
          >
            {t('economy.upgradeWard')}
          </Btn>
        )}
      </div>
    </div>
  );
}

function RerollBox({ e, c, slot, item }: { e: Economy; c: ContentText; slot: number; item: GearItem }) {
  const cost = item.unique === NONE16 ? rerollCost(item.rarity, item.ilvl, item.rerollCount) : null;
  if (!cost || item.affixes.length === 0) {
    return (
      <div class="mmo-forge-box">
        <h4>{t('economy.forge.reroll')}</h4>
        <small>{t('economy.forge.noReroll')}</small>
      </div>
    );
  }
  const can = affords(cost, e.gold.value, e.counts.value.materials);
  return (
    <div class="mmo-forge-box">
      <h4>{t('economy.forge.reroll')}</h4>
      <small>{t('economy.forge.rerollHint')}</small>
      <CostLine cost={cost} e={e} c={c} />
      {item.affixes.map((a, i) => {
        const locked = item.rerollSlot >= 0 && item.rerollSlot !== i;
        return (
          <div class="mmo-affix-row" key={i}>
            <small class={a.greater ? 'greater' : ''}>{affixLine(a, c)}</small>
            {locked ? (
              <small class="off">{t('economy.forge.locked')}</small>
            ) : (
              <Btn class="btn small" data-act="reroll" disabled={!can} onClick={() => e.craft(3, slot, i)}>
                {t('economy.forge.reroll')}
              </Btn>
            )}
          </div>
        );
      })}
    </div>
  );
}

/** A recipe's craft button, or one per fitting codex aspect when the recipe takes one. */
function RecipeCraft({ e, c, id, can }: { e: Economy; c: ContentText; id: number; can: boolean }) {
  if (!content.RECIPE_ASPECT[id]) {
    return (
      <Btn class="btn small" data-act="craft" disabled={!can} onClick={() => e.craft(1, id, NONE16)}>
        {t('economy.craft')}
      </Btn>
    );
  }
  const base = content.RECIPE_BASE[id] ?? -1;
  const fits = e.codex.value.filter((a) => aspectFits(a, base, e.classRow));
  if (fits.length === 0) return <small class="mmo-hint">{t('economy.codex.needs')}</small>;
  return (
    <div class="mmo-actions">
      {fits.map((a) => (
        <Btn class="btn small" key={a} data-act="craft" disabled={!can} onClick={() => e.craft(1, id, a)}>
          {t('economy.craftWith', { aspect: aspectName(a, c) })}
        </Btn>
      ))}
    </div>
  );
}

type RecipeRow = (typeof content.RECIPE_COST)[number];

/** Why recipe `r` cannot be crafted yet (the chapter it waits for, its house or reputation), or null. The server
 *  checks the same in `crafting.rs`; a house not read yet locks nothing here. */
function recipeLock(e: Economy, c: ContentText, r: RecipeRow): string | null {
  if (r.chapter >= 0) {
    if (!chapterDone(e, r.chapter)) {
      return t('economy.forge.chapter', {
        n: story.CHAPTER_NUMBERS[r.chapter] ?? 0,
        name: text(c, `chapter.${content.CHAPTER_KEYS[r.chapter] ?? ''}.name`),
      });
    }
  }
  const house = r.house >= 0 ? content.HOUSE_KEYS[r.house] : undefined;
  const mine = e.myHouse.value;
  if (house && mine !== undefined && (mine?.house !== house || mine.reputation < r.minRep)) {
    return t('economy.forge.house', { house: text(c, `house.${house}.name`), rep: r.minRep });
  }
  return null;
}

function RecipeList({ e, c }: { e: Economy; c: ContentText }) {
  return (
    <div class="mmo-list">
      {content.RECIPE_KEYS.map((key, id) => {
        const r = content.RECIPE_COST[id];
        if (!r) return null;
        const cost: Cost = { gold: r.gold, mats: r.materials.map(([m, n]) => ({ id: m, n })) };
        const house = r.house >= 0 ? content.HOUSE_KEYS[r.house] : undefined;
        const lock = recipeLock(e, c, r);
        return (
          <div class="offer mmo-recipe-row" key={key} data-recipe={key}>
            <div class="mmo-item">
              <strong class="mmo-recipe">
                <ItemIcon item={{ base: content.RECIPE_BASE[id] ?? -1, unique: -1, tier: 0 }} rarity={0} />
                {text(c, `recipe.${key}.name`)}
              </strong>
              <CostLine cost={cost} e={e} c={c} />
              {lock ? (
                <small class="off" data-lock="">
                  {lock}
                </small>
              ) : (
                house && (
                  <small class="mmo-hint">
                    {t('economy.forge.house', { house: text(c, `house.${house}.name`), rep: r.minRep })}
                  </small>
                )
              )}
            </div>
            {lock ? (
              <small class="off">{t('economy.forge.locked')}</small>
            ) : (
              <RecipeCraft e={e} c={c} id={id} can={affords(cost, e.gold.value, e.counts.value.materials)} />
            )}
          </div>
        );
      })}
    </div>
  );
}

function MaterialList({ e, c }: { e: Economy; c: ContentText }) {
  const mats = e.counts.value.materials.flatMap((n, id) => (n > 0 ? [{ id, n }] : [])).slice(0, MATERIAL_ROWS);
  return (
    <>
      <h3>{t('economy.materials')}</h3>
      <p class="mmo-hint">
        {mats.length === 0 ? t('economy.none') : mats.map((m) => `${matName(m.id, c)} ×${m.n}`).join(' · ')}
      </p>
    </>
  );
}

/** The gems held, one line (the bag; combining them is at the jeweller). */
function GemLine({ e, c }: { e: Economy; c: ContentText }) {
  const gems = e.counts.value.gems.flatMap((n, id) => (n > 0 ? [{ id, n }] : []));
  return (
    <>
      <h3>{t('economy.jewel.gems')}</h3>
      <p class="mmo-hint">
        {gems.length === 0 ? t('economy.jewel.noGems') : gems.map((g) => `${gemName(g.id, c)} ×${g.n}`).join(' · ')}
      </p>
    </>
  );
}

/** One button per codex aspect the picked rare or legendary can take; nothing when none fits. */
function ImprintBox({ e, c, slot, item }: { e: Economy; c: ContentText; slot: number; item: GearItem }) {
  if (item.unique !== NONE16 || (item.rarity !== RARE && item.rarity !== LEGENDARY)) return null;
  const fits = e.codex.value.filter((a) => a !== item.aspect && aspectFits(a, item.base, e.classRow));
  if (fits.length === 0) return null;
  const cost = imprintCost(item.rarity, item.ilvl);
  const can = affords(cost, e.gold.value, e.counts.value.materials);
  return (
    <div class="mmo-forge-box">
      <h4>{t('economy.imprint')}</h4>
      <CostLine cost={cost} e={e} c={c} />
      <div class="mmo-actions">
        {fits.map((a) => (
          <Btn class="btn small" key={a} data-act="imprint" disabled={!can} onClick={() => e.craft(2, slot, a)}>
            {aspectName(a, c)}
          </Btn>
        ))}
      </div>
    </div>
  );
}

function ForgeTab({ e, c }: { e: Economy; c: ContentText }) {
  const { slot, item, worn } = forgeItem(e);
  const codex = e.codex.value;
  // Salvage breaks the item for good: the first click asks, the second (on the same item) does it.
  const [armed, setArmed] = useState('');
  const asking = !!item && armed === item.uid;
  return (
    <>
      <BagGrid e={e} c={c} />
      {item ? (
        <div class="offer mmo-detail mmo-forge">
          <ItemLines item={item} c={c} worn={e.worn.value} />
          <UpgradeBox e={e} c={c} slot={slot} item={item} />
          <RerollBox e={e} c={c} slot={slot} item={item} />
          <ImprintBox e={e} c={c} slot={slot} item={item} />
          <div class="mmo-forge-box">
            <h4>{t('economy.salvage')}</h4>
            {item.gems.some((g) => g !== NONE16) && <small>{t('economy.forge.salvageGems')}</small>}
            {asking && <small class="mmo-warn">{t('economy.forge.salvageAsk')}</small>}
            <div class="mmo-actions">
              <Btn
                class={`btn small ${asking ? 'primary' : ''}`}
                data-act={asking ? 'salvage-confirm' : 'salvage'}
                onClick={() => {
                  if (!asking) return setArmed(item.uid);
                  setArmed('');
                  e.craft(0, slot);
                }}
              >
                {t(asking ? 'economy.forge.salvageConfirm' : 'economy.salvage')}
              </Btn>
              {asking && (
                <Btn class="btn small" data-act="salvage-cancel" onClick={() => setArmed('')}>
                  {t('economy.forge.salvageCancel')}
                </Btn>
              )}
            </div>
          </div>
        </div>
      ) : (
        <p class="mmo-hint">{t(worn ? 'economy.forge.wornHint' : 'economy.forge.pickHint')}</p>
      )}
      <h3>{t('economy.recipes')}</h3>
      <RecipeList e={e} c={c} />
      <h3>{t('economy.codex')}</h3>
      <p class="mmo-hint" data-codex={codex.length}>
        {codex.length === 0 ? t('economy.codex.empty') : codex.map((a) => aspectName(a, c)).join(' · ')}
      </p>
      <MaterialList e={e} c={c} />
    </>
  );
}

function GemList({ e, c }: { e: Economy; c: ContentText }) {
  const owned = e.counts.value.gems.flatMap((n, id) => (n > 0 ? [{ id, n }] : []));
  if (owned.length === 0) return <p class="mmo-hint">{t('economy.jewel.noGems')}</p>;
  return (
    <div class="mmo-list">
      {owned.map(({ id, n }) => {
        const g = content.GEM_COMBINE[id];
        const next = g && g.next >= 0 ? g.next : -1;
        return (
          <div class="offer mmo-recipe-row" key={id}>
            <div class="mmo-item">
              <strong>
                {gemName(id, c)} ×{n}
              </strong>
              {next >= 0 && g && (
                <small class="mmo-cost">
                  <span class={e.gold.value < g.gold ? 'short' : ''}>{t('economy.cost.gold', { gold: g.gold })}</span>
                  <span class={n < GEM_COMBINE_COUNT ? 'short' : ''}>
                    {gemName(id, c)} {n}/{GEM_COMBINE_COUNT}
                  </span>
                </small>
              )}
            </div>
            {next >= 0 && g && (
              <Btn
                class="btn small"
                data-act="combine"
                disabled={n < GEM_COMBINE_COUNT || e.gold.value < g.gold}
                onClick={() => e.craft(8, id)}
              >
                {t('economy.jewel.combine', { name: gemName(next, c) })}
              </Btn>
            )}
          </div>
        );
      })}
    </div>
  );
}

function JewelTab({ e, c }: { e: Economy; c: ContentText }) {
  const { slot, item, worn } = forgeItem(e);
  const gems = e.counts.value.gems;
  const owned = gems.flatMap((n, id) => (n > 0 ? [{ id, n }] : []));
  // The sim's `max_sockets_for`, capped at the item's three socket words.
  const socketCap = item ? Math.min(3, content.ITEM_BASE_SOCKETS[item.base] ?? 0) : 0;
  const full = !!item && item.sockets >= socketCap;
  return (
    <>
      <BagGrid e={e} c={c} />
      {item ? (
        <div class="offer mmo-detail mmo-forge">
          <ItemLines item={item} c={c} worn={e.worn.value} />
          <div class="mmo-forge-box">
            <h4>{t('economy.addSocket')}</h4>
            <small>{t('economy.jewel.sockets', { n: item.sockets, max: socketCap })}</small>
            {full ? (
              <small class="mmo-warn">{t('economy.jewel.full')}</small>
            ) : (
              <CostLine cost={addSocketCost(item.ilvl)} e={e} c={c} />
            )}
            <div class="mmo-actions">
              <Btn
                class="btn small primary"
                data-act="add-socket"
                disabled={full || !affords(addSocketCost(item.ilvl), e.gold.value, e.counts.value.materials)}
                onClick={() => e.craft(5, slot)}
              >
                {t('economy.addSocket')}
              </Btn>
            </div>
          </div>
          {item.gems.map((g, s) => (
            <div class="mmo-forge-box" key={s}>
              <h4>
                {t('economy.socket.n', { n: s + 1 })}: {gemName(g, c)}
              </h4>
              {g !== NONE16 ? (
                <>
                  <small class="mmo-cost">
                    <span class={e.gold.value < unsocketGold(content.GEM_COMBINE[g]?.grade ?? 1) ? 'short' : ''}>
                      {t('economy.cost.gold', { gold: unsocketGold(content.GEM_COMBINE[g]?.grade ?? 1) })}
                    </span>
                  </small>
                  <div class="mmo-actions">
                    <Btn
                      class="btn small"
                      data-act="unsocket"
                      disabled={e.gold.value < unsocketGold(content.GEM_COMBINE[g]?.grade ?? 1)}
                      onClick={() => e.craft(7, slot, s)}
                    >
                      {t('economy.unsocket')}
                    </Btn>
                  </div>
                </>
              ) : owned.length === 0 ? (
                <small class="off">{t('economy.jewel.noGems')}</small>
              ) : (
                <div class="mmo-actions">
                  {owned.map((o) => (
                    <Btn class="btn small" key={o.id} data-act="socket" onClick={() => e.craft(6, slot, s, o.id)}>
                      {gemName(o.id, c)} ×{o.n}
                    </Btn>
                  ))}
                </div>
              )}
            </div>
          ))}
        </div>
      ) : (
        <p class="mmo-hint">{t(worn ? 'economy.forge.wornHint' : 'economy.jewel.pickHint')}</p>
      )}
      <h3>{t('economy.jewel.gems')}</h3>
      <GemList e={e} c={c} />
      <MaterialList e={e} c={c} />
    </>
  );
}

function ShopPanel({ e, c }: { e: Economy; c: ContentText }) {
  const tab = e.shopTab.value;
  const role = e.role.value;
  // Only the smith forges and only the jeweller sets gems; the others buy and sell.
  const tabs = SHOP_TABS.filter((k) =>
    k === 'buy' ? role !== ROLE.jeweller : k !== 'craft' || role === ROLE.smith || role === ROLE.jeweller,
  );
  const tabLabel = (k: ShopTab): string =>
    k !== 'craft'
      ? t(`economy.tab.${k}` as 'economy.tab.buy')
      : t(role === ROLE.jeweller ? 'economy.tab.jewel' : 'economy.tab.forge');
  return (
    <EPanel e={e} title={e.npcName() || t('economy.shop.title')}>
      <p class="mmo-hint">{t('economy.gold', { gold: e.gold.value })}</p>
      <div class="mmo-tabs">
        {tabs.map((k) => (
          <Btn key={k} class={`btn small ${k === tab ? 'on' : ''}`} data-tab={k} onClick={() => (e.shopTab.value = k)}>
            {tabLabel(k)}
          </Btn>
        ))}
      </div>
      {tab === 'buy' && <Stock e={e} c={c} />}
      {tab === 'sell' && <SellTab e={e} c={c} />}
      {tab === 'craft' && role === ROLE.smith && <ForgeTab e={e} c={c} />}
      {tab === 'craft' && role === ROLE.jeweller && <JewelTab e={e} c={c} />}
      {role === ROLE.alchemist && (
        <div class="mmo-actions">
          <Btn class="btn small" onClick={() => e.vendor(8)}>
            {t('economy.refill')}
          </Btn>
          <Btn class="btn small" onClick={() => e.vendor(9)}>
            {t('economy.brew')}
          </Btn>
        </div>
      )}
    </EPanel>
  );
}

// ---- Market and mail ------------------------------------------------------------------------------------------

function viewName(i: ItemView, c: ContentText): string {
  const base = i.uniqueId ? text(c, `unique.${i.uniqueId}.name`) : text(c, `item_base.${i.base}.name`);
  return i.upgrade > 0 ? `${base} +${i.upgrade}` : base;
}

/** A market or mail unique's power, from its roll; null for anything else. */
function viewPower(i: ItemView, c: ContentText): string | null {
  const ref = viewRef(i);
  const power = i.uniqueId && ref.unique >= 0 ? uniquePower(ref.unique, i.powerRoll, i.ilvl) : null;
  return power ? powerLine(i.uniqueId as string, power.value, power.format, c) : null;
}

function ViewLines({ item, c }: { item: ItemView; c: ContentText }) {
  const ref = viewRef(item);
  const power = viewPower(item, c);
  const set = content.UNIQUE_ART[ref.unique]?.set ?? -1;
  return (
    <div class="mmo-item">
      <ItemIcon item={ref} rarity={item.rarity} upgrade={item.upgrade} />
      <strong class={rarityStyle(item.rarity, ref.unique)}>{viewName(item, c)}</strong>
      {set >= 0 && <small class="rar-set">{text(c, `item_set.${content.ITEM_SET_KEYS[set] ?? ''}.name`)}</small>}
      {power && <small class="mmo-power">{power}</small>}
      {item.uniqueId && <small class="flavor">{text(c, `unique.${item.uniqueId}.flavor`)}</small>}
      <small>
        {rarityName(item.rarity)} · {t('economy.item.level', { n: item.ilvl })}
      </small>
      {item.affixes.map((a, i) => (
        <small key={i}>{text(c, `affix.${a.id}.adj`)}</small>
      ))}
      {item.sockets.length > 0 && (
        <small>
          {t('economy.item.sockets')}:{' '}
          {item.sockets.map((g) => (g ? text(c, `gem.${g}.name`) : t('economy.socket.empty'))).join(' · ')}
        </small>
      )}
    </div>
  );
}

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

function MailTab({ e, c }: { e: Economy; c: ContentText }) {
  const mail = e.mail.value;
  return (
    <>
      {mail.length === 0 && <p class="mmo-hint">{t('mmo.mail.none')}</p>}
      {mail.map((m: MailView) => (
        <div class="offer" key={m.id}>
          <strong>{t(`mmo.mail.kind.${m.kind}` as 'mmo.mail.kind.gm')}</strong>
          <small>
            {m.gold > 0 ? t('economy.gold', { gold: m.gold }) : ''}
            {m.items.map((i) => (
              <span class="mmo-mail-item" key={i.uid}>
                <ItemIcon item={viewRef(i)} rarity={i.rarity} upgrade={i.upgrade} />
                <span>
                  {viewName(i, c)}
                  {i.uniqueId && <em class="mmo-power">{viewPower(i, c)}</em>}
                </span>
              </span>
            ))}
          </small>
          <Btn class="btn small primary" data-act="claim" data-id={m.id} onClick={() => e.claim(m)}>
            {t('mmo.mail.take')}
          </Btn>
        </div>
      ))}
    </>
  );
}

const MARKET_TABS: MarketTab[] = ['browse', 'sell', 'mine', 'mail'];

function MarketPanel({ e, c }: { e: Economy; c: ContentText }) {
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

// ---- Entry points ---------------------------------------------------------------------------------------------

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
