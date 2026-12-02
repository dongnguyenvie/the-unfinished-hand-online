// The phone's chat and its keyboard (client.md §9.5, "Chat and the keyboard"). While the chat field has the focus on a
// touch page, this sets the box the keyboard leaves as CSS variables on `<body>` (`--vv-top`, `--vv-h`, `--kb-b`, in
// px) and the classes `kb-up` (a keyboard covers the page's bottom) and `kb-compact` (what is left is too short for
// the title and the tabs: landscape). mmo.css lays the sheet on the keyboard by them, so the composer sits right
// above it and the last lines of the log use the height that remains. A tap outside the sheet closes the keyboard.
// Everything is event driven (focus, visual viewport resize and scroll, pointerdown); nothing runs per frame. Without
// `visualViewport`, or on a mouse page, it sets nothing and the sheet is as it was.
import { currentKeyboardBox, watchVisualViewport } from '../../shared/keyboard-viewport';

/** The visible height under which the title and the tabs fold and the chat is one row and a few lines. */
export const COMPACT_BELOW_PX = 340;
/** After the field loses the focus the layout waits this long before it lets go: a pick in the channel select or a
 *  button that gives the focus straight back must not make the sheet jump down and up again. */
const RELEASE_MS = 150;
/** iOS can leave the page panned after the keyboard closes (its visual viewport's `offsetTop` is late to return to 0). */
const RESET_SCROLL_MS = 350;

let started = false;
let focused = false;
let stopWatching: (() => void) | null = null;
let release = 0;

function field(target: EventTarget | null): boolean {
  return target instanceof HTMLInputElement && target.id === 'chat-input';
}

function clear(): void {
  const b = document.body;
  b.classList.remove('kb-up', 'kb-compact');
  b.style.removeProperty('--vv-top');
  b.style.removeProperty('--vv-h');
  b.style.removeProperty('--kb-b');
}

function apply(): void {
  const b = document.body;
  if (!focused || !b.classList.contains('touch')) {
    clear();
    return;
  }
  const box = currentKeyboardBox();
  if (!box.up) {
    clear();
    return;
  }
  b.style.setProperty('--vv-top', `${box.top}px`);
  b.style.setProperty('--vv-h', `${box.height}px`);
  b.style.setProperty('--kb-b', `${box.bottom}px`);
  b.classList.add('kb-up');
  b.classList.toggle('kb-compact', box.height < COMPACT_BELOW_PX);
}

function resetScroll(): void {
  window.setTimeout(() => {
    if (focused) return;
    if (window.scrollX !== 0 || window.scrollY !== 0) window.scrollTo(0, 0);
    const se = document.scrollingElement;
    if (se && se.scrollTop !== 0) se.scrollTop = 0;
  }, RESET_SCROLL_MS);
}

/** Tap outside the chat sheet while the keyboard is up: close the keyboard. The tap itself goes on to what it hit. */
function onPointerDown(e: PointerEvent): void {
  if (!document.body.classList.contains('kb-up')) return;
  const at = e.target;
  if (at instanceof Element && at.closest('#chat')) return;
  const el = document.activeElement;
  if (field(el)) (el as HTMLInputElement).blur();
}

/** Once, at start (touch-mode.ts): follows the chat field's focus. Does nothing where there is no `visualViewport`. */
export function startChatKeyboard(): void {
  if (started || !window.visualViewport) return;
  started = true;
  document.addEventListener('focusin', (e) => {
    if (!field(e.target)) return;
    window.clearTimeout(release);
    focused = true;
    stopWatching ??= watchVisualViewport(apply);
    apply();
  });
  document.addEventListener('focusout', (e) => {
    if (!field(e.target)) return;
    window.clearTimeout(release);
    release = window.setTimeout(() => {
      focused = false;
      stopWatching?.();
      stopWatching = null;
      apply();
      resetScroll();
    }, RELEASE_MS);
  });
  document.addEventListener('pointerdown', onPointerDown, { capture: true, passive: true });
  window.addEventListener('pagehide', clear);
}
