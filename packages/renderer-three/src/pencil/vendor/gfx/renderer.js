// Vendored from procedural-rpg src/gfx/renderer.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
import { RENDER } from '../config.js';
import { clamp } from '../core/math.js';

/** brushwild-online: gl.DEPTH_ATTACHMENT, as invalidateFramebuffer takes it. */
const DEPTH_ONLY = [0x8d00];
const PAPER_TURN = 0.3;
/** brushwild-online (issue 170): a 60 Hz frame (ms), what Graphics auto's GPU budget is a share of. */
const FRAME_MS = 16.7;
/**
 * brushwild-online: the world target's attachments (sheet, gbuf, mark, lay; the reference had lay first, sheet last) and the
 * ink's, with the pencil of every Graphics setting but Low (low-pencil.js has that one's).
 */
const SCENE = [{ filter: 'nearest', precise: true }, { filter: 'nearest', precise: true }, {}, {}];
const EDGE = [{}];
/** How long 'auto' may move the scale after a settle point (ms of frames), and how many still decisions end it early. */
const SETTLE_MS = 8000;
const SETTLE_STILL = 4;
/** While it settles without a GPU timer, one whole frame in this many is timed with a fence (probeFrame). */
const PROBE_EVERY = 20;
const copy = (c) => ({ right: [...c.right], up: [...c.up], fwd: [...c.fwd] });
const dot = (u, v) => u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
const turn = (u, v) => Math.acos(Math.min(1, Math.max(-1, dot(u, v))));

/**
 * brushwild-online: the Graphics setting (Settings, docs/performance.md "Pencil renderer"). `scale` is the internal
 * scale of the world pass (CSS pixels times it), `dpr` the pixel ratio of the canvas and of the entity target (capped by
 * the screen's), `quality` the size of the sun's shadow map, `fx` the share of particles drawn. 'auto' starts at
 * RENDER.SCALE_START (SCALE_START_IGPU on an integrated GPU) and lets adapt() move the scale while it settles; the
 * pixel ratio and fx density follow it at the settle points only (settle(), autoLevels; issue 170).
 */
export const GRAPHICS = {
  high: { scale: 1, dpr: 2, quality: 'high', fx: 1 },
  medium: { scale: 0.75, dpr: 1.5, quality: 'medium', fx: 0.7 },
  low: { scale: 0.55, dpr: 1, quality: 'low', fx: 0.45 },
};
import { LEAF_PALETTE } from '../world/biomes.js';
import { createContext, Target } from './gl.js';
import './glsl/common.js';
import { WorldTextures } from './world-textures.js';
import { EntityPass, ARCHETYPES } from './passes/entities.js';
import { FxPass } from './passes/fx.js';
import { PostChain } from './passes/post.js';
import { Minimap } from './passes/minimap.js';
import { PassTimer } from '../../pass-timer.js';
import { HeldFrame } from '../../held-frame.js';
import { LOW_EDGE, LOW_SCENE, noiseTexture } from '../../low-pencil.js';
import { MeshPropsPass } from '../../mesh-props/pass';
import { MeshWorld } from '../../terrain-mesh/pass';
import './archetypes/humanoid.js';
import './archetypes/critters.js';
import './archetypes/missiles.js';

