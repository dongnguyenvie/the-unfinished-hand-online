// The world pass with the terrain as meshes (issue 338 P4a). It fills the world target with what the raymarched world
// pass (vendor/gfx/passes/world.js) writes. With the props as meshes too (P4b, `frame.meshProps`), which is how the game
// draws it (PencilView.meshWorld):
//   1. the sun's shadow layer (shadow-map.ts), before the held frame decides (a new layer redraws it all), the props
//      casting into it as meshes;
//   2. the ground into the world target and its depth buffer: grid patches (lod.ts) shaded where they meet the height field;
//   3. sky and sea (SKY_FS) where no ground is; the renderer then draws the props' meshes. No program marches a prop SDF.
// With the props raymarched (a debug flag only: slower, and its prop march takes D3D11 seconds to build) the ground's depth
// goes to a texture, and step 3 is a march of the props that ends at it, sky and sea.
// Water and the sky are the world pass' own code. Until its programs are linked the renderer draws the world pass.
// A held frame (held-frame.js) redraws only its dirty tiles here too: the depth is 0 elsewhere, which nothing passes.
// A frame allocates nothing.
import { WORLD } from '../vendor/config.js';
import { Program, drawFullscreen } from '../vendor/gfx/gl.js';
import { FULLSCREEN_VS } from '../vendor/gfx/glsl/common.js';
import { PencilPair } from '../low-pencil.js';
import { QUALITY } from '../vendor/gfx/passes/world.js';
import { drawPatches, GroundBounds, PatchSelection, RANGES, type ViewRect } from './lod';
import { GROUND_FS, GROUND_VS, PATCH_QUADS, PROPS_FS, SKY_FS, SKY_VS } from './shaders';
import type { PropShadowMap } from '../mesh-props/pass';
import { ShadowMaps, type PropCasters } from './shadow-map';

type Gl = WebGL2RenderingContext;
type Prog = InstanceType<typeof Program>;

/** What the pass reads of the vendored renderer (renderer.js). */
interface Host {
  gl: Gl;
  vao: WebGLVertexArrayObject;
  u: { keyDir: Float32Array };
  held: { drop(): void };
  quality: string;
  /** The world is drawn with the low pencil (renderer.js useLow). */
  low: boolean;
}
interface WorldTex {
  maxY: number;
  gen: number;
  world: { chunk(cx: number, cz: number): { height: Float32Array } };
  slots: ({ cx: number; cz: number } | null)[];
  bind(p: Prog): void;
}
interface Target {
  width: number;
  height: number;
  textures: WebGLTexture[];
  bind(count?: number): void;
}
interface Cuts {
  runs: Int16Array;
  runCount: number;
  draw(gl: Gl, w: number, h: number, pad: number): void;
}
interface Frame {
  focus: ArrayLike<number>;
  camera: ViewRect;
  casters: Float32Array;
  casterCount: number;
  /** The depth's far end (the world pass' and the props meshes' depth: distance over far). */
  far: number;
  /** The props as meshes (mesh-props/pass.ts), or null: they cast into the static layer and read it. */
  meshProps?: (PropCasters & { shadowMap: PropShadowMap | null; readonly rect: Float32Array }) | null;
}

/** held-frame.js COLS and ROWS: the tiles a run counts in. */
const COLS = 16;
const ROWS = 12;
/** The world target's four outputs, as invalidateFramebuffer takes them (gl.COLOR_ATTACHMENT0 and on). */
const COLOURS = [0x8ce0, 0x8ce1, 0x8ce2, 0x8ce3];
/** Every tile of a row (uTiles). */
const WHOLE_ROW = (1 << COLS) - 1;
/** The patches' index buffer: the grid's quads, then the skirt's. */
const GRID_INDICES = PATCH_QUADS * PATCH_QUADS * 6;
const ALL_INDICES = GRID_INDICES + 4 * PATCH_QUADS * 6;

function patchIndices(): Uint16Array {
  const n = PATCH_QUADS + 1,
    idx = new Uint16Array(ALL_INDICES);
  let o = 0;
  for (let z = 0; z < PATCH_QUADS; z++)
    for (let x = 0; x < PATCH_QUADS; x++) {
      const a = z * n + x;
      idx.set([a, a + n, a + 1, a + 1, a + n, a + n + 1], o);
      o += 6;
    }
  // Skirt side s, point i: under the grid's edge point (mesh-patch's order: bottom, right, top, left).
  const edge = (s: number, i: number): number =>
    s === 0 ? i : s === 1 ? i * n + PATCH_QUADS : s === 2 ? PATCH_QUADS * n + i : i * n;
  for (let s = 0; s < 4; s++)
    for (let i = 0; i < PATCH_QUADS; i++) {
      const a0 = edge(s, i),
        a1 = edge(s, i + 1),
        b0 = n * n + s * n + i,
        b1 = b0 + 1;
      idx.set([a0, b0, a1, a1, b0, b1], o);
      o += 6;
    }
  return idx;
}

