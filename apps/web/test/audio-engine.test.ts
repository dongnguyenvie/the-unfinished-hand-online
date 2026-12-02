// `pnpm --filter web test:audio`: the sound engine over a fake AudioContext (docs/audio.md "iOS"): a context that says
// `running` with a clock that stands still, one that refuses or never settles a resume, a suspend that settles late, the
// new context, and that a hidden or muted page is left alone. The real synth runs on it. Needs `pnpm generate`.
import assert from 'node:assert/strict';
import { after, afterEach, before, beforeEach, mock, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { createServer, type ViteDevServer } from 'vite';

type Engine = typeof import('../src/shared/audio/engine.ts');
type Mix = typeof import('../src/shared/audio/mix.ts');

/** What the browser does when asked: `ok` at once, `never` settles, `refuse` rejects. */
type Answer = 'ok' | 'never' | 'refuse';

const param = () => ({
  value: 0,
  target: NaN,
  setValueAtTime() {},
  linearRampToValueAtTime() {},
  exponentialRampToValueAtTime() {},
  setTargetAtTime(v: number) {
    this.target = v;
  },
});

class FakeNode {
  readonly gain = param();
  readonly frequency = param();
  readonly Q = param();
  readonly pan = param();
  readonly detune = param();
  readonly playbackRate = param();
  connected = false;
  connect<T>(to: T): T {
    this.connected = true;
    return to;
  }
  disconnect() {
    this.connected = false;
  }
  setPeriodicWave() {}
  start() {}
  stop() {}
}

class FakeContext extends EventTarget {
  static all: FakeContext[] = [];
  static resume: Answer = 'ok';
  static stuck = false;
  static get live(): FakeContext[] {
    return FakeContext.all.filter((c) => c.state !== 'closed');
  }

  state = 'suspended';
  readonly sampleRate = 1000;
  readonly destination = new FakeNode();
  resume: () => Promise<void>;
  suspend: () => Promise<void>;
  answer: Answer = FakeContext.resume;
  /** `running` with a clock that stands still. */
  stuck = FakeContext.stuck;
  /** A suspend and resume frees the clock. */
  cycleHeals = true;
  /** Holds back a suspend until it is called. */
  lateSuspend: (() => void) | null = null;
  holdSuspend = false;
  readonly calls: string[] = [];
  oscillators = 0;
  private time = 0;
  private since = Date.now();

  constructor() {
    super();
    // At most one context at a time, always.
    assert.equal(FakeContext.live.length, 0, 'the old context is closed before a new one is made');
    FakeContext.all.push(this);
    this.resume = () => {
      this.calls.push('resume');
      if (this.answer === 'never') return new Promise(() => {});
      if (this.answer === 'refuse') return Promise.reject(new Error('InvalidStateError'));
      this.go('running');
      return Promise.resolve();
    };
    this.suspend = () => {
      this.calls.push('suspend');
      const done = () => {
        if (this.cycleHeals) this.stuck = false;
        this.go('suspended');
      };
      if (!this.holdSuspend) {
        done();
        return Promise.resolve();
      }
      return new Promise((resolve) => {
        this.lateSuspend = () => {
          done();
          resolve();
        };
      });
    };
  }

  get currentTime(): number {
    if (this.state === 'running' && !this.stuck) this.time += (Date.now() - this.since) / 1000;
    this.since = Date.now();
    return this.time;
  }

  go(state: string) {
    void this.currentTime;
    if (this.state === state) return;
    this.state = state;
    this.dispatchEvent(new Event('statechange'));
  }

  close() {
    this.calls.push('close');
    this.go('closed');
    return Promise.resolve();
  }

  createGain = () => new FakeNode();
  createConvolver = () => new FakeNode();
  createWaveShaper = () => new FakeNode();
  createBiquadFilter = () => new FakeNode();
  createStereoPanner = () => new FakeNode();
  createBufferSource = () => new FakeNode();
  createPeriodicWave = () => ({});
  createOscillator = () => {
    this.oscillators++;
    return new FakeNode();
  };
  createBuffer = (_channels: number, length: number) => ({
    duration: 5,
    getChannelData: () => new Float32Array(length),
  });
}

const page = new EventTarget() as EventTarget & { hidden: boolean };
const session = { type: 'auto' };
let server: ViteDevServer;
let engine: Engine;
let mix: Mix;
let listeners: [EventTarget, string, EventListener, unknown][] = [];

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    logLevel: 'error',
    server: { middlewareMode: true, hmr: false },
    appType: 'custom',
    optimizeDeps: { noDiscovery: true },
  });
  engine = (await server.ssrLoadModule('/src/shared/audio/engine.ts')) as Engine;
  mix = (await server.ssrLoadModule('/src/shared/audio/mix.ts')) as Mix;
  const win = new EventTarget();
  const listen = (type: string, fn: EventListener, opts?: unknown) => {
    listeners.push([win, type, fn, opts]);
    win.addEventListener(type, fn, opts as AddEventListenerOptions);
  };
  Object.assign(globalThis, {
    window: globalThis,
    document: page,
    AudioContext: FakeContext,
    addEventListener: listen,
  });
  Object.defineProperty(globalThis, 'navigator', { value: { audioSession: session }, configurable: true });
  Object.assign(globalThis, { dispatchEvent: (e: Event) => win.dispatchEvent(e) });
  const add = page.addEventListener.bind(page);
  page.addEventListener = ((type: string, fn: EventListener) => {
    listeners.push([page, type, fn, undefined]);
    add(type, fn);
  }) as typeof page.addEventListener;
});
after(() => server.close());

