// Wanderers (issue 116, mmo.md §11.7), in Vietnamese: with the switch off nobody plays; with it on, a new player in
// Hearthmere sees one or two wanderers come in near them (a login line on World, a row in the online list) who fight
// monsters, walk and say a line now and then; a whisper gets a short answer or none. The switch off again: they log
// off. Then a reset on a short period: the old characters are deleted and the next ones have new names.
import { randomBytes } from 'node:crypto';
import { spawnSync } from 'node:child_process';

import { stores, untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

/** The API's `WANDERERS_KEY` for this run (the service gets the same through the stack's env). */
const KEY = randomBytes(24).toString('hex');
/** The reset period of the run: the characters of the first part are older than this when the service comes back. */
const RESET_S = 90;
/** Short periods, so a run sees in minutes what takes hours in production. */
const SHORT = {
  WANDERERS_POLL_S: '3',
  WANDERERS_CHAT_EVERY_S: '20',
  WANDERERS_MAX: '2',
  WANDERERS_PER_ZONE: '2',
  WANDERERS_PER_ZONE_MIN: '1',
  WANDERERS_RESET_S: String(RESET_S),
  WANDERERS_SESSION_MIN: '30',
  WANDERERS_EN_PCT: '0',
};

/** The other avatars in view (the probe lists the own one too). */
const others = async (p) => {
  const pr = await p.probe();
  return (pr?.mobs ?? []).filter((m) => m.kind === 'player' && m.slot !== pr.ownId && m.name !== p.character.name);
};

/** Rows of a query on the run's Postgres (one value per line). */
function sql(c, query) {
  const r = spawnSync('docker', ['exec', c.stack.containerNames[0], 'psql', '-U', 'postgres', '-At', '-c', query], {
    encoding: 'utf8',
  });
  if (r.status !== 0) throw new Error(`psql: ${r.stderr}`);
  return r.stdout.split('\n').filter(Boolean);
}

const wandererRows = (c) =>
  sql(c, 'SELECT id, name, EXTRACT(EPOCH FROM created_at)::bigint FROM characters WHERE wanderer ORDER BY name').map(
    (l) => {
      const [id, name, created] = l.split('|');
      return { id, name, created: Number(created) };
    },
  );

/** The service log's lines with `what` (its JSON or text lines). */
const logged = (c, name, what) =>
  c.stack
    .logTail(name, 100_000)
    .split('\n')
    .filter((l) => l.includes(what));

/** A "wanderer: kill" log line's wanderer and place. */
const killAt = (line) => {
  const plain = line.replace(new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, 'g'), '');
  const m = /wanderer=(.+?) kills=\d+ x=(-?\d+).*\bz=(-?\d+)/.exec(plain);
  return m ? { name: m[1], x: Number(m[2]), z: Number(m[3]) } : null;
};

const chatOf = (p) =>
  stores(p, (s) =>
    s.social.chat.value.map((l) => ({
      channel: l.channel,
      name: l.name,
      text: l.text,
      notice: l.notice,
      sent: l.sent,
    })),
  );

const place = (c, p, x, z) => c.debug.op(p.id, 'teleport', { x: Math.round(x), z: Math.round(z) });

