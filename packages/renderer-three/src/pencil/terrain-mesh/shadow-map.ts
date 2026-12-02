// The sun's shadow for the mesh terrain (pass.ts): one shadow map around the player, in two layers seen along the sun
// (keyDir), each a 32-bit float depth texture. shaders.ts mapShadow reads them.
//   - STATIC: the terrain (level-0 patches over the loaded window) and the props over the view circle and a margin: a
//     march down along the sun to the first prop SDF, or with the props as meshes (P4b, `propCasters`) their instances
//     drawn along the sun. It is rebuilt into a second
//     texture a quarter at a time (four frames) once the player has moved MOVE m, the sun turned or new chunks came,
//     then the two swap (and the held frame is dropped: its shadows changed). A jump or the first frame builds it whole.
//   - DYNAMIC: the figures' shadow spheres (frame.casters) over CASTER_REACH m around the player, drawn each frame
//     they are there; read by the ground only, as the world pass' casterShadow was. `casterDraws` lets the figure
//     meshes (#338 P1) draw themselves into it instead.
// A frame allocates nothing.
import { RENDER, WORLD } from '../vendor/config.js';
import { Program } from '../vendor/gfx/gl.js';
import { FULLSCREEN_VS } from '../vendor/gfx/glsl/common.js';
import { PatchSelection } from './lod';
import {
  DEPTH_ONLY_FS,
  PATCH_QUADS,
  SHADOW_CASTERS_VS,
  SHADOW_PROP_MESH_VS,
  SHADOW_PROPS_FS,
  SHADOW_TERRAIN_VS,
} from './shaders';

type Gl = WebGL2RenderingContext;
type Prog = InstanceType<typeof Program>;

/** Static layer sizes by Graphics quality. */
const STATIC_SIZE: Record<string, number> = { high: 2048, medium: 1536, low: 1024 };
const DYNAMIC_SIZE = 1024;
/** Half the static layer's width: the view circle and what the player may walk before the next one is ready. */
const STATIC_REACH = WORLD.VIEW + 16;
/** The player moves this far from the static layer's centre: a new one is built. */
const MOVE = 8;
/** ... this far (a teleport, a zone): it is built whole at once. */
const JUMP = 40;
/** The sun turned more than these (cosines): rebuilt over four frames, or at once. */
const SUN_STEP = Math.cos((0.3 * Math.PI) / 180);
const SUN_JUMP = Math.cos((10 * Math.PI) / 180);
/** New chunks rebuild the layer at most once in this many frames (they come two a frame while loading). */
const GEN_FRAMES = 30;
const STRIPS = 4;
/** The static layer's ground lies within this of its centre's height (maxY - DROP / 2). */
const DROP = 120;
const CASTER_REACH = 48;
/** How far towards the sun an occluder still shades (mapShadow's cut, the march's 46 m): props this far past the layer's
 * square cast into it. */
const SHADE_REACH = 46;
/** Sphere slices around and rings down, its points pushed out to hold the true sphere. */
const SEG = 8;
const RINGS = 5;

/** A light-space frame as four vec4 uniforms (shaders.ts mesh-shadow). */
export interface LightFrame {
  o: Float32Array;
  x: Float32Array;
  y: Float32Array;
  z: Float32Array;
}

const newFrame = (): LightFrame => ({
  o: new Float32Array(4),
  x: new Float32Array(4),
  y: new Float32Array(4),
  z: new Float32Array(4),
});

