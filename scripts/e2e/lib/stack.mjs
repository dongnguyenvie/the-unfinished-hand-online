// The local online stack for `pnpm e2e` (docs/debug-kit.md): throwaway Postgres and Redis containers (or the pair
// named by E2E_DATABASE_URL and E2E_REDIS_URL), the API and the game server built WITH the `debug-tools` feature and started with DEBUG_TOOLS=1, and vite with
// VITE_DEBUG_TOOLS=1. Every port is free-picked, every name carries the run id, so it never collides with a
// developer's own stack or another run. `stop()` always runs (the runner calls it from `finally` and on signals).
// `pnpm load:zone` (scripts/load/zone.mjs) uses it too: optimized builds, no vite, its own extra variables.
import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { createWriteStream, existsSync, mkdirSync, readFileSync } from 'node:fs';
import net from 'node:net';
import { join, resolve } from 'node:path';

import { Timings } from './timing.mjs';

export const ROOT = resolve(import.meta.dirname, '..', '..', '..');
const RUST = join(ROOT, 'apps/rust-api');

/** A terminal colour code, to strip from a log tail. */
const ANSI = new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, 'g');

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** A free TCP port on 127.0.0.1. */
export function freePort() {
  return new Promise((res, rej) => {
    const s = net.createServer();
    s.once('error', rej);
    s.listen(0, '127.0.0.1', () => {
      const { port } = s.address();
      s.close(() => res(port));
    });
  });
}

/** `KEY=VALUE` lines of a dotenv file (quotes stripped), the way `set -a; . ./.env.example` reads the dev defaults. */
function readEnvFile(path) {
  const out = {};
  for (const line of readFileSync(path, 'utf8').split('\n')) {
    const m = /^([A-Z][A-Z0-9_]*)=(.*)$/.exec(line.trim());
    if (!m) continue;
    let v = m[2];
    if (/^".*"$/.test(v) || /^'.*'$/.test(v)) v = v.slice(1, -1);
    out[m[1]] = v;
  }
  return out;
}

function sh(cmd, args, opts = {}) {
  return spawnSync(cmd, args, { encoding: 'utf8', ...opts });
}

export async function waitFor(what, probe, { timeoutMs = 120_000, everyMs = 500, dead } = {}) {
  const t0 = Date.now();
  let last;
  while (Date.now() - t0 < timeoutMs) {
    const gone = dead?.();
    if (gone) throw new Error(`${gone} exited while waiting for ${what}`);
    try {
      const v = await probe();
      if (v) return v;
    } catch (e) {
      last = e;
    }
    await sleep(everyMs);
  }
  throw new Error(`timed out after ${timeoutMs} ms waiting for ${what}${last ? `: ${last.message ?? last}` : ''}`);
}

export class Stack {
  /**
   * `release`: the API and the CLI with `--release`, the game server with `--profile game-release` (load runs).
   * `web: false`: no vite; `web: 'build'`: a production build under `vite preview` (E2E_WEB=build|dev overrides it).
   * `env`: more variables for the API and the game server.
   * @param {{ runId: string, logDir: string, log: (m: string) => void, reuseBuild?: boolean, release?: boolean,
   *   web?: boolean | 'build', env?: Record<string, string> }} o
   */
  constructor(o) {
    this.o = o;
    /** Where the start-up time went (printed and written to the report by the runner). */
    this.timings = o.timings ?? new Timings();
    this.procs = [];
    this.containers = [];
    this.stopped = false;
  }

