// The sun's shadow for the mesh terrain (pass.ts): one shadow map around the player, seen along the sun (keyDir), a
// 32-bit float depth texture that shaders.ts mapShadow reads. It holds the terrain (level-0 patches over the loaded
// window) and the props over the view circle and a margin: their instances drawn along the sun (`propCasters`, P4b), or
// with the props raymarched a march down along the sun to the first prop SDF. It is rebuilt into a second texture a
// quarter at a time (four frames) once the player has moved MOVE m, the sun turned or new chunks came, then the two swap
// (and the held frame is dropped: its shadows changed). A jump or the first frame builds it whole.
// The figures' shadows are not in it: they are spheres, shaded exactly by a loop over them as in the world pass
// (GROUND_FS casterShadow). A frame allocates nothing.
import { WORLD } from '../vendor/config.js';
import { Program } from '../vendor/gfx/gl.js';
import { FULLSCREEN_VS } from '../vendor/gfx/glsl/common.js';
import { drawPatches, PatchSelection, type GroundBounds } from './lod';
import { DEPTH_ONLY_FS, PATCH_QUADS, SHADOW_PROP_MESH_VS, SHADOW_PROPS_FS, SHADOW_TERRAIN_VS } from './shaders';

type Gl = WebGL2RenderingContext;
type Prog = InstanceType<typeof Program>;

/** Layer sizes by Graphics quality. */
const STATIC_SIZE: Record<string, number> = { high: 2048, medium: 1536, low: 1024 };
/** Half the layer's width: the view circle and what the player may walk before the next one is ready. */
const STATIC_REACH = WORLD.VIEW + 16;
/** The player moves this far from the layer's centre: a new one is built. */
const MOVE = 8;
/** ... this far (a teleport, a zone): it is built whole at once. */
const JUMP = 40;
/** The sun turned more than these (cosines): rebuilt over four frames, or at once. */
const SUN_STEP = Math.cos((0.3 * Math.PI) / 180);
const SUN_JUMP = Math.cos((10 * Math.PI) / 180);
/** New chunks rebuild the layer at most once in this many frames (they come two a frame while loading). */
const GEN_FRAMES = 30;
const STRIPS = 4;
/** The layer's ground lies within this of its centre's height (maxY - DROP / 2). */
const DROP = 120;
/** How far towards the sun an occluder still shades (mapShadow's cut, the march's 46 m): props this far past the layer's
 * square cast into it. */
const SHADE_REACH = 46;
/** Half a texel: how much a prop is thickened in the layer (SHADOW_PROP_MESH_VS). */
const GROW = 0.5;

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

/** Moves a frame's origin across the sun onto its texel grid, so that a shadow's edge does not crawl between builds. */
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
  /** Metres a texel (the uniform uShTexel). */
  texel: Float32Array;
  focusX: number;
  focusZ: number;
  sun: Float32Array;
  gen: number;
}

/**
 * The props as meshes (mesh-props/pass.ts): draws the instances within `half` m of (x, z), on a square, that reach into
 * the slab lo < dot(point - o, axis) < hi, with the program in use (SHADOW_PROP_MESH_VS).
 */
export interface PropCasters {
  drawCasters(
    gl: Gl,
    worldTex: unknown,
    p: Prog,
    x: number,
    z: number,
    half: number,
    o: Float32Array,
    axis: Float32Array,
    lo: number,
    hi: number,
  ): void;
}

/** Inputs of a frame the layer needs, besides the renderer's frame. */
export interface ShadowInputs {
  focusX: number;
  focusZ: number;
  /** renderer.u.keyDir: towards the sun (or the moon). */
  sun: Float32Array;
  maxY: number;
  gen: number;
  /** The loaded ground's heights, up to date. */
  bounds: GroundBounds;
}

export class ShadowMaps {
  private readonly gl: Gl;
  readonly terrain: Prog;
  /** The props' programs, made when first needed: the SDF march, or the meshes' (with `propCasters`). */
  private props: Prog | null = null;
  private propMesh: Prog | null = null;
  /** The props as meshes, set for each frame by the pass (pass.ts prepare); null: the SDF march. */
  propCasters: PropCasters | null = null;
  /** What the static layer was built with: a change rebuilds it whole. */
  private castersFor: PropCasters | null = null;
  private front: Layer | null = null;
  private back: Layer | null = null;
  /** The next strip of `back` to draw, -1 when no build is under way. */
  private strip = -1;
  /** The corner of the loaded window when the build began. */
  private windowX = 0;
  private windowZ = 0;
  private sinceBuild = 0;
  private size = 0;
  /** Set when a new layer took over this frame (the caller drops its held frame). */
  swapped = false;
  /** Builds so far (the debug kit). */
  builds = 0;
  private readonly sel = new PatchSelection();
  private readonly patchVao: WebGLVertexArrayObject;
  private readonly noRanges = new Float32Array([1e6, 1e6, 1e6, 1e6]);
  private readonly noLift = new Float32Array([0]);
  private readonly grow = new Float32Array(1);

