// The Lead-Lash's marks (docs/content/skill-effects.md §4.12). The host and what the branches share: tamer-kit.ts. The
// cords are drawn already (tether-lines.ts); here is what a player reads off them: the knot at the far end and at a full
// hand, an enemy's barbs, the creak near the break, when a lead can be reeled in, who was set on whom, and what the
// whip, the reel and The Whole String draw along or round them. The eyes and the stroke come from the sim's `PackSign`
// event, the lines from event 51. What the client is not told it keeps itself: how long a turned foe rests.
// All records are made once: a frame or an event allocates nothing.
import { content, story } from '@repo/contract';
import {
  FX_COLORS,
  FX_NORMAL,
  FX_RESERVED,
  LASH_PEWTER,
  LASH_RUST,
  LINE_FOE,
  LINE_OWN,
  STYLE_LASH,
  TAMER_FOE,
  type PencilEntity,
  type SkillCastFx,
  type Vec3,
} from '@repo/renderer-three/pencil';

import { AVATARS, NO_WIRE, SIGN_TURN, type TamerBranch, type TamerKit } from './tamer-kit';
import { MAX_TETHERS, TETHER_LAID, TETHER_SNAPPED, type TetherRow } from '../../tethers';

const { RED, DUST } = FX_COLORS;

const SET_THEM_ON = content.SKILL_KEYS.indexOf('set_them_on');
/** Seconds a turned foe rests, when the skill's row does not say. */
const REST_S = story.SKILLS[SET_THEM_ON]?.params['setOnEvery'] ?? 10;
/** Seconds a leap is in the air when the skill's row has no `air` (the sim's own default). */
const LEAP_AIR_S = 0.5;
/** Another's cast farther than this is not drawn (skill-effects.md §6.3). */
const FAR_GONE = 50;

/** The cord's shape as tether-lines.ts draws it: the share of the break it is taut from, and the most it hangs. */
const TAUT_AT = 0.66;
const SAG = 0.9;
/** A lead past this share of its break creaks, and the seconds between two creaks near it and at it. */
const CREAK_AT = 0.75;
const CREAK_SLOW = 0.95;
const CREAK_FAST = 0.5;
/** A held foe farther than this is worth reeling in, metres. */
const REEL_FAR = 3.5;
/** `ready` not asked for Reel In within these seconds: it is not on the bar. */
const ASKED_S = 0.5;
/** Seconds between two of the soft ticks that say a lead can be reeled in. */
const TICK_EVERY = 2;

/** A knot's half size: the player's own, another's, an enemy's, the barbs in the middle of an enemy's lead. */
const KNOT_OWN = 0.36;
const KNOT_OTHER = 0.25;
const KNOT_FOE = 0.42;
const KNOT_MID = 0.24;
/** Seconds a loop takes to close on its foe, and its half size open, in the foe's bulk. */
const CLOSE_S = 0.38;
/** The share of a loop's wide start while another of the same holder's closes too. */
const MANY_OPEN = 0.5;
const OPEN_SIZE = 1.15;
/** A hand knot's half size, the player's own and another's. */
const HAND_OWN = 0.34;
const HAND_OTHER = 0.24;
/** Chevrons' half width and half length at most, and how far over the cord they ride. */
const CHEV_HALF = 0.34;
const CHEV_LONG = 0.75;
const CHEV_UP = 0.2;
/** The strokes of a leap: half width, the player's own and another's. */
const HURRY_OWN = 0.36;
const HURRY_OTHER = 0.24;
/** Eyes' half width, the player's own, another's and an enemy's, and their height over their width. */
const EYES_OWN = 0.37;
const EYES_OTHER = 0.27;
const EYES_FOE = 0.37;
const EYES_TALL = 0.6;
/** The jagged stroke's half width. */
const JAG_OWN = 0.34;
const JAG_OTHER = 0.23;
const JAG_FOE = 0.32;
/** The fan of The Whole String: its cords, the angle between two, their length and radius, and how long past the cast. */
const CORDS = 5;
const FAN_ANGLE = 0.42;
const FAN_LONG = 3.4;
const FAN_RADIUS = 0.072;
const FAN_PAST = 0.3;
/** The dust arc where a reel lands: its half size and puffs, the player's own and another's. */
const DUST_OWN = 1.6;
const DUST_OTHER = 1.1;
const PUFFS_OWN = 7;
const PUFFS_OTHER = 4;

/** Records at once. */
const CLOSINGS = 24;
const TURNS = 32;
const RINGS = 8;
const REELS = 8;
const FANS = 4;

