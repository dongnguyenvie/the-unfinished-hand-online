// What a skill cast leaves for later (docs/content/skill-effects.md §3.1): the stamps of its later phases, in a ring,
// and per avatar slot an on-hit window, a pulse window, a falls window, a chain window and an armed trap. Every record
// is made in the constructor, so a cast allocates nothing. The clock is the effects' own: it stands still during a hit
// pause, and so does everything waiting on it. What a stamp looks like is
// skill-vfx.ts's business; it hands this class the function that draws one.
import type { PencilFx } from './pencil-fx';
import type { PencilEntity } from './pencil-types';

/** Stamps that can wait at once. */
export const PENDING_MAX = 96;
/** On-hit windows: an avatar's wire id is its slot (sim/world zone `MAX_AVATARS`). */
const WINDOW_SLOTS = 128;
/** Monsters one cast can mark. */
const WINDOW_HITS = 8;
/** Monsters one pulse of a lasting skill can mark. */
const PULSE_HITS = 4;

/** What is dropped first when the ring is full: the lowest rank, then the oldest. */
export const RANK_WIND = 0;
export const RANK_IMPACT = 1;
export const RANK_RELEASE = 2;

/** One cast, as the zone reports it. The caller keeps one and fills it for every cast: nothing holds on to it. */
export interface SkillCastFx {
  /** Recipe number, from the `skillFxIndex` table. */
  recipe: number;
  /** Seconds from the cast to its release (the hit delay). */
  delay: number;
  behavior: string;
  /** Physical, fire, frost, storm, poison, shadow. */
  element: number;
  /** The skill's radius, 0 for none. */
  radius: number;
  /** The caster's avatar slot. */
  actor: number;
  /** The caster is the player's own hero. */
  own: boolean;
  /** The caster is in the player's party. */
  party: boolean;
  /** Metres from the player's hero to the caster. */
  dist: number;
  caster: PencilEntity | null;
  /** The figure the cast is aimed at, or null: a mark on the aim that follows stays on it. */
  target: PencilEntity | null;
  /** Where the caster stood, and the aim point. */
  x: number;
  z: number;
  ax: number;
  az: number;
}

export function newSkillCastFx(): SkillCastFx {
  return {
    recipe: 0,
    delay: 0,
    behavior: '',
    element: 0,
    radius: 0,
    actor: 0,
    own: false,
    party: false,
    dist: 0,
    caster: null,
    target: null,
    x: 0,
    z: 0,
    ax: 0,
    az: 0,
  };
}

export function copyCast(to: SkillCastFx, from: SkillCastFx): void {
  to.recipe = from.recipe;
  to.delay = from.delay;
  to.behavior = from.behavior;
  to.element = from.element;
  to.radius = from.radius;
  to.actor = from.actor;
  to.own = from.own;
  to.party = from.party;
  to.dist = from.dist;
  to.caster = from.caster;
  to.target = from.target;
  to.x = from.x;
  to.z = from.z;
  to.ax = from.ax;
  to.az = from.az;
}

interface PendingStamp {
  used: boolean;
  due: number;
  rank: number;
  order: number;
  /** Which phase of the recipe, and which of its stamps (-1: its scatter, -2: the release's camera shake). */
  phase: number;
  stamp: number;
  readonly cast: SkillCastFx;
}

interface HitWindow {
  from: number;
  to: number;
  left: number;
  readonly cast: SkillCastFx;
}

/** The window of a lasting skill: while it is open, the caster's hits are marked in pulses. */
interface PulseWindow {
  from: number;
  to: number;
  every: number;
  /** When the next pulse may start, and the marks left in the running one. */
  next: number;
  left: number;
  readonly cast: SkillCastFx;
}

/** What a cast leaves armed for later events: a trap's blast, the blasts that fall for it, the jumps of its chain. */
interface ArmedWindow {
  from: number;
  to: number;
  readonly cast: SkillCastFx;
}

/** Puts up to `max` companions of the avatar in slot `actor` into `out`, its first first, and returns how many. */
export type Companions = (actor: number, out: PencilEntity[], max: number) => number;

export type PaintStamp = (fx: PencilFx, cast: SkillCastFx, phase: number, stamp: number) => void;

