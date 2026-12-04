// The Scrapers (mmo.md §11.9), the hostile faction played by the wanderers service, through the real UI: a level 14
// hero in Larkmeadow sees them come in, named in violet; a calm one is left alone by Attack, Tab and an area skill; a
// lower one warns (toast, chat line, sound, minimap blip), waits and hunts, and pays when it falls; a higher one that
// is clicked and attacked fights back at once; a fall to one costs what a monster's kill costs; nobody is hunted in a
// safe area; Sister Orla's two quests; the warning and a name in Vietnamese on a phone and a desktop; and the setting
// that hides their taunts.
//
// The page is what a player sees. What happened in the sim is also read from the service's log (`scraper: hunt`, one
// line per `Hunt` event; `scraper: said`), and the characters from the database. The kit carries heroes and
// Scrapers about, since waiting for them to meet takes minutes.
import { randomBytes } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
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
/** `scrapers::hunt_code`. */
const HUNT = { warned: 0, fight: 1, escaped: 2, slain: 3, fell: 4, provoked: 5 };
const WARN_S = 7;

const json = (path) => JSON.parse(readFileSync(join(ROOT, path), 'utf8'));
const materialKeys = () => {
  const src = readFileSync(join(ROOT, 'packages/contract/src/gen/content-ids.ts'), 'utf8');
  const list = /export const MATERIAL_KEYS = \[([^\]]*)\]/.exec(src)?.[1] ?? '';
  return [...list.matchAll(/'([^']+)'/g)].map((m) => m[1]);
};