/** A loop closing on a foe. */
interface Closing {
  holder: number;
  other: number;
  from: number;
}

/** A foe set on its neighbours, and on whom (-1 none). */
interface Turn {
  used: boolean;
  actor: number;
  foe: number;
  gen: number;
  quarry: number;
  quarryGen: number;
  until: number;
}

/** A whipcrack waiting for its release: round the held foe (-1: a swing without a lead). */
interface Ring {
  used: boolean;
  actor: number;
  foe: number;
  gen: number;
  at: number;
  r: number;
  reach: number;
  x: number;
  z: number;
  rot: number;
}

/** A leap along a lead, until it lands at (x, z). */
interface Reel {
  used: boolean;
  actor: number;
  foe: number;
  gen: number;
  land: number;
  x: number;
  z: number;
  rot: number;
}

/** The five cords of The Whole String thrown from the hand. */
interface Fan {
  used: boolean;
  actor: number;
  from: number;
  release: number;
  until: number;
  cracked: boolean;
  yaw: number;
}

export class LeadLash implements TamerBranch {
  private readonly row: TetherRow = { holder: 0, other: 0, ally: false, breakAt: 0 };
  private readonly closings: Closing[] = [];
  private closingNext = 0;
  private readonly turns: Turn[] = [];
  private readonly rings: Ring[] = [];
  private readonly reels: Reel[] = [];
  private readonly fans: Fan[] = [];
  /** By wire slot: until when a foe rests from being set on, and the generation that was. */
  private readonly restTo: Float64Array;
  private readonly restGen: Int32Array;
  /** By avatar, this frame: the foes it holds, and the sum of where its cords leave it. */
  private readonly held = new Uint8Array(AVATARS);
  private readonly handX = new Float32Array(AVATARS);
  private readonly handY = new Float32Array(AVATARS);
  private readonly handZ = new Float32Array(AVATARS);
  /** When `ready` was last asked for Reel In, and whether it cooled then. */
  private reelAsked = -1e9;
  private reelCooling = true;
  private reelable = false;
  private tickAt = 0;
  private creakAt = 0;
  /** Until when a cut lead of the player's own is the player's own doing (a new cast), not a snap. */
  private recastTo = 0;
  private snapAt = 0;
  private readonly doubleAt = new Float64Array(2);
  private readonly landAt = new Float64Array(2);
  /** A point pulled toward the camera. */
  private readonly p = new Float64Array(3);

  constructor(private readonly kit: TamerKit) {
    const n = kit.host.slots.length;
    this.restTo = new Float64Array(n);
    this.restGen = new Int32Array(n);
    for (let i = 0; i < CLOSINGS; i++) this.closings.push({ holder: -1, other: -1, from: -1e9 });
    for (let i = 0; i < TURNS; i++) {
      this.turns.push({ used: false, actor: 0, foe: 0, gen: 0, quarry: -1, quarryGen: 0, until: 0 });
    }
    for (let i = 0; i < RINGS; i++) {
      this.rings.push({ used: false, actor: 0, foe: -1, gen: 0, at: 0, r: 1, reach: 1, x: 0, z: 0, rot: 0 });
    }
    for (let i = 0; i < REELS; i++) {
      this.reels.push({ used: false, actor: 0, foe: -1, gen: 0, land: 0, x: 0, z: 0, rot: 0 });
    }
    for (let i = 0; i < FANS; i++) {
      this.fans.push({ used: false, actor: 0, from: 0, release: 0, until: 0, cracked: false, yaw: 0 });
    }
  }

  reset(): void {
    for (let i = 0; i < CLOSINGS; i++) (this.closings[i] as Closing).from = -1e9;
    for (let i = 0; i < TURNS; i++) (this.turns[i] as Turn).used = false;
    for (let i = 0; i < RINGS; i++) (this.rings[i] as Ring).used = false;
    for (let i = 0; i < REELS; i++) (this.reels[i] as Reel).used = false;
    for (let i = 0; i < FANS; i++) (this.fans[i] as Fan).used = false;
    this.restTo.fill(0);
    this.reelAsked = -1e9;
    this.reelCooling = true;
    this.reelable = false;
    this.tickAt = 0;
    this.creakAt = 0;
    this.recastTo = 0;
    this.snapAt = 0;
    this.doubleAt.fill(0);
    this.landAt.fill(0);
  }

