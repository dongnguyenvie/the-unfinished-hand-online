// The touch controls (issue 122, client.md §9.5): the floating stick on the left, the Attack button with the next
// target and evade buttons by the skills on the right, and the "turn your phone" hint. They show only in touch mode
// (touch-mode.ts); the vendored sheets place `#stick` and the `.slot.act` / `.slot.next` buttons, mmo.css the rest.
// The stick writes the zone's stick at input rate and nothing here runs per frame.
import { useRef } from 'preact/hooks';

import { t } from '../../shared/i18n';
import { glyph } from '../world/icons';
import type { MmoZoneHandle } from './mmo-zone';
import type { Quests } from './quests';

/** Below this share of the stick's reach the hero stands. */
const DEAD_ZONE = 0.2;
/** A finger on the stick that lifts this soon, having moved this little (px), was a tap on the ground under it. */
const TAP_MS = 300;
const TAP_SLOP = 10;

const PEN = '#3a2a1c';
const ICONS = {
  attack: glyph('sword', '#d64634', 'i-attack') + glyph('hands', '#e2bc82', 'i-talk'),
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
export function TouchButtons({ zone, q }: { zone: Zone; q: Quests | null }) {
  const talk = q?.prompt.value != null;
  return (
    <>
      <button
        type="button"
        class={`slot act ${talk ? 'talk' : ''}`}
        aria-label={talk ? TEXT.use : TEXT.attack}
        data-testid="touch-attack"
        onClick={() => zone()?.attack()}
        onContextMenu={(e) => e.preventDefault()}
        dangerouslySetInnerHTML={{ __html: ICONS.attack }}
      />
      <button
        type="button"
        class="slot next"
        aria-label={TEXT.next}
        data-testid="touch-next"
        onClick={() => zone()?.cycleTarget(1)}
        onContextMenu={(e) => e.preventDefault()}
        dangerouslySetInnerHTML={{ __html: ICONS.next }}
      />
      <button
        type="button"
        class="slot evade"
        aria-label={TEXT.evade}
        data-testid="touch-evade"
        onClick={() => zone()?.evade()}
        onContextMenu={(e) => e.preventDefault()}
        dangerouslySetInnerHTML={{ __html: ICONS.evade }}
      />
    </>
  );
}

/** Held up over everything while a phone stands upright (mmo.css shows it only then). */
export function RotateHint() {
  return (
    <div id="rotate-hint" role="status" data-testid="rotate-hint">
      <span
        class="rotate-phone"
        aria-hidden="true"
        dangerouslySetInnerHTML={{
          __html:
            '<svg viewBox="0 0 64 64"><rect x="20" y="8" width="24" height="44" rx="4"/><path d="M14 40a20 20 0 0 0 20 16"/><path d="M30 52l4 4-4 4"/></svg>',
        }}
      />
      <p>{TEXT.rotate}</p>
    </div>
  );
}
