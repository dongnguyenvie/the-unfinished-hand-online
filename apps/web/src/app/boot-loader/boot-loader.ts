// The first-load screen (client.md §12.3): `play/index.html` paints it before any bundle arrives (`inline.ts` and
// `inline.css`, written into the page by `vite-plugin.ts`), and the app reports how far it got through this API. The
// screen counts the bundle's bytes by itself; everything else is a phase the app reports:
//
//   bootLoader.progress('gfx', view.compileProgress()); // a share of 0 to 1, never back
//   bootLoader.done();                                   // the screen it covered is ready: 100 %, fade, gone
//   bootLoader.fail(null, err.message);                  // the card with the reason and Tải lại
//
// A new phase is a row in `PHASES` (inline.ts) with its weight, its label key (`boot.step.*` in the locales) and a
// name here. Every call is cheap and allocates nothing, so a frame loop may report; once `done` ran they do nothing.

/**
 * The phases of a first load, in the order the label follows. Their weights in the bar are in `PHASES` (inline.ts).
 * - `code`: the JS and CSS of the boot (bytes from the build, counted as each file arrives; 1 once the boot runs).
 * - `world`: the game's text in the page's language (content/gen/text).
 * - `gfx`: the renderer's programs linked and the first frames drawn.
 * - `account`: the saved session checked with the server and the hero list read (1 at once when signed out).
 */
export type BootPhase = 'code' | 'world' | 'gfx' | 'account';

/** Why loading failed, when it is known: each has its own line (`boot.reason.*`). */
// `files`: a file the game needs did not come; `gpu`: the graphics stopped; `draw`: this browser or driver cannot draw it.
export type BootReason = 'network' | 'files' | 'webgl' | 'gpu' | 'draw' | 'isolation' | 'error';

export interface BootLoader {
  /** The share done of `phase`, 0 to 1. Less than the last share is ignored: the bar never goes back. */
  progress(phase: BootPhase, share: number): void;
  /** What the loader covered is ready: the bar runs to 100 %, fades out and the loader leaves the DOM. */
  done(): void;
  /**
   * Loading failed: the card says why with Tải lại. `reason` null lets the loader tell it from `detail` (an error's
   * message). Returns false when the loader is gone already, so the caller shows its own notice.
   */
  fail(reason: BootReason | null, detail?: string): boolean;
  /**
   * Shows `boot.<key>` in place of the first-visit hint, at once (`hint.windows`: a first visit on ANGLE D3D11, whose
   * programs take a while to prepare; `hint.again`: a file did not come and is asked for again; client.md §12.3).
   */
  hint(key: string): void;
  /** The loader is still on the page. */
  readonly up: boolean;
}

const GONE: BootLoader = { progress() {}, done() {}, fail: () => false, hint() {}, up: false };

/** The page's loader, or a stand-in that does nothing (a page without it, a test). */
export const bootLoader: BootLoader = (globalThis as { __boot?: BootLoader }).__boot ?? GONE;
