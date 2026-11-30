// The class resource drawn in the world, for the player's own hero only: other heroes' resources are not in the
// snapshot (docs/content/skill-effects.md §5). The owner words set the state; every frame places the held quad again
// (`PencilFx.put`), and what happens once (a Barrier struck or gone, smoke while Overheated, a breath while Steady)
// takes a particle or two. Nothing here allocates after the constructor. Warden, Emberwright, Strider and Tamer; the
// other classes draw nothing yet.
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
const BREATH = 3;
const RAPPORT = 4;
const KINDS: Record<string, number> = { warden: BARRIER, emberwright: HEAT, strider: BREATH, tamer: RAPPORT };

/** The point of its life a held shape is drawn at: complete, and not yet fading. */
const POSE = 0.5;
/** A held ring is drawn at three quarters of its size: 1.1 m around the boots. */
const BARRIER_RING = 1.47;
/** A Barrier this share of maximum life (an Iron Hide) is drawn at full strength. */
const BARRIER_FULL = 0.25;
/** Seconds between two puffs of smoke while Overheated. */
const SMOKE_EVERY = 0.4;
/** The share of Breath from which a Strider is Steady (a node that lowers it is not seen here). */
const STEADY_AT = 0.8;
const BREATH_EVERY = 1.2;
/** The dotted line ahead of a Steady Strider: its half width and half length. */
const AIM_WIDE = 0.06;
const AIM_HALF = 2.5;
/** Rapport: a pawprint for each so much, on a ring round the boots; fewer at Graphics Low. */
const PER_PAW = 20;
const PAWS = 5;
const PAWS_LOW = 3;
const PAW_RING = 0.9;
/** Seconds a new pawprint is drawn bright. */
const PAW_BRIGHT = 0.3;
/** The shortest the pawprints take to rush in, and how long after a drop its pawprints are still the ones spent. */
const RUSH_MIN = 0.25;
const SPENT_WITHIN = 0.5;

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
  private breathAt = 0;
  /** Pawprints: earned now, drawn last frame, and when each new one stops being bright. */
  private paws = 0;
  private shown = 0;
  private readonly brightTo = new Float64Array(PAWS);
  /** The pawprints the last drop took, and when. */
  private lost = 0;
  private lostAt = -1;
  /** Bold Strokes: the seconds a rush waits to start for, then the running one. */
  private rushAsked = 0;
  private rushFrom = 0;
  private rushTo = 0;
  private rushPaws = 0;
  private readonly opts: FxOpts = {};

  constructor(heroClass: string) {
    this.kind = KINDS[heroClass] ?? NONE;
  }

  /** The player's own hero cast `skill`, which fires `delay` seconds on. */
  cast(skill: string | undefined, delay: number): void {
    // Bold Strokes spends all Rapport: the pawprints rush in to the hero.
    if (this.kind === RAPPORT && skill === 'bold_strokes') this.rushAsked = Math.max(RUSH_MIN, delay);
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
    } else if (this.kind === BREATH) {
      this.level = max > 0 && resource >= max * STEADY_AT ? 1 : 0;
    } else if (this.kind === RAPPORT) {
      this.paws = Math.min(PAWS, Math.floor((resource + 0.01) / PER_PAW));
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
    } else if (this.kind === BREATH) {
      if (this.level > 0) this.steady(fx, hero, time);
    } else if (this.kind === RAPPORT) {
      this.rapport(fx, hero, time);
    } else if (this.level > 0) {
      const size = 0.5 + 0.8 * this.level;
      fx.put('inkblot', hero.x, hero.y + 0.075, hero.z, size, 0, 1, FX_COLORS.CHAR, 0.45, true, 0.37, POSE);
      if (this.overheated && time >= this.smokeAt) {
        this.smokeAt = time + SMOKE_EVERY;
        this.once(fx, 'puff', hero, 0.9, 0.16, 0.8, FX_COLORS.ASH, false, 0.2, FX_DECOR);
      }
    }
  }

  /** Steady: a breath in the cold at the collar, and a dotted line the way the hero faces. */
  private steady(fx: PencilFx, hero: PencilEntity, time: number): void {
    const x = hero.x + Math.sin(hero.yaw) * AIM_HALF;
    const z = hero.z + Math.cos(hero.yaw) * AIM_HALF;
    const long = AIM_HALF / AIM_WIDE;
    fx.put('dots', x, hero.y + 0.09, z, AIM_WIDE, hero.yaw, long, FX_COLORS.INK, 0.5, true, 0.53, POSE);
    if (time < this.breathAt) return;
    this.breathAt = time + BREATH_EVERY;
    this.once(fx, 'puff', hero, 1.5, 0.12, 0.7, FX_COLORS.WHITE, false, 0.2, FX_DECOR);
  }

  private rapport(fx: PencilFx, hero: PencilEntity, time: number): void {
    const paws = this.paws;
    if (paws > this.shown) {
      for (let i = this.shown; i < paws; i++) this.brightTo[i] = time + PAW_BRIGHT;
    } else if (paws < this.shown) {
      this.lost = this.shown;
      this.lostAt = time;
    }
    this.shown = paws;
    if (this.rushAsked > 0) {
      // The spend may have reached the owner words a moment before the cast did.
      this.rushPaws = time - this.lostAt < SPENT_WITHIN ? Math.max(paws, this.lost) : paws;
      this.rushFrom = time;
      this.rushTo = time + this.rushAsked;
      this.rushAsked = 0;
    }
    const rushing = time < this.rushTo;
    const ring = rushing ? PAW_RING * ((this.rushTo - time) / (this.rushTo - this.rushFrom)) : PAW_RING;
    const count = Math.min(rushing ? this.rushPaws : paws, fx.low ? PAWS_LOW : PAWS);
    for (let i = 0; i < count; i++) {
      const a = (i * Math.PI * 2) / PAWS;
      const bright = time < (this.brightTo[i] as number);
      const x = hero.x + Math.sin(a) * ring;
      const z = hero.z + Math.cos(a) * ring;
      // Toes out as they wait, in as they rush.
      const turn = rushing ? a + Math.PI : a;
      const size = bright ? 0.2 : 0.16;
      fx.put('paw', x, hero.y + 0.08, z, size, turn, 1, FX_COLORS.OCHRE, bright ? 1 : 0.7, true, 0.11 * i, POSE);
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
