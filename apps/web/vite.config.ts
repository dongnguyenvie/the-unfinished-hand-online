import { fileURLToPath } from 'node:url';

import { defineConfig, loadEnv, type Plugin } from 'vite';

import { bootLoader } from './src/app/boot-loader/vite-plugin.ts';
import { versionJson } from './src/app/version-json/vite-plugin.ts';
import { SITE_ENTRY, sitePages } from './src/site/build/plugin.ts';
import { serveBake } from './src/dev/serve-bake.ts';

// Cross-origin isolation, so SharedArrayBuffer works in dev and preview (tier A, spec §8).
const isolation = {
  'Cross-Origin-Opener-Policy': 'same-origin',
  'Cross-Origin-Embedder-Policy': 'require-corp',
};

/** Module path suffix → chunk name. `pnpm gen renderer --keep 2d` deletes three's line, which leaves
 *  an empty table. */
const VENDOR_CHUNKS: Record<string, string> = {
  // path suffix: chunk name
  '/three/build/three.core.js': 'three-core',
};

/**
 * The baked figure models (`src/assets/models/*.glb`, issue 338) are loaded by the debug-only mesh path
 * (features/debug/mesh-figures.ts). Vite copies a file a `?url` import or a glob names whether or not the importing
 * code survives, so a production build (no VITE_DEBUG_TOOLS) drops them from its output, about 4 MB.
 */
function dropDebugModels(debug: boolean): Plugin {
  return {
    name: 'drop-debug-models',
    apply: 'build',
    generateBundle(_, bundle) {
      if (debug) return;
      for (const name of Object.keys(bundle)) if (name.endsWith('.glb')) delete bundle[name];
    },
  };
}

// `--mode noisolation` (pnpm dev:noisolation / preview:noisolation) serves without COOP/COEP, so the
// page has no SharedArrayBuffer and the engine picks tier B (spec §12.1).
export default defineConfig(({ mode }) => {
  const headers = mode === 'noisolation' ? {} : isolation;
  // The site's own address, for absolute canonical and og:image URLs (docs/deploy.md). Empty keeps them relative.
  const env = loadEnv(mode, process.cwd(), 'VITE_');
  const debug = env.VITE_DEBUG_TOOLS === '1';
  const origin = (env.VITE_SITE_URL ?? '').replace(/\/+$/, '');
  return {
    // The site's pages (`/`, `/about/`, `/vi/`, ...) are written by this plugin; the game is `/play/`.
    // `/play/` paints its first-load screen before any bundle (src/app/boot-loader).
    plugins: [
      sitePages(origin),
      bootLoader(),
      versionJson(),
      dropDebugModels(debug),
      serveBake(fileURLToPath(new URL('../..', import.meta.url))),
    ],
    server: { headers },
    preview: { headers },
    worker: { format: 'es' },
    // The pencil world's HUD is Preact (src/features/world).
    esbuild: { jsx: 'automatic', jsxImportSource: 'preact' },
    build: {
      target: 'es2022',
      // Splits a large renderer dependency out of its renderer's lazy chunk. Match single files only: a
      // broad vendor rule can pull shared helpers in and make one renderer load the other's chunk.
      rollupOptions: {
        input: { play: 'play/index.html', site: SITE_ENTRY },
        output: {
          manualChunks: (id) => Object.entries(VENDOR_CHUNKS).find(([file]) => id.endsWith(file))?.[1],
        },
      },
    },
  };
});
