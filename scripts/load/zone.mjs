// `pnpm load:zone` (mmo.md T2): the zone load test on this machine. It starts the throwaway stack of `pnpm e2e`
// (scripts/e2e/lib/stack.mjs: Postgres and Redis containers, the API and the game server built with the debug kit)
// in optimized builds and without vite, runs `rb_bin_loadbot --scenario zone` against it, and around the bots'
// measuring window samples what they cannot see:
//
// - the game node's /metrics (shard tick step, publish and lateness quantiles, zone room step, bytes out, drops);
// - CPU and resident memory of the game server, the API and the bots (`ps`), and of the containers (`docker stats`);
// - Redis (`INFO stats`, `INFO commandstats`) and Postgres (`pg_stat_database`, `pg_stat_user_tables`) deltas.
//
// The result is `docs/playtest/runs/load-zone/<label>/{report.json,report.md,loadbot.json}`; the service logs stay in
// node_modules/.cache/load-zone/<run id>/.
// Every option after `--` goes to the load bot (`rb_bin_loadbot --help`), e.g.
//   pnpm load:zone -- --bots 200 --zones 0:0,1:0 --duration 120s
// Own options: `--label NAME`, `--reuse-build` (skip cargo), `--sample-every MS` (default 2000).
import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import { join } from 'node:path';

import { ROOT, Stack, sleep } from '../e2e/lib/stack.mjs';

const RUST = join(ROOT, 'apps/rust-api');

function parseArgs(argv) {
  const o = { label: 'default', reuseBuild: false, sampleEvery: 2000, bot: [] };
  const dash = argv.indexOf('--');
  const own = dash < 0 ? argv : argv.slice(0, dash);
  o.bot = dash < 0 ? [] : argv.slice(dash + 1);
  for (let i = 0; i < own.length; i++) {
    const a = own[i];
    if (a === '--label') o.label = own[++i];
    else if (a === '--reuse-build') o.reuseBuild = true;
    else if (a === '--sample-every') o.sampleEvery = Number(own[++i]);
    else if (a === '-h' || a === '--help') {
      console.log('pnpm load:zone [--label NAME] [--reuse-build] [--sample-every MS] [-- loadbot options]');
      process.exit(0);
    } else throw new Error(`unknown option ${a}`);
  }
  return o;
}

const sh = (cmd, args) => spawnSync(cmd, args, { encoding: 'utf8' });

/** Prometheus text → `{ 'name{labels}': value }`. */
function parseMetrics(text) {
  const out = {};
  for (const line of text.split('\n')) {
    if (!line || line.startsWith('#')) continue;
    const i = line.lastIndexOf(' ');
    out[line.slice(0, i)] = Number(line.slice(i + 1));
  }
  return out;
}

async function scrape(url) {
  try {
    const r = await fetch(url);
    return r.ok ? parseMetrics(await r.text()) : null;
  } catch {
    return null;
  }
}

/** `%cpu` and RSS (KB) of the pids, one `ps` call. */
function psSample(pids) {
  const list = Object.values(pids).filter(Boolean);
  if (!list.length) return {};
  const r = sh('ps', ['-o', 'pid=,%cpu=,rss=', '-p', list.join(',')]);
  const by = {};
  for (const line of r.stdout.trim().split('\n')) {
    const [pid, cpu, rss] = line.trim().split(/\s+/).map(Number);
    by[pid] = { cpu, rssMb: rss / 1024 };
  }
  const out = {};
  for (const [name, pid] of Object.entries(pids)) if (by[pid]) out[name] = by[pid];
  return out;
}

