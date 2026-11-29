// brushwild-online (not from procedural-rpg): the pencil renderer's held frames (docs/decisions.md "A cooler 60",
// docs/performance.md "Held frames").
//
// While the camera stands still (the hero idle, a menu open, a chat typed), the world pass, the ink pass and the world
// half of the final pass would draw the same picture again each frame. A held frame keeps them in their targets and
// redraws only:
//   - one band of tile rows a frame, in turn (BANDS frames for the whole screen: each part of it at 10 Hz), for what
//     the world pass moves with time on its own: cloud shadows, the sky's clouds, water, the sun's slow turn (the
//     figures, critters, flames and effects are drawn each frame by their own passes);
//   - the tiles under a shadow caster or a light that moved, came or went since the last frame (the old and the new
//     footprint);
// and lays the figures, the hurt edge and the minimap over the cached world colour (post.js COMPOSITE_FS), as the
// final pass does. Anything else that changes the picture (the camera, the reveal, the paper, the size, the quality,
// a world texture upload, a jump in the light) draws a whole frame as before. A frame allocates nothing.
import { RENDER } from './vendor/config.js';

/** The tile grid over the world target, and how many frames a full turn of the bands takes. */
export const COLS = 16,
  ROWS = 12,
  BANDS = 6;
const TILES = COLS * ROWS;
/** A frame with more than this share of tiles to redraw is drawn whole (and the next HOLD_OFF frames too). */
const MAX_SHARE = 0.6,
  HOLD_OFF = 30;
/** The camera counts as still within these (world units, and unit vectors): about a tenth of a pixel. */
const EPS_POS = 1e-3,
  EPS_DIR = 5e-5;
/** A caster or light counts as unmoved within these; a light's strength (fx lights fade) within EPS_K. */
const EPS_BODY = 1e-3,
  EPS_K = 2e-3;
/** A change of the light between two frames above this is a jump (time set by hand), not the day's slow turn. */
const EPS_ENV = 0.01;
/** The camera plane a footprint box is cut at (clip w, world units in front of the camera). */
const NEAR = 0.05;
/** A caster's shadow is bounded by this many boxes along its length. */
const SHADOW_PIECES = 3;
/** The packed frame uniforms (renderer.js `u`) compared for a jump: keyDir to rockCol. */
const ENV_KEYS = ['night', 'gold', 'cloud', 'keyDir', 'sunDir', 'moonDir', 'wind', 'rockCol'];

const near = (a, b, n, eps) => {
  for (let i = 0; i < n; i++) if (Math.abs(a[i] - b[i]) > eps) return false;
  return true;
};

export class HeldFrame {
  constructor() {
    /** Off: every frame is drawn whole (the debug kit's A/B switch). */
    this.on = true;
    /** True when the last frame was a held one (adapt() leaves those out). */
    this.last = false;
    /** Frames drawn, and of them held, since the debug kit last read them. */
    this.frames = 0;
    this.heldFrames = 0;
    this.tilesDrawn = 0;
    this.valid = false;
    this.paperValid = false;
    this.off = 0;
    this.band = 0;
    // What the cached targets were drawn with.
    this.cam = new Float64Array(14);
    this.focus = new Float64Array(3);
    this.reveal = new Float64Array(4);
    this.maxY = 0;
    this.paperA = null;
    this.quality = '';
    this.gen = -1;
    this.sw = 0;
    this.sh = 0;
    this.cw = 0;
    this.ch = 0;
    this.env = new Float64Array(17);
    this.casters = new Float32Array(RENDER.MAX_CASTERS * 4);
    this.casterCount = 0;
    this.lights = new Float32Array(RENDER.MAX_LIGHTS * 5);
    this.lightCount = 0;
    this.matched = new Uint8Array(Math.max(RENDER.MAX_CASTERS, RENDER.MAX_LIGHTS));
    this.dirty = new Uint8Array(TILES);
    this.dirtyCount = 0;
    /** Rectangles of tiles to draw: c0, r0, c1, r1 (end exclusive), `runCount` of them. */
    this.runs = new Int16Array(TILES * 4);
    this.runCount = 0;
    this.clip = new Float64Array(24);
    this.box = new Float64Array(4);
  }

