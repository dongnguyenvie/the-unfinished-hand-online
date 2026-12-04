// `pnpm bake:hero`: models the hero (docs/decisions.md "The heroes are modelled") with Blender (hero/hero.py; BLENDER
// names it, default `blender` or /opt/homebrew/bin/blender) and writes src/assets/models/hero.bin
// (packages/renderer-three/src/pencil/hero/model.ts reads it). See it with `pnpm hero:sheet`.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { deflateRawSync } from 'node:zlib';

const here = dirname(fileURLToPath(import.meta.url));
const file = resolve(here, '../src/assets/models/hero.bin');
const brew = '/opt/homebrew/bin/blender';
const blender = process.env.BLENDER ?? (existsSync(brew) ? brew : 'blender');
const log = execFileSync(
  blender,
  ['-b', '--factory-startup', '--python-exit-code', '1', '-P', join(here, 'hero/hero.py'), '--', file],
  { encoding: 'utf8', maxBuffer: 1 << 26, env: { ...process.env, PYTHONDONTWRITEBYTECODE: '1' } },
);
console.log(
  log
    .split('\n')
    .filter((l) => l.startsWith('PARTS'))
    .join('\n'),
);
const data = readFileSync(file);
// Deflated here: the host compresses no .bin.
const packed = deflateRawSync(data, { level: 9 });
writeFileSync(file, packed);
console.log(`${file}: ${packed.length} bytes, ${data.length} inflated`);