export class Renderer {
  constructor(canvas, world, opts = {}) {
    this.canvas = canvas;
    const { gl } = createContext(canvas);
    this.gl = gl;
    // brushwild-online: which pencil strokes the programs of this context are made with (gl.js Program, ../../strokes.js).
    gl.formStrokes = !opts.classicStrokes;
    this.worldTex = new WorldTextures(gl, world);
    this.minimap = new Minimap(this.worldTex);
    // brushwild-online: the world is meshes (issue 338), where the reference raymarched it in one pass: the ground with the
    // sun's shadow map, the sky and the sea (pencil/terrain-mesh), and the props (pencil/mesh-props).
    this.props = new MeshPropsPass(gl);
    this.terrain = new MeshWorld(gl, this.props);
    // brushwild-online: the world is drawn with the low pencil (low-pencil.js), at the Graphics setting Low; `drawable`:
    // the form in use is linked (worldReady). `onlyLow` keeps it at Low for the rest of the visit, whatever the setting
    // says (dropToLow, which calls onDrop); `broken` is the error after which it cannot draw that either.
    this.low = false;
    this.drawable = false;
    this.onlyLow = false;
    this.onDrop = null;
    this.broken = null;
    // The low pencil's noise, which the figures' strokes read in every quality (../../strokes.js).
    this.noise = noiseTexture(gl);
    this.quality = 'high';
    this.graphics = 'auto';
    /** The canvas and entity pixel ratio cap and the fx density, set by setGraphics() and autoLevels(). */
    this.dprCap = RENDER.ENTITY_DPR_MAX;
    this.fxDensity = 1;
    // brushwild-online: true once every program made so far is linked (ready()); a lost context (onLost) stops drawing.
    this.allReady = false;
    this.lost = false;
    this.onLost = null;
    canvas.addEventListener('webglcontextlost', (e) => {
      // Lets the browser restore a context (the page then reloads, renderer.js does not rebuild its GL objects).
      e.preventDefault();
      this.lost = true;
      this.onLost?.();
    });
    this.entityPass = new EntityPass(gl);
    this.fxPass = new FxPass(gl);
    this.post = new PostChain(gl);
    this.targets = {
      scene: new Target(gl, SCENE, true),
      edge: new Target(gl, EDGE),
      ent: new Target(gl, [{}, { filter: 'nearest' }], true),
      // brushwild-online: the world's colour at the canvas' size, kept for held frames (held-frame.js).
      paper: new Target(gl, [{ byte: true, filter: 'nearest' }]),
    };
    this.held = new HeldFrame();
    this.vao = gl.createVertexArray();
    this.leafPal = new Float32Array(LEAF_PALETTE.flat());
    this.pencil = new Float32Array(4);
    this.paperAnchor = new Float32Array(3);
    // brushwild-online: the uniforms of applyFrame, packed once a frame (packFrame) into one array and set through views
    // of it made here. A number passed to Program.set is boxed by V8, and a plain array of numbers given to uniform*fv
    // is read element by element (a heap number each), for every program each frame.
    const U = (this.packed = new Float32Array(64));
    let at = 0;
    const view = (n) => U.subarray(at, (at += n));
    this.u = {
      time: view(1), night: view(1), gold: view(1), cloud: view(1), paperMix: view(1),
      camPos: view(3), camRight: view(3), camUp: view(3), camFwd: view(3), tan: view(2), focus: view(3), reveal: view(4),
      keyDir: view(3), sunDir: view(3), moonDir: view(3), wind: view(2), rockCol: view(3),
      paperRight: view(3), paperUp: view(3), paperFwd: view(3), paperRightB: view(3), paperUpB: view(3), paperFwdB: view(3),
    };
    this.paper = { a: null, b: null, mix: 0, fade: 0, still: 0, last: null };
    // brushwild-online: the paper of a frame drawn aside (renderAside), and whether one is being drawn.
    this.asidePaper = { a: { right: [0, 0, 0], up: [0, 0, 0], fwd: [0, 0, 0] }, b: null, mix: 0, fade: 0, still: 0, last: [0, 0, 0] };
    this.aside = false;
    // brushwild-online: a frame drawn aside with `bare` set (w 1) has the figures alone on this flat colour: no ground,
    // props, sky or paper (the bag's paper doll on its panel). `bareClear` is the scene's empty G-buffer: all sky.
    this.bare = new Float32Array(4);
    this.bareClear = new Float32Array([0, 0, 1e6, 0]);
    this.bareZero = new Float32Array(4);
    this.scale = RENDER.SCALE_START;
    // brushwild-online (issue 170): `settle` is the ms 'auto' may still move the scale (0: held), `still` its decisions
    // in a row without a change, `ceiling` a scale it stepped down from (no step back up to it until the next settle),
    // `want` what the next settle point does (-1 down, 1 up), `severe` held decisions in a row over the frame,
    // `probe` frames to the next fence probe and `probed` whether `gpu` came from one in this settle. `downGpu` and
    // `downFrom` are the GPU ms and scale of the last step down, `noGain` a scale whose step down did not pay (the
    // frame was the figures', not the world's): nothing goes below it until the next zone.
    this.perf = {
      ema: 16.7, gpu: 0, timer: 0, calm: 0, futile: 0, lastDown: 0, up: 0, drop: 0,
      settle: 0, still: 0, ceiling: 0, want: 0, severe: 0, probe: 0, probed: false,
      downGpu: 0, downFrom: 0, noGain: 0,
    };
    /** brushwild-online: true for the frame render() times with a fence (no GPU timer, while 'auto' settles). */
    this.probeNext = false;
    this.probePx = new Uint8Array(4);
    /** brushwild-online: the frame-rate cap's interval in ms (setFrameCap), 0 when every display refresh is drawn. */
    this.cadenceMs = 0;
    // brushwild-online: not on ANGLE's Metal back end (Chrome on a Mac), where a TIME_ELAPSED query spans whole command
    // buffers: it read about a frame's interval even on an idle GPU (docs/performance.md), so adapt() lowered the scale
    // to its floor in every scene and never raised it. adapt() then goes by the frame time, as without the extension.
    this.gpuTimer = /metal/i.test(rendererName(gl)) ? null : gl.getExtension('EXT_disjoint_timer_query_webgl2');
    // brushwild-online: per-pass GPU time (pass-timer.js) and a pinned scale, for the debug kit and docs/performance.md.
    this.passTimer = new PassTimer(gl);
    this.pinned = 0;
    this.query = null;
    this.timing = false;
    /** `dpr` is the canvas' pixel ratio (the screen's, capped by the Graphics setting); `screenDpr` the screen's. */
    this.size = { cssW: 1, cssH: 1, dpr: 1, screenDpr: 1, width: 1, height: 1 };
    // brushwild-online: where 'auto' starts and how high it climbs; a phone or tablet starts and stays lower
    // (`compact`, issue 122), an integrated GPU too (issue 170: the 780M and the Macs ran at the edge), and on battery
    // lower still (setBattery).
    this.integrated = integratedGpu(rendererName(gl));
    this.autoStart = opts.compact ? RENDER.SCALE_LITE : this.integrated ? RENDER.SCALE_START_IGPU : RENDER.SCALE_START;
    this.autoTop = opts.compact ? RENDER.SCALE_START : this.integrated ? RENDER.SCALE_MAX_IGPU : RENDER.SCALE_MAX;
    this.autoMax = this.autoTop;
    this.budget = RENDER.GPU_BUDGET * FRAME_MS;
    this.onBattery = false;
    this.setGraphics(opts.graphics ?? (opts.lite ? 'low' : 'auto'));
    // brushwild-online: on ANGLE D3D11 (Chrome and Edge on Windows) a program's first draw into a target with more than
    // one output builds its pixel shader again for that layout, on the GPU process' main thread, which also paints the
    // page: the page and its fields freeze for 0.5–3 s each time (docs/performance.md, "Windows (geekom): sign-in before
    // the world").
    this.heavyFirstDraws = /direct3d|d3d1/i.test(rendererName(gl));
    // brushwild-online: there the large figures' march and normal taps are one loop (passes/entities.js ONE_LOOP_GLSL),
    // which its compiler, FXC, takes seconds on instead of minutes (issue 119); it made the creatures 37 to 41 % dearer on
    // the GPU (issue 170). `opts.entLoop` ('all', 'large' or 'none') overrides it.
    this.entityPass.oneLoop = ENT_LOOPS[opts.entLoop] ?? (this.heavyFirstDraws ? 'large' : false);
    this.linkWorld(this.wantsLow());
    // brushwild-online: a phone's or a tablet's browser gives its GPU process a small share of the memory and kills it past
    // that, which loses the context (docs/decisions.md "Phones make only the figures they show"): a figure's raymarched
    // program is made only for what a zone shows, one at a time, and not at all where its meshes are drawn.
    this.sparing = !!opts.sparing && !this.heavyFirstDraws;
    // brushwild-online: there the effects are one program, not a few: its compiler takes no time to speak of, and each
    // program is more for the GPU process to hold.
    this.fxPass.whole = this.sparing;
    /**
     * brushwild-online: whether an archetype is drawn as meshes instead (PencilView sets it); null when not known yet.
     * @type {((id: string) => boolean | null) | null}
     */
    this.drawnAsMeshes = null;
    this.compiling = null;
    this.wantedDone = false;
    /**
     * brushwild-online (issue 429): true on ANGLE D3D11 with the figures as meshes: a figure that meshes replace has no
     * raymarched program made, as its first draw there compiles for seconds on the GPU process' main thread. One is
     * made when it is needed after all: the meshes off, failed or slow, or a state they do not hold.
     */
    this.meshFirst = this.heavyFirstDraws && opts.meshFigures === true;
    /**
     * brushwild-online (issue 429): with `meshFirst`, whether an archetype's meshes replace its raymarched program; null
     * while its files are coming (PencilView sets it).
     * @type {((id: string) => boolean | null) | null}
     */
    this.replacedByMeshes = null;
    // brushwild-online: the programs a first frame needs start compiling now, in the background where the browser can
    // (gl.js Program, issue 119); the reference made each one on its first use, one a frame (warm()). ready() starts the
    // others once these are linked, so that they do not hold these up.
    if (!this.sparing && !this.meshFirst) this.entityPass.program('humanoid');
    this.minimap.program();
    this.later = false;
    this.laterDone = false;
    /** brushwild-online: programs not of a figure that warmNext() also warms (PencilView adds them). */
    this.warmExtra = [];
    /** brushwild-online: the figures to compile and warm (want()); null for every figure. */
    this.wanted = null;
    this.framesDrawn = 0;
    this.frameFn = (p) => this.applyFrame(p);
    this.steady = false;
  }

  setWorld(world) {
    this.worldTex.setWorld(world);
  }

