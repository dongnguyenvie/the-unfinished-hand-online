// The class resource drawn in the world, for the player's own hero only: other heroes' resources are not in the
// snapshot (docs/content/skill-effects.md §5). The owner words set the state; every frame places the held quad again
// (`PencilFx.put`), and what happens once (a Barrier struck or gone, smoke while Overheated, a breath while Steady)
// takes a particle or two. The Glossator's written Words are held quads here too: no snapshot names them, so the page
// is kept from the hero's own casts and blasts, as `systems/glyphs.rs` writes and reads it. Nothing here allocates
// after the constructor.
import { content, story } from '@repo/contract';
import {
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  type FxGround,
  type FxOpts,
  type PencilEntity,
  type PencilFx,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import type { GearItem } from './economy';
import { type OwnPage, PAGE_GREEN } from './classes/gloss/gloss-kit';
import { type Word, WordPage, WORDS } from './word-page.ts';

const NONE = 0;
const BARRIER = 1;
const HEAT = 2;
const BREATH = 3;
const RAPPORT = 4;
const WET_INK = 5;
const COMPUTE = 6;
const KINDS: Record<string, number> = {
  warden: BARRIER,
  emberwright: HEAT,
  strider: BREATH,
  tamer: RAPPORT,
  glossator: WET_INK,
  cyborg: COMPUTE,
};

/** The point of its life a held shape is drawn at: complete, and not yet fading. */
const POSE = 0.5;
/** A held ring is drawn at three quarters of its size: 1.1 m around the boots. */
const BARRIER_RING = 1.47;
/** A Barrier this share of maximum life (an Iron Hide) is drawn at full strength. */
const BARRIER_FULL = 0.25;
/** Seconds between two puffs of smoke while Overheated. */
const SMOKE_EVERY = 0.4;
/**
 * The share of Breath from which a Strider is Steady; Fletcher's Patience lowers it by so much, and Precision caps it
 * (`systems/resource.rs` `steady_line`, content/aspects.json and key_passives.json).
 */
const STEADY_AT = 0.8;
const FLETCHER_LESS = 0.2;
const PRECISION_AT = 0.7;
/** Seconds Hawk's Eye and a Tumble hold a Strider Steady (skills.json `duration`, `steady`). */
const HAWKS_EYE = 8;
const TUMBLE_STEADY = 2;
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
/** Wet Ink drips and pools in five steps of the fill: a drop every `DRIP_EVERY - DRIP_STEP x step` seconds. */
const INK_STEPS = 5;
const DRIP_EVERY = 1.4;
const DRIP_STEP = 0.2;
/** A Word's radius when its skill has none (the Blank Page's `radius` is 2.4). */
const WORD_R = 2.4;
/** Drying ink soaks into the oldest Word: up to this share of its size, a little for each Wet Ink lost. */
const SOAK_MAX = 0.5;
const SOAK_STEP = 0.005;
/** Seconds Overclock lasts, and between its strokes. */
const OVERCLOCK = 10;
const OVERCLOCK_EVERY = 0.3;

/** The three inks of the basics in the order a page turns them, then the Word of Binding: element, hand, colour. */
const NIGHT = 0;
const BINDING = 3;
const INK_HAND = [0, 1, 2, 0] as const;
const INK_COLOR = [FX_COLORS.INDIGO, FX_COLORS.RED, FX_COLORS.ASH, FX_COLORS.INDIGO] as const;
/** Seconds a Word that was read waits for its blast. */
const READ_WAIT = 4;
/** Seconds after a Palimpsest's release until its first reading (its `delay`). */
const PALIMPSEST_READ = 0.6;

/** The radius of a skill's `radius` param: the Words it writes that mend are that wide. */
function radiusOf(skill: string): number {
  return story.SKILLS[(content.SKILL_KEYS as readonly string[]).indexOf(skill)]?.params['radius'] ?? WORD_R;
}

export class ResourceFx implements OwnPage {
  private readonly kind: number;
  /** A Scholiast passive: every Word the hero writes mends. */
  private scholiast = false;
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
  /** The effects' time of the last frame: what a cast or a blast between frames is timed by. */
  private now = 0;
  /** The share of Breath that makes Steady, and what it was worked out from. */
  private steadyShare = STEADY_AT;
  private breathShare = 0;
  private steadyTo = 0;
  private treeSeen: readonly number[] | null = null;
  private wornSeen: readonly (GearItem | null)[] | null = null;
  /** Wet Ink in `INK_STEPS`, and the next drop. */
  private wet = 0;
  private dripAt = 0;
  /** The ink the next written Word takes: Night, Fire and Iron in turn. */
  private turn = NIGHT;
  private readonly inked = new WordPage();
  private readonly words: readonly Word[] = this.inked.words;
  private written = 0;
  /** Compute: full at the last owner frame, a fill not yet flashed, and Overclock's strokes. */
  private full = true;
  private filled = false;
  private clockedTo = 0;
  private clockAt = 0;
  private readonly opts: FxOpts = {};
  private readonly classRow: number;

  constructor(heroClass: string) {
    this.kind = KINDS[heroClass] ?? NONE;
    this.classRow = (content.CLASS_KEYS as readonly string[]).indexOf(heroClass);
  }

  /** A new place: nothing written or running there is left. */
  reset(): void {
    this.inked.clear();
    this.turn = NIGHT;
    this.steadyTo = 0;
    this.clockedTo = 0;
    this.full = true;
    this.filled = false;
  }

  /** The player's own hero cast `skill` (fork 0, 1 `:a` or 2 `:b`), as `c` reports it. */
  cast(skill: string | undefined, fork: number, c: SkillCastFx, floor: FxGround): void {
    if (this.kind === RAPPORT) {
      // Bold Strokes spends all Rapport: the pawprints rush in to the hero.
      if (skill === 'bold_strokes') this.rushAsked = Math.max(RUSH_MIN, c.delay);
    } else if (this.kind === BREATH) {
      const held = skill === 'hawkseye' ? HAWKS_EYE : skill === 'tumble' ? TUMBLE_STEADY : 0;
      if (held > 0) this.steadyTo = Math.max(this.steadyTo, this.now + c.delay + held);
    } else if (this.kind === COMPUTE) {
      if (skill === 'overclock') this.clockedTo = this.now + c.delay + OVERCLOCK;
    } else if (this.kind === WET_INK && skill !== undefined) {
      this.inkCast(skill, fork, c, floor);
    }
  }

  /** A Word blast of the player's own at a point: the Word there that was read, or stepped on, goes off. */
  blast(fx: PencilFx, x: number, z: number, element: number): void {
    if (this.kind !== WET_INK) return;
    const hit = this.inked.setOff(x, z, element, this.now);
    if (hit) this.burst(fx, hit);
  }

  /** The player's own hero evaded or fell: a cast still winding up never writes or reads. */
  cutShort(): void {
    this.inked.cutShort(this.now);
  }

  private inkCast(skill: string, fork: number, c: SkillCastFx, floor: FxGround): void {
    const from = this.now + c.delay;
    this.inked.begin(from);
    const facing = Math.atan2(c.az - c.z, c.ax - c.x);
    // Which of the Words mend: the Blank Page's by its fork (Gentle Ink, Margin Note), the Scholiast's all of them.
    const r = radiusOf(skill);
    if (skill === 'write_word') {
      this.write(floor, c.ax, c.az, this.turn, 0.9, false, from, 20, 3, this.scholiast || fork === 2 ? r : 0);
      this.turn = (this.turn + 1) % BINDING;
    } else if (skill === 'word_mending') {
      this.write(floor, c.ax, c.az, BINDING, 1, false, from, 20, 3, this.scholiast || fork !== 2 ? r : 0);
    } else if (skill === 'footnote') {
      // Ibid. writes two, on a ring about the writer.
      const mend = this.scholiast ? r : 0;
      this.ring(floor, c, facing, fork === 1 ? 2 : 1, fork === 1 ? 1.6 : 0, BINDING, 0.8, true, from, 25, 3, mend);
    } else if (skill === 'turnpage' && fork === 1) {
      // Dog-Ear: halfway along the dash.
      const x = c.x + Math.cos(facing) * 3.5;
      const z = c.z + Math.sin(facing) * 3.5;
      this.write(floor, x, z, NIGHT, 0.7, false, from, 20, 3, this.scholiast ? r : 0);
    } else if (skill === 'palimpsest') {
      // It writes three, then reads the whole page twice; Layered Text writes none and reads three times.
      if (fork !== 1) this.ring(floor, c, facing, 3, 2, this.turn, 0.7, false, from, 20, WORDS, r);
      this.read(fork === 1 ? 3 : 2, from + PALIMPSEST_READ, false);
    } else if (skill === 'read_aloud') {
      // Echoing Voice: the page stays for one more reading.
      this.read(1, from, fork === 2);
    }
  }

  /** `count` Words on a ring of `r` about the writer, each in the next ink of the three after `ink`; `mend` as `write`. */
  private ring(
    floor: FxGround,
    c: SkillCastFx,
    facing: number,
    count: number,
    r: number,
    ink: number,
    size: number,
    step: boolean,
    from: number,
    life: number,
    cap: number,
    mend: number,
  ): void {
    let next = ink;
    for (let i = 0; i < count; i++) {
      const a = facing + (i / count) * Math.PI * 2;
      const out = count > 1 ? r : 0;
      this.write(floor, c.x + Math.cos(a) * out, c.z + Math.sin(a) * out, next, size, step, from, life, cap, mend);
      if (next !== BINDING) next = (next + 1) % BINDING;
    }
  }

  /** Writes one Word; past `cap` on the page, the oldest goes. `mend` is its radius when it mends, 0 when it does not. */
  private write(
    floor: FxGround,
    x: number,
    z: number,
    ink: number,
    size: number,
    step: boolean,
    from: number,
    life: number,
    cap: number,
    mend: number,
  ): void {
    let free: Word | null = null;
    let oldest: Word | null = null;
    let first: Word | null = null;
    let page = 0;
    for (let i = 0; i < WORDS; i++) {
      const w = this.words[i] as Word;
      if (!w.used) {
        free = w;
        continue;
      }
      if (!first || w.order < first.order) first = w;
      // What a reading took off the page does not count.
      if (w.reads > 0 && !w.keep) continue;
      page++;
      if (!oldest || w.order < oldest.order) oldest = w;
    }
    const w = page >= cap ? oldest : (free ?? first);
    if (!w) return;
    w.used = true;
    w.x = x;
    w.y = floor.surface(x, z) + 0.09;
    w.z = z;
    w.ink = ink;
    w.size = size;
    w.step = step;
    w.from = from;
    w.until = from + life;
    w.reads = 0;
    w.keep = false;
    w.spoken = false;
    w.flareTo = 0;
    w.order = this.written++;
    w.mend = mend > 0;
    w.r = mend;
    w.soak = 0;
  }

  /** The Blank Page's margin note: a mending Word under an ally, written `delay` seconds on (the Word of Binding's ink). */
  margin(floor: FxGround, x: number, z: number, r: number, delay: number): void {
    if (this.kind !== WET_INK) return;
    const from = this.now + delay;
    this.inked.begin(from);
    this.write(floor, x, z, BINDING, 1, false, from, 20, 3, r);
  }

  /** The radius of the own mending Word a blast of `element` at (x, z) would read; 0 for none. */
  mendingAt(x: number, z: number, element: number): number {
    if (this.kind !== WET_INK) return 0;
    const w = this.inked.peek(x, z, element, this.now);
    return w?.mend ? w.r : 0;
  }

  /** Drying ink soaks into the oldest own Word. */
  soak(amount: number): void {
    if (this.kind !== WET_INK) return;
    const w = this.oldestWord();
    if (w) w.soak = Math.min(SOAK_MAX, w.soak + amount * SOAK_STEP);
  }

  /** Where the oldest own Word lies, into `out`; false when the page is empty. */
  oldest(out: { x: number; y: number; z: number }): boolean {
    const w = this.oldestWord();
    if (!w) return false;
    out.x = w.x;
    out.y = w.y;
    out.z = w.z;
    return true;
  }

  private oldestWord(): Word | null {
    let oldest: Word | null = null;
    for (let i = 0; i < WORDS; i++) {
      const w = this.words[i] as Word;
      if (w.used && (!oldest || w.order < oldest.order)) oldest = w;
    }
    return oldest;
  }

  /** Every Word goes off `reads` times, the first at `at`; with `linger` one not yet read twice stays. */
  private read(reads: number, at: number, linger: boolean): void {
    for (let i = 0; i < WORDS; i++) {
      const w = this.words[i] as Word;
      if (!w.used) continue;
      w.reads = reads;
      w.keep = linger && !w.spoken;
      if (w.keep) w.spoken = true;
      else w.until = at + READ_WAIT;
      w.flareFrom = this.now;
      w.flareTo = at;
    }
  }

  /** A Word's quad bursts: sparks of its ink where it lay, and a Word of Binding's chains. */
  private burst(fx: PencilFx, w: Word): void {
    const o = this.opts;
    o.color = INK_COLOR[w.ink];
    o.gravity = 3;
    o.size = 0.14;
    o.life = 0.35;
    o.ground = false;
    o.vy = 1.8;
    for (let i = 0; i < 3; i++) {
      o.vx = Math.cos(i * 2.1) * 1.4;
      o.vz = Math.sin(i * 2.1) * 1.4;
      fx.spawn('spark', w.x, w.y + 0.4, w.z, o, FX_DECOR);
    }
    o.vx = 0;
    o.vz = 0;
    o.vy = 0;
    o.gravity = 0;
    if (w.ink !== BINDING) return;
    o.size = 0.5;
    o.life = 0.9;
    o.ground = true;
    fx.spawn('links', w.x, w.y, w.z, o, FX_NORMAL);
  }

  /**
   * What Steady's line is with the tree and the gear worn, and whether the Scholiast is taken. Worked out again only when
   * one of them changes.
   */
  build(tree: readonly number[], worn: readonly (GearItem | null)[]): void {
    if ((this.kind !== BREATH && this.kind !== WET_INK) || (tree === this.treeSeen && worn === this.wornSeen)) return;
    this.treeSeen = tree;
    this.wornSeen = worn;
    let share = STEADY_AT;
    for (let i = 0; i < worn.length; i++) {
      const aspect = worn[i]?.aspect;
      if (aspect !== undefined && content.ASPECT_KEYS[aspect] === 'fletcher') share = STEADY_AT - FLETCHER_LESS;
    }
    this.scholiast = false;
    const nodes = story.SKILL_TREES[this.classRow] ?? [];
    for (let i = 0; i < nodes.length; i++) {
      const n = nodes[i];
      if (n?.kind !== 'key' || (tree[i] ?? 0) <= 0) continue;
      const passive = content.KEY_PASSIVE_KEYS[n.id];
      if (passive === 'precision') share = Math.min(share, PRECISION_AT);
      if (passive === 'scholiast') this.scholiast = true;
    }
    this.steadyShare = share;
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
      this.breathShare = max > 0 ? resource / max : 0;
    } else if (this.kind === WET_INK) {
      this.wet = max > 0 && resource >= 1 ? Math.min(INK_STEPS, (resource / max) * INK_STEPS) : 0;
    } else if (this.kind === COMPUTE) {
      const full = max > 0 && resource >= max - 0.5;
      if (full && !this.full) this.filled = true;
      this.full = full;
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
    this.now = time;
    // The page outlives its writer: a death leaves the Words down, but cuts short a cast not yet released.
    if (this.kind === WET_INK) {
      if (hero.dead) this.cutShort();
      this.page(fx);
    }
    if (this.kind === NONE) return;
    if (hero.dead) {
      this.steadyTo = 0;
      this.clockedTo = 0;
      this.filled = false;
      return;
    }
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
      if (this.breathShare >= this.steadyShare - 1e-4 || time < this.steadyTo) this.steady(fx, hero, time);
    } else if (this.kind === WET_INK) {
      if (this.wet > 0) this.wetInk(fx, hero, time);
    } else if (this.kind === COMPUTE) {
      this.compute(fx, hero, time);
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

  /** The Words down, each a held quad; one being read swells until its reading. */
  private page(fx: PencilFx): void {
    const time = this.now;
    for (let i = 0; i < WORDS; i++) {
      const w = this.words[i] as Word;
      if (!w.used) continue;
      if (time >= w.until) w.used = false;
      else if (time >= w.from) this.word(fx, w, time);
    }
  }

  private word(fx: PencilFx, w: Word, time: number): void {
    let flare = 0;
    if (w.flareTo > 0) flare = Math.min(1, (time - w.flareFrom) / Math.max(0.05, w.flareTo - w.flareFrom));
    const seed = (w.order % 11) * 0.09;
    if (w.mend) {
      // A mending Word: its soft double ring at the radius that mends, which a reading thickens and never moves. Drying
      // ink grows it, as the server's Word grows.
      const r = w.r * (1 + w.soak);
      fx.put('pageword', w.x, w.y, w.z, r, 0, 1, PAGE_GREEN, 1, true, seed, 0.9 * flare);
      return;
    }
    const size = w.size * (1 + w.soak) * (1 + 0.2 * flare);
    const color = INK_COLOR[w.ink] as (typeof INK_COLOR)[number];
    // A \`word\`'s turn names its hand.
    fx.put('word', w.x, w.y, w.z, size, INK_HAND[w.ink] as number, 1, color, 0.85 + 0.15 * flare, true, seed, POSE);
  }

  /** A pool of ink under the hero, and a drop from the quill the more often the fuller it is. */
  private wetInk(fx: PencilFx, hero: PencilEntity, time: number): void {
    const size = 0.15 + 0.08 * this.wet;
    fx.put('inkblot', hero.x, hero.y + 0.075, hero.z, size, 0, 1, FX_COLORS.INDIGO, 0.5, true, 0.61, POSE);
    if (time < this.dripAt) return;
    this.dripAt = time + DRIP_EVERY - DRIP_STEP * this.wet;
    const o = this.opts;
    o.size = 0.08;
    o.life = 0.45;
    o.color = FX_COLORS.INDIGO;
    o.ground = false;
    o.vx = 0;
    o.vy = 0;
    o.gravity = 9;
    fx.spawn('mote', hero.x + Math.cos(hero.yaw) * 0.35, hero.y + 1.1, hero.z - Math.sin(hero.yaw) * 0.35, o, FX_DECOR);
    o.gravity = 0;
  }

  /** A flash of graph paper when Compute fills, and a quick stroke now and then while Overclock lasts. */
  private compute(fx: PencilFx, hero: PencilEntity, time: number): void {
    if (this.filled) {
      this.filled = false;
      this.once(fx, 'grid', hero, 0.09, 1, 0.4, FX_COLORS.CYAN, true, 0, FX_NORMAL);
    }
    if (time >= this.clockedTo || time < this.clockAt) return;
    this.clockAt = time + OVERCLOCK_EVERY;
    this.once(fx, 'streak', hero, 1.1, 0.18, 0.25, FX_COLORS.CYAN, false, -1.6, FX_DECOR);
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
    type: 'ripple' | 'spark' | 'puff' | 'grid' | 'streak',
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
