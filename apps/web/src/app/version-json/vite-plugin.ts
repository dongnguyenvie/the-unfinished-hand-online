// `version.json` next to the game (docs/specs/client.md §9.8): the content hash and a build id, the two things a
// page compares with the server's `GET /v1/mmo/version`. The same build id is compiled into the bundle as
// `__BUILD_ID__`. Cloudflare serves the file with no-cache (public/_headers).
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import type { Plugin } from 'vite';

const HERE = dirname(fileURLToPath(import.meta.url));
const IDS = join(HERE, '../../../../../packages/contract/src/gen/content-ids.ts');

function contentHash(): string {
  const m = /export const CONTENT_HASH = '([0-9a-f]{16})'/.exec(readFileSync(IDS, 'utf8'));
  if (!m?.[1]) throw new Error('CONTENT_HASH not found in content-ids.ts: run `pnpm generate`');
  return m[1];
}

export function versionJson(): Plugin {
  const version = { contentHash: contentHash(), build: Date.now().toString(36) };
  const body = `${JSON.stringify(version)}\n`;
  return {
    name: 'version-json',
    config: () => ({ define: { __BUILD_ID__: JSON.stringify(version.build) } }),
    configureServer(server) {
      server.middlewares.use('/version.json', (_req, res) => {
        res.setHeader('Content-Type', 'application/json');
        res.setHeader('Cache-Control', 'no-store');
        res.end(body);
      });
    },
    generateBundle() {
      this.emitFile({ type: 'asset', fileName: 'version.json', source: body });
    },
  };
}
