// Draws the world's props as instanced meshes (issue 338, P4b), after the raymarched ground and into the same target, so
// the post passes (the ink above all) cannot tell them from marched props: a mesh writes what the world pass writes for
// a prop (its sheet, normal, distance and id, the shade, ink and kind marks, the paper's albedo and cover), painted by
// the same `mat_*` functions (shade.ts) and lit by the same `lightSurf`. Debug-only today: `PencilView.setMeshProps`.
//
// Where the pictures differ from the marched props (docs/performance.md, P4b): the sun's shadow on a prop comes from the
// terrain only (no prop, no self shadow), unless the mesh terrain (P4a) is on too: then from its shadow map (`shadowMap`,
// the props casting into it as meshes: drawCasters), as the ground's does. The ink is the post pass' (no hull), a vertex
// carries one material (the SDF's, at the vertex), and the animated props (flames, sails, orbs) stand at rest.
//
// A frame allocates nothing: instances go into arrays that only grow, one batch for each kind, variant and level of
// detail; the batches' meshes are made when a file is added.
import { WORLD } from '../vendor/config.js';
import { Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import '../vendor/gfx/glsl/pencil.js';
import { QUALITY } from '../vendor/gfx/passes/world.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import '../terrain-mesh/shadow-chunk';
import { pickVariant, PROP_VERTEX_FLOATS, readBakedProp, type BakedProp } from '../baked/props';
import './shade';

/** [amplitude, frequency, from y, kind (0 linear above, 1 smooth step, 2 hanging below), x, z] of the SDFs' sway. */
const SWAY: Record<string, readonly number[]> = {
  tree: [0.035, 1.2, 1.2, 0, 0.8, 0.5],
  pine: [0.02, 1.1, 1.0, 0, 0.7, 0.4],
  bush: [0.02, 1.6, 0.0, 0, 1, 1],
  palm: [0.04, 1.3, 2.5, 1, -1, -1],
  birch: [0.03, 1.3, 1.5, 0, 0.8, 0.5],
  willow: [0.04, 1.1, 2.3, 2, 1, 1],
};

/** Instance floats: base (3) and scale, then turn, seed, palette and a spare. */
const INSTANCE_FLOATS = 8;
const CN = WORLD.CHUNK / WORLD.CELL;
const SLOTS = WORLD.TEX / WORLD.CHUNK;
const TAU = Math.PI * 2;
/** How far a level of detail may stray from the surface, as a share of the prop's size (bake-props.mjs SETTINGS.lod). */
const LOD_ERROR = [0, 0.008, 0.022];
/** Pixels of error a level may show. */
const LOD_PIXELS = 1.2;

const VS = glsl`
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec2 aInfo;
layout(location = 3) in vec4 iPosScale;
layout(location = 4) in vec4 iMisc;
uniform mat4 uViewProj;
uniform float uFar;
uniform vec4 uSwayA;
uniform vec2 uSwayB;
out vec3 vWorld, vLocal, vNormal;
out float vOpen;
flat out float vMat;
flat out vec4 vPosScale, vMisc;

#include <common>
#include <frame>

invariant gl_Position;

void main() {
  vec3 q = aPos;
  if (uSwayA.x > 0.0) {
    // The SDF samples at q + offset, so the shape moves by minus that.
    float w = uSwayA.x * sin(uTime * uSwayA.y + iMisc.y * 30.0);
    float k = uSwayA.w < 0.5 ? max(q.y - uSwayA.z, 0.0)
            : uSwayA.w < 1.5 ? smoothstep(uSwayA.z - 0.4, uSwayA.z + 0.4, q.y)
            : max(uSwayA.z - q.y, 0.0);
    if (uSwayA.w > 1.5) w = uSwayA.x * sin(uTime * uSwayA.y + iMisc.y * 30.0 + q.y * 1.5);
    q.xz -= w * k * uSwayB;
  }
  float c = cos(iMisc.x), s = sin(iMisc.x);
  mat2 back = transpose(mat2(c, -s, s, c));
  vec3 world = iPosScale.xyz + vec3(back * (q.xz * iPosScale.w), q.y * iPosScale.w).xzy;
  vWorld = world;
  vLocal = aPos;
  vNormal = aNormal;
  vOpen = aInfo.y;
  vMat = aInfo.x;
  vPosScale = iPosScale;
  vMisc = iMisc;
  gl_Position = uViewProj * vec4(world, 1.0);
  // The depth the world pass writes (the distance over far), set here so that hidden fragments are rejected before they
  // are shaded: the gear pass' way (gear/pass.ts).
  gl_Position.z = (clamp(length(world - uCamPos) / uFar, 0.0, 0.9999) * 2.0 - 1.0) * gl_Position.w;
}
`;

const FS = glsl`
in vec3 vWorld, vLocal, vNormal;
in float vOpen;
flat in float vMat;
flat in vec4 vPosScale, vMisc;
layout(location = 0) out vec4 oSheet;
layout(location = 1) out vec4 oGbuf;
layout(location = 2) out vec4 oMark;
layout(location = 3) out vec4 oLay;
uniform float uDepthOnly, uPen;
uniform vec2 uSize;
uniform int uType;
uniform vec3 uRockCol;
uniform vec3 uLeafPal[12];
uniform vec4 uReveal;
float gSnow = 0.0;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
#include <props-shade>
#include <mesh-shadow>

// SHADOW_MAP: the mesh terrain's static shadow layer (terrain-mesh/shadow-map.ts), in place of groundShadow's march.
uniform sampler2D uShadowMap;
uniform vec4 uShO, uShX, uShY, uShZ;
uniform float uShTexel;

// The terrain half of the world's chunk of the same name (passes/glsl/terrain.js): the ground's height and its shadow,
// without the props.
uniform sampler2D uHeightTex;
uniform sampler2D uColorTex;
uniform sampler2D uMatTex;
uniform float uMaxY;
const float INV_T = 1.0 / WORLD_TEX;
float hAt(vec2 xz) { return textureLod(uHeightTex, (xz + 0.5) * INV_T, 0.0).r; }

float groundShadow(vec3 p, vec3 L) {
  float res = 1.0, t = 0.1;
  for (int i = 0; i < SHADOW_STEPS; i++) {
    vec3 q = p + L * t;
    float above = q.y - hAt(q.xz);
    if (above < -0.03) return 0.0;
    float d = above * 0.6 + 0.06;
    if (t > 1.5) res = min(res, 16.0 * above / t);
    t += clamp(d, 0.07, 5.0);
    if (res < 0.02 || q.y > uMaxY || t > 46.0) break;
  }
  return saturate(res);
}

float cloudShadow(vec2 xz) {
  float d = fbm(xz * 0.011 + uWind * uTime * 0.02);
  float edge = 0.66 - uCloud * 0.3;
  return 1.0 - 0.3 * smoothstep(edge - 0.08, edge + 0.08, d) * (1.0 - uNight * 0.6);
}

// As passes/world.js lightSurf.
void lightSurf(inout Surf s, vec3 p, vec3 N, float shadow, float ao, out float shade) {
  shade = shadeAmount(s, N, shadow, ao * s.occ);
  float facing = smoothstep(0.55, 0.95, dot(N, uSunDir)) * (1.0 - shade);
  s.cover *= 1.0 - 0.28 * facing;
  float pool = lightPool(p, N);
  s.cover *= (1.0 - 0.88 * max(pool, s.glow));
  shade *= (1.0 - max(pool, s.glow));
  s.albedo = mix(s.albedo, nightPencil(s.albedo), uNight * (1.0 - pool));
  s.cover = mix(s.cover, min(1.0, s.cover * 1.22 + 0.08 * step(0.02, s.cover)), uNight * (1.0 - pool) * (1.0 - s.glow));
}

void main() {
  float dist = length(vWorld - uCamPos);
  vec2 uv = gl_FragCoord.xy / uSize;
  // The hero's reveal: a prop that is see-through lets the figure show (the world pass' gReveal).
  vec2 fromHero = (uv * 2.0 - 1.0 - uReveal.xy) * vec2(uTanFov.x / uTanFov.y, 1.0);
  if (length(fromHero) < uReveal.z * (0.86 + 0.28 * vnoise(uv * 26.0)) && dist < uReveal.w - 0.7 && propSeeThrough(uType, vMat)) discard;
  if (uDepthOnly > 0.5) {
    oSheet = vec4(0.0); oGbuf = vec4(0.0); oMark = vec4(0.0); oLay = vec4(0.0);
    return;
  }
  Prop pr;
  pr.type = uType; pr.base = vPosScale.xyz; pr.rot = vMisc.x; pr.scale = vPosScale.w; pr.seed = vMisc.y; pr.pal = vMisc.z;
  vec3 p = vWorld;
  vec3 q = vLocal;
  gPen = max(dist * uPen, 0.004);
  Surf s = newSurf();
  vec2 buv = (pr.base.xz + 0.5) * INV_T;
  vec4 bm = textureLod(uMatTex, buv, 0.0);
  gSnow = bm.b;
  propMat(q, vMat, pr, s);
  vec3 n = normalize(vNormal);
  if (s.leafy > 0.5) {
    vec3 j = vec3(vnoise3(q * 2.6 + 1.7), vnoise3(q * 2.6 + 5.3), vnoise3(q * 2.6 + 9.1)) - 0.5;
    n = normalize(n + j * 1.1 + vec3(0.0, 0.22, 0.0));
  }
  if (s.moss > 0.0) {
    float mossy = smoothstep(0.55, 0.8, n.y) * s.moss * max(bm.r, bm.b);
    s.albedo = mix(s.albedo, mix(textureLod(uColorTex, buv, 0.0).rgb, P_SAGE, 0.3), mossy);
  }
  mat2 back = transpose(rot2(pr.rot));
  vec3 N = vec3(back * n.xz, n.y).xzy;
  float ao = (0.6 + 0.4 * saturate(q.y * 0.5)) * mix(0.5, 1.0, vOpen);
  float kind = s.soft;
  float id = 0.1 + 0.9 * hash12(floor(pr.base.xz * 2.0 + 0.5));
  vec3 stand = pr.base + vec3(0.0, 1.5 * pr.scale, 0.0) - uCamPos;
  vec2 sheet = max(vec2(dot(stand, uPaperFwd), dot(stand, uPaperFwdB)), vec2(1.0));
  float shade = 0.0;
  bool faded = length(p.xz - uFocus.xz) >= VIEW_DIST * 0.97;
  float sh = 1.0;
  if (!faded) {
#if SHADOW_MAP
    sh = mapShadow(uShadowMap, uShO, uShX, uShY, uShZ, p + N * 0.08, N, uShTexel, vec2(0.15, 0.45), 11.0, false);
#else
    sh = groundShadow(p + N * 0.08, uSunDir);
#endif
    gSun = cloudShadow(p.xz);
  }
  lightSurf(s, p, N, sh, ao, shade);
  float thin = 1.0 - 0.42 * smoothstep(26.0, 100.0, dist);
  float edge = 1.0 - smoothstep(VIEW_DIST * 0.66, VIEW_DIST * 0.97, length(p.xz - uFocus.xz));
  s.cover *= thin * edge;
  shade *= thin * edge;
  s.ink *= mix(1.0, 0.55, smoothstep(26.0, 100.0, dist)) * edge;
  id = edge < 0.03 ? -1.0 : id;
  oLay = vec4(s.albedo, s.cover);
  oGbuf = vec4(octEncode(N), dist, id);
  oMark = vec4(shade, s.ink, 0.0, kind);
  oSheet = vec4(sheet, 0.0, 1.0);
}
`;

/** One kind's meshes for one variant and level, and the instances of this frame. */
interface Batch {
  vao: WebGLVertexArrayObject;
  vertices: WebGLBuffer;
  elements: WebGLBuffer;
  buffer: WebGLBuffer;
  /** Bytes of `buffer`'s store. */
  capacity: number;
  data: Float32Array;
  count: number;
  indices: number;
  triangles: number;
  /** The world's prop type, and the element type of the indices. */
  type: number;
  indexType: number;
}

interface Kind {
  prop: BakedProp;
  sway: Float32Array;
  swayDir: Float32Array;
  /** `batches[variant][level]`. */
  batches: Batch[][];
  /** `casters[variant]`: the sun's shadow map's (drawCasters), at level 1, with instances of their own. */
  casters: Batch[];
}

type Frame = {
  camera: {
    viewProj: Float32Array;
    pos: ArrayLike<number>;
    right: ArrayLike<number>;
    up: ArrayLike<number>;
    fwd: ArrayLike<number>;
    tan: ArrayLike<number>;
  };
  focus: ArrayLike<number>;
  far: number;
};
type WorldTex = {
  slots: ({ cx: number; cz: number } | null)[];
  world: { chunk(cx: number, cz: number): { propsA: Float32Array; propsB: Uint8Array } };
  bind(p: Program): void;
};
type Target = { width: number; height: number; bind(): void };
/** The level the shadow map draws (its texels are coarser than the view's pixels). */
const CASTER_LEVEL = 1;

/** A shadow layer as the mesh terrain's pass hands it over (terrain-mesh/shadow-map.ts). */
export interface PropShadowMap {
  tex: WebGLTexture;
  frame: { o: Float32Array; x: Float32Array; y: Float32Array; z: Float32Array };
  /** Its texel's size in metres (one float). */
  texel: Float32Array;
}

export interface MeshPropStats {
  /** Kinds loaded, instances and draw calls of the last frame, and the triangles drawn. */
  kinds: number;
  instances: number;
  draws: number;
  triangles: number;
}

export class MeshPropsPass {
  private readonly gl: WebGL2RenderingContext;
  private readonly programs = new Map<string, Program>();
  /** By the world's prop type. */
  private readonly kinds: (Kind | undefined)[] = [];
  private readonly active: Batch[] = [];
  private activeCount = 0;
  private readonly casting: Batch[] = [];
  private castingCount = 0;
  private readonly far = new Float32Array(1);
  private readonly pen = new Float32Array(1);
  private readonly size = new Float32Array(2);
  private readonly kindsList: Kind[] = [];
  readonly stats: MeshPropStats = { kinds: 0, instances: 0, draws: 0, triangles: 0 };
  /** The sun's shadow layer to read in this frame's draw (set by the mesh terrain's pass before it, then cleared). */
  shadowMap: PropShadowMap | null = null;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
  }

  /**
   * Starts compiling the program of a graphics quality (it links in the background, issue 119); `map`: the one that reads
   * the mesh terrain's shadow map.
   */
  warm(quality: string, map = false): Program {
    const key = map ? quality + ':map' : quality;
    let p = this.programs.get(key);
    if (!p) {
      const defines = { SHADOW_STEPS: QUALITY[quality as keyof typeof QUALITY].SHADOW_STEPS, SHADOW_MAP: map ? 1 : 0 };
      p = new Program(this.gl, `props:${key}`, VS, FS, defines) as Program;
      this.programs.set(key, p);
    }
    return p;
  }

  /** True once the program of `quality` is linked and a prop file is loaded. */
  ready(quality: string): boolean {
    return this.kindsList.length > 0 && this.warm(quality).poll();
  }

  /** Reads the files of a bake (`pnpm bake:props`) from `base` and makes their meshes. */
  async load(base: string): Promise<void> {
    const manifest = (await (await fetch(`${base}manifest.json`)).json()) as { kinds: { id: string }[] };
    await Promise.all(
      manifest.kinds.map(async (k) => {
        const data = await (await fetch(`${base}${k.id}.glb`)).arrayBuffer();
        this.add(await readBakedProp(data));
      }),
    );
  }

  /** Makes the GPU meshes of a baked prop. */
  add(prop: BakedProp): void {
    const gl = this.gl;
    gl.bindVertexArray(null);
    const sway = SWAY[prop.id];
    const kind: Kind = {
      prop,
      sway: new Float32Array(sway ? [sway[0]!, sway[1]!, sway[2]!, sway[3]!] : [0, 0, 0, 0]),
      swayDir: new Float32Array(sway ? [sway[4]!, sway[5]!] : [0, 0]),
      batches: [],
      casters: [],
    };
    for (const levels of prop.meshes) {
      const row = levels.map((mesh) => {
        const vertices = gl.createBuffer()!;
        gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
        gl.bufferData(gl.ARRAY_BUFFER, mesh.vertices, gl.STATIC_DRAW);
        const elements = gl.createBuffer()!;
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, elements);
        gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, mesh.indices, gl.STATIC_DRAW);
        return this.batch(vertices, elements, mesh.indices, prop.type);
      });
      kind.batches.push(row);
      const at = Math.min(CASTER_LEVEL, row.length - 1);
      kind.casters.push(this.batch(row[at]!.vertices, row[at]!.elements, levels[at]!.indices, prop.type));
    }
    this.kinds[prop.type] = kind;
    this.kindsList.push(kind);
    this.stats.kinds = this.kindsList.length;
  }

  /** A batch on a mesh's buffers, with an instance buffer of its own. */
  private batch(vertices: WebGLBuffer, elements: WebGLBuffer, indices: Uint16Array | Uint32Array, type: number): Batch {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
    const stride = PROP_VERTEX_FLOATS * 4;
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, stride, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, stride, 12);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 2, gl.FLOAT, false, stride, 24);
    const buffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    for (let i = 0; i < 2; i++) {
      gl.enableVertexAttribArray(3 + i);
      gl.vertexAttribPointer(3 + i, 4, gl.FLOAT, false, INSTANCE_FLOATS * 4, i * 16);
      gl.vertexAttribDivisor(3 + i, 1);
    }
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, elements);
    gl.bindVertexArray(null);
    return {
      vao,
      vertices,
      elements,
      buffer,
      capacity: 0,
      data: new Float32Array(INSTANCE_FLOATS * 16),
      count: 0,
      indices: indices.length,
      triangles: indices.length / 3,
      type,
      indexType: indices instanceof Uint32Array ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT,
    };
  }

  /**
   * The sun's shadow map's casters (terrain-mesh/shadow-map.ts, its static layer): the loaded chunks' props within
   * `half` m of (x, z) on a square, at rest, drawn with the program in use (SHADOW_PROP_MESH_VS). `fill` gathers and
   * uploads them (a layer's first strip); the other strips draw the same set.
   */
  drawCasters(gl: WebGL2RenderingContext, worldTex: WorldTex, x: number, z: number, half: number, fill: boolean): void {
    if (fill) {
      for (let i = 0; i < this.castingCount; i++) this.casting[i]!.count = 0;
      this.castingCount = 0;
      const slots = worldTex.slots;
      for (let s = 0; s < SLOTS * SLOTS; s++) {
        const slot = slots[s];
        if (!slot) continue;
        const cx0 = slot.cx * WORLD.CHUNK,
          cz0 = slot.cz * WORLD.CHUNK;
        if (cx0 > x + half + 8 || cx0 + WORLD.CHUNK < x - half - 8) continue;
        if (cz0 > z + half + 8 || cz0 + WORLD.CHUNK < z - half - 8) continue;
        const chunk = worldTex.world.chunk(slot.cx, slot.cz);
        const A = chunk.propsA,
          B = chunk.propsB;
        for (let j = 0; j < CN; j++) {
          for (let i = 0; i < CN; i++) {
            const o = (j * CN + i) * 4;
            const type = Math.round(A[o + 3]!);
            if (type === 0) continue;
            const kind = this.kinds[type];
            if (!kind) continue;
            const px = (slot.cx * CN + i + 0.5) * WORLD.CELL + A[o]!;
            const pz = (slot.cz * CN + j + 0.5) * WORLD.CELL + A[o + 1]!;
            const scale = (B[o + 1]! / 255) * 2;
            const reach = half + kind.prop.reach * scale;
            if (Math.abs(px - x) > reach || Math.abs(pz - z) > reach) continue;
            const seed = B[o + 2]! / 255;
            const pal = B[o + 3]!;
            const batch = kind.casters[pickVariant(kind.prop, seed, pal)]!;
            this.push(batch, this.casting, true, px, A[o + 2]!, pz, scale, (B[o]! / 255) * TAU, seed, pal);
          }
        }
      }
      for (let i = 0; i < this.castingCount; i++) this.upload(this.casting[i]!);
    }
    for (let i = 0; i < this.castingCount; i++) {
      const b = this.casting[i]!;
      gl.bindVertexArray(b.vao);
      gl.drawElementsInstanced(gl.TRIANGLES, b.indices, b.indexType, 0, b.count);
    }
    gl.bindVertexArray(null);
  }

  /** Adds an instance to a batch (listing the batch in `list` on its first). */
  private push(
    batch: Batch,
    list: Batch[],
    casting: boolean,
    x: number,
    y: number,
    z: number,
    scale: number,
    rot: number,
    seed: number,
    pal: number,
  ): void {
    if (batch.count === 0) {
      if (casting) list[this.castingCount++] = batch;
      else list[this.activeCount++] = batch;
    }
    if ((batch.count + 1) * INSTANCE_FLOATS > batch.data.length) {
      const bigger = new Float32Array(batch.data.length * 2);
      bigger.set(batch.data);
      batch.data = bigger;
    }
    const d = batch.data;
    const at = batch.count++ * INSTANCE_FLOATS;
    d[at] = x;
    d[at + 1] = y;
    d[at + 2] = z;
    d[at + 3] = scale;
    d[at + 4] = rot;
    d[at + 5] = seed;
    d[at + 6] = pal;
    d[at + 7] = 0;
  }

  /** Sends a batch's instances to its buffer (which only grows). */
  private upload(batch: Batch): void {
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, batch.buffer);
    const used = batch.count * INSTANCE_FLOATS;
    if (used * 4 > batch.capacity) {
      batch.capacity = batch.data.length * 4;
      gl.bufferData(gl.ARRAY_BUFFER, batch.capacity, gl.DYNAMIC_DRAW);
    }
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, batch.data, 0, used);
  }

  /**
   * Draws the props of the loaded chunks into `target` (the world target, its depth holding the world's), as the world
   * pass left it: `PencilView` has set `frame.meshProps` to this.
   */
  draw(
    gl: WebGL2RenderingContext,
    frame: Frame,
    worldTex: WorldTex,
    applyFrame: (p: Program) => void,
    target: Target,
    quality: string,
  ): void {
    const stats = this.stats;
    stats.instances = stats.draws = stats.triangles = 0;
    const map = this.shadowMap;
    this.shadowMap = null;
    if (!this.kindsList.length) return;
    // The shadow map's program, or until it is linked the march's.
    const withMap = map ? this.warm(quality, true) : null;
    const p = withMap && withMap.poll() ? withMap : this.warm(quality);
    if (!p.poll()) return;
    this.collect(frame, worldTex, target.height);
    if (!this.activeCount) return;
    p.use();
    applyFrame(p);
    worldTex.bind(p);
    this.far[0] = frame.far;
    this.pen[0] = ((2 * (frame.camera.tan[1] as number)) / target.height) * 1.3;
    this.size[0] = target.width;
    this.size[1] = target.height;
    p.set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPen', this.pen).set('uSize', this.size);
    if (p === withMap) {
      const f = map!.frame;
      p.tex('uShadowMap', map!.tex).set('uShO', f.o).set('uShX', f.x).set('uShY', f.y).set('uShZ', f.z);
      p.set('uShTexel', map!.texel);
    }
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    // Depth first, so that the pencil shading below runs once for each pixel, not once for each layer of leaves.
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.colorMask(false, false, false, false);
    p.set('uDepthOnly', 1);
    for (let i = 0; i < this.activeCount; i++) this.drawBatch(p, this.active[i]!, true);
    gl.colorMask(true, true, true, true);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    p.set('uDepthOnly', 0);
    for (let i = 0; i < this.activeCount; i++) this.drawBatch(p, this.active[i]!, false);
    gl.depthMask(true);
    gl.depthFunc(gl.LESS);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.CULL_FACE);
    gl.bindVertexArray(null);
  }

  private drawBatch(p: Program, batch: Batch, first: boolean): void {
    const gl = this.gl;
    const kind = this.kinds[batch.type]!;
    gl.bindVertexArray(batch.vao);
    if (first) {
      this.upload(batch);
      this.stats.instances += batch.count;
      this.stats.triangles += batch.count * batch.triangles;
      this.stats.draws++;
    }
    p.set('uType', batch.type).set('uSwayA', kind.sway).set('uSwayB', kind.swayDir);
    gl.drawElementsInstanced(gl.TRIANGLES, batch.indices, batch.indexType, 0, batch.count);
  }

  /** The instances of this frame: the loaded chunks' props that the view reaches, in the batch of their look and level. */
  private collect(frame: Frame, worldTex: WorldTex, targetHeight: number): void {
    for (let i = 0; i < this.activeCount; i++) this.active[i]!.count = 0;
    this.activeCount = 0;
    const cam = frame.camera;
    const px = cam.pos[0]!,
      py = cam.pos[1]!,
      pz = cam.pos[2]!;
    const fx = cam.fwd[0]!,
      fy = cam.fwd[1]!,
      fz = cam.fwd[2]!;
    const rx = cam.right[0]!,
      ry = cam.right[1]!,
      rz = cam.right[2]!;
    const ux = cam.up[0]!,
      uy = cam.up[1]!,
      uz = cam.up[2]!;
    const tx = cam.tan[0]!,
      ty = cam.tan[1]!;
    const hx = Math.sqrt(1 + tx * tx),
      hy = Math.sqrt(1 + ty * ty);
    const pixel = (2 * ty) / targetHeight;
    const focusX = frame.focus[0]!,
      focusZ = frame.focus[2]!;
    const limit = WORLD.VIEW * 0.97;
    const slots = worldTex.slots;
    for (let s = 0; s < SLOTS * SLOTS; s++) {
      const slot = slots[s];
      if (!slot) continue;
      // The chunk's own square, against the view circle.
      const cx0 = slot.cx * WORLD.CHUNK,
        cz0 = slot.cz * WORLD.CHUNK;
      const nx = Math.max(cx0, Math.min(focusX, cx0 + WORLD.CHUNK)) - focusX;
      const nz = Math.max(cz0, Math.min(focusZ, cz0 + WORLD.CHUNK)) - focusZ;
      if (nx * nx + nz * nz > (limit + 8) * (limit + 8)) continue;
      const chunk = worldTex.world.chunk(slot.cx, slot.cz);
      const A = chunk.propsA,
        B = chunk.propsB;
      for (let j = 0; j < CN; j++) {
        for (let i = 0; i < CN; i++) {
          const o = (j * CN + i) * 4;
          const type = Math.round(A[o + 3]!);
          if (type === 0) continue;
          const kind = this.kinds[type];
          if (!kind) continue;
          const x = (slot.cx * CN + i + 0.5) * WORLD.CELL + A[o]!;
          const z = (slot.cz * CN + j + 0.5) * WORLD.CELL + A[o + 1]!;
          const y = A[o + 2]!;
          const scale = (B[o + 1]! / 255) * 2;
          const prop = kind.prop;
          const radius = Math.hypot(prop.height * 0.5, prop.reach) * scale * 1.05 + 0.3;
          const dx = x - focusX,
            dz = z - focusZ;
          const fade = limit + radius;
          if (dx * dx + dz * dz > fade * fade) continue;
          // The view's four sides (the sphere of the prop against each).
          const cy = y + prop.height * 0.5 * scale;
          const ox = x - px,
            oy = cy - py,
            oz = z - pz;
          const depth = ox * fx + oy * fy + oz * fz;
          if (depth + radius < 0) continue;
          if (Math.abs(ox * rx + oy * ry + oz * rz) > tx * depth + radius * hx) continue;
          if (Math.abs(ox * ux + oy * uy + oz * uz) > ty * depth + radius * hy) continue;
          const dist = Math.max(Math.hypot(ox, oy, oz), 0.5);
          const seed = B[o + 2]! / 255;
          const pal = B[o + 3]!;
          const variant = pickVariant(prop, seed, pal);
          const levels = kind.batches[variant]!;
          const err = pixel * dist * LOD_PIXELS;
          let lod = 0;
          while (lod + 1 < levels.length && LOD_ERROR[lod + 1]! * prop.size * scale < err) lod++;
          this.push(levels[lod]!, this.active, false, x, y, z, scale, (B[o]! / 255) * TAU, seed, pal);
        }
      }
    }
  }
}
