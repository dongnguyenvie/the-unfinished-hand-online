// Gets the neighbouring zones' figures ready while a zone is played, for ANGLE D3D11 (`PencilView.heavyFirstDraws`):
// there a figure program compiled for the first time takes most of a second to link, which a zone change would wait for.
// The compile runs on ANGLE's own threads. One is in flight at a time, started when the page is idle, after the zone has
// had a while to itself, and no more than `PRELOAD_CAP` for each zone entered (a program stays in memory for the
// session). Nothing is fetched: figures, ground and sound are all made in the page. Nothing is drawn: a first draw holds
// the GPU, so it stays with the warm-up of the zone that shows the figure, under its loading overlay (mmo-boot.tsx).
// Elsewhere every figure compiles after the first frame already.
import type { PencilView } from '@repo/renderer-three/pencil';

/** A zone's first seconds are its own: its first frames, its ground and its late figures. */
const SETTLE_MS = 8000;
/** Between two looks at the compile in flight, and between it and the next one. */
const GAP_MS = 500;
/** A look waits this long for an idle moment, no longer. */
const IDLE_TIMEOUT_MS = 2000;
export const PRELOAD_CAP = 12;

export class ZonePreload {
  private run = 0;

  constructor(private readonly view: Pick<PencilView, 'preloadFigure' | 'figureCompiled'>) {}

  /** A zone runs: after a while, compiles the first `PRELOAD_CAP` of `figures()` (nearest first) not made yet. */
  start(figures: () => readonly string[]): void {
    const run = ++this.run;
    let queue: string[] | null = null;
    let compiling = '';
    const look = (): void => {
      if (run !== this.run) return;
      if (!document.hidden && (!compiling || this.view.preloadFigure(compiling))) {
        queue ??= figures()
          .filter((id) => !this.view.figureCompiled(id))
          .slice(0, PRELOAD_CAP);
        compiling = queue.shift() ?? '';
        if (!compiling) return;
        this.view.preloadFigure(compiling);
      }
      later(GAP_MS);
    };
    const later = (ms: number): void => {
      window.setTimeout(() => whenIdle(look), ms);
    };
    later(SETTLE_MS);
  }

  /** The zone is left: no more compiles start. */
  stop(): void {
    this.run++;
  }
}

function whenIdle(fn: () => void): void {
  if (typeof requestIdleCallback === 'function') requestIdleCallback(() => fn(), { timeout: IDLE_TIMEOUT_MS });
  else fn();
}
