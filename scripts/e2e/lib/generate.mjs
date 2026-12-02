// What `pnpm generate` writes (the contract layout, the content tables, the sim as wasm) must be made from the sources
// as they are now, or the run would test a stale bundle: the browser would run an old sim against a new server. The
// runner calls `ensureGenerated` first. An output older than a source it is made from is stale (modification time, like
// make). A source that only has a newer time (a `git checkout`, a rebase) is not: the run keeps a stamp of the sources'
// content and of the outputs' times after each check, and the content that has not changed is fresh. Anything else, or a
// missing output, runs `pnpm generate`: when in doubt it rebuilds.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { ROOT } from './stack.mjs';

const RUST = 'apps/rust-api';
/** Folders and files that hold no inputs, whatever the folder they sit in (`contract.fingerprint` is an output too). */
const SKIP = new Set([
  'node_modules',
  'target',
  '.git',
  'gen',
  'pkg',
  'contract.fingerprint',
  // Cargo's integration tests and benches are other targets: they are not in the wasm or in the generators.
  'tests',
  'benches',
]);

/** The newest and the oldest modification time (ms) of the files under `path` (a file or a folder); null when none. */
function span(path, skip = SKIP) {
  let st;
  try {
    st = statSync(join(ROOT, path));
  } catch {
    return null;
  }
  if (!st.isDirectory()) return { newest: st.mtimeMs, oldest: st.mtimeMs, file: path };
  let out = null;
  for (const e of readdirSync(join(ROOT, path), { withFileTypes: true })) {
    if (skip.has(e.name)) continue;
    const s = span(`${path}/${e.name}`, skip);
    if (!s) continue;
    out = out
      ? {
          newest: Math.max(out.newest, s.newest),
          oldest: Math.min(out.oldest, s.oldest),
          file: s.newest > out.newest ? s.file : out.file,
        }
      : s;
  }
  return out;
}

const sim = (...n) => n.map((x) => `${RUST}/crates/sim/${x}`);
/** Each output of `pnpm generate`, the files it is made from, and what to call it. */
const TARGETS = [
  {
    what: 'the contract layout (packages/contract/src/gen)',
    out: ['packages/contract/src/gen'],
    from: [...sim('contract', 'contract_derive'), `${RUST}/crates/bins/contract_gen`, `${RUST}/Cargo.lock`],
  },
  {
    what: 'the content tables (content/gen)',
    out: ['content/gen/content.bin'],
    from: ['content', ...sim('content'), `${RUST}/crates/bins/content_gen`, `${RUST}/Cargo.lock`],
  },
  {
    what: 'the sim as wasm (packages/sim-wasm/pkg)',
    out: ['packages/sim-wasm/pkg/sim_bg.wasm', 'packages/sim-wasm/pkg/sim.js'],
    from: [
      ...sim('math', 'rng', 'contract', 'contract_derive', 'content', 'world', 'netcode'),
      `${RUST}/crates/bins/wasm`,
      `${RUST}/Cargo.lock`,
      `${RUST}/.cargo`,
      'scripts/build-wasm.mjs',
      'scripts/lib/wasm-tools.mjs',
    ],
  },
];

/** Every file under `path` (a file or a folder), sorted, as repo-relative paths. */
function files(path, out = []) {
  let st;
  try {
    st = statSync(join(ROOT, path));
  } catch {
    return out;
  }
  if (!st.isDirectory()) return (out.push(path), out);
  for (const e of readdirSync(join(ROOT, path), { withFileTypes: true }).sort((x, y) => (x.name < y.name ? -1 : 1))) {
    if (!SKIP.has(e.name)) files(`${path}/${e.name}`, out);
  }
  return out;
}

/** A hash of the names and contents of every source of every target. */
function sourceHash() {
  const h = createHash('sha1');
  for (const f of new Set(TARGETS.flatMap((t) => t.from.flatMap((p) => files(p))))) {
    h.update(f);
    h.update(readFileSync(join(ROOT, f)));
  }
  return h.digest('hex');
}

const STAMP = join(ROOT, 'node_modules/.cache/e2e/generated.json');
const outputTimes = () => Object.fromEntries(TARGETS.flatMap((t) => t.out.map((p) => [p, span(p)?.newest ?? 0])));

function readStamp() {
  try {
    return JSON.parse(readFileSync(STAMP, 'utf8'));
  } catch {
    return null;
  }
}

function writeStamp() {
  mkdirSync(join(ROOT, 'node_modules/.cache/e2e'), { recursive: true });
  writeFileSync(STAMP, JSON.stringify({ sources: sourceHash(), outputs: outputTimes() }));
}

/** What is missing or older than its inputs: one line each (empty when `pnpm generate` has nothing to do). */
export function staleOutputs() {
  const stale = [];
  for (const t of TARGETS) {
    const outs = t.out.map((p) => span(p));
    if (outs.some((o) => !o)) {
      stale.push(`${t.what}: an output is missing`);
      continue;
    }
    const oldest = Math.min(...outs.map((o) => o.oldest));
    const inputs = t.from.map((p) => span(p)).filter(Boolean);
    const newest = inputs.reduce((a, b) => (b.newest > a.newest ? b : a), { newest: 0, file: '' });
    if (newest.newest > oldest) stale.push(`${t.what}: ${newest.file} is newer`);
  }
  return stale;
}

/**
 * Runs `pnpm generate` when an output is stale. Returns the lines it was for (empty when it did not run). A source with
 * a newer time but the content the last check saw, over outputs untouched since, is not stale.
 */
export function ensureGenerated(log) {
  let stale = staleOutputs();
  if (stale.length) {
    const stamp = readStamp();
    const missing = stale.some((l) => l.includes('is missing'));
    if (
      !missing &&
      stamp &&
      stamp.sources === sourceHash() &&
      JSON.stringify(stamp.outputs) === JSON.stringify(outputTimes())
    ) {
      return [];
    }
  }
  if (!stale.length) {
    writeStamp();
    return [];
  }
  log(`pnpm generate (stale: ${stale.join('; ')})`);
  const r = spawnSync('pnpm', ['generate'], { cwd: ROOT, stdio: 'inherit', shell: process.platform === 'win32' });
  if (r.status !== 0) throw new Error(`pnpm generate failed (exit ${r.status})`);
  // The sources are as they were before it ran, or it is not what the stamp says.
  stale = [...stale];
  writeStamp();
  return stale;
}
