// Picks what the page boots. `/play` is the MMO (docs/specs/mmo.md); `?mmo` is its old address and moves to `/play`.
// `?world` opens the pen-and-pencil world (docs/specs/look-port.md), `?bestiary` the monster figures. Each boot is
// its own chunk.
import { showFatal } from '../features/overlay/fatal-overlay';
import { t } from '../shared/i18n';

/** The MMO's address. */
export const PLAY_PATH = '/play';

export function start(canvas: HTMLCanvasElement | null, hudRoot: HTMLElement | null): void {
  if (!canvas) throw new Error('missing #game canvas');
  if (!hudRoot) throw new Error('missing #hud root');
  document.title = t('app.title');
  canvas.dataset.isolated = String(globalThis.crossOriginIsolated);
  const q = new URLSearchParams(location.search);
  if (q.has('world')) {
    // The pen-and-pencil world and HUD (docs/specs/look-port.md).
    run(import('../features/world/world-boot').then((m) => m.bootWorld(canvas, hudRoot)));
    return;
  }
  if (q.has('bestiary')) {
    // The monster and boss figures in a grid (docs/content/bosses.md), a dev and screenshot page.
    run(import('../features/world/bestiary-boot').then((m) => m.bootBestiary(canvas, hudRoot)));
    return;
  }
  // Until the landing page owns `/`, every other address plays: `/`, `/play` and the old `?mmo` links.
  if (location.pathname !== PLAY_PATH || q.has('mmo')) {
    q.delete('mmo');
    const search = q.toString();
    history.replaceState(history.state, '', `${PLAY_PATH}${search ? `?${search}` : ''}${location.hash}`);
  }
  run(import('../features/mmo/mmo-boot').then((m) => m.bootMmo(canvas, hudRoot)));
}

function run(boot: Promise<unknown>): void {
  boot.catch((err: unknown) => {
    const e = err instanceof Error ? err : new Error(String(err));
    showFatal({ kind: 'unsupported', message: e.message, stack: e.stack });
  });
}