  resize(cssW, cssH, screenDpr) {
    const s = this.size;
    // brushwild-online: the canvas is drawn at the screen's pixel ratio up to the Graphics setting's cap (the browser
    // scales it up): the final and entity passes cost per device pixel and do not follow the internal scale.
    const dpr = Math.min(screenDpr, Math.max(1, this.dprCap));
    s.cssW = cssW; s.cssH = cssH; s.dpr = dpr; s.screenDpr = screenDpr;
    s.width = Math.round(cssW * dpr); s.height = Math.round(cssH * dpr);
    // brushwild-online: what was made again is noted for the debug kit's hitch log (issue 168), only when it listens.
    const note = this.gl.onNote;
    if (this.gl.isContextLost()) return;
    if (this.canvas.width !== s.width || this.canvas.height !== s.height) {
      this.canvas.width = s.width; this.canvas.height = s.height;
      note?.(`canvas resized ${s.width}x${s.height}`);
    }
    try {
      this.sizeTargets(note);
    } catch (e) {
      this.noTargets(e);
    }
  }

  /** brushwild-online: the render targets at the canvas' size and the scale (the rest of the reference's resize). */
  sizeTargets(note) {
    const s = this.size, { cssW, cssH, dpr } = s;
    const iw = Math.round(cssW * this.scale), ih = Math.round(cssH * this.scale);
    if (this.targets.scene.resize(iw, ih)) note?.(`world targets resized ${iw}x${ih}`);
    this.targets.edge.resize(iw, ih);
    const edpr = Math.min(dpr, RENDER.ENTITY_DPR_MAX);
    const ew = Math.round(cssW * edpr), eh = Math.round(cssH * edpr);
    if (this.targets.ent.resize(ew, eh)) note?.(`figure target resized ${ew}x${eh}`);
    // brushwild-online: made on the first held frame (held-frame.js), so a page that never holds still keeps no copy.
    if (this.targets.paper.width > 1) this.targets.paper.resize(s.width, s.height);
  }

  /** brushwild-online: 'auto', 'high', 'medium' or 'low' (GRAPHICS above). */
  setGraphics(mode) {
    if (this.onlyLow) mode = 'low';
    const g = GRAPHICS[mode];
    this.graphics = g ? mode : 'auto';
    this.resetAdapt();
    if (g) {
      this.scale = g.scale; this.quality = g.quality; this.dprCap = g.dpr; this.fxDensity = g.fx;
    } else {
      this.scale = this.autoStart; this.quality = 'high';
      this.autoLevels();
      this.openSettle();
    }
    if (this.pinned) this.scale = this.pinned;
    // brushwild-online: before the first frame there is no other form to go on with (worldReady).
    if (!this.drawable) this.setForm(this.wantsLow());
    const s = this.size;
    this.resize(s.cssW, s.cssH, s.screenDpr);
  }

  /**
   * brushwild-online (issue 170): a settle point for 'auto', where a resize goes unseen: a zone loading (`open`: the
   * scale may then move for up to SETTLE_MS) or a menu, the map or the window put aside (only what play asked for,
   * `perf.want`, is done). The canvas' pixel ratio and the fx density follow the scale here and nowhere else.
   */
  settle(open) {
    if (this.graphics !== 'auto' || this.pinned) return;
    const p = this.perf, was = this.scale;
    let next = was;
    if (p.want < 0 && was > p.noGain + 0.001) next = Math.max(was - 0.1, p.noGain);
    else if (p.want > 0 && !open && (!p.ceiling || was + 0.05 < p.ceiling - 0.001)) next += 0.05;
    p.want = 0;
    this.scale = clamp(next, RENDER.SCALE_MIN, this.autoMax);
    const dpr = this.dprCap;
    this.autoLevels();
    if (Math.abs(was - this.scale) > 0.001 || dpr !== this.dprCap) {
      this.resize(this.size.cssW, this.size.cssH, this.size.screenDpr);
    }
    if (open) this.openSettle();
    this.gl.onNote?.(`auto settle ${this.scale.toFixed(2)}${open ? ' (zone)' : ''}`);
  }

  /** brushwild-online: lets adapt() move the scale again for SETTLE_MS (setGraphics, settle). */
  openSettle() {
    const p = this.perf;
    p.settle = SETTLE_MS; p.still = 0; p.ceiling = 0; p.calm = 0; p.timer = 0; p.severe = 0; p.probe = 0;
    p.up = 0; p.drop = 0; p.futile = 0; p.lastDown = 0; p.downGpu = 0; p.downFrom = 0; p.noGain = 0;
    // A fence probe's reading belongs to the scene it was taken in.
    if (!this.gpuTimer) { p.gpu = 0; p.probed = false; }
  }

  /**
   * brushwild-online (issue 170): on battery (where the browser says: navigator.getBattery), 'auto' aims at half the
   * frame and climbs to RENDER.SCALE_BATTERY at most; a scale above it comes down at the next settle point.
   */
  setBattery(on) {
    this.onBattery = !!on;
    this.autoMax = on ? Math.min(this.autoTop, RENDER.SCALE_BATTERY) : this.autoTop;
    this.budget = (on ? RENDER.GPU_BUDGET_BATTERY : RENDER.GPU_BUDGET) * FRAME_MS;
    if (this.scale > this.autoMax + 0.001) this.perf.want = -1;
  }

  /**
   * brushwild-online: in 'auto', the pixel ratio and the fx density follow the scale adapt() reached: 2 at a scale of
   * 1, down to 1 at 0.5 (in steps of 0.25, so a step of adapt() seldom resizes the canvas); fx thin out below 0.7.
   */
  autoLevels() {
    this.dprCap = clamp(Math.round(this.scale * 8) / 4, 1, RENDER.ENTITY_DPR_MAX);
    this.fxDensity = this.scale >= 0.7 ? 1 : 0.7;
  }

  /**
   * brushwild-online: holds the internal scale at `scale` (adapt() then leaves it); 0 goes back to the Graphics setting
   * (adapt() runs again in 'auto'). `quality` ('high', 'medium' or 'low') sets the shadow map's size too.
   */
  pinScale(scale, quality, dpr) {
    this.pinned = scale > 0 ? clamp(scale, 0.2, 2) : 0;
    this.resetAdapt();
    if (quality === 'high' || quality === 'medium' || quality === 'low') this.quality = quality;
    const g = GRAPHICS[this.graphics];
    if (this.pinned) {
      // The pixel ratio follows the pinned scale as in 'auto' (2 at a scale of 1), or is `dpr` when given.
      this.scale = this.pinned;
      this.autoLevels();
      if (dpr > 0) this.dprCap = dpr;
      if (g) this.fxDensity = g.fx;
    } else if (g) {
      this.scale = g.scale; this.quality = g.quality; this.dprCap = g.dpr; this.fxDensity = g.fx;
    } else {
      this.autoLevels();
      this.openSettle();
    }
    this.resize(this.size.cssW, this.size.cssH, this.size.screenDpr);
  }

