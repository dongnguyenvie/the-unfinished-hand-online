// The bag's paper doll as the hero's own figure (docs/specs/client.md §10.3): the zone draws a picture of its hero with
// `PencilView.portrait` into the doll's canvas when the doll opens, its size changes or the hero's gear does, never
// every frame; a drag or the ◀ ▶ buttons turn it, one picture a frame at most. The bag panel (economy-ui.tsx) and the zone (mmo-zone.ts) meet only here.

/** A button's turn of the doll (rad), and a drag's per CSS pixel: a full turn across 240 px. */
export const DOLL_STEP = Math.PI / 4;
const DRAG_RAD = (2 * Math.PI) / 240;

let canvas: HTMLCanvasElement | null = null;
/** How far the player turned the doll from its three-quarter view (rad); kept while the page lives. */
let turn = 0;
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

/** The player's turn of the doll (rad), added to its three-quarter view. */
export function dollTurn(): number {
  return turn;
}

/** Turns the doll by `rad` (positive: its face goes to the viewer's right) and draws it again. */
export function turnDoll(rad: number): void {
  turn = (turn + rad) % (2 * Math.PI);
  askDoll();
}

/** A drag of `dx` CSS pixels across the doll. */
export function dragDoll(dx: number): void {
  turnDoll(dx * DRAG_RAD);
}

/** Back to the three-quarter view. */
export function resetDoll(): void {
  turn = 0;
  askDoll();
}
