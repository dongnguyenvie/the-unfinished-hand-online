// The markdown report of a run: one row per step (ok, fail, skipped, note) with its screenshot, and the log tails
// when something failed. Written to docs/playtest/runs/<flow>/report.md next to numbered screenshots.
import { appendFileSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export class Report {
  constructor({ flow, dir, title }) {
    this.flow = flow;
    this.dir = dir;
    this.title = title;
    this.rows = [];
    this.notes = [];
    this.shots = 0;
    this.startedAt = new Date();
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dir, { recursive: true });
  }

  /** The next screenshot path (`03-name.jpg`) and its name for the report. */
  nextShot(label) {
    this.shots += 1;
    const file = `${String(this.shots).padStart(2, '0')}-${label.replace(/[^a-z0-9]+/gi, '-').toLowerCase()}.jpg`;
    return { file, path: join(this.dir, file) };
  }

  add(status, name, detail = '', shots = [], ms = undefined) {
    this.rows.push({ status, name, detail, shots, ms });
    const mark = { ok: 'ok', fail: 'FAIL', skip: 'skipped', gap: 'GAP' }[status] ?? status;
    const took = ms === undefined ? '' : ` (${(ms / 1000).toFixed(1)} s)`;
    console.log(`  [${mark}] ${name}${took}${detail ? ` - ${detail.split('\n')[0]}` : ''}`);
  }

  note(text) {
    this.notes.push(text);
  }

  get failed() {
    return this.rows.some((r) => r.status === 'fail');
  }

  /** Where the run's time went, appended after the teardown (`stack`: start-up and teardown, `flow`: this flow's). */
  writeTiming({ stack, flow, shared = '' }) {
    const lines = [
      '',
      '## Run timing',
      '',
      `Stack${shared}:`,
      '',
      stack.markdown(),
      '',
      'This flow:',
      '',
      flow.markdown(),
      '',
    ];
    appendFileSync(join(this.dir, 'report.md'), `${lines.join('\n')}\n`);
  }

  write({ stack, error, logs = {}, extra = '', headed = false }) {
    const verdict =
      this.failed || error ? 'FAILED' : this.rows.some((r) => r.status === 'gap') ? 'passed with gaps' : 'passed';
    const secs = ((Date.now() - this.startedAt.getTime()) / 1000).toFixed(0);
    const lines = [
      `# e2e flow \`${this.flow}\`: ${verdict}`,
      '',
      `${this.title}`,
      '',
      `Run ${this.startedAt.toISOString()}, ${secs} s, by \`pnpm e2e ${this.flow}\` ([docs/debug-kit.md](../../../debug-kit.md)). ` +
        `Stack: ${stack?.services ?? 'Postgres and Redis containers'}, ` +
        '`rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, ' +
        `${headed ? 'headed' : 'headless'} Chrome.`,
      '',
      '| # | Step | Result | Time | Detail |',
      '| - | ---- | ------ | ---- | ------ |',
    ];
    this.rows.forEach((r, i) => {
      const res = { ok: 'ok', fail: '**FAIL**', skip: 'skipped', gap: '**gap**' }[r.status] ?? r.status;
      const shots = r.shots.map((s) => `[${s.slice(0, 2)}](${s})`).join(' ');
      const detail = `${r.detail.replace(/\n+/g, ' ').replace(/\|/g, '\\|')}${shots ? ` (${shots})` : ''}`.trim();
      const took = r.ms === undefined ? '' : `${(r.ms / 1000).toFixed(1)} s`;
      lines.push(`| ${i + 1} | ${r.name} | ${res} | ${took} | ${detail} |`);
    });
    if (this.notes.length) lines.push('', '## Notes', '', ...this.notes.map((n) => `- ${n}`));
    if (extra) lines.push('', extra);
    const shotFiles = this.rows.flatMap((r) => r.shots);
    if (shotFiles.length) {
      lines.push('', '## Screenshots', '');
      for (const f of shotFiles) lines.push(`![${f}](${f})`, '');
    }
    if (error) lines.push('## Error', '', '```', String(error.stack ?? error), '```', '');
    for (const [name, text] of Object.entries(logs)) {
      if (text) lines.push(`## Log tail: ${name}`, '', '```', text.trim(), '```', '');
    }
    if (stack) lines.push('', `Ports: web ${stack.ports.web}, api ${stack.ports.api}, game ${stack.ports.game}.`, '');
    writeFileSync(join(this.dir, 'report.md'), `${lines.join('\n')}\n`);
    return verdict;
  }
}
