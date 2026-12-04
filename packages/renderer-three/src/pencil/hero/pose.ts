// The modelled hero's skeleton (docs/decisions.md "The heroes are modelled"): the pose as bones with knees, elbows,
// a turning chest and hips, worked out from the same instance floats as humanoid.js's `basePose` (walk phase, action and
// its progress, how fast and which way it moves), with the same actions at the same times. It defines the names the gear
// pass and the surface use of SKELETON (hHip, hChest, hHead, hHandL, hHandR, hFootL, hFootR, hBlade, hDraw, hStream,
// basePose, kneeOf), so a hero's worn gear follows this skeleton instead.
import type { HeroModel } from './model';

type V3 = readonly [number, number, number];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const len = (a: V3): number => Math.hypot(a[0], a[1], a[2]);
const unit = (a: V3): V3 => {
  const l = len(a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const vec = (a: V3): string => `vec3(${a.map((v) => v.toFixed(5)).join(', ')})`;
const num = (v: number): string => v.toFixed(5);
/** The frame of a limb along `d` whose hinge is square to `pole`, as `limb()` in the shader makes it (its columns). */
const frame = (d: V3, pole: V3): string => {
  const y = unit(d);
  const x = unit(cross(y, pole));
  return `mat3(${vec(x)}, ${vec(y)}, ${vec(cross(x, y))})`;
};

/** The skeleton's GLSL: needs `ePose`, `eLook`, `eExtra`, `eSpare` and `uTime`. */
export function heroSkeleton(m: HeroModel): string {
  const J = (n: string): V3 => {
    const j = m.joints[n];
    if (!j) throw new Error(`the hero model has no joint ${n}`);
    return j;
  };
  const arm = len(sub(J('elR'), J('shR'))) + len(sub(J('haR'), J('elR')));
  const leg = len(sub(J('knR'), J('hjR'))) + len(sub(J('anR'), J('knR')));
  const joints = [
    'hips',
    'chest',
    'neck',
    'head',
    'shR',
    'elR',
    'haR',
    'hjR',
    'knR',
    'anR',
    'cape',
    'cape2',
    'tail',
    'tail2',
    'pony',
    'pony2',
  ];
  return `
${joints.map((n) => `const vec3 J_${n} = ${vec(J(n))};`).join('\n')}
const float ARM = ${num(arm)}, LEG = ${num(leg)};
const float UA = ${num(len(sub(J('elR'), J('shR'))))}, FA = ${num(len(sub(J('haR'), J('elR'))))};
const float TH = ${num(len(sub(J('knR'), J('hjR'))))}, SH = ${num(len(sub(J('anR'), J('knR'))))};
// The limbs' frames at rest, turned back (their rows are the frame's columns).
const vec3 ARM_POLE = vec3(0.35, -0.25, -1.0), LEG_POLE = vec3(0.12, 0.0, 1.0);
const mat3 UA0 = ${frame(sub(J('elR'), J('shR')), [0.35, -0.25, -1])};
const mat3 FA0 = ${frame(sub(J('haR'), J('elR')), [0.35, -0.25, -1])};
const mat3 TH0 = ${frame(sub(J('knR'), J('hjR')), [0.12, 0, 1])};
const mat3 SH0 = ${frame(sub(J('anR'), J('knR')), [0.12, 0, 1])};

vec3 hHip, hChest, hHead, hHandL, hHandR, hFootL, hFootR, hBlade;
float hDraw, hStream;
bool gCannon = false;
// The joints and turns the bones are made of.
vec3 gShL, gShR, gElL, gElR, gHjL, gHjR, gKnL, gKnR, gPoleL, gPoleR, gLegPole, gGripL;
mat3 gHips, gChest, gHeadR, gToeL, gToeR;
float gHit;

float spareField(float unit) { return floor((eSpare + 0.5) / unit); }
float gearBit(float b) { return mod(spareField(b), 2.0); }
float faceOf() { return mod(spareField(8.0), 8.0); }
float hairStyleOf() { return mod(spareField(16384.0), 8.0); }
float cloakOf() { return spareField(131072.0); }
// The Emberwright and the Glossator.
bool robed() { return (eExtra > 1.5 && eExtra < 2.5) || (eExtra > 4.5 && eExtra < 5.5); }
vec2 wayOf() { float a = mod(spareField(256.0), 64.0) * (TAU / 64.0); return vec2(sin(a), cos(a)); }

mat3 turnX(float a) { float c = cos(a), s = sin(a); return mat3(1.0, 0.0, 0.0, 0.0, c, s, 0.0, -s, c); }
mat3 turnY(float a) { float c = cos(a), s = sin(a); return mat3(c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c); }
mat3 turnZ(float a) { float c = cos(a), s = sin(a); return mat3(c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0); }
vec3 flip(vec3 v, float side) { return vec3(v.x * side, v.yz); }

// Two bones from a to b (b comes in reach of them), the middle joint on the pole's side.
vec3 bend(vec3 a, inout vec3 b, float l1, float l2, vec3 pole) {
  vec3 d = b - a;
  float l = length(d);
  vec3 u = d / max(l, 1e-4);
  // Near its full length a limb slows instead of snapping straight.
  float top = (l1 + l2) * 0.995, knee = top * 0.9;
  if (l > knee) l = knee + (top - knee) * (1.0 - exp(-(l - knee) / (top - knee)));
  l = max(l, abs(l1 - l2) + 0.03);
  b = a + u * l;
  float h = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l);
  vec3 p = pole - u * dot(pole, u);
  return a + u * h + p / max(length(p), 1e-4) * sqrt(max(l1 * l1 - h * h, 0.0));
}
mat3 limb(vec3 d, vec3 pole) {
  vec3 y = normalize(d), x = cross(y, pole);
  x /= max(length(x), 1e-4);
  return mat3(x, y, cross(x, y));
}
// A path through three places, f from 0 to 1.
vec3 path3(vec3 a, vec3 b, vec3 c, float f) { return mix(mix(a, b, f), mix(b, c, f), f); }

// One leg's foot at walk phase w: along is how far, the result's y its lift; pitch turns the toes down (positive).
vec2 stride(float w, float run, float lift, out float pitch) {
  float s = sin(w), c = cos(w);
  // Off the ground: the heel comes up behind first, then the knee carries it ahead.
  float up = max(cos(w - 0.75 * run), 0.0);
  pitch = mix(0.35, 0.95, run) * smoothstep(0.25, -0.75, s + 0.35 * c) * smoothstep(-0.95, -0.1, c + 0.45 * max(-s, 0.0)) - 0.28 * smoothstep(0.45, 1.0, s);
  return vec2(s, up * up * (1.6 - 0.6 * up) * lift);
}

void basePose() {
  float w = ePose.x, act = ePose.y, at = ePose.z, mv = ePose.w;
  float s = sin(w), c = cos(w), K = ARM / 0.33, G = LEG / 0.42;
  float seed = eLook.x * 6.28;
  float breath = sin(uTime * 1.9 + seed), slow = sin(uTime * 0.83 + seed * 1.7);
  float run = smoothstep(0.8, 1.0, mv), still = 1.0 - min(mv * 1.4, 1.0);
  vec2 way = wayOf();
  float side = abs(way.x), back = max(-way.y, 0.0);
  float ahead = way.y > 0.0 ? way.y : 0.35 * way.y;
  hStream = mv * clamp(way.y + 0.3 * side, 0.0, 1.0);
  hDraw = 0.0;
  bool shield = eExtra < 0.5 && gearBit(1.0) > 0.5;
  bool both = eExtra < 0.5 && gearBit(2.0) > 0.5 && gearBit(64.0) < 0.5;

  // ---- what the action does to the body ----
  float a1 = act > 0.5 && act < 1.5 ? 1.0 : 0.0, a2 = act > 1.5 && act < 2.5 ? 1.0 : 0.0;
  float a3 = act > 2.5 && act < 3.5 ? 1.0 : 0.0, a4 = act > 3.5 && act < 4.5 ? 1.0 : 0.0, a5 = act > 4.5 && act < 5.5 ? 1.0 : 0.0;
  float into = smoothstep(0.0, 0.1, at), wind = smoothstep(0.0, 0.24, at), cut = smoothstep(0.2, 0.52, at), rec = smoothstep(0.6, 1.0, at);
  // The swing's angle: from ahead, back over the shoulder, then across (humanoid.js's times).
  float ang = mix(mix(0.5, 2.15, wind), -1.15, cut);
  float swing = a1 * into * (1.0 - rec);
  float gather = a2 * smoothstep(0.0, 0.36, at) * (1.0 - smoothstep(0.4, 0.52, at));
  float push = a2 * smoothstep(0.36, 0.5, at) * (1.0 - smoothstep(0.7, 1.0, at));
  float raise = a5 * smoothstep(0.0, 0.18, at) * (1.0 - smoothstep(0.7, 1.0, at));
  gHit = a3 * (1.0 - at) * (1.0 - at * 0.4);
  float strikeDown = swing * cut;

  // ---- hips ----
  float apart = s * s;
  float bob = mix(abs(c) * 0.03 - 0.012, apart * 0.12 - 0.055, run) * mv;
  float stepIn = swing * still;
  hHip = J_hips + vec3(0.0, bob * G + (0.005 * breath - 0.008) * still, 0.0);
  hHip += vec3(0.012 * slow * still, -0.035 * stepIn * (0.4 + cut) - 0.05 * gHit - 0.02 * gather, 0.07 * strikeDown * still - 0.05 * swing * (1.0 - cut) - 0.06 * gHit);
  float turn = 0.3 * s * mv * (1.0 - 0.6 * side) + swing * ang * 0.2 * (0.4 + 0.6 * still) + 0.5 * raise;
  float lean = mv * mix(0.06, 0.2, run);
  gHips = turnY(turn) * turnZ(0.1 * c * run * mv) * turnX(lean * 0.45 * ahead + 0.1 * strikeDown - 0.12 * gHit);
  if (a4 > 0.5) { hHip = J_hips + vec3(0.0, -0.11 * G, 0.04); gHips = turnX(0.5); }

  // ---- chest and head ----
  float twist = -0.62 * s * mv * mix(0.55, 1.0, run) * (1.0 - 0.7 * side) + swing * ang * 0.34 + 0.35 * raise - 0.12 * gather;
  float bow = lean * ahead * 0.8 + 0.2 * strikeDown - 0.1 * swing * (1.0 - cut) + 0.16 * push - 0.16 * gather - 0.35 * gHit + 0.03 * still + 0.012 * breath * still;
  gChest = gHips * turnY(twist) * turnZ(-0.16 * way.x * lean * 4.0 - 0.1 * c * run * mv) * turnX(bow);
  if (a4 > 0.5) gChest = turnX(0.85);
  vec3 waist = mix(J_hips, J_chest, 0.45);
  hChest = hHip + gHips * (waist - J_hips) + gChest * (J_chest - waist);
  vec3 neck = hChest + gChest * (J_neck - J_chest);
  // The head keeps its eyes ahead: it takes back most of what the trunk turned.
  float look = 0.07 * slow * still;
  gHeadR = turnY((turn + twist) * 0.16 + look) * turnZ(0.05 * s * mv + 0.02 * slow * still) * turnX(lean * 0.35 * ahead + 0.06 * strikeDown - 0.3 * gHit + 0.1 * push - 0.08 * gather - 0.1 * raise);
  if (a4 > 0.5) gHeadR = turnX(0.3);
  hHead = neck + gHeadR * (J_head - J_neck);

  // ---- feet ----
  float reach = (robed() ? 0.33 : 0.42) * mv / (1.0 + 0.4 * side + 0.25 * back);
  float lift = mix(0.09, robed() ? 0.11 : 0.25, run) * min(1.0, mv * 1.5) * (1.0 - 0.3 * side);
  float air = run * mv * apart * 0.1 * (1.0 - 0.5 * side);
  float apartBy = (way.x < 0.0 ? -1.0 : 1.0) * PI * (1.0 - 0.667 * side * side);
  float pL, pR;
  vec2 fL = stride(w, run, lift, pL), fR = stride(w + apartBy, run, lift, pR);
  // Standing it is a small stance, one foot ahead; running the feet come under the body.
  float wide = mix(J_anR.x * 1.12, J_anR.x * 0.72, mv) + 0.085 * side * mv, stagger = 0.04 * side * mv;
  vec3 along = vec3(way.x, 0.0, way.y) * reach;
  hFootL = vec3(-wide, J_anR.y + fL.y + air, stagger - 0.05 * run * way.y + 0.035 * still) + along * fL.x;
  hFootR = vec3(wide, J_anR.y + fR.y + air, -stagger - 0.05 * run * way.y - 0.03 * still) + along * fR.x;
  float goes = mv * way.y;
  pL *= goes; pR *= goes;
  // A standing swing steps into it.
  hFootL += vec3(-0.02, 0.0, 0.15) * stepIn * (0.25 + 0.75 * cut);
  hFootR += vec3(0.03, 0.0, -0.09) * stepIn;
  hFootR.z -= 0.09 * gHit; hFootL.z += 0.05 * gHit;
  hFootL.z += 0.07 * (push + raise) * still; hFootR.z -= 0.07 * (push + raise) * still;
  if (a4 > 0.5) { hFootL = vec3(-0.09, 0.1, 0.4 * G); hFootR = vec3(0.09, 0.24, -0.5 * G); pL = -0.2; pR = 1.1; }
  // Toes down lift the ankle: the ball of the foot stays where it is.
  hFootL.y += 0.1 * max(pL, 0.0) * (1.0 - min(fL.y * 8.0, 1.0)); hFootR.y += 0.1 * max(pR, 0.0) * (1.0 - min(fR.y * 8.0, 1.0));
  gHjL = hHip + gHips * (flip(J_hjR, -1.0) - J_hips);
  gHjR = hHip + gHips * (J_hjR - J_hips);
  gLegPole = normalize(vec3(0.0, 0.0, 1.0) + 0.35 * vec3(way.x * mv, 0.0, 0.0));
  gKnL = bend(gHjL, hFootL, TH, SH, gLegPole + vec3(-0.12, 0.0, 0.0));
  gKnR = bend(gHjR, hFootR, TH, SH, gLegPole + vec3(0.12, 0.0, 0.0));
  float open = 0.24 * (1.0 - 0.8 * mv);
  gToeL = turnY(-open + turn * 0.3) * turnX(pL);
  gToeR = turnY(open * 1.15 + turn * 0.3) * turnX(pR);

  // ---- arms: places from the shoulder, in the chest's turn ----
  gShL = hChest + gChest * (flip(J_shR, -1.0) - J_chest);
  gShR = hChest + gChest * (J_shR - J_chest);
  float f = 0.5 + 0.5 * s * (1.0 - 0.5 * side);
  vec3 hangL = vec3(-0.075, -0.275 + 0.006 * breath, 0.065), hangR = vec3(0.055, -0.185 + 0.006 * breath, 0.2);
  if (shield) hangL = vec3(-0.07, -0.2 + 0.006 * breath, 0.17);
  // Walking the arms swing nearly straight; running the elbows are bent and the fists pump.
  vec3 pumpL = path3(vec3(0.075, -0.11, 0.235), vec3(-0.075, -0.3, 0.075), vec3(-0.1, -0.15, -0.175), f);
  vec3 pumpR = path3(vec3(0.09, -0.18, -0.15), vec3(0.085, -0.3, 0.08), vec3(-0.03, -0.12, 0.25), f);
  vec3 walkL = path3(vec3(-0.03, -0.25, 0.17), vec3(-0.07, -0.34, 0.03), vec3(-0.07, -0.26, -0.13), f);
  vec3 walkR = path3(vec3(0.07, -0.25, -0.05), vec3(0.06, -0.27, 0.12), vec3(0.03, -0.2, 0.2), f);
  if (shield) { pumpL = mix(pumpL, vec3(-0.03, -0.17, 0.2), 0.6); walkL = mix(walkL, hangL, 0.6); }
  vec3 hL = mix(hangL, mix(walkL, pumpL, run), min(mv * 1.6, 1.0)), hR = mix(hangR, mix(walkR, pumpR, run), min(mv * 1.6, 1.0));
  vec3 poleL = vec3(-0.35, -0.25, -1.0), poleR = vec3(0.35, -0.25, -1.0);
  hBlade = normalize(vec3(0.2, 0.9 - 0.1 * run, 0.42 - 0.2 * run));
  mat3 upright = mat3(1.0);
  hHandL = gShL + gChest * hL * K;
  hHandR = gShR + gChest * hR * K;
  if (a1 > 0.5) {
    float high = wind * (1.0 - cut);
    vec3 strike = hChest + vec3(sin(ang) * 0.5, 0.1 + 0.3 * high - 0.1 * cut, cos(ang) * 0.5) * K;
    // The blade trails the hand in the wind-up and whips past it in the cut.
    float lead = ang + 0.5 * wind * (1.0 - cut) - 0.45 * cut * (1.0 - cut) * 4.0;
    vec3 edge = normalize(vec3(sin(lead), 0.25 + 0.75 * high - 0.2 * cut, cos(lead)));
    float on = into * (1.0 - rec);
    hHandR = mix(hHandR, strike, on);
    hBlade = normalize(mix(hBlade, edge, on));
    // The other arm balances.
    hHandL = mix(hHandL, gShL + gChest * (shield ? vec3(-0.02, -0.12, 0.2) : vec3(-0.2, -0.16, mix(0.17, -0.12, cut))) * K, on);
    poleR = mix(poleR, vec3(0.6, -0.7, -0.4), on);
  } else if (a2 > 0.5) {
    vec3 gL = hChest + gChest * vec3(-0.2, 0.17, 0.2) * K, gR = hChest + gChest * vec3(0.23, 0.22, 0.12) * K;
    vec3 tL = hChest + gChest * vec3(-0.1, 0.13, 0.47) * K, tR = hChest + gChest * vec3(0.14, 0.17, 0.42) * K;
    hHandL = mix(mix(hHandL, gL, gather), tL, push);
    hHandR = mix(mix(hHandR, gR, gather), tR, push);
    poleL = vec3(-0.9, -0.8, -0.3);
    poleR = vec3(0.9, -0.8, -0.3);
    hBlade = normalize(mix(hBlade, vec3(0.0, 0.62, 0.78), max(gather * 0.6, push)));
  } else if (a3 > 0.5) {
    hHandL += vec3(-0.08, 0.16, 0.06) * gHit * K;
    hHandR += vec3(0.08, 0.14, 0.02) * gHit * K;
  } else if (a4 > 0.5) {
    hHandL = hChest + vec3(-0.27, -0.06, -0.26) * K;
    hHandR = hChest + vec3(0.3, -0.12, -0.22) * K;
    hBlade = normalize(vec3(0.2, 0.22, -0.95));
  } else if (a5 > 0.5 && gCannon) {
    float on = smoothstep(0.0, 0.14, at) * (1.0 - smoothstep(0.72, 1.0, at));
    float kick = smoothstep(0.3, 0.36, at) * (1.0 - smoothstep(0.36, 0.6, at));
    hHandR = mix(hHandR, hChest + vec3(0.14, 0.12 + 0.03 * kick, 0.42 - 0.07 * kick) * K, on);
    hHandL = mix(hHandL, hChest + vec3(-0.02, 0.02, 0.3) * K, on * 0.85);
    hDraw = on;
  } else if (a5 > 0.5) {
    float pull = smoothstep(0.1, 0.5, at) * (1.0 - smoothstep(0.52, 0.58, at));
    float loose = smoothstep(0.52, 0.6, at);
    vec3 cheek = hHead + vec3(0.12, -0.12, 0.06) * K;
    vec3 bowHand = hChest + vec3(-0.05, 0.17, 0.5) * K;
    hHandL = mix(hHandL, bowHand, raise);
    hHandR = mix(hHandR, mix(mix(bowHand + vec3(0.03, 0.0, -0.18), cheek, pull), cheek + vec3(0.14, 0.02, -0.1), loose), raise);
    poleR = vec3(1.0, 0.1, -0.5);
    hDraw = pull;
  }
  if (both) hHandL = mix(hHandL, hHandR - hBlade * 0.15, 1.0 - 0.8 * mv * (1.0 - swing));
  gPoleL = gChest * poleL;
  gPoleR = gChest * poleR;
  gElL = bend(gShL, hHandL, UA, FA, gPoleL);
  gElR = bend(gShR, hHandR, UA, FA, gPoleR);
  gGripL = both ? hBlade : gChest * vec3(0.15, 0.1, 1.0);
}

vec3 kneeOf(float side) { return side < 0.0 ? gKnL : gKnR; }

// A hand that holds something along grip, its wrist towards the elbow.
mat3 handTurn(vec3 grip, vec3 hand, vec3 elbow) {
  vec3 z = normalize(grip), y = elbow - hand;
  y -= z * dot(y, z);
  // Nearly along the arm: lean on the chest's up instead, so it does not flip.
  y = normalize(y / max(length(elbow - hand), 1e-4) + gChest[1] * 0.12 + 1e-4);
  y = normalize(y - z * dot(y, z));
  return mat3(cross(y, z), y, z);
}

const int B_hips = 0, B_chest = 1, B_head = 2, B_cape1 = 15, B_cape2 = 16, B_tail1 = 17, B_tail2 = 18, B_pony1 = 19, B_pony2 = 20, B_shield = 21, B_staff = 22;

mat3 capeTurn(float k) {
  float wave = sin(uTime * 2.6 + eLook.x * 7.0 - 1.1 * k);
  return turnX(0.1 * k + (0.5 + 0.08 * k) * hStream + 0.03 * wave * (1.0 + hStream)) * turnZ(0.035 * sin(uTime * 1.7 + eLook.x * 5.0 - k) + 0.07 * sin(ePose.x) * ePose.w);
}
mat3 tailTurn(float k) {
  float wave = sin(uTime * 3.0 + eLook.x * 9.0 - 1.3 * k);
  return turnY(0.22 * wave * (0.4 + hStream)) * turnX((0.75 + 0.35 * k) * hStream + 0.07 * wave);
}

// A bone in the pose: its turn from rest, and its joint at rest and now.
void boneAt(int b, out mat3 R, out vec3 J, out vec3 P) {
  if (b == 0) { R = gHips; J = J_hips; P = hHip; }
  else if (b == 1) { R = gChest; J = J_chest; P = hChest; }
  else if (b == 2) { R = gHeadR; J = J_head; P = hHead; }
  else if (b <= 14) {
    float side = (b & 1) == 1 ? -1.0 : 1.0;
    bool l = side < 0.0;
    mat3 F, F0;
    if (b <= 4) { J = flip(J_shR, side); P = l ? gShL : gShR; F = limb((l ? gElL : gElR) - P, l ? gPoleL : gPoleR); F0 = UA0; }
    else if (b <= 6) { J = flip(J_elR, side); P = l ? gElL : gElR; F = limb((l ? hHandL : hHandR) - P, l ? gPoleL : gPoleR); F0 = FA0; }
    else if (b <= 8) {
      J = flip(J_haR, side); P = l ? hHandL : hHandR;
      R = handTurn(l ? gGripL : hBlade, P, l ? gElL : gElR);
      return;
    }
    else if (b <= 10) { J = flip(J_hjR, side); P = l ? gHjL : gHjR; F = limb((l ? gKnL : gKnR) - P, gLegPole + vec3(0.12 * side, 0.0, 0.0)); F0 = TH0; }
    else if (b <= 12) { J = flip(J_knR, side); P = l ? gKnL : gKnR; F = limb((l ? hFootL : hFootR) - P, gLegPole + vec3(0.12 * side, 0.0, 0.0)); F0 = SH0; }
    else { J = flip(J_anR, side); P = l ? hFootL : hFootR; R = l ? gToeL : gToeR; return; }
    // The left limb's frame at rest is the right one's mirrored.
    if (l) F0 = mat3(F0[0] * vec3(1.0, -1.0, -1.0), F0[1] * vec3(-1.0, 1.0, 1.0), F0[2] * vec3(-1.0, 1.0, 1.0));
    R = F * transpose(F0);
  }
  else if (b <= 16) {
    mat3 R1 = turnY(atan(gChest[2].x, gChest[2].z) * 0.6) * capeTurn(0.0);
    vec3 P1 = hChest + gChest * (J_cape - J_chest);
    if (b == 15) { R = R1; J = J_cape; P = P1; }
    else { R = R1 * capeTurn(1.0); J = J_cape2; P = P1 + R1 * (J_cape2 - J_cape); }
  }
  else if (b <= 18) {
    mat3 R1 = gChest * tailTurn(0.0);
    vec3 P1 = hChest + gChest * (J_tail - J_chest);
    if (b == 17) { R = R1; J = J_tail; P = P1; }
    else { R = R1 * tailTurn(1.0); J = J_tail2; P = P1 + R1 * (J_tail2 - J_tail); }
  }
  else if (b <= 20) {
    mat3 R1 = gHeadR * turnX(0.4 * hStream + 0.035 * sin(uTime * 2.3 + eLook.x * 8.0));
    vec3 P1 = hHead + gHeadR * (J_pony - J_head);
    if (b == 19) { R = R1; J = J_pony; P = P1; }
    else { R = R1 * turnX(0.45 * hStream + 0.05 * sin(uTime * 2.3 + eLook.x * 8.0 - 1.2)); J = J_pony2; P = P1 + R1 * (J_pony2 - J_pony); }
  }
  else if (b == 21) { R = gChest * turnY(0.1); J = flip(J_haR, -1.0); P = hHandL; }
  // A staff stands; a raised hand slides up it.
  else { R = turnX(0.5 * max(hBlade.z - 0.45, 0.0)) * turnZ(-0.06); J = J_haR; P = hHandR - R[1] * max(hHandR.y - J_haR.y - 0.16, 0.0); }
}

// A point at rest, carried by up to three bones; n and o are turned with it.
vec3 skin(vec3 p, ivec3 bones, vec3 weights, inout vec3 n, inout vec3 o) {
  vec3 q = vec3(0.0), n2 = vec3(0.0), o2 = vec3(0.0);
  for (int i = 0; i < 3; i++) {
    if (weights[i] < 0.002) continue;
    mat3 R;
    vec3 J, P;
    boneAt(bones[i], R, J, P);
    q += (P + R * (p - J)) * weights[i];
    n2 += R * n * weights[i];
    o2 += R * o * weights[i];
  }
  n = normalize(n2);
  o = normalize(o2);
  return q;
}
`;
}
