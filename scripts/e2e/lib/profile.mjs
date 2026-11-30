// Main-thread CPU profiles for `pnpm perf:bench` (`PERF_PROFILE=1`, docs/performance.md "Perf bench", issue 169): the
// page's V8 sampling profiler (CDP `Profiler`) over a scene's window, written as `<graphics>-<scene>.cpuprofile` (open
// it in Chrome DevTools' Performance panel) and summed bottom-up: the share of the window spent in each function
// (self time), in the garbage collector and idle. The profiler costs frames of its own, so a profiled run's numbers are
// not compared with an unprofiled one. Function names need an unminified build: `E2E_MINIFY=0` (lib/stack.mjs).
// The sim's worker is another thread and is not in it.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

/** Starts the page's profiler; `stop(dir, name)` writes the profile and returns its summary. */
export async function startProfile(page, intervalUs = 200) {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Profiler.enable');
  await cdp.send('Profiler.setSamplingInterval', { interval: intervalUs });
  await cdp.send('Profiler.start');
  return {
    async stop(dir, name) {
      const { profile } = await cdp.send('Profiler.stop');
      await cdp.detach().catch(() => {});
      writeFileSync(join(dir, `${name}.cpuprofile`), JSON.stringify(profile));
      return summarize(profile);
    },
  };
}

const short = (url) => {
  if (!url) return '';
  const i = url.lastIndexOf('/');
  return i >= 0 ? url.slice(i + 1).replace(/\?.*$/, '') : url;
};

/** Self time per function (ms and % of the window), with the GC, idle and program shares. */
export function summarize(profile, top = 25) {
  const byId = new Map(profile.nodes.map((n) => [n.id, n]));
  const self = new Map();
  const deltas = profile.timeDeltas ?? [];
  let total = 0;
  for (let i = 0; i < profile.samples.length; i++) {
    const n = byId.get(profile.samples[i]);
    // The time until the next sample is this sample's.
    const dt = (deltas[i + 1] ?? 0) / 1000;
    total += dt;
    if (!n) continue;
    const f = n.callFrame;
    const key = `${f.functionName || '(anonymous)'} ${short(f.url)}${f.url ? `:${f.lineNumber + 1}` : ''}`;
    self.set(key, (self.get(key) ?? 0) + dt);
  }
  const pct = (ms) => Math.round((ms / total) * 1000) / 10;
  const ms = (v) => Math.round(v);
  const get = (k) => self.get(`${k} `) ?? 0;
  const idle = get('(idle)');
  const busy = total - idle;
  const rows = [...self.entries()]
    .filter(([k]) => !k.startsWith('(idle)'))
    .sort((a, b) => b[1] - a[1])
    .slice(0, top)
    .map(([k, v]) => ({ fn: k.trim(), ms: ms(v), pct: pct(v), ofBusy: Math.round((v / busy) * 1000) / 10 }));
  return {
    windowMs: ms(total),
    busyMs: ms(busy),
    busyPct: pct(busy),
    gcMs: ms(get('(garbage collector)')),
    gcPct: pct(get('(garbage collector)')),
    programPct: pct(get('(program)')),
    top: rows,
  };
}

/** The summary as markdown. */
export function profileTable(name, s) {
  return [
    `**${name}**: main thread busy ${s.busyPct} % of ${s.windowMs} ms, GC ${s.gcPct} % (${s.gcMs} ms), ` +
      `(program) ${s.programPct} %.`,
    '',
    '| self ms | % window | % busy | function |',
    '| --: | --: | --: | --- |',
    ...s.top.map((r) => `| ${r.ms} | ${r.pct} | ${r.ofBusy} | \`${r.fn}\` |`),
    '',
  ].join('\n');
}

/** Trace categories: the main thread's tasks, style, layout, paint, GC and script (DevTools' Performance panel). */
const TRACE_CATEGORIES = [
  'devtools.timeline',
  'disabled-by-default-devtools.timeline',
  'v8',
  'v8.execute',
  'blink',
  'blink.user_timing',
  'loading',
  'toplevel',
];

