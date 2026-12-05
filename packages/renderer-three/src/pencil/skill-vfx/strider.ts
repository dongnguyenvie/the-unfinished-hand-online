// Strider skill VFX recipes: fine graphite and ruler lines, Needle, Bramble, and Wind-Bow.
import { FX_COLORS } from '../pencil-fx';
import type { Vec3 } from '../pencil-types';
import { STRIDER_COLORS } from '../strider-glyphs';
import {
  aimRing,
  DEG,
  flat,
  held,
  line,
  more,
  out,
  radii,
  scatter,
  spread,
  UNTIL_RELEASE,
  upright,
  worn,
  type At,
  type Phase,
  type Scatter,
  type SkillFxRecipe,
  type Stamp,
} from './core';

const { WHITE, RED, INK, POISON, ASH } = FX_COLORS;

const nockWind: Phase = { stamps: [upright('caret', 'self', 0.2, UNTIL_RELEASE, 1.3, INK)] };
const arrow = more(flat('streak', 'self', 0.12, 0, INK), { fly: true });
const arrowHit: Phase = { stamps: [upright('burst', 'self', 0.3, 0.15, 1, INK)] };
const FAN = [-18, -9, 0, 9, 18] as const;
const fan: Phase = { stamps: spread(line('dots', 6, 0.08, UNTIL_RELEASE, INK), FAN) };
const fanShot: Phase = { stamps: spread(arrow, FAN) };
// The Needle: dark steel and mustard thread. What it does to whoever it strikes, and every thread that stays, are
// strider-needle.ts's held quads.
const { STEEL, THREAD } = STRIDER_COLORS;
/** Two stitching strokes on the ground toward the foe, one after the other. */
const cuts: Stamp[] = [-0.28, 0.28].map((side, i) =>
  more(line('ndlneedle', 1.5, 0.085, 0.18, STEEL), { side, t: 60 * i }),
);
/** A loose end of thread, `len` metres out from the caster (0: as far as the aim). */
const looseEnd = (len: number, life: number): Stamp => line('ndlthread', len, 0.11, life, THREAD);
// The Bramble: dark green vines and violet venom. What lies on the ground, flies or falls for as long as the sim says is
// strider-bramble.ts's held quads, which know whose it is: here the leaves, the burst of the flask and the closing cane.
const { VINE, VENOM } = STRIDER_COLORS;
const leaves = (at: At, count: number, spreadRadius: number): Scatter =>
  scatter('leaf', at, count, VINE, spreadRadius, 1.4, 1.2, 4, 0.12, 0.45);
const thornWind: Phase = { stamps: [upright('spikes', 'self', 0.2, UNTIL_RELEASE, 1.3, VINE)] };
const loosedThorn: Phase = { stamps: [], scatter: leaves('self', 2, 0.2) };
const drip: Phase = { stamps: [], scatter: scatter('mote', 'self', 3, VENOM, 0.3, 1.6, 1.2, 6, 0.09, 0.5) };
// The Wind-Bow: folded paper and moving air. Its arrows in flight, lines of air, volley and eye are strider-wind.ts's
// held quads, which know whose they are: here the shreds of paper and the dust.
const { TEAL, PAPER } = STRIDER_COLORS;
/** Shreds of paper flung off a point. */
const shreds = (count: number, color: Vec3 = PAPER): Scatter =>
  scatter('bit', 'self', count, color, 0.35, 1.8, 1.5, 4, 0.11, 0.45);
