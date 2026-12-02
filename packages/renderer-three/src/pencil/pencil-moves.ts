// The moves of monsters as they are drawn (docs/content/skill-effects.md §4.6): a charge's dust, and the Bristlehog's
// quill roll and quill burst. The wire says when a special begins, how long it winds up and when a charge ended winded;
// the rest is read from the figure itself, so everything starts at its body, follows its speed and stops where it stops.
// It only draws: nothing here reaches the sim. Every record is made in the constructor, so a frame allocates nothing.
import { FX_COLORS, FX_DECOR, FX_NORMAL, type FxOpts, type PencilFx } from './pencil-fx';
import { WARN_QUIET, WARN_RUN } from './pencil-telegraphs';
import type { PencilEntity, Vec3 } from './pencil-types';

/** The Bristlehog's poses beyond the wire's actions (vendor/gfx/archetypes/critters.js `hogMove`). */
export const POSE_TUCK = 7;
export const POSE_ROLL = 8;
export const POSE_DIZZY = 9;
export const POSE_BRISTLE = 10;
export const POSE_SHOT = 11;

/** A Special event's `value` (rb_sim_content `SpecialKind`). */
export const SPECIAL_CHARGE = 1;
export const SPECIAL_SLAM = 4;
/** The wire's action of a monster in its special. */
const ACTION_SPECIAL = 3;

const REST = 0;
const WIND_RUN = 1;
const RUN = 2;
const DIZZY = 3;
const WIND_BURST = 4;
const SPENT = 5;

/** The share of a roll's wind-up it stands; for the rest it is a ball, turning faster and faster on the spot. */
const TUCKED = 0.62;
/** The turn of a ball of radius 1 over a metre, and the ball's radius at scale 1 (m). */
const BALL_R = 0.43;
/** A winded charger's pause when its row names none (specials.rs), and how long a shot hog's quills take to grow (s). */
const DIZZY_S = 1.4;
const SPENT_S = 1.2;
/** The wire's action may trail its event by this much (s). */
const GRACE = 0.35;
/** Below this speed (m/s) a runner has stopped, once it has been that slow for `STOP_S`. */
const STOPPED = 3;
const STOP_S = 0.07;
/** Metres of a run between two stretches of track, two kicks of dust and two shed quills. */
const TRACK_M = 0.8;
const DUST_M = 0.55;
const SHED_M = 1.6;
const TAU = Math.PI * 2;

const GRAPHITE: Vec3 = [70 / 255, 62 / 255, 60 / 255];
const PAPER_DUST: Vec3 = [222 / 255, 206 / 255, 176 / 255];

interface Move {
  stage: number;
  t: number;
  /** Seconds of the wind-up. */
  wind: number;
  /** A burst's radius, or a lane's half width. */
  reach: number;
  /** Where its telegraph lies: a burst's centre. */
  atX: number;
  atZ: number;
  slow: number;
  winded: boolean;
  turn: number;
  /** Metres run since the last track, dust and quill. */
  track: number;
  dust: number;
  shed: number;
  dirX: number;
  dirZ: number;
  x: number;
  z: number;
}

/** Where the marks lie. */
export interface MoveGround {
  surface(x: number, z: number): number;
}

/** Whose quills fly: the roll and the burst are drawn for the first alone. */
const isHog = (e: PencilEntity): boolean => e.archetype === 'bristlehog';
const hasQuills = (e: PencilEntity): boolean => e.archetype === 'bristlehog' || e.archetype === 'old_hog';

export class MonsterMoves {
  private readonly moves: Move[] = [];
  // The latest Telegraph: a Special event follows its own in the same tick.
  private warnOf = -1;
  private warnReach = 0;
  private warnX = 0;
  private warnZ = 0;
  private warnS = 0;
  private readonly opts: FxOpts = {};

  constructor(
    private readonly fx: PencilFx,
    private readonly ground: MoveGround,
    slots: number,
  ) {
    for (let i = 0; i < slots; i++) {
      this.moves.push({
        stage: REST,
        t: 0,
        wind: 0,
        reach: 0,
        atX: 0,
        atZ: 0,
        slow: 0,
        winded: false,
        turn: 0,
        track: 0,
        dust: 0,
        shed: 0,
        dirX: 0,
        dirZ: 1,
        x: 0,
        z: 0,
      });
    }
  }

