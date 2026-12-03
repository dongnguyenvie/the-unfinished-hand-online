// The moves of the monsters with one or two attack clips (baked/drawn-monsters.ts, baked/beasts.ts) as they are drawn
// (docs/content/skill-effects.md §4.8): a sim's slam, cloud, shot or charge, with the clip of it. Their clips strike at
// the middle, so a wind-up plays up to there and the rest follows the blow. It also draws what the clouds of the
// Ink-Drake and the Tatter-Cloak leave on the ground, keeps the Lock-Box a chest until it stirs, and the clock of their
// ends, which are longer than the sim keeps a body. It only draws. Every record is made in the constructor.
import { MOVE_POSES } from './baked/clips';
import { BURN_SHARE } from './horned-warden-fx';
import {
  ACTION_SPECIAL,
  GRACE,
  PAPER_DUST,
  pose,
  reset,
  SPECIAL_CHARGE,
  SPECIAL_CLOUD,
  SPECIAL_SHOT,
  SPECIAL_SLAM,
  STOPPED,
  STOP_S,
} from './move-util';
import { FX_COLORS, FX_DECOR, FX_NORMAL, FX_RESERVED, type FxOpts, type PencilFx } from './pencil-fx';
import { WARN_RUN } from './pencil-telegraphs';
import type { PencilEntity, Vec3 } from './pencil-types';

const REST = 0;
const WIND_SLAM = 1;
const SPENT = 2;
const WIND_RUN = 3;
const RUN = 4;
const DONE = 5;
const WINDED = 6;

interface Blow {
  /** The pose that plays the clip (ACTION_SPECIAL: the attack clip). */
  pose: number;
  /** Seconds of the clip after its blow (its second half). */
  after: number;
}

/** A blow by archetype: of each special but a charge, by its kind. */
const BLOWS: Readonly<Record<string, Readonly<Record<number, Blow>>>> = {
  plumb_knight: { [SPECIAL_SLAM]: { pose: ACTION_SPECIAL, after: 0.5 } },
  charcoal_hound: {},
  lock_box: { [SPECIAL_SLAM]: { pose: ACTION_SPECIAL, after: 0.55 } },
  blot_ogre: { [SPECIAL_SLAM]: { pose: ACTION_SPECIAL, after: 0.7 } },
  sketch_wyvern: { [SPECIAL_SLAM]: { pose: MOVE_POSES.gust, after: 0.85 } },
  charcoal_manticore: {},
  ink_drake: { [SPECIAL_CLOUD]: { pose: MOVE_POSES.spit, after: 0.9 } },
  crosshatch_fiend: { [SPECIAL_SLAM]: { pose: MOVE_POSES.slam, after: 1.0 } },
  tatter_cloak: {
    [SPECIAL_CLOUD]: { pose: MOVE_POSES.seal, after: 1.0 },
    [SPECIAL_SHOT]: { pose: ACTION_SPECIAL, after: 0.5 },
  },
};
/** The end of a charge that struck: the attack clip from its middle. */
const BITTEN: Blow = { pose: ACTION_SPECIAL, after: 0.4 };

/** The Ink-Drake's drop is in the air for so long (s): it leaves the mouth before the blow lands, and from here. */
const SPIT_FLY_S = 0.3;
const SPIT_AHEAD = 1.7;
const SPIT_UP = 1;
const SPIT_GRAVITY = 14;
/** How long the sim's clouds of the two hurt (`life` in content/monsters/p28_beasts.json). */
const POOL_S = 4;
const STAIN_S = 3;
/** The Charcoal Manticore's charge has clips of its own: metres of a leap at scale 1, and its pause when it hit nobody. */
const LEAP_M = 4.83;
const WINDED_S = 1.2;
const LIFT = 0.08;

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
  /** Whole leaps of a run. */
  leaps: number;
  x: number;
  z: number;
  blow: Blow;
  kind: number;
  winded: boolean;
  /** Seconds until what it spat lands, or -1. */
  land: number;
  /** Seconds its cloud still has a mark of its own. */
  cloud: number;
  /** Seconds since its end, or -1. */
  dead: number;
  /** Seconds a Lock-Box has been calm, or -1 of a slot not seen yet. */
  calm: number;
}

