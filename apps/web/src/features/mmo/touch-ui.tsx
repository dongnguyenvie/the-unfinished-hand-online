// The touch controls (issue 122, client.md §9.5): the floating stick on the left, the Attack button with the next
// target and evade buttons by the skills on the right, and the "turn your phone" hint. They show only in touch mode
// (touch-mode.ts); the vendored sheets place `#stick` and the `.slot.act` / `.slot.next` buttons, mmo.css the rest.
// The stick writes the zone's stick at input rate and nothing here runs per frame.
import { useRef, useState } from 'preact/hooks';

import { playRotated, rotatedFrame } from '../../app/rotated-mode';
import { canFullscreen, fullscreenOn, toggleFullscreen } from '../../shared/fullscreen';
import { t } from '../../shared/i18n';
import { copyPageLink, IN_APP_NAME, inAppBrowser, openInBrowserHref } from '../../shared/in-app-browser';
import { hud } from '../world/hud-store';
import { glyph } from '../world/icons';
import { acted, echo, isTouch, onButton, quickTap } from '../world/quick-tap';
import { Btn } from './economy-ui';
import { appleTouch } from './install-guide';
import { touchLabels } from './loot-filter';
import type { MmoZoneHandle } from './mmo-zone';
import type { Quests } from './quests';
import { playUpright, uprightChosen } from './upright-mode';

/** Below this share of the stick's reach the hero stands. */
const DEAD_ZONE = 0.2;
/** A finger on the stick that lifts this soon, having moved this little (px), was a tap on the ground under it. */
const TAP_MS = 300;
const TAP_SLOP = 10;

const PEN = '#3a2a1c';
const ICONS = {
  attack: glyph('sword', '#d64634', 'i-attack'),
  talk: glyph('hands', '#e2bc82', 'i-talk'),
  use: glyph('gem', '#e2bc82', 'i-use'),
  next: glyph('eye', '#e2bc82'),
  evade: glyph('step', PEN),
};

/** Resolved once, so a re-render looks nothing up. */
const TEXT = {
  stick: t('touch.stick'),
  attack: t('touch.attack'),
  use: t('touch.use'),
  next: t('touch.nextTarget'),
  evade: t('keys.evade'),
  rotate: t('touch.rotate'),
  title: t('app.title'),
  tagline: t('title.tagline'),
  lockTitle: t('touch.rotateLock.title'),
  lockLead: t('touch.rotateLock.lead'),
  lockIos: t('touch.rotateLock.ios'),
  lockIosHome: t('touch.rotateLock.iosHome'),
  lockAndroid: t('touch.rotateLock.android'),
  inAppLead: t('touch.inApp.lead'),
  inAppIos: t('touch.inApp.ios'),
  inAppAndroid: t('touch.inApp.android'),
  inAppOpen: t('touch.inApp.open'),
  inAppCopy: t('touch.inApp.copy'),
  inAppCopied: t('touch.inApp.copied'),
  inAppCopyFailed: t('touch.inApp.copyFailed'),
  playRotated: t('touch.playRotated'),
  playUpright: t('touch.playUpright'),
  playNote: t('touch.playRotatedNote'),
};

/** The browser inside another app, read once from the user agent (shared/in-app-browser.ts). */
const IN_APP = inAppBrowser();

/**
 * The switch to look for, drawn in pen like the install guide's pictures (shared/install-art.ts), no maker's artwork:
 * iOS's rotation lock (a padlock in a circular arrow, in red ink as it shows when on) and Android's auto-rotate (a
 * tilted phone between two turning arrows, in blue ink as a tile that is on). mmo.css gives the colours.
 */
