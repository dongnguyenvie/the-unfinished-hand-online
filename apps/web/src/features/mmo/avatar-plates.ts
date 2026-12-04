// Name plates over players, in their PK name colour (mmo.md §15): white, orange (aggressor), red (red name) or dark
// red (both); a Scraper's is violet with its faction's tag (mmo.md §11.9, `scrapers.ts` `scraperLook`). Same markup
// and classes as the pencil HUD's `.np` plates (features/world/plates.ts), one pooled node per entity slot, so a
// frame only writes a transform, and only when it moved (`place`); text and classes are written when they change.
import type { PencilEntity, PencilView, ScreenPoint } from '@repo/renderer-three/pencil';

import { t } from '../../shared/i18n';
import { glyph } from '../world/icons';
import { place, type Placed } from '../world/place';
import { nameColourKey } from './pk';
import { SCRAPER_LOOK, scraperLook } from './scrapers';

const AGGRESSOR = 1 << 6;
const RED_NAME = 1 << 5;
const PARTY = 1 << 8;
/** `zflags::MOUNTED`: an avatar on its mount (issue 211; bit 12 is `GUARD` on a monster). */
const MOUNTED = 1 << 12;
const MOUNT_ICON = glyph('mount', '#e2bc82', 'np-mount');
/** The mark of a Scraper that fights the hero, left of its name, in the plate's colour. */
const HUNT_MARK = glyph('daggers', 'currentColor', 'np-hunt');
const RANGE = 40;
/** The `flags` of a node that shows a great beast: no avatar's flags look like it. */
const BEAST = -2;

interface PlateNode extends Placed {
  el: HTMLDivElement;
  name: HTMLElement;
  /** The mount mark left of the name; shown while the avatar rides. */
  ride: HTMLElement;
  rides: boolean;
  /** A Scraper's fight mark, left of its name: shown while it is HOSTILE. */
  hunt: HTMLElement;
  /** A Scraper's tag: the faction's label. */
  tag: HTMLElement;
  sub: HTMLElement;
  fill: HTMLElement;
  bar: HTMLElement;
  shownName: string;
  flags: number;
  /** The Scraper look written last (`SCRAPER_LOOK`); -1 before the first. */
  scraper: number;
  level: number;
  hp: number;
  /** Whether the bar is drawn now. */
  barOn: boolean;
  /** The bars-only look of our own plate: no name, no level. */
  bare: boolean;
  /** The frame that last showed it; -1 while hidden. */
  frame: number;
}

export class AvatarPlates {
  private readonly nodes: (PlateNode | undefined)[] = [];
  private readonly live: PlateNode[] = [];
  private readonly at: ScreenPoint = { x: 0, y: 0, w: 0 };
  private frame = 0;
  /** Settings > Health bars over heroes: the bar shows at full HP and our own hero has one (issue 110). */
  bars = true;
  /** Our own hero's bar shows whatever `bars` says: the touch HUD with its player frame hidden (client.md §9.5). */
  ownBar = false;

  constructor(
    private readonly view: PencilView,
    private readonly root: HTMLElement,
    /** The faction's label on a Scraper's plate (the content's `tag.scraper.name`). */
    private readonly scraperTag: string,
  ) {}

  begin(): void {
    this.frame++;
  }

  /** Places the plate of one avatar. `flags` are its zone flags. */
  show(
    slot: number,
    e: PencilEntity,
    name: string,
    level: number,
    hpFrac: number,
    flags: number,
    own: boolean,
    playerX: number,
    playerZ: number,
  ): void {
    const colour = flags & (AGGRESSOR | RED_NAME);
    // Our own plate shows the name once it has a colour; without one it is the bar alone (and only with the setting).
    if (!name || e.dead || (own && colour === 0 && !this.bars && !this.ownBar)) return;
    const bare = own && colour === 0;
    const dx = e.x - playerX;
    const dz = e.z - playerZ;
    if (dx * dx + dz * dz > RANGE * RANGE) return;
    const s = this.at;
    if (!this.view.project(e.x, e.y + e.height * e.scale + 0.25 + e.lift, e.z, s)) return;
    if (s.x < -0.1 || s.x > 1.1 || s.y < -0.1 || s.y > 1.1) return;
    const n = this.nodes[slot] ?? this.build(slot);
    if (n.frame < 0) n.el.style.visibility = '';
    n.frame = this.frame;
    if (n.shownName !== name) {
      n.shownName = name;
      n.name.textContent = name;
    }
    const look = flags & (AGGRESSOR | RED_NAME | PARTY);
    const scraper = scraperLook(flags);
    if (n.flags !== look || n.bare !== bare || n.scraper !== scraper) {
      n.flags = look;
      n.bare = bare;
      n.scraper = scraper;
      const red = (look & RED_NAME) !== 0;
      const orange = (look & AGGRESSOR) !== 0;
      let cls = bare ? 'np pc bare' : 'np pc';
      if (scraper !== SCRAPER_LOOK.player) {
        // A Scraper (mmo.md §11.9): violet, with the faction's tag and no PK colour; fighting the hero: strong, with the mark.
        cls += scraper === SCRAPER_LOOK.fight ? ' scraper scraper-fight' : ' scraper';
      } else if (red && orange) cls += ' pk-outlaw';
      else if (red) cls += ' pk-red';
      else if (orange) cls += ' pk-orange';
      if ((look & PARTY) !== 0) cls += ' party';
      n.el.className = cls;
      n.tag.style.display = scraper === SCRAPER_LOOK.player ? 'none' : '';
      n.hunt.style.display = scraper === SCRAPER_LOOK.fight ? '' : 'none';
      if (scraper === SCRAPER_LOOK.player) {
        const key = nameColourKey(look);
        n.el.title = key ? t(key) : '';
      } else {
        n.el.title = t(scraper === SCRAPER_LOOK.fight ? 'scraper.plate.fight' : 'scraper.plate.calm', {
          faction: this.scraperTag,
        });
      }
    }
    if (n.level !== level) {
      n.level = level;
      n.sub.textContent = t('hud.plateLevel', { level });
    }
    const rides = (flags & MOUNTED) !== 0;
    if (n.rides !== rides) {
      n.rides = rides;
      n.ride.style.display = rides ? '' : 'none';
    }
    const hp = Math.round(hpFrac * 100);
    const barOn = this.bars || hp < 100 || (own && this.ownBar);
    if (n.barOn !== barOn) {
      n.barOn = barOn;
      n.bar.style.display = barOn ? '' : 'none';
    }
    if (n.hp !== hp) {
      n.hp = hp;
      n.fill.style.transform = `scaleX(${(hp / 100).toFixed(2)})`;
    }
    const size = this.view.renderer.size;
    place(n.el, n, s.x * size.cssW, s.y * size.cssH);
  }