  async start() {
    const { logDir, log } = this.o;
    mkdirSync(logDir, { recursive: true });
    if (!existsSync(join(ROOT, 'content/gen/content.bin')) || !existsSync(join(ROOT, 'packages/contract/src/gen'))) {
      throw new Error('content/gen and packages/contract/src/gen are missing: run `pnpm generate` once first');
    }
    const [pg, redis, api, game, admin, web] = await Promise.all([1, 2, 3, 4, 5, 6].map(() => freePort()));
    this.ports = { pg, redis, api, game, admin, web };
    const origin = `http://localhost:${web}`;
    this.apiUrl = `http://127.0.0.1:${api}`;
    this.apiBase = `${this.apiUrl}/v1`;
    this.webUrl = origin;
    // Without Docker: an existing pair. Both must be throwaway: the kit writes test data into them.
    const external = [process.env.E2E_DATABASE_URL, process.env.E2E_REDIS_URL];
    if (external.some(Boolean) && !external.every(Boolean)) {
      throw new Error('set both E2E_DATABASE_URL and E2E_REDIS_URL, or neither');
    }
    const useContainers = !external[0];
    /** For the report. */
    this.services = useContainers
      ? 'Postgres and Redis containers'
      : 'an external Postgres and Redis (`E2E_DATABASE_URL`, `E2E_REDIS_URL`)';
    const dbUrl = external[0] || `postgresql://postgres:postgres@127.0.0.1:${pg}/postgres?sslmode=disable`;
    const redisUrl = external[1] || `redis://127.0.0.1:${redis}/0`;

    const base = readEnvFile(join(RUST, '.env.example'));
    this.env = {
      ...process.env,
      ...base,
      DATABASE_URL: dbUrl,
      REDIS_URL: redisUrl,
      CACHE_DRIVER: 'redis',
      PUBSUB_DRIVER: 'redis',
      QUEUE_DRIVER: 'redis',
      // The code is read from the cache by /debug/otp, so no worker and no inbox are needed.
      AUTH_OTP_SECRET: randomBytes(32).toString('hex'),
      AUTH_EMAIL_BYPASS: 'false',
      // Each sign-in comes from its own client address (api.mjs), read as the one trusted hop.
      TRUST_PROXY_HOPS: '1',
      ADMIN_EMAIL: 'e2e-admin@example.test',
      ADMIN_PASSWORD: randomBytes(12).toString('hex'),
      APP_ENCRYPTION_KEY: randomBytes(32).toString('base64'),
      PORT: String(api),
      PUBLIC_API_URL: this.apiUrl,
      PUBLIC_WEB_URL: origin,
      CORS_ALLOWED_ORIGINS: origin,
      GAME_BIND: `127.0.0.1:${game}`,
      GAME_ADMIN_BIND: `127.0.0.1:${admin}`,
      GAME_PUBLIC_URL: `ws://127.0.0.1:${game}/play`,
      GAME_ALLOWED_ORIGINS: origin,
      GAME_ZONES: '1',
      GAME_DIRECTORY: 'redis',
      GAME_CONTENT_PATH: join(ROOT, 'content/gen/content.bin'),
      DEBUG_TOOLS: '1',
      APP_ENV: 'development',
      NODE_ENV: 'development',
      LOG_LEVEL: 'info',
      ...(this.o.env ?? {}),
    };

    if (useContainers) await this.timings.time('containers', () => this.startContainers(pg, redis));
    else log('using E2E_DATABASE_URL and E2E_REDIS_URL (no containers)');

    // Builds: the API and the game server with the kit, plus the CLI for migrations and the seed.
    const release = this.o.release === true;
    if (!this.o.reuseBuild) {
      const tBuild = Date.now();
      log(`cargo build (api and game with debug-tools${release ? ', optimized' : ''}; the first build is slow)`);
      if (release) {
        this.runLogged(
          'cargo',
          [
            'build',
            '--release',
            '-p',
            'rb_bin_api',
            '-p',
            'rb_bin_cli',
            '-p',
            'rb_bin_wanderers',
            '--features',
            'rb_bin_api/debug-tools',
          ],
          { cwd: RUST },
          'build',
        );
        this.runLogged(
          'cargo',
          ['build', '--profile', 'game-release', '-p', 'rb_bin_game', '--features', 'rb_bin_game/debug-tools'],
          { cwd: RUST },
          'build-game',
        );
      } else {
        this.runLogged(
          'cargo',
          [
            'build',
            '-p',
            'rb_bin_api',
            '-p',
            'rb_bin_game',
            '-p',
            'rb_bin_cli',
            '-p',
            'rb_bin_wanderers',
            '--features',
            'rb_bin_api/debug-tools,rb_bin_game/debug-tools',
          ],
          { cwd: RUST },
          'build',
        );
      }
      this.timings.add('cargo build', Date.now() - tBuild);
    }
    const dir = (n) => (!release ? 'debug' : n === 'rb_bin_game' ? 'game-release' : 'release');
    // On Windows the binaries end in .exe (the first-visit flow runs there, issue 119).
    const bin = (n) => join(RUST, 'target', dir(n), process.platform === 'win32' ? `${n}.exe` : n);
    this.bin = bin;
    for (const n of ['rb_bin_api', 'rb_bin_game', 'rb_bin_cli']) {
      if (!existsSync(bin(n))) throw new Error(`${bin(n)} is missing`);
    }
    log('migrate and seed');
    const tMig = Date.now();
    this.runLogged(bin('rb_bin_cli'), ['migrate', 'up'], { cwd: RUST }, 'migrate');
    this.runLogged(bin('rb_bin_cli'), ['seed'], { cwd: RUST }, 'seed');
    this.timings.add('migrate and seed', Date.now() - tMig);

    const tApi = Date.now();
    this.spawnLogged('api', bin('rb_bin_api'), [], { cwd: RUST });
    await waitFor('the API (/healthz)', async () => (await fetch(`${this.apiUrl}/healthz`)).ok, {
      timeoutMs: 60_000,
      dead: () => this.dead(),
    });
    const ping = await fetch(`${this.apiUrl}/debug/ping`);
    if (!ping.ok) throw new Error(`/debug/ping answered ${ping.status}: the API was not built with debug-tools`);
    this.timings.add('api start', Date.now() - tApi);
    const tGame = Date.now();
    this.spawnLogged('game', bin('rb_bin_game'), [], { cwd: RUST });
    await waitFor('the game server', () => this.tcpOpen(game), { timeoutMs: 60_000, dead: () => this.dead() });
    this.timings.add('game start', Date.now() - tGame);
    if (this.o.web === false) {
      log(`stack up: api ${this.apiBase}, game ws://127.0.0.1:${game}/play, admin 127.0.0.1:${admin}`);
      return;
    }

    // vite with the flag. `--host 127.0.0.1` keeps it local. `web: 'build'` (or E2E_WEB=build): a production build
    // (with the kit) served by `vite preview`, as deployed: chunks, CSS order and minification as on the live site,
    // which the dev server does not have (a stylesheet order that differs, docs/decisions.md).
    const webEnv = { ...this.env, VITE_DEBUG_TOOLS: '1' };
    // Windows runs pnpm through its .cmd shim (shell: true below).
    if (this.webMode() === 'build') {
      const outDir = join(this.o.logDir, 'web-dist');
      log('vite build (the production web bundle, with the debug kit)');
      const tWeb = Date.now();
      this.runLogged(
        'pnpm',
        // E2E_MINIFY=0: unminified, so a CPU profile names its functions (perf-bench's PERF_PROFILE=1).
        [
          '--filter',
          'web',
          'exec',
          'vite',
          'build',
          '--outDir',
          outDir,
          '--emptyOutDir',
          ...(process.env.E2E_MINIFY === '0' ? ['--minify', 'false'] : []),
        ],
        { cwd: ROOT, env: webEnv, shell: process.platform === 'win32' },
        'web-build',
      );
      this.timings.add('web build', Date.now() - tWeb);
      this.spawnLogged(
        'web',
        'pnpm',
        [
          '--filter',
          'web',
          'exec',
          'vite',
          'preview',
          '--outDir',
          outDir,
          '--port',
          String(web),
          '--strictPort',
          '--host',
          'localhost',
        ],
        { cwd: ROOT, env: webEnv, shell: process.platform === 'win32' },
      );
    } else {
      this.spawnLogged(
        'web',
        'pnpm',
        ['--filter', 'web', 'exec', 'vite', '--port', String(web), '--strictPort', '--host', 'localhost'],
        { cwd: ROOT, env: webEnv, shell: process.platform === 'win32' },
      );
    }
    const tVite = Date.now();
    await waitFor('vite', async () => (await fetch(`${origin}/play/`)).ok, {
      timeoutMs: 90_000,
      dead: () => this.dead(),
    });
    this.timings.add('web start', Date.now() - tVite, this.webMode());
    log(`stack up: web ${origin} (${this.webMode()}), api ${this.apiBase}, game ws://127.0.0.1:${game}/play`);
  }

