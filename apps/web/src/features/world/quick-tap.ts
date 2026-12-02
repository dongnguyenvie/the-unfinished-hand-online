// Touch buttons that act on the press, not on the click (client.md §9.5 "Taps while the stick is held"). A click
// is sent only when the finger lifts, and a second finger tapping while another holds the stick often gets no click
// at all (pointer events arrive, the click does not), so a fight button waiting for it loses taps. The button acts on
// the touch pointer instead and drops the click that follows; a click with no such press before it (a keyboard, a
// switch, a screen reader, a mouse) still acts.

/** A click this soon after a press that acted is that same tap. */
const SAME_TAP_MS = 800;
/** A release this far (px) outside the button is a finger slid away, not a tap. */
const SLIP = 14;

/** When a press last acted; kept in a `useRef` per button. */
export interface QuickTap {
  at: number;
}

export const quickTap = (): QuickTap => ({ at: -SAME_TAP_MS });

/** True for the pointers that skip the click: a finger or a pen. */
export const isTouch = (e: PointerEvent): boolean => e.pointerType === 'touch' || e.pointerType === 'pen';

/** Marks that a press acted. */
export const acted = (q: QuickTap): void => {
  q.at = performance.now();
};

/** The click's turn: true when it is the echo of a press that acted, and it must do nothing. */
export const echo = (q: QuickTap): boolean => performance.now() - q.at < SAME_TAP_MS;

/** Whether the pointer lifted on, or near, the button it went down on (touch pointers stay with it when they slide off). */
export const onButton = (e: PointerEvent): boolean => {
  const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
  return (
    e.clientX >= r.left - SLIP &&
    e.clientX <= r.right + SLIP &&
    e.clientY >= r.top - SLIP &&
    e.clientY <= r.bottom + SLIP
  );
};