  /** Forgets the cache: the next frame is drawn whole. */
  drop() {
    this.valid = false;
    this.paperValid = false;
  }

  /**
   * Decides how `frame` is drawn: true for a held frame (`runs` then lists the tiles to redraw), false for a whole one.
   * Called once a frame, after packFrame().
   */
  begin(r, f) {
    this.frames++;
    const held = this.on && this.decide(r, f);
    this.last = held;
    if (held) {
      this.heldFrames++;
      this.tilesDrawn += this.dirtyCount;
    }
    this.keepBodies(f);
    this.keepEnv(r.u);
    return held;
  }

  decide(r, f) {
    const c = f.camera,
      t = r.targets,
      s = r.size,
      P = r.paper,
      k = this.cam;
    const same =
      // The fade reaches 1 as a float a hair under it: the shaders see 1 (a float32).
      this.valid &&
      Math.fround(f.look.fade) >= 1 &&
      !P.b &&
      P.a === this.paperA &&
      r.quality === this.quality &&
      t.scene.width === this.sw &&
      t.scene.height === this.sh &&
      s.width === this.cw &&
      s.height === this.ch &&
      r.worldTex.gen === this.gen &&
      r.worldTex.maxYv[0] === this.maxY &&
      Math.abs(c.pos[0] - k[0]) <= EPS_POS &&
      Math.abs(c.pos[1] - k[1]) <= EPS_POS &&
      Math.abs(c.pos[2] - k[2]) <= EPS_POS &&
      Math.abs(c.right[0] - k[3]) <= EPS_DIR &&
      Math.abs(c.right[1] - k[4]) <= EPS_DIR &&
      Math.abs(c.right[2] - k[5]) <= EPS_DIR &&
      Math.abs(c.up[0] - k[6]) <= EPS_DIR &&
      Math.abs(c.up[1] - k[7]) <= EPS_DIR &&
      Math.abs(c.up[2] - k[8]) <= EPS_DIR &&
      Math.abs(c.fwd[0] - k[9]) <= EPS_DIR &&
      Math.abs(c.fwd[1] - k[10]) <= EPS_DIR &&
      Math.abs(c.fwd[2] - k[11]) <= EPS_DIR &&
      Math.abs(c.tan[0] - k[12]) <= EPS_DIR &&
      Math.abs(c.tan[1] - k[13]) <= EPS_DIR &&
      near(f.focus, this.focus, 3, EPS_POS) &&
      near(f.reveal, this.reveal, 4, EPS_DIR * 10);
    if (!same) {
      this.keep(r, f);
      return false;
    }
    if (this.off > 0) {
      this.off--;
      this.paperValid = false;
      return false;
    }
    this.mark(r, f);
    if (this.dirtyCount > TILES * MAX_SHARE) {
      this.off = HOLD_OFF;
      this.paperValid = false;
      return false;
    }
    this.buildRuns();
    return true;
  }

  /** Remembers what a whole frame is drawn with. */
  keep(r, f) {
    const c = f.camera,
      k = this.cam,
      t = r.targets,
      s = r.size;
    for (let i = 0; i < 3; i++) {
      k[i] = c.pos[i];
      k[3 + i] = c.right[i];
      k[6 + i] = c.up[i];
      k[9 + i] = c.fwd[i];
      this.focus[i] = f.focus[i];
    }
    k[12] = c.tan[0];
    k[13] = c.tan[1];
    for (let i = 0; i < 4; i++) this.reveal[i] = f.reveal[i];
    this.maxY = r.worldTex.maxYv[0];
    this.paperA = r.paper.a;
    this.quality = r.quality;
    this.gen = r.worldTex.gen;
    this.sw = t.scene.width;
    this.sh = t.scene.height;
    this.cw = s.width;
    this.ch = s.height;
    this.valid = true;
    this.paperValid = false;
    this.off = 0;
  }

