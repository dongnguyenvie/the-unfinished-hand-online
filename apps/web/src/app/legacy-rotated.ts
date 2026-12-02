// What the removed rotated mode left behind (docs/decisions.md, 2026-12-02): the device's choice, `mmo.rotated` in
// localStorage, and the tab's `window.name` (`mmo-rotated-wanted` on the top page, `mmo-rotated` on the game's frame).
// Both are cleared at start, so a player who had chosen it lands in the normal game with nothing to turn off. An old
// host page still open in a tab (loaded before this release) holds a frame of this page: that frame leaves it by
// replacing the top page with its own address, which loads the plain game. The key is gone by then, so nothing
// reloads twice. Once at start; storage may be refused, so every access is in try/catch.

const KEY = 'mmo.rotated';
const FRAME_NAME = 'mmo-rotated';
const WANT_NAME = 'mmo-rotated-wanted';

/** Clears the old choice. True when this page was an old host's frame and is replacing its host: do not boot. */
export function clearRotated(): boolean {
  try {
    localStorage.removeItem(KEY);
  } catch {
    // Storage refused: there is no key to clear.
  }
  const inFrame = window.parent !== window && window.name === FRAME_NAME;
  if (window.name === WANT_NAME || window.name === FRAME_NAME) window.name = '';
  if (!inFrame) return false;
  try {
    const top = window.top;
    if (top) {
      if (top.name === WANT_NAME) top.name = '';
      top.location.replace(location.href);
      return true;
    }
  } catch {
    // A top page of another origin cannot be told: the frame plays as it is.
  }
  return false;
}
