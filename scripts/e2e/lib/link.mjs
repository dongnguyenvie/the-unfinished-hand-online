// A phone's link for the e2e flows: a TCP proxy in front of the game server, so that the browser, its worker and the
// server all run as they are and only the wire is bad (it serves any browser, and it costs the page nothing).
// TCP keeps the order: each direction has its own delay and jitter, and a lost packet stops that direction until it is
// sent again (`stopMs`), then everything behind it comes in one burst. `set(null)`: a clean wire.
import net from 'node:net';

/** `rtt` ms both ways together, `jitter` ms a packet on top, `loss` 0..1 a packet, `stop`: ms a loss stops it. */
export const LTE = { rtt: [60, 120], jitter: 20, loss: 0.015, stop: [200, 600] };

/** A small seeded generator (mulberry32): the same faults at the same packets in every run. */
function random(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const between = ([lo, hi], r) => lo + (hi - lo) * r;

/** One direction: chunks leave in order, each not before the one ahead of it. */
class Way {
  constructor(link, to, way) {
    this.link = link;
    this.to = to;
    this.way = way;
    this.free = 0;
    this.queue = [];
    this.timer = null;
  }

  push(chunk) {
    const { on, rand } = this.link;
    const now = performance.now();
    let at = now;
    if (on) {
      // The round trip wanders slowly between its ends, as a cell's load does.
      const wander = 0.5 + 0.5 * Math.sin(now / 7000);
      at += between(on.rtt, wander) / 2 + rand() * on.jitter;
      if (rand() < on.loss) {
        const stop = between(on.stop, rand());
        at += stop;
        this.link.stops.push({ way: this.way, ms: Math.round(stop), at: Date.now() });
      }
    }
    this.free = Math.max(this.free, at);
    this.queue.push([this.free, chunk]);
    this.pump();
  }

  pump() {
    clearTimeout(this.timer);
    const now = performance.now();
    while (this.queue.length && this.queue[0][0] <= now + 0.5) {
      const [, chunk] = this.queue.shift();
      if (chunk === null) this.to.end();
      else if (!this.to.destroyed) this.to.write(chunk);
    }
    if (this.queue.length) this.timer = setTimeout(() => this.pump(), Math.max(0, this.queue[0][0] - now));
  }
}

export class Link {
  /** Listens on `port` of 127.0.0.1 and passes on to `target`. */
  static async open(port, target) {
    const link = new Link();
    link.server = net.createServer((client) => {
      const server = net.connect(target, '127.0.0.1');
      client.setNoDelay(true);
      server.setNoDelay(true);
      const up = new Way(link, server, 'up');
      const down = new Way(link, client, 'down');
      client.on('data', (d) => up.push(d));
      server.on('data', (d) => down.push(d));
      client.on('end', () => up.push(null));
      server.on('end', () => down.push(null));
      client.on('error', () => server.destroy());
      // The server closes right after its last message, and inputs still on their way then reset its socket: what it
      // sent before that is on the wire and arrives first.
      server.on('error', () => down.push(null));
    });
    await new Promise((res, rej) => link.server.once('error', rej).listen(port, '127.0.0.1', res));
    return link;
  }

  constructor() {
    this.set(null);
  }

  /** The wire from now on; `stops` starts again, and so do the faults. */
  set(on) {
    this.on = on;
    this.rand = random(7);
    this.stops = [];
  }

  close() {
    this.server.close();
    this.server.closeAllConnections?.();
  }
}
