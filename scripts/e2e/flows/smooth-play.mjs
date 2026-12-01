// Smooth play on Windows (issue 168): each browser in SMOOTH_CHANNELS (default `chrome,msedge`) starts headed on the
// real GPU with a new profile (a cold shader cache), then again on the same profile (warm). Each visit times the
// loading screen, the sign-in card shown and usable, the keys typed in it (Event Timing, key to paint), the realm card
// right after the sign-in (the click to the next card drawn), then plays SMOOTH_MIN minutes (default 5) as a level 30
// Tamer: the town and the field in turn (two zone changes a round), new monster types in every fight, the companion
// summoned. An init script counts the page's frames over 50 and 100 ms (on any build); a build with the hitch log
// (`__debug.hitches`, debug kit) also names each hitch. Visit 1 creates a username account and the hero through the
// real cards, visit 2 signs in with it. Results to `smooth.json`, shots of each step.
//   SMOOTH_CHANNELS=chrome,msedge  SMOOTH_MIN=5  SMOOTH_VISITS=cold,warm  SMOOTH_LABEL=<name in the report>
//   SMOOTH_ARGS=<more browser switches>, e.g. `--use-angle=gl`: ANGLE's OpenGL back end, a page without D3D11's costly
//   first draws (the path Macs and phones take), on this machine
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { Player } from '../lib/browser.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';

const require = createRequire(join(ROOT, 'apps/web/package.json'));
const PASSWORD = 'pencil-and-ink-42';

/* global document, window, requestAnimationFrame, MutationObserver */
/** In the page before its scripts: milestones, key and click latency, frames over 50 and 100 ms. */
function probeInit() {
  const w = /** @type {any} */ (window);
  // `paused`: a zone change is under way (the flow sets it); its frames are counted apart (`changeOver50`).
  const sp = (w.__sp = {
    at: {},
    keys: [],
    clicks: [],
    frames: 0,
    over50: 0,
    over100: 0,
    worst: 0,
    gaps: [],
    paused: false,
    changeOver50: 0,
    changeWorst: 0,
  });
  const mark = (k) => {
    if (sp.at[k] === undefined) sp.at[k] = Math.round(performance.now());
  };
  try {
    new PerformanceObserver((l) => {
      for (const e of l.getEntries()) {
        const row = [Math.round(e.startTime), Math.round(e.duration)];
        if (e.name === 'keydown') sp.keys.push(row);
        else if (e.name === 'click' || e.name === 'pointerup') sp.clicks.push([...row, e.name]);
      }
    }).observe({ type: 'event', buffered: true, durationThreshold: 16 });
  } catch {
    // No Event Timing.
  }
  const check = () => {
    const d = document;
    if (d.querySelector('#boot')) mark('loaderUp');
    else if (sp.at.loaderUp !== undefined) mark('loaderGone');
    const card = d.querySelector('[data-testid=auth-card]');
    if (card) {
      mark('card');
      const input = card.querySelector('input:not([disabled])');
      if (input && !d.querySelector('#boot')) {
        const r = input.getBoundingClientRect();
        const top = d.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
        if (r.width > 0 && (top === input || input.contains(top) || top?.closest?.('label') === input.closest('label')))
          mark('cardUsable');
      }
    }
    if (d.querySelector('.mmo-realm-card:not([disabled])')) mark('realm');
    if (d.querySelector('.title-card.create, .hero-play')) mark('heroes');
  };
  new MutationObserver(check).observe(document, { subtree: true, childList: true, attributes: true });
  let last = 0;
  const raf = (now) => {
    requestAnimationFrame(raf);
    check();
    if (document.hidden) {
      last = 0;
      return;
    }
    if (last && sp.paused) {
      const ms = now - last;
      if (ms > 50) sp.changeOver50++;
      if (ms > sp.changeWorst) sp.changeWorst = ms;
    } else if (last) {
      const ms = now - last;
      sp.frames++;
      if (ms > sp.worst) sp.worst = ms;
      if (ms > 50) {
        sp.over50++;
        if (ms > 100) sp.over100++;
        if (sp.gaps.length < 2000) sp.gaps.push([Math.round(now), Math.round(ms)]);
      }
    }
    last = now;
  };
  requestAnimationFrame(raf);
}

