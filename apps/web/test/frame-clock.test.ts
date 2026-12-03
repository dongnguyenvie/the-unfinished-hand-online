// `pnpm --filter web test:clock`: which frames a capped page draws, and which tick it draws when the sim's worker wakes
// late (docs/performance.md, "A long run on a phone"). The engine has no tests of its own.
import assert from 'node:assert/strict';
import { registerHooks } from 'node:module';
import { test } from 'node:test';

import type { SimClock as Clock } from '../../../packages/engine/src/clock/sim-clock.ts';

// The engine's own imports name no extension, as its bundler wants them.
registerHooks({
  resolve: (what, ctx, next) => next(what.startsWith('.') && !/\.[a-z]+$/.test(what) ? `${what}.ts` : what, ctx),
});
const { FramePacer } = await import('../../../packages/engine/src/clock/frame-pacer.ts');
const { SimClock } = await import('../../../packages/engine/src/clock/sim-clock.ts');

/** The times a page draws at on a display of `hz`, when each drawn frame keeps it busy for `cost` ms. */
function drawn(hz: number, cap: number, cost: (i: number) => number, ms = 20_000): number[] {
  const pacer = new FramePacer(cap);
  const refresh = 1000 / hz;
  const out: number[] = [];
  let v = 0;
  while (v * refresh < ms) {
    const now = v * refresh;
    let busy = 0;
    // iOS rounds the time to 1 ms.
    if (pacer.due(Math.round(now))) {
      out.push(now);
      busy = cost(out.length);
    }
    v = Math.max(v + 1, Math.ceil((now + busy) / refresh - 1e-6));
  }
  return out;
}

const longest = (at: number[], from: number): number => {
  let most = 0;
  for (let i = 1; i < at.length; i++) {
    if ((at[i] as number) > from) most = Math.max(most, (at[i] as number) - (at[i - 1] as number));
  }
  return most;
};

for (const hz of [60, 120]) {
  test(`a 30 cap at ${hz} Hz holds 33 ms over frames that overrun a refresh`, () => {
    const at = drawn(hz, 30, (i) => (i % 3 === 0 ? 22 : 9));
    assert.ok(longest(at, 2000) < 35, `${longest(at, 2000)} ms`);
    assert.ok(Math.abs(at.length / 20 - 30) < 1, `${at.length / 20} fps`);
  });
}

test("WebKit's late callbacks and its 30 Hz do not make a 30 cap skip", () => {
  const pacer = new FramePacer(30);
  let at = 0;
  let drawn = 0;
  const step = (ms: number): void => {
    at += ms;
    if (!pacer.due(at)) return;
    if (drawn) assert.ok(at - drawn < 50, `a frame of ${at - drawn} ms at ${at}`);
    drawn = at;
  };
  // 60 Hz: a callback 8 ms late, the next one on time; now and then two close together.
  for (let i = 0; i < 600; i++) {
    const late = i % 50 ? 8.3 : 14.7;
    step(16.7 + late);
    step(16.7 - late);
  }
  // Then the browser halves its rate, and its callbacks are up to 2 ms off.
  for (let i = 0; i < 600; i++) step(33.3 + (i % 2 ? 1.9 : -1.9));
});

test('a cap above the display draws every refresh', () => {
  assert.ok(Math.abs(drawn(60, 60, () => 4).length - 1200) < 5);
});

/** Draws at 60 fps while the newest frame follows `newest(ms)`, and returns the steps in ticks. */
function steps(clock: Clock, newest: (ms: number) => number, from: number, to: number): number[] {
  const out: number[] = [];
  let last = NaN;
  for (let t = from; t < to; t += 1000 / 60) {
    const at = clock.drawTick(t, 0, newest(t));
    if (last === last) out.push(at - last);
    last = at;
  }
  return out;
}

const EVEN = (1000 / 60) * 0.02;

test('frames up to 70 ms late do not stop the picture', () => {
  const clock = new SimClock(0, 20);
  clock.setEpoch(0, 0);
  // Every tenth frame comes 70 ms after it was due.
  const newest = (t: number): number => {
    const due = Math.floor(t / 50);
    return due % 10 === 0 || (due % 10 === 1 && t < due * 50 + 20) ? Math.floor(due / 10) * 10 - 1 : due;
  };
  for (const s of steps(clock, newest, 1000, 5000)) assert.ok(Math.abs(s - EVEN) < 0.01, `${s}`);
});

test('a moved epoch is taken out slowly, and never by a step back', () => {
  for (const by of [-60, 60]) {
    const clock = new SimClock(0, 20);
    clock.setEpoch(0, 0);
    steps(clock, () => 1e9, 1000, 2000);
    clock.setEpoch(by, 0);
    const after = steps(clock, () => 1e9, 2000, 5000);
    for (const s of after) assert.ok(s > EVEN * 0.8 && s < EVEN * 1.3, `${s}`);
    assert.ok(Math.abs(clock.drawTick(5000, 0, 1e9) - clock.renderTick(5000)) < 0.01);
  }
});

test('a clock set forward by 3.6 ticks is caught up over several frames', () => {
  const clock = new SimClock(0, 20);
  clock.setEpoch(0, 0);
  steps(clock, () => 1e9, 1000, 2000);
  clock.setEpoch(0, 3.6);
  const after = steps(clock, () => 1e9, 2000, 3000);
  for (const s of after) assert.ok(s > EVEN * 0.8 && s < EVEN * 2, `${s}`);
  assert.ok(Math.abs(clock.drawTick(3000, 0, 1e9) - clock.renderTick(3000)) < 0.01);
  // Frames that are gone are not drawn: the picture leaps to the oldest one left.
  clock.setEpoch(0, 8);
  const due = clock.renderTick(3010);
  assert.equal(clock.drawTick(3010, due - 1.5, 1e9), due - 1.5);
});

test('a new zone or a long gap starts afresh', () => {
  const clock = new SimClock(0, 20);
  clock.setEpoch(0, 0);
  steps(clock, () => 1e9, 1000, 2000);
  clock.setEpoch(0, 5000);
  assert.equal(clock.drawTick(2010, 0, 1e9), clock.renderTick(2010));
  assert.equal(clock.drawTick(3000, 0, 1e9), clock.renderTick(3000));
});
