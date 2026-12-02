// Where a run's time goes (docs/debug-kit.md "Run timing"): named phases, in order, printed at the end of a run and
// written to the report (`timings.json` beside it). A phase is timed with `time(name, fn)`, `span(name)` or added by
// hand with `add(name, ms)`. A `sub` phase runs inside the phase above it or beside its siblings (start-up runs the
// containers, the Rust build and vite side by side), so it is listed and not added to anything; `total` is the wall
// clock from the run's first line to its last.
export class Timings {
  constructor() {
    /** @type {{ name: string, ms: number, note: string, sub: boolean }[]} */
    this.rows = [];
    this.startedAt = Date.now();
  }

  /** Adds `ms` to the phase `name` (a second call adds up: a flow signs in several players). */
  add(name, ms, note = '', sub = false) {
    const row = this.rows.find((r) => r.name === name);
    if (row) {
      row.ms += ms;
      if (note) row.note = note;
    } else this.rows.push({ name, ms, note, sub });
  }

  /** Starts a phase now; the returned function ends it. Its row comes first, ahead of the phases inside it. */
  span(name, note = '') {
    const t0 = Date.now();
    this.add(name, 0, note);
    return () => this.add(name, Date.now() - t0);
  }

  /** Runs `fn`, adds its wall time under `name` (also when it throws), returns its result. */
  async time(name, fn, note = '', sub = false) {
    const t0 = Date.now();
    try {
      return await fn();
    } finally {
      this.add(name, Date.now() - t0, note, sub);
    }
  }

  /** Wall time since the run began. */
  get totalMs() {
    return Date.now() - this.startedAt;
  }

  /** `3.2 s`. */
  static secs(ms) {
    return `${(ms / 1000).toFixed(1)} s`;
  }

  /** Lines for the console. */
  text() {
    const label = (r) => (r.sub ? `  - ${r.name}` : r.name);
    const w = Math.max(...this.rows.map((r) => label(r).length), 5);
    return [
      ...this.rows.map(
        (r) => `  ${label(r).padEnd(w)}  ${Timings.secs(r.ms).padStart(8)}${r.note ? `  ${r.note}` : ''}`,
      ),
      `  ${'total'.padEnd(w)}  ${Timings.secs(this.totalMs).padStart(8)}`,
    ];
  }

  /** A markdown table for the report. */
  markdown() {
    return [
      '| Phase | Time | Note |',
      '| ----- | ---- | ---- |',
      ...this.rows.map((r) => `| ${r.sub ? '&nbsp;&nbsp;- ' : ''}${r.name} | ${Timings.secs(r.ms)} | ${r.note} |`),
      `| **total** | **${Timings.secs(this.totalMs)}** | |`,
    ].join('\n');
  }

  /** Whole milliseconds by phase, for `timings.json`. */
  toJSON() {
    return { ...Object.fromEntries(this.rows.map((r) => [r.name, Math.round(r.ms)])), total: Math.round(this.totalMs) };
  }
}