  cast(c: SkillCastFx, skill: number, key: string): void {
    const kit = this.kit;
    const near = c.own || c.party || c.dist <= FAR_GONE;
    if (key === 'the_lead') {
      if (c.own) this.recastTo = kit.now + c.delay + 0.5;
    } else if (key === 'set_them_on') {
      // A lone boss takes a blow in place of a turn and no sign comes: the foe the cast means rests from now.
      if (c.own) this.rest(this.heldBy(c));
    } else if (key === 'whipcrack') {
      if (near) this.whipcrack(c, skill);
    } else if (key === 'reel_in') {
      if (c.own) this.reelCooling = true;
      if (near) this.reel(c, skill);
    } else if (key === 'the_string') {
      if (c.own) this.recastTo = kit.now + c.delay + 0.5;
      if (near) this.fan(c);
    }
  }

  sign(kind: number, actor: number, other: number, _x: number, _z: number, seconds: number, rest: number): void {
    if (kind !== SIGN_TURN) return;
    const kit = this.kit;
    kit.seen(actor, STYLE_LASH);
    if (other === NO_WIRE || other >= this.restTo.length) return;
    this.rest(other);
    // The foe's last turn gives way, else a free record, else the one that ends first.
    let t = this.turns[0] as Turn;
    let low = Infinity;
    for (let i = 0; i < TURNS; i++) {
      const q = this.turns[i] as Turn;
      if (q.used && q.foe === other) {
        t = q;
        break;
      }
      const left = q.used ? q.until : -1;
      if (left >= low) continue;
      low = left;
      t = q;
    }
    const quarry = rest & 0xffff;
    t.used = true;
    t.actor = actor;
    t.foe = other;
    t.gen = kit.host.gens[other] as number;
    t.quarry = quarry === NO_WIRE ? -1 : quarry;
    t.quarryGen = t.quarry < 0 ? 0 : (kit.host.gens[t.quarry] as number);
    t.until = kit.now + seconds;
  }

  tether(change: number, holder: number, other: number, ally: boolean): void {
    const kit = this.kit;
    if (ally || (other !== kit.ownId && !this.lash(holder))) return;
    if (change === TETHER_LAID) {
      const c = this.closings[this.closingNext] as Closing;
      this.closingNext = (this.closingNext + 1) % CLOSINGS;
      c.holder = holder;
      c.other = other;
      c.from = kit.now;
    } else if (change === TETHER_SNAPPED && holder === kit.ownId && kit.now >= this.recastTo) {
      const hero = kit.figure(holder);
      if (!hero || kit.now < this.snapAt) return;
      this.snapAt = kit.now + 0.3;
      kit.host.cue('lash:snap', hero.x, hero.z, true, 0.8);
    }
  }

  ready(skill: number, key: string, cooling: boolean): boolean {
    if (key === 'reel_in') {
      this.reelAsked = this.kit.now;
      this.reelCooling = cooling;
      return !cooling && this.holds(false);
    }
    if (key === 'set_them_on') {
      if (cooling || this.kit.resource < (story.SKILLS[skill]?.params['cost'] ?? 0)) return false;
      return this.holds(true);
    }
    return false;
  }

  draw(hero: PencilEntity, time: number): void {
    this.drawLeads(hero);
    this.drawFans(time);
    this.drawTurns(time);
    this.drawRings(time);
    this.drawReels(time);
  }

  /** Whether a line of `holder` that holds a foe is a lead; the player's own always is, borrowed skills included. */
  private lash(holder: number): boolean {
    return holder === this.kit.ownId || this.kit.styleOf(holder) === STYLE_LASH;
  }

  /** The player's hero holds a foe worth Set Them On (`turn`: a monster that rests no more) or Reel In (one far off). */
  private holds(turn: boolean): boolean {
    const kit = this.kit;
    const hero = kit.figure(kit.ownId);
    if (!hero) return false;
    const row = this.row;
    for (let i = 0; i < MAX_TETHERS; i++) {
      if (!kit.host.tethers.read(i, row) || row.ally || row.holder !== kit.ownId) continue;
      const e = kit.figure(row.other);
      if (!e) continue;
      if (turn) {
        if (e.kind === 'monster' && !this.resting(row.other)) return true;
      } else if ((e.x - hero.x) * (e.x - hero.x) + (e.z - hero.z) * (e.z - hero.z) > REEL_FAR * REEL_FAR) {
        return true;
      }
    }
    return false;
  }

  private rest(foe: number): void {
    if (foe < 0 || foe >= this.restTo.length) return;
    this.restTo[foe] = this.kit.now + REST_S;
    this.restGen[foe] = this.kit.host.gens[foe] as number;
  }

