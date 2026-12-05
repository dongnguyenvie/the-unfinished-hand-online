// Cyborg skill VFX recipes: the cyan technical pen on graph paper.
import { FX_COLORS } from '../pencil-fx';
import {
  aimRing,
  DEG,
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
  type Chain,
  type Phase,
  type Pulse,
  type Scatter,
  type SkillFxRecipe,
  type Stamp,
} from './core';

const { GOLD, WHITE, LEAFY, RED, FLAME, FROST, INK, VIOLET, CYAN } = FX_COLORS;

// Skills that send jumps or blasts draw on the sim's own events.
const lockWind: Phase = { stamps: [upright('caret', 'self', 0.2, UNTIL_RELEASE, 1.3, CYAN)] };
const laser = line('laser', 22, 0.06, 0.16, CYAN);
const laserHit: Phase = { stamps: [], scatter: scatter('bit', 'self', 2, CYAN, 0.3, 1.6, 1.4, 4, 0.08, 0.25) };
const laserJumps: Chain = { shape: 'laser', size: 0.06, life: 0.2, color: CYAN };
const fistWind: Phase = {
  stamps: [-0.25, 0.25].map((side) => more(worn('strike', 0.5, UNTIL_RELEASE, 1, CYAN), { side, tall: 0.2 })),
};
const rails = (turns: readonly number[]): Stamp[] =>
  turns.flatMap((deg) =>
    [-0.25, 0.25].map((side) => more(line('strike', 22, 0.04, UNTIL_RELEASE, CYAN), { side, turn: deg * DEG })),
  );
