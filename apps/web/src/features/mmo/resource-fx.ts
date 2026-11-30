// The class resource drawn in the world, for the player's own hero only: other heroes' resources are not in the
// snapshot (docs/content/skill-effects.md §5). The owner words set the state; every frame places the held quad again
// (`PencilFx.put`), and what happens once (a Barrier struck or gone, smoke while Overheated) takes a particle or two.
// Nothing here allocates after the constructor. Warden and Emberwright; the other classes draw nothing yet.
import {
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  type FxOpts,
  type PencilEntity,
  type PencilFx,
} from '@repo/renderer-three/pencil';

const NONE = 0;
const BARRIER = 1;
const HEAT = 2;

/** The point of its life a held shape is drawn at: complete, and not yet fading. */
const POSE = 0.5;
/** A held ring is drawn at three quarters of its size: 1.1 m around the boots. */
const BARRIER_RING = 1.47;
/** A Barrier this share of maximum life (an Iron Hide) is drawn at full strength. */
const BARRIER_FULL = 0.25;
/** Seconds between two puffs of smoke while Overheated. */
const SMOKE_EVERY = 0.4;

export class ResourceFx {
  private readonly kind: number;
  /** Heat as a share of the max, or the Barrier's strength; 0 draws nothing. */
  private level = 0;
  private overheated = false;
  private barrier = 0;
  /** What happened to the Barrier since the last frame. */
  private struck = false;
  private broke = false;
  private smokeAt = 0;
  private readonly opts: FxOpts = {};

  constructor(heroClass: string) {
    this.kind = heroClass === 'warden' ? BARRIER : heroClass === 'emberwright' ? HEAT : NONE;
  }

  /** One owner frame. */
  owner(resource: number, max: number, barrier: number, maxHp: number): void {
    if (this.kind === BARRIER) {
      if (barrier <= 0 && this.barrier > 0) this.broke = true;
      else if (barrier > 0 && barrier < this.barrier) this.struck = true;
      this.barrier = barrier;
      this.level = barrier > 0 && maxHp > 0 ? Math.min(1, barrier / (maxHp * BARRIER_FULL)) : 0;
    } else if (this.kind === HEAT) {
      this.level = max > 0 && resource >= 1 ? Math.min(1, resource / max) : 0;
      // An overflow holds the fill at its max until it empties.
      this.overheated = max > 0 && resource >= max - 0.01;
    }
  }

  /** One frame, after the view has packed its particles: `hero` is the player's own figure. */
  draw(fx: PencilFx, hero: PencilEntity, time: number): void {
    const struck = this.struck;
    const broke = this.broke;
    this.struck = false;
    this.broke = false;
    if (this.kind === NONE || hero.dead) return;
    if (this.kind === BARRIER) {
      if (broke) this.once(fx, 'ripple', hero, 0.1, 1.8, 0.35, FX_COLORS.WHITE, true, 0, FX_NORMAL);
      if (struck) {
        this.once(fx, 'spark', hero, 1, 0.14, 0.3, FX_COLORS.WHITE, false, 1.8, FX_DECOR);
        this.once(fx, 'spark', hero, 1, 0.14, 0.3, FX_COLORS.WHITE, false, -1.8, FX_DECOR);
      }
      if (this.level > 0) {
        const alpha = 0.35 + 0.65 * this.level;
        fx.put('ring', hero.x, hero.y + 0.09, hero.z, BARRIER_RING, 0, 1, FX_COLORS.WHITE, alpha, true, 0.21, POSE);
      }
    } else if (this.level > 0) {
      const size = 0.5 + 0.8 * this.level;
      fx.put('inkblot', hero.x, hero.y + 0.075, hero.z, size, 0, 1, FX_COLORS.CHAR, 0.45, true, 0.37, POSE);
      if (this.overheated && time >= this.smokeAt) {
        this.smokeAt = time + SMOKE_EVERY;
        this.once(fx, 'puff', hero, 0.9, 0.16, 0.8, FX_COLORS.ASH, false, 0.2, FX_DECOR);
      }
    }
  }

  private once(
    fx: PencilFx,
    type: 'ripple' | 'spark' | 'puff',
    hero: PencilEntity,
    up: number,
    size: number,
    life: number,
    color: FxOpts['color'],
    ground: boolean,
    vx: number,
    band: number,
  ): void {
    const o = this.opts;
    o.size = size;
    o.life = life;
    o.color = color;
    o.ground = ground;
    o.vx = vx;
    o.vy = ground ? 0 : 1.2;
    fx.spawn(type, hero.x, hero.y + up, hero.z, o, band);
  }
}
