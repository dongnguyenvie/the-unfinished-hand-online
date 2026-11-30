// What quests draw over the world: name plates on the town folk, with "!" on one who has a quest and "?" on one a quest
// is waiting for, and the arrow at the screen's edge towards the tracked goal. The plates are the HUD's `.np` and the
// arrow is procedural-rpg src/ui/guide.tsx `GuideArrow` (MIT, THIRD_PARTY_NOTICES.md). One pooled node per entity slot,
// so a frame only writes the transforms that moved (`place`); marks are worked out when the quests change.
import type { PencilEntity, PencilView, ScreenPoint } from '@repo/renderer-three/pencil';

import type { ContentText } from '../../shared/i18n/content-text';
import { place, type Placed } from '../world/place';
import type { NpcSeen, Quests } from './quests';
import { npcName } from './story-text';

const RANGE = 36;
const SYMBOL = ['', '!', '?'] as const;
const ARROW =
  '<svg viewBox="0 0 44 44"><path d="M6 22h26M22 10l12 12-12 12" fill="none" stroke="#f1ebdc" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/><path d="M6 22h26M22 10l12 12-12 12" fill="none" stroke="#d64634" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round"/></svg>';

interface PlateNode extends Placed {
  el: HTMLDivElement;
  mark: HTMLElement;
  name: HTMLElement;
  def: number;
  shownMark: number;
  /** The frame that last showed it; -1 while hidden. */
  frame: number;
}

export class QuestMarks {
  private readonly nodes: (PlateNode | undefined)[] = [];
  private readonly live: PlateNode[] = [];
  private readonly at: ScreenPoint = { x: 0, y: 0, w: 0 };
  private readonly arrow: HTMLDivElement;
  private shownArrow = '';
  private frame = 0;

  constructor(
    private readonly view: PencilView,
    private readonly root: HTMLElement,
    arrowRoot: HTMLElement,
    private readonly quests: Quests,
    private readonly content: ContentText,
    /** A click on the arrow: auto-walk to the goal it points at (client spec §9.6). */
    private readonly onArrow: () => void,
    arrowLabel: string,
  ) {
    this.arrow = arrowRoot.appendChild(document.createElement('div'));
    this.arrow.id = 'guide-arrow';
    this.arrow.setAttribute('role', 'button');
    this.arrow.setAttribute('tabindex', '0');
    this.arrow.setAttribute('aria-label', arrowLabel);
    this.arrow.title = arrowLabel;
    this.arrow.innerHTML = ARROW;
    this.arrow.style.display = 'none';
    this.arrow.addEventListener('click', this.onArrowClick);
    this.arrow.addEventListener('keydown', this.onArrowKey);
  }

  private readonly onArrowClick = (e: MouseEvent): void => {
    e.stopPropagation();
    this.onArrow();
  };

  private readonly onArrowKey = (e: KeyboardEvent): void => {
    if (e.code !== 'Enter' && e.code !== 'Space') return;
    e.preventDefault();
    e.stopPropagation();
    this.onArrow();
  };

  begin(): void {
    this.frame++;
  }

  /** Places the plate of the NPC in wire slot `slot`. */
  show(slot: number, e: PencilEntity, def: number, playerX: number, playerZ: number): void {
    const dx = e.x - playerX;
    const dz = e.z - playerZ;
    if (def < 0 || dx * dx + dz * dz > RANGE * RANGE) return;
    const s = this.at;
    if (!this.view.project(e.x, e.y + e.height * e.scale + 0.25 + e.lift, e.z, s)) return;
    if (s.x < -0.1 || s.x > 1.1 || s.y < -0.1 || s.y > 1.1) return;
    const n = this.nodes[slot] ?? this.build(slot);
    if (n.frame < 0) n.el.style.visibility = '';
    n.frame = this.frame;
    if (n.def !== def) {
      n.def = def;
      n.name.textContent = npcName(this.content, def);
      n.el.dataset['npc'] = String(def);
    }
    const mark = this.quests.npcMarks[def] ?? 0;
    if (n.shownMark !== mark) {
      n.shownMark = mark;
      n.mark.textContent = SYMBOL[mark] ?? '';
      // On a crowded spot the one with a quest is on top.
      n.el.style.zIndex = String(mark);
    }
    const size = this.view.renderer.size;
    place(n.el, n, s.x * size.cssW, s.y * size.cssH);
  }

