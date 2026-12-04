// The marks of the class branches that last longer than a cast (docs/content/skill-effects.md §4.9, mmo.md §15.14): the
// tally over each foe written on, the fire lines on the ground, the barrier of a brace and the loaded waves. The tally
// comes with the owner words, a line from its own event (kind 50), a brace and a wave from casts and blasts.
//
// Every mark that is there is a held quad, put again each frame in the one effect program; what happens once takes a few
// particles. All records are made in the constructor: an event or a frame allocates nothing but a collected number's text.
// What a skill is, its params say (`cash`, `wave`, `pickUp`, the `brace` behaviour), so a new one needs no row here.
import { story } from '@repo/contract';
import { TALLIES_ON, TALLY_SLOTS, ZONE_OWNER } from '@repo/engine';
import {
  ELEMENT_FX,
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  FX_RESERVED,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  TALLY_FADING,
  TALLY_ON_ME,
  TALLY_TALL,
  type FxOpts,
  type Particle,
  type PencilEntity,
  type PencilView,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';
import { signal } from '@preact/signals';

const { RED, WHITE, GOLD, FLAME, ASH, CHAR } = FX_COLORS;
const FIRE = 1;
/** The point of its life a held shape is drawn at. */
const POSE = 0.5;

/** Lines kept at once; past it the one farthest from the hero that is not the hero's own goes. */
const LINES = 128;
/** How far from the hero lines are drawn. */
const LINE_RANGE = 48;
/** Tongues of flame along a line at the most, and the metres between two of them. */
const TONGUES = 6;
const TONGUE_GAP = 1.2;
/** A standing flame's height over its width. */
const FLAME_TALL = 1.9;
/** Beyond this many tongues on the screen, lines that are not the hero's and no danger get one each. */
const TONGUES_SEEN = 150;
/** Seconds in which a line is drawn on, and in which it burns down. */
const DRAW_ON_S = 0.25;
const BURN_DOWN_S = 1.6;
/** Seconds between two looks whether a line's owner is an enemy. */
const KIND_EVERY = 0.4;
/** Seconds a player who struck the hero stays an enemy for their lines. */
const FOE_S = 30;

/** The least height of a tally on the screen in CSS pixels, and its size in metres close up. */
const TALLY_PX = 38;
const TALLY_SIZE = 0.56;
/** Half a name plate, CSS pixels: a player's tally stands clear of it. */
const PLATE_PX = 54;
/** Metres the hero is past a foe before its tally changes sides. */
const SIDE_KEEP = 0.5;
/** The size a tally has at 1 to 4, from 5 and at 10: each step is a change of shape too (`tally`). */
const TIER_SCALE = [1, 1.15, 1.35] as const;
/** Seconds a tally is drawn larger after a stroke, and the cast that collects is looked for. */
const POP_S = 0.22;
const CASH_S = 1.3;
const FIVE = 5;
const FULL = 10;

/** Braces of other heroes kept at once, beside the own one. */
const BRACES = 8;
/** The boards of a barrier: their angles off the facing, how far out they stand, half their width, and tall. */
const BOARDS = [-1.02, -0.51, 0, 0.51, 1.02] as const;
const DOOR_OUT = 1.25;
const BOARD_HALF = 0.36;
const BOARD_TALL = 2.2;

/** Resource from the top at which the bar counts as full, and the share of life a brace takes off a heavy blow at least. */
const FULL_WITHIN = 3;
const HEAVY_CUT = 0.08;

/** The waves in flight, metres a second, and how far a blast may be from the wave it belongs to. */
const WAVES = 12;
const WAVE_SPEED = 17;
/** A take-up counts the own lines that go out this long after its cast. */
const TAKE_S = 1.2;
const LOADS_MAX = 4;

/** What a sound is asked for with: where it is, whether it is the hero's own, and 0 to 1 how big. */
export type Cue = (name: string, x: number, z: number, mine: boolean, weight: number) => void;

interface Line {
  used: boolean;
  actor: number;
  no: number;
  skill: number;
  element: number;
  fx: number;
  fz: number;
  tx: number;
  tz: number;
  r: number;
  from: number;
  until: number;
  kind: number;
  kindAt: number;
  seed: number;
  n: number;
  readonly y: Float32Array;
}

interface Brace {
  actor: number;
  skill: number;
  from: number;
  until: number;
  freeTo: number;
  caught: boolean;
  soaked: number;
}

interface Wave {
  actor: number;
  from: number;
  x: number;
  z: number;
  part: Particle | null;
}

/** What others wrote on the player, for the HUD; a new list only when something in it changed. */
export interface DebtOnMe {
  name: string;
  count: number;
  fading: boolean;
  /** Venom doses a Bramble keeps waiting, not Debt. */
  venom: boolean;
}

/** The tally of an avatar whose points are venom doses (a Strider's), drawn and heard by strider-bramble.ts. */
export interface DoseMarks {
  writtenBy(slot: number): boolean;
  /** The player's own doses on a foe grew. */
  wrote(foe: PencilEntity, count: number, before: number): void;
  /**
   * Some left the foe in `slot`: popped by a cash, landed as it stepped into something, or lapsed (`fading` says its
   * time was running out). The marks tell which.
   */
  popped(foe: PencilEntity, slot: number, count: number, cashed: boolean, fading: boolean): void;
  /** One frame's mark: over the foe the player dosed, or (`onMe`) over who dosed the player. */
  mark(
    over: PencilEntity,
    hero: PencilEntity,
    at: number,
    count: number,
    fading: boolean,
    pop: number,
    onMe: boolean,
  ): void;
}
export const debtsOnMe = signal<readonly DebtOnMe[]>([]);
/** Large waves the next swings throw: the mark on the Attack slot. -1 shows nothing. */
const NOTHING = -1;

export interface BranchHost {
  readonly view: PencilView;
  readonly slots: readonly (PencilEntity | null)[];
  /** A player the hero may be hurt by, as far as the client can tell. */
  enemy(slot: number): boolean;
  name(slot: number): string;
  /** The number of Debt collected, rising over where the foe stood. */
  collected(x: number, y: number, z: number, n: number): void;
  readonly doses: DoseMarks;
  readonly cue: Cue;
}

export class BranchFx {
  private now = 0;
  private ownId = -1;
  private maxHp = 1;
  private resource = 0;
  private maxResource = 0;
  private readonly lines: Line[] = [];
  private readonly braces: Brace[] = [];
  private readonly waves: Wave[] = [];
  /** The last skill each avatar slot cast, and when. */
  private readonly lastSkill = new Int16Array(128).fill(-1);
  private readonly lastAt = new Float64Array(128);
  // The tally: ours, and what others wrote on us.
  private readonly ids = new Int32Array(TALLY_SLOTS).fill(-1);
  private readonly counts = new Uint8Array(TALLY_SLOTS);
  private readonly fading = new Uint8Array(TALLY_SLOTS);
  private readonly popTo = new Float64Array(TALLY_SLOTS);
  /** Which side of its head each tally stands: -1 left, 1 right. */
  private readonly side = new Int8Array(TALLY_SLOTS + TALLIES_ON);
  private readonly nextIds = new Int32Array(TALLY_SLOTS).fill(-1);
  private readonly nextCounts = new Uint8Array(TALLY_SLOTS);
  private readonly nextFading = new Uint8Array(TALLY_SLOTS);
  private readonly nextPop = new Float64Array(TALLY_SLOTS);
  private readonly on = new Uint32Array(TALLIES_ON);
  private onLen = 0;
  /** Until when a player who struck the hero counts as an enemy, whatever the modes say. */
  private readonly foeTo = new Float64Array(128);
  private cashUntil = 0;
  private takeUntil = 0;
  private loads = 0;
  private loadsTo = 0;
  private readonly opts: FxOpts = {};

  constructor(private readonly host: BranchHost) {
    for (let i = 0; i < LINES; i++) {
      this.lines.push({
        used: false,
        actor: 0,
        no: 0,
        skill: 0,
        element: FIRE,
        fx: 0,
        fz: 0,
        tx: 0,
        tz: 0,
        r: 0.5,
        from: 0,
        until: 0,
        kind: LINE_OTHER,
        kindAt: 0,
        seed: 0,
        n: 0,
        y: new Float32Array(TONGUES + 1),
      });
    }
    for (let i = 0; i < BRACES; i++) {
      this.braces.push({ actor: -1, skill: 0, from: 0, until: 0, freeTo: 0, caught: false, soaked: 0 });
    }
    for (let i = 0; i < WAVES; i++) this.waves.push({ actor: -1, from: 0, x: 0, z: 0, part: null });
  }

  /** A new place: nothing of the old one is left. */
  reset(): void {
    for (let i = 0; i < LINES; i++) (this.lines[i] as Line).used = false;
    for (let i = 0; i < BRACES; i++) (this.braces[i] as Brace).actor = -1;
    for (let i = 0; i < WAVES; i++) (this.waves[i] as Wave).part = null;
    this.ids.fill(-1);
    this.counts.fill(0);
    this.onLen = 0;
    this.loads = 0;
    if (debtsOnMe.peek().length) debtsOnMe.value = [];
  }

  own(slot: number): void {
    this.ownId = slot;
  }

  /** A player the hero may be hurt by, or who struck the hero lately. */
  isFoe(slot: number): boolean {
    return this.host.enemy(slot) || this.now < (this.foeTo[slot] as number);
  }

  /** Swings that throw a large wave, for the Attack slot; -1 for none. */
  loaded(): number {
    return this.loads > 0 && this.now < this.loadsTo ? this.loads : NOTHING;
  }

  // -- the tally --------------------------------------------------------------------------------

  /** One owner frame. */
  owner(w: Uint32Array, maxHp: number, resource: number, maxResource: number): void {
    this.maxHp = Math.max(1, maxHp);
    this.maxResource = maxResource;
    this.repaid(resource);
    const head = w[ZONE_OWNER.TALLY] ?? 0;
    const mine = Math.min(TALLY_SLOTS, head & 0xff);
    let same = true;
    for (let i = 0; i < TALLY_SLOTS; i++) {
      const e = i < mine ? (w[ZONE_OWNER.TALLY + 1 + i] ?? 0) : 0;
      this.nextIds[i] = i < mine ? e & 0xffff : -1;
      this.nextCounts[i] = (e >>> 16) & 0x7f;
      this.nextFading[i] = e >>> 31;
      same =
        same &&
        this.nextIds[i] === this.ids[i] &&
        this.nextCounts[i] === this.counts[i] &&
        this.nextFading[i] === this.fading[i];
    }
    if (!same) this.tallied();
    this.writtenOnUs(w, Math.min(TALLIES_ON, (head >>> 8) & 0xff));
  }

  private tallied(): void {
    const cashing = this.now < this.cashUntil;
    const venom = this.host.doses.writtenBy(this.ownId);
    for (let i = 0; i < TALLY_SLOTS; i++) {
      const id = this.ids[i] as number;
      if (id < 0) continue;
      const was = this.counts[i] as number;
      const at = this.nextIds.indexOf(id);
      const left = at >= 0 ? (this.nextCounts[at] as number) : 0;
      if (left >= was) continue;
      if (venom) {
        const e = this.host.slots[id];
        if (e) this.host.doses.popped(e, id, was - left, cashing, this.fading[i] === 1);
      } else if (cashing) this.collect(id, was - left);
      else if (at < 0) this.lapse(id);
    }
    for (let i = 0; i < TALLY_SLOTS; i++) {
      const id = this.nextIds[i] as number;
      const was = id < 0 ? -1 : this.ids.indexOf(id);
      const before = was < 0 ? 0 : (this.counts[was] as number);
      const count = this.nextCounts[i] as number;
      this.nextPop[i] = was < 0 ? 0 : (this.popTo[was] as number);
      if (id < 0 || count <= before) continue;
      this.nextPop[i] = this.now + POP_S;
      const e = this.host.slots[id];
      if (!e) continue;
      if (venom) {
        this.host.doses.wrote(e, count, before);
        continue;
      }
      const tier = (before < FULL && count >= FULL) || (before < FIVE && count >= FIVE);
      const name = !tier ? 'debt:write' : count >= FULL ? 'debt:ten' : 'debt:five';
      this.host.cue(name, e.x, e.z, true, Math.min(1, count / FULL));
      if (tier) this.burst('spikes', e.x, e.y + this.over(e), e.z, count >= FULL ? 0.9 : 0.6, 0.2, RED, false);
    }
    this.ids.set(this.nextIds);
    this.counts.set(this.nextCounts);
    this.fading.set(this.nextFading);
    this.popTo.set(this.nextPop);
  }

  /** `n` was collected from the foe in slot `id`: its strokes come home, the more the larger. */
  private collect(id: number, n: number): void {
    const e = this.host.slots[id];
    const hero = this.host.slots[this.ownId];
    if (!e) return;
    const { fx } = this.host.view;
    const size = Math.min(1, n / FULL);
    const y = e.y + e.height * e.scale * 0.6;
    // The entry struck through. A turned quad is stretched after its turn: across is a quarter turn, then flat.
    this.burst('strike', e.x, y, e.z, 0.7 + 0.7 * size, 0.45, RED, false, Math.PI / 2, 0.16);
    this.burst('ring', e.x, e.y + 0.09, e.z, 0.9 + 1.7 * size, 0.4, RED, true);
    if (n >= FIVE) this.burst('sheet', e.x, y + 0.5, e.z, 0.5 + 0.3 * size, 0.7, WHITE, false);
    if (n >= FULL) this.burst('spikes', e.x, y, e.z, 1.7, 0.28, RED, false);
    if (hero) {
      const dx = hero.x - e.x;
      const dz = hero.z - e.z;
      const strokes = Math.min(FULL, n);
      for (let i = 0; i < strokes; i++) {
        const o = this.options(0.09 + 0.03 * size, 0.42, RED);
        const side = (i / Math.max(1, strokes - 1) - 0.5) * 2;
        o.vx = dx / 0.42 - dz * side * 0.5;
        o.vz = dz / 0.42 + dx * side * 0.5;
        o.vy = 1.6;
        o.gravity = 7;
        o.aspect = 3.4;
        fx.spawn('strike', e.x, y, e.z, o, FX_NORMAL);
      }
    }
    this.host.collected(e.x, e.y + e.height * e.scale + 0.4, e.z, n);
    this.host.cue('debt:collect', e.x, e.z, true, size);
    if (n >= FIVE) fx.shake(0.06 + 0.1 * size);
  }

  private lapse(id: number): void {
    const e = this.host.slots[id];
    if (!e || e.dead) return;
    const o = this.options(0.08, 0.5, RED);
    o.gravity = 8;
    for (let i = 0; i < 3; i++) {
      o.vx = (i - 1) * 0.5;
      this.host.view.fx.spawn('mote', e.x, e.y + this.over(e), e.z, o, FX_DECOR);
    }
    this.host.cue('debt:lapse', e.x, e.z, true, 0);
  }

  private writtenOnUs(w: Uint32Array, len: number): void {
    let same = len === this.onLen;
    for (let i = 0; i < len; i++) {
      const e = w[ZONE_OWNER.TALLY + 1 + TALLY_SLOTS + i] ?? 0;
      same = same && e === this.on[i];
      this.on[i] = e;
    }
    if (same) return;
    this.onLen = len;
    const list: DebtOnMe[] = [];
    for (let i = 0; i < len; i++) {
      const e = this.on[i] as number;
      const count = (e >>> 16) & 0x7f;
      // An entry without points is a Red-Pen's corrections: no Debt.
      if (count === 0) continue;
      const writer = e & 0xffff;
      const venom = this.host.doses.writtenBy(writer);
      list.push({ name: this.host.name(writer), count, fading: e >>> 31 === 1, venom });
    }
    list.sort((a, b) => b.count - a.count);
    const more = list.length > debtsOnMe.peek().length;
    const debts = list.some((d) => !d.venom);
    debtsOnMe.value = list;
    const hero = this.host.slots[this.ownId];
    if (more && hero) this.host.cue(debts ? 'debt:onme' : 'bramble:dose', hero.x, hero.z, true, 0.5);
  }

  /** How far over a figure's feet its tally stands. */
  private over(e: PencilEntity): number {
    return e.height * e.scale + e.lift + 0.62;
  }

  /**
   * `at` names the mark, so that it stays on its side of the head. `out` is 1 for the side away from the hero, -1 for
   * the other (a player who owes and is owed has one on each).
   */
  private tally(
    e: PencilEntity,
    hero: PencilEntity,
    at: number,
    code: number,
    count: number,
    pop: number,
    out: number,
  ): void {
    const view = this.host.view;
    const tier = count >= FULL ? 2 : count >= FIVE ? 1 : 0;
    const cam = view.camera;
    const dx = e.x - (cam.pos[0] as number);
    const dy = e.y + 1.5 - (cam.pos[1] as number);
    const dz = e.z - (cam.pos[2] as number);
    const dist = Math.sqrt(dx * dx + dy * dy + dz * dz);
    // Never smaller than a thumb's eye can count, on a phone's short screen too.
    const metres = (dist * 2 * (cam.tan[1] as number)) / Math.max(1, view.renderer.size.cssH);
    const base = Math.max(TALLY_SIZE, (TALLY_PX * metres) / (2 * TALLY_TALL));
    const size = base * (TIER_SCALE[tier] as number) * (1 + 0.35 * pop);
    // Beside the head, for the damage numbers rise over it, and on the side away from the hero.
    const hx = (hero.x - e.x) * (cam.right[0] as number) + (hero.z - e.z) * (cam.right[2] as number);
    if (hx > SIDE_KEEP) this.side[at] = -1;
    else if (hx < -SIDE_KEEP || this.side[at] === 0) this.side[at] = 1;
    const clear = e.kind === 'player' ? PLATE_PX * metres : e.radius * 0.6 + 0.1;
    const side = out * (this.side[at] as number) * (clear + size);
    const x = e.x + (cam.right[0] as number) * side;
    const z = e.z + (cam.right[2] as number) * side;
    const y = e.y + this.over(e) + size * TALLY_TALL - 0.45;
    view.fx.put('tally', x, y, z, size, 0, TALLY_TALL, RED, 1, false, 0.3, code);
  }

  // -- the fire lines ---------------------------------------------------------------------------

  /** Event kind 50: a line was laid or told again, or (no time left) taken up. */
  placed(actor: number, skill: number, x: number, z: number, a: number, b: number, value: number, hz: number): void {
    const left = (value & 0xffff) / hz;
    const no = (value >>> 16) & 3;
    const mine = actor === this.ownId;
    let l = this.lineOf(actor, no);
    if (left <= 0) {
      if (!l) return;
      l.used = false;
      this.taken(l);
      return;
    }
    const known = l !== null && Math.abs(l.fx - x) < 0.2 && Math.abs(l.fz - z) < 0.2 && Math.abs(l.tx - a) < 0.2;
    if (!l) l = this.freeLine();
    if (!l) return;
    l.until = this.now + left;
    if (known) return;
    l.used = true;
    l.actor = actor;
    l.no = no;
    l.skill = skill;
    l.element = (value >>> 18) & 7;
    l.r = ((value >>> 21) & 0xff) / 10;
    l.fx = x;
    l.fz = z;
    l.tx = a;
    l.tz = b;
    l.from = this.now;
    l.kindAt = 0;
    l.seed = ((actor * 7 + no * 3) % 17) / 17;
    const long = Math.sqrt((a - x) * (a - x) + (b - z) * (b - z));
    l.n = Math.max(1, Math.min(TONGUES, Math.round(long / TONGUE_GAP)));
    for (let i = 0; i < l.n; i++) {
      const f = (i + 0.5) / l.n;
      l.y[i] = this.host.view.world.surface(x + (a - x) * f, z + (b - z) * f);
    }
    l.y[TONGUES] = this.host.view.world.surface((x + a) / 2, (z + b) / 2);
    // One told again to somebody who came near is not being laid.
    const content = story.SKILLS[skill]?.params['lineDur'] ?? left;
    if (left < content - 0.5) l.from = this.now - DRAW_ON_S;
    else this.host.cue('oath:line', (x + a) / 2, (z + b) / 2, mine, 0.5);
  }

  private lineOf(actor: number, no: number): Line | null {
    for (let i = 0; i < LINES; i++) {
      const l = this.lines[i] as Line;
      if (l.used && l.actor === actor && l.no === no) return l;
    }
    return null;
  }

  private freeLine(): Line | null {
    const hero = this.host.slots[this.ownId];
    let far: Line | null = null;
    let most = -1;
    for (let i = 0; i < LINES; i++) {
      const l = this.lines[i] as Line;
      if (!l.used) return l;
      if (l.actor === this.ownId) continue;
      const d = hero ? (l.fx - hero.x) ** 2 + (l.fz - hero.z) ** 2 : 0;
      if (d > most) {
        most = d;
        far = l;
      }
    }
    return far;
  }

  /** A line was taken up: its flames go to whoever took them. */
  private taken(l: Line): void {
    const mine = l.actor === this.ownId;
    const taker = this.host.slots[l.actor];
    const { fx } = this.host.view;
    for (let i = 0; i < l.n; i++) {
      const f = (i + 0.5) / l.n;
      const x = l.fx + (l.tx - l.fx) * f;
      const z = l.fz + (l.tz - l.fz) * f;
      const o = this.options(0.3, 0.35, FLAME);
      o.aspect = 1.6;
      if (taker) {
        o.vx = (taker.x - x) / 0.35;
        o.vz = (taker.z - z) / 0.35;
        o.vy = 1.5;
      }
      o.grow = -0.4;
      fx.spawn('pyre', x, (l.y[i] as number) + 0.4, z, o, mine ? FX_NORMAL : FX_DECOR);
    }
    const mx = (l.fx + l.tx) / 2;
    const mz = (l.fz + l.tz) / 2;
    const o = this.options(l.r, 1.2, CHAR);
    o.ground = true;
    o.alpha = 0.45;
    o.rot = Math.atan2(l.tx - l.fx, l.tz - l.fz);
    o.aspect = this.length(l) / 2 / l.r;
    fx.spawn('inkblot', mx, (l.y[TONGUES] as number) + 0.07, mz, o, FX_DECOR);
    this.host.cue('oath:take', mx, mz, mine, 0.5);
    if (mine && this.now < this.takeUntil) {
      this.loads = Math.min(LOADS_MAX, (this.now < this.loadsTo ? this.loads : 0) + 1);
      const keep = story.SKILLS[this.lastSkill[this.ownId] ?? -1]?.params['waveKeep'] ?? 10;
      this.loadsTo = this.now + keep;
    }
  }

  private length(l: Line): number {
    return Math.max(l.r, Math.sqrt((l.tx - l.fx) ** 2 + (l.tz - l.fz) ** 2));
  }

  private kindOf(l: Line): number {
    if (l.actor === this.ownId) return LINE_OWN;
    if (this.now >= l.kindAt) {
      l.kindAt = this.now + KIND_EVERY;
      l.kind = this.isFoe(l.actor) ? LINE_FOE : LINE_OTHER;
    }
    return l.kind;
  }

  private drawLines(hero: PencilEntity): void {
    const { fx } = this.host.view;
    const low = fx.low;
    let tongues = 0;
    for (let i = 0; i < LINES; i++) {
      const l = this.lines[i] as Line;
      if (!l.used) continue;
      const left = l.until - this.now;
      if (left <= 0) {
        l.used = false;
        continue;
      }
      const mx = (l.fx + l.tx) / 2;
      const mz = (l.fz + l.tz) / 2;
      const d2 = (mx - hero.x) ** 2 + (mz - hero.z) ** 2;
      if (d2 > LINE_RANGE * LINE_RANGE) continue;
      const kind = this.kindOf(l);
      const on = Math.min(1, (this.now - l.from) / DRAW_ON_S);
      const burns = Math.min(0.98, left / BURN_DOWN_S);
      const long = this.length(l);
      const rot = Math.atan2(l.tx - l.fx, l.tz - l.fz);
      // Drawn from its own end on.
      const half = (long / 2) * on;
      const cx = l.fx + ((l.tx - l.fx) / 2) * on;
      const cz = l.fz + ((l.tz - l.fz) / 2) * on;
      // A drawn edge needs some width to be seen; the crossing itself is the true width.
      const wide = Math.max(0.45, l.r);
      const color = kind === LINE_FOE ? RED : kind === LINE_OWN ? FLAME : ASH;
      fx.put(
        'fireline',
        cx,
        (l.y[TONGUES] as number) + 0.08,
        cz,
        wide,
        rot,
        Math.max(1, half / wide),
        color,
        kind === LINE_OTHER ? 0.6 : 1,
        true,
        l.seed,
        kind + burns,
      );
      // The flames: all of them on the own and on a danger, fewer on the rest of a crowd.
      const full = kind !== LINE_OTHER;
      const step = full ? 1 : low || tongues > TONGUES_SEEN || d2 > 625 ? l.n : 2;
      const size = kind === LINE_OTHER ? 0.2 : 0.32;
      const flame = kind === LINE_OTHER ? ASH : (ELEMENT_FX[l.element] ?? FLAME);
      for (let k = full ? 0 : step >> 1; k < l.n; k += step) {
        const f = (k + 0.5) / l.n;
        if (f > on || (k + 0.5) / l.n > burns * 1.3) continue;
        const bob = 1 + 0.14 * Math.sin(this.now * 7 + k * 2.1 + l.seed * 20);
        const x = l.fx + (l.tx - l.fx) * f;
        const z = l.fz + (l.tz - l.fz) * f;
        const tall = FLAME_TALL * bob;
        const y = (l.y[k] as number) + size * tall * 0.92;
        const seed = (l.seed + k * 0.37) % 1;
        if (!fx.put('pyre', x, y, z, size, 0, tall, flame, full ? 1 : 0.6, false, seed, POSE)) return;
        tongues++;
      }
    }
  }

  // -- what casts, blows and blasts do ----------------------------------------------------------

  /** Any avatar's cast of `skill`. */
  cast(c: SkillCastFx, skill: number): void {
    const p = story.SKILLS[skill]?.params;
    if (!p || c.actor >= 128) return;
    this.lastSkill[c.actor] = skill;
    this.lastAt[c.actor] = this.now + c.delay;
    this.endBrace(c.actor);
    if (c.behavior === 'brace') this.brace(c, skill, p);
    if (!c.own) return;
    if ((p['cash'] ?? 0) > 0) this.cashUntil = this.now + c.delay + CASH_S;
    if ((p['pickUp'] ?? 0) > 0) this.takeUntil = this.now + TAKE_S;
    if ((p['wave'] ?? 0) > 0 && this.loads > 0) this.loads--;
  }

  /** A blow on somebody: one of `fire` beside a line of its striker is the line's burst. */
  struck(actor: number, other: number, element: number, dot: boolean, value: number, soaked: number): void {
    this.soak(other, dot, value, soaked);
    if (other === this.ownId && actor < 128) this.foeTo[actor] = this.now + FOE_S;
    const e = this.host.slots[other];
    if (!e || dot || actor >= 128) return;
    for (let i = 0; i < LINES; i++) {
      const l = this.lines[i] as Line;
      if (!l.used || l.actor !== actor || l.element !== element) continue;
      const long2 = (l.tx - l.fx) ** 2 + (l.tz - l.fz) ** 2;
      const f =
        long2 > 0 ? Math.max(0, Math.min(1, ((e.x - l.fx) * (l.tx - l.fx) + (e.z - l.fz) * (l.tz - l.fz)) / long2)) : 0;
      const x = l.fx + (l.tx - l.fx) * f;
      const z = l.fz + (l.tz - l.fz) * f;
      // A fifth of a second of walking past it, and the drawn place behind the true one.
      const reach = l.r + e.radius + 1.6;
      if ((e.x - x) ** 2 + (e.z - z) ** 2 > reach * reach) continue;
      const mine = actor === this.ownId;
      const y = this.host.view.world.surface(x, z);
      this.burst('pyre', x, y + (mine ? 1.2 : 0.85), z, mine ? 0.8 : 0.55, 0.4, FLAME, false, 0, 1.6);
      this.burst('crack', x, y + 0.08, z, 0.9, 0.5, CHAR, true);
      const o = this.options(0.15, 0.45, FLAME);
      o.gravity = 6;
      for (let k = 0; k < 5; k++) {
        o.vx = Math.cos(k * 1.26) * 2.2;
        o.vz = Math.sin(k * 1.26) * 2.2;
        o.vy = 2.6;
        this.host.view.fx.spawn('spark', x, y + 0.4, z, o, FX_DECOR);
      }
      this.host.cue('oath:cross', x, z, mine, 0.5);
      return;
    }
  }

  /** A blast of `actor`. True when it is drawn here: a brace's shove, or a wave. */
  blast(actor: number, x: number, z: number, r: number, element: number): boolean {
    const b = this.braceOf(actor);
    // Another blast of a braced hero (a burst of its gear) is not the shove: that one has the skill's radius.
    if (b && element === 0 && Math.abs(r - (story.SKILLS[b.skill]?.params['radius'] ?? r)) < 1.5) {
      this.shove(b, x, z, r);
      return true;
    }
    const skill = this.lastSkill[actor] ?? -1;
    const p = story.SKILLS[skill]?.params;
    if (!p || (p['wave'] ?? 0) <= 0 || element !== FIRE || this.now > (this.lastAt[actor] as number) + 0.6)
      return false;
    this.wave(actor, x, z, r, r > 1.5 * (p['waveWidth'] ?? 1));
    return true;
  }

  /** One of the blasts along a wave: the first sends the crest off, the others say how far it runs. */
  private wave(actor: number, x: number, z: number, r: number, large: boolean): void {
    const e = this.host.slots[actor];
    if (!e) return;
    let w: Wave | null = null;
    for (let i = 0; i < WAVES; i++) {
      const q = this.waves[i] as Wave;
      if (q.actor === actor && q.part && this.now - q.from < 0.12) {
        w = q;
        break;
      }
    }
    const { fx, world } = this.host.view;
    const fromX = w ? w.x : e.x;
    const fromZ = w ? w.z : e.z;
    const dx = x - fromX;
    const dz = z - fromZ;
    const d = Math.sqrt(dx * dx + dz * dz);
    const y = world.surface(x, z);
    if (w?.part) {
      w.part.max = Math.max(0.2, (d + r * 0.6) / WAVE_SPEED);
    } else if (d > 0.01) {
      const o = this.options(r * 1.25, Math.max(0.2, (d + r * 0.6) / WAVE_SPEED), FLAME);
      o.ground = true;
      o.rot = Math.atan2(dx, dz);
      o.vx = (dx / d) * WAVE_SPEED;
      o.vz = (dz / d) * WAVE_SPEED;
      const part = fx.spawn('wavecrest', fromX, world.surface(fromX, fromZ) + 0.12, fromZ, o, FX_NORMAL);
      w = this.freeWave();
      w.actor = actor;
      w.from = this.now;
      w.x = fromX;
      w.z = fromZ;
      w.part = part;
      this.host.cue('oath:wave', fromX, fromZ, actor === this.ownId, large ? 1 : 0.35);
      if (large && actor === this.ownId) fx.shake(0.1);
    }
    // What it leaves: standing flames, taller and twice as many after a large one.
    const o = this.options(large ? 0.5 : 0.28, large ? 0.75 : 0.45, FLAME);
    o.aspect = FLAME_TALL;
    const up = y + (o.size as number) * FLAME_TALL * 0.9;
    if (!large) {
      fx.spawn('pyre', x, up, z, o, FX_NORMAL);
      return;
    }
    const side = r * 0.55;
    const ux = d > 0.01 ? dx / d : 0;
    const uz = d > 0.01 ? dz / d : 1;
    fx.spawn('pyre', x - uz * side, up, z + ux * side, o, FX_NORMAL);
    fx.spawn('pyre', x + uz * side, up, z - ux * side, o, FX_NORMAL);
  }

  private freeWave(): Wave {
    let oldest = this.waves[0] as Wave;
    for (let i = 1; i < WAVES; i++) {
      const w = this.waves[i] as Wave;
      if (w.from < oldest.from) oldest = w;
    }
    return oldest;
  }

  // -- the brace --------------------------------------------------------------------------------

  private braceOf(actor: number): Brace | null {
    for (let i = 0; i < BRACES; i++) {
      const b = this.braces[i] as Brace;
      if (b.actor === actor && this.now < b.until) return b;
    }
    return null;
  }

  private endBrace(actor: number): void {
    const b = this.braceOf(actor);
    if (b) b.actor = -1;
  }

  private brace(c: SkillCastFx, skill: number, p: Readonly<Record<string, number>>): void {
    let b: Brace | null = null;
    for (let i = 0; i < BRACES; i++) {
      const q = this.braces[i] as Brace;
      if (q.actor < 0 || this.now >= q.until) b = q;
    }
    // Eight others brace at once: the hero's own still has its place.
    if (!b && c.own) b = this.braces[0] as Brace;
    if (!b) return;
    b.actor = c.actor;
    b.skill = skill;
    b.from = this.now;
    // A little past its end: the shove's blast says when that is.
    b.until = this.now + (p['duration'] ?? 2.5) + 0.35;
    b.freeTo = this.now + (p['free'] ?? 0);
    b.caught = false;
    b.soaked = 0;
    this.host.cue('door:up', c.x, c.z, c.own, 0.5);
  }

  /** The blow on a braced hero, read back to what the brace kept off it. */
  private soak(other: number, dot: boolean, value: number, soaked: number): void {
    const b = this.braceOf(other);
    if (!b || dot) return;
    const less = Math.min(0.95, story.SKILLS[b.skill]?.params['less'] ?? 0);
    const cut = value * (less / (1 - less));
    b.soaked += cut + soaked;
    // On a full bar nothing comes back to tell a caught blow by; its size does.
    const full = this.resource >= this.maxResource - FULL_WITHIN;
    if (other === this.ownId && full && cut >= HEAVY_CUT * this.maxHp) this.caught(b);
    const e = this.host.slots[other];
    if (!e) return;
    const x = e.x - Math.sin(e.yaw) * DOOR_OUT;
    const z = e.z + Math.cos(e.yaw) * DOOR_OUT;
    this.burst('spikes', x, e.y + 1, z, 0.55, 0.18, WHITE, false);
    this.host.cue('door:knock', e.x, e.z, other === this.ownId, this.share(b));
  }

  /** What a caught blow cost comes back at once, and more, as far as the bar has room. */
  private repaid(resource: number): void {
    const gain = resource - this.resource;
    this.resource = resource;
    const b = this.ownId >= 0 ? this.braceOf(this.ownId) : null;
    const gives = (b && story.SKILLS[b.skill]?.params['freeGen']) || 0;
    if (!b || gives <= 0) return;
    const full = resource >= this.maxResource - 0.5;
    if (gain >= gives * 0.75 || (full && gain >= FULL_WITHIN)) this.caught(b);
  }

  /** The own brace caught a heavy blow in its free time. */
  private caught(b: Brace): void {
    if (b.caught || this.now > b.freeTo + 0.25) return;
    b.caught = true;
    const e = this.host.slots[this.ownId];
    if (!e) return;
    const { fx } = this.host.view;
    const x = e.x - Math.sin(e.yaw) * DOOR_OUT;
    const z = e.z + Math.cos(e.yaw) * DOOR_OUT;
    this.burst('spikes', x, e.y + 1.1, z, 2.1, 0.32, GOLD, false);
    this.burst('shock', e.x, e.y + 0.09, e.z, 2.4, 0.4, GOLD, true);
    fx.light(x, e.y + 1.3, z, 6, 0.3);
    fx.shake(0.12);
    this.host.cue('door:free', e.x, e.z, true, 1);
  }

  /** How much of what the shove can give back is soaked, 0 to 1. Others' life is not known: the own stands for it. */
  private share(b: Brace): number {
    const most = (story.SKILLS[b.skill]?.params['soakMax'] ?? 0.6) * this.maxHp;
    return Math.min(1, b.soaked / Math.max(1, most));
  }

  private shove(b: Brace, x: number, z: number, r: number): void {
    const e = this.host.slots[b.actor];
    const mine = b.actor === this.ownId;
    const s = this.share(b);
    b.actor = -1;
    const { fx, world } = this.host.view;
    const y = world.surface(x, z);
    const yaw = e ? Math.atan2(-Math.sin(e.yaw), Math.cos(e.yaw)) : 0;
    const ux = Math.sin(yaw);
    const uz = Math.cos(yaw);
    let o = this.options(r * (0.75 + 0.6 * s), 0.35 + 0.15 * s, WHITE);
    o.ground = true;
    o.rot = yaw;
    // `fanAspect` of a quarter turn to each side.
    o.aspect = 1 + Math.PI / 20;
    fx.spawn('shockfan', x, y + 0.09, z, o, FX_NORMAL);
    // The boards fly out; the more was soaked, the farther and the more cracks they leave.
    const boards = 3 + Math.round(4 * s);
    for (let i = 0; i < boards; i++) {
      const turn = ((i + 0.5) / boards - 0.5) * 2.2;
      const dx = ux * Math.cos(turn) + uz * Math.sin(turn);
      const dz = uz * Math.cos(turn) - ux * Math.sin(turn);
      o = this.options(0.2 + 0.08 * s, 0.45, WHITE);
      o.vx = dx * (5 + 5 * s);
      o.vz = dz * (5 + 5 * s);
      o.vy = 2.5;
      o.gravity = 9;
      o.aspect = 2;
      fx.spawn('doorboard', x + dx, y + 1, z + dz, o, FX_NORMAL);
    }
    const cracks = Math.round(3 * s);
    for (let i = 0; i < cracks; i++) {
      const turn = (i - (cracks - 1) / 2) * 0.7;
      const dx = ux * Math.cos(turn) + uz * Math.sin(turn);
      const dz = uz * Math.cos(turn) - ux * Math.sin(turn);
      this.burst('crack', x + dx * r * 0.7, y + 0.08, z + dz * r * 0.7, 0.8 + 0.6 * s, 0.9, WHITE, true);
    }
    if (mine) fx.shake(0.06 + 0.22 * s);
    this.host.cue('door:shove', x, z, mine, s);
  }

  private drawBraces(): void {
    const { fx } = this.host.view;
    for (let i = 0; i < BRACES; i++) {
      const b = this.braces[i] as Brace;
      if (b.actor < 0) continue;
      const e = this.host.slots[b.actor];
      if (this.now >= b.until || !e || e.dead) {
        b.actor = -1;
        continue;
      }
      const up = Math.min(1, (this.now - b.from) / 0.12);
      const free = b.freeTo - this.now;
      const all = Math.max(0.01, b.freeTo - b.from);
      // Above 2 is the free time left, below it what is soaked (`doorboard`).
      const code = free > 0 && !b.caught ? 2 + (0.98 * free) / all : 0.98 * this.share(b);
      const mine = b.actor === this.ownId;
      const color = mine ? WHITE : ASH;
      const yaw = Math.atan2(-Math.sin(e.yaw), Math.cos(e.yaw));
      fx.put('doorfoot', e.x, e.y + 0.09, e.z, 1.95, yaw, 1, color, 1, true, 0.3, code);
      for (let k = 0; k < BOARDS.length; k++) {
        const a = yaw + (BOARDS[k] as number);
        const tall = BOARD_TALL * up;
        fx.along(
          'doorboard',
          e.x + Math.sin(a) * DOOR_OUT,
          e.y + BOARD_HALF * tall + 0.05,
          e.z + Math.cos(a) * DOOR_OUT,
          BOARD_HALF,
          tall,
          0,
          Math.PI / 2,
          color,
          1,
          0.13 + 0.19 * k,
          code,
        );
      }
    }
  }

  // -- the frame --------------------------------------------------------------------------------

  /** One frame, after the view has packed its particles: `hero` is the player's own figure. */
  draw(hero: PencilEntity, time: number): void {
    this.now = time;
    this.drawLines(hero);
    this.drawBraces();
    const { fx } = this.host.view;
    const venom = this.host.doses.writtenBy(this.ownId);
    for (let i = 0; i < TALLY_SLOTS; i++) {
      const id = this.ids[i] as number;
      const count = this.counts[i] as number;
      const e = id >= 0 ? this.host.slots[id] : null;
      if (!e || e.dead || count === 0) continue;
      const pop = Math.max(0, ((this.popTo[i] as number) - time) / POP_S);
      if (venom) this.host.doses.mark(e, hero, i, count, this.fading[i] === 1, pop, false);
      else this.tally(e, hero, i, count + (this.fading[i] ? TALLY_FADING : 0), count, pop, 1);
    }
    for (let i = 0; i < this.onLen; i++) {
      const w = this.on[i] as number;
      const e = this.host.slots[w & 0xffff];
      const count = (w >>> 16) & 0x7f;
      if (!e || e.dead || count === 0) continue;
      if (this.host.doses.writtenBy(w & 0xffff)) {
        this.host.doses.mark(e, hero, TALLY_SLOTS + i, count, w >>> 31 === 1, 0, true);
        continue;
      }
      const code = Math.min(20, count) + TALLY_ON_ME + (w >>> 31 ? TALLY_FADING : 0);
      const both = this.ids.indexOf(w & 0xffff) >= 0;
      this.tally(e, hero, TALLY_SLOTS + i, code, count, 0, both ? -1 : 1);
    }
    if (hero.dead) {
      this.loads = 0;
      return;
    }
    // Loaded waves burn round the hero's blade arm, one flame each.
    const loads = this.loaded();
    for (let i = 0; i < loads; i++) {
      const a = time * 2.4 + (i * Math.PI * 2) / loads;
      const x = hero.x + Math.sin(a) * 0.75;
      const z = hero.z + Math.cos(a) * 0.75;
      fx.put('pyre', x, hero.y + 1.25 + 0.1 * Math.sin(a * 2), z, 0.26, 0, FLAME_TALL, FLAME, 1, false, 0.2 * i, POSE);
    }
  }

  private options(size: number, life: number, color: FxOpts['color']): FxOpts {
    const o = this.opts;
    o.size = size;
    o.life = life;
    o.color = color;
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
    return o;
  }

  private burst(
    type: 'spikes' | 'strike' | 'ring' | 'sheet' | 'pyre' | 'crack' | 'shock',
    x: number,
    y: number,
    z: number,
    size: number,
    life: number,
    color: FxOpts['color'],
    ground: boolean,
    rot = 0,
    aspect = 1,
  ): void {
    const o = this.options(size, life, color);
    o.ground = ground;
    o.rot = rot;
    o.aspect = aspect;
    this.host.view.fx.spawn(type, x, y, z, o, FX_RESERVED);
  }
}