export class SkillSchedule {
  /** Seconds of effect time. */
  clock = 0;
  /** Draws a stamp that has come due. */
  paint: PaintStamp | null = null;
  /** The game's companions, for the strokes drawn around each (skill-vfx.ts); null draws none. */
  companions: Companions | null = null;
  private readonly traps: ArmedWindow[] = [];
  private readonly falls: ArmedWindow[] = [];
  private readonly links: ArmedWindow[] = [];
  private readonly pending: PendingStamp[] = [];
  private readonly windows: HitWindow[] = [];
  // The recipe and element of each avatar slot's last cast: what its chain jumps draw.
  private readonly lastRecipe = new Uint16Array(WINDOW_SLOTS);
  private readonly lastElement = new Uint8Array(WINDOW_SLOTS);
  private readonly pulses: PulseWindow[] = [];
  private waiting = 0;
  private order = 0;

  constructor() {
    for (let i = 0; i < PENDING_MAX; i++) {
      this.pending.push({ used: false, due: 0, rank: 0, order: 0, phase: 0, stamp: 0, cast: newSkillCastFx() });
    }
    for (let i = 0; i < WINDOW_SLOTS; i++) {
      this.windows.push({ from: 0, to: 0, left: 0, cast: newSkillCastFx() });
      this.traps.push({ from: 0, to: 0, cast: newSkillCastFx() });
      this.falls.push({ from: 0, to: 0, cast: newSkillCastFx() });
      this.links.push({ from: 0, to: 0, cast: newSkillCastFx() });
      this.pulses.push({ from: 0, to: 0, every: 0, next: 0, left: 0, cast: newSkillCastFx() });
    }
  }

  /**
   * Keeps a stamp of `cast` for `after` seconds from now. When the ring is full, the pending stamp of the lowest rank
   * goes, the oldest of those; if all of them rank above the new one, the new one is dropped.
   */
  add(cast: SkillCastFx, phase: number, stamp: number, rank: number, after: number): void {
    let slot: PendingStamp | null = null;
    for (let i = 0; i < PENDING_MAX; i++) {
      const p = this.pending[i] as PendingStamp;
      if (!p.used) {
        slot = p;
        this.waiting++;
        break;
      }
      if (!slot || p.rank < slot.rank || (p.rank === slot.rank && p.order < slot.order)) slot = p;
    }
    if (!slot || (slot.used && slot.rank > rank)) return;
    slot.used = true;
    slot.due = this.clock + after;
    slot.rank = rank;
    slot.order = this.order++;
    slot.phase = phase;
    slot.stamp = stamp;
    copyCast(slot.cast, cast);
  }

  /** Records the cast of avatar slot `actor`. */
  last(actor: number, recipe: number, element: number): void {
    this.lastRecipe[actor] = recipe;
    this.lastElement[actor] = element;
  }

  /** The recipe `actor` cast last, 0 for none. */
  recipeOf(actor: number): number {
    return this.lastRecipe[actor] ?? 0;
  }

  elementOf(actor: number): number {
    return this.lastElement[actor] ?? 0;
  }

  /** Moves the clock on and draws what has come due. */
  step(dt: number, fx: PencilFx): void {
    this.clock += dt;
    if (this.waiting === 0 || !this.paint) return;
    for (let i = 0; i < PENDING_MAX; i++) {
      const p = this.pending[i] as PendingStamp;
      if (!p.used || p.due > this.clock) continue;
      p.used = false;
      this.waiting--;
      this.paint(fx, p.cast, p.phase, p.stamp);
    }
  }

  /** Opens the caster's window: the monsters it strikes from `after` to `until` seconds from now get the cast's mark. */
  open(cast: SkillCastFx, after: number, until: number): void {
    const w = this.windows[cast.actor];
    if (!w) return;
    w.from = this.clock + after;
    w.to = this.clock + until;
    w.left = WINDOW_HITS;
    copyCast(w.cast, cast);
  }

  close(actor: number): void {
    const w = this.windows[actor];
    if (w) w.left = 0;
  }

