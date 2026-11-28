// The raymarched form of the part lists (parts.ts), in two places: the pieces a humanoid figure wears (`outfit`,
// included by the vendored humanoid shader) and an item on its own (`gear_item`: drops and the item sheet).
// Nothing here allocates per frame; a figure's outfit is one row of a texture.
import '../vendor/gfx/archetypes/humanoid.js';
import { ARCHETYPES, registerArchetype } from '../vendor/gfx/passes/entities.js';
import { glsl, registerChunk } from '../vendor/gfx/shaderlib.js';
import { ACCENTS, HATCH, LINE_WEIGHT, MAX_PARTS, type Rgb } from './art';
import { atlasOf } from './atlas';
import { Hold } from './forms';
import { Mat, PartKind } from './parts';

const vec3 = (c: Rgb): string => `vec3(${c.map((v) => (v / 255).toFixed(3)).join(', ')})`;
const floats = (a: readonly number[]): string => a.map((v) => v.toFixed(2)).join(', ');

registerChunk(
  'gear',
  glsl`
uniform sampler2D uGearLooks;

const vec3 GEAR_ACCENT[6] = vec3[6](${ACCENTS.map(vec3).join(', ')});
const float GEAR_WEIGHT[6] = float[6](${floats(LINE_WEIGHT)});
const float GEAR_HATCH[6] = float[6](${floats(HATCH)});

float gearFrustum(vec3 p, float h, float r1, float r2) {
  vec2 q = vec2(length(p.xz), p.y);
  vec2 k1 = vec2(r2, h), k2 = vec2(r2 - r1, 2.0 * h);
  vec2 ca = vec2(q.x - min(q.x, q.y < 0.0 ? r1 : r2), abs(q.y) - h);
  vec2 cb = q - k1 + k2 * clamp(dot(k1 - q, k2) / dot(k2, k2), 0.0, 1.0);
  float s = cb.x < 0.0 && ca.y < 0.0 ? -1.0 : 1.0;
  return s * sqrt(min(dot(ca, ca), dot(cb, cb)));
}

float gearPart(vec3 p, vec4 a, vec4 b, out float mat) {
  int code = int(b.w + 0.5);
  int kind = code & 15;
  mat = float((code >> 4) & 15);
  if (code > 255) p.x = abs(p.x);
  p.z -= b.z;
  vec2 A = a.xy, B = a.zw;
  float r1 = b.x, r2 = b.y;
  vec3 q = p - vec3(A, 0.0);
  if (kind == ${PartKind.taper}) return sdTaper(p, vec3(A, 0.0), vec3(B, 0.0), r1, r2);
  if (kind == ${PartKind.blade}) {
    vec2 d = B - A;
    float len = length(d);
    vec2 u = d / len;
    float along = dot(q.xy, u), across = dot(q.xy, vec2(-u.y, u.x));
    float flat2 = max(abs(across) - mix(r1, r2, saturate(along / len)), max(-along, along - len));
    return max(flat2 * 0.85, abs(p.z) - 0.012) - 0.005;
  }
  if (kind == ${PartKind.ball}) return sdEllipsoid(q, vec3(r1, r1, r2));
  if (kind == ${PartKind.ring}) return length(vec2(length(q.xy) - r1, q.z)) - r2;
  if (kind == ${PartKind.disc}) return max(length(q.xy) - r1, abs(q.z) - r2) - 0.006;
  if (kind == ${PartKind.box}) return sdRoundBox(q, vec3(B, r2), min(r1, min(B.x, B.y) * 0.9));
  if (kind == ${PartKind.arc} || kind == ${PartKind.fan}) {
    float c = cos(B.x), s = sin(B.x);
    vec2 t = vec2(c * q.x + s * q.y, abs(c * q.y - s * q.x));
    if (kind == ${PartKind.arc}) {
      vec2 end = vec2(cos(B.y), sin(B.y));
      float d2 = end.x * t.y > end.y * t.x ? length(t - end * r1) : abs(length(t) - r1);
      return length(vec2(d2, q.z)) - r2;
    }
    float ang = atan(t.y, t.x), part = saturate(ang / B.y);
    float flat2 = max(abs(length(t) - r1) - r2 * (1.0 - 0.8 * part * part), (ang - B.y) * length(t));
    return max(flat2 * 0.8, abs(q.z) - 0.014) - 0.005;
  }
  if (kind == ${PartKind.dome}) {
    float d = max(abs(length(q) - r1) - r2 * 0.5, B.x - q.y);
    return max(d, min(q.z - B.y, 0.2 - q.y));
  }
  return gearFrustum(q, B.y, r1, r2);
}

/** Beyond this distance from a look's bounding ball, its parts are not read. Wider than any outline. */
float gGearNear = 0.16;

/** The nearest part of look 'row' at q (item space), with its material. */
float gearLook(int row, vec3 q, vec4 h0, vec4 h1, out float mat) {
  mat = 0.0;
  float bound = length(q - vec3(h0.yz, 0.0)) - h1.x;
  if (bound > gGearNear) return bound;
  float d = 1e3;
  int n = int(h0.x + 0.5);
  for (int i = 0; i < ${MAX_PARTS}; i++) {
    if (i >= n) break;
    float m;
    float pd = gearPart(q, texelFetch(uGearLooks, ivec2(3 + i * 2, row), 0),
                        texelFetch(uGearLooks, ivec2(4 + i * 2, row), 0), m);
    if (pd < d) { d = pd; mat = m; }
  }
  return d;
}

void gearSurf(int mat, int cls, vec3 tint, vec3 p, inout Surf s) {
  vec3 accent = GEAR_ACCENT[cls];
  s.ink = 0.0;
  if (mat == ${Mat.metal}) { s.albedo = mix(P_SLATE, accent, cls >= 2 ? 0.45 : 0.0); s.cover = cls >= 2 ? 0.42 : 0.22; }
  else if (mat == ${Mat.iron}) { s.albedo = P_CHARCOAL; s.cover = 0.72; }
  else if (mat == ${Mat.wood}) { s.albedo = P_BARK; s.cover = 0.82; }
  else if (mat == ${Mat.leather}) { s.albedo = P_UMBER; s.cover = 0.86; }
  else if (mat == ${Mat.cloth}) { s.albedo = tint; s.cover = 0.85; }
  else if (mat == ${Mat.trim}) { s.albedo = accent; s.cover = 0.92; }
  else if (mat == ${Mat.glow}) { s.albedo = cls == 0 ? P_SKY : accent; s.cover = 0.7; s.glow = 0.45; }
  else if (mat == ${Mat.paper}) { s.albedo = P_CREAM; s.cover = 0.16; }
  else if (mat == ${Mat.ink}) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; }
  else { s.albedo = tint * 0.62; s.cover = 0.9; }
  float hatch = GEAR_HATCH[cls];
  if (hatch > 0.0 && mat != ${Mat.ink} && mat != ${Mat.glow} && mat != ${Mat.paper}) {
    float pitch = cls == 5 ? 0.062 : 0.042;
    vec2 h = vec2(p.x + p.z, p.y);
    float one = penLine((fract((h.x + h.y) / pitch) - 0.5) * pitch);
    float two = hatch > 1.5 ? penLine((fract((h.x - h.y) / pitch) - 0.5) * pitch) : 0.0;
    s.ink = max(one, two) * 0.34;
  }
}
`,
);

