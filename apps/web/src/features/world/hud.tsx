// The pencil HUD: hero plate, target, zone toast, minimap ring and place, hotbar and menu. Port of procedural-rpg
// src/ui/hud.tsx and src/ui/App.tsx (MIT, THIRD_PARTY_NOTICES.md); the same markup and classes, so the vendored
// styles (./styles) apply unchanged. It reads only `hud` signals.
import { signal } from '@preact/signals';
import type { ComponentChildren, JSX } from 'preact';
import { createPortal } from 'preact/compat';
import { useEffect, useRef } from 'preact/hooks';

import { canFullscreen, FULLSCREEN_KEY, fullscreenOn, toggleFullscreen } from '../../shared/fullscreen';
import { t, type MessageKey } from '../../shared/i18n';
import { hud } from './hud-store';
import { glyph, MENU_ICONS, iconFrame } from './icons';
import { acted, echo, isTouch, onButton, quickTap } from './quick-tap';
import { Title } from './title';

/** What the HUD's buttons do. */
export interface HudActions {
  begin(): void;
  useSlot(i: number): void;
  /** A long press on a slot by a finger; a game without it leaves the press to `useSlot`. */
  holdSlot?(i: number): void;
  menu(id: string): void;
  /** Opens the menu of the targeted player (the target frame's "⋯" button). */
  targetMenu?(): void;
  /** Drops the target (the target frame's ✕, shown in touch mode only: a mouse has Esc and the next click). */
  clearTarget?(): void;
  /** A tap on the player frame (the MMO's touch HUD opens the character sheet with it). */
  frame?(): void;
}

/** A torn seam held by three stitches, as the mark on an open foe (renderer pencil/opening-marks.ts). */
const SEAM = iconFrame(
  '<path d="M5 33C13 30 28 18 35 7 27 9 11 22 5 33z" fill="#e2b034"/><path d="M8 24l9 10M15 16l9 11M23 9l9 11" stroke-width="3"/>',
);
/** An arrow on the string: a shot loaded and waiting. */
const NOCKED = iconFrame(
  '<path d="M6 34L30 10" stroke-width="3.2"/><path d="M21 8l12-2-2 12z" fill="#e2b034"/><path d="M7 25l1 8 8 1M11 21l1 8 8 1" stroke-width="2"/>',
);

/** The resource bar's class per `hud.resHot`. */
const HOT = ['', 'near', 'over'] as const;

const pct = (v: number): string => `scaleX(${Math.max(0, Math.min(1, v)).toFixed(3)})`;

function Icon({ svg }: { svg: string }) {
  return <span class="ico" aria-hidden="true" dangerouslySetInnerHTML={{ __html: svg }} />;
}

const HEART = glyph('heart', '#d8584a');
const MANA = glyph('drop', '#4f86b4');

/** Resolved once, so a re-render looks nothing up. */
const TEXT = {
  hero: t('hud.hero'),
  level: t('hud.levelTitle'),
  gold: t('hud.gold'),
  health: t('hud.health'),
  mana: t('hud.mana'),
  xp: t('hud.xp'),
  target: t('hud.target'),
  targetWarded: t('hud.targetWarded'),
  playerMenu: t('social.player.menu'),
  clearTarget: t('hud.clearTarget'),
  openings: t('hud.openings'),
  loaded: t('hud.shotLoaded'),
  compass: t('hud.compass'),
  map: t('hud.map'),
  mapKey: `${t('hud.map')} (M)`,
  fullscreenOff: t('hud.menu.fullscreenOff'),
  hotbar: t('hud.hotbar'),
  menus: t('hud.menus'),
};

/** The short signs of the branch's states beside the resource bar; nothing without one. */
function Signs() {
  const open = hud.resOpenings.value;
  const loaded = hud.resLoaded.value;
  if (!open && !loaded) return null;
  return (
    <span class="res-signs">
      {loaded && (
        <span class="sign" data-testid="sign-loaded" title={TEXT.loaded} role="img" aria-label={TEXT.loaded}>
          <Icon svg={NOCKED} />
        </span>
      )}
      {open > 0 && (
        <span class="sign" data-testid="sign-openings" title={TEXT.openings}>
          <span role="img" aria-label={TEXT.openings}>
            <Icon svg={SEAM} />
          </span>
          {open}
        </span>
      )}
    </span>
  );
}

