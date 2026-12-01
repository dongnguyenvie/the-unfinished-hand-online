// The page's JS heap for `pnpm perf:bench` (scripts/e2e/flows/perf-bench.mjs, docs/performance.md "Perf bench"),
// over CDP. The main thread only: the sim's worker has a heap of its own.
//
// - `heapMeter` (`PERF_HEAP=1`): the heap in use after a forced GC. The bench reads it before a window's frames start
//   and after they stop, so neither GC is in the window; `growth` between the two is what the window left behind.
// - `startAllocSample` (`PERF_ALLOC=1`): V8's sampling heap profiler over a window, collected objects included, so it
//   estimates what was allocated and where. The sampler costs frames of its own: compare such runs only with each
//   other. Function names need an unminified build (`E2E_MINIFY=0`).
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const MB = 1024 * 1024;

export async function heapMeter(page) {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('HeapProfiler.enable');
  return {
    /** MB in use after a forced GC. */
    async retained() {
      await cdp.send('HeapProfiler.collectGarbage');
      return (await cdp.send('Runtime.getHeapUsage')).usedSize / MB;
    },
    async close() {
      await cdp.detach().catch(() => {});
    },
  };
}

export async function startAllocSample(page, intervalBytes = 16 * 1024) {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('HeapProfiler.enable');
  await cdp.send('HeapProfiler.startSampling', {
    samplingInterval: intervalBytes,
    includeObjectsCollectedByMajorGC: true,
    includeObjectsCollectedByMinorGC: true,
  });
  return {
    /** Writes `<name>.heap.json` (every function's bytes and its main callers) and returns the total and the largest. */
    async stop(dir, name, top = 25) {
      const { profile } = await cdp.send('HeapProfiler.stopSampling');
      await cdp.detach().catch(() => {});
      const self = new Map();
      /** By function: the bytes under each chain of up to three callers. */
      const from = new Map();
      let total = 0;
      const walk = (node, callers = []) => {
        if (node.selfSize) {
          const f = node.callFrame;
          const file = f.url.slice(f.url.lastIndexOf('/') + 1).replace(/\?.*$/, '');
          const key = `${f.functionName || '(anonymous)'} ${file}${file ? `:${f.lineNumber + 1}` : ''}`.trim();
          self.set(key, (self.get(key) ?? 0) + node.selfSize);
          const chain = callers.slice(-3).reverse().join(' < ');
          const chains = from.get(key) ?? from.set(key, new Map()).get(key);
          chains.set(chain, (chains.get(chain) ?? 0) + node.selfSize);
          total += node.selfSize;
        }
        const own = node.callFrame.functionName || '(anonymous)';
        for (const child of node.children) walk(child, [...callers, own]);
      };
      walk(profile.head);
      const rows = [...self.entries()]
        .sort((a, b) => b[1] - a[1])
        .map(([fn, bytes]) => ({
          fn,
          kb: Math.round(bytes / 1024),
          from: [...from.get(fn)]
            .sort((a, b) => b[1] - a[1])
            .slice(0, 3)
            .map(([chain, n]) => `${chain} (${Math.round(n / 1024)})`),
        }));
      writeFileSync(join(dir, `${name}.heap.json`), `${JSON.stringify(rows)}\n`);
      return { totalMB: Math.round((total / MB) * 10) / 10, top: rows.slice(0, top) };
    },
  };
}
