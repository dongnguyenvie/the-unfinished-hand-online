// A full-screen "something is loading" sheet over the game, in the first-load screen's style (app/boot-loader): a title,
// the hand-drawn bar filled with pencil hatching, the pencil on its edge and the %. It knows nothing of zones: the caller
// passes the line to show and the share done (zone changes: features/mmo/zone-loading.ts).
//
// It has no fade-in, and only transforms move: on ANGLE D3D11 a shader's first draw holds the GPU process, and with it
// the painting of the page, so what is on the screen when that starts stays there until it ends.
import './loading-overlay.css';

import { PENCIL_SVG } from '../../app/boot-loader/pencil-svg';

export interface LoadingOverlayProps {
  /** What is loading, as a line the player reads (already translated). */
  title: string;
  /** The share done, 0 to 1. */
  share: number;
  testId?: string;
}

export function LoadingOverlay({ title, share, testId }: LoadingOverlayProps) {
  const pct = Math.round(Math.min(1, Math.max(0, share)) * 100);
  return (
    <div class="loading-overlay" data-testid={testId} role="status" aria-live="polite">
      <div class="loading-card">
        <p class="loading-title">{title}</p>
        <div class="loading-track">
          <div
            class="loading-bar"
            role="progressbar"
            aria-label={title}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={pct}
          >
            <div class="loading-fill" style={{ transform: `translateX(${pct - 100}%)` }}>
              <div class="loading-ink" style={{ transform: `translateX(${100 - pct}%)` }} />
            </div>
          </div>
          <div class="loading-head" aria-hidden="true" style={{ transform: `translateX(${pct - 100}%)` }}>
            <span class="loading-pencil" dangerouslySetInnerHTML={{ __html: PENCIL_SVG }} />
          </div>
        </div>
        <p class="loading-pct" aria-hidden="true">
          {pct}%
        </p>
      </div>
    </div>
  );
}
