// How many frames the page draws a second (docs/performance.md "Heat", docs/decisions.md): the Frame rate setting
// while the hero plays, and a quiet 30 when nothing moves fast on screen or nobody is looking: the title and
// character screens, the Esc menu, Settings, Account and the zone map over the world, and a window without focus.
// A hidden tab draws nothing (the browser stops rAF).
import { computed, signal, type ReadonlySignal } from '@preact/signals';

import type { FrameRate } from './mmo-settings';

/** Frames a second on the quiet screens. */
export const QUIET_FPS = 30;

/** The cap to draw at: the setting, or the quiet rate when that is lower. 0: every display refresh. */
export function capFor(setting: FrameRate, quiet: boolean): number {
  if (!quiet) return setting;
  return setting > 0 ? Math.min(setting, QUIET_FPS) : QUIET_FPS;
}

/** True while the browser window has the keyboard focus (blur and focus events). */
export function windowFocus(): ReadonlySignal<boolean> {
  const on = signal(document.hasFocus());
  window.addEventListener('focus', () => (on.value = true));
  window.addEventListener('blur', () => (on.value = false));
  return on;
}

/** The cap, from the setting and whether a quiet screen shows. */
export function frameCap(setting: () => FrameRate, quiet: () => boolean): ReadonlySignal<number> {
  return computed(() => capFor(setting(), quiet()));
}
