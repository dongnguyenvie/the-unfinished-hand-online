// Debug kit only (docs/debug-kit.md, `__debug.net`): a WebSocket that fakes the network faults a player meets, so the
// reconnect path (docs/specs/mmo.md §9.5) can be driven headless. Loaded only through
// `if (import.meta.env.VITE_DEBUG_TOOLS === '1') await import(...)`, so a build without the flag has none of it.
import { setHiddenHoldMs, setSocketFactory } from './net-client';
import type { NetFaultOp } from './net-types';

const CONNECTING = 0;
const OPEN = 1;
const CLOSED = 3;
/** How long a connection to an unreachable network takes to fail. */
const FAIL_MS = 300;

let offlineUntil = 0;
/** The network is silent until then: a socket opened meanwhile is held too. */
let stallUntil = 0;
/** The round trip added to every socket (`lag`). */
let lagMs = 0;
let current: FaultySocket | null = null;

/** One direction of a slow link: each task runs `lagMs / 2` and a little jitter late, in the order it came. */
class LagLine {
  private readonly queue: (() => void)[] = [];
  private last = 0;

  run(task: () => void): void {
    if (lagMs === 0 && this.queue.length === 0) return task();
    const now = performance.now();
    this.last = Math.max(this.last, now + lagMs / 2 + (Math.random() * lagMs) / 4);
    this.queue.push(task);
    // Whatever timer fires first runs the oldest task.
    setTimeout(() => this.queue.shift()?.(), this.last - now);
  }
}

class FaultySocket {
  binaryType: BinaryType = 'arraybuffer';
  onopen: ((ev: Event) => void) | null = null;
  onmessage: ((ev: MessageEvent) => void) | null = null;
  onclose: ((ev: CloseEvent) => void) | null = null;
  private readonly real: WebSocket | null;
  /** What the page has been shown: CONNECTING, OPEN, CLOSED. */
  private seen = CONNECTING;
  private stalled = false;
  private release: ReturnType<typeof setTimeout> | null = null;
  private heldIn: (() => void)[] = [];
  private heldOut: Uint8Array[] = [];
  private heldBytes = 0;
  private readonly lagIn = new LagLine();
  private readonly lagOut = new LagLine();

  constructor(url: string) {
    if (performance.now() < offlineUntil) {
      this.real = null;
      setTimeout(() => this.closeLocally(1006), FAIL_MS);
      return;
    }
    const ws = (this.real = new WebSocket(url));
    ws.binaryType = 'arraybuffer';
    ws.onopen = (ev): void =>
      this.deliver(() => {
        this.seen = OPEN;
        this.onopen?.(ev);
      });
    ws.onmessage = (ev: MessageEvent): void => this.deliver(() => this.onmessage?.(ev));
    ws.onclose = (ev: CloseEvent): void =>
      this.deliver(() => {
        this.seen = CLOSED;
        this.onclose?.(ev);
      });
    const left = stallUntil - performance.now();
    if (left > 0) this.stall(left);
  }

  get readyState(): number {
    return this.seen;
  }

  get bufferedAmount(): number {
    return (this.real?.bufferedAmount ?? 0) + this.heldBytes;
  }

  send(data: Uint8Array): void {
    if (this.seen !== OPEN || !this.real) return;
    if (this.stalled) {
      // The caller reuses the view: keep a copy, as the socket's buffer would.
      this.heldOut.push(data.slice());
      this.heldBytes += data.length;
      return;
    }
    const real = this.real;
    if (lagMs === 0) return real.send(data as Uint8Array<ArrayBuffer>);
    const copy = data.slice() as Uint8Array<ArrayBuffer>;
    this.lagOut.run(() => {
      if (real.readyState === OPEN) real.send(copy);
    });
  }

  close(code?: number): void {
    this.stalled = false;
    this.heldIn = [];
    this.heldOut = [];
    this.heldBytes = 0;
    if (this.release !== null) clearTimeout(this.release);
    if (this.real && this.real.readyState <= OPEN) this.real.close(code);
  }

  stall(ms: number): void {
    if (this.seen === CLOSED) return;
    this.stalled = true;
    if (this.release !== null) clearTimeout(this.release);
    this.release = setTimeout(() => this.resume(), ms);
  }

  /** The browser sees the socket die; the real one is left open and silent, for the server to time out. */
  drop(): void {
    if (this.seen === CLOSED) return;
    this.stalled = false;
    this.heldIn = [];
    this.heldOut = [];
    this.heldBytes = 0;
    const real = this.real;
    if (real) real.onopen = real.onmessage = real.onclose = null;
    this.closeLocally(1006);
  }

  private closeLocally(code: number): void {
    if (this.seen === CLOSED) return;
    this.seen = CLOSED;
    this.onclose?.(new CloseEvent('close', { code, wasClean: false }));
  }

  private deliver(fn: () => void): void {
    if (this.stalled) this.heldIn.push(fn);
    else this.lagIn.run(fn);
  }

  private resume(): void {
    this.release = null;
    this.stalled = false;
    const out = this.heldOut;
    this.heldOut = [];
    this.heldBytes = 0;
    if (this.real && this.real.readyState === OPEN) {
      for (let i = 0; i < out.length; i++) this.real.send(out[i] as Uint8Array<ArrayBuffer>);
    }
    const held = this.heldIn;
    this.heldIn = [];
    for (let i = 0; i < held.length; i++) (held[i] as () => void)();
  }
}

/** Every socket the net client opens from now on can be faulted. */
export function installNetFaults(): void {
  setSocketFactory((url) => {
    const s = new FaultySocket(url);
    current = s;
    return s as unknown as WebSocket;
  });
}

/** Fakes `op` on the current socket. */
export function netFault(op: NetFaultOp, ms: number): void {
  if (op === 'hold') {
    setHiddenHoldMs(ms);
    return;
  }
  if (op === 'lag') {
    lagMs = Math.max(ms, 0);
    return;
  }
  const s = current;
  if (op === 'stall') {
    stallUntil = performance.now() + ms;
    s?.stall(ms);
    return;
  }
  if (op === 'offline' || op === 'refuse') offlineUntil = performance.now() + ms;
  s?.drop();
}
