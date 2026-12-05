// Glossator skill VFX recipes: indigo ink and the red pen. The player's own Words are held quads of resource-fx.ts.
import { FX_COLORS } from '../pencil-fx';
import type { Vec3 } from '../pencil-types';
import {
  DEG,
  flat,
  held,
  line,
  more,
  out,
  radii,
  scatter,
  spread,
  under,
  UNTIL_RELEASE,
  upright,
  worn,
  type Chain,
  type Falls,
  type Phase,
  type Pulse,
  type Scatter,
  type SkillFxRecipe,
  type Stamp,
} from './core';

const { WHITE, RED, FLAME, FROST, INDIGO, ASH } = FX_COLORS;

/** The bold loop: the hand of Night (`word`'s variant 0). */
const LOOP_HAND = 0;
/** Another hero's Word: the ink it was primed in is not seen, so it is written in Night. */
const theirWord = (m: Stamp): Stamp => more(m, { others: true, rot: LOOP_HAND, color: INDIGO });
const beadWind: Phase = { stamps: [upright('mote', 'self', 0.12, UNTIL_RELEASE, 1.3, INDIGO)] };
/** A drop sent from the quill to the aim. */
const bead = more(upright('mote', 'self', 0.18, 0, 1, INDIGO), { fly: true });
const blotted = (size: number, life: number, color: Vec3 = INDIGO): Stamp => flat('inkblot', 'aim', size, life, color);
const drops = (count: number, color: Vec3, life = 0.4): Scatter =>
  scatter('mote', 'aim', count, color, 0.4, 2.2, 1.6, 8, 0.08, life);
const nibWind: Phase = {
  stamps: [-0.25, 0.25].map((side) =>
    more(upright('strike', 'self', 0.06, UNTIL_RELEASE, 1.1, ASH), { side, tall: 5, rot: side * 3 }),
  ),
};
// Two slashes, the Red-Pen's cut sign: red ink on the blade's stroke.
const nibArcs = (size: number, life: number, color: Vec3 = ASH): Stamp[] => [
  flat('slash', 'self', size, life, color),
  more(flat('slash', 'self', size, life, color), { t: 70, turn: 70 * DEG }),
];
const nibHit: Phase = { stamps: [upright('strike', 'self', 0.08, 0.4, 1.1, ASH)] };
const redBead: Phase = { stamps: [upright('mote', 'self', 0.12, UNTIL_RELEASE, 1.3, RED)] };
const redStreak = more(upright('streak', 'self', 0.18, 0, 1, RED), { fly: true });
const penWind: Phase = { stamps: [more(worn('strike', 0.6, UNTIL_RELEASE, 1.6, INDIGO), { tall: 0.2 })] };
const struckLine = line('strike', 9, 0.35, 0.7, INDIGO);
/** The Blot a finisher with 80 ink leaves: the sim's own blast, a moment after the strike. */
const finisherBlot: Falls = { stamps: [blotted(0.9, 1.2)], from: 100, to: 900 };
const struckOut = (extra: Stamp[]): SkillFxRecipe => ({
  wind: penWind,
  release: { stamps: [struckLine, ...extra] },
  falls: finisherBlot,
});
/** A Blot falls 400 ms after the release. */
const blotFall = (lands: Phase, pulse?: Pulse): SkillFxRecipe => ({
  wind: { stamps: [upright('mote', 'aim', 0.4, UNTIL_RELEASE, 2.4, INDIGO)] },
  release: { stamps: [] },
  falls: { ...lands, from: 250, to: 900 },
  pulse,
});
const blotPool = (size: number, life: number): Stamp => flat('inkblot', 'aim', size, life, INDIGO);
const blotDrops = drops(6, INDIGO);
const writeWind: Phase = { stamps: [flat('mark', 'aim', 0.6, UNTIL_RELEASE, INDIGO)] };
const written = (size: number, extra: Stamp[]): SkillFxRecipe => ({
  wind: writeWind,
  release: { stamps: [held(theirWord(flat('word', 'aim', size, 20))), ...extra] },
  // Another hero's Word goes when its blast comes.
  sprung: { stamps: [], sides: [0], to: 20000, others: true },
});
const stetWind: Phase = { stamps: [line('dots', 1.4, 0.1, UNTIL_RELEASE, RED)] };
const stet = (extra: Stamp[]): SkillFxRecipe => ({
  wind: stetWind,
  release: {
    stamps: [more(under('ring', 1, 0.5, WHITE), { grow: -0.4 }), ...extra],
    scatter: scatter('bit', 'self', 4, WHITE, 0.6, 2.6, 0.2, 0, 0.1, 0.5),
  },
});
/** The Words of Binding at the feet; the player's own are resource-fx.ts's. */
const binding: SkillFxRecipe = {
  wind: { stamps: [upright('asterisk', 'self', 0.2, UNTIL_RELEASE, 0.4, INDIGO)] },
  release: { stamps: [flat('loop', 'self', 1, 0.9, INDIGO), theirWord(flat('word', 'self', 0.8, 2.5))] },
};
const turnedPage: Stamp[] = [
  line('lane', 7, 0.6, 0.4, ASH),
  upright('sheet', 'self', 0.8, 0.5, 1, WHITE),
  more(line('inkblot', 7, 0.4, 1.5, INDIGO), { alpha: 0.5 }),
];
const proofMark: Stamp[] = [
  line('loop', 0, 0.4, 0.4, RED),
  upright('streak', 'self', 0.2, 0.25, 1, RED),
  upright('streak', 'aim', 0.2, 0.25, 1, RED),
  upright('caret', 'self', 0.3, 0.7, 2.2, RED),
  upright('caret', 'aim', 0.3, 0.7, 2.2, RED),
];
const circled = (rings: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [upright('caret', 'aim', 0.2, UNTIL_RELEASE, 2, RED)] },
  release: { stamps: rings },
});
const circleRing = held(flat('loop', 'aim', radii(1), 9, RED));
/** One jump of a red line, for Redline and the free ones of The Red Pen. */
const redJump: Chain = { shape: 'strike', size: 0.06, life: 0.25, color: RED };
// The Sketch-Guard: graphite and blueprint blue (gloss-guard.ts draws the soldiers' own marks).
const BLUEPRINT: Vec3 = [0.29, 0.455, 0.68];
const GRAPHITE: Vec3 = [0.36, 0.34, 0.33];
// The Blank Page: green-ochre ink on paper white (gloss-kit.ts's PAGE_GREEN is the same ink for the Words).
const GREEN: Vec3 = [0.42, 0.5, 0.17];
const sketchWind: Phase = { stamps: [flat('scrawl', 'self', 0.8, UNTIL_RELEASE, GRAPHITE)] };
const draft: SkillFxRecipe = {
  wind: sketchWind,
  release: {
    stamps: [flat('dashring', 'self', 1.6, 0.8, BLUEPRINT)],
    scatter: scatter('bit', 'self', 4, GRAPHITE, 0.8, 1.4, 1.2, 3, 0.1, 0.5),
  },
  falls: { stamps: [blotted(0.9, 1.2)], from: 100, to: 700 },
};
/** Palimpsest's two readings come 600 and 1100 ms after the release. */
const palimpsest = (color: Vec3, second: Vec3, onHit?: Phase): SkillFxRecipe => ({
  wind: { stamps: [more(flat('word', 'self', 2, UNTIL_RELEASE, ASH), { alpha: 0.3 })] },
  release: {
    stamps: [0, 120, 240].map((deg) =>
      more(out('word', 2, 0.7, 0.6, INDIGO), { turn: deg * DEG, others: true, rot: LOOP_HAND }),
    ),
  },
  impact: {
    stamps: [
      more(flat('shock', 'self', 0, 0.4, color), { t: 600, light: true }),
      more(flat('shock', 'self', 0, 0.4, second), { t: 1100 }),
    ],
  },
  onHit,
});

