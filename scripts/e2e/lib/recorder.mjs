// Records clips of a page for the videos (flows/intro-video.mjs, flows/class-video.mjs): the picture through CDP
// `Page.startScreencast` (each JPEG with its timestamp, so ffmpeg can lay the frames out in real time), and the game's
// own sound through a tap on WebAudio (every node connected to the speakers is also connected to a MediaStream, which
// a MediaRecorder keeps). Also the overlays the intro video draws over the game: a title card, a chapter label and the
// mouse hints of the camera section. All of it is added by a flow to its own browser page; nothing of it is in the web
// app.
import { mkdirSync, writeFileSync } from 'node:fs';
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';

import { sleep } from './stack.mjs';

/**
 * Runs in the page before its own scripts (`context.addInitScript`): the sound tap and its recorder.
 * `__introRec.start()` resolves with the wall clock (ms) of the first recorded sample, or 0 when the page has no
 * sound yet (the AudioContext is made on the first gesture); `stop()` with the recording as base64 WebM/Opus.
 */
export function audioTapScript() {
  const { AudioNode, AudioDestinationNode, MediaRecorder } = globalThis;
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (dest, ...rest) {
    const out = connect.call(this, dest, ...rest);
    try {
      if (dest instanceof AudioDestinationNode) {
        const ctx = this.context;
        if (!ctx.__introTap) {
          ctx.__introTap = ctx.createMediaStreamDestination();
          globalThis.__introTapCtx = ctx;
        }
        connect.call(this, ctx.__introTap, ...rest);
      }
    } catch {
      /* a node that cannot feed a stream: the speakers still get it */
    }
    return out;
  };
  globalThis.__introRec = {
    rec: null,
    chunks: [],
    start() {
      const ctx = globalThis.__introTapCtx;
      if (!ctx || typeof MediaRecorder === 'undefined') return 0;
      const rec = new MediaRecorder(ctx.__introTap.stream, {
        mimeType: 'audio/webm;codecs=opus',
        audioBitsPerSecond: 160_000,
      });
      this.rec = rec;
      this.chunks = [];
      rec.ondataavailable = (e) => e.data.size && this.chunks.push(e.data);
      return new Promise((res) => {
        rec.onstart = () => res(performance.timeOrigin + performance.now());
        rec.start(1000);
      });
    },
    stop() {
      const rec = this.rec;
      if (!rec) return '';
      return new Promise((res) => {
        rec.onstop = async () => {
          const buf = new Uint8Array(await new Blob(this.chunks, { type: 'audio/webm' }).arrayBuffer());
          let s = '';
          for (let i = 0; i < buf.length; i += 0x8000) s += String.fromCharCode(...buf.subarray(i, i + 0x8000));
          this.rec = null;
          res(btoa(s));
        };
        rec.stop();
      });
    },
  };
}

/** One clip at a time per page: `start(name)`, then `stop()`; `mark(name)` notes a moment in seconds from the start. */
export class Recorder {
  /** `cast`: the screencast's largest size, JPEG quality and which frames it sends (every second one of 60: 30 fps). */
  constructor(dir, cast = {}) {
    this.dir = dir;
    this.cast = { quality: 90, maxWidth: 1280, maxHeight: 720, everyNthFrame: 2, ...cast };
    /** name -> {frames: [{file, t}], audio: {file, t0} | null, marks: {name: seconds}, t0} */
    this.clips = new Map();
    mkdirSync(dir, { recursive: true });
  }

  async start(p, name) {
    const dir = join(this.dir, name);
    mkdirSync(dir, { recursive: true });
    const clip = { name, dir, frames: [], audio: null, marks: {}, t0: 0, pending: [] };
    const cdp = await p.context.newCDPSession(p.page);
    cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
      cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {});
      const file = join(dir, `${String(clip.frames.length).padStart(5, '0')}.jpg`);
      // `t` when the frame was drawn (CDP), `w` when it arrived: the cut uses `t` when the two agree.
      clip.frames.push({ file, t: metadata.timestamp * 1000, w: Date.now() });
      clip.pending.push(writeFile(file, Buffer.from(data, 'base64')));
    });
    const audioT0 = await p.page.evaluate(() => globalThis.__introRec?.start() ?? 0).catch(() => 0);
    await cdp.send('Page.startScreencast', { format: 'jpeg', ...this.cast });
    clip.t0 = Date.now();
    clip.audioT0 = audioT0;
    this.active = { p, cdp, clip };
    this.clips.set(name, clip);
    return clip;
  }

  /** Seconds since the clip started, saved under `name` (the cut starts segments there). */
  mark(name) {
    const { clip } = this.active;
    clip.marks[name] = (Date.now() - clip.t0) / 1000;
    return clip.marks[name];
  }

  /** Every clip so far (`clips.json` in the folder too): what lib/intro-cut.mjs reads. */
  manifest() {
    const clips = Object.fromEntries(
      [...this.clips].map(([name, c]) => [
        name,
        { t0: c.t0, t1: c.t1, frames: c.frames, audio: c.audio, marks: c.marks },
      ]),
    );
    writeFileSync(join(this.dir, 'clips.json'), JSON.stringify(clips));
    return clips;
  }

  async stop() {
    const { p, cdp, clip } = this.active;
    this.active = null;
    await cdp.send('Page.stopScreencast').catch(() => {});
    await sleep(150);
    await cdp.detach().catch(() => {});
    clip.t1 = Date.now();
    const b64 = clip.audioT0 ? await p.page.evaluate(() => globalThis.__introRec.stop()).catch(() => '') : '';
    if (b64) {
      const file = join(clip.dir, 'audio.webm');
      writeFileSync(file, Buffer.from(b64, 'base64'));
      clip.audio = { file, t0: clip.audioT0 };
    }
    await Promise.all(clip.pending);
    delete clip.pending;
    return clip;
  }
}