const LOCK_ART = {
  ios:
    '<svg viewBox="0 0 48 48" aria-hidden="true" focusable="false">' +
    '<circle class="bg" cx="24" cy="24" r="21"/><circle class="rim" cx="24.6" cy="23.5" r="22.2"/>' +
    '<g class="on"><path d="M37 24A13 13 0 1 1 30.5 12.7M28.1 7.9l2.4 4.8-5.4.4"/>' +
    '<rect x="18" y="22" width="12" height="10" rx="2"/><path d="M20.5 22v-3a3.5 3.5 0 0 1 7 0v3"/></g></svg>',
  android:
    '<svg viewBox="0 0 48 48" aria-hidden="true" focusable="false">' +
    '<circle class="bg" cx="24" cy="24" r="21"/><circle class="rim" cx="24.6" cy="23.5" r="22.2"/>' +
    '<g class="pen"><rect x="19" y="13" width="10" height="22" rx="2" transform="rotate(-45 24 24)"/></g>' +
    '<g class="on"><path d="M26.6 9.2A15 15 0 0 1 38.8 21.4M41.1 17l-2.3 4.4-3.6-3.4"/>' +
    '<path d="M21.4 38.8A15 15 0 0 1 9.2 26.6M6.9 31l2.3-4.4 3.6 3.4"/></g></svg>',
};

/** The turning phone over the hint's card, and a phone held each way on the two choices (mmo.css draws them in pen). */
const PHONE_ART = {
  turn: '<svg viewBox="0 0 64 64"><rect x="20" y="8" width="24" height="44" rx="4"/><path d="M14 40a20 20 0 0 0 20 16"/><path d="M30 52l4 4-4 4"/></svg>',
  sideways:
    '<svg viewBox="0 0 32 32" aria-hidden="true" focusable="false"><rect x="3" y="9" width="26" height="14" rx="3"/>' +
    '<path d="M25 13.5v5"/><path d="M9 5.5a9 9 0 0 1 12 0M18.6 3.6l2.4 1.9-2.9 1"/></svg>',
  upright:
    '<svg viewBox="0 0 32 32" aria-hidden="true" focusable="false"><rect x="9" y="3" width="14" height="26" rx="3"/>' +
    '<path d="M13.5 25h5"/></svg>',
};

type Zone = () => MmoZoneHandle | null;

/** The floating stick: it comes up where the finger lands in the left part of the screen. */
export function TouchStick({ zone }: { zone: Zone }) {
  const root = useRef<HTMLDivElement>(null);
  const base = useRef<HTMLDivElement>(null);
  const nub = useRef<HTMLDivElement>(null);
  const grip = useRef({ id: -1, x: 0, y: 0, r: 1, at: 0, far: 0 });

  const release = (): void => {
    const g = grip.current;
    g.id = -1;
    root.current?.classList.remove('held');
    if (base.current) {
      base.current.style.left = '';
      base.current.style.top = '';
      base.current.style.bottom = '';
    }
    if (nub.current) nub.current.style.transform = '';
    zone()?.setStick(0, 0);
  };

  return (
    <div
      id="stick"
      ref={root}
      role="presentation"
      aria-label={TEXT.stick}
      data-testid="touch-stick"
      onPointerDown={(e) => {
        const g = grip.current;
        const el = root.current;
        const b = base.current;
        if (g.id !== -1 || !el || !b) return;
        e.preventDefault();
        el.setPointerCapture(e.pointerId);
        const box = el.getBoundingClientRect();
        const r = b.offsetWidth / 2;
        g.id = e.pointerId;
        g.x = e.clientX;
        g.y = e.clientY;
        g.r = Math.max(1, r);
        g.at = performance.now();
        g.far = 0;
        // The stick comes up under the finger, kept whole inside its area.
        const left = Math.min(Math.max(e.clientX - box.left - r, 0), box.width - 2 * r);
        const top = Math.min(Math.max(e.clientY - box.top - r, 0), box.height - 2 * r);
        b.style.left = `${left}px`;
        b.style.top = `${top}px`;
        b.style.bottom = 'auto';
        g.x = box.left + left + r;
        g.y = box.top + top + r;
        el.classList.add('held');
      }}
      onPointerMove={(e) => {
        const g = grip.current;
        if (e.pointerId !== g.id) return;
        let dx = e.clientX - g.x;
        let dy = e.clientY - g.y;
        const len = Math.hypot(dx, dy);
        g.far = Math.max(g.far, len);
        if (len > g.r) {
          dx = (dx / len) * g.r;
          dy = (dy / len) * g.r;
        }
        if (nub.current) nub.current.style.transform = `translate(${dx}px, ${dy}px)`;
        const k = Math.min(1, len / g.r);
        zone()?.setStick(k < DEAD_ZONE ? 0 : -dy / g.r, k < DEAD_ZONE ? 0 : dx / g.r);
      }}
      onPointerUp={(e) => {
        const g = grip.current;
        if (e.pointerId !== g.id) return;
        const tap = g.far <= TAP_SLOP && performance.now() - g.at < TAP_MS;
        release();
        // A quick tap under the stick still walks there, talks or targets, as anywhere on the ground.
        if (tap) zone()?.tapAt(e.clientX, e.clientY);
      }}
      onPointerCancel={(e) => {
        if (e.pointerId === grip.current.id) release();
      }}
    >
      <div class="base" ref={base}>
        <div class="nub" ref={nub} />
      </div>
    </div>
  );
}

