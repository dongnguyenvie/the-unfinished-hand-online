#!/usr/bin/env node
// Zone rules parity, server against wasm32 (docs/specs/mmo.md §19 T1). Compiles the scripted
// runs of `rb_bin_wasm`'s `parity` feature (movement against client prediction, fights, a
// rift, every skill) natively with the game server's profile and to wasm the way the shipped sim is built,
// runs both over content/gen/content.bin, and compares the traces line by line. Nothing is
// committed to compare against: a content change moves both sides together.
//
//   node scripts/check-rules-parity.mjs        needs `pnpm generate:content` first
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

import { root } from './lib/sim-wasm.mjs';
import { checkBindgenVersion, WASM_OPT_FLAGS, wasmOpt } from './lib/wasm-tools.mjs';

const rustDir = join(root, 'apps/rust-api');
const outDir = join(rustDir, 'target/rules-parity');
const content = join(root, 'content/gen/content.bin');
const shell = process.platform === 'win32';

function fail(message) {
  console.error(`check-rules-parity: ${message}`);
  process.exit(1);
}

function run(cmd, args, options = {}) {
  const r = spawnSync(cmd, args, { cwd: rustDir, stdio: 'inherit', shell, ...options });
  if (r.status !== 0) fail(`${cmd} ${args.join(' ')} failed`);
  return r;
}

if (!existsSync(content)) fail('content/gen/content.bin is missing: run pnpm generate:content');
const mismatch = checkBindgenVersion(root);
if (mismatch) fail(mismatch);
const opt = wasmOpt(root);
if (!opt) fail('wasm-opt is missing: run pnpm install');
mkdirSync(outDir, { recursive: true });

const cargo = ['-p', 'rb_bin_wasm', '--features', 'parity'];
const native = run(
  'cargo',
  ['run', '-q', '--profile', 'game-release', ...cargo, '--example', 'parity_trace', '--', content],
  { stdio: ['ignore', 'pipe', 'inherit'], encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 },
).stdout;

run('cargo', ['build', '-q', '--target', 'wasm32-unknown-unknown', '--profile', 'wasm-release', ...cargo, '--lib']);
const raw = join(rustDir, 'target/wasm32-unknown-unknown/wasm-release/rb_bin_wasm.wasm');
run('wasm-bindgen', ['--target', 'web', '--out-dir', outDir, '--out-name', 'parity', raw]);
const module = join(outDir, 'parity_bg.wasm');
run(opt, [...WASM_OPT_FLAGS, module, '-o', module]);
writeFileSync(join(outDir, 'package.json'), '{ "type": "module" }\n');

const glue = await import(pathToFileURL(join(outDir, 'parity.js')).href);
await glue.default({ module_or_path: readFileSync(module) });
let wasm;
try {
  wasm = glue.parity_zone_trace(readFileSync(content));
} catch (e) {
  fail(`the wasm run failed: ${e.message ?? e}`);
}

const a = native.split('\n');
const b = wasm.split('\n');
for (let i = 0; i < Math.max(a.length, b.length); i++) {
  if (a[i] !== b[i]) {
    writeFileSync(join(outDir, 'native.txt'), native);
    writeFileSync(join(outDir, 'wasm.txt'), wasm);
    fail(`first difference at line ${i + 1} (full traces in ${outDir}):\n  native ${a[i]}\n  wasm   ${b[i]}`);
  }
}
for (const line of a.filter((l) => l.includes('-cover '))) console.log(`  ${line}`);
console.log(`check-rules-parity: ${a.length - 1} lines equal between native and wasm`);