beforeEach(() => {
  mock.timers.enable({ apis: ['setInterval', 'setTimeout', 'Date'], now: 1_000_000 });
  FakeContext.all = [];
  FakeContext.resume = 'ok';
  FakeContext.stuck = false;
  page.hidden = false;
  session.type = 'auto';
});
afterEach(() => {
  mock.timers.reset();
  for (const [target, type, fn, opts] of listeners) target.removeEventListener(type, fn, opts as EventListenerOptions);
  listeners = [];
});

/** Time passes; promises settle between the timer's ticks. */
async function pass(ms: number): Promise<void> {
  for (let left = ms; left > 0; left -= 20) {
    mock.timers.tick(20);
    for (let i = 0; i < 4; i++) await Promise.resolve();
  }
}
/** The three events of one tap. */
function tap(): void {
  for (const type of ['pointerup', 'touchend', 'click']) globalThis.dispatchEvent(new Event(type));
}
function show(visible: boolean): void {
  page.hidden = !visible;
  page.dispatchEvent(new Event('visibilitychange'));
  if (visible) globalThis.dispatchEvent(new Event('focus'));
}
/** iOS stops the page and the sound: no timer runs while `Date` goes on. */
function freeze(ms: number): void {
  mock.timers.setTime(Date.now() + ms);
}
const count = (c: FakeContext, call: string): number => c.calls.filter((x) => x === call).length;
const only = (): FakeContext => {
  assert.equal(FakeContext.live.length, 1);
  return FakeContext.live[0] as FakeContext;
};

async function playing(settings = {}) {
  const audio = new engine.GameAudio();
  audio.install();
  audio.setMix({ ...mix.DEFAULT_AUDIO, ...settings });
  tap();
  await pass(2000);
  return { audio, ctx: only() };
}

test('healthy: one context, one resume, no repair; a hidden page sleeps after the fade and wakes on return', async () => {
  const { ctx } = await playing();
  await pass(60_000);
  tap();
  assert.deepEqual(ctx.calls, ['resume']);
  show(false);
  await pass(300);
  assert.equal(ctx.state, 'running');
  await pass(60_000);
  assert.deepEqual(ctx.calls, ['resume', 'suspend']);
  show(true);
  await pass(5000);
  assert.deepEqual(ctx.calls, ['resume', 'suspend', 'resume']);
  assert.equal(only(), ctx);
});

test('a quick look away (under the fade) touches nothing', async () => {
  const { ctx } = await playing();
  show(false);
  await pass(200);
  show(true);
  await pass(5000);
  assert.deepEqual(ctx.calls, ['resume']);
});

test('running but the clock stands still: suspended and resumed, with no gesture', async () => {
  const { audio, ctx } = await playing();
  ctx.stuck = true;
  await pass(300);
  const before = ctx.oscillators;
  audio.play('ui:click');
  assert.equal(ctx.oscillators, before, 'no sound piles up on a frozen clock');
  await pass(1200);
  assert.deepEqual(ctx.calls, ['resume', 'suspend', 'resume']);
  assert.equal(only(), ctx);
  const t = ctx.currentTime;
  await pass(500);
  assert.ok(ctx.currentTime > t);
  audio.play('ui:click');
  assert.ok(ctx.oscillators > before);
});

test('the page was frozen before its own suspend: one suspend and resume on return, though the clock moves', async () => {
  const { ctx } = await playing();
  show(false);
  mock.timers.reset();
  mock.timers.enable({ apis: ['setInterval', 'setTimeout', 'Date'], now: 2_000_000 });
  session.type = 'auto';
  show(true);
  assert.deepEqual(ctx.calls, ['resume', 'suspend']);
  assert.equal(session.type, 'playback');
});

test('interrupted while away: suspended by us, then a plain resume on return', async () => {
  const { ctx } = await playing();
  show(false);
  ctx.go('interrupted');
  await pass(1000);
  assert.equal(ctx.state, 'suspended');
  show(true);
  await pass(3000);
  assert.deepEqual(ctx.calls, ['resume', 'suspend', 'resume']);
});

test('interrupted, then the resume is refused: no endless retry; a tap retries, the next one makes a new context', async () => {
  const { ctx } = await playing();
  ctx.answer = 'refuse';
  ctx.suspend = () => {
    ctx.calls.push('suspend');
    return Promise.reject(new Error('no'));
  };
  ctx.go('interrupted');
  await pass(6000);
  const asked = ctx.calls.length;
  await pass(60_000);
  assert.equal(ctx.calls.length, asked, 'it waits for a gesture');
  tap();
  assert.equal(only(), ctx);
  assert.ok(ctx.calls.length > asked, 'the first tap asks again inside the gesture');
  await pass(3000);
  tap();
  assert.equal(ctx.state, 'closed');
  assert.equal(only().state, 'running');
});