export const GLOSSATOR_FX: Record<string, SkillFxRecipe> = {
  inkflick: {
    wind: beadWind,
    release: { stamps: [bead] },
    impact: { stamps: [blotted(0.6, 0.6)], scatter: drops(3, INDIGO) },
  },
  // Spatter.
  'inkflick:a': {
    wind: beadWind,
    release: { stamps: spread(more(bead, { size: 0.12 }), [-10, 0, 10]) },
    impact: { stamps: spread(blotted(0.6, 0.6), [-10, 10]) },
  },
  'inkflick:b': {
    wind: beadWind,
    release: { stamps: [bead] },
    impact: { stamps: [more(blotted(0.7, 2), { alpha: 0.6 })], scatter: drops(3, INDIGO) },
  },
  nibstroke: { wind: nibWind, release: { stamps: nibArcs(1.7, 0.2, RED) }, onHit: nibHit },
  'nibstroke:a': {
    wind: nibWind,
    release: { stamps: nibArcs(1.7, 0.2, RED) },
    onHit: { stamps: [upright('asterisk', 'self', 0.3, 0.5, 1.1, RED)] },
  },
  'nibstroke:b': { wind: nibWind, release: { stamps: nibArcs(2.6, 0.24, RED) }, onHit: nibHit },
  rubric: {
    wind: redBead,
    release: { stamps: [redStreak] },
    // The red drop, where it lands.
    impact: { stamps: [blotted(0.6, 0.6, RED)], scatter: drops(3, RED) },
    onHit: { stamps: [], scatter: scatter('spark', 'self', 3, FLAME, 0.3, 1.8, 1.4, 3, 0.1, 0.3) },
  },
  // Red Spill.
  'rubric:b': {
    wind: redBead,
    release: { stamps: [redStreak] },
    impact: { stamps: [blotted(0.9, 0.7, RED)], scatter: drops(4, RED) },
  },
  strikethrough: struckOut([]),
  // Second Pass.
  'strikethrough:a': struckOut([more(struckLine, { size: 0.3, life: 0.6, side: 0.5, t: 250 })]),
  'strikethrough:b': { ...struckOut([]), onHit: { stamps: [upright('caret', 'self', 0.3, 1.2, 2.2, RED)] } },
  blot: blotFall({ stamps: [blotPool(radii(1), 1.5)], scatter: blotDrops }),
  // Spilling: each of the three blasts draws its own, at the fork's radius.
  'blot:a': blotFall({ stamps: [blotPool(radii(0.7), 1.5)] }),
  // Soak.
  'blot:b': blotFall(
    { stamps: [held(blotPool(radii(1), 5))], scatter: blotDrops },
    { stamps: [flat('ripple', 'self', 0.6, 0.3, INDIGO)], from: 400, to: 5400, every: 500 },
  ),
  write_word: written(0.9, []),
  // A mending Word: a pen mark at the aim and a ripple where it is written. The Word itself is gloss-blank.ts's (the
  // others') or resource-fx.ts's (the hero's), so no held word is drawn here.
  word_mending: {
    wind: { stamps: [flat('mark', 'aim', 0.6, UNTIL_RELEASE, GREEN)] },
    release: { stamps: [flat('ripple', 'aim', 2.4, 0.5, GREEN)] },
  },
  // Stand By You: the dots close in on the figure as it is wound up, and at the release a ring and paper bits. The
  // ring that holds is gloss-blank.ts's stetring.
  stet_other: {
    wind: { stamps: [line('dots', 1.4, 0.1, UNTIL_RELEASE, GREEN)] },
    release: {
      stamps: [more(under('ring', 1, 0.5, GREEN), { grow: -0.4 })],
      scatter: scatter('bit', 'self', 4, WHITE, 0.6, 2.6, 0.2, 0, 0.1, 0.5),
    },
  },
  // Bold Type.
  'write_word:a': written(1.3, []),
  // Living Word: the tripwire is drawn as it is written.
  'write_word:b': written(0.9, [flat('dashring', 'aim', 1.2, 1.2, INDIGO)]),
  stet: stet([]),
  // Let It Stand.
  'stet:a': stet([held(under('ring', 1.2, 6, INDIGO))]),
  footnote: binding,
  turnpage: { release: { stamps: turnedPage } },
  // Dog-Ear: the Word is written halfway along.
  'turnpage:a': {
    release: { stamps: [...turnedPage, theirWord(out('word', 3.5, 0.7, 2.5))] },
  },
  transpose: { release: { stamps: proofMark } },
  circle: circled([circleRing]),
  // Ring Twice: the second ring is at the fork's radius.
  'circle:a': circled([circleRing, more(held(flat('loop', 'aim', 5, 9, RED)), { t: 150 })]),
  // Hand It Back: a red stroke along the dash, and the stamp where it ends.
  hand_back: {
    wind: { stamps: [line('dots', 7, 0.1, UNTIL_RELEASE, RED)] },
    release: { stamps: [line('strike', 7, 0.2, 0.6, RED)] },
    impact: { stamps: [flat('burst', 'aim', 0.6, 0.2, RED)] },
  },
  redline: {
    wind: { stamps: [upright('caret', 'aim', 0.2, UNTIL_RELEASE, 2.2, RED)] },
    release: { stamps: [flat('underline', 'aim', 0.8, 0.5, RED)] },
    chain: redJump,
    onHit: { stamps: [upright('caret', 'self', 0.25, 0.7, 2.2, RED)] },
  },
  // The Words themselves flare and burst (resource-fx.ts).
  read_aloud: {
    release: { stamps: [flat('ripple', 'self', 6, 0.45, INDIGO), upright('sheet', 'self', 0.8, 0.5, 1, WHITE)] },
  },
  draft_sword: draft,
  draft_archer: draft,
  first_draft: {
    wind: { stamps: [flat('scrawl', 'self', 2.2, UNTIL_RELEASE, GRAPHITE)] },
    release: {
      stamps: [flat('dashring', 'self', 2.5, 0.9, BLUEPRINT)],
      scatter: scatter('bit', 'self', 10, GRAPHITE, 2, 2, 1.6, 3, 0.12, 0.7),
    },
  },
  // Form Up: a blueprint ruled line flashes ahead, where the Wall is ruled.
  form_up: {
    wind: { stamps: [line('dots', 6, 0.08, UNTIL_RELEASE, BLUEPRINT)] },
    release: { stamps: [line('laser', 10, 0.12, 0.3, BLUEPRINT)] },
  },
  // Rub Out: the eraser's crumbs at the caster, and no shock (the sweep is gloss-guard.ts's).
  rub_out: {
    release: { stamps: [], scatter: scatter('bit', 'self', 5, GRAPHITE, 0.6, 1.4, 1.2, 3, 0.1, 0.6) },
  },
  palimpsest: palimpsest(INDIGO, RED),
  // Overwritten.
  'palimpsest:a': palimpsest(FROST, FROST, { stamps: [flat('hex', 'self', 0.6, 1.2, FROST)] }),
  redpen: {
    wind: { stamps: [more(worn('strike', 0.4, UNTIL_RELEASE, 1.2, RED), { tall: 0.2 })] },
    release: { stamps: [held(more(under('ring', 1, 8, RED), { alpha: 0.6 }))] },
    // The free Redline of each basic while the pen is held.
    chain: { ...redJump, held: 8000 },
  },
};
