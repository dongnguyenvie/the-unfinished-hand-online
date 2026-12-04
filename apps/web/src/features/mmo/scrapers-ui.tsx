// What the Scrapers (mmo.md §11.9) put on the screen: the words of a hunt (a toast, private system lines in the chat)
// and the violet blips of the ones hunting the own hero on the minimap. The facts and the rules are `scrapers.ts`; the
// sound of the warning is `zone-audio.ts`, with the other zone events'. The zone loop, the zone events and the layout
// call this file.
import { content } from '@repo/contract';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { place, type Placed } from '../world/place';
import { Scrapers, TOLD, type ScraperSeen } from './scrapers';

/** How long the warning's toast stays up (s): the Scraper may strike 7 s after the warning (mmo.md §11.9). */
const WARN_S = 6;
/**
 * The ring a blip draws round itself, in CSS px from its centre: as far as the renderer's ring round a nemesis or an
 * ink chest (its blips are 2 to 4.5 px in a 1 px ink edge, the ring 3.2 px past that).
 */
const BLIP_RING = 8;
/** The content's names of the faction and of one of its people (`content/text`). */
const FACTION_KEY = 'tag.scraper.name';
const SCRAPER_KEY = 'monster.scraper.name';

/** The chat line of a hunt's end by what the event told (`TOLD`); the warning is apart, it is a toast too. */
const END_LINE: Readonly<Record<number, MessageKey>> = {
  [TOLD.escaped]: 'scraper.escaped',
  [TOLD.slain]: 'scraper.slain',
  [TOLD.fell]: 'scraper.fell',
};

export interface ScraperHudOptions {
  /** The content prose of the page's language: the faction's names and the classes'. */
  content: ContentText;
  /** A private line of the game in the chat, shown in every tab. */
  line(text: string): void;
  /** A toast: its title, the line under it, and how long it stays (seconds). */
  toast(title: string, sub: string, seconds: number): void;
}

/** One blip on the minimap: a pooled node, placed as it moves (`place`). */
interface Blip extends Placed {
  el: HTMLElement;
  on: boolean;
}

export class ScraperHud {
  private readonly content: ContentText;
  private readonly line: (text: string) => void;
  private readonly toast: (title: string, sub: string, seconds: number) => void;
  /** What was last seen of the Scraper a line or a blip is about. */
  private readonly seen: ScraperSeen = { x: 0, z: 0, name: '', level: 0, cls: -1 };
  /** The blips, made as hunts need them: the `i`-th is the `i`-th hunt's, whatever its slot. */
  private readonly blips: (Blip | undefined)[] = [];
  /** How many blips show now. */
  private shown = 0;
  /** The minimap's ring (the disc's frame, the blips live in it), the disc's radius in CSS px, its metres per px. */
  private ring: HTMLElement | null = null;
  private radius = 0;
  private metres = 0;

  constructor(
    private readonly scrapers: Scrapers,
    opts: ScraperHudOptions,
  ) {
    this.content = opts.content;
    this.line = opts.line;
    this.toast = opts.toast;
  }

  /**
   * A `Hunt` zone event (kind 54) as its words give it: `actor` the player, `other` the Scraper, `value` a `HUNT`
   * code, `own` the own hero's wire id and `now` the zone's time. The warning shows at once when the Scraper's name
   * is known, and otherwise in `frame` once it is (`Scrapers.due`); the end of a hunt is one chat line.
   */
  hunt(actor: number, other: number, value: number, own: number, now: number): void {
    const told = this.scrapers.event(actor, other, value, own, now);
    if (told === TOLD.warned) this.warn(other);
    else if (told !== TOLD.none) this.line(this.named(other, END_LINE[told] ?? 'scraper.escaped'));
  }

