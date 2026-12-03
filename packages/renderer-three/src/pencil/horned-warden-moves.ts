// The Ink-Horned Warden's moves as they are drawn (docs/content/skill-effects.md §4.7; in the content it is the boss
// `overdrawn_colossus`): the clips of its meshes (baked/clips.ts MOVE_POSES) and its marks (horned-warden-fx.ts). The wire
// says when a special begins and when a charge ended winded; a blow, a phase and its end are read from the figure and
// its health, so nothing here knows more than the player sees. It only draws. Every record is made in the constructor.
import { MOVE_POSES, WILD_IDLE } from './baked/clips';
import { HORN_BURNS } from './baked/horned-warden';
import { BURN_SHARE } from './horned-warden-fx';
import {
  ACTION_SPECIAL,
  GRACE,
  GRAPHITE,
  pose,
  reset,
  SPECIAL_CHARGE,
  SPECIAL_SLAM,
  STOPPED,
  STOP_S,
} from './move-util';
import { FX_COLORS, FX_DECOR, FX_NORMAL, FX_RESERVED, type FxOpts, type Particle, type PencilFx } from './pencil-fx';
import { WARN_QUIET, WARN_RUN } from './pencil-telegraphs';
import type { PencilEntity } from './pencil-types';

export const isHornedWarden = (e: PencilEntity): boolean => e.archetype === 'colossus';

const REST = 0;
const WIND_SLAM = 1;
const SPENT = 2;
const WIND_RUN = 3;
const RUN = 4;
const WINDED = 5;
const CALL = 6;
const STOMP = 7;

/** Its row in content/monsters/p23_bosses.json: the recovery of a slam, the pause after a charge, the phases. */
const SPENT_S = 1.2;
const WINDED_S = 1.3;
const CALL_AT = 0.55;
const BURN_AT = 0.25;
const BURN_R = 5;
const BURN_S = 6;
const ENRAGE_S = 50;
/** How far its blow reaches past its place (range + radius + 0.4), and the lengths of the clips that tell of a phase. */
const BLOW_R = 4.7;
const CALL_S = 1.4;
const STOMP_S = 0.8;
const DEATH_S = 0.8;
/** Metres of a run in a turn of its clip, between two stretches of skid, and between two kicks of dust. */
const RUSH_M = 4;
const TRACK_M = 1.4;
const DUST_M = 1.1;
const LIFT = 0.08;

const ACTION_ATTACK = 1;
const ACTION_DEATH = 5;

interface Boss {
  /** The slot it is in, or -1. */
  slot: number;
  stage: number;
  t: number;
  wind: number;
  reach: number;
  length: number;
  atX: number;
  atZ: number;
  slow: number;
  winded: boolean;
  rush: number;
  track: number;
  dust: number;
  x: number;
  z: number;
  /** The blow's progress and the health last frame (-1: not seen yet), seconds since the last phase, and since its end. */
  blow: number;
  hp: number;
  burn: number;
  dead: number;
  /** It stands in its wild idle. */
  wild: boolean;
  /** The charge's scored lane and the pool's mark of whose they are. */
  lane: Particle | null;
  laneSeed: number;
}

/** Bosses in view at once: one, or one a raid side by side. Another is drawn without its moves. */
const BOSSES = 4;

export class HornedWardenMoves {
  /** The burning ink ring lies at (x, z) for so many seconds: its sound. */
  onInkBurn: ((x: number, z: number, seconds: number) => void) | null = null;

  private readonly all: Boss[] = [];
  private readonly opts: FxOpts = {};

