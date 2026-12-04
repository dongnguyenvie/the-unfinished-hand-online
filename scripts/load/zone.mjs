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
// Own options: `--label NAME`, `--reuse-build` (skip cargo), `--sample-every MS` (default 2000),
// `--procs N` (split `--bots` over N load bot processes, default 1), `--nice N` (their priority, default 0; each runs
// under `nice` in its own process group. On macOS a niced process's timers fire late, and its bots' inputs with
// them: docs/performance.md, "Capacity: measured"), `--soft-cap N` (the zone instance
// soft cap, default 100; 0 keeps the production rule, two thirds of the slots), `--zones-per-shard N` (the node's
// `GAME_ZONES_PER_SHARD`, default unset: 4 zone rooms a shard), `--wanderers N` (also run `rb_bin_wanderers` with
// `WANDERERS_MAX=N`, 2 a zone, on short periods, and start the window once they are in: their cost, mmo.md §11.7).
// The load bots run with `--go-stdin`: the script starts their warmup together, so they measure one window.
import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import { join } from 'node:path';

import { ROOT, Stack, sleep } from '../e2e/lib/stack.mjs';

const RUST = join(ROOT, 'apps/rust-api');

function parseArgs(argv) {
  const o = {
    label: 'default',
    reuseBuild: false,
    sampleEvery: 2000,
    procs: 1,
    nice: 0,
    softCap: 100,
    zonesPerShard: 0,
    wanderers: 0,
    bot: [],
  };
  const dash = argv.indexOf('--');
  const own = dash < 0 ? argv : argv.slice(0, dash);
  o.bot = dash < 0 ? [] : argv.slice(dash + 1);
  for (let i = 0; i < own.length; i++) {
    const a = own[i];
    if (a === '--label') o.label = own[++i];
    else if (a === '--reuse-build') o.reuseBuild = true;
    else if (a === '--sample-every') o.sampleEvery = Number(own[++i]);
    else if (a === '--procs') o.procs = Math.max(1, Number(own[++i]));
    else if (a === '--nice') o.nice = Number(own[++i]);
    else if (a === '--soft-cap') o.softCap = Number(own[++i]);
    else if (a === '--zones-per-shard') o.zonesPerShard = Number(own[++i]);
    else if (a === '--wanderers') o.wanderers = Number(own[++i]);
    else if (a === '-h' || a === '--help') {
      console.log(
        'pnpm load:zone [--label NAME] [--reuse-build] [--sample-every MS] [--procs N] [--nice N] [--soft-cap N] [--zones-per-shard N] [--wanderers N] [-- loadbot options]',
      );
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

/** `ps` cumulative CPU time (`[[dd-]hh:]mm:ss[.cc]`) in seconds. */
function cpuSeconds(t) {
  const [days, rest] = t.includes('-') ? t.split('-') : ['0', t];
  return rest.split(':').reduce((acc, x) => acc * 60 + Number(x), 0) + Number(days) * 86_400;
}

/** `%cpu`, RSS (KB) and cumulative CPU seconds of the pids, one `ps` call. */
function psSample(pids) {
  const list = Object.values(pids).filter(Boolean);
  if (!list.length) return {};
  const r = sh('ps', ['-o', 'pid=,%cpu=,rss=,time=', '-p', list.join(',')]);
  const by = {};
  for (const line of r.stdout.trim().split('\n')) {
    const [pid, cpu, rss, time] = line.trim().split(/\s+/);
    // An exited process not yet reaped (a zombie) shows 0 RSS and 0 CPU time: it is gone.
    if (!time || Number(rss) === 0) continue;
    by[Number(pid)] = { cpu: Number(cpu), rssMb: Number(rss) / 1024, cpuS: cpuSeconds(time) };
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
    const lat = /^latency_percentiles_usec_([a-z_|]+)$/.exec(m[1]);
    if (lat) {
      // Redis 7 `INFO latencystats`: p50=…,p99=…,p99.9=… µs since the last `CONFIG RESETSTAT`.
      out[`lat_${lat[1]}`] = Object.fromEntries(
        m[2].split(',').map((kv) => {
          const [k, v] = kv.split('=');
          return [k, Number(v)];
        }),
      );
    } else if (m[1].startsWith('cmdstat_')) {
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
    "select xact_commit, xact_rollback, tup_returned, tup_fetched, tup_inserted, tup_updated, tup_deleted, blks_read, blks_hit, active_time from pg_stat_database where datname = 'postgres'",
  );
  const keys = [
    'commits',
    'rollbacks',
    'returned',
    'fetched',
    'inserted',
    'updated',
    'deleted',
    'blksRead',
    'blksHit',
    'activeMs',
  ];
  const out = { db: Object.fromEntries(keys.map((k, i) => [k, Number(db?.[i] ?? 0)])), tables: {} };
  for (const [name, ins, upd, del, seq, idx] of psql(
    container,
    'select relname, n_tup_ins, n_tup_upd, n_tup_del, seq_scan, coalesce(idx_scan, 0) from pg_stat_user_tables',
  )) {
    out.tables[name] = { ins: +ins, upd: +upd, del: +del, seq: +seq, idx: +idx };
  }
  return out;
}

/** The statements of the window (`pg_stat_statements`, reset at its start): the totals and the costliest. */
function pgStatements(container) {
  const [tot] = psql(
    container,
    "select coalesce(sum(calls), 0), coalesce(sum(total_exec_time), 0) from pg_stat_statements where query not like '%pg_stat%'",
  );
  const top = psql(
    container,
    "select calls, round(total_exec_time::numeric, 1), round(mean_exec_time::numeric, 3), round(max_exec_time::numeric, 2), regexp_replace(left(query, 90), '\\s+', ' ', 'g') from pg_stat_statements where query not like '%pg_stat%' order by total_exec_time desc limit 10",
  ).map(([calls, total, mean, max, query]) => ({ calls: +calls, totalMs: +total, meanMs: +mean, maxMs: +max, query }));
  const [commit] = psql(
    container,
    "select coalesce(sum(calls), 0), coalesce(sum(total_exec_time) / nullif(sum(calls), 0), 0), coalesce(max(max_exec_time), 0) from pg_stat_statements where upper(query) like 'COMMIT%'",
  );
  return {
    calls: Number(tot?.[0] ?? 0),
    totalMs: Number(tot?.[1] ?? 0),
    commit: { calls: Number(commit?.[0] ?? 0), meanMs: Number(commit?.[1] ?? 0), maxMs: Number(commit?.[2] ?? 0) },
    top,
  };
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

/** Splits `--bots N` over `procs` processes: each gets `--bots share --first offset`. */
function splitBots(args, procs) {
  const i = args.indexOf('--bots');
  const bots = i < 0 ? 100 : Number(args[i + 1]);
  const rest = i < 0 ? args : [...args.slice(0, i), ...args.slice(i + 2)];
  const out = [];
  let first = 0;
  for (let k = 0; k < procs; k++) {
    const n = Math.floor(bots / procs) + (k < bots % procs ? 1 : 0);
    if (n > 0) out.push({ bots: n, first, args: [...rest, '--bots', String(n), '--first', String(first)] });
    first += n;
  }
  return { bots, parts: out };
}

/** The load bot reports of the processes as one: counts add, per-client rates weigh by ready bots, quantiles are
 * the worst process's (histograms do not merge from JSON). */
function mergeBotReports(reps) {
  if (reps.length === 1) return reps[0];
  const sum = (f) => reps.reduce((a, r) => a + (f(r) ?? 0), 0);
  const ready = sum((r) => r.ready) || 1;
  const addObj = (key) => {
    const out = {};
    for (const r of reps)
      for (const [k, v] of Object.entries(r[key] ?? {})) if (typeof v === 'number') out[k] = (out[k] ?? 0) + v;
    return out;
  };
  const worst = (key) => {
    const qs = reps.map((r) => r[key]).filter(Boolean);
    if (!qs.length) return null;
    const out = {};
    for (const k of ['count', 'p50', 'p90', 'p99', 'max'])
      out[k] = k === 'count' ? qs.reduce((a, q) => a + q.count, 0) : Math.max(...qs.map((q) => q[k]));
    return out;
  };
  const weighted = (k) => Math.round((sum((r) => r.per_client[k] * r.ready) / ready) * 10) / 10;
  const errors = {};
  for (const r of reps)
    for (const [k, v] of Object.entries(r.errors ?? {}))
      errors[k] = { count: (errors[k]?.count ?? 0) + v.count, first: errors[k]?.first ?? v.first };
  const roles = {};
  for (const r of reps)
    for (const [zone, v] of Object.entries(r.roles ?? {}))
      for (const [k, n] of Object.entries(v)) (roles[zone] ??= {})[k] = (roles[zone]?.[k] ?? 0) + n;
  const totalDown = sum((r) => r.total.down_bytes_s);
  const deltas = sum((r) => r.per_client.deltas_s * r.ready * r.measured_s);
  return {
    scenario: 'zone',
    procs: reps.length,
    bots: sum((r) => r.bots),
    ready: sum((r) => r.ready),
    failed: sum((r) => r.failed),
    zones: reps[0].zones,
    away: reps[0].away,
    roles,
    // Each process counts the instances its bots saw: the most of any is a floor (the server's gauge is exact).
    instances: Math.max(...reps.map((r) => r.instances)),
    setup_s: Math.max(...reps.map((r) => r.setup_s)),
    measured_s: Math.min(...reps.map((r) => r.measured_s)),
    setup_worst_ms: Object.fromEntries(
      Object.keys(reps[0].setup_worst_ms).map((k) => [k, Math.max(...reps.map((r) => r.setup_worst_ms[k]))]),
    ),
    per_client: {
      down_bytes_s: Math.round(weighted('down_bytes_s')),
      up_bytes_s: Math.round(weighted('up_bytes_s')),
      down_msgs_s: weighted('down_msgs_s'),
      deltas_s: weighted('deltas_s'),
      down_bytes_per_delta: deltas > 0 ? Math.round((totalDown * reps[0].measured_s) / deltas) : 0,
    },
    total: { down_bytes_s: totalDown, up_bytes_s: sum((r) => r.total.up_bytes_s) },
    rtt_ms: worst('rtt_ms'),
    delta_gap_ms: worst('delta_gap_ms'),
    transfer_ms: worst('transfer_ms'),
    transfers: addObj('transfers'),
    actions: addObj('actions'),
    chat: addObj('chat'),
    market: addObj('market'),
    debug_ops: addObj('debug_ops'),
    client: {
      ...addObj('client'),
      max_entities_in_view: Math.max(...reps.map((r) => r.client.max_entities_in_view)),
    },
    disconnects: addObj('disconnects'),
    lost_in_setup: sum((r) => r.lost_in_setup),
    reentered: sum((r) => r.reentered),
    errors,
  };
}

/** Per shard `{ shard: value }` of a labelled series name. */
function byShard(obj, name, pick) {
  const out = {};
  for (const [k, v] of Object.entries(obj)) {
    const m = new RegExp(`^${name}\\{shard="(\\d+)"(.*)\\}$`).exec(k);
    if (m) {
      const r = pick(v, m[2]);
      if (r !== undefined) out[m[1]] = r;
    }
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
    ...(o.softCap > 0 ? { GAME_DEBUG_ZONE_SOFT_CAP: String(o.softCap) } : {}),
    ...(o.zonesPerShard > 0 ? { GAME_ZONES_PER_SHARD: String(o.zonesPerShard) } : {}),
    LOG_LEVEL: 'warn',
    ...(process.platform === 'darwin' ? { GAME_SPIN_US: '6000' } : {}),
    ...(o.wanderers > 0 ? { WANDERERS_KEY: randomBytes(24).toString('hex') } : {}),
  };
  const logDir = join(ROOT, 'node_modules/.cache/load-zone', runId);
  const pgArgs = ['-c', 'shared_preload_libraries=pg_stat_statements', '-c', 'pg_stat_statements.track=all'];
  const stack = new Stack({ runId, logDir, log, release: true, web: false, reuseBuild: o.reuseBuild, env, pgArgs });
  const bots = [];
  const killBots = () => {
    for (const b of bots)
      if (b.code === null) {
        try {
          process.kill(-b.p.pid, 'SIGTERM');
        } catch {
          /* gone */
        }
      }
  };
  const stop = () => (killBots(), stack.stop());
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
    psql(pgName, 'create extension if not exists pg_stat_statements');
    const { bots: botCount, parts } = splitBots(o.bot, o.procs);
    for (const [k, part] of parts.entries()) {
      const report = join(dir, parts.length > 1 ? `loadbot-${k}.json` : 'loadbot.json');
      const args = [
        '--scenario',
        'zone',
        '--api',
        stack.apiUrl,
        '--origin',
        stack.webUrl,
        '--content',
        join(ROOT, 'content/gen/content.bin'),
        '--report',
        report,
        '--go-stdin',
        ...part.args,
      ];
      log(`loadbot ${k}: nice -n ${o.nice} rb_bin_loadbot ${args.join(' ')}`);
      // Its own process group (`detached`), so a stop kills every bot thread with it.
      const [cmd, ...cmdArgs] = ['nice', '-n', String(o.nice), join(RUST, 'target/release/rb_bin_loadbot'), ...args];
      const p = spawn(cmd, cmdArgs, {
        stdio: ['pipe', 'inherit', 'pipe'],
        env: { ...process.env, RUST_LOG: 'warn' },
        detached: true,
      });
      const b = { p, k, report, code: null, state: 'setup', err: '' };
      p.once('exit', (c) => (b.code = c ?? 1));
      p.stderr.setEncoding('utf8');
      bots.push(b);
    }
    if (o.wanderers > 0) {
      // The bots are the real players the wanderers come to (their demand). Chat every 20 s, not 180: a worst case.
      const n = String(o.wanderers);
      log(`wanderers: WANDERERS_MAX=${n}`);
      stack.startWanderers('wanderers', {
        LOG_LEVEL: 'info',
        WANDERERS_ENABLED: 'true',
        // The numbers are the wanderers' alone, as before the Scrapers (§11.9).
        SCRAPERS_ENABLED: 'false',
        WANDERERS_MAX: n,
        WANDERERS_PER_ZONE: '2',
        WANDERERS_PER_ZONE_MIN: '1',
        WANDERERS_POLL_S: '3',
        WANDERERS_CHAT_EVERY_S: '20',
      });
    }
    const wanderersIn = () =>
      o.wanderers > 0
        ? stack
            .logTail('wanderers', 100_000)
            .split('\n')
            .filter((l) => l.includes('wanderer: enters')).length
        : 0;
    const pids = {
      game: stack.pid('game'),
      api: stack.pid('api'),
      ...(o.wanderers > 0 ? { wanderers: stack.pid('wanderers') } : {}),
    };
    for (const b of bots) pids[`loadbot${b.k}`] = b.p.pid;
    let phase = 'setup';
    const samples = { setup: [], measure: [] };
    const res = { setup: [], measure: [] };
    let before;
    let after;
    let measureT0 = 0;
    let measureT1 = 0;
    // `ps` first: a bot process may exit soon after its "measured" line.
    const snapshot = async () => ({
      ps: psSample(pids),
      metrics: (await scrape(metricsUrl)) ?? {},
      redis: redisInfo(redisName),
      pg: pgStats(pgName),
      at: Date.now(),
    });
    const onLine = async (b, chunk) => {
      process.stderr.write(chunk);
      b.err += chunk;
      if (chunk.includes('waiting for go')) b.state = 'ready';
      if (chunk.includes('loadbot zone: measuring')) b.state = 'measuring';
      if (chunk.includes('loadbot zone: measured')) b.state = 'measured';
      if (phase === 'setup' && bots.every((x) => x.state === 'ready')) {
        phase = 'wanderers';
        // The wanderers come once the bots are in (demand), the first of a zone within 30 s, the next a minute apart.
        const t0 = Date.now();
        // Each zone wants 1 or 2 this hour, so fewer than N may come: stop once none came for 90 s.
        let seen = 0;
        let since = t0;
        while (o.wanderers > 0 && wanderersIn() < o.wanderers && Date.now() - since < 90_000) {
          if (wanderersIn() > seen) [seen, since] = [wanderersIn(), Date.now()];
          await sleep(1000);
        }
        if (o.wanderers > 0)
          log(`${wanderersIn()} of ${o.wanderers} wanderers in after ${Math.round((Date.now() - t0) / 1000)} s`);
        phase = 'warmup';
        log(`all ${bots.length} load bot process(es) ready: go`);
        for (const x of bots) x.p.stdin.write('go\n');
      } else if (phase === 'warmup' && bots.every((x) => x.state === 'measuring')) {
        phase = 'measure';
        measureT0 = Date.now();
        // The window's own Redis latency percentiles and statement times.
        sh('docker', ['exec', redisName, 'redis-cli', 'CONFIG', 'RESETSTAT']);
        psql(pgName, 'select pg_stat_statements_reset()');
        before = await snapshot();
      } else if (phase === 'measure' && bots.some((x) => x.state === 'measured')) {
        phase = 'done';
        measureT1 = Date.now();
        after = await snapshot();
        after.statements = pgStatements(pgName);
      }
    };
    for (const b of bots) b.p.stderr.on('data', (c) => onLine(b, c));
    const exited = Promise.all(bots.map((b) => new Promise((r) => (b.code !== null ? r() : b.p.once('exit', r)))));
    while (bots.some((b) => b.code === null)) {
      const t = Date.now();
      if (phase === 'setup' || phase === 'measure') {
        const m = await scrape(metricsUrl);
        if (m) samples[phase].push(m);
        res[phase].push({ ...psSample(pids), ...dockerSample([pgName, redisName]) });
      }
      const dead = stack.dead();
      if (dead) {
        killBots();
        throw new Error(`a service exited during the run: ${dead}`);
      }
      if (phase === 'setup' && bots.some((b) => b.code !== null)) {
        killBots();
        throw new Error(`a load bot exited during setup\n${bots.map((b) => b.err.slice(-2000)).join('\n')}`);
      }
      await sleep(Math.max(0, o.sampleEvery - (Date.now() - t)));
    }
    await exited;
    const code = Math.max(...bots.map((b) => b.code ?? 1));
    if (!before || !after)
      throw new Error(
        `the bots did not finish a measuring window (exit ${code})\n${bots.map((b) => b.err).join('\n')}`,
      );
    const seconds = (measureT1 - measureT0) / 1000;
    // The per-period histograms of /metrics lag a period: drop the first sample of the window.
    const win = samples.measure.slice(1);
    const resStats = {};
    const botNames = bots.map((b) => `loadbot${b.k}`);
    for (const s of res.measure) {
      // The bot processes as one row (CPU and RSS add).
      const xs = botNames.map((n) => s[n]).filter(Boolean);
      if (xs.length) s.loadbot = { cpu: xs.reduce((a, x) => a + x.cpu, 0), rssMb: xs.reduce((a, x) => a + x.rssMb, 0) };
    }
    // A process gone by the end of the window counts up to its last sample.
    const lastPs = (n) => after.ps[n] ?? res.measure.findLast((x) => x[n])?.[n];
    const cpuMean = (names) => {
      const d = names.reduce((a, n) => a + Math.max(0, (lastPs(n)?.cpuS ?? 0) - (before.ps[n]?.cpuS ?? 0)), 0);
      return round((d / seconds) * 100);
    };
    for (const name of ['game', 'api', 'loadbot', ...(o.wanderers > 0 ? ['wanderers'] : []), pgName, redisName]) {
      const cpu = res.measure.map((s) => s[name]?.cpu).filter(Number.isFinite);
      const mem = res.measure.map((s) => s[name]?.rssMb ?? s[name]?.memMb).filter(Number.isFinite);
      const key = name === pgName ? 'postgres' : name === redisName ? 'redis' : name;
      resStats[key] = {
        cpuPctMedian: round(median(cpu)),
        cpuPctMax: round(Math.max(0, ...cpu)),
        memMbMedian: round(median(mem)),
        memMbMax: round(Math.max(0, ...mem)),
      };
      // Processes: the window's CPU time over its length (exact, unlike the sampled `%cpu`).
      if (name === 'game' || name === 'api' || name === 'wanderers') resStats[key].cpuPctWindow = cpuMean([name]);
      if (name === 'loadbot') resStats[key].cpuPctWindow = cpuMean(botNames);
    }
    const redisD = delta(before.redis, after.redis);
    const cmds = Object.entries(redisD)
      .filter(([k, v]) => k.startsWith('cmdstat_') && v.calls > 0)
      .map(([k, v]) => ({
        cmd: k.slice(8),
        perS: round(v.calls / seconds, 1),
        usecPerCall: round(v.usec / v.calls, 1),
        ...(after.redis[`lat_${k.slice(8)}`] ?? {}),
      }))
      .sort((a, b) => b.perS - a.perS);
    const redisCalls = cmds.reduce((a, c) => a + c.perS, 0);
    const pgD = delta(before.pg, after.pg);
    const tables = Object.entries(pgD.tables ?? {})
      .map(([t, v]) => ({ table: t, ...v }))
      .filter((t) => t.ins || t.upd || t.del || t.seq || t.idx)
      .sort((a, b) => b.upd + b.ins - (a.upd + a.ins));
    const reps = bots.map((b) => JSON.parse(readFileSync(b.report, 'utf8')));
    const loadbot = mergeBotReports(reps);
    if (reps.length > 1) writeFileSync(join(dir, 'loadbot.json'), `${JSON.stringify(loadbot, null, 2)}\n`);
    const game = summarizeMetrics(win, before.metrics, after.metrics, seconds);
    const rate = (name) =>
      Object.entries(game.rates)
        .filter(([k]) => k === name || k.startsWith(`${name}{`))
        .reduce((a, [, v]) => a + v.delta, 0) / seconds;
    // The busiest shard by each budget: the largest median p99 over the window, and its worst period.
    const p99 = (name) => {
      const per = byShard(game.quantiles, name, (v, rest) => (/quantile="0.99"/.test(rest) ? v : undefined));
      const shards = Object.entries(per);
      if (!shards.length) return null;
      const [shard, v] = shards.sort((a, b) => b[1].median - a[1].median)[0];
      return { shard: Number(shard), median: v.median, worst: Math.max(...shards.map(([, x]) => x.max)) };
    };
    const zoneRooms = Object.entries(game.gauges)
      .filter(([k]) => k.startsWith('zone_rooms{'))
      .reduce((a, [, v]) => a + v.median, 0);
    const roomsPerShard = Math.max(
      0,
      ...Object.entries(game.gauges)
        .filter(([k]) => k.startsWith('zone_rooms{'))
        .map(([, v]) => v.max),
    );
    const summary = {
      bots: botCount,
      ready: loadbot.ready,
      zoneRooms,
      roomsPerShardMax: roomsPerShard,
      zoneStepP99Us: p99('game_room_step_us'),
      publishP99Us: p99('game_tick_publish_us'),
      latenessP99Us: p99('game_tick_lateness_us'),
      // Shard loop work without its sleep and spin, in cores (`game_busy_us_total`).
      workCores: round(rate('game_busy_us_total') / 1e6, 3),
      // The busiest shard's loop work as a share of wall time: past 100 % its rooms' ticks run late.
      shardBusyPctMax: round(
        Math.max(0, ...Object.values(byShard(game.rates, 'game_busy_us_total', (v) => v.delta))) / seconds / 1e4,
        1,
      ),
      egressKbS: round(rate('game_bytes_out_total') / 1024, 1),
      ingressKbS: round(loadbot.total.up_bytes_s / 1024, 1),
      outboxDropsPerS: round(rate('game_outbox_drops_total'), 2),
      ticksDroppedPerS: round(rate('game_ticks_dropped_total'), 2),
      inputLatePerS: round(rate('game_input_late_total') + rate('game_input_missing_total'), 1),
      savesPerS: round(rate('zone_saves_total'), 1),
      transfers: loadbot.transfers,
      transferMs: loadbot.transfer_ms,
      disconnects: Object.values(loadbot.disconnects ?? {}).reduce((a, n) => a + n, 0),
      corrections: loadbot.client.corrections,
      pgCommitsPerS: round((pgD.db?.commits ?? 0) / seconds, 1),
      pgActiveMsPerCommit: (pgD.db?.commits ?? 0) > 0 ? round((pgD.db?.activeMs ?? 0) / pgD.db.commits, 3) : 0,
      pgCommitMs: { mean: round(after.statements.commit.meanMs, 3), max: round(after.statements.commit.maxMs, 1) },
      pgStatementMsMean: after.statements.calls > 0 ? round(after.statements.totalMs / after.statements.calls, 3) : 0,
      redisCmdPerS: round(redisCalls, 1),
      redisUsecPerCall:
        redisCalls > 0 ? round(cmds.reduce((a, c) => a + c.usecPerCall * c.perS, 0) / redisCalls, 2) : 0,
      redisP99Usec: Math.max(0, ...cmds.filter((c) => c.perS >= 1).map((c) => c.p99 ?? 0)),
    };
    const report = {
      label: o.label,
      machine: {
        cpu: os.cpus()[0]?.model,
        cores: os.cpus().length,
        memGb: round(os.totalmem() / 2 ** 30),
        os: `${os.type()} ${os.release()}`,
        platform: process.platform,
      },
      env: { ...env, ...(env.WANDERERS_KEY ? { WANDERERS_KEY: '(random)' } : {}) },
      wanderers: o.wanderers > 0 ? { max: o.wanderers, in: wanderersIn() } : null,
      botArgs: o.bot,
      procs: parts.length,
      nice: o.nice,
      measuredS: round(seconds),
      summary,
      loadbot,
      game,
      resources: resStats,
      // The processes' cumulative CPU seconds at the window's edges (`cpuPctWindow` is their difference).
      psWindow: { before: before.ps, after: after.ps },
      redis: {
        opsPerS: round((redisD.total_commands_processed ?? 0) / seconds, 1),
        netInKbS: round((redisD.total_net_input_bytes ?? 0) / seconds / 1024, 1),
        netOutKbS: round((redisD.total_net_output_bytes ?? 0) / seconds / 1024, 1),
        usedMemoryMb: round((after.redis.used_memory ?? 0) / 2 ** 20),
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
        statements: after.statements,
        tables: tables.slice(0, 12),
      },
      exit: code,
    };
    writeFileSync(join(dir, 'report.json'), `${JSON.stringify(report, null, 2)}\n`);
    writeFileSync(join(dir, 'report.md'), markdown(report));
    log(`report: ${join(dir, 'report.md')} (logs: ${logDir})`);
    process.exitCode = code;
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
    `${r.machine.cpu}, ${r.machine.cores} cores, ${r.machine.memGb} GB, ${r.machine.os}. Bots: \`${r.botArgs.join(' ')}\`` +
      ` in ${r.procs} process(es) at nice ${r.nice}; env \`${JSON.stringify(r.env)}\`.` +
      (r.wanderers ? ` Wanderers: ${r.wanderers.in} in (\`WANDERERS_MAX=${r.wanderers.max}\`).` : ''),
    `Measured ${r.measuredS} s after ${b.setup_s} s of setup. ${b.ready}/${b.bots} bots ready, ${r.summary.zoneRooms} zone instances (at most ${r.summary.roomsPerShardMax} on a shard).`,
    '',
    '## Summary',
    '',
    '| Measure | Value |',
    '| --- | ---: |',
    ...Object.entries(r.summary).map(
      ([k, v]) => `| ${k} | ${typeof v === 'object' ? `\`${JSON.stringify(v)}\`` : v} |`,
    ),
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
    '| Process | CPU % (sampled) | CPU % (window mean) | MB |',
    '| --- | ---: | ---: | ---: |',
    ...Object.entries(r.resources).map(
      ([k, v]) =>
        `| ${k} | ${v.cpuPctMedian} / ${v.cpuPctMax} | ${v.cpuPctWindow ?? '-'} | ${v.memMbMedian} / ${v.memMbMax} |`,
    ),
    '',
    '## Redis and Postgres',
    '',
    `- Redis ${r.redis.opsPerS} ops/s, in ${r.redis.netInKbS} KB/s, out ${r.redis.netOutKbS} KB/s, used ${r.redis.usedMemoryMb} MB`,
    ...r.redis.commands
      .slice(0, 8)
      .map(
        (c) => `  - \`${c.cmd}\` ${c.perS}/s, ${c.usecPerCall} µs a call, p50 ${c.p50 ?? '-'} / p99 ${c.p99 ?? '-'} µs`,
      ),
    `- Postgres ${r.postgres.commitsPerS} commits/s, rows/s ${JSON.stringify(r.postgres.rowsPerS)}; statements ${r.postgres.statements.calls} (${r.postgres.statements.totalMs.toFixed(0)} ms), COMMIT mean ${r.postgres.statements.commit.meanMs.toFixed(3)} ms, max ${r.postgres.statements.commit.maxMs.toFixed(1)} ms`,
    ...r.postgres.statements.top.map(
      (t) =>
        `  - ${t.calls} × ${t.meanMs} ms (max ${t.maxMs}, total ${t.totalMs}): \`${t.query.replaceAll('`', "'")}\``,
    ),
    '- Tables (rows in the window):',
    ...r.postgres.tables.map(
      (t) => `  - \`${t.table}\`: ins ${t.ins}, upd ${t.upd}, del ${t.del}, seq ${t.seq}, idx ${t.idx}`,
    ),
    '',
  ];
  return lines.join('\n');
}

await main();
