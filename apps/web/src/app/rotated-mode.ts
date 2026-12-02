// Rotated mode (client.md §9.5): a way to play held sideways when the page itself cannot turn (Facebook's browser on
// an iPhone never does, nor a phone with its rotation lock on). The upright page becomes a host: it boots no game and
// holds a same-origin frame of itself, sized to the screen's long side by its short side and turned 90° clockwise, so
// the player reads it with the phone turned left (its top to the left). Inside the frame the game sees an ordinary
// landscape viewport: its media queries, `vw` / `vh`, canvas size and safe layout are the landscape ones, and the
// browser hit-tests every touch through the turn (stick, buttons, taps on the world, camera drag and pinch, sheets,
// scrolling, text fields), so no input is remapped by hand. The frame is only for an upright page: when the page itself
// turns landscape the top page reloads and boots the game with no frame (laying a live frame flat with CSS left taps
// landing beside what is drawn on a real phone), and turned upright again it reloads into the host. The choice is kept
// per device (`mmo.rotated`, localStorage in try/catch, or the tab's `window.name` when storage is refused); Settings'
// switch or the hint's Tắt turns it off. The phone's keyboard does not turn with the frame: it opens upright, along the
// screen's bottom, across what the player reads sideways. So while a text field in the frame has focus, the host shows
// an upright copy of the field just above the keyboard (`typingMirror`): the player turns the phone upright to type and
// reads the text there. The field in the frame keeps the focus and every keystroke, so the keyboard's suggestions,
// Vietnamese input and Enter work as before. Nothing here runs per frame.
import { t } from '../shared/i18n';

/** The device chose rotated mode. */
const KEY = 'mmo.rotated';
/** The frame's window name: the game inside knows it is the turned one by it, never by its address. */
const FRAME_NAME = 'mmo-rotated';
/** The tab's name when storage is refused: it survives the reload into rotated mode. */
const WANT_NAME = 'mmo-rotated-wanted';
/** A turn must hold this long before the page reloads for it, so a quick wobble reloads nothing. */
const TURN_MS = 300;

/** The game page runs inside the rotated mode's frame (the rotate hint never shows there). */
export function rotatedFrame(): boolean {
  return window.parent !== window && window.name === FRAME_NAME;
}

/** The device chose rotated mode (Settings shows it as a switch; inside the frame it is always on). */
export function rotatedOn(): boolean {
  return rotatedFrame() || wanted();
}

function wanted(): boolean {
  if (window.name === WANT_NAME) return true;
  try {
    return localStorage.getItem(KEY) === '1';
  } catch {
    return false;
  }
}

/** Xoay ngang on the rotate hint: remembers the choice and reloads this page as the host. */
export function playRotated(): void {
  setRotated(true);
}

/**
 * Turns rotated mode on or off for this device and reloads the top page (the host, when this runs inside its frame):
 * on, an upright page comes back as the host; off, it comes back as itself, the rotate hint and its choices again.
 * Settings' switch and the host hint's Tắt call it.
 */
export function setRotated(on: boolean): void {
  const top = window.top ?? window;
  if (!on && top.name === WANT_NAME) top.name = '';
  try {
    if (on) localStorage.setItem(KEY, '1');
    else localStorage.removeItem(KEY);
  } catch {
    // Storage refused: the tab's name carries the choice across reloads (each turn of the phone is one).
    top.name = on ? WANT_NAME : '';
  }
  top.location.reload();
}

/**
 * The host's layout: the stage keeps to the safe area (the frame sees no `env()` insets of its own). It is that area's
 * height wide and its width tall, turned 90° about its top-left corner and moved right by the area's width. The hint
 * rides on the stage, at the top centre of what the player sees.
 */