  /** The plate of a great beast (mmo.md §15.17): its name and its life, always with the bar, at its height. */
  showBeast(slot: number, e: PencilEntity, name: string, hpFrac: number, playerX: number, playerZ: number): void {
    if (!name || e.dead) return;
    const dx = e.x - playerX;
    const dz = e.z - playerZ;
    if (dx * dx + dz * dz > RANGE * RANGE) return;
    const s = this.at;
    if (!this.view.project(e.x, e.y + e.height * e.scale + 0.25 + e.lift, e.z, s)) return;
    if (s.x < -0.1 || s.x > 1.1 || s.y < -0.1 || s.y > 1.1) return;
    const n = this.nodes[slot] ?? this.build(slot);
    if (n.frame < 0) n.el.style.visibility = '';
    n.frame = this.frame;
    if (n.shownName !== name) {
      n.shownName = name;
      n.name.textContent = name;
    }
    if (n.flags !== BEAST) {
      n.flags = BEAST;
      n.level = -1;
      n.bare = false;
      n.rides = false;
      n.ride.style.display = 'none';
      n.sub.textContent = '';
      n.el.className = 'np pc beast';
      n.el.title = '';
      n.scraper = SCRAPER_LOOK.player;
      n.tag.style.display = 'none';
      n.hunt.style.display = 'none';
    }
    if (!n.barOn) {
      n.barOn = true;
      n.bar.style.display = '';
    }
    const hp = Math.round(hpFrac * 100);
    if (n.hp !== hp) {
      n.hp = hp;
      n.fill.style.transform = `scaleX(${(hp / 100).toFixed(2)})`;
    }
    const size = this.view.renderer.size;
    place(n.el, n, s.x * size.cssW, s.y * size.cssH);
  }

  /** Hides the plates this frame did not place. */
  end(): void {
    for (let i = 0; i < this.live.length; i++) {
      const n = this.live[i] as PlateNode;
      if (n.frame >= 0 && n.frame !== this.frame) {
        n.frame = -1;
        n.el.style.visibility = 'hidden';
      }
    }
  }

  dispose(): void {
    for (const n of this.live) n.el.remove();
    this.live.length = 0;
    this.nodes.length = 0;
  }

  private build(slot: number): PlateNode {
    const el = this.root.appendChild(document.createElement('div'));
    const ride = el.appendChild(document.createElement('i'));
    ride.className = 'np-ride';
    ride.title = t('economy.slot.mountOn');
    ride.innerHTML = MOUNT_ICON;
    ride.style.display = 'none';
    const hunt = el.appendChild(document.createElement('i'));
    hunt.className = 'np-hunt';
    hunt.setAttribute('aria-hidden', 'true');
    hunt.innerHTML = HUNT_MARK;
    hunt.style.display = 'none';
    const name = el.appendChild(document.createElement('span'));
    const tag = el.appendChild(document.createElement('b'));
    tag.className = 'np-faction';
    tag.textContent = this.scraperTag;
    tag.style.display = 'none';
    const sub = el.appendChild(document.createElement('small'));
    const bar = el.appendChild(document.createElement('span'));
    bar.className = 'mini';
    const fill = bar.appendChild(document.createElement('i'));
    const n: PlateNode = {
      el,
      px: Number.NaN,
      py: Number.NaN,
      name,
      ride,
      rides: false,
      hunt,
      tag,
      sub,
      fill,
      bar,
      shownName: '',
      flags: -1,
      scraper: -1,
      level: -1,
      hp: -1,
      barOn: false,
      bare: false,
      frame: -1,
    };
    this.nodes[slot] = n;
    this.live.push(n);
    return n;
  }
}
