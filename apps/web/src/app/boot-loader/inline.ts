// The first-load screen's script (client.md §12.3). `vite-plugin.ts` compiles it to a small ES2017 script and writes
// it into `play/index.html` right after the screen's markup, so it runs before the first paint and before any bundle
// arrives. It shows the bar, the % and the step in the page's language (`?lang=`, then the saved choice, then
// Vietnamese, as shared/i18n does; never the browser's), counts the boot's bytes as each file arrives (the build's list
// of files and sizes), takes the app's reports through `window.__boot` (boot-loader.ts) and between them eases the
// bar towards the end of the step it is in, so it always moves, never goes back and never reaches 100 % before `done`.
// After `done` it leaves the DOM: nothing of it runs once the game does.
import type { BootLoader, BootPhase, BootReason } from './boot-loader';

interface BootData {
  /** Language → key → line: `app.title` and the `boot.*` keys of the locales. */
  text: Record<string, Record<string, string>>;
  /** Path → bytes of every JS and CSS file the boot loads before it runs (empty under the dev server). */
  code: Record<string, number>;
  /** Language → path and bytes of the game's text chunk. */
  world: Record<string, [string, number]>;
}

/** The build's data (vite-plugin.ts puts it in place of this name). */
declare const __BOOT_DATA__: BootData;

/**
 * The steps of a first load, in order. `weight`: the step's share of the bar. The two downloads, `code` and `world`,
 * share `DOWNLOAD` by their bytes in the build (below). The cold first visits in docs/performance.md ("First load")
 * set the split: over slow 4G a phone spends about 94 % of the wait downloading and the programs take a fraction of a
 * second, while on Windows (ANGLE D3D11) the files come at once and the programs and the first frame take 7 to 10 s.
 * The shares favour the slow step of each: a step done early makes the bar run ahead (it never waits), one too small
 * would leave it crawling. `tau`: seconds the bar takes to cover two thirds of what is left of the step when nothing is
 * reported meanwhile. Within a step the bar eases at most to `CREEP` of what is left of it.
 */
const PHASES: { id: BootPhase; weight: number; label: string; tau: number }[] = [
  { id: 'code', weight: 0.6, label: 'boot.step.code', tau: 5 },
  { id: 'world', weight: 0.1, label: 'boot.step.world', tau: 2 },
  { id: 'gfx', weight: 0.25, label: 'boot.step.gfx', tau: 4 },
  { id: 'account', weight: 0.05, label: 'boot.step.account', tau: 2 },
];
/** The share of the bar the two downloads take together. */
const DOWNLOAD = 0.7;
const CREEP = 0.85;
/** Seconds with no file in and no report before the card says it is slow. */
const STALL_S = 20;
/** Seconds before the first-visit hint shows (a return visit is done by then). */
const HINT_S = 3;
/**
 * A boot done within this many ms of the page (a return visit, files from the cache) skips the run to 100 % and the
 * fade: the card only starts to fade in at 200 ms (inline.css), so at most a faint flash shows.
 */
const SKIP_MS = 400;
/** After `done` the bar runs to 100 % at no less than this many bars a second. */
const FINISH_RATE = 4;

