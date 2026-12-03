// Colours and sizes of the figures, from procedural-rpg src/game/content/{looks,monsters}.ts, classes/*.ts and
// src/game/systems/spawner.ts (MIT, THIRD_PARTY_NOTICES.md). Only the look lives here; stats belong to the game.
import type { Pencils, Vec3 } from './pencil-types';
import { ARCHETYPES } from './vendor/gfx/passes/entities.js';

type Rgb = readonly [number, number, number];
const pen = (c: Rgb): Vec3 => [c[0] / 255, c[1] / 255, c[2] / 255];
const pens = (a: Rgb, b: Rgb, c: Rgb): Pencils => [pen(a), pen(b), pen(c)];

export interface Pencil {
  name: string;
  rgb: Rgb;
}

export const TUNICS: readonly Pencil[] = [
  { name: 'Vermilion', rgb: [214, 70, 52] },
  { name: 'Slate', rgb: [84, 108, 156] },
  { name: 'Moss', rgb: [94, 140, 78] },
  { name: 'Ochre', rgb: [196, 148, 52] },
  { name: 'Plum', rgb: [136, 84, 120] },
  { name: 'Teal', rgb: [70, 150, 150] },
  { name: 'Charcoal', rgb: [74, 77, 94] },
];

export const HAIRS: readonly Pencil[] = [
  { name: 'Umber', rgb: [122, 62, 44] },
  { name: 'Wheat', rgb: [226, 188, 130] },
  { name: 'Ink', rgb: [54, 52, 60] },
  { name: 'Auburn', rgb: [168, 76, 46] },
  { name: 'Silver', rgb: [196, 196, 204] },
  { name: 'Honey', rgb: [214, 154, 70] },
];

export const pencilOf = (p: Pencil): Vec3 => pen(p.rgb);

/** A hero class look: the humanoid kit (weapon and dress) and its three pencils. */
export interface ClassLook {
  id: string;
  name: string;
  kit: number;
  pencils: Pencils;
}

export const CLASS_LOOKS: Record<string, ClassLook> = {
  warden: { id: 'warden', name: 'Warden', kit: 0, pencils: pens([214, 70, 52], [84, 108, 156], [122, 62, 44]) },
  emberwright: {
    id: 'emberwright',
    name: 'Emberwright',
    kit: 2,
    pencils: pens([84, 108, 156], [214, 70, 52], [226, 188, 130]),
  },
  strider: { id: 'strider', name: 'Strider', kit: 3, pencils: pens([94, 140, 78], [214, 70, 52], [74, 77, 94]) },
  // brushwild-online's own class: its dress is the glossator branch of the humanoid shader.
  glossator: {
    id: 'glossator',
    name: 'Glossator',
    kit: 5,
    pencils: pens([74, 77, 148], [214, 70, 52], [40, 38, 52]),
  },
  // brushwild-online: the Tamer (docs/content/variety.md), kit 6 of the humanoid.
  tamer: { id: 'tamer', name: 'Tamer', kit: 6, pencils: pens([116, 140, 78], [196, 148, 52], [168, 76, 46]) },
};

/** A townsperson's dress: humanoid extra, pencils (coat, trim or cloak, hair) and optional shapes. */
export interface FigureLook {
  extra: number;
  pencils: Pencils;
  /** Dress flags. Townsfolk (extra 1): 1 bare head, 2 small cap, 4 no apron. Robed (extra 2): 1 no staff. */
  gear?: number;
  face?: number;
  hairStyle?: number;
  /** Cloak cut: 1 capelet, 2 long, 3 ragged. It is drawn in the second pencil. */
  cloak?: number;
  /** Size against a grown figure. */
  scale?: number;
}

/** A townsfolk role. */
export interface NpcLook extends FigureLook {
  title: string;
}

export const NPC_LOOKS: Record<string, NpcLook> = {
  alchemist: { extra: 1, title: 'Alchemist', pencils: pens([150, 178, 120], [222, 178, 110], [122, 62, 44]) },
  warden: { extra: 2, title: 'Warden', pencils: pens([84, 108, 156], [116, 156, 138], [150, 142, 132]) },
  smith: { extra: 1, title: 'Smith', pencils: pens([74, 77, 94], [176, 128, 84], [226, 188, 130]) },
  stash: { extra: 1, title: 'Stash-keeper', pencils: pens([176, 128, 84], [226, 188, 130], [74, 77, 94]) },
  tinker: { extra: 1, title: 'Tinker', pencils: pens([176, 128, 84], [116, 156, 138], [150, 142, 132]) },
  sage: { extra: 2, title: 'Sage', pencils: pens([136, 90, 120], [226, 176, 52], [232, 226, 212]) },
};