  /** `dev` (the vite dev server) or `build` (a production build under `vite preview`). */
  webMode() {
    return (process.env.E2E_WEB ?? this.o.web) === 'build' ? 'build' : 'dev';
  }

  /**
   * The wanderers service (issue 116, `rb_bin_wanderers`) against this stack, with `env` on top (the flow sets
   * `WANDERERS_ENABLED` and the short periods; the API's `WANDERERS_KEY` comes from the flow's `env`). Its log is
   * `<name>.log`. Not started by `start()`: a flow that wants it calls this.
   */
  startWanderers(name, env = {}) {
    const bin = this.bin('rb_bin_wanderers');
    if (!existsSync(bin)) throw new Error(`${bin} is missing`);
    this.spawnLogged(name, bin, [], {
      cwd: RUST,
      env: {
        ...this.env,
        WANDERERS_API_URL: this.apiUrl,
        WANDERERS_GAME_URL: `ws://127.0.0.1:${this.ports.game}/play`,
        WANDERERS_ORIGIN: this.webUrl,
        WANDERERS_CONTENT_PATH: join(ROOT, 'content/gen/content.bin'),
        WANDERERS_POOL_PATH: join(ROOT, 'content/gen/wanderers.json'),
        ...env,
      },
    });
  }

  /** Stops one service started by this stack (SIGTERM, as compose does) and waits for it to exit. */
  async stopService(name, timeoutMs = 30_000) {
    const e = this.procs.find((x) => x.name === name);
    if (!e) return;
    e.stopping = true;
    this.procs = this.procs.filter((x) => x !== e);
    if (e.exited === null) {
      try {
        process.kill(-e.p.pid, 'SIGTERM');
      } catch {
        /* gone */
      }
      await waitFor(`${name} to exit`, () => e.exited !== null, { timeoutMs });
    }
  }

