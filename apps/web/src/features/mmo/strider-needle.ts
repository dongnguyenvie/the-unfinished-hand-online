// The Needle's marks (strider-fx.ts; docs/content/skill-effects.md §4.12): thread, needle and stitches through a foe.
// A cast says what the blows after it are, so each is stitched on whoever it strikes, a player too. Every mark is a held
// quad put again each frame in the effect pass (`ndlneedle`, `ndlthread`, `ndlstitch`; strider-glyphs.ts): the own in
// mustard thread, another's pale and thin, an enemy's in red. All records are made in the constructor.
import { story } from '@repo/contract';
import { OPENINGS_SEEN, ZONE_OWNER } from '@repo/engine';
import {
  FX_COLORS,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  STRIDER_COLORS,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import type { StriderCtx, StriderPart } from './strider-fx';

type Pencil = [number, number, number];

const { STEEL, THREAD } = STRIDER_COLORS;
const { RED } = FX_COLORS;
const THREAD_PALE: Pencil = [0.8, 0.74, 0.57];
const STEEL_PALE: Pencil = [0.52, 0.55, 0.62];

/** The skills of the branch; 0 is any other cast, and what follows it is nobody's stitching. */
const NONE = 0;
const CUT = 1;
const FANG = 2;
const HOOK = 3;
const THRU = 4;
const NIGHT = 5;
const SMOKE = 6;
const KINDS: Readonly<Record<string, number>> = {
  twincut: CUT,
  shadowfang: FANG,
  grapple: HOOK,
  thread_through: THRU,
  nightfall: NIGHT,
  smokepouch: SMOKE,
};
/** Seconds past its release in which a cast's blows are still its own, by kind. */
const BLOWS = [0, 0.5, 0.85, 0.9, 0.7, 0.8, 0] as const;

/** Threads and hooks, needle strokes, rows of stitches and rings kept at once. */
const LINES = 12;
const STABS = 32;
const ROWS = 24;
const RINGS = 12;
const DRAWN = 8;
/** The needles drawn back over the caster before a blow: how far apart they stand, and out from where they meet. */
const CUT_FAN = 1.5;
const CUT_OUT = 0.12;
const FANG_FAN = 0.72;
const FANG_OUT = 0.5;
const FAN_HALF = 0.42;
const FAN_WIDE = 0.075;
/** How far from the hero other heroes' marks are drawn. */
const RANGE = 30;

/** The thread of Thread Through: seconds it stays, and its last, in which it goes. */
const TRAIL_S = 0.9;
const GO_S = 0.28;
/** Pieces of a thread on one leg, and on each of two (through a foe). */
const PIECES = 5;
const PIECES_LEG = 3;
/** The hook's flight to its foe, and what the line stays after the landing. */
const HOOK_FLY_S = 0.13;
const HOOK_STAYS_S = 0.3;
/** Seconds between two needle strokes of one cast that come in one message. */
const STAB_APART = 0.07;
/** The turn off the way of the blow, and the tilt, of a cast's strokes one after the other. */
const CUT_TURN = [1.05, -1.05] as const;
const CUT_TILT = [-0.5, 0.5] as const;
const FANG_TURN = [1.2, -1.2, 0.25] as const;
const FANG_TILT = [-0.62, 0.62, 0.05] as const;
/** The least time between two ticks of a new Opening on the target. */
const OPEN_APART = 0.6;

interface Mark {
  used: boolean;
  from: number;
  until: number;
  /** `LINE_OWN`, `LINE_OTHER` or `LINE_FOE`. */
  whose: number;
  seed: number;
}

interface Line extends Mark {
  hook: boolean;
  actor: number;
  foe: PencilEntity | null;
  x: number;
  y: number;
  z: number;
  ax: number;
  az: number;
  /** When a hook's leap lands. */
  land: number;
}

interface Stab extends Mark {
  /** The figure it goes through; without one it stays at (x, y, z). */
  foe: PencilEntity | null;
  x: number;
  y: number;
  z: number;
  /** Of the figure's height. */
  at: number;
  yaw: number;
  tilt: number;
  long: number;
  wide: number;
}

interface Row extends Mark {
  foe: PencilEntity | null;
  actor: number;
  cast: number;
  count: number;
}

interface Drawn extends Mark {
  actor: number;
  count: number;
}

interface Ring extends Mark {
  x: number;
  y: number;
  z: number;
  r: number;
}

const mark = (): Mark => ({ used: false, from: 0, until: 0, whose: LINE_OWN, seed: 0 });

export class NeedleFx implements StriderPart {
  private readonly lines: Line[] = [];
  private readonly stabs: Stab[] = [];
  private readonly rows: Row[] = [];
  private readonly rings: Ring[] = [];
  private readonly drawn: Drawn[] = [];
  /** By avatar slot: its last cast of the branch, until when its blows count, where it was made and how many landed. */
  private readonly kind = new Uint8Array(128);
  private readonly until = new Float64Array(128);
  private readonly fromX = new Float32Array(128);
  private readonly fromZ = new Float32Array(128);
  private readonly serial = new Uint32Array(128);
  private readonly landed = new Uint8Array(128);
  private readonly nextStab = new Float64Array(128);
  private readonly aimed: (PencilEntity | null)[] = new Array<PencilEntity | null>(128).fill(null);
  /** The foe the player's own cast was aimed at while it stood open: its blows there are drawn heavier. */
  private seam: PencilEntity | null = null;
  // The openings of the last owner frame, and when the target's was last ticked.
  private readonly open = new Int32Array(OPENINGS_SEEN);
  private readonly wasOpen = new Int32Array(OPENINGS_SEEN);
  private opens = 0;
  private wereOpen = 0;
  private tickedAt = -OPEN_APART;
  /** The point `near` found, a little toward the camera. */
  private readonly p = new Float64Array(3);

  constructor(private readonly ctx: StriderCtx) {
    for (let i = 0; i < LINES; i++) {
      this.lines.push({ ...mark(), hook: false, actor: 0, foe: null, x: 0, y: 0, z: 0, ax: 0, az: 0, land: 0 });
    }
    for (let i = 0; i < STABS; i++) {
      this.stabs.push({ ...mark(), foe: null, x: 0, y: 0, z: 0, at: 0, yaw: 0, tilt: 0, long: 1, wide: 0.1 });
    }
    for (let i = 0; i < ROWS; i++) this.rows.push({ ...mark(), foe: null, actor: 0, cast: 0, count: 1 });
    for (let i = 0; i < RINGS; i++) this.rings.push({ ...mark(), x: 0, y: 0, z: 0, r: 1 });
    for (let i = 0; i < DRAWN; i++) this.drawn.push({ ...mark(), actor: 0, count: 2 });
  }

  reset(): void {
    for (let i = 0; i < LINES; i++) (this.lines[i] as Line).used = false;
    for (let i = 0; i < STABS; i++) (this.stabs[i] as Stab).used = false;
    for (let i = 0; i < ROWS; i++) (this.rows[i] as Row).used = false;
    for (let i = 0; i < RINGS; i++) (this.rings[i] as Ring).used = false;
    for (let i = 0; i < DRAWN; i++) (this.drawn[i] as Drawn).used = false;
    this.kind.fill(NONE);
    this.aimed.fill(null);
    this.seam = null;
    this.opens = 0;
    this.wereOpen = 0;
  }

  /** A foe the player has targeted opens: one tick of the thread. The seam on it is drawn by opening-signs.ts. */
  owner(w: Uint32Array): void {
    const n = Math.min(OPENINGS_SEEN, (w[ZONE_OWNER.OPENINGS] ?? 0) & 0xff);
    const was = this.opens;
    for (let i = 0; i < was; i++) this.wasOpen[i] = this.open[i] as number;
    const { host, now, ownId } = this.ctx;
    const target = host.target();
    let rose = false;
    for (let i = 0; i < n; i++) {
      const id = w[ZONE_OWNER.OPENINGS + 1 + i] ?? 0;
      this.open[i] = id;
      if (id !== target) continue;
      let before = false;
      for (let j = 0; j < was; j++) before ||= this.wasOpen[j] === id;
      rose = !before;
    }
    this.opens = n;
    this.wereOpen = was;
    if (!rose || now - this.tickedAt < OPEN_APART || ownId < 0 || !host.strider(ownId)) return;
    const e = host.slots[target];
    if (!e) return;
    this.tickedAt = now;
    host.cue('needle:open', e.x, e.z, true, 0.5);
  }

  cast(c: SkillCastFx, skill: number, key: string): void {
    const a = c.actor;
    const kind = KINDS[key] ?? NONE;
    this.kind[a] = kind;
    if (kind === NONE) return;
    const { now, host } = this.ctx;
    const release = now + c.delay;
    this.until[a] = release + (BLOWS[kind] as number);
    this.fromX[a] = c.x;
    this.fromZ[a] = c.z;
    this.serial[a] = (this.serial[a] as number) + 1;
    this.landed[a] = 0;
    this.nextStab[a] = 0;
    this.aimed[a] = c.target;
    if (c.own) this.seam = c.target && this.stoodOpen(c.target) ? c.target : null;
    const whose = host.whose(a);
    if (kind === CUT || kind === FANG) this.drawBack(a, kind === CUT ? 2 : 3, c.delay, whose);
    else if (kind === THRU) this.thread(c, skill, whose);
    else if (kind === HOOK) this.hook(c, skill, whose, release);
    else if (kind === SMOKE) this.ring(c.x, c.z, c.radius, release, 1.1, whose);
    else if (kind === NIGHT) this.ring(c.x, c.z, c.radius, release, 1.6, whose);
  }

  struck(actor: number, other: number, _element: number, dot: boolean): void {
    const kind = this.kind[actor] as number;
    if (dot || kind === NONE || kind === SMOKE || this.ctx.now > (this.until[actor] as number)) return;
    const foe = this.ctx.host.slots[other];
    if (!foe) return;
    const whose = this.ctx.host.whose(actor);
    // A stranger whose blow lands on the hero is an enemy from then on: so is the thread already out.
    if (whose === LINE_FOE) this.turned(actor);
    const yaw = Math.atan2(foe.x - (this.fromX[actor] as number), foe.z - (this.fromZ[actor] as number));
    const n = this.landed[actor] as number;
    this.landed[actor] = n + 1;
    const from = Math.max(this.ctx.now, this.nextStab[actor] as number);
    this.nextStab[actor] = from + STAB_APART;
    if (kind === CUT) {
      const k = n & 1;
      this.stab(foe, 0.5, yaw + (CUT_TURN[k] as number), CUT_TILT[k] as number, 0.85, 0.085, from, 0.26, whose);
    } else if (kind === FANG) {
      const k = n % FANG_TURN.length;
      // Through an Opening: a heavier needle, and the seam sewn whole at once.
      const taken = actor === this.ctx.ownId && foe === this.seam;
      const big = taken ? 1.2 : 1;
      const turn = yaw + (FANG_TURN[k] as number);
      this.stab(foe, 0.5, turn, FANG_TILT[k] as number, 0.95 * big, 0.1 * big, from, 0.42, whose);
      this.stitch(actor, foe, taken ? 3 : 1, from + 0.08, taken ? 1.1 : 0.85, whose);
    } else if (kind === THRU) {
      // The foe aimed at has its stroke from the cast; one only on the way gets its own.
      if (foe !== this.aimed[actor]) this.stab(foe, 0.55, yaw, 0, 1, 0.1, from, 0.35, whose);
      this.stitch(actor, foe, 3, this.ctx.now + 0.12, 0.85, whose);
    } else if (kind === HOOK) {
      this.stitch(actor, foe, 1, this.ctx.now, 0.7, whose);
    } else {
      // Nightfall: stitched shut for as long as it stuns.
      this.stitch(actor, foe, 3, this.ctx.now + 0.05, 1.5, whose);
    }
  }

  /** Whether the player's hero had an opening on `foe` in one of the last two owner frames. */
  private stoodOpen(foe: PencilEntity): boolean {
    const { slots } = this.ctx.host;
    for (let i = 0; i < this.opens; i++) if (slots[this.open[i] as number] === foe) return true;
    for (let i = 0; i < this.wereOpen; i++) if (slots[this.wasOpen[i] as number] === foe) return true;
    return false;
  }

  private turned(actor: number): void {
    for (let i = 0; i < LINES; i++) {
      const l = this.lines[i] as Line;
      if (l.used && l.actor === actor) l.whose = LINE_FOE;
    }
  }

  draw(hero: PencilEntity): void {
    this.drawRings(hero);
    this.drawDrawn(hero);
    this.drawLines(hero);
    this.drawStabs(hero);
    this.drawRows(hero);
  }

  // -- what a cast starts ----------------------------------------------------------------------

  /** `count` needles drawn back over the caster until the blow. */
  private drawBack(actor: number, count: number, delay: number, whose: number): void {
    const d = this.free(this.drawn, whose);
    if (!d) return;
    this.start(d, this.ctx.now, Math.max(0.22, delay + 0.05), whose);
    d.actor = actor;
    d.count = count;
  }

  /** The thread that trails the dash, and the needle's stroke through the foe aimed at, timed to the dash. */
  private thread(c: SkillCastFx, skill: number, whose: number): void {
    const { now } = this.ctx;
    const l = this.free(this.lines, whose);
    if (!l) return;
    this.start(l, now + c.delay, TRAIL_S, whose);
    l.hook = false;
    this.ends(l, c);
    const dx = c.ax - c.x;
    const dz = c.az - c.z;
    // Not Math.hypot, which allocates in V8.
    const reach = Math.sqrt(dx * dx + dz * dz);
    if (reach < 0.1) return;
    const foe = c.target;
    const speed = story.SKILLS[skill]?.params['speed'] ?? 26;
    const along = foe ? Math.max(0, ((foe.x - c.x) * dx + (foe.z - c.z) * dz) / reach) : reach / 2;
    const s = this.stab(foe, 0.55, Math.atan2(dx, dz), 0, 1.3, 0.085, l.from + along / speed, 0.38, whose);
    if (s && !foe) {
      s.x = (c.x + c.ax) / 2;
      s.z = (c.z + c.az) / 2;
      s.y = this.ctx.host.view.world.surface(s.x, s.z) + 0.9;
    }
  }

  /** A hook thrown on its line, and the ring of what the landing strikes. */
  private hook(c: SkillCastFx, skill: number, whose: number, release: number): void {
    const air = story.SKILLS[skill]?.params['air'] ?? 0.45;
    this.ring(c.ax, c.az, c.radius, release + air, 0.65, whose);
    const l = this.free(this.lines, whose);
    if (!l) return;
    this.start(l, release, air + HOOK_STAYS_S, whose);
    l.hook = true;
    l.land = release + air;
    this.ends(l, c);
  }

  private ends(l: Line, c: SkillCastFx): void {
    l.actor = c.actor;
    l.foe = c.target;
    l.x = c.x;
    l.z = c.z;
    l.y = this.ctx.host.view.world.surface(c.x, c.z);
    l.ax = c.ax;
    l.az = c.az;
  }

  private ring(x: number, z: number, r: number, from: number, seconds: number, whose: number): void {
    const g = this.free(this.rings, whose);
    if (!g || r <= 0) return;
    this.start(g, from, seconds, whose);
    g.x = x;
    g.z = z;
    g.y = this.ctx.host.view.world.surface(x, z) + 0.09;
    g.r = r;
  }

  private stab(
    foe: PencilEntity | null,
    at: number,
    yaw: number,
    tilt: number,
    long: number,
    wide: number,
    from: number,
    seconds: number,
    whose: number,
  ): Stab | null {
    const s = this.free(this.stabs, whose);
    if (!s) return null;
    this.start(s, from, seconds, whose);
    s.foe = foe;
    s.at = at;
    s.yaw = yaw;
    s.tilt = tilt;
    s.long = long;
    s.wide = wide;
    return s;
  }

  /** `add` more stitches on `foe` from this cast of `actor`: one row a foe and cast, three at the most. */
  private stitch(actor: number, foe: PencilEntity, add: number, from: number, seconds: number, whose: number): void {
    const cast = this.serial[actor] as number;
    for (let i = 0; i < ROWS; i++) {
      const r = this.rows[i] as Row;
      if (!r.used || r.foe !== foe || r.actor !== actor) continue;
      // A new cast takes the foe's row over, so two never lie on each other.
      if (r.cast === cast) {
        r.count = Math.min(3, r.count + add);
        r.until = Math.max(r.until, from + seconds);
      } else {
        this.start(r, from, seconds, whose);
        r.cast = cast;
        r.count = add;
      }
      return;
    }
    const r = this.free(this.rows, whose);
    if (!r) return;
    this.start(r, from, seconds, whose);
    r.foe = foe;
    r.actor = actor;
    r.cast = cast;
    r.count = add;
  }

  private start(m: Mark, from: number, seconds: number, whose: number): void {
    m.used = true;
    m.from = from;
    m.until = from + seconds;
    m.whose = whose;
    m.seed = Math.random();
  }

  /** A record that is free or over; else the oldest that is not the player's own, which only an own mark may push out. */
  private free<T extends Mark>(all: readonly T[], whose: number): T | null {
    let oldest: T | null = null;
    for (let i = 0; i < all.length; i++) {
      const m = all[i] as T;
      if (!m.used || this.ctx.now >= m.until) return m;
      if ((m.whose !== LINE_OWN || whose === LINE_OWN) && (!oldest || m.from < oldest.from)) oldest = m;
    }
    return oldest;
  }

  // -- the frame -------------------------------------------------------------------------------

  /** Whether `m` is drawn this frame: over ones are let go, and strangers' far ones wait. */
  private shown(m: Mark, hero: PencilEntity, x: number, z: number): boolean {
    if (this.ctx.now >= m.until) {
      m.used = false;
      return false;
    }
    if (this.ctx.now < m.from) return false;
    if (m.whose === LINE_OWN) return true;
    return (x - hero.x) ** 2 + (z - hero.z) ** 2 <= RANGE * RANGE;
  }

  private progress(m: Mark): number {
    return Math.min(0.99, (this.ctx.now - m.from) / Math.max(0.01, m.until - m.from));
  }

  /** Sets `p` to (x, y, z) brought `by` metres toward the camera, so a figure does not swallow what goes through it. */
  private near(x: number, y: number, z: number, by: number): void {
    const cam = this.ctx.host.view.camera.pos;
    const dx = (cam[0] as number) - x;
    const dy = (cam[1] as number) - y;
    const dz = (cam[2] as number) - z;
    const k = by / Math.max(1, Math.sqrt(dx * dx + dy * dy + dz * dz));
    this.p[0] = x + dx * k;
    this.p[1] = y + dy * k;
    this.p[2] = z + dz * k;
  }

  private drawRings(hero: PencilEntity): void {
    const { fx } = this.ctx.host.view;
    for (let i = 0; i < RINGS; i++) {
      const g = this.rings[i] as Ring;
      if (!g.used || !this.shown(g, hero, g.x, g.z)) continue;
      const t = this.progress(g);
      const color = threadOf(g.whose);
      fx.put('ndlstitch', g.x, g.y, g.z, g.r, 0, 1, color, alphaOf(g.whose), true, g.seed, t);
      // An enemy's is sewn double.
      if (g.whose === LINE_FOE) fx.put('ndlstitch', g.x, g.y, g.z, g.r * 0.86, 0, 1, color, 1, true, 1 - g.seed, t);
    }
  }

  /** A fan in the plane of the screen: crossed for Twin Cut, spread from one point for the fangs. */
  private drawDrawn(hero: PencilEntity): void {
    const { host } = this.ctx;
    const { fx, camera } = host.view;
    const rx = camera.right[0] as number;
    const rz = camera.right[2] as number;
    const side = Math.atan2(rx, rz);
    for (let i = 0; i < DRAWN; i++) {
      const d = this.drawn[i] as Drawn;
      if (!d.used) continue;
      const e = host.slots[d.actor];
      if (!e || e.dead) {
        d.used = false;
        continue;
      }
      if (!this.shown(d, hero, e.x, e.z) || (d.whose === LINE_OTHER && fx.low)) continue;
      const apart = d.count === 2 ? CUT_FAN : FANG_FAN;
      const out = d.count === 2 ? CUT_OUT : FANG_OUT;
      const y = e.y + e.lift + e.height * e.scale + 0.3;
      const wide = FAN_WIDE * widthOf(d.whose);
      for (let k = 0; k < d.count; k++) {
        const turn = (k - (d.count - 1) / 2) * apart;
        const across = Math.sin(turn) * out;
        fx.along(
          'ndlneedle',
          e.x + rx * across,
          y + Math.cos(turn) * out,
          e.z + rz * across,
          wide,
          FAN_HALF / wide,
          side,
          Math.PI / 2 - turn,
          d.whose === LINE_FOE ? RED : steelOf(d.whose),
          alphaOf(d.whose),
          d.seed,
          // Slid out and held: it thins only as the blow takes it.
          Math.min(0.7, this.progress(d)),
        );
      }
    }
  }

  private drawLines(hero: PencilEntity): void {
    for (let i = 0; i < LINES; i++) {
      const l = this.lines[i] as Line;
      if (!l.used) continue;
      const e = this.ctx.host.slots[l.actor];
      if (!e || e.dead) {
        l.used = false;
        continue;
      }
      if (!this.shown(l, hero, e.x, e.z)) continue;
      if (l.hook) this.drawHook(l, e);
      else this.drawTrail(l, e);
    }
  }

  /** From where the dash began to the Strider, through the foe once it is past it. */
  private drawTrail(l: Line, e: PencilEntity): void {
    const age = this.ctx.now - l.from;
    const gone = Math.min(1, (l.until - this.ctx.now) / GO_S);
    const sag = 0.28 + 0.45 * Math.min(1, age / 0.45);
    const y0 = l.y + 1;
    const y1 = e.y + 1;
    const f = l.foe;
    if (f) {
      const dx = l.ax - l.x;
      const dz = l.az - l.z;
      if ((e.x - f.x) * dx + (e.z - f.z) * dz > 0) {
        this.near(f.x, f.y + f.lift + f.height * f.scale * 0.55, f.z, f.radius * f.scale + 0.2);
        const mx = this.p[0] as number;
        const my = this.p[1] as number;
        const mz = this.p[2] as number;
        this.leg(l, l.x, y0, l.z, mx, my, mz, PIECES_LEG, sag, gone);
        this.leg(l, mx, my, mz, e.x, y1, e.z, PIECES_LEG, sag * 0.6, gone);
        return;
      }
    }
    this.leg(l, l.x, y0, l.z, e.x, y1, e.z, PIECES, sag, gone);
  }

  private drawHook(l: Line, e: PencilEntity): void {
    const now = this.ctx.now;
    const f = l.foe;
    const tx = f ? f.x : l.ax;
    const tz = f ? f.z : l.az;
    const ty = f ? f.y + f.lift + f.height * f.scale * 0.6 : l.y + 0.9;
    const fly = Math.min(1, (now - l.from) / HOOK_FLY_S);
    this.near(l.x + (tx - l.x) * fly, l.y + 1.1 + (ty - l.y - 1.1) * fly, l.z + (tz - l.z) * fly, 0.6);
    const hx = this.p[0] as number;
    const hy = this.p[1] as number;
    const hz = this.p[2] as number;
    const gone = Math.min(1, (l.until - now) / 0.2);
    // Taut while the hero is drawn in on it, slack once landed.
    const sag = now < l.land ? 0.06 : 0.06 + 1.3 * (now - l.land);
    this.leg(l, e.x, e.y + e.lift + 1.1, e.z, hx, hy, hz, PIECES, sag, gone);
    const dx = tx - l.x;
    const dz = tz - l.z;
    const size = 0.34 * widthOf(l.whose);
    this.ctx.host.view.fx.along(
      'ndlneedle',
      hx,
      hy,
      hz,
      size,
      1.4,
      Math.atan2(dx, dz),
      0,
      steelOf(l.whose),
      alphaOf(l.whose) * gone,
      l.seed,
      2.3,
    );
  }

  /** A sagging thread from (x0, y0, z0) to (x1, y1, z1) in `n` straight pieces. */
  private leg(
    l: Line,
    x0: number,
    y0: number,
    z0: number,
    x1: number,
    y1: number,
    z1: number,
    n: number,
    sag: number,
    gone: number,
  ): void {
    const { fx } = this.ctx.host.view;
    const long = Math.sqrt((x1 - x0) ** 2 + (z1 - z0) ** 2);
    if (long < 0.15) return;
    const drop = Math.min(sag, long * 0.2);
    const wide = 0.1 * widthOf(l.whose) * (0.5 + 0.5 * gone);
    const color = threadOf(l.whose);
    const alpha = alphaOf(l.whose) * gone;
    const yaw = Math.atan2(x1 - x0, z1 - z0);
    let ax = x0;
    let ay = y0;
    let az = z0;
    for (let k = 1; k <= n; k++) {
      const t = k / n;
      const bx = x0 + (x1 - x0) * t;
      const by = y0 + (y1 - y0) * t - drop * 4 * t * (1 - t);
      const bz = z0 + (z1 - z0) * t;
      const flat = long / n;
      const half = Math.sqrt(flat * flat + (by - ay) ** 2) / 2;
      // A touch longer than its share, so that the pieces meet.
      fx.along(
        'ndlthread',
        (ax + bx) / 2,
        (ay + by) / 2,
        (az + bz) / 2,
        wide,
        (half * 1.04) / wide,
        yaw,
        Math.atan2(by - ay, flat),
        color,
        alpha,
        l.seed + k * 0.31,
        0.5,
      );
      ax = bx;
      ay = by;
      az = bz;
    }
  }

  private drawStabs(hero: PencilEntity): void {
    const { fx } = this.ctx.host.view;
    for (let i = 0; i < STABS; i++) {
      const s = this.stabs[i] as Stab;
      if (!s.used) continue;
      const f = s.foe;
      if (!this.shown(s, hero, f ? f.x : s.x, f ? f.z : s.z)) continue;
      if (s.whose === LINE_OTHER && fx.low) continue;
      if (f) this.near(f.x, f.y + f.lift + f.height * f.scale * s.at, f.z, f.radius * f.scale + 0.35);
      else this.near(s.x, s.y, s.z, 0);
      const wide = s.wide * widthOf(s.whose);
      fx.along(
        'ndlneedle',
        this.p[0] as number,
        this.p[1] as number,
        this.p[2] as number,
        wide,
        s.long / wide,
        s.yaw,
        s.tilt,
        s.whose === LINE_FOE ? RED : steelOf(s.whose),
        alphaOf(s.whose),
        s.seed,
        this.progress(s),
      );
    }
  }

  private drawRows(hero: PencilEntity): void {
    const { fx } = this.ctx.host.view;
    for (let i = 0; i < ROWS; i++) {
      const r = this.rows[i] as Row;
      const f = r.foe;
      if (!r.used || !f || !this.shown(r, hero, f.x, f.z)) continue;
      if (r.whose === LINE_OTHER && fx.low) continue;
      const body = f.radius * f.scale;
      // Under the middle of the figure: the seam of an Opening sits above it (opening-marks.ts).
      this.near(f.x, f.y + f.lift + f.height * f.scale * 0.3, f.z, body + 0.4);
      const size = Math.min(0.56, Math.max(0.42, body * 0.9)) * widthOf(r.whose);
      fx.put(
        'ndlstitch',
        this.p[0] as number,
        this.p[1] as number,
        this.p[2] as number,
        size,
        0,
        0.5,
        threadOf(r.whose),
        alphaOf(r.whose),
        false,
        r.seed,
        r.count + this.progress(r),
      );
    }
  }
}

const threadOf = (whose: number): Pencil => (whose === LINE_OWN ? THREAD : whose === LINE_FOE ? RED : THREAD_PALE);
const steelOf = (whose: number): Pencil => (whose === LINE_OTHER ? STEEL_PALE : STEEL);
/** Another's marks are thinner and paler, an enemy's heavier than one's own. */
const widthOf = (whose: number): number => (whose === LINE_OTHER ? 0.68 : whose === LINE_FOE ? 1.2 : 1);
const alphaOf = (whose: number): number => (whose === LINE_OTHER ? 0.55 : 1);
