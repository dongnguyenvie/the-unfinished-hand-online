// Fullscreen for the game page (/play/): the Fullscreen API on the page's root, so the canvas and the whole HUD go
// with it. Browsers only enter fullscreen from a user gesture, so the stored setting is a wish: `armFullscreen` enters
// at the next click or key press instead of on load, and the landing page's Play now never asks for it.
import { signal } from '@preact/signals';

/** True while the page is fullscreen (any cause, Esc and F11 included). */
export const fullscreenOn = signal(false);

/** F10: Alt+Enter is taken by some browsers and systems, F11 is the browser's own fullscreen. */
export const FULLSCREEN_KEY = 'F10';

const root = (): HTMLElement => document.documentElement;

/** iPhone Safari has no element fullscreen; an embedding frame may forbid it. */
export function canFullscreen(): boolean {
  return document.fullscreenEnabled === true && typeof root().requestFullscreen === 'function';
}

/** Enters or leaves fullscreen. Call it from a user gesture (a click or a key press). */
export function setFullscreen(on: boolean): void {
  if (!canFullscreen() || on === !!document.fullscreenElement) return;
  const done = on ? root().requestFullscreen({ navigationUI: 'hide' }) : document.exitFullscreen();
  done.catch((e: unknown) => console.warn('fullscreen refused', e));
}

export function toggleFullscreen(): void {
  setFullscreen(!document.fullscreenElement);
}

let installed = false;
let changed: ((on: boolean) => void) | null = null;

/**
 * Listens for `fullscreenchange` (the button, F10, Esc or the browser leaving it) and for F10. `onChange` runs after
 * every change, with the new state: the caller resizes the view and remembers the choice. Installed once per page.
 */
export function installFullscreen(onChange: (on: boolean) => void): void {
  changed = onChange;
  if (installed) return;
  installed = true;
  fullscreenOn.value = !!document.fullscreenElement;
  document.addEventListener('fullscreenchange', () => {
    const on = !!document.fullscreenElement;
    fullscreenOn.value = on;
    changed?.(on);
  });
  window.addEventListener('keydown', (e) => {
    if (e.code !== FULLSCREEN_KEY || e.repeat || e.altKey || e.ctrlKey || e.metaKey) return;
    // F10 also opens the menu bar of some browsers.
    e.preventDefault();
    toggleFullscreen();
  });
}

let armed: (() => void) | null = null;

/** The setting is on: enter fullscreen at the next user gesture on the page (not before: the browser would refuse). */
export function armFullscreen(): void {
  if (armed || !canFullscreen() || document.fullscreenElement) return;
  const go = (e: Event): void => {
    // F10 itself toggles; let it do so alone.
    if (e instanceof KeyboardEvent && (e.code === FULLSCREEN_KEY || e.code === 'Escape')) return;
    disarmFullscreen();
    setFullscreen(true);
  };
  window.addEventListener('pointerup', go, true);
  window.addEventListener('keyup', go, true);
  armed = () => {
    window.removeEventListener('pointerup', go, true);
    window.removeEventListener('keyup', go, true);
  };
}

export function disarmFullscreen(): void {
  armed?.();
  armed = null;
}
