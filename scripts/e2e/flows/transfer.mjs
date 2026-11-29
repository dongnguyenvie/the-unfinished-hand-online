// Zone transfers through the real client: the hero walks through a road gate into the next zone and back, so the
// page's own ZoneTransfer handling runs (`/mmo/transfer`, a new ticket, a new connection). After each leg the HUD and
// the database hold the zone, level, gold and bag from before. A reload then enters through `/mmo/enter`.
// The protocol's refusals, the `/enter` fallback and node drains are `apps/rust-api/scripts/transfer-e2e.sh`.
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';

import { untilTrue } from '../lib/page.mjs';
import { ROOT } from '../lib/stack.mjs';

/** The level `ow:1:0` opens at. */
const LEVEL = 10;
const GOLD = 1234;

/** The road gate on the `side` of `ow:<zx>:0` at z = 0: from the sim, which generates it from the world seed. */
function gate(zx, side) {
  const r = spawnSync('cargo', ['run', '-q', '-p', 'rb_sim_world', '--example', 'zone_gates', '--', `${zx}`, '0'], {
    cwd: join(ROOT, 'apps/rust-api'),
    encoding: 'utf8',
  });
  if (r.status !== 0) throw new Error(`zone_gates failed: ${r.stderr}`);
  const found = JSON.parse(r.stdout).find((g) => g.side === side && g.z === 0);
  if (!found) throw new Error(`ow:${zx}:0 has no ${side} gate at z = 0`);
  return found;
}

export default {
  title: 'A hero walks through a road gate into the next zone and back; zone, level, gold and bag carry over.',
  async run(c) {
    const east = gate(0, 'East');
    const west = gate(1, 'West');
    /** Where the walk east starts: the `teleport` op takes whole metres. */
    const startX = Math.round(east.x - 16);
    let a;
    let items;

    /** The character's row, as the database has it. */
    const row = async () => {
      const { characters } = await c.debug.characters(a.account.email);
      return characters.find((x) => x.id === a.id);
    };

    /** Walks into `to` from `inward` metres inside the zone and waits for the client to arrive in `key`. */
    const through = async (to, inward, key) => {
      // From well inside, so the walk also leaves the gate the hero arrived by.
      await a.walkTo(to.x + inward, to.z, { within: 2 });
      await a.moveTo(to.x, to.z);
      await a.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 45_000);
      await c.sleep(1500);
    };

    /**
     * The HUD and the database after a leg: the page is in `key`, the row says `saved`. A transfer applies the save of
     * the zone left, so the row's zone follows only with the next save of the new zone. A refused transfer would put the
     * hero back in the zone left, so the page being in `key` proves the client got through.
     */
    const carried = async (key, saved) => {
      const s = await a.waitFor(`s.hud.level === ${LEVEL} && s.hud.gold === ${GOLD}`, 15_000);
      c.assert(s.zone.key === key, `the page is in ${s.zone.key}, not ${key}`);
      const db = await untilTrue(`the database to hold ${saved} and ${items} items`, async () => {
        const r = await row();
        return r.zoneKey === saved && r.items === items ? r : null;
      });
      c.assert(db.level === LEVEL && db.gold === GOLD, `database level ${db.level}, gold ${db.gold}`);
      return `page in ${key}; database: saved in ${saved}, level ${db.level}, ${db.gold} gold, ${db.items} items`;
    };

    await c.step(
      'A level 10 hero with some gold and an axe stands inside the east gate of ow:0:0',
      async ({ shot }) => {
        a = await c.newPlayer({ name: 'Aria' });
        const kit = (await row()).items;
        await c.debug.ops(a.id, [
          { op: 'setLevel', level: LEVEL },
          { op: 'setGold', gold: GOLD },
          { op: 'giveItem', base: 'axe' },
          { op: 'teleport', x: startX, z: east.z },
        ]);
        await a.waitFor(`s.hud.level === ${LEVEL} && s.hud.gold === ${GOLD}`, 15_000);
        await untilTrue('the hero at the gate', async () => Math.abs((await a.probe()).x - startX) < 4);
        await shot(a, 'start');
        // Rows reach the database with a save, which the first transfer brings: the kit's items plus the axe.
        items = kit + 1;
        return `zone ${(await a.snap()).zone.key}, ${kit} items from creation`;
      },
    );

    await c.step('East through the gate: the client travels to ow:1:0', async ({ shot }) => {
      await through(east, -16, 'ow:1:0');
      const detail = await carried('ow:1:0', 'ow:0:0');
      await shot(a, 'east');
      return detail;
    });

    await c.step('West through the gate: the client travels back to ow:0:0', async ({ shot }) => {
      await through(west, 16, 'ow:0:0');
      const detail = await carried('ow:0:0', 'ow:1:0');
      await shot(a, 'back');
      return detail;
    });

    await c.step('East once more, then a reload: /mmo/enter puts the hero where it was', async ({ shot }) => {
      await through(east, -16, 'ow:1:0');
      await carried('ow:1:0', 'ow:0:0');
      // The hero is still online: `/enter` kicks it and applies the save its zone hands over (mmo.md §4.3).
      await a.enterGame();
      await c.sleep(1500);
      const detail = await carried('ow:1:0', 'ow:1:0');
      await shot(a, 'reloaded');
      return detail;
    });
  },
};