/** A string of the web client's locale file. */
const uiText = (lang, key) => {
  const src = readFileSync(join(ROOT, `apps/web/src/shared/i18n/locales/${lang}.ts`), 'utf8');
  const m = new RegExp(`'${key.replaceAll('.', '\\.')}':\\s*'((?:[^'\\\\]|\\\\.)*)'`).exec(src);
  if (!m) throw new Error(`no ${key} in ${lang}.ts`);
  return m[1].replaceAll("\\'", "'");
};
const contentText = (lang, key) => json(`content/text/${lang}.json`)[key];
const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
/** `--scraper-pale` and `--scraper` (mmo.css): a calm Scraper's name, and one's that fights the hero. */
const VIOLET = { calm: 'rgb(143, 118, 189)', fight: 'rgb(95, 44, 158)' };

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
    let b;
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

    /** The name plate of the avatar `name` as the page draws it, or null. */
    const plateOf = (p, name) =>
      p.page.evaluate((n) => {
        const w = globalThis;
        const seenByEye = (e) => e.checkVisibility({ visibilityProperty: true, opacityProperty: true });
        // The plates are pooled, one a wire slot: a hidden one of an earlier slot may keep the name.
        const named = [...w.document.querySelectorAll('.np.pc')].filter(
          (e) => e.querySelector(':scope > span:not(.mini)')?.textContent === n,
        );
        const el = named.find(seenByEye) ?? named[0];
        if (!el) return null;
        const r = el.getBoundingClientRect();
        const tag = el.querySelector('.np-faction');
        const mark = el.querySelector('.np-hunt');
        const shown = (e) => !!e && w.getComputedStyle(e).display !== 'none';
        return {
          cls: el.className,
          title: el.title,
          color: w.getComputedStyle(el).color,
          visible: el.checkVisibility({ visibilityProperty: true, opacityProperty: true }) && r.width > 0,
          tag: shown(tag) ? tag.textContent : '',
          mark: shown(mark),
        };
      }, name);

    /** Waits for the plate of Scraper `row` in its `look` (`calm` or `fight`): violet, the faction's tag, the mark. */
    const plate = async (p, row, look) => {
      const faction = contentText(p.locale, 'tag.scraper.name');
      const fight = look === 'fight';
      let last = null;
      let carried = Date.now();
      return untilTrue(
        `the ${look} plate of ${row.name}`,
        async () => {
          last = await plateOf(p, row.name);
          if (!last?.visible) {
            // Off the screen (a ranged class holds off): carried beside the hero.
            if (Date.now() - carried > 1500) {
              carried = Date.now();
              await bring(p, row).catch(() => {});
            }
            return null;
          }
          const classes = last.cls.split(' ');
          const ok =
            classes.includes('scraper') &&
            classes.includes('scraper-fight') === fight &&
            last.mark === fight &&
            last.tag === faction &&
            last.color === VIOLET[look];
          return ok ? last : null;
        },
        { timeoutMs: 8000, everyMs: 200 },
      ).catch((e) => {
        throw new Error(`${e.message}; the plate is ${JSON.stringify(last)}`);
      });
    };

    /** The Scrapers' blips on the minimap that are really visible, as offsets from the middle of `#map-ring`. */
    const blips = (p) =>
      p.page.evaluate(() => {
        const w = globalThis;
        const ring = w.document.querySelector('#map-ring');
        if (!ring) return { width: 0, list: [] };
        const r = ring.getBoundingClientRect();
        const list = [...w.document.querySelectorAll('[data-testid="scraper-blip"]')]
          .filter((b) => b.checkVisibility({ visibilityProperty: true, opacityProperty: true }))
          .map((b) => {
            const at = b.getBoundingClientRect();
            const dot = w.getComputedStyle(b, '::before');
            return {
              x: at.left - (r.left + r.width / 2),
              y: at.top - (r.top + r.height / 2),
              dot: `${dot.width} ${dot.backgroundColor}`,
              inRing: ring.contains(b),
            };
          });
        return { width: r.width, list };
      });

    /**
     * Waits for a visible blip inside the disc where the hunter `row` is: turned with the camera, at the minimap's
     * scale, and on the same side of the hero as the figure on the screen.
     */
    const blipOn = async (p, row) => {
      let last = null;
      return untilTrue(
        `a minimap blip where ${row.name} is`,
        async () => {
          const [map, q] = [await blips(p), await p.probe()];
          const m = q.mobs.find((x) => x.kind === 'player' && x.name === row.name);
          const own = q.mobs.find((x) => x.slot === q.ownId);
          if (!m) return null;
          // The renderer's scale (`setMapRect`): metres of world per CSS pixel of the disc.
          const metres = 0.62 * Math.max(1, 150 / map.width);
          const dx = m.x - q.x;
          const dz = m.z - q.z;
          const want = {
            x: (dx * Math.cos(q.yaw) - dz * Math.sin(q.yaw)) / metres,
            y: (dx * Math.sin(q.yaw) + dz * Math.cos(q.yaw)) / metres,
          };
          const radius = map.width / 2 - 3;
          const b = map.list.find((x) => Math.hypot(x.x - want.x, x.y - want.y) < 5);
          last = { want, radius, map, metresAway: Math.hypot(dx, dz) };
          if (!b || !b.inRing || Math.hypot(b.x, b.y) > radius || !b.dot.startsWith('7px')) return null;
          if (own?.sx > 0 && m.sx > 0 && Math.abs(b.x) > 8 && Math.sign(m.sx - own.sx) !== Math.sign(b.x)) return null;
          return `blip at ${b.x.toFixed(0)},${b.y.toFixed(0)} px of a disc of radius ${radius.toFixed(0)} (the hunter ${last.metresAway.toFixed(0)} m away)`;
        },
        { timeoutMs: 6000, everyMs: 150 },
      ).catch((e) => {
        throw new Error(`${e.message}; ${JSON.stringify(last)}`);
      });
    };

    const noBlips = (p) =>
      untilTrue(`no Scraper blip on ${p.name}'s minimap`, async () => (await blips(p)).list.length === 0, {
        timeoutMs: 5000,
        everyMs: 200,
      });

    /** `p` attacks the calm Scraper `row` as a player does: a left click picks it, key 1 names it. */
    const provoke = async (p, row) => {
      const before = hunts().length;
      // A calm one walks about: a click where it just stood can miss, so it is tried three times.
      for (let tries = 1; ; tries++) {
        await bring(p, row);
        await sleep(600);
        const at = await seen(p, row);
        c.assert((at && at.sx > 0) || tries < 3, `${row.name} is not on the screen`);
        if (!at || !(at.sx > 0)) continue;
        await p.page.mouse.click(at.sx, at.sy);
        const picked = await untilTrue(
          `the click to pick ${row.name}`,
          async () => (await p.probe()).target === at.slot,
          { timeoutMs: 1500, everyMs: 100 },
        ).catch((e) => {
          if (tries >= 3) throw e;
          return false;
        });
        if (picked) break;
      }
      await sleep(1000);
      const byClick = (await since(before, p, row.name)).some((h) => h.code === HUNT.provoked);
      if (!byClick) {
        // One just back from a fall is protected for 5 s, and Attack does nothing to it: pressed again, as a player does.
        await untilTrue(
          `${row.name} provoked`,
          async () => {
            if ((await since(before, p, row.name)).some((h) => h.code === HUNT.provoked)) return true;
            const m = await seen(p, row);
            if (m && (await p.probe()).target !== m.slot) await p.target(m.slot, false);
            await p.page.keyboard.press('1');
            return false;
          },
          { timeoutMs: 12_000, everyMs: 700 },
        );
      }
      return { before, how: byClick ? 'a left click on it' : 'a left click (picks it, nothing yet) and key 1' };
    };

    /**
     * The hero stops attacking: no target on the server, as the touch target frame's ✕ sends it. A Scraper once named
     * is swung at again and again, as a monster is.
     */
    const letGo = (p) => p.send({ kind: 'target', entity: 0xffff, generation: 0, pursue: false });

    /** The hero kills Scraper `row`, engaged already, by its keys, with the kit's god mode on. */
    const slay = async (p, row, before) => {
      await c.debug.op(p.id, 'god', { on: true });
      let presses = 0;
      let lastHp = 1;
      const t0 = Date.now();
      for (;;) {
        const events = await since(before, p, row.name);
        if (events.some((h) => h.code === HUNT.slain)) break;
        const over = events.find((h) => h.code === HUNT.escaped || h.code === HUNT.fell);
        c.assert(!over, `the fight with ${row.name} ended with code ${over?.code}`);
        c.assert(Date.now() - t0 < 120_000, `${row.name} not down in 120 s (life ${lastHp}, ${presses} presses)`);
        const m = await seen(p, row);
        const q = await p.probe();
        if (!m || dist(m, q) > 2.2) {
          // It runs when nearly dead, one time in three.
          if (m) await place(c, p.id, m.x + 1, m.z);
          await sleep(250);
          continue;
        }
        if (q.target !== m.slot) await p.target(m.slot, false);
        await p.page.keyboard.press(presses % 4 === 3 ? '2' : '1');
        presses++;
        await sleep(450);
        const t = (await hud(p)).target;
        if (t?.name === row.name) lastHp = t.hp;
      }
      return `${row.name} down after ${((Date.now() - t0) / 1000).toFixed(0)} s of key presses (${presses})`;
    };

    const material = async (p, key) => {
      const i = materialKeys().indexOf(key);
      c.assert(i >= 0, `no material ${key}`);
      return stores(p, (s, k) => s.economy.counts.value.materials[k] ?? 0, i);
    };
    const scraps = (p) => material(p, 'outline_scrap');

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

    /** The warning the client shows for a hunt by `row`: the toast, a private system line, the sound. */
    const warning = async (p, row) => {
      const lang = p.locale;
      const title = uiText(lang, 'scraper.warn.title');
      const body = uiText(lang, 'scraper.warn.body')
        .replace('{name}', row.name)
        .replace('{faction}', contentText(lang, 'tag.scraper.name'))
        .replace('{class}', contentText(lang, `class.${row.cls}.name`));
      // The level is the figure's: it may have gained one since the last save.
      const pattern = escaped(body).replace(escaped('{level}'), '(\\d+)');
      let last = null;
      const shown = await untilTrue(
        'the warning line and toast',
        async () => {
          const lines = await stores(p, (s) => s.social.chat.value.filter((l) => l.channel === 8).map((l) => l.text));
          const toasts = await p.page.evaluate(() => globalThis.__toasts);
          const line = lines.find((l) => l.startsWith(title) && new RegExp(pattern).test(l));
          const toast = toasts.find((t) => t.includes(title) && new RegExp(pattern).test(t));
          last = { lines: lines.slice(-3), toasts: toasts.slice(-3) };
          return line && toast ? { line, toast } : null;
        },
        { timeoutMs: 4000, everyMs: 100 },
      ).catch((e) => {
        throw new Error(`${e.message}; wanted "${title}" "${body}", saw ${JSON.stringify(last)}`);
      });
      const level = Number(new RegExp(pattern).exec(shown.line)[1]);
      c.assert(level >= row.level && level <= row.level + 2, `the warning says level ${level} of ${row.level}`);
      const sound = (await p.dbg((d) => d.audio())).counts['pk:vendetta'] ?? 0;
      c.assert(sound > 0, 'no warning sound');
      return `chat line and toast "${shown.line}"; the warning sound ×${sound}`;
    };

    /** Starts to listen for a warning to `p`: its toasts and sounds from now on, and the hunts heard until now. */
    const listen = async (p) => {
      await watchToasts(p);
      await p.dbg((d) => d.audio(true));
      return hunts().length;
    };

    /**
     * Waits until a Scraper of a lower level than `p` warns it, carrying those near so they are in view when they look.
     * `before`: what `listen` gave, when `p` could be warned before this call. A screenshot is the caller's.
     */
    const awaitWarning = async (p, level, before = null, timeoutMs = 240_000) => {
      before ??= await listen(p);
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
              const at = await p.probe();
              // Not waited for: the warning's toast is up for 6 s only, and is looked for at once.
              if (!m || dist(m, at) > 25) await place(c, r.id, at.x + 6 + i * 2, at.z + 4);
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

    /** Aria, the level 14 hero of most steps, in Larkmeadow. */
    const aria = async () => {
      a = await c.newPlayer({ name: 'Aria' });
      await c.debug.op(a.id, 'setLevel', { level: HERO_LEVEL });
      await c.debug.op(a.id, 'setQuest', { quest: 'm3_01_field_term', state: 'done' });
      await c.debug.op(a.id, 'zone', { zx: ZONE.zx, zz: ZONE.zz });
      await a.waitFor(`s.zone.key === '${ZONE.key}' && s.probe && s.probe.tick > 0`, 60_000);
      await a.skipCutscene(3000);
      await c.debug.op(a.id, 'god', { on: true });
      story = new Story(c, a, ['scrapers_first_look', 'scrapers_outlines']);
    };

    /** Bich, the Vietnamese hero on a phone, in the waystone's safe ring. */
    const bich = async () => {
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
    };

    /**
     * What an earlier step leaves, for a step run alone (`E2E_ONLY='^8'`): the service, the hero, Scrapers playing. In a
     * whole run it does nothing. Step 7 is the one that needs its first half and step 3 too: `E2E_ONLY='^(7|3)'`.
     */
    const ready = async ({ hero = true, hunting = true } = {}) => {
      if (!service) await start(hunting ? 'scrapers-hunting' : 'scrapers-calm', hunting ? LOOK_S : NO_LOOK_S);
      if (hero && !a) await aria();
      if (!hero) return;
      await untilTrue('a Scraper playing', async () => playing().length > 0, { timeoutMs: 240_000, everyMs: 2000 });
    };

    await c.step('1. A level 14 hero in Larkmeadow, the service on: Scrapers come in', async ({ shot }) => {
      await start('scrapers-calm', NO_LOOK_S);
      await aria();
      const rows = await untilTrue(
        'four Scrapers, one of them under level 14',
        async () => {
          const r = playing();
          return r.length >= 4 && r.some((x) => x.level < HERO_LEVEL) ? r : null;
        },
        { timeoutMs: 240_000, everyMs: 3000 },
      );
      c.assert(
        rows.every((r) => r.scraper && r.wanderer && r.level >= 4 && r.level <= 19),
        `a Scraper outside the contract: ${JSON.stringify(rows)}`,
      );
      const migrated = sql(c, "SELECT conname FROM pg_constraint WHERE conname = 'characters_scraper_wanderer'");
      c.assert(migrated.length === 1, 'the constraint of the scraper migration is missing');
      const others = Number(sql(c, 'SELECT count(*) FROM characters WHERE wanderer AND NOT scraper')[0]);
      c.assert(others === 0, `${others} plain wanderers with their switch off`);
      await quietGround(a);
      await bring(a, rows[0]);
      const calm = await plate(a, rows[0], 'calm');
      await noBlips(a);
      await shot(a, 'scraper-calm');
      return `calm plate of ${rows[0].name}: violet, tag "${calm.tag}", "${calm.title}"; no blip; ${rows.map((r) => `${r.name} ${r.cls} ${r.level}`).join(', ')}; characters.scraper is set (and its constraint); no plain wanderer`;
    });

    await c.step('7 (first half). Sister Orla: the first quest is taken and her lesson heard', async ({ shot }) => {
      await ready({ hunting: false });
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
        await ready({ hunting: false });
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
        await plate(a, row, 'calm');
        await noBlips(a);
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
        // The server's own cast of it, as the page hears it (the swings between give Grit back at once).
        const cast = async () => (await a.dbg((d) => d.audio())).counts['skill:cleave'] ?? 0;
        await a.dbg((d) => d.audio(true));
        // Full life now: what it lost to monsters while it waited is gone. Any monster but the dummy beside it is noted.
        await c.debug.op(row.id, 'heal', {});
        const others = new Set();
        const watch = async () => {
          const q = await a.probe();
          const m = q.mobs.find((x) => x.kind === 'player' && x.name === row.name);
          for (const x of q.mobs)
            if (m && x.kind === 'monster' && !x.dead && x.key !== 'bad_dummy' && dist(x, m) < 8) others.add(x.key);
        };
        let cleaves = 0;
        const grits = [];
        for (let k = 0; k < 40 && cleaves < 3; k++) {
          const d = (await a.probe()).mobs.find((m) => m.slot === dummy.slot && m.gen === dummy.gen);
          if (!d) break;
          await place(c, row.id, d.x, d.z + 1);
          await a.target(d.slot, false);
          const grit = (await hud(a)).mana;
          grits.push(grit);
          if (grit >= 30) await c.debug.op(a.id, 'clearCooldowns', {});
          await a.page.keyboard.press(grit >= 30 ? '2' : '1');
          await sleep(700);
          cleaves = await cast();
          await watch();
          await unpicked('a skill');
        }
        c.assert(cleaves > 0, `Cleave was never cast; Grit read before each press: ${grits.join(' ')}`);
        await shot(a, 'cleave-beside');
        const f = await frame(a, (await seen(a, row)) ?? (await bring(a, row)));
        c.assert(
          // The wire's life is a byte, so a full one may read 254/255; a Cleave takes far more than that.
          f.hp >= 0.99,
          `the calm ${row.name} was hurt: life ${f.hp}; other monsters seen within 8 m of it: ${[...others].join(', ') || 'none'}`,
        );
        c.assert((await since(seenHunts, a)).length === 0, `it woke: ${JSON.stringify(await since(seenHunts, a))}`);
        await shot(a, 'calm-unhurt');
        return `30 s beside ${row.name} (level ${row.level}): life ${hp0} kept, no hunt event; key 1 ×4 and Tab ×3 never targeted it; ${cleaves} Cleaves beside it; its life is still full`;
      },
    );

    await c.step(
      '3. A weaker one hunts: warning first, 7 s without a blow, then it strikes; the hero wins',
      async ({ shot }) => {
        await start('scrapers-hunting', LOOK_S);
        if (!a) await aria();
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
        const onPage = await warning(a, row);
        const mapped = await blipOn(a, row);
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
        await plate(a, row, 'fight');
        await blipOn(a, row);
        await c.debug.op(a.id, 'god', { on: true });
        // Tab picks the one that hunts the hero.
        await a.page.keyboard.press('Tab');
        await untilTrue('Tab to pick the hunter', async () => (await a.probe()).target === (await seen(a, row))?.slot, {
          timeoutMs: 3000,
          everyMs: 100,
        });
        await shot(a, 'strikes');
        const h0 = await hud(a);
        const mats0 = await scraps(a);
        prey = row;
        const won = await slay(a, row, seenHunts);
        await sleep(800);
        await noBlips(a);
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
        return `${row.name} (${row.cls} ${row.level}) warned; ${onPage}; ${mapped}; its plate turned strong with the mark; Tab picked it; no damage for ${waited.toFixed(1)} s, first blow seen ${((struckAt - fight.at) / 1000).toFixed(1)} s after FIGHT; ${won}; xp ${h0.xp} to ${h1.xp}; outline_scrap ${mats0} to ${mats}; quest ready (${JSON.stringify(q.counters)}); PK points 0`;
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
        await ready();
        await quietGround(a);
        const { row, note } = await higher(HERO_LEVEL + 2);
        await c.debug.op(row.id, 'heal', {});
        await bring(a, row);
        await plate(a, row, 'calm');
        await noBlips(a);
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
        await plate(a, row, 'fight');
        await blipOn(a, row);
        await shot(a, 'fights-back');
        const from = await a.probe();
        // God from here: a walk into a pack of monsters must not end the hunt by a fall.
        await c.debug.op(a.id, 'god', { on: true });
        // It runs as fast as the hero: only running off (`retreat_range`) ends it, and that must be enough.
        // Round what stands in the way; an end by a wall (the walk times out) is told by the missing event.
        const run = a.walkTo(Math.round(from.x + 50), Math.round(from.z), { timeoutMs: 30_000 }).catch(() => null);
        await heard('the end', before, a, HUNT.escaped, row.name, 35_000);
        await run;
        await noBlips(a);
        // Calm again: beside the hero, on quiet ground, it does nothing.
        await quietGround(a);
        await bring(a, row);
        await plate(a, row, 'calm');
        const hp1 = (await hud(a)).hp;
        let low = hp1;
        for (let k = 0; k < 16; k++) {
          await sleep(500);
          if (!monstersNear(await a.probe(), 8)) low = Math.min(low, (await hud(a)).hp);
        }
        c.assert(low >= hp1, `damage from a calm one after the fight: ${hp1} to ${low}`);
        await shot(a, 'got-away');
        return `${row.name} (level ${row.level}${note}) provoked by ${how}; first blow ${blow.toFixed(1)} s later, no warning; ended (ESCAPED) by running away; beside it again its plate is calm and 8 s pass with no damage`;
      },
    );

    await c.step('5. The hero falls to one: the cost of a monster’s kill, no xp lost', async ({ shot }) => {
      await ready();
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

    await c.step(
      '6. In the safe ring of the waystone nobody is hunted (a Vietnamese hero on a phone)',
      async ({ shot }) => {
        await ready({ hero: false });
        await bich();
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
        await noBlips(b);
        await shot(b, 'safe-ring');
        return `60 s with lower Scrapers carried near (${near} times) and SCRAPERS_LOOK_S=${LOOK_S}: no hunt event`;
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
        // The engine takes the five scraps as the objective completes: the quest's readiness is what to watch.
        const ready = async () => (await quest(a, 'scrapers_outlines'))?.ready === true;
        let kills = 0;
        while (!(await ready()) && kills < 5) {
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
        let how = `ready after ${kills} more kills, by their drops`;
        if (!(await ready())) {
          const have = await scraps(a);
          await c.debug.op(a.id, 'giveMaterial', { material: 'outline_scrap', count: 5 - have });
          await untilTrue('the daily ready', ready, { timeoutMs: 10_000 });
          await untilTrue('the five scraps taken', async () => (await scraps(a)) === 0, { timeoutMs: 8000 });
          how = `${have} scraps after ${kills} more kills, the other ${5 - have} given by the kit: ready, and all five taken at once`;
        }
        const left = await scraps(a);
        const ink = await material(a, 'inkstone');
        await c.debug.op(a.id, 'god', { on: true });
        await story.talk('orla_umber');
        await a.waitFor("!s.quests.active.some((q) => q.key === 'scrapers_outlines')", 10_000);
        await untilTrue('two inkstones', async () => (await material(a, 'inkstone')) === ink + 2, { timeoutMs: 8000 });
        c.assert((await scraps(a)) === left, 'the turn-in took scraps again');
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
        return `first look turned in; the daily taken, ${how}; turned in for 2 inkstones; not offered the same day; offered and taken again after a warp of one day`;
      },
    );

    /** Closes the first-steps card, which lies over the figures near the hero. */
    const closeFirstSteps = async (p) => {
      const ok = p.page.locator('button', { hasText: /^(Got it|Đã hiểu)$/ }).first();
      if (!(await ok.isVisible())) return;
      if (p.screen?.touch) await ok.tap();
      else await ok.click();
    };

    /** A hunt of the Vietnamese hero `p`, with its pictures: the warning, then the hunter's name close by. */
    const huntedInVietnamese = async (p, shot, label) => {
      await closeFirstSteps(p);
      // The lower ones far off, so nobody warns it while quiet ground is looked for: the picture needs a fresh toast.
      const here = await p.probe();
      for (const r of playing().filter((x) => x.level < HERO_LEVEL)) await place(c, r.id, here.x - 260, here.z - 120);
      // In the safe ring still: nobody can have warned it yet.
      const from = await listen(p);
      await quietGround(p);
      await untilTrue('a Scraper under level 14 playing', async () => playing().some((r) => r.level < HERO_LEVEL), {
        timeoutMs: 120_000,
        everyMs: 3000,
      });
      const { before, row } = await awaitWarning(p, HERO_LEVEL, from);
      const onPage = await warning(p, row);
      await shot(p, `warning-${label}`);
      const up = await p.page
        .locator('#toast.show')
        .filter({ hasText: uiText('vi', 'scraper.warn.title') })
        .count();
      c.assert(up === 1, 'the warning toast is not up in the picture');
      const mapped = await blipOn(p, row);
      await heard('FIGHT', before, p, HUNT.fight, row.name, 15_000);
      await c.debug.op(p.id, 'god', { on: true });
      // Up the screen of the hero: clear of the HUD along the foot.
      await bring(p, row, [1, -3]);
      const strong = await plate(p, row, 'fight');
      await shot(p, `name-${label}`);
      return {
        before,
        row,
        detail: `${row.name} (${row.cls}) warned ${p.character.name}; ${onPage}; ${mapped}; plate "${strong.tag}", "${strong.title}"`,
      };
    };

    await c.step('8. Vietnamese on a phone: the warning, the blip and a Scraper’s name', async ({ shot }) => {
      await ready({ hero: false });
      if (!b) await bich();
      return (await huntedInVietnamese(b, shot, 'vi-phone')).detail;
    });

    await c.step(
      '9. Vietnamese on a desktop with the taunts hidden: their lines go, the warning stays',
      async ({ shot }) => {
        await ready({ hero: false });
        const d = await c.newPlayer({ name: 'Cuc', locale: 'vi' });
        await c.debug.op(d.id, 'setLevel', { level: HERO_LEVEL });
        await c.debug.op(d.id, 'zone', { zx: ZONE.zx, zz: ZONE.zz });
        await d.waitFor(`s.zone.key === '${ZONE.key}' && s.probe && s.probe.tick > 0`, 60_000);
        await d.skipCutscene(3000);
        await c.debug.op(d.id, 'teleportArea', { area: 'larkmeadow_waystone' });
        await sleep(1500);
        const setTaunts = async (hidden) => {
          await d.openPanel('settings');
          const chip = d.page.locator(`[data-testid=scraper-taunts-${hidden ? 'on' : 'off'}]`);
          await chip.click({ timeout: 8000 });
          await chip.scrollIntoViewIfNeeded();
          if (hidden) await shot(d, 'setting-vi');
          await d.openPanel(false);
        };
        await setTaunts(true);
        /** The lines Scrapers said, by the service's log, after its first `from`. */
        const said = (from = 0) =>
          lines()
            .map((l) => /scraper: said scraper=(.+?) kind=(\w+) line="(.*)"/.exec(l))
            .filter(Boolean)
            .slice(from)
            .map((m) => ({ name: m[1], kind: m[2], line: m[3] }));
        const saidBefore = said().length;
        /** Of the Scrapers' lines said since, those the page shows, in the chat or anywhere (a bubble). */
        const shownOf = async (list) => {
          const chat = await stores(d, (s) => s.social.chat.value.filter((l) => l.channel === 0).map((l) => l.name));
          const text = await d.page.evaluate(() => globalThis.document.body.innerText);
          const names = new Set(list.map((x) => x.name));
          return [...chat.filter((n) => names.has(n)), ...list.filter((x) => text.includes(x.line)).map((x) => x.line)];
        };
        const hunted = await huntedInVietnamese(d, shot, 'vi-desktop');
        const t0 = Date.now();
        while (Date.now() - t0 < 20_000) {
          const seenNow = await shownOf(said(saidBefore));
          c.assert(seenNow.length === 0, `a hidden taunt is on the page: ${seenNow.join(' | ')}`);
          await bring(d, hunted.row, [3, 1]).catch(() => {});
          await sleep(700);
        }
        const hidden = said(saidBefore).filter((x) => x.name === hunted.row.name);
        c.assert(hidden.length > 0, `${hunted.row.name} said nothing, so nothing was hidden`);
        await shot(d, 'taunts-hidden');
        await setTaunts(false);
        const from = said().length;
        const back = await untilTrue(
          'a Scraper line on the page again',
          async () => {
            for (const [i, r] of playing().entries()) {
              const m = await seen(d, r);
              if (!m || dist(m, await d.probe()) > 8) await bring(d, r, [3 + i, 2]).catch(() => {});
            }
            const names = new Set(said(from).map((x) => x.name));
            return stores(
              d,
              (s, list) => s.social.chat.value.find((l) => l.channel === 0 && list.includes(l.name))?.text ?? null,
              [...names],
            );
          },
          { timeoutMs: 120_000, everyMs: 3000 },
        );
        await shot(d, 'taunts-shown');
        return `${hunted.detail}; with the setting on, ${hidden.length} line(s) of the hunter in the log ("${hidden[0].line}") and none on the page, the warning shown; off again, "${back}" is in the chat`;
      },
    );

    await c.step(
      '10. Hearthmere: a level 6 hero is hunted in the country, and left alone in the town',
      async ({ shot }) => {
        await ready({ hero: false });
        const level = 6;
        const e = await c.newPlayer({ name: 'Dao' });
        await c.debug.op(e.id, 'setLevel', { level });
        await e.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 60_000);
        await e.skipCutscene(3000);
        await closeFirstSteps(e);
        const here = () => playing().filter((r) => r.level >= 4 && r.level < level);
        await untilTrue('a Scraper under level 6 playing', async () => here().length > 0, {
          timeoutMs: 240_000,
          everyMs: 3000,
        });
        const from = await listen(e);
        await c.debug.op(e.id, 'teleportArea', { area: 'hearthmere_square' });
        await sleep(1500);
        const town = await e.probe();
        for (let i = 0; i < 6; i++) {
          for (const r of here()) await place(c, r.id, town.x + 4, town.z + 3).catch(() => {});
          await sleep(4000);
        }
        const inTown = await since(from, e);
        c.assert(inTown.length === 0, `hunted in the town: ${JSON.stringify(inTown)}`);
        await c.debug.op(e.id, 'teleportArea', { area: 'commons' });
        await sleep(1500);
        const { before, row } = await awaitWarning(e, level, from);
        const onPage = await warning(e, row);
        await shot(e, 'warning-hearthmere');
        await heard('FIGHT', before, e, HUNT.fight, row.name, 15_000);
        return `24 s in the square with a lower Scraper beside the hero: no hunt; on the commons ${row.name} (level ${row.level}) warned and fought the level ${level} hero; ${onPage}`;
      },
    );

    await c.stack.stopService(service);
  },
};
