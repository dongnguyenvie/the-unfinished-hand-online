// Auto-walk across zones cut in pieces by water (features/mmo/zone-route.ts, auto-walk.ts, client.md §9.6): every fixed
// area has a way from every zone, the gate chosen is on the hero's land and leads to the right one, and a target across
// the water of the hero's own zone is reached through two gates. Needs `pnpm generate`. Vite loads the TypeScript.
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { createServer, type ViteDevServer } from 'vite';

type Route = typeof import('../src/features/mmo/zone-route.ts');
type Land = typeof import('../src/features/mmo/zone-land.ts');
type Walk = typeof import('../src/features/mmo/auto-walk.ts');
type Story = typeof import('@repo/contract').story;

let server: ViteDevServer;
let route: Route;
let land: Land;
let walk: Walk;
let story: Story;

before(async () => {
  // The language and the HUD store read the page's address.
  Object.assign(globalThis, {
    location: new URL('http://localhost/play/'),
    document: { documentElement: {} },
  });
  server = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    logLevel: 'error',
    server: { middlewareMode: true, hmr: false },
    appType: 'custom',
    optimizeDeps: { noDiscovery: true, include: [] },
  });
  route = (await server.ssrLoadModule('/src/features/mmo/zone-route.ts')) as Route;
  land = (await server.ssrLoadModule('/src/features/mmo/zone-land.ts')) as Land;
  walk = (await server.ssrLoadModule('/src/features/mmo/auto-walk.ts')) as Walk;
  story = ((await server.ssrLoadModule('@repo/contract')) as { story: Story }).story;
});

after(() => server.close());

const TOP = 99;
const STEP: Record<string, [number, number]> = { n: [0, -1], s: [0, 1], w: [-1, 0], e: [1, 0] };
const gatesOf = (zx: number, zz: number): string[] => (land.GATE_LAND[`${zx}:${zz}`] ?? '').split(' ');

test('every zone with a cell has its gates in the table', () => {
  for (const at of story.ZONE_CELLS) if (at) assert.ok(land.GATE_LAND[at.join(':')], `zone ${at.join(':')}`);
});

test('from the main land of every zone the route reaches every fixed area, gate by gate', () => {
  const zones = new route.ZoneRoute();
  let walks = 0;
  for (const area of story.AREAS) {
    const goal = story.ZONE_CELLS[area.zone];
    if (!area.placed || area.r <= 0 || !goal) continue;
    const [gx, gz] = goal as [number, number];
    const goalLand = zones.landAt(zones.index(gx, gz), area.x, area.z);
    zones.plan(gx, gz, goalLand, TOP);
    for (const start of story.ZONE_CELLS) {
      if (!start) continue;
      let [x, z] = start as [number, number];
      // The Hips' largest land has no gate a player comes in by: nobody stands there.
      let on = x === 3 && z === 3 ? 1 : 0;
      let left = zones.steps(zones.index(x, z), on);
      assert.ok(left >= 0, `no way from ${x}:${z} to ${gx}:${gz}/${goalLand}`);
      // Any gate the walk may take leads to a land one step nearer: follow the last one, the route must hold for all.
      while (left > 0) {
        const i = zones.index(x, z);
        const rows = gatesOf(x, z);
        const g = rows.findLastIndex(
          (_, k) => zones.gateLand(i, k) === on && zones.stepsThrough(i, k, TOP) === left - 1,
        );
        assert.ok(g >= 0, `stuck in ${x}:${z}/${on}, ${left} gates left`);
        const row = rows[g] as string;
        const [dx, dz] = STEP[row.charAt(0)] as [number, number];
        x += dx;
        z += dz;
        on = Number(row[2]);
        left--;
      }
      assert.deepEqual([x, z, on], [gx, gz, goalLand]);
      walks++;
    }
  }
  assert.ok(walks > 3000, `${walks} walks`);
});

test('a level gate on the way is named, and only zones the hero may enter are passed', () => {
  const zones = new route.ZoneRoute();
  const here = zones.index(0, 0);
  zones.plan(1, -1, 0, 1);
  assert.equal(zones.steps(here), -1);
  zones.plan(1, -1, 0, -1);
  const b = zones.blocker(here, -1, 1);
  assert.ok(b >= 0 && zones.minLevel(b) > 1);
  zones.plan(1, -1, 0, TOP);
  assert.equal(zones.blocker(here, 0, TOP), -1);
});

