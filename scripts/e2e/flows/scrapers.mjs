// The Scrapers (mmo.md §11.9), the hostile faction played by the wanderers service: a level 14 hero in Larkmeadow
// sees them come in; a calm one is left alone by Attack, Tab and an area skill; a lower one warns, waits and hunts,
// and pays when it falls; a higher one that is attacked fights back at once; a fall to one costs what a monster's
// kill costs; nobody is hunted in a safe area; Sister Orla's two quests; the warning and a name on a Vietnamese phone.
//
// Two kinds of proof. What the sim and the service do is read from the game (the probe, the HUD, the database) and
// from the service's log (`scraper: hunt`, one line per `Hunt` event). What the web client does (the warning line and
// toast, a click that attacks a Scraper, a skill key that hurts one) is asserted once the client is merged
// (`features/mmo/scrapers.ts`, the name the contract gives it). Until then those are gaps, and the fight goes out as
// the zone actions a click and a key send (`__debug.send`, naming the Scraper).
import { randomBytes } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { stores, untilTrue } from '../lib/page.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';
import { Story } from '../lib/story.mjs';

/** The API's `WANDERERS_KEY` for this run (the service gets the same through the stack's env). */
const KEY = randomBytes(24).toString('hex');
/** Short periods, and no wanderers: only the Scrapers play. */
const SERVICE = {
  WANDERERS_ENABLED: 'false',
  SCRAPERS_ENABLED: 'true',
  // The default maximum: with fewer account slots, too few of them lean below the player to fill a zone.
  SCRAPERS_MAX: '12',
  SCRAPERS_PER_ZONE: '4',
  WANDERERS_POLL_S: '3',
  WANDERERS_CHAT_EVERY_S: '20',
  WANDERERS_SESSION_MIN: '120',
  WANDERERS_EN_PCT: '0',
};
/** `SCRAPERS_LOOK_S` while a calm Scraper is looked at (no hunt of its own comes), and while one is waited for. */
const NO_LOOK_S = '86400';
const LOOK_S = '12';

const HERO_LEVEL = 14;
const ZONE = { zx: 0, zz: -1, key: 'ow:0:-1' };
const NO_TARGET = 0xffff;
/** `scrapers::hunt_code`. */
const HUNT = { warned: 0, fight: 1, escaped: 2, slain: 3, fell: 4, provoked: 5 };
const WARN_S = 7;

/** The web client of the Scrapers is merged: what it shows and sends is asserted. */
const WEB = existsSync(join(ROOT, 'apps/web/src/features/mmo/scrapers.ts'));

const json = (path) => JSON.parse(readFileSync(join(ROOT, path), 'utf8'));
const materialKeys = () => {
  const src = readFileSync(join(ROOT, 'packages/contract/src/gen/content-ids.ts'), 'utf8');
  const list = /export const MATERIAL_KEYS = \[([^\]]*)\]/.exec(src)?.[1] ?? '';
  return [...list.matchAll(/'([^']+)'/g)].map((m) => m[1]);
};

const dist = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const place = (c, id, x, z) => c.debug.op(id, 'teleport', { x: Math.round(x), z: Math.round(z) });

/** Rows of a query on the run's Postgres (one value per line). */
function sql(c, query) {
  const external = process.env.E2E_DATABASE_URL;
  const r = external
    ? spawnSync('psql', [external, '-At', '-c', query], { encoding: 'utf8' })
    : spawnSync('docker', ['exec', c.stack.containerNames[0], 'psql', '-U', 'postgres', '-At', '-c', query], {
        encoding: 'utf8',
      });
  if (r.status !== 0) throw new Error(`psql: ${r.stderr || r.error}`);
  return r.stdout.split(/\r?\n/).filter(Boolean);
}

