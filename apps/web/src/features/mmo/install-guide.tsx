// The install guide (client.md §9.5): a full-screen sheet, like the other phone sheets, that shows step by step how
// to add the game to the Home Screen, where it opens full screen like an app. Two guides, one picture per step
// (shared/install-art.ts, the site draws the same ones): iPhone and iPad Safari (Share → Add to Home Screen → Add),
// and Android Chrome (⋮ → Add to Home screen or Install app), with a real Install button where Chrome fired
// `beforeinstallprompt`. It opens by itself once, on the title screen of a phone or a tablet in a browser tab (touch
// mode, not installed, never closed before), and again whenever asked from the touch settings or the menu. Closing
// it sets one localStorage flag on this device (in try/catch: a private window may refuse it), never synced.
// Which guide shows first goes by features (`navigator.standalone` is iOS WebKit's) or an iPhone / iPad user agent;
// the other user-agent check is for the browsers inside other apps (Zalo, Facebook…), which cannot add to the Home
// Screen at all.
import { effect, signal } from '@preact/signals';

import { t } from '../../shared/i18n';
import { INSTALL_ART, INSTALL_STEPS } from '../../shared/install-art';
import { touchMode } from './touch-mode';

const KEY = 'mmo.install_hint';

/** Chrome's `beforeinstallprompt` event (not in lib.dom). */
interface InstallPrompt extends Event {
  prompt(): Promise<void>;
  readonly userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>;
}

type Platform = 'ios' | 'android';

const offer = signal<InstallPrompt | null>(null);
/** The guide sheet is up. */
export const guideOpen = signal(false);
const tab = signal<Platform>('android');

function stored(): boolean {
  try {
    return localStorage.getItem(KEY) === '1';
  } catch {
    return false;
  }
}

function remember(): void {
  try {
    localStorage.setItem(KEY, '1');
  } catch {
    // Not kept: the guide opens by itself once more next visit, which is all that is lost.
  }
}

/** Opened from the Home Screen (or the app's own window), where there is nothing left to install. */
export function installed(): boolean {
  return (
    matchMedia('(display-mode: standalone)').matches ||
    matchMedia('(display-mode: fullscreen)').matches ||
    (navigator as { standalone?: boolean }).standalone === true
  );
}

/**
 * iOS and iPadOS: `navigator.standalone` exists in their WebKit only, with a finger on the screen, or the user agent
 * names an iPhone, iPad or iPod (an iPad on its desktop site says Macintosh, and the first check catches it). Also
 * picks the rotation-lock steps of the rotate hint (touch-ui.tsx). Platform, never language.
 */
export function appleTouch(): boolean {
  return ('standalone' in navigator && navigator.maxTouchPoints > 0) || /iPhone|iPad|iPod/.test(navigator.userAgent);
}

/**
 * The browser inside another app (Zalo, Facebook, Messenger, Instagram, TikTok, LINE, WeChat, an Android WebView):
 * none of them can add to the Home Screen, so the guide first says to open the page in Safari or Chrome. Only their
 * user agents tell them apart (docs/decisions.md); a miss just leaves the note out.
 */
const IN_APP = /FBAN|FBAV|FB_IAB|FBIOS|Instagram|Zalo|Line\/|MicroMessenger|TikTok|musical_ly|BytedanceWebview|; wv\)/i;

function inAppBrowser(): boolean {
  return IN_APP.test(navigator.userAgent);
}

/** Opens the guide, from the touch settings or the menu. */
export function openInstallGuide(): void {
  tab.value = appleTouch() ? 'ios' : 'android';
  guideOpen.value = true;
}

function closeGuide(): void {
  guideOpen.value = false;
  remember();
}

/**
 * Listens for Chrome's install prompt (once, early: the event fires soon after the page loads), and opens the guide
 * by itself the first time the title screen is up in touch mode.
 */
export function startInstallGuide(onTitle: () => boolean): void {
  window.addEventListener('beforeinstallprompt', (e) => {
    e.preventDefault();
    offer.value = e as InstallPrompt;
  });
  window.addEventListener('appinstalled', () => {
    offer.value = null;
    remember();
  });
  if (stored()) return;
  const stop = effect(() => {
    if (!touchMode.value || !onTitle()) return;
    // Read after the signals, so the effect stays subscribed until the title is up in touch mode.
    queueMicrotask(() => stop());
    if (!installed()) openInstallGuide();
  });
}

