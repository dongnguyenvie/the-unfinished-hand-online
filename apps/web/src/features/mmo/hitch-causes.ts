// What a player can feel as a hitch, counted by its cause for the anonymous performance report (`hitchCauses`,
// perf-report.ts, server.md §5.12): long frames by what came with them, and what a frame time cannot show, such as a
// hero that stops for a moment while frames go on. One more says that the page had to fall back to Graphics Low. Counts
// only, since the page loaded: no places, no times. It runs every frame and allocates nothing.
//
// The API takes at most 16 causes, each name 1 to 32 characters of `a-z 0-9 _ . -`, and refuses the whole report
// otherwise.

/** The causes, in the order of their counters. */
export const CAUSES = [
  /** Frames over 50 ms: with a zone's start, an Auto graphics change, a program's first draw, a ground chunk, or none. */
  'frame-zone',
  'frame-auto',
  'frame-first-draw',
  'frame-ground',
  'frame-none',
  /** The hero stood for a moment, or leapt, while the direction was held and frames went on. */
  'hero-stand',
  'hero-leap',
  /** The stick stopped giving a direction under the finger: the browser took the pointer, or it came near the middle. */
  'stick-taken',
  'stick-middle',
  /** The link brought nothing for over 250 ms, and for over 1 s (counted in both). */
  'link-250',
  'link-1000',
  /** The server put the hero somewhere else than predicted (over half a tick's walk); the whole zone was sent again. */
  'correction',
  'resync',
  /** The sim's tick ran over 25 ms late, and over 100 ms (counted in both). */
  'tick-late-25',
  'tick-late-100',
  /** Graphics Low had to be drawn, whatever the setting says: a program or a target of the other settings failed (at most 1). */
  'low-fallback',
] as const;
export type Cause = (typeof CAUSES)[number];

const AT = Object.fromEntries(CAUSES.map((c, i) => [c, i])) as Record<Cause, number>;

/** A long frame (ms), as the report's `hitch50PerMin` counts it. */
const LONG_MS = 50;
/** Longer than this is a stall (a sleeping laptop), which the report leaves out (perf-report.ts). */
const STALL_MS = 5000;
/** Frames this soon after a zone's start are its own (ms of frames). */
const ZONE_MS = 5000;
/** What a frame sends can hold the next one or the one after (a first draw's program, a texture). */
const FRAMES_AFTER = 2;

/** The hero runs this long in the held direction before its steps are judged (ms): it turns and gets going first. */
const HELD_MS = 500;
/** A stand under a quarter of the running speed, this long and then running on, is a hitch; a longer one is a wall. */
const STAND_MS = 50;
const WALL_MS = 1000;
/** The held direction may turn this much (cosine) in a stand: past it the player steers round something. */
const SAME_WAY = 0.94;
/** A step this many times as long as the speed gives, and this many units more, is a leap. */
const LEAP = 1.8;
const LEAP_UNITS = 0.25;

/** What the sim counted since its connection began (`NetInfo`, `ZoneStats`); all start at 0 again with a new one. */
export interface LinkCounts {
  silences: number;
  longSilences: number;
  lateTicks: number;
  veryLateTicks: number;
  zone: { corrections: number; resyncs: number };
}

export class HitchCauses {
  private readonly n = new Uint32Array(CAUSES.length);
  // Long frames: the counters seen last, and how many frames ago each moved.
  private ground = 0;
  private draws = 0;
  private scale = 0;
  private sinceGround = FRAMES_AFTER;
  private sinceDraw = FRAMES_AFTER;
  private sinceAuto = FRAMES_AFTER;
  private zoneMs = 0;
  private skip = true;
  // The hero.
  private heldMs = 0;
  private standMs = 0;
  private speed = 0;
  private wayX = 0;
  private wayZ = 0;
  // The link's counters last told.
  private silences = 0;
  private longSilences = 0;
  private lateTicks = 0;
  private veryLateTicks = 0;
  private corrections = 0;
  private resyncs = 0;

  /** A zone starts: its first seconds have work of their own. */
  zoneStarts(): void {
    this.zoneMs = ZONE_MS;
    this.letGo();
  }

  /** The next frame spans a gap or a quiet screen: not judged. */
  skipNext(): void {
    this.skip = true;
    this.letGo();
  }