/** Fills `f` for a box `reachX` wide across the sun around (cx, cy, cz), `halfY` m deep, and its depth range. */
function lightFrame(
  f: LightFrame,
  sun: Float32Array,
  cx: number,
  cy: number,
  cz: number,
  reachX: number,
  halfY: number,
  past: number,
): void {
  let lx = sun[0]!,
    ly = Math.max(sun[1]!, 0.02),
    lz = sun[2]!;
  const n = Math.hypot(lx, ly, lz);
  lx /= n;
  ly /= n;
  lz /= n;
  const hl = Math.hypot(lx, lz);
  const hx = hl > 1e-4 ? lx / hl : 1,
    hz = hl > 1e-4 ? lz / hl : 0;
  const ey = ly * reachX + hl * halfY + 2;
  const cTop = hl * reachX + ly * (halfY + WORLD.PROP_HMAX) + past;
  const cBottom = -(hl * reachX + ly * halfY) - 2;
  f.o[0] = cx;
  f.o[1] = cy;
  f.o[2] = cz;
  f.o[3] = cTop;
  f.x[0] = -hz;
  f.x[1] = 0;
  f.x[2] = hx;
  f.x[3] = 1 / reachX;
  f.y[0] = -ly * hx;
  f.y[1] = hl;
  f.y[2] = -ly * hz;
  f.y[3] = 1 / ey;
  f.z[0] = lx;
  f.z[1] = ly;
  f.z[2] = lz;
  f.z[3] = cTop - cBottom;
}

/** Moves a frame's origin across the sun onto its texel grid, so a figure's shadow does not crawl as the player walks. */
function snap(f: LightFrame, size: number): void {
  const o = f.o,
    x = f.x,
    y = f.y;
  const tx = 2 / (x[3]! * size),
    ty = 2 / (y[3]! * size);
  const a = o[0]! * x[0]! + o[1]! * x[1]! + o[2]! * x[2]!;
  const b = o[0]! * y[0]! + o[1]! * y[1]! + o[2]! * y[2]!;
  const da = Math.round(a / tx) * tx - a,
    db = Math.round(b / ty) * ty - b;
  for (let i = 0; i < 3; i++) o[i] = o[i]! + da * x[i]! + db * y[i]!;
}

function depthTexture(gl: Gl, size: number): { tex: WebGLTexture; fbo: WebGLFramebuffer } {
  const tex = gl.createTexture()!;
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.DEPTH_COMPONENT32F, size, size, 0, gl.DEPTH_COMPONENT, gl.FLOAT, null);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  const fbo = gl.createFramebuffer()!;
  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, tex, 0);
  gl.drawBuffers([gl.NONE]);
  gl.readBuffer(gl.NONE);
  const status = gl.checkFramebufferStatus(gl.FRAMEBUFFER);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  if (status !== gl.FRAMEBUFFER_COMPLETE) throw new Error('Shadow map incomplete: 0x' + status.toString(16));
  return { tex, fbo };
}

interface Layer {
  tex: WebGLTexture;
  fbo: WebGLFramebuffer;
  size: number;
  frame: LightFrame;
  /** Metres a texel: (static, dynamic) in the uniform uShTexel. */
  texel: number;
  focusX: number;
  focusZ: number;
  sun: Float32Array;
  gen: number;
}

/**
 * The props as meshes (mesh-props/pass.ts): draws the instances within `half` m of (x, z), on a square, with the
 * program in use (SHADOW_PROP_MESH_VS's attributes); `fill` gathers them anew (a build's first strip).
 */
export interface PropCasters {
  drawCasters(gl: Gl, worldTex: unknown, x: number, z: number, half: number, fill: boolean): void;
}

/** Inputs of a frame the layers need, besides the renderer's frame. */
export interface ShadowInputs {
  focusX: number;
  focusZ: number;
  /** renderer.u.keyDir: towards the sun (or the moon). */
  sun: Float32Array;
  maxY: number;
  gen: number;
}