  /** The cast to mark a monster struck by `actor` now, or null. Each answer uses up one of the window's hits. */
  struck(actor: number): SkillCastFx | null {
    const w = this.windows[actor];
    if (!w || w.left <= 0 || this.clock < w.from || this.clock > w.to) return null;
    w.left--;
    return w.cast;
  }

  /**
   * Opens the caster's pulse window, from `after` to `until` seconds from now, a pulse every `every` seconds at the
   * most. The next cast does not end it, unlike the on-hit window: only the next one with pulses of its own does.
   */
  openPulse(cast: SkillCastFx, after: number, until: number, every: number): void {
    const w = this.pulses[cast.actor];
    if (!w) return;
    w.from = this.clock + after;
    w.to = this.clock + until;
    w.every = every;
    w.next = w.from;
    w.left = 0;
    copyCast(w.cast, cast);
  }

  closePulse(actor: number): void {
    const w = this.pulses[actor];
    if (w) w.to = 0;
  }

  /** The cast whose pulse window is open for `actor`, or null: asking spends nothing. */
  pulsing(actor: number): SkillCastFx | null {
    const w = this.pulses[actor];
    return w && this.clock >= w.from && this.clock <= w.to ? w.cast : null;
  }

  /** The lasting cast whose pulse marks a monster struck by `actor` now, or null. */
  pulsed(actor: number): SkillCastFx | null {
    const w = this.pulses[actor];
    if (!w || this.clock < w.from || this.clock > w.to) return null;
    if (this.clock >= w.next) {
      w.next = this.clock + w.every;
      w.left = PULSE_HITS;
    }
    if (w.left <= 0) return null;
    w.left--;
    return w.cast;
  }

  /** Keeps the caster's trap cast for `seconds`; only the next cast of a trap takes its place. */
  arm(cast: SkillCastFx, seconds: number): void {
    const w = this.traps[cast.actor];
    if (!w) return;
    w.to = this.clock + seconds;
    copyCast(w.cast, cast);
  }

  /** The trap cast of `actor` still armed, or null. */
  armed(actor: number): SkillCastFx | null {
    const w = this.traps[actor];
    return w && this.clock <= w.to ? w.cast : null;
  }

  /** Keeps `cast` for the blasts of its caster from `after` to `until` seconds from now. */
  openFalls(cast: SkillCastFx, after: number, until: number): void {
    this.openAt(this.falls[cast.actor], cast, after, until);
  }

  /** The cast whose blasts fall now for `actor`, or null. */
  falling(actor: number): SkillCastFx | null {
    return this.openOf(this.falls[actor]);
  }

  /** Keeps `cast` for the chain jumps of its caster past its later casts, up to `until` seconds from now. */
  openChain(cast: SkillCastFx, until: number): void {
    this.openAt(this.links[cast.actor], cast, 0, until);
  }

  /** The cast that draws the chain jumps of `actor` now, or null. */
  chained(actor: number): SkillCastFx | null {
    return this.openOf(this.links[actor]);
  }

  private openAt(w: ArmedWindow | undefined, cast: SkillCastFx, after: number, until: number): void {
    if (!w) return;
    w.from = this.clock + after;
    w.to = this.clock + until;
    copyCast(w.cast, cast);
  }

  private openOf(w: ArmedWindow | undefined): SkillCastFx | null {
    return w && this.clock >= w.from && this.clock <= w.to ? w.cast : null;
  }

  private shut(w: ArmedWindow): void {
    w.to = 0;
    w.cast.caster = null;
    w.cast.target = null;
  }

  clear(): void {
    for (let i = 0; i < PENDING_MAX; i++) {
      const p = this.pending[i] as PendingStamp;
      p.used = false;
      p.cast.caster = null;
      p.cast.target = null;
    }
    this.waiting = 0;
    this.lastRecipe.fill(0);
    for (let i = 0; i < WINDOW_SLOTS; i++) {
      const w = this.windows[i] as HitWindow;
      w.left = 0;
      w.cast.caster = null;
      const q = this.pulses[i] as PulseWindow;
      q.to = 0;
      q.cast.caster = null;
      this.shut(this.traps[i] as ArmedWindow);
      this.shut(this.falls[i] as ArmedWindow);
      this.shut(this.links[i] as ArmedWindow);
    }
  }
}