/** `docker stats` of the containers: CPU % and memory MB. */
function dockerSample(names) {
  const r = sh('docker', ['stats', '--no-stream', '--format', '{{.Name}}\t{{.CPUPerc}}\t{{.MemUsage}}', ...names]);
  const out = {};
  for (const line of r.stdout.trim().split('\n')) {
    const [name, cpu, mem] = line.split('\t');
    if (!name) continue;
    const m = /([\d.]+)\s*([KMG]i?B)/.exec(mem ?? '');
    const scale = { KiB: 1 / 1024, KB: 1 / 1000, MiB: 1, MB: 1, GiB: 1024, GB: 1000 }[m?.[2]] ?? 1;
    out[name] = { cpu: Number.parseFloat(cpu), memMb: m ? Number(m[1]) * scale : 0 };
  }
  return out;
}

function redisInfo(container) {
  const r = sh('docker', ['exec', container, 'redis-cli', 'INFO', 'all']);
  const out = {};
  for (const line of r.stdout.split('\n')) {
    const m = /^([a-z_]+|cmdstat_[a-z_|]+):(.*)\r?$/.exec(line.trim());
    if (!m) continue;
    if (m[1].startsWith('cmdstat_')) {
      const calls = /calls=(\d+)/.exec(m[2]);
      const usec = /usec=(\d+)/.exec(m[2]);
      out[m[1]] = { calls: Number(calls?.[1] ?? 0), usec: Number(usec?.[1] ?? 0) };
    } else if (/^\d+(\.\d+)?$/.test(m[2])) out[m[1]] = Number(m[2]);
  }
  return out;
}

function psql(container, sql) {
  const r = sh('docker', ['exec', container, 'psql', '-U', 'postgres', '-At', '-F', '\t', '-c', sql]);
  return r.stdout
    .trim()
    .split('\n')
    .filter(Boolean)
    .map((l) => l.split('\t'));
}

function pgStats(container) {
  const [db] = psql(
    container,
    "select xact_commit, xact_rollback, tup_returned, tup_fetched, tup_inserted, tup_updated, tup_deleted, blks_read, blks_hit from pg_stat_database where datname = 'postgres'",
  );
  const keys = ['commits', 'rollbacks', 'returned', 'fetched', 'inserted', 'updated', 'deleted', 'blksRead', 'blksHit'];
  const out = { db: Object.fromEntries(keys.map((k, i) => [k, Number(db?.[i] ?? 0)])), tables: {} };
  for (const [name, ins, upd, del, seq, idx] of psql(
    container,
    'select relname, n_tup_ins, n_tup_upd, n_tup_del, seq_scan, coalesce(idx_scan, 0) from pg_stat_user_tables',
  )) {
    out.tables[name] = { ins: +ins, upd: +upd, del: +del, seq: +seq, idx: +idx };
  }
  return out;
}

const round = (v, d = 1) => Math.round(v * 10 ** d) / 10 ** d;
const median = (a) => {
  if (!a.length) return 0;
  const s = [...a].sort((x, y) => x - y);
  return s[Math.floor(s.length / 2)];
};

/** Per-series over the window's samples: the median and the worst. */
function seriesStats(samples, key) {
  const v = samples.map((s) => s[key]).filter((x) => Number.isFinite(x));
  return v.length ? { median: median(v), max: Math.max(...v), n: v.length } : null;
}

