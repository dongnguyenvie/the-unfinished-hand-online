// The notice of what this browser keeps (docs/privacy.md), shown on the site and at /play/ until its button is
// pressed. It only informs: nothing in the app reads this to decide what to store. No browser or locale imports, so the
// site build can read the key.

export const NOTICE_STORAGE_KEY = 'game.cookieNotice';

/** False when storage is blocked: the notice then shows on every page. */
export function noticeSeen(): boolean {
  try {
    return localStorage.getItem(NOTICE_STORAGE_KEY) === '1';
  } catch {
    return false;
  }
}

export function markNoticeSeen(): void {
  try {
    localStorage.setItem(NOTICE_STORAGE_KEY, '1');
  } catch {
    // Storage is off: closed for this page only.
  }
}