/** An auto-walk bound to zone (zx, zz) with the hero at (x, z); `sent` holds what it asked the sim. */
function walker(zx: number, zz: number, x: number, z: number) {
  const sent: Record<string, unknown>[] = [];
  const w = new walk.AutoWalk();
  const guide = { hide() {}, show() {}, progress() {}, setPin() {}, clearPin() {} };
  const sink = { send: (a: unknown) => sent.push(a as Record<string, unknown>), guide, onStart() {}, level: () => TOP };
  const bound = sink as unknown as Parameters<typeof w.bind>[0];
  w.bind(bound, `ow:${zx}:${zz}`, {});
  w.frame(x, z, 0.016, { moveX: 0, moveY: 0 });
  return { w, sent, sink: bound };
}

/** The sim's answer: the table's gates, 10 m apart from (x, z) in their order, those on land `on` reached. */
function gatesFrom(zx: number, zz: number, x: number, z: number, on: number): Float32Array {
  const rows = gatesOf(zx, zz);
  const out = new Float32Array(rows.length * 7);
  rows.forEach((row, g) => {
    const [dx, dz] = STEP[row.charAt(0)] ?? [0, 0];
    out.set([x + g * 10, z, 3, zx + dx, zz + dz, 0, row !== '-' && Number(row[1]) === on ? 1 : 0], g * 7);
  });
  return out;
}

const target = (x: number, z: number, zone: number) => ({
  x,
  z,
  reach: 1,
  label: 'goal',
  zone,
  quest: 0,
  pin: false,
});

test("the gate on Hearthmere's islet is never walked to from the town", () => {
  const strand = story.ZONE_CELLS.findIndex((c) => c?.[0] === -1 && c[1] === 0);
  const { w, sent } = walker(0, 0, 0, 0);
  w.go(target(-900, 0, strand), 'walk');
  const ask = sent.at(-1) as { kind: string; id: number };
  assert.equal(ask.kind, 'gates');
  const rows = gatesOf(0, 0);
  const islet = rows.findIndex((r) => r.startsWith('w1'));
  const gates = gatesFrom(0, 0, 0, 0, 0);
  // The islet's gate is the nearest by far.
  gates[islet * 7] = 1;
  w.onGates(ask.id, gates, rows.length, false);
  const leg = sent.at(-1) as { kind: string; tx: number };
  assert.equal(leg.kind, 'path');
  const taken = rows[leg.tx / 10] as string;
  assert.ok(taken.startsWith('w00'), `took gate ${taken} at ${leg.tx}`);
});

test('a target across the water of the same zone goes out through a gate; one on this side is walked to', () => {
  const [spot] = land.OFF_MAIN.filter((a) => a.zone === '0:-2');
  assert.ok(spot);
  const zone = story.ZONE_CELLS.findIndex((c) => c?.[0] === 0 && c[1] === -2);
  const { w, sent, sink } = walker(0, -2, 0, -2000);
  for (const goal of [true, false]) {
    w.go(target(spot.x, spot.z, zone), 'walk');
    const ask = sent.at(-1) as { kind: string; id: number };
    assert.equal(ask.kind, 'gates');
    // The answer to an older walk is not taken for this one's.
    const before = sent.length;
    w.onGates(ask.id - 1, gatesFrom(0, -2, 0, -2000, 0), 12, true);
    assert.equal(sent.length, before);
    w.onGates(ask.id, gatesFrom(0, -2, 0, -2000, 0), 12, goal);
    const leg = sent.at(-1) as { kind: string; tx: number; tz: number };
    assert.equal(leg.kind, 'path');
    if (goal) assert.deepEqual([leg.tx, leg.tz], [spot.x, spot.z]);
    else assert.equal(w.viaGate, true);
  }
  // Through the gate, the walk still knows its target's zone.
  const next = String(w.debugState().nextZone);
  assert.equal(w.debugState().goalZone, 'ow:0:-2');
  w.unbind();
  w.bind(sink, next, {});
  assert.equal(w.debugState().carried, true);
});