registerChunk(
  'outfit',
  glsl`
#include <gear>
uniform sampler2D uGearOutfits;

int gOutfit = 0;
int gRow[7], gCls[7];
vec4 gHead[7], gHold[7];
vec3 gTint[7], gSide, gFlat;

bool outfitHas(int slot) { return gOutfit > 0 && gRow[slot] >= 0; }

void outfitLoad() {
  // Eight bits of eSpare: the humanoid keeps its hair and cloak above them (pencil-view.ts).
  gOutfit = int(mod(floor((eSpare + 0.5) / 64.0), 256.0));
  for (int i = 0; i < 7; i++) {
    gRow[i] = -1;
    if (gOutfit == 0) continue;
    vec4 piece = texelFetch(uGearOutfits, ivec2(i, gOutfit), 0);
    if (piece.x < -0.5) continue;
    int row = int(piece.x + 0.5);
    gRow[i] = row;
    gCls[i] = int(piece.y + 0.5);
    gHead[i] = texelFetch(uGearLooks, ivec2(0, row), 0);
    gHold[i] = texelFetch(uGearLooks, ivec2(1, row), 0);
    gTint[i] = texelFetch(uGearLooks, ivec2(2, row), 0).rgb;
  }
  gCannon = gOutfit > 0 && gRow[0] >= 0 && int(gHold[0].w + 0.5) == ${Hold.arm};
}

void outfitFrame() {
  gSide = normalize(cross(hBlade, vec3(0.0, 0.0, 1.0)) + 1e-3);
  gFlat = normalize(cross(gSide, hBlade));
}

/** The item space of a piece held by 'hold', for the point p of the figure. */
vec3 outfitLocal(int hold, vec3 p) {
  if (hold == ${Hold.hand}) { vec3 r = p - hHandR; return vec3(dot(r, gSide), dot(r, hBlade), dot(r, gFlat)); }
  if (hold == ${Hold.upright}) return p - hHandR - vec3(0.03, 0.0, 0.06);
  if (hold == ${Hold.bow}) { vec3 r = p - hHandL; return vec3(-r.z, r.y, r.x); }
  if (hold == ${Hold.arm}) { vec3 r = p - hHandR; return vec3(r.x, r.z, -r.y); }
  if (hold == ${Hold.shield}) return p - hHandL - vec3(-0.05, 0.02, 0.07);
  if (hold == ${Hold.float}) return p - hHandL - vec3(-0.11, 0.15 + 0.025 * sin(uTime * 2.2 + eLook.x * 6.28), 0.07);
  if (hold == ${Hold.back}) return p - hChest - vec3(0.08, 0.04, -0.27);
  if (hold == ${Hold.head}) return p - hHead;
  if (hold == ${Hold.chest}) return p - hChest - vec3(0.0, -0.05, 0.0);
  if (hold == ${Hold.hips}) return p - hHip - vec3(0.0, -0.07, 0.0);
  vec3 left, right;
  if (hold == ${Hold.hands}) { left = hHandL; right = hHandR; }
  else if (hold == ${Hold.legs}) { left = mix(kneeOf(-1.0), hFootL, 0.55); right = mix(kneeOf(1.0), hFootR, 0.55); }
  else { left = hFootL; right = hFootR; }
  vec3 l = p - left, r = p - right;
  return dot(l, l) < dot(r, r) ? vec3(-l.x, l.y, l.z) : r;
}

void outfitMap(vec3 p, inout float d, inout float mat) {
  if (gOutfit == 0) return;
  for (int i = 0; i < 7; i++) {
    if (gRow[i] < 0) continue;
    int hold = int(gHold[i].w + 0.5);
    if (hold == ${Hold.trinket}) continue;
    float m;
    float pd = gearLook(gRow[i], outfitLocal(hold, p), gHead[i], gHold[i], m);
    if (pd < d) { d = pd; mat = 100.0 + float(i * 16) + m; gWeight = GEAR_WEIGHT[gCls[i]]; }
    if (hold == ${Hold.bow}) {
      vec3 top = hHandL + vec3(0.0, gHold[i].z, -gHold[i].y), low = hHandL + vec3(0.0, -gHold[i].z, -gHold[i].y);
      vec3 pull = mix((top + low) * 0.5, hHandR, hDraw);
      float cord = min(sdCapsule(p, top, pull, 0.007), sdCapsule(p, pull, low, 0.007));
      if (hDraw > 0.05) cord = min(cord, sdCapsule(p, hHandR, hHandL + normalize(hHandL - hHandR) * 0.18, 0.011));
      if (cord < d) { d = cord; mat = 6.0; gWeight = 1.0; }
    }
  }
}

void outfitSurf(vec3 p, int m, inout Surf s) {
  int g = m - 100;
  int slot = g / 16;
  gearSurf(g - slot * 16, gCls[slot], gTint[slot], p, s);
}
`,
);

