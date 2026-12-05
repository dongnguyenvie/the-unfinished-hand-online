// The Bramble's marks (strider-fx.ts; docs/content/skill-effects.md §4.13): thorned vines, cords and traps on the ground,
// and the venom doses waiting on a foe. A cast lays the traps and caltrops and opens Dead End, a Blast springs a trap,
// event 50 tells the cords, and the tally the doses. Every mark is a held quad put again each frame in the effect pass
// (`brdose`, `brcord`, `brthorn`, `brloop`, `brbed`, `brbramble`; strider-glyphs.ts): the own in dark green and violet,
// another's pale and thin, an enemy's red with a broken ring or crosses. All records are made in the constructor.
//
// What no event tells is the client's reading and can miss: a foe crossing a cord (it is watched against the line, as
// the sim tries it), a trap Dead End laid again (no event), and enhancements and passives of the numbers.
import { content, story } from '@repo/contract';
import { TALLIES_ON, TALLY_SLOTS } from '@repo/engine';
import {
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  STRIDER_COLORS,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import type { DoseMarks } from '../../branch-fx';
import { applyChanges } from '../../skill-change';
import type { StriderCtx, StriderPart } from './strider-fx';

type Pencil = [number, number, number];

const { VINE, VENOM } = STRIDER_COLORS;
const { RED } = FX_COLORS;
const VINE_PALE: Pencil = [0.5, 0.62, 0.48];
const PHYSICAL = 0;

/** Traps and beds, cords, snaps, thorn arrows and rains kept at once. A cord is a bit in the watch: 30 at the most. */
const TRAPS = 40;
const CORDS = 24;
const SNAPS = 12;
const SHOTS = 16;
const RAINS = 8;
/** What one Bramble has lying at once (branches.json `reserve_trap`): past it the oldest goes. */
const LAID_MAX = 4;
/** How far from the hero other heroes' marks are drawn. */
const RANGE = 40;

/** Of a trap's radius, how near its middle a foe springs it (sim `spring_reach`). */
const SPRING = 0.6;
/** A trap laid again arms this long at the least, and one laid under a foe this long (sim `laid`). */
const AGAIN_ARM = 0.5;
const UNDER_ARM = 0.6;
/** Seconds a trap takes to snap shut, and a spent cord to be yanked and fly apart. */
const SNAP_S = 0.55;
const BREAK_S = 0.75;
/** The share of a spent cord's time in which it is still whole, dragged out to whom it caught. */
const YANKED = 0.45;
/** The last seconds of a laid thing, in which it flickers. */
const GOING_S = 2;

/** A cord's height over the ground, and its stakes. */
const CORD_UP = 0.52;
const STAKE_HALF = 0.17;
const STAKE_TALL = 3.3;
/** Seconds a cord is drawn on from the foe to the feet; held dragged out when a foe crosses it, and ringing after. */
const DRAW_ON_S = 0.25;
const JERK_HELD = 0.16;
const JERK_S = 0.9;
const JERK_OUT = 0.95;

/**
 * The doses: half the width of the slip in metres close up, the least on the screen in CSS pixels, the quad's aspect and
 * how much wider than the slip it is (`brdose`).
 */
const DOSE_SIZE = 0.54;
const DOSE_PX = 31;
const DOSE_TALL = 0.62;
const DOSE_ROOM = 1.3;
const DOSE_TIERS = [1, 1.08, 1.18] as const;
const DOSE_FADING = 16;
const DOSE_ON_ME = 32;
const PLATE_PX = 54;
const SIDE_KEEP = 0.5;

interface Mark {
  used: boolean;
  actor: number;
  from: number;
  until: number;
  seed: number;
}

interface Trap extends Mark {
  /** Caltrops: they lie, and nothing springs them. */
  bed: boolean;
  /** It was released: before that it is only cast. */
  down: boolean;
  /** Caltrops at the feet: their place is the caster's at the release. */
  atFeet: boolean;
  x: number;
  y: number;
  z: number;
  /** The radius of its skill, and how long it arms and lies. */
  r: number;
  arm: number;
  dur: number;
  armAt: number;
  venom: boolean;
  /** Laid again under a foe: where is a guess until it springs. */
  guess: boolean;
}

interface Cord extends Mark {
  no: number;
  x0: number;
  y0: number;
  z0: number;
  x1: number;
  y1: number;
  z1: number;
  /** The ground under its middle. */
  ym: number;
  half: number;
  fork: number;
  jerkAt: number;
  /** Where along it, and to which side. */
  jerkF: number;
  jerkSide: number;
  caught: number;
}

/** A trap snapping shut, or a spent cord flying apart. */
interface Snap extends Mark {
  cord: boolean;
  x: number;
  y: number;
  z: number;
  x1: number;
  y1: number;
  z1: number;
  r: number;
  venom: boolean;
  /** A cord: where along it it was caught, and to which side it is dragged (0: nowhere). */
  f: number;
  side: number;
}

interface Shot extends Mark {
  away: boolean;
  /** The foe aimed at: the thorn goes no farther than it, as the word of its blow comes a moment late. */
  foe: PencilEntity | null;
  x: number;
  y: number;
  z: number;
  dx: number;
  dz: number;
}

interface Rain extends Mark {
  x: number;
  y: number;
  z: number;
  r: number;
  next: number;
}

const mark = (): Mark => ({ used: false, actor: 0, from: 0, until: 0, seed: 0 });
const trap = (): Trap => ({
  ...mark(),
  bed: false,
  down: false,
  atFeet: false,
  x: 0,
  y: 0,
  z: 0,
  r: 1,
  arm: 0.6,
  dur: 12,
  armAt: 0,
  venom: false,
  guess: false,
});

export class BrambleFx implements StriderPart, DoseMarks {
  private readonly traps: Trap[] = [];
  private readonly cords: Cord[] = [];
  private readonly snaps: Snap[] = [];
  private readonly shots: Shot[] = [];
  private readonly rains: Rain[] = [];
  // By fork (0 none), from the content.
  private readonly snare = [forked('snaretrap', 0), forked('snaretrap', 1), forked('snaretrap', 2)] as const;
  private readonly bed = [forked('caltrops', 0), forked('caltrops', 1), forked('caltrops', 2)] as const;
  private readonly cordOf = [forked('trip_cord', 0), forked('trip_cord', 1), forked('trip_cord', 2)] as const;
  private readonly dead = [forked('dead_end', 0), forked('dead_end', 1), forked('dead_end', 2)] as const;
  private readonly rain = [forked('rainofarrows', 0), forked('rainofarrows', 1), forked('rainofarrows', 2)] as const;
  private readonly thorn = forked('thornshot', 0);
  /** By avatar slot: its Dead End, from when to when, with how many to lay again and its fork. */
  private readonly deadFrom = new Float64Array(128);
  private readonly deadTo = new Float64Array(128);
  private readonly deadLeft = new Uint8Array(128);
  private readonly deadFork = new Uint8Array(128);
  /** By avatar slot: when it last laid something with a cast, when that was a cord, and the cord's fork. */
  private readonly laidAt = new Float64Array(128);
  private readonly cordAt = new Float64Array(128);
  private readonly cordFork = new Uint8Array(128);
  /** By figure slot, a bit a cord: seen beside it, inside its width, on the one side of it, caught by it. */
  private readonly seen: Int32Array;
  private readonly inside: Int32Array;
  private readonly sided: Int32Array;
  private readonly caught: Int32Array;
  /** By figure slot: when the player last struck it directly. */
  private readonly struckAt: Float64Array;
  /** Which side of its head each dose mark stands, and the foes the player's own stand over this frame. */
  private readonly side = new Int8Array(TALLY_SLOTS + TALLIES_ON);
  private readonly mine: (PencilEntity | null)[] = new Array<PencilEntity | null>(TALLY_SLOTS).fill(null);
  private mineN = 0;

  constructor(private readonly ctx: StriderCtx) {
    const slots = ctx.host.slots.length;
    this.seen = new Int32Array(slots);
    this.inside = new Int32Array(slots);
    this.sided = new Int32Array(slots);
    this.caught = new Int32Array(slots);
    this.struckAt = new Float64Array(slots);
    for (let i = 0; i < TRAPS; i++) this.traps.push(trap());
    for (let i = 0; i < CORDS; i++) {
      this.cords.push({
        ...mark(),
        no: 0,
        x0: 0,
        y0: 0,
        z0: 0,
        x1: 0,
        y1: 0,
        z1: 0,
        ym: 0,
        half: 0.3,
        fork: 0,
        jerkAt: -9,
        jerkF: 0.5,
        jerkSide: 1,
        caught: 0,
      });
    }
    for (let i = 0; i < SNAPS; i++) {
      this.snaps.push({
        ...mark(),
        cord: false,
        x: 0,
        y: 0,
        z: 0,
        x1: 0,
        y1: 0,
        z1: 0,
        r: 1,
        venom: false,
        f: 0,
        side: 0,
      });
    }
    for (let i = 0; i < SHOTS; i++) {
      this.shots.push({ ...mark(), away: false, foe: null, x: 0, y: 0, z: 0, dx: 0, dz: 1 });
    }
    for (let i = 0; i < RAINS; i++) this.rains.push({ ...mark(), x: 0, y: 0, z: 0, r: 4, next: 0 });
  }

  reset(): void {
    for (let i = 0; i < TRAPS; i++) (this.traps[i] as Trap).used = false;
    for (let i = 0; i < CORDS; i++) (this.cords[i] as Cord).used = false;
    for (let i = 0; i < SNAPS; i++) (this.snaps[i] as Snap).used = false;
    for (let i = 0; i < SHOTS; i++) (this.shots[i] as Shot).used = false;
    for (let i = 0; i < RAINS; i++) (this.rains[i] as Rain).used = false;
    this.deadTo.fill(0);
    this.laidAt.fill(-9);
    this.cordAt.fill(-9);
    this.seen.fill(0);
    this.inside.fill(0);
    this.sided.fill(0);
    this.caught.fill(0);
    this.struckAt.fill(-9);
    this.mineN = 0;
  }

  // -- what the events say ----------------------------------------------------------------------

  cast(c: SkillCastFx, _skill: number, key: string, fork = 0): void {
    const a = c.actor;
    const release = this.ctx.now + c.delay;
    if (key === 'snaretrap') this.layTraps(c, fork, release);
    else if (key === 'caltrops') this.layBed(c, fork, release);
    else if (key === 'trip_cord') {
      this.cordAt[a] = release;
      this.laidAt[a] = release;
      this.cordFork[a] = fork;
    } else if (key === 'thornshot') this.shoot(c, release);
    else if (key === 'rainofarrows') this.shower(c, fork, release);
    else if (key === 'dead_end') {
      const p = this.dead[fork] as Params;
      this.deadFrom[a] = release;
      this.deadTo[a] = release + (p['layAgain'] ?? 8);
      this.deadLeft[a] = p['layAgainMax'] ?? 6;
      this.deadFork[a] = fork;
    }
  }

  struck(actor: number, other: number, element: number, dot: boolean): void {
    if (dot) return;
    const { host, now, ownId } = this.ctx;
    if (actor === ownId) this.struckAt[other] = now;
    const foe = host.slots[other];
    if (!foe) return;
    for (let i = 0; i < SHOTS; i++) {
      const s = this.shots[i] as Shot;
      if (!s.used || !s.away || s.actor !== actor) continue;
      const along = (foe.x - s.x) * s.dx + (foe.z - s.z) * s.dz;
      const aside = Math.abs((foe.x - s.x) * s.dz - (foe.z - s.z) * s.dx);
      if (along < -1 || aside > 1.6) continue;
      s.used = false;
      break;
    }
    // Caltrops that still cut past their time were made to last longer (an enhancement nobody is told).
    if (element !== PHYSICAL) return;
    for (let i = 0; i < TRAPS; i++) {
      const t = this.traps[i] as Trap;
      if (!t.used || !t.bed || t.actor !== actor || actor !== ownId) continue;
      if (now < t.until - 0.6 || now > t.from + t.dur + 2) continue;
      if ((foe.x - t.x) ** 2 + (foe.z - t.z) ** 2 > t.r * t.r) continue;
      t.until = Math.min(now + 0.7, t.from + t.dur + 2.1);
    }
  }

  /** A Blast of the trap's own element at its place is the trap going off. */
  blast(actor: number, x: number, z: number, r: number, element: number): void {
    if (element !== PHYSICAL || actor >= 128) return;
    const { now } = this.ctx;
    let t: Trap | null = null;
    let near = 0.9 * 0.9;
    for (let i = 0; i < TRAPS; i++) {
      const m = this.traps[i] as Trap;
      if (!m.used || m.bed || m.actor !== actor || now < m.from - 0.1 || r < m.r * 0.9 || r > m.r * 1.35) continue;
      const d = (m.x - x) ** 2 + (m.z - z) ** 2;
      if (d < near) {
        near = d;
        t = m;
      }
    }
    // One laid again under a foe lies where the foe stood, which was guessed.
    if (!t && now < (this.deadTo[actor] as number) + 0.3) {
      for (let i = 0; i < TRAPS; i++) {
        const m = this.traps[i] as Trap;
        if (m.used && !m.bed && m.guess && m.actor === actor && r >= m.r * 0.9 && r <= m.r * 1.35) t = m;
      }
    }
    if (!t) return;
    t.x = x;
    t.z = z;
    t.y = this.ctx.host.view.world.surface(x, z);
    // The blast says the radius it really has (the enhancement widens it).
    t.r = r;
    this.spring(t);
  }

  /** Event 50 of a cord: laid, told again, laid again by Dead End, or (no time left) gone. */
  placed(actor: number, skill: number, x: number, z: number, a: number, b: number, value: number, hz: number): boolean {
    const p = story.SKILLS[skill]?.params;
    if (!p || (p['cord'] ?? 0) <= 0) return false;
    if (actor >= 128) return true;
    const { now, host } = this.ctx;
    const left = (value & 0xffff) / hz;
    const no = (value >>> 16) & 3;
    let c = this.cordAtSlot(actor, no);
    if (left <= 0) {
      if (c) this.gone(c);
      return true;
    }
    const same = c !== null && Math.abs(c.x0 - x) + Math.abs(c.z0 - z) + Math.abs(c.x1 - a) + Math.abs(c.z1 - b) < 0.4;
    if (c && same) {
      // Its time jumped back up: it was spent and laid again.
      if (left > c.until - now + 0.75) this.relaid(c);
      c.until = now + left;
      return true;
    }
    const cast = now - (this.cordAt[actor] as number) < 1;
    // Moved with no cast of its owner, in Dead End: laid again under a foe.
    const again = c !== null && !cast && now < (this.deadTo[actor] as number) + 0.3;
    c ??= this.free(this.cords, actor);
    if (!c) return true;
    const fresh = left > (p['lineDur'] ?? left) - 0.5;
    if (!c.used) c.seed = Math.random();
    c.used = true;
    c.actor = actor;
    c.no = no;
    c.until = now + left;
    c.fork = cast ? (this.cordFork[actor] as number) : 0;
    c.half = ((value >>> 21) & 0xff) / 10;
    c.x0 = x;
    c.z0 = z;
    c.x1 = a;
    c.z1 = b;
    const { world } = host.view;
    c.y0 = world.surface(x, z);
    c.y1 = world.surface(a, b);
    c.ym = world.surface((x + a) / 2, (z + b) / 2);
    c.jerkAt = -9;
    // One told to somebody who came near is not being laid.
    c.from = fresh ? now : now - DRAW_ON_S;
    this.unwatch(c);
    if (again) this.relaid(c);
    else if (fresh) this.room(actor, LAID_MAX + 1);
    return true;
  }

  // -- the doses (branch-fx.ts reads them out of the tally) -------------------------------------

  writtenBy(slot: number): boolean {
    return this.ctx.host.strider(slot);
  }

  wrote(foe: PencilEntity, count: number, before: number): void {
    const s = Math.min(1, count / 10);
    this.ctx.host.cue('bramble:dose', foe.x, foe.z, true, s);
    const tier = (before < 5 && count >= 5) || (before < 10 && count >= 10);
    const y = foe.y + foe.lift + foe.height * foe.scale * 0.7;
    this.ctx.burst('brsplash', foe.x, y + 0.15, foe.z, tier ? 0.95 : 0.5, tier ? 0.4 : 0.28, VENOM, false);
  }

  /**
   * `count` doses left the foe in `slot`: popped by a cash, or landed as it stepped into something. Without a cash, a
   * mark that was running out and a foe not struck just now only lapsed.
   */
  popped(foe: PencilEntity, slot: number, count: number, cashed: boolean, fading: boolean): void {
    const { host, now, ownId } = this.ctx;
    const hero = host.slots[ownId];
    if (!hero || hero.dead) return;
    const { fx, world } = host.view;
    const y = foe.y + foe.lift + foe.height * foe.scale * 0.65;
    if (!cashed && (foe.dead || (fading && now - (this.struckAt[slot] as number) > 0.4))) {
      if (foe.dead) return;
      const o = this.ctx.options(0.09, 0.55, VENOM);
      o.gravity = 8;
      for (let i = 0; i < 3; i++) {
        o.vx = (i - 1) * 0.5;
        fx.spawn('mote', foe.x, y + 0.5, foe.z, o, FX_DECOR);
      }
      return;
    }
    const s = Math.min(1, count / 10);
    const cam = host.view.camera.pos;
    const dx = (cam[0] as number) - foe.x;
    const dz = (cam[2] as number) - foe.z;
    const k = (foe.radius * foe.scale + 0.4) / Math.max(1, Math.sqrt(dx * dx + dz * dz));
    this.ctx.burst('brsplash', foe.x + dx * k, y, foe.z + dz * k, 0.65 + 0.95 * s, 0.45 + 0.3 * s, VENOM, false);
    const ground = world.surface(foe.x, foe.z) + 0.09;
    this.ctx.burst('brsplash', foe.x, ground, foe.z, 1 + 1.3 * s, 0.7 + 0.3 * s, VENOM, true);
    // A drop flung off for each dose.
    const n = Math.min(10, count);
    for (let i = 0; i < n; i++) {
      const turn = (i / n) * Math.PI * 2 + 0.4;
      const o = this.ctx.options(0.11 + 0.05 * s, 0.55, VENOM);
      o.vx = Math.cos(turn) * (2.2 + 2.2 * s);
      o.vz = Math.sin(turn) * (2.2 + 2.2 * s);
      o.vy = 3.2;
      o.gravity = 10;
      fx.spawn('mote', foe.x, y, foe.z, o, FX_NORMAL);
    }
    if (count >= 5) {
      fx.light(foe.x, y, foe.z, 4 + 3 * s, 0.25);
      fx.shake(0.04 + 0.12 * s);
    }
    host.cue('bramble:pop', foe.x, foe.z, true, s);
  }

  mark(
    over: PencilEntity,
    hero: PencilEntity,
    at: number,
    count: number,
    fading: boolean,
    pop: number,
    onMe: boolean,
  ): void {
    const view = this.ctx.host.view;
    const cam = view.camera;
    const dx = over.x - (cam.pos[0] as number);
    const dy = over.y + 1.5 - (cam.pos[1] as number);
    const dz = over.z - (cam.pos[2] as number);
    const dist = Math.sqrt(dx * dx + dy * dy + dz * dz);
    const metres = (dist * 2 * (cam.tan[1] as number)) / Math.max(1, view.renderer.size.cssH);
    const n = Math.min(10, count);
    const tier = n >= 10 ? 2 : n >= 5 ? 1 : 0;
    const size = Math.max(DOSE_SIZE, DOSE_PX * metres) * (DOSE_TIERS[tier] as number) * (1 + 0.35 * pop);
    // Beside the head, on the side away from the hero, as a tally; a player the hero both doses and is dosed by has one
    // on each side.
    let both = false;
    if (onMe) for (let i = 0; i < this.mineN; i++) both ||= this.mine[i] === over;
    else if (this.mineN < TALLY_SLOTS) this.mine[this.mineN++] = over;
    const hx = (hero.x - over.x) * (cam.right[0] as number) + (hero.z - over.z) * (cam.right[2] as number);
    if (hx > SIDE_KEEP) this.side[at] = -1;
    else if (hx < -SIDE_KEEP || this.side[at] === 0) this.side[at] = 1;
    const clear = over.kind === 'player' ? PLATE_PX * metres : over.radius * 0.6 + 0.1;
    const wide = size * (Math.min(5, n) * 0.17 + 0.08);
    const aside = (both ? -1 : 1) * (this.side[at] as number) * (clear + wide);
    const x = over.x + (cam.right[0] as number) * aside;
    const z = over.z + (cam.right[2] as number) * aside;
    const y = over.y + over.lift + over.height * over.scale + 0.2 + size * DOSE_TALL * 0.7;
    const code = n + (fading ? DOSE_FADING : 0) + (onMe ? DOSE_ON_ME : 0);
    view.fx.put('brdose', x, y, z, size * DOSE_ROOM, 0, DOSE_TALL, VENOM, 1, false, 0.3, code);
  }

  draw(hero: PencilEntity): void {
    this.mineN = 0;
    this.drawRains(hero);
    this.drawTraps(hero);
    this.drawCords(hero);
    this.drawSnaps(hero);
    this.drawShots(hero);
  }

  // -- what a cast lays -------------------------------------------------------------------------

  private layTraps(c: SkillCastFx, fork: number, release: number): void {
    const p = this.snare[fork] as Params;
    const count = Math.max(1, Math.min(LAID_MAX, p['count'] ?? 1));
    const gap = p['line'] ?? 0;
    const dx = c.ax - c.x;
    const dz = c.az - c.z;
    // Not Math.hypot, which allocates in V8.
    const d = Math.sqrt(dx * dx + dz * dz);
    const ux = d > 0.01 ? dx / d : 0;
    const uz = d > 0.01 ? dz / d : 1;
    for (let i = 0; i < count; i++) {
      this.room(c.actor, LAID_MAX);
      const off = (i - (count - 1) / 2) * gap;
      const t = this.free(this.traps, c.actor);
      if (!t) return;
      const arm = p['arm'] ?? 0.6;
      this.start(t, c.actor, release, p['duration'] ?? 12);
      this.lies(t, c.ax - uz * off, c.az + ux * off, p['radius'] ?? 3, arm, p['duration'] ?? 12);
      t.bed = false;
      t.venom = (p['poison'] ?? 0) > 0;
    }
    this.laidAt[c.actor] = release;
  }

  private layBed(c: SkillCastFx, fork: number, release: number): void {
    const p = this.bed[fork] as Params;
    this.room(c.actor, LAID_MAX);
    const t = this.free(this.traps, c.actor);
    if (!t) return;
    const dur = p['duration'] ?? 5;
    this.start(t, c.actor, release, dur);
    t.atFeet = (p['atFeet'] ?? 0) > 0;
    const atFeet = t.atFeet;
    this.lies(t, atFeet ? c.x : c.ax, atFeet ? c.z : c.az, p['radius'] ?? 2.8, 0.35, dur);
    t.atFeet = atFeet;
    t.bed = true;
    t.venom = false;
    this.laidAt[c.actor] = release;
  }

  private lies(t: Trap, x: number, z: number, r: number, arm: number, dur: number): void {
    t.down = false;
    t.atFeet = false;
    t.guess = false;
    t.x = x;
    t.z = z;
    t.y = this.ctx.host.view.world.surface(x, z);
    t.r = r;
    t.arm = arm;
    t.dur = dur;
    t.armAt = t.from + arm;
  }

  /** Room for one more laid thing of `actor`: past `max` the oldest trap goes, else the oldest bed (sim `switches`). */
  private room(actor: number, max: number): void {
    for (;;) {
      let n = 0;
      let old: Trap | null = null;
      for (let i = 0; i < TRAPS; i++) {
        const t = this.traps[i] as Trap;
        if (!t.used || t.actor !== actor || this.ctx.now >= t.until) continue;
        n++;
        if (!old || (old.bed && !t.bed) || (old.bed === t.bed && t.from < old.from)) old = t;
      }
      for (let i = 0; i < CORDS; i++) {
        const c = this.cords[i] as Cord;
        if (c.used && c.actor === actor && this.ctx.now < c.until) n++;
      }
      if (n < max || !old) return;
      old.used = false;
    }
  }

  private shoot(c: SkillCastFx, release: number): void {
    const s = this.free(this.shots, c.actor);
    if (!s) return;
    this.start(s, c.actor, release, this.thorn['life'] ?? 0.75);
    s.away = false;
    s.foe = c.target;
    const dx = c.ax - c.x;
    const dz = c.az - c.z;
    const d = Math.sqrt(dx * dx + dz * dz);
    s.dx = d > 0.05 ? dx / d : 0;
    s.dz = d > 0.05 ? dz / d : 1;
    s.x = c.x;
    s.z = c.z;
  }

  /** A rain of thorns where it falls: at the aim, or with Trap Shower on what its archer has lying. */
  private shower(c: SkillCastFx, fork: number, release: number): void {
    const p = this.rain[fork] as Params;
    const dur = p['duration'] ?? 3;
    const reach = p['eachLaid'] ?? 0;
    let n = 0;
    if (reach > 0) {
      const most = p['eachMax'] ?? 4;
      const r = p['eachRadius'] ?? 2;
      for (let i = 0; i < TRAPS && n < most; i++) {
        const t = this.traps[i] as Trap;
        if (!t.used || t.actor !== c.actor || t.bed || (t.x - c.x) ** 2 + (t.z - c.z) ** 2 > reach * reach) continue;
        this.fallsOn(c.actor, t.x, t.z, r, release, dur);
        n++;
      }
      for (let i = 0; i < CORDS && n < most; i++) {
        const m = this.cords[i] as Cord;
        const x = (m.x0 + m.x1) / 2;
        const z = (m.z0 + m.z1) / 2;
        if (!m.used || m.actor !== c.actor || (x - c.x) ** 2 + (z - c.z) ** 2 > reach * reach) continue;
        this.fallsOn(c.actor, x, z, r, release, dur);
        n++;
      }
    }
    if (n === 0) this.fallsOn(c.actor, c.ax, c.az, p['radius'] ?? 4, release, dur);
  }

  private fallsOn(actor: number, x: number, z: number, r: number, from: number, seconds: number): void {
    const m = this.free(this.rains, actor);
    if (!m) return;
    this.start(m, actor, from, seconds);
    m.x = x;
    m.z = z;
    m.y = this.ctx.host.view.world.surface(x, z);
    m.r = r;
    m.next = from;
  }

  // -- springing and laying again ---------------------------------------------------------------

  /** Trap `t` goes off: it snaps shut, and in Dead End another is drawn. */
  private spring(t: Trap): void {
    const { now, host } = this.ctx;
    const { fx } = host.view;
    const a = t.actor;
    const whose = host.whose(a);
    const reach = t.r * SPRING;
    const s = this.free(this.snaps, a);
    if (s) {
      this.start(s, a, now, SNAP_S);
      s.cord = false;
      s.x = t.x;
      s.y = t.y;
      s.z = t.z;
      s.r = reach;
      s.venom = t.venom;
    }
    const color = colorOf(whose);
    for (let i = 0; i < 6; i++) {
      const turn = (i / 6) * Math.PI * 2 + t.seed * 6;
      const o = this.ctx.options(0.15, 0.55, color);
      o.vx = Math.cos(turn) * 3;
      o.vz = Math.sin(turn) * 3;
      o.vy = 3.4;
      o.gravity = 9;
      o.rot = turn;
      fx.spawn('leaf', t.x, t.y + 0.5, t.z, o, FX_DECOR);
    }
    if (t.venom) this.ctx.burst('brsplash', t.x, t.y + 0.1, t.z, reach * 1.15, 0.8, VENOM, true);
    const open = now >= (this.deadFrom[a] as number) && now < (this.deadTo[a] as number) + 0.1;
    if (!open) {
      t.used = false;
      return;
    }
    const p = this.dead[this.deadFork[a] as number] as Params;
    // Blighted Snare: doses are sown round whatever sprang.
    if ((p['layDoses'] ?? 0) > 0) {
      this.ctx.burst('brsplash', t.x, t.y + 0.12, t.z, p['layDoseRange'] ?? 3, 0.7, VENOM, true);
    }
    if ((this.deadLeft[a] as number) === 0) {
      t.used = false;
      return;
    }
    this.deadLeft[a] = (this.deadLeft[a] as number) - 1;
    const under = p['layUnder'] ?? 0;
    const foe = under > 0 ? this.nextFoe(t, under) : null;
    let arm = Math.max(t.arm, AGAIN_ARM);
    if (foe) {
      t.x = foe.x;
      t.z = foe.z;
      t.y = host.view.world.surface(t.x, t.z);
      arm = UNDER_ARM;
    }
    t.guess = under > 0;
    // Drawn anew once the old one has snapped.
    t.from = now + 0.18;
    t.armAt = t.from + arm;
    t.until = t.from + t.dur;
    t.seed = Math.random();
    host.cue('bramble:relay', t.x, t.z, whose === LINE_OWN, 0.5);
  }

  /** The foe a sprung trap is laid under: the second nearest within `reach`, as the nearest is the one it caught. */
  private nextFoe(t: Trap, reach: number): PencilEntity | null {
    const { foes, slots } = this.ctx.host;
    let first: PencilEntity | null = null;
    let second: PencilEntity | null = null;
    let d1 = Infinity;
    let d2 = reach * reach;
    for (let i = 0; i < foes.n; i++) {
      const e = slots[foes.slot[i] as number];
      if (!e || e.dead) continue;
      const d = (e.x - t.x) ** 2 + (e.z - t.z) ** 2;
      if (d < d1) {
        if (d1 < d2) {
          d2 = d1;
          second = first;
        }
        d1 = d;
        first = e;
      } else if (d < d2) {
        d2 = d;
        second = e;
      }
    }
    return second;
  }

  /** Cord `c` was spent and is laid again. */
  private relaid(c: Cord): void {
    const { now, host } = this.ctx;
    const a = c.actor;
    if ((this.deadLeft[a] as number) > 0) this.deadLeft[a] = (this.deadLeft[a] as number) - 1;
    this.snapCord(c);
    // Drawn anew once the old one has let go.
    c.from = now + BREAK_S * YANKED;
    c.jerkAt = -9;
    this.unwatch(c);
    host.cue('bramble:relay', (c.x0 + c.x1) / 2, (c.z0 + c.z1) / 2, host.whose(a) === LINE_OWN, 0.5);
  }

  /** The server took cord `c` away. With time left, and nothing newly laid in its place, it was spent. */
  private gone(c: Cord): void {
    const { now, host } = this.ctx;
    c.used = false;
    const e = host.slots[c.actor];
    if (c.until - now < 0.6 || now - (this.laidAt[c.actor] as number) < 1 || e?.dead) return;
    this.snapCord(c);
    if (now - c.jerkAt > 0.5) {
      host.cue('bramble:trip', (c.x0 + c.x1) / 2, (c.z0 + c.z1) / 2, host.whose(c.actor) === LINE_OWN, 0.5);
    }
  }

  /** Cord `c` breaks: dragged out where it was caught (or toward the foe nearest it), then back to its stakes. */
  private snapCord(c: Cord): void {
    const { now, ownId } = this.ctx;
    const s = this.free(this.snaps, c.actor);
    if (!s) return;
    this.start(s, c.actor, now, BREAK_S);
    s.cord = true;
    s.x = c.x0;
    s.y = c.y0;
    s.z = c.z0;
    s.x1 = c.x1;
    s.y1 = c.y1;
    s.z1 = c.z1;
    s.venom = c.fork === 1;
    if (now - c.jerkAt < JERK_S) {
      s.f = c.jerkF;
      s.side = c.jerkSide;
      return;
    }
    // The word of it outruns the picture: the foe that spent it has not reached the line yet.
    const { foes, rivals, slots } = this.ctx.host;
    const dx = c.x1 - c.x0;
    const dz = c.z1 - c.z0;
    const long2 = Math.max(0.01, dx * dx + dz * dz);
    let near = 3.5 * 3.5;
    s.f = 0.5;
    s.side = 0;
    const own = this.ctx.host.whose(c.actor) === LINE_FOE ? 1 : 0;
    for (let i = 0; i < foes.n + rivals.n + own; i++) {
      const slot = i < foes.n ? foes.slot[i] : i < foes.n + rivals.n ? rivals.slot[i - foes.n] : ownId;
      const e = slots[slot as number];
      if (!e || e.dead) continue;
      const f = ((e.x - c.x0) * dx + (e.z - c.z0) * dz) / long2;
      if (f < 0.05 || f > 0.95) continue;
      const d = (e.x - c.x0 - dx * f) ** 2 + (e.z - c.z0 - dz * f) ** 2;
      if (d >= near) continue;
      near = d;
      s.f = f;
      s.side = (e.x - c.x0) * dz - (e.z - c.z0) * dx > 0 ? -1 : 1;
    }
  }

  // -- who crosses a cord -----------------------------------------------------------------------

  private unwatch(c: Cord): void {
    const keep = ~(1 << this.cords.indexOf(c));
    for (let i = 0; i < this.seen.length; i++) {
      this.seen[i] = (this.seen[i] as number) & keep;
      this.inside[i] = (this.inside[i] as number) & keep;
      this.caught[i] = (this.caught[i] as number) & keep;
    }
    c.caught = 0;
  }

  /** No event tells a crossing: whom the cord may catch is tried against it, as the sim does. */
  private watch(c: Cord, bit: number, whose: number): void {
    const { host, ownId } = this.ctx;
    const { foes, rivals } = host;
    for (let i = 0; i < foes.n; i++) this.tryCross(c, bit, foes.slot[i] as number, whose);
    if (whose === LINE_OWN) {
      for (let i = 0; i < rivals.n; i++) {
        const slot = rivals.slot[i] as number;
        if (host.whose(slot) === LINE_FOE) this.tryCross(c, bit, slot, whose);
      }
    } else if (whose === LINE_FOE && ownId >= 0) this.tryCross(c, bit, ownId, whose);
  }

  private tryCross(c: Cord, bit: number, slot: number, whose: number): void {
    const e = this.ctx.host.slots[slot];
    if (!e || e.dead) return;
    const dx = c.x1 - c.x0;
    const dz = c.z1 - c.z0;
    const long2 = Math.max(0.01, dx * dx + dz * dz);
    const f = ((e.x - c.x0) * dx + (e.z - c.z0) * dz) / long2;
    const t = f < 0 ? 0 : f > 1 ? 1 : f;
    const ox = e.x - (c.x0 + dx * t);
    const oz = e.z - (c.z0 + dz * t);
    const d2 = ox * ox + oz * oz;
    const reach = c.half + e.radius * e.scale;
    const inside = d2 <= reach * reach;
    const side = (e.x - c.x0) * dz - (e.z - c.z0) * dx > 0;
    const seen = ((this.seen[slot] as number) & bit) !== 0;
    const was = ((this.inside[slot] as number) & bit) !== 0;
    const sideWas = ((this.sided[slot] as number) & bit) !== 0;
    this.seen[slot] = (this.seen[slot] as number) | bit;
    this.inside[slot] = inside ? (this.inside[slot] as number) | bit : (this.inside[slot] as number) & ~bit;
    this.sided[slot] = side ? (this.sided[slot] as number) | bit : (this.sided[slot] as number) & ~bit;
    if (!seen || was || ((this.caught[slot] as number) & bit) !== 0) return;
    // Stepped into its width, or passed over it between two frames.
    const passed = side !== sideWas && f > 0 && f < 1 && d2 < (reach + 1) * (reach + 1);
    if (!inside && !passed) return;
    const most = (this.cordOf[c.fork] as Params)['crossMax'] ?? 4;
    if (c.caught >= most) return;
    c.caught++;
    this.caught[slot] = (this.caught[slot] as number) | bit;
    // Dragged the way the foe goes: off the side it came from.
    this.jerk(c, e, t, sideWas ? 1 : -1, whose);
  }

  private jerk(c: Cord, e: PencilEntity, t: number, side: number, whose: number): void {
    const { now, host, ownId } = this.ctx;
    c.jerkAt = now;
    // Never right at a stake: there is nothing to pull there.
    c.jerkF = Math.max(0.12, Math.min(0.88, t));
    c.jerkSide = side;
    const x = c.x0 + (c.x1 - c.x0) * c.jerkF;
    const z = c.z0 + (c.z1 - c.z0) * c.jerkF;
    const y = c.y0 + (c.y1 - c.y0) * c.jerkF + CORD_UP;
    this.ctx.burst('brsplash', x, y + 0.25, z, 0.8, 0.35, whose === LINE_FOE ? RED : VENOM, false);
    this.ctx.burst('crack', x, e.y + 0.09, z, 0.9, 0.55, colorOf(whose), true);
    const mine = whose === LINE_OWN || host.slots[ownId] === e;
    host.cue('bramble:trip', x, z, mine, 0.5);
  }

  // -- records ----------------------------------------------------------------------------------

  private start(m: Mark, actor: number, from: number, seconds: number): void {
    m.used = true;
    m.actor = actor;
    m.from = from;
    m.until = from + seconds;
    m.seed = Math.random();
  }

  /** A record that is free or over; else the oldest that is not the player's own, which only an own mark may push out. */
  private free<T extends Mark>(all: readonly T[], actor: number): T | null {
    const { ownId, now } = this.ctx;
    let oldest: T | null = null;
    for (let i = 0; i < all.length; i++) {
      const m = all[i] as T;
      if (!m.used || now >= m.until) {
        m.used = false;
        return m;
      }
      if ((m.actor !== ownId || actor === ownId) && (!oldest || m.from < oldest.from)) oldest = m;
    }
    if (oldest) oldest.used = false;
    return oldest;
  }

  private cordAtSlot(actor: number, no: number): Cord | null {
    for (let i = 0; i < CORDS; i++) {
      const c = this.cords[i] as Cord;
      if (c.used && c.actor === actor && c.no === no) return c;
    }
    return null;
  }

  private far(whose: number, hero: PencilEntity, x: number, z: number): boolean {
    return whose !== LINE_OWN && (x - hero.x) ** 2 + (z - hero.z) ** 2 > RANGE * RANGE;
  }

  /** How far Dead End's brambles have closed round something of `actor` laid at `from`; -1 with none open. */
  private closing(actor: number, from: number): number {
    const { now, host } = this.ctx;
    const open = this.deadFrom[actor] as number;
    if (now < open || now >= (this.deadTo[actor] as number)) return -1;
    // Its caster's death ends it.
    if (host.slots[actor]?.dead) {
      this.deadTo[actor] = 0;
      return -1;
    }
    return Math.min(1, (now - Math.max(open, from)) / 0.7);
  }

  /** Dead End's brambles round (x, z): paler once it has nothing left to lay again, and fading out with it. */
  private brambles(actor: number, x: number, y: number, z: number, size: number, shut: number, seed: number): void {
    const { host, now } = this.ctx;
    const whose = host.whose(actor);
    const last = Math.min(1, ((this.deadTo[actor] as number) - now) / 0.6);
    const spent = (this.deadLeft[actor] as number) === 0 ? 0.55 : 1;
    const code = whose + 0.98 * shut;
    const alpha = lyingOf(whose) * last * spent;
    host.view.fx.put('brbramble', x, y + 0.11, z, size, 0, 1, colorOf(whose), alpha, true, seed, code);
  }

  // -- the frame --------------------------------------------------------------------------------

  private drawTraps(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx, world } = host.view;
    for (let i = 0; i < TRAPS; i++) {
      const t = this.traps[i] as Trap;
      if (!t.used) continue;
      if (now >= t.until) {
        t.used = false;
        continue;
      }
      if (now < t.from) continue;
      if (!t.down) {
        t.down = true;
        const e = host.slots[t.actor];
        // A caster that fell before the release laid nothing.
        if (e?.dead) {
          t.used = false;
          continue;
        }
        if (t.atFeet && e) {
          t.x = e.x;
          t.z = e.z;
          t.y = world.surface(t.x, t.z);
        }
      }
      const whose = host.whose(t.actor);
      if (this.far(whose, hero, t.x, t.z)) continue;
      // Laid again: the new one is inked as the first was.
      const inked = Math.min(1, (now - t.from) / Math.max(0.1, t.armAt - t.from));
      const left = t.until - now;
      const flicker = left < GOING_S && (Math.floor(now * 7) & 1) === 0 ? 0.55 : 1;
      const alpha = lyingOf(whose) * flicker;
      const color = colorOf(whose);
      const m = t.bed ? t.r : t.r * SPRING;
      const code = whose + (t.venom ? 4 : 0) + 0.98 * inked + (inked >= 1 ? 0.015 : 0);
      fx.put(t.bed ? 'brbed' : 'brloop', t.x, t.y + 0.09, t.z, m, 0, 1, color, alpha, true, t.seed, code);
      const shut = this.closing(t.actor, t.from);
      if (shut >= 0) this.brambles(t.actor, t.x, t.y, t.z, m * (t.bed ? 1.15 : 1.32), shut, t.seed);
      // Thorns that stand up out of the player's own, so it is found among the grass: another's lies faint.
      if (whose !== LINE_OWN || inked < 1) continue;
      const stand = t.bed ? 6 : 3;
      for (let k = 0; k < stand; k++) {
        const turn = t.seed * 6.28 + (k * Math.PI * 2) / stand;
        const out = t.bed ? m * (k & 1 ? 0.35 : 0.66) : m * 0.8;
        const x = t.x + Math.sin(turn) * out;
        const z = t.z + Math.cos(turn) * out;
        const tall = t.bed ? 2.2 : 3;
        const half = 0.1;
        fx.along(
          'brthorn',
          x,
          world.surface(x, z) + half * tall * 0.85,
          z,
          half,
          tall,
          turn,
          t.bed ? 1.15 : 1.3,
          color,
          alpha,
          (t.seed + k * 0.31) % 1,
          0,
        );
      }
    }
  }

  private drawCords(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx } = host.view;
    for (let i = 0; i < CORDS; i++) {
      const c = this.cords[i] as Cord;
      if (!c.used) continue;
      if (now >= c.until) {
        c.used = false;
        continue;
      }
      if (now < c.from) continue;
      const mx = (c.x0 + c.x1) / 2;
      const mz = (c.z0 + c.z1) / 2;
      const whose = host.whose(c.actor);
      if (this.far(whose, hero, mx, mz)) continue;
      const on = Math.min(1, (now - c.from) / DRAW_ON_S);
      if (on >= 1) this.watch(c, 1 << i, whose);
      const left = c.until - now;
      const flicker = left < GOING_S && (Math.floor(now * 7) & 1) === 0 ? 0.55 : 1;
      const alpha = alphaOf(whose) * flicker;
      const color = colorOf(whose);
      const dx = c.x1 - c.x0;
      const dz = c.z1 - c.z0;
      const long = Math.sqrt(dx * dx + dz * dz);
      if (long < 0.4) continue;
      const shut = this.closing(c.actor, c.from);
      const half = (whose === LINE_OTHER ? 0.15 : whose === LINE_FOE ? 0.25 : 0.22) * (c.fork === 1 ? 1.1 : 1);
      const code = whose + (shut >= 0.5 ? 4 : 0);
      // The ground that trips: its two ruled edges.
      const wide = c.half + 0.32;
      const yaw = Math.atan2(dx, dz);
      const gx = c.x0 + (dx * on) / 2;
      const gz = c.z0 + (dz * on) / 2;
      const band = alpha * (whose === LINE_FOE ? 0.85 : 0.6);
      fx.put(
        'brcord',
        gx,
        c.ym + 0.08,
        gz,
        wide,
        yaw,
        Math.max(1, (long * on) / 2 / wide),
        color,
        band,
        true,
        c.seed,
        whose + 8,
      );
      const y0 = c.y0 + CORD_UP;
      const y1 = c.y1 + CORD_UP;
      const age = now - c.jerkAt;
      // Taut and straight; where it was crossed it is dragged out and rings.
      let f = 0.5;
      let pull = 0;
      if (age < JERK_S) {
        f = c.jerkF;
        const rung = Math.max(0, age - JERK_HELD);
        pull = JERK_OUT * Math.exp(-rung * 3.6) * Math.cos(rung * 19);
      }
      const px = c.x0 + dx * f + (-dz / long) * pull * c.jerkSide;
      const pz = c.z0 + dz * f + (dx / long) * pull * c.jerkSide;
      const straight = y0 + (y1 - y0) * f;
      const py = Math.max(straight, f > 0.25 && f < 0.75 ? c.ym + CORD_UP * 0.8 : straight) + Math.abs(pull) * 0.35;
      const color2 = age < 0.12 ? FX_COLORS.WHITE : color;
      if (on < f)
        this.leg(
          c.x0,
          y0,
          c.z0,
          c.x0 + dx * on,
          y0 + (py - y0) * (on / f),
          c.z0 + dz * on,
          half,
          code,
          color,
          alpha,
          c.seed,
        );
      else {
        this.leg(c.x0, y0, c.z0, px, py, pz, half, code, color2, alpha, c.seed);
        const k = (on - f) / (1 - f);
        this.leg(
          px,
          py,
          pz,
          px + (c.x1 - px) * k,
          py + (y1 - py) * k,
          pz + (c.z1 - pz) * k,
          half,
          code,
          color2,
          alpha,
          c.seed + 0.37,
        );
      }
      this.stake(c.x0, c.y0, c.z0, whose, color, alpha, c.seed);
      if (on >= 1) this.stake(c.x1, c.y1, c.z1, whose, color, alpha, c.seed + 0.5);
      if (shut >= 0) {
        this.brambles(c.actor, c.x0, c.y0, c.z0, 0.85, shut, c.seed);
        this.brambles(c.actor, c.x1, c.y1, c.z1, 0.85, shut, (c.seed + 0.5) % 1);
      }
    }
  }

  private leg(
    x0: number,
    y0: number,
    z0: number,
    x1: number,
    y1: number,
    z1: number,
    half: number,
    code: number,
    color: Pencil,
    alpha: number,
    seed: number,
  ): void {
    const flat = Math.sqrt((x1 - x0) ** 2 + (z1 - z0) ** 2);
    const long = Math.sqrt(flat * flat + (y1 - y0) ** 2);
    if (long < 0.15) return;
    this.ctx.host.view.fx.along(
      'brcord',
      (x0 + x1) / 2,
      (y0 + y1) / 2,
      (z0 + z1) / 2,
      half,
      // A touch longer than its share, so that two legs meet.
      Math.max(1, (long + half * 0.3) / 2 / half),
      Math.atan2(x1 - x0, z1 - z0),
      Math.atan2(y1 - y0, flat),
      color,
      alpha,
      seed % 1,
      code,
    );
  }

  /** A stake driven in, point down, with the cord tied under its head. */
  private stake(x: number, y: number, z: number, whose: number, color: Pencil, alpha: number, seed: number): void {
    const half = STAKE_HALF * (whose === LINE_OTHER ? 0.75 : 1);
    this.ctx.host.view.fx.along(
      'brthorn',
      x,
      y + half * STAKE_TALL * 0.82,
      z,
      half,
      STAKE_TALL,
      0,
      -Math.PI / 2,
      color,
      alpha,
      seed % 1,
      0,
    );
  }

  /** A sprung trap's loop snaps shut and its thorns close over what is in it; a spent cord flies back to its stakes. */
  private drawSnaps(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx } = host.view;
    for (let i = 0; i < SNAPS; i++) {
      const s = this.snaps[i] as Snap;
      if (!s.used) continue;
      if (now >= s.until) {
        s.used = false;
        continue;
      }
      const whose = host.whose(s.actor);
      if (this.far(whose, hero, s.x, s.z)) continue;
      const k = (now - s.from) / SNAP_S;
      const alpha = alphaOf(whose) * (1 - k * k * k);
      const color = colorOf(whose);
      if (s.cord) {
        this.drawBreak(s, k, whose, color, alpha);
        continue;
      }
      const shut = Math.min(1, k / 0.3);
      const m = s.r * (1 - 0.68 * shut);
      const code = whose + (s.venom ? 4 : 0) + 0.995;
      fx.put('brloop', s.x, s.y + 0.1, s.z, m, 0, 1, color, alpha, true, s.seed, code);
      // Great thorns that swing in over the catch from all round.
      for (let n = 0; n < 7; n++) {
        const turn = s.seed * 6.28 + (n * Math.PI * 2) / 7;
        const out = m * 0.82 + 0.1;
        const x = s.x + Math.sin(turn) * out;
        const z = s.z + Math.cos(turn) * out;
        const half = 0.15;
        fx.along(
          'brthorn',
          x,
          s.y + 0.25 + 0.55 * shut,
          z,
          half,
          4,
          turn + Math.PI,
          1.35 - 0.8 * shut,
          color,
          alpha,
          n / 7,
          0,
        );
      }
    }
  }

  private drawBreak(s: Snap, k: number, whose: number, color: Pencil, alpha: number): void {
    const half = whose === LINE_OTHER ? 0.15 : 0.22;
    const dx = s.x1 - s.x;
    const dz = s.z1 - s.z;
    const y0 = s.y + CORD_UP;
    const y1 = s.y1 + CORD_UP;
    this.stake(s.x, s.y, s.z, whose, color, alpha, s.seed);
    this.stake(s.x1, s.y1, s.z1, whose, color, alpha, s.seed + 0.5);
    if (s.side !== 0 && k < YANKED) {
      const long = Math.max(0.4, Math.sqrt(dx * dx + dz * dz));
      const pull = JERK_OUT * 1.4 * Math.sin((Math.PI / 2) * Math.min(1, k / 0.2)) * s.side;
      const x = s.x + dx * s.f - (dz / long) * pull;
      const z = s.z + dz * s.f + (dx / long) * pull;
      const y = y0 + (y1 - y0) * s.f + 0.25;
      const lit = k < 0.12 ? FX_COLORS.WHITE : color;
      this.leg(s.x, y0, s.z, x, y, z, half, whose, lit, alpha, s.seed);
      this.leg(x, y, z, s.x1, y1, s.z1, half, whose, lit, alpha, s.seed + 0.37);
      return;
    }
    // The halves fly back to their stakes and fall.
    const gone = s.side !== 0 ? (k - YANKED) / (1 - YANKED) : k;
    const keep = 0.5 * (1 - Math.min(1, gone * 1.4));
    const droop = CORD_UP * (1 - Math.min(1, gone * 1.7)) + 0.1;
    this.leg(s.x, y0, s.z, s.x + dx * keep, s.y + droop, s.z + dz * keep, half, whose, color, alpha, s.seed);
    this.leg(s.x1, y1, s.z1, s.x1 - dx * keep, s.y1 + droop, s.z1 - dz * keep, half, whose, color, alpha, s.seed + 0.3);
  }

  private drawShots(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx, world } = host.view;
    for (let i = 0; i < SHOTS; i++) {
      const s = this.shots[i] as Shot;
      if (!s.used) continue;
      if (now >= s.until) {
        s.used = false;
        continue;
      }
      if (now < s.from) continue;
      if (!s.away) {
        const e = host.slots[s.actor];
        if (!e || e.dead) {
          s.used = false;
          continue;
        }
        s.away = true;
        s.x = e.x + s.dx * 0.5;
        s.z = e.z + s.dz * 0.5;
        s.y = world.surface(s.x, s.z) + 1.2;
      }
      const whose = host.whose(s.actor);
      if (this.far(whose, hero, s.x, s.z)) continue;
      const gone = (now - s.from) * (this.thorn['speed'] ?? 22);
      const f = s.foe;
      if (f && gone > (f.x - s.x) * s.dx + (f.z - s.z) * s.dz - f.radius * f.scale) {
        s.used = false;
        continue;
      }
      const x = s.x + s.dx * gone;
      const z = s.z + s.dz * gone;
      const half = whose === LINE_OTHER ? 0.13 : 0.18;
      fx.along('brthorn', x, s.y, z, half, 3.8, Math.atan2(s.dx, s.dz), 0, colorOf(whose), alphaOf(whose), s.seed, 0);
    }
  }

  /** Thorns that come down point first over the ground the rain takes, and the venom they leave on it. */
  private drawRains(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx } = host.view;
    for (let i = 0; i < RAINS; i++) {
      const m = this.rains[i] as Rain;
      if (!m.used) continue;
      if (now >= m.until) {
        m.used = false;
        continue;
      }
      if (now < m.from) continue;
      const whose = host.whose(m.actor);
      if (this.far(whose, hero, m.x, m.z)) continue;
      const falls = whose === LINE_OTHER || fx.low ? 5 : m.r < 3 ? 6 : 12;
      const color = colorOf(whose);
      for (let k = 0; k < falls; k++) {
        const turns = (now - m.from) * 2.3 + k / falls;
        const round = Math.floor(turns);
        const part = turns - round;
        const h = m.seed * 91 + k * 17.31 + round * 5.77;
        const a = chance(h) * Math.PI * 2;
        const out = Math.sqrt(chance(h + 2.6)) * m.r * 0.92;
        const down = Math.min(1, part / 0.6);
        const alpha = alphaOf(whose) * (part < 0.6 ? 1 : 1 - (part - 0.6) / 0.4);
        const y = m.y + 0.42 + 4.2 * (1 - down);
        fx.along(
          'brthorn',
          m.x + Math.sin(a) * out,
          y,
          m.z + Math.cos(a) * out,
          0.15,
          3.8,
          a,
          -1.36,
          color,
          alpha,
          k / falls,
          0,
        );
      }
      if (now < m.next) continue;
      m.next = now + (whose === LINE_OWN ? 0.2 : 0.4);
      const a = Math.random() * Math.PI * 2;
      const out = Math.sqrt(Math.random()) * m.r * 0.85;
      const x = m.x + Math.sin(a) * out;
      const z = m.z + Math.cos(a) * out;
      this.ctx.burst('brsplash', x, m.y + 0.1, z, 0.6, 0.55, whose === LINE_FOE ? RED : VENOM, true);
    }
  }
}

type Params = Readonly<Record<string, number>>;

/** The params of the skill `key` with its upgrade `fork` (0 none); enhancements and passives are not told. */
function forked(key: string, fork: number): Params {
  const row = story.SKILLS[(content.SKILL_KEYS as readonly string[]).indexOf(key)];
  return applyChanges(row?.params ?? {}, fork > 0 ? (row?.upgrades[fork - 1] ?? []) : []);
}

/** A number 0 to 1 that stays for `h`. */
const chance = (h: number): number => {
  const s = Math.sin(h) * 43758.545;
  return s - Math.floor(s);
};

const colorOf = (whose: number): Pencil => (whose === LINE_OWN ? VINE : whose === LINE_FOE ? RED : VINE_PALE);
/** Another's marks are faint, an enemy's fainter than one's own but red. */
const alphaOf = (whose: number): number => (whose === LINE_OWN ? 1 : whose === LINE_FOE ? 0.85 : 0.5);
/** What lies and waits shows faintly to others: an enemy's by its red and its broken ring all the same. */
const lyingOf = (whose: number): number => (whose === LINE_OWN ? 1 : whose === LINE_FOE ? 0.62 : 0.45);
