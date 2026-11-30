// Chat over heads (mmo.md §11.1): a pencil speech bubble with three moving dots over a player who is typing a say line
// (the room's `Typing` event), and a short-lived bubble with what a player said on the say channel. Party, guild,
// world and whisper lines never show here, and `Social` drops muted players before a line reaches `say`. One pooled
// node per avatar slot, like `avatar-plates.ts`: a frame writes a transform when it moved; text and classes change on events.
import type { PencilEntity, PencilView, ScreenPoint } from '@repo/renderer-three/pencil';

import { place, type Placed } from '../world/place';

/** Seconds a said line stays up. */
const SAY_S = 5;
/** Longest said text shown; the rest is cut at a word with an ellipsis. */
const SAY_CHARS = 64;
/** A typing flag the room stopped repeating (out of view, lost) fades after this many seconds. */
const TYPING_S = 4.5;
const RANGE = 36;

interface BubbleNode extends Placed {
  el: HTMLDivElement;
  text: HTMLElement;
  /** '' hidden, 'typing' or 'say': the class written. */
  shown: string;
  frame: number;
}

/** Cuts `text` to `SAY_CHARS`, at a word when one ends near the cut. Called once per line. */
export function bubbleText(text: string): string {
  const flat = text.replace(/\s+/g, ' ').trim();
  if (flat.length <= SAY_CHARS) return flat;
  const cut = flat.slice(0, SAY_CHARS);
  const space = cut.lastIndexOf(' ');
  return `${(space > SAY_CHARS * 0.6 ? cut.slice(0, space) : cut).trimEnd()}…`;
}

export class ChatBubbles {
  private readonly nodes: (BubbleNode | undefined)[] = [];
  private readonly live: BubbleNode[] = [];
  /** Per avatar slot, in `scene.time` seconds. */
  private readonly typingUntil: number[] = [];
  private readonly sayUntil: number[] = [];
  private readonly sayText: string[] = [];
  private readonly at: ScreenPoint = { x: 0, y: 0, w: 0 };
  private frame = 0;
  private now = 0;

  constructor(
    private readonly view: PencilView,
    private readonly root: HTMLElement,
  ) {}

  /** The `Typing` zone event of avatar `slot`. */
  typing(slot: number, on: boolean, now: number): void {
    this.typingUntil[slot] = on ? now + TYPING_S : 0;
  }

  /** A say line of avatar `slot`: it ends the typing bubble. */
  say(slot: number, text: string, now: number): void {
    const line = bubbleText(text);
    if (!line) return;
    this.sayText[slot] = line;
    this.sayUntil[slot] = now + SAY_S;
    this.typingUntil[slot] = 0;
    const n = this.nodes[slot];
    if (n) n.shown = '';
  }

  /** Avatar `slot` is another entity now (it left, or the slot was reused). */
  forget(slot: number): void {
    this.typingUntil[slot] = 0;
    this.sayUntil[slot] = 0;
  }

  begin(now: number): void {
    this.frame++;
    this.now = now;
  }

  /** Places the bubble of avatar `slot`, if it has one. */
  show(slot: number, e: PencilEntity, playerX: number, playerZ: number): void {
    const now = this.now;
    const say = (this.sayUntil[slot] ?? 0) > now;
    const typing = !say && (this.typingUntil[slot] ?? 0) > now;
    if ((!say && !typing) || e.dead) return;
    const dx = e.x - playerX;
    const dz = e.z - playerZ;
    if (dx * dx + dz * dz > RANGE * RANGE) return;
    const s = this.at;
    if (!this.view.project(e.x, e.y + e.height * e.scale + 0.25 + e.lift, e.z, s)) return;
    if (s.x < -0.1 || s.x > 1.1 || s.y < -0.1 || s.y > 1.1) return;
    const n = this.nodes[slot] ?? this.build(slot);
    if (n.frame < 0) n.el.style.visibility = '';
    n.frame = this.frame;
    const want = say ? 'say' : 'typing';
    if (n.shown !== want) {
      n.shown = want;
      n.el.className = `chat-bubble ${want}`;
      n.text.textContent = say ? (this.sayText[slot] ?? '') : '';
    }
    const size = this.view.renderer.size;
    place(n.el, n, s.x * size.cssW, s.y * size.cssH);
  }

  /** Hides the bubbles this frame did not place. */
  end(): void {
    for (let i = 0; i < this.live.length; i++) {
      const n = this.live[i] as BubbleNode;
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

  private build(slot: number): BubbleNode {
    const el = this.root.appendChild(document.createElement('div'));
    el.setAttribute('data-testid', 'chat-bubble');
    const text = el.appendChild(document.createElement('span'));
    const dots = el.appendChild(document.createElement('b'));
    dots.className = 'dots';
    dots.setAttribute('aria-hidden', 'true');
    for (let i = 0; i < 3; i++) dots.appendChild(document.createElement('i'));
    const n: BubbleNode = { el, px: Number.NaN, py: Number.NaN, text, shown: '', frame: -1 };
    this.nodes[slot] = n;
    this.live.push(n);
    return n;
  }
}