  /** A Telegraph event of monster `slot` at (x, z): a circle's radius or a lane's half width, and its seconds. */
  telegraph(slot: number, x: number, z: number, reach: number, seconds: number): void {
    this.warnOf = slot;
    this.warnX = x;
    this.warnZ = z;
    this.warnReach = reach;
    this.warnS = seconds;
  }

  /** A Special event of monster `slot`, right after its Telegraph. */
  special(slot: number, e: PencilEntity | null, kind: number): void {
    const m = this.moves[slot];
    if (!m || !e || this.warnOf !== slot) return;
    const run = kind === SPECIAL_CHARGE;
    if (!run && !(kind === SPECIAL_SLAM && isHog(e))) return;
    this.fx.warns.ends(slot, run ? WARN_RUN : WARN_QUIET);
    m.stage = run ? WIND_RUN : WIND_BURST;
    m.t = 0;
    m.wind = Math.max(0.1, this.warnS);
    m.reach = this.warnReach;
    m.atX = this.warnX;
    m.atZ = this.warnZ;
    m.slow = 0;
    m.winded = false;
    m.turn = 0;
    m.track = 0;
    m.dust = 0;
    m.shed = 0;
    m.x = e.x;
    m.z = e.z;
  }

  /** A charge of monster `slot` ended winded (a Miss event). */
  winded(slot: number, e: PencilEntity | null): void {
    const m = this.moves[slot];
    if (!m || !e) return;
    m.winded = true;
    // Its run is over on the picture already, or was never seen.
    if (m.stage !== RUN && m.stage !== WIND_RUN) this.dizzy(m, e);
  }

  /** Another figure has the slot. */
  forget(slot: number): void {
    const m = this.moves[slot];
    if (m) m.stage = REST;
  }

  /** Monster `slot` this frame, placed and with the wire's action: draws its move and gives the hog its pose. */
  frame(slot: number, e: PencilEntity, dt: number): void {
    const m = this.moves[slot];
    if (!m || m.stage === REST) return;
    const dx = e.x - m.x;
    const dz = e.z - m.z;
    const moved = Math.sqrt(dx * dx + dz * dz);
    m.x = e.x;
    m.z = e.z;
    m.t += dt;
    if (e.dead) {
      m.stage = REST;
      return;
    }
    const acting = e.action === ACTION_SPECIAL;
    const hog = isHog(e);
    switch (m.stage) {
      case WIND_RUN:
        this.windUp(slot, m, e, hog, acting, moved, dt);
        break;
      case RUN:
        this.run(slot, m, e, hog, acting, moved, dt);
        break;
      case DIZZY: {
        const up = m.t >= DIZZY_S || e.action !== 0 || (m.t > GRACE && moved > 1.2 * dt);
        if (up) m.stage = REST;
        else if (hog) pose(e, POSE_DIZZY, m.t / DIZZY_S);
        break;
      }
      case WIND_BURST:
        if (m.t > GRACE && !acting) {
          m.stage = REST;
          this.fx.warns.cancel(slot);
        } else if (m.t >= m.wind) {
          this.burst(e, m.atX, m.atZ, m.reach);
          m.stage = SPENT;
          m.t = 0;
          pose(e, POSE_SHOT, 0);
        } else {
          pose(e, POSE_BRISTLE, m.t / m.wind);
          // It shivers: dust off its feet.
          m.dust += dt;
          if (m.t > m.wind * 0.35 && m.dust > 0.12) {
            m.dust = 0;
            const a = Math.random() * TAU;
            this.puff(e.x + Math.cos(a) * 0.3 * e.scale, e.y, e.z + Math.sin(a) * 0.3 * e.scale, 0, 0, 0.13 * e.scale);
          }
        }
        break;
      default:
        if (m.t >= SPENT_S || e.action === 1) m.stage = REST;
        else pose(e, POSE_SHOT, m.t / SPENT_S);
    }
  }

