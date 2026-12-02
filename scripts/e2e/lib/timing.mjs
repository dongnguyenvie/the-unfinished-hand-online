// Where a run's time goes (docs/debug-kit.md "Run timing"): named phases, in order, printed at the end of a run and
// written to the report. A phase is timed with `time(name, fn)` or added by hand with `add(name, ms, note)`.
export class Timings {
  constructor() {
    /** @type {{ name: string, ms: number, note: string, sub: boolean }[]} */
    this.rows = [];
    this.startedAt = Date.now();
  }

  /** `sub`: part of the phase above it (listed, not added to the total). */
  add(name, ms, note = '', sub = false) {
    const row = this.rows.find((r) => r.name === name);
    if (row) {
      row.ms += ms;
      if (note) row.note = note;
    } else this.rows.push({ name, ms, note, sub });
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

  get totalMs() {
    return this.rows.reduce((n, r) => (r.sub ? n : n + r.ms), 0);
  }

  /** `3.2 s`, or `0.4 s`. */
  static secs(ms) {
    return `${(ms / 1000).toFixed(1)} s`;
  }

  /** Lines for the console. */
  text() {
    const w = Math.max(...this.rows.map((r) => r.name.length), 5);
    return [
      ...this.rows.map(
        (r) =>
          `  ${(r.sub ? `  of which ${r.name}` : r.name).padEnd(w + 10)}  ${Timings.secs(r.ms).padStart(8)}${r.note ? `  ${r.note}` : ''}`,
      ),
      `  ${'total'.padEnd(w + 10)}  ${Timings.secs(this.totalMs).padStart(8)}`,
    ];
  }

  /** A markdown table for the report. */
  markdown() {
    return [
      '| Phase | Time | Note |',
      '| ----- | ---- | ---- |',
      ...this.rows.map((r) => `| ${r.sub ? '&nbsp;&nbsp;of which ' : ''}${r.name} | ${Timings.secs(r.ms)} | ${r.note} |`),
      `| **total** | **${Timings.secs(this.totalMs)}** | |`,
    ].join('\n');
  }

  /** Plain object, for `timings.json`. */
  toJSON() {
    return Object.fromEntries(this.rows.map((r) => [r.name, Math.round(r.ms)]));
  }
}
