#!/usr/bin/env node
// `pnpm --filter rust-api build:wasm [-- --dev]`: rb_bin_wasm → wasm-bindgen → wasm-opt, into
// packages/sim-wasm/pkg (gitignored). docs/specs/client.md §7.1.
//
//   --dev   cargo profile `dev`, no wasm-opt (fast, works without binaryen)
import { spawnSync } from 'node:child_process';
import { readFileSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, constants } from 'node:zlib';

import { checkBindgenVersion, WASM_OPT_FLAGS, wasmOpt } from './lib/wasm-tools.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const rustDir = join(root, 'apps/rust-api');
const outDir = join(root, 'packages/sim-wasm/pkg');
const dev = process.argv.includes('--dev');
const profile = dev ? 'dev' : 'wasm-release';
const profileDir = dev ? 'debug' : 'wasm-release';
const win = process.platform === 'win32';

function run(cmd, args, cwd = root) {
  console.log(`> ${cmd} ${args.join(' ')}`);
  const r = spawnSync(cmd, args, { cwd, stdio: 'inherit', shell: win });
  if (r.status !== 0) process.exit(r.status ?? 1);
}

const mismatch = checkBindgenVersion(root);
if (mismatch) {
  console.error(`build-wasm: ${mismatch}`);
  process.exit(1);
}

run('cargo', ['build', '-p', 'rb_bin_wasm', '--target', 'wasm32-unknown-unknown', '--profile', profile], rustDir);
const raw = join(rustDir, 'target/wasm32-unknown-unknown', profileDir, 'rb_bin_wasm.wasm');
run('wasm-bindgen', ['--target', 'web', '--out-dir', outDir, '--out-name', 'sim', raw]);

const wasm = join(outDir, 'sim_bg.wasm');
if (!dev) {
  const opt = wasmOpt(root);
  if (!opt) {
    console.error('build-wasm: wasm-opt missing (pnpm install; it comes from the binaryen devDependency)');
    process.exit(1);
  }
  run(opt, [...WASM_OPT_FLAGS, wasm, '-o', wasm]);
}

const bytes = readFileSync(wasm);
const br = brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } });
const kb = (n) => `${(n / 1024).toFixed(1)} KB`;
console.log(`build-wasm: ${profile} sim_bg.wasm ${kb(statSync(wasm).size)} raw, ${kb(br.length)} brotli`);
if (br.length > 1024 * 1024) {
  console.error('build-wasm: over the 1 MB brotli hard cap (docs/specs/client.md §0.2)');
  process.exit(1);
}
