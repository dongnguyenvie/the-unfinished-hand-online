// The world pass with the terrain as meshes (issue 338 P4a, debug only: PencilView.meshTerrain). It fills the world
// target with what the raymarched world pass (vendor/gfx/passes/world.js) writes, in three steps:
//   1. the sun's shadow layers (shadow-map.ts), before the held frame decides (a new static layer redraws it all);
//   2. the ground: grid patches (lod.ts) shaded where they meet the height field, with their depth in a depth texture;
//   3. props, sky and sea: the prop march, ended at the ground's depth.
// With the props as meshes too (P4b, `frame.meshProps`), steps 2 and 3 change: the ground goes into the world target and
// its depth buffer, then sky and sea (SKY_FS) where no ground is, and the renderer draws the props' meshes after; the
// props cast into the static shadow layer as meshes (shadow-map.ts), and no program marches a prop SDF.
// Water and the sky are the world pass' own code. Until its programs are linked the renderer draws the world pass.
// A frame allocates nothing.
import { WORLD } from '../vendor/config.js';
import { Program, drawFullscreen } from '../vendor/gfx/gl.js';
import { FULLSCREEN_VS } from '../vendor/gfx/glsl/common.js';
import { QUALITY } from '../vendor/gfx/passes/world.js';
import { PatchSelection, RANGES } from './lod';
import { GROUND_FS, GROUND_VS, PATCH_QUADS, PROPS_FS, SKY_FS } from './shaders';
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
}
interface WorldTex {
  maxY: number;
  gen: number;
  world: unknown;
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
  camera: { pos: ArrayLike<number>; tan: ArrayLike<number> };
  casters: Float32Array;
  casterCount: number;
  /** The depth's far end (the world pass' and the props meshes' depth: distance over far). */
  far: number;
  /** The props as meshes (mesh-props/pass.ts), or null: they cast into the static layer and read it. */
  meshProps?: (PropCasters & { shadowMap: PropShadowMap | null }) | null;
}

/** held-frame.js COLS and ROWS: the tiles a run counts in. */
const COLS = 16;
const ROWS = 12;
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

export class MeshWorld {
  private readonly gl: Gl;
  private readonly ground: Prog;
  private readonly props: Record<string, Prog> = {};
  private sky: Prog | null = null;
  readonly shadows: ShadowMaps;
  private readonly sel = new PatchSelection();
  private readonly vao: WebGLVertexArrayObject;
  private readonly inst: WebGLBuffer;
  private fbo: WebGLFramebuffer | null = null;
  private depth: WebGLTexture | null = null;
  private fboFor: WebGLTexture | null = null;
  private fboW = 0;
  private fboH = 0;
  private world: unknown = null;
  private readonly pen = new Float32Array(1);
  private readonly far = new Float32Array(1);
  private readonly wetDepth = new Float32Array(1);
  private propShadow: PropShadowMap | null = null;
  private readonly lift = new Float32Array([1]);
  private readonly sunIn = { focusX: 0, focusZ: 0, sun: new Float32Array(3), maxY: 0, gen: 0 };
  /** Patches drawn last frame (the debug kit). */
  patches = 0;