const nocked: Phase = { stamps: [], scatter: scatter('puff', 'self', 2, WHITE, 0.3, 0.6, 0.5, 0, 0.14, 0.35) };
const snapped: Phase = { stamps: [], scatter: shreds(4) };
const windHit: Phase = { stamps: [], scatter: shreds(3, TEAL) };
/** A trap is set down: leaves off the vine. The loop, its springing and what Dead End does with it are the part's. */
const trapLaid: SkillFxRecipe = { release: { stamps: [], scatter: leaves('aim', 5, 1.2) } };
const caltrops = (at: At): SkillFxRecipe => ({
  release: { stamps: [], scatter: scatter('bit', at, 6, VINE, 1.6, 1.6, 1, 4, 0.11, 0.45) },
  pulse: { stamps: [], scatter: scatter('spark', 'self', 2, VINE, 0.3, 1.6, 1.2, 3, 0.1, 0.25), to: 7000, every: 500 },
});
const mist: Scatter = scatter('puff', 'self', 3, WHITE, 0.5, 0.6, 0.8, 0, 0.15, 0.5);
const tumbleMarks: Stamp[] = [
  flat('arc', 'self', 0.6, 0.2, INK),
  line('lane', 5.5, 0.4, 0.35, WHITE),
  more(line('dots', 6, 0.08, 0.6, INK), { own: true }),
];
/** A leap lands 450 ms on: dust where the hero comes down. The hook, its line and the ring are strider-needle.ts's. */
const hookLand: Phase = {
  stamps: [],
  scatter: { ...scatter('puff', 'aim', 4, WHITE, 0.6, 0.7, 1.2, 0, 0.15, 0.5), t: 450 },
};
/** Taut Line: a needle left standing where the leap began, for as long as it can pull the hero back. */
const hookPin: Phase = {
  stamps: [
    held(more(upright('ndlneedle', 'self', 0.13, 3.45, 0.6, STEEL), { tall: 5, rot: Math.PI })),
    held(flat('ndlstitch', 'self', 0.75, 3.45, THREAD)),
  ],
};
/** The thorns of a rain fall for as long as it does (strider-bramble.ts): here its ring and the venom where it begins. */
const thornRain = (extra: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [aimRing(UNTIL_RELEASE, VENOM)] },
  release: { stamps: [] },
  impact: {
    stamps: [more(flat('inkblot', 'aim', radii(0.8), 1.4, VENOM), { alpha: 0.4 }), ...extra],
    scatter: scatter('bit', 'aim', 6, VINE, 2.4, 0, 0, 0, 0.12, 0.6),
  },
});
/** Four ticks closing on the quarry, then the mark that rides it for the content's eight seconds. */
const markWind: Phase = {
  stamps: [
    [0.9, 0],
    [-0.9, 0],
    [0, 0.9],
    [0, -0.9],
  ].map(([ahead, side]) => more(flat('caret', 'aim', 0.2, UNTIL_RELEASE, INK), { ahead, side })),
};
const huntersMark = (ring: number): SkillFxRecipe => ({
  wind: markWind,
  release: {
    stamps: [
      held(more(upright('asterisk', 'aim', 0.35, 8, 2.6, INK), { follow: true, spin: 1 })),
      flat('ring', 'aim', ring, 0.6, INK),
    ],
  },
});
/** The string drawn. A SkillCast's hit delay stops at 630 ms and the draw takes longer: the shot comes 200 ms on. */
const stringWind: Phase = { stamps: [], scatter: scatter('puff', 'self', 3, WHITE, 0.9, 0.4, 0.3, 0, 0.16, 0.55) };
const loosed: Phase = { stamps: [more(flat('ripple', 'self', 1.8, 0.35, PAPER), { t: 200, light: true })] };
const flask = more(upright('burst', 'self', 0.25, 0, 1, VENOM), { fly: true });
/** A Venom Burst's circle falls 350 ms after the release. */
const venom = (extra: Stamp[], drops: number): SkillFxRecipe => ({
  wind: { stamps: [aimRing(UNTIL_RELEASE, VENOM)] },
  release: { stamps: [flask] },
  impact: {
    stamps: [
      more(flat('brsplash', 'aim', radii(1), 0.8, VENOM), { t: 350, light: true }),
      more(flat('inkblot', 'aim', radii(0.7), 1.2, VENOM), { t: 350, alpha: 0.45 }),
      ...extra,
    ],
    scatter: { ...scatter('mote', 'aim', drops, VENOM, 1, 2.8, 2, 7, 0.11, 0.55), t: 350 },
  },
});
const dusk: Phase = { stamps: [more(flat('ring', 'self', 0, UNTIL_RELEASE, STEEL), { grow: -0.5 })] };
/** A needle falling point down, `turn` degrees round the caster and `ahead` metres out. */
const needleFall = (turn: number, ahead: number, t: number): Stamp => ({
  ...upright('ndlneedle', 'line', 0.1, 0.36, 0.7, STEEL),
  ahead,
  turn: turn * DEG,
  tall: 6,
  rot: Math.PI,
  fall: 4,
  t,
});
const nightRelease: Phase = {
  stamps: [
    flat('zone', 'self', 0, 1.6, STEEL),
    // Every other needle is the player's own: another's dusk is thinner.
    ...[20, 80, 140, 200, 260, 320].map((turn, i) =>
      more(needleFall(turn, i & 1 ? 4.4 : 2.7, ((i * 5) % 6) * 40), { own: (i & 1) === 1 }),
    ),
  ],
};

