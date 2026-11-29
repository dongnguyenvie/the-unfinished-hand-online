// PK text (mmo.md §15, P27): the mode names, name colours and the lines of the `PkMode`, `PvpRefused`, `Duel`,
// `Vendetta` and `PkKill` zone events, in the code order of `rb_sim_world::zone::systems::pvp`. Built when the UI
// is, never per frame.
import { t, type MessageKey } from '../../shared/i18n';

/** `PkMode` order: Peace, Party, Guild, Faction, FreeKill (the `zone_pvp(0, mode)` argument). */
export const PK_MODES: readonly MessageKey[] = [
  'pk.mode.peace',
  'pk.mode.party',
  'pk.mode.guild',
  'pk.mode.faction',
  'pk.mode.freeKill',
];

/** `zflags::AGGRESSOR` and `zflags::RED_NAME` of an avatar (white when neither is set). */
export const AGGRESSOR = 1 << 6;
export const RED_NAME = 1 << 5;

/** The name colour label of an avatar's zone flags, or `null` for white. */
export function nameColourKey(flags: number): MessageKey | null {
  const red = (flags & RED_NAME) !== 0;
  const orange = (flags & AGGRESSOR) !== 0;
  if (red && orange) return 'pk.name.darkRed';
  if (red) return 'pk.name.red';
  return orange ? 'pk.name.orange' : null;
}

/** `pvp::refused` codes. */
const REFUSED: readonly MessageKey[] = [
  'pk.refused.level',
  'pk.refused.engaged',
  'pk.refused.cooldown',
  'pk.refused.noHouse',
  'pk.refused.target',
  'pk.refused.gold',
  'pk.refused.limit',
  'pk.refused.safe',
  'pk.refused.safeZone',
  'pk.refused.town',
  'pk.refused.dungeon',
  'pk.refused.jail',
  'pk.refused.ground',
  'pk.refused.vendettaLevel',
];

/** The gold a vendetta costs (`pvp::VENDETTA_GOLD`). */
const VENDETTA_GOLD = 500;

export function modeName(mode: number): string {
  return t(PK_MODES[mode] ?? 'pk.mode.peace');
}

/** A `PkMode` event: `value` the mode, `flags` 0 switched, 1 channel started, 2 channel broken off. */
export function modeLine(mode: number, phase: number): string {
  if (phase === 2) return t('pk.mode.cancelled');
  return t(phase === 1 ? 'pk.mode.channel' : 'pk.mode.set', { mode: modeName(mode) });
}

/** A `PvpRefused` event: `flags` the code. */
export function pvpRefusedLine(code: number): string {
  return t(REFUSED[code] ?? 'pk.refused.target', { gold: VENDETTA_GOLD });
}

/** `pvp::duel_code`. */
const DUEL: readonly MessageKey[] = [
  'pk.duel.invited',
  'pk.duel.declined',
  'pk.duel.countdown',
  'pk.duel.fight',
  'pk.duel.won',
];

export function duelLine(code: number): string {
  return t(DUEL[code] ?? 'pk.duel.won');
}

/** A `Vendetta` event: `value` 0 declared, 1 done. */
export function vendettaLine(code: number): string {
  return t(code === 0 ? 'pk.vendetta.declared' : 'pk.vendetta.done');
}

/** A `PkKill` event: `value` the PK points the killer gained (0: a lawful kill). */
export function killLine(points: number): string {
  return points > 0 ? t('pk.kill.unlawful', { points }) : t('pk.kill.lawful');
}

/** The vendor's answer to a red name of 3 points or more (`vendors::OpResult::Outlaw`). */
export function vendorOutlawLine(): string {
  return t('pk.refused.vendor');
}
