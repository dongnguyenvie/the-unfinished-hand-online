// `pnpm --filter web test:tethers`: the lines of tethers the client holds (`tethers.ts`, no DOM): laid, kept, cut, and
// gone with their ends or without their renewals.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { PencilEntity } from '@repo/renderer-three/pencil';
import { MAX_TETHERS, ZoneTethers, type TetherPen } from '../src/features/mmo/tethers.ts';

const HZ = 20;
const OWN = 1;
const FOE = 5;
const PET = 9;
const NO_END = 0xffff;

/** The `value` of a Tether event: ticks left, the line's number and its rule (1 share, 2 drag). */
const value = (left: number, number = 0, rule = 2): number => (left | (number << 16) | (rule << 19)) >>> 0;

function book() {
  const slots: (PencilEntity | null)[] = new Array(16).fill(null);
  const gens = new Int16Array(16);
  for (const id of [OWN, 2, FOE, PET]) slots[id] = { dead: false } as PencilEntity;
  const drawn: [number, boolean][] = [];
  let snaps = 0;
  const pen: TetherPen = {
    begin: () => void (drawn.length = 0),
    line: (_from, _to, look, own) => void drawn.push([look, own]),
    snap: () => void snaps++,
    clear: () => void (drawn.length = 0),
  };
  const lines = new ZoneTethers(slots, gens, pen);
  return {
    slots,
    gens,
    lines,
    snaps: () => snaps,
    tell: (v: number, now: number, other = FOE, actor = OWN) => lines.event(actor, other, 12, v, HZ, now, OWN),
    /** What is drawn at `now`. */
    at: (now: number, dt = 0.05) => {
      lines.frame(now, dt, OWN);
      return drawn.slice();
    },
  };
}

test('a line is laid, drawn in its look and kept by its renewals', () => {
  const b = book();
  b.tell(value(NO_END), 0);
  b.tell(value(NO_END, 5, 1), 0, PET);
  b.tell(value(NO_END, 0), 0, FOE, 2);
  assert.deepEqual(b.at(0.1), [
    [0, true],
    [1, true],
    [0, false],
  ]);
  b.tell(value(NO_END), 2);
  // The other two were not told again: two renewals missed.
  assert.deepEqual(b.at(4.4).length, 3);
  assert.deepEqual(b.at(4.6), [[0, true]]);
  assert.deepEqual(b.at(6.6), []);
  assert.equal(b.lines.size, 0);
});

test('a line cut before its time snaps, one that ran out does not', () => {
  const b = book();
  b.tell(value(NO_END), 0);
  b.tell(value(0), 1);
  assert.deepEqual([b.snaps(), b.lines.size], [1, 0]);
  b.tell(value(6 * HZ), 2);
  b.tell(value(0), 7.9);
  assert.deepEqual([b.snaps(), b.lines.size], [1, 0]);
  // Its time up without word of a cut.
  b.tell(value(HZ), 10);
  assert.equal(b.at(10.9).length, 1);
  assert.equal(b.at(11.1).length, 0);
});

test('a line goes with an end that dies, leaves the slot or the sight', () => {
  const b = book();
  const lay = (now: number) => {
    b.tell(value(NO_END), now);
    assert.equal(b.at(now).length, 1);
  };
  lay(0);
  b.lines.ended(FOE);
  b.tell(value(0), 0.1);
  assert.deepEqual([b.lines.size, b.snaps()], [0, 0]);
  lay(1);
  (b.slots[FOE] as PencilEntity).dead = true;
  assert.equal(b.at(1.1).length, 0);
  (b.slots[FOE] as PencilEntity).dead = false;
  lay(2);
  b.gens[FOE] = 1;
  assert.deepEqual([b.at(2.1).length, b.lines.size], [0, 0]);
  lay(3);
  const foe = b.slots[FOE] as PencilEntity;
  b.slots[FOE] = null;
  assert.deepEqual([b.at(3.1, 0.2).length, b.lines.size], [0, 1]);
  assert.deepEqual([b.at(3.2, 0.4).length, b.lines.size], [0, 0]);
  b.slots[FOE] = foe;
  lay(4);
});

test('a new foe takes the number of the old one, and a crowd never outgrows the book', () => {
  const b = book();
  b.tell(value(NO_END), 0);
  b.at(0);
  b.slots[6] = { dead: false } as PencilEntity;
  b.gens[6] = 3;
  b.tell(value(NO_END), 0.5, 6);
  assert.deepEqual([b.at(0.5).length, b.lines.size], [1, 1]);
  for (let a = 0; a < MAX_TETHERS * 2; a++) b.tell(value(NO_END), 1, FOE, 100 + a);
  assert.equal(b.lines.size, MAX_TETHERS);
  b.lines.clear();
  assert.equal(b.lines.size, 0);
});
