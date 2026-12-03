// `pnpm --filter web test:hitches`: what the performance report counts as a hitch, and the limits the API puts on it.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { CAUSES, HitchCauses } from '../src/features/mmo/hitch-causes.ts';

/** `n` frames of 16 ms in which the hero runs at 9 units/s. */
function run(h: HitchCauses, n: number, moved = 0.144, x = 1, z = 0): void {
  for (let i = 0; i < n; i++) h.hero(16, moved, x, z, true);
}

test('the API takes the causes (crates/modules/perf, domain/report.rs)', () => {
  assert.ok(CAUSES.length <= 16);
  for (const c of CAUSES) assert.match(c, /^[a-z0-9_.-]{1,32}$/);
});

test('a fall back to Graphics Low is in the report', () => {
  const h = new HitchCauses();
  h.lowFallback();
  assert.deepEqual(h.counts(), { 'low-fallback': 1 });
});

test('a long frame is named by what was drawn just before it', () => {
  const h = new HitchCauses();
  h.frame(16, 1, 1, 1);
  h.frame(16, 1, 1, 1);
  h.frame(16, 1, 1, 1);
  h.frame(80, 1, 1, 1);
  h.frame(80, 2, 1, 1);
  h.frame(16, 2, 2, 1);
  h.frame(80, 2, 2, 1);
  h.frame(80, 2, 2, 0.8);
  h.zoneStarts();
  h.frame(80, 2, 2, 0.8);
  assert.deepEqual(h.counts(), {
    'frame-none': 1,
    'frame-ground': 1,
    'frame-first-draw': 1,
    'frame-auto': 1,
    'frame-zone': 1,
  });
});

test('a stand and a leap while the direction is held are counted', () => {
  const h = new HitchCauses();
  run(h, 60);
  assert.deepEqual(h.counts(), {});
  run(h, 6, 0);
  run(h, 1, 1);
  run(h, 60);
  assert.deepEqual(h.counts(), { 'hero-stand': 1, 'hero-leap': 1 });
});

test('a wall, a way round something, a let go stick and water are none', () => {
  const h = new HitchCauses();
  run(h, 60);
  run(h, 100, 0);
  run(h, 60);
  run(h, 10, 0);
  run(h, 60, 0.144, 0, 1);
  run(h, 10, 0, 0, 0);
  run(h, 60);
  run(h, 60, 0.09);
  run(h, 60);
  assert.deepEqual(h.counts(), {});
});

test('the first steps in a new zone are not judged', () => {
  const h = new HitchCauses();
  run(h, 60);
  h.zoneStarts();
  run(h, 60, 0);
  run(h, 2);
  run(h, 1, 0.8);
  run(h, 8, 0);
  run(h, 60);
  assert.deepEqual(h.counts(), {});
});

test('the link counters start again with a new connection', () => {
  const h = new HitchCauses();
  const c = { silences: 3, longSilences: 1, lateTicks: 5, veryLateTicks: 0, zone: { corrections: 2, resyncs: 0 } };
  h.link(c);
  h.link(c);
  h.link({ ...c, silences: 1, longSilences: 0, lateTicks: 0, zone: { corrections: 0, resyncs: 0 } });
  assert.deepEqual(h.counts(), { 'link-250': 4, 'link-1000': 1, 'tick-late-25': 5, correction: 2 });
});