const s2 = (ms) => (ms === undefined ? '–' : (ms / 1000).toFixed(2));
const pct = (xs, p) => {
  if (!xs.length) return 0;
  const s = [...xs].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.floor((p / 100) * s.length))];
};
const median = (xs) => (xs.length ? [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)] : 0);
const keyStats = (rows) => {
  const d = rows.map((r) => r[1]);
  return {
    over16: d.length,
    p50: pct(d, 50),
    p95: pct(d, 95),
    worst: Math.max(0, ...d),
    over200: d.filter((x) => x > 200).length,
  };
};

/**
 * The round: three zones and what each one's spots stock (`ZONE_MONSTERS` in the generated content), so the monsters
 * are those a player meets there. Larkmeadow's world boss, the Inkwell, comes in the first round.
 */
const ROUTE = [
  { zx: 0, zz: 0, area: 'hearthmere_market', fight: ['inkblot', 'wisp', 'puffcap'], ms: 8000 },
  { zx: 0, zz: -1, area: 'spill_basin', fight: ['bristlehog', 'cragling', 'shellsnap'], boss: 'inkwell', ms: 12_000 },
  { zx: 1, zz: -1, area: 'kite_gilt_field', fight: ['scrawlhorn', 'inkblot', 'wisp'], ms: 10_000 },
];

