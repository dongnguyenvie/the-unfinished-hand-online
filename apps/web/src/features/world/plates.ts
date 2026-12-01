// Name plates over figures and rising damage numbers. Port of procedural-rpg src/ui/plates.ts (MIT,
// THIRD_PARTY_NOTICES.md) with pooled nodes: a plate is built once per actor and floaters reuse a fixed pool, so a
// frame only writes transforms that moved (`place`; the accepted HUD string writes, docs/decisions.md). The reference's overlap
// avoidance is left out.
import type { PencilView, ScreenPoint } from '@repo/renderer-three/pencil';

import { t } from '../../shared/i18n';
import type { Actor } from './demo-game';
import { place, type Placed } from './place';

const RISE = 44;
const MAX_FLOATERS = 32;
/** The opacity of a damage-over-time tick; the rest start solid. */
const DOT_DIM = 0.7;

interface PlateNode extends Placed {
  el: HTMLDivElement;
  fill: HTMLElement | null;
  hp: number;
  /** Height in CSS px, read once. */
  h: number;
  shown: boolean;
}

interface Floater extends Placed {
  el: HTMLDivElement;
  /** The opacity written, in hundredths; -1 before the first. */
  alpha: number;
  actor: Actor | null;
  x: number;
  y: number;
  z: number;
  t: number;
  life: number;
  /** What the fade is multiplied by. */
  dim: number;
  dx: number;
  live: boolean;
}

const esc = (s: string): string =>
  s.replace(/[&<>"]/g, (c) => (c === '&' ? '&amp;' : c === '<' ? '&lt;' : c === '>' ? '&gt;' : '&quot;'));

export class Plates {
  private readonly nodes = new Map<Actor, PlateNode>();
  private readonly floaters: Floater[] = [];
  private readonly at: ScreenPoint = { x: 0, y: 0, w: 0 };

  constructor(
    private readonly view: PencilView,
    private readonly root: HTMLElement,
    floatRoot: HTMLElement,
  ) {
    for (let i = 0; i < MAX_FLOATERS; i++) {
      const el = floatRoot.appendChild(document.createElement('div'));
      el.style.display = 'none';
      this.floaters.push({
        el,
        px: Number.NaN,
        py: Number.NaN,
        alpha: -1,
        actor: null,
        x: 0,
        y: 0,
        z: 0,
        t: 0,
        life: 1,
        dim: 1,
        dx: 0,
        live: false,
      });
    }
  }

  /**
   * A number rising from an actor, or from a point. `cls` is its classes in ui.css: '', hurt, crit, heal, xp, miss,
   * far, or an element `e0`..`e5`, alone or after `crit` or `dot`.
   */
  float(actor: Actor | null, x: number, y: number, z: number, text: string, cls: string): void {
    let f: Floater | null = null;
    let near = 0;
    for (let i = 0; i < this.floaters.length; i++) {
      const o = this.floaters[i] as Floater;
      if (!o.live) f ??= o;
      else if (actor && o.actor === actor && o.t < 0.5) near++;
    }
    if (!f) return;
    f.live = true;
    f.actor = actor;
    f.x = x;
    f.y = y;
    f.z = z;
    f.t = 0;
    f.life = cls.startsWith('crit') ? 1.1 : 0.9;
    f.dim = cls.startsWith('dot') ? DOT_DIM : 1;
    f.dx = near ? (near % 2 ? 1 : -1) * Math.ceil(near / 2) * 36 : 0;
    f.el.className = 'fl ' + cls;
    f.el.textContent = text;
    f.el.style.display = '';
  }

  update(dt: number, actors: readonly Actor[], playerX: number, playerZ: number, target: Actor | null): void {
    const size = this.view.renderer.size;
    const W = size.cssW;
    const H = size.cssH;
    const s = this.at;
    for (let i = 0; i < actors.length; i++) {
      const a = actors[i] as Actor;
      const e = a.e;
      const dist = Math.hypot(e.x - playerX, e.z - playerZ);
      let show = !e.dead && e.grow > 0.6;
      if (show) show = a.npc ? dist < 30 : dist < 40 && (a === target || e.hover || a.hp < a.maxHp || a.aggro);
      if (show) show = this.view.project(e.x, e.y + e.height * e.scale + 0.25 + e.lift, e.z, s);
      if (show) show = s.x > -0.1 && s.x < 1.1 && s.y > -0.1 && s.y < 1.1;
      let n = this.nodes.get(a);
      if (!show) {
        if (n?.shown) {
          n.shown = false;
          n.el.style.visibility = 'hidden';
        }
        continue;
      }
      if (!n) n = this.build(a);
      if (!n.shown) {
        n.shown = true;
        n.el.style.visibility = '';
      }
      place(n.el, n, s.x * W, s.y * H);
      if (n.fill && n.hp !== a.hp) {
        n.hp = a.hp;
        n.fill.style.transform = `scaleX(${Math.max(0, a.hp / a.maxHp).toFixed(3)})`;
      }
    }

    for (let i = 0; i < this.floaters.length; i++) {
      const f = this.floaters[i] as Floater;
      if (!f.live) continue;
      // A hit pause holds the numbers with the picture.
      if (!this.view.hitPaused) f.t += dt;
      const k = f.t / f.life;
      if (k >= 1) {
        f.live = false;
        f.actor = null;
        f.el.style.display = 'none';
        continue;
      }
      let ok: boolean;
      let x = 0;
      let y = 0;
      if (f.actor) {
        const e = f.actor.e;
        const n = this.nodes.get(f.actor);
        const lift = n?.shown ? n.h : 0;
        ok = this.view.project(e.x, e.y + e.height * e.scale + 0.25 + e.lift, e.z, s);
        x = s.x * W + f.dx;
        y = s.y * H - lift - 3 - k * RISE;
      } else {
        ok = this.view.project(f.x, f.y + k * 1.1, f.z, s);
        x = s.x * W;
        y = s.y * H;
      }
      const alpha = ok ? Math.round((k < 0.6 ? 1 : 1 - (k - 0.6) / 0.4) * f.dim * 100) : 0;
      if (f.alpha !== alpha) {
        f.alpha = alpha;
        f.el.style.opacity = alpha === 100 ? '1' : alpha === 0 ? '0' : `${alpha / 100}`;
      }
      if (ok) place(f.el, f, x, y);
    }
  }

  private build(a: Actor): PlateNode {
    const el = this.root.appendChild(document.createElement('div'));
    if (a.npc) {
      el.className = 'np npc';
      el.innerHTML = `${esc(a.name)}<small>${esc(a.title)}</small>`;
    } else {
      el.className = 'np' + (a.elite ? ' elite' : '');
      el.innerHTML = `${esc(a.name)}<small>${esc(t('hud.plateLevel', { level: a.level }))}</small><span class="mini"><i></i><b></b></span>`;
    }
    const n: PlateNode = {
      el,
      px: Number.NaN,
      py: Number.NaN,
      fill: el.querySelector('i'),
      hp: -1,
      h: el.offsetHeight,
      shown: true,
    };
    this.nodes.set(a, n);
    return n;
  }
}