  /**
   * brushwild-online: the page's frame-rate cap (frames a second, 0 for none; docs/decisions.md "Heat"). Under a cap
   * below 60, adapt() takes the capped interval for on time (it is not a slow frame) and never raises the scale: the
   * frame time cannot show headroom there, and raising the scale until frames came late would spend the GPU the cap
   * saves. It lowers the scale when frames miss the cap, as at 60.
   */
  setFrameCap(fps) {
    const ms = fps > 0 ? 1000 / fps : 0;
    if (ms === this.cadenceMs) return;
    this.cadenceMs = ms;
    // The frame-time average restarts at the new interval: closing a menu (30 back to 60) is not a slow frame.
    this.perf.ema = Math.max(16.7, ms);
    this.perf.timer = 0;
  }

  /** brushwild-online: adapt() starts afresh (after a change of setting or a pin). */
  resetAdapt() {
    const p = this.perf;
    p.gpu = 0; p.timer = 0; p.calm = 0; p.futile = 0; p.lastDown = 0; p.up = 0; p.drop = 0;
    p.settle = 0; p.still = 0; p.ceiling = 0; p.want = 0; p.severe = 0; p.probe = 0; p.probed = false;
    p.downGpu = 0; p.downFrom = 0; p.noGain = 0;
  }

  /**
   * brushwild-online (issue 170): 'auto' in two states. While it settles (SETTLE_MS of frames after the setting is
   * chosen or a zone loads, settle(), or SETTLE_STILL decisions without a change) it moves the world's internal
   * scale only, every 0.7 s, to keep the GPU near `budget` (65 % of a 60 Hz frame, 50 % on battery): down over 120 % of
   * it, up under 80 % only twice in a row, when the step up is predicted to stay under it and below a scale it stepped
   * down from (no flip back and forth). Then it holds the scale through play, so nothing changes mid-fight, and only
   * notes what the next settle point should do (`perf.want`); frames dropped for about 3 s still take the world
   * scale a step down. Without a GPU timer (ANGLE Metal) a fence times one whole frame in PROBE_EVERY while it
   * settles; with neither it goes by the frame time, as before.
   */
  adapt(dtMs) {
    const p = this.perf;
    if (dtMs > 100 || this.pinned || this.graphics !== 'auto') return;
    if (p.settle > 0) p.settle = Math.max(0, p.settle - dtMs);
    const quality = this.quality;
    // brushwild-online: a held frame (held-frame.js) costs a fraction of a whole one, so its time says nothing of what
    // the scale costs: the scale is set by the frames drawn whole (the camera moving).
    if (this.held.last) return;
    // A whole frame in PROBE_EVERY is timed with a fence while it settles without a GPU timer (render(), probeFrame).
    if (p.settle > 0 && !this.gpuTimer && ++p.probe >= PROBE_EVERY) { p.probe = 0; this.probeNext = true; }
    p.ema += (dtMs - p.ema) * 0.08;
    p.timer += dtMs;
    if (p.timer < 700) return;
    p.timer = 0;
    // brushwild-online: the GPU query is believed only when it is not far above the frame time (a timer that is wrong
    // in a way not caught by the Metal test in the constructor); the frame time then decides. A fence probe's reading
    // counts only in the settle it was taken in.
    const measured = this.gpuTimer ? p.gpu : p.probed && p.settle > 0 ? p.gpu : 0;
    const gpu = measured > 0 && measured < p.ema * 1.3 + 3 ? measured : 0;
    // brushwild-online: the frame time past the cap's interval, as a 60 Hz frame time (setFrameCap).
    const slow = this.cadenceMs > 17.5;
    const ema = slow ? p.ema - (this.cadenceMs - 16.7) : p.ema;
    const hi = this.budget * 1.2, lo = this.budget * 0.8;
    let next = this.scale;
    const held = p.settle <= 0;
    if (held) {
      // Held: what a settle point should do, and a step down only when frames are dropped for about 3 s (the GPU over
      // 105 % of a frame; the world scale only: no world program change mid-fight). A crowd that grows after the settle
      // fills the frame there (issue 170). A step that took under 1.5 % off marks the floor for this zone.
      p.want = gpu ? (gpu > hi ? -1 : gpu < lo && !slow ? 1 : 0) : ema > 17.6 ? -1 : 0;
      const judged = p.downGpu;
      p.downGpu = 0;
      if (judged && gpu && judged - gpu < Math.max(judged * 0.015, 0.2)) p.noGain = this.scale;
      const severe = (gpu ? gpu > FRAME_MS * 1.05 : ema > 20) && this.scale > p.noGain + 0.001;
      if (!severe) p.severe = 0;
      else if (++p.severe >= 4) {
        p.severe = 0;
        p.ceiling = this.scale;
        p.downGpu = gpu;
        next = Math.max(next - 0.1, p.noGain);
      }
    } else if (gpu) {
      if (this.quality === 'low' && this.scale >= 0.8) this.quality = 'high';
      const floor = this.scale <= RENDER.SCALE_MIN + 0.001;
      if (gpu > FRAME_MS * 1.15 && floor) this.quality = 'low';
      // The step down just before is judged once, at this decision.
      const judged = p.downGpu;
      p.downGpu = 0;
      if (judged && judged - gpu < Math.max(judged * 0.015, 0.2)) {
        // It took less than 1.5 % (0.2 ms) off the frame: the figures, not the world, fill it. Undone, and held.
        next = p.downFrom;
        p.noGain = p.downFrom;
        p.settle = 0;
        this.gl.onNote?.(`auto step down did not pay (${gpu.toFixed(1)} ms)`);
      } else if (gpu > hi) {
        p.calm = 0;
        p.ceiling = this.scale;
        p.downGpu = gpu;
        p.downFrom = this.scale;
        next -= gpu > FRAME_MS * 1.2 ? 0.12 : 0.05;
      } else if (gpu < lo && !slow) {
        // The world pass costs about the square of the scale; the rest of the frame does not move, so this overstates.
        const up = this.scale + 0.05, k = up / this.scale;
        const room = gpu * k * k < this.budget && (!p.ceiling || up < p.ceiling - 0.001);
        if (room && ++p.calm >= 2) { next = up; p.calm = 0; }
        else if (!room) p.calm = 0;
      } else p.calm = 0;
    } else if (ema > 21.5) {
      if (this.quality === 'low' && this.scale >= 0.8) this.quality = 'high';
      p.up = 0; p.drop = 0;
      // brushwild-online: a step is 0.12 (was 0.06): one the frame time, quantized to the display's refresh, shows. Two
      // futile steps send the scale back to the start and end the settle. At the floor it is not sent back.
      const floor = this.scale <= RENDER.SCALE_MIN + 0.001;
      if (ema > 30 && floor) this.quality = 'low';
      if (floor) { p.futile = 0; p.lastDown = ema; }
      else if (p.lastDown && p.lastDown - ema < 1) {
        if (++p.futile >= 2) { next = this.autoStart; p.settle = 0; p.futile = 0; p.lastDown = 0; }
        else p.lastDown = ema;
      } else { p.futile = 0; next -= 0.12; p.lastDown = ema; }
    } else if (ema >= 17.6) {
      // brushwild-online: the last step up cost frames: back down. Dropping frames with no step up to undo: after
      // about 3 s, a step down.
      if (p.up) { next = p.up; p.calm = -15; p.drop = 0; }
      else if (++p.drop >= 4) { next -= 0.12; p.drop = 0; p.calm = -15; }
      p.up = 0;
    } else if (slow) {
      p.up = 0; p.calm = 0; p.drop = 0;
    } else {
      p.up = 0; p.drop = 0;
      if (++p.calm >= 5) { p.up = this.scale; next += 0.05; p.calm = 0; p.lastDown = 0; }
    }
    next = clamp(next, RENDER.SCALE_MIN, this.autoMax);
    if (Math.abs(next - this.scale) > 0.001) {
      this.scale = next;
      p.still = 0;
      // Only the world pass's targets: the canvas and the figure target keep their size until a settle point.
      this.resize(this.size.cssW, this.size.cssH, this.size.screenDpr);
      // brushwild-online: for the debug kit's hitch log (issue 168); resize() notes what it made again.
      this.gl.onNote?.(`auto scale ${next.toFixed(2)}${held ? ' (held, frames dropped)' : ''}`);
    } else if (p.settle > 0 && ++p.still >= SETTLE_STILL) {
      p.settle = 0;
      this.gl.onNote?.(`auto settled ${this.scale.toFixed(2)}`);
    }
    if (this.quality !== quality) this.gl.onNote?.(`auto world quality ${this.quality}`);
  }