  constructor(gl: Gl) {
    this.gl = gl;
    this.ground = new Program(gl, 'mesh:ground', GROUND_VS, GROUND_FS, {});
    const ib = gl.createBuffer()!;
    this.inst = gl.createBuffer()!;
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.inst);
    gl.bufferData(gl.ARRAY_BUFFER, this.sel.data.byteLength, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 16, 0);
    gl.vertexAttribDivisor(0, 1);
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
    }
    return p;
  }

  private skyProgram(): Prog {
    return (this.sky ??= new Program(this.gl, 'mesh:sky', FULLSCREEN_VS, SKY_FS, {}));
  }

  /**
   * True once every program the quality needs is linked (never waits). With the props as meshes the prop march is not
   * one of them: only what is asked for is compiled.
   */
  ready(quality: string, meshProps: boolean): boolean {
    const a = this.ground.poll(),
      b = (meshProps ? this.skyProgram() : this.propsProgram(quality)).poll(),
      c = this.shadows.ready(meshProps);
    return a && b && c;
  }

  /** Before the held frame decides: the shadow layers. A new static layer drops the held frame. */
  prepare(host: Host, frame: Frame, worldTex: WorldTex, applyFrame: (p: Prog) => void): void {
    const gl = this.gl;
    if (worldTex.world !== this.world) {
      this.world = worldTex.world;
      this.shadows.reset();
    }
    const s = this.sunIn;
    s.focusX = frame.focus[0]!;
    s.focusZ = frame.focus[2]!;
    s.sun.set(host.u.keyDir);
    s.maxY = worldTex.maxY;
    s.gen = worldTex.gen;
    this.shadows.propCasters = frame.meshProps ?? null;
    this.shadows.update(s, host.quality, worldTex, applyFrame, frame.casters, frame.casterCount);
    if (this.shadows.swapped) host.held.drop();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindVertexArray(host.vao);
  }

  /**
   * The world pass' render (passes/world.js), with `cuts` the held frame's dirty tiles or null (always null with the
   * props as meshes: the renderer holds no frame then).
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
    const st = this.shadows.staticLayer!,
      dy = this.shadows.dynamic;
    if (frame.meshProps) {
      const ps = (this.propShadow ??= { tex: st.tex, frame: st.frame, texel: new Float32Array(1) });
      ps.tex = st.tex;
      ps.frame = st.frame;
      ps.texel[0] = this.shadows.texelSizes()[0]!;
      frame.meshProps.shadowMap = ps;
    }
    this.wetDepth[0] = mesh ? 1 : 0;
    // With the props as meshes their depth test is the world target's: the ground draws into it.
    if (mesh) target.bind();
    else this.bindGround(target);
    // The ground.
    const c = frame.camera.pos,
      maxY = worldTex.maxY;
    this.patches = this.sel.select(c[0]!, c[1]!, c[2]!, frame.focus[0]!, frame.focus[2]!, WORLD.VIEW, maxY - 120, maxY);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.inst);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.sel.data, 0, this.patches * 4);
    const g = this.ground.use();
    applyFrame(g);
    worldTex.bind(g);
    g.set('uCasters', frame.casters).set('uCasterCount', frame.casterCount).set('uPen', this.pen);
    g.set('uRanges', RANGES).set('uLift', this.lift).set('uShTexel', this.shadows.texelSizes());
    g.set('uFar', this.far).set('uWetDepth', this.wetDepth);
    g.tex('uShadowMap', st.tex).set('uShO', st.frame.o).set('uShX', st.frame.x).set('uShY', st.frame.y);
    g.set('uShZ', st.frame.z);
    g.tex('uDynMap', dy.tex).set('uDyO', dy.frame.o).set('uDyX', dy.frame.x).set('uDyY', dy.frame.y);
    g.set('uDyZ', dy.frame.z);
    gl.bindVertexArray(this.vao);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.clearDepth(1);
    if (cuts) {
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
        this.drawPatches();
      }
      gl.disable(gl.SCISSOR_TEST);
    } else {
      gl.clear(gl.DEPTH_BUFFER_BIT);
      this.drawPatches();
    }
    gl.bindVertexArray(host.vao);
    if (mesh) {
      // Sky and sea where the depth test finds no ground (cleared to 1, the sky writes 0.9999).
      const k = this.skyProgram().use();
      applyFrame(k);
      worldTex.bind(k);
      k.set('uFar', this.far);
      drawFullscreen(gl);
      gl.disable(gl.DEPTH_TEST);
      return;
    }
    gl.disable(gl.DEPTH_TEST);
    // Props, sky and sea, into the world target itself (the depth texture is read, so not attached).
    target.bind();
    const p = this.propsProgram(quality).use();
    applyFrame(p);
    worldTex.bind(p);
    p.set('uPen', this.pen).tex('uGroundDepth', this.depth!).set('uShTexel', this.shadows.texelSizes());
    p.set('uFar', this.far);
    p.tex('uShadowMap', st.tex).set('uShO', st.frame.o).set('uShX', st.frame.x).set('uShY', st.frame.y);
    p.set('uShZ', st.frame.z);
    if (cuts) cuts.draw(gl, w, h, 0);
    else drawFullscreen(gl);
  }

  /**
   * The patches' grids with their back faces culled (the fragment writes its depth, so there is no early depth test
   * and every fragment drawn is shaded: a hill's far side was a good part of the pass), then their skirts both ways
   * (a skirt is seen from either side through a crack).
   */
  private drawPatches(): void {
    const gl = this.gl;
    gl.enable(gl.CULL_FACE);
    gl.drawElementsInstanced(gl.TRIANGLES, GRID_INDICES, gl.UNSIGNED_SHORT, 0, this.patches);
    gl.disable(gl.CULL_FACE);
    gl.drawElementsInstanced(
      gl.TRIANGLES,
      ALL_INDICES - GRID_INDICES,
      gl.UNSIGNED_SHORT,
      GRID_INDICES * 2,
      this.patches,
    );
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
