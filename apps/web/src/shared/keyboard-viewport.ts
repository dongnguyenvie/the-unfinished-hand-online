// The phone's on-screen keyboard as the page can see it (client.md §9.5, "Chat and the keyboard"). On iOS, and on
// Chrome for Android since 108, the keyboard does not resize the page: the layout viewport keeps its size and the
// visual viewport (`window.visualViewport`) shrinks to what is left above the keyboard, and may pan down inside the
// layout viewport. `interactive-widget` is no help (Safari ignores it, an iPhone home-screen app too). So a sheet that
// must sit on the keyboard reads the visual viewport. Everything here is event driven (`resize` and `scroll` of the
// visual viewport), never per frame; without `visualViewport` nothing is reported and the page lays out as it did.

/** Less than this much covered at the bottom is a toolbar or a keyboard accessory bar, not the keyboard. */
export const KEYBOARD_MIN_PX = 100;

/** What the keyboard leaves of the layout viewport, in CSS px of the layout viewport. */
export interface KeyboardBox {
  /** The keyboard covers the page's bottom. */
  up: boolean;
  /** The visible area's top edge, from the layout viewport's top (the page panned down when positive). */
  top: number;
  /** The visible area's height above the keyboard. */
  height: number;
  /** The keyboard's height: from the visible area's bottom edge to the layout viewport's bottom. */
  bottom: number;
}

/** The visual viewport's two numbers that matter, so a test needs no browser. */
export interface ViewportLike {
  height: number;
  offsetTop: number;
}

/** Pure: the box above the keyboard for a visual viewport inside a layout viewport `innerHeight` tall. */
export function keyboardBox(vv: ViewportLike | null | undefined, innerHeight: number): KeyboardBox {
  if (!vv || !(innerHeight > 0)) return { up: false, top: 0, height: Math.max(0, innerHeight), bottom: 0 };
  const top = Math.max(0, Math.round(vv.offsetTop));
  const height = Math.max(0, Math.round(vv.height));
  const bottom = Math.max(0, Math.round(innerHeight - vv.offsetTop - vv.height));
  // By the lost height, not by `bottom`: iOS can pan the page by the keyboard's whole height, and `bottom` is then 0.
  return { up: innerHeight - height >= KEYBOARD_MIN_PX, top, height, bottom };
}

/** The box now (the layout viewport's size where the browser has no `visualViewport`). */
export function currentKeyboardBox(): KeyboardBox {
  // Some iOS versions shrink `innerHeight` with the keyboard; the root's client height stays the layout viewport's.
  return keyboardBox(window.visualViewport, Math.max(window.innerHeight, document.documentElement.clientHeight));
}

/** Calls `fn` whenever the visual viewport resizes or pans; returns the remover. A no-op without `visualViewport`. */
export function watchVisualViewport(fn: () => void): () => void {
  const vv = window.visualViewport;
  if (!vv) return () => {};
  vv.addEventListener('resize', fn);
  vv.addEventListener('scroll', fn);
  return () => {
    vv.removeEventListener('resize', fn);
    vv.removeEventListener('scroll', fn);
  };
}
