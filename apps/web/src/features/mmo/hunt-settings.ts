// The auto hunt's settings (client.md §9.9): how far it hunts, when it drinks, which bar skills it casts, whether it
// picks up drops, which monsters it leaves alone, when it stops by itself and what it does after a death. Per device, like the loot filter, never
// per account and never sent: they change only what the client asks for the player.
import { signal } from '@preact/signals';

/** How far from the spot it hunts. */
export type HuntRange = 'near' | 'mid' | 'far';
export const HUNT_RANGES: readonly HuntRange[] = ['near', 'mid', 'far'];
/** The radius (u) of each range; `mid` is the first hunt's 18 u. */
export const RANGE_U: Record<HuntRange, number> = { near: 10, mid: 18, far: 26 };

/** Shares of health or of the pool to drink at; 0 never. */
export const HP_ATS: readonly number[] = [0, 0.25, 0.35, 0.5, 0.7];
export const MANA_ATS: readonly number[] = [0, 0.15, 0.25, 0.4];

/** The monsters it leaves alone: none, bosses, or elites and bosses. */
export type HuntAvoid = 'none' | 'boss' | 'elite';
export const HUNT_AVOIDS: readonly HuntAvoid[] = ['none', 'boss', 'elite'];
/** Monsters more than this many levels above the hero are left alone; 0 any level. */
export const LEVEL_GAPS: readonly number[] = [0, 3, 5, 10];

/** Bar slots 2–6 (indices 1–5) it may cast: bit `i` for slot index `i`. */
export const HUNT_SKILL_SLOTS: readonly number[] = [1, 2, 3, 4, 5];
const ALL_SKILLS = 0b111110;

/** After the hero dies on the hunt: it ends, or it walks back to the spot from the waystone and hunts on. */
export type HuntAfterDeath = 'stop' | 'return';
export const HUNT_AFTER_DEATHS: readonly HuntAfterDeath[] = ['stop', 'return'];
/** Minutes after which the hunt ends by itself; 0 never. */
export const HUNT_TIMERS: readonly number[] = [0, 30, 60, 120];

export interface HuntSettings {
  range: HuntRange;
  hpAt: number;
  manaAt: number;
  /** Bit `i`: bar slot index `i` (1–5) is cast. */
  skills: number;
  /** Picks up the hero's own drops between two monsters (gear as the loot filter labels it). */
  loot: boolean;
  avoid: HuntAvoid;
  levelGap: number;
  /** Stops when health is low and no health tonic is left. */
  stopNoTonic: boolean;
  /** Stops when the bag is full, rather than leave gear on the ground. */
  stopBagFull: boolean;
  afterDeath: HuntAfterDeath;
  /** Minutes (`HUNT_TIMERS`), 0 never. */
  timer: number;
}

const KEY = 'mmo.hunt.v1';
export const DEFAULT_HUNT: HuntSettings = {
  range: 'mid',
  hpAt: 0.35,
  manaAt: 0.25,
  skills: ALL_SKILLS,
  loot: true,
  avoid: 'boss',
  levelGap: 5,
  stopNoTonic: true,
  stopBagFull: false,
  afterDeath: 'stop',
  timer: 0,
};

/** `v` when it is one of `list`, else `fallback`. */
function oneOf<T>(list: readonly T[], v: unknown, fallback: T): T {
  return list.includes(v as T) ? (v as T) : fallback;
}

/** Settings read back from `raw` (stored JSON), each field checked on its own. */
export function parseHuntSettings(raw: string | null): HuntSettings {
  try {
    const p = JSON.parse(raw ?? '{}') as Partial<Record<keyof HuntSettings, unknown>>;
    const d = DEFAULT_HUNT;
    return {
      range: oneOf(HUNT_RANGES, p.range, d.range),
      hpAt: oneOf(HP_ATS, p.hpAt, d.hpAt),
      manaAt: oneOf(MANA_ATS, p.manaAt, d.manaAt),
      skills: typeof p.skills === 'number' ? p.skills & ALL_SKILLS : d.skills,
      loot: typeof p.loot === 'boolean' ? p.loot : d.loot,
      avoid: oneOf(HUNT_AVOIDS, p.avoid, d.avoid),
      levelGap: oneOf(LEVEL_GAPS, p.levelGap, d.levelGap),
      stopNoTonic: typeof p.stopNoTonic === 'boolean' ? p.stopNoTonic : d.stopNoTonic,
      stopBagFull: typeof p.stopBagFull === 'boolean' ? p.stopBagFull : d.stopBagFull,
      afterDeath: oneOf(HUNT_AFTER_DEATHS, p.afterDeath, d.afterDeath),
      timer: oneOf(HUNT_TIMERS, p.timer, d.timer),
    };
  } catch {
    return { ...DEFAULT_HUNT };
  }
}

function load(): HuntSettings {
  try {
    return parseHuntSettings(localStorage.getItem(KEY));
  } catch {
    return { ...DEFAULT_HUNT };
  }
}

export const huntSettings = signal<HuntSettings>(load());

export function setHuntSettings(next: HuntSettings): void {
  huntSettings.value = next;
  try {
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    // Private mode
  }
}

/**
 * A monster the hunt leaves alone: of rank `rank` (0 normal, 1 elite, 2 boss) and level `level`, with the hero at
 * `heroLevel`, under `s`.
 */
export function huntAvoids(s: HuntSettings, rank: number, level: number, heroLevel: number): boolean {
  if (rank >= 2 && s.avoid !== 'none') return true;
  if (rank === 1 && s.avoid === 'elite') return true;
  return s.levelGap > 0 && level > heroLevel + s.levelGap;
}