const CSS = `
html.rot-host,html.rot-host body{position:fixed;inset:0;margin:0;overflow:hidden;background:#e8e2d4;
  overscroll-behavior:none;touch-action:none}
#rot-stage{--rot-w:calc(100vw - env(safe-area-inset-left,0px) - env(safe-area-inset-right,0px));
  --rot-h:calc(100dvh - env(safe-area-inset-top,0px) - env(safe-area-inset-bottom,0px));
  position:fixed;top:env(safe-area-inset-top,0px);left:env(safe-area-inset-left,0px);
  width:var(--rot-h);height:var(--rot-w);transform-origin:0 0;transform:translateX(var(--rot-w)) rotate(90deg)}
#rot-stage>iframe{position:absolute;inset:0;display:block;width:100%;height:100%;border:0;background:#e8e2d4}
#rot-hint{position:absolute;top:4px;left:50%;z-index:1;display:flex;align-items:center;gap:6px;max-width:70%;
  padding:2px 2px 2px 12px;transform:translateX(-50%);border:1.4px solid #d64634;border-radius:14px;
  background:rgba(243,236,220,.94);color:#4a2e18;font:13px/1.25 system-ui,sans-serif;pointer-events:auto}
#rot-hint button{flex:none;width:32px;height:32px;border:0;background:none;color:inherit;font-size:16px;
  touch-action:manipulation}
#rot-type{position:fixed;left:0;right:0;top:0;z-index:2;display:none;box-sizing:border-box;
  padding:8px max(12px,env(safe-area-inset-right,0px)) 8px max(12px,env(safe-area-inset-left,0px));
  border-top:1.4px solid #8a6a48;background:rgba(243,236,220,.97);color:#4a2e18;font:16px/1.35 system-ui,sans-serif;
  pointer-events:none}
#rot-type.on{display:block}
#rot-type .rot-type-label{font-size:12px;opacity:.7}
#rot-type .rot-type-text{min-height:1.35em;white-space:pre-wrap;overflow-wrap:anywhere;max-height:4.05em;
  overflow:hidden}
#rot-type .rot-type-text.empty{opacity:.5}
#rot-hint button.rot-off{width:auto;min-width:32px;padding:0 6px;color:#b23a2a;font:600 13px/1 system-ui,sans-serif;
  text-decoration:underline}
`;

/**
 * Reloads the top page once it has turned to the other kind: the host (`host`) when it turns landscape, a plain page
 * of a device that chose rotated mode when a touch screen turns upright. The width must differ from the one the page
 * started with: an on-screen keyboard that resizes the page can make an upright one read as landscape, and it changes
 * the height only.
 */
function reloadOnTurn(host: boolean): void {
  const portrait = matchMedia('(orientation: portrait)');
  const width = window.innerWidth;
  let timer = 0;
  portrait.addEventListener('change', () => {
    clearTimeout(timer);
    timer = window.setTimeout(() => {
      if (portrait.matches === host || window.innerWidth === width) return;
      if (host || (wanted() && matchMedia('(pointer: coarse)').matches)) location.reload();
    }, TURN_MS);
  });
}

/**
 * At start, before the game: an upright touch page whose device chose rotated mode becomes the host and boots no
 * game (returns true). Anything else (landscape, a mouse, the frame itself, no choice) returns false and boots. A
 * top page with the choice also watches for the turn that changes which of the two it should be; the frame never does.
 */
