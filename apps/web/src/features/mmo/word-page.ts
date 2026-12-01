// The rules of the Glossator's page that must match `systems/glyphs.rs`: which Word a Word blast sets off, and what a
// cast cut short leaves behind. `resource-fx.ts` writes, reads and draws the page. No imports, so `node --test` runs
// it. Nothing here allocates after the constructor.

/** Words one hero can have down (`glyphs::GLYPH_SLOTS`). */
export const WORDS = 8;
/** The element of each ink: Night, red, iron, and the Word of Binding. */
export const INK_ELEMENT = [5, 1, 0, 5] as const;
/** A Word goes off at the blast of its ink this near it: its writer stood a little off where the cast saw them. */
const WORD_NEAR = 1.5;

export interface Word {
  used: boolean;
  x: number;
  y: number;
  z: number;
  ink: number;
  size: number;
  /** A foe stepping on it sets it off. */
  step: boolean;
  /** When it is written, and when it fades. */
  from: number;
  until: number;
  /** Blasts it still owes to a reading; `keep`: it stays on the page after them, `spoken`: only once. */
  reads: number;
  keep: boolean;
  spoken: boolean;
  /** It flares up over this time, until its reading. */
  flareFrom: number;
  flareTo: number;
  order: number;
}

function blankWord(): Word {
  return {
    used: false,
    x: 0,
    y: 0,
    z: 0,
    ink: 0,
    size: 1,
    step: false,
    from: 0,
    until: 0,
    reads: 0,
    keep: false,
    spoken: false,
    flareFrom: 0,
    flareTo: 0,
    order: 0,
  };
}

function copyWords(from: readonly Word[], to: readonly Word[]): void {
  for (let i = 0; i < WORDS; i++) {
    const a = from[i] as Word;
    const b = to[i] as Word;
    b.used = a.used;
    b.x = a.x;
    b.y = a.y;
    b.z = a.z;
    b.ink = a.ink;
    b.size = a.size;
    b.step = a.step;
    b.from = a.from;
    b.until = a.until;
    b.reads = a.reads;
    b.keep = a.keep;
    b.spoken = a.spoken;
    b.flareFrom = a.flareFrom;
    b.flareTo = a.flareTo;
    b.order = a.order;
  }
}

/**
 * The Word of `words` a Word blast of `element` at (x, z) sets off at `now`, the nearest one written that was read or
 * can be stepped on, with that reading taken from it.
 */
function take(words: readonly Word[], x: number, z: number, element: number, now: number): Word | null {
  let hit: Word | null = null;
  let near = WORD_NEAR * WORD_NEAR;
  for (let i = 0; i < WORDS; i++) {
    const w = words[i] as Word;
    if (!w.used || w.from > now || INK_ELEMENT[w.ink] !== element || (w.reads === 0 && !w.step)) continue;
    const d = (w.x - x) * (w.x - x) + (w.z - z) * (w.z - z);
    if (d <= near) {
      near = d;
      hit = w;
    }
  }
  if (!hit) return null;
  if (hit.reads > 0) {
    if (--hit.reads > 0) return hit;
    if (hit.keep) {
      hit.keep = false;
      hit.flareTo = 0;
      return hit;
    }
  }
  hit.used = false;
  return hit;
}

export class WordPage {
  readonly words: Word[] = [];
  /** The page as it was before the last ink cast, put back if that cast is cut short. */
  private readonly before: Word[] = [];
  /** When that cast releases: from then on it can no longer be cut short. */
  private releaseAt = 0;

  constructor() {
    for (let i = 0; i < WORDS; i++) {
      this.words.push(blankWord());
      this.before.push(blankWord());
    }
  }

  clear(): void {
    for (let i = 0; i < WORDS; i++) (this.words[i] as Word).used = false;
    this.releaseAt = 0;
  }

  /** An ink cast that releases at `releaseAt` is about to write on or read the page. */
  begin(releaseAt: number): void {
    copyWords(this.words, this.before);
    this.releaseAt = releaseAt;
  }

  /** The writer evaded or fell at `now`. A cast not yet released never writes or reads: the page is as before it. */
  cutShort(now: number): void {
    if (now >= this.releaseAt) return;
    this.releaseAt = 0;
    copyWords(this.before, this.words);
  }

  /** A Word blast of the writer's own: the Word it sets off, if the page holds it. */
  setOff(x: number, z: number, element: number, now: number): Word | null {
    // A Word set off during a wind-up stays gone if the cast is then cut short.
    if (now < this.releaseAt) take(this.before, x, z, element, now);
    return take(this.words, x, z, element, now);
  }
}
