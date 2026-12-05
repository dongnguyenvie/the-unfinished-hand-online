// The touch controls (issue 122, client.md §9.5): the floating stick on the left, the Attack button with the next
// target and evade buttons by the skills on the right. They show only in touch mode
// (touch-mode.ts); the vendored sheets place `#stick` and the `.slot.act` / `.slot.next` buttons, mmo.css the rest.
// The stick writes `stick` (touch-mode.ts) at input rate and nothing here runs per frame.
import { useEffect, useRef } from 'preact/hooks';

import { canFullscreen, fullscreenOn, toggleFullscreen } from '../../shared/fullscreen';
import { t } from '../../shared/i18n';
import { Slot, type HudActions } from '../world/hud';
import { hud } from '../world/hud-store';
import { glyph } from '../world/icons';
import { acted, echo, isTouch, onButton, quickTap } from '../world/quick-tap';
import { Btn } from './economy-ui';
import type { HitchCauses } from './hitch-causes';
import { touchLabels } from './loot-filter';
import type { BigButtonChoice, SkillButtonCount } from './mmo-settings';
import type { MmoZoneHandle } from './mmo-zone';
import type { Quests } from './quests';
import { stick, touchSettings } from './touch-mode';
import { huntOn } from './auto-hunt';

/** Below this share of the stick's reach the hero stands. */
const DEAD_ZONE = 0.2;
/** A finger on the stick that lifts this soon, having moved this little (px), was a tap on the ground under it. */
const TAP_MS = 300;
const TAP_SLOP = 10;

const PEN = '#3a2a1c';
const ICONS = {
  attack: glyph('sword', '#d64634', 'i-attack'),
  talk: glyph('speech', '#e2bc82', 'i-talk'),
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
};

type Zone = () => MmoZoneHandle | null;

/** The floating stick: it comes up where the finger lands in the left part of the screen. */
export function TouchStick({ zone, hitches }: { zone: Zone; hitches: HitchCauses }) {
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
    stick.f = stick.r = 0;
  };

  // Turning the phone (the layout changes under the finger) lets the stick go: the hero stops, never walks on.
  useEffect(() => {
    const turn = window.matchMedia('(orientation: portrait)');
    const onTurn = (): void => {
      if (grip.current.id !== -1) release();
    };
    turn.addEventListener('change', onTurn);
    return () => {
      turn.removeEventListener('change', onTurn);
      stick.f = stick.r = 0;
    };
  }, []);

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
        const on = k >= DEAD_ZONE;
        if (!on && (stick.f !== 0 || stick.r !== 0)) hitches.stickMiddle();
        stick.f = on ? -dy / g.r : 0;
        stick.r = on ? dx / g.r : 0;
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
        if (e.pointerId !== grip.current.id) return;
        // The finger is still down, and nothing more is heard of it.
        if (stick.f !== 0 || stick.r !== 0) hitches.stickTaken();
        release();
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

/** Which bar slot (1..5) sits on the big button right now, or -1 when the big button is Attack. */
export function activeBigSlot(big: BigButtonChoice, count: SkillButtonCount): number {
  if (typeof big !== 'number' || big < 1 || big > count) return -1;
  const s = hud.slots.value[big];
  return s && !s.locked ? big : -1;
}

/** Attack (or a chosen bar slot, with Attack moved to its small button), next target, evade, and Talk / Use (client.md §9.5). */
export function TouchButtons({ zone, q, act }: { zone: Zone; q: Quests | null; act: HudActions }) {
  const prompt = q?.prompt.value ?? null;
  // Loaded waves (branch-fx.ts) are thrown by Attack.
  const loads = hud.count[0]?.value ?? -1;
  const attack = loads > 0 ? `${ICONS.attack}<span class="count">${loads}</span>` : ICONS.attack;
  const { skillButtons, bigButton } = touchSettings.value;
  const bigSlot = activeBigSlot(bigButton, skillButtons);
  return (
    <>
      {bigSlot >= 0 ? (
        <>
          <Slot i={bigSlot} act={act} cls="slot act" when="down" testId="touch-big-skill" />
          <Round
            cls={`slot s${bigSlot}`}
            label={TEXT.attack}
            id="touch-attack"
            svg={attack}
            when="down"
            run={() => zone()?.attack()}
          />
        </>
      ) : (
        <Round
          cls="slot act"
          label={TEXT.attack}
          id="touch-attack"
          svg={attack}
          when="down"
          run={() => zone()?.attack()}
        />
      )}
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
      <Btn
        class="btn"
        data-row="auto-hunt"
        data-testid="touch-auto-hunt"
        aria-pressed={huntOn.value}
        onClick={() => {
          huntOn.value = !huntOn.peek();
          close();
        }}
      >
        {t('hud.menu.autoHunt')}
        <b class="mmo-badge">{t(huntOn.value ? 'mmo.settings.loot.on' : 'mmo.settings.loot.off')}</b>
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