export function rotatedHost(): boolean {
  if (window.parent !== window || !wanted()) return false;
  const host = matchMedia('(orientation: portrait) and (pointer: coarse)').matches;
  reloadOnTurn(host);
  if (!host) return false;
  document.documentElement.classList.add('rot-host');
  document.querySelector('#game')?.remove();
  document.querySelector('#hud')?.remove();
  const style = document.createElement('style');
  style.textContent = CSS;
  document.head.append(style);

  const stage = document.createElement('div');
  stage.id = 'rot-stage';
  const frame = document.createElement('iframe');
  frame.name = FRAME_NAME;
  frame.title = document.title;
  frame.allow = 'autoplay; clipboard-write';
  frame.src = location.href;
  frame.dataset.testid = 'rotated-frame';
  const mirror = typingMirror();
  frame.addEventListener('load', () => {
    frame.focus();
    if (frame.contentDocument) mirror.watch(frame.contentDocument);
  });

  const hint = document.createElement('div');
  hint.id = 'rot-hint';
  hint.setAttribute('role', 'status');
  hint.dataset.testid = 'rotated-hint';
  const text = document.createElement('span');
  text.textContent = t('touch.rotated.hint');
  const off = document.createElement('button');
  off.type = 'button';
  off.className = 'rot-off';
  off.textContent = t('touch.rotated.off');
  off.dataset.testid = 'rotated-hint-off';
  off.addEventListener('click', () => setRotated(false));
  const close = document.createElement('button');
  close.type = 'button';
  close.textContent = '✕';
  close.setAttribute('aria-label', t('touch.rotated.close'));
  close.dataset.testid = 'rotated-hint-close';
  close.addEventListener('click', () => hint.remove());
  hint.append(text, off, close);

  stage.append(frame, hint);
  document.body.append(stage, mirror.el);
  return true;
}

/** A field in the frame the player types into: a text input (not a password) or a text area. */
function typedField(el: EventTarget | null): HTMLInputElement | HTMLTextAreaElement | null {
  const view = (el as Node | null)?.ownerDocument?.defaultView;
  if (!view) return null;
  if (el instanceof view.HTMLTextAreaElement) return el;
  if (!(el instanceof view.HTMLInputElement)) return null;
  return /^(text|search|email|tel|url|number)$/.test(el.type) ? el : null;
}

/**
 * The upright copy of the frame's focused text field, laid just above the keyboard (the visual viewport's bottom).
 * It only shows: the field keeps the focus and the keystrokes. A password is never copied. It listens only while a
 * field has focus, and works on events (focus, input, selection, viewport resize), never per frame.
 */
function typingMirror(): { el: HTMLElement; watch: (doc: Document) => void } {
  const el = document.createElement('div');
  el.id = 'rot-type';
  el.setAttribute('aria-hidden', 'true');
  el.dataset.testid = 'rotated-typing';
  const label = document.createElement('div');
  label.className = 'rot-type-label';
  const text = document.createElement('div');
  text.className = 'rot-type-text';
  el.append(label, text);

  let field: HTMLInputElement | HTMLTextAreaElement | null = null;
  const vv = window.visualViewport;

  const place = (): void => {
    const top = vv ? vv.offsetTop + vv.height : window.innerHeight;
    el.style.transform = `translateY(${Math.max(0, top - el.offsetHeight)}px)`;
  };
  const show = (): void => {
    if (!field) return;
    const value = field.value;
    text.classList.toggle('empty', value === '');
    text.textContent = value === '' ? field.placeholder || ' ' : value;
    place();
  };
  const open = (f: HTMLInputElement | HTMLTextAreaElement): void => {
    field = f;
    label.textContent = (f.getAttribute('aria-label') ?? f.labels?.[0]?.textContent ?? '').trim();
    label.hidden = label.textContent === '';
    el.classList.add('on');
    show();
    vv?.addEventListener('resize', place);
    vv?.addEventListener('scroll', place);
  };
  const close = (): void => {
    field = null;
    el.classList.remove('on');
    label.textContent = '';
    text.textContent = '';
    vv?.removeEventListener('resize', place);
    vv?.removeEventListener('scroll', place);
  };

  const watch = (doc: Document): void => {
    doc.addEventListener('focusin', (e) => {
      const f = typedField(e.target);
      if (f) open(f);
      else close();
    });
    doc.addEventListener('focusout', (e) => {
      if (e.target === field) close();
    });
    doc.addEventListener('input', (e) => {
      if (e.target === field) show();
    });
    // A message sent clears the field without an `input` event.
    doc.addEventListener('keyup', (e) => {
      if (e.target === field) show();
    });
    doc.defaultView?.addEventListener('pagehide', close);
  };
  return { el, watch };
}
