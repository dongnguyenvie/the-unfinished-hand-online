// The way a humanoid's legs run against where it faces (packages/renderer-three/src/pencil/gait.ts).
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { turnBetween, WAY_UNIT, wayBits, wayOfStep } from '../../../packages/renderer-three/src/pencil/gait.ts';

/** `way` as the shader reads it: x aside, y ahead. */
function legs(stepX: number, stepZ: number, yaw: number): [number, number] {
  const a = (wayBits(wayOfStep(stepX, stepZ, yaw)) / WAY_UNIT) * (Math.PI / 32);
  return [Math.sin(a), Math.cos(a)];
}

function near(got: [number, number], x: number, y: number, what: string): void {
  assert.ok(Math.hypot(got[0] - x, got[1] - y) < 1e-6, `${what}: aside ${got[0]}, ahead ${got[1]}`);
}

test('a figure facing its run steps straight ahead, whichever way it runs', () => {
  for (let k = 0; k < 8; k++) {
    const yaw = (k * Math.PI) / 4;
    // A figure at `yaw` faces (-sin, cos) in the world (demo-game.ts `yawFromDir`, mmo-zone.ts `evade`).
    near(legs(-Math.sin(yaw), Math.cos(yaw), yaw), 0, 1, `yaw ${yaw}`);
  }
});

test('a held facing gives the same backward and sideways steps at every turn', () => {
  for (let k = 0; k < 8; k++) {
    const yaw = (k * Math.PI) / 4;
    const [c, s] = [Math.cos(yaw), Math.sin(yaw)];
    near(legs(s, -c, yaw), 0, -1, `back at yaw ${yaw}`);
    // The figure's own +x in the world, as entities.js turns it.
    near(legs(c, s, yaw), 1, 0, `its +x at yaw ${yaw}`);
    near(legs(-c, -s, yaw), -1, 0, `its -x at yaw ${yaw}`);
  }
});

test('turning towards a new way takes the short side across the half turn', () => {
  assert.ok(Math.abs(turnBetween(3.1, -3.1) - (2 * Math.PI - 6.2)) < 1e-9);
  assert.ok(Math.abs(turnBetween(0.1 + 4 * Math.PI, -0.1) + 0.2) < 1e-9);
});