export class ShadowMaps {
  private readonly gl: Gl;
  readonly terrain: Prog;
  readonly casters: Prog;
  /** The props' programs, made when first needed: the SDF march, or the meshes' (with `propCasters`). */
  private props: Prog | null = null;
  private propMesh: Prog | null = null;
  /** The props as meshes, set for each frame by the pass (pass.ts prepare); null: the SDF march. */
  propCasters: PropCasters | null = null;
  /** What the static layer was built with: a change rebuilds it whole. */
  private castersFor: PropCasters | null = null;
  private front: Layer | null = null;
  private back: Layer | null = null;
  readonly dynamic: Layer;
  /** The next strip of `back` to draw, -1 when no build is under way. */
  private strip = -1;
  private sinceBuild = 0;
  private size = 0;
  /** Set when a new static layer took over this frame (the caller drops its held frame). */
  swapped = false;
  /** Builds so far (the debug kit). */
  builds = 0;
  /** Extra figure drawers into the dynamic layer (#338 P1): called with its frame bound and the depth test on. */
  readonly casterDraws: Array<(gl: Gl, frame: LightFrame) => void> = [];
  private readonly sel = new PatchSelection();
  private readonly patchVao: WebGLVertexArrayObject;
  private readonly patchBuf: WebGLBuffer;
  private readonly sphereVao: WebGLVertexArrayObject;
  private readonly sphereInst: WebGLBuffer;
  private readonly sphereCount: number;
  private dynamicDirty = true;
  private readonly noRanges = new Float32Array([1e6, 1e6, 1e6, 1e6]);
  private readonly noLift = new Float32Array([0]);
  private readonly texels = new Float32Array(2);