export default {
  title:
    'Wanderers: none with the switch off; with it on they come near a new player, fight, chat and log off; a reset.',
  env: { WANDERERS_KEY: KEY },
  async run(c) {
    let a;
    let names = [];

    await c.step('The switch off: a Vietnamese player comes in and nobody else does', async ({ shot }) => {
      c.stack.startWanderers('wanderers-off', { ...SHORT, WANDERERS_ENABLED: 'false' });
      await untilTrue(
        'the service says it is off',
        async () => logged(c, 'wanderers-off', 'wanderers: off').length > 0,
      );
      a = await c.newPlayer({ name: 'Aria', locale: 'vi' });
      await sleep(25_000);
      const seen = await others(a);
      c.assert(seen.length === 0, `other avatars with the switch off: ${JSON.stringify(seen)}`);
      c.assert(wandererRows(c).length === 0, 'wanderer characters exist with the switch off');
      await shot(a, 'switch-off-alone');
      await c.stack.stopService('wanderers-off');
      return `after 25 s ${a.character.name} sees no other avatar; no wanderer character in the database`;
    });

    await c.step('The switch on: one or two wanderers come in near the player', async ({ shot }) => {
      c.stack.startWanderers('wanderers', { ...SHORT, WANDERERS_ENABLED: 'true' });
      const seen = await untilTrue('a wanderer in view', async () => ((await others(a)).length ? others(a) : null), {
        timeoutMs: 120_000,
        everyMs: 2000,
      });
      names = wandererRows(c).map((r) => r.name);
      c.assert(
        seen.every((m) => names.includes(m.name)),
        `an avatar that is not a wanderer: ${JSON.stringify(seen)} vs ${names}`,
      );
      // The second, if the zone wants two this hour, comes about a minute after the first.
      await sleep(70_000);
      const now = await others(a);
      names = wandererRows(c).map((r) => r.name);
      c.assert(now.length >= 1 && now.length <= 2, `${now.length} wanderers in view`);
      const levels = sql(c, "SELECT name || ' ' || level FROM characters WHERE wanderer").join(', ');
      await shot(a, 'wanderers-in-view');
      return `${now.length} in view: ${now.map((m) => m.name).join(', ')} (levels ${levels}; the player is level 1)`;
    });

    await c.step('World says a wanderer came online, and the online list shows them', async ({ shot }) => {
      const log = await untilTrue(
        'a login line',
        async () => {
          const l = await chatOf(a);
          return l.some((x) => x.notice && names.includes(x.name)) ? l : null;
        },
        { timeoutMs: 20_000 },
      );
      const line = log.find((x) => x.notice && names.includes(x.name));
      await stores(a, (s) => s.social.openTab('world'));
      await shot(a, 'login-line');
      await a.page.locator('#online-chat-button').click();
      await a.page.locator('[data-testid=online-list]').waitFor({ timeout: 10_000 });
      const listed = await untilTrue(
        'a wanderer in the online list',
        async () => {
          const rows = await a.page.locator('.mmo-online-row').evaluateAll((rs) => rs.map((r) => r.dataset.name));
          return rows.some((n) => names.includes(n)) ? rows : null;
        },
        { timeoutMs: 20_000, everyMs: 1000 },
      );
      await shot(a, 'online-list');
      // The button toggles the list (Escape would open the game menu over the next pictures).
      await a.page.locator('#online-chat-button').click();
      await a.page.locator('[data-testid=online-list]').waitFor({ state: 'hidden', timeout: 10_000 });
      return `"${line.text}"; the list: ${listed.join(', ')}`;
    });

    await c.step('A wanderer fights: it kills monsters out of town, the player beside it', async ({ shot }) => {
      // The wanderers walk out of town toward a hunting ground of their level and fight what they meet; the service
      // logs each kill with its place.
      const kill = await untilTrue(
        'a kill by a wanderer',
        async () => {
          const k = logged(c, 'wanderers', 'wanderer: kill').map(killAt).filter(Boolean);
          return k.length ? k[k.length - 1] : null;
        },
        { timeoutMs: 180_000, everyMs: 2000 },
      );
      await place(c, a, kill.x + 5, kill.z + 5);
      await untilTrue('the wanderer in view', async () => ((await others(a)).length ? true : null), {
        timeoutMs: 15_000,
        everyMs: 500,
      });
      // The picture: a wanderer in view with a monster within reach of it (a fight going on). The player keeps
      // beside a wanderer out of town: on it when it is in view and has walked off, else on its newest kill.
      let lastMove = 0;
      const fight = await untilTrue(
        'a wanderer beside a monster',
        async () => {
          const pr = await a.probe();
          const mobs = pr?.mobs ?? [];
          const ws = mobs.filter((m) => m.kind === 'player' && m.slot !== pr.ownId && m.name !== a.character.name);
          for (const w of ws) {
            // On screen (near the player) and out of town.
            if (Math.hypot(w.x - pr.x, w.z - pr.z) > 7 || Math.hypot(w.x, w.z) < 20) continue;
            const near = mobs.find((m) => m.kind === 'monster' && Math.hypot(m.x - w.x, m.z - w.z) < 3.5);
            if (near) return `${w.name} beside ${near.key || near.name || 'a monster'}`;
          }
          if (Date.now() - lastMove > 3000) {
            lastMove = Date.now();
            const me = { x: pr.x, z: pr.z };
            const w = ws.find((m) => Math.hypot(m.x, m.z) >= 20);
            if (w && Math.hypot(w.x - me.x, w.z - me.z) > 5) await place(c, a, w.x + 3, w.z + 3);
            else if (!w) {
              const k = logged(c, 'wanderers', 'wanderer: kill').map(killAt).filter(Boolean).pop();
              if (k) await place(c, a, k.x + 3, k.z + 3);
            }
          }
          return null;
        },
        { timeoutMs: 120_000, everyMs: 250 },
      ).catch(() => 'no fight caught in 120 s');
      await shot(a, 'wanderer-fighting');
      const start = (await others(a)).map((m) => `${m.name} ${m.x.toFixed(0)},${m.z.toFixed(0)}`);
      await sleep(15_000);
      const later = (await others(a)).map((m) => `${m.name} ${m.x.toFixed(0)},${m.z.toFixed(0)}`);
      await shot(a, 'wanderer-moving');
      const kills = logged(c, 'wanderers', 'wanderer: kill').length;
      return `${kill.name} killed at ${kill.x},${kill.z} (from town at 0,0); the picture: ${fight}; ${kills} kills in the log so far; places ${start.join('; ')} → ${later.join('; ')}`;
    });

    await c.step('A wanderer says a line (Say or World), from the pool', async ({ shot }) => {
      const near = (await others(a))[0];
      if (near) await place(c, a, near.x + 5, near.z + 5);
      const line = await untilTrue(
        'a chat line from a wanderer',
        async () =>
          (await chatOf(a)).find((x) => !x.notice && names.includes(x.name) && (x.channel === 0 || x.channel === 2)) ??
          null,
        { timeoutMs: 120_000, everyMs: 2000 },
      );
      await stores(a, (s, ch) => s.social.openTab(ch === 0 ? 'say' : 'world'), line.channel);
      await sleep(500);
      await shot(a, 'wanderer-chat');
      const said = logged(c, 'wanderers', 'wanderer: said').length;
      return `${line.name}: "${line.text}" (channel ${line.channel}); ${said} lines said in all so far`;
    });

    await c.step('A whisper to a wanderer: a short answer, or none', async ({ shot }) => {
      const to = names[0];
      await stores(a, (s, n) => s.social.whisper(n), to);
      await stores(a, (s) => {
        s.social.draft.value = 'ban oi party ko';
        return s.social.say();
      });
      let answer = null;
      try {
        answer = await untilTrue(
          'an answer',
          async () => (await chatOf(a)).find((x) => x.name === to && x.channel === 7 && !x.notice && !x.sent) ?? null,
          { timeoutMs: 25_000, everyMs: 1000 },
        );
      } catch {
        /* a busy wanderer does not answer (30 %) */
      }
      await shot(a, 'whisper');
      return answer ? `${to} answered "${answer.text}"` : `${to} did not answer (allowed: about one in three do not)`;
    });

    await c.step('The switch off again: the wanderers log off and are gone', async ({ shot }) => {
      await c.stack.stopService('wanderers');
      c.stack.startWanderers('wanderers-off-2', { ...SHORT, WANDERERS_ENABLED: 'false' });
      await untilTrue('no wanderer in view', async () => (await others(a)).length === 0, {
        timeoutMs: 30_000,
        everyMs: 1000,
      });
      await sleep(10_000);
      c.assert((await others(a)).length === 0, 'a wanderer came back with the switch off');
      await shot(a, 'switch-off-again');
      const offs = logged(c, 'wanderers', 'wanderer: logs off').length;
      await c.stack.stopService('wanderers-off-2');
      return `${offs} wanderers logged off; none in view 10 s later`;
    });

    await c.step(
      `The reset on a ${RESET_S} s period: the old characters are deleted, new names come`,
      async ({ shot }) => {
        const old = wandererRows(c);
        c.assert(old.length > 0, 'no wanderer characters to reset');
        const age = Math.floor(Date.now() / 1000) - Math.min(...old.map((r) => r.created));
        if (age < RESET_S + 5) await sleep((RESET_S + 5 - age) * 1000);
        // Short sessions, so both slots play (and reset) within a few minutes.
        c.stack.startWanderers('wanderers-reset', { ...SHORT, WANDERERS_ENABLED: 'true', WANDERERS_SESSION_MIN: '1' });
        const oldIds = new Set(old.map((r) => r.id));
        await untilTrue(
          'the old characters gone',
          async () => {
            const ids = wandererRows(c).map((r) => r.id);
            return old.every((r) => !ids.includes(r.id)) ? true : null;
          },
          { timeoutMs: 240_000, everyMs: 3000 },
        );
        const fresh = await untilTrue(
          'a new wanderer in view',
          async () => {
            const rows = wandererRows(c).filter((r) => !oldIds.has(r.id));
            const seen = (await others(a)).filter((m) => rows.some((r) => r.name === m.name));
            return seen.length ? seen : null;
          },
          { timeoutMs: 120_000, everyMs: 2000 },
        );
        const resets = logged(c, 'wanderers-reset', 'wanderer: reset').length;
        c.assert(resets > 0, 'no reset in the log');
        const now = wandererRows(c).map((r) => r.name);
        // Beside the new one, the World tab with its login line.
        await place(c, a, fresh[0].x + 4, fresh[0].z + 4);
        await stores(a, (s) => s.social.openTab('world'));
        await sleep(1500);
        await shot(a, 'after-reset');
        await c.stack.stopService('wanderers-reset');
        return `before: ${old.map((r) => r.name).join(', ')}; ${resets} account resets; now: ${now.join(', ')} (in view: ${fresh
          .map((m) => m.name)
          .join(', ')})`;
      },
    );
  },
};