  /**
   * A frame of play that took `ms`: what the page drew before it was `ground` chunks and `draws` programs' first draws
   * since it began, at the render scale `scale`.
   */
  frame(ms: number, ground: number, draws: number, scale: number): void {
    this.sinceGround = ground !== this.ground ? 0 : this.sinceGround + 1;
    this.sinceDraw = draws !== this.draws ? 0 : this.sinceDraw + 1;
    this.sinceAuto = scale !== this.scale ? 0 : this.sinceAuto + 1;
    this.ground = ground;
    this.draws = draws;
    this.scale = scale;
    const inZone = this.zoneMs > 0;
    if (inZone) this.zoneMs -= ms;
    if (this.skip) {
      this.skip = false;
      return;
    }
    if (!(ms > LONG_MS) || ms > STALL_MS) return;
    if (inZone) this.add('frame-zone');
    else if (this.sinceAuto < FRAMES_AFTER) this.add('frame-auto');
    else if (this.sinceDraw < FRAMES_AFTER) this.add('frame-first-draw');
    else if (this.sinceGround < FRAMES_AFTER) this.add('frame-ground');
    else this.add('frame-none');
  }

  /**
   * The hero went `moved` units in a frame of `ms`; (`wayX`, `wayZ`) is the direction the player held through it, a unit
   * or 0, 0. `free`: nothing but the walk moves the hero (no skill, no roll, alive).
   */
  hero(ms: number, moved: number, wayX: number, wayZ: number, free: boolean): void {
    if (!free || (wayX === 0 && wayZ === 0)) return this.letGo();
    // A long frame is counted as one; the hero's step over it is as long as it was.
    if (ms > LONG_MS || !(ms > 0)) return;
    // Only a hero that runs: in a new zone the finger is held long before the hero stands there, and the zone's clock
    // settles over its first steps, under the paper the zone comes up through.
    if (this.heldMs < HELD_MS && moved <= 0) return this.letGo();
    this.heldMs += ms;
    const speed = moved / ms;
    if (this.heldMs >= HELD_MS && this.speed > 0.001) {
      if (speed < this.speed * 0.25) {
        if (this.standMs === 0) {
          this.wayX = wayX;
          this.wayZ = wayZ;
        }
        this.standMs += ms;
        if (this.standMs > WALL_MS) this.letGo();
        return;
      }
      if (this.standMs > 0) {
        const same = wayX * this.wayX + wayZ * this.wayZ > SAME_WAY;
        if (this.standMs >= STAND_MS && same) this.add('hero-stand');
        this.standMs = 0;
      }
      if (moved > this.speed * ms * LEAP + LEAP_UNITS) {
        this.add('hero-leap');
        return;
      }
    }
    this.speed += (speed - this.speed) * Math.min(1, ms / 150);
  }

  private letGo(): void {
    this.heldMs = 0;
    this.standMs = 0;
    this.speed = 0;
  }

  stickTaken(): void {
    this.add('stick-taken');
  }

  stickMiddle(): void {
    this.add('stick-middle');
  }

  lowFallback(): void {
    this.add('low-fallback');
  }

  /** The sim's own counters, 4 times a second. */
  link(c: LinkCounts): void {
    this.more('link-250', c.silences, this.silences);
    this.more('link-1000', c.longSilences, this.longSilences);
    this.more('tick-late-25', c.lateTicks, this.lateTicks);
    this.more('tick-late-100', c.veryLateTicks, this.veryLateTicks);
    this.more('correction', c.zone.corrections, this.corrections);
    this.more('resync', c.zone.resyncs, this.resyncs);
    this.silences = c.silences;
    this.longSilences = c.longSilences;
    this.lateTicks = c.lateTicks;
    this.veryLateTicks = c.veryLateTicks;
    this.corrections = c.zone.corrections;
    this.resyncs = c.zone.resyncs;
  }

  /** The counter went from `was` to `now`; a lower one began again at 0. */
  private more(cause: Cause, now: number, was: number): void {
    const i = AT[cause];
    this.n[i] = (this.n[i] as number) + (now >= was ? now - was : now);
  }

  private add(cause: Cause): void {
    const i = AT[cause];
    this.n[i] = (this.n[i] as number) + 1;
  }

  /** Every cause that happened with its count, for the report (allocates; not for a frame). */
  counts(): Partial<Record<Cause, number>> {
    const out: Partial<Record<Cause, number>> = {};
    for (let i = 0; i < CAUSES.length; i++) {
      const n = this.n[i] as number;
      if (n > 0) out[CAUSES[i] as Cause] = n;
    }
    return out;
  }
}
