// What quests draw over the world: name plates on the town folk, with "!" on one who has a quest and "?" on one a quest
// is waiting for, and the arrow at the screen's edge towards the tracked goal. The plates are the HUD's `.np` and the
// arrow is procedural-rpg src/ui/guide.tsx `GuideArrow` (MIT, THIRD_PARTY_NOTICES.md). One pooled node per entity slot,
// so a frame only writes transforms; marks are worked out when the quests change.
import { story } from '@repo/contract';
import type { PencilEntity, PencilView, ScreenPoint } from '@repo/renderer-three/pencil';
import { effect } from '@preact/signals';

import type { ContentText } from '../../shared/i18n/content-text';
import type { NpcSeen, Quests } from './quests';
import { npcName } from './story-text';

const RANGE = 36;
/** `story.NPCS` marks: none, a quest to give, a quest waiting for them. */
const OFFER = 1;
const WAITING = 2;
const SYMBOL = ['', '!', '?'] as const;
const ARROW =
  '<svg viewBox="0 0 44 44"><path d="M6 22h26M22 10l12 12-12 12" fill="none" stroke="#f1ebdc" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/><path d="M6 22h26M22 10l12 12-12 12" fill="none" stroke="#d64634" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round"/></svg>';

interface PlateNode {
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
  private readonly marks = new Uint8Array(story.NPCS.length);
  private readonly at: ScreenPoint = { x: 0, y: 0, w: 0 };
  private readonly arrow: HTMLDivElement;
  private shownArrow = '';
  private frame = 0;
  private readonly stop: () => void;

  constructor(
    private readonly view: PencilView,
    private readonly root: HTMLElement,
    arrowRoot: HTMLElement,
    private readonly quests: Quests,
    private readonly content: ContentText,
  ) {
    this.arrow = arrowRoot.appendChild(document.createElement('div'));
    this.arrow.id = 'guide-arrow';
    this.arrow.setAttribute('aria-hidden', 'true');
    this.arrow.innerHTML = ARROW;
    this.arrow.style.display = 'none';
    this.stop = effect(() => this.refresh());
  }

  private refresh(): void {
    const active = this.quests.active.value;
    const open = this.quests.open.value;
    this.marks.fill(0);
    for (const id of open) {
      const q = story.QUESTS[id];
      if (q?.giver === 'npc' && q.giverNpc >= 0) this.marks[q.giverNpc] = OFFER;
    }
    for (const a of active) {
      const q = story.QUESTS[a.quest];
      if (!q) continue;
      if (a.ready) {
        if (q.turnIn >= 0) this.marks[q.turnIn] = WAITING;
        continue;
      }
      const stage = q.stages[a.stage];
      stage?.objectives.forEach((o, i) => {
        if ((o.kind === 'talk' || o.kind === 'deliver') && ((a.done >> i) & 1) === 0) this.marks[o.npc] = WAITING;
      });
    }
  }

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
    const mark = this.marks[def] ?? 0;
    if (n.shownMark !== mark) {
      n.shownMark = mark;
      n.mark.textContent = SYMBOL[mark] ?? '';
    }
    const size = this.view.renderer.size;
    n.el.style.transform = `translate(${(s.x * size.cssW).toFixed(1)}px, ${(s.y * size.cssH).toFixed(1)}px) translate(-50%, -100%)`;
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
    const k = Math.min((W / 2 - 46) / Math.abs(dx / l || 1e-6), (H / 2 - 46) / Math.abs(dy / l || 1e-6));
    return `translate(${(W / 2 + (dx / l) * k).toFixed(0)}px, ${(H / 2 + (dy / l) * k).toFixed(0)}px) translate(-50%, -50%) rotate(${Math.atan2(dy, dx).toFixed(2)}rad)`;
  }

  dispose(): void {
    this.stop();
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
    const n: PlateNode = { el, mark, name, def: -1, shownMark: -1, frame: -1 };
    this.nodes[slot] = n;
    this.live.push(n);
    return n;
  }
}