// ---- Overlays ------------------------------------------------------------------------------------------------------

/**
 * The overlay's style: the game's paper and ink (features/world/styles/ui.css), above everything. The tutorial plate
 * (`#guide`) is hidden: it sits where the camera hints go.
 */
const OVERLAY_CSS = `
#guide{display:none!important}
#intro-layer{position:fixed;inset:0;z-index:2147483000;pointer-events:none;font-family:var(--display,'Alegreya',Georgia,serif);color:var(--ink,#4a2e18)}
#intro-layer .card{position:absolute;inset:0;display:grid;place-items:center;transition:opacity .6s ease;background:radial-gradient(circle at 50% 50%,rgba(241,235,220,.2),rgba(232,226,212,.6) 80%)}
#intro-layer .card .plate{padding:34px 64px 38px;text-align:center;background:var(--paper,#f1ebdc);border:2px solid var(--pen,#623c1e);border-radius:var(--wobble,6px);box-shadow:3px 4px 0 rgba(98,60,30,.18)}
#intro-layer .card .kicker{margin:0 0 6px;font-size:24px;color:var(--red-ink,#b3341f);letter-spacing:.04em}
#intro-layer .card h1{margin:0;font:700 84px/1.05 var(--display,'Alegreya',Georgia,serif);color:var(--pen,#623c1e)}
#intro-layer .card .sub{margin:12px 0 0;font-size:28px}
#intro-layer .card .big{display:inline-block;margin-top:18px;padding:10px 34px 14px;font:700 44px/1 var(--display,'Alegreya',serif);color:#fff8e8;background:var(--red-ink,#b3341f);border:2px solid var(--pen,#623c1e);border-radius:var(--wobble,6px)}
#intro-layer .card .path{margin:16px 0 0;font:700 34px/1 'Atkinson Hyperlegible',sans-serif;color:var(--blue-ink,#2c4a7a)}
#intro-layer .label{position:absolute;top:66px;left:50%;transform:translateX(-50%);padding:6px 22px 8px;font:700 26px/1.1 var(--display,'Alegreya',serif);background:var(--paper,#f1ebdc);border:1.6px solid var(--pen,#623c1e);border-radius:var(--wobble,6px);box-shadow:2px 3px 0 rgba(98,60,30,.16);transition:opacity .4s ease;white-space:nowrap}
#intro-layer .hint{position:absolute;left:50%;bottom:176px;transform:translateX(-50%);display:flex;align-items:center;gap:18px;padding:12px 26px 14px;background:var(--paper,#f1ebdc);border:1.8px solid var(--pen,#623c1e);border-radius:var(--wobble,6px);box-shadow:2px 3px 0 rgba(98,60,30,.18);transition:opacity .35s ease}
#intro-layer .hint svg{width:54px;height:78px;flex:none}
#intro-layer .hint .k{display:block;font:700 30px/1.1 var(--display,'Alegreya',serif);color:var(--red-ink,#b3341f)}
#intro-layer .hint .w{display:block;font:400 26px/1.2 var(--display,'Alegreya',serif)}
#intro-layer .cursor{position:absolute;width:26px;height:26px;margin:-4px 0 0 -4px;transition:opacity .3s ease}
#intro-layer .big-title{position:absolute;inset:0;display:grid;place-items:center;background:rgba(232,226,212,.55);transition:opacity .5s ease}
#intro-layer .big-title span{padding:18px 48px 22px;font:700 60px/1 var(--display,'Alegreya',serif);text-transform:uppercase;letter-spacing:.04em;color:var(--pen,#623c1e);background:var(--paper,#f1ebdc);border:2px solid var(--pen,#623c1e);border-radius:var(--wobble,6px);box-shadow:3px 4px 0 rgba(98,60,30,.18)}
`;