/** The first pixel of tile `c` of `n` across `size`: the shader's `floor(pixel centre * n / size)`, exactly. */
const edge = (c: number, size: number, n: number): number => Math.ceil((c * size) / n - 0.5);

export class MeshWorld {
  private readonly gl: Gl;
  /** With the low pencil at Graphics Low (low-pencil.js), and without. */
  private readonly ground: PencilPair;
  private readonly props: Record<string, Prog> = {};
  private readonly sky: PencilPair;
  readonly shadows: ShadowMaps;
  private readonly sel = new PatchSelection();
  private readonly bounds = new GroundBounds();
  /** The part of the picture this frame draws (a held frame's dirty tiles lie in it): left, right, bottom, top, -1 to 1. */
  private readonly rect = new Float32Array(4);
  private readonly vao: WebGLVertexArrayObject;
  private fbo: WebGLFramebuffer | null = null;
  private depth: WebGLTexture | null = null;
  private fboFor: WebGLTexture | null = null;
  private fboW = 0;
  private fboH = 0;
  private world: unknown = null;
  private readonly pen = new Float32Array(1);
  private readonly far = new Float32Array(1);
  private readonly wetDepth = new Float32Array(1);
  private readonly tiles = new Int32Array(ROWS);
  private readonly tileOf = new Float32Array(2);
  private propShadow: PropShadowMap | null = null;
  private readonly lift = new Float32Array([1]);
  private readonly sunIn = {
    focusX: 0,
    focusZ: 0,
    sun: new Float32Array(3),
    maxY: 0,
    gen: 0,
    bounds: this.bounds,
  };
  /** Patches drawn last frame (the debug kit). */
  patches = 0;

  constructor(gl: Gl) {
    this.gl = gl;
    const pair = (name: string, vs: string, fs: string): PencilPair =>
      new PencilPair((low: boolean): Prog => {
        const p = new Program(gl, low ? name + ':low' : name, vs, fs, low ? { LOW_PENCIL: 1 } : {});
        p.optional = true;
        return p;
      });
    this.ground = pair('mesh:ground', GROUND_VS, GROUND_FS);
    this.sky = pair('mesh:sky', SKY_VS, SKY_FS);
    const ib = gl.createBuffer()!;
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, patchIndices(), gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    this.shadows = new ShadowMaps(gl, ib);
  }

  private propsProgram(quality: string): Prog {
    let p = this.props[quality];
    if (!p) {
      const d = (QUALITY as Record<string, object>)[quality] ?? QUALITY.high;
      p = this.props[quality] = new Program(this.gl, 'mesh:props:' + quality, FULLSCREEN_VS, PROPS_FS, d);
      p.optional = true;
    }
    return p;
  }

  /**
   * True once every program the quality needs is linked (never waits). With the props as meshes the prop march is not
   * one of them: only what is asked for is compiled. `low`: in the low pencil's form (low-pencil.js).
   */
  ready(quality: string, meshProps: boolean, low: boolean): boolean {
    const a = (this.ground.form(low) as Prog).poll(),
      b = (meshProps ? (this.sky.form(low) as Prog) : this.propsProgram(quality)).poll(),
      c = this.shadows.ready(meshProps);
    return a && b && c;
  }

  /** True once a program that the mesh world (with mesh props) needs failed to compile or link. */
  failed(low: boolean): boolean {
    const g = this.ground.form(low) as Prog,
      s = this.sky.form(low) as Prog;
    return g.failed !== null || s.failed !== null || this.shadows.failed();
  }

  /** Makes the shadow map's textures ahead of the first frame. Throws when the GPU cannot. */
  allocate(quality: string): void {
    this.shadows.allocate(quality);
  }

  /** Before the held frame decides: the shadow layer. A new one drops the held frame. */
  prepare(host: Host, frame: Frame, worldTex: WorldTex, applyFrame: (p: Prog) => void): void {
    const gl = this.gl;
    if (worldTex.world !== this.world) {
      this.world = worldTex.world;
      this.shadows.reset();
    }
    this.bounds.update(worldTex);
    const s = this.sunIn;
    s.focusX = frame.focus[0]!;
    s.focusZ = frame.focus[2]!;
    s.sun.set(host.u.keyDir);
    s.maxY = worldTex.maxY;
    s.gen = worldTex.gen;
    this.shadows.propCasters = frame.meshProps ?? null;
    this.shadows.update(s, host.quality, worldTex, applyFrame);
    if (this.shadows.swapped) host.held.drop();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindVertexArray(host.vao);
  }

