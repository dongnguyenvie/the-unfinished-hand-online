// A dev-server plugin that serves the files of `pnpm bake:props` (`.local/bake/`, gitignored) at `/bake/`, for the
// debug-only mesh props (issue 338, P4b). Serve only: a production build has no such route.
import { createReadStream, existsSync, statSync } from 'node:fs';
import { join, normalize, resolve } from 'node:path';

import type { Plugin } from 'vite';

const TYPES: Record<string, string> = {
  '.glb': 'model/gltf-binary',
  '.json': 'application/json',
  '.md': 'text/markdown',
};

/** `repo` is the repository root. */
export function serveBake(repo: string): Plugin {
  const dir = resolve(repo, '.local/bake');
  return {
    name: 'serve-bake',
    apply: 'serve',
    configureServer(server) {
      server.middlewares.use('/bake', (req, res, next) => {
        const file = normalize(join(dir, decodeURIComponent((req.url ?? '/').split('?')[0]!)));
        if (!file.startsWith(dir) || !existsSync(file) || !statSync(file).isFile()) return next();
        const ext = file.slice(file.lastIndexOf('.'));
        res.setHeader('Content-Type', TYPES[ext] ?? 'application/octet-stream');
        res.setHeader('Cache-Control', 'no-cache');
        createReadStream(file).pipe(res);
      });
    },
  };
}
