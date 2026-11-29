// `pnpm load:ramp`: the zone load test (`pnpm load:zone`) at a rising bot count, one fresh stack a step, until a
// server budget breaks. Each step is a normal `load:zone` run labelled `<prefix>-<bots>`; the ramp's table goes to
// `docs/playtest/runs/load-zone/<prefix>/ramp.{json,md}`.
//
//   pnpm load:ramp --prefix cap --steps 200,400,600,800,1000,1200 [--keep-going] [load:zone options] [-- loadbot options]
//
// `--steps` is the bot counts, `--prefix` the label (default `ramp`). It stops after the first step that breaks a
// budget, unless `--keep-going`. Every other option goes to `load:zone` (`--procs`, `--nice`, `--soft-cap`, `--zones-per-shard`,
// `--reuse-build` ...), and the options after `--` to every load bot (`--bots` is the ramp's).
//
// A broken budget (docs/performance.md, T2) is a server one: the busiest shard's zone room step p99 > 4 ms, publish
// p99 > 5 ms, tick lateness p99 > 100 µs, its loop busy more than 80 % of the time, a dropped tick or outbox frame,
// a bot disconnected or not ready. Late inputs and failed transfers are in the table but break nothing: they are
// the clients' side (docs/performance.md, "Capacity: measured").
import { spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

import { ROOT } from '../e2e/lib/stack.mjs';

const RUNS = join(ROOT, 'docs/playtest/runs/load-zone');

function parseArgs(argv) {
  const o = { prefix: 'ramp', steps: [], keepGoing: false, zone: [], bot: [] };
  const dash = argv.indexOf('--');
  const own = dash < 0 ? argv : argv.slice(0, dash);
  o.bot = dash < 0 ? [] : argv.slice(dash + 1);
  for (let i = 0; i < own.length; i++) {
    const a = own[i];
    if (a === '--prefix') o.prefix = own[++i];
    else if (a === '--steps') o.steps = own[++i].split(',').map(Number);
    else if (a === '--keep-going') o.keepGoing = true;
    else o.zone.push(a);
  }
  if (!o.steps.length || o.steps.some((n) => !(n > 0))) throw new Error('--steps N,N,... is required');
  if (o.bot.includes('--bots')) throw new Error("--bots is the ramp's: use --steps");
  return o;
}

/** The budgets a step breaks (empty: none). */
export function broken(s) {
  const out = [];
  if ((s.zoneStepP99Us?.median ?? 0) > 4000) out.push(`zone step p99 ${s.zoneStepP99Us.median} µs`);
  if ((s.publishP99Us?.median ?? 0) > 5000) out.push(`publish p99 ${s.publishP99Us.median} µs`);
  if ((s.latenessP99Us?.median ?? 0) > 100) out.push(`lateness p99 ${s.latenessP99Us.median} µs`);
  if (s.shardBusyPctMax > 80) out.push(`shard busy ${s.shardBusyPctMax} %`);
  if (s.ticksDroppedPerS > 0) out.push(`${s.ticksDroppedPerS} ticks dropped/s`);
  if (s.outboxDropsPerS > 0) out.push(`${s.outboxDropsPerS} outbox drops/s`);
  if (s.disconnects > 0) out.push(`${s.disconnects} disconnects`);
  if (s.ready < s.bots) out.push(`${s.bots - s.ready} bots not ready`);
  return out;
}

const COLUMNS = [
  ['bots', (r) => r.summary.bots],
  ['rooms', (r) => `${r.summary.zoneRooms} (≤${r.summary.roomsPerShardMax}/shard)`],
  ['step p99 µs', (r) => r.summary.zoneStepP99Us?.median],
  ['publish p99 µs', (r) => r.summary.publishP99Us?.median],
  ['lateness p99 µs', (r) => r.summary.latenessP99Us?.median],
  ['shard busy max %', (r) => r.summary.shardBusyPctMax],
  ['work cores', (r) => r.summary.workCores],
  ['game CPU %', (r) => r.resources.game.cpuPctWindow],
  ['game MB', (r) => r.resources.game.memMbMax],
  ['api CPU %', (r) => r.resources.api.cpuPctWindow],
  ['api MB', (r) => r.resources.api.memMbMax],
  ['pg CPU %', (r) => r.resources.postgres.cpuPctMedian],
  ['pg MB', (r) => r.resources.postgres.memMbMax],
  ['redis CPU %', (r) => r.resources.redis.cpuPctMedian],
  ['redis MB', (r) => r.resources.redis.memMbMax],
  ['bots CPU %', (r) => r.resources.loadbot.cpuPctWindow],
  ['egress KB/s', (r) => r.summary.egressKbS],
  ['ingress KB/s', (r) => r.summary.ingressKbS],
  ['down B/s/client', (r) => r.loadbot.per_client.down_bytes_s],
  ['pg commits/s', (r) => r.summary.pgCommitsPerS],
  ['pg ms/commit', (r) => r.summary.pgActiveMsPerCommit],
  ['redis cmd/s', (r) => r.summary.redisCmdPerS],
  ['redis µs/cmd', (r) => r.summary.redisUsecPerCall],
  ['redis p99 µs', (r) => r.summary.redisP99Usec],
  ['saves/s', (r) => r.summary.savesPerS],
  ['transfers', (r) => `${r.summary.transfers.done}/${r.summary.transfers.done + r.summary.transfers.failed}`],
  ['transfer p99 ms', (r) => r.summary.transferMs?.p99],
  ['drops/s (tick, outbox)', (r) => `${r.summary.ticksDroppedPerS}, ${r.summary.outboxDropsPerS}`],
  ['late inputs/s', (r) => r.summary.inputLatePerS],
  ['bot wake late p99 ms', (r) => r.loadbot.wake_late_ms?.p99],
  [
    'deltas with lead < 0 %',
    (r) =>
      r.loadbot.lead_ms ? Math.round((r.loadbot.lead_negative / r.loadbot.lead_ms.count) * 1000) / 10 : undefined,
  ],
  ['disconnects', (r) => r.summary.disconnects],
];

/** `ramp.json` and `ramp.md` of the steps so far. */
export function writeRamp(dir, o, rows) {
  const done = rows.filter((r) => r.report);
  const first = done[0]?.report;
  writeFileSync(
    join(dir, 'ramp.json'),
    `${JSON.stringify(
      {
        machine: first?.machine,
        env: first?.env,
        botArgs: o.bot,
        steps: rows.map((r) => ({
          bots: r.bots,
          label: r.label,
          broken: r.broken,
          failed: r.failed,
          summary: r.report?.summary,
          resources: r.report?.resources,
        })),
      },
      null,
      2,
    )}\n`,
  );
  const md = [
    `# Zone load ramp: ${o.prefix}`,
    '',
    first
      ? `${first.machine.cpu}, ${first.machine.cores} cores, ${first.machine.memGb} GB, ${first.machine.os}. Each step is its own \`pnpm load:zone\` run (\`${o.prefix}-<bots>/report.md\`): ${first.measuredS} s measured, load bots \`${o.bot.join(' ')}\`, env \`${Object.entries(
          first.env,
        )
          .map(([k, v]) => `${k}=${v}`)
          .join(' ')}\`.`
      : 'No step finished.',
    '',
    '| ' + ['', ...done.map((r) => String(r.bots))].join(' | ') + ' |',
    '| ' + ['---', ...done.map(() => '---:')].join(' | ') + ' |',
    ...COLUMNS.slice(1).map(
      ([name, f]) => '| ' + [name, ...done.map((r) => String(f(r.report) ?? '–'))].join(' | ') + ' |',
    ),
    '',
    ...rows.map((r) =>
      r.failed
        ? `- ${r.bots}: ${r.failed}`
        : `- ${r.bots}: ${r.broken.length ? `**broke**: ${r.broken.join('; ')}` : 'within budget'}`,
    ),
    '',
  ].join('\n');
  writeFileSync(join(dir, 'ramp.md'), md);
}

function main() {
  const o = parseArgs(process.argv.slice(2));
  const dir = join(RUNS, o.prefix);
  mkdirSync(dir, { recursive: true });
  const rows = [];
  // The first step builds (unless `--reuse-build`), the others reuse it.
  let reuse = o.zone.includes('--reuse-build');
  const zone = o.zone.filter((a) => a !== '--reuse-build');
  for (const n of o.steps) {
    const label = `${o.prefix}-${n}`;
    const args = ['scripts/load/zone.mjs', '--label', label, ...zone, ...(reuse ? ['--reuse-build'] : [])];
    console.error(`[load:ramp] ${n} bots: node ${args.join(' ')} -- --bots ${n} ${o.bot.join(' ')}`);
    const r = spawnSync('node', [...args, '--', '--bots', String(n), ...o.bot], { cwd: ROOT, stdio: 'inherit' });
    reuse = true;
    if (r.status !== 0) {
      rows.push({ bots: n, label, failed: `load:zone exited ${r.status}` });
      console.error(`[load:ramp] ${n} bots: load:zone exited ${r.status}`);
      writeRamp(dir, o, rows);
      break;
    }
    const rep = JSON.parse(readFileSync(join(RUNS, label, 'report.json'), 'utf8'));
    const why = broken(rep.summary);
    rows.push({ bots: n, label, broken: why, report: rep });
    console.error(`[load:ramp] ${n} bots: ${why.length ? `broke: ${why.join('; ')}` : 'within budget'}`);
    // After every step, so a ramp stopped part way keeps the steps it finished.
    writeRamp(dir, o, rows);
    if (why.length && !o.keepGoing) break;
  }
  console.error(`[load:ramp] ${join(dir, 'ramp.md')}`);
}

// Run as a script; imported (`writeRamp`, `broken`), it does nothing.
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main();
