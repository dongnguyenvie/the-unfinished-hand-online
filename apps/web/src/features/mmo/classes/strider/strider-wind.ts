// The Wind-Bow's marks (strider-fx.ts; docs/content/skill-effects.md §4.13): folded paper and moving air. A cast starts
// them and the folded arrow's turn (event 52) sends it home; every arrow, line and stroke is a held quad put again each
// frame in the effect pass (`wndfold`, `wnddash`, `wndstroke`, `wndeye`; strider-glyphs.ts): the own in pale teal and
// paper, another's pale and thin, an enemy's in red. All records are made in the constructor.
import { content, story } from '@repo/contract';
import { ZONE_OWNER } from '@repo/engine';
import {
  FX_COLORS,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  STRIDER_COLORS,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import { applyChanges } from '../../skill-change';
import type { StriderCtx, StriderPart } from './strider-fx';

type Pencil = [number, number, number];

const { TEAL, PAPER } = STRIDER_COLORS;
const { RED } = FX_COLORS;
const TEAL_PALE: Pencil = [0.74, 0.85, 0.82];

const FOLD = 0;
const PIERCE = 1;
const LONG = 2;
const FLYERS: Readonly<Record<string, number>> = { folded_arrow: FOLD, piercingshot: PIERCE, longdraw: LONG };
const FOLD_ROW = content.SKILL_KEYS.indexOf('folded_arrow');
const HUNDRED_ROW = content.SKILL_KEYS.indexOf('hundredarrows');
/** The skill row of each kind of arrow. */
const ROW_OF = [FOLD_ROW, content.SKILL_KEYS.indexOf('piercingshot'), content.SKILL_KEYS.indexOf('longdraw')] as const;

/** An arrow before its release, on its way out, waiting at the far end, on its way back, and its wake. */
const AIM = 0;
const OUT = 1;
const HANG = 2;
const BACK = 3;
const WAKE = 4;

/** Arrows, falling arrows, cuts, volleys, runners and eyes kept at once. */
const SHOTS = 20;
const CUTS = 16;
/** A cut's seconds. */
const CUT_S = 0.42;
const FALLS = 32;
const VOLLEYS = 4;
const RUNS = 8;
const EYES = 8;
/** How far from the hero other heroes' marks are drawn. */
const RANGE = 30;

/** An arrow by kind: half its width, and its length over that. */
const WIDE = [0.23, 0.21, 0.29] as const;
const TALL = [3.9, 5.2, 5] as const;
/** How creased the folded arrow is on its way out; hanging it folds right up. */
const CREASED = 0.45;
/** Seconds it takes to fold up at the far end, and to unfold on the way back. */
const FOLD_UP_S = 0.25;
const UNFOLD_S = 0.32;
/** Seconds before it turns that it trembles. */
const WARN_S = 0.35;
/** Seconds past the time of its turn a waiting arrow is kept for the word of it, which a frame may bring late. */
const GRACE_S = 0.35;
/** How near its place a turn must be for the arrow to be the one that waits there, metres. */
const SAME_ARROW = 9;
/** The wake of a straight arrow, seconds, and the longest aim line drawn before it. */
const WAKE_S = 0.5;
const AIM_LONG = 16;
/** Twin Draw's second arrow comes this long after the first (sim `projectile`). */
const ECHO_S = 0.25;
/** A SkillCast's hit delay stops at 630 ms: past it the release is read from the content. */
const DELAY_MOST = 0.62;
/** An arrow of a volley: seconds in the air, seconds it stands, and the height it comes from. */
const FALL_S = 0.26;
const STUCK_S = 0.22;
const FALL_FROM = 5;
/** The strokes that mark a volley's ground, and those that turn about the archer. */
const RIM = 9;
const INNER = 3;
/** Run the Wind: strokes a runner, their place aside of the way, their height and length. */
const SIDE = [-0.3, 0.3, 0.42] as const;
const HIGH = [0.2, 0.16, 1.2] as const;
const LENGTH = [1.7, 1.55, 1.9] as const;

interface Mark {
  used: boolean;
  from: number;
  until: number;
  actor: number;
  /** The caster's figure: a mark goes with it, and no later one in its slot takes it over. */
  who: PencilEntity | null;
  seed: number;
}

interface Shot extends Mark {
  kind: number;
  state: number;
  fork: number;
  /** The way of the cast, for a release on its own aim point. */
  dx: number;
  dz: number;
  ax: number;
  az: number;
  /** The leg it flies, or waits at the end of: from, to, its height, when it began and how long it takes. */
  x0: number;
  z0: number;
  x1: number;
  z1: number;
  y: number;
  t0: number;
  dur: number;
  /** When a folded arrow should turn, and the turns it makes after the next. */
  due: number;
  turns: number;
  /** It has not turned yet: its first turn says how far it really flew. */
  first: boolean;
  /** Twin Draw's second arrow: it has no aim line of its own. */
  echo: boolean;
}

interface Fall extends Mark {
  foe: PencilEntity | null;
  x: number;
  z: number;
}

/** Two strokes of air crossed in the plane of the screen: through a struck foe, or where an arrow turns. */
interface Cut extends Mark {
  foe: PencilEntity | null;
  x: number;
  y: number;
  z: number;
  half: number;
}

interface Volley extends Mark {
  next: number;
}

interface Run extends Mark {
  /** The last place sampled and when, the way it moves, and 0 to 1 how much it does. */
  x: number;
  z: number;
  at: number;
  hx: number;
  hz: number;
  move: number;
}

const mark = (): Mark => ({ used: false, from: 0, until: 0, actor: 0, who: null, seed: 0 });

export class WindFx implements StriderPart {
  private readonly shots: Shot[] = [];
  private readonly falls: Fall[] = [];
  private readonly cuts: Cut[] = [];
  private readonly volleys: Volley[] = [];
  private readonly runs: Run[] = [];
  private readonly eyes: Mark[] = [];
  /** By fork (0 none): the folded arrow's speed, flight, wait and turns, and how long Run the Wind lasts. */
  private readonly speed = new Float32Array(3);
  private readonly life = new Float32Array(3);
  private readonly wait = new Float32Array(3);
  private readonly turns = new Uint8Array(3);
  private readonly running = new Float32Array(3);
  /** By fork: Longdraw goes through, Piercing Shot is drawn twice. */
  private readonly through = new Uint8Array(3);
  private readonly twice = new Uint8Array(3);
  /** By avatar slot: how much farther its folded arrow flies than the content says (an enhancement, as its turns tell). */
  private readonly farther = new Float32Array(128);
  /** The loaded-shot bit of the last owner frame; -1 before the first. */
  private loaded = -1;

  constructor(private readonly ctx: StriderCtx) {
    for (let i = 0; i < SHOTS; i++) {
      this.shots.push({
        ...mark(),
        kind: FOLD,
        state: AIM,
        fork: 0,
        dx: 0,
        dz: 1,
        ax: 0,
        az: 0,
        x0: 0,
        z0: 0,
        x1: 0,
        z1: 0,
        y: 0,
        t0: 0,
        dur: 1,
        due: 0,
        turns: 0,
        first: true,
        echo: false,
      });
    }
    for (let i = 0; i < FALLS; i++) this.falls.push({ ...mark(), foe: null, x: 0, z: 0 });
    for (let i = 0; i < CUTS; i++) this.cuts.push({ ...mark(), foe: null, x: 0, y: 0, z: 0, half: 0.2 });
    for (let i = 0; i < VOLLEYS; i++) this.volleys.push({ ...mark(), next: 0 });
    for (let i = 0; i < RUNS; i++) this.runs.push({ ...mark(), x: 0, z: 0, at: 0, hx: 0, hz: 1, move: 0 });
    for (let i = 0; i < EYES; i++) this.eyes.push(mark());
    for (let f = 0; f < 3; f++) {
      const fold = forked('folded_arrow', f);
      this.speed[f] = fold['speed'] ?? 20;
      this.life[f] = fold['life'] ?? 0.5;
      this.wait[f] = fold['returnAfter'] ?? 1.5;
      this.turns[f] = Math.max(1, fold['returns'] ?? 1);
      this.running[f] = forked('run_wind', f)['duration'] ?? 4;
      this.through[f] = (forked('longdraw', f)['pierce'] ?? 0) > 0 ? 1 : 0;
      this.twice[f] = (forked('piercingshot', f)['echo'] ?? 0) > 0 ? 1 : 0;
    }
    this.farther.fill(1);
  }

  reset(): void {
    for (let i = 0; i < SHOTS; i++) (this.shots[i] as Shot).used = false;
    for (let i = 0; i < FALLS; i++) (this.falls[i] as Fall).used = false;
    for (let i = 0; i < CUTS; i++) (this.cuts[i] as Cut).used = false;
    for (let i = 0; i < VOLLEYS; i++) (this.volleys[i] as Volley).used = false;
    for (let i = 0; i < RUNS; i++) (this.runs[i] as Run).used = false;
    for (let i = 0; i < EYES; i++) (this.eyes[i] as Mark).used = false;
    this.farther.fill(1);
    this.loaded = -1;
  }

  /** A shot loads on the string: its sound. The sign of it is opening-signs.ts's. */
  owner(w: Uint32Array): void {
    const loaded = ((w[ZONE_OWNER.OPENINGS] ?? 0) >>> 8) & 1;
    const rose = loaded === 1 && this.loaded === 0;
    this.loaded = loaded;
    const { host, ownId } = this.ctx;
    if (!rose || ownId < 0 || !host.strider(ownId)) return;
    const e = host.slots[ownId];
    if (e) host.cue('wind:loaded', e.x, e.z, true, 0.5);
  }

  cast(c: SkillCastFx, skill: number, key: string, fork = 0): void {
    const kind = FLYERS[key];
    const release = this.ctx.now + c.delay;
    if (kind !== undefined) {
      const p = story.SKILLS[skill]?.params;
      // Longdraw's draw takes longer than the delay can say.
      const drawn = (p?.['castTime'] ?? 0) * (p?.['hitAt'] ?? 0);
      const at = c.delay >= DELAY_MOST && drawn > c.delay ? this.ctx.now + drawn : release;
      this.shoot(c, kind, fork, at);
      if (kind === PIERCE && this.twice[fork]) this.shoot(c, kind, fork, at + ECHO_S, true);
    } else if (key === 'run_wind') {
      const r = this.hold(this.runs, c.actor, release, this.running[fork] as number);
      if (!r || !r.who) return;
      r.x = r.who.x;
      r.z = r.who.z;
      r.at = release;
      r.hx = Math.sin(r.who.yaw);
      r.hz = Math.cos(r.who.yaw);
      r.move = 0;
      this.gust(r.who, release - this.ctx.now, c.actor);
    } else if (key === 'hundredarrows') {
      const v = this.hold(this.volleys, c.actor, release, story.SKILLS[skill]?.params['duration'] ?? 3);
      if (v) v.next = release;
    } else if (key === 'hawkseye') {
      const m = this.hold(this.eyes, c.actor, release, story.SKILLS[skill]?.params['duration'] ?? 8);
      if (m?.who) this.gust(m.who, release - this.ctx.now, c.actor);
    }
  }

  /** What an arrow of this branch strikes is cut like paper; a volley's blow brings an arrow down on it. */
  struck(actor: number, other: number, _element: number, dot: boolean): void {
    if (dot) return;
    const foe = this.ctx.host.slots[other];
    if (!foe) return;
    const { now } = this.ctx;
    for (let i = 0; i < VOLLEYS; i++) {
      const v = this.volleys[i] as Volley;
      if (v.used && v.actor === actor && now >= v.from && now < v.until + 0.3) {
        this.drop(actor, foe, foe.x, foe.z);
        return;
      }
    }
    for (let i = 0; i < SHOTS; i++) {
      const s = this.shots[i] as Shot;
      if (!s.used || s.actor !== actor || (s.state !== OUT && s.state !== BACK && s.state !== WAKE)) continue;
      const lx = s.x1 - s.x0;
      const lz = s.z1 - s.z0;
      const long = Math.max(0.01, Math.sqrt(lx * lx + lz * lz));
      const along = ((foe.x - s.x0) * lx + (foe.z - s.z0) * lz) / long;
      const aside = Math.abs((foe.x - s.x0) * lz - (foe.z - s.z0) * lx) / long;
      if (aside > 2.5 || along < -1.5 || along > long + 1.5) continue;
      this.cut(foe, actor, s.kind === LONG);
      // A Longdraw that does not go through stops in what it struck first.
      if (s.kind === LONG && s.state === OUT && !this.through[s.fork]) {
        const to = Math.max(0.3, Math.min(long, along));
        s.x1 = s.x0 + (lx / long) * to;
        s.z1 = s.z0 + (lz / long) * to;
        s.dur *= to / long;
      }
      return;
    }
  }

  /** A folded arrow turns at (x, z) for (a, b), where its archer is now. */
  turnedBack(actor: number, skill: number, x: number, z: number, a: number, b: number, seconds: number): boolean {
    if (skill !== FOLD_ROW) return false;
    const { now, host } = this.ctx;
    let s: Shot | null = null;
    let near = SAME_ARROW * SAME_ARROW;
    for (let i = 0; i < SHOTS; i++) {
      const m = this.shots[i] as Shot;
      if (!m.used || m.actor !== actor || m.kind !== FOLD || m.state === AIM) continue;
      if (m.state === BACK && m.turns <= 0) continue;
      const d = (m.x1 - x) ** 2 + (m.z1 - z) ** 2;
      if (d < near) {
        near = d;
        s = m;
      }
    }
    if (!s) {
      // Its cast was never seen: the way home is all there is of it.
      s = this.free(this.shots, actor);
      if (s) {
        this.start(s, actor, now, 1);
        s.kind = FOLD;
        s.fork = 0;
        s.turns = 1;
        s.first = false;
      }
    }
    if (s) {
      if (s.first) {
        const flown = Math.sqrt((x - s.x0) ** 2 + (z - s.z0) ** 2);
        const said = (this.speed[s.fork] as number) * (this.life[s.fork] as number);
        const ratio = flown / Math.max(1, said);
        if (ratio > 1.08 && ratio < 1.3) this.farther[actor] = ratio;
        else if (ratio > 0.93 && ratio < 1.05) this.farther[actor] = 1;
        s.first = false;
      }
      s.state = BACK;
      s.x0 = x;
      s.z0 = z;
      s.x1 = a;
      s.z1 = b;
      const { world } = host.view;
      s.y = Math.max(world.surface(x, z), world.surface(a, b)) + 1.25;
      s.t0 = now;
      s.dur = Math.max(0.05, seconds);
      s.turns = Math.max(0, s.turns - 1);
      s.due = now + (this.wait[s.fork] as number);
      s.until = s.turns > 0 ? Math.max(s.due, now + s.dur) + GRACE_S : now + s.dur;
      // The snap of the paper as it turns.
      this.slash(actor, null, x, s.y - 0.2, z, 0.2);
      this.ctx.burst('burst', x, s.y - 0.2, z, 0.45, 0.22, PAPER, false);
    }
    host.cue('wind:back', x, z, actor === this.ctx.ownId, 0.5);
    return true;
  }

  draw(hero: PencilEntity): void {
    this.drawRuns(hero);
    this.drawVolleys(hero);
    this.drawShots(hero);
    this.drawFalls(hero);
    this.drawCuts(hero);
    this.drawEyes(hero);
  }

  // -- what a cast starts ----------------------------------------------------------------------

  private shoot(c: SkillCastFx, kind: number, fork: number, release: number, echo = false): void {
    const s = this.free(this.shots, c.actor);
    if (!s) return;
    this.start(s, c.actor, release, 30);
    if (!s.who) {
      s.used = false;
      return;
    }
    s.kind = kind;
    s.state = AIM;
    s.fork = fork;
    s.t0 = this.ctx.now;
    s.first = true;
    s.echo = echo;
    s.ax = c.ax;
    s.az = c.az;
    const dx = c.ax - c.x;
    const dz = c.az - c.z;
    // Not Math.hypot, which allocates in V8.
    const d = Math.sqrt(dx * dx + dz * dz);
    s.dx = d > 0.05 ? dx / d : Math.sin(s.who.yaw);
    s.dz = d > 0.05 ? dz / d : Math.cos(s.who.yaw);
    s.x0 = c.x;
    s.z0 = c.z;
  }

  /** It leaves: from where its archer is now toward what it was aimed at, to the first rise of the ground. */
  private launch(s: Shot, e: PencilEntity): void {
    this.aim(s, e);
    const p = story.SKILLS[ROW_OF[s.kind] as number]?.params;
    const far = s.kind === FOLD ? (this.farther[s.actor] as number) : 1;
    const speed = (s.kind === FOLD ? (this.speed[s.fork] as number) : (p?.['speed'] ?? 32)) * far;
    const life = s.kind === FOLD ? (this.life[s.fork] as number) : (p?.['life'] ?? 0.6);
    const x = e.x + s.dx * 0.6;
    const z = e.z + s.dz * 0.6;
    const { world } = this.ctx.host.view;
    const y = world.surface(x, z) + 1.25;
    const full = speed * life;
    let to = 0;
    while (to < full) {
      const next = Math.min(full, to + 1);
      if (world.surface(x + s.dx * next, z + s.dz * next) > y - 0.1) break;
      to = next;
    }
    to = Math.max(0.5, to);
    s.state = OUT;
    s.x0 = x;
    s.z0 = z;
    s.x1 = x + s.dx * to;
    s.z1 = z + s.dz * to;
    s.y = y;
    s.t0 = s.from;
    s.dur = to / speed;
    if (s.kind === FOLD) {
      s.turns = this.turns[s.fork] as number;
      s.due = s.from + (this.wait[s.fork] as number);
      s.until = s.due + GRACE_S;
    } else {
      s.until = s.from + s.dur + WAKE_S;
      // The string lets go: air thrown off both sides of the bow.
      const color = faceOf(this.ctx.host.whose(s.actor));
      const yaw = Math.atan2(s.dx, s.dz);
      const size = s.kind === LONG ? 0.24 : 0.17;
      for (let k = -1; k <= 1; k += 2) {
        const turn = yaw + k * 2.2;
        const out = s.kind === LONG ? 1.2 : 0.85;
        const bx = e.x + Math.sin(turn) * out;
        const bz = e.z + Math.cos(turn) * out;
        this.ctx.burst('wndstroke', bx, world.surface(bx, bz) + 0.09, bz, size, 0.55, color, true, turn, 4.5);
      }
    }
  }

  /** The way a missile of this cast flies from where its archer is now (sim `aim_again`). */
  private aim(s: Shot, e: PencilEntity): void {
    const dx = s.ax - e.x;
    const dz = s.az - e.z;
    const d = Math.sqrt(dx * dx + dz * dz);
    if (d <= 0.5) return;
    s.dx = dx / d;
    s.dz = dz / d;
  }

  /** Strokes of air thrown outward round a figure's feet, as something of the branch begins. */
  private gust(e: PencilEntity, after: number, actor: number): void {
    const color = faceOf(this.ctx.host.whose(actor));
    const { world } = this.ctx.host.view;
    for (let k = 0; k < 4; k++) {
      const turn = e.yaw + 0.8 + k * (Math.PI / 2);
      const x = e.x + Math.sin(turn) * 1.25;
      const z = e.z + Math.cos(turn) * 1.25;
      this.ctx.burst('wndstroke', x, world.surface(x, z) + 0.09, z, 0.18, after + 0.55, color, true, turn, 4);
    }
  }

  /** A paper cut across what an arrow went through. */
  private cut(foe: PencilEntity, actor: number, heavy: boolean): void {
    const { host } = this.ctx;
    if (host.whose(actor) === LINE_OTHER && host.view.fx.low) return;
    this.slash(actor, foe, foe.x, 0, foe.z, heavy ? 0.24 : 0.16);
    if (!heavy) return;
    this.ctx.burst('burst', foe.x, foe.y + foe.lift + foe.height * foe.scale * 0.6, foe.z, 0.65, 0.22, PAPER, false);
  }

  private slash(actor: number, foe: PencilEntity | null, x: number, y: number, z: number, half: number): void {
    const m = this.free(this.cuts, actor);
    if (!m) return;
    this.start(m, actor, this.ctx.now, CUT_S);
    m.foe = foe;
    m.x = x;
    m.y = y;
    m.z = z;
    m.half = half;
  }

  private drop(actor: number, foe: PencilEntity | null, x: number, z: number): void {
    const f = this.free(this.falls, actor);
    if (!f) return;
    this.start(f, actor, this.ctx.now, FALL_S + STUCK_S);
    f.foe = foe;
    f.x = x;
    f.z = z;
  }

  // -- records ---------------------------------------------------------------------------------

  private start(m: Mark, actor: number, from: number, seconds: number): void {
    m.used = true;
    m.actor = actor;
    m.who = this.ctx.host.slots[actor] ?? null;
    m.from = from;
    m.until = from + seconds;
    m.seed = Math.random();
  }

  /** The one mark of a lasting skill of `actor`: its own again, or a free one. */
  private hold<T extends Mark>(all: readonly T[], actor: number, from: number, seconds: number): T | null {
    let m: T | null = null;
    for (let i = 0; i < all.length; i++) {
      const o = all[i] as T;
      if (o.used && o.actor === actor) m = o;
    }
    m ??= this.free(all, actor);
    if (m) this.start(m, actor, from, seconds);
    return m;
  }

  /** A record that is free or over; else the oldest that is not the player's own, which only an own mark may push out. */
  private free<T extends Mark>(all: readonly T[], actor: number): T | null {
    const { ownId, now } = this.ctx;
    let oldest: T | null = null;
    for (let i = 0; i < all.length; i++) {
      const m = all[i] as T;
      if (!m.used || now >= m.until) return m;
      if ((m.actor !== ownId || actor === ownId) && (!oldest || m.from < oldest.from)) oldest = m;
    }
    return oldest;
  }

  /** The caster's figure while `m` lasts; a mark that is over, or whose caster fell or left, is let go. */
  private keeper(m: Mark): PencilEntity | null {
    if (!m.used) return null;
    const e = this.ctx.host.slots[m.actor];
    if (this.ctx.now >= m.until || !e || e !== m.who || e.dead) {
      m.used = false;
      return null;
    }
    return e;
  }

  private far(whose: number, hero: PencilEntity, x: number, z: number): boolean {
    return whose !== LINE_OWN && (x - hero.x) ** 2 + (z - hero.z) ** 2 > RANGE * RANGE;
  }

  // -- the frame -------------------------------------------------------------------------------

  private drawShots(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    for (let i = 0; i < SHOTS; i++) {
      const s = this.shots[i] as Shot;
      const e = this.keeper(s);
      if (!e) continue;
      const whose = host.whose(s.actor);
      if (s.state === AIM) {
        if (now < s.from) {
          if (!this.far(whose, hero, e.x, e.z)) this.drawAim(s, e, whose);
          continue;
        }
        this.launch(s, e);
      }
      if (s.state === OUT && now >= s.t0 + s.dur) {
        s.t0 += s.dur;
        if (s.kind === FOLD) s.state = HANG;
        else {
          s.state = WAKE;
          s.until = s.t0 + WAKE_S;
        }
      }
      if (s.state === BACK && now >= s.t0 + s.dur) {
        if (s.turns <= 0) {
          s.used = false;
          continue;
        }
        // Twice Folded: it waits where its archer was, and turns once more.
        s.state = HANG;
        s.t0 = now;
      }
      if (this.far(whose, hero, e.x, e.z) && this.far(whose, hero, s.x1, s.z1)) continue;
      if (s.state === OUT) this.drawOut(s, whose);
      else if (s.state === HANG) this.drawHang(s, e, whose);
      else if (s.state === BACK) this.drawBack(s, whose);
      else if (s.state === WAKE) this.drawWake(s, whose);
    }
  }

  /** Before the release: the line a shot will take, and for Longdraw the air drawn in to the archer who stands. */
  private drawAim(s: Shot, e: PencilEntity, whose: number): void {
    if (s.kind === FOLD || s.echo) return;
    const { now, host } = this.ctx;
    const { fx, world } = host.view;
    this.aim(s, e);
    const k = Math.min(1, (now - s.t0) / Math.max(0.05, s.from - s.t0));
    const long = AIM_LONG * Math.min(1, 0.25 + k * 1.5);
    const x0 = e.x + s.dx * 1.1;
    const z0 = e.z + s.dz * 1.1;
    const x1 = e.x + s.dx * long;
    const z1 = e.z + s.dz * long;
    const wide = (s.kind === LONG ? 0.085 : 0.065) * widthOf(whose);
    const alpha = whose === LINE_FOE ? 0.9 : whose === LINE_OWN ? 0.65 : 0.35;
    this.dash(x0, e.y + 1.2, z0, x1, world.surface(x1, z1) + 1.1, z1, wide, faceOf(whose), alpha, now * 2.2);
    if (s.kind !== LONG) return;
    const color = faceOf(whose);
    const r = 1.75 - 1.05 * k;
    for (let n = 0; n < INNER; n++) {
      const a = s.seed * 6.28 + now * (2.5 + 5 * k) + (n * Math.PI * 2) / INNER;
      const x = e.x + Math.sin(a) * r;
      const z = e.z + Math.cos(a) * r;
      fx.put(
        'wndstroke',
        x,
        world.surface(x, z) + 0.09,
        z,
        0.17 * widthOf(whose),
        a + Math.PI / 2,
        4.5,
        color,
        alphaOf(whose),
        true,
        n & 1 ? 0.8 : 0.2,
        0.5,
      );
    }
    // And at the bow, from both sides of the arrow.
    if (whose === LINE_OTHER && fx.low) return;
    for (let n = -1; n <= 1; n += 2) {
      const aside = n * (1.25 - 0.9 * k);
      const bx = e.x + s.dx * 0.7;
      const bz = e.z + s.dz * 0.7;
      this.stroke(
        bx,
        e.y + 1.3,
        bz,
        bx - s.dx * 0.9 + s.dz * aside,
        e.y + 1.3 + n * 0.45 * (1 - k),
        bz - s.dz * 0.9 - s.dx * aside,
        0.14 * widthOf(whose),
        color,
        alphaOf(whose),
        0.15 + 0.35 * k,
      );
    }
  }

  private drawOut(s: Shot, whose: number): void {
    const { now } = this.ctx;
    const k = Math.min(1, Math.max(0, now - s.t0) / s.dur);
    const dx = s.x1 - s.x0;
    const dz = s.z1 - s.z0;
    const long = Math.max(0.01, Math.sqrt(dx * dx + dz * dz));
    const x = s.x0 + dx * k;
    const z = s.z0 + dz * k;
    // The sim's arrow lifts and settles a little on its way.
    const y = s.y + 0.45 * Math.sin(Math.PI * k) - 0.25 * k;
    const ux = dx / long;
    const uz = dz / long;
    const half = (WIDE[s.kind] as number) * widthOf(whose);
    const body = half * (TALL[s.kind] as number);
    this.arrow(x, y, z, Math.atan2(dx, dz), 0, s.kind, whose, s.kind === FOLD ? CREASED : 0.06, 1, s.seed);
    const behind = Math.min(long * k, s.kind === LONG ? 5 : s.kind === PIERCE ? 3.6 : 2.2);
    if (behind < 0.5) return;
    const color = faceOf(whose);
    const alpha = alphaOf(whose) * 0.9;
    const hx = x - ux * body * 0.7;
    const hz = z - uz * body * 0.7;
    if (s.kind === FOLD) {
      this.stroke(hx, y, hz, hx - ux * behind, y, hz - uz * behind, half * 0.7, color, alpha, 0.5);
      return;
    }
    if (whose === LINE_OTHER && this.ctx.host.view.fx.low) return;
    const apart = s.kind === LONG ? 0.5 : 0.33;
    for (let n = -1; n <= 1; n += 2) {
      const sx = hx + uz * apart * n + ux * 0.5;
      const sz = hz - ux * apart * n + uz * 0.5;
      this.stroke(sx, y, sz, sx - ux * behind, y, sz - uz * behind, half * 0.65, color, alpha, 0.5);
    }
  }

  /** It hangs at the far end, folded up and turned to its archer, and trembles before it goes. */
  private drawHang(s: Shot, e: PencilEntity, whose: number): void {
    const { now, host } = this.ctx;
    const { fx, world } = host.view;
    const wait = now - s.t0;
    const held = (this.wait[s.fork] as number) > 3;
    const left = s.due - now;
    const soon = held ? 0 : 1 - Math.min(1, Math.max(0, left) / WARN_S);
    const shake = soon * Math.sin(now * 46) * 0.2;
    const x = s.x1;
    const z = s.z1;
    const y = s.y - 0.25 + 0.11 * Math.sin(now * 4.5 + s.seed * 6) * Math.min(1, wait * 3);
    const yaw = Math.atan2(e.x - x, e.z - z);
    const alpha = Math.min(1, Math.max(0, s.until - now) / 0.2);
    const fold = CREASED + (1 - CREASED) * Math.min(1, wait / FOLD_UP_S);
    this.arrow(x, y, z, yaw + shake, 0.16 * Math.sin(now * 3 + s.seed * 9) + shake, FOLD, whose, fold, alpha, s.seed);
    // The air that holds it up, turning under it.
    const color = faceOf(whose);
    const ground = world.surface(x, z) + 0.09;
    const spin = now * (3 + 6 * soon);
    for (let n = 0; n < (whose === LINE_OTHER ? 1 : 2); n++) {
      const a = spin + n * Math.PI;
      fx.put(
        'wndstroke',
        x + Math.sin(a) * 0.55,
        ground,
        z + Math.cos(a) * 0.55,
        0.14 * widthOf(whose),
        a + Math.PI / 2,
        3.8,
        color,
        alpha * alphaOf(whose),
        true,
        0.8,
        0.5,
      );
    }
    // Where it will come: the player's own aims it with its legs, and an enemy's is a danger. A stranger's is nobody's.
    if (whose === LINE_OTHER) return;
    const lx = e.x - x;
    const lz = e.z - z;
    const long = Math.sqrt(lx * lx + lz * lz);
    if (long < 2.2) return;
    const ux = lx / long;
    const uz = lz / long;
    const to = e.y + 1.1;
    const show = whose === LINE_FOE ? 0.9 : 0.65 + 0.35 * soon;
    this.dash(
      x + ux,
      y + (to - y) / long,
      z + uz,
      e.x - ux * 0.8,
      to,
      e.z - uz * 0.8,
      0.07 * widthOf(whose),
      color,
      show * alpha,
      now * (1.2 + 2 * soon),
    );
  }

  /** It unfolds and flies home along the dotted line, to where its archer stood as it turned. */
  private drawBack(s: Shot, whose: number): void {
    const { now, host } = this.ctx;
    const age = now - s.t0;
    const k = Math.min(1, age / s.dur);
    const dx = s.x1 - s.x0;
    const dz = s.z1 - s.z0;
    const long = Math.max(0.01, Math.sqrt(dx * dx + dz * dz));
    const ux = dx / long;
    const uz = dz / long;
    const x = s.x0 + dx * k;
    const z = s.z0 + dz * k;
    const y = s.y + 0.45 * Math.sin(Math.PI * k) - 0.25 * k;
    const color = faceOf(whose);
    if (long > 1) {
      const end = host.view.world.surface(s.x1, s.z1) + 1;
      this.dash(s.x0, s.y - 0.2, s.z0, s.x1, end, s.z1, 0.085 * widthOf(whose), color, alphaOf(whose), now * 3);
    }
    const unfold = Math.min(1, age / Math.min(UNFOLD_S, s.dur * 0.7));
    this.arrow(x, y, z, Math.atan2(dx, dz), 0, FOLD, whose, 1 - unfold, 1, s.seed);
    const behind = Math.min(long * k, 2.6);
    if (behind < 0.5 || (whose === LINE_OTHER && host.view.fx.low)) return;
    const half = (WIDE[FOLD] as number) * widthOf(whose);
    const hx = x - ux * half * 2.6;
    const hz = z - uz * half * 2.6;
    for (let n = -1; n <= 1; n += 2) {
      const sx = hx + uz * 0.3 * n;
      const sz = hz - ux * 0.3 * n;
      this.stroke(sx, y, sz, sx - ux * behind, y, sz - uz * behind, half * 0.6, color, alphaOf(whose) * 0.85, 0.5);
    }
  }

  /** The long stroke a straight arrow leaves in the air. */
  private drawWake(s: Shot, whose: number): void {
    const k = Math.min(1, (this.ctx.now - s.t0) / WAKE_S);
    const half = (s.kind === LONG ? 0.3 : 0.2) * widthOf(whose) * (1 - 0.5 * k);
    const y1 = s.y - 0.25;
    this.stroke(s.x1, y1, s.z1, s.x0, s.y, s.z0, half, faceOf(whose), alphaOf(whose) * (1 - k * k), 0.5);
  }

  private drawRuns(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx, camera } = host.view;
    for (let i = 0; i < RUNS; i++) {
      const r = this.runs[i] as Run;
      const e = this.keeper(r);
      if (!e || now < r.from) continue;
      // Which way the runner goes, from the places sampled: its facing says nothing of it.
      const dt = now - r.at;
      if (dt >= 0.05) {
        const vx = (e.x - r.x) / dt;
        const vz = (e.z - r.z) / dt;
        const v = Math.sqrt(vx * vx + vz * vz);
        // Faster than any run is a jump of the place.
        const goes = v > 1 && v < 30;
        if (goes) {
          const hx = r.hx + (vx / v - r.hx) * 0.55;
          const hz = r.hz + (vz / v - r.hz) * 0.55;
          const h = Math.sqrt(hx * hx + hz * hz);
          r.hx = h > 0.1 ? hx / h : vx / v;
          r.hz = h > 0.1 ? hz / h : vz / v;
        }
        r.move += ((goes ? 1 : 0) - r.move) * 0.35;
        r.x = e.x;
        r.z = e.z;
        r.at = now;
      }
      const whose = host.whose(r.actor);
      if (this.far(whose, hero, e.x, e.z)) continue;
      const color = faceOf(whose);
      const last = Math.min(1, (r.until - now) / 0.4);
      const first = whose === LINE_OTHER && fx.low ? 2 : 0;
      for (let n = first; n < SIDE.length; n++) {
        const phase = (now * 1.5 + n * 0.37 + r.seed) % 1;
        const long = (LENGTH[n] as number) * (0.6 + 0.4 * r.move);
        const side = SIDE[n] as number;
        const x = e.x + r.hz * side - r.hx * 0.12;
        const z = e.z - r.hx * side - r.hz * 0.12;
        const y = e.y + e.lift + (HIGH[n] as number);
        // It trails the way run, and curls up behind the one who stands.
        const tx = x - r.hx * long;
        const tz = z - r.hz * long;
        const ty = y + 0.18 + 0.55 * (1 - r.move);
        this.stroke(
          x,
          y,
          z,
          tx,
          ty,
          tz,
          (n === 2 ? 0.17 : 0.15) * widthOf(whose),
          color,
          alphaOf(whose) * last,
          0.22 + 0.7 * phase,
          camera.pos as ArrayLike<number>,
        );
      }
    }
  }

  /** Hundred Arrows: the air that turns about the archer and at the edge of what it rains on, and the arrows. */
  private drawVolleys(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx, world } = host.view;
    for (let i = 0; i < VOLLEYS; i++) {
      const v = this.volleys[i] as Volley;
      const e = this.keeper(v);
      if (!e || now < v.from) continue;
      const whose = host.whose(v.actor);
      if (this.far(whose, hero, e.x, e.z)) continue;
      const radius = story.SKILLS[HUNDRED_ROW]?.params['radius'] ?? 10;
      const color = faceOf(whose);
      const alpha = alphaOf(whose) * Math.min(1, (now - v.from) * 5, (v.until - now) * 3);
      const thin = whose === LINE_OTHER && fx.low;
      for (let n = 0; n < RIM + INNER; n++) {
        const rim = n < RIM;
        if (thin && !rim) break;
        const a = rim ? (n * Math.PI * 2) / RIM + now * 0.45 : (n * Math.PI * 2) / INNER - now * 2.6;
        const r = rim ? radius : 2;
        const x = e.x + Math.sin(a) * r;
        const z = e.z + Math.cos(a) * r;
        // Head first the way it goes round.
        const rot = a + (rim ? Math.PI / 2 : -Math.PI / 2);
        const half = (rim ? 0.3 : 0.2) * widthOf(whose);
        fx.put('wndstroke', x, world.surface(x, z) + 0.1, z, half, rot, rim ? 8 : 4.5, color, alpha, true, 0.8, 0.5);
      }
      if (now >= v.next) {
        v.next = now + (whose === LINE_OWN ? 0.1 : 0.2);
        const a = Math.random() * Math.PI * 2;
        const r = Math.sqrt(0.04 + Math.random() * 0.8) * radius;
        this.drop(v.actor, null, e.x + Math.sin(a) * r, e.z + Math.cos(a) * r);
      }
    }
  }

  private drawFalls(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx, world } = host.view;
    for (let i = 0; i < FALLS; i++) {
      const f = this.falls[i] as Fall;
      if (!f.used) continue;
      if (now >= f.until) {
        f.used = false;
        continue;
      }
      const foe = f.foe;
      const x = foe ? foe.x : f.x;
      const z = foe ? foe.z : f.z;
      const whose = host.whose(f.actor);
      if (this.far(whose, hero, x, z)) continue;
      const age = now - f.from;
      const k = Math.min(1, age / FALL_S);
      const floor = foe ? foe.y + foe.lift + foe.height * foe.scale * 0.85 : world.surface(x, z) + 0.45;
      const y = floor + FALL_FROM * (1 - k);
      const alpha = age < FALL_S ? 1 : 1 - (age - FALL_S) / STUCK_S;
      const lean = f.seed * 6.28;
      const half = 0.18 * widthOf(whose);
      const x1 = x + Math.sin(lean) * 0.5 * (1 - k);
      const z1 = z + Math.cos(lean) * 0.5 * (1 - k);
      fx.along('wndfold', x1, y, z1, half, 4.2, lean + Math.PI, -1.38, faceOf(whose), alpha * alphaOf(whose), 0, 0.12);
      if (k >= 1 || (whose === LINE_OTHER && fx.low)) continue;
      // The air it comes down through.
      this.stroke(x1, y + 0.55, z1, x1, y + 1.9, z1, half * 0.75, faceOf(whose), alphaOf(whose) * 0.8, 0.5);
    }
  }

  /** An upright particle cannot be both long and turned, so the strokes of a cut are quads along their own axes. */
  private drawCuts(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx, camera } = host.view;
    const side = Math.atan2(camera.right[0] as number, camera.right[2] as number);
    for (let i = 0; i < CUTS; i++) {
      const m = this.cuts[i] as Cut;
      if (!m.used) continue;
      if (now >= m.until) {
        m.used = false;
        continue;
      }
      const f = m.foe;
      let x = f ? f.x : m.x;
      const y = f ? f.y + f.lift + f.height * f.scale * 0.6 : m.y;
      let z = f ? f.z : m.z;
      const whose = host.whose(m.actor);
      if (this.far(whose, hero, x, z)) continue;
      if (f) {
        // A little toward the camera, or the figure swallows it.
        const cx = (camera.pos[0] as number) - x;
        const cz = (camera.pos[2] as number) - z;
        const k = (f.radius * f.scale + 0.3) / Math.max(1, Math.sqrt(cx * cx + cz * cz));
        x += cx * k;
        z += cz * k;
      }
      const half = m.half * widthOf(whose);
      const tilt = 0.45 + 0.3 * m.seed;
      const t = 0.08 + 0.9 * ((now - m.from) / CUT_S);
      for (let n = -1; n <= 1; n += 2) {
        fx.along('wndstroke', x, y, z, half, 4, side, n * tilt, faceOf(whose), alphaOf(whose), 0.8, t);
      }
    }
  }

  private drawEyes(hero: PencilEntity): void {
    const { now, host } = this.ctx;
    const { fx } = host.view;
    for (let i = 0; i < EYES; i++) {
      const m = this.eyes[i] as Mark;
      const e = this.keeper(m);
      if (!e || now < m.from) continue;
      const whose = host.whose(m.actor);
      if (this.far(whose, hero, e.x, e.z)) continue;
      const age = now - m.from;
      // Drawn larger as it opens.
      const pop = 1 + 0.7 * Math.max(0, 1 - age / 0.3);
      const size = (whose === LINE_OWN ? 0.5 : whose === LINE_FOE ? 0.58 : 0.38) * pop;
      fx.put(
        'wndeye',
        e.x,
        e.y + e.lift + e.height * e.scale + (whose === LINE_OWN ? 0.7 : 1.05),
        e.z,
        size,
        0,
        0.62,
        faceOf(whose),
        // A stranger's is small already: any paler and it is lost against a crown.
        whose === LINE_OTHER ? 0.8 : 1,
        false,
        m.seed,
        Math.min(0.99, age / Math.max(0.1, m.until - m.from)),
      );
    }
  }

  // -- quads -----------------------------------------------------------------------------------

  private arrow(
    x: number,
    y: number,
    z: number,
    yaw: number,
    pitch: number,
    kind: number,
    whose: number,
    fold: number,
    alpha: number,
    seed: number,
  ): void {
    // Folded up it is shorter.
    const tall = (TALL[kind] as number) - (kind === FOLD ? 0.7 * Math.max(0, fold - CREASED) : 0);
    this.ctx.host.view.fx.along(
      'wndfold',
      x,
      y,
      z,
      (WIDE[kind] as number) * widthOf(whose),
      tall,
      yaw,
      pitch,
      faceOf(whose),
      alpha * alphaOf(whose),
      seed,
      fold,
    );
  }

  /** A dotted line from (x0, y0, z0) marching to (x1, y1, z1). */
  private dash(
    x0: number,
    y0: number,
    z0: number,
    x1: number,
    y1: number,
    z1: number,
    half: number,
    color: Pencil,
    alpha: number,
    march: number,
  ): void {
    const flat = Math.sqrt((x1 - x0) ** 2 + (z1 - z0) ** 2);
    const long = Math.sqrt(flat * flat + (y1 - y0) ** 2);
    if (long < 0.3) return;
    this.ctx.host.view.fx.along(
      'wnddash',
      (x0 + x1) / 2,
      (y0 + y1) / 2,
      (z0 + z1) / 2,
      half,
      long / 2 / half,
      Math.atan2(x1 - x0, z1 - z0),
      Math.atan2(y1 - y0, flat),
      color,
      alpha,
      0,
      march % 1,
    );
  }

  /**
   * A stroke of air from its head at (x0, y0, z0) back to its tail at (x1, y1, z1), at the point `t` of its life. With
   * the camera's place its tail curls upward; without, to whichever side.
   */
  private stroke(
    x0: number,
    y0: number,
    z0: number,
    x1: number,
    y1: number,
    z1: number,
    half: number,
    color: Pencil,
    alpha: number,
    t: number,
    cam?: ArrayLike<number>,
  ): void {
    const dx = x0 - x1;
    const dz = z0 - z1;
    const flat = Math.sqrt(dx * dx + dz * dz);
    const long = Math.sqrt(flat * flat + (y0 - y1) ** 2);
    if (long < 0.3) return;
    const mx = (x0 + x1) / 2;
    const mz = (z0 + z1) / 2;
    // The quad's +x side is its axis crossed with the way to the camera (fx.js FX_VS).
    const up = cam ? dz * ((cam[0] as number) - mx) - dx * ((cam[2] as number) - mz) > 0 : dx > 0;
    this.ctx.host.view.fx.along(
      'wndstroke',
      mx,
      (y0 + y1) / 2,
      mz,
      half,
      long / 2 / half,
      Math.atan2(dx, dz),
      Math.atan2(y0 - y1, flat),
      color,
      alpha,
      up ? 0.8 : 0.2,
      t,
    );
  }
}

/** The params of the skill `key` with its upgrade `fork` (0 none); enhancements are not told. */
function forked(key: string, fork: number): Record<string, number> {
  const row = story.SKILLS[(content.SKILL_KEYS as readonly string[]).indexOf(key)];
  return applyChanges(row?.params ?? {}, fork > 0 ? (row?.upgrades[fork - 1] ?? []) : []);
}

const faceOf = (whose: number): Pencil => (whose === LINE_OWN ? TEAL : whose === LINE_FOE ? RED : TEAL_PALE);
/** Another's marks are thinner and paler, an enemy's heavier than one's own. */
const widthOf = (whose: number): number => (whose === LINE_OTHER ? 0.68 : whose === LINE_FOE ? 1.2 : 1);
const alphaOf = (whose: number): number => (whose === LINE_OTHER ? 0.65 : 1);