  private resting(foe: number): boolean {
    return this.restGen[foe] === this.kit.host.gens[foe] && this.kit.now < (this.restTo[foe] as number);
  }

  /** The held foe a cast means, as the sim picks it: the one aimed at, else the nearest to the aim; -1 for none. */
  private heldBy(c: SkillCastFx): number {
    const kit = this.kit;
    const row = this.row;
    let best = -1;
    let near = Infinity;
    for (let i = 0; i < MAX_TETHERS; i++) {
      if (!kit.host.tethers.read(i, row) || row.ally || row.holder !== c.actor) continue;
      const e = kit.figure(row.other);
      if (!e) continue;
      if (e === c.target) return row.other;
      const d = (e.x - c.ax) * (e.x - c.ax) + (e.z - c.az) * (e.z - c.az);
      if (d < near) {
        near = d;
        best = row.other;
      }
    }
    return best;
  }

  private whipcrack(c: SkillCastFx, skill: number): void {
    const kit = this.kit;
    let r = this.rings[0] as Ring;
    for (let i = 0; i < RINGS; i++) {
      const q = this.rings[i] as Ring;
      if (!q.used) {
        r = q;
        break;
      }
      if (q.at < r.at) r = q;
    }
    const params = story.SKILLS[skill]?.params;
    const foe = this.heldBy(c);
    const e = kit.figure(foe);
    r.used = true;
    r.actor = c.actor;
    r.foe = e ? foe : -1;
    r.gen = e ? (kit.host.gens[foe] as number) : 0;
    r.at = kit.now + c.delay;
    r.r = params?.['radius'] ?? c.radius;
    r.reach = params?.['reach'] ?? r.r;
    r.x = e ? e.x : c.x;
    r.z = e ? e.z : c.z;
    r.rot = Math.atan2(c.ax - c.x, c.az - c.z);
  }

  private reel(c: SkillCastFx, skill: number): void {
    const kit = this.kit;
    let r = this.reels[0] as Reel;
    for (let i = 0; i < REELS; i++) {
      const q = this.reels[i] as Reel;
      if (!q.used || q.actor === c.actor) {
        r = q;
        break;
      }
      if (q.land < r.land) r = q;
    }
    const foe = this.heldBy(c);
    r.used = true;
    r.actor = c.actor;
    r.foe = foe;
    r.gen = foe < 0 ? 0 : (kit.host.gens[foe] as number);
    r.land = kit.now + c.delay + (story.SKILLS[skill]?.params['air'] ?? LEAP_AIR_S);
    r.x = c.ax;
    r.z = c.az;
    r.rot = Math.atan2(c.ax - c.x, c.az - c.z);
  }

  private fan(c: SkillCastFx): void {
    const kit = this.kit;
    let f = this.fans[0] as Fan;
    for (let i = 0; i < FANS; i++) {
      const q = this.fans[i] as Fan;
      if (!q.used || q.actor === c.actor) {
        f = q;
        break;
      }
      if (q.until < f.until) f = q;
    }
    f.used = true;
    f.actor = c.actor;
    f.from = kit.now;
    f.release = kit.now + c.delay;
    f.until = f.release + FAN_PAST;
    f.cracked = false;
    const dx = c.ax - c.x;
    const dz = c.az - c.z;
    f.yaw = dx * dx + dz * dz > 0.04 ? Math.atan2(dx, dz) : (c.caster?.yaw ?? 0);
  }

  /** Writes (x, y, z) pulled `by` metres toward the camera into `p`: a mark on a body is not lost inside it. */
  private pulled(x: number, y: number, z: number, by: number): void {
    const cam = this.kit.host.view.camera.pos;
    const dx = (cam[0] as number) - x;
    const dy = (cam[1] as number) - y;
    const dz = (cam[2] as number) - z;
    const k = by / Math.max(1, Math.sqrt(dx * dx + dy * dy + dz * dz));
    this.p[0] = x + dx * k;
    this.p[1] = y + dy * k;
    this.p[2] = z + dz * k;
  }

  /** The knot of one avatar's hand or at a lead's end, put at `p`. */
  private knot(size: number, color: Vec3, alpha: number, seed: number, code: number): void {
    const p = this.p;
    this.kit.host.view.fx.put(
      'leadknot',
      p[0] as number,
      p[1] as number,
      p[2] as number,
      size,
      0,
      1,
      color,
      alpha,
      false,
      seed,
      code,
    );
  }