  /**
   * brushwild-online: true once every program made on this context is linked, so that a frame draws without waiting for
   * a compile (the loading screen waits for it). Polls them without waiting where the browser has
   * KHR_parallel_shader_compile (gl.js Program.poll); without it, waits for them now. Throws a program's compile or
   * link error. False on a lost context. Allocates nothing.
   */
  ready() {
    if (this.lost || this.gl.isContextLost()) return false;
    if (this.allReady) {
      // brushwild-online: then every other program (the creatures' figures, the effects), after the first frame: on
      // ANGLE D3D11 that frame builds the world and figure programs again for their four and two outputs (gl.js
      // Target.bind), on the GPU process' main thread, and the others' compiles would slow it down. A figure whose
      // program is not linked yet is left out of its frames (EntityPass.ready), an effect too (FxPass.render).
      // With a wanted list (want(), issue 168) only those figures compile now, the rest when asked for.
      if (!this.later && this.framesDrawn > 0) {
        this.later = true;
        if (!this.sparing && !this.meshFirst) for (const id of this.wanted ?? ARCHETYPES.keys()) this.entityPass.program(id);
        const effects = this.fxPass.programs();
        if (this.heavyFirstDraws) {
          const into = () => this.bindForEffect();
          for (const p of effects) p.warmInto = into;
        }
      }
      // Only where asking whether a program is linked does not wait for it (gl.js Program.poll).
      if (this.later && this.heavyFirstDraws && this.gl.parallel) this.warmEffect();
      if (this.sparing && this.later && !this.wantedDone) this.compileNext();
      if (this.meshFirst && this.later && !this.wantedDone) this.compileNeeded();
      if (this.later && !this.laterDone && this.gl.parallel) this.pollLater();
      return true;
    }
    const list = this.gl.programList;
    let all = true;
    for (let i = 0; i < list.length; i++) {
      const p = list[i];
      // The world's have another form to fall back on: worldReady asks for them.
      if (p.optional || p.poll()) continue;
      if (p.failed) throw p.failed;
      all = false;
    }
    this.allReady = all;
    return all;
  }

  /**
   * brushwild-online (issue 338): true once the world can be drawn: its programs are linked in the form that the Graphics
   * setting asks for (`wantsLow`), or in the one it was drawn with until now, which goes on while the other links.
   * Without waiting (gl.js Program.poll); allocates nothing once that form is in use. The normal form that fails, for
   * good (a compile or link error, a target the GPU cannot make; a slow link is none of them), leads to the low pencil
   * (dropToLow). Throws when the low pencil fails too.
   */
  worldReady() {
    if (this.broken) throw this.broken;
    const low = this.wantsLow();
    if (!this.drawable || low !== this.low) {
      if (!this.linkWorld(low)) {
        const error = this.worldError(low);
        if (error && !low) this.dropToLow(error);
        // A low pencil that fails after the other form has drawn: that one goes on.
        else if (error && !this.drawable) throw error;
        return this.drawable;
      }
      if (low !== this.low) {
        this.setForm(low);
        this.resize(this.size.cssW, this.size.cssH, this.size.screenDpr);
      }
      this.drawable = true;
    }
    try {
      this.terrain.allocate(this.quality);
    } catch (e) {
      this.noTargets(e);
    }
    return this.drawable && !this.broken;
  }

  /** brushwild-online (issue 338): true once the world's programs are linked in a form; asks for those not made yet. */
  linkWorld(low) {
    const a = this.terrain.ready(low), b = this.props.program(low).poll(), c = this.post.start(low);
    return a && b && c;
  }

  /** brushwild-online (issue 338): the compile or link error of one of linkWorld's programs, or null. */
  worldError(low) {
    return this.terrain.failed(low) || this.props.program(low).failed || this.post.failed(low);
  }

  /**
   * brushwild-online (issue 338): the GPU could not make a target or the shadow map. The low pencil's take half the
   * memory (low-pencil.js) and Low's are smaller; after those nothing is left to try.
   */
  noTargets(error) {
    if (this.gl.isContextLost()) return;
    if (this.low && this.graphics === 'low') this.broken = error;
    else this.dropToLow(error);
  }

  /** brushwild-online (issue 338): Graphics Low with the low pencil for the rest of the visit. */
  dropToLow(error) {
    console.warn('Drawn at Graphics Low from now on:', error.message);
    this.onlyLow = true;
    // What was drawn until now cannot be any more (a target), or never was (a program).
    if (!this.low) this.drawable = false;
    this.setGraphics('low');
    this.onDrop?.();
  }

  /**
   * brushwild-online: `sparing`: starts the next wanted figure's compile once the one before is linked, leaving out those
   * drawn as meshes. Each frame until none is left; allocates nothing but the programs.
   */
  compileNext() {
    const c = this.compiling, list = this.wanted;
    if (c && !c.failed && !c.poll()) return;
    this.compiling = null;
    let done = true;
    for (let i = 0; list && i < list.length; i++) {
      if (this.entityPass.programs.has(list[i])) continue;
      const meshes = this.drawnAsMeshes ? this.drawnAsMeshes(list[i]) : false;
      if (meshes) continue;
      done = false;
      if (meshes === null) continue;
      this.compiling = this.entityPass.program(list[i]);
      this.laterDone = false;
      return;
    }
    this.wantedDone = done;
  }

  /**
   * brushwild-online (issue 429): whether `id`'s raymarched program is to be made and warmed: false where meshes replace
   * it (`meshFirst`), null while that is not known.
   */
  raymarched(id) {
    if (!this.meshFirst || !this.replacedByMeshes) return true;
    const replaced = this.replacedByMeshes(id);
    return replaced === null ? null : !replaced;
  }

