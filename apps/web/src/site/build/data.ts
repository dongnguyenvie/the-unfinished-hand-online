// What the site pages are made from, read at build time (and per request in dev): the compiled content text
// (content/gen/text), the classes, skills, item bases, gems and recipes from content/, the sim's own crafting and drop
// numbers (content/gen/site-rates.json, written by `rb_bin_site_rates`) and the sizes of the pictures in public/site.
// Needs `pnpm generate` first. Node only: build/plugin.ts and test/site-rates.test.ts use it.
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { LANGS, type Lang } from '../../shared/i18n/core.ts';

/** The repository root and the web app, from this file (src/site/build). */
const ROOT = fileURLToPath(new URL('../../../../../', import.meta.url));
const WEB = fileURLToPath(new URL('../../../', import.meta.url));

/** The `format` of site-rates.json this code reads (`FORMAT` in crates/bins/site_rates). */
const RATES_FORMAT = 1;

/** A material and how many of it. */
export interface Mats {
  material: string;
  count: number;
}

/** A class from content/classes.json, the fields the site shows. */
export interface ClassDef {
  id: string;
  primary: string;
  weapons: string[];
  offhands: string[];
  start: string[];
}

/** A class branch from content/branches.json, the fields the site shows. */
export interface BranchDef {
  id: string;
  class: string;
}

/** A skill from content/skills.json, the fields the site shows. */
export interface SkillDef {
  id: string;
  class: string;
  /** The branch it belongs to; none for the trunk and for a class without branches. */
  branch?: string;
  category: 'basic' | 'core' | 'defensive' | 'mobility' | 'mastery' | 'ultimate';
  params?: Record<string, number>;
}

export interface ItemBase {
  id: string;
  type: string;
}

/** A gem stat: a fraction (`0.03` is 3%) or a flat number. */
export interface GemBonus {
  stat: string;
  value: number;
}

/** A gem from content/gems.json. */
export interface Gem {
  id: string;
  grade: number;
  /** The gem three of these combine into; none for the last grade. */
  next?: string;
  combine_gold: number;
  weapon: GemBonus;
  armor: GemBonus;
  jewelry: GemBonus;
}

/** A recipe from content/recipes.json. */
export interface Recipe {
  id: string;
  base: string;
  rarity: string;
  ilvl: [number, number];
  gold: number;
  materials: Mats[];
}

/** content/gen/site-rates.json: the shape `rb_bin_site_rates` writes. Gold lists hold one value per `ilvls` entry. */
export interface Rates {
  format: number;
  /** The start of each item tier (content/item_rules.json). */
  ilvls: number[];
  upgrade: {
    max: number;
    drop_at: number;
    stat_pct: number;
    ward: string;
    levels: { to: number; chance: number; drops_on_fail: boolean; gold: number[]; materials: Mats[] }[];
  };
  sockets: {
    max: number;
    slots: { slot: string; sockets: number }[];
    add_material: string;
    add_gold: number[];
    /** Per gem grade, from grade 1. */
    unsocket_gold: number[];
    combine_count: number;
  };
  imprint: { rarity: string; gold: number[]; materials: Mats[][] }[];
  reroll: { rarity: string; gold: number[]; second_gold: number[]; materials: Mats[] }[];
  rarity: {
    ilvls: number[];
    rows: { min_ilvl: number; rank: string; tier: number; pct: Record<string, number> }[];
    drops: { rank: string; sure: number; extra_pct: number }[];
    boss_unique_pct: number;
    smart_loot_pct: number;
  };
}

export interface SiteData {
  /** Compiled content text by key (`class.warden.name`). */
  text: Record<Lang, Record<string, string>>;
  /** Picture sizes in public/site by file name (`scene-fight.webp`), from public/site/shots.json. */
  shots: Record<string, { w: number; h: number }>;
  /**
   * A short hash of every file in public/site by file name. The files keep their names when they are made again and
   * are cached for a day (public/_headers), so the pages ask for `?v=<hash>` and a new file is a new URL.
   */
  versions: Record<string, string>;
  classes: ClassDef[];
  branches: BranchDef[];
  skills: SkillDef[];
  itemBases: ItemBase[];
  rates: Rates;
  gems: Gem[];
  recipes: Recipe[];
}

function json<T>(path: string, hint: string): T {
  if (!existsSync(path)) throw new Error(`site: ${path} is missing (${hint})`);
  return JSON.parse(readFileSync(path, 'utf8')) as T;
}

function siteVersions(): Record<string, string> {
  const dir = `${WEB}public/site/`;
  const out: Record<string, string> = {};
  for (const name of readdirSync(dir)) {
    out[name] = createHash('sha256')
      .update(readFileSync(`${dir}${name}`))
      .digest('hex')
      .slice(0, 10);
  }
  return out;
}

const content = <T>(name: string): T => json<T>(`${ROOT}content/${name}`, 'content/');
const generated = <T>(name: string): T => json<T>(`${ROOT}content/gen/${name}`, 'run `pnpm generate`');

export function loadSiteData(): SiteData {
  const text = {} as Record<Lang, Record<string, string>>;
  for (const lang of LANGS) text[lang] = generated<Record<string, string>>(`text/${lang}.json`);
  const rates = generated<Rates>('site-rates.json');
  if (rates.format !== RATES_FORMAT) {
    throw new Error(`site: content/gen/site-rates.json is format ${rates.format}, the site reads ${RATES_FORMAT}`);
  }
  const classes = content<ClassDef[]>('classes.json').map(({ id, primary, weapons, offhands, start }) => ({
    id,
    primary,
    weapons,
    offhands,
    start,
  }));
  const branches = content<BranchDef[]>('branches.json').map(({ id, class: cls }) => ({ id, class: cls }));
  const skills = content<SkillDef[]>('skills.json').map(({ id, class: cls, branch, category, params }) => ({
    id,
    class: cls,
    ...(branch ? { branch } : {}),
    category,
    ...(params ? { params } : {}),
  }));
  const itemBases = content<ItemBase[]>('item_bases.json').map(({ id, type }) => ({ id, type }));
  return {
    text,
    shots: json(`${WEB}public/site/shots.json`, '`pnpm e2e site-shots` writes it'),
    versions: siteVersions(),
    classes,
    branches,
    skills,
    itemBases,
    rates,
    gems: content<Gem[]>('gems.json'),
    recipes: content<Recipe[]>('recipes.json'),
  };
}

/** The repository's THIRD_PARTY_NOTICES.md, served as /third-party-notices.txt. */
export const readNotices = (): string => readFileSync(`${ROOT}THIRD_PARTY_NOTICES.md`, 'utf8');