  /**
   * The world pass' render (passes/world.js), with `cuts` the held frame's dirty tiles or null.
   */
  render(
    host: Host,
    target: Target,
    frame: Frame,
    worldTex: WorldTex,
    applyFrame: (p: Prog) => void,
    quality: string,
    cuts: Cuts | null,
  ): void {
    const gl = this.gl,
      w = target.width,
      h = target.height;
    gl.disable(gl.BLEND);
    this.pen[0] = ((2 * frame.camera.tan[1]!) / h) * 1.3;
    this.far[0] = frame.far;
    const mesh = !!frame.meshProps;
    const st = this.shadows.layer!;
    if (frame.meshProps) {
      const ps = (this.propShadow ??= { tex: st.tex, frame: st.frame, texel: st.texel });
      ps.tex = st.tex;
      ps.frame = st.frame;
      ps.texel = st.texel;
      frame.meshProps.shadowMap = ps;
    }
    this.wetDepth[0] = mesh ? 1 : 0;
    // With the props as meshes their depth test is the world target's: the ground draws into it.
    if (mesh) {
      target.bind();
      // A whole frame covers every pixel (ground, then sky and sea): a tiled GPU need not read the last one back first.
      if (host.low && !cuts) gl.invalidateFramebuffer(gl.FRAMEBUFFER, COLOURS);
    } else this.bindGround(target);
    // The ground.
    const maxY = worldTex.maxY,
      f = frame.focus;
    this.frameRect(cuts);
    frame.meshProps?.rect.set(this.rect);
    this.patches = this.sel.select(frame.camera, this.rect, this.bounds, f[0]!, f[2]!, WORLD.VIEW, maxY - 120, maxY);
    const ground = this.ground.form(host.low) as Prog,
      g = ground.use();
    applyFrame(g);
    worldTex.bind(g);
    g.set('uCasters', frame.casters).set('uCasterCount', frame.casterCount).set('uPen', this.pen);
    g.set('uRanges', RANGES).set('uLift', this.lift).set('uShTexel', st.texel);
    g.set('uFar', this.far).set('uWetDepth', this.wetDepth);
    this.tileOf[0] = COLS / w;
    this.tileOf[1] = ROWS / h;
    this.maskTiles(mesh ? cuts : null);
    g.set('uTiles', this.tiles).set('uTileOf', this.tileOf);
    g.tex('uShadowMap', st.tex).set('uShO', st.frame.o).set('uShX', st.frame.x).set('uShY', st.frame.y);
    g.set('uShZ', st.frame.z);
    gl.bindVertexArray(this.vao);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.clearDepth(1);
    if (mesh && cuts) {
      // The dirty tiles' depth cleared, the rest 0: the ground (masked by uTiles, its depth comes from the fragment), the
      // sky and the props draw in the dirty tiles alone.
      const R = cuts.runs;
      gl.clearDepth(0);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      gl.clearDepth(1);
      gl.enable(gl.SCISSOR_TEST);
      let top = 0,
        bottom = h;
      for (let i = 0; i < cuts.runCount; i++) {
        const o = i * 4;
        const x0 = edge(R[o]!, w, COLS),
          y0 = edge(R[o + 1]!, h, ROWS),
          y1 = edge(R[o + 3]!, h, ROWS);
        gl.scissor(x0, y0, edge(R[o + 2]!, w, COLS) - x0, y1 - y0);
        gl.clear(gl.DEPTH_BUFFER_BIT);
        bottom = Math.min(bottom, y0);
        top = Math.max(top, y1);
      }
      gl.scissor(0, bottom, w, Math.max(0, top - bottom));
      this.drawPatches(ground);
    } else if (cuts) {
      const R = cuts.runs;
      gl.enable(gl.SCISSOR_TEST);
      for (let i = 0; i < cuts.runCount; i++) {
        const o = i * 4;
        const x0 = Math.floor((R[o]! * w) / COLS),
          y0 = Math.floor((R[o + 1]! * h) / ROWS);
        const x1 = Math.ceil((R[o + 2]! * w) / COLS),
          y1 = Math.ceil((R[o + 3]! * h) / ROWS);
        gl.scissor(x0, y0, x1 - x0, y1 - y0);
        gl.clear(gl.DEPTH_BUFFER_BIT);
        this.drawPatches(ground);
      }
      gl.disable(gl.SCISSOR_TEST);
    } else {
      gl.clear(gl.DEPTH_BUFFER_BIT);
      this.drawPatches(ground);
    }
    gl.bindVertexArray(host.vao);
    if (mesh) {
      // Sky and sea where no ground is: the depth is still 1 there (0 in the tiles a held frame keeps).
      const k = (this.sky.form(host.low) as Prog).use();
      applyFrame(k);
      worldTex.bind(k);
      gl.depthFunc(gl.LEQUAL);
      gl.depthMask(false);
      drawFullscreen(gl);
      gl.depthMask(true);
      gl.depthFunc(gl.LESS);
      if (cuts) gl.disable(gl.SCISSOR_TEST);
      gl.disable(gl.DEPTH_TEST);
      return;
    }
    gl.disable(gl.DEPTH_TEST);
    // Props, sky and sea, into the world target itself (the depth texture is read, so not attached).
    target.bind();
    const p = this.propsProgram(quality).use();
    applyFrame(p);
    worldTex.bind(p);
    p.set('uPen', this.pen).tex('uGroundDepth', this.depth!).set('uShTexel', st.texel);
    p.set('uFar', this.far);
    p.tex('uShadowMap', st.tex).set('uShO', st.frame.o).set('uShX', st.frame.x).set('uShY', st.frame.y);
    p.set('uShZ', st.frame.z);
    if (cuts) cuts.draw(gl, w, h, 0);
    else drawFullscreen(gl);
  }

