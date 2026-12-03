// Anonymous performance reports (issue 172, client.md §12.4, server.md §5.12): how the game runs on real players'
// machines. The frame times of play (in the world, the tab visible, no quiet screen) go into a fixed histogram; after
// 3 minutes of play one report goes to `POST /perf/reports` by `sendBeacon`, then again when the tab hides or the page
// closes. A report holds a random id made per page load and the machine's kind (GPU string, browser, OS, screen),
// never the account, the hero or anything typed. Players turn it off in Settings; the choice is per device.
// `record` runs every frame and allocates nothing.
import { signal } from '@preact/signals';

import type { HitchCauses } from './hitch-causes';

/** The frame histogram: 1 ms bins up to this, then one bin for longer frames. */
const BINS = 1000;
/** A frame longer than this is a stall (a GPU reset, a debugger, a sleeping laptop), not a frame: left out. */
const MAX_FRAME_MS = 5000;
/** The first report after this much play. */
const FIRST_REPORT_MS = 3 * 60_000;
/** The least time between two reports (the server keeps one row a session and limits each to a few an hour). */
const MIN_GAP_MS = 60_000;

const SETTING_KEY = 'mmo.perfReports.v1';

function loadPerfReports(): boolean {
  try {
    return localStorage.getItem(SETTING_KEY) !== '0';
  } catch {
    return true;
  }
}

/** Whether this device sends reports (Settings; on unless the player turned it off). Never per account, never sent. */
export const perfReportsOn = signal(loadPerfReports());

export function setPerfReports(on: boolean): void {
  perfReportsOn.value = on;
  try {
    localStorage.setItem(SETTING_KEY, on ? '1' : '0');
  } catch {
    // Private mode
  }
}

/** What the page knows besides the frames, read when a report is made. */
export interface PerfContext {
  /** The Graphics setting in force (`?lite` reads as low). */
  graphics(): string;
  /** The Frame rate setting (30, 60, 0 for the display refresh). */
  frameCap(): number;
  /** The render scale the auto resolution reached. */
  autoScale(): number;
  /** The WebGL renderer string. */
  gpu(): string;
  touch(): boolean;
  zone(): string;
  /** Page start to the first drawn world and to the sign-in card (ms), when they happened. */
  firstLoadMs(): number | null;
  signInMs(): number | null;
  /** What was felt as a hitch, counted by cause (hitch-causes.ts). */
  hitches: HitchCauses;
}

export interface PerfReportBody {
  sessionId: string;
  playSeconds: number;
  frames: number;
  fpsAvg: number;
  fpsP5: number;
  frameP50Ms: number;
  frameP95Ms: number;
  frameP99Ms: number;
  hitch50PerMin: number;
  hitch100PerMin: number;
  hitchCauses?: Record<string, number>;
  graphics: string;
  frameCap: number;
  autoScale: number;
  gpu: string;
  browser: string;
  browserMajor: number;
  os: string;
  touch: boolean;
  screenW: number;
  screenH: number;
  dpr: number;
  firstLoadMs?: number;
  signInMs?: number;
  zone: string;
}

/** Browser family and major version from the user agent (only to group reports; the game never acts on it). */
export function browserOf(ua: string): { browser: string; major: number } {
  const pick = (browser: string, re: RegExp): { browser: string; major: number } | null => {
    const m = re.exec(ua);
    return m ? { browser, major: Number(m[1]) || 0 } : null;
  };
  return (
    pick('edge', /Edg(?:e|A|iOS)?\/(\d+)/) ??
    pick('opera', /(?:OPR|OPT)\/(\d+)/) ??
    pick('samsung', /SamsungBrowser\/(\d+)/) ??
    pick('firefox', /(?:Firefox|FxiOS)\/(\d+)/) ??
    pick('chrome', /(?:Chrome|CriOS)\/(\d+)/) ??
    pick('safari', /Version\/(\d+)[^ ]* (?:Mobile\/\S+ )?Safari\//) ?? { browser: 'other', major: 0 }
  );
}

/** OS family from the user agent; an iPad asking for the desktop site reads as macOS with touch points. */
export function osOf(ua: string, touchPoints: number): string {
  if (/iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && touchPoints > 1)) return 'ios';
  if (/Android/.test(ua)) return 'android';
  if (/CrOS/.test(ua)) return 'chromeos';
  if (/Windows/.test(ua)) return 'windows';
  if (/Mac OS X|Macintosh/.test(ua)) return 'macos';
  if (/Linux/.test(ua)) return 'linux';
  return 'other';
}

function sessionId(): string {
  if (typeof crypto.randomUUID === 'function') return crypto.randomUUID();
  // Pages over plain http (a LAN address) have no randomUUID: a version 4 id from random bytes.
  const b = crypto.getRandomValues(new Uint8Array(16));
  b[6] = ((b[6] as number) & 0x0f) | 0x40;
  b[8] = ((b[8] as number) & 0x3f) | 0x80;
  const h = Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}