/** Named townsfolk, by the `look` string of their content row. Other rows use their role's look. */
export const NAMED_NPC_LOOKS: Record<string, FigureLook> = {
  isolde_vellum: {
    extra: 2,
    gear: 1,
    face: 1,
    hairStyle: 3,
    cloak: 2,
    pencils: pens([74, 77, 148], [214, 70, 52], [196, 196, 204]),
  },
  ottilie_gesso: {
    extra: 1,
    gear: 2,
    face: 3,
    hairStyle: 7,
    pencils: pens([206, 196, 170], [84, 108, 156], [122, 62, 44]),
  },
  fenwick_burnisher: {
    extra: 1,
    gear: 1,
    face: 2,
    hairStyle: 6,
    pencils: pens([136, 84, 120], [196, 148, 52], [196, 196, 204]),
  },
  pim_smudge: {
    extra: 1,
    gear: 5,
    face: 4,
    hairStyle: 5,
    scale: 0.72,
    pencils: pens([70, 150, 150], [74, 77, 94], [54, 52, 60]),
  },
  hobb_wick: {
    extra: 1,
    face: 4,
    cloak: 1,
    pencils: pens([196, 148, 52], [168, 76, 46], [168, 76, 46]),
  },
  orla_umber: {
    extra: 2,
    face: 3,
    hairStyle: 4,
    cloak: 3,
    pencils: pens([122, 92, 70], [176, 128, 84], [226, 188, 130]),
  },
  juniper_sail: {
    extra: 1,
    gear: 5,
    face: 5,
    hairStyle: 2,
    cloak: 1,
    pencils: pens([136, 180, 216], [214, 70, 52], [214, 154, 70]),
  },
  maud_wash: {
    extra: 1,
    gear: 4,
    face: 2,
    hairStyle: 4,
    cloak: 2,
    pencils: pens([94, 140, 78], [84, 108, 156], [196, 196, 204]),
  },
  eskil_deckle: {
    extra: 1,
    gear: 2,
    face: 3,
    hairStyle: 1,
    cloak: 3,
    scale: 1.08,
    pencils: pens([74, 77, 94], [54, 52, 60], [54, 52, 60]),
  },
  perpetua_stipple: {
    extra: 2,
    gear: 1,
    face: 0,
    hairStyle: 7,
    cloak: 1,
    pencils: pens([212, 120, 140], [60, 110, 90], [212, 120, 140]),
  },
};

/** A creature look: archetype, size, walk stride and pencils. */
export interface CreatureLook {
  id: string;
  name: string;
  archetype: string;
  scale: number;
  radius: number;
  height: number;
  /** Walk phase per world unit walked. */
  stride: number;
  /** Lights the ground at night. */
  glow: boolean;
  pencils: Pencils;
}

const creature = (
  id: string,
  name: string,
  scale: number,
  radius: number,
  height: number,
  stride: number,
  colors: [Rgb, Rgb, Rgb],
  glow = false,
): CreatureLook => ({
  id,
  name,
  archetype: id,
  scale,
  radius,
  height,
  stride,
  glow,
  pencils: pens(colors[0], colors[1], colors[2]),
});

export const CREATURES: Record<string, CreatureLook> = {
  sproutling: creature('sproutling', 'Sproutling', 1.0, 0.36, 0.95, 2.0, [
    [150, 178, 120],
    [116, 168, 90],
    [226, 176, 52],
  ]),
  puffcap: creature('puffcap', 'Puffcap', 1.05, 0.4, 1.05, 5.5, [
    [224, 92, 70],
    [226, 176, 52],
    [248, 232, 190],
  ]),
  bristlehog: creature('bristlehog', 'Bristlehog', 1.1, 0.48, 1.0, 3.1, [
    [74, 77, 94],
    [226, 176, 52],
    [226, 188, 130],
  ]),
  wisp: creature(
    'wisp',
    'Glimmerwisp',
    1.0,
    0.36,
    1.45,
    1.0,
    [
      [136, 180, 216],
      [70, 150, 150],
      [226, 176, 52],
    ],
    true,
  ),
  cragling: creature('cragling', 'Cragling', 1.0, 0.55, 1.5, 5.0, [
    [150, 142, 132],
    [226, 176, 52],
    [84, 108, 156],
  ]),
  shellsnap: creature('shellsnap', 'Shellsnap', 1.05, 0.48, 0.75, 2.2, [
    [188, 84, 60],
    [226, 176, 52],
    [226, 188, 130],
  ]),
};

/** One generated `MONSTER_LOOK` row (content-ids.ts): archetype, scale, radius, height, stride, glow (1), three pencils. */
export type MonsterLookRow = readonly [string, number, number, number, number, number, Rgb, Rgb, Rgb];

/** The look of a monster from its generated row; an archetype's own pencils (baked/horned-warden.ts) go before the row's. Built once per content table, never per frame. */
export const creatureFromRow = (id: string, r: MonsterLookRow): CreatureLook => ({
  id,
  name: id,
  archetype: r[0],
  scale: r[1],
  radius: r[2],
  height: r[3],
  stride: r[4],
  glow: r[5] === 1,
  pencils: (ARCHETYPES.get(r[0]) as { pencils?: Pencils } | undefined)?.pencils ?? pens(r[6], r[7], r[8]),
});

/** Archetypes that hover: their shadow caster and their contact light ride higher (bosses.md). */
export const FLYING_ARCHETYPES: ReadonlySet<string> = new Set(['wisp', 'wickmoth', 'midge', 'gilt_kite']);