/** A mouse drawn in ink; `button` 'right' fills the right button, 'wheel' the wheel. */
export const mouseSvg = (button) => `<svg viewBox="0 0 54 78" aria-hidden="true">
<rect x="3" y="3" width="48" height="72" rx="24" fill="#fff8e8" stroke="#623c1e" stroke-width="3"/>
<path d="M3 30 H51 M27 3 V30" stroke="#623c1e" stroke-width="3" fill="none"/>
${button === 'right' ? '<path d="M27 3.5 A23.5 23.5 0 0 1 50.5 27 V30 H27 Z" fill="#b3341f" opacity=".85"/>' : ''}
<rect x="22" y="10" width="10" height="15" rx="5" fill="${button === 'wheel' ? '#b3341f' : '#fff8e8'}" stroke="#623c1e" stroke-width="2.5"/>
</svg>`;

const CURSOR_SVG = `<svg viewBox="0 0 26 26"><path d="M3 2 L3 21 L8 16.5 L11.5 24 L15 22.5 L11.6 15.2 L18 15 Z" fill="#fff8e8" stroke="#2a1a0c" stroke-width="2" stroke-linejoin="round"/></svg>`;

/** Puts the overlay layer in the page (again after a reload); `html` replaces its content. */
export function overlay(p, html) {
  return p.page.evaluate(
    ({ css, html }) => {
      const doc = globalThis.document;
      let layer = doc.getElementById('intro-layer');
      if (!layer) {
        const style = doc.createElement('style');
        style.textContent = css;
        doc.head.append(style);
        layer = doc.createElement('div');
        layer.id = 'intro-layer';
        doc.body.append(layer);
      }
      layer.innerHTML = html;
    },
    { css: OVERLAY_CSS, html },
  );
}

export const clearOverlay = (p) => overlay(p, '');

/** Fades the overlay's children out, then empties it. */
export async function fadeOverlay(p, ms = 600) {
  await p.page.evaluate(() => {
    for (const el of globalThis.document.querySelectorAll('#intro-layer > *')) el.style.opacity = '0';
  });
  await sleep(ms);
  await clearOverlay(p);
}

const escHtml = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

export const labelHtml = (text) => `<div class="label">${escHtml(text)}</div>`;
export const bigTitleHtml = (text) => `<div class="big-title"><span>${escHtml(text)}</span></div>`;
export const hintHtml = (button, key, what) =>
  `<div class="hint">${mouseSvg(button)}<div><span class="k">${escHtml(key)}</span><span class="w">${escHtml(what)}</span></div></div>`;
export const cursorHtml = (x, y) => `<div class="cursor" style="left:${x}px;top:${y}px">${CURSOR_SVG}</div>`;
/** A title card: `lines` is `{kicker?, title, sub?, big?, path?}`. */
export const cardHtml = ({ kicker, title, sub, big, path }) =>
  `<div class="card"><div class="plate">${kicker ? `<p class="kicker">${escHtml(kicker)}</p>` : ''}<h1>${escHtml(title)}</h1>${
    sub ? `<p class="sub">${escHtml(sub)}</p>` : ''
  }${big ? `<span class="big">${escHtml(big)}</span>` : ''}${path ? `<p class="path">${escHtml(path)}</p>` : ''}</div></div>`;

/** Moves the drawn cursor (the screencast has no real one) to page pixels. */
export function moveCursor(p, x, y) {
  return p.page.evaluate(
    ({ x, y }) => {
      const c = globalThis.document.querySelector('#intro-layer .cursor');
      if (c) {
        c.style.left = `${x}px`;
        c.style.top = `${y}px`;
      }
    },
    { x, y },
  );
}

/**
 * A right-button drag from (x0, y0) by (dx, dy) over `ms`, in small real mouse moves (the game reads `movementX/Y` of
 * its pointer events), with the drawn cursor following.
 */
export async function rightDrag(p, x0, y0, dx, dy, ms) {
  const { mouse } = p.page;
  await mouse.move(x0, y0);
  await moveCursor(p, x0, y0);
  await mouse.down({ button: 'right' });
  const steps = Math.max(8, Math.round(ms / 25));
  for (let i = 1; i <= steps; i++) {
    // Ease in and out, so the turn starts and stops softly.
    const k = 0.5 - 0.5 * Math.cos((Math.PI * i) / steps);
    const x = x0 + dx * k;
    const y = y0 + dy * k;
    await mouse.move(x, y);
    await moveCursor(p, x, y);
    await sleep(ms / steps);
  }
  await mouse.up({ button: 'right' });
}

/** `n` wheel notches (positive zooms out), one every `everyMs`. */
export async function wheel(p, x, y, n, everyMs = 220) {
  await p.page.mouse.move(x, y);
  for (let i = 0; i < Math.abs(n); i++) {
    await p.page.mouse.wheel(0, Math.sign(n) * 100);
    await sleep(everyMs);
  }
}
