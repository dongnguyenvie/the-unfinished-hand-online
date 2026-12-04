// The Scrapers on the client (mmo.md §11.9): the hostile faction, played by the wanderers service. What the client
// must know of them: which avatars are ones, which of them hunt or fight the own hero, which one the zone may pick
// by itself, whose talk is hidden. Facts and rules only, with no DOM, renderer or i18n import, so Node can test it
// (test/scrapers.test.ts). The words, the toast and the blips are `scrapers-ui.tsx`; the plate reads its look with
// `scraperLook`. Everything else calls these two files: taking the faction out is taking them out and their callers.

/** `zflags::SCRAPER` on an avatar: it is a Scraper (ELITE's bit; the kind tells them apart). */
export const ZFLAG_SCRAPER = 1 << 3;
/** `zflags::HOSTILE` on an avatar: it is fighting the receiver. */
export const ZFLAG_HOSTILE = 1 << 9;

/** `scrapers::hunt_code`: the `value` of a `Hunt` zone event (kind 54). `actor` is the player, `other` the Scraper. */
export const HUNT = {
  /** The Scraper is after the player: it may strike once the warning is over. */
  warned: 0,
  /** The warning is over, or the player struck first. */
  fight: 1,
  /** The player got away, or the Scraper gave up. */
  escaped: 2,
  /** The player killed the Scraper. */
  slain: 3,
  /** The Scraper killed the player. */
  fell: 4,
  /** The player attacked a calm Scraper. */
  provoked: 5,
} as const;

/** What a `Hunt` event tells the own hero: nothing, or a line to show (the fight and the provoking have none). */
export const TOLD = {
  none: 0,
  /** A Scraper is after the hero: the warning. */
  warned: 1,
  /** The hunt is over: the hero got away, or the Scraper gave up. */
  escaped: 2,
  /** The hero killed the Scraper. */
  slain: 3,
  /** The Scraper killed the hero. */
  fell: 4,
} as const;

/** The look of an avatar's plate by its zone flags: a player, a calm Scraper, a Scraper fighting the receiver. */
export const SCRAPER_LOOK = {
  player: 0,
  calm: 1,
  fight: 2,
} as const;

export function scraperLook(flags: number): number {
  if ((flags & ZFLAG_SCRAPER) === 0) return SCRAPER_LOOK.player;
  return (flags & ZFLAG_HOSTILE) !== 0 ? SCRAPER_LOOK.fight : SCRAPER_LOOK.calm;
}

/**
 * The most Scraper hunts one hero keeps at once. The sim lets two hunt a hero (mmo.md §11.9); a few more it
 * provoked itself fit too. One past them is still known as a Scraper, only not as a hunt.
 */
export const ENGAGED_MAX = 8;

/**
 * How long a warning waits for the Scraper's name (seconds of the zone's time). The name comes with the avatar's
 * info, a round trip after its figure, and the figure can come in the same batch as the event.
 */
export const NAME_WAIT_S = 2;

/** What was last seen of an avatar, for the lines and the blips (`Scrapers.at` writes it into one reused object). */
export interface ScraperSeen {
  x: number;
  z: number;
  /** '' until its info came. */
  name: string;
  level: number;
  /** Its figure's `CLASS_KEYS` row, -1 until it was seen. */
  cls: number;
}

export class Scrapers {
  /** Per wire slot: 1 when the avatar there is a Scraper, and 2 more while it is HOSTILE; 0 for any other slot. */
  private readonly flags: Uint8Array;
  private readonly x: Float32Array;
  private readonly z: Float32Array;
  private readonly level: Uint8Array;
  /** The `CLASS_KEYS` row of each Scraper's figure, -1 until it was seen. */
  private readonly cls: Int8Array;
  private readonly names: string[];
  /** The wire slots hunting or fighting the own hero: `HUNT.warned`, `fight` or `provoked` until the end; else -1. */
  private readonly engaged: Int32Array;
  private engagedN = 0;
  /** The slot whose warning waits for its name, and until when (`due`); -1 when none. */
  private waiting = -1;
  private waitUntil = 0;
  /**
   * Settings > Hide Scrapers' taunts: the say lines of a Scraper are hidden. The warning is the client's own system
   * line, never a Scraper's, so nothing hides it.
   */
  hideTalk = false;

  private readonly cap: number;

  constructor(cap: number) {
    this.cap = cap;
    this.flags = new Uint8Array(cap);
    this.x = new Float32Array(cap);
    this.z = new Float32Array(cap);
    this.level = new Uint8Array(cap);
    this.cls = new Int8Array(cap).fill(-1);
    this.names = new Array<string>(cap).fill('');
    this.engaged = new Int32Array(ENGAGED_MAX).fill(-1);
  }

  /**
   * The zone loop, once a frame per avatar in view besides the own hero. `flags` are its zone flags, `name` its name
   * ('' until its info came), `level` its level and `cls` its figure's `CLASS_KEYS` row.
   */
  see(slot: number, x: number, z: number, flags: number, name: string, level: number, cls: number): void {
    const now = (flags & ZFLAG_SCRAPER) === 0 ? 0 : (flags & ZFLAG_HOSTILE) !== 0 ? 3 : 1;
    if (now === 0) {
      if (this.flags[slot] !== 0) this.forget(slot);
      return;
    }
    this.flags[slot] = now;
    this.x[slot] = x;
    this.z[slot] = z;
    this.names[slot] = name;
    this.level[slot] = level;
    this.cls[slot] = cls;
  }