  /** The tiles to redraw this frame: a band, then what the casters and lights changed. */
  mark(r, f) {
    const d = this.dirty;
    d.fill(0);
    const b = this.band;
    this.band = (b + 1) % BANDS;
    const r0 = Math.floor((b * ROWS) / BANDS),
      r1 = Math.floor(((b + 1) * ROWS) / BANDS);
    d.fill(1, r0 * COLS, r1 * COLS);
    if (!this.envSteady(r.u)) d.fill(1);
    else {
      const L = r.u.keyDir,
        m = this.matched,
        vp = f.camera.viewProj,
        world = r.worldTex.world;
      // Casters: each one not found unmoved in the last frame's list marks its footprint, as does each old one gone.
      let all = false;
      const fc = f.casters,
        oc = this.casters,
        n = f.casterCount,
        on = this.casterCount;
      m.fill(0, 0, on);
      for (let i = 0; i < n && !all; i++) {
        const o = i * 4;
        let found = false;
        for (let j = 0; j < on; j++) {
          if (m[j]) continue;
          const q = j * 4;
          if (
            Math.abs(fc[o] - oc[q]) <= EPS_BODY &&
            Math.abs(fc[o + 1] - oc[q + 1]) <= EPS_BODY &&
            Math.abs(fc[o + 2] - oc[q + 2]) <= EPS_BODY &&
            Math.abs(fc[o + 3] - oc[q + 3]) <= EPS_BODY
          ) {
            m[j] = 1;
            found = true;
            break;
          }
        }
        if (!found && !this.markCaster(fc[o], fc[o + 1], fc[o + 2], fc[o + 3], L, vp, world)) all = true;
      }
      for (let j = 0; j < on && !all; j++) {
        const q = j * 4;
        if (!m[j] && !this.markCaster(oc[q], oc[q + 1], oc[q + 2], oc[q + 3], L, vp, world)) all = true;
      }
      // Lights: the same with their spheres (position, radius and strength).
      const lp = f.lightPos,
        lc = f.lightCol,
        ol = this.lights,
        ln = f.lightCount,
        oln = this.lightCount;
      m.fill(0, 0, oln);
      for (let i = 0; i < ln && !all; i++) {
        const o = i * 4;
        let found = false;
        for (let j = 0; j < oln; j++) {
          if (m[j]) continue;
          const q = j * 5;
          if (
            Math.abs(lp[o] - ol[q]) <= EPS_BODY &&
            Math.abs(lp[o + 1] - ol[q + 1]) <= EPS_BODY &&
            Math.abs(lp[o + 2] - ol[q + 2]) <= EPS_BODY &&
            Math.abs(lp[o + 3] - ol[q + 3]) <= EPS_BODY &&
            Math.abs(lc[i * 3] - ol[q + 4]) <= EPS_K
          ) {
            m[j] = 1;
            found = true;
            break;
          }
        }
        if (!found && !this.markSphere(lp[o], lp[o + 1], lp[o + 2], lp[o + 3], vp)) all = true;
      }
      for (let j = 0; j < oln && !all; j++) {
        const q = j * 5;
        if (!m[j] && !this.markSphere(ol[q], ol[q + 1], ol[q + 2], ol[q + 3], vp)) all = true;
      }
      if (all) d.fill(1);
    }
    let count = 0;
    for (let i = 0; i < TILES; i++) count += d[i];
    this.dirtyCount = count;
  }