export default {
  title:
    'Scrapers: they come in, a calm one is left alone, a weaker one warns and hunts, the cost of a fall, Orla’s quests.',
  env: { WANDERERS_KEY: KEY },
  async run(c) {
    /** The service running now (its log is `<name>.log`), and every name it was started under. */
    let service = '';
    /** Levels the kit set on a Scraper (the database learns them only at a save). */
    const raised = new Map();
    let a;
    let story;
    /** The Scraper the hero kills first. */
    let prey;

    const start = async (name, lookS) => {
      if (service) await c.stack.stopService(service);
      service = name;
      c.stack.startWanderers(name, { ...SERVICE, SCRAPERS_LOOK_S: lookS });
    };

    /** The service log's lines, colour codes stripped. */
    const lines = () =>
      c.stack
        .logTail(service, 100_000)
        .replace(new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, 'g'), '')
        .split(/\r?\n/);

    /** Every `Hunt` event the service heard: when (ms), the Scraper, the player's wire id and the code. */
    const hunts = () =>
      lines()
        .map((l) => {
          const m = /^(\S+)\s.*scraper: hunt scraper=(.+?) player=(\d+) code=(\d+)/.exec(l);
          return m ? { at: Date.parse(m[1]), name: m[2], player: Number(m[3]), code: Number(m[4]) } : null;
        })
        .filter(Boolean);

    /** The hunt events after the first `seen` that concern `p` (and the Scraper `name`, when given). */
    const since = async (seen, p, name) => {
      const own = (await p.probe()).ownId;
      return hunts()
        .slice(seen)
        .filter((h) => h.player === own && (!name || h.name === name));
    };

    const heard = (what, seen, p, code, name, timeoutMs, everyMs = 200) =>
      untilTrue(what, async () => (await since(seen, p, name)).find((h) => h.code === code) ?? null, {
        timeoutMs,
        everyMs,
      });

    /** The Scrapers playing now (they entered and have not logged off), with level and class from the database. */
    const playing = () => {
      const on = new Set();
      const of = (l, what) => new RegExp(`scraper: ${what}\\b.*?name=(.+?)(?: zone=|$)`).exec(l)?.[1];
      for (const l of lines()) {
        const inName = of(l, 'enters');
        if (inName) on.add(inName.trim());
        const outName = of(l, 'logs off');
        if (outName) on.delete(outName.trim());
      }
      return sql(c, 'SELECT id, name, level, class, wanderer, scraper FROM characters WHERE scraper ORDER BY name')
        .map((l) => {
          const [id, name, level, cls, wanderer, scraper] = l.split('|');
          return {
            id,
            name,
            level: raised.get(id) ?? Number(level),
            cls,
            wanderer: wanderer === 't',
            scraper: scraper === 't',
          };
        })
        .filter((r) => on.has(r.name));
    };

    const setLevel = async (row, level) => {
      await c.debug.op(row.id, 'setLevel', { level });
      raised.set(row.id, level);
      row.level = level;
    };

    /** The avatar of Scraper `row` as `p` sees it, or null. */
    const seen = async (p, row) =>
      (await p.probe()).mobs.find((m) => m.kind === 'player' && m.name === row.name) ?? null;

    /** Carries Scraper `row` to `off` from `p` (the kit works on any hero online) and waits until `p` sees it there. */
    const bring = async (p, row, off = [2, 0], within = 8) => {
      const at = await p.probe();
      await place(c, row.id, at.x + off[0], at.z + off[1]);
      return untilTrue(
        `${row.name} beside ${p.name}`,
        async () => {
          const m = await seen(p, row);
          return m && dist(m, await p.probe()) <= within ? m : null;
        },
        { timeoutMs: 10_000, everyMs: 150 },
      );
    };

    const arrive = (p, at, r = 5) =>
      untilTrue(`${p.name} to stand at ${at.x},${at.z}`, async () => dist(await p.probe(), at) < r, {
        timeoutMs: 10_000,
        everyMs: 100,
      });

    const monstersNear = (probe, r) =>
      probe.mobs.filter((m) => m.kind === 'monster' && !m.dead && dist(m, probe) < r).length;

    /** `p` to open ground: out of the waystone's safe ring, away from the town folk, no monster near. */
    const quietGround = async (p) => {
      await c.debug.op(p.id, 'god', { on: true });
      await c.debug.op(p.id, 'teleportArea', { area: 'larkmeadow_waystone' });
      await sleep(1500);
      const home = await p.probe();
      for (const r of [45, 65, 85, 110]) {
        for (const k of [4, 5, 3, 6, 2, 7, 1, 0]) {
          const at = {
            x: Math.round(home.x + r * Math.cos((k * Math.PI) / 4)),
            z: Math.round(home.z + r * Math.sin((k * Math.PI) / 4)),
          };
          await place(c, p.id, at.x, at.z);
          const there = await arrive(p, at, 3).catch(() => false);
          if (!there) continue;
          await sleep(700);
          const q = await p.probe();
          if (!monstersNear(q, 22) && !q.npcs.some((n) => dist(n, q) < 12)) {
            await c.debug.op(p.id, 'god', { on: false });
            await c.debug.op(p.id, 'heal', {});
            return q;
          }
        }
      }
      throw new Error('no quiet ground near the Larkmeadow waystone');
    };

    const hud = async (p) => (await p.snap()).hud;

    /** The target frame on the avatar `m`: its name, level and share of life. Targets it as a click does, unpursued. */
    const frame = async (p, m) => {
      await p.target(m.slot, false);
      return untilTrue(
        `the target frame on ${m.name}`,
        async () => {
          const t = (await hud(p)).target;
          return t && t.name === m.name ? t : null;
        },
        { timeoutMs: 5000, everyMs: 100 },
      );
    };

    /** The zone actions a click that attacks, and a skill key with the Scraper targeted, send. */
    const sendAttack = (p, m) => p.send({ kind: 'target', entity: m.slot, generation: m.gen, pursue: true });
    const sendCast = (p, m, slot) =>
      p.send({ kind: 'cast', slot, target: m.slot, generation: m.gen, hasPoint: true, x: m.x, z: m.z });
    const letGo = (p) => p.send({ kind: 'target', entity: NO_TARGET, generation: 0, pursue: false });

    /** `p` attacks the calm Scraper `row` by clicking it; `PROVOKED` follows. Says how it went out. */
    const provoke = async (p, row) => {
      const before = hunts().length;
      const m = await bring(p, row);
      await sleep(600);
      const at = await seen(p, row);
      c.assert(at && at.sx > 0, `${row.name} is not on the screen`);
      await p.page.mouse.click(at.sx, at.sy);
      const byClick = await heard('a click that attacks', before, p, HUNT.provoked, row.name, 4000).catch(() => null);
      if (byClick) return { before, how: 'a left click on it' };
      c.assert(!WEB, `a left click on the calm ${row.name} did not provoke it`);
      await sendAttack(p, (await seen(p, row)) ?? m);
      await heard(`${row.name} provoked`, before, p, HUNT.provoked, row.name, 6000);
      return { before, how: 'the zone action `target` with `pursue` (the web client does not attack a Scraper yet)' };
    };

    /** The hero kills Scraper `row`, engaged already, with the kit's god mode on. Resolves once the log says SLAIN. */
    const slay = async (p, row, before) => {
      await c.debug.op(p.id, 'god', { on: true });
      let presses = 0;
      let byKey = 0;
      let byAction = 0;
      let lastHp = 1;
      const t0 = Date.now();
      for (;;) {
        const events = await since(before, p, row.name);
        if (events.some((h) => h.code === HUNT.slain)) break;
        const over = events.find((h) => h.code === HUNT.escaped || h.code === HUNT.fell);
        c.assert(!over, `the fight with ${row.name} ended with code ${over?.code}`);
        c.assert(Date.now() - t0 < 120_000, `${row.name} not down in 120 s (life ${lastHp})`);
        const m = await seen(p, row);
        const q = await p.probe();
        if (!m || dist(m, q) > 2.2) {
          // It runs when nearly dead, one time in three.
          if (m) await place(c, p.id, m.x + 1, m.z);
          await sleep(250);
          continue;
        }
        if (q.target !== m.slot) await p.target(m.slot, false);
        const key = presses % 4 === 3 ? 1 : 0;
        // The keys first; the actions when twelve presses in a row took nothing off it.
        const useKeys = WEB || byAction === 0;
        if (useKeys) {
          await p.page.keyboard.press(String(key + 1));
          byKey++;
        } else {
          await sendCast(p, m, key);
          byAction++;
        }
        presses++;
        await sleep(450);
        const t = (await hud(p)).target;
        if (t?.name === row.name) {
          if (!WEB && useKeys && byKey >= 12 && t.hp >= lastHp) byAction = 1;
          lastHp = t.hp;
        }
      }
      return `${row.name} down after ${((Date.now() - t0) / 1000).toFixed(0)} s (${byKey} key presses, ${byAction} cast actions)`;
    };

    const scraps = async (p) => {
      const i = materialKeys().indexOf('outline_scrap');
      c.assert(i >= 0, 'no material outline_scrap');
      return stores(p, (s, k) => s.economy.counts.value.materials[k] ?? 0, i);
    };

    const quest = async (p, key) => (await p.snap()).quests.active.find((q) => q.key === key) ?? null;

    /** Notes every toast the page shows from now on (one slot that the next replaces). */
    const watchToasts = (p) =>
      p.page.evaluate(() => {
        const w = globalThis;
        w.__toasts = [];
        w.clearInterval(w.__toastTimer);
        w.__toastTimer = w.setInterval(() => {
          const t = w.document.querySelector('#toast.show')?.innerText;
          if (t && w.__toasts.at(-1) !== t) w.__toasts.push(t);
        }, 80);
      });

    /** The warning the client shows for a hunt by `row`: a private system line, a toast, a sound. */
    const warning = async (p, row, lang) => {
      const cls = json(`content/text/${lang}.json`)[`class.${row.cls}.name`];
      const shown = await untilTrue(
        'the warning line and toast',
        async () => {
          const line = await stores(
            p,
            (s, name) => s.social.chat.value.find((l) => l.channel === 8 && l.text.includes(name))?.text ?? null,
            row.name,
          );
          const toast = await p.page.evaluate((name) => globalThis.__toasts.find((t) => t.includes(name)), row.name);
          return line && toast ? { line, toast } : null;
        },
        { timeoutMs: WEB ? 3000 : 800, everyMs: 100 },
      ).catch(() => null);
      const sounds = Object.keys((await p.dbg((d) => d.audio())).heard).join(', ');
      if (!shown) {
        c.assert(!WEB, `no warning line and toast naming ${row.name}`);
        c.gap(
          `The warning on the page (${lang})`,
          `the web client is not merged: no system line or toast names ${row.name}; sounds heard: ${sounds || 'none'}`,
        );
        return 'no warning on the page (gap)';
      }
      const all = `${shown.line} ${shown.toast}`;
      c.assert(all.includes(String(row.level)) && all.includes(cls), `the warning lacks level or class: ${all}`);
      return `line "${shown.line}"; toast "${shown.toast.replace(/\s+/g, ' ')}"; sounds heard: ${sounds}`;
    };

    /**
     * Waits until a Scraper of a lower level than `p` warns it, carrying those near so they are in view when they look.
     * A screenshot is the caller's.
     */
    const awaitWarning = async (p, level, timeoutMs = 240_000) => {
      const before = hunts().length;
      await watchToasts(p);
      await p.dbg((d) => d.audio(true));
      let carried = 0;
      const warned = await untilTrue(
        `a Scraper to warn ${p.name}`,
        async () => {
          const w = (await since(before, p)).find((h) => h.code === HUNT.warned);
          if (w) return w;
          if (Date.now() - carried > 4000) {
            carried = Date.now();
            const lower = playing().filter((r) => r.level < level);
            for (const [i, r] of lower.entries()) {
              const m = await seen(p, r);
              if (!m || dist(m, await p.probe()) > 25) await bring(p, r, [6 + i * 2, 4]).catch(() => {});
            }
          }
          return null;
        },
        { timeoutMs, everyMs: 100 },
      );
      const row = playing().find((r) => r.name === warned.name);
      c.assert(row, `${warned.name} warned but is not playing`);
      return { before, warned, row };
    };

    await c.step('1. A level 14 hero in Larkmeadow, the service on: Scrapers come in', async ({ shot }) => {
      await start('scrapers-calm', NO_LOOK_S);
      a = await c.newPlayer({ name: 'Aria' });
      await c.debug.op(a.id, 'setLevel', { level: HERO_LEVEL });
      await c.debug.op(a.id, 'setQuest', { quest: 'm3_01_field_term', state: 'done' });
      await c.debug.op(a.id, 'zone', { zx: ZONE.zx, zz: ZONE.zz });
      await a.waitFor(`s.zone.key === '${ZONE.key}' && s.probe && s.probe.tick > 0`, 60_000);
      await a.skipCutscene(3000);
      await c.debug.op(a.id, 'god', { on: true });
      story = new Story(c, a, ['scrapers_first_look', 'scrapers_outlines']);
      const rows = await untilTrue(
        'four Scrapers, one of them under level 14',
        async () => {
          const r = playing();
          return r.length >= 4 && r.some((x) => x.level < HERO_LEVEL) ? r : null;
        },
        { timeoutMs: 240_000, everyMs: 3000 },
      );
      c.assert(
        rows.every((r) => r.scraper && r.wanderer && r.level >= 8 && r.level <= 19),
        `a Scraper outside the contract: ${JSON.stringify(rows)}`,
      );
      const migrated = sql(c, "SELECT conname FROM pg_constraint WHERE conname = 'characters_scraper_wanderer'");
      c.assert(migrated.length === 1, 'the constraint of the scraper migration is missing');
      const others = Number(sql(c, 'SELECT count(*) FROM characters WHERE wanderer AND NOT scraper')[0]);
      c.assert(others === 0, `${others} plain wanderers with their switch off`);
      await quietGround(a);
      await bring(a, rows[0]);
      await sleep(800);
      await shot(a, 'scraper-calm');
      return `${rows.map((r) => `${r.name} ${r.cls} ${r.level}`).join(', ')}; characters.scraper is set (and its constraint); no plain wanderer`;
    });

    await c.step('7 (first half). Sister Orla: the first quest is taken and her lesson heard', async ({ shot }) => {
      await c.debug.op(a.id, 'god', { on: true });
      await story.talk('orla_umber', 'scrapers_first_look');
      await untilTrue('the quest taken', () => quest(a, 'scrapers_first_look'), { timeoutMs: 8000 });
      if ((await quest(a, 'scrapers_first_look')).stage === 0) await story.talk('orla_umber');
      const q = await untilTrue(
        'the cull stage',
        async () => {
          const x = await quest(a, 'scrapers_first_look');
          return x?.stage === 1 ? x : null;
        },
        { timeoutMs: 8000 },
      );
      await a.page.keyboard.press('j');
      await a.page.locator('[data-testid=panel-journal] [data-quest=scrapers_first_look]').waitFor({ timeout: 5000 });
      await shot(a, 'journal-first-look');
      await a.page.keyboard.press('j');
      return `scrapers_first_look at its stage ${q.stage} (defeat one)`;
    });

    await c.step(
      '2. A calm one beside the hero: no attack for 30 s; Attack, Tab and Cleave leave it',
      async ({ shot }) => {
        await quietGround(a);
        const row = playing().sort((x, y) => x.level - y.level)[0];
        await c.debug.op(row.id, 'heal', {});
        await bring(a, row);
        const hp0 = (await hud(a)).hp;
        const seenHunts = hunts().length;
        const t0 = Date.now();
        let low = hp0;
        while (Date.now() - t0 < 30_000) {
          const m = await seen(a, row);
          if (!m || dist(m, await a.probe()) > 6) await bring(a, row).catch(() => {});
          const h = await hud(a);
          if (!monstersNear(await a.probe(), 8)) low = Math.min(low, h.hp);
          await sleep(500);
        }
        c.assert(low >= hp0, `the hero lost life beside a calm Scraper: ${hp0} to ${low}`);
        c.assert(
          (await since(seenHunts, a)).length === 0,
          `a hunt event came: ${JSON.stringify(await since(seenHunts, a))}`,
        );
        await shot(a, 'calm-30s');
        const scraperSlots = async () => {
          const names = new Set(playing().map((r) => r.name));
          return new Set(
            (await a.probe()).mobs.filter((m) => m.kind === 'player' && names.has(m.name)).map((m) => m.slot),
          );
        };
        const unpicked = async (what) => {
          const t = (await a.probe()).target;
          c.assert(!(await scraperSlots()).has(t), `${what} picked a Scraper (slot ${t})`);
        };
        await bring(a, row, [1, 1], 4);
        for (let i = 0; i < 4; i++) {
          await a.page.keyboard.press('1');
          await sleep(600);
          await unpicked('Attack (key 1)');
        }
        for (const key of ['Tab', 'Tab', 'Shift+Tab']) {
          await a.page.keyboard.press(key);
          await sleep(300);
          await unpicked(key);
        }
        // An area skill needs Grit: a dummy of the kit beside both gives it, and shows the swing lands there.
        const at = await a.probe();
        await c.debug.op(a.id, 'spawn', {
          monster: 'bad_dummy',
          rank: 1,
          level: 40,
          x: Math.round(at.x) + 2,
          z: Math.round(at.z),
        });
        const dummy = await untilTrue(
          'the dummy',
          async () => {
            const q = await a.probe();
            return q.mobs.find((m) => m.kind === 'monster' && m.key === 'bad_dummy' && dist(m, q) < 6) ?? null;
          },
          { timeoutMs: 8000, everyMs: 150 },
        );
        let cleaves = 0;
        const grits = [];
        for (let i = 0; i < 40 && cleaves < 3; i++) {
          const d = (await a.probe()).mobs.find((m) => m.slot === dummy.slot && m.gen === dummy.gen);
          if (!d) break;
          await place(c, row.id, d.x, d.z + 1);
          await a.target(d.slot, false);
          const grit = (await hud(a)).mana;
          grits.push(grit);
          if (grit >= 30) {
            await c.debug.op(a.id, 'clearCooldowns', {});
            await a.page.keyboard.press('2');
            await sleep(700);
            if ((await hud(a)).mana <= grit - 20) cleaves++;
          } else {
            await a.page.keyboard.press('1');
            await sleep(600);
          }
          await unpicked('a skill');
          await c.debug.op(a.id, 'heal', {});
        }
        c.assert(cleaves > 0, `Cleave was never cast; Grit read before each press: ${grits.join(' ')}`);
        await shot(a, 'cleave-beside');
        const f = await frame(a, await bring(a, row));
        c.assert(f.hp >= 0.999, `the calm ${row.name} was hurt: life ${f.hp}`);
        c.assert((await since(seenHunts, a)).length === 0, `it woke: ${JSON.stringify(await since(seenHunts, a))}`);
        await shot(a, 'calm-unhurt');
        return `30 s beside ${row.name} (level ${row.level}): life ${hp0} kept, no hunt event; key 1 ×4 and Tab ×3 never targeted it; ${cleaves} Cleaves beside it; its life is still full`;
      },
    );

    await c.step(
      '3. A weaker one hunts: warning first, 7 s without a blow, then it strikes; the hero wins',
      async ({ shot }) => {
        await start('scrapers-hunting', LOOK_S);
        await quietGround(a);
        await c.debug.op(a.id, 'giveItem', { base: 'sword', ilvl: HERO_LEVEL, rarity: 2, equip: true, upgrade: 5 });
        await untilTrue('a Scraper under level 14 back in', async () => playing().some((r) => r.level < HERO_LEVEL), {
          timeoutMs: 180_000,
          everyMs: 3000,
        });
        const before = (await a.snap()).social.pk.points;
        c.assert(before === 0, `PK points before: ${before}`);
        const { before: seenHunts, warned, row } = await awaitWarning(a, HERO_LEVEL);
        c.assert(row.level < HERO_LEVEL, `${row.name} of level ${row.level} hunts a level ${HERO_LEVEL}`);
        const hp0 = (await hud(a)).hp;
        const onPage = await warning(a, row, 'en');
        await shot(a, 'warning');
        let low = hp0;
        let foe = 0;
        const fight = await untilTrue(
          'the warning to end',
          async () => {
            const hp = (await hud(a)).hp;
            const f = (await since(seenHunts, a, row.name)).find((h) => h.code === HUNT.fight);
            if (!f) low = Math.min(low, hp);
            if (monstersNear(await a.probe(), 6)) foe++;
            return f;
          },
          { timeoutMs: 15_000, everyMs: 150 },
        );
        const waited = (fight.at - warned.at) / 1000;
        c.assert(waited > WARN_S - 0.6 && waited < WARN_S + 2, `the warning lasted ${waited.toFixed(1)} s`);
        c.assert(low >= hp0, `damage during the warning: ${hp0} to ${low} (monsters near in ${foe} samples)`);
        const struckAt = await untilTrue('its first blow', async () => ((await hud(a)).hp < low ? Date.now() : null), {
          timeoutMs: 20_000,
          everyMs: 150,
        });
        await shot(a, 'strikes');
        const h0 = await hud(a);
        const mats0 = await scraps(a);
        prey = row;
        const won = await slay(a, row, seenHunts);
        await sleep(800);
        await shot(a, 'slain');
        await story.pickUp();
        const mats = await untilTrue(
          'outline scraps in the bag',
          async () => {
            const n = await scraps(a);
            return n > mats0 ? n : null;
          },
          { timeoutMs: 20_000 },
        );
        const h1 = await hud(a);
        c.assert(h1.level > h0.level || h1.xp > h0.xp, `no xp: ${h0.level}/${h0.xp} to ${h1.level}/${h1.xp}`);
        const q = await untilTrue(
          'the quest to count the kill',
          async () => {
            const x = await quest(a, 'scrapers_first_look');
            return x?.ready ? x : null;
          },
          { timeoutMs: 8000 },
        );
        const points = (await a.snap()).social.pk.points;
        c.assert(points === 0, `PK points after: ${points}`);
        await c.debug.op(a.id, 'god', { on: false });
        await shot(a, 'loot-and-quest');
        return `${row.name} (${row.cls} ${row.level}) warned; ${onPage}; no damage for ${waited.toFixed(1)} s, first blow seen ${((struckAt - fight.at) / 1000).toFixed(1)} s after FIGHT; ${won}; xp ${h0.xp} to ${h1.xp}; outline_scrap ${mats0} to ${mats}; quest ready (${JSON.stringify(q.counters)}); PK points 0`;
      },
    );

    /** A playing Scraper of a level above the hero's, raised by the kit when the zone has none. */
    const higher = async (level) => {
      const rows = playing();
      const own =
        rows.find((r) => r.level > HERO_LEVEL && r.name !== prey?.name) ??
        rows.find((r) => r.name !== prey?.name) ??
        rows[0];
      c.assert(own, 'no Scraper is playing');
      const was = own.level;
      if (own.level < level) await setLevel(own, level);
      return { row: own, note: was === own.level ? '' : ` (raised from ${was} by the kit)` };
    };

    await c.step(
      '4. The hero clicks a calm one of a higher level: it fights back at once; walking away ends it',
      async ({ shot }) => {
        await quietGround(a);
        const { row, note } = await higher(HERO_LEVEL + 2);
        await c.debug.op(row.id, 'heal', {});
        const hp0 = (await hud(a)).hp;
        const { before, how } = await provoke(a, row);
        const t0 = Date.now();
        await letGo(a);
        await untilTrue('it to strike', async () => (await hud(a)).hp < hp0, { timeoutMs: 15_000, everyMs: 150 });
        const blow = (Date.now() - t0) / 1000;
        c.assert(blow < WARN_S, `its first blow came ${blow.toFixed(1)} s after the attack`);
        c.assert(
          !(await since(before, a, row.name)).some((h) => h.code === HUNT.warned),
          'a warning came to a provoker',
        );
        await shot(a, 'fights-back');
        await letGo(a);
        const from = await a.probe();
        const awayX = Math.round(from.x + 45);
        await a.moveTo(awayX, from.z);
        let way = 'walking away';
        let ended = await heard('the end', before, a, HUNT.escaped, row.name, 12_000).catch(() => null);
        if (!ended) {
          // It runs as fast as the hero: the kit puts the distance between them.
          way = 'the kit (a walk did not shake it off in 12 s)';
          const q = await a.probe();
          await place(c, a.id, q.x + 60, q.z);
          ended = await heard('the end', before, a, HUNT.escaped, row.name, 10_000);
        }
        const hp1 = (await hud(a)).hp;
        await sleep(5000);
        c.assert((await hud(a)).hp >= hp1, 'damage after the fight ended');
        await shot(a, 'got-away');
        return `${row.name} (level ${row.level}${note}) provoked by ${how}; first blow ${blow.toFixed(1)} s later, no warning; ended (ESCAPED) by ${way}; no damage after`;
      },
    );

    await c.step('5. The hero falls to one: the cost of a monster’s kill, no xp lost', async ({ shot }) => {
      await quietGround(a);
      const { row, note } = await higher(19);
      await c.debug.op(row.id, 'heal', {});
      const fallOnce = async (cause, ready) => {
        await c.debug.op(a.id, 'heal', {});
        await c.debug.op(a.id, 'setGold', { gold: 1000 });
        await a.waitFor('s.hud.gold === 1000 || s.economy.gold === 1000', 8000);
        const h0 = await hud(a);
        await ready();
        await a.waitFor('s.probe.dead', 180_000);
        await sleep(1000);
        const s = await a.snap();
        c.assert(
          s.hud.level === h0.level && s.hud.xp >= h0.xp,
          `xp lost to ${cause}: ${h0.level}/${h0.xp} to ${s.hud.level}/${s.hud.xp}`,
        );
        return Number(s.economy.gold);
      };
      let before = 0;
      let how = '';
      const left = await fallOnce('a Scraper', async () => {
        const p = await provoke(a, row);
        before = p.before;
        how = p.how;
        await letGo(a);
      });
      await heard('FELL', before, a, HUNT.fell, row.name, 10_000);
      await shot(a, 'fallen');
      const points = (await a.snap()).social.pk.points;
      c.assert(points === 0, `PK points: ${points}`);
      await a.page.locator('.mmo-death button').click({ timeout: 20_000 });
      await a.waitFor('!s.probe.dead', 20_000);
      await quietGround(a);
      const byMonster = await fallOnce('monsters', async () => {
        const q = await a.probe();
        await c.debug.op(a.id, 'spawn', {
          monster: 'bristlehog',
          rank: 2,
          level: 60,
          count: 3,
          x: Math.round(q.x) + 2,
          z: Math.round(q.z),
        });
      });
      await a.page.locator('.mmo-death button').click({ timeout: 20_000 });
      await a.waitFor('!s.probe.dead', 20_000);
      c.assert(left < 1000, `no gold satchel for a fall to a Scraper: ${left}`);
      c.assert(
        left === byMonster,
        `the cost differs: ${1000 - left} gold to a Scraper, ${1000 - byMonster} to monsters`,
      );
      return `fell to ${row.name} (level ${row.level}${note}, provoked by ${how}): ${1000 - left} of 1000 gold left on the ground, the same as to monsters (${1000 - byMonster}); no xp lost; PK points 0`;
    });

    let b;
    await c.step(
      '6. In the safe ring of the waystone nobody is hunted (a Vietnamese hero on a phone)',
      async ({ shot }) => {
        b = await c.newPlayer({
          name: 'Bich',
          locale: 'vi',
          screen: { width: 390, height: 844, dpr: 2, touch: true },
          query: '&touch=1',
        });
        await c.debug.op(b.id, 'setLevel', { level: HERO_LEVEL });
        await c.debug.op(b.id, 'zone', { zx: ZONE.zx, zz: ZONE.zz });
        await b.waitFor(`s.zone.key === '${ZONE.key}' && s.probe && s.probe.tick > 0`, 60_000);
        await b.skipCutscene(3000);
        await c.debug.op(b.id, 'teleportArea', { area: 'larkmeadow_waystone' });
        await sleep(1500);
        const seenHunts = hunts().length;
        const t0 = Date.now();
        let carried = 0;
        let near = 0;
        while (Date.now() - t0 < 60_000) {
          const events = await since(seenHunts, b);
          c.assert(events.length === 0, `hunted in the safe ring: ${JSON.stringify(events)}`);
          if (Date.now() - carried > 4000) {
            carried = Date.now();
            const lower = playing().filter((r) => r.level < HERO_LEVEL);
            for (const [i, r] of lower.entries())
              await bring(b, r, [4 + i * 2, 3], 20).then(
                () => near++,
                () => {},
              );
          }
          await sleep(500);
        }
        c.assert(near > 0, 'no lower Scraper was ever brought near');
        await shot(b, 'safe-ring');
        return `60 s with lower Scrapers carried near (${near} times) and SCRAPERS_LOOK_S=${LOOK_S}: no hunt event. Hearthmere, the safe town, is outside their zones`;
      },
    );

    await c.step(
      '7. Sister Orla’s two quests: turn in, the daily taken, done, turned in and taken again a day later',
      async ({ shot }) => {
        await c.debug.op(a.id, 'god', { on: true });
        await story.talk('orla_umber');
        await a.waitFor("s.quests.done.includes('scrapers_first_look')", 10_000);
        await shot(a, 'first-look-done');
        await story.talk('orla_umber', 'scrapers_outlines');
        await untilTrue('the daily taken', () => quest(a, 'scrapers_outlines'), { timeoutMs: 8000 });
        let kills = 0;
        while ((await scraps(a)) < 5 && kills < 6) {
          await quietGround(a);
          const row = playing().sort((x, y) => x.level - y.level)[0];
          if (!row) break;
          await c.debug.op(a.id, 'god', { on: true });
          await c.debug.op(row.id, 'heal', {});
          const { before } = await provoke(a, row);
          await slay(a, row, before);
          await sleep(800);
          await story.pickUp();
          kills++;
        }
        let have = await scraps(a);
        let helped = '';
        if (have < 5) {
          helped = ` (${5 - have} given by the kit after ${kills} kills)`;
          await c.debug.op(a.id, 'giveMaterial', { material: 'outline_scrap', count: 5 - have });
        }
        await untilTrue('the daily ready', async () => (await quest(a, 'scrapers_outlines'))?.ready, {
          timeoutMs: 10_000,
        });
        have = await scraps(a);
        await c.debug.op(a.id, 'god', { on: true });
        await story.talk('orla_umber');
        await a.waitFor("!s.quests.active.some((q) => q.key === 'scrapers_outlines')", 10_000);
        const after = await untilTrue(
          'the scraps taken',
          async () => {
            const n = await scraps(a);
            return n <= have - 5 ? n : null;
          },
          { timeoutMs: 8000 },
        ).catch(() => scraps(a));
        c.assert(after === have - 5, `the turn-in took ${have - after} scraps, not 5`);
        await sleep(1000);
        const open = (await a.snap()).quests.open;
        c.assert(!open.includes('scrapers_outlines'), 'the daily is offered again on the same day');
        await shot(a, 'daily-done');
        await c.debug.op(a.id, 'warp', { ms: 86_400_000 });
        await a.waitFor("s.quests.open.includes('scrapers_outlines')", 15_000);
        await story.talk('orla_umber', 'scrapers_outlines');
        await untilTrue('the daily taken again', () => quest(a, 'scrapers_outlines'), { timeoutMs: 8000 });
        await a.page.keyboard.press('j');
        await a.page.locator('[data-testid=panel-journal] [data-quest=scrapers_outlines]').waitFor({ timeout: 5000 });
        await shot(a, 'daily-again');
        await a.page.keyboard.press('j');
        return `first look turned in; the daily taken, ${kills} more Scrapers killed, 5 scraps${helped} handed in; not offered the same day; offered and taken again after a warp of one day`;
      },
    );

    await c.step('8. Vietnamese on a phone: the warning, and a Scraper’s name', async ({ shot }) => {
      c.assert(b, 'step 6 made no phone hero');
      await quietGround(b);
      await untilTrue('a Scraper under level 14 playing', async () => playing().some((r) => r.level < HERO_LEVEL), {
        timeoutMs: 120_000,
        everyMs: 3000,
      });
      const { row } = await awaitWarning(b, HERO_LEVEL);
      const onPage = await warning(b, row, 'vi');
      await shot(b, 'warning-vi');
      await c.debug.op(b.id, 'god', { on: true });
      await bring(b, row, [2, 1]).catch(() => {});
      await sleep(800);
      await shot(b, 'name-vi');
      const f = await frame(b, await bring(b, row, [2, 1]));
      await shot(b, 'target-vi');
      if (!WEB)
        c.gap(
          'The violet name and the faction’s label',
          'the web client is not merged: the pictures show a plain player’s plate',
        );
      return `${row.name} (${row.cls} ${row.level}) warned ${b.character.name}; ${onPage}; target frame "${f.name}" level ${f.level}`;
    });

    await c.stack.stopService(service);
  },
};
