#!/usr/bin/env node
// Quest content fuzz in two stages (docs/specs/mmo.md §12.7, §19 T1). The content compiler's
// test mutates the quest, dialogue and event sources and writes every mutant it accepts; the
// sim's test then drives the quest engine over each one. The engine trusts compiled content,
// so a panic or a stack overflow there is a check the compiler is missing.
//
//   node scripts/fuzz-quests.mjs        needs `pnpm generate:content` first
//   RB_QUEST_FUZZ_SEED=7 RB_QUEST_FUZZ_ITERS=8000 node scripts/fuzz-quests.mjs
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { root } from './lib/sim-wasm.mjs';

const rustDir = join(root, 'apps/rust-api');
const corpus = join(rustDir, 'target/quest-fuzz');
const shell = process.platform === 'win32';

if (!existsSync(join(root, 'content/gen/content.bin'))) {
  console.error('fuzz-quests: content/gen/content.bin is missing: run pnpm generate:content');
  process.exit(1);
}

function test(args) {
  const env = { ...process.env, RB_QUEST_FUZZ_DIR: corpus };
  const r = spawnSync('cargo', ['test', '--release', ...args, '--', '--nocapture'], {
    cwd: rustDir,
    env,
    stdio: 'inherit',
    shell,
  });
  return r.status === 0;
}

if (!test(['-p', 'rb_bin_content_gen', 'mutated_quest_content'])) process.exit(1);
if (!test(['-p', 'rb_sim_world', '--test', 'quest_fuzz', 'accepted_mutant'])) {
  const current = join(corpus, 'current.txt');
  if (existsSync(current)) {
    console.error(`fuzz-quests: failed on ${join(corpus, readFileSync(current, 'utf8'))}`);
  }
  process.exit(1);
}
