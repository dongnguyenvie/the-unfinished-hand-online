// Free-kill ("Đồ sát") and what may lose life in it (mmo.md §15.1), through the hotbar of the real client, in Vietnamese:
// a level 30 hero against a real player in Peace, one below level 20 (never aimed at, and the page says why), a wanderer
// (issue 116: hurt and killed like a player, worth nothing but PK points, and back on its feet), and a boss with a ward
// on it, whose life stands still until the ward is gone (the target frame says so). Last, a wanderer asked to a duel:
// some take it and fight.
import { randomBytes } from 'node:crypto';
import { spawnSync } from 'node:child_process';

import { spawn } from '../lib/audio.mjs';
import { seeOther, stores, untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const KEY = randomBytes(24).toString('hex');
const SERVICE = {
  WANDERERS_ENABLED: 'true',
  WANDERERS_POLL_S: '3',
  WANDERERS_CHAT_EVERY_S: '600',
  WANDERERS_MAX: '8',
  WANDERERS_PER_ZONE: '6',
  WANDERERS_PER_ZONE_MIN: '6',
  WANDERERS_SESSION_MIN: '120',
  WANDERERS_EN_PCT: '0',
};
const FREE_KILL = 4;

const dist = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const place = (c, id, x, z) => c.debug.op(id, 'teleport', { x: Math.round(x), z: Math.round(z) });

function sql(c, query) {
  const r = spawnSync('docker', ['exec', c.stack.containerNames[0], 'psql', '-U', 'postgres', '-At', '-c', query], {
    encoding: 'utf8',
  });
  if (r.status !== 0) throw new Error(`psql: ${r.stderr}`);
  return r.stdout.split('\n').filter(Boolean);
}

export default {
  title: 'Free-kill on a real player, one below level 20 and a wanderer; a warded boss; a duel with a wanderer.',
  env: { WANDERERS_KEY: KEY },
  async run(c) {
    let a;
    let b;
    let k;
    let ground;
    /** The wanderer the hero fights. */
    let prey;

    /** `p` presses key 1 and 2 for `ms`, or until `done()`; the lowest share of life its target frame showed. */
    const fight = async (p, ms, done) => {
      let low = 1;
      let name = '';
      const t0 = Date.now();
      for (let n = 0; Date.now() - t0 < ms; n++) {
        await p.cast(n % 4 === 3 ? 1 : 0);
        await sleep(350);
        const t = (await p.snap()).hud.target;
        if (t) {
          low = Math.min(low, t.hp);
          name = t.name;
        }
        if (done && (await done())) break;
      }
      return { low, name };
    };

    const pkMode = (p) => stores(p, (s) => s.social.pk.mode.value);
    const points = (p) => stores(p, (s) => s.social.pk.points.value);

    /** The wanderers online, and where `p` sees them. */
    const bots = () =>
      sql(c, 'SELECT id, name, level FROM characters WHERE wanderer AND NOT scraper ORDER BY name').map((l) => {
        const [id, name, level] = l.split('|');
        return { id, name, level: Number(level) };
      });
    const bring = async (p, row, off = 2) => {
      const at = await p.probe();
      await place(c, row.id, at.x + off, at.z);
      return untilTrue(
        `${row.name} beside ${p.name}`,
        async () => {
          const q = await p.probe();
          const m = q.mobs.find((x) => x.kind === 'player' && x.name === row.name && !x.dead);
          return m && dist(m, q) < 8 ? m : null;
        },
        { timeoutMs: 8000, everyMs: 150 },
      ).catch(() => null);
    };

    /** A blade has to step in on one who walks off or fights from afar. */
    const stepIn = async (p, name) => {
      const q = await p.probe();
      const x = q.mobs.find((y) => y.name === name);
      if (x && dist(x, q) > 1.8) await place(c, p.id, x.x + 1, x.z);
    };

    await c.step(
      'Three heroes on open ground in Larkmeadow: levels 30, 30 and 19; the first in Free-kill',
      async () => {
        [a, b, k] = await Promise.all([
          c.newPlayer({ name: 'Aria', preset: 'lvl30-geared', locale: 'vi' }),
          c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared', locale: 'vi' }),
          c.newPlayer({ name: 'Cleo', preset: 'ch1-done', locale: 'vi' }),
        ]);
        await c.debug.op(k.id, 'setLevel', { level: 19 });
        await Promise.all([a, b, k].map((p) => c.debug.op(p.id, 'zone', { zx: 0, zz: -1 })));
        await Promise.all(
          [a, b, k].map((p) => p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000)),
        );
        // West of the waystone, at the foot of Kite Hill.
        ground = { x: -70, z: -1056 };
        await place(c, a.id, ground.x, ground.z);
        await place(c, b.id, ground.x + 2, ground.z);
        await place(c, k.id, ground.x + 200, ground.z);
        await a.send({ kind: 'pvp', op: 0, a: FREE_KILL });
        await untilTrue('Free-kill', async () => (await pkMode(a)) === FREE_KILL, { timeoutMs: 20_000, everyMs: 250 });
        return `levels ${(await a.snap()).hud.level}, ${(await b.snap()).hud.level}, ${(await k.snap()).hud.level}`;
      },
    );

    await c.step(
      'A real player of level 30 in Peace: key 1 picks them, both pages show the life going',
      async ({ shot }) => {
        await seeOther(a, b.character.name);
        const hp0 = (await b.snap()).hud.hp;
        const r = await fight(a, 8000);
        const hp1 = (await b.snap()).hud.hp;
        await shot(a, 'player');
        await shot(b, 'hurt');
        c.assert(r.name === b.character.name, `the target is "${r.name}"`);
        c.assert(hp1 < hp0 && r.low < 1, `hp ${hp0} → ${hp1}, the target frame ${r.low}`);
        await place(c, b.id, ground.x - 200, ground.z);
        return `${b.name}'s own life ${Math.round(hp0)} → ${Math.round(hp1)}; ${a.name}'s target frame down to ${(r.low * 100).toFixed(0)} %`;
      },
    );

    await c.step(
      'A level 19 hero: no key picks them, and a click and a blow say why nothing happens',
      async ({ shot }) => {
        await c.debug.op(a.id, 'heal', {});
        const at = await a.probe();
        await place(c, k.id, at.x + 2, at.z);
        const them = await seeOther(a, k.character.name);
        await sleep(1000);
        const hp0 = (await k.snap()).hud.hp;
        await a.cast(0);
        await sleep(500);
        const picked = (await a.probe()).target;
        await a.target(them.slot, false);
        await a.cast(0);
        const line = await untilTrue(
          'the line about level 20',
          async () => {
            const t = (await a.snap()).hud.toast;
            return t && `${t.title} ${t.sub ?? ''}`.includes('cấp 20') ? t.title : null;
          },
          { timeoutMs: 5000, everyMs: 50 },
        ).catch(() => '');
        await shot(a, 'below-20');
        c.assert((await k.snap()).hud.hp >= hp0, 'a level 19 hero was hurt');
        c.assert(picked !== them.slot, 'key 1 picked a hero below level 20');
        c.assert(line, 'no line says why');
        await place(c, k.id, at.x + 200, at.z);
        return `"${line}"`;
      },
    );

    await c.step(
      'A wanderer: key 1 hurts and kills it, +2 PK points and nothing else; it comes back',
      async ({ shot }) => {
        c.stack.startWanderers('wanderers', SERVICE);
        await c.debug.op(a.id, 'heal', {});
        prey = await untilTrue(
          'a wanderer of level 20 or more',
          async () => {
            for (const row of bots().filter((r) => r.level >= 20)) if (await bring(a, row)) return row;
            return null;
          },
          { timeoutMs: 90_000, everyMs: 1500 },
        );
        const pk0 = await points(a);
        const s0 = (await a.snap()).hud;
        const m = await bring(a, prey);
        await a.target(m.slot, false);
        // One blow, then none: it hits back.
        for (let n = 0; n < 12 && ((await a.snap()).hud.target?.hp ?? 1) >= 1; n++) {
          await stepIn(a, prey.name);
          await a.cast(0);
          await sleep(500);
        }
        await c.debug.op(prey.id, 'heal', {});
        let own = s0.hp;
        for (const t1 = Date.now(); own >= s0.hp && Date.now() - t1 < 9000; await sleep(150))
          own = Math.min(own, (await a.snap()).hud.hp);
        await shot(a, 'wanderer-hits-back');
        c.assert(
          own < s0.hp,
          `${prey.name} did not hit back: ${c.stack
            .logTail('wanderers', 400)
            .split('\n')
            .filter((l) => l.includes(prey.name))
            .slice(-8)
            .join(' / ')}`,
        );
        let fell = false;
        let low = 1;
        const t0 = Date.now();
        let shown = false;
        while (!fell && Date.now() - t0 < 60_000) {
          const r = await fight(a, 2500, async () => {
            own = Math.min(own, (await a.snap()).hud.hp);
            fell = (await points(a)) > pk0;
            return fell;
          });
          if (r.name === prey.name) low = Math.min(low, r.low);
          if (low < 1 && !shown) {
            shown = true;
            await shot(a, 'wanderer');
          }
          if (!fell) {
            const x = await bring(a, prey);
            if (x) await a.target(x.slot, false);
          }
        }
        await shot(a, 'wanderer-fell');
        c.assert(low < 1, `the life of ${prey.name} (level ${prey.level}) did not go down`);
        c.assert(fell, `${prey.name} did not fall; its life got to ${low}`);
        const pk1 = await untilTrue('the PK points', async () => ((await points(a)) > pk0 ? points(a) : null), {
          timeoutMs: 5000,
          everyMs: 100,
        });
        const s1 = (await a.snap()).hud;
        c.assert(pk1 - pk0 === 2, `PK points ${pk0} → ${pk1}`);
        await untilTrue(
          `${prey.name} on its feet`,
          async () => {
            const x = (await a.probe()).mobs.find((y) => y.name === prey.name);
            return x && !x.dead ? true : null;
          },
          { timeoutMs: 20_000, everyMs: 500 },
        ).catch(async () => {
          // It stood up out of view: carried back, it is alive.
          c.assert(await bring(a, prey), `${prey.name} did not come back`);
        });
        return `${prey.name} level ${prey.level} fell in ${((Date.now() - t0) / 1000).toFixed(0)} s; PK points ${pk0} → ${pk1}, its blows back took ${a.name} ${Math.round(s0.hp)} → ${Math.round(own)}, gold ${s0.gold} → ${s1.gold}, xp ${s0.xp.toFixed(4)} → ${s1.xp.toFixed(4)}`;
      },
    );

    await c.step(
      'A boss: its life goes; one with a ward stands still and the target frame says so',
      async ({ shot }) => {
        const wasWarded = [];
        await c.debug.op(a.id, 'god', { on: true });
        const seen = { plain: '', warded: '' };
        for (let n = 0; n < 12 && !(seen.plain && seen.warded); n++) {
          const at = { x: ground.x, z: ground.z + 40 + n * 30 };
          await place(c, a.id, at.x, at.z);
          await sleep(1200);
          const m = await spawn(c, a, { monster: 'inkwell', rank: 2, level: 30 }, { within: 14 }).catch(() => null);
          if (!m) continue;
          await a.target(m.slot, true);
          await sleep(600);
          const ward = (await a.page.locator('#target.warded').count()) > 0;
          const r = await fight(a, 4000);
          const still = (await a.page.locator('#target.warded').count()) > 0;
          wasWarded.push(`${ward ? 'warded' : 'plain'} ${(r.low * 100).toFixed(1)} %`);
          if (ward && still && !seen.warded) {
            seen.warded = `life ${(r.low * 100).toFixed(0)} % after 4 s, shown as warded`;
            await shot(a, 'boss-warded');
            c.assert(r.low === 1, `a warded boss lost life: ${r.low}`);
          } else if (!ward && !seen.plain) {
            await shot(a, 'boss');
            c.assert(r.low < 1, 'a boss with no ward lost no life');
            seen.plain = `life ${(r.low * 100).toFixed(1)} % after 4 s`;
          }
        }
        c.assert(seen.plain && seen.warded, `bosses seen: ${wasWarded.join(', ')}`);
        return `no ward: ${seen.plain}; ward: ${seen.warded} (${wasWarded.join(', ')})`;
      },
    );

    await c.step('Duels: a wanderer asked to one takes it or not; one that does fights', async ({ shot }) => {
      await place(c, b.id, ground.x - 60, ground.z);
      await c.debug.op(b.id, 'heal', {});
      await sleep(1500);
      const answers = [];
      let fought = '';
      const t0 = Date.now();
      const asked = new Set();
      while (!fought && Date.now() - t0 < 240_000) {
        const row = bots().find((r) => r.name !== prey.name && !asked.has(r.name));
        if (!row) {
          await sleep(2000);
          continue;
        }
        asked.add(row.name);
        await c.debug.op(row.id, 'heal', {});
        const m = await bring(b, row);
        if (!m) continue;
        await b.send({ kind: 'pvp', op: 1, a: m.slot });
        const yes = await b.waitFor('s.social.pk.duelPhase >= 2', 26_000).then(
          () => true,
          () => false,
        );
        answers.push(`${row.name}: ${yes ? 'yes' : 'no'}`);
        if (!yes) continue;
        await b.waitFor('s.social.pk.duelPhase === 3', 10_000);
        const hp0 = (await b.snap()).hud.hp;
        let hurt = hp0;
        const t1 = Date.now();
        while (Date.now() - t1 < 15_000 && hurt >= hp0) {
          await sleep(250);
          hurt = (await b.snap()).hud.hp;
        }
        await shot(b, 'duel-wanderer');
        c.assert(hurt < hp0, `${row.name} took the duel and did not land a blow in 15 s`);
        const r = await fight(b, 60_000, async () => {
          if ((await b.snap()).social.pk.duelPhase === 0) return true;
          await stepIn(b, row.name);
          return false;
        });
        c.assert((await b.snap()).social.pk.duelPhase === 0, `the duel went on: ${row.name} at ${r.low}`);
        fought = `${row.name} hit ${b.name} (${Math.round(hp0)} → ${Math.round(hurt)}); the duel ended after ${((Date.now() - t1) / 1000).toFixed(0)} s, ${row.name}'s life down to ${(r.low * 100).toFixed(0)} %, ${b.name} at ${Math.round((await b.snap()).hud.hp)}`;
      }
      const log = c.stack
        .logTail('wanderers', 400)
        .split('\n')
        .filter((l) => l.includes('duel') || l.includes('declines'));
      c.assert(fought, `no wanderer took a duel: ${answers.join(', ')}; ${log.join(' / ')}`);
      return `${answers.join(', ')}; ${fought}`;
    });
  },
};