  /**
   * A caster's footprint (world.js casterShadow and casterContact, on the ground only): its contact shade, and its
   * shadow along -L to where that line meets the terrain (the ground under it, then two steps along the line), in
   * SHADOW_PIECES boxes each as wide as sphereShadow's penumbra (perp² < r² + |b| / 4) at its far end. What these miss
   * (terrain the steps skip, a ridge between; the faint end of the penumbra where it meets the ground at a slant: a
   * few pixels, under 0.1 in value, measured) is put right by the bands within BANDS frames. False when it cannot be
   * bounded (a sun too low for its shadow to end near it): then everything is redrawn.
   */
  markCaster(x, y, z, r, L, vp, world) {
    if (L[1] < 0.1) return false;
    let lo = world.height(x, z),
      hi = lo,
      s = Math.max(0, (y - lo) / L[1]);
    for (let k = 0; k < 2; k++) {
      const g = world.height(x - L[0] * s, z - L[2] * s);
      if (g < lo) lo = g;
      if (g > hi) hi = g;
      s = Math.max(0, (y - g) / L[1]);
    }
    lo -= 0.5;
    s = Math.max(0, (y - lo) / L[1]);
    if (s > 80) return false;
    // The shaded ground lies between lo and hi, and the contact shade reaches 0.3 r over the caster's centre.
    const top = Math.max(hi + 0.5, y + 0.3 * r + 0.25);
    // The shadow in SHADOW_PIECES boxes along its length, each as wide as the penumbra at its far end: one box round a
    // long shadow seen at a slant covers far more of the screen than the shadow does.
    let ax = x,
      az = z;
    for (let k = 1; k <= SHADOW_PIECES; k++) {
      const t = (s * k) / SHADOW_PIECES;
      const R = Math.max(Math.sqrt(r * r + t * 0.25) + 0.25, 1.2 * r);
      const bx = x - L[0] * t,
        bz = z - L[2] * t;
      this.markBox(Math.min(ax, bx) - R, lo, Math.min(az, bz) - R, Math.max(ax, bx) + R, top, Math.max(az, bz) + R, vp);
      ax = bx;
      az = bz;
    }
    return true;
  }

  /** A light's sphere (world.js lightPool). */
  markSphere(x, y, z, r, vp) {
    return this.markBox(x - r, y - r, z - r, x + r, y + r, z + r, vp);
  }

  /**
   * Marks the tiles under a world box's projection. A box that crosses the camera's plane is cut there (its edges
   * clipped at w = NEAR), so a caster beside or behind the camera marks only what its shadow reaches on the screen.
   */
  markBox(x0, y0, z0, x1, y1, z1, m) {
    const P = this.clip;
    for (let i = 0; i < 8; i++) {
      const x = i & 1 ? x1 : x0,
        y = i & 2 ? y1 : y0,
        z = i & 4 ? z1 : z0,
        o = i * 3;
      P[o] = m[0] * x + m[4] * y + m[8] * z + m[12];
      P[o + 1] = m[1] * x + m[5] * y + m[9] * z + m[13];
      P[o + 2] = m[3] * x + m[7] * y + m[11] * z + m[15];
    }
    const B = this.box;
    B[0] = 1e9;
    B[1] = 1e9;
    B[2] = -1e9;
    B[3] = -1e9;
    let any = false;
    for (let i = 0; i < 8; i++) {
      const o = i * 3,
        w = P[o + 2];
      if (w > NEAR) {
        this.addPoint(P[o] / w, P[o + 1] / w);
        any = true;
      }
      for (let bit = 1; bit < 8; bit <<= 1) {
        const j = i | bit;
        if (j === i) continue;
        const q = j * 3,
          wj = P[q + 2];
        if (w > NEAR === wj > NEAR) continue;
        const t = (NEAR - w) / (wj - w);
        this.addPoint((P[o] + (P[q] - P[o]) * t) / NEAR, (P[o + 1] + (P[q + 1] - P[o + 1]) * t) / NEAR);
        any = true;
      }
    }
    if (!any) return true;
    const u0 = B[0] * 0.5 + 0.5,
      v0 = B[1] * 0.5 + 0.5,
      u1 = B[2] * 0.5 + 0.5,
      v1 = B[3] * 0.5 + 0.5;
    if (u1 < 0 || v1 < 0 || u0 > 1 || v0 > 1) return true;
    const c0 = Math.max(0, Math.floor((u0 - 0.004) * COLS)),
      c1 = Math.min(COLS - 1, Math.floor((u1 + 0.004) * COLS));
    const r0 = Math.max(0, Math.floor((v0 - 0.004) * ROWS)),
      r1 = Math.min(ROWS - 1, Math.floor((v1 + 0.004) * ROWS));
    const d = this.dirty;
    for (let row = r0; row <= r1; row++) d.fill(1, row * COLS + c0, row * COLS + c1 + 1);
    return true;
  }

