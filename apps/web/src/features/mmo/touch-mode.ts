// Touch mode (issue 122, client.md §9.5): the stick, the Attack button and the compact HUD of a phone or a tablet. It
// goes by what the player uses, never by the user agent: on from `(pointer: coarse)` or the first finger, off again on
// a mouse press or a key outside a text field. `?touch=1` and `?touch=0` hold it either way. It sets `body.touch`,
// which the vendored sheets (features/world/styles) and mmo.css lay the touch HUD out by.
import { signal } from '@preact/signals';

/** True while the touch HUD shows. */
export const touchMode = signal(false);

let forced: boolean | null = null;
let started = false;

function set(on: boolean): void {
  if (touchMode.peek() !== on) touchMode.value = on;
  document.body.classList.toggle('touch', on);
}

/** A key pressed while writing: it says nothing about the device (a phone's own keyboard sends keys too). */
function writing(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLSelectElement ||
    (target instanceof HTMLElement && target.isContentEditable)
  );
}

const onPointer = (e: PointerEvent): void => {
  if (e.pointerType === 'touch') set(true);
  else if (e.pointerType === 'mouse') set(false);
};

const onKey = (e: KeyboardEvent): void => {
  if (!writing(e.target)) set(false);
};

/** Reads `?touch` and the pointer, then follows the player's input. Once, before the view is made. */
export function startTouchMode(search: URLSearchParams): void {
  if (started) return;
  started = true;
  const q = search.get('touch');
  forced = q === '1' ? true : q === '0' ? false : null;
  set(forced ?? window.matchMedia('(pointer: coarse)').matches);
  if (forced !== null) return;
  window.addEventListener('pointerdown', onPointer, { capture: true, passive: true });
  window.addEventListener('keydown', onKey, { capture: true, passive: true });
}

/** Touch mode's chat: one line and a button until opened (client.md §9.5). */
export const chatOpen = signal(false);
/** Touch mode's quest tracker: folded to its first title, as it starts (a phone's HUD has little room). */
export const trackerFolded = signal(true);
