// The debug kit's page side (`docs/debug-kit.md`): `window.__debug` for headless runs and agents, and the F9 overlay.
// Loaded only through `if (import.meta.env.VITE_DEBUG_TOOLS === '1') await import(...)`, so a build without the flag
// has none of it. It reads the game; it never changes a rule: moves, targets and casts go out as the same zone actions
// a click sends, and the server's `/debug/*` routes (not this file) do the cheating.
import type { Signal } from '@preact/signals';
import { TALLIES_ON, TALLY_SLOTS, ZONE_EVENT_WORDS, type NetFaultOp } from '@repo/engine';
import type { MeshFiguresInfo, PencilGraphics, PencilView, RenderProfile } from '@repo/renderer-three/pencil';

import { t } from '../../shared/i18n';
import { gameAudio, scapeName } from '../../shared/audio';
import { hud } from '../world/hud-store';
import { hitchLog, hitchesWanted, type HitchStats } from './hitch-log';
import type { Economy, Panel } from '../mmo/economy';
import type { Endgame } from '../mmo/endgame';
import type { Social } from '../mmo/social';
import type { DebugEntity, MmoZoneHandle } from '../mmo/mmo-zone';

/** What the boot shell lends the kit; getters, because the zone and the stores change at every transfer. */
/** One zone event for `zoneEvents`. */
/** A tally entry for `__debug.tally`: wire id, count, about to lapse, correction bits. */
export type DebugTally = [number, number, boolean, number?];

export interface DebugZoneEvent {
  kind: number;
  flags?: number;
  actor?: number;
  other?: number;
  x: number;
  z: number;
  a?: number;
  b?: number;
  value?: number;
}

export interface DebugContext {
  zone(): MmoZoneHandle | null;
  /** A zone's figures are being warmed before it starts (D3D11, issue 168): the hitch log calls it `zone-load`. */
  zoneWarming(): boolean;
  economy(): Economy | null;
  social(): Social | null;
  endgame(): Endgame | null;
  zoneKey(): string;
  zoneName(): string;
  /** Times the zone came back after a lost socket (mmo.md §9.5). */
  reconnects(): number;
  /** The link badge or modal (`up`, `trying` with the try, `lost`) and how often the tries gave up. */
  link(): { kind: string; tries?: number; gaveUp: number };
  /** Sets the reconnect's tries per round (0: the default), for the give-up path. */
  reconnectTries(n: number): number;
  /** Sets the Frame rate setting (30, 60, 0 for unlimited; anything else leaves it) and returns the cap in force. */
  frameRate(fps: number): number;
  /** Sets the Dark nights setting; true when the drawn night is held light (outdoors, setting off). */
  darkNights(on: boolean): boolean;
  character(): { id: string; name: string; class: string; realm: number } | null;
  view(): PencilView;
  menu: Signal<boolean>;
  map: Signal<boolean>;
  settings: Signal<boolean>;
}

type Predicate = ((s: Snapshot) => unknown) | string;
export type Snapshot = Record<string, unknown>;

/** One `gameAudio.play`: voices started, 0 dropped (a repeat too soon, out of earshot), -1 nothing could sound. */
export interface DebugSound {
  name: string;
  voices: number;
  /** `performance.now()` ms. */
  at: number;
}

export interface DebugAudio {
  /** `locked` before the first gesture, then the AudioContext's state. */
  status: string;
  hidden: boolean;
  mix: Record<string, unknown>;
  /** Which land's music plays (`title`, `meadow`, `town:meadow`, `dg`, ...). */
  scape: string;
  night: number;
  /** Per sound: times asked for, and times it started at least one voice. */
  counts: Record<string, number>;
  heard: Record<string, number>;
  /** The last 80 triggers, oldest first. */
  events: DebugSound[];
  /** The loudest sample of the mix since the last call with `reset` (music and effects together), 0..1 or more. */
  peak: number;
}

/** Triggers kept for `__debug.audio()`. */
const SOUNDS_KEPT = 80;

const ECONOMY_PANELS: readonly Panel[] = [
  'bag',
  'character',
  'sage',
  'skills',
  'journal',
  'shop',
  'market',
  'tier',
  'rift',
  'ladder',
  'book',
];
const SOCIAL_PANELS = ['social', 'house', 'pk'] as const;
const SHELL_PANELS = ['menu', 'map', 'settings'] as const;