export default {
  title: 'Smooth play on Windows (issue 168): cold and warm loads, the sign-in, the realm card, then minutes of play.',
  web: 'build',
  async run(c) {
    const { chromium } = require('@playwright/test');
    const channels = (process.env.SMOOTH_CHANNELS ?? 'chrome,msedge').split(',').filter(Boolean);
    const visits = (process.env.SMOOTH_VISITS ?? 'cold,warm').split(',').filter(Boolean);
    const minutes = Number(process.env.SMOOTH_MIN ?? 5);
    const results = { label: process.env.SMOOTH_LABEL ?? '', minutes, runs: [] };

    for (const channel of channels) {
      const dir = mkdtempSync(join(tmpdir(), 'smooth-play-'));
      const user = `smooth${channel.slice(0, 3)}${c.suffix}`.slice(0, 20);
      const hero = `Tam${channel.slice(0, 3)}${c.suffix}`.slice(0, 16);
      let characterId = '';
      try {
        for (const [v, visit] of visits.entries()) {
          const context = await chromium.launchPersistentContext(dir, {
            channel,
            headless: false,
            viewport: { width: 1600, height: 900 },
            args: [
              '--enable-gpu',
              '--ignore-gpu-blocklist',
              '--disable-background-timer-throttling',
              ...(process.env.SMOOTH_ARGS ?? '').split(/\s+/).filter(Boolean),
            ],
          });
          const page = context.pages()[0] ?? (await context.newPage());
          const p = new Player({
            browser: null,
            stack: c.stack,
            account: { storage: () => ({}) },
            character: { id: '', name: hero },
            report: c.report,
            name: `${channel}-${visit}`,
            locale: 'en',
          });
          p.context = context;
          p.page = page;
          const hitchLines = [];
          page.on('console', (m) => {
            const text = m.text();
            if (text.startsWith('[hitch]')) hitchLines.push(text);
            else if (m.type() === 'error') p.consoleErrors.push(text.slice(0, 300));
          });
          page.on('pageerror', (e) => p.consoleErrors.push(`pageerror: ${e.message}`));
          const row = { channel, visit, version: context.browser()?.version() ?? '' };
          results.runs.push(row);
          try {
            await context.addInitScript(() => {
              localStorage.setItem('game.cookieNotice', '1');
              localStorage.setItem('mmo.install_hint', '1');
              localStorage.setItem('game.lang', 'en');
              localStorage.setItem('debug.hitches', '1');
              // Every visit starts signed out: the sign-in card is what is measured.
              if (!sessionStorage.getItem('smooth.signedOut')) {
                sessionStorage.setItem('smooth.signedOut', '1');
                for (const k of Object.keys(localStorage))
                  if (/^mmo\.(access|refresh)Token/.test(k)) localStorage.removeItem(k);
              }
            });
            await context.addInitScript(probeInit);
            const sp = () => page.evaluate(() => /** @type {any} */ (window).__sp);

            await c.step(`${channel}, ${visit}: the loading screen to the sign-in card`, async ({ shot }) => {
              await page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
              await page.locator('#boot').waitFor({ state: 'visible', timeout: 60_000 });
              await sleep(2500);
              if ((await page.locator('#boot').count()) > 0) await shot(p, 'loading');
              await page.waitForFunction(() => /** @type {any} */ (window).__sp.at.cardUsable !== undefined, null, {
                timeout: 300_000,
                polling: 100,
              });
              const s = await sp();
              Object.assign(row, {
                loaderUp: s.at.loaderUp,
                loaderGone: s.at.loaderGone,
                card: s.at.card,
                cardUsable: s.at.cardUsable,
              });
              row.renderer = await page.evaluate(() => {
                const gl = /** @type {HTMLCanvasElement} */ (document.querySelector('canvas'))?.getContext('webgl2');
                const info = gl?.getExtension('WEBGL_debug_renderer_info');
                return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : '';
              });
              await shot(p, 'sign-in');
              return `loading screen ${s2(s.at.loaderUp)}–${s2(s.at.loaderGone)} s, sign-in card shown ${s2(s.at.card)} s, usable ${s2(s.at.cardUsable)} s; ${row.renderer}`;
            });

            await c.step(
              `${channel}, ${visit}: typing in the sign-in card, then the realm card at once`,
              async ({ shot }) => {
                await page.evaluate(() => /** @type {any} */ (window.__sp.keys = []));
                const type = async (form, label, text) => {
                  await page.getByTestId(form).getByLabel(label, { exact: true }).click();
                  await page.keyboard.type(text, { delay: 150 });
                };
                let form;
                if (v === 0) {
                  await page.getByTestId('auth-tab-create').click();
                  await page.getByTestId('auth-kind-username').click();
                  form = 'auth-create';
                  await type(form, 'Username', user);
                  await type(form, 'Password', PASSWORD);
                  await type(form, 'Repeat password', PASSWORD);
                } else {
                  await page.getByTestId('auth-tab-signin').click();
                  form = 'auth-signin';
                  await type(form, 'Username or email', user);
                  await type(form, 'Password', PASSWORD);
                }
                row.keys = keyStats((await sp()).keys);
                const t0 = await page.evaluate(() => performance.now());
                await page.getByTestId(form).locator('button[type=submit]').click();
                const realm = page.locator('.mmo-realm-card:not([disabled])').first();
                await realm.waitFor({ timeout: 60_000 });
                // The player clicks the realm card the moment it shows.
                await page.evaluate(() => /** @type {any} */ (window.__sp.clicks = []));
                const tRealm = await page.evaluate(() => performance.now());
                await realm.click({ timeout: 60_000 });
                await page.locator('.title-card.create, .hero-play').first().waitFor({ timeout: 120_000 });
                const tNext = await page.evaluate(() => performance.now());
                const s = await sp();
                row.signIn = Math.round(tRealm - t0);
                row.realmToNext = Math.round(tNext - tRealm);
                row.realmClick = Math.max(0, ...s.clicks.map((x) => x[1]));
                await shot(p, 'heroes');
                return (
                  `${row.keys.over16} of the keys over 16 ms (p50 ${row.keys.p50}, p95 ${row.keys.p95}, worst ${row.keys.worst} ms, ` +
                  `${row.keys.over200} over 200 ms); signed in in ${row.signIn} ms; the realm card's click to the next card ` +
                  `${row.realmToNext} ms (click to paint ${row.realmClick} ms)`
                );
              },
            );

            await c.step(`${channel}, ${visit}: the Tamer into the zone`, async () => {
              const tEnter = Date.now();
              if (v === 0) {
                await page.locator('.class-card').filter({ hasText: 'Tamer' }).click();
                await page.locator('.name-field input').fill(hero);
                // A new hero goes straight into the zone.
                await page.locator('.title-card.create button[type=submit]').click();
              } else {
                await page.locator('.hero-play', { hasText: hero }).first().click({ timeout: 60_000 });
              }
              await page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
                timeout: 120_000,
              });
              // The click to the zone ticking: the zone's own figures are warmed first (D3D11).
              row.enterMs = Date.now() - tEnter;
              await p.skipCutscene(8000);
              if (!characterId) {
                const token = await page.evaluate(() => localStorage.getItem('mmo.accessToken'));
                const res = await fetch(`${c.stack.apiBase}/mmo/characters`, {
                  headers: { authorization: `Bearer ${token}` },
                });
                const list = (await res.json()).characters ?? [];
                characterId = list.find((x) => x.name === hero)?.id ?? '';
                c.assert(characterId, `the hero ${hero} is listed`);
                await c.debug.preset(characterId, 'lvl30-geared');
                await p.waitFor('s.hud.level === 30', 20_000);
              }
              await c.debug.op(characterId, 'god', { on: true });
              const zone = await page.evaluate(() => globalThis.__debug.snapshot().zone.key);
              return `${hero} (level 30, geared) in ${zone}, ${(row.enterMs / 1000).toFixed(1)} s from the click`;
            });

            const play = {
              rounds: 0,
              zones: 0,
              kinds: new Set(),
              monsters: new Set(),
              notes: [],
              changes: [],
              seen: new Set(),
            };
            await c.step(
              `${channel}, ${visit}: ${minutes} min of play (town, field, fights, the companion)`,
              async ({ shot }) => {
                await page.evaluate(() => {
                  const s = /** @type {any} */ (window).__sp;
                  s.frames = s.over50 = s.over100 = s.worst = 0;
                  s.gaps = [];
                  globalThis.__debug.hitches?.('reset');
                });
                const tPlay = await page.evaluate(() => performance.now());
                const deadline = Date.now() + minutes * 60_000;
                // A zone change: from the transfer to the new zone ticking, its frames counted apart from play.
                const go = async (zx, zz, area) => {
                  const key = `ow:${zx}:${zz}`;
                  const before = await p.dbg((d) => d.snapshot().zone.key);
                  if (before === key) return;
                  await page.evaluate(() => /** @type {any} */ (window.__sp.paused = true));
                  const t0 = Date.now();
                  await c.debug.op(characterId, 'zone', { zx, zz, x: 0, z: 0 });
                  await p.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 120_000);
                  play.changes.push([key, Date.now() - t0, !play.seen.has(key)]);
                  play.seen.add(key);
                  play.zones++;
                  // God mode lives in the room's sim: each new zone needs it again, or a fight there can fell the
                  // hero (the next `zone` op then revives it first, sim `debug.rs`).
                  await c.debug.op(characterId, 'god', { on: true });
                  if (area) await c.debug.op(characterId, 'teleportArea', { area });
                  await sleep(1000);
                  await page.evaluate(() => /** @type {any} */ (window.__sp.paused = false));
                };
                const fight = async (set, ms) => {
                  for (const monster of set) {
                    await c.debug.op(characterId, 'spawn', { monster, rank: 0, level: 30, count: 2 });
                    play.monsters.add(monster);
                  }
                  const end = Date.now() + ms;
                  while (Date.now() < end) {
                    await c.debug.op(characterId, 'clearCooldowns', {});
                    await p.target('nearest');
                    // The companion first (its hotbar slot depends on the preset), then every slot.
                    await p.cast('mastiff');
                    for (let i = 0; i < 6; i++) await p.cast(i);
                    await sleep(400);
                  }
                  for (const m of (await p.probe()).mobs ?? []) play.kinds.add(m.kind);
                };
                const walk = async () => {
                  const me = await p.probe();
                  for (let k = 0; k < 4; k++) {
                    await p.moveTo(me.x + (k % 2 ? 8 : -8), me.z + (k < 2 ? 6 : -6));
                    await sleep(1200);
                  }
                };
                let shotTaken = false;
                while (Date.now() < deadline) {
                  play.rounds++;
                  const step = async (name, fn) => {
                    try {
                      await fn();
                    } catch (e) {
                      play.notes.push(`round ${play.rounds} ${name}: ${String(e.message ?? e).split('\n')[0]}`);
                    }
                  };
                  for (const z of ROUTE) {
                    if (Date.now() >= deadline) break;
                    await step(`to ow:${z.zx}:${z.zz}`, () => go(z.zx, z.zz, z.area));
                    // A transfer that did not land: no fight, so no monster is spawned into a zone that does not have it.
                    const here = await p.dbg((d) => d.snapshot().zone.key).catch(() => '');
                    if (here !== `ow:${z.zx}:${z.zz}`) {
                      await page.evaluate(() => /** @type {any} */ (window.__sp.paused = false));
                      continue;
                    }
                    await step('walk', walk);
                    if (z.boss && play.rounds === 1) {
                      await step('boss', () =>
                        c.debug.op(characterId, 'spawn', { monster: z.boss, rank: 2, level: 30, count: 1 }),
                      );
                      play.monsters.add(z.boss);
                    }
                    await step(`fight in ow:${z.zx}:${z.zz}`, () => fight(z.fight, z.ms));
                  }
                  if (!shotTaken) {
                    await shot(p, 'fight');
                    shotTaken = true;
                  }
                }
                const s = await sp();
                const h = await page.evaluate(() => globalThis.__debug.hitches?.() ?? null);
                // The companion is not in the probe's list; the sound log counts its summons and attacks.
                const sounds = await page.evaluate(() => globalThis.__debug.audio().counts);
                const pet = Object.fromEntries(Object.entries(sounds).filter(([k]) => k.startsWith('pet:')));
                row.play = {
                  seconds: Math.round((s.at.now ?? (await page.evaluate(() => performance.now()))) - tPlay) / 1000,
                  rounds: play.rounds,
                  zoneChanges: play.zones,
                  changes: play.changes,
                  changeOver50: s.changeOver50,
                  changeWorst: Math.round(s.changeWorst),
                  monsters: [...play.monsters],
                  kinds: [...play.kinds],
                  frames: s.frames,
                  over50: s.over50,
                  over100: s.over100,
                  worst: Math.round(s.worst),
                  gaps: s.gaps,
                  hitchLog: h ? h.log : null,
                  firstDraws: h ? h.firstDraws : null,
                  events: h ? h.events.filter((e) => e[0] >= tPlay) : null,
                  hitchLines,
                  notes: play.notes,
                  pet,
                };
                const inPlay = h ? h.firstDraws.filter((f) => f[2] === 'game').map((f) => f[1]) : null;
                row.play.firstDrawsInPlay = inPlay;
                return (
                  `${play.rounds} rounds, ${play.zones} zone changes (first into each: ${play.changes
                    .filter((x) => x[2])
                    .map((x) => `${x[0]} ${(x[1] / 1000).toFixed(1)} s`)
                    .join(
                      ', ',
                    )}; later ones median ${median(play.changes.filter((x) => !x[2]).map((x) => x[1]))} ms), ` +
                  `${play.monsters.size} monster types, figures seen: ` +
                  `${[...play.kinds].join(' ')}, the companion ${JSON.stringify(pet)}; ${s.frames} frames, ${s.over50} over 50 ms, ${s.over100} over 100 ms, worst ` +
                  `${Math.round(s.worst)} ms` +
                  (inPlay ? `; first draws in play: ${inPlay.join(', ') || 'none'}` : '; no hitch log in this build') +
                  (play.notes.length ? `; ${play.notes.length} actions failed (${play.notes[0]})` : '')
                );
              },
            );
          } finally {
            row.errors = p.consoleErrors.slice(0, 10);
            await context.close().catch(() => {});
          }
        }
      } finally {
        rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
      }
    }
    writeFileSync(join(c.report.dir, 'smooth.json'), `${JSON.stringify(results, null, 2)}\n`);
    const lines = results.runs.map(
      (r) =>
        `| ${r.channel} ${r.version} | ${r.visit} | ${s2(r.loaderGone)} | ${s2(r.cardUsable)} | ${r.keys ? `${r.keys.p50} / ${r.keys.p95} / ${r.keys.worst} (${r.keys.over200} over 200)` : '–'} | ${r.realmToNext ?? '–'} (${r.realmClick ?? '–'}) | ${r.play ? `${r.play.over50} / ${r.play.over100} of ${r.play.frames}, worst ${r.play.worst}` : '–'} |`,
    );
    c.report.note(
      [
        '| Browser | Visit | Loading screen gone (s) | Sign-in usable (s) | Keys p50 / p95 / worst ms | Realm card click to the next card ms (click to paint) | Play: frames over 50 / 100 ms |',
        '| --- | --- | --- | --- | --- | --- | --- |',
        ...lines,
      ].join('\n'),
    );
  },
};