  /**
   * brushwild-online (issue 429): `meshFirst`: starts the compiles of the wanted figures that meshes do not replace, each
   * once that is known; every frame until all are.
   */
  compileNeeded() {
    const list = this.wanted;
    let done = true;
    for (let i = 0; list && i < list.length; i++) {
      if (this.entityPass.programs.has(list[i])) continue;
      const need = this.raymarched(list[i]);
      if (need === null) done = false;
      else if (need) {
        this.entityPass.program(list[i]);
        this.laterDone = false;
      }
    }
    this.wantedDone = done && list !== null;
  }

  /** brushwild-online: polls the programs ready() started last, until all are linked (each frame, allocation-free). */
  pollLater() {
    const list = this.gl.programList;
    let all = true;
    for (let i = 0; i < list.length; i++) {
      const p = list[i];
      if (!p.linked && !p.failed && !p.poll()) all = false;
    }
    this.laterDone = all;
  }

  /**
   * brushwild-online: warms the next figure program not drawn yet (EntityPass.warm), the story's and then the largest
   * first, then `warmExtra`; false when there was none ready (or before the first frame, which starts the figures'
   * compiles: ready()). For a screen where a stall does not matter (the loading screen, a zone's entry): each one holds
   * the GPU process for its compile on ANGLE D3D11, up to about 2 s (issue 168).
   */
  warmNext() {
    if (!this.allReady || this.lost || this.framesDrawn === 0) return false;
    const order = this.warmIds();
    for (let i = 0; i < order.length; i++) {
      if (this.sparing && !this.entityPass.programs.has(order[i])) continue;
      if (this.raymarched(order[i]) !== true) continue;
      if (this.entityPass.warm(order[i], this.targets.ent)) return true;
    }
    // Then the other programs drawn into the entity target's two outputs (PencilView: the gear, the sprite composite).
    const extra = this.warmExtra;
    for (let i = 0; i < extra.length; i++) if (this.warmProgram(extra[i])) return true;
    return false;
  }

  /**
   * brushwild-online: the figures warmNext() warms, in its order: the wanted list (want()), or every figure, the story's
   * and the largest first, each once.
   */
  warmIds() {
    return this.wanted ?? (this.warmOrder ??= [...new Set(['story_object', 'story_mark', ...ARCHETYPES.keys()])]);
  }

  /**
   * brushwild-online: from now on only these figures (and those asked for later) are compiled after the first frame and
   * warmed by warmNext(), in this order: what a zone shows, so that a cold first visit on ANGLE D3D11 builds a dozen
   * programs instead of every figure's (issue 168). Ids that are not figures are skipped; null asks for every figure. A
   * figure never asked for still compiles when it is first drawn (EntityPass.ready leaves it out until it is linked).
   */
  want(ids) {
    const list = (this.wanted ??= []);
    this.wantedDone = false;
    // `sparing`: what the zone shows is not known, so each figure is made when it is first seen.
    if (!ids && this.sparing) return;
    for (const id of ids ?? ARCHETYPES.keys()) {
      if (!ARCHETYPES.has(id) || list.includes(id)) continue;
      list.push(id);
      // After the first frame, as ready() does: started beside it they made it 1.5 s later and the loading screen no
      // shorter on D3D11 (docs/performance.md, issue 168).
      if (this.later && !this.sparing && !this.meshFirst) this.entityPass.program(id);
    }
    this.laterDone = false;
  }

  /**
   * brushwild-online: starts a figure's compile in the background (ANGLE's threads) without adding it to the warm list:
   * a neighbouring zone's, ahead of the way there. True once nothing is left to wait for (linked, failed, not a figure,
   * or before the first frame), without waiting where the browser has KHR_parallel_shader_compile. It is not drawn: its
   * first draw comes with the warm-up of the zone that shows it.
   */
  preload(id) {
    if (!ARCHETYPES.has(id) || !this.later || this.lost) return true;
    const need = this.raymarched(id);
    if (need !== true) return need === false;
    const p = this.entityPass.program(id);
    return p.poll() || !!p.failed;
  }

  /** brushwild-online: true when a figure's raymarched program is made and linked; makes none. */
  figureLinked(id) {
    const p = this.entityPass.programs.get(id);
    return p !== undefined && p.poll();
  }

  /** brushwild-online: true when preload(id) has started this figure's compile, or something else did. */
  compiled(id) {
    return this.entityPass.programs.has(id);
  }

  /**
   * brushwild-online: draws `p` once into one pixel of the entity target, as warm() does a figure's (issue 168): for a
   * program drawn there that is not a figure's. False when it was drawn already or is not linked yet.
   */
  warmProgram(p) {
    if (p.drawn || !p.poll() || this.lost) return false;
    const gl = this.gl;
    gl.bindVertexArray((this.warmVao ??= gl.createVertexArray()));
    p.use();
    if (p.warmInto) p.warmInto();
    else this.targets.ent.bind();
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(0, 0, 1, 1);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.disable(gl.SCISSOR_TEST);
    gl.bindVertexArray(null);
    return true;
  }

  /**
   * brushwild-online: on ANGLE D3D11 a program's first draw compiles again for the GPU, up to 0.2 s for a page of the
   * effects (0.6 s for one program of every shape, docs/performance.md): so each is drawn off screen once in the first
   * frame that finds it linked, not at the first cast of one of its shapes. One a frame; allocates nothing. Not in
   * warmNext()'s list: the loading screen takes a frame of about 0.6 s for each of those, and does not wait for effects.
   */
  warmEffect() {
    const list = this.fxPass.list;
    for (let i = 0; i < list.length; i++) if (this.warmProgram(list[i])) return;
  }