  constructor(gl: Gl, gridIndex: WebGLBuffer) {
    this.gl = gl;
    this.terrain = new Program(gl, 'mesh:shadow:terrain', SHADOW_TERRAIN_VS, DEPTH_ONLY_FS, {});
    this.casters = new Program(gl, 'mesh:shadow:casters', SHADOW_CASTERS_VS, DEPTH_ONLY_FS, {});
    this.patchBuf = gl.createBuffer()!;
    this.patchVao = gl.createVertexArray()!;
    gl.bindVertexArray(this.patchVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.patchBuf);
    gl.bufferData(gl.ARRAY_BUFFER, this.sel.data.byteLength, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 16, 0);
    gl.vertexAttribDivisor(0, 1);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gridIndex);
    // The figures' spheres.
    const pos: number[] = [],
      idx: number[] = [];
    const out = 1 / Math.cos(Math.PI / SEG) / Math.cos(Math.PI / (2 * RINGS));
    for (let r = 0; r <= RINGS; r++) {
      const th = (r / RINGS) * Math.PI;
      for (let s = 0; s < SEG; s++) {
        const ph = (s / SEG) * 2 * Math.PI;
        pos.push(Math.sin(th) * Math.cos(ph) * out, Math.cos(th) * out, Math.sin(th) * Math.sin(ph) * out);
      }
    }
    for (let r = 0; r < RINGS; r++)
      for (let s = 0; s < SEG; s++) {
        const a = r * SEG + s,
          b = r * SEG + ((s + 1) % SEG),
          c = a + SEG,
          d = b + SEG;
        idx.push(a, c, b, b, c, d);
      }
    this.sphereCount = idx.length;
    this.sphereVao = gl.createVertexArray()!;
    gl.bindVertexArray(this.sphereVao);
    const vb = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, vb);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(pos), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 12, 0);
    this.sphereInst = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.sphereInst);
    gl.bufferData(gl.ARRAY_BUFFER, RENDER.MAX_CASTERS * 16, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 16, 0);
    gl.vertexAttribDivisor(1, 1);
    const ib = gl.createBuffer();
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(idx), gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    const d = depthTexture(gl, DYNAMIC_SIZE);
    this.dynamic = {
      ...d,
      size: DYNAMIC_SIZE,
      frame: newFrame(),
      texel: (2 * CASTER_REACH) / DYNAMIC_SIZE,
      focusX: 0,
      focusZ: 0,
      sun: new Float32Array(3),
      gen: 0,
    };
  }

  /** True once the programs for props drawn as meshes (or not) are linked (never waits: KHR_parallel_shader_compile). */
  ready(meshProps: boolean): boolean {
    const a = this.terrain.poll(),
      b = this.propsProgram(meshProps).poll(),
      c = this.casters.poll();
    return a && b && c;
  }

  private propsProgram(meshProps: boolean): Prog {
    if (meshProps)
      return (this.propMesh ??= new Program(this.gl, 'mesh:shadow:propmesh', SHADOW_PROP_MESH_VS, DEPTH_ONLY_FS, {}));
    return (this.props ??= new Program(this.gl, 'mesh:shadow:props', FULLSCREEN_VS, SHADOW_PROPS_FS, {}));
  }

  /** The static layer that the shaders read, or null before the first build. */
  get staticLayer(): Layer | null {
    return this.front;
  }

  /** The uniform uShTexel: (static, dynamic) metres a texel. */
  texelSizes(): Float32Array {
    this.texels[0] = this.front?.texel ?? 0.1;
    this.texels[1] = this.dynamic.texel;
    return this.texels;
  }

  /** Forgets the static layer: the next frame builds it whole (a new world). */
  reset(): void {
    this.strip = -1;
    if (this.front) this.front.gen = -1;
  }

  /**
   * Brings both layers up to date for this frame. `worldTex` is the renderer's (bound to the programs), `applyFrame`
   * its uniform setter. Leaves the framebuffer, viewport, VAO and depth state for the caller to set.
   */
  update(
    inp: ShadowInputs,
    quality: string,
    worldTex: { bind(p: Prog): void },
    applyFrame: (p: Prog) => void,
    casters: Float32Array,
    casterCount: number,
  ): void {
    this.swapped = false;
    this.sinceBuild++;
    const size = STATIC_SIZE[quality] ?? 2048;
    if (size !== this.size) {
      this.size = size;
      this.free(this.front);
      this.free(this.back);
      this.front = this.layer(size);
      this.back = this.layer(size);
      this.front.gen = -1;
      this.strip = -1;
    }
    const f = this.front!;
    const dx = inp.focusX - f.focusX,
      dz = inp.focusZ - f.focusZ,
      moved = Math.hypot(dx, dz);
    const sunDot =
      (inp.sun[0]! * f.sun[0]! + inp.sun[1]! * f.sun[1]! + inp.sun[2]! * f.sun[2]!) /
      (Math.hypot(inp.sun[0]!, inp.sun[1]!, inp.sun[2]!) || 1);
    const whole = f.gen < 0 || moved > JUMP || sunDot < SUN_JUMP || this.propCasters !== this.castersFor;
    if (whole) {
      this.start(inp);
      while (this.strip >= 0) this.drawStrip(worldTex, applyFrame);
    } else if (this.strip >= 0) this.drawStrip(worldTex, applyFrame);
    else if (moved > MOVE || sunDot < SUN_STEP || (inp.gen !== f.gen && this.sinceBuild >= GEN_FRAMES)) {
      this.start(inp);
      this.drawStrip(worldTex, applyFrame);
    }
    this.drawDynamic(inp, casters, casterCount);
  }

  private layer(size: number): Layer {
    return {
      ...depthTexture(this.gl, size),
      size,
      frame: newFrame(),
      texel: (2 * STATIC_REACH) / size,
      focusX: 0,
      focusZ: 0,
      sun: new Float32Array(3),
      gen: 0,
    };
  }

  private free(l: Layer | null): void {
    if (!l) return;
    this.gl.deleteTexture(l.tex);
    this.gl.deleteFramebuffer(l.fbo);
  }

  /** Begins a build of the back layer around the player and the sun as they are now. */
  private start(inp: ShadowInputs): void {
    const b = this.back!;
    b.focusX = inp.focusX;
    b.focusZ = inp.focusZ;
    b.sun[0] = inp.sun[0]!;
    b.sun[1] = inp.sun[1]!;
    b.sun[2] = inp.sun[2]!;
    b.gen = inp.gen;
    this.castersFor = this.propCasters;
    lightFrame(b.frame, inp.sun, inp.focusX, inp.maxY - DROP / 2, inp.focusZ, STATIC_REACH, DROP / 2, 50);
    snap(b.frame, b.size);
    // The terrain's patches: the loaded window (world-textures.js update), level 0.
    const N = WORLD.CHUNK,
      T = WORLD.TEX;
    const wx = Math.floor(inp.focusX / N + 0.5) * N - T / 2,
      wz = Math.floor(inp.focusZ / N + 0.5) * N - T / 2;
    this.sel.grid(wx, wz, T);
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.patchBuf);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.sel.data, 0, this.sel.count * 4);
    this.strip = 0;
    this.sinceBuild = 0;
    this.builds++;
  }

  /** Draws the back layer's next quarter (terrain, then props over it); swaps the layers after the last. */
  private drawStrip(worldTex: { bind(p: Prog): void }, applyFrame: (p: Prog) => void): void {
    const gl = this.gl,
      b = this.back!,
      s = b.size,
      h = s / STRIPS,
      y0 = this.strip * h;
    gl.bindFramebuffer(gl.FRAMEBUFFER, b.fbo);
    gl.viewport(0, 0, s, s);
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(0, y0, s, h);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.clearDepth(1);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    const fr = b.frame;
    const t = this.terrain.use();
    applyFrame(t);
    worldTex.bind(t);
    t.set('uRanges', this.noRanges).set('uLift', this.noLift);
    t.set('uBO', fr.o).set('uBX', fr.x).set('uBY', fr.y).set('uBZ', fr.z);
    gl.bindVertexArray(this.patchVao);
    gl.drawElementsInstanced(gl.TRIANGLES, PATCH_QUADS * PATCH_QUADS * 6, gl.UNSIGNED_SHORT, 0, this.sel.count);
    const mesh = this.castersFor;
    const p = this.propsProgram(!!mesh).use();
    p.set('uBO', fr.o).set('uBX', fr.x).set('uBY', fr.y).set('uBZ', fr.z);
    if (mesh) mesh.drawCasters(gl, worldTex, b.focusX, b.focusZ, STATIC_REACH + SHADE_REACH, this.strip === 0);
    else {
      applyFrame(p);
      worldTex.bind(p);
      gl.bindVertexArray(null);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    gl.disable(gl.SCISSOR_TEST);
    gl.disable(gl.DEPTH_TEST);
    if (++this.strip >= STRIPS) {
      this.strip = -1;
      const f = this.front;
      this.front = b;
      this.back = f;
      this.swapped = true;
    }
  }

  private drawDynamic(inp: ShadowInputs, casters: Float32Array, count: number): void {
    const gl = this.gl,
      d = this.dynamic;
    lightFrame(d.frame, inp.sun, inp.focusX, inp.maxY - 20, inp.focusZ, CASTER_REACH, 40, 10);
    snap(d.frame, d.size);
    const drawers = this.casterDraws.length;
    if (count === 0 && drawers === 0 && !this.dynamicDirty) return;
    gl.bindFramebuffer(gl.FRAMEBUFFER, d.fbo);
    gl.viewport(0, 0, d.size, d.size);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.clearDepth(1);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    this.dynamicDirty = count > 0 || drawers > 0;
    if (count > 0) {
      const p = this.casters.use();
      p.set('uBO', d.frame.o).set('uBX', d.frame.x).set('uBY', d.frame.y).set('uBZ', d.frame.z);
      gl.bindVertexArray(this.sphereVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.sphereInst);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, casters, 0, count * 4);
      gl.drawElementsInstanced(gl.TRIANGLES, this.sphereCount, gl.UNSIGNED_SHORT, 0, count);
    }
    for (let i = 0; i < drawers; i++) this.casterDraws[i]!(gl, d.frame);
    gl.disable(gl.DEPTH_TEST);
  }
}