  private windUp(
    slot: number,
    m: Move,
    e: PencilEntity,
    hog: boolean,
    acting: boolean,
    moved: number,
    dt: number,
  ): void {
    if (m.t > GRACE && !acting && moved < STOPPED * dt) {
      // Held, or its run was never seen.
      m.stage = REST;
      this.fx.warns.cancel(slot);
      if (m.winded) this.dizzy(m, e);
      return;
    }
    m.dirX = -Math.sin(e.yaw);
    m.dirZ = Math.cos(e.yaw);
    if (m.t >= m.wind * 0.9 && moved > STOPPED * 1.6 * dt) {
      m.stage = RUN;
      m.slow = 0;
      this.run(slot, m, e, hog, acting, moved, dt);
      return;
    }
    const k = Math.min(1, m.t / m.wind);
    const foot = (hog ? 0.3 : 0.2) * e.scale;
    m.dust += dt;
    if (!hog || k < TUCKED) {
      if (hog) pose(e, POSE_TUCK, k / TUCKED);
      // Each stamp of its feet.
      if (m.dust > 0.17) {
        m.dust = 0;
        this.kick(e.x - m.dirX * foot, e.y, e.z - m.dirZ * foot, m.dirX, m.dirZ, 1.6, 0.14 * size(m));
      }
      return;
    }
    // A ball on the spot, up to the turn of its run: the ground under it flies back.
    const spin = (k - TUCKED) / (1 - TUCKED);
    m.turn += (6 + 22 * spin) * dt;
    pose(e, POSE_ROLL, (m.turn / TAU) % 1);
    if (m.dust > 0.05) {
      m.dust = 0;
      this.kick(e.x - m.dirX * foot, e.y, e.z - m.dirZ * foot, m.dirX, m.dirZ, 2 + 3 * spin, 0.15 * size(m));
    }
  }

  private run(slot: number, m: Move, e: PencilEntity, hog: boolean, acting: boolean, moved: number, dt: number): void {
    m.slow = moved < STOPPED * dt ? m.slow + dt : 0;
    const quills = hasQuills(e);
    if (m.slow > STOP_S || (!acting && moved < STOPPED * dt)) {
      this.fx.warns.cancel(slot);
      const s = size(m);
      for (let i = 0; i < 4; i++) {
        this.kick(e.x + m.dirX * 0.4 * s, e.y, e.z + m.dirZ * 0.4 * s, -m.dirX, -m.dirZ, 2.6, 0.2 * s);
      }
      if (m.winded) this.dizzy(m, e);
      else {
        // It ran into somebody: the quills it struck with break off.
        if (quills) this.spill(e, m, 9);
        if (hog) {
          m.stage = SPENT;
          m.t = 0;
          pose(e, POSE_SHOT, 0);
        } else m.stage = REST;
      }
      return;
    }
    if (hog) {
      m.turn += moved / (BALL_R * e.scale);
      pose(e, POSE_ROLL, (m.turn / TAU) % 1);
    }
    const s = size(m);
    const bx = e.x - m.dirX * 0.35 * s;
    const bz = e.z - m.dirZ * 0.35 * s;
    if (quills && (m.track += moved) >= TRACK_M) {
      m.track %= TRACK_M;
      const o = this.opts;
      reset(o);
      o.size = (hog ? 0.42 : 0.5) * (hog ? e.scale : s);
      o.aspect = (TRACK_M * 0.62) / o.size;
      o.life = 2.2;
      o.color = GRAPHITE;
      o.alpha = 0.85;
      o.ground = true;
      o.rot = Math.atan2(m.dirX, m.dirZ);
      this.fx.spawn('scratch', bx, e.y + 0.08, bz, o, FX_NORMAL);
    }
    if ((m.dust += moved) >= DUST_M) {
      m.dust %= DUST_M;
      this.kick(bx, e.y, bz, m.dirX, m.dirZ, Math.min(4, (moved / dt) * 0.25), 0.2 * s);
    }
    if (quills && (m.shed += moved) >= SHED_M) {
      m.shed %= SHED_M;
      const side = Math.random() < 0.5 ? -1 : 1;
      const out = (0.35 + Math.random() * 0.3) * s * side;
      const on = 0.4 + Math.random() * 0.5;
      this.quill(e, e.x - m.dirZ * out + m.dirX * on, e.z + m.dirX * out + m.dirZ * on, 0.22, 1.1, 0.35, 0.3 * s);
    }
  }

  private dizzy(m: Move, e: PencilEntity): void {
    m.stage = DIZZY;
    m.t = 0;
    m.winded = false;
    if (hasQuills(e)) this.spill(e, m, 4);
    const o = this.opts;
    reset(o);
    o.size = 0.42 * Math.min(1.8, e.scale);
    o.life = DIZZY_S;
    o.color = FX_COLORS.GOLD;
    o.follow = e;
    o.dy = (isHog(e) ? 0.95 * e.scale : e.height * e.scale) + 0.15;
    this.fx.spawn('dizzy', e.x, e.y + o.dy, e.z, o, FX_NORMAL);
    o.follow = null;
  }

