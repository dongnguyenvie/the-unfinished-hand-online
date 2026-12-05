// Shared item, row and panel components used across the bag, vendor, market and mail panels.
import { content } from '@repo/contract';
import { rarityClass, tierOf, upgradeGlow, type ItemRef } from '@repo/renderer-three/gear';
import type { ComponentChildren, JSX } from 'preact';

import { lang, t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { itemIcon } from '../world/icons';
import { BAG_SLOTS, Economy, RARITY_CLASS, type GearItem } from './economy';
import type { ItemView } from './economy-api';
import { isBroken } from './item-compare';
import { affixValue, formatValue, uniquePower, VALUE_FORMATS, type ValueFormat } from './item-values';
import { UPGRADE_STAT_PCT, upgradeGains, type UpgradeGain } from './forge-costs';

export const NONE16 = 0xffff;
export const MATERIAL_ROWS = 24;
export const WORN_AT = BAG_SLOTS;
/** `EquipSlot::Mount`: the last worn slot. */
export const MOUNT_SLOT = 10;
/** `item_flags::BOUND` of a gear item. */
export const ITEM_BOUND = 4;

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

export function text(c: ContentText, key: string): string {
  return c[key] ?? key;
}

export function itemName(i: GearItem, c: ContentText): string {
  const unique = i.unique !== NONE16 ? content.UNIQUE_KEYS[i.unique] : undefined;
  const base = unique
    ? text(c, `unique.${unique}.name`)
    : text(c, `item_base.${content.ITEM_BASE_KEYS[i.base] ?? ''}.name`);
  return i.upgrade > 0 ? `${base} +${i.upgrade}` : base;
}

export function affixLine(a: { id: number; value: number }, c: ContentText): string {
  const key = content.AFFIX_KEYS[a.id] ?? '';
  return text(c, `affix.${key}.text`).replace('{v}', affixValue(a.id, a.value, lang));
}

export function gemName(id: number, c: ContentText): string {
  return id === NONE16 ? t('economy.socket.empty') : text(c, `gem.${content.GEM_KEYS[id] ?? ''}.name`);
}

export function matName(id: number, c: ContentText): string {
  return text(c, `material.${content.MATERIAL_KEYS[id] ?? ''}.name`);
}

export function rarityName(r: number): string {
  return t(`economy.rarity.${Math.min(4, r)}` as 'economy.rarity.0');
}

// ---- Items ----------------------------------------------------------------------------------------

/** What the icon and the mesh of a bag, worn or stock item are drawn from. */
export function refOf(i: GearItem): ItemRef {
  return { base: i.base, unique: i.unique === NONE16 ? -1 : i.unique, tier: tierOf(i.ilvl) };
}

/** The same for a market or mail item, which names its rows by key. */
export function viewRef(i: ItemView): ItemRef {
  const unique = i.uniqueId ? ((content.UNIQUE as Readonly<Record<string, number>>)[i.uniqueId] ?? -1) : -1;
  const base = (content.ITEM_BASE as Readonly<Record<string, number>>)[i.base] ?? -1;
  return { base, unique, tier: tierOf(i.ilvl) };
}

/** A set piece reads green, whatever its rarity. */
export function rarityStyle(rarity: number, unique: number): string {
  return rarityClass(rarity, unique) > 4 ? 'rar-set' : `rar-${RARITY_CLASS[Math.min(4, rarity)]}`;
}

export function ItemIcon({ item, rarity, upgrade = 0 }: { item: ItemRef; rarity: number; upgrade?: number }) {
  // Any item from +5 glows, a weapon as it does in the hero's hand (gear/pass.ts): `glow-1` faint, `glow-2` strong.
  // Only the icon: worn armour and jewels add nothing to the hero in 3D.
  const glow = upgrade > 0 ? upgradeGlow(upgrade) : 0;
  // Built once per look (icons.ts keeps them); the markup is ours, never a player's text.
  return (
    <span
      class={glow ? `mmo-icon glow-${glow}` : 'mmo-icon'}
      dangerouslySetInnerHTML={{ __html: itemIcon(item, rarity) }}
    />
  );
}

/** A unique's power in words, its value filled in. */
export function powerLine(unique: string, value: number, format: ValueFormat, c: ContentText): string {
  const seconds = (n: string): string => t('economy.item.seconds', { n });
  return text(c, `unique.${unique}.power`).replace('{v}', formatValue(value, format, lang, seconds));
}

export function viewName(i: ItemView, c: ContentText): string {
  const base = i.uniqueId ? text(c, `unique.${i.uniqueId}.name`) : text(c, `item_base.${i.base}.name`);
  return i.upgrade > 0 ? `${base} +${i.upgrade}` : base;
}

/** A market or mail unique's power, from its roll; null for anything else. */
export function viewPower(i: ItemView, c: ContentText): string | null {
  const ref = viewRef(i);
  const power = i.uniqueId && ref.unique >= 0 ? uniquePower(ref.unique, i.powerRoll, i.ilvl) : null;
  return power ? powerLine(i.uniqueId as string, power.value, power.format, c) : null;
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

export function gainName(g: UpgradeGain, c: ContentText): string {
  if (g.stat === 'dmg') return t('economy.forge.damage');
  return text(c, `stat.${g.stat === 'armor' ? 'armor' : (content.STAT_KEYS[g.stat] ?? '')}.name`);
}

function gainNumber(g: UpgradeGain, v: number): string {
  return formatValue(v, g.pct ? 'pct' : g.stat === 'armor' ? 'int' : 'num', lang, (n) => n);
}

export function gainValues(g: UpgradeGain, vals: readonly number[]): string {
  if (g.stat === 'dmg') return `${vals[0] ?? 0}–${vals[1] ?? 0}`;
  return gainNumber(g, vals[0] ?? 0);
}

/** What `to` adds over `from`, in points: `+15–23`, `+3,2 %`. */
export function gainDiff(g: UpgradeGain, from: readonly number[], to: readonly number[]): string {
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

export function ViewLines({ item, c }: { item: ItemView; c: ContentText }) {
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

export function Cell({
  item,
  c,
  on,
  onClick,
  onDblClick,
  mark = 0,
  dim = false,
}: {
  item: GearItem | null;
  c: ContentText;
  on: boolean;
  onClick(): void;
  /** Double-click: wear a bag item (the bag's paper doll). */
  onDblClick?: () => void;
  /** Against the worn item it would replace: 1 every number up, -1 every number down. */
  mark?: -1 | 0 | 1;
  /** Faded: it does not fit the worn slot picked. */
  dim?: boolean;
}) {
  if (!item) return <span class="mmo-cell empty" aria-hidden="true" />;
  const broken = isBroken(item);
  const name = broken ? `${itemName(item, c)} (${t('economy.item.broken')})` : itemName(item, c);
  return (
    <Btn
      class={`btn small mmo-cell ${rarityStyle(item.rarity, refOf(item).unique)}${on ? ' on' : ''}${broken ? ' broken' : ''}${dim ? ' dim' : ''}`}
      aria-pressed={on}
      aria-label={name}
      title={name}
      onClick={onClick}
      onDblClick={onDblClick}
    >
      <ItemIcon item={refOf(item)} rarity={item.rarity} upgrade={item.upgrade} />
      {item.upgrade > 0 && <i class="mmo-up">+{item.upgrade}</i>}
      {item.sockets > 0 && <i class="mmo-pip">{item.sockets}</i>}
      {(item.flags & 2) !== 0 && <i class="mmo-junk">✕</i>}
      {mark !== 0 && (
        <i
          class={mark > 0 ? 'mmo-mark up' : 'mmo-mark down'}
          title={t(mark > 0 ? 'economy.compare.up' : 'economy.compare.down')}
        >
          {mark > 0 ? '▲' : '▼'}
        </i>
      )}
    </Btn>
  );
}

export function EPanel({
  e,
  title,
  id,
  kind,
  children,
}: {
  e: Economy;
  title: string;
  id?: string;
  /** An extra class for one panel's own layout (the bag's is `bag`). */
  kind?: string;
  children: ComponentChildren;
}) {
  return (
    <section
      class={kind ? `plate mmo-panel wide ${kind}` : 'plate mmo-panel wide'}
      role="dialog"
      aria-label={title}
      data-testid={id ? `panel-${id}` : undefined}
    >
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

export function MaterialList({ e, c }: { e: Economy; c: ContentText }) {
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
export function GemLine({ e, c }: { e: Economy; c: ContentText }) {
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
