// Cutscenes (mmo.md §12.1, `play_cue` of a `cutscene` cue): the cue's beats (content/cues.json) one after another,
// each a line of text and somewhere for the camera to look. A beat passes by itself, by a click or by Space; Escape
// skips what is left. The world does not stop: it is a shared one.
import { story } from '@repo/contract';
import { signal } from '@preact/signals';

export type Beat = (typeof story.CUES)[number][number];

export interface Playing {
  cue: number;
  index: number;
}

export class Cutscene {
  readonly now = signal<Playing | null>(null);
  private queue: number[] = [];
  private left = 0;

  /** Plays cue `cue`, after the one running; a cue with no beats (a hint, a sound) is nothing to play. */
  play(cue: number): void {
    if (!story.CUES[cue]?.length) return;
    if (!this.now.peek()) this.start(cue, 0);
    else if (this.now.peek()?.cue !== cue && !this.queue.includes(cue)) this.queue.push(cue);
  }

  /** The beat on screen. */
  beat(): Beat | null {
    const p = this.now.peek();
    return p ? (story.CUES[p.cue]?.[p.index] ?? null) : null;
  }

  next(): void {
    const p = this.now.peek();
    if (!p) return;
    if (p.index + 1 < (story.CUES[p.cue]?.length ?? 0)) {
      this.start(p.cue, p.index + 1);
      return;
    }
    const cue = this.queue.shift();
    if (cue === undefined) this.now.value = null;
    else this.start(cue, 0);
  }

  /** Ends this cutscene and any waiting behind it. */
  skip(): void {
    this.queue.length = 0;
    this.now.value = null;
  }

  /** Counts the beat down; allocates nothing until it passes. */
  frame(dt: number): void {
    if (!this.now.peek()) return;
    this.left -= dt;
    if (this.left <= 0) this.next();
  }

  private start(cue: number, index: number): void {
    this.left = story.CUES[cue]?.[index]?.secs ?? 0;
    this.now.value = { cue, index };
  }
}
