// Emberwright skill VFX recipes: crayon for fire, hatching for frost, graphite and sky blue for storm.
import { FX_COLORS } from '../pencil-fx';
import {
  aimRing,
  DEG,
  flakes,
  flat,
  held,
  line,
  more,
  out,
  pillar,
  radii,
  scatter,
  spread,
  under,
  UNTIL_RELEASE,
  upright,
  worn,
  type Phase,
  type Pulse,
  type Scatter,
  type SkillFxRecipe,
  type Stamp,
} from './core';

const { GOLD, WHITE, SKY, FLAME, FROST, INK, VIOLET, OCHRE, CHAR, ASH } = FX_COLORS;

const scorchLine = (len: number, size: number): Stamp => more(line('inkblot', len, size, 1.5, CHAR), { alpha: 0.5 });

const sparkWind: Phase = { stamps: [upright('caret', 'self', 0.25, UNTIL_RELEASE, 1.3, INK)] };
const bolt = line('laser', 0, 0.08, 0.18, SKY);
const boltBurst = upright('burst', 'aim', 0.4, 0.18, 1, SKY);
const frostWind: Phase = { stamps: [upright('snowflake', 'self', 0.25, UNTIL_RELEASE, 1.3, FROST)] };
const shard = more(flat('streak', 'self', 0.2, 0, FROST), { fly: true });
const rimeStar = upright('snowflake', 'aim', 0.6, 0.4, 1, FROST);
const moteWind: Phase = { stamps: [upright('loop', 'self', 0.2, UNTIL_RELEASE, 1.2, FLAME)] };
const ember = more(upright('burst', 'self', 0.25, 0, 1, FLAME), { fly: true });
const emberStain = flat('inkblot', 'aim', 0.6, 0.7, CHAR);
const emberSparks = (count: number): Scatter => scatter('spark', 'aim', count, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3);
const boltWind: Phase = { stamps: [upright('scrawl', 'self', 0.4, UNTIL_RELEASE, 1.2, FLAME)] };
const emberBolt = more(flat('streak', 'self', 0.35, 0, FLAME), { fly: true });
const boltRelease: Phase = { stamps: [emberBolt], scatter: scatter('bit', 'self', 4, ASH, 0.3, 1.2, 1, 3, 0.1, 0.4) };
const boltImpact: Phase = {
  stamps: [more(flat('flames', 'aim', 0.8, 0.5, FLAME), { light: true }), flat('inkblot', 'aim', 0.7, 1.2, CHAR)],
};
const lanceWind: Phase = {
  stamps: [upright('strike', 'self', 0.6, UNTIL_RELEASE, 1.2, FROST)],
  scatter: scatter('puff', 'self', 2, WHITE, 0.3, 0.6, 0.5, 0, 0.14, 0.3),
};
const lance: Phase = { stamps: [line('laser', 10, 0.15, 0.26, FROST)] };
const frostChips = (count: number): Scatter => scatter('bit', 'self', count, FROST, 0.4, 1.6, 1.4, 4, 0.1, 0.4);
const ruleWind: Phase = { stamps: [upright('frostchime', 'self', 0.3, UNTIL_RELEASE, 1.4, FROST)] };
const ruleRelease: Phase = { stamps: [], scatter: scatter('puff', 'aim', 4, WHITE, 0.8, 0.5, 0.7, 0, 0.16, 0.5) };
const hammerWind: Phase = { stamps: [worn('frosthammer', 0.55, UNTIL_RELEASE, 2.1, FROST)] };
/** The ring of the hammer on what it struck. */
const hammerHit = (size: number): Phase => ({ stamps: [upright('frostring', 'self', size, 0.3, 1, FROST)] });
const chainWind: Phase = { stamps: [upright('asterisk', 'self', 0.3, UNTIL_RELEASE, 1.4, INK)] };
const chainArc: Phase = { stamps: [line('arc', 0, 0.6, 0.25, VIOLET)] };
const chainHit: Phase = { stamps: [upright('burst', 'self', 0.4, 0.18, 1, VIOLET)] };
const cauterWind: Phase = { stamps: [more(under('inkblot', 0.9, UNTIL_RELEASE, CHAR), { alpha: 0.5, grow: -2.5 })] };
const cauterTwist = more(under('vortex', 1.2, 0.6, FLAME), { spin: 6 });
const cauterHeal = (count: number): Scatter => scatter('heal', 'self', count, GOLD, 0.7, 1, 0, 0, 0.16, 0.9);
const wardWind: Phase = { stamps: [flat('dashring', 'self', 0, UNTIL_RELEASE, FROST)] };
const wreathWind: Phase = { stamps: [flat('ring', 'self', 0.9, UNTIL_RELEASE, FLAME)] };
/** A flame wreath of `count` tongues about the caster. */
const wreath = (count: number): Phase => ({
  stamps: [
    ...Array.from({ length: count }, (_, i) =>
      more(out('flames', 2.7, 0.5, 0.4, FLAME), { turn: (i * 360 * DEG) / count }),
    ),
    flat('shock', 'self', 0, 0.38, FLAME),
    held(more(under('ring', 1.4, 4, GOLD), { alpha: 0.4 })),
  ],
});
const emberLand: Stamp[] = [
  more(flat('flames', 'aim', 1, 0.6, FLAME), { t: 250, light: true }),
  more(flat('inkblot', 'aim', 1.2, 1.5, CHAR), { t: 250 }),
];
const emberHop: Phase = { stamps: [more(flat('streak', 'self', 0.4, 0, FLAME), { fly: true })] };
const hopWind: Phase = { stamps: [aimRing(0.25, FLAME, 1.2)] };
/** Inkfall's blot falls 900 ms after the release, and its guide stands until then. */
const fallWind: Phase = { stamps: [aimRing(1.1, CHAR), flat('mark', 'aim', 0, 1.1, FLAME)] };
const inkfall = (size: number, lake: Stamp, pulse?: Pulse): SkillFxRecipe => ({
  wind: fallWind,
  release: { stamps: [] },
  impact: {
    stamps: [
      more(lake, { t: 900 }),
      more(flat('flames', 'aim', radii(size * 0.8), 0.5, FLAME), { t: 900, light: true }),
    ],
    scatter: { ...flakes('aim', 6, CHAR), t: 900 },
  },
  pulse,
  shake: 0.1,
  shakeAt: 900,
});
const ventWind: Phase = { stamps: [flat('crack', 'self', 1.2, UNTIL_RELEASE, CHAR)] };
const firestorm = (size: number, extra: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [flat('vortex', 'self', 1, UNTIL_RELEASE, FLAME)] },
  release: {
    stamps: [
      held(more(under('vortex', radii(size), 9, FLAME), { spin: 6, alpha: 0.6 })),
      held(more(under('zone', radii(size), 9, FLAME), { alpha: 0.3 })),
      ...extra,
    ],
    scatter: { ...flakes('self', 6, ASH, 2), t: 9000, follow: true },
  },
  pulse: { stamps: [flat('flames', 'self', 0.35, 0.3, FLAME)], to: 9000, every: 500 },
});
const stormWind: Phase = { stamps: [under('dashring', 0, UNTIL_RELEASE, INK)] };
// The Kiln's fired clay. The shell, the shut door and what they burst into are the web app's (kiln-fx.ts).
const glazeWind: Phase = { stamps: [worn('kilnshard', 0.3, UNTIL_RELEASE, 2.1, OCHRE)] };
const glazeSet: Phase = { stamps: [], scatter: scatter('kilnshard', 'self', 6, OCHRE, 0.9, 1.2, -1.4, 3, 0.16, 0.45) };
// Wide Spark's six are thin strokes: six of the whole ember are over a basic skill's budget.
const littleEmber = more(ember, { shape: 'spark', size: 0.22 });
/** Embers of the Cinderling, each flying its own way, in degrees off the aim. */
const emberFan = (one: Stamp, turns: readonly number[]): Phase => ({ stamps: spread(one, turns) });
const stormEdge = held(more(under('arc', radii(1), 5, INK), { spin: 5 }));
// The Storm-Nib's violet. Its nibs, their lines and Ruled Bolt's charge and beam are the web app's (nib-fx.ts): the
// cast event's delay is shorter than that charge.
const setNibWind: Phase = { stamps: [upright('nibfly', 'self', 0.28, UNTIL_RELEASE, 2, VIOLET)] };
const lunge: Phase = {
  stamps: [line('lane', 0, 0.5, 0.35, VIOLET)],
  scatter: scatter('spark', 'self', 5, VIOLET, 0.4, 1.6, 1.4, 3, 0.14, 0.3),
};

