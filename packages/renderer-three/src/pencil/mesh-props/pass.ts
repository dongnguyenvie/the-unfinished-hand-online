// Draws the world's props as instanced meshes (issue 338, P4b), after the ground and into the same target, so the post
// passes (the ink above all) cannot tell them from marched props: a mesh writes what the world pass writes for a prop
// (its sheet, normal, distance and id, the shade, ink and kind marks, the paper's albedo and cover), painted by the same
// `mat_*` functions (shade.ts) and lit by the same `lightSurf`. With the mesh terrain (terrain-mesh/pass.ts) the sun's
// shadow comes from its shadow map, into which the props cast (drawCasters); on the raymarched ground (a debug flag
// only) from the terrain alone.
//
// What moved inside an SDF moves in the vertex shader (the sway of the crowns, the reeds, the windmill's sails, the
// flames, the floating orbs and shards: `propMove`). A prop is as thick as the march drew it: the march stopped at a
// distance that grows along the ray (0.0016 t + 0.003), which is most of what a far reed or a fence rail is.
//
// A frame allocates nothing: the props of a chunk are listed once, when it comes (`lists`), and go into a texture of every
// loaded instance (`uProps`). A frame sends no vertex data, only the numbers of the instances to draw, as uniforms, one
// batch for each kind, variant and level of detail: on ANGLE D3D11 a buffer filled in the frame that draws it costs
// 0.35 ms whatever is in it (docs/performance.md, "Graphics Low on the mesh world").
import { WORLD } from '../vendor/config.js';
import { Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import '../vendor/gfx/glsl/pencil.js';
import { QUALITY } from '../vendor/gfx/passes/world.js';
import { glsl, registerChunk } from '../vendor/gfx/shaderlib.js';
import '../terrain-mesh/shadow-chunk';
import { pickVariant, PROP_VERTEX_BYTES, readPropPack, type PackedProp } from './pack';
import './shade';

/**
 * The SDFs' sway: [amplitude, frequency, from y, kind (0 linear above, 1 smooth step, 2 hanging below), x, z, and the
 * least material that sways (a palm's and a willow's trunk stands still)].
 */
const SWAY: Record<string, readonly number[]> = {
  tree: [0.035, 1.2, 1.2, 0, 0.8, 0.5, 0],
  pine: [0.02, 1.1, 1.0, 0, 0.7, 0.4, 0],
  bush: [0.02, 1.6, 0.0, 0, 1, 1, 0],
  palm: [0.04, 1.3, 2.5, 1, -1, -1, 0.5],
  birch: [0.03, 1.3, 1.5, 0, 0.8, 0.5, 0],
  willow: [0.04, 1.1, 2.3, 2, 1, 1, 0.5],
};
/** The kinds that move in another way: `propMove`'s branches. */
const MOVES: Record<string, number> = { reeds: 1, windmill: 2, campfire: 3, torch: 4, waystone: 5, rift_obelisk: 6 };

/** Instance floats, two texels of `uProps`: base (3) and scale, then turn, seed, palette and the variant. */
const INSTANCE_FLOATS = 8;
/** Instances a draw may have: `uInst` holds two a number, four numbers a vector. */
const DRAW_MAX = 256;
const CN = WORLD.CHUNK / WORLD.CELL;
const SLOTS = (WORLD.TEX / WORLD.CHUNK) ** 2;
const TAU = Math.PI * 2;
/** Pixels of error a level may show. */
const LOD_PIXELS = 1.2;

// The vertex as it is stored (pack.ts) and the prop's own motion: what its SDF did with the clock, at `q` (prop space)
// of material `mat`, on an instance of seed `seed`. The bake took each at rest: the clock 0, the seed 0.5.
registerChunk(
  'prop-vertex',
  glsl`
layout(location = 0) in vec4 aPos;
layout(location = 1) in vec2 aNormal;
layout(location = 2) in vec2 aPush;
// Every loaded prop, a row a chunk: (its number in the chunk * 2, slot) the base and scale, the next texel the turn, seed
// and palette. uInst: the instances of this draw, slot * CELLS_A_CHUNK + number, 16 bits each.
uniform highp sampler2D uProps;
uniform ivec4 uInst[${DRAW_MAX / 8}];
uniform vec4 uQuant;
vec4 iPosScale, iMisc;
void propInstance() {
  int i = int(gl_InstanceID);
  ivec4 v = uInst[i >> 3];
  int w = (i & 4) == 0 ? ((i & 2) == 0 ? v.x : v.y) : ((i & 2) == 0 ? v.z : v.w);
  int id = (i & 1) == 0 ? w & 65535 : (w >> 16) & 65535;
  ivec2 at = ivec2((id % ${CN * CN}) * 2, id / ${CN * CN});
  iPosScale = texelFetch(uProps, at, 0);
  iMisc = texelFetch(uProps, at + ivec2(1, 0), 0);
}
vec3 propAt() { return uQuant.xyz + aPos.xyz * uQuant.w; }
float propMatAt() { return mod(aPos.w, 256.0); }
float propOpenAt() { return floor(aPos.w / 256.0) / 255.0; }
// Prop space to the world's axes (the transpose of the turn the SDF applied).
vec3 propTurn(vec3 q) {
  float c = cos(iMisc.x), s = sin(iMisc.x);
  return vec3(c * q.x - s * q.z, q.y, s * q.x + c * q.z);
}
`,
);

const VS = glsl`
#include <common>
#include <frame>
#include <prop-vertex>
uniform mat4 uViewProj;
uniform float uFar, uSlope;
uniform vec4 uSwayA;
uniform vec3 uSwayB;
uniform int uMove;
out vec3 vWorld, vLocal, vNormal;
out float vOpen;
flat out float vMat;
flat out vec4 vPosScale, vMisc;

invariant gl_Position;

void propMove(inout vec3 q, inout vec3 n, float mat, float seed) {
  if (uMove == 1) {
    float k = floor(atan(q.z, q.x) / (TAU / 5.0) + 0.5);
    q.x += 0.05 * sin(uTime * 1.8 + seed * 30.0 + k) * min(q.y / 1.35, 1.2);
  } else if (uMove == 2 && mat > 1.5) {
    mat2 r = rot2(3.0 - floor(uTime * 12.0) / 12.0 * 0.55 - seed * 6.0);
    q.y -= 3.9; q.xy = r * q.xy; q.y += 3.9;
    n.xy = r * n.xy;
  } else if (uMove == 3 && mat > 1.5) {
    float tk = floor(uTime * 12.0);
    q.y = 0.2 + (q.y - 0.2) * (0.5 + 0.12 * sin(tk * 2.1 + seed * 9.0)) / 0.3827;
    q.x += 0.03 * sin(tk * 1.7);
  } else if (uMove == 4 && mat > 0.5) q.y += 0.03 * sin(uTime * 9.0 + seed * 20.0);
  else if (uMove == 5 && mat > 0.5) q.y += 0.08 * sin(uTime * 1.4);
  else if (uMove == 6 && mat > 0.5 && q.y > 3.0) {
    mat2 r = rot2(-uTime * 0.6);
    q.y += 0.1 * sin(uTime * 1.2 + seed * 9.0);
    q.xz = r * q.xz;
    n.xz = r * n.xz;
  }
}

void main() {
  propInstance();
  vec3 q = propAt(), n = octDecode(aNormal), push = octDecode(aPush);
  float mat = propMatAt();
  if (uSwayA.x > 0.0 && mat >= uSwayB.z) {
    // The SDF samples at q + offset, so the shape moves by minus that.
    float w = uSwayA.x * sin(uTime * uSwayA.y + iMisc.y * 30.0 + (uSwayA.w > 1.5 ? q.y * 1.5 : 0.0));
    float k = uSwayA.w < 0.5 ? max(q.y - uSwayA.z, 0.0)
            : uSwayA.w < 1.5 ? smoothstep(uSwayA.z - 0.4, uSwayA.z + 0.4, q.y)
            : max(uSwayA.z - q.y, 0.0);
    q.xz -= w * k * uSwayB.xy;
  }
  if (uMove > 0) propMove(q, n, mat, iMisc.y);
  // The march stopped where the SDF fell under this, which is this over the SDF's slope from the surface.
  float t = length(iPosScale.xyz + propTurn(q) * iPosScale.w - uCamPos);
  q += push * ((0.0016 * t + 0.003) / (uSlope * iPosScale.w));
  vec3 world = iPosScale.xyz + propTurn(q) * iPosScale.w;
  vWorld = world;
  vLocal = q;
  vNormal = n;
  vOpen = propOpenAt();
  vMat = mat;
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

// SHADOW_MAP: the mesh terrain's shadow layer (terrain-mesh/shadow-map.ts), in place of groundShadow's march.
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
    // Out from the surface by more than the casters are thickened (shadow-map.ts GROW) and their coarser level strays.
    vec3 ng = normalize(vNormal);
    vec3 Ng = vec3(back * ng.xz, ng.y).xzy;
    sh = mapShadow(uShadowMap, uShO, uShX, uShY, uShZ, p + Ng * (0.1 + uShTexel), Ng, uShTexel, vec2(0.15, 0.45), 11.0);
    // A side turned from the sun is dark whatever the map's texels make of it. Not from side-on: the march set out 8 cm
    // off the surface, which kept a round crown lit to about 15 degrees past it.
    sh = min(sh, saturate(8.0 * dot(Ng, uSunDir) + 2.4));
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
  oMark = vec4(shade, s.ink, 0.0, kind * KIND_OUT);
  oSheet = vec4(sheet, 0.0, 1.0);
}
`;

/** One kind's mesh for one variant and level, and the instances of this frame. */
interface Batch {
  vao: WebGLVertexArrayObject;
  /** The instances' numbers as `uInst` takes them, room for a whole number of draws. */
  data: Uint16Array;
  words: Int32Array;
  count: number;
  indices: number;
  triangles: number;
  /** The world's prop type. */
  type: number;
}

interface Kind {
  prop: PackedProp;
  quant: Float32Array;
  slope: Float32Array;
  sway: Float32Array;
  swayDir: Float32Array;
  move: number;
  /** How far an instance reaches from its middle (scale 1). */
  radius: number;
  /** `batches[variant][level]`. */
  batches: Batch[][];
  /** `casters[variant]`: the sun's shadow map's (drawCasters), at level 1, with instances of their own. */
  casters: Batch[];
}

/** A loaded chunk's props: INSTANCE_FLOATS each and their types, listed when the chunk came to its slot. */
interface ChunkProps {
  /** The slot's record this was listed from (world-textures.js makes a new one each upload). */
  of: object | null;
  cx: number;
  cz: number;
  count: number;
  data: Float32Array;
  type: Uint8Array;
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
  private readonly lists: ChunkProps[] = [];
  private readonly active: Batch[] = [];
  private activeCount = 0;
  private readonly casting: Batch[] = [];
  private castingCount = 0;
  private readonly far = new Float32Array(1);
  private readonly pen = new Float32Array(1);
  private readonly size = new Float32Array(2);
  /** Every loaded instance (`uProps`). */
  private readonly table: WebGLTexture;
  readonly stats: MeshPropStats = { kinds: 0, instances: 0, draws: 0, triangles: 0 };
  /** The sun's shadow layer to read in this frame's draw (set by the mesh terrain's pass before it, then cleared). */
  shadowMap: PropShadowMap | null = null;
  /** The part of the picture to draw (left, right, bottom, top, -1 to 1), set with it: a held frame's. */
  readonly rect = new Float32Array([-1, 1, -1, 1]);

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.table = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.table);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, CN * CN * 2, SLOTS);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    for (let i = 0; i < SLOTS; i++)
      this.lists.push({
        of: null,
        cx: 0,
        cz: 0,
        count: 0,
        data: new Float32Array(CN * CN * INSTANCE_FLOATS),
        type: new Uint8Array(CN * CN),
      });
  }

  /**
   * Starts compiling the program (it links in the background, issue 119). `map`: the one that reads the mesh terrain's
   * shadow map, the same for every quality, or with the low pencil (`low`, low-pencil.js); without it, a quality's own
   * (the sun's march has its steps).
   */
  warm(quality: string, map = false, low = false): Program {
    const key = map ? (low ? 'map:low' : 'map') : quality;
    let p = this.programs.get(key);
    if (!p) {
      const defines = {
        SHADOW_STEPS: QUALITY[quality as keyof typeof QUALITY].SHADOW_STEPS,
        SHADOW_MAP: map ? 1 : 0,
        ...(low ? { LOW_PENCIL: 1 } : {}),
      };
      p = new Program(this.gl, `props:${key}`, VS, FS, defines) as Program;
      p.optional = true;
      this.programs.set(key, p);
    }
    return p;
  }

  /** Makes the GPU meshes of a pack (`pnpm bake:props`); once. */
  async load(file: ArrayBuffer): Promise<void> {
    for (const prop of await readPropPack(file)) this.add(prop);
  }

  private add(prop: PackedProp): void {
    if (this.kinds[prop.type]) return;
    const gl = this.gl;
    gl.bindVertexArray(null);
    const sway = SWAY[prop.id] ?? [0, 0, 0, 0, 0, 0, 0];
    const kind: Kind = {
      prop,
      quant: new Float32Array([...prop.origin, prop.scale]),
      slope: new Float32Array([prop.slope]),
      sway: new Float32Array(sway.slice(0, 4)),
      swayDir: new Float32Array(sway.slice(4)),
      move: MOVES[prop.id] ?? 0,
      radius: Math.hypot(prop.height * 0.5, prop.reach) * 1.05,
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
        return newBatch(this.vertexArray(vertices, elements), mesh.indices.length, prop.type);
      });
      kind.batches.push(row);
      const at = Math.min(CASTER_LEVEL, row.length - 1);
      kind.casters.push(newBatch(row[at]!.vao, levels[at]!.indices.length, prop.type));
    }
    this.kinds[prop.type] = kind;
    this.stats.kinds++;
    for (const l of this.lists) l.of = null;
  }

  private vertexArray(vertices: WebGLBuffer, elements: WebGLBuffer): WebGLVertexArrayObject {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 4, gl.UNSIGNED_SHORT, false, PROP_VERTEX_BYTES, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 2, gl.BYTE, true, PROP_VERTEX_BYTES, 8);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 2, gl.BYTE, true, PROP_VERTEX_BYTES, 10);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, elements);
    gl.bindVertexArray(null);
    return vao;
  }

  /** Lists the props of the chunks that came since (nothing to do in most frames). */
  private listChunks(worldTex: WorldTex): void {
    const slots = worldTex.slots;
    for (let s = 0; s < SLOTS; s++) {
      const slot = slots[s] ?? null;
      const l = this.lists[s]!;
      if (l.of === slot) continue;
      l.of = slot;
      l.count = 0;
      if (!slot) continue;
      l.cx = slot.cx * WORLD.CHUNK;
      l.cz = slot.cz * WORLD.CHUNK;
      const { propsA: A, propsB: B } = worldTex.world.chunk(slot.cx, slot.cz);
      for (let k = 0; k < CN * CN; k++) {
        const o = k * 4;
        const type = Math.round(A[o + 3]!);
        const kind = type === 0 ? undefined : this.kinds[type];
        if (!kind) continue;
        const d = l.data;
        const at = l.count * INSTANCE_FLOATS;
        d[at] = l.cx + ((k % CN) + 0.5) * WORLD.CELL + A[o]!;
        d[at + 1] = A[o + 2]!;
        d[at + 2] = l.cz + (Math.floor(k / CN) + 0.5) * WORLD.CELL + A[o + 1]!;
        d[at + 3] = (B[o + 1]! / 255) * 2;
        d[at + 4] = (B[o]! / 255) * TAU;
        d[at + 5] = B[o + 2]! / 255;
        d[at + 6] = B[o + 3]!;
        d[at + 7] = pickVariant(kind.prop, d[at + 5]!, d[at + 6]!);
        l.type[l.count++] = type;
      }
      if (!l.count) continue;
      const gl = this.gl;
      gl.bindTexture(gl.TEXTURE_2D, this.table);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, s, l.count * 2, 1, gl.RGBA, gl.FLOAT, l.data);
    }
  }

  /**
   * The sun's shadow map's casters (terrain-mesh/shadow-map.ts): the loaded chunks' props within `half` m of (x, z) on a
   * square that reach into the slab lo < dot(point - o, axis) < hi, at rest, drawn with the program in use
   * (SHADOW_PROP_MESH_VS).
   */
  drawCasters(
    gl: WebGL2RenderingContext,
    worldTex: WorldTex,
    p: Program,
    x: number,
    z: number,
    half: number,
    o: Float32Array,
    axis: Float32Array,
    lo: number,
    hi: number,
  ): void {
    this.listChunks(worldTex);
    for (let i = 0; i < this.castingCount; i++) this.casting[i]!.count = 0;
    this.castingCount = 0;
    const ax = axis[0]!,
      ay = axis[1]!,
      az = axis[2]!;
    for (let s = 0; s < SLOTS; s++) {
      const l = this.lists[s]!;
      if (!l.count) continue;
      if (l.cx > x + half + 8 || l.cx + WORLD.CHUNK < x - half - 8) continue;
      if (l.cz > z + half + 8 || l.cz + WORLD.CHUNK < z - half - 8) continue;
      const d = l.data;
      for (let k = 0; k < l.count; k++) {
        const at = k * INSTANCE_FLOATS,
          scale = d[at + 3]!;
        const kind = this.kinds[l.type[k]!]!;
        const reach = half + kind.prop.reach * scale;
        if (Math.abs(d[at]! - x) > reach || Math.abs(d[at + 2]! - z) > reach) continue;
        const middle = d[at + 1]! + kind.prop.height * 0.5 * scale;
        const y = (d[at]! - o[0]!) * ax + (middle - o[1]!) * ay + (d[at + 2]! - o[2]!) * az;
        // A mesh goes half a metre under its base, and a chest's lid or a sail out of its registry's numbers.
        const r = (kind.radius + 0.6) * scale;
        if (y + r < lo || y - r > hi) continue;
        const batch = kind.casters[d[at + 7]!]!;
        if (batch.count === 0) this.casting[this.castingCount++] = batch;
        push(batch, s * CN * CN + k);
      }
    }
    p.tex('uProps', this.table);
    for (let i = 0; i < this.castingCount; i++) {
      const b = this.casting[i]!;
      p.set('uQuant', this.kinds[b.type]!.quant);
      this.drawInstances(p, b);
    }
    gl.bindVertexArray(null);
  }

  /** Draws a batch's mesh for each of its instances, DRAW_MAX at a time. */
  private drawInstances(p: Program, b: Batch): void {
    const gl = this.gl;
    const at = (p.uniforms as Record<string, { loc: WebGLUniformLocation } | undefined>).uInst;
    if (!at) return;
    gl.bindVertexArray(b.vao);
    for (let from = 0; from < b.count; from += DRAW_MAX) {
      const n = Math.min(b.count - from, DRAW_MAX);
      // Whole vectors: 8 instances each.
      gl.uniform4iv(at.loc, b.words, from / 2, ((n + 7) >> 3) * 4);
      gl.drawElementsInstanced(gl.TRIANGLES, b.indices, gl.UNSIGNED_SHORT, 0, n);
    }
  }

  /**
   * Draws the props of the loaded chunks into `target` (the world target, its depth holding the world's, and 0 where a
   * held frame keeps its picture), as the world pass left it: `PencilView` has set `frame.meshProps` to this.
   */
  draw(
    gl: WebGL2RenderingContext,
    frame: Frame,
    worldTex: WorldTex,
    applyFrame: (p: Program) => void,
    target: Target,
    quality: string,
    low = false,
  ): void {
    const stats = this.stats;
    stats.instances = stats.draws = stats.triangles = 0;
    const map = this.shadowMap;
    this.shadowMap = null;
    const p = this.warm(quality, !!map, low);
    if (!stats.kinds || !p.poll()) return;
    this.listChunks(worldTex);
    this.collect(frame, target.height);
    if (!this.activeCount) return;
    p.use();
    applyFrame(p);
    worldTex.bind(p);
    p.tex('uProps', this.table);
    this.far[0] = frame.far;
    this.pen[0] = ((2 * (frame.camera.tan[1] as number)) / target.height) * 1.3;
    this.size[0] = target.width;
    this.size[1] = target.height;
    p.set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPen', this.pen).set('uSize', this.size);
    if (map) {
      const f = map.frame;
      p.tex('uShadowMap', map.tex).set('uShO', f.o).set('uShX', f.x).set('uShY', f.y).set('uShZ', f.z);
      p.set('uShTexel', map.texel);
    }
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    if (low) {
      // One pass: the low pencil shades a hidden layer of leaves for less than a second pass over the vertices costs.
      p.set('uDepthOnly', 0);
      for (let i = 0; i < this.activeCount; i++) this.drawBatch(p, this.active[i]!, true);
    } else {
      // Depth first, so that the pencil shading below runs once for each pixel, not once for each layer of leaves.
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
    }
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.CULL_FACE);
    gl.bindVertexArray(null);
  }

  private drawBatch(p: Program, batch: Batch, first: boolean): void {
    const kind = this.kinds[batch.type]!;
    if (first) {
      this.stats.instances += batch.count;
      this.stats.triangles += batch.count * batch.triangles;
      this.stats.draws++;
    }
    p.set('uType', batch.type).set('uQuant', kind.quant).set('uSlope', kind.slope).set('uMove', kind.move);
    p.set('uSwayA', kind.sway).set('uSwayB', kind.swayDir);
    this.drawInstances(p, batch);
  }

  /** The instances of this frame: the listed props that the view reaches, in the batch of their look and level. */
  private collect(frame: Frame, targetHeight: number): void {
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
    // The four sides of the part drawn, as slopes (across over along the view), and the lengths of their normals.
    const left = tx * this.rect[0]!,
      right = tx * this.rect[1]!,
      bottom = ty * this.rect[2]!,
      top = ty * this.rect[3]!;
    const hl = Math.sqrt(1 + left * left),
      hr = Math.sqrt(1 + right * right),
      hb = Math.sqrt(1 + bottom * bottom),
      ht = Math.sqrt(1 + top * top);
    const pixel = ((2 * ty) / targetHeight) * LOD_PIXELS;
    const focusX = frame.focus[0]!,
      focusZ = frame.focus[2]!;
    const limit = WORLD.VIEW * 0.97;
    for (let s = 0; s < SLOTS; s++) {
      const l = this.lists[s]!;
      if (!l.count) continue;
      // The chunk's own square, against the view circle.
      const nx = Math.max(l.cx, Math.min(focusX, l.cx + WORLD.CHUNK)) - focusX;
      const nz = Math.max(l.cz, Math.min(focusZ, l.cz + WORLD.CHUNK)) - focusZ;
      if (nx * nx + nz * nz > (limit + 8) * (limit + 8)) continue;
      const d = l.data;
      for (let k = 0; k < l.count; k++) {
        const at = k * INSTANCE_FLOATS;
        const x = d[at]!,
          z = d[at + 2]!,
          scale = d[at + 3]!;
        const kind = this.kinds[l.type[k]!]!;
        const radius = kind.radius * scale + 0.3;
        const dx = x - focusX,
          dz = z - focusZ;
        const fade = limit + radius;
        if (dx * dx + dz * dz > fade * fade) continue;
        // The view's four sides (the sphere of the prop against each).
        const ox = x - px,
          oy = d[at + 1]! + kind.prop.height * 0.5 * scale - py,
          oz = z - pz;
        const depth = ox * fx + oy * fy + oz * fz;
        if (depth + radius < 0) continue;
        const across = ox * rx + oy * ry + oz * rz;
        if (across > right * depth + radius * hr || across < left * depth - radius * hl) continue;
        const along = ox * ux + oy * uy + oz * uz;
        if (along > top * depth + radius * ht || along < bottom * depth - radius * hb) continue;
        // The coarsest level whose error stays under a pixel or so at the prop's nearest point.
        const near = Math.max(Math.sqrt(ox * ox + oy * oy + oz * oz) - radius, 0.5);
        const err = (pixel * near) / scale;
        const levels = kind.batches[d[at + 7]!]!,
          errors = kind.prop.errors;
        let lod = 0;
        while (lod + 1 < levels.length && errors[lod + 1]! < err) lod++;
        const batch = levels[lod]!;
        if (batch.count === 0) this.active[this.activeCount++] = batch;
        push(batch, s * CN * CN + k);
      }
    }
  }
}

const newBatch = (vao: WebGLVertexArrayObject, indices: number, type: number): Batch => {
  const data = new Uint16Array(DRAW_MAX);
  return { vao, data, words: new Int32Array(data.buffer), count: 0, indices, triangles: indices / 3, type };
};

/** Adds an instance to a batch, whose array only grows. */
function push(batch: Batch, id: number): void {
  if (batch.count === batch.data.length) {
    const bigger = new Uint16Array(batch.data.length * 2);
    bigger.set(batch.data);
    batch.data = bigger;
    batch.words = new Int32Array(bigger.buffer);
  }
  batch.data[batch.count++] = id;
}
