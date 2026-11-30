// Rotated mode (client.md §9.5): a way to play held sideways when the page itself cannot turn (Facebook's browser on
// an iPhone never does, nor a phone with its rotation lock on). The upright page becomes a host: it boots no game and
// holds a same-origin frame of itself, sized to the screen's long side by its short side and turned 90° clockwise, so
// the player reads it with the phone turned left (its top to the left). Inside the frame the game sees an ordinary
// landscape viewport: its media queries, `vw` / `vh`, canvas size and safe layout are the landscape ones, and the
// browser hit-tests every touch through the turn (stick, buttons, taps on the world, camera drag and pinch, sheets,
// scrolling, text fields), so no input is remapped by hand. When the page really turns landscape the frame is laid
// flat (CSS only) and the game goes on. The choice is kept per device (`mmo.rotated`, localStorage in try/catch, or
// the tab's `window.name` when storage is refused); Settings' switch or the hint's Tắt turns it off. Nothing here runs
// per frame.
import { t } from '../shared/i18n';

/** The device chose rotated mode. */
const KEY = 'mmo.rotated';
/** The frame's window name: the game inside knows it is the turned one by it, never by its address. */
const FRAME_NAME = 'mmo-rotated';
/** The tab's name when storage is refused: it survives the reload into rotated mode. */
const WANT_NAME = 'mmo-rotated-wanted';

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
  try {
    if (on) localStorage.setItem(KEY, '1');
    else localStorage.removeItem(KEY);
  } catch {
    // Storage refused: the tab's name carries the choice across the reload (rotatedHost clears it).
    top.name = on ? WANT_NAME : '';
  }
  top.location.reload();
}

/**
 * The host's layout: the stage takes the safe area (the frame sees no `env()` insets of its own), and while upright
 * it is that area's height wide and its width tall, turned 90° about its top-left corner and moved right by its
 * height. Landscape lays it flat. The hint rides on the stage, at the top centre of what the player sees.
 */
const CSS = `
html.rot-host,html.rot-host body{position:fixed;inset:0;margin:0;overflow:hidden;background:#1b2330;
  overscroll-behavior:none;touch-action:none}
#rot-stage{--rot-w:calc(100vw - env(safe-area-inset-left,0px) - env(safe-area-inset-right,0px));
  --rot-h:calc(100dvh - env(safe-area-inset-top,0px) - env(safe-area-inset-bottom,0px));
  position:fixed;top:env(safe-area-inset-top,0px);left:env(safe-area-inset-left,0px);
  width:var(--rot-w);height:var(--rot-h)}
#rot-stage>iframe{position:absolute;inset:0;display:block;width:100%;height:100%;border:0;background:#1b2330}
@media (orientation:portrait){#rot-stage{width:var(--rot-h);height:var(--rot-w);transform-origin:0 0;
  transform:translateX(var(--rot-w)) rotate(90deg)}}
#rot-hint{position:absolute;top:4px;left:50%;z-index:1;display:flex;align-items:center;gap:6px;max-width:70%;
  padding:2px 2px 2px 12px;transform:translateX(-50%);border:1.4px solid #d64634;border-radius:14px;
  background:rgba(243,236,220,.94);color:#4a2e18;font:13px/1.25 system-ui,sans-serif;pointer-events:auto}
#rot-hint button{flex:none;width:32px;height:32px;border:0;background:none;color:inherit;font-size:16px;
  touch-action:manipulation}
#rot-hint button.rot-off{width:auto;min-width:32px;padding:0 6px;color:#b23a2a;font:600 13px/1 system-ui,sans-serif;
  text-decoration:underline}
@media (orientation:landscape){#rot-hint{display:none}}
`;

/**
 * At start, before the game: an upright touch page whose device chose rotated mode becomes the host and boots no
 * game (returns true). Anything else (landscape, a mouse, the frame itself, no choice) returns false and boots.
 */
export function rotatedHost(): boolean {
  if (window.parent !== window || !wanted()) return false;
  if (!matchMedia('(orientation: portrait) and (pointer: coarse)').matches) return false;
  if (window.name === WANT_NAME) window.name = '';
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
  frame.addEventListener('load', () => frame.focus());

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
  document.body.append(stage);
  return true;
}