  /** Hides the plates this frame did not place, and points the arrow. */
  end(hx: number, hz: number, npcs: readonly NpcSeen[], count: number, ground: (x: number, z: number) => number): void {
    for (let i = 0; i < this.live.length; i++) {
      const n = this.live[i] as PlateNode;
      if (n.frame >= 0 && n.frame !== this.frame) {
        n.frame = -1;
        n.el.style.visibility = 'hidden';
      }
    }
    const goal = this.quests.goal;
    let t = '';
    if (goal) {
      let gx = goal.x;
      let gz = goal.z;
      for (let i = 0; goal.npc >= 0 && i < count; i++) {
        const n = npcs[i] as NpcSeen;
        if (n.def === goal.npc) {
          gx = n.x;
          gz = n.z;
          break;
        }
      }
      const dx = gx - hx;
      const dz = gz - hz;
      const reach = Math.max(5, goal.r);
      if (dx * dx + dz * dz > reach * reach) t = this.pointAt(gx, ground(gx, gz) + 1, gz, hx, hz);
    }
    if (t !== this.shownArrow) {
      this.shownArrow = t;
      this.arrow.style.display = t ? '' : 'none';
      if (t) this.arrow.style.transform = t;
    }
  }

  /** The arrow's transform towards a goal off the screen, or '' when it is in view. */
  private pointAt(x: number, y: number, z: number, hx: number, hz: number): string {
    const size = this.view.renderer.size;
    const W = size.cssW;
    const H = size.cssH;
    const s = this.at;
    const front = this.view.project(x, y, z, s);
    if (front && s.x > 0.07 && s.x < 0.93 && s.y > 0.12 && s.y < 0.85) return '';
    let dx: number;
    let dy: number;
    if (front) {
      dx = (s.x - 0.5) * W;
      dy = (s.y - 0.5) * H;
    } else {
      const yaw = this.view.camera.yaw;
      const ax = x - hx;
      const az = z - hz;
      dx = ax * Math.cos(yaw) - az * Math.sin(yaw);
      dy = ax * Math.sin(yaw) + az * Math.cos(yaw);
    }
    const l = Math.hypot(dx, dy) || 1;
    // Below, the hotbar and the plates over it take more room than the other edges.
    const room = dy > 0 ? H / 2 - 150 : H / 2 - 46;
    const k = Math.min((W / 2 - 46) / Math.abs(dx / l || 1e-6), Math.max(40, room) / Math.abs(dy / l || 1e-6));
    return `translate(${(W / 2 + (dx / l) * k).toFixed(0)}px, ${(H / 2 + (dy / l) * k).toFixed(0)}px) translate(-50%, -50%) rotate(${Math.atan2(dy, dx).toFixed(2)}rad)`;
  }

  dispose(): void {
    for (const n of this.live) n.el.remove();
    this.live.length = 0;
    this.nodes.length = 0;
    this.arrow.remove();
  }

  private build(slot: number): PlateNode {
    const el = this.root.appendChild(document.createElement('div'));
    el.className = 'np npc';
    const mark = el.appendChild(document.createElement('b'));
    mark.className = 'mmo-mark';
    const name = el.appendChild(document.createElement('span'));
    const n: PlateNode = { el, px: Number.NaN, py: Number.NaN, mark, name, def: -1, shownMark: -1, frame: -1 };
    this.nodes[slot] = n;
    this.live.push(n);
    return n;
  }
}