const scanBeam = (size: number): Stamp => line('beam', 22, size, 0.45, CYAN);
const scanned: Phase = { stamps: [], scatter: scatter('bit', 'self', 1, WHITE, 0.2, 1.4, 1, 3, 0.08, 0.2) };
const HEADS = [-18, 0, 18] as const;
const descentWind: Phase = {
  stamps: [1, 0.7, 0.4].map((n) => flat('dashring', 'aim', radii(n), UNTIL_RELEASE, CYAN)),
};
const descent = (impact?: Phase): SkillFxRecipe => ({
  wind: descentWind,
  release: { stamps: [] },
  impact,
  // The last of the strikes has fallen by then, Enhance's four more with it.
  falls: { stamps: [pillar('aim', 0.4, 0.22, 5, CYAN), flat('ring', 'aim', 1.2, 0.4, CYAN)], from: 200, to: 1500 },
});
const wallWind: Phase = { stamps: [flat('hex', 'self', 0.9, UNTIL_RELEASE, CYAN)] };
const firewall = (extra: Stamp[]): SkillFxRecipe => ({
  wind: wallWind,
  release: {
    stamps: [
      held(more(worn('hex', 0.9, 6, 0.9, CYAN), { alpha: 0.5 })),
      flat('ripple', 'self', 0, 0.4, CYAN),
      ...extra,
    ],
  },
  onHit: { stamps: [], scatter: scatter('spark', 'self', 2, CYAN, 0.3, 1.8, 1.4, 3, 0.12, 0.3) },
});
const hallucination = (impact?: Phase): SkillFxRecipe => ({
  wind: {
    stamps: [flat('ring', 'self', 0, UNTIL_RELEASE, VIOLET), flat('ring', 'self', radii(0.8), UNTIL_RELEASE, CYAN)],
  },
  release: {
    stamps: [more(flat('shock', 'self', 0, 0.4, VIOLET), { light: true })],
    scatter: scatter('bit', 'self', 6, CYAN, 2.5, 1.6, 1.4, 3, 0.1, 0.4),
  },
  impact,
  onHit: { stamps: [upright('loop', 'self', 0.3, 0.9, 2.2, VIOLET)] },
});
const drones = (hit: Pulse['stamps'], scatterOf?: Scatter): SkillFxRecipe => ({
  wind: { stamps: [-0.7, 0.7].map((side) => more(worn('hex', 0.15, UNTIL_RELEASE, 1.6, CYAN), { side })) },
  release: { stamps: [flat('ripple', 'self', 1.6, 0.4, CYAN)] },
  pulse: { stamps: hit, scatter: scatterOf, to: 8000 },
});
const droneTick = scatter('bit', 'self', 1, CYAN, 0.2, 1.4, 1, 3, 0.08, 0.2);
/** A Singularity pulls for 3.5 seconds, then collapses. */
const collapse = (end: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [more(flat('vortex', 'aim', 0, UNTIL_RELEASE, CYAN), { spin: -3 })] },
  release: {
    stamps: [
      held(more(flat('vortex', 'aim', 0, 3.5, INK), { spin: -6 })),
      held(more(flat('grid', 'aim', 0, 3.5, CYAN), { alpha: 0.4 })),
    ],
  },
  impact: { stamps: end },
});
/** Scaling Law lands 1100 ms after the release. */
const scalingLaw = (extra: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [aimRing(UNTIL_RELEASE, CYAN)] },
  release: { stamps: [aimRing(1.1, CYAN)] },
  impact: {
    stamps: [
      more(pillar('aim', 4.4, 0.5, 2, CYAN), { t: 1100 }),
      more(flat('grid', 'aim', 0, 1.2, CYAN), { t: 1100 }),
      more(flat('shock', 'aim', 0, 0.45, CYAN), { t: 1100, light: true }),
      ...extra,
    ],
  },
  shake: 0.2,
  shakeAt: 1100,
});
const gradientWind: Phase = { stamps: [upright('caret', 'self', 0.25, UNTIL_RELEASE, 1.2, FLAME)] };
const backShot = more(upright('streak', 'self', 0.2, 0, 1, FLAME), { fly: true });
const backprop = (shots: Stamp[]): SkillFxRecipe => ({
  wind: gradientWind,
  release: { stamps: shots },
  impact: { stamps: [upright('burst', 'aim', 0.6, 0.18, 1, CYAN)] },
  onHit: { stamps: [], scatter: scatter('spark', 'self', 2, FLAME, 0.3, 1.8, 1.4, 3, 0.12, 0.3) },
});
const quantize = (impact?: Phase): SkillFxRecipe => ({
  wind: { stamps: [more(flat('grid', 'self', 0, UNTIL_RELEASE, FROST), { alpha: 0.5 })] },
  release: { stamps: [flat('shock', 'self', 0, 0.4, FROST)] },
  impact,
  onHit: { stamps: [flat('hex', 'self', 0.6, 1.2, FROST)] },
});
const ROLL = 12;
/** The flag where the dash began. */
const checkpoint = held(flat('pin', 'self', 0.3, 3, CYAN));
/** A dash `len` metres long (0: to the aim point), and the dots back to its flag once the hero is there. */
const rolled = (len: number, extra: Stamp[]): SkillFxRecipe => ({
  release: {
    stamps: [
      checkpoint,
      line('lane', len, 0.5, 0.4, CYAN),
      more(line('dots', len, 0.08, 0.9, CYAN), { t: 300 }),
      ...extra,
    ],
  },
});
const benchmark = (size: number, extra: Stamp[]): SkillFxRecipe => ({
  wind: {
    stamps: [
      more(flat('ring', 'self', 1, UNTIL_RELEASE, GOLD), { grow: 6 }),
      more(flat('ring', 'self', 1.8, UNTIL_RELEASE, GOLD), { grow: 8 }),
    ],
  },
  release: {
    stamps: [
      held(more(under('zone', radii(size), 6, FLAME), { alpha: 0.3 })),
      held(more(under('grid', radii(size), 6, CYAN), { alpha: 0.3 })),
      ...extra,
    ],
  },
  pulse: { stamps: [], scatter: scatter('bit', 'self', 1, CYAN, 0.2, 1.4, 1, 3, 0.08, 0.25), to: 6000 },
});