export interface DebugApi {
  /** What the zone shows now: where the hero stands, who is in view, tick, net state. */
  probe(): Snapshot;
  /** The HUD, the panels and the stores in one object. */
  snapshot(): Snapshot;
  /**
   * Writes six numbers into `out`, for a script that reads every frame (it allocates nothing, `probe()` does): the drawn
   * hero's x and z, the camera's x and z (what it looks at), the prediction's corrections and the tick.
   */
  pose(out: Float64Array): boolean;
  /** Walks to a point (the click-to-move action). */
  moveTo(x: number, z: number): boolean;
  /** Where a world point (`y`, default 1, above the ground) is on the page in client pixels, -1 off screen: a flow taps there. */
  screenAt(x: number, z: number, y?: number): { sx: number; sy: number };
  /** Targets an entity by wire slot, or by (part of) its name; `nearest` takes the closest monster. As a click does it
   * walks up and attacks, unless `pursue` is false. */
  target(who: number | string, pursue?: boolean): DebugEntity | null;
  /** Presses a hotbar slot (0..7), or the slot whose title contains the text. */
  cast(skill: number | string): boolean;
  /** Clicks an NPC by wire slot or by (part of) its name. */
  talk(npc: number | string): DebugEntity | null;
  /** Clicks the `index`-th (or text-matching) choice of the open dialogue, if the page has one. */
  choose(option: number | string): boolean;
  /** Opens a panel by name; `false` closes them all. */
  openPanel(name: string | false): boolean;
  /** Resolves with the snapshot once `predicate` (a function of it, or an expression using `s`) is truthy. */
  waitFor(predicate: Predicate, timeoutMs?: number): Promise<Snapshot>;
  /** The canvas and HUD as a PNG data URL of the page area (the game canvas, then the HUD drawn over it by the page). */
  screenshot(): string;
  /** Shows or hides the F9 overlay. */
  overlay(on?: boolean): boolean;
  /** A raw zone action on the wire (`{kind:'market', ...}`): what a panel button sends. */
  send(action: unknown): boolean;
  /** The page's own stores (`economy.list(bag)`, `economy.buy(listing)`, `social`, `endgame`), for flows. */
  stores(): { economy: Economy | null; social: Social | null; endgame: Endgame | null };
  /**
   * Measures the renderer for `ms` (default 4000): GPU ms per pass, CPU ms of a frame's render, frame time, the
   * render scale, figures and particles drawn (docs/performance.md, `pnpm e2e render-perf`). `mode` 'fence' (the
   * default) fences each pass (a one-pixel read); 'query' uses GPU timer queries (wrong on ANGLE Metal); 'cpu' times
   * no pass and so leaves the frame rate alone.
   */
  gfx(ms?: number, mode?: 'fence' | 'query' | 'cpu'): Promise<RenderProfile>;
  /**
   * Holds the render scale (adapt() stops), and the world quality and output pixel ratio when given; 0 lets adapt()
   * run again (or restores the Graphics preset).
   */
  pinScale(scale: number, quality?: 'high' | 'medium' | 'low', dpr?: number): number;
  /**
   * Graphics 'auto' with or without its GPU timer query (off: as on ANGLE Metal, it settles by timing a frame between
   * two fences, issue 170), then a zone's settle. Returns whether the timer is on.
   */
  gpuTimer(on: boolean): boolean;
  /**
   * Turns held frames on or off (docs/performance.md "Held frames": a still camera redraws only what changed), for
   * A/B measurements and shots. Returns the setting.
   */
  heldFrames(on: boolean): boolean;
  /**
   * Checks held frames against whole ones: every seventh frame (once the bands have gone round) that is drawn held is
   * drawn again whole, and the two canvases are compared. Resolves with the frames compared (`frames`, up to `n`, in
   * at most 20 n frames), the mean difference of a channel (0 to 255), the share of pixels more than 8 apart and the
   * largest difference.
   */
  heldCheck(n?: number): Promise<{ frames: number; tried: number; mean: number; over8: number; max: number }>;
  /** Switches the Graphics setting (Settings, docs/performance.md) without saving it. */
  graphics(mode: PencilGraphics): PencilGraphics;
  /**
   * The figures' production switch (`?meshfigs=1`, mesh-figures.ts): whether it is on, and each archetype it took and
   * where that is (`queued`, `loading`, `linking`, `late`, `on`, `failed`, `none`); null when the view has no switch.
   */
  meshFiguresInfo(): MeshFiguresInfo | null;
  /** What of the world the last frame drew: ground patches, props (instances, draws, triangles), shadow map builds so far. */
  world(): PencilView['groundStats'] & PencilView['propStats'];
  /**
   * Draws `n` client-only figures (avatars and tamer pets) walking around the hero; `geared` dresses the avatars
   * in the hero's worn gear. 0 removes them.
   */
  crowd(n: number, geared?: boolean): number;
  /**
   * Plays zone events as if the server had sent them: the pictures of what a lone hero cannot have round it (an enemy's
   * fire line, sixty of them). `kind` is a `ZoneEventKind`, `actor` and `other` wire ids.
   */
  zoneEvents(list: DebugZoneEvent[]): number;
  /**
   * Draws a tally (mmo.md §15.14) in place of the server's until null: `[wire id, count, fading, kinds]` each, `kinds`
   * the three correction bits (cut 1, red 2, ring 4).
   */
  tally(mine: DebugTally[] | null, onMe?: DebugTally[]): void;
  /** Draws the world at `hour` of the day (0 to 24) for pictures (`pnpm e2e site-shots`); a negative hour unpins. */
  pinHour(hour: number): number;
  /** Sets the camera's pitch (0.2 to 1.35 rad, low is level), distance (7 to 42) and turn (yaw), for pictures. */
  camera(pitch: number, distance: number, yaw?: number): number;
  /** Hides (false) or shows the minimap, to measure what it costs. */
  minimap(on: boolean): boolean;
  /** Turns the figures' sprite cache off (every figure marched each frame) or on, to compare the look and cost. */
  sprites(on: boolean): boolean;
  /**
   * Issue 338 P1/P2: draws the figures of these archetypes as baked part meshes (only the humanoid has them, in every
   * look; every other figure stays raymarched); null goes back to raymarching all. Resolves to the archetypes drawn as
   * meshes.
   */
  meshFigures(archetypes: string[] | null): Promise<string[]>;
  /** What the sound engine did (docs/audio.md); `reset` clears the log, counts and peak after reading them. */
  audio(reset?: boolean): DebugAudio;
  /**
   * A network fault for `ms` (docs/debug-kit.md): `stall` holds the zone socket open but silent both ways (a wifi
   * dip, a sleeping tab), `drop` closes it at once (a wifi switch), `offline` drops it, fails every new socket and
   * every `fetch` with a network error, and fires `offline` then `online` on the window (a long outage), `refuse`
   * drops it and fails every new socket while `fetch` still works (the API up, the game server not). `hold` is not a
   * fault: a hidden tab keeps its socket `ms` from now on (0: the default 15 min), so a flow reaches the hold's end.
   */
  net(op: NetFaultOp, ms: number): boolean;
  /**
   * The tab hidden (`true`) or shown again: `document.visibilityState` reads it and `visibilitychange` fires, as when
   * the player switches tabs. The engine pauses its tick loop and keeps the socket with keepalives; Chrome's own timer
   * throttling is not faked.
   */
  hide(on: boolean): boolean;
  /** The reconnect's tries per round from now on (0: the default 24), so a flow reaches the give-up modal fast. */
  reconnectTries(n: number): number;
  /**
   * The Frame rate setting: 30, 60 or 0 (unlimited) sets it, any other number only reads. Returns the cap the page
   * draws at now (30 on the quiet screens, docs/decisions.md).
   */
  frameRate(fps: number): number;
  /** The Dark nights setting (issue 106). True when the night is drawn light: outdoors with the setting off. */
  darkNights(on: boolean): boolean;
  /**
   * The hitch log (hitch-log.ts, issue 168): frames over 50 ms and over 100 ms, the worst, each hitch with its causes,
   * and every program's first draw. `true` starts it (and its console lines) when `?hitches` did not; `'reset'` reads and
   * clears the counts and the log.
   */
  hitches(arg?: boolean | 'reset'): HitchStats;
}