  /** An axis quad from (ax, ay, az) to (bx, by, bz), its +y toward the second point. */
  private span(
    type: 'lash' | 'lashchev' | 'lashjag',
    ax: number,
    ay: number,
    az: number,
    bx: number,
    by: number,
    bz: number,
    half: number,
    over: number,
    color: Vec3,
    alpha: number,
    seed: number,
    data: number,
  ): void {
    const dx = bx - ax;
    const dy = by - ay;
    const dz = bz - az;
    const flat = Math.sqrt(dx * dx + dz * dz);
    const long = Math.sqrt(flat * flat + dy * dy);
    this.kit.host.view.fx.along(
      type,
      (ax + bx) * 0.5,
      (ay + by) * 0.5,
      (az + bz) * 0.5,
      half,
      (long * 0.5 + over) / half,
      Math.atan2(dx, dz),
      Math.atan2(dy, flat),
      color,
      alpha,
      seed,
      data,
    );
  }

  /** How far into its break a loop of `holder` on `other` still stands open: 1 just laid, 0 closed. */
  private opening(holder: number, other: number): number {
    for (let i = 0; i < CLOSINGS; i++) {
      const c = this.closings[i] as Closing;
      if (c.holder !== holder || c.other !== other) continue;
      const run = (this.kit.now - c.from) / CLOSE_S;
      if (run >= 0 && run < 1) return (1 - run) * (1 - run);
    }
    return 0;
  }

  /** Loops of `holder` closing right now. */
  private closingOf(holder: number): number {
    let n = 0;
    for (let i = 0; i < CLOSINGS; i++) {
      const c = this.closings[i] as Closing;
      if (c.holder === holder && this.kit.now >= c.from && this.kit.now - c.from < CLOSE_S) n++;
    }
    return n;
  }