/** Whose moves these are. */
export const isStriker = (e: PencilEntity): boolean => BLOWS[e.archetype] !== undefined;

/** It charges in leaps, with a clip for each part of it. */
const leaps = (e: PencilEntity): boolean => e.archetype === 'charcoal_manticore';

/** Where the marks lie. */
interface StrikeGround {
  surface(x: number, z: number): number;
}

export class StrikeMoves {
  private readonly all: Strike[] = [];
  private readonly opts: FxOpts = {};

  constructor(
    private readonly fx: PencilFx,
    private readonly ground: StrikeGround,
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
        leaps: 0,
        x: 0,
        z: 0,
        blow: BITTEN,
        kind: 0,
        winded: false,
        land: -1,
        cloud: 0,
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
    const blow = run ? BITTEN : BLOWS[e.archetype]?.[kind];
    if (!m || !blow) return;
    if (run) this.fx.warns.ends(slot, WARN_RUN);
    m.stage = run ? WIND_RUN : WIND_SLAM;
    m.t = 0;
    m.blow = blow;
    m.kind = kind;
    m.winded = false;
    m.land = -1;
    // The drop leaves the Drake's mouth at the middle of its clip and lands when the sim says.
    m.wind = Math.max(0.1, seconds - (e.archetype === 'ink_drake' ? SPIT_FLY_S : 0));
    m.cloud = kind === SPECIAL_CLOUD ? seconds + POOL_S : 0;
    m.reach = reach;
    m.length = Math.max(1, length);
    m.atX = x;
    m.atZ = z;
    m.slow = 0;
    m.ran = 0;
    m.leaps = 0;
    m.x = e.x;
    m.z = e.z;
    m.calm = 0;
  }

  /** A charge of `slot` ended winded (a Miss event). */
  winded(slot: number): void {
    const m = this.all[slot];
    if (!m) return;
    m.winded = true;
    if (m.stage === RUN || m.stage === WIND_RUN) return;
    m.stage = WINDED;
    m.t = 0;
  }

  /** Whether the cloud at (x, z) is drawn here: the sim's own mark of it is not wanted. */
  drawsCloud(x: number, z: number): boolean {
    for (let i = 0; i < this.all.length; i++) {
      const m = this.all[i] as Strike;
      if (m.cloud > 0 && Math.abs(m.atX - x) < 0.3 && Math.abs(m.atZ - z) < 0.3) return true;
    }
    return false;
  }