declare global {
  interface Window {
    __debug?: DebugApi;
  }
}

let offlineUntil = 0;
/** Fails every `fetch` with the browser's network error until `ms` from now, and tells the page (`offline`, `online`). */
function goOffline(ms: number): void {
  const realFetch = window.fetch.bind(window);
  if (offlineUntil === 0) {
    window.fetch = (input, init) =>
      performance.now() < offlineUntil
        ? Promise.reject(new TypeError('Failed to fetch (debug kit: offline)'))
        : realFetch(input, init);
  }
  offlineUntil = Math.max(offlineUntil, performance.now() + ms);
  window.dispatchEvent(new Event('offline'));
  window.setTimeout(() => window.dispatchEvent(new Event('online')), ms);
}

const dist2 = (a: { x: number; z: number }, b: { x: number; z: number }): number => (a.x - b.x) ** 2 + (a.z - b.z) ** 2;

/** Records every trigger and meters the mix. */
function listenToAudio(): (reset?: boolean) => DebugAudio {
  let events: DebugSound[] = [];
  let counts: Record<string, number> = {};
  let heard: Record<string, number> = {};
  let peak = 0;
  let meter: AnalyserNode | null = null;
  const count = (key: string, voices: number): void => {
    counts[key] = (counts[key] ?? 0) + 1;
    if (voices > 0) heard[key] = (heard[key] ?? 0) + 1;
  };
  gameAudio.tap = (name, voices, skill) => {
    count(name, voices);
    // Each skill beside the shared `skill`, so a flow can tell them apart.
    if (skill) count(`skill:${skill}`, voices);
    events.push({ name, voices, at: Math.round(performance.now()) });
    if (events.length > SOUNDS_KEPT) events.shift();
  };
  const samples = new Float32Array(2048);
  window.setInterval(() => {
    const out = gameAudio.output();
    if (!out) return;
    // The engine may have replaced its context (a repair on iOS).
    if (meter?.context !== out.context) {
      meter = out.context.createAnalyser();
      meter.fftSize = samples.length;
      out.connect(meter);
    }
    meter.getFloatTimeDomainData(samples);
    for (let i = 0; i < samples.length; i++) peak = Math.max(peak, Math.abs(samples[i] as number));
  }, 40);
  return (reset = false) => {
    const out: DebugAudio = {
      status: gameAudio.status(),
      hidden: document.hidden,
      mix: { ...gameAudio.mix },
      scape: scapeName(gameAudio.state.scape),
      night: gameAudio.state.env.night,
      counts: { ...counts },
      heard: { ...heard },
      events: [...events],
      peak,
    };
    if (reset) {
      events = [];
      counts = {};
      heard = {};
      peak = 0;
    }
    return out;
  };
}

