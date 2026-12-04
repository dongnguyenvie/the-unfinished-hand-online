// The Pack's casts (docs/content/skill-effects.md §4.11): its branch skills' recipes, which take their place in
// skill-vfx.ts's table. Warm grass green, many small paw prints and loose quick strokes. What Fan Out's whistle does to
// the pack is drawn from the stance the sim tells (tamer-pack.ts), as the Lash and a dry Rapport change it too.
import { FX_COLORS } from './pencil-fx';
import type { SkillFxRecipe } from './skill-vfx';
import { PACK_GREEN, PACK_LIGHT } from './tamer-colors';
import { DEG, WIND, dustUp, flat, line, more, scatter, upright, type Stamp } from './tamer-stamps';
import type { Vec3 } from './pencil-types';

const { CHAR } = FX_COLORS;

/** A paw print on the ground `ahead` metres from the caster, turned `turn` degrees off the aim and pointing that way. */
const step = (turn: number, ahead: number, size: number, life: number, color: Vec3, t = 0): Stamp => ({
  shape: 'packpaw',
  at: 'line',
  size,
  life,
  color,
  ahead,
  turn: turn * DEG,
  t,
});
/** A paw print where the leap or the order comes down, `ahead` metres past it (below 0: short of it). */
const landing = (ahead: number, side: number, size: number, t: number): Stamp => ({
  ...flat('packpaw', 'aim', size, 0.7, PACK_GREEN),
  ahead,
  side,
  t,
});
const featherTick = (side: number): Stamp => ({
  ...upright('strike', 'self', 0.06, WIND, 1.6, PACK_GREEN),
  side,
  tall: 3.3,
  rot: side,
});
/** Three small prints stepping out round the Tamer as a companion is sketched. */
const prints = [35, 155, 275].map((turn, i) => step(turn, 0.85, 0.28, 0.7, PACK_GREEN, i * 150));
const sketching = (...stamps: Stamp[]): SkillFxRecipe => ({
  wind: { stamps: [...stamps, ...prints] },
  release: { stamps: [] },
});

const dashed = flat('dashring', 'aim', 1.4, 0.5, PACK_GREEN);
const rush = flat('streak', 'self', 0.35, 0.3, PACK_LIGHT);
const thud: Stamp = { ...flat('ripple', 'aim', 1.6, 0.4, PACK_GREEN), t: 500 };
const lead = line('dots', 0, 0.06, WIND, PACK_LIGHT);

export const PACK_RECIPES: Record<string, SkillFxRecipe> = {
  sketch_finch: sketching(...[-0.4, 0, 0.4].map(featherTick)),
  sketch_beetle: sketching(flat('scrawl', 'self', 0.6, WIND, PACK_GREEN)),
  // The whistle: a small loop at the lips. The arrows come with the stance.
  fan_out: {
    wind: { stamps: [upright('loop', 'self', 0.22, WIND, 1.7, PACK_GREEN)] },
    release: { stamps: [more(flat('ring', 'self', 0.5, 0.35, PACK_LIGHT), { grow: 2.4 })] },
  },
  // The pack leaps as the order lands: one great print on the prey, a small one ahead of each companion.
  pounce: {
    release: { stamps: [flat('ring', 'aim', 1.4, 0.5, PACK_GREEN), landing(0, 0, 0.9, 0)], scatter: dustUp('aim', 4) },
    pack: { wind: { stamps: [lead] }, release: { stamps: [step(0, 0.9, 0.34, 0.6, PACK_LIGHT)] } },
    shake: 0.1,
  },
  crowded_margin: {
    wind: { stamps: [flat('scrawl', 'self', 1.6, WIND, PACK_GREEN)] },
    release: {
      stamps: [
        flat('shock', 'self', 2.5, 0.5, PACK_LIGHT),
        ...[0, 60, 120, 180, 240, 300].map((turn, i) => step(turn, 1.7, 0.45, 0.9, PACK_GREEN, i * 60)),
      ],
    },
    pack: {
      release: {
        stamps: [more(upright('packpaw', 'self', 0.36, 0.8, 1.4, PACK_LIGHT), { follow: true })],
        scatter: scatter('streak', 'self', 2, PACK_LIGHT, 0.4, 2, 1.4, 3, 0.18, 0.5),
      },
    },
  },
  bound: {
    release: { stamps: [dashed, rush, landing(-2.6, 0.35, 0.36, 120), landing(-1.35, -0.35, 0.4, 280)] },
    impact: { stamps: [thud, landing(0, 0, 0.9, 500)], scatter: { ...dustUp('aim', 4), t: 500 } },
  },
  // Stampede: the stun lands with the pack.
  'bound:a': {
    release: { stamps: [dashed, rush, landing(-1.7, 0.35, 0.4, 220)] },
    impact: {
      stamps: [thud, { ...flat('shock', 'aim', 2.2, 0.4, CHAR), t: 500 }, landing(0, 0, 0.9, 500)],
      scatter: { ...dustUp('aim', 3), t: 500 },
    },
    onHit: { stamps: [upright('asterisk', 'self', 0.3, 0.9, 2.4, PACK_LIGHT)] },
    lands: 500,
  },
};
