// The moves of the four monsters with one attack clip each (baked/drawn-monsters.ts) as they are drawn
// (docs/content/skill-effects.md §4.8): the Plumb-Knight's cleave, the Lock-Box's snap and the Blot-Ogre's slam are the
// sim's slam, the Charcoal Hound's pounce is its charge. Their clips strike at the middle, so a wind-up plays up to there
// and the rest follows the blow. It also keeps the Lock-Box a chest until it stirs, and the clock of their ends, which
// are longer than the sim keeps a body. It only draws. Every record is made in the constructor.
import { ACTION_SPECIAL, GRACE, pose, reset, SPECIAL_CHARGE, SPECIAL_SLAM, STOPPED, STOP_S } from './move-util';
import { FX_DECOR, type FxOpts, type PencilFx } from './pencil-fx';
import { WARN_RUN } from './pencil-telegraphs';
import type { PencilEntity } from './pencil-types';

const REST = 0;
const WIND_SLAM = 1;
const SPENT = 2;
const WIND_RUN = 3;
const RUN = 4;
const DONE = 5;

/** Seconds of the clips after their blow, by archetype (the second half of each). */
const AFTER_S: Readonly<Record<string, number>> = {
  plumb_knight: 0.5,
  charcoal_hound: 0.4,
  lock_box: 0.55,
  blot_ogre: 0.7,
};
/** Every death clip of theirs (s). The sim frees a body sooner (`CORPSE_TIME`). */
const DEATH_S = 0.8;
/** The hound's clip: crouched to here in its wind-up, in the air from here, its teeth shut at the middle. */
const CROUCHED = 0.36;
const LEAPT = 0.37;
/** A Lock-Box at full health that has stood still for this long is a chest again (s). */
const CALM_S = 5;
/** `extra` of a Lock-Box that passes for a chest: no blip, no ring, no outline and no pick. */
export const DISGUISED = 4;

const ACTION_ATTACK = 1;
const ACTION_DEATH = 5;

interface Strike {
  stage: number;
  t: number;
  wind: number;
  reach: number;
  length: number;
  atX: number;
  atZ: number;
  slow: number;
  ran: number;
  x: number;
  z: number;
  /** Seconds since its end, or -1. */
  dead: number;
  /** Seconds a Lock-Box has been calm, or -1 of a slot not seen yet. */
  calm: number;
}

/** Whose moves these are. */
export const isStriker = (e: PencilEntity): boolean => AFTER_S[e.archetype] !== undefined;

export class StrikeMoves {
  private readonly all: Strike[] = [];
  private readonly opts: FxOpts = {};

  constructor(
    private readonly fx: PencilFx,
    slots: number,
  ) {
    for (let i = 0; i < slots; i++) {
      this.all.push({
        stage: REST,
        t: 0,
        wind: 1,
        reach: 1,
        length: 1,
        atX: 0,
        atZ: 0,
        slow: 0,
        ran: 0,
        x: 0,
        z: 0,
        dead: -1,
        calm: -1,
      });
    }
  }

  special(
    slot: number,
    e: PencilEntity,
    kind: number,
    x: number,
    z: number,
    reach: number,
    seconds: number,
    length: number,
  ): void {
    const m = this.all[slot];
    const run = kind === SPECIAL_CHARGE;
    if (!m || (!run && kind !== SPECIAL_SLAM)) return;
    if (run) this.fx.warns.ends(slot, WARN_RUN);
    m.stage = run ? WIND_RUN : WIND_SLAM;
    m.t = 0;
    m.wind = Math.max(0.1, seconds);
    m.reach = reach;
    m.length = Math.max(1, length);
    m.atX = x;
    m.atZ = z;
    m.slow = 0;
    m.ran = 0;
    m.x = e.x;
    m.z = e.z;
    m.calm = 0;
  }

  forget(slot: number): void {
    const m = this.all[slot];
    if (!m) return;
    m.stage = REST;
    m.dead = -1;
    m.calm = -1;
  }

  /** The monster of `slot` is in the middle of its end: the figure is still wanted when the sim lets the slot go. */
  dying(slot: number): boolean {
    const m = this.all[slot];
    return !!m && m.dead >= 0 && m.dead < DEATH_S;
  }

  /** The body of `slot` a frame later, when nothing but this keeps it. False once its end is over. */
  linger(e: PencilEntity, since: number): boolean {
    pose(e, ACTION_DEATH, Math.min(1, since / DEATH_S));
    return since < DEATH_S;
  }

  /** Seconds since the end of the monster of `slot`. */
  deadFor(slot: number): number {
    return Math.max(0, this.all[slot]?.dead ?? 0);
  }