  /** What stands on the leads that hold: knots, barbs, the chevrons of a reel, the hand knot, and the creak. */
  private drawLeads(hero: PencilEntity): void {
    const kit = this.kit;
    const row = this.row;
    const now = kit.now;
    const reel = now - this.reelAsked < ASKED_S && !this.reelCooling;
    let far = false;
    let strain = 0;
    let strainX = 0;
    let strainZ = 0;
    this.held.fill(0);
    this.handX.fill(0);
    this.handY.fill(0);
    this.handZ.fill(0);
    for (let i = 0; i < MAX_TETHERS; i++) {
      if (!kit.host.tethers.read(i, row) || row.ally) continue;
      // A line on the player's own hero is shown whether or not its holder was seen to cast.
      const onUs = row.other === kit.ownId && row.holder !== kit.ownId;
      if (!onUs && !this.lash(row.holder)) continue;
      const from = kit.figure(row.holder);
      const to = kit.figure(row.other);
      if (!from || !to) continue;
      const whose = onUs ? LINE_FOE : kit.whose(row.holder);
      const mine = whose === LINE_OWN;
      const dx = to.x - from.x;
      const dz = to.z - from.z;
      const away = Math.sqrt(dx * dx + dz * dz);
      // The cord's ends, as tether-lines.ts reaches them.
      const a = away > 1e-3 ? Math.min(from.radius * from.scale * 0.6, away * 0.25) / away : 0;
      const b = away > 1e-3 ? Math.min(to.radius * to.scale * 0.7, away * 0.3) / away : 0;
      const ax = from.x + dx * a;
      const ay = from.y + chest(from);
      const az = from.z + dz * a;
      const bx = to.x - dx * b;
      const by = to.y + chest(to);
      const bz = to.z - dz * b;
      const stretch = Math.max(0, away - to.radius * to.scale) / Math.max(0.5, row.breakAt);
      const slack = Math.max(0, 1 - stretch / TAUT_AT);
      const sag = slack > 0 ? Math.pow(slack, 0.75) * Math.min(SAG, 0.32 + 0.22 * away) : 0;
      const seed = (row.holder * 0.618 + row.other * 0.173) % 1;
      const color = mine ? LASH_RUST : whose === LINE_FOE ? TAMER_FOE : LASH_PEWTER;
      const alpha = mine || whose === LINE_FOE ? 1 : 0.65;
      if (row.holder < AVATARS) {
        this.held[row.holder] = (this.held[row.holder] as number) + 1;
        this.handX[row.holder] = (this.handX[row.holder] as number) + ax;
        this.handY[row.holder] = (this.handY[row.holder] as number) + ay;
        this.handZ[row.holder] = (this.handZ[row.holder] as number) + az;
      }
      // The loop comes down wide over the foe and draws tight into the knot at the cord's end.
      const open = this.opening(row.holder, row.other);
      const bulk = to.radius * to.scale;
      const size = mine ? KNOT_OWN : whose === LINE_FOE ? KNOT_FOE : KNOT_OTHER;
      // Several loops closing at once (The Whole String) come down smaller, or they hide the foes they take.
      const crowd = open > 0 && this.closingOf(row.holder) > 1 ? MANY_OPEN : 1;
      const wide = Math.max(size, Math.min(1.4, bulk * 2) * OPEN_SIZE * crowd * (mine ? 1 : 0.75));
      this.pulled(bx + (to.x - bx) * open, by, bz + (to.z - bz) * open, bulk * 0.7 + 0.15);
      this.knot(size + (wide - size) * open, color, alpha, seed, whose + 0.9 * open);
      if (whose === LINE_FOE) {
        // Barbs halfway along, where the cord hangs lowest.
        this.pulled((ax + bx) * 0.5, (ay + by) * 0.5 - sag, (az + bz) * 0.5, 0.12);
        this.knot(KNOT_MID, TAMER_FOE, 1, seed + 0.5, LINE_FOE);
      }
      if (!mine) continue;
      if (stretch > strain) {
        strain = stretch;
        strainX = to.x;
        strainZ = to.z;
      }
      const gap = (to.x - hero.x) * (to.x - hero.x) + (to.z - hero.z) * (to.z - hero.z);
      if (!reel || gap <= REEL_FAR * REEL_FAR) continue;
      far = true;
      // Chevrons by the far end, pointing back along the cord.
      const long = Math.sqrt((bx - ax) * (bx - ax) + (bz - az) * (bz - az)) || 1;
      const half = Math.min(CHEV_LONG, long * 0.3);
      const t1 = 1 - Math.min(0.5, 0.35 / long);
      const t0 = Math.max(0.05, t1 - (2 * half) / long);
      this.span(
        'lashchev',
        ax + (bx - ax) * t1,
        ay + (by - ay) * t1 - sag * 4 * t1 * (1 - t1) + CHEV_UP,
        az + (bz - az) * t1,
        ax + (bx - ax) * t0,
        ay + (by - ay) * t0 - sag * 4 * t0 * (1 - t0) + CHEV_UP,
        az + (bz - az) * t0,
        CHEV_HALF,
        0,
        LASH_RUST,
        1,
        seed,
        0,
      );
    }
    if (far && !this.reelable && now >= this.tickAt) {
      this.tickAt = now + TICK_EVERY;
      kit.host.cue('lash:reelable', hero.x, hero.z, true, 0.5);
    }
    this.reelable = far;
    if (strain > CREAK_AT && now >= this.creakAt) {
      const near = Math.min(1, (strain - CREAK_AT) / (1 - CREAK_AT));
      this.creakAt = now + CREAK_SLOW + (CREAK_FAST - CREAK_SLOW) * near;
      kit.host.cue('lash:creak', strainX, strainZ, true, near);
    }
    for (let a = 0; a < AVATARS; a++) {
      const n = this.held[a] as number;
      if (n < 2) continue;
      const from = kit.figure(a);
      if (!from) continue;
      this.hand(a, from, (this.handX[a] as number) / n, (this.handY[a] as number) / n, (this.handZ[a] as number) / n);
    }
  }

  /** The knot in the hand of avatar `actor`, at (x, y, z). */
  private hand(actor: number, from: PencilEntity, x: number, y: number, z: number): void {
    const whose = this.kit.whose(actor);
    const mine = whose === LINE_OWN;
    this.pulled(x, y, z, from.radius * from.scale + 0.2);
    this.knot(
      mine ? HAND_OWN : HAND_OTHER,
      mine ? LASH_RUST : whose === LINE_FOE ? TAMER_FOE : LASH_PEWTER,
      mine || whose === LINE_FOE ? 1 : 0.7,
      (actor * 0.618) % 1,
      4 + whose,
    );
  }