/** Attack (or talk and use, when the prompt shows), next target and evade, inside `#hotbar` by the skill slots. */
/**
 * One of the round buttons. A finger acts on the press (`when: 'down'`, Attack, evade, next target) or on the lift
 * (`'up'`, Talk / Use: a dialogue that opens under a finger still down would take its lift), through `quick-tap.ts`,
 * since a tap beside a finger on the stick sends no click; a click with no press before it (keyboard, screen reader,
 * mouse) acts as before.
 */
function Round({
  cls,
  label,
  id,
  svg,
  run,
  when,
}: {
  cls: string;
  label: string;
  id: string;
  svg: string;
  run: () => void;
  when: 'down' | 'up';
}) {
  const tap = useRef(quickTap());
  const down = useRef(false);
  return (
    <button
      type="button"
      class={cls}
      aria-label={label}
      data-testid={id}
      onPointerDown={(e) => {
        if (!isTouch(e)) return;
        if (when === 'down') {
          acted(tap.current);
          run();
        } else down.current = true;
      }}
      onPointerUp={(e) => {
        if (!isTouch(e) || when !== 'up' || !down.current) return;
        down.current = false;
        if (!onButton(e)) return;
        acted(tap.current);
        run();
      }}
      onPointerCancel={() => {
        down.current = false;
      }}
      onClick={() => {
        if (!echo(tap.current)) run();
      }}
      onContextMenu={(e) => e.preventDefault()}
      dangerouslySetInnerHTML={{ __html: svg }}
    />
  );
}

/** Attack with the next-target and evade buttons, and the Talk / Use button while the prompt shows (client.md §9.5). */
export function TouchButtons({ zone, q }: { zone: Zone; q: Quests | null }) {
  const prompt = q?.prompt.value ?? null;
  return (
    <>
      <Round
        cls="slot act"
        label={TEXT.attack}
        id="touch-attack"
        svg={ICONS.attack}
        when="down"
        run={() => zone()?.attack()}
      />
      {prompt ? (
        <Round
          cls={`slot use ${hud.fight.value ? 'fight' : ''}`}
          label={TEXT.use}
          id="touch-use"
          svg={prompt.use ? ICONS.use : ICONS.talk}
          when="up"
          run={() => zone()?.interact()}
        />
      ) : null}
      <Round
        cls="slot next"
        label={TEXT.next}
        id="touch-next"
        svg={ICONS.next}
        when="down"
        run={() => zone()?.cycleTarget(1)}
      />
      <Round
        cls="slot evade"
        label={TEXT.evade}
        id="touch-evade"
        svg={ICONS.evade}
        when="down"
        run={() => zone()?.evade()}
      />
    </>
  );
}

