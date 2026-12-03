// The file of the world's baked props (`pnpm bake:props`), about 0.39 MB, without which the game cannot be drawn
// (PencilViewOptions.props; the renderer asks again after a try that failed, prop-file.ts).
import propsUrl from '../../assets/models/props.bin?url';

import { bootLoader } from '../../app/boot-loader/boot-loader';
import { fetchWebVersion, markReload, tabStorage } from './version-watch';

/** A try without a byte for this long is given up: a link that stopped is no better for waiting, a slow one brings bytes. */
const QUIET_MS = 15_000;

/** The share of the file that came in the running try (0 to 1), for the loading screen. */
export const propsLoad = { share: 0 };

/**
 * The file. A try after the first says so on the loading screen and goes past the browser's cache, which may hold a broken
 * copy. When the host does not have it because a newer build is out, the page reloads, once a build.
 */
export async function loadProps(attempt: number): Promise<ArrayBuffer> {
  if (attempt > 0) bootLoader.hint('hint.again');
  propsLoad.share = 0;
  const stop = new AbortController();
  let quiet = 0;
  const heard = (): void => {
    clearTimeout(quiet);
    quiet = window.setTimeout(() => stop.abort(new Error('props.bin: nothing came for a while')), QUIET_MS);
  };
  heard();
  try {
    const r = await fetch(propsUrl, { signal: stop.signal, cache: attempt > 0 ? 'reload' : 'default' });
    if (!r.ok) {
      await leaveOldBuild();
      throw new Error(`props.bin: ${r.status}`);
    }
    const size = Number(r.headers.get('content-length')) || 0;
    const parts: Uint8Array<ArrayBuffer>[] = [];
    let got = 0;
    const body = r.body!.getReader();
    for (let next = await body.read(); !next.done; next = await body.read()) {
      heard();
      parts.push(next.value);
      got += next.value.length;
      if (size) propsLoad.share = Math.min(1, got / size);
    }
    return await new Blob(parts).arrayBuffer();
  } finally {
    clearTimeout(quiet);
  }
}

/** Reloads a page whose build is no longer the one served (then it never returns); at most once for each newer build. */
async function leaveOldBuild(): Promise<void> {
  const web = await fetchWebVersion('/version.json');
  if (!web || web.build === __BUILD_ID__ || !markReload(tabStorage(), web.build)) return;
  location.reload();
  await new Promise(() => {});
}
