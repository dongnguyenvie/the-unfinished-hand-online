// The helpers the Tamer's branch recipes are written with (tamer-*-recipes.ts): skill-vfx.ts's own, as it keeps them to
// itself. A recipe is a fixed table made when the module loads.
import { FX_COLORS, type FxType } from './pencil-fx';
import type { SkillFxRecipe } from './skill-vfx';
import type { Vec3 } from './pencil-types';

export type Phase = SkillFxRecipe['release'];
export type Stamp = Phase['stamps'][number];
export type Scatter = NonNullable<Phase['scatter']>;
export type At = Stamp['at'];

/** A stamp's `life` that lasts until the release (a wind-up mark); skill-vfx.ts's `UNTIL_RELEASE`. */
export const WIND = -1;
export const DEG = Math.PI / 180;

/** A mark on the ground. `size` is the half size; 0 takes the skill's radius. */
export const flat = (shape: FxType, at: At, size: number, life: number, color?: Vec3): Stamp => ({
  shape,
  at,
  size,
  life,
  color,
});
/** A ground mark along the line from the caster toward the aim; `len` 0 reaches the aim, `size` is the half width. */
export const line = (shape: FxType, len: number, size: number, life: number, color?: Vec3): Stamp => ({
  shape,
  at: 'line',
  size,
  len,
  life,
  color,
});
/** A standing mark `up` metres over the ground. */
export const upright = (shape: FxType, at: At, size: number, life: number, up: number, color?: Vec3): Stamp => ({
  shape,
  at,
  size,
  life,
  up,
  color,
});
export const more = (s: Stamp, m: Partial<Stamp>): Stamp => ({ ...s, ...m });
/** A mark on the ground that stays with the caster (`self` is a companion inside `pack`). */
export const under = (shape: FxType, size: number, life: number, color?: Vec3): Stamp =>
  more(flat(shape, 'self', size, life, color), { follow: true });
export const held = (s: Stamp): Stamp => more(s, { held: true });
export const scatter = (
  shape: FxType,
  at: At,
  count: number,
  color?: Vec3,
  spread = 0.4,
  rise = 1.6,
  out = 1.4,
  gravity = 3,
  size = 0.15,
  life = 0.55,
): Scatter => ({ shape, at, count, size, color, spread, rise, out, gravity, life });
/** Dust thrown up around a point. */
export const dustUp = (at: At, count: number): Scatter =>
  scatter('puff', at, count, FX_COLORS.DUST, 0.7, 0.7, 1.3, 0, 0.18, 0.5);