  forget(slot: number): void {
    const m = this.all[slot];
    if (!m) return;
    m.stage = REST;
    m.land = -1;
    m.cloud = 0;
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
    if (m.cloud > 0) m.cloud -= dt;
    if (e.dead) {
      if (m.dead < 0) {
        m.dead = 0;
        m.stage = REST;
        m.land = -1;
        this.fx.warns.cancel(slot);
      }
      m.dead += dt;
      pose(e, ACTION_DEATH, Math.min(1, m.dead / DEATH_S));
      return;
    }
    m.dead = -1;
    if (e.archetype === 'lock_box') this.chest(m, e, dt, hp, moved);
    const acting = e.action === ACTION_SPECIAL;
    if (m.land > 0) {
      m.land -= dt;
      if (!acting) {
        // Held before it landed: the sim drops the blow.
        m.land = -1;
        this.fx.warns.cancel(slot);
      } else if (m.land <= 0) this.pool(m);
    }
    switch (m.stage) {
      case WIND_SLAM:
        if (m.t > GRACE && !acting && m.t < m.wind * 0.9) {
          m.stage = REST;
          this.fx.warns.cancel(slot);
        } else if (m.t >= m.wind) {
          this.strike(m, e);
          m.stage = SPENT;
          m.t = 0;
          pose(e, m.blow.pose, 0.5);
        } else pose(e, m.blow.pose, (0.5 * m.t) / m.wind);
        break;
      case SPENT: {
        const s = m.blow.after;
        if (m.t >= s || e.action === ACTION_ATTACK) {
          m.stage = DONE;
          if (acting) pose(e, 0, 0);
        } else pose(e, m.blow.pose, 0.5 + (0.5 * m.t) / s);
        break;
      }
      case WIND_RUN:
        if (m.t > GRACE && !acting && moved < STOPPED * dt) {
          m.stage = m.winded && leaps(e) ? WINDED : REST;
          m.t = 0;
          this.fx.warns.cancel(slot);
        } else if (m.t >= m.wind * 0.9 && moved > STOPPED * 1.6 * dt) {
          m.stage = RUN;
          m.slow = 0;
          this.kick(e);
          this.run(slot, m, e, acting, moved, dt);
        } else if (leaps(e)) pose(e, MOVE_POSES.brace, Math.min(0.94, m.t / m.wind));
        else pose(e, ACTION_SPECIAL, CROUCHED * Math.min(1, m.t / m.wind));
        break;
      case RUN:
        this.run(slot, m, e, acting, moved, dt);
        break;
      case WINDED:
        if (!leaps(e) || m.t >= WINDED_S || e.action !== 0 || (m.t > GRACE && moved > 1.2 * dt)) m.stage = REST;
        else pose(e, MOVE_POSES.winded, m.t / WINDED_S);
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
      m.t = 0;
      // The Manticore stands winded where it hit nobody; else its claws come down.
      m.stage = m.winded && leaps(e) ? WINDED : SPENT;
      if (m.stage === SPENT) pose(e, ACTION_SPECIAL, 0.5);
      else pose(e, MOVE_POSES.winded, 0);
      return;
    }
    m.ran += moved;
    if (leaps(e)) {
      const leap = m.ran / (LEAP_M * e.scale);
      // Each landing.
      if (Math.floor(leap) > m.leaps) this.kick(e);
      m.leaps = Math.floor(leap);
      pose(e, MOVE_POSES.rush, leap % 1);
      return;
    }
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

  /** What a blow throws up, besides the mark's own end. */
  private strike(m: Strike, e: PencilEntity): void {
    switch (e.archetype) {
      case 'blot_ogre':
        this.dust(m, e);
        break;
      case 'crosshatch_fiend':
        this.dust(m, e);
        this.cracks(m, e);
        break;
      case 'sketch_wyvern':
        this.gust(m, e);
        break;
      case 'ink_drake':
        this.spit(m, e);
        m.land = SPIT_FLY_S;
        break;
      case 'tatter_cloak':
        if (m.kind === SPECIAL_CLOUD) this.stain(m);
        break;
      default:
    }
  }

  /** The Fiend's fists crack the ground, out to the edge of the hit. */
  private cracks(m: Strike, e: PencilEntity): void {
    const o = this.opts;
    for (let i = 0; i < 6; i++) {
      const a = e.yaw + ((i + 0.3 * Math.random()) / 6) * Math.PI * 2;
      reset(o);
      o.size = 0.5;
      o.aspect = (m.reach * 0.4) / o.size;
      o.life = 2.6;
      o.color = e.colors[2];
      o.ground = true;
      o.rot = a;
      const r = m.reach * 0.55;
      this.fx.spawn('crack', m.atX + Math.sin(a) * r, e.y + LIFT, m.atZ + Math.cos(a) * r, o, FX_NORMAL);
    }
  }

  /** Charcoal off the Wyvern's wing, over the sector it hits (75 degrees to each side). */
  private gust(m: Strike, e: PencilEntity): void {
    const dirX = -Math.sin(e.yaw);
    const dirZ = Math.cos(e.yaw);
    for (let i = -3; i <= 3; i++) {
      const a = i * 0.36;
      const cx = dirX * Math.cos(a) - dirZ * Math.sin(a);
      const cz = dirZ * Math.cos(a) + dirX * Math.sin(a);
      const r = m.reach * 0.35;
      this.puff(m.atX + cx * r, e.y + 0.3, m.atZ + cz * r, cx * 5, cz * 5, 0.4, FX_COLORS.CHAR);
      const o = this.opts;
      reset(o);
      o.size = 0.16;
      o.aspect = 5;
      o.life = 0.35;
      o.color = FX_COLORS.CHAR;
      o.vx = cx * 4;
      o.vz = cz * 4;
      o.ground = true;
      o.rot = Math.atan2(cx, cz);
      this.fx.spawn('streak', m.atX + cx * r * 1.4, e.y + LIFT, m.atZ + cz * r * 1.4, o, FX_DECOR);
    }
  }

  /** The Drake's drop, from its mouth to the middle of its mark. */
  private spit(m: Strike, e: PencilEntity): void {
    const s = e.scale;
    const x = e.x - Math.sin(e.yaw) * SPIT_AHEAD * s;
    const z = e.z + Math.cos(e.yaw) * SPIT_AHEAD * s;
    const y = e.y + SPIT_UP * s;
    const o = this.opts;
    for (let i = 0; i < 4; i++) {
      // The drop, and three that trail it.
      const t = SPIT_FLY_S * (1 + i * 0.12);
      reset(o);
      o.size = i === 0 ? 0.34 : 0.16;
      o.life = t;
      o.color = FX_COLORS.INK;
      o.vx = (m.atX - x) / t;
      o.vz = (m.atZ - z) / t;
      o.vy = (this.ground.surface(m.atX, m.atZ) - y) / t + (SPIT_GRAVITY * t) / 2;
      o.gravity = SPIT_GRAVITY;
      this.fx.spawn('inkdrop', x, y, z, o, FX_NORMAL);
    }
  }

  /** The wet ink where it landed: as wide as it hurts, for as long. */
  private pool(m: Strike): void {
    const y = this.ground.surface(m.atX, m.atZ);
    const o = this.opts;
    reset(o);
    o.size = m.reach;
    o.life = POOL_S;
    o.color = FX_COLORS.INK;
    o.ground = true;
    // It says where not to stand: never dropped for a crowd's decoration.
    this.fx.spawn('inkpool', m.atX, y + LIFT, m.atZ, o, FX_RESERVED);
    for (let i = 0; i < 7; i++) {
      const a = (i / 7) * Math.PI * 2;
      reset(o);
      o.size = 0.12;
      o.life = 0.45;
      o.color = FX_COLORS.INK;
      o.vx = Math.cos(a) * 2.6;
      o.vy = 2.6 + Math.random();
      o.vz = Math.sin(a) * 2.6;
      o.gravity = 12;
      this.fx.spawn('inkdrop', m.atX, y + 0.2, m.atZ, o, FX_DECOR);
    }
  }

  /** The Cloak's seal burns on where it burst: as wide as it hurts, for as long. */
  private stain(m: Strike): void {
    const o = this.opts;
    reset(o);
    o.size = m.reach;
    o.life = STAIN_S / BURN_SHARE;
    o.color = FX_COLORS.RED;
    o.ground = true;
    this.fx.spawn('inkburn', m.atX, this.ground.surface(m.atX, m.atZ) + LIFT, m.atZ, o, FX_RESERVED);
  }

  /** Round a slam. */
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

  private puff(x: number, y: number, z: number, vx: number, vz: number, r: number, color: Vec3 = PAPER_DUST): void {
    const o = this.opts;
    reset(o);
    o.color = color;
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
