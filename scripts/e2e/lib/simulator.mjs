// Safari in an iOS Simulator for the e2e flows, with the few of Playwright's calls that a flow needs. Nothing has to be
// allowed on the Mac (safaridriver asks for a password once): the page itself asks a small server here what to do. The
// script that does it goes into the run's own web build. Touches are made in the page, so the browser's own gestures are
// not in them. `udid`: a device of `xcrun simctl list devices` (Xcode's runtime for iOS must be installed).
/* global document, KeyboardEvent, PointerEvent -- in the page */
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import http from 'node:http';
import { join } from 'node:path';

import { freePort, sleep } from './stack.mjs';

const simctl = (...args) =>
  execFileSync('xcrun', ['simctl', ...args], {
    stdio: 'pipe',
    env: { DEVELOPER_DIR: '/Applications/Xcode.app/Contents/Developer', ...process.env },
  });

/** In the page: asks for the next call, runs it and sends what it gave. */
function obey(server) {
  const g = /** @type {any} */ (globalThis);
  // A made-up touch has no pointer that could be captured.
  g.Element.prototype.setPointerCapture = () => {};
  // The Simulator's GPU takes 32 bytes of colour a pixel (phones since 2017 take 64) and the scene's target has 48: with
  // half floats, which the renderer falls back to, it has 32.
  const ext = g.WebGL2RenderingContext.prototype.getExtension;
  g.WebGL2RenderingContext.prototype.getExtension = function (name) {
    return name === 'EXT_color_buffer_float' ? null : ext.call(this, name);
  };
  const loop = async () => {
    for (;;) {
      let call;
      try {
        call = await (await g.fetch(`${server}/next`)).json();
      } catch {
        await new Promise((res) => setTimeout(res, 500));
        continue;
      }
      if (!call.id) continue;
      const out = { id: call.id };
      try {
        out.value = await new Function('arg', `return (${call.src})(arg)`)(call.arg);
      } catch (e) {
        out.error = String(e?.stack ?? e);
      }
      await g.fetch(`${server}/done`, { method: 'POST', body: JSON.stringify(out) }).catch(() => {});
    }
  };
  void loop();
}

/** A found element, by selector and text. */
class Found {
  constructor(page, sel, text) {
    Object.assign(this, { page, sel, text });
  }
  first = () => this;
  count = () =>
    this.page.evaluate(
      ({ sel, text }) =>
        [...document.querySelectorAll(sel)].filter((e) => !text || e.textContent.includes(text)).length,
      { sel: this.sel, text: this.text },
    );
  async waitFor({ state = 'visible', timeout = 30_000 } = {}) {
    for (const end = Date.now() + timeout; (await this.count()) > 0 !== (state === 'visible'); await sleep(200))
      if (Date.now() > end) throw new Error(`${this.sel} is not ${state} after ${timeout} ms`);
  }
  async click({ timeout } = {}) {
    await this.waitFor({ timeout });
    await this.page.evaluate(
      ({ sel, text }) => [...document.querySelectorAll(sel)].find((e) => !text || e.textContent.includes(text)).click(),
      { sel: this.sel, text: this.text },
    );
  }
  boundingBox = () =>
    this.page.evaluate((sel) => {
      const { x, y, width, height } = document.querySelector(sel).getBoundingClientRect();
      return { x, y, width, height };
    }, this.sel);
}

/** Both the context and its only page. */
export class Simulator {
  static async open(udid, stack) {
    const s = new Simulator();
    Object.assign(s, { udid, stack, init: [], calls: [], waiting: new Map(), n: 0, at: { x: 0, y: 0 } });
    simctl('bootstatus', udid, '-b');
    s.port = await freePort();
    s.server = http.createServer((req, res) => {
      res.setHeader('access-control-allow-origin', stack.webUrl);
      res.setHeader('cross-origin-resource-policy', 'cross-origin');
      if (req.url === '/next') {
        // One page: an older question is from a page that is gone.
        s.next?.end('{}');
        s.next = res;
        return s.send();
      }
      let body = '';
      req.on('data', (d) => (body += d));
      req.on('end', () => {
        res.end();
        const { id, value, error } = JSON.parse(body || '{}');
        const w = s.waiting.get(id);
        s.waiting.delete(id);
        if (error) w?.rej(new Error(error));
        else w?.res(value);
      });
    });
    await new Promise((res) => s.server.listen(s.port, '127.0.0.1', res));
    s.html = join(stack.o.logDir, 'web-dist/play/index.html');
    s.clean = readFileSync(s.html, 'utf8');
    return s;
  }

  send() {
    if (!this.next || !this.calls.length) return;
    this.next.end(JSON.stringify(this.calls.shift()));
    this.next = null;
  }

  pages = () => [this];
  on() {}
  addInitScript = async (f, arg) => void this.init.push(`(${f})(${JSON.stringify(arg) ?? ''});`);

  async goto(url) {
    // Every scene's page has the same origin: the one before left its hero signed in.
    const fresh = `if (localStorage.getItem('sim') !== '${this.port}') {
      localStorage.clear();
      localStorage.setItem('sim', '${this.port}');
    }`;
    const script = [fresh, ...this.init, `(${obey})('http://127.0.0.1:${this.port}');`]
      .join('\n')
      .replaceAll('</', '<\\/');
    writeFileSync(
      this.html,
      this.clean.replace('<head>', () => `<head><script>${script}</script>`),
    );
    simctl('openurl', this.udid, url);
  }

  evaluate(f, arg) {
    return new Promise((res, rej) => {
      const id = ++this.n;
      this.waiting.set(id, { res, rej });
      this.calls.push({ id, src: String(f), arg });
      this.send();
    });
  }

  async waitForFunction(f, arg, { timeout }) {
    for (const end = Date.now() + timeout; !(await this.evaluate(f, arg)); await sleep(200))
      if (Date.now() > end) throw new Error(`not true after ${timeout} ms: ${f}`);
  }

  locator = (sel, { hasText } = {}) => new Found(this, sel, hasText);

  keyboard = {
    press: (key) =>
      this.evaluate((key) => {
        for (const t of ['keydown', 'keyup'])
          (document.activeElement ?? document.body).dispatchEvent(
            new KeyboardEvent(t, { key, code: key, bubbles: true, cancelable: true }),
          );
      }, key),
  };

  /** A finger: it goes to the element it came down on, as a captured one does. */
  finger(type) {
    return this.evaluate(
      ({ type, x, y }) => {
        const g = /** @type {any} */ (globalThis);
        if (type === 'pointerdown') g.__under = document.elementFromPoint(x, y);
        const o = { pointerId: 77, pointerType: 'touch', isPrimary: true, bubbles: true, cancelable: true };
        g.__under?.dispatchEvent(new PointerEvent(type, { ...o, clientX: x, clientY: y }));
      },
      { type, ...this.at },
    );
  }

  mouse = {
    move: async (x, y) => {
      this.at = { x, y };
      await this.finger('pointermove');
    },
    down: () => this.finger('pointerdown'),
    up: () => this.finger('pointerup'),
  };

  screenshot = async ({ path }) => void simctl('io', this.udid, 'screenshot', '--type=jpeg', path);

  async close() {
    writeFileSync(this.html, this.clean);
    simctl('terminate', this.udid, 'com.apple.mobilesafari');
    this.next?.end('{}');
    this.server.close();
    this.server.closeAllConnections();
  }
}