export function installDebugKit(ctx: DebugContext): DebugApi {
  const audio = listenToAudio();
  const hitches = hitchLog(ctx.view, () => (ctx.zoneWarming() ? 'zone-load' : hud.screen.peek()), ctx.zoneKey);
  if (hitchesWanted()) hitches.start();
  const hooks = () => ctx.zone()?.debug ?? null;

  const find = (who: number | string, kinds?: readonly string[]): DebugEntity | null => {
    const h = hooks();
    if (!h) return null;
    const list = h.entities().filter((e) => !kinds || kinds.includes(e.kind));
    if (typeof who === 'number') return list.find((e) => e.slot === who) ?? null;
    const me = h.where();
    const text = who.toLowerCase();
    const pool =
      text === 'nearest'
        ? list
        : list.filter((e) => e.name.toLowerCase().includes(text) || e.key.toLowerCase() === text);
    pool.sort((a, b) => dist2(a, me) - dist2(b, me));
    return pool[0] ?? null;
  };

  const panels = (): Record<string, boolean> => {
    const out: Record<string, boolean> = {};
    const eco = ctx.economy();
    for (const p of ECONOMY_PANELS) out[p] = eco?.panel.value === p;
    const soc = ctx.social();
    for (const p of SOCIAL_PANELS) out[p] = soc?.panel.value === p;
    for (const p of SHELL_PANELS) out[p] = ctx[p].value;
    return out;
  };

  const snapshot = (): Snapshot => {
    const eco = ctx.economy();
    const soc = ctx.social();
    const end = ctx.endgame();
    const open = Object.entries(panels())
      .filter(([, on]) => on)
      .map(([name]) => name);
    return {
      screen: hud.screen.value,
      character: ctx.character(),
      zone: { key: ctx.zoneKey(), name: ctx.zoneName() },
      hud: {
        name: hud.name.value,
        level: hud.level.value,
        gold: hud.gold.value,
        hp: hud.hp.value,
        maxHp: hud.maxHp.value,
        mana: hud.mana.value,
        maxMana: hud.maxMana.value,
        xp: hud.xp.value,
        low: hud.low.value,
        target: hud.targetName.value
          ? { name: hud.targetName.value, level: hud.targetLevel.value, hp: hud.targetHp.value }
          : null,
        place: hud.place.value,
        clock: hud.clock.value,
        toast: hud.toast.value ? { title: hud.toast.value.title, sub: hud.toast.value.sub } : null,
        slots: hud.slots.value.map((s, i) => ({
          key: s.key,
          title: s.title,
          locked: s.locked,
          cool: hud.cool[i]?.value ?? 0,
          count: hud.count[i]?.value ?? -1,
        })),
      },
      panels: open,
      economy: eco && {
        gold: eco.gold.value,
        worldTier: eco.worldTier.value,
        bag: eco.bag.value.filter(Boolean).length,
        worn: eco.worn.value.filter(Boolean).length,
        listings: eco.listings.value.length,
        mail: eco.mailCount.value,
        npc: eco.npc.value,
        role: eco.role.value,
        busy: eco.busy.value,
      },
      social: soc && {
        party: soc.partyRows.value.length,
        unread: soc.unread.value,
        chat: soc.chat.value
          .slice(-20)
          .map((c) => ({ channel: c.channel, name: c.name, text: c.text, at: c.at, notice: c.notice })),
        pk: {
          mode: soc.pk.mode.value,
          points: soc.pk.points.value,
          duelPhase: soc.pk.duelPhase.value,
          duelName: soc.pk.duelName.value,
        },
        duelOffer: soc.duelOffer.value !== null,
      },
      endgame: end && {
        tier: end.tier.value,
        tierOpen: end.tierOpen.value,
        keystone: end.keystone.value,
        riftLevel: end.riftLevel.value,
        riftPercent: end.riftPercent.value,
        riftSeconds: end.riftSeconds.value,
        bossWarning: end.bossWarning.value !== null,
      },
      probe: hooks()?.probe() ?? null,
      quests: hooks()?.quests() ?? null,
      audio: audio(),
    };
  };

  const waitFor = (predicate: Predicate, timeoutMs = 10_000): Promise<Snapshot> => {
    const test: (s: Snapshot) => unknown =
      typeof predicate === 'string'
        ? (new Function('s', `return (${predicate});`) as (s: Snapshot) => unknown)
        : predicate;
    return new Promise((resolve, reject) => {
      const t0 = performance.now();
      const poll = (): void => {
        let s: Snapshot | null = null;
        try {
          s = snapshot();
          if (test(s)) {
            resolve(s);
            return;
          }
        } catch {
          // Not ready yet: the stores may not exist for a moment (a zone transfer).
        }
        if (performance.now() - t0 > timeoutMs) {
          reject(new Error(`waitFor timed out after ${timeoutMs} ms: ${String(predicate)}`));
          return;
        }
        setTimeout(poll, 100);
      };
      poll();
    });
  };

  const api: DebugApi = {
    probe: () => {
      const p = hooks()?.probe();
      return p ? { ...p, reconnects: ctx.reconnects(), link: ctx.link() } : {};
    },
    snapshot,
    pose: (out) => {
      const h = hooks();
      h?.pose(out);
      return !!h;
    },
    moveTo: (x, z) => {
      const h = hooks();
      if (!h) return false;
      h.moveTo(x, z);
      return true;
    },
    target: (who, pursue = true) => {
      const e = find(who, who === 'nearest' ? ['monster'] : undefined);
      if (!e || !hooks()?.target(e.slot, pursue)) return null;
      return e;
    },
    cast: (skill) => {
      const z = ctx.zone();
      if (!z) return false;
      let i = typeof skill === 'number' ? skill : -1;
      if (typeof skill === 'string') {
        const text = skill.toLowerCase();
        i = hud.slots.value.findIndex((s) => s.title.toLowerCase().includes(text));
      }
      if (i < 0 || i > 7) return false;
      z.useSlot(i);
      return true;
    },
    talk: (npc) => {
      const e = find(npc, ['npc']);
      if (!e) return null;
      hooks()?.touch(e.slot);
      return e;
    },
    choose: (option) => {
      const nodes = Array.from(document.querySelectorAll<HTMLElement>('[data-dialogue-choice], .dialogue-choice'));
      const hit =
        typeof option === 'number'
          ? nodes[option]
          : nodes.find((n) => (n.textContent ?? '').toLowerCase().includes(option.toLowerCase()));
      if (!hit) return false;
      hit.click();
      return true;
    },
    openPanel: (name) => {
      const eco = ctx.economy();
      const soc = ctx.social();
      ctx.menu.value = false;
      ctx.map.value = false;
      ctx.settings.value = false;
      if (name === false) {
        eco?.close();
        if (soc) soc.panel.value = '';
        return true;
      }
      if ((ECONOMY_PANELS as readonly string[]).includes(name)) {
        if (!eco) return false;
        if (soc) soc.panel.value = '';
        if (eco.panel.value !== name) eco.toggle(name as Panel);
        return true;
      }
      if ((SOCIAL_PANELS as readonly string[]).includes(name)) {
        if (!soc) return false;
        eco?.close();
        // The house panel loads on open, as its button does.
        if (name === 'house') void soc.openHouse();
        else soc.panel.value = name as (typeof SOCIAL_PANELS)[number];
        return true;
      }
      if ((SHELL_PANELS as readonly string[]).includes(name)) {
        eco?.close();
        ctx[name as (typeof SHELL_PANELS)[number]].value = true;
        return true;
      }
      return false;
    },
    waitFor,
    screenshot: () => {
      const canvas = document.getElementById('view') as HTMLCanvasElement | null;
      return canvas?.toDataURL('image/png') ?? '';
    },
    overlay: (on) => setOverlay(ctx, on),
    send: (action) => {
      const h = hooks();
      if (!h) return false;
      h.send(action as Parameters<typeof h.send>[0]);
      return true;
    },
    stores: () => ({ economy: ctx.economy(), social: ctx.social(), endgame: ctx.endgame() }),
    gfx: async (ms = 4000, mode = 'fence') => {
      const view = ctx.view();
      view.profile(true, mode);
      await new Promise((r) => setTimeout(r, ms));
      const out = view.readProfile();
      view.profile(false);
      return out;
    },
    gpuTimer: (on) => {
      const r = ctx.view().renderer as unknown as {
        gpuTimer: unknown;
        kitTimer?: unknown;
        settle(open: boolean): void;
      };
      if (r.kitTimer === undefined) r.kitTimer = r.gpuTimer;
      r.gpuTimer = on ? r.kitTimer : null;
      r.settle(true);
      return !!r.gpuTimer;
    },
    pinScale: (scale, quality, dpr) => {
      ctx.view().renderer.pinScale(scale, quality, dpr);
      return ctx.view().renderer.scale;
    },
    heldFrames: (on) => {
      const h = ctx.view().renderer.held;
      h.on = on;
      h.drop();
      return h.on;
    },
    heldCheck: (n = 30) => {
      const r = ctx.view().renderer;
      const gl = r.gl;
      const rr = r as unknown as { render: (f: unknown) => void };
      const orig = rr.render;
      const w = gl.drawingBufferWidth;
      const h = gl.drawingBufferHeight;
      const a = new Uint8Array(w * h * 4);
      const b = new Uint8Array(w * h * 4);
      let frames = 0;
      let tried = 0;
      let since = 0;
      let sum = 0;
      let over = 0;
      let max = 0;
      return new Promise((done) => {
        const finish = () => {
          rr.render = orig;
          const px = Math.max(1, frames * w * h);
          done({ frames, tried, mean: sum / (px * 3), over8: over / px, max });
        };
        rr.render = (f) => {
          orig.call(r, f);
          tried++;
          since = r.held.last ? since + 1 : 0;
          if (since >= 7 && gl.drawingBufferWidth === w && gl.drawingBufferHeight === h) {
            since = 0;
            gl.bindFramebuffer(gl.FRAMEBUFFER, null);
            gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, a);
            r.held.on = false;
            orig.call(r, f);
            r.held.on = true;
            // The two draws and reads make this frame slow: adapt() (in Auto) leaves it out, as it does a held frame.
            r.held.last = true;
            gl.bindFramebuffer(gl.FRAMEBUFFER, null);
            gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, b);
            for (let i = 0; i < a.length; i += 4) {
              const dr = Math.abs(a[i]! - b[i]!);
              const dg = Math.abs(a[i + 1]! - b[i + 1]!);
              const db = Math.abs(a[i + 2]! - b[i + 2]!);
              const d = Math.max(dr, dg, db);
              sum += dr + dg + db;
              if (d > 8) over++;
              if (d > max) max = d;
            }
            frames++;
          }
          if (frames >= n || tried >= n * 20) finish();
        };
      });
    },
    graphics: (mode) => {
      ctx.view().setGraphics(mode);
      return ctx.view().graphics;
    },
    meshFiguresInfo: () => ctx.view().meshFiguresInfo,
    world: () => ({ ...ctx.view().groundStats, ...ctx.view().propStats }),
    screenAt: (x, z, y = 1) => hooks()?.screenAt(x, z, y) ?? { sx: -1, sy: -1 },
    crowd: (n, geared = false) => {
      const h = hooks();
      if (!h) return 0;
      const me = h.where();
      return h.crowd(n, me.x, me.z, geared);
    },
    zoneEvents: (list) => {
      const words = new Uint32Array(list.length * ZONE_EVENT_WORDS);
      const f32 = new Float32Array(words.buffer);
      list.forEach((e, i) => {
        const at = i * ZONE_EVENT_WORDS;
        words[at] = e.kind | ((e.flags ?? 0) << 8);
        words[at + 1] = ((e.actor ?? 0xffff) | ((e.other ?? 0xffff) << 16)) >>> 0;
        f32[at + 2] = e.x;
        f32[at + 3] = e.z;
        f32[at + 4] = e.a ?? 0;
        f32[at + 5] = e.b ?? 0;
        words[at + 6] = (e.value ?? 0) >>> 0;
      });
      hooks()?.events(words, list.length);
      return list.length;
    },
    tally: (mine, onMe = []) => {
      if (!mine) {
        hooks()?.tally(null);
        return;
      }
      const words = new Uint32Array(1 + TALLY_SLOTS + TALLIES_ON);
      const word = ([id, count, fading, kinds = 0]: DebugTally): number =>
        (id | (count << 16) | (kinds << 24) | (fading ? 1 << 31 : 0)) >>> 0;
      words[0] = mine.length | (onMe.length << 8);
      mine.forEach((e, i) => (words[1 + i] = word(e)));
      onMe.forEach((e, i) => (words[1 + TALLY_SLOTS + i] = word(e)));
      hooks()?.tally(words);
    },
    pinHour: (hour) => {
      hooks()?.pinHour(hour);
      return hour;
    },
    camera: (pitch, distance, yaw) => {
      const goal = ctx.view().camera.goal;
      goal.pitch = Math.min(Math.max(pitch, 0.2), 1.35);
      goal.distance = Math.min(Math.max(distance, 7), 42);
      if (yaw !== undefined) goal.yaw = yaw;
      return goal.pitch;
    },
    minimap: (on) => {
      if (on) ctx.zone()?.layout();
      else ctx.view().setMapRect(0, 0, 0, 1);
      return on;
    },
    sprites: (on) => (ctx.view().sprites.enabled = on),
    meshFigures: async (archetypes) => {
      const { useMeshFigures } = await import('./mesh-figures');
      return useMeshFigures(ctx.view(), archetypes);
    },
    audio,
    net: (op, ms) => {
      const h = hooks();
      if (!h) return false;
      if (op === 'offline') goOffline(ms);
      h.netFault(op, ms);
      return true;
    },
    reconnectTries: (n) => ctx.reconnectTries(n),
    frameRate: (fps) => ctx.frameRate(fps),
    darkNights: (on) => ctx.darkNights(on),
    hitches: (arg) => {
      if (arg === true) hitches.start();
      return hitches.stats(arg === 'reset');
    },
    hide: (on) => {
      Object.defineProperty(document, 'visibilityState', {
        configurable: true,
        get: () => (on ? 'hidden' : 'visible'),
      });
      Object.defineProperty(document, 'hidden', { configurable: true, get: () => on });
      document.dispatchEvent(new Event('visibilitychange'));
      return on;
    },
  };
  window.__debug = api;
  window.addEventListener('keydown', onF9);
  return api;

  function onF9(e: KeyboardEvent): void {
    if (e.key !== 'F9') return;
    e.preventDefault();
    setOverlay(ctx, undefined);
  }
}

