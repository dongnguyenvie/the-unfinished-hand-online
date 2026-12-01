// `pnpm --filter web test:share`: the location token of a shared chat line (issue 305) in `chat-share.ts`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { canShareIn, cellOf, shareCommand, splitShare } from '../src/features/mmo/chat-share.ts';

test('a token before the words is split off', () => {
  const { loc, words } = splitShare('\u0002loc:0:-1:120:-1069:0\u0003 boss here');
  assert.deepEqual(loc, { zx: 0, zz: -1, x: 120, z: -1069, instance: false, key: 'ow:0:-1' });
  assert.equal(words, 'boss here');
});

test('an instance share and a share with no words', () => {
  const { loc, words } = splitShare('\u0002loc:2:-1:2100:-1000:1\u0003');
  assert.equal(loc?.instance, true);
  assert.equal(loc?.key, 'ow:2:-1');
  assert.equal(words, '');
});

test('a plain line, or one that only looks like a token, carries no location', () => {
  assert.deepEqual(splitShare('loc:0:0:1:1:0 hi'), { loc: null, words: 'loc:0:0:1:1:0 hi' });
  assert.equal(splitShare('hi \u0002loc:0:0:1:1:0\u0003').loc, null);
  assert.equal(splitShare('\u0002loc:0:0:x:1:0\u0003').loc, null);
});

test('/pos and /loc', () => {
  assert.equal(shareCommand('/pos boss here'), 'boss here');
  assert.equal(shareCommand('/LOC'), '');
  assert.equal(shareCommand('/position'), null);
  assert.equal(shareCommand('hello'), null);
});

test('where a share can be made, and the cell it names', () => {
  assert.ok(canShareIn('ow:1:0'));
  assert.ok(canShareIn('dg:1:0:3:2'));
  assert.ok(!canShareIn('jail'));
  assert.ok(!canShareIn('ar:2'));
  assert.deepEqual(cellOf('rf:-1:2:4:7'), { zx: -1, zz: 2 });
  assert.equal(cellOf('jail'), null);
});
