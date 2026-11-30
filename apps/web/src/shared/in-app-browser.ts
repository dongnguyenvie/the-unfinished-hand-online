// The browser inside another app (Facebook, Messenger, Instagram, Zalo, TikTok, LINE, X, WeChat, an Android WebView).
// Only their user agents tell them apart (docs/decisions.md); a miss treats the page as a real browser's. They cannot
// add to the Home Screen (install-guide.tsx) and some never turn sideways (Facebook's on iPhone), so the rotate hint
// offers to open the page in Safari or Chrome (touch-ui.tsx). Platform and app, never the language.

/** The app whose browser shows the page; `webview` is an Android WebView with no app named. */
export type InApp = 'facebook' | 'messenger' | 'instagram' | 'zalo' | 'tiktok' | 'line' | 'x' | 'wechat' | 'webview';

/** The first match wins, so Messenger (which also carries Facebook's tokens) comes before Facebook. */
const TOKENS: readonly (readonly [InApp, RegExp])[] = [
  // Messenger on iOS: `FBAN/MessengerForiOS`; on Android: `FB_IAB/Orca-Android` (Orca is Messenger's package name).
  ['messenger', /MessengerForiOS|MessengerLite|Orca-Android/],
  // Instagram's own token (it also sends `FBAV` on some builds, hence before Facebook).
  ['instagram', /Instagram/],
  // Facebook: `FBAN` app name and `FBAV` app version (iOS), `FBIOS` (iOS app id), `FB_IAB` in-app browser and `FB4A`
  // Facebook for Android.
  ['facebook', /FBAN|FBAV|FBIOS|FB_IAB|FB4A/],
  // Zalo: `Zalo iOS` / `ZaloTheme` / `Zalo/…`.
  ['zalo', /Zalo/i],
  // TikTok: `BytedanceWebview` (its web view), `musical_ly` (its old package name), `TikTok` (newer builds).
  ['tiktok', /BytedanceWebview|musical_ly|TikTok/],
  // LINE: ` Line/13.x`.
  ['line', /\bLine\//],
  // X (Twitter): `Twitter for iPhone`, `TwitterAndroid`.
  ['x', /Twitter for i|TwitterAndroid/],
  // WeChat: `MicroMessenger`.
  ['wechat', /MicroMessenger/],
  // Any other Android WebView: Chrome marks it `; wv)`.
  ['webview', /; wv\)/],
];

/** The app's own name, a brand that reads the same in every language. */
export const IN_APP_NAME: Readonly<Record<InApp, string>> = {
  facebook: 'Facebook',
  messenger: 'Messenger',
  instagram: 'Instagram',
  zalo: 'Zalo',
  tiktok: 'TikTok',
  line: 'LINE',
  x: 'X',
  wechat: 'WeChat',
  webview: '',
};

/** Which app's browser shows this page, or null in a real browser. */
export function inAppBrowser(ua: string = navigator.userAgent): InApp | null {
  for (const [app, re] of TOKENS) if (re.test(ua)) return app;
  return null;
}

/**
 * A link that leaves the in-app browser for the system's one, at this page (path and query). Android: an intent for
 * Chrome that falls back to the plain address where Chrome is missing. iOS 17 and later: Safari's `x-safari-https`
 * scheme (an app may ignore it; the copy button is there for that).
 */
export function openInBrowserHref(ios: boolean): string {
  const { host, pathname, search, protocol } = location;
  const rest = `${host}${pathname}${search}`;
  if (ios) return `x-safari-${protocol.replace(':', '')}://${rest}`;
  const plain = `${protocol}//${rest}`;
  return (
    `intent://${rest}#Intent;scheme=${protocol.replace(':', '')};package=com.android.chrome;` +
    `S.browser_fallback_url=${encodeURIComponent(plain)};end`
  );
}

/** Copies the page's address: the Clipboard API, else a selected text field and `execCommand('copy')`. */
export async function copyPageLink(): Promise<boolean> {
  const url = location.href;
  try {
    await navigator.clipboard.writeText(url);
    return true;
  } catch {
    // An in-app browser often blocks the Clipboard API: the old way below.
  }
  const field = document.createElement('textarea');
  field.value = url;
  field.readOnly = true;
  field.style.cssText = 'position:fixed;top:0;left:0;opacity:0;font-size:16px';
  document.body.append(field);
  field.select();
  field.setSelectionRange(0, url.length);
  let ok = false;
  try {
    ok = document.execCommand('copy');
  } catch {
    ok = false;
  }
  field.remove();
  return ok;
}