const round = (x: number, places: number): number => {
  const k = 10 ** places;
  return Math.round(x * k) / k;
};

export class PerfReporter {
  private readonly bins = new Uint32Array(BINS + 1);
  private frames = 0;
  private sumMs = 0;
  private over50 = 0;
  private over100 = 0;
  /** The next frame spans a gap (the zone's start, a hidden tab, a quiet screen): left out. */
  private skip = true;
  private sentAt = -Infinity;
  private sentFrames = 0;
  private firstSent = false;
  private readonly id = sessionId();
  private readonly flushSoon = (): void => {
    this.send();
  };

  private readonly url: string;
  private readonly ctx: PerfContext;

  constructor(url: string, ctx: PerfContext) {
    this.url = url;
    this.ctx = ctx;
    document.addEventListener('visibilitychange', () => {
      this.skip = true;
      this.ctx.hitches.skipNext();
      if (document.visibilityState === 'hidden') this.send();
    });
    window.addEventListener('pagehide', () => this.send());
  }

  /** One frame of play, its time since the last one. Allocates nothing. */
  record(ms: number): void {
    if (this.skip) {
      this.skip = false;
      return;
    }
    if (!(ms > 0) || ms > MAX_FRAME_MS) return;
    this.frames++;
    this.sumMs += ms;
    const bin = ms >= BINS ? BINS : Math.floor(ms);
    this.bins[bin] = (this.bins[bin] as number) + 1;
    if (ms > 50) this.over50++;
    if (ms > 100) this.over100++;
    if (!this.firstSent && this.sumMs >= FIRST_REPORT_MS) {
      this.firstSent = true;
      setTimeout(this.flushSoon, 0);
    }
  }

  /** The frame after this one is left out (a quiet screen just closed, a zone just started). */
  skipNext(): void {
    this.skip = true;
  }

  /** The frame time under which `q` of the frames fall, from the 1 ms bins (the bin's upper edge). */
  private percentile(q: number): number {
    const want = Math.ceil(this.frames * q);
    let seen = 0;
    for (let i = 0; i <= BINS; i++) {
      seen += this.bins[i] as number;
      if (seen >= want) return i + 1;
    }
    return BINS;
  }

  /** The report so far, or null before any play. */
  body(): PerfReportBody | null {
    if (this.frames === 0) return null;
    const ctx = this.ctx;
    const minutes = this.sumMs / 60_000;
    const p95 = this.percentile(0.95);
    const { browser, major } = browserOf(navigator.userAgent);
    const firstLoad = ctx.firstLoadMs();
    const signIn = ctx.signInMs();
    const zone = ctx.zone().toLowerCase();
    const hitchCauses = ctx.hitches.counts();
    return {
      sessionId: this.id,
      playSeconds: Math.round(this.sumMs / 1000),
      frames: this.frames,
      fpsAvg: round((this.frames * 1000) / this.sumMs, 1),
      fpsP5: round(1000 / p95, 1),
      frameP50Ms: this.percentile(0.5),
      frameP95Ms: p95,
      frameP99Ms: this.percentile(0.99),
      hitch50PerMin: round(this.over50 / minutes, 2),
      hitch100PerMin: round(this.over100 / minutes, 2),
      ...(Object.keys(hitchCauses).length > 0 && { hitchCauses }),
      graphics: ctx.graphics(),
      frameCap: ctx.frameCap(),
      autoScale: round(ctx.autoScale(), 3),
      gpu: ctx.gpu().slice(0, 160),
      browser,
      browserMajor: major,
      os: osOf(navigator.userAgent, navigator.maxTouchPoints || 0),
      touch: ctx.touch(),
      screenW: Math.round(window.innerWidth),
      screenH: Math.round(window.innerHeight),
      dpr: round(window.devicePixelRatio || 1, 3),
      ...(firstLoad === null ? {} : { firstLoadMs: Math.round(firstLoad) }),
      ...(signIn === null ? {} : { signInMs: Math.round(signIn) }),
      zone: /^[a-z0-9:_-]{0,32}$/.test(zone) ? zone : '',
    };
  }

  /** Sends the report when one is due: after the first 3 minutes, with new frames, at most once a minute. */
  send(): void {
    if (!this.firstSent || this.frames === this.sentFrames || !perfReportsOn.peek()) return;
    const now = performance.now();
    if (now - this.sentAt < MIN_GAP_MS) return;
    const body = this.body();
    if (!body) return;
    // text/plain: a beacon with no preflight. Off a beacon (an old browser), a keepalive fetch.
    const json = JSON.stringify(body);
    let sent = false;
    try {
      sent = navigator.sendBeacon?.(this.url, json) ?? false;
    } catch {
      sent = false;
    }
    if (!sent) {
      void fetch(this.url, { method: 'POST', body: json, keepalive: true, credentials: 'omit' }).catch(() => {});
    }
    this.sentAt = now;
    this.sentFrames = this.frames;
  }
}