export const CYBORG_FX: Record<string, SkillFxRecipe> = {
  pulselaser: { wind: lockWind, release: { stamps: [laser] }, onHit: laserHit },
  // Overcharged Cells.
  'pulselaser:a': {
    wind: lockWind,
    release: { stamps: [laser] },
    impact: { stamps: [more(upright('burst', 'aim', 0.6, 0.2, 1, CYAN), { light: true })] },
    onHit: laserHit,
  },
  // Branching Logic.
  'pulselaser:b': { wind: lockWind, release: { stamps: [laser] }, chain: laserJumps, onHit: laserHit },
  rocketfist: {
    wind: fistWind,
    release: { stamps: [out('hex', 1.2, 0.6, 0.22, CYAN), more(out('hex', 2, 0.9, 0.22, CYAN), { t: 60 })] },
    impact: { stamps: [flat('grid', 'aim', 1.2, 0.7, CYAN)] },
    onHit: { stamps: [flat('crack', 'self', 0.6, 0.6, CYAN)] },
  },
  attentionbeam: { wind: { stamps: rails([0]) }, release: { stamps: [scanBeam(0.4)] }, onHit: scanned },
  // Multi-Head Attention.
  'attentionbeam:a': {
    wind: { stamps: rails(HEADS) },
    release: { stamps: spread(scanBeam(0.3), HEADS) },
    onHit: scanned,
  },
  gradientdescent: descent({ stamps: [more(flat('ripple', 'aim', 0, 0.4, CYAN), { t: 700, light: true })] }),
  // Local Minimum.
  'gradientdescent:b': descent({
    stamps: [
      more(flat('ripple', 'aim', 0, 0.4, CYAN), { t: 700, light: true }),
      held(more(flat('zone', 'aim', radii(1), 3.8, FLAME), { alpha: 0.4 })),
    ],
  }),
  tokenstorm: {
    wind: { stamps: [upright('hex', 'self', 0.25, UNTIL_RELEASE, 1.4, CYAN)] },
    release: { stamps: [flat('ripple', 'self', 1.2, 0.3, CYAN)] },
    chain: { shape: 'laser', size: 0.05, life: 0.2, color: CYAN },
    onHit: { stamps: [], scatter: scatter('bit', 'self', 1, CYAN, 0.2, 1.6, 1.2, 3, 0.08, 0.3) },
  },
  firewall: firewall([]),
  // Burn-In.
  'firewall:b': firewall([held(more(flat('ring', 'self', 0, 4, FLAME), { alpha: 0.4 }))]),
  hallucination: hallucination(),
  // Deep Dream: the second wave.
  'hallucination:b': hallucination({ stamps: [more(flat('shock', 'self', radii(0.8), 0.4, VIOLET), { t: 350 })] }),
  // A leap fires as it is cast and is 240 ms in the air.
  phaseshift: {
    release: {
      stamps: [flat('sigil', 'aim', 1, 0.24, CYAN)],
      scatter: scatter('streak', 'self', 4, CYAN, 0.4, 1, 2, 0, 0.15, 0.2),
    },
    impact: {
      stamps: [
        more(pillar('aim', 0.5, 0.3, 5, CYAN), { t: 240, light: true }),
        more(flat('grid', 'aim', 1.2, 0.6, CYAN), { t: 240 }),
      ],
    },
  },
  droneswarm: drones([], droneTick),
  // Explosive Payloads.
  'droneswarm:b': drones([upright('burst', 'self', 0.35, 0.18, 1, CYAN)]),
  overclock: {
    wind: { stamps: [worn('arc', 0.6, UNTIL_RELEASE, 1.2, RED)] },
    release: { stamps: [flat('ripple', 'self', 1.8, 0.4, CYAN), worn('hex', 1, 0.6, 0.9, WHITE)] },
  },
  singularity: collapse([more(flat('shock', 'aim', 0, 0.35, CYAN), { t: 3500, light: true })]),
  // Hawking Radiation.
  'singularity:b': collapse([
    more(flat('shock', 'aim', 0, 0.4, CYAN), { t: 3500, light: true, grow: -1 }),
    more(upright('burst', 'aim', 1, 0.25, 1, WHITE), { t: 3750 }),
  ]),
  scalinglaw: scalingLaw([]),
  // Emergent Abilities: the second strike.
  'scalinglaw:a': scalingLaw([more(flat('shock', 'aim', radii(0.7), 0.4, CYAN), { t: 1700 })]),
  backprop: backprop([backShot]),
  // Batch.
  'backprop:a': backprop([-0.4, 0, 0.4].map((side) => more(backShot, { side }))),
  quantize: quantize(),
  // Two Passes.
  'quantize:a': quantize({ stamps: [more(flat('shock', 'self', radii(0.8), 0.38, FROST), { t: 350 })] }),
  finetune: {
    wind: { stamps: spread(out('caret', 0.9, 0.15, UNTIL_RELEASE, LEAFY), [0, 120, 240]) },
    release: {
      stamps: [flat('ring', 'self', 1.2, 0.5, LEAFY)],
      scatter: scatter('heal', 'self', 5, LEAFY, 0.6, 1.1, 0, 0, 0.14, 0.8),
    },
  },
  rollout: rolled(ROLL, []),
  // Rollback: the dash runs to its aim, where the hero stood.
  'rollout:a': rolled(0, []),
  // Slow Zone.
  'rollout:b': rolled(ROLL, [held(more(line('grid', ROLL, 0.8, 3, CYAN), { alpha: 0.5 }))]),
  // A Mark deals no damage: the ring shows how far it spreads, the caret the foe it was cast on.
  regularize: {
    wind: { stamps: [flat('sigil', 'aim', radii(1), 0.3, VIOLET)] },
    release: {
      stamps: [
        flat('ring', 'aim', 0, 0.9, VIOLET),
        more(upright('caret', 'aim', 0.3, 1.5, 2.4, CYAN), { follow: true }),
      ],
    },
  },
  benchmark: benchmark(1, []),
  // Broader Suite.
  'benchmark:a': benchmark(1.3, []),
  // Gravity Well.
  'benchmark:b': benchmark(1, [held(more(under('vortex', radii(1), 6, CYAN), { spin: -4 }))]),
};
