// Gets the baked props (`props.bin`) into the renderer. The world cannot be drawn without them, so a file that does not
// come, or comes broken, is asked for again after growing waits; then the caller shows a message (PencilView.onFailed).
import type { MeshPropsPass } from './mesh-props/pass';

/**
 * Gets the file. `attempt`: 0, then 1 and on after tries that failed; those must go past the browser's cache, which may
 * hold a broken copy.
 */
export type PropFile = (attempt: number) => Promise<ArrayBuffer>;

/** The waits before the second try and the next ones. */
const WAITS_MS = [1000, 2000, 4000, 8000];

const pause = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

/** Resolves once the props can be drawn; throws the last try's error. */
export async function loadPropFile(get: PropFile, props: MeshPropsPass): Promise<void> {
  for (let attempt = 0; ; attempt++) {
    try {
      return await props.load(await get(attempt));
    } catch (e) {
      const wait = WAITS_MS[attempt];
      if (wait === undefined) throw e;
      console.warn('The props did not load, trying again:', e);
      await pause(wait);
    }
  }
}
