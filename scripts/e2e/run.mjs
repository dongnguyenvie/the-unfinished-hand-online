#!/usr/bin/env node
// `pnpm e2e <flow>`: brings the local debug stack up, runs one flow headless, writes screenshots and a markdown
// report to docs/playtest/runs/<flow>/, and tears everything down. Documented in docs/debug-kit.md.
//
//   pnpm e2e list
//   pnpm e2e story-ch1 [--headed] [--keep] [--reuse-build] [--out <dir>]
//   pnpm e2e all          every flow, each on its own fresh stack (one build)
//
//   --headed       show the browser windows
//   --keep         leave the stack running after the flow (the ports are printed); stop it with `docker rm -f`
//   --reuse-build  skip `cargo build` (the binaries in apps/rust-api/target/debug must have the debug-tools feature)
//   --out <dir>    report folder (default docs/playtest/runs/<flow>)
import { readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

import { Account, Debug } from './lib/api.mjs';
import { launchBrowser, Player } from './lib/browser.mjs';
import { Report } from './lib/report.mjs';
import { ROOT, sleep, Stack } from './lib/stack.mjs';

/** `E2E_ONLY=<regex>`: only the steps whose title matches run (for flows whose steps stand alone). */
const ONLY = process.env.E2E_ONLY ? new RegExp(process.env.E2E_ONLY) : null;
const FLOW_DIR = join(import.meta.dirname, 'flows');
/** The language a player gets unless a flow names one (`E2E_LOCALE=vi` for Vietnamese shots). */
const LOCALE = process.env.E2E_LOCALE === 'vi' ? 'vi' : 'en';
const flowNames = () =>
  readdirSync(FLOW_DIR)
    .filter((f) => f.endsWith('.mjs'))
    .map((f) => f.replace(/\.mjs$/, ''))
    .sort();

const argv = process.argv.slice(2);
const flag = (f) => argv.includes(f);
const opt = (f) => (argv.includes(f) ? argv[argv.indexOf(f) + 1] : undefined);
const positional = argv.filter((a, i) => !a.startsWith('--') && argv[i - 1] !== '--out');
const want = positional[0];

if (!want || want === 'list' || want === '--help') {
  console.log(
    `usage: pnpm e2e <flow|all|list> [--headed] [--keep] [--reuse-build] [--out dir]\nflows: ${flowNames().join(', ')}`,
  );
  process.exit(want ? 0 : 2);
}
const flows = want === 'all' ? flowNames() : [want];
for (const f of flows) {
  if (!flowNames().includes(f)) {
    console.error(`unknown flow "${f}"; flows: ${flowNames().join(', ')}`);
    process.exit(2);
  }
}

/** Thrown by a failed step: the flow stops, the report says which. */
class FlowAbort extends Error {}

async function runFlow(name, stack, browser, debug) {
  const flow = (await import(pathToFileURL(join(FLOW_DIR, `${name}.mjs`)).href)).default;
  const outDir =
    flows.length === 1 && opt('--out') ? resolve(ROOT, opt('--out')) : join(ROOT, 'docs/playtest/runs', name);
  const report = new Report({ flow: name, dir: outDir, title: flow.title });
  console.log(`\nflow ${name}: ${flow.title}`);
  const players = [];
  // Letters only: a character name takes nothing else. The e-mail uses the same suffix.
  const suffix = Array.from({ length: 5 }, () => 'abcdefghijklmnopqrstuvwxyz'[Math.floor(Math.random() * 26)]).join('');

  const ctx = {
    stack,
    browser,
    debug,
    report,
    sleep,
    players,
    /** The letters this run adds to names and e-mails, so runs never collide. */
    suffix,
    /** A signed-out page on the title (no seeded session), for flows that drive the sign-in card itself. */
    /** `installGuide`: the phone install guide may open by itself (flows/mobile.mjs); every other page has it closed. */
    async newVisitor({ name: nick, locale = LOCALE, screen, init, installGuide = false } = {}) {
      const p = new Player({
        browser,
        stack,
        account: { storage: () => ({}) },
        character: { id: '', name: '' },
        report,
        name: nick,
        locale,
        screen,
        init,
        installGuide,
      });
      await p.open();
      await p.page.goto(stack.pageUrl(), { waitUntil: 'domcontentloaded' });
      players.push(p);
      return p;
    },
    /** An account through the real OTP flow, a character, a page in the zone, and (not `fresh`) a preset. */
    async newPlayer({
      name: nick,
      cls = 'warden',
      preset = 'fresh',
      locale = LOCALE,
      look,
      screen,
      init,
      query,
      cutscene = 'skip',
    } = {}) {
      const tSetup = Date.now();
      const email = `e2e-${suffix}-${nick.toLowerCase()}@example.test`;
      const account = await new Account(stack.apiBase, email, locale).signIn(debug);
      const character = await account.createCharacter({ name: `${nick}${suffix}`.slice(0, 16), cls, ...look });
      const p = new Player({ browser, stack, account, character, report, name: nick, locale, screen, init, query });
      await p.open();
      await p.enterGame();
      players.push(p);
      if (cutscene === 'skip') await p.skipCutscene(8000);
      stack.timings.add('player setup (summed)', Date.now() - tSetup, '', true);
      if (preset !== 'fresh') await stack.timings.time('presets (summed)', () => ctx.applyPreset(p, preset), '', true);
      return p;
    },
    /** Another hero of `p`'s account, in a page of its own (one sign-in code per account). */
    async newHero(p, { name: nick, cls, cutscene = 'skip' }) {
      const character = await p.account.createCharacter({ name: `${nick}${suffix}`.slice(0, 16), cls });
      const hero = new Player({ browser, stack, account: p.account, character, report, name: nick, locale: p.locale });
      await hero.open();
      await hero.enterGame();
      players.push(hero);
      if (cutscene === 'skip') await hero.skipCutscene(8000);
      return hero;
    },
    async applyPreset(p, preset) {
      await debug.preset(p.id, preset);
      const level = { 'ch1-done': 10, 'lvl30-geared': 30, 'lvl60-tier3': 60 }[preset];
      if (level) await p.waitFor(`s.hud.level === ${level}`, 15_000);
      await sleep(500);
    },
    /** One step: runs `fn`, records ok with its returned detail (and screenshots), or fails the flow. */
    async step(title, fn) {
      if (ONLY && !ONLY.test(title)) return;
      const shots = [];
      const take = async (p, label) => shots.push(await p.shot(label));
      const t0 = Date.now();
      try {
        const detail = await fn({ shot: take });
        report.add('ok', title, typeof detail === 'string' ? detail : '', shots, Date.now() - t0);
      } catch (e) {
        for (const p of players) {
          try {
            shots.push(await p.shot('failure'));
          } catch {
            /* page gone */
          }
        }
        report.add('fail', title, String(e.message ?? e), shots, Date.now() - t0);
        throw new FlowAbort(e.message, { cause: e });
      }
    },
    /** A known gap: the flow cannot do this yet, and says why. It does not fail the run. */
    gap(title, detail, shots = []) {
      report.add('gap', title, detail, shots);
    },
    assert(cond, msg) {
      if (!cond) throw new Error(`assertion failed: ${msg}`);
    },
  };

  let error;
  try {
    await flow.run(ctx);
  } catch (e) {
    if (!(e instanceof FlowAbort)) {
      report.add('fail', 'flow', String(e.message ?? e));
      error = e;
    }
  }
  const errs = players.flatMap((p) => p.consoleErrors.map((m) => `${p.name}: ${m}`)).slice(0, 12);
  if (errs.length) report.note(`Browser errors (first ${errs.length}): ${errs.join(' | ').replace(/\n/g, ' ')}`);
  const failed = report.failed || error;
  const verdict = report.write({
    stack,
    headed: flag('--headed'),
    error,
    logs: failed ? { api: stack.logTail('api'), game: stack.logTail('game') } : {},
  });
  await Promise.all(players.map((p) => p.close()));
  console.log(`flow ${name}: ${verdict} (report: ${join(outDir, 'report.md')})`);
  return !failed;
}

/** One flow on its own throwaway stack: the sign-in rate limit (a few codes per IP) and the world state are per run. */
async function runOnStack(f, reuseBuild) {
  const runId = `rbe2e-${process.pid}-${Date.now().toString(36)}`;
  const logDir = join(ROOT, 'node_modules/.cache/e2e', runId);
  // A flow may ask for server settings of its own (`export default { env }`), e.g. `MMO_AFK_XP`, and for the
  // production web build (`web: 'build'`, flows/mobile.mjs).
  const { env, web } = (await import(pathToFileURL(join(FLOW_DIR, `${f}.mjs`)).href)).default;
  // `E2E_RELEASE=1`: optimized servers (as the load runs use), for a flow that times what waits on them.
  const release = process.env.E2E_RELEASE === '1';
  const stack = new Stack({ runId, logDir, log: (m) => console.log(`[stack] ${m}`), reuseBuild, env, web, release });
  let browser;
  let ok = false;
  const teardown = async () => {
    await browser?.close().catch(() => {});
    if (flag('--keep')) {
      console.log(
        `[stack] --keep: left running (web ${stack.webUrl}, api ${stack.apiBase}). Containers: ${stack.containers.join(' ')}`,
      );
      return;
    }
    stack.stop();
  };
  const onSignal = () => {
    teardown().finally(() => process.exit(130));
  };
  for (const sig of ['SIGINT', 'SIGTERM']) process.on(sig, onSignal);
  try {
    await stack.start();
    browser = await stack.timings.time('browser start', () => launchBrowser({ headed: flag('--headed') }));
    const tFlow = Date.now();
    ok = await runFlow(f, stack, browser, new Debug(stack.apiUrl));
    stack.timings.add('flow', Date.now() - tFlow);
  } catch (e) {
    console.error(`e2e: ${e.stack ?? e}`);
  } finally {
    await stack.timings.time('teardown', teardown);
    for (const sig of ['SIGINT', 'SIGTERM']) process.off(sig, onSignal);
  }
  console.log(`\ntiming of ${f}:\n${stack.timings.text().join('\n')}`);
  return ok;
}

let allOk = true;
for (const [i, f] of flows.entries()) allOk = (await runOnStack(f, flag('--reuse-build') || i > 0)) && allOk;
process.exit(allOk ? 0 : 1);
