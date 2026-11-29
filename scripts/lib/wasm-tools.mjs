// What `build-wasm.mjs` and `check-rules-parity.mjs` share, so the parity build is made the way
// the shipped wasm is.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const win = process.platform === 'win32';

export const WASM_OPT_FLAGS = [
  '-O3',
  '--enable-simd',
  '--enable-bulk-memory',
  '--enable-nontrapping-float-to-int',
  '--enable-sign-ext',
  '--enable-mutable-globals',
  '--enable-reference-types',
  '--enable-multivalue',
];

/** The binaryen devDependency's `wasm-opt`, or null before `pnpm install`. */
export function wasmOpt(root) {
  const path = join(root, 'node_modules/.bin', win ? 'wasm-opt.cmd' : 'wasm-opt');
  return existsSync(path) ? path : null;
}

/**
 * The wasm-bindgen CLI must equal the crate pin, or the generated glue does not match. Returns
 * the reason it does not, or null.
 */
export function checkBindgenVersion(root) {
  const lock = readFileSync(join(root, 'apps/rust-api/Cargo.lock'), 'utf8');
  const pin = /name = "wasm-bindgen"\nversion = "([^"]+)"/.exec(lock)?.[1];
  const have = spawnSync('wasm-bindgen', ['--version'], { encoding: 'utf8', shell: win });
  const version = /wasm-bindgen (\S+)/.exec(have.stdout ?? '')?.[1];
  if (!pin) return 'wasm-bindgen is not in apps/rust-api/Cargo.lock';
  if (version === pin) return null;
  return (
    `wasm-bindgen CLI ${version ?? 'not found'}, crate pin ${pin}. Install it with:\n` +
    `  cargo install wasm-bindgen-cli --version =${pin} --locked`
  );
}
