// The install hint (client.md §9.5): on the title screen of a phone or a tablet in a browser tab, a small card that
// says how to put the game on the home screen, where it opens full screen. iOS has no install prompt, so the card
// shows Share → Add to Home Screen; Chrome's `beforeinstallprompt` gives a button. Never on a desktop (touch mode
// only), never in the installed app, and never again once closed or installed (one localStorage flag, in try/catch:
// a private window may refuse it). It goes by features, never by the user agent.
import { signal } from '@preact/signals';
import { useEffect } from 'preact/hooks';

import { t } from '../../shared/i18n';
import { touchMode } from './touch-mode';

const KEY = 'mmo.install_hint';

/** Chrome's `beforeinstallprompt` event (not in lib.dom). */
interface InstallPrompt extends Event {
  prompt(): Promise<void>;
  readonly userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>;
}

const offer = signal<InstallPrompt | null>(null);
const done = signal(false);

function stored(): boolean {
  try {
    return localStorage.getItem(KEY) === '1';
  } catch {
    return false;
  }
}

function finish(): void {
  done.value = true;
  offer.value = null;
  try {
    localStorage.setItem(KEY, '1');
  } catch {
    // Not kept: the card comes back next visit, which is all that is lost.
  }
}

/** Opened from the home screen (or the app's own window), where there is nothing left to install. */
export function installed(): boolean {
  return (
    matchMedia('(display-mode: standalone)').matches ||
    matchMedia('(display-mode: fullscreen)').matches ||
    (navigator as { standalone?: boolean }).standalone === true
  );
}

/** iOS and iPadOS WebKit: `navigator.standalone` exists there only, and a finger is what touch mode saw. */
function homeScreenOnly(): boolean {
  return 'standalone' in navigator && navigator.maxTouchPoints > 0;
}

/** Listens for Chrome's install prompt. Once, early: the event fires soon after the page loads. */
export function startInstallHint(): void {
  done.value = stored();
  window.addEventListener('beforeinstallprompt', (e) => {
    e.preventDefault();
    if (!done.peek()) offer.value = e as InstallPrompt;
  });
  window.addEventListener('appinstalled', finish);
}

/** Share, an arrow, then Add to Home Screen: the two icons iOS shows. */
const STEPS =
  '<svg viewBox="0 0 120 40" aria-hidden="true">' +
  '<g fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">' +
  '<path d="M12 16h-3v19h22V16h-3"/><path d="M20 26V4M14 10l6-6 6 6"/>' +
  '<path d="M46 20h24M64 14l6 6-6 6"/>' +
  '<rect x="88" y="6" width="26" height="28" rx="6"/><path d="M101 13v14M94 20h14"/>' +
  '</g></svg>';

const TEXT = {
  label: t('install.label'),
  ios: t('install.ios'),
  iosSteps: t('install.iosSteps'),
  android: t('install.android'),
  button: t('install.button'),
  close: t('install.close'),
};

export function InstallHint() {
  const prompt = offer.value;
  const show = !done.value && touchMode.value && !installed() && (prompt !== null || homeScreenOnly());
  useEffect(() => {
    document.body.classList.toggle('installable', show);
    return () => document.body.classList.remove('installable');
  }, [show]);
  if (!show) return null;
  return (
    <aside id="install-hint" class="plate" aria-label={TEXT.label} data-testid="install-hint">
      <button type="button" class="mmo-install-close" aria-label={TEXT.close} title={TEXT.close} onClick={finish}>
        ✕
      </button>
      {prompt ? (
        <>
          <p>{TEXT.android}</p>
          <button
            type="button"
            class="btn primary"
            data-act="install"
            onClick={async () => {
              await prompt.prompt();
              // Installed or refused, the card is done: Chrome still offers it in its own menu.
              await prompt.userChoice;
              finish();
            }}
          >
            {TEXT.button}
          </button>
        </>
      ) : (
        <>
          <p>{TEXT.ios}</p>
          <span class="mmo-install-steps" dangerouslySetInnerHTML={{ __html: STEPS }} />
          <small>{TEXT.iosSteps}</small>
        </>
      )}
    </aside>
  );
}