test('a resume that never settles after a return ends in a new context, within two taps', async () => {
  const { ctx } = await playing();
  show(false);
  await pass(1000);
  ctx.answer = 'never';
  show(true);
  await pass(5000);
  tap();
  await pass(3000);
  tap();
  await pass(500);
  assert.notEqual(only(), ctx);
  assert.equal(only().state, 'running');
});

test('a resume that only works in a gesture keeps the context', async () => {
  const { ctx } = await playing();
  show(false);
  await pass(1000);
  ctx.answer = 'refuse';
  show(true);
  await pass(5000);
  ctx.answer = 'ok';
  tap();
  await pass(5000);
  assert.equal(only(), ctx);
  assert.equal(ctx.state, 'running');
});

test('a suspend that settles after the return does not leave the sound off', async () => {
  const { ctx } = await playing();
  ctx.holdSuspend = true;
  show(false);
  await pass(500);
  assert.equal(count(ctx, 'suspend'), 1);
  assert.equal(ctx.state, 'running');
  show(true);
  assert.ok(count(ctx, 'resume') > 1, 'resume is asked for although the state still reads running');
  ctx.lateSuspend?.();
  await pass(500);
  assert.equal(ctx.state, 'running');
});

test('a resume that comes through after the page was hidden is put back to sleep', async () => {
  const { ctx } = await playing();
  show(false);
  await pass(1000);
  ctx.answer = 'never';
  show(true);
  show(false);
  await pass(1000);
  ctx.go('running');
  await pass(1000);
  assert.equal(ctx.state, 'suspended');
});

test('a new context keeps the mix and the place, and the music starts on its clock', async () => {
  const { audio, ctx } = await playing({ master: 50, music: 40 });
  await pass(20_000);
  const scape = { ...audio.state.scape! };
  audio.state.scape = scape;
  ctx.stuck = true;
  ctx.cycleHeals = false;
  await pass(3000);
  assert.equal(only(), ctx, 'never replaced outside a gesture');
  tap();
  const fresh = only();
  assert.notEqual(fresh, ctx);
  assert.equal(ctx.calls.at(-1), 'close');
  await pass(1500);
  const kit = audio as unknown as { synth: { kit: { master: FakeNode; buses: { music: { node: FakeNode } } } } };
  assert.equal(kit.synth.kit.master.gain.target, 0.5);
  const music = 0.6 * 0.4 * (scape.gain ?? 1);
  assert.ok(Math.abs(kit.synth.kit.buses.music.node.gain.target - music) < 1e-9);
  assert.ok(fresh.oscillators > 0, 'music is scheduled within 1.5 s, not once the new clock passes the old one');
  assert.equal(audio.state.scape, scape);
  // The old context is let go: its late events do nothing.
  const calls = fresh.calls.length;
  ctx.dispatchEvent(new Event('statechange'));
  await pass(5000);
  assert.equal(fresh.calls.length, calls);
});

test('a device that never gives sound back costs at most three new contexts per return', async () => {
  const { ctx } = await playing();
  FakeContext.stuck = true;
  ctx.stuck = true;
  ctx.cycleHeals = false;
  for (let i = 0; i < 20; i++) {
    await pass(3000);
    for (const c of FakeContext.live) c.cycleHeals = false;
    tap();
    for (const c of FakeContext.live) c.cycleHeals = false;
  }
  assert.equal(FakeContext.all.length, 4);
  show(false);
  await pass(1000);
  show(true);
  await pass(3000);
  tap();
  assert.equal(FakeContext.all.length, 5);
});

test('muted or hidden, nothing wakes, repairs or replaces the context', async () => {
  const { audio, ctx } = await playing();
  audio.setMix({ ...mix.DEFAULT_AUDIO, muted: true });
  await pass(1000);
  const asleep = [...ctx.calls];
  tap();
  show(false);
  await pass(1000);
  show(true);
  ctx.go('interrupted');
  await pass(30_000);
  tap();
  assert.equal(count(ctx, 'resume'), 1);
  assert.deepEqual(asleep, ['resume', 'suspend']);
  ctx.go('suspended');
  audio.setMix({ ...mix.DEFAULT_AUDIO });
  await pass(2000);
  assert.equal(ctx.state, 'running');

  show(false);
  await pass(1000);
  const hidden = ctx.calls.length;
  ctx.go('interrupted');
  await pass(60_000);
  assert.equal(ctx.calls.length, hidden);
  assert.equal(only(), ctx);
});

test('the page comes back without an event: the timer notices', async () => {
  const { ctx } = await playing();
  show(false);
  await pass(1000);
  freeze(60_000);
  page.hidden = false;
  await pass(500);
  assert.equal(ctx.state, 'running');
});