(() => {
  const root = document.getElementById('boot');
  if (!root) return;
  const data = __BOOT_DATA__;
  const $ = <E extends Element>(sel: string): E => root.querySelector(sel) as E;

  let saved: string | null = null;
  try {
    saved = localStorage.getItem('game.lang');
  } catch {
    // Storage refused: the URL or the default.
  }
  const known = (v: string | null): string | null => (v && data.text[v] ? v : null);
  const lang = known(new URLSearchParams(location.search).get('lang')) ?? known(saved) ?? 'vi';
  document.documentElement.lang = lang;
  const line = (key: string): string => data.text[lang]?.[key] ?? data.text['en']?.[key] ?? '';

  // Rotated mode's host (app/rotated-mode.ts `rotatedHost`, the same test): it boots no game but holds a turned frame
  // of this page, whose own loader takes over as soon as it runs. Until then this one is turned like the frame.
  let rotWanted = window.name === 'mmo-rotated-wanted';
  try {
    rotWanted ||= localStorage.getItem('mmo.rotated') === '1';
  } catch {
    // Storage refused: the tab's name only.
  }
  if (window.parent === window && rotWanted && matchMedia('(orientation: portrait) and (pointer: coarse)').matches)
    root.classList.add('boot-rot');

  const fill = $<HTMLElement>('.boot-fill');
  const ink = $<HTMLElement>('.boot-ink');
  const head = $<HTMLElement>('.boot-head');
  const bar = $<HTMLElement>('.boot-bar');
  const step = $<HTMLElement>('.boot-step');
  const pct = $<HTMLElement>('.boot-pct');
  const hint = $<HTMLElement>('.boot-hint');
  const help = $<HTMLElement>('.boot-help');
  $<HTMLElement>('.boot-name').textContent = line('app.title');
  hint.textContent = line('boot.hint');
  bar.setAttribute('aria-label', line('boot.label'));
  const reload = $<HTMLButtonElement>('.boot-reload');
  reload.textContent = line('boot.reload');
  reload.addEventListener('click', () => location.reload());

  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (calm) root.classList.add('boot-calm');

  const share = PHASES.map(() => 0);
  const t0 = performance.now();
  let shown = 0;
  let creep = 0;
  let last = t0;
  let lastNews = t0;
  let finished = false;
  let gone = false;
  let failed = false;
  let stalled = false;
  let drawnPct = -1;
  let drawnShown = -1;
  let drawnStep = -1;

  const real = (): number => {
    let r = 0;
    for (let i = 0; i < PHASES.length; i++) r += PHASES[i]!.weight * share[i]!;
    return r;
  };
  /** The first step not done, or -1. */
  const active = (): number => {
    for (let i = 0; i < share.length; i++) if (share[i]! < 1) return i;
    return -1;
  };
  const indexOf = (phase: BootPhase): number => {
    for (let i = 0; i < PHASES.length; i++) if (PHASES[i]!.id === phase) return i;
    return -1;
  };

  const news = (): void => {
    lastNews = performance.now();
    if (stalled && !failed) {
      stalled = false;
      help.hidden = true;
      delete root.dataset.reason;
    }
  };

  const set = (i: number, s: number): void => {
    const v = s > 1 ? 1 : s;
    if (gone || i < 0 || !(v > share[i]!)) return;
    share[i] = v;
    news();
  };

  // The boot's bytes, counted as each file arrives (also from the HTTP cache: a resource entry comes either way).
  let codeTotal = 0;
  for (const k in data.code) codeTotal += data.code[k]!;
  let codeIn = 0;
  const seen: Record<string, true> = {};
  const [worldPath, worldBytes] = data.world[lang] ?? ['', 0];
  if (codeTotal > 0 && worldBytes > 0) {
    PHASES[0]!.weight = (DOWNLOAD * codeTotal) / (codeTotal + worldBytes);
    PHASES[1]!.weight = DOWNLOAD - PHASES[0]!.weight;
  }
  const onFile = (e: PerformanceEntry): void => {
    if (gone) return;
    lastNews = performance.now();
    let path: string;
    try {
      path = new URL(e.name).pathname;
    } catch {
      return;
    }
    if (seen[path]) return;
    seen[path] = true;
    const bytes = data.code[path];
    if (bytes !== undefined && codeTotal > 0) {
      codeIn += bytes;
      // The last file in still has to run: the boot says when (`progress('code', 1)`).
      set(0, Math.min(0.97, codeIn / codeTotal));
    } else if (path === worldPath) set(1, 0.9);
  };
  let files: PerformanceObserver | null = null;
  try {
    files = new PerformanceObserver((list) => list.getEntries().forEach(onFile));
    files.observe({ type: 'resource', buffered: true });
  } catch {
    // No resource timing: the bar eases on reports only.
  }

  const reasonOf = (detail: string): BootReason => {
    if (/webgl2/i.test(detail)) return 'webgl';
    // A program that failed to compile or link (gfx/gl.js) is the device's graphics stack too.
    if (/float textures|context lost|gpu|failed to (link|compile)/i.test(detail)) return 'gpu';
    if (/SharedArrayBuffer|crossOriginIsolated/i.test(detail)) return 'isolation';
    if (
      !navigator.onLine ||
      /fetch|network|dynamically imported module|importing a module script|load failed|chunk/i.test(detail)
    )
      return 'network';
    return 'error';
  };

  /** `why`: the card's `data-reason` (a reason, or `stall`), for tests and a support screenshot's inspector. */
  const showHelp = (why: string, title: string, body: string, detail: string): void => {
    root.dataset.reason = why;
    $<HTMLElement>('.boot-help-title').textContent = title;
    $<HTMLElement>('.boot-help-body').textContent = body;
    const d = $<HTMLElement>('.boot-help-detail');
    d.textContent = detail;
    d.hidden = !detail;
    help.hidden = false;
  };

  const remove = (): void => {
    if (gone) return;
    gone = true;
    files?.disconnect();
    clearInterval(watch);
    root.remove();
    document.getElementById('boot-style')?.remove();
  };

  const draw = (): void => {
    const a = active();
    const s = finished ? PHASES.length : a < 0 ? PHASES.length - 1 : a;
    if (s !== drawnStep) {
      drawnStep = s;
      step.textContent = line(finished ? 'boot.step.done' : PHASES[s]!.label);
    }
    const n = Math.floor(shown * 100 + 1e-6);
    if (n !== drawnPct) {
      drawnPct = n;
      pct.textContent = `${n}%`;
      bar.setAttribute('aria-valuenow', String(n));
    }
    if (Math.abs(shown - drawnShown) > 0.0004) {
      drawnShown = shown;
      // The fill slides in from the left and its hatching stays put; the pencil rides its edge.
      const x = (1 - shown) * 100;
      fill.style.transform = head.style.transform = `translateX(${-x}%)`;
      ink.style.transform = `translateX(${x}%)`;
    }
  };

  let outAt = 0;
  const frame = (now: number): void => {
    if (gone) return;
    const dt = Math.min(0.25, Math.max(0, (now - last) / 1000));
    last = now;
    const r = real();
    let goal = 1;
    if (!finished) {
      const a = active();
      const ceiling = a < 0 ? r : r + PHASES[a]!.weight * (1 - share[a]!) * CREEP;
      if (a >= 0 && !failed) creep += (ceiling - creep) * (1 - Math.exp(-dt / PHASES[a]!.tau));
      if (creep < r) creep = r;
      goal = creep > ceiling ? ceiling : creep;
      if (goal < r) goal = r;
    }
    let next = shown + (goal - shown) * (1 - Math.exp(-dt / (finished ? 0.12 : 0.3)));
    if (finished) next = Math.min(1, Math.max(next, shown + FINISH_RATE * dt));
    if (next > shown) shown = next;
    draw();
    if (finished && shown >= 1) {
      // 100 % is drawn and held a beat; reduced motion: no fade, the screen just goes.
      if (!outAt) {
        outAt = now;
        if (!calm) root.classList.add('boot-out');
      } else if (now - outAt > (calm ? 160 : 320)) return remove();
    }
    requestAnimationFrame(frame);
  };

  // Seconds-scale checks off the frame loop: the first-visit hint and a stall.
  const watch = setInterval(() => {
    const now = performance.now();
    if (document.hidden) lastNews = now;
    if (now - t0 > HINT_S * 1000) hint.hidden = false;
    if (!failed && !finished && !stalled && now - lastNews > STALL_S * 1000) {
      stalled = true;
      showHelp(
        'stall',
        line('boot.stall.title'),
        line(navigator.onLine ? 'boot.stall.body' : 'boot.reason.network'),
        '',
      );
    }
  }, 1000);

  const api: BootLoader & { handoff(): number } = {
    progress(phase, s) {
      set(indexOf(phase), s);
    },
    done() {
      // After a failure the card stays: the game behind it is not coming.
      if (gone || finished || failed) return;
      finished = true;
      for (let i = 0; i < share.length; i++) share[i] = 1;
      // A return visit: the title is drawn behind and the card has barely begun to fade in, so it goes at once.
      if (performance.now() - t0 < SKIP_MS) return remove();
      help.hidden = true;
      // A hidden tab runs no frames: the loader still goes.
      setTimeout(remove, 2000);
    },
    fail(reason, detail = '') {
      if (gone) return false;
      failed = true;
      const why = reason ?? reasonOf(detail);
      root.classList.add('boot-failed');
      // On an iPhone or iPad there is no graphics driver to update: the graphics come with iOS (an iPad asks for the
      // desktop site, so a Mac name with touch is one too).
      const ios =
        /iPhone|iPad|iPod/.test(navigator.userAgent) ||
        (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);
      const body = why === 'gpu' && ios ? 'boot.reason.gpuIos' : `boot.reason.${why}`;
      showHelp(why, line('boot.fail.title'), line(body), detail);
      reload.focus();
      return true;
    },
    get up() {
      return !gone;
    },
    // Rotated mode's frame takes over from its host's loader, from where the host's bar was.
    hint(key) {
      if (gone) return;
      const text = line(`boot.${key}`);
      if (!text) return;
      hint.textContent = text;
      hint.hidden = false;
    },
    handoff() {
      const at = shown;
      remove();
      return at;
    },
  };
  (window as { __boot?: BootLoader }).__boot = api;

  // Inside rotated mode's frame: the host's loader goes and this one goes on from its bar.
  if (window.name === 'mmo-rotated' && window.parent !== window) {
    try {
      const host = (window.parent as { __boot?: { handoff?: () => number } }).__boot;
      if (host?.handoff) shown = creep = host.handoff();
    } catch {
      // Not the same origin: nothing to take over.
    }
  }

  // A boot file that fails to load (the script or a stylesheet: offline, a broken deploy).
  window.addEventListener(
    'error',
    (e) => {
      const el = e.target as HTMLScriptElement | HTMLLinkElement | null;
      if (!el || el === (window as unknown) || !('tagName' in el)) return;
      if (el.tagName === 'SCRIPT' || (el.tagName === 'LINK' && /stylesheet|preload/.test(el.getAttribute('rel') ?? '')))
        api.fail('network', ('src' in el && el.src) || ('href' in el && el.href) || '');
    },
    true,
  );

  draw();
  requestAnimationFrame(frame);
})();