  /** Throwaway Postgres and Redis in Docker, removed by `stop()`. */
  async startContainers(pg, redis) {
    const { runId, log } = this.o;
    this.containerNames = [`${runId}-pg`, `${runId}-redis`];
    log(`containers ${this.containerNames.join(', ')} on ports ${pg}, ${redis}`);
    const up = (name, port, inner, image, extra = [], cmd = []) => {
      const r = sh('docker', [
        'run',
        '-d',
        '--name',
        name,
        '-p',
        `127.0.0.1:${port}:${inner}`,
        ...extra,
        image,
        ...cmd,
      ]);
      if (r.status !== 0) throw new Error(`docker run ${image} failed: ${r.stderr || r.stdout}`);
      this.containers.push(name);
    };
    // `pgArgs`: server options after the image (`-c name=value`), e.g. pg_stat_statements for `pnpm load:zone`.
    up(this.containerNames[0], pg, 5432, 'postgres:16-alpine', ['-e', 'POSTGRES_PASSWORD=postgres'], this.o.pgArgs);
    up(this.containerNames[1], redis, 6379, 'redis:7-alpine');
    await waitFor(
      'postgres',
      () => sh('docker', ['exec', this.containerNames[0], 'pg_isready', '-U', 'postgres']).status === 0,
      {
        timeoutMs: 60_000,
      },
    );
    await waitFor(
      'redis',
      () => sh('docker', ['exec', this.containerNames[1], 'redis-cli', 'ping']).stdout.includes('PONG'),
      {
        timeoutMs: 30_000,
      },
    );
    await sleep(1500); // pg_isready answers before the init restart ends
  }

  /** The pid of a service (`api`, `game`, `web`), for CPU and memory samples. */
  pid(name) {
    return this.procs.find((x) => x.name === name)?.p.pid;
  }

  /** The name of a service that has exited, for `waitFor`. */
  dead() {
    const e = this.procs.find((x) => x.exited !== null);
    return e ? `${e.name} (${e.exited}): ${this.logTail(e.name, 6).replace(ANSI, '')}` : '';
  }

  tcpOpen(port) {
    return new Promise((res) => {
      const s = net.connect(port, '127.0.0.1');
      s.once('connect', () => (s.destroy(), res(true)));
      s.once('error', () => res(false));
    });
  }

  /** The URL a page opens: the MMO shell, this run's API, English. */
  pageUrl(extra = '') {
    return `${this.webUrl}/play/?api=${encodeURIComponent(this.apiBase)}${extra}`;
  }

  runLogged(cmd, args, opts, name) {
    const out = join(this.o.logDir, `${name}.log`);
    const r = spawnSync(cmd, args, { env: this.env, ...opts, encoding: 'utf8', maxBuffer: 1 << 28 });
    const text = `${r.stdout ?? ''}${r.stderr ?? ''}`;
    createWriteStream(out).end(text);
    if (r.status !== 0)
      throw new Error(`${name} failed (exit ${r.status}); log: ${out}\n${text.split('\n').slice(-25).join('\n')}`);
  }

  spawnLogged(name, cmd, args, opts) {
    const out = createWriteStream(join(this.o.logDir, `${name}.log`));
    const p = spawn(cmd, args, { env: this.env, ...opts, stdio: ['ignore', 'pipe', 'pipe'], detached: true });
    p.stdout.pipe(out);
    p.stderr.pipe(out);
    const entry = { name, p, exited: null, stopping: false };
    p.once('exit', (code, sig) => {
      entry.exited = code ?? sig;
      if (!this.stopped && !entry.stopping) this.o.log(`WARNING: ${name} exited (${entry.exited}); see ${name}.log`);
    });
    this.procs.push(entry);
  }

  /** The tail of a service log, for the report when a flow fails. */
  logTail(name, lines = 40) {
    try {
      return readFileSync(join(this.o.logDir, `${name}.log`), 'utf8')
        .split('\n')
        .slice(-lines)
        .join('\n');
    } catch {
      return '';
    }
  }

  stop() {
    if (this.stopped) return;
    this.stopped = true;
    for (const { p } of this.procs.reverse()) {
      try {
        // Windows has no process groups: the process and its children by pid.
        if (process.platform === 'win32') spawnSync('taskkill', ['/pid', String(p.pid), '/T', '/F']);
        else process.kill(-p.pid, 'SIGTERM');
      } catch {
        /* gone */
      }
    }
    for (const c of this.containers) sh('docker', ['rm', '-f', '-v', c]);
  }
}