/**
 * Held up over everything while a phone stands upright (mmo.css shows it only then), dressed as the game's title
 * screen: a soft-faded scene of the game behind (a site picture, fetched only once the hint shows), the game's name,
 * and a paper card like the title cards. In the card, below the turning phone, what to do when turning it changes
 * nothing: in a real browser the system's rotation lock is on, with the steps of this device's platform (iOS or the
 * rest, `appleTouch`; never the language), and mmo.css marks that block a few seconds after the hint shows. Below the
 * steps, shown at once, a way out (play turned or upright, copy the link), so an app's browser this page cannot tell
 * from a real one never traps a player. Inside an app's browser it can tell (Facebook's never turns on an iPhone) the
 * in-app card takes the lock card's place: a calm note, then the same two big choices. In landscape the hint is
 * hidden either way and the game runs.
 */
export function RotateHint() {
  const ios = appleTouch();
  if (rotatedFrame() || uprightChosen.value) return null;
  return (
    <div
      id="rotate-hint"
      role="status"
      data-testid="rotate-hint"
      data-platform={ios ? 'ios' : 'android'}
      data-in-app={IN_APP ?? undefined}
    >
      <div class="rotate-body">
        <div class="rotate-brand">
          <span class="rotate-mark" aria-hidden="true" />
          <p class="rotate-title">{TEXT.title}</p>
          <p class="rotate-tag">{TEXT.tagline}</p>
        </div>
        <div class="rotate-card">
          <div class="rotate-turn">
            <span class="rotate-phone" aria-hidden="true" dangerouslySetInnerHTML={{ __html: PHONE_ART.turn }} />
            <p class="rotate-main">{TEXT.rotate}</p>
          </div>
          {IN_APP ? (
            <InAppCard ios={ios} />
          ) : (
            <section class="rotate-lock" data-testid="rotate-lock">
              <div class="rotate-lock-help">
                <h2>{TEXT.lockTitle}</h2>
                <p>{TEXT.lockLead}</p>
                <div class="rotate-lock-step">
                  <span
                    class="rotate-lock-icon"
                    aria-hidden="true"
                    dangerouslySetInnerHTML={{ __html: ios ? LOCK_ART.ios : LOCK_ART.android }}
                  />
                  <p>{ios ? TEXT.lockIos : TEXT.lockAndroid}</p>
                </div>
                {ios && <p class="rotate-lock-note">{TEXT.lockIosHome}</p>}
              </div>
              <div class="rotate-escape" data-testid="rotate-escape">
                <PlayChoices />
                <CopyLink />
              </div>
            </section>
          )}
        </div>
      </div>
    </div>
  );
}

/**
 * Inside another app's browser: a note to open the page in Safari or Chrome, the menu steps of this platform, a
 * button that tries to leave for the system browser (Chrome's intent on Android, `x-safari-https` on iOS), a button
 * that copies the page's address (the address stays on show, to copy by hand), and the two ways to play anyway.
 */
function InAppCard({ ios }: { ios: boolean }) {
  const app = IN_APP == null ? '' : IN_APP_NAME[IN_APP];
  const title = app ? t('touch.inApp.title', { app }) : t('touch.inApp.titleGeneric');
  return (
    <section class="rotate-in-app" data-testid="rotate-in-app">
      <div class="rotate-in-app-help">
        <h2>{title}</h2>
        <p>{TEXT.inAppLead}</p>
        <p class="rotate-in-app-step">{ios ? TEXT.inAppIos : TEXT.inAppAndroid}</p>
        <div class="rotate-in-app-actions">
          <a
            class="btn"
            href={openInBrowserHref(ios)}
            data-testid="rotate-open-browser"
            onClick={(e) => {
              // The address now, not at render (the page may have changed its query since).
              e.currentTarget.href = openInBrowserHref(ios);
            }}
          >
            {TEXT.inAppOpen}
          </a>
          <CopyLink />
        </div>
        <p class="rotate-in-app-url">{location.href}</p>
      </div>
      <PlayChoices />
    </section>
  );
}

