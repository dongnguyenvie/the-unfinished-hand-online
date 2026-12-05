#!/usr/bin/env node
// `pnpm e2e <flow>`: brings the local debug stack up, runs one flow headless, writes screenshots and a markdown
// report to docs/playtest/runs/<flow>/, and tears everything down. Documented in docs/debug-kit.md.
//
//   pnpm e2e list
//   pnpm e2e story-ch1 [--headed] [--keep] [--reuse-build] [--out <dir>]
//   pnpm e2e click-talk market pk-duel   several flows: those that are independent (SHARE_OK) share one stack
//   pnpm e2e all          every flow, each on its own fresh stack (one build)
//
//   --headed       show the browser windows
//   --keep         leave the stack running after the flow (the ports are printed); stop it with `docker rm -f`
//   --reuse-build  skip `cargo build` (the binaries in apps/rust-api/target/debug must have the debug-tools feature)
//   --out <dir>    report folder (default docs/playtest/runs/<flow>; one flow only)
//   --part a,b     only these parts of a flow that has them (`E2E_PARTS=a,b`; flows/mobile.mjs); default all of them
//   --class <id>   the class of a flow that is about one (`E2E_CLASS`; flows/class-video.mjs)
//   --isolated     one stack for each flow, even where flows could share one
//   --share        flows that are not marked independent share a stack too (`all` included): faster, less clean
import { readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

import { Account, Debug } from './lib/api.mjs';
import { launchBrowser, Player } from './lib/browser.mjs';
import { orTimeout } from './lib/page.mjs';
import { ensureGenerated } from './lib/generate.mjs';
import { Report } from './lib/report.mjs';
import { ROOT, sleep, Stack } from './lib/stack.mjs';
import { Timings } from './lib/timing.mjs';

/** `E2E_ONLY=<regex>`: only the steps whose title matches run (for flows whose steps stand alone). */
const ONLY = process.env.E2E_ONLY ? new RegExp(process.env.E2E_ONLY) : null;
/** `--part a,b` (or `E2E_PARTS=a,b`): only these parts of a flow that is split into parts (`c.part`). */
const PARTS = (
  process.argv.includes('--part') ? process.argv[process.argv.indexOf('--part') + 1] : (process.env.E2E_PARTS ?? '')
)
  .split(',')
  .filter(Boolean);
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
/** The options that take a value: the word after one is not a flow. */
const VALUED = new Set(['--out', '--part', '--class']);
const positional = argv.filter((a, i) => !a.startsWith('--') && !VALUED.has(argv[i - 1]));
const want = positional[0];

if (!want || want === 'list' || want === '--help') {
  console.log(
    `usage: pnpm e2e <flow...|all|list> [--headed] [--keep] [--reuse-build] [--out dir] [--class id] [--isolated|--share]\nflows: ${flowNames().join(', ')}`,
  );
  process.exit(want ? 0 : 2);
}
const flows = want === 'all' ? flowNames() : [...new Set(positional)];
if (flows.length > 1 && opt('--out')) {
  console.error('--out names the folder of one flow: run the flows one by one, or leave it out');
  process.exit(2);
}
for (const f of flows) {
  if (!flowNames().includes(f)) {
    console.error(`unknown flow "${f}"; flows: ${flowNames().join(', ')}`);
    process.exit(2);
  }
}

/** Thrown by a failed step: the flow stops, the report says which. */
class FlowAbort extends Error {}

/** Flows that may share one stack with others: each makes its own accounts and leaves nothing a later flow reads. */
const SHARE_OK = new Set(['auth', 'click-talk', 'market', 'pk-duel', 'trade']);

async function runFlow(name, flow, stack, browser, debug) {
  const timings = new Timings();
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
    timings,
    sleep,
    players,
    /** `--class <id>` (or `E2E_CLASS`). */
    cls: opt('--class') ?? process.env.E2E_CLASS,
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
      timings.add('player setup, summed over players', Date.now() - tSetup, '', true);
      if (preset !== 'fresh')
        await timings.time('presets, summed over players', () => ctx.applyPreset(p, preset), '', true);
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
      const level = { 'ch1-done': 10, 'lvl30-geared': 30 }[preset] ?? 60;
      await p.waitFor(`s.hud.level === ${level}`, 15_000);
      await sleep(500);
    },
    /** One step: runs `fn`, records ok with its returned detail (and screenshots), or fails the flow. */
    async step(title, fn) {
      if ((ONLY && !ONLY.test(title)) || !ctx.partOn) return;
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
    /**
     * A named part of a long flow (`parts` in the flow's export lists them): the steps after `c.part(name)` belong to it,
     * up to the next `c.part`. With `--part a,b` only the steps of those parts run, and the others are reported as
     * skipped. Returns whether this part runs, for the code between steps (a hero a part needs) to ask. A part makes its
     * own players and does not read what another part left.
     */
    part(partName) {
      const selected = !PARTS.length || PARTS.includes(partName);
      ctx.partOn = selected;
      if (!selected) report.add('skip', `part \`${partName}\``, 'not selected (--part)');
      return selected;
    },
    partOn: true,
    /** A known gap: the flow cannot do this yet, and says why. It does not fail the run. */
    gap(title, detail, shots = []) {
      report.add('gap', title, detail, shots);
    },
    assert(cond, msg) {
      if (!cond) throw new Error(`assertion failed: ${msg}`);
    },
  };

  let error;
  const t0 = Date.now();
  const running = flow.run(ctx);
  running.catch(() => {}); // a flow left behind by a dead service must not end the run on its own
  try {
    // A service that exits ends the flow now, with its log in the report, not at the next step's timeout.
    await Promise.race([running, stack.died]);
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
  timings.add('flow', Date.now() - t0);
  console.log(`flow ${name}: ${verdict} (report: ${join(outDir, 'report.md')})`);
  return { ok: !failed, report, timings };
}

/** Flows in the order given, those that may share a stack side by side: same server settings, none that asks for its own. */
async function plan(names) {
  const mods = new Map();
  for (const f of names) mods.set(f, (await import(pathToFileURL(join(FLOW_DIR, `${f}.mjs`)).href)).default);
  for (const f of names) {
    const known = mods.get(f).parts ?? [];
    const bad = PARTS.filter((x) => !known.includes(x));
    if (PARTS.length && bad.length) {
      console.error(`${f} has no part ${bad.join(', ')}; its parts: ${known.join(', ') || 'none'}`);
      process.exit(2);
    }
  }
  const key = (f) => JSON.stringify({ env: mods.get(f).env ?? null, web: mods.get(f).web ?? null });
  const share = (f) => !flag('--isolated') && (flag('--share') || (SHARE_OK.has(f) && want !== 'all'));
  const groups = [];
  for (const f of names) {
    const g = groups.find((x) => share(f) && x.share && x.key === key(f));
    if (g) g.flows.push(f);
    else groups.push({ key: key(f), share: share(f), flows: [f] });
  }
  return { groups, mods };
}

/** The flows of one group on one throwaway stack: the sign-in rate limit and the world state are per run. */
async function runGroup(group, mods, reuseBuild, first) {
  const runId = `rbe2e-${process.pid}-${Date.now().toString(36)}`;
  const logDir = join(ROOT, 'node_modules/.cache/e2e', runId);
  // A flow may ask for server settings of its own (`export default { env }`), e.g. `MMO_AFK_XP`, and for the
  // production web build (`web: 'build'`, flows/mobile.mjs).
  const { env, web } = mods.get(group.flows[0]);
  // `E2E_RELEASE=1`: optimized servers (as the load runs use), for a flow that times what waits on them.
  const release = process.env.E2E_RELEASE === '1';
  const timings = new Timings();
  const log = (m) => console.log(`[stack] ${m}`);
  const stack = new Stack({ runId, logDir, log, reuseBuild, env, web, release, timings });
  let browser;
  const results = [];
  const teardown = async () => {
    // A browser that does not close in 15 s is left: the run must end, and its processes go with the run's own.
    await orTimeout(
      browser
        ?.catch(() => null)
        .then((b) => b?.close())
        .catch(() => {}),
      15_000,
    );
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
    // The sim as wasm, the contract and the content tables are made from the sources before anything uses them
    // (`pnpm generate`, only when a source changed since): a stale bundle would run an old sim against a new server.
    if (first && !reuseBuild) {
      const regenerated = await stack.timings.time('check generated files', async () => ensureGenerated(log));
      if (regenerated.length) stack.timings.add('check generated files', 0, 'ran pnpm generate');
    }
    // The browser starts while the stack does.
    browser = stack.timings.time('browser start', () => launchBrowser({ headed: flag('--headed') }), '', true);
    browser.catch(() => {});
    await stack.start();
    const b = await browser;
    for (const f of group.flows)
      results.push({ f, ...(await runFlow(f, mods.get(f), stack, b, new Debug(stack.apiUrl))) });
  } catch (e) {
    console.error(`e2e: ${e.stack ?? e}`);
  } finally {
    await stack.timings.time('teardown', teardown);
    for (const sig of ['SIGINT', 'SIGTERM']) process.off(sig, onSignal);
  }
  const lines = stack.timings.text();
  console.log(`\ntiming of ${group.flows.join(', ')}:\n${lines.join('\n')}`);
  for (const r of results) {
    console.log(`  ${r.f}:\n${r.timings.text().join('\n')}`);
    const shared =
      group.flows.length > 1 ? ` (the stack's start-up and teardown are shared with ${group.flows.join(', ')})` : '';
    r.report.writeTiming({ stack: stack.timings, flow: r.timings, shared });
  }
  // A flow that never ran (the stack did not come up) is a failure too.
  return results.length === group.flows.length && results.every((r) => r.ok);
}

const { groups, mods } = await plan(flows);
let allOk = true;
for (const [i, g] of groups.entries())
  allOk = (await runGroup(g, mods, flag('--reuse-build') || i > 0, i === 0)) && allOk;
process.exit(allOk ? 0 : 1);
