// Moves a DOM node (a name plate, a damage number, a speech bubble) to a point on the screen. The transform is written
// in tenths of a CSS pixel, as before, but only when that number changes: a plate over a figure that stands still while
// the camera does not move costs no string and no style recalculation (issue 169). Every frame used to write every
// shown plate, so a crowd in town or a boss fight with its adds restyled every plate each frame.

/** The position a node was last placed at, in tenths of a CSS pixel; `NaN` before the first. */
export interface Placed {
  px: number;
  py: number;
}

/** Writes `translate(x, y) translate(-50%, -100%)` (the node sits above the point) when it moved by 0.1 px or more. */
export function place(el: HTMLElement, at: Placed, x: number, y: number): void {
  const px = Math.round(x * 10);
  const py = Math.round(y * 10);
  if (px === at.px && py === at.py) return;
  at.px = px;
  at.py = py;
  el.style.transform = `translate(${px / 10}px, ${py / 10}px) translate(-50%, -100%)`;
}