  /**
   * The slot is another entity now (a new generation): nothing is known of it, and the hunt of the Scraper seen there
   * is over. A hunt of one never seen there stays: its event came before its figure, which is this new entity.
   */
  forget(slot: number): void {
    const seen = this.flags[slot] !== 0;
    this.flags[slot] = 0;
    this.names[slot] = '';
    this.cls[slot] = -1;
    if (seen) this.disengage(slot);
  }

  /** Everything is sent again (the hero rejoined the zone): the events missed meanwhile are not guessed. */
  reset(): void {
    this.flags.fill(0);
    this.cls.fill(-1);
    this.names.fill('');
    this.engaged.fill(-1);
    this.engagedN = 0;
    this.waiting = -1;
  }

  /**
   * A `Hunt` zone event: `actor` the player's wire id, `other` the Scraper's, `value` a `HUNT` code, `own` the own
   * hero's wire id, `now` the zone's time in seconds. Keeps the hunts of the own hero and says what it is told
   * (`TOLD`). The warning waits for the Scraper's name (`due`); an event of anybody else is nothing.
   */
  event(actor: number, other: number, value: number, own: number, now: number): number {
    if (actor !== own || other >= this.cap) return TOLD.none;
    switch (value) {
      case HUNT.warned:
        this.engage(other);
        if (this.names[other] !== '') return TOLD.warned;
        this.waiting = other;
        this.waitUntil = now + NAME_WAIT_S;
        return TOLD.none;
      case HUNT.fight:
      case HUNT.provoked:
        this.engage(other);
        return TOLD.none;
      case HUNT.escaped:
      case HUNT.slain:
      case HUNT.fell: {
        // A hunt that ended before its warning was shown is not told at all.
        const untold = this.waiting === other;
        this.disengage(other);
        if (untold) return TOLD.none;
        return value === HUNT.escaped ? TOLD.escaped : value === HUNT.slain ? TOLD.slain : TOLD.fell;
      }
      default:
        return TOLD.none;
    }
  }

  /**
   * The slot whose warning is due now, or -1: the one that waited for its name once the name came, or once
   * `NAME_WAIT_S` passed (the line then makes do without it).
   */
  due(now: number): number {
    const s = this.waiting;
    if (s < 0 || (this.names[s] === '' && now < this.waitUntil)) return -1;
    this.waiting = -1;
    return s;
  }

  /** The avatar in wire slot `slot` is a Scraper. */
  is(slot: number): boolean {
    return (this.flags[slot] ?? 0) !== 0;
  }

  /** The Scraper in wire slot `slot` hunts or fights the own hero, as far as its events say. */
  isEngaged(slot: number): boolean {
    return this.engaged.indexOf(slot) >= 0;
  }

  /** How many Scrapers hunt or fight the own hero. */
  get engagedCount(): number {
    return this.engagedN;
  }

  /** The wire slot of the `i`-th Scraper that hunts or fights the own hero (`i` below `engagedCount`). */
  engagedAt(i: number): number {
    return this.engaged[i] ?? -1;
  }

  /**
   * The zone may pick the avatar in wire slot `slot` by itself (the Attack button, Tab, a skill with no target):
   * only a Scraper that is HOSTILE and engaged with the own hero. A calm one is picked by a click or a tap only,
   * and a player by the PK rules (`mmo-zone.ts` `hostile`).
   */
  mayPick(slot: number, flags: number): boolean {
    return (flags & ZFLAG_HOSTILE) !== 0 && this.isEngaged(slot);
  }

  /** The say lines of the player `name` are hidden: the setting is on, and a Scraper wears the name. */
  hides(name: string): boolean {
    if (!this.hideTalk || name === '') return false;
    for (let s = 0; s < this.cap; s++) {
      if ((this.flags[s] ?? 0) !== 0 && this.names[s] === name) return true;
    }
    return false;
  }

  /**
   * Writes what was last seen of the avatar in wire slot `slot` into `out` (it allocates nothing): the place, the
   * name ('' until its info came), the level and its figure's `CLASS_KEYS` row (-1 until it was seen).
   */
  at(slot: number, out: ScraperSeen): void {
    out.x = this.x[slot] ?? 0;
    out.z = this.z[slot] ?? 0;
    out.name = this.names[slot] ?? '';
    out.level = this.level[slot] ?? 0;
    out.cls = this.cls[slot] ?? -1;
  }

  private engage(slot: number): void {
    if (this.engaged.indexOf(slot) >= 0 || this.engagedN >= this.engaged.length) return;
    this.engaged[this.engagedN++] = slot;
  }

  private disengage(slot: number): void {
    if (this.waiting === slot) this.waiting = -1;
    const i = this.engaged.indexOf(slot);
    if (i < 0) return;
    this.engagedN--;
    this.engaged[i] = this.engaged[this.engagedN] ?? -1;
    this.engaged[this.engagedN] = -1;
  }
}