  /** brushwild-online: what an effect program draws into, for its warm-up: the entity target's colour, no texture read. */
  bindForEffect() {
    const gl = this.gl;
    // Its sampler reads unit 0, which may still hold a texture of the target.
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, null);
    this.targets.ent.bind(1);
  }

  /**
   * brushwild-online: the share of warmNext()'s programs drawn at least once (0 to 1), for the loading screen on ANGLE
   * D3D11 (issue 168); 0 until the first frame. One that failed to compile counts as done (it is never drawn: the
   * figure is left out). Allocates nothing once warmIds() ran.
   */
  warmProgress() {
    if (this.framesDrawn === 0) return 0;
    const order = this.warmIds(), extra = this.warmExtra, progs = this.entityPass.programs;
    let n = 0;
    for (let i = 0; i < order.length; i++) {
      // One that meshes replace has nothing to warm.
      if (this.raymarched(order[i]) === false) {
        n++;
        continue;
      }
      const p = progs.get(order[i]);
      if (p && (p.drawn || p.failed)) n++;
    }
    for (let i = 0; i < extra.length; i++) if (extra[i].drawn || extra[i].failed) n++;
    return n / (order.length + extra.length);
  }

  /** brushwild-online: the share of this context's programs linked (0 to 1), for the loading screen. */
  progress() {
    const list = this.gl.programList;
    let n = 0;
    for (let i = 0; i < list.length; i++) if (list[i].linked) n++;
    return list.length ? n / list.length : 1;
  }

  beginTiming() {
    const gl = this.gl, ext = this.gpuTimer;
    if (!ext) return;
    if (this.query) {
      if (!gl.getQueryParameter(this.query, gl.QUERY_RESULT_AVAILABLE)) return;
      if (!gl.getParameter(ext.GPU_DISJOINT_EXT)) {
        const ms = gl.getQueryParameter(this.query, gl.QUERY_RESULT) / 1e6;
        this.perf.gpu += (ms - this.perf.gpu) * (this.perf.gpu ? 0.15 : 1);
      }
    } else this.query = gl.createQuery();
    // brushwild-online: the one query is reused, not made and deleted each frame.
    gl.beginQuery(ext.TIME_ELAPSED_EXT, this.query);
    this.timing = true;
  }
  endTiming() {
    if (!this.timing) return;
    this.gl.endQuery(this.gpuTimer.TIME_ELAPSED_EXT);
    this.timing = false;
  }

  applyFrame(p) {
    const f = this.frame, u = this.u;
    p.set('uCamPos', u.camPos).set('uCamRight', u.camRight).set('uCamUp', u.camUp).set('uCamFwd', u.camFwd).set('uTanFov', u.tan);
    p.set('uFocus', u.focus).set('uTime', u.time).set('uReveal', u.reveal);
    p.set('uSunDir', u.keyDir).set('uSunDisk', u.sunDir).set('uMoonDisk', u.moonDir);
    p.set('uNight', u.night).set('uGold', u.gold).set('uCloud', u.cloud).set('uWind', u.wind);
    p.set('uRockCol', u.rockCol).set('uLeafPal', this.leafPal);
    p.set('uLightPos', f.lightPos).set('uLightCol', f.lightCol).set('uLightCount', f.lightCount);
    p.set('uPencil', this.pencil).set('uPaperAnchor', this.paperAnchor);
    p.set('uPaperRight', u.paperRight).set('uPaperUp', u.paperUp).set('uPaperFwd', u.paperFwd);
    p.tex('uNoise', this.noise);
    p.set('uPaperRightB', u.paperRightB).set('uPaperUpB', u.paperUpB).set('uPaperFwdB', u.paperFwdB).set('uPaperMix', u.paperMix);
  }

  /** brushwild-online: the frame's uniform values into `packed` (see the constructor), once a frame. */
  packFrame(f) {
    const u = this.u, c = f.camera, e = f.env, pa = this.paper.a, pb = this.paper.b || this.paper.a;
    u.time[0] = f.time; u.night[0] = e.night; u.gold[0] = e.gold; u.cloud[0] = e.cloud; u.paperMix[0] = this.paper.mix;
    u.camPos.set(c.pos); u.camRight.set(c.right); u.camUp.set(c.up); u.camFwd.set(c.fwd); u.tan.set(c.tan);
    u.focus.set(f.focus); u.reveal.set(f.reveal);
    u.keyDir.set(e.keyDir); u.sunDir.set(e.sunDir); u.moonDir.set(e.moonDir); u.wind.set(e.wind); u.rockCol.set(e.rockCol);
    u.paperRight.set(pa.right); u.paperUp.set(pa.up); u.paperFwd.set(pa.fwd);
    u.paperRightB.set(pb.right); u.paperUpB.set(pb.up); u.paperFwdB.set(pb.fwd);
  }

  holdPaper(cam, dt) {
    const P = this.paper;
    // brushwild-online: `last` is copied into, not made each frame; `copy`, `dot` and `turn` are module functions
    // (three closures a frame before).
    if (!P.a) { P.a = copy(cam); P.last = [cam.fwd[0], cam.fwd[1], cam.fwd[2]]; return; }
    const speed = turn(cam.fwd, P.last) / Math.max(dt, 1e-4);
    P.last[0] = cam.fwd[0]; P.last[1] = cam.fwd[1]; P.last[2] = cam.fwd[2];
    P.still = speed < 0.03 ? P.still + dt : 0;
    if (P.b) {
      P.mix += dt / P.fade;
      if (P.mix >= 1) { P.a = P.b; P.b = null; P.mix = 0; }
      return;
    }
    const off = Math.max(turn(cam.fwd, P.a.fwd), turn(cam.right, P.a.right));
    if (off > PAPER_TURN) {
      const lead = Math.min(PAPER_TURN * 0.6, speed * 0.3);
      const k = off > 1e-4 ? lead / off : 0;
      const ahead = { right: [0, 0, 0], up: [0, 0, 0], fwd: [0, 0, 0] };
      for (const axis of ['right', 'fwd']) {
        let n = 0;
        for (let i = 0; i < 3; i++) { ahead[axis][i] = cam[axis][i] + (cam[axis][i] - P.a[axis][i]) * k; n += ahead[axis][i] ** 2; }
        n = Math.sqrt(n);
        for (let i = 0; i < 3; i++) ahead[axis][i] /= n;
      }
      const r = ahead.right, f = ahead.fwd, d = dot(r, f);
      let n = 0;
      for (let i = 0; i < 3; i++) { r[i] -= f[i] * d; n += r[i] ** 2; }
      n = Math.sqrt(n);
      for (let i = 0; i < 3; i++) r[i] /= n;
      ahead.up = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
      P.b = ahead; P.mix = 0; P.fade = 0.2;
    } else if (off > 0.012 && P.still > 0.3) {
      P.b = copy(cam); P.mix = 0; P.fade = 0.45;
    }
  }

  /**
   * brushwild-online: draws a frame apart from the play's (PencilView.portrait: another camera and sun), so that the
   * play's next frame is as if it never ran: it has its own paper anchor, builds no shadow map (it takes the play's),
   * leaves the frame time and adapt()'s probe alone, and the held frame starts afresh after it. Allocates nothing.
   */
  renderAside(frame) {
    const paper = this.paper, last = this.lastTime, probe = this.probeNext;
    const own = this.asidePaper, cam = frame.camera;
    for (let i = 0; i < 3; i++) {
      own.a.right[i] = cam.right[i]; own.a.up[i] = cam.up[i]; own.a.fwd[i] = own.last[i] = cam.fwd[i];
    }
    own.still = 0;
    this.paper = own;
    this.probeNext = false;
    this.aside = true;
    try {
      this.render(frame);
    } finally {
      this.aside = false;
      this.paper = paper;
      this.lastTime = last;
      this.probeNext = probe;
      this.held.drop();
    }
  }

  /** brushwild-online: the scene targets of a `bare` frame: no world, all sky, so the figures stand alone. */
  clearBare(scene) {
    const gl = this.gl;
    scene.bind();
    gl.disable(gl.SCISSOR_TEST);
    gl.clearBufferfv(gl.COLOR, 0, this.bareZero);
    gl.clearBufferfv(gl.COLOR, 1, this.bareClear);
    gl.clearBufferfv(gl.COLOR, 2, this.bareZero);
    gl.clearBufferfv(gl.COLOR, 3, this.bareZero);
    gl.depthMask(true);
    gl.clearDepth(1);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    const c = this.bare, p = this.post.bare;
    p[0] = c[0]; p[1] = c[1]; p[2] = c[2];
  }

  render(frame) {
    const gl = this.gl, t = this.targets, s = this.size;
    // brushwild-online: nothing is drawn on a lost context (the page shows why and offers a reload).
    if (this.lost) return;
    this.holdPaper(frame.camera, Math.max(0, frame.time - (this.lastTime ?? frame.time)));
    this.lastTime = frame.time;
    this.frame = frame;
    frame.dpr = s.dpr;
    frame.entDpr = t.ent.width / s.cssW;
    this.pencil[0] = 2 * frame.camera.tan[1] / s.height;
    this.pencil[1] = 4.6 * s.dpr;
    this.pencil[2] = this.steady ? 0 : Math.floor(frame.time * 6);
    this.pencil[3] = s.dpr;
    this.paperAnchor[0] = Math.floor(frame.focus[0] / 64) * 64;
    this.paperAnchor[2] = Math.floor(frame.focus[2] / 64) * 64;
    this.packFrame(frame);
    const pt = this.passTimer;
    // brushwild-online (issue 170): a whole frame timed between two fences for adapt() (no GPU timer, settling).
    const probe = this.probeNext && !pt.on;
    this.probeNext = false;
    let probeAt = 0;
    if (probe) probeAt = this.probeStart();
    if (pt.on) pt.collect();
    else this.beginTiming();
    gl.bindVertexArray(this.vao);
    // brushwild-online (issue 338): the world is meshes. The shadow map comes before the held frame decides, as a new one
    // drops it.
    const H = this.held;
    if (!this.aside) this.terrain.prepare(this, frame, this.worldTex, this.frameFn);
    // brushwild-online: a held frame (held-frame.js) redraws only its dirty tiles of the world and ink passes.
    const bare = this.aside && this.bare[3] > 0;
    const held = !bare && H.begin(this, frame), cuts = held ? H : null;
    this.post.bare[3] = bare ? 1 : 0;
    if (bare) this.clearBare(t.scene);
    else {
      this.terrain.render(this, t.scene, frame, this.worldTex, this.frameFn, cuts);
      // On D3D11 (AMD 780M) the props' draws right behind a ground of few patches took 10 ms more than the two apart: a
      // flush between them keeps them apart. Elsewhere it would cut a render pass in two, which a phone's GPU pays for.
      if (this.heavyFirstDraws) gl.flush();
      this.props.draw(gl, frame, this.worldTex, this.frameFn, t.scene, this.low);
    }
    gl.bindVertexArray(this.vao);
    // Nothing reads this depth again: a tiled GPU (phones, the Macs) then need not write it to memory.
    gl.invalidateFramebuffer(gl.FRAMEBUFFER, DEPTH_ONLY);
    pt.end(); pt.begin(1);
    this.post.runInk(t, this.frameFn, cuts);
    pt.end(); pt.begin(2);
    // The entity pass ends pass 2 and begins pass 3 (gear) itself, between its figures and the gear meshes.
    frame.passTimer = pt;
    this.entityPass.render(t.ent, frame, frame.batches, this.frameFn);
    pt.end(); pt.begin(4);
    this.fxPass.render(t.ent, frame, frame.fx.data, frame.fx.count, t.scene.textures[1]);
    pt.end();
    gl.bindVertexArray(this.vao);
    pt.begin(5);
    if (held) {
      // The world's colour of the dirty tiles (all of it on the first held frame), then the figures over it. A pixel of
      // the final pass reads the world targets up to about 8 device pixels and a texel away (post.js drawLays).
      if (t.paper.width !== s.width || t.paper.height !== s.height) { t.paper.resize(s.width, s.height); H.paperValid = false; }
      const pad = Math.ceil(8 * s.dpr + (2 * s.width) / t.scene.width) + 2;
      this.post.runPaper(t, frame, H.paperValid ? H : null, pad, this.frameFn, this.low);
      H.paperValid = true;
      this.post.runComposite(t, frame, s.width, s.height, this.minimap, this.frameFn);
    } else this.post.runFinal(t, frame, s.width, s.height, this.minimap, this.frameFn, this.low);
    pt.end();
    if (pt.on) {
      pt.frameEnd();
      if (pt.lastFrame && pt.mode === 'query') this.perf.gpu += (pt.lastFrame - this.perf.gpu) * (this.perf.gpu ? 0.15 : 1);
    } else this.endTiming();
    if (probe) this.probeEnd(probeAt);
    this.framesDrawn++;
  }

  /**
   * brushwild-online (issue 338): the world is to be drawn with the low pencil: the Graphics setting Low. Not 'auto' at
   * its low quality, which it may reach in play: the change builds programs and moves the patches on the foliage.
   */
  wantsLow() {
    return this.graphics === 'low';
  }

  /** brushwild-online (issue 338): the world is drawn with the low pencil or without from the next resize on. */
  setForm(low) {
    if (low === this.low) return;
    this.low = low;
    this.targets.scene.reset(low ? LOW_SCENE : SCENE);
    this.targets.edge.reset(low ? LOW_EDGE : EDGE);
    this.held.drop();
  }

  /**
   * brushwild-online (issue 170): a fence for probeFrame: a one-pixel read of the canvas waits for the draws before it,
   * as pass-timer.js 'fence' does (right on ANGLE Metal, where a timer query is not). Returns the time after it, less
   * the cost of an empty fence.
   */
  probeStart() {
    this.probeFence();
    const a = performance.now();
    this.probeFence();
    const b = performance.now();
    return b + (b - a);
  }

  probeEnd(at) {
    this.probeFence();
    const ms = performance.now() - at;
    const p = this.perf;
    p.gpu += (ms - p.gpu) * (p.probed ? 0.3 : 1);
    p.probed = true;
  }

  probeFence() {
    const gl = this.gl;
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, this.probePx);
  }
}

/** brushwild-online: Renderer opts.entLoop to EntityPass.oneLoop (issue 170). */
const ENT_LOOPS = { all: true, large: 'large', none: false };

/**
 * brushwild-online (issue 170): whether the renderer string names an integrated GPU: Intel's (not an Arc A-series card),
 * an AMD APU (a Radeon without RX or Pro: "Radeon 780M Graphics", "Radeon(TM) Graphics", Vega), Apple's, a phone's,
 * or software rendering. ANGLE wraps the name ("ANGLE (AMD, AMD Radeon 780M Graphics ... Direct3D11 ...)").
 */
export function integratedGpu(name) {
  const n = String(name);
  if (/swiftshader|llvmpipe|software|basic render/i.test(n)) return true;
  if (/apple|mali|adreno|powervr|immortalis|xclipse/i.test(n)) return true;
  if (/intel/i.test(n) && !/arc\(tm\) a\d|arc a\d/i.test(n)) return true;
  if (/radeon/i.test(n) && !/\brx\b|radeon(\(tm\))? pro|firepro|instinct/i.test(n)) return true;
  return false;
}

/** brushwild-online: the GL renderer's name (the unmasked one where the browser gives it), for the timer test. */
function rendererName(gl) {
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  return String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER) ?? '');
}