export const STRIDER_FX: Record<string, SkillFxRecipe> = {
  quickshot: { wind: nockWind, release: { stamps: [arrow] }, onHit: arrowHit },
  // Split.
  'quickshot:a': {
    wind: nockWind,
    release: { stamps: [more(arrow, { side: -0.15 }), more(arrow, { side: 0.15 })] },
    onHit: arrowHit,
  },
  twincut: { release: { stamps: cuts } },
  // Viper Cuts.
  'twincut:a': {
    release: { stamps: cuts },
    onHit: { stamps: [], scatter: scatter('mote', 'self', 3, POISON, 0.3, 1.8, 1.2, 6, 0.08, 0.5) },
  },
  // Lunge: the thread it darts along.
  'twincut:b': { release: { stamps: [looseEnd(0, 0.35), ...cuts] } },
  thornshot: { wind: thornWind, release: loosedThorn, onHit: drip },
  arrowfan: { wind: fan, release: fanShot, onHit: arrowHit },
  // Hobble.
  'arrowfan:b': { wind: fan, release: fanShot, onHit: { stamps: [flat('links', 'self', 0.3, 0.7, ASH)] } },
  piercingshot: { wind: nocked, release: snapped, onHit: windHit },
  // Exposing. Twin Draw's second arrow is strider-wind.ts's.
  'piercingshot:a': {
    wind: nocked,
    release: snapped,
    onHit: { stamps: [upright('caret', 'self', 0.3, 1.5, 2.4, RED)] },
  },
  // The paper snaps off the string. The arrow, its wait, its way home and what it cuts are strider-wind.ts's.
  folded_arrow: { wind: nocked, release: snapped },
  // The strokes at the boots and the bow are strider-wind.ts's.
  run_wind: { release: { stamps: [flat('ripple', 'self', 1.6, 0.4, PAPER)], scatter: shreds(4, TEAL) } },
  // The pouch bursts: steel-grey smoke and the ends of its drawstring. The stitched ring is the Stun's reach
  // (strider-needle.ts).
  smokepouch: {
    release: {
      stamps: [flat('cloud', 'self', 0, 1.4, STEEL), ...spread(more(looseEnd(1.6, 0.9), { ahead: 1 }), [25, 150, 265])],
      scatter: scatter('puff', 'self', 5, ASH, 2, 0.8, 0.8, 0, 0.3, 0.9),
    },
  },
  snaretrap: trapLaid,
  // Dropped at the hero's feet; the Scatter fork throws them to the aim.
  caltrops: caltrops('self'),
  'caltrops:b': caltrops('aim'),
  // The cord itself is event 50's: here the leaves where it is tied.
  trip_cord: { release: { stamps: [], scatter: leaves('aim', 4, 0.4) } },
  // A cane closes round the archer; the brambles round what lies are the part's.
  dead_end: {
    release: {
      stamps: [more(flat('brbramble', 'self', 2.4, 1.1, VINE), { light: true })],
      scatter: leaves('self', 10, 2),
    },
  },
  tumble: { release: { stamps: tumbleMarks, scatter: mist } },
  // Caltrop Roll: what it leaves lies for the trail's three seconds.
  'tumble:b': {
    release: {
      stamps: [...tumbleMarks, ...[1, 2.75, 4.5].map((m) => held(out('spikes', m, 0.5, 3, ASH)))],
      scatter: mist,
    },
  },
  grapple: { release: { stamps: [] }, impact: hookLand },
  // Backstep Hook: a row of stitches over the head while an Opening struck readies the hook again.
  'grapple:a': {
    release: {
      stamps: [more(worn('ndlstitch', 0.36, 1.5, 2.45, THREAD), { tall: 0.5, own: true, t: 450 })],
    },
    impact: hookLand,
  },
  'grapple:b': { release: hookPin, impact: hookLand },
  // The thread and the stroke through the foe are strider-needle.ts's: here the dust of the step.
  thread_through: {
    release: { stamps: [], scatter: scatter('puff', 'self', 3, WHITE, 0.4, 0.6, 0.8, 0, 0.15, 0.4) },
  },
  rainofarrows: thornRain([]),
  // Venom Rain: all venom.
  'rainofarrows:a': thornRain([flat('brsplash', 'aim', radii(1), 0.9, VENOM)]),
  // Trap Shower: it falls on what lies, which only the part knows.
  'rainofarrows:b': {
    wind: { stamps: [aimRing(UNTIL_RELEASE, VENOM)] },
    release: { stamps: [flat('ripple', 'self', 2, 0.4, VINE)], scatter: leaves('self', 4, 0.6) },
  },
  huntersmark: huntersMark(0.9),
  // Pack Hunt: all within 4 m are Marked.
  'huntersmark:a': huntersMark(4),
  longdraw: { wind: stringWind, release: loosed, onHit: { stamps: [], scatter: shreds(6) } },
  // Pinning.
  'longdraw:b': { wind: stringWind, release: loosed, onHit: { stamps: [flat('pin', 'self', 0.35, 0.9, TEAL)] } },
  // The volley follows the hero: its air and its arrows are strider-wind.ts's.
  hundredarrows: {
    wind: nocked,
    release: { stamps: [flat('ripple', 'self', 3.5, 0.5, TEAL)], scatter: shreds(6) },
  },
  // The eye over the head is strider-wind.ts's.
  hawkseye: {
    release: { stamps: [flat('ripple', 'self', 2, 0.4, TEAL)] },
    // Its crits Mark.
    pulse: { stamps: [upright('caret', 'self', 0.3, 1.2, 2.4, RED)], to: 8000, crit: true },
  },
  venomburst: venom([], 6),
  // Acid Splash: wider, to where the doses are passed on.
  'venomburst:a': venom([more(flat('brsplash', 'aim', radii(1.5), 0.7, VENOM), { t: 460, alpha: 0.6 })], 9),
  // Trigger Flask: what it touches goes off.
  'venomburst:b': venom([more(flat('brbramble', 'aim', radii(1), 0.8, VINE), { t: 350 })], 5),
  // The needles drawn back, and each cut through its foe, are strider-needle.ts's: here the thread that follows them.
  shadowfang: { release: { stamps: [looseEnd(2.4, 0.3)] } },
  // Flurry: two ends of it.
  'shadowfang:a': { release: { stamps: spread(looseEnd(2.4, 0.3), [-22, 22]) } },
  // The dusk falls like a cloth full of needles; the stitched ring and the foes sewn shut are strider-needle.ts's.
  nightfall: { wind: dusk, release: nightRelease },
  // Dusk Echo.
  'nightfall:b': {
    wind: dusk,
    release: nightRelease,
    impact: {
      stamps: [
        more(flat('shock', 'self', 0, 0.4, STEEL), { t: 350 }),
        more(flat('ndlstitch', 'self', 0, 0.7, THREAD), { t: 350 }),
      ],
    },
  },
};