  /** The ring of quills, whose points land on the very edge of the hit (`r` round (x, z)), and a few that fall inside it. */
  private burst(e: PencilEntity, x: number, z: number, r: number): void {
    const n = Math.round(r * 9);
    const from = Math.random() * TAU;
    for (let i = 0; i < n; i++) {
      const a = from + ((i + Math.random() * 0.4) / n) * TAU;
      this.quill(e, x + Math.cos(a) * r, z + Math.sin(a) * r, 0.16, 0.9, 0.12, 0.34 * e.scale);
    }
    const inner = n >> 1;
    for (let i = 0; i < inner; i++) {
      const a = from + ((i + Math.random()) / inner) * TAU;
      const d = r * (0.4 + Math.random() * 0.4);
      this.quill(e, x + Math.cos(a) * d, z + Math.sin(a) * d, 0.14, 0.7, 0.3, 0.28 * e.scale);
    }
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * TAU;
      this.kick(e.x + Math.cos(a) * 0.4, e.y, e.z + Math.sin(a) * 0.4, -Math.cos(a), -Math.sin(a), 3, 0.17 * e.scale);
    }
  }

  /** `n` quills fall off around the front of a body that has stopped. */
  private spill(e: PencilEntity, m: Move, n: number): void {
    const s = size(m);
    const head = Math.atan2(m.dirX, m.dirZ);
    for (let i = 0; i < n; i++) {
      const a = head + (Math.random() - 0.5) * 3.6;
      const d = (0.8 + Math.random() * 0.9) * s;
      this.quill(e, e.x + Math.sin(a) * d, e.z + Math.cos(a) * d, 0.25 + Math.random() * 0.12, 0.9, 0.5, 0.28 * s);
    }
  }

  private quill(e: PencilEntity, x: number, z: number, fly: number, stay: number, arc: number, half: number): void {
    const y = e.y + 0.45 * Math.min(2, e.scale);
    this.fx.quills.shoot(e.x, y, e.z, x, this.ground.surface(x, z), z, fly, stay, arc, half, e.colors[1]);
  }

  /** Paper dust and a torn scrap thrown back from a body's foot, against the direction it pushes in. */
  private kick(x: number, y: number, z: number, dirX: number, dirZ: number, back: number, r: number): void {
    const side = (Math.random() - 0.5) * 1.6;
    this.puff(x, y, z, -dirX * back * 0.5 - dirZ * side, -dirZ * back * 0.5 + dirX * side, r);
    if (Math.random() < 0.5) return;
    const o = this.opts;
    reset(o);
    o.size = 0.07 + Math.random() * 0.06;
    o.life = 0.5 + Math.random() * 0.25;
    o.vx = -dirX * back - dirZ * side * 1.4;
    o.vy = 2 + Math.random() * 1.6;
    o.vz = -dirZ * back + dirX * side * 1.4;
    o.gravity = 8;
    o.drag = 1;
    o.rot = Math.random() * TAU;
    o.spin = (Math.random() - 0.5) * 14;
    this.fx.spawn('scrap', x, y + 0.12, z, o, FX_DECOR);
  }

  private puff(x: number, y: number, z: number, vx: number, vz: number, r: number): void {
    const o = this.opts;
    reset(o);
    o.size = r * (0.8 + Math.random() * 0.5);
    o.grow = r * 2;
    o.life = 0.45;
    o.color = PAPER_DUST;
    o.alpha = 0.7;
    o.vx = vx;
    o.vy = 0.5 + Math.random() * 0.5;
    o.vz = vz;
    o.drag = 2;
    this.fx.spawn('puff', x, y + r * 0.7, z, o, FX_DECOR);
  }
}

/** How big a runner is beside a hog, from the width its charge hits: the body's share of it. */
function size(m: Move): number {
  return Math.min(2.6, Math.max(0.8, (m.reach - 0.66) / 0.48));
}

function pose(e: PencilEntity, id: number, k: number): void {
  e.action = id;
  e.actionT = k;
}

function reset(o: FxOpts): void {
  o.size = 0.1;
  o.life = 0.5;
  o.color = PAPER_DUST;
  o.alpha = 1;
  o.vx = 0;
  o.vy = 0;
  o.vz = 0;
  o.grow = 0;
  o.gravity = 0;
  o.drag = 0;
  o.rot = 0;
  o.spin = 0;
  o.ground = false;
  o.aspect = 1;
  o.follow = null;
  o.dy = 0;
}