  /** The five cords thrown fanned from the hand while The Whole String is cast, and their cracks at the release. */
  private drawFans(time: number): void {
    const kit = this.kit;
    for (let i = 0; i < FANS; i++) {
      const f = this.fans[i] as Fan;
      if (!f.used) continue;
      const e = kit.figure(f.actor);
      if (!e || time >= f.until) {
        f.used = false;
        continue;
      }
      const whose = kit.whose(f.actor);
      const mine = whose === LINE_OWN;
      const color = mine ? LASH_RUST : whose === LINE_FOE ? TAMER_FOE : LASH_PEWTER;
      const alpha = (mine || whose === LINE_FOE ? 1 : 0.65) * Math.min(1, (f.until - time) / FAN_PAST);
      const grow = Math.min(1, (time - f.from) / Math.max(0.1, f.release - f.from));
      const long = FAN_LONG * (0.25 + 0.75 * grow * grow) * (mine ? 1 : 0.8);
      const radius = FAN_RADIUS * (mine ? 1 : 0.75);
      const hx = e.x + Math.sin(f.yaw) * e.radius * e.scale;
      const hy = e.y + chest(e);
      const hz = e.z + Math.cos(f.yaw) * e.radius * e.scale;
      const crack = !f.cracked && time >= f.release;
      for (let k = 0; k < CORDS; k++) {
        const yaw = f.yaw + (k - (CORDS - 1) / 2) * FAN_ANGLE;
        const x = hx + Math.sin(yaw) * long;
        const y = hy + 0.5 - 0.28 * Math.abs(k - (CORDS - 1) / 2);
        const z = hz + Math.cos(yaw) * long;
        // The cord's own shape: the quad is three radii wide each way, `data` the metres along it.
        this.span('lash', hx, hy, hz, x, y, z, radius * 3, radius, color, alpha, k * 0.21, long * 0.5);
        if (crack) kit.burst('spikes', x, y, z, mine ? 0.42 : 0.28, 0.22, color, false, alpha, k * 1.3);
      }
      if (crack) f.cracked = true;
      // The hand knot stays by itself once two leads hold.
      if ((this.held[f.actor] ?? 0) < 2) this.hand(f.actor, e, hx, hy, hz);
    }
  }

  /** The eyes over each turned foe, and the jagged stroke to the one it goes for while both live. */
  private drawTurns(time: number): void {
    const kit = this.kit;
    for (let i = 0; i < TURNS; i++) {
      const t = this.turns[i] as Turn;
      if (!t.used) continue;
      const e = kit.figure(t.foe);
      if (!e || time >= t.until || kit.host.gens[t.foe] !== t.gen) {
        t.used = false;
        continue;
      }
      const whose = kit.whose(t.actor);
      const mine = whose === LINE_OWN;
      const color = whose === LINE_FOE ? TAMER_FOE : RED;
      const alpha = mine || whose === LINE_FOE ? 1 : 0.7;
      const tall = e.height * e.scale;
      const bulk = Math.min(1.15, Math.max(0.9, tall / 1.3));
      const half = (mine ? EYES_OWN : whose === LINE_FOE ? EYES_FOE : EYES_OTHER) * bulk;
      const seed = (t.foe * 0.137) % 1;
      const left = Math.min(1, t.until - time);
      kit.host.view.fx.put(
        'lasheyes',
        e.x,
        e.y + e.lift + tall + 0.12 + half * EYES_TALL,
        e.z,
        half,
        0,
        EYES_TALL,
        color,
        alpha,
        false,
        seed,
        whose + 0.9 * left,
      );
      const q = t.quarry < 0 ? null : kit.figure(t.quarry);
      if (!q || kit.host.gens[t.quarry] !== t.quarryGen) continue;
      const dx = q.x - e.x;
      const dz = q.z - e.z;
      const away = Math.sqrt(dx * dx + dz * dz);
      if (away < 0.3) continue;
      // From body edge to body edge, over the cords; close bodies still show a short one.
      const a = Math.min(e.radius * e.scale * 0.6, away * 0.2) / away;
      const b = Math.min(q.radius * q.scale * 0.6, away * 0.2) / away;
      // Bodies that stand close get a narrower stroke, so that it keeps its teeth and head.
      const width = Math.min(mine ? JAG_OWN : whose === LINE_FOE ? JAG_FOE : JAG_OTHER, (away - (a + b) * away) / 2.8);
      this.span(
        'lashjag',
        e.x + dx * a,
        e.y + e.lift + tall * 0.72 + 0.15,
        e.z + dz * a,
        q.x - dx * b,
        q.y + q.lift + q.height * q.scale * 0.65 + 0.15,
        q.z - dz * b,
        width,
        0,
        color,
        alpha,
        seed,
        whose,
      );
    }
  }