const TEXT = {
  title: t('install.title'),
  lead: t('install.lead'),
  tabIos: t('install.tab.ios'),
  tabAndroid: t('install.tab.android'),
  iosSafari: t('install.ios.safari'),
  iosInApp: t('install.ios.inApp'),
  androidInApp: t('install.android.inApp'),
  ready: t('install.android.ready'),
  button: t('install.android.button'),
  orMenu: t('install.android.orMenu'),
  done: t('install.done'),
  close: t('install.close'),
  steps: {
    ios: INSTALL_STEPS.ios.map((s) => ({ art: INSTALL_ART[s.art], text: t(s.text) })),
    android: INSTALL_STEPS.android.map((s) => ({ art: INSTALL_ART[s.art], text: t(s.text) })),
  },
};

function Steps({ platform }: { platform: Platform }) {
  return (
    <ol class="mmo-install-steps" data-testid={`install-steps-${platform}`}>
      {TEXT.steps[platform].map((s, i) => (
        <li key={i}>
          <span class="mmo-install-art" aria-hidden="true" dangerouslySetInnerHTML={{ __html: s.art }} />
          <p>
            <b class="mmo-install-n">{i + 1}</b>
            {s.text}
          </p>
        </li>
      ))}
    </ol>
  );
}

function InApp({ platform }: { platform: Platform }) {
  return (
    <div class="mmo-install-note in-app" data-testid="install-in-app">
      <span
        class="mmo-install-art"
        aria-hidden="true"
        dangerouslySetInnerHTML={{ __html: platform === 'ios' ? INSTALL_ART.inAppIos : INSTALL_ART.inAppAndroid }}
      />
      <p>{platform === 'ios' ? TEXT.iosInApp : TEXT.androidInApp}</p>
    </div>
  );
}

export function InstallGuide() {
  if (!guideOpen.value) return null;
  const platform = tab.value;
  const prompt = offer.value;
  const inApp = inAppBrowser();
  return (
    <div
      class="scrim mmo-install-scrim"
      onClick={(e) => {
        if (e.target === e.currentTarget) closeGuide();
      }}
    >
      <section
        class="plate panel mmo-install"
        role="dialog"
        aria-modal="true"
        aria-labelledby="install-title"
        data-testid="install-guide"
        data-platform={platform}
      >
        <header>
          <h2 id="install-title">{TEXT.title}</h2>
          <button type="button" class="x" aria-label={TEXT.close} title={TEXT.close} onClick={closeGuide}>
            ✕
          </button>
        </header>
        <div class="body">
          <p class="mmo-install-lead">{TEXT.lead}</p>
          <div class="mmo-install-tabs" role="tablist">
            <button
              type="button"
              role="tab"
              class={platform === 'ios' ? 'chip on' : 'chip'}
              aria-selected={platform === 'ios'}
              data-testid="install-tab-ios"
              onClick={() => (tab.value = 'ios')}
            >
              {TEXT.tabIos}
            </button>
            <button
              type="button"
              role="tab"
              class={platform === 'android' ? 'chip on' : 'chip'}
              aria-selected={platform === 'android'}
              data-testid="install-tab-android"
              onClick={() => (tab.value = 'android')}
            >
              {TEXT.tabAndroid}
            </button>
          </div>
          {inApp && <InApp platform={platform} />}
          {platform === 'ios' && <p class="mmo-install-note">{TEXT.iosSafari}</p>}
          {platform === 'android' && prompt && (
            <div class="mmo-install-now">
              <p>{TEXT.ready}</p>
              <button
                type="button"
                class="btn primary"
                data-testid="install-now"
                onClick={async () => {
                  await prompt.prompt();
                  // Installed or refused, this prompt is spent: Chrome still offers it in its own menu.
                  await prompt.userChoice;
                  offer.value = null;
                  closeGuide();
                }}
              >
                {TEXT.button}
              </button>
              <p>{TEXT.orMenu}</p>
            </div>
          )}
          <Steps platform={platform} />
          <button type="button" class="btn primary mmo-install-done" data-testid="install-done" onClick={closeGuide}>
            {TEXT.done}
          </button>
        </div>
      </section>
    </div>
  );
}
