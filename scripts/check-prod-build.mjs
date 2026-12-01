#!/usr/bin/env node
// The debug kit never ships (docs/debug-kit.md). This builds what production builds and looks for what must be absent:
//
//   web     a `vite build` without VITE_DEBUG_TOOLS holds no debug symbol (`__debug`, `__mmo`, the overlay).
//   server  `rb_bin_api` and `rb_bin_game` built without the `debug-tools` feature hold no `/debug/*` route and no
//           debug op decoder.
//
// With --control each side is built once more WITH the kit and the same markers must then be found, so a rename that
// blinds the check fails it instead of passing it. No GitHub Actions: run it by hand or from `pnpm check:prod-build`.
//
//   node scripts/check-prod-build.mjs [--web] [--server] [--control] [--profile release|dev]
//
// Without --web and --server both run. The server default profile is `release` (what ships); `--profile dev` is a
// faster build for the control.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const args = process.argv.slice(2);
const has = (f) => args.includes(f);
const profile = args.includes('--profile') ? args[args.indexOf('--profile') + 1] : 'release';
const wantWeb = has('--web') || !has('--server');
const wantServer = has('--server') || !has('--web');
const control = has('--control');

// Strings only the kit holds. Chosen to be unlikely in anything else: not a word a locale file, a comment or a
// dependency uses.
const WEB_MARKERS = [
  '__debug',
  'debug-overlay',
  'installDebugKit',
  'VITE_DEBUG_TOOLS',
  '__mmo',
  'skill-fx over budget',
];
const API_MARKERS = ['/debug/characters', '/debug/otp', '/debug/unlock', 'debug_kit'];
const GAME_MARKERS = ['debug op delivered', 'DEBUG_TOOLS', 'DEBUG_ZONE_SOFT_CAP'];

let failed = false;
const fail = (msg) => {
  console.error(`check-prod-build: FAIL ${msg}`);
  failed = true;
};
const ok = (msg) => console.log(`check-prod-build: ok   ${msg}`);

function run(cmd, cmdArgs, opts = {}) {
  // Windows: `pnpm` is `pnpm.cmd`, which only a shell runs (the arguments are paths and flags, no user input).
  const shell = process.platform === 'win32';
  const r = spawnSync(cmd, cmdArgs, { cwd: root, stdio: ['ignore', 'inherit', 'inherit'], shell, ...opts });
  if (r.status !== 0) {
    console.error(`check-prod-build: \`${cmd} ${cmdArgs.join(' ')}\` exited ${r.status}`);
    process.exit(1);
  }
}

function files(dir) {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    return statSync(p).isDirectory() ? files(p) : [p];
  });
}

function missingIn(buffers, markers) {
  return markers.filter((m) => !buffers.some((b) => b.includes(m)));
}
function foundIn(buffers, markers) {
  return markers.filter((m) => buffers.some((b) => b.includes(m)));
}

function buildWeb(flag) {
  const out = mkdtempSync(join(tmpdir(), `rb-web-${flag ? 'kit' : 'prod'}-`));
  const env = { ...process.env };
  delete env.VITE_DEBUG_TOOLS;
  if (flag) env.VITE_DEBUG_TOOLS = '1';
  run('pnpm', ['--filter', 'web', 'exec', 'vite', 'build', '--outDir', out, '--emptyOutDir'], { env });
  const bufs = files(out)
    .filter((f) => /\.(js|mjs|css|html|json)$/.test(f))
    .map((f) => readFileSync(f));
  rmSync(out, { recursive: true, force: true });
  return bufs;
}

function buildServer(bin, feature) {
  const cargoArgs = ['build', '--manifest-path', 'apps/rust-api/Cargo.toml', '-p', bin];
  if (profile === 'release') cargoArgs.push('--release');
  else if (profile !== 'dev') cargoArgs.push('--profile', profile);
  if (feature) cargoArgs.push('--features', `${bin}/debug-tools`);
  run('cargo', cargoArgs);
  const dir = profile === 'dev' ? 'debug' : profile;
  const exe = process.platform === 'win32' ? '.exe' : '';
  return [readFileSync(join(root, 'apps/rust-api/target', dir, bin + exe))];
}

if (wantWeb) {
  const prod = buildWeb(false);
  const hits = foundIn(prod, WEB_MARKERS);
  if (hits.length) fail(`the production web bundle holds debug symbols: ${hits.join(', ')}`);
  else ok(`production web bundle holds none of ${WEB_MARKERS.join(' ')}`);
  if (control) {
    const kit = buildWeb(true);
    const lost = missingIn(kit, ['__debug', 'debug-overlay', 'installDebugKit']);
    if (lost.length) fail(`control: the VITE_DEBUG_TOOLS=1 bundle lacks ${lost.join(', ')} (the markers are stale)`);
    else ok('control: the VITE_DEBUG_TOOLS=1 bundle holds the markers');
  }
}

if (wantServer) {
  for (const [bin, markers] of [
    ['rb_bin_api', API_MARKERS],
    ['rb_bin_game', GAME_MARKERS],
  ]) {
    const prod = buildServer(bin, false);
    const hits = foundIn(prod, markers);
    if (hits.length) fail(`${bin} (${profile}) built without the feature holds: ${hits.join(', ')}`);
    else ok(`${bin} (${profile}) without the feature holds none of ${markers.join(' | ')}`);
  }
  if (control) {
    for (const [bin, markers] of [
      ['rb_bin_api', API_MARKERS],
      ['rb_bin_game', GAME_MARKERS],
    ]) {
      const kit = buildServer(bin, true);
      const lost = missingIn(kit, markers);
      if (lost.length) fail(`control: ${bin} with the feature lacks ${lost.join(', ')} (the markers are stale)`);
      else ok(`control: ${bin} with the feature holds the markers`);
    }
  }
}

process.exit(failed ? 1 : 0);
