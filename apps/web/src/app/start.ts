// Picks what `/play/` boots: the MMO (docs/specs/mmo.md).
// `?world` opens the pen-and-pencil world (docs/specs/look-port.md), `?bestiary` the monster figures. Each boot is
// its own chunk. The first-load screen (boot-loader) counts the chunk's files as they arrive; the MMO says itself when
// its title is ready, the other two are ready when their boot returns.
import { bootLoader } from './boot-loader/boot-loader';
import { showCookieNotice } from '../features/notice/cookie-notice';
import { showFatal } from '../features/overlay/fatal-overlay';
import { lang, t } from '../shared/i18n';
import { loadContentText } from '../shared/i18n/content-load';

export function start(canvas: HTMLCanvasElement | null, hudRoot: HTMLElement | null): void {
  if (!canvas) throw new Error('missing #game canvas');
  if (!hudRoot) throw new Error('missing #hud root');
  document.title = t('app.title');
  canvas.dataset.isolated = String(globalThis.crossOriginIsolated);
  const q = new URLSearchParams(location.search);
  if (q.has('world')) {
    // The pen-and-pencil world and HUD (docs/specs/look-port.md).
    run(
      import('../features/world/world-boot')
        .then((m) => {
          bootLoader.progress('code', 1);
          showCookieNotice();
          return m.bootWorld(canvas, hudRoot);
        })
        .then(() => bootLoader.done()),
    );
    return;
  }
  if (q.has('bestiary')) {
    // The monster and boss figures in a grid (docs/content/bosses.md), a dev and screenshot page.
    run(
      import('../features/world/bestiary-boot')
        .then((m) => {
          bootLoader.progress('code', 1);
          return m.bootBestiary(canvas, hudRoot);
        })
        .then(() => bootLoader.done()),
    );
    return;
  }
  // The language's content text loads beside the boot's chunk, not after it (bootMmo asks for it first thing).
  void loadContentText(lang).catch(() => {});
  run(
    // The notice goes up once the boot's chunk, and with it the paper styles, is in.
    import('../features/mmo/mmo-boot').then((m) => {
      bootLoader.progress('code', 1);
      showCookieNotice();
      return m.bootMmo(canvas, hudRoot);
    }),
  );
}

function run(boot: Promise<unknown>): void {
  boot.catch((err: unknown) => {
    const e = err instanceof Error ? err : new Error(String(err));
    showFatal({ kind: 'unsupported', message: e.message, stack: e.stack });
  });
}