function Status({ act }: { act: HudActions }) {
  const hp = hud.hp.value;
  const max = hud.maxHp.value;
  const mana = hud.mana.value;
  const maxMana = hud.maxMana.value;
  // What standing soldiers hold back is part of the bar's full length, hatched at its right end.
  const held = hud.resHeld.value;
  const total = maxMana + held;
  const hot = hud.resHot.value;
  const mark = hud.resMark.value;
  return (
    <section id="status" class="plate" aria-label={TEXT.hero} onClick={act.frame}>
      <div class="badge" title={TEXT.level}>
        {hud.level.value}
      </div>
      <div class="bars">
        <div class="who">
          <span id="pname">{hud.name.value}</span>
          <span class="coin" title={TEXT.gold}>
            {hud.gold.value}
          </span>
        </div>
        <div class="meter">
          <Icon svg={HEART} />
          <div
            class={`bar hp ${hud.low.value ? 'low' : ''}`}
            role="meter"
            aria-label={TEXT.health}
            aria-valuemin={0}
            aria-valuemax={max}
            aria-valuenow={hp}
          >
            <i style={{ transform: pct(hp / max) }} />
          </div>
          <b>
            {hp} / {max}
          </b>
        </div>
        <div class="meter">
          <Icon svg={MANA} />
          <div
            class={`bar res ${hud.resFill.value ? 'fill' : 'pool'} ${HOT[hot] ?? ''} ${hud.resDry.value ? 'dry' : ''}`}
            style={{ '--res': hud.resColor.value } as JSX.CSSProperties}
            role="meter"
            title={hud.resTitles.value[hot] || undefined}
            aria-label={hud.resName.value || TEXT.mana}
            aria-valuemin={0}
            aria-valuemax={maxMana}
            aria-valuenow={mana}
          >
            <i style={{ transform: pct(mana / total) }} />
            {held > 0 && <u class="held" style={{ width: `${((held / total) * 100).toFixed(1)}%` }} />}
            {mark > 0 && <s class="mark" style={{ left: `${(mark * 100).toFixed(1)}%` }} />}
          </div>
          <b>{hot === 2 && hud.resHotName.value ? hud.resHotName.value : `${mana} / ${maxMana}`}</b>
          <Signs />
        </div>
        <div class="bar xp" role="meter" aria-label={TEXT.xp}>
          <i style={{ transform: pct(hud.xp.value) }} />
        </div>
      </div>
    </section>
  );
}

/** The target frame's class by `hud.targetRank` (game.css). */
const TARGET_CLASS = ['plate', 'plate elite', 'plate boss'] as const;

function Target({ act }: { act: HudActions }) {
  const name = hud.targetName.value;
  if (!name) return null;
  return (
    <section
      id="target"
      class={`${TARGET_CLASS[hud.targetRank.value] ?? 'plate'}${hud.targetWarded.value ? ' warded' : ''}`}
      aria-label={TEXT.target}
    >
      <div class="who">
        <span>{name}</span>
        <span class="dim">{t('hud.level', { level: hud.targetLevel.value })}</span>
        {hud.targetPlayer.value && act.targetMenu && (
          <button
            type="button"
            class="btn small target-menu"
            data-testid="target-menu"
            aria-label={TEXT.playerMenu}
            title={TEXT.playerMenu}
            onClick={act.targetMenu}
          >
            ⋯
          </button>
        )}
        {act.clearTarget && (
          <button
            type="button"
            class="btn small target-clear"
            data-testid="target-clear"
            aria-label={TEXT.clearTarget}
            title={TEXT.clearTarget}
            onClick={act.clearTarget}
          >
            ✕
          </button>
        )}
      </div>
      <div class="bar hp" role="meter" aria-label={t('hud.targetHealth', { name })}>
        <i style={{ transform: pct(hud.targetHp.value) }} />
      </div>
      {hud.targetWarded.value && <div class="affixes">{TEXT.targetWarded}</div>}
    </section>
  );
}

/** Open windows (sheets, dialogs, the map). `#ui` and `#app` are fixed, so each is a stacking context of its own and
 *  every window (and the cookie notice, on `body`) paints over the HUD's toast whatever its z-index: a toast told while
 *  one is open shows in `TopToast` instead. */
const OVER_HUD = '.scrim, .panel, .mmo-panel, .overlay, #panels > *';
/** The id of the toast on screen (0: none) and whether it shows over the windows. */
const toastShown = signal(0);
const toastOnTop = signal(false);

function ToastWords({ t }: { t: { title: string; sub: string } | null }) {
  return (
    t && (
      <>
        <strong>{t.title}</strong>
        {t.sub && <span>{t.sub}</span>}
      </>
    )
  );
}

