// When one-off GPU work may run on the title without the player feeling it (docs/performance.md, "Windows (geekom):
// sign-in before the world"). On ANGLE D3D11 (Chrome and Edge on Windows) a program's first draw holds the GPU process
// for 0.5–3 s, the title's first frame for 6 s or more, and the GPU process also paints the page: a key typed in the
// sign-in card meanwhile shows that late. The title saves that work for a moment without keys or clicks.

/** Quiet this long after the last key, click or text input. */
const QUIET_MS = 2000;
/**
 * Much longer while a text field has the focus: the player is filling a form (sign-in, sign-up, a hero's name) and a
 * pause there is mostly thinking, so the work starts only once they look away for good.
 */
const QUIET_FIELD_MS = 15_000;

const EVENTS = ['keydown', 'pointerdown', 'input', 'compositionupdate'] as const;

/** A field the player types in (not a checkbox, a slider or a button). */
function typingField(a: EventTarget | null): boolean {
  if (a instanceof HTMLTextAreaElement) return true;
  if (!(a instanceof HTMLInputElement)) return false;
  const k = a.type;
  return k === 'text' || k === 'password' || k === 'email' || k === 'search' || k === 'tel' || k === 'number';
}

/**
 * A check for "the player is not typing or clicking now", given the frame's time (rAF `now`). Listens on the window
 * for the page's lifetime; the focus is followed by its events, so the check reads no DOM and allocates nothing.
 */
export function inputQuiet(): (now: number) => boolean {
  let lastInput = -Infinity;
  let inField = typingField(document.activeElement);
  const opts = { capture: true, passive: true };
  const touched = (): void => {
    lastInput = performance.now();
  };
  for (const type of EVENTS) window.addEventListener(type, touched, opts);
  window.addEventListener('focusin', (e) => (inField = typingField(e.target)), opts);
  window.addEventListener('focusout', () => (inField = false), opts);
  return (now) => now - lastInput > (inField ? QUIET_FIELD_MS : QUIET_MS);
}