export const EMBERWRIGHT_FX: Record<string, SkillFxRecipe> = {
  spark: { wind: sparkWind, release: { stamps: [bolt] }, impact: { stamps: [boltBurst] } },
  // Forked Spark.
  'spark:a': {
    wind: sparkWind,
    release: { stamps: spread(more(bolt, { size: 0.07 }), [-15, 0, 15]) },
    onHit: { stamps: [upright('burst', 'self', 0.6, 0.18, 1, SKY)] },
  },
  frostshard: {
    wind: frostWind,
    release: { stamps: [shard], scatter: scatter('bit', 'self', 3, WHITE, 0.3, 1, 1, 3, 0.08, 0.3) },
    impact: { stamps: [rimeStar], scatter: scatter('puff', 'aim', 2, WHITE, 0.3, 0.6, 0.8, 0, 0.12, 0.4) },
  },
  // Shatter.
  'frostshard:a': {
    wind: frostWind,
    release: { stamps: [shard] },
    impact: { stamps: [rimeStar] },
    onHit: { stamps: [], scatter: scatter('bit', 'self', 5, FROST, 0.4, 2, 1.8, 4, 0.1, 0.45) },
  },
  // Hoarfrost.
  'frostshard:b': {
    wind: frostWind,
    release: { stamps: spread(shard, [-12, 0, 12]) },
    impact: { stamps: [rimeStar] },
    onHit: { stamps: [flat('snowflake', 'self', 0.35, 0.35, FROST)] },
  },
  // Three embers; Wide Spark six smaller ones in a half circle, Single Coal one great one.
  cinderling: {
    wind: moteWind,
    release: emberFan(ember, [-24, 0, 24]),
    impact: { stamps: [], scatter: emberSparks(2) },
  },
  'cinderling:a': {
    wind: moteWind,
    release: emberFan(littleEmber, [-79, -47, -16, 16, 47, 79]),
    impact: { stamps: [emberStain] },
  },
  'cinderling:b': {
    wind: moteWind,
    release: { stamps: [more(ember, { size: 0.45 })] },
    impact: {
      stamps: [emberStain, more(upright('burst', 'aim', 0.6, 0.22, 1, FLAME), { light: true })],
      scatter: emberSparks(2),
    },
  },
  emberbolt: { wind: boltWind, release: boltRelease, impact: boltImpact },
  // Trefoil.
  'emberbolt:a': {
    wind: boltWind,
    release: { ...boltRelease, stamps: spread(more(emberBolt, { size: 0.25 }), [-14, 0, 14]) },
    impact: { stamps: spread(flat('flames', 'aim', 0.6, 0.5, FLAME), [-14, 0, 14]) },
  },
  // Slow Burn.
  'emberbolt:b': {
    wind: boltWind,
    release: boltRelease,
    impact: boltImpact,
    onHit: { stamps: [upright('flames', 'self', 0.35, 1.5, 0.6, FLAME)] },
  },
  icelance: {
    wind: lanceWind,
    release: lance,
    onHit: { stamps: [flat('snowflake', 'self', 0.45, 0.5, FROST)], scatter: frostChips(3) },
  },
  // Rime: a beam held for its four ticks.
  'icelance:a': {
    wind: lanceWind,
    release: { stamps: [held(line('beam', 9, 0.9, 0.5, FROST))] },
    pulse: { stamps: [], scatter: frostChips(2), to: 500, every: 100 },
  },
  // Shatterpoint.
  'icelance:b': { wind: lanceWind, release: lance, onHit: { stamps: [flat('hex', 'self', 0.6, 0.9, FROST)] } },
  chainlightning: {
    wind: chainWind,
    release: chainArc,
    onHit: chainHit,
    chain: { shape: 'arc', size: 0.35, life: 0.25, color: VIOLET },
  },
  // Cauterize. The Heat under the hero goes by itself as it is vented (resource-fx.ts).
  mend: { wind: cauterWind, release: { stamps: [cauterTwist], scatter: cauterHeal(6) } },
  // Searing.
  'mend:a': {
    wind: cauterWind,
    release: { stamps: [cauterTwist, flat('ring', 'self', 3, 0.4, FLAME)], scatter: cauterHeal(4) },
    onHit: { stamps: [], scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3) },
  },
  frostward: {
    wind: wardWind,
    release: { stamps: [flat('shock', 'self', 0, 0.45, FROST), held(under('ring', 1.6, 5, FROST))] },
    onHit: { stamps: [flat('hex', 'self', 0.6, 1.2, FROST)] },
  },
  // Cold Snap: wider, and no Barrier.
  'frostward:b': {
    wind: { stamps: [flat('dashring', 'self', radii(1.5), UNTIL_RELEASE, FROST)] },
    release: { stamps: [flat('shock', 'self', radii(1.5), 0.5, FROST)] },
    onHit: { stamps: [flat('snowflake', 'self', 0.4, 0.5, FROST)] },
  },
  flamewreath: { wind: wreathWind, release: wreath(5) },
  // Wreath of Thorns: the second ring.
  'flamewreath:a': {
    wind: wreathWind,
    release: wreath(4),
    impact: { stamps: [more(flat('shock', 'self', radii(0.7), 0.35, FLAME), { t: 450 })] },
  },
  galestep: {
    wind: { stamps: [flat('arc', 'self', 0.8, 0.2, WHITE)] },
    release: {
      stamps: [line('lane', 6, 0.6, 0.4, WHITE), ...[1, 3, 5].map((m) => out('flames', m, 0.5, 0.9, FLAME))],
    },
    impact: { stamps: [scorchLine(6, 0.35)] },
  },
  emberstep: { wind: hopWind, release: emberHop, impact: { stamps: emberLand } },
  // Banked Coals: the blot burns on for the zone's five seconds.
  'emberstep:a': {
    wind: hopWind,
    release: emberHop,
    impact: { stamps: [emberLand[0] as Stamp, held(more(emberLand[1] as Stamp, { life: 5 }))] },
    pulse: {
      stamps: [],
      scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3),
      from: 250,
      to: 5250,
      every: 500,
    },
  },
  inkfall: inkfall(1, flat('inkblot', 'aim', 0, 1.4, CHAR)),
  // Thick Blot: one wide drop at the caster's feet, whose ground burns on.
  'inkfall:a': {
    wind: { stamps: [flat('dashring', 'self', radii(1.4), 1.1, CHAR), flat('mark', 'self', radii(1.4), 1.1, FLAME)] },
    release: { stamps: [] },
    impact: {
      stamps: [
        more(held(flat('inkblot', 'self', radii(1.4), 5, CHAR)), { t: 900 }),
        more(flat('flames', 'self', radii(1.1), 0.5, FLAME), { t: 900, light: true }),
      ],
      scatter: { ...flakes('self', 6, CHAR), t: 900 },
    },
    pulse: {
      stamps: [],
      scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3),
      from: 900,
      to: 5900,
      every: 500,
    },
    shake: 0.1,
    shakeAt: 900,
  },
  // Split Ink: each drop finds its foe; the Blast events ring where they fall.
  'inkfall:b': inkfall(1, flat('inkblot', 'aim', 0, 1.4, CHAR)),
  vent: {
    wind: ventWind,
    release: {
      stamps: [
        more(flat('shock', 'self', 0, 0.5, FLAME), { light: true }),
        more(flat('ring', 'self', 0, 0.8, CHAR), { alpha: 0.5 }),
      ],
      scatter: flakes('self', 8, ASH),
    },
    shake: 0.2,
  },
  // Backdraft: all or nothing, so the ground cracks wider. A shut door's Vent is drawn over this (kiln-fx.ts).
  'vent:a': {
    wind: ventWind,
    release: {
      stamps: [
        more(flat('shock', 'self', 0, 0.5, FLAME), { light: true }),
        flat('crack', 'self', radii(0.8), 0.8, CHAR),
      ],
      scatter: flakes('self', 8, ASH),
    },
    shake: 0.2,
  },
  // Residual Heat: a ring of it stays warm about the feet.
  'vent:b': {
    wind: ventWind,
    release: {
      stamps: [
        more(flat('shock', 'self', 0, 0.5, FLAME), { light: true }),
        more(flat('ring', 'self', radii(0.45), 1.4, OCHRE), { alpha: 0.7 }),
      ],
      scatter: flakes('self', 6, ASH),
    },
    shake: 0.15,
  },
  firestorm: firestorm(1, []),
  // Wide.
  'firestorm:a': firestorm(1.3, []),
  // Eye of the Storm: the inner ring that hits harder.
  'firestorm:b': firestorm(1, [held(under('ring', 3.3, 9, GOLD))]),
  deepfreeze: {
    wind: { stamps: [more(flat('snowflake', 'self', 1.2, UNTIL_RELEASE, FROST), { spin: 2 })] },
    release: {
      stamps: [more(flat('shock', 'self', 0, 0.55, FROST), { light: true }), flat('snowflake', 'self', 0, 0.7, FROST)],
    },
    onHit: { stamps: [flat('hex', 'self', 0.7, 1.5, FROST)] },
    shake: 0.15,
  },
  // The strikes fall one by one over the next seconds: each foe struck gets its bolt from the pulse.
  stormcall: {
    wind: { stamps: [more(flat('cloud', 'aim', 4, UNTIL_RELEASE, INK), { alpha: 0.5 })] },
    release: { stamps: [more(flat('sigil', 'self', 2.2, 1, VIOLET), { light: true })] },
    pulse: {
      stamps: [pillar('self', 0.3, 0.25, 8, VIOLET), flat('spikes', 'self', 0.5, 0.4, INK)],
      from: 200,
      to: 2800,
      every: 150,
    },
    shake: 0.15,
  },
  stormring: {
    wind: stormWind,
    release: { stamps: [held(under('ring', radii(1.3), 5, VIOLET)), stormEdge] },
    pulse: { stamps: [upright('burst', 'self', 0.3, 0.16, 1, VIOLET)], to: 5000, every: 400 },
  },
  // Arc Trap: a still, broken ring that waits ten seconds where it was laid, and one burst when it is stepped in.
  'stormring:b': {
    wind: stormWind,
    release: {
      stamps: [
        held(flat('dashring', 'self', radii(1), 10, VIOLET)),
        held(more(flat('sigil', 'self', radii(0.55), 10, INK), { alpha: 0.7 })),
      ],
    },
    sprung: {
      stamps: [
        more(upright('burst', 'aim', 1.2, 0.3, 1.2, VIOLET), { light: true }),
        flat('spikes', 'aim', radii(1), 0.35, VIOLET),
      ],
      sides: [0],
      to: 10000,
    },
  },
  crackle_glaze: { wind: glazeWind, release: glazeSet },
  set_nib: { wind: setNibWind, release: { stamps: [] } },
  ruled_bolt: { release: { stamps: [] } },
  back_to_nib: { release: lunge, onHit: { stamps: [upright('burst', 'self', 0.4, 0.18, 1, VIOLET)] } },
  // The lines, the crossings and what the hammer eats are the Emberwright's own layer.
  frost_rule: { wind: ruleWind, release: ruleRelease },
  // Snap Frost: the ice already creaks where the line is drawn.
  'frost_rule:a': { wind: ruleWind, release: { ...ruleRelease, stamps: [flat('frostcrack', 'aim', 0.8, 0.5, FROST)] } },
  // Crossbar: the second stroke.
  'frost_rule:b': {
    wind: ruleWind,
    release: { ...ruleRelease, stamps: [upright('frostchime', 'aim', 0.6, 0.35, 0.9, FROST)] },
  },
  hammer_tap: {
    wind: hammerWind,
    release: { stamps: [flat('frostsweep', 'self', 4.5, 0.38, FROST)], scatter: frostChips(4) },
    onHit: hammerHit(0.55),
  },
  // Full Swing: no arc, the whole weight on one.
  'hammer_tap:a': {
    wind: hammerWind,
    release: {
      stamps: [upright('frosthammer', 'aim', 0.8, 0.28, 1.4, FROST), flat('shock', 'aim', 1.2, 0.35, FROST)],
      scatter: frostChips(4),
    },
    onHit: hammerHit(0.9),
  },
};