/** Copies the page's address, with what came of it below (copied, or hold the address to copy by hand). */
function CopyLink() {
  const [copied, setCopied] = useState<boolean | null>(null);
  return (
    <>
      <button
        type="button"
        class="btn"
        data-testid="rotate-copy-link"
        onClick={() => void copyPageLink().then(setCopied)}
      >
        {TEXT.inAppCopy}
      </button>
      {copied != null && (
        <p class="rotate-copied" role="status" data-testid="rotate-copied" data-ok={copied ? '1' : '0'}>
          {copied ? TEXT.inAppCopied : TEXT.inAppCopyFailed}
        </p>
      )}
    </>
  );
}

/**
 * The two ways to play without turning the page: Xoay ngang, rotated mode (app/rotated-mode.ts: the game turned inside
 * the upright page, which reloads; kept per device), and Chơi dọc, the game in its upright layout (upright-mode.ts;
 * the hint stays away for this page's life), with how to hold the phone for the first below.
 */
function PlayChoices() {
  return (
    <div class="rotate-choices">
      <button type="button" class="btn primary rotate-play" data-testid="rotate-play-rotated" onClick={playRotated}>
        <span class="rotate-play-icon" dangerouslySetInnerHTML={{ __html: PHONE_ART.sideways }} />
        {TEXT.playRotated}
      </button>
      <button type="button" class="btn rotate-play" data-testid="rotate-play-upright" onClick={playUpright}>
        <span class="rotate-play-icon" dangerouslySetInnerHTML={{ __html: PHONE_ART.upright }} />
        {TEXT.playUpright}
      </button>
      <p class="rotate-play-note">{TEXT.playNote}</p>
    </div>
  );
}

/**
 * The compact touch HUD keeps two menu buttons (bag, menu); the character sheet, skills, journal, map and fullscreen
 * become rows of the menu sheet (client.md §9.5), the character and skills rows marked when points wait. The minimap
 * opens the map too, and a tap on the player strip the character sheet. The Labels row is a switch that stays in the
 * menu: on, every drop in view shows its label (client.md §10.4), for touch has no hover and no Alt key.
 */
export function TouchHudRows({
  menu,
  points,
  skills,
  close,
}: {
  menu(id: string): void;
  points: number;
  /** Skill points wait to be spent. */
  skills: boolean;
  close(): void;
}) {
  const go = (id: string) => (): void => {
    close();
    menu(id);
  };
  return (
    <div class="mmo-touch-menu" data-testid="touch-hud-rows">
      <Btn class="btn" data-row="character" onClick={go('character')}>
        {t('hud.menu.character')}
        {points > 0 && <b class="mmo-badge">{points}</b>}
      </Btn>
      <Btn class="btn" data-row="skills" onClick={go('skills')}>
        {t('hud.menu.skills')}
        {skills && <b class="mmo-badge">+</b>}
      </Btn>
      <Btn class="btn" data-row="journal" onClick={go('journal')}>
        {t('hud.menu.journal')}
      </Btn>
      <Btn class="btn" data-row="map" onClick={go('map')}>
        {t('hud.menu.map')}
      </Btn>
      <Btn
        class="btn"
        data-row="labels"
        data-testid="touch-labels"
        aria-pressed={touchLabels.value}
        onClick={() => (touchLabels.value = !touchLabels.peek())}
      >
        {t('hud.menu.labels')}
        <b class="mmo-badge">{t(touchLabels.value ? 'mmo.settings.loot.on' : 'mmo.settings.loot.off')}</b>
      </Btn>
      {canFullscreen() && (
        <Btn
          class="btn"
          data-row="fullscreen"
          onClick={() => {
            // The tap is the gesture the Fullscreen API needs.
            toggleFullscreen();
            close();
          }}
        >
          {t(fullscreenOn.value ? 'hud.menu.fullscreenOff' : 'hud.menu.fullscreen')}
        </Btn>
      )}
    </div>
  );
}