  addPoint(x, y) {
    const B = this.box;
    if (x < B[0]) B[0] = x;
    if (y < B[1]) B[1] = y;
    if (x > B[2]) B[2] = x;
    if (y > B[3]) B[3] = y;
  }

  /** The dirty tiles as rectangles: runs along each row, a run merged into the one below it when they line up. */
  buildRuns() {
    const d = this.dirty,
      R = this.runs;
    let n = 0;
    for (let row = 0; row < ROWS; row++) {
      const start = n;
      let c = 0;
      while (c < COLS) {
        if (!d[row * COLS + c]) {
          c++;
          continue;
        }
        const c0 = c;
        while (c < COLS && d[row * COLS + c]) c++;
        let merged = false;
        for (let k = 0; k < start; k++) {
          const o = k * 4;
          if (R[o] === c0 && R[o + 2] === c && R[o + 3] === row) {
            R[o + 3] = row + 1;
            merged = true;
            break;
          }
        }
        if (!merged) {
          const o = n * 4;
          R[o] = c0;
          R[o + 1] = row;
          R[o + 2] = c;
          R[o + 3] = row + 1;
          n++;
        }
      }
    }
    this.runCount = n;
  }

  /** Draws the bound program's full-screen triangle over each run, in a `w` × `h` target, `pad` pixels wider. */
  draw(gl, w, h, pad) {
    const R = this.runs;
    gl.enable(gl.SCISSOR_TEST);
    for (let i = 0; i < this.runCount; i++) {
      const o = i * 4;
      const x0 = Math.max(0, Math.floor((R[o] * w) / COLS) - pad),
        y0 = Math.max(0, Math.floor((R[o + 1] * h) / ROWS) - pad);
      const x1 = Math.min(w, Math.ceil((R[o + 2] * w) / COLS) + pad),
        y1 = Math.min(h, Math.ceil((R[o + 3] * h) / ROWS) + pad);
      gl.scissor(x0, y0, x1 - x0, y1 - y0);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    gl.disable(gl.SCISSOR_TEST);
  }

  /** The casters and lights of this frame, for the next one's comparison. */
  keepBodies(f) {
    // A loop, not set(subarray()): a subarray is a new view each frame.
    const c = this.casters,
      fc = f.casters;
    for (let i = 0, n = f.casterCount * 4; i < n; i++) c[i] = fc[i];
    this.casterCount = f.casterCount;
    const l = this.lights;
    for (let i = 0; i < f.lightCount; i++) {
      const o = i * 5;
      l[o] = f.lightPos[i * 4];
      l[o + 1] = f.lightPos[i * 4 + 1];
      l[o + 2] = f.lightPos[i * 4 + 2];
      l[o + 3] = f.lightPos[i * 4 + 3];
      l[o + 4] = f.lightCol[i * 3];
    }
    this.lightCount = f.lightCount;
  }

  envSteady(u) {
    const e = this.env;
    let at = 0;
    for (let k = 0; k < ENV_KEYS.length; k++) {
      const v = u[ENV_KEYS[k]];
      for (let i = 0; i < v.length; i++) if (Math.abs(v[i] - e[at++]) > EPS_ENV) return false;
    }
    return true;
  }

  keepEnv(u) {
    const e = this.env;
    let at = 0;
    for (let k = 0; k < ENV_KEYS.length; k++) {
      const v = u[ENV_KEYS[k]];
      for (let i = 0; i < v.length; i++) e[at++] = v[i];
    }
  }

  /** Frames and held frames since the last call, and the share of tiles a held frame redrew. Allocates (debug kit). */
  read() {
    const out = {
      frames: this.frames,
      held: this.heldFrames,
      tileShare: this.heldFrames ? this.tilesDrawn / (this.heldFrames * TILES) : 0,
    };
    this.frames = 0;
    this.heldFrames = 0;
    this.tilesDrawn = 0;
    return out;
  }
}
