// The models' own files (`props.bin`, `hero.bin`) come deflated: the host compresses no file of their type (docs/decisions.md).

/**
 * `file` inflated: off the main thread, or by a small library (a chunk of its own) where the browser cannot: Safari and
 * iOS before 16.4 have no DecompressionStream, Chrome before 103 none for a raw stream.
 */
export async function inflate(file: ArrayBuffer): Promise<Uint8Array> {
  let stream: DecompressionStream;
  try {
    stream = new DecompressionStream('deflate-raw');
  } catch {
    const { inflateSync } = await import('fflate');
    return inflateSync(new Uint8Array(file));
  }
  return new Uint8Array(await new Response(new Blob([file]).stream().pipeThrough(stream)).arrayBuffer());
}
