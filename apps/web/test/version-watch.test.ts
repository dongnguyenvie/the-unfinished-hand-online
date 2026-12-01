// `pnpm --filter web test`: the release decision and the wait (src/features/mmo/version-watch.ts).
import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
  decide,
  RELEASE_ESTIMATE_S,
  versionClose,
  VersionWatch,
  type ServerSeen,
  type WatchDeps,
  type WatchState,
  type WebVersion,
} from '../src/features/mmo/version-watch.ts';

const own: WebVersion = { contentHash: 'aaaa', build: 'b1' };
const server = (contentHash: string, zoneFingerprint = 'f1'): ServerSeen => ({ contentHash, zoneFingerprint });
const base = { own, web: own, rejected: false, baseline: undefined, polling: false };

test('matching versions are a plain network drop', () => {
  assert.equal(decide({ ...base, server: server('aaaa') }), 'match');
  assert.equal(decide({ ...base, server: null }), 'match');
  assert.equal(decide({ ...base, web: null, server: server('aaaa') }), 'match');
});

test('web ahead: it already serves the server version, so reload', () => {
  const web = { contentHash: 'bbbb', build: 'b2' };
  assert.equal(decide({ ...base, web, server: server('bbbb') }), 'reload');
  // The web moved but the server has not: wait.
  assert.equal(decide({ ...base, web, server: server('aaaa') }), 'wait');
});

test('server ahead: the web has not switched, wait', () => {
  assert.equal(decide({ ...base, server: server('bbbb') }), 'wait');
  assert.equal(decide({ ...base, server: 'none' }), 'wait');
});

test('a refusal the hashes do not explain waits for the fingerprint to move', () => {
  const rejected = { ...base, rejected: true };
  assert.equal(decide({ ...rejected, server: server('aaaa', 'f1') }), 'wait');
  assert.equal(decide({ ...rejected, baseline: 'f1', server: server('aaaa', 'f1') }), 'wait');
  assert.equal(decide({ ...rejected, baseline: 'f1', server: server('aaaa', 'f2') }), 'match');
});

test('a server that does not answer ends nothing while waiting', () => {
  assert.equal(decide({ ...base, server: null, polling: true }), 'wait');
});

test('close codes of a version refusal', () => {
  assert.deepEqual([1, 100, 101, 0, 2, 102, 201].map(versionClose), [true, true, true, false, false, false, false]);
});

interface Rig {
  watch: VersionWatch;
  states: WatchState[];
  reloads: number;
  retries: number;
  web: WebVersion | null;
  server: ServerSeen;
  store: Map<string, string>;
  advance(seconds: number): Promise<void>;
}

function rig(opts: { storage?: boolean } = {}): Rig {
  let now = 0;
  let tick: (() => void) | null = null;
  const store = new Map<string, string>();
  const r = {
    states: [] as WatchState[],
    reloads: 0,
    retries: 0,
    web: own as WebVersion | null,
    server: server('aaaa'),
  } as Rig;
  const deps: WatchDeps = {
    own,
    fetchWeb: () => Promise.resolve(r.web),
    fetchServer: () => Promise.resolve(r.server),
    reload: () => void r.reloads++,
    retryEnter: () => void r.retries++,
    onState: (s) => void r.states.push(s),
    storage:
      opts.storage === false ? null : { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => void store.set(k, v) },
    now: () => now,
    setInterval: (fn) => {
      tick = fn;
      return 1;
    },
    clearInterval: () => {
      tick = null;
    },
  };
  r.watch = new VersionWatch(deps);
  r.store = store;
  r.advance = async (seconds) => {
    for (let i = 0; i < seconds; i++) {
      now += 1000;
      tick?.();
      await Promise.resolve();
      await Promise.resolve();
      await Promise.resolve();
    }
  };
  return r;
}

test('matched: nothing is taken over', async () => {
  const r = rig();
  assert.equal(await r.watch.check(false), false);
  assert.equal(r.reloads + r.states.length, 0);
});

test('web ahead reloads, once per version', async () => {
  const r = rig();
  r.web = { contentHash: 'bbbb', build: 'b2' };
  r.server = server('bbbb');
  assert.equal(await r.watch.check(false), true);
  assert.equal(r.reloads, 1);
  assert.equal(r.watch.current.kind, 'reloading');
  // The page came back still on b1 (a stale cache): no second reload, the Retry button is shown.
  const again = rig();
  again.web = r.web;
  again.server = r.server;
  again.store.set('mmo.versionReload', 'b2');
  assert.equal(await again.watch.check(false), true);
  assert.equal(again.reloads, 0);
  assert.equal(again.watch.current.kind, 'slow');
  again.watch.retry();
  await again.advance(0);
  await Promise.resolve();
  assert.equal(again.reloads, 1);
});

test('no sessionStorage: never reloads by itself', async () => {
  const r = rig({ storage: false });
  r.web = { contentHash: 'bbbb', build: 'b2' };
  r.server = server('bbbb');
  assert.equal(await r.watch.check(false), true);
  assert.equal(r.reloads, 0);
  assert.equal(r.watch.current.kind, 'slow');
});

test('server ahead: counts down, then retries the entry when the web switched and reloads', async () => {
  const r = rig();
  r.server = server('bbbb');
  assert.equal(await r.watch.check(true), true);
  assert.deepEqual(r.watch.current, { kind: 'waiting', left: RELEASE_ESTIMATE_S });
  await r.advance(5);
  assert.deepEqual(r.watch.current, { kind: 'waiting', left: RELEASE_ESTIMATE_S - 5 });
  // The web switches to the server's version.
  r.web = { contentHash: 'bbbb', build: 'b2' };
  await r.advance(10);
  assert.equal(r.reloads, 1);
  assert.equal(r.watch.current.kind, 'reloading');
});

test('web ahead of the server: the server switches, the entry is tried again', async () => {
  const r = rig();
  r.server = server('zzzz');
  assert.equal(await r.watch.check(false), true);
  await r.advance(10);
  assert.equal(r.retries, 0);
  r.server = server('aaaa');
  await r.advance(10);
  assert.equal(r.retries, 1);
  assert.equal(r.watch.current.kind, 'idle');
});

test('after 5:00 still mismatched: slow, and Retry starts a new estimate', async () => {
  const r = rig();
  r.server = server('bbbb');
  await r.watch.check(false);
  await r.advance(RELEASE_ESTIMATE_S);
  assert.equal(r.watch.current.kind, 'slow');
  r.watch.retry();
  assert.deepEqual(r.watch.current, { kind: 'waiting', left: RELEASE_ESTIMATE_S });
  await r.advance(0);
  assert.equal(r.retries, 0);
});

test('cancel stops the wait', async () => {
  const r = rig();
  r.server = server('bbbb');
  await r.watch.check(false);
  r.watch.cancel();
  assert.equal(r.watch.current.kind, 'idle');
  r.server = server('aaaa');
  await r.advance(20);
  assert.equal(r.retries, 0);
});
