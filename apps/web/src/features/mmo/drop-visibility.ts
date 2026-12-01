// The timer rule of the drop labels (issue 303, client.md §10.4): a label shows by itself for SHOW_FOR seconds after
// its drop was first seen, then fades out; a drop that joins a group starts that group's time again. Past that, a
// label shows only while the player asks for labels (the key is held, the touch toggle is on, the mouse is on a drop
// of the group) or with the "always" setting. No DOM, renderer or i18n import, so Node tests it
// (`test/drop-labels.test.ts`); `drop-labels.ts` places the labels.

/** How a device shows the labels: Auto shows them for SHOW_FOR after a drop, Always keeps them on, Hold only on
 * demand. */
export type LabelMode = 'auto' | 'always' | 'hold';
export const LABEL_MODES: readonly LabelMode[] = ['auto', 'always', 'hold'];

/** How long a label shows by itself after its drop was first seen, or after a drop joined its group (s). */
export const SHOW_FOR = 8;
/** How long a label takes to fade out (s): the CSS transition of `.np.loot` is as long. */
export const FADE = 0.3;

/** Per slot, when its drop was first seen (`-1`: not seen). Fixed, so a frame allocates nothing. */
export class DropTimes {
  private readonly seen: Float64Array;

  constructor(slots: number) {
    this.seen = new Float64Array(slots).fill(-1);
  }

  /** Forgets a drop: when its slot is seen again, its time starts again. */
  forget(slot: number): void {
    this.seen[slot] = -1;
  }

  /** Notes the drop in `slot` seen at `now`; a drop seen before keeps its time. */
  see(slot: number, now: number): void {
    if ((this.seen[slot] as number) < 0) this.seen[slot] = now;
  }

  /** The latest first-seen time of the drop in `slot` and of `latest` so far. */
  latest(slot: number, latest: number): number {
    return Math.max(this.seen[slot] as number, latest);
  }

  /** The time a label shows until when the latest drop of its group was first seen at `seen`. */
  static until(seen: number): number {
    return seen + SHOW_FOR;
  }
}

/**
 * Whether a group's label is shown at `now`: until `until` in Auto (then it fades, see FADE), while `asked` in Auto and
 * Hold, always in Always. `asked` is true while the player asks for labels: the key is held, the touch toggle is on
 * or the mouse is on a drop of the group.
 */
export function labelShown(until: number, now: number, asked: boolean, mode: LabelMode): boolean {
  if (mode === 'always' || asked) return true;
  return mode === 'auto' && now < until;
}

/** Whether a label whose showing ended at `until` is still fading at `now` (it keeps its place and takes no pointer). */
export function labelFading(until: number, now: number): boolean {
  return now >= until && now < until + FADE;
}
