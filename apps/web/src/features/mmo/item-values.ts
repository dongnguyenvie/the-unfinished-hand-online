// The numbers on an item's lines (bag, vendor, market, mail): how a value reads, and a unique's power value from its
// roll. No DOM and no signals, so `test:gear` runs it as it is.
import { content } from '@repo/contract';

export type ValueFormat = 'pct' | 'int' | 'sec' | 'num';

/** The roll of a unique that stores none (`ROLL_HALF` in rb_sim_world). */
export const DEFAULT_ROLL = 32_768;

/** `ValueFormat` as the owner gear's item block numbers it. */
export const VALUE_FORMATS: readonly ValueFormat[] = ['pct', 'int', 'sec', 'num'];

const formatters = new Map<string, Intl.NumberFormat>();

function formatter(locale: string, style: 'percent' | 'decimal'): Intl.NumberFormat {
  const key = `${locale}:${style}`;
  let held = formatters.get(key);
  if (!held) {
    held = new Intl.NumberFormat(locale, { style, maximumFractionDigits: 1, useGrouping: false });
    formatters.set(key, held);
  }
  return held;
}

/**
 * A value as the language writes it: a `pct` value is a fraction (0.034 reads 3.4%), an `int` is whole, the rest
 * keep one decimal. `seconds` words a `sec` value.
 */
export function formatValue(v: number, format: ValueFormat, locale: string, seconds: (n: string) => string): string {
  if (format === 'pct') return formatter(locale, 'percent').format(v);
  const n = formatter(locale, 'decimal').format(format === 'int' ? Math.round(v) : v);
  return format === 'sec' ? seconds(n) : n;
}

/** An affix's value: fractions for the affixes content scales as percentages. */
export function affixValue(affix: number, v: number, locale: string): string {
  return formatValue(v, content.AFFIX_PCT[affix] ? 'pct' : 'num', locale, (n) => n);
}

/**
 * A unique's power value, as `aspect_value` in rb_sim_world computes it from the item's roll and level: the market
 * and the mailbox send the roll, not the value. Null for a unique this content does not have.
 */
export function uniquePower(
  unique: number,
  roll: number | null,
  ilvl: number,
): { value: number; format: ValueFormat } | null {
  const power = content.UNIQUE_POWER[unique];
  if (!power) return null;
  const [lo, hi] = power.range;
  const v = lo + ((hi - lo) * (roll ?? DEFAULT_ROLL)) / 65_535;
  const value = power.format === 'int' ? Math.round(v) : v * (1 + 0.004 * Math.max(0, ilvl - 1));
  return { value, format: power.format };
}