function summarizeMetrics(samples, first, last, seconds) {
  const keys = new Set(samples.flatMap((s) => Object.keys(s)));
  const pick = (re) => [...keys].filter((k) => re.test(k)).sort();
  const out = { quantiles: {}, rates: {}, gauges: {} };
  for (const k of pick(/^(game_tick_(step|publish|lateness)_us|game_room_step_us)\{.*quantile/)) {
    const st = seriesStats(samples, k);
    // An idle shard reports 0 in every sample: leave it out.
    if (st && st.max > 0) out.quantiles[k] = st;
  }
  for (const k of pick(/_total(\{|$)/)) {
    const d = (last[k] ?? 0) - (first[k] ?? 0);
    if (d) out.rates[k] = { delta: d, perS: round(d / seconds, 2) };
  }
  // Counters that must stay at 0 (or near it): name the ones that did, so an absent row reads as 0.
  const watched = [
    'game_arena_grew_total',
    'game_outbox_drops_total',
    'game_kicks_total',
    'game_ticks_dropped_total',
    'game_room_panics_total',
    'game_input_overflow_total',
  ];
  out.zero = watched.filter((w) => ![...Object.keys(out.rates)].some((k) => k === w || k.startsWith(`${w}{`)));
  for (const k of pick(/^(game_players|game_rooms|zone_rooms|game_sessions)(\{|$)/)) {
    const st = seriesStats(samples, k);
    if (st && st.max > 0) out.gauges[k] = st;
  }
  return out;
}

function delta(a, b) {
  const out = {};
  for (const [k, v] of Object.entries(b)) {
    if (typeof v === 'number') out[k] = v - (a[k] ?? 0);
    else if (v && typeof v === 'object') out[k] = delta(a[k] ?? {}, v);
  }
  return out;
}

async function main() {
  const o = parseArgs(process.argv.slice(2));
  const runId = `load-${randomBytes(3).toString('hex')}`;
  const dir = join(ROOT, 'docs/playtest/runs/load-zone', o.label);
  mkdirSync(dir, { recursive: true });
  const log = (m) => console.log(`[load:zone] ${m}`);
  if (process.env.E2E_DATABASE_URL || process.env.E2E_REDIS_URL) {
    // Redis and Postgres load come from `docker stats`, `INFO` and `pg_stat_*` of the run's own containers.
    throw new Error('pnpm load:zone needs its own containers: unset E2E_DATABASE_URL and E2E_REDIS_URL');
  }
  const env = {
    TRUST_PROXY_HOPS: '1',
    GAME_DEBUG_ZONE_SOFT_CAP: '100',
    LOG_LEVEL: 'warn',
    ...(process.platform === 'darwin' ? { GAME_SPIN_US: '6000' } : {}),
  };
  const logDir = join(ROOT, 'node_modules/.cache/load-zone', runId);
  const stack = new Stack({ runId, logDir, log, release: true, web: false, reuseBuild: o.reuseBuild, env });
  const stop = () => stack.stop();
  process.on('SIGINT', () => (stop(), process.exit(130)));
  process.on('SIGTERM', () => (stop(), process.exit(143)));
  try {
    await stack.start();
    if (!o.reuseBuild) {
      log('cargo build --release -p rb_bin_loadbot');
      stack.runLogged('cargo', ['build', '--release', '-p', 'rb_bin_loadbot'], { cwd: RUST }, 'build-loadbot');
    }
    const metricsUrl = `http://127.0.0.1:${stack.ports.admin}/metrics`;
    const [pgName, redisName] = stack.containerNames;
    const botJson = join(dir, 'loadbot.json');
    const botArgs = [
      '--scenario',
      'zone',
      '--api',
      stack.apiUrl,
      '--origin',
      stack.webUrl,
      '--content',
      join(ROOT, 'content/gen/content.bin'),
      '--report',
      botJson,
      ...o.bot,
    ];
    log(`rb_bin_loadbot ${botArgs.join(' ')}`);
    const bot = spawn(join(RUST, 'target/release/rb_bin_loadbot'), botArgs, {
      stdio: ['ignore', 'inherit', 'pipe'],
      env: { ...process.env, RUST_LOG: 'warn' },
    });
    const pids = { game: stack.pid('game'), api: stack.pid('api'), loadbot: bot.pid };
    let phase = 'setup';
    const samples = { setup: [], measure: [] };
    const res = { setup: [], measure: [] };
    let before;
    let after;
    let measureT0 = 0;
    let measureT1 = 0;
    const snapshot = async () => ({
      metrics: (await scrape(metricsUrl)) ?? {},
      redis: redisInfo(redisName),
      pg: pgStats(pgName),
      at: Date.now(),
    });
    bot.stderr.setEncoding('utf8');
    let botErr = '';
    bot.stderr.on('data', async (chunk) => {
      process.stderr.write(chunk);
      botErr += chunk;
      if (phase === 'setup' && chunk.includes('loadbot zone: measuring')) {
        phase = 'measure';
        measureT0 = Date.now();
        before = await snapshot();
      } else if (phase === 'measure' && chunk.includes('loadbot zone: measured')) {
        phase = 'done';
        measureT1 = Date.now();
        after = await snapshot();
      }
    });
    const exited = new Promise((r) => bot.once('exit', (code) => r(code)));
    let code = null;
    bot.once('exit', (c) => (code = c));
    while (code === null) {
      const t = Date.now();
      if (phase === 'setup' || phase === 'measure') {
        const m = await scrape(metricsUrl);
        if (m) samples[phase].push(m);
        res[phase].push({ ...psSample(pids), ...dockerSample([pgName, redisName]) });
      }
      const dead = stack.dead();
      if (dead) {
        bot.kill('SIGTERM');
        throw new Error(`a service exited during the run: ${dead}`);
      }
      await sleep(Math.max(0, o.sampleEvery - (Date.now() - t)));
    }
    await exited;
    if (!before || !after) throw new Error(`the bots did not finish a measuring window (exit ${code})\n${botErr}`);
    const seconds = (measureT1 - measureT0) / 1000;
    // The per-period histograms of /metrics lag a period: drop the first sample of the window.
    const win = samples.measure.slice(1);
    const resStats = {};
    for (const name of ['game', 'api', 'loadbot', pgName, redisName]) {
      const cpu = res.measure.map((s) => s[name]?.cpu).filter(Number.isFinite);
      const mem = res.measure.map((s) => s[name]?.rssMb ?? s[name]?.memMb).filter(Number.isFinite);
      const key = name === pgName ? 'postgres' : name === redisName ? 'redis' : name;
      resStats[key] = {
        cpuPctMedian: round(median(cpu)),
        cpuPctMax: round(Math.max(0, ...cpu)),
        memMbMedian: round(median(mem)),
        memMbMax: round(Math.max(0, ...mem)),
      };
    }
    const redisD = delta(before.redis, after.redis);
    const cmds = Object.entries(redisD)
      .filter(([k, v]) => k.startsWith('cmdstat_') && v.calls > 0)
      .map(([k, v]) => ({
        cmd: k.slice(8),
        perS: round(v.calls / seconds, 1),
        usecPerCall: round(v.usec / v.calls, 1),
      }))
      .sort((a, b) => b.perS - a.perS);
    const pgD = delta(before.pg, after.pg);
    const tables = Object.entries(pgD.tables ?? {})
      .map(([t, v]) => ({ table: t, ...v }))
      .filter((t) => t.ins || t.upd || t.del || t.seq || t.idx)
      .sort((a, b) => b.upd + b.ins - (a.upd + a.ins));
    const report = {
      label: o.label,
      machine: {
        cpu: os.cpus()[0]?.model,
        cores: os.cpus().length,
        memGb: round(os.totalmem() / 2 ** 30),
        os: `${os.type()} ${os.release()}`,
        platform: process.platform,
      },
      env,
      botArgs: o.bot,
      measuredS: round(seconds),
      loadbot: JSON.parse((await import('node:fs')).readFileSync(botJson, 'utf8')),
      game: summarizeMetrics(win, before.metrics, after.metrics, seconds),
      resources: resStats,
      redis: {
        opsPerS: round((redisD.total_commands_processed ?? 0) / seconds, 1),
        netInKbS: round((redisD.total_net_input_bytes ?? 0) / seconds / 1024, 1),
        netOutKbS: round((redisD.total_net_output_bytes ?? 0) / seconds / 1024, 1),
        commands: cmds.slice(0, 15),
      },
      postgres: {
        commitsPerS: round((pgD.db?.commits ?? 0) / seconds, 1),
        rowsPerS: {
          inserted: round((pgD.db?.inserted ?? 0) / seconds, 1),
          updated: round((pgD.db?.updated ?? 0) / seconds, 1),
          deleted: round((pgD.db?.deleted ?? 0) / seconds, 1),
          fetched: round((pgD.db?.fetched ?? 0) / seconds, 1),
        },
        tables: tables.slice(0, 12),
      },
      exit: code,
    };
    writeFileSync(join(dir, 'report.json'), `${JSON.stringify(report, null, 2)}\n`);
    writeFileSync(join(dir, 'report.md'), markdown(report));
    log(`report: ${join(dir, 'report.md')} (logs: ${logDir})`);
    process.exitCode = code ?? 1;
  } catch (e) {
    console.error(`[load:zone] ${e.stack ?? e}`);
    process.exitCode = 1;
  } finally {
    stop();
  }
}

function markdown(r) {
  const b = r.loadbot;
  const q = r.game.quantiles;
  const lines = [
    `# Zone load run \`${r.label}\``,
    '',
    `${r.machine.cpu}, ${r.machine.cores} cores, ${r.machine.memGb} GB, ${r.machine.os}. Bots: \`${r.botArgs.join(' ')}\`.`,
    `Measured ${r.measuredS} s after ${b.setup_s} s of setup. ${b.ready}/${b.bots} bots ready, ${b.instances} instances.`,
    '',
    '## Game node (per-period quantiles over the window: median / worst)',
    '',
    '| Series | median | worst |',
    '| --- | ---: | ---: |',
    ...Object.entries(q).map(([k, v]) => `| \`${k}\` | ${v?.median ?? '-'} | ${v?.max ?? '-'} |`),
    '',
    '| Counter | per s |',
    '| --- | ---: |',
    ...Object.entries(r.game.rates).map(([k, v]) => `| \`${k}\` | ${v.perS} |`),
    '',
    `Stayed at 0 on every shard: ${(r.game.zero ?? []).map((k) => `\`${k}\``).join(', ') || 'none'}.`,
    '',
    '## Clients',
    '',
    `- down ${b.per_client.down_bytes_s} B/s, up ${b.per_client.up_bytes_s} B/s per client; ${b.per_client.deltas_s} deltas/s, ${b.per_client.down_bytes_per_delta} B per delta`,
    `- rtt ms ${JSON.stringify(b.rtt_ms)}; delta gap ms ${JSON.stringify(b.delta_gap_ms)}`,
    `- transfers ${JSON.stringify(b.transfers)}, ms ${JSON.stringify(b.transfer_ms)}`,
    `- actions ${JSON.stringify(b.actions)}; chat ${JSON.stringify(b.chat)}; market ${JSON.stringify(b.market)}`,
    `- client ${JSON.stringify(b.client)}; disconnects ${JSON.stringify(b.disconnects)}; errors ${JSON.stringify(b.errors)}`,
    '',
    '## Resources (median / worst over the window)',
    '',
    '| Process | CPU % | MB |',
    '| --- | ---: | ---: |',
    ...Object.entries(r.resources).map(
      ([k, v]) => `| ${k} | ${v.cpuPctMedian} / ${v.cpuPctMax} | ${v.memMbMedian} / ${v.memMbMax} |`,
    ),
    '',
    '## Redis and Postgres',
    '',
    `- Redis ${r.redis.opsPerS} ops/s, in ${r.redis.netInKbS} KB/s, out ${r.redis.netOutKbS} KB/s; top: ${r.redis.commands
      .slice(0, 8)
      .map((c) => `${c.cmd} ${c.perS}/s`)
      .join(', ')}`,
    `- Postgres ${r.postgres.commitsPerS} commits/s, rows/s ${JSON.stringify(r.postgres.rowsPerS)}`,
    ...r.postgres.tables.map(
      (t) => `  - \`${t.table}\`: ins ${t.ins}, upd ${t.upd}, del ${t.del}, seq ${t.seq}, idx ${t.idx}`,
    ),
    '',
  ];
  return lines.join('\n');
}

await main();
