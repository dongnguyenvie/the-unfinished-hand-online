// Touch mode (issue 122, client.md §9.5): the stick, the Attack button and the compact HUD of a phone or a tablet. It
// goes by what the player uses, never by the user agent: on from `(pointer: coarse)` or the first finger, off again on
// a mouse press or a key outside a text field. `?touch=1` and `?touch=0` hold it either way. It sets `body.touch`,
// which the vendored sheets (features/world/styles) and mmo.css lay the touch HUD out by, and `body.upright` beside it
// (always, with `touch`): every rule of it sits in a portrait query, so the page follows the phone as it turns, with no
// listener and no reload.
import { signal } from '@preact/signals';

import { startChatKeyboard } from './chat-keyboard';
import { loadTouchSettings, saveTouchSettings, type TouchSettings } from './mmo-settings';

/** True while the touch HUD shows. */
export const touchMode = signal(false);

let forced: boolean | null = null;
let started = false;

function set(on: boolean): void {
  if (touchMode.peek() !== on) touchMode.value = on;
  document.body.classList.toggle('touch', on);
  // Held upright, a touch page lays the upright HUD out by `body.touch.upright` (mmo.css, in portrait media queries only).
  document.body.classList.toggle('upright', on);
  applyTouchSettings();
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
  // The chat sheet follows the phone's keyboard (chat-keyboard.ts); it does nothing on a page without `visualViewport`.
  startChatKeyboard();
  if (forced !== null) return;
  window.addEventListener('pointerdown', onPointer, { capture: true, passive: true });
  window.addEventListener('keydown', onKey, { capture: true, passive: true });
}

/**
 * The touch stick: forward and right, -1 to 1 each, camera relative like W A S D (0, 0: let go). The page's, not a
 * zone's: a finger that keeps still through a gate sends no event, and the hero runs on in the new zone.
 */
export const stick = { f: 0, r: 0 };

/** Touch mode's chat: one line and a button until opened (client.md §9.5). */
export const chatOpen = signal(false);
/** Touch mode's quest sheet (quest-ui.tsx `QuestSheet`): a tap on the tracker opens it instead of unfolding it. */
export const questSheetOpen = signal(false);

/**
 * This device's touch settings (mmo-settings.ts `TouchSettings`). They show as `body.hud-compact` and `body.no-frame`,
 * set only while touch mode is on (and read by mmo.css only together with `body.touch`), so a desktop never changes
 * with them.
 */
export const touchSettings = signal<TouchSettings>(loadTouchSettings());

function applyTouchSettings(): void {
  const s = touchSettings.peek();
  const on = touchMode.peek();
  document.body.classList.toggle('hud-compact', on && s.compactHud);
  document.body.classList.toggle('no-frame', on && s.hideFrame);
  document.body.classList.toggle('skill-count-3', on && s.skillButtons === 3);
  document.body.classList.toggle('skill-count-4', on && s.skillButtons === 4);
  document.body.classList.toggle('skill-count-5', on && s.skillButtons === 5);
}

export function setTouchSettings(next: TouchSettings): void {
  touchSettings.value = next;
  saveTouchSettings(next);
  applyTouchSettings();
}