// ---- The F9 overlay -----------------------------------------------------------------------------------------------

let box: HTMLElement | null = null;
let timer = 0;
let frames = 0;
let fps = 0;
let rafId = 0;

function setOverlay(ctx: DebugContext, on?: boolean): boolean {
  const show = on ?? box === null;
  if (!show) {
    box?.remove();
    box = null;
    window.clearInterval(timer);
    cancelAnimationFrame(rafId);
    return false;
  }
  if (box) return true;
  const el = document.createElement('pre');
  el.id = 'debug-overlay';
  el.setAttribute('aria-hidden', 'true');
  el.style.cssText =
    'position:fixed;left:8px;top:8px;z-index:9999;margin:0;padding:6px 8px;max-width:46ch;max-height:60vh;' +
    'overflow:hidden;font:12px/1.35 ui-monospace,Menlo,monospace;color:#d6ffd6;background:rgba(0,0,0,.72);' +
    'pointer-events:none;white-space:pre-wrap;border-radius:4px';
  document.body.appendChild(el);
  box = el;
  const label = {
    title: t('dbg.overlay.title'),
    fps: t('dbg.overlay.fps'),
    tick: t('dbg.overlay.tick'),
    zone: t('dbg.overlay.zone'),
    pos: t('dbg.overlay.pos'),
    entities: t('dbg.overlay.entities'),
    target: t('dbg.overlay.target'),
    net: t('dbg.overlay.net'),
    hint: t('dbg.overlay.hint'),
    interp: t('dbg.overlay.interp'),
    jitter: t('dbg.overlay.jitter'),
    late: t('dbg.overlay.late'),
  };
  let last = performance.now();
  const count = (): void => {
    frames += 1;
    rafId = requestAnimationFrame(count);
  };
  rafId = requestAnimationFrame(count);
  const draw = (): void => {
    const now = performance.now();
    fps = Math.round((frames * 1000) / Math.max(1, now - last));
    frames = 0;
    last = now;
    const h = ctx.zone()?.debug;
    const p = h?.probe() as
      | {
          x?: number;
          z?: number;
          netState?: string;
          ownId?: number;
          interpMs?: number;
          snapJitterMs?: number;
          lateSamples?: number;
          heldSamples?: number;
        }
      | undefined;
    const lines = [
      `${label.title} · ${label.hint}`,
      `${label.fps} ${fps}  ${label.tick} ${h?.tick() ?? '-'}  ${label.net} ${p?.netState ?? '-'}`,
      `${label.zone} ${ctx.zoneKey() || '-'}  (${ctx.zoneName()})`,
      `${label.pos} ${p?.x?.toFixed(1) ?? '-'}, ${p?.z?.toFixed(1) ?? '-'}  id ${p?.ownId ?? '-'}`,
      `${label.target} ${h?.targetSlot() ?? -1}`,
      `${label.interp} ${p?.interpMs?.toFixed(0) ?? '-'} ms  ${label.jitter} ${p?.snapJitterMs?.toFixed(0) ?? '-'} ms  ${label.late} ${p?.lateSamples ?? '-'}/${p?.heldSamples ?? '-'}`,
    ];
    const ents = h?.entities() ?? [];
    lines.push(`${label.entities} ${ents.length}`);
    for (const e of ents.slice(0, 24)) {
      lines.push(`#${e.slot} ${e.kind} ${e.name} ${e.x.toFixed(1)},${e.z.toFixed(1)}`);
    }
    el.textContent = lines.join('\n');
  };
  draw();
  timer = window.setInterval(draw, 250);
  return true;
}