function Toast() {
  const t = hud.toast.value;
  useEffect(() => {
    if (!t) return;
    toastOnTop.value = document.querySelector(OVER_HUD) !== null;
    toastShown.value = t.id;
    const h = setTimeout(() => (toastShown.value = 0), t.seconds * 1000);
    return () => clearTimeout(h);
  }, [t?.id]);
  const top = toastOnTop.value;
  return (
    <div
      id="toast"
      class={`plate ${t && !top && toastShown.value === t.id ? 'show' : ''}`}
      role="status"
      aria-live="polite"
    >
      {!top && <ToastWords t={t} />}
    </div>
  );
}

/** The toast over every window (a shop's "cannot buy" told while the shop is open), on `body`, outside `#app`. */
function TopToast() {
  const t = hud.toast.value;
  if (!toastOnTop.value) return null;
  return createPortal(
    <div
      id="toast-top"
      class={`plate ${t && toastShown.value === t.id ? 'show' : ''}`}
      role="status"
      aria-live="polite"
    >
      <ToastWords t={t} />
    </div>,
    document.body,
  );
}

function Compass({ act, children }: { act: HudActions; children?: ComponentChildren }) {
  return (
    <section id="compass" aria-label={TEXT.compass}>
      <button type="button" id="map-ring" title={TEXT.mapKey} aria-label={TEXT.map} onClick={() => act.menu('map')} />
      <div id="place" class="plate small">
        <span id="zone">{hud.place.value}</span>
        <span id="clock" class="dim">
          {hud.clock.value}
        </span>
      </div>
      {children}
    </section>
  );
}

/** How long a finger rests on a slot before its card opens. */
const HOLD_MS = 450;

export function Slot({
  i,
  act,
  cls = `slot s${i}`,
  when = 'up',
  testId,
}: {
  i: number;
  act: HudActions;
  cls?: string;
  when?: 'down' | 'up';
  testId?: string;
}) {
  const s = hud.slots.value[i];
  const cool = hud.cool[i]?.value ?? 0;
  const count = hud.count[i]?.value ?? -1;
  const cost = hud.cost[i]?.value ?? 0;
  const tag = hud.tag[i]?.value;
  // The long press: its timer, and whether it fired, so the click that follows the lift casts nothing.
  const press = useRef({ timer: 0, held: false });
  const quick = useRef(quickTap());
  const lift = (): void => window.clearTimeout(press.current.timer);
  useEffect(() => lift, []);
  if (!s) return null;
  const state = s.locked ? 'locked' : count === 0 ? 'empty' : '';
  const look = `${hud.fired[i]?.value ? 'fired' : ''} ${hud.dry[i]?.value ? 'dry' : ''} ${hud.ready[i]?.value ? 'ready' : ''} ${hud.proc[i]?.value ? 'proc' : ''}`;
  return (
    <button
      type="button"
      class={`${cls} ${state} ${look}`}
      title={tag?.text ? `${s.title} · ${tag.text}` : s.title}
      aria-label={tag?.text ? `${s.title}, ${tag.text}, ${s.key}` : `${s.title}, ${s.key}`}
      data-testid={testId}
      onPointerDown={(e) => {
        if (when === 'down') {
          if (!isTouch(e)) return;
          acted(quick.current);
          act.useSlot(i);
          return;
        }
        lift();
        press.current.held = false;
        if (e.pointerType !== 'touch' || !act.holdSlot) return;
        press.current.timer = window.setTimeout(() => {
          press.current.held = true;
          act.holdSlot?.(i);
        }, HOLD_MS);
      }}
      onPointerUp={(e) => {
        if (when === 'down') return;
        const was = press.current.timer;
        lift();
        // A finger acts on the lift, not the click, which a tap beside a finger on the stick never gets (quick-tap.ts).
        if (isTouch(e) && was && !press.current.held && onButton(e)) {
          press.current.timer = 0;
          acted(quick.current);
          act.useSlot(i);
        }
      }}
      onPointerCancel={lift}
      onClick={(e) => {
        if (press.current.held) {
          press.current.held = false;
          return;
        }
        if (echo(quick.current)) return;
        act.useSlot(i);
        if (e.detail) (e.currentTarget as HTMLElement).blur();
      }}
      onContextMenu={(e) => e.preventDefault()}
    >
      <Icon svg={s.icon} />
      <span class="cool" style={{ '--left': `${Math.round(cool * 100)}%` } as JSX.CSSProperties} />
      <span class="key">{s.key}</span>
      {cost > 0 && <span class="cost">{cost}</span>}
      {count >= 0 && <span class="count">{count}</span>}
      {tag?.text && <span class={`order-tag is-${tag.tone}`}>{tag.text}</span>}
    </button>
  );
}