  constructor(private readonly fx: PencilFx) {
    for (let i = 0; i < BOSSES; i++) {
      this.all.push({
        slot: -1,
        stage: REST,
        t: 0,
        wind: 1,
        reach: 1,
        length: 1,
        atX: 0,
        atZ: 0,
        slow: 0,
        winded: false,
        rush: 0,
        track: 0,
        dust: 0,
        x: 0,
        z: 0,
        blow: 0,
        hp: -1,
        burn: -1,
        dead: -1,
        wild: false,
        lane: null,
        laneSeed: 0,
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
    const run = kind === SPECIAL_CHARGE;
    if (!run && kind !== SPECIAL_SLAM) return;
    const m = this.of(slot);
    if (!m) return;
    this.dropLane(m);
    this.fx.warns.ends(slot, run ? WARN_RUN : WARN_QUIET);
    m.stage = run ? WIND_RUN : WIND_SLAM;
    m.t = 0;
    m.wind = Math.max(0.1, seconds);
    m.reach = reach;
    m.length = length;
    m.atX = x;
    m.atZ = z;
    m.slow = 0;
    m.winded = false;
    m.rush = 0;
    m.track = 0;
    m.dust = 0;
    m.x = e.x;
    m.z = e.z;
    if (run) this.scored(m, e);
  }

  /** A charge ended winded (a Miss event). */
  winded(slot: number): void {
    const m = this.find(slot);
    if (!m) return;
    m.winded = true;
    if (m.stage !== RUN && m.stage !== WIND_RUN) this.enter(m, WINDED);
  }

  forget(slot: number): void {
    const m = this.find(slot);
    if (!m) return;
    this.dropLane(m);
    m.slot = -1;
  }

  /** Seconds since the end of the boss in `slot` began, or -1: its body outlasts the sim's (strike-moves.ts `linger`). */
  deadFor(slot: number): number {
    const m = this.find(slot);
    return m && m.dead < DEATH_S ? m.dead : -1;
  }

  /** The boss this frame, placed and with the wire's action and its health (0 to 1). */
  frame(slot: number, e: PencilEntity, dt: number, hp: number): void {
    const m = this.of(slot);
    if (!m) return;
    const dx = e.x - m.x;
    const dz = e.z - m.z;
    const moved = Math.sqrt(dx * dx + dz * dz);
    m.x = e.x;
    m.z = e.z;
    m.t += dt;
    if (e.dead) {
      this.dying(m, e, dt);
      return;
    }
    m.dead = -1;
    this.phases(m, e, dt, hp);
    if (hp <= CALL_AT) e.extra |= HORN_BURNS;
    // A blow, as its claw passes the middle of the swing.
    const blow = e.action === ACTION_ATTACK ? e.actionT : 0;
    if (m.blow > 0 && m.blow < 0.5 && blow >= 0.5) this.rake(e);
    m.blow = blow;
    const acting = e.action === ACTION_SPECIAL;
    switch (m.stage) {
      case WIND_SLAM:
        if (m.t > GRACE && !acting && m.t < m.wind * 0.9) {
          m.stage = REST;
          this.fx.warns.cancel(slot);
        } else if (m.t >= m.wind) {
          this.slam(m, e);
          this.enter(m, SPENT);
          pose(e, MOVE_POSES.slam, 0.5);
        } else pose(e, MOVE_POSES.slam, (0.5 * m.t) / m.wind);
        break;
      case SPENT:
        if (m.t >= SPENT_S || e.action === ACTION_ATTACK) m.stage = REST;
        else pose(e, MOVE_POSES.slam, 0.5 + (0.5 * m.t) / SPENT_S);
        break;
      case WIND_RUN:
        this.brace(slot, m, e, acting, moved, dt);
        break;
      case RUN:
        this.run(slot, m, e, acting, moved, dt);
        break;
      case WINDED:
        if (m.t >= WINDED_S || e.action !== 0 || (m.t > GRACE && moved > 1.2 * dt)) m.stage = REST;
        else pose(e, MOVE_POSES.winded, m.t / WINDED_S);
        break;
      case CALL:
        if (m.t >= CALL_S || e.action !== 0) m.stage = REST;
        else pose(e, MOVE_POSES.rip, m.t / CALL_S);
        break;
      case STOMP:
        if (m.t >= STOMP_S || e.action !== 0) m.stage = REST;
        else pose(e, MOVE_POSES.stomp, m.t / STOMP_S);
        break;
      default:
    }
    // In its enrage it stands wild: the idle changes under a move or a walk that covers it, so that nothing jumps.
    const covered = e.move >= 1 || (e.action !== 0 && e.actionT > 0.2 && e.actionT < 0.8);
    if (covered) m.wild = m.burn >= ENRAGE_S;
    if (m.wild) e.extra |= WILD_IDLE;
  }

  private find(slot: number): Boss | null {
    for (let i = 0; i < BOSSES; i++) {
      const m = this.all[i] as Boss;
      if (m.slot === slot) return m;
    }
    return null;
  }

  private of(slot: number): Boss | null {
    const had = this.find(slot);
    if (had) return had;
    const m = this.find(-1);
    if (m) {
      m.slot = slot;
      m.stage = REST;
      m.t = 0;
      m.blow = 0;
      m.hp = -1;
      m.burn = -1;
      m.dead = -1;
      m.wild = false;
      m.lane = null;
    }
    return m;
  }

  private enter(m: Boss, stage: number): void {
    m.stage = stage;
    m.t = 0;
    m.winded = false;
  }

  private phases(m: Boss, e: PencilEntity, dt: number, hp: number): void {
    const was = m.hp;
    m.hp = hp;
    // Healed up again (it went home): its phases begin anew.
    if (hp > BURN_AT) m.burn = -1;
    // A boss first seen in a phase entered it earlier.
    if (was < 0) return;
    if (was > BURN_AT && hp <= BURN_AT) {
      m.burn = 0;
      this.inkBurn(e);
      if (m.stage === REST) this.enter(m, STOMP);
    } else if (was > CALL_AT && hp <= CALL_AT) {
      this.tears(e);
      if (m.stage === REST) this.enter(m, CALL);
    }
    if (m.burn < 0) return;
    const before = m.burn;
    m.burn += dt;
    // The wire does not tell of it: counted from the phase, as the sim does.
    if (before < ENRAGE_S && m.burn >= ENRAGE_S) this.enrage(e);
  }

  private brace(slot: number, m: Boss, e: PencilEntity, acting: boolean, moved: number, dt: number): void {
    if (m.t > GRACE && !acting && moved < STOPPED * dt) {
      this.dropLane(m);
      this.fx.warns.cancel(slot);
      if (m.winded) this.enter(m, WINDED);
      else m.stage = REST;
      return;
    }
    if (m.t >= m.wind * 0.9 && moved > STOPPED * 1.6 * dt) {
      this.dropLane(m);
      m.stage = RUN;
      m.slow = 0;
      this.run(slot, m, e, acting, moved, dt);
      return;
    }
    this.layLane(m, e);
    pose(e, MOVE_POSES.brace, Math.min(0.94, m.t / m.wind));
    // Its claw scrapes.
    m.dust += dt;
    if (m.dust > 0.2) {
      m.dust = 0;
      const sx = Math.sin(e.yaw);
      const sz = -Math.cos(e.yaw);
      this.puff(e.x + sx * 1.2, e.y, e.z + sz * 1.2, sx * 1.6, sz * 1.6, 0.35);
    }
  }

  private run(slot: number, m: Boss, e: PencilEntity, acting: boolean, moved: number, dt: number): void {
    const dirX = -Math.sin(e.yaw);
    const dirZ = Math.cos(e.yaw);
    m.slow = moved < STOPPED * dt ? m.slow + dt : 0;
    if (m.slow > STOP_S || (!acting && moved < STOPPED * dt)) {
      this.fx.warns.cancel(slot);
      // The smudge of its stop, across its way.
      const o = this.opts;
      reset(o);
      o.size = 0.5;
      o.aspect = 3.4;
      o.life = 2.6;
      o.color = e.colors[2];
      o.alpha = 0.8;
      o.ground = true;
      o.rot = Math.atan2(dirZ, -dirX);
      this.fx.spawn('scratch', e.x + dirX * 1.6, e.y + LIFT, e.z + dirZ * 1.6, o, FX_NORMAL);
      for (let i = -2; i <= 2; i++) {
        const out = i * 0.6;
        this.puff(e.x + dirX * 1.7 - dirZ * out, e.y, e.z + dirZ * 1.7 + dirX * out, dirX * 2, dirZ * 2, 0.4);
      }
      // It stands winded where it hit nobody.
      if (m.winded) this.enter(m, WINDED);
      else m.stage = REST;
      return;
    }
    m.rush += moved / RUSH_M;
    pose(e, MOVE_POSES.rush, m.rush % 1);
    const rot = Math.atan2(dirX, dirZ);
    if ((m.track += moved) >= TRACK_M) {
      m.track %= TRACK_M;
      const o = this.opts;
      reset(o);
      o.ground = true;
      o.rot = rot;
      o.color = GRAPHITE;
      o.size = 0.45;
      o.aspect = (TRACK_M * 0.62) / o.size;
      o.life = 2.6;
      for (let side = -0.75; side < 1; side += 1.5) {
        this.fx.spawn('scratch', e.x - dirX - dirZ * side, e.y + LIFT, e.z - dirZ + dirX * side, o, FX_NORMAL);
      }
      // Speed lines at its sides, one of them in sanguine.
      o.size = 0.5;
      o.aspect = 4;
      o.life = 0.35;
      for (let i = 0; i < 2; i++) {
        const side = (i === 0 ? -1 : 1) * (1.5 + Math.random() * 0.5);
        o.color = i === 0 ? FX_COLORS.CHAR : e.colors[2];
        this.fx.spawn('streak', e.x - dirX * 2 - dirZ * side, e.y + LIFT, e.z - dirZ * 2 + dirX * side, o, FX_DECOR);
      }
    }
    if ((m.dust += moved) >= DUST_M) {
      m.dust %= DUST_M;
      const side = Math.random() - 0.5;
      this.puff(e.x - dirX * 1.4 - dirZ * side, e.y, e.z - dirZ * 1.4 + dirX * side, -dirX * 2, -dirZ * 2, 0.42);
    }
  }

  /** Its end on a clock of its own: the wire's action stands still. Then the line it was drawn with, which fades. */
  private dying(m: Boss, e: PencilEntity, dt: number): void {
    if (m.dead < 0) {
      m.dead = 0;
      m.stage = REST;
      this.dropLane(m);
      this.fx.warns.cancel(m.slot);
      const o = this.opts;
      reset(o);
      o.size = 3;
      o.aspect = 1.1;
      o.life = 4;
      o.color = e.colors[2];
      o.ground = true;
      o.rot = Math.atan2(-Math.sin(e.yaw), Math.cos(e.yaw));
      this.fx.spawn('ghostline', e.x, e.y + LIFT, e.z, o, FX_NORMAL);
    }
    m.dead += dt;
    pose(e, ACTION_DEATH, Math.min(1, m.dead / DEATH_S));
  }

  private rake(e: PencilEntity): void {
    const o = this.opts;
    reset(o);
    o.size = BLOW_R;
    o.life = 1.5;
    o.color = e.colors[2];
    o.ground = true;
    o.rot = Math.atan2(-Math.sin(e.yaw), Math.cos(e.yaw));
    this.fx.spawn('rake', e.x, e.y + LIFT, e.z, o, FX_NORMAL);
  }

  private slam(m: Boss, e: PencilEntity): void {
    const o = this.opts;
    reset(o);
    o.size = m.reach;
    o.life = 3;
    o.color = e.colors[2];
    o.ground = true;
    o.rot = Math.atan2(-Math.sin(e.yaw), Math.cos(e.yaw));
    this.fx.spawn('wingring', m.atX, e.y + LIFT, m.atZ, o, FX_NORMAL);
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * Math.PI * 2;
      const cx = Math.cos(a);
      const cz = Math.sin(a);
      this.puff(m.atX + cx * 1.8, e.y, m.atZ + cz * 1.8, cx * 3, cz * 3, 0.4);
    }
  }

  private inkBurn(e: PencilEntity): void {
    const o = this.opts;
    reset(o);
    o.size = BURN_R;
    o.life = BURN_S / BURN_SHARE;
    o.color = e.colors[2];
    o.ground = true;
    // It says where not to stand: never dropped for a crowd's decoration.
    this.fx.spawn('inkburn', e.x, e.y + LIFT, e.z, o, FX_RESERVED);
    this.onInkBurn?.(e.x, e.z, BURN_S);
  }

  /** The page tears around it as it calls and its helpers step out. */
  private tears(e: PencilEntity): void {
    const o = this.opts;
    for (let i = 0; i < 3; i++) {
      const a = e.yaw + 0.6 + i * 2.1;
      reset(o);
      o.size = 0.6;
      o.aspect = 3.6;
      o.life = 2.5;
      o.color = FX_COLORS.CHAR;
      o.ground = true;
      o.rot = a;
      this.fx.spawn('crack', e.x + Math.sin(a) * 3.4, e.y + LIFT, e.z + Math.cos(a) * 3.4, o, FX_NORMAL);
    }
  }

  private enrage(e: PencilEntity): void {
    const o = this.opts;
    reset(o);
    o.size = 2.6;
    o.life = 1.2;
    o.color = e.colors[2];
    o.ground = true;
    o.follow = e;
    o.dy = LIFT;
    this.fx.spawn('ring', e.x, e.y + LIFT, e.z, o, FX_NORMAL);
    o.ground = false;
    o.size = 1.1;
    o.life = 1.8;
    o.color = FX_COLORS.CHAR;
    o.dy = 2.4 * e.scale;
    this.fx.spawn('scrawl', e.x, e.y + o.dy, e.z, o, FX_NORMAL);
    o.follow = null;
  }

  private scored(m: Boss, e: PencilEntity): void {
    const o = this.opts;
    reset(o);
    o.size = m.reach;
    o.aspect = m.length / 2 / m.reach;
    o.life = m.wind + GRACE;
    o.color = e.colors[2];
    o.ground = true;
    m.lane = this.fx.spawn('hornlane', e.x, e.y + LIFT, e.z, o, FX_RESERVED);
    m.laneSeed = m.lane?.seed ?? 0;
    this.layLane(m, e);
  }

  /** The lane turns with it, as its telegraph does (pencil-telegraphs.ts `aim`). */
  private layLane(m: Boss, e: PencilEntity): void {
    const p = m.lane;
    // The pool may have given the particle to somebody else.
    if (!p || p.seed !== m.laneSeed) return;
    const dirX = -Math.sin(e.yaw);
    const dirZ = Math.cos(e.yaw);
    p.rot = Math.atan2(dirX, dirZ);
    p.x = m.atX + (dirX * m.length) / 2;
    p.z = m.atZ + (dirZ * m.length) / 2;
  }

  private dropLane(m: Boss): void {
    if (m.lane && m.lane.seed === m.laneSeed) m.lane.life = 1;
    m.lane = null;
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
