// Mouse and keys for the pencil world, after procedural-rpg src/engine/input.ts and src/game/systems/controls.ts
// (MIT, THIRD_PARTY_NOTICES.md): left click or hold to walk and fight, right-drag to turn the camera, the wheel to
// zoom, WASD, 1–6, R, F and Space. Handlers write plain fields; the frame reads them, so nothing allocates per frame.
import type { PencilView } from '@repo/renderer-three/pencil';

import type { DemoGame } from './demo-game';

const HOLD_EVERY = 0.12;

const SLOT_KEYS: Record<string, number> = {
  Digit1: 0,
  Digit2: 1,
  Digit3: 2,
  Digit4: 3,
  Digit5: 4,
  Digit6: 5,
  KeyR: 6,
  KeyF: 7,
};

export interface WorldInput {
  /** Applies the drag, the wheel and the held button; call once per frame. */
  frame(dt: number): void;
  detach(): void;
}

export function attachWorldInput(canvas: HTMLCanvasElement, view: PencilView, game: DemoGame): WorldInput {
  const held = { w: false, a: false, s: false, d: false, up: false, down: false, left: false, right: false };
  let dragX = 0;
  let dragY = 0;
  let wheel = 0;
  let left = false;
  let right = false;
  let holdT = 0;
  let mx = 0.5;
  let my = 0.5;
  let inside = false;

  const norm = (e: PointerEvent | MouseEvent): void => {
    const r = canvas.getBoundingClientRect();
    mx = (e.clientX - r.left) / Math.max(1, r.width);
    my = (e.clientY - r.top) / Math.max(1, r.height);
    inside = mx >= 0 && mx <= 1 && my >= 0 && my <= 1;
  };

  const down = (e: PointerEvent): void => {
    norm(e);
    if (e.button === 0) {
      left = true;
      holdT = HOLD_EVERY * 2;
      game.click(mx, my, false);
    } else if (e.button === 2) right = true;
    canvas.setPointerCapture(e.pointerId);
  };
  const up = (e: PointerEvent): void => {
    if (e.button === 0) left = false;
    else if (e.button === 2) right = false;
    if (!left && !right && canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
  };
  const move = (e: PointerEvent): void => {
    if (right) {
      dragX += e.movementX;
      dragY += e.movementY;
    }
    norm(e);
  };
  const leave = (): void => {
    inside = false;
  };
  const onWheel = (e: WheelEvent): void => {
    e.preventDefault();
    wheel += e.deltaY;
  };
  const menu = (e: Event): void => e.preventDefault();

  const setKey = (code: string, on: boolean): boolean => {
    switch (code) {
      case 'KeyW':
        held.w = on;
        return true;
      case 'KeyA':
        held.a = on;
        return true;
      case 'KeyS':
        held.s = on;
        return true;
      case 'KeyD':
        held.d = on;
        return true;
      case 'ArrowUp':
        held.up = on;
        return true;
      case 'ArrowDown':
        held.down = on;
        return true;
      case 'ArrowLeft':
        held.left = on;
        return true;
      case 'ArrowRight':
        held.right = on;
        return true;
    }
    return false;
  };
  const keydown = (e: KeyboardEvent): void => {
    // A focused field or the title's language picker keeps its keys.
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
    if (setKey(e.code, true)) {
      e.preventDefault();
      return;
    }
    if (e.repeat) return;
    const slot = SLOT_KEYS[e.code];
    if (slot !== undefined) game.useSlot(slot);
    else if (e.code === 'Space') {
      e.preventDefault();
      game.evade();
    } else if (e.code === 'Enter' && !game.started) game.begin();
  };
  const keyup = (e: KeyboardEvent): void => {
    setKey(e.code, false);
  };
  const blur = (): void => {
    for (const k of Object.keys(held) as (keyof typeof held)[]) held[k] = false;
    left = false;
    right = false;
  };

  canvas.addEventListener('pointerdown', down);
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('pointermove', move);
  canvas.addEventListener('pointerleave', leave);
  canvas.addEventListener('wheel', onWheel, { passive: false });
  canvas.addEventListener('contextmenu', menu);
  window.addEventListener('keydown', keydown);
  window.addEventListener('keyup', keyup);
  window.addEventListener('blur', blur);

  return {
    frame(dt: number): void {
      const cam = view.camera;
      if (dragX || dragY) {
        cam.rotate(-dragX * 0.006, dragY * 0.005);
        dragX = 0;
        dragY = 0;
      }
      if (wheel) {
        cam.zoom(wheel > 0 ? 1.12 : 0.89);
        wheel = 0;
      }
      game.keys.f = (held.w || held.up ? 1 : 0) - (held.s || held.down ? 1 : 0);
      game.keys.r = (held.d || held.right ? 1 : 0) - (held.a || held.left ? 1 : 0);
      if (left) {
        holdT -= dt;
        if (holdT <= 0) {
          holdT = HOLD_EVERY;
          game.click(mx, my, true);
        }
      }
      game.point(mx, my, inside);
      const cursor = game.hover ? 'pointer' : 'default';
      if (canvas.style.cursor !== cursor) canvas.style.cursor = cursor;
    },
    detach(): void {
      canvas.removeEventListener('pointerdown', down);
      canvas.removeEventListener('pointerup', up);
      canvas.removeEventListener('pointercancel', up);
      canvas.removeEventListener('pointermove', move);
      canvas.removeEventListener('pointerleave', leave);
      canvas.removeEventListener('wheel', onWheel);
      canvas.removeEventListener('contextmenu', menu);
      window.removeEventListener('keydown', keydown);
      window.removeEventListener('keyup', keyup);
      window.removeEventListener('blur', blur);
    },
  };
}