  /** Each frame, after the zone loop: a warning that waited for its name, then the blips on the minimap. */
  frame(now: number, heroX: number, heroZ: number, yaw: number): void {
    const due = this.scrapers.due(now);
    if (due >= 0) this.warn(due);
    const ring = this.ring;
    let live = 0;
    if (ring && this.radius > 0 && this.metres > 0) {
      // The minimap turns with the camera (the renderer's minimap.js): its right and its ahead are the camera's
      // right and forward (the directions of the D and W keys), and `metres` of world make a CSS pixel.
      const cos = Math.cos(yaw);
      const sin = Math.sin(yaw);
      const edge = this.radius - BLIP_RING;
      const hunts = this.scrapers.engagedCount;
      for (let i = 0; i < hunts; i++) {
        this.look(this.scrapers.engagedAt(i));
        const dx = this.seen.x - heroX;
        const dz = this.seen.z - heroZ;
        const px = (dx * cos - dz * sin) / this.metres;
        const py = (dx * sin + dz * cos) / this.metres;
        // Past the disc: the renderer's own blips are cut there too.
        if (px * px + py * py > edge * edge) continue;
        const b = (this.blips[live] ??= this.build());
        if (!b.on) {
          b.on = true;
          b.el.style.visibility = '';
        }
        place(b.el, b, px, py);
        live++;
      }
    }
    for (let i = live; i < this.shown; i++) {
      const b = this.blips[i];
      if (b?.on) {
        b.on = false;
        b.el.style.visibility = 'hidden';
      }
    }
    this.shown = live;
  }

  /**
   * Where the minimap is, from the zone's layout: the ring drawn round its disc, the disc's radius in CSS px (0: the
   * minimap is not shown, on the title or in a cutscene), and its scale in metres per CSS pixel.
   */
  map(ring: HTMLElement | null, radius: number, metres: number): void {
    if (ring !== this.ring) {
      for (const b of this.blips) b?.el.remove();
      this.ring = ring;
      for (const b of this.blips) if (b) ring?.appendChild(b.el);
    }
    this.radius = radius;
    this.metres = metres;
  }

  dispose(): void {
    for (const b of this.blips) b?.el.remove();
    this.blips.length = 0;
    this.shown = 0;
    this.ring = null;
  }

  /** The warning (mmo.md §11.9): name, class and level, and retreat or fight. The toast and the chat's line. */
  private warn(slot: number): void {
    const s = this.look(slot);
    const name = s.name || (this.content[SCRAPER_KEY] ?? SCRAPER_KEY);
    const faction = this.content[FACTION_KEY] ?? FACTION_KEY;
    const title = t('scraper.warn.title');
    // Without the figure's class (its name never came either) the line leaves the class and the level out.
    const cls = this.className(s.cls);
    const body = cls
      ? t('scraper.warn.body', { name, faction, class: cls, level: s.level })
      : t('scraper.warn.bodyBare', { name, faction });
    this.toast(title, body, WARN_S);
    this.line(`${title} ${body}`);
  }

  /** The chat line `key` about the Scraper in wire slot `slot`: by its name, or by what the content calls one. */
  private named(slot: number, key: MessageKey): string {
    const s = this.look(slot);
    return t(key, {
      name: s.name || (this.content[SCRAPER_KEY] ?? SCRAPER_KEY),
      faction: this.content[FACTION_KEY] ?? FACTION_KEY,
    });
  }

  /** The content's name of the class of `CLASS_KEYS` row `row`; '' while the row is not known. */
  private className(row: number): string {
    const key = row >= 0 ? (content.CLASS_KEYS[row] ?? '') : '';
    return key ? (this.content[`class.${key}.name`] ?? key) : '';
  }

  /** What was last seen of the Scraper in wire slot `slot`, in the one reused object. */
  private look(slot: number): ScraperSeen {
    this.scrapers.at(slot, this.seen);
    return this.seen;
  }

  private build(): Blip {
    const el = document.createElement('i');
    el.className = 'scraper-blip';
    el.setAttribute('aria-hidden', 'true');
    el.setAttribute('data-testid', 'scraper-blip');
    this.ring?.appendChild(el);
    return { el, px: Number.NaN, py: Number.NaN, on: false };
  }
}