  /** The monster this frame, placed and with the wire's action and its health (0 to 1). */
  frame(slot: number, e: PencilEntity, dt: number, hp: number): void {
    const m = this.all[slot];
    if (!m) return;
    const dx = e.x - m.x;
    const dz = e.z - m.z;
    const moved = Math.sqrt(dx * dx + dz * dz);
    m.x = e.x;
    m.z = e.z;
    m.t += dt;
    if (e.dead) {
      if (m.dead < 0) {
        m.dead = 0;
        m.stage = REST;
        this.fx.warns.cancel(slot);
      }
      m.dead += dt;
      pose(e, ACTION_DEATH, Math.min(1, m.dead / DEATH_S));
      return;
    }
    m.dead = -1;
    if (e.archetype === 'lock_box') this.chest(m, e, dt, hp, moved);
    const acting = e.action === ACTION_SPECIAL;
    switch (m.stage) {
      case WIND_SLAM:
        if (m.t > GRACE && !acting && m.t < m.wind * 0.9) {
          m.stage = REST;
          this.fx.warns.cancel(slot);
        } else if (m.t >= m.wind) {
          if (e.archetype === 'blot_ogre') this.dust(m, e);
          m.stage = SPENT;
          m.t = 0;
          pose(e, ACTION_SPECIAL, 0.5);
        } else pose(e, ACTION_SPECIAL, (0.5 * m.t) / m.wind);
        break;
      case SPENT: {
        const s = AFTER_S[e.archetype] as number;
        if (m.t >= s || e.action === ACTION_ATTACK) {
          m.stage = DONE;
          if (acting) pose(e, 0, 0);
        } else pose(e, ACTION_SPECIAL, 0.5 + (0.5 * m.t) / s);
        break;
      }
      case WIND_RUN:
        if (m.t > GRACE && !acting && moved < STOPPED * dt) {
          m.stage = REST;
          this.fx.warns.cancel(slot);
        } else if (m.t >= m.wind * 0.9 && moved > STOPPED * 1.6 * dt) {
          m.stage = RUN;
          m.slow = 0;
          this.kick(e);
          this.run(slot, m, e, acting, moved, dt);
        } else pose(e, ACTION_SPECIAL, CROUCHED * Math.min(1, m.t / m.wind));
        break;
      case RUN:
        this.run(slot, m, e, acting, moved, dt);
        break;
      case DONE:
        // The clip is over and the wire still tells of its recovery: it stands.
        if (acting) pose(e, 0, 0);
        else m.stage = REST;
        break;
      default:
    }
  }

  private run(slot: number, m: Strike, e: PencilEntity, acting: boolean, moved: number, dt: number): void {
    m.slow = moved < STOPPED * dt ? m.slow + dt : 0;
    if (m.slow > STOP_S || (!acting && moved < STOPPED * dt)) {
      this.fx.warns.cancel(slot);
      this.kick(e);
      m.stage = SPENT;
      m.t = 0;
      pose(e, ACTION_SPECIAL, 0.5);
      return;
    }
    m.ran += moved;
    pose(e, ACTION_SPECIAL, LEAPT + (0.5 - LEAPT) * Math.min(1, m.ran / m.length));
  }

  /** A Lock-Box is a chest until it stirs: it walks, bites, is hurt or is hit. */
  private chest(m: Strike, e: PencilEntity, dt: number, hp: number, moved: number): void {
    // In its first frame `moved` is from wherever the slot's last one stood.
    const stirs = hp < 1 || e.action !== 0 || m.stage !== REST || (m.calm >= 0 && moved > 0.25 * dt);
    if (stirs) m.calm = 0;
    // First seen standing still, it has stood there a long time.
    else m.calm = m.calm < 0 ? CALM_S : m.calm + dt;
    if (m.calm < CALM_S) return;
    e.extra |= DISGUISED;
    e.rank = 0;
    e.nemesis = false;
  }

  /** Round the Blot-Ogre's slam. */
  private dust(m: Strike, e: PencilEntity): void {
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * Math.PI * 2;
      const cx = Math.cos(a);
      const cz = Math.sin(a);
      const r = m.reach * 0.45;
      this.puff(m.atX + cx * r, e.y, m.atZ + cz * r, cx * 3, cz * 3, 0.36);
    }
  }

  /** Where the hound springs and where it lands. */
  private kick(e: PencilEntity): void {
    const bx = Math.sin(e.yaw);
    const bz = -Math.cos(e.yaw);
    for (let i = -1; i <= 1; i++) {
      this.puff(e.x + bx * 0.4 - bz * i * 0.25, e.y, e.z + bz * 0.4 + bx * i * 0.25, bx * 1.8, bz * 1.8, 0.2);
    }
  }

  private puff(x: number, y: number, z: number, vx: number, vz: number, r: number): void {
    const o = this.opts;
    reset(o);
    o.size = r * (0.8 + Math.random() * 0.5);
    o.grow = r * 2;
    o.life = 0.45;
    o.alpha = 0.7;
    o.vx = vx;
    o.vy = 0.5 + Math.random() * 0.5;
    o.vz = vz;
    o.drag = 2;
    this.fx.spawn('puff', x, y + r * 0.7, z, o, FX_DECOR);
  }
}