  constructor(gl: Gl, gridIndex: WebGLBuffer) {
    this.gl = gl;
    this.terrain = new Program(gl, 'mesh:shadow:terrain', SHADOW_TERRAIN_VS, DEPTH_ONLY_FS, {});
    this.terrain.optional = true;
    this.patchVao = gl.createVertexArray()!;
    gl.bindVertexArray(this.patchVao);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gridIndex);
    gl.bindVertexArray(null);
  }

  /** True once the programs for props drawn as meshes (or not) are linked (never waits: KHR_parallel_shader_compile). */
  ready(meshProps: boolean): boolean {
    const a = this.terrain.poll(),
      b = this.propsProgram(meshProps).poll();
    return a && b;
  }

  private propsProgram(meshProps: boolean): Prog {
    const gl = this.gl;
    if (meshProps) {
      if (!this.propMesh) {
        this.propMesh = new Program(gl, 'mesh:shadow:propmesh', SHADOW_PROP_MESH_VS, DEPTH_ONLY_FS, {});
        this.propMesh.optional = true;
      }
      return this.propMesh;
    }
    if (!this.props) {
      this.props = new Program(gl, 'mesh:shadow:props', FULLSCREEN_VS, SHADOW_PROPS_FS, {});
      this.props.optional = true;
    }
    return this.props;
  }

  /** True once a program that the mesh props need failed to compile or link. */
  failed(): boolean {
    return this.terrain.failed !== null || this.propsProgram(true).failed !== null;
  }

  /** Makes both layers' textures for a graphics quality (nothing when they are there). Throws when the GPU cannot. */
  allocate(quality: string): void {
    const size = STATIC_SIZE[quality] ?? 2048;
    if (size === this.size) return;
    this.free(this.front);
    this.free(this.back);
    this.front = this.newLayer(size);
    this.back = this.newLayer(size);
    this.front.gen = -1;
    this.strip = -1;
    this.size = size;
  }

  /** The layer that the shaders read, or null before the first build. */
  get layer(): Layer | null {
    return this.front;
  }

  /** Forgets the layer: the next frame builds it whole (a new world). */
  reset(): void {
    this.strip = -1;
    if (this.front) this.front.gen = -1;
  }

  /**
   * Brings the layer up to date for this frame. `worldTex` is the renderer's (bound to the programs), `applyFrame`
   * its uniform setter. Leaves the framebuffer, viewport, VAO and depth state for the caller to set.
   */
  update(inp: ShadowInputs, quality: string, worldTex: { bind(p: Prog): void }, applyFrame: (p: Prog) => void): void {
    this.swapped = false;
    this.sinceBuild++;
    this.allocate(quality);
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
      while (this.strip >= 0) this.drawStrip(inp.bounds, worldTex, applyFrame);
    } else if (this.strip >= 0) this.drawStrip(inp.bounds, worldTex, applyFrame);
    else if (moved > MOVE || sunDot < SUN_STEP || (inp.gen !== f.gen && this.sinceBuild >= GEN_FRAMES)) {
      this.start(inp);
      this.drawStrip(inp.bounds, worldTex, applyFrame);
    }
  }

  private newLayer(size: number): Layer {
    return {
      ...depthTexture(this.gl, size),
      size,
      frame: newFrame(),
      texel: new Float32Array([(2 * STATIC_REACH) / size]),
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
    // The terrain's patches come from the loaded window (world-textures.js update).
    const N = WORLD.CHUNK,
      T = WORLD.TEX;
    this.windowX = Math.floor(inp.focusX / N + 0.5) * N - T / 2;
    this.windowZ = Math.floor(inp.focusZ / N + 0.5) * N - T / 2;
    this.strip = 0;
    this.sinceBuild = 0;
    this.builds++;
  }

  /** Draws the back layer's next quarter (terrain, then props over it); swaps the layers after the last. */
  private drawStrip(bounds: GroundBounds, worldTex: { bind(p: Prog): void }, applyFrame: (p: Prog) => void): void {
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
    // The strip's slab along the layer's second axis, and a little more: only what reaches into it is drawn.
    const across = 2 / (STRIPS * fr.y[3]!),
      over = 2 * b.texel[0]!,
      lo = this.strip * across - 1 / fr.y[3]! - over,
      hi = lo + across + 2 * over;
    this.sel.grid(this.windowX, this.windowZ, WORLD.TEX, bounds, fr.o, fr.y, lo, hi);
    const t = this.terrain.use();
    applyFrame(t);
    worldTex.bind(t);
    t.set('uRanges', this.noRanges).set('uLift', this.noLift);
    t.set('uBO', fr.o).set('uBX', fr.x).set('uBY', fr.y).set('uBZ', fr.z);
    gl.bindVertexArray(this.patchVao);
    drawPatches(gl, t, this.sel.data, this.sel.count, PATCH_QUADS * PATCH_QUADS * 6, 0);
    const mesh = this.castersFor;
    const p = this.propsProgram(!!mesh).use();
    p.set('uBO', fr.o).set('uBX', fr.x).set('uBY', fr.y).set('uBZ', fr.z);
    if (mesh) {
      this.grow[0] = b.texel[0]! * GROW;
      p.set('uGrow', this.grow);
      mesh.drawCasters(gl, worldTex, p, b.focusX, b.focusZ, STATIC_REACH + SHADE_REACH, fr.o, fr.y, lo, hi);
    } else {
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
}