  /** The box round a held frame's dirty tiles, a little wider (a tile's edge is a pixel's), or the whole picture. */
  private frameRect(cuts: Cuts | null): void {
    const r = this.rect;
    if (!cuts) {
      r[0] = r[2] = -1;
      r[1] = r[3] = 1;
      return;
    }
    r[0] = r[2] = 1;
    r[1] = r[3] = -1;
    const R = cuts.runs;
    for (let i = 0; i < cuts.runCount; i++) {
      const o = i * 4;
      r[0] = Math.min(r[0], (2 * R[o]!) / COLS - 1.01);
      r[1] = Math.max(r[1], (2 * R[o + 2]!) / COLS - 0.99);
      r[2] = Math.min(r[2], (2 * R[o + 1]!) / ROWS - 1.01);
      r[3] = Math.max(r[3], (2 * R[o + 3]!) / ROWS - 0.99);
    }
  }

  /** The tiles the ground is drawn in: a held frame's dirty ones, or all. */
  private maskTiles(cuts: Cuts | null): void {
    const t = this.tiles;
    if (!cuts) {
      t.fill(WHOLE_ROW);
      return;
    }
    t.fill(0);
    const R = cuts.runs;
    for (let i = 0; i < cuts.runCount; i++) {
      const o = i * 4;
      const bits = (1 << R[o + 2]!) - (1 << R[o]!);
      for (let row = R[o + 1]!; row < R[o + 3]!; row++) t[row]! |= bits;
    }
  }

  /**
   * The patches' grids with their back faces culled (the fragment writes its depth, so there is no early depth test
   * and every fragment drawn is shaded: a hill's far side was a good part of the pass), then their skirts both ways
   * (a skirt is seen from either side through a crack).
   */
  private drawPatches(p: Prog): void {
    const gl = this.gl,
      d = this.sel.data,
      n = this.patches;
    gl.enable(gl.CULL_FACE);
    drawPatches(gl, p, d, n, GRID_INDICES, 0);
    gl.disable(gl.CULL_FACE);
    drawPatches(gl, p, d, n, ALL_INDICES - GRID_INDICES, GRID_INDICES);
  }

  /** Binds the world target's four outputs with the pass' depth texture (made again when the target is). */
  private bindGround(target: Target): void {
    const gl = this.gl,
      w = target.width,
      h = target.height;
    if (!this.fbo || this.fboFor !== target.textures[0] || this.fboW !== w || this.fboH !== h) {
      if (this.fbo) gl.deleteFramebuffer(this.fbo);
      if (this.depth) gl.deleteTexture(this.depth);
      this.fboFor = target.textures[0]!;
      this.fboW = w;
      this.fboH = h;
      const d = (this.depth = gl.createTexture()!);
      gl.bindTexture(gl.TEXTURE_2D, d);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.DEPTH_COMPONENT32F, w, h, 0, gl.DEPTH_COMPONENT, gl.FLOAT, null);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const f = (this.fbo = gl.createFramebuffer()!);
      gl.bindFramebuffer(gl.FRAMEBUFFER, f);
      for (let i = 0; i < 4; i++)
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, target.textures[i]!, 0);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, d, 0);
      gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1, gl.COLOR_ATTACHMENT2, gl.COLOR_ATTACHMENT3]);
      const status = gl.checkFramebufferStatus(gl.FRAMEBUFFER);
      if (status !== gl.FRAMEBUFFER_COMPLETE)
        throw new Error('Mesh terrain target incomplete: 0x' + status.toString(16));
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.viewport(0, 0, w, h);
  }

  /** The GPU objects, when the flag is turned off. */
  dispose(): void {
    const gl = this.gl;
    if (this.fbo) gl.deleteFramebuffer(this.fbo);
    if (this.depth) gl.deleteTexture(this.depth);
    this.fbo = null;
    this.depth = null;
  }
}
