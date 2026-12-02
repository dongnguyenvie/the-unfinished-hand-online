// The browser inside another app (Facebook, Messenger, Instagram, Threads, Zalo, TikTok, ...; an Android WebView or an
// iOS WKWebView of an app it cannot name). Only their user agents tell them apart (docs/decisions.md); a miss treats
// the page as a real browser's. They cannot add to the Home Screen, so the install guide (install-guide.tsx) says to
// open the page in Safari or Chrome first. Platform and app, never the language.

/** The app whose browser shows the page; `webview` is a web view in an app it cannot name (Android or iOS). */
export type InApp =
  | 'threads'
  | 'messenger'
  | 'instagram'
  | 'facebook'
  | 'zalo'
  | 'tiktok'
  | 'line'
  | 'x'
  | 'wechat'
  | 'pinterest'
  | 'snapchat'
  | 'linkedin'
  | 'reddit'
  | 'discord'
  | 'telegram'
  | 'gmail'
  | 'google'
  | 'kakaotalk'
  | 'naver'
  | 'webview';

/**
 * The first match wins, so Threads and Messenger (which may also carry Instagram's or Facebook's tokens) come first.
 * An iPhone page with none of them is still an app's web view when its agent lacks Safari's own token (`iosWebView`).
 */
const TOKENS: readonly (readonly [InApp, RegExp])[] = [
  // Threads: Meta's app codename `Barcelona` (`Barcelona 307.0.0.31.105 (iPhone14,5; iOS 17_1; ...)`, on Android
  // `Barcelona 289.0.0.x Android (...)`); `Threads` in case a build names itself.
  ['threads', /\bBarcelona\b|\bThreads\b/],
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
  // Pinterest: `[Pinterest/iOS]`, `Pinterest/0.2` on Android.
  ['pinterest', /Pinterest/],
  // Snapchat: `Snapchat/12.x`.
  ['snapchat', /Snapchat/],
  // LinkedIn: `[LinkedInApp]`.
  ['linkedin', /LinkedInApp/],
  // Reddit: `Reddit/Version 2024.x` (iOS) and `Reddit/` builds on Android.
  ['reddit', /\bReddit\//],
  // Discord: `Discord/` (iOS builds that keep their web view).
  ['discord', /\bDiscord\//],
  // Telegram: `Telegram` on iOS where it names itself; on Android it is a plain `; wv)` web view (below).
  ['telegram', /Telegram/],
  // Gmail: `Gmail/`, and Google's own iOS web view token `GoogleWv/` (Gmail, Gemini, ...).
  ['gmail', /\bGmail\b|GoogleWv\//],
  // The Google app: `GSA/` (Google Search App) on iOS and Android.
  ['google', /\bGSA\//],
  // KakaoTalk: `KAKAOTALK 10.x`.
  ['kakaotalk', /KAKAOTALK/i],
  // Naver: `NAVER(inapp; search; ...)`.
  ['naver', /\bNAVER\b/],
  // Any other Android WebView: Chrome marks it `; wv)`.
  ['webview', /; wv\)/],
];

/**
 * An app's WKWebView on an iPhone or iPad: WebKit's agent without Safari's `Safari/` token, and none of the other iOS
 * browsers (Chrome `CriOS`, Firefox `FxiOS`, Edge `EdgiOS`, Opera `OPiOS`, which drop it too). The game opened from the
 * Home Screen also lacks `Safari/`, so `standalone` rules it out.
 */
function iosWebView(ua: string, standalone: boolean): boolean {
  return (
    !standalone &&
    /\b(iPhone|iPad|iPod)\b/.test(ua) &&
    /AppleWebKit\//.test(ua) &&
    !/Safari\//.test(ua) &&
    !/CriOS|FxiOS|EdgiOS|OPiOS/.test(ua)
  );
}

/** Which app's browser shows this page, or null in a real browser (or the game opened from the Home Screen). */
export function inAppBrowser(
  ua: string = navigator.userAgent,
  standalone: boolean = (navigator as Navigator & { standalone?: boolean }).standalone === true,
): InApp | null {
  for (const [app, re] of TOKENS) if (re.test(ua)) return app;
  return iosWebView(ua, standalone) ? 'webview' : null;
}
