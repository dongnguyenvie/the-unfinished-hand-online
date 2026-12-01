import assert from 'node:assert/strict';
import { test } from 'node:test';

const timers: { fn: () => void; ms: number; id: number }[] = [];
let next = 1;
Object.assign(globalThis, {
  window: {
    setTimeout: (fn: () => void, ms: number) => (timers.push({ fn, ms, id: next }), next++),
    clearTimeout: (id: number) => {
      const i = timers.findIndex((x) => x.id === id);
      if (i >= 0) timers.splice(i, 1);
    },
  },
});

const { CommunityNotices, REMIND_EVERY_MS, REMIND_FIRST_MS } = await import('../src/features/mmo/community-notices.ts');

test('welcomes once, reminds after 10 min then every 30', () => {
  let welcome = 0;
  let remind = 0;
  const n = new CommunityNotices(
    () => welcome++,
    () => remind++,
  );
  n.enter();
  n.enter();
  assert.equal(welcome, 1);
  assert.equal(timers.length, 1);
  assert.equal(timers[0]!.ms, REMIND_FIRST_MS);
  timers[0]!.fn();
  assert.equal(remind, 1);
  assert.equal(timers.at(-1)!.ms, REMIND_EVERY_MS);
  n.stop();
  assert.equal(timers.at(-1)!.ms === REMIND_EVERY_MS, false);
});

test('stop clears the pending timer and blocks a later enter', () => {
  timers.length = 0;
  let welcome = 0;
  const n = new CommunityNotices(
    () => welcome++,
    () => {},
  );
  n.enter();
  n.stop();
  assert.equal(timers.length, 0);
  n.enter();
  assert.equal(welcome, 1);
});
