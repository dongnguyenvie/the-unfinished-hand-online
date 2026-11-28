// `node apps/web/tools/item-sheet.mjs [out.png]`: screenshots item-sheet.html with headless Chrome into
// docs/content/items-sheet.png. Needs `pnpm generate` first. Set CHROME to another Chrome or Chromium binary.
import { execFile } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

import { createServer } from 'vite';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const out = resolve(process.argv[2] || join(root, '../../docs/content/items-sheet.png'));
const query = process.argv[3] ?? '';
const height = Number(process.argv[4] ?? 4180);
const chrome = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';

const server = await createServer({ root, logLevel: 'warn', server: { port: 0 } });
await server.listen();
const profile = mkdtempSync(join(tmpdir(), 'item-sheet-'));
try {
  const url = `${server.resolvedUrls.local[0]}item-sheet.html${query}`;
  mkdirSync(dirname(out), { recursive: true });
  const flags = [
    '--headless=new',
    `--user-data-dir=${profile}`,
    '--use-angle=metal',
    '--enable-gpu',
    '--ignore-gpu-blocklist',
    '--hide-scrollbars',
    '--force-device-scale-factor=1',
    `--window-size=1640,${height}`,
    '--virtual-time-budget=120000',
    `--screenshot=${out}`,
    url,
  ];
  await promisify(execFile)(chrome, flags, { timeout: 300_000 });
  console.log(`item sheet: ${out} (${statSync(out).size} bytes)`);
} finally {
  await server.close();
  rmSync(profile, { recursive: true, force: true });
}