registerArchetype({
  id: 'gear_item',
  boundY: 0.5,
  boundR: 0.56,
  steps: 64,
  bind: bindGear,
  glsl: glsl`
#include <gear>
int iRow, iCls;
float iPair;
vec4 iHead, iHold;
vec3 iTint;
float iScale;
mat2 iTilt;

void entPose() {
  iRow = int(eExtra + 0.5);
  iCls = int(eSpare + 0.5);
  iHead = texelFetch(uGearLooks, ivec2(0, iRow), 0);
  iHold = texelFetch(uGearLooks, ivec2(1, iRow), 0);
  vec4 tint = texelFetch(uGearLooks, ivec2(2, iRow), 0);
  iTint = tint.rgb;
  iPair = tint.w;
  iScale = 0.47 / max(iHold.x + iPair, 0.16);
  gGearNear = 0.16 / iScale;
  int hold = int(iHold.w + 0.5);
  iTilt = rot2(hold == ${Hold.hand} || hold == ${Hold.upright} || hold == ${Hold.arm} ? 0.7 : 0.0);
}

float entMap(vec3 p, out float mat) {
  vec3 q = (p - vec3(0.0, 0.5, 0.0)) / iScale;
  q.xy = iTilt * q.xy;
  q.xy += iHead.yz;
  if (iPair > 0.0) q.x = abs(q.x) - iPair;
  float m;
  float d = gearLook(iRow, q, iHead, iHold, m);
  mat = 100.0 + m;
  gWeight = GEAR_WEIGHT[iCls];
  if (iHold.z > 0.0) {
    float cord = sdCapsule(q, vec3(iHold.y, iHold.z, 0.0), vec3(iHold.y, -iHold.z, 0.0), 0.007);
    if (cord < d) { d = cord; mat = 100.0; }
  }
  return d * iScale;
}

void entSurf(vec3 p, float mat, inout Surf s) {
  gearSurf(int(mat + 0.5) - 100, iCls, iTint, p / iScale, s);
}
`,
});

function bindGear(p: { tex(name: string, texture: WebGLTexture): unknown }, gl: WebGL2RenderingContext): void {
  const atlas = atlasOf(gl);
  if (!atlas) return;
  p.tex('uGearLooks', atlas.looks);
  p.tex('uGearOutfits', atlas.outfits);
}

const humanoid = ARCHETYPES.get('humanoid') as { bind?: typeof bindGear } | undefined;
if (humanoid) humanoid.bind = bindGear;