/** Starts a Chrome trace of the page (`PERF_TRACE=1`); `stop(dir, name)` writes `<name>.trace.json` and sums it. */
export async function startTrace(browser, page) {
  // `PERF_TRACE_EXTRA` adds categories, e.g. `disabled-by-default-devtools.timeline.invalidationTracking` (what
  // restyled: DevTools' "Invalidations").
  const extra = (process.env.PERF_TRACE_EXTRA ?? '').split(',').filter(Boolean);
  await browser.startTracing(page, { categories: [...TRACE_CATEGORIES, ...extra], screenshots: false });
  return {
    async stop(dir, name) {
      const buf = await browser.stopTracing();
      writeFileSync(join(dir, `${name}.trace.json`), buf);
      return summarizeTrace(JSON.parse(buf.toString('utf8')));
    },
  };
}

/**
 * The renderer main thread of a trace, summed: self time by event name (a task's own time minus the events inside it),
 * the tasks over 50 ms with the events that filled them, and the GC total.
 */
export function summarizeTrace(trace, top = 20) {
  const events = Array.isArray(trace) ? trace : trace.traceEvents;
  // The page's main thread: the CrRendererMain with the most tasks.
  const names = new Map();
  for (const e of events) {
    if (e.ph === 'M' && e.name === 'thread_name' && e.args?.name === 'CrRendererMain')
      names.set(`${e.pid}:${e.tid}`, 0);
  }
  for (const e of events) {
    const k = `${e.pid}:${e.tid}`;
    if (e.name === 'RunTask' && names.has(k)) names.set(k, names.get(k) + 1);
  }
  const main = [...names.entries()].sort((a, b) => b[1] - a[1])[0]?.[0];
  const list = events
    .filter((e) => `${e.pid}:${e.tid}` === main && e.ph === 'X' && typeof e.dur === 'number')
    .sort((a, b) => a.ts - b.ts || b.dur - a.dur);
  const self = new Map();
  const stack = [];
  const long = [];
  let t0 = Infinity;
  let t1 = 0;
  let task = null;
  const add = (k, v) => self.set(k, (self.get(k) ?? 0) + v);
  const pop = () => {
    const f = stack.pop();
    add(f.e.name, f.e.dur - f.kids);
    if (task && f.e === task.e) task = null;
  };
  for (const e of list) {
    t0 = Math.min(t0, e.ts);
    t1 = Math.max(t1, e.ts + e.dur);
    while (stack.length && stack[stack.length - 1].end <= e.ts) pop();
    if (stack.length) stack[stack.length - 1].kids += e.dur;
    else if (e.name === 'RunTask') {
      task = { e, inside: new Map() };
      if (e.dur > 50_000) long.push(task);
    }
    if (task && stack.length) {
      const fn = e.name === 'FunctionCall' ? `FunctionCall ${e.args?.data?.functionName || ''}`.trim() : e.name;
      task.inside.set(fn, (task.inside.get(fn) ?? 0) + e.dur);
    }
    stack.push({ e, end: e.ts + e.dur, kids: 0 });
  }
  while (stack.length) pop();
  const windowMs = (t1 - t0) / 1000;
  const r = (us) => Math.round(us / 100) / 10;
  const rows = [...self.entries()]
    .sort((a, b) => b[1] - a[1])
    .slice(0, top)
    .map(([name, us]) => ({ name, ms: r(us), pct: Math.round((us / 1000 / windowMs) * 1000) / 10 }));
  let gc = 0;
  for (const [k, v] of self) if (/GC|Scavenge|MarkCompact|MinorMS/i.test(k)) gc += v;
  return {
    windowMs: Math.round(windowMs),
    gcMs: r(gc),
    top: rows,
    long: long
      .sort((a, b) => b.e.dur - a.e.dur)
      .slice(0, 10)
      .map((tk) => ({
        ms: r(tk.e.dur),
        inside: [...tk.inside.entries()]
          .sort((a, b) => b[1] - a[1])
          .slice(0, 4)
          .map(([n, us]) => `${n} ${r(us)}`)
          .join(', '),
      })),
  };
}

/** A trace's summary as markdown. */
export function traceTable(name, s) {
  return [
    `**${name}** (trace, main thread): ${s.windowMs} ms, GC ${s.gcMs} ms, ${s.long.length} tasks over 50 ms.`,
    '',
    '| self ms | % window | event |',
    '| --: | --: | --- |',
    ...s.top.map((r) => `| ${r.ms} | ${r.pct} | ${r.name} |`),
    '',
    ...(s.long.length
      ? ['| long task ms | inside (ms, nested time counted in each) |', '| --: | --- |']
      : ['No task over 50 ms.']),
    ...s.long.map((l) => `| ${l.ms} | ${l.inside} |`),
    '',
  ].join('\n');
}
