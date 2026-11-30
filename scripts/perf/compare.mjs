#!/usr/bin/env node
// `pnpm perf:compare base.json head.json` (docs/performance.md "Perf bench", issue 173): two `pnpm perf:bench` results
// (`bench.json`) side by side, scene by scene, and the regressions: a number worse in head than in base by more than
// its threshold (the larger of `abs` and `rel` × base). Prints a markdown table (paste it in the PR, docs/worker-rules.md)
// and exits 1 when anything regressed.
//
//   pnpm perf:compare docs/playtest/runs/perf-bench/main/bench.json docs/playtest/runs/perf-bench/head/bench.json
//   pnpm perf:compare base.json head.json --md compare.md   also write the table to a file
//   pnpm perf:compare base.json head.json --loose 2          every threshold doubled (a noisy machine)
//
// The thresholds were set from two runs of main in a row on the same Mac (docs/performance.md "Perf bench"): each is
// above the largest run-to-run change seen in either direction (Graphics Auto is the noisy one: its scale adapts, so
// its watts, Chrome CPU, p99 and rare >100 ms hitches move between runs). Frame times are capped by the display (60 Hz), so at the frame cap the GPU's watts (macOS)
// and Chrome's CPU are what move first; frame times move once the frame no longer fits.
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

/** `better`: which way is good. A change worse than max(abs, rel × |base|) is a regression. */
export const METRICS = [
  { key: 'fpsAvg', label: 'fps avg', better: 'up', abs: 1.5, rel: 0.03 },
  { key: 'fpsP5', label: 'fps p5', better: 'up', abs: 3, rel: 0.05 },
  { key: 'ftP95', label: 'ft p95', better: 'down', abs: 2, rel: 0.1 },
  { key: 'ftP99', label: 'ft p99', better: 'down', abs: 6, rel: 0.25 },
  { key: 'over50', label: '>50 ms', better: 'down', abs: 5, rel: 0.5 },
  { key: 'over100', label: '>100 ms', better: 'down', abs: 4, rel: 0.5 },
  { key: 'longTasks', label: 'long tasks', better: 'down', abs: 5, rel: 0.5 },
  { key: 'gpuBusy', label: 'GPU %', better: 'down', abs: 8, rel: 0 },
  { key: 'gpuW', label: 'GPU W', better: 'down', abs: 1, rel: 0.35 },
  { key: 'chromeCpu', label: 'CPU %', better: 'down', abs: 10, rel: 0.35 },
];

const fmt = (v) => (v == null || !Number.isFinite(v) ? '-' : String(Math.round(v * 100) / 100));

/** The rows and the regressions between two bench results. */
export function compare(base, head, loose = 1) {
  const rows = [];
  const regressions = [];
  const missing = [];
  for (const [g, scenes] of Object.entries(base.runs ?? {})) {
    for (const [s, b] of Object.entries(scenes)) {
      const h = head.runs?.[g]?.[s];
      if (!h) {
        missing.push(`${g}/${s}`);
        continue;
      }
      const cells = METRICS.map((m) => {
        const bv = b[m.key];
        const hv = h[m.key];
        if (bv == null || hv == null || !Number.isFinite(bv) || !Number.isFinite(hv)) return { text: '-', bad: false };
        const worse = m.better === 'up' ? bv - hv : hv - bv;
        const limit = Math.max(m.abs, m.rel * Math.abs(bv)) * loose;
        const bad = worse > limit;
        if (bad) regressions.push(`${g}/${s} ${m.label}: ${fmt(bv)} → ${fmt(hv)} (limit ${fmt(limit)})`);
        const delta = hv - bv;
        const text = `${fmt(bv)} → ${fmt(hv)} (${delta >= 0 ? '+' : ''}${fmt(delta)})`;
        return { text: bad ? `**${text} ✗**` : text, bad };
      });
      rows.push({ graphics: g, scene: s, cells });
    }
  }
  return { rows, regressions, missing };
}

export function table(base, head, result) {
  const who = (x) => `${x.label || x.branch || '?'} \`${x.commit}\`${x.dirty ? ' (local changes)' : ''}`;
  const lines = [
    `Base ${who(base)} (${base.date}) against head ${who(head)} (${head.date}); ` +
      `${head.machine?.model || head.machine?.platform}, ${head.machine?.cpu}, ${head.browser}, ` +
      `${head.screen?.width} x ${head.screen?.height} at ratio ${head.screen?.dpr}, ${head.ms / 1000} s a scene.`,
    '',
    `| Graphics | Scene | ${METRICS.map((m) => m.label).join(' | ')} |`,
    `| --- | --- | ${METRICS.map(() => '---').join(' | ')} |`,
  ];
  for (const r of result.rows) lines.push(`| ${r.graphics} | ${r.scene} | ${r.cells.map((c) => c.text).join(' | ')} |`);
  lines.push('');
  if (result.regressions.length) {
    lines.push(`**${result.regressions.length} regression(s)** (✗):`, '', ...result.regressions.map((x) => `- ${x}`));
  } else {
    lines.push('No regression past the thresholds.');
  }
  if (result.missing.length) lines.push('', `Not in head: ${result.missing.join(', ')}.`);
  if (base.machine?.cpu !== head.machine?.cpu || base.machine?.model !== head.machine?.model) {
    lines.push('', 'WARNING: base and head were measured on different machines; the comparison means little.');
  }
  return `${lines.join('\n')}\n`;
}

function main() {
  const argv = process.argv.slice(2);
  const opt = (f) => (argv.includes(f) ? argv[argv.indexOf(f) + 1] : undefined);
  const files = argv.filter((a, i) => !a.startsWith('--') && !['--md', '--loose'].includes(argv[i - 1]));
  if (files.length !== 2) {
    console.error('usage: pnpm perf:compare <base bench.json> <head bench.json> [--md out.md] [--loose factor]');
    process.exit(2);
  }
  const [base, head] = files.map((f) => JSON.parse(readFileSync(f, 'utf8')));
  if (base.bench !== 'perf-bench' || head.bench !== 'perf-bench') {
    console.error('both files must be bench.json from `pnpm perf:bench`');
    process.exit(2);
  }
  const loose = Number(opt('--loose') ?? 1);
  const result = compare(base, head, loose);
  const md = table(base, head, result);
  process.stdout.write(md);
  if (opt('--md')) writeFileSync(opt('--md'), md);
  process.exit(result.regressions.length ? 1 : 0);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main();