  /** A whipcrack released: the ring of whip strokes round the held foe and the crack doubled, else the plain swing. */
  private drawRings(time: number): void {
    const kit = this.kit;
    for (let i = 0; i < RINGS; i++) {
      const r = this.rings[i] as Ring;
      if (!r.used || time < r.at) continue;
      r.used = false;
      const whose = kit.whose(r.actor);
      const mine = whose === LINE_OWN;
      const color = whose === LINE_FOE ? TAMER_FOE : mine ? LASH_RUST : LASH_PEWTER;
      const alpha = mine || whose === LINE_FOE ? 1 : 0.65;
      const band = mine ? FX_RESERVED : FX_NORMAL;
      if (r.foe < 0) {
        const c = kit.figure(r.actor);
        const x = c ? c.x : r.x;
        const z = c ? c.z : r.z;
        const y = kit.host.view.world.surface(x, z) + 0.08;
        kit.burst('slash', x, y, z, r.reach, 0.28, color, true, alpha, r.rot, 1, band);
        continue;
      }
      const e = kit.host.gens[r.foe] === r.gen ? kit.host.slots[r.foe] : null;
      const x = e ? e.x : r.x;
      const z = e ? e.z : r.z;
      const y = kit.host.view.world.surface(x, z) + 0.09;
      kit.burst('lashring', x, y, z, r.r, 0.6, color, true, alpha, r.rot, 1, band);
      const side = mine ? 0 : 1;
      if (time >= (this.doubleAt[side] as number)) {
        this.doubleAt[side] = time + (mine ? 0.15 : 0.4);
        kit.host.cue('lash:double', x, z, mine, mine ? 1 : 0.4);
      }
    }
  }

  /** Strokes hurrying along the lead while a leap goes, and the dust arc and the snap where it lands. */
  private drawReels(time: number): void {
    const kit = this.kit;
    for (let i = 0; i < REELS; i++) {
      const r = this.reels[i] as Reel;
      if (!r.used) continue;
      const c = kit.figure(r.actor);
      if (!c) {
        r.used = false;
        continue;
      }
      const whose = kit.whose(r.actor);
      const mine = whose === LINE_OWN;
      const color = mine ? LASH_RUST : whose === LINE_FOE ? TAMER_FOE : LASH_PEWTER;
      const alpha = mine || whose === LINE_FOE ? 1 : 0.65;
      if (time >= r.land) {
        r.used = false;
        this.land(r, mine, color, alpha, time);
        continue;
      }
      const e = r.foe < 0 || kit.host.gens[r.foe] !== r.gen ? null : kit.figure(r.foe);
      if (!e) continue;
      const dx = e.x - c.x;
      const dz = e.z - c.z;
      if (dx * dx + dz * dz < 1) continue;
      this.span(
        'lashchev',
        c.x,
        c.y + chest(c) + 0.1,
        c.z,
        e.x,
        e.y + chest(e) + 0.1,
        e.z,
        mine ? HURRY_OWN : HURRY_OTHER,
        0,
        color,
        alpha,
        (r.actor * 0.31) % 1,
        1,
      );
    }
  }

  private land(r: Reel, mine: boolean, color: Vec3, alpha: number, time: number): void {
    const kit = this.kit;
    const size = mine ? DUST_OWN : DUST_OTHER;
    const y = kit.host.view.world.surface(r.x, r.z);
    const band = mine ? FX_RESERVED : FX_NORMAL;
    // An arc of dust thrown on ahead, the way the leap went.
    kit.burst('slash', r.x, y + 0.08, r.z, size, 0.4, DUST, true, alpha, r.rot, 1, band);
    const puffs = mine ? PUFFS_OWN : PUFFS_OTHER;
    for (let i = 0; i < puffs; i++) {
      const a = r.rot + (i / (puffs - 1) - 0.5) * 2.8;
      const o = kit.options(mine ? 0.26 : 0.2, 0.45 + 0.2 * Math.random(), DUST);
      o.alpha = alpha;
      o.vx = Math.sin(a) * 1.7;
      o.vz = Math.cos(a) * 1.7;
      o.vy = 0.5;
      o.drag = 2.5;
      kit.host.view.fx.spawn('puff', r.x + Math.sin(a) * size * 0.65, y + 0.25, r.z + Math.cos(a) * size * 0.65, o);
    }
    kit.burst('spikes', r.x, y + 0.9, r.z, mine ? 0.55 : 0.35, 0.18, color, false, alpha, 0, 1, band);
    if (mine) kit.host.view.fx.shake(0.1);
    const side = mine ? 0 : 1;
    if (time >= (this.landAt[side] as number)) {
      this.landAt[side] = time + (mine ? 0.15 : 0.4);
      kit.host.cue('lash:land', r.x, r.z, mine, mine ? 1 : 0.4);
    }
  }
}

/** How high over its feet a figure's chest is, as tether-lines.ts ties a cord. */
function chest(e: PencilEntity): number {
  return e.lift + Math.min(1.7, Math.max(0.4, e.height * e.scale * 0.6)) * e.grow;
}
