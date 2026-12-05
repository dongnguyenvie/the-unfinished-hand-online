// The bag's paper doll as the hero's own figure (docs/specs/client.md §10.3): the zone draws a picture of its hero with
// `PencilView.portrait` into the doll's canvas when the doll opens, its size changes or the hero's gear does, never
// every frame. The bag panel (economy-ui.tsx) and the zone (mmo-zone.ts) meet only here.

let canvas: HTMLCanvasElement | null = null;
let painted: (() => void) | null = null;
let due = false;

/** The doll's canvas is shown: draw into it next frame, and call `onPainted` after each picture. */
export function attachDoll(c: HTMLCanvasElement, onPainted: () => void): void {
  canvas = c;
  painted = onPainted;
  due = true;
}

/** The doll is gone. */
export function detachDoll(c: HTMLCanvasElement): void {
  if (canvas !== c) return;
  canvas = null;
  painted = null;
  due = false;
}

/** Something on the hero changed: a new picture next frame, when a doll is shown. */
export function askDoll(): void {
  if (canvas) due = true;
}

/** The canvas to draw this frame (once per ask), or null. */
export function dollDue(): HTMLCanvasElement | null {
  if (!due || !canvas) return null;
  due = false;
  return canvas;
}

/** The picture was drawn. */
export function dollPainted(): void {
  painted?.();
}