function Hotbar({ act, bar, skipSlot }: { act: HudActions; bar?: ComponentChildren; skipSlot?: number }) {
  return (
    <section id="hotbar" aria-label={TEXT.hotbar}>
      {bar}
      {skipSlot !== 0 && <Slot i={0} act={act} />}
      {skipSlot !== 1 && <Slot i={1} act={act} />}
      {skipSlot !== 2 && <Slot i={2} act={act} />}
      {skipSlot !== 3 && <Slot i={3} act={act} />}
      {skipSlot !== 4 && <Slot i={4} act={act} />}
      {skipSlot !== 5 && <Slot i={5} act={act} />}
      <div class="sep" />
      <Slot i={6} act={act} />
      <Slot i={7} act={act} />
    </section>
  );
}

/** `[id, name, key]` */
const MENU: readonly [string, string, string][] = (
  [
    ['character', 'C'],
    ['inventory', 'I'],
    ['skills', 'K'],
    ['journal', 'J'],
    ['map', 'M'],
    ['fullscreen', FULLSCREEN_KEY],
    ['menu', 'Esc'],
  ] as const
).map(([id, key]) => [id, t(`hud.menu.${id}` satisfies MessageKey), key]);

function Menu({ act }: { act: HudActions }) {
  const on = hud.menuOn.value;
  const alerts = hud.menuAlert.value.split(' ');
  const full = fullscreenOn.value;
  return (
    <nav id="menu" aria-label={TEXT.menus}>
      {MENU.map(([id, name, key]) =>
        id === 'fullscreen' && !canFullscreen() ? null : (
          <button
            type="button"
            key={id}
            class={`${alerts.includes(id) ? 'alert' : ''} ${on === id || (id === 'fullscreen' && full) ? 'on' : ''}`}
            title={`${id === 'fullscreen' && full ? TEXT.fullscreenOff : name} (${key})`}
            aria-label={name}
            aria-pressed={id === 'fullscreen' ? full : undefined}
            data-menu={id}
            onClick={(e) => {
              // A click is the gesture the Fullscreen API needs, so it is asked for here and not through `act`.
              if (id === 'fullscreen') toggleFullscreen();
              else act.menu(id);
              if (e.detail) e.currentTarget.blur();
            }}
            dangerouslySetInnerHTML={{ __html: MENU_ICONS[id] ?? '' }}
          />
        ),
      )}
    </nav>
  );
}

/** What a game adds to each HUD column, under the reference's own parts. */
export interface HudExtras {
  left?: ComponentChildren;
  center?: ComponentChildren;
  right?: ComponentChildren;
  /** Under the minimap and the place's name. */
  compass?: ComponentChildren;
  /** Above the hotbar (the reference's tutorial plate and prompt). */
  dock?: ComponentChildren;
  /** Inside the hotbar, before the slots (the touch Attack, next target and evade buttons). */
  bar?: ComponentChildren;
  /** A bar slot (0..5) replaced by Attack in the small cluster because it sits on the big button. */
  skipSlot?: number;
  /** Before the columns, inside `#ui`, so every plate and button paints over it (the touch stick). */
  under?: ComponentChildren;
}

export function App({ act, showTitle = true, extras }: { act: HudActions; showTitle?: boolean; extras?: HudExtras }) {
  return (
    <>
      <div id="ui">
        <div id="plates" />
        <div id="floaters" />
        {extras?.under}
        <div class="hud-col hud-left">
          <Status act={act} />
          {extras?.left}
        </div>
        <div class="hud-col hud-center">
          <Target act={act} />
          <Toast />
          {extras?.center}
        </div>
        <div class="hud-col hud-right">
          <Compass act={act}>{extras?.compass}</Compass>
          {extras?.right}
        </div>
        <div class="hud-dock">
          {extras?.dock}
          <div class="hud-row">
            <Hotbar act={act} bar={extras?.bar} skipSlot={extras?.skipSlot} />
            <Menu act={act} />
          </div>
        </div>
      </div>
      <TopToast />
      {showTitle && hud.screen.value === 'title' && <Title onBegin={act.begin} />}
    </>
  );
}
