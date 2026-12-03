// The common figures of the monsters drawn only as meshes (`def.meshOnly`): what the entity pass marches for them until
// their model is ready, after it failed, and for good where the figures as meshes are off (iPhones and iPads,
// `?meshfigs=0`). Four simple bodies, in one program for all of them (passes/entities.js): a monster is the numbers it
// hands the program (`uStand`) and its own pencils, so one more monster adds no program.
//
// `def.standIn`, lengths in metres at scale 1, as the model is:
// - `body`: 'two' legs, 'four' legs, 'winged' (two legs, a neck, two wings) or a 'lump' that hops and opens its lid.
// - `height` and `radius`: to the top of the head, and half of how wide it stands.
// - `stride`: metres a turn of the legs, so that the feet do not slide (the walk clip's).
// - `horns` and `tail`: how long; a tail below 0 trails on the ground. None when not given.
// - `bulk`: what else the body has, 0 to 1. Two legs: a robe to the ground. Four: a mane. Lump: round (0) to a box (1).
//
// The poses are the clips' (baked/clips.ts): a blow draws back and lands at the middle of its progress.
import { glsl } from './vendor/gfx/shaderlib.js';

const BODIES = { two: 0, four: 1, winged: 2, lump: 3 };

/** What the entity pass and the sprite cache need of an archetype's stand-in: its numbers, and the sphere they fill. */
export function standInOf(def) {
  const s = def.standIn ?? {};
  const h = s.height ?? Math.min(def.boundY * 2, def.boundY + def.boundR);
  const r = s.radius ?? Math.min((def.lodR || def.boundR) * 0.55, h * 0.6);
  const body = BODIES[s.body ?? 'lump'];
  const horns = s.horns ?? 0;
  const tail = s.tail ?? 0;
  // The farthest a pose reaches from the sphere's middle, at half the height: the arms over the head or ahead, the head
  // and the tail of a beast, a wing's tip, the open lid.
  const reach = [
    Math.max(h * 0.62 + r * 0.3, h * 0.5 + horns),
    Math.max(r * 2.5, r + Math.abs(tail), h * 0.6 + horns),
    Math.max(h * 1.1 + r * 0.2, h * 0.55 + horns, h * 0.2 + Math.abs(tail)),
    Math.hypot(h * 0.85, r * 1.15),
  ][body];
  return {
    boundY: h * 0.5,
    boundR: reach,
    bound: new Float32Array([h * 0.5, reach]),
    shape: new Float32Array([body, h, r, 1 / (2.2 * (s.stride ?? 1.4)), horns, tail, s.bulk ?? 0, 0]),
  };
}

// Materials: 0 the body's pencil, 1 the second, 2 the accent, 3 ink, 4 the head (its eyes), 5 a wing's skin.
export const STAND_IN = {
  steps: 40,
  glsl: glsl`
uniform vec4 uStand[2];
int gBody;
float gH, gR, gHorn, gTail, gBulk;
// The stride's swing (right side, left the other way) and lift, the blow drawn back and landed, a crouch, the fall, and the sway of a tail.
float gSwing, gLiftR, gLiftL, gBack, gHit, gLow, gFall, gSway, gUp;
vec3 gHead, gNeck, gHand, gFrom;
mat2 gLean;
#define ADD(dd, mm) { float _t = (dd); if (_t < d) { d = _t; mat = mm; } }
void entPose() {
  gBody = int(uStand[0].x + 0.5);
  gH = uStand[0].y; gR = uStand[0].z;
  gHorn = uStand[1].x; gTail = uStand[1].y; gBulk = uStand[1].z;
  float mv = min(ePose.w, 1.2), k = saturate(ePose.z), id = floor(ePose.y + 0.5);
  float ph = ePose.x * uStand[0].w * TAU;
  gSwing = sin(ph) * mv;
  gLiftR = max(cos(ph), 0.0) * mv; gLiftL = max(-cos(ph), 0.0) * mv;
  float breath = sin(uTime * 1.9 + eLook.x * 6.28);
  gBack = 0.0; gHit = 0.0; gLow = 0.0; gFall = 0.0;
  gUp = abs(cos(ph)) * 0.035 * mv + 0.008 * breath;
  gSway = 0.16 * sin(ph) * mv + 0.07 * sin(uTime * 1.3 + eLook.x * 9.0);
  if (id == 5.0) gFall = k * k;
  else if (id == 7.0) gBack = 0.45 * sin(k * PI);
  else if (id == 13.0) { gBack = 0.5 * smoothstep(0.0, 0.4, k); gLow = gBack; }
  else if (id == 14.0) { gHit = 0.6; gUp += 0.12 * abs(sin(ePose.z * PI)); gSwing = sin(ePose.z * TAU); }
  else if (id == 15.0) { gLow = smoothstep(0.0, 0.15, k) * smoothstep(1.0, 0.85, k); gSway += 0.2 * sin(k * 12.0) * gLow; }
  else if (id == 1.0 || id == 3.0 || id > 11.0) {
    gBack = smoothstep(0.0, 0.32, k) * smoothstep(0.5, 0.4, k);
    gHit = smoothstep(0.4, 0.5, k) * smoothstep(1.0, 0.62, k);
  }
  gUp *= gH;
  if (gBody == 0) {
    // A wide one carries its head low before its chest.
    float wide = saturate((gR / gH - 0.32) * 10.0);
    gHead = vec3(0.0, (0.875 - 0.1 * wide) * gH, (0.1 + 0.75 * wide) * gR);
    gFrom = vec3(0.78 * gR, 0.72 * gH, 0.0);
    gHand = mix(vec3(1.02 * gR, 0.42 * gH, 0.1 * gH), vec3(0.85 * gR, 1.0 * gH, -0.06 * gH), gBack);
    gHand = mix(gHand, vec3(0.42 * gR, 0.5 * gH, 0.44 * gH), gHit);
    gLean = rot2(0.22 * gHit - 0.16 * gBack + 0.3 * gLow);
  } else if (gBody == 1) {
    gNeck = vec3(0.0, 0.62 * gH, 0.75 * gR);
    gHead = vec3(gSway * 0.15, (0.84 - 0.22 * gBack - 0.14 * gHit - 0.3 * gLow) * gH, (1.25 - 0.2 * gBack + 0.4 * gHit) * gR);
    gLean = rot2(0.14 * gBack - 0.2 * gHit);
  } else if (gBody == 2) {
    gNeck = vec3(0.0, 0.64 * gH, 0.2 * gR);
    gHead = vec3(gSway * 0.15, (0.9 + 0.04 * gBack - 0.2 * gHit - 0.25 * gLow) * gH, (0.75 - 0.35 * gBack + 0.75 * gHit) * gR);
    // The wing's root; the wing turns about it: up as the blow is drawn back, swept down and ahead as it lands.
    gFrom = vec3(0.35 * gR, 0.66 * gH, -0.1 * gR);
    gLean = rot2(0.5 + 0.05 * breath + 0.12 * gSwing + 0.5 * gBack - 0.75 * gHit - 0.5 * gLow);
  } else {
    float hop = fract(ph / TAU * 2.0);
    gUp = sin(hop * PI) * 0.13 * gH * mv;
    // A chest on its guard (the bit DISGUISED) stays shut.
    float open = eExtra > 3.5 && mod(eExtra, 8.0) > 3.5 ? 0.0 : 0.14 + 0.03 * breath + 0.12 * mv * sin(hop * PI);
    gLean = rot2(-mix(open, 1.0, max(gBack, gHit * 0.35)));
    gHead = vec3(0.0, 0.58 * gH, -0.7 * gR);
  }
}
// The figure's own space: falling over on its side, a step ahead with the blow.
vec3 own(vec3 p) {
  if (gFall > 0.0) {
    p.x += 0.45 * gH * gFall;
    p.y -= 0.55 * gR * gFall;
    p.xy = rot2(-1.45 * gFall) * p.xy;
  }
  p.y -= gUp;
  p.z -= (0.2 * gHit - 0.1 * gBack) * gR;
  return p;
}
// A bent leg: hip to foot, the foot a little ahead of the ankle.
float leg(vec3 m, vec3 hip, float swing, float lift, float r) {
  vec3 foot = vec3(hip.x * 1.12, r * 0.8 + lift * 0.09 * gH - gUp, hip.z + swing * 0.17 * gH);
  return min(sdTaper(m, hip, foot, r * 1.35, r * 0.8), sdCapsule(m, foot, foot + vec3(0.0, 0.0, r * 1.4), r * 0.85));
}
float horns(vec3 m, float r) {
  vec3 a = gHead + vec3(r * 0.55, r * 0.6, 0.0), b = a + vec3(0.42, 0.62, 0.1) * gHorn;
  return min(sdTaper(m, a, b, r * 0.3, r * 0.22), sdTaper(m, b, b + vec3(-0.12, 0.5, 0.2) * gHorn, r * 0.22, 0.008));
}
float tail(vec3 p, vec3 from, float r) {
  float len = abs(gTail), side = gSway * len;
  vec3 mid = from + (gTail > 0.0 ? vec3(side * 0.5, 0.25 * len, -0.42 * len) : vec3(side * 0.6, 0.0, -0.5 * len));
  if (gTail < 0.0) mid.y = r * 0.9;
  vec3 end = gTail > 0.0 ? mid + vec3(side * 0.5, 0.5 * len, 0.06 * len) : mid + vec3(-side * 1.2, 0.0, -0.46 * len);
  return min(sdTaper(p, from, mid, r, r * 0.7), sdTaper(p, mid, end, r * 0.7, r * 0.2));
}
float two(vec3 p, out float mat) {
  mat = 0.0;
  bool right = p.x > 0.0;
  vec3 m = vec3(abs(p.x), p.yz);
  float s = right ? gSwing : -gSwing, d = 1e3;
  if (gBulk > 0.5) {
    // A robe to the ground, its hem swinging.
    vec3 hem = vec3(0.0, 0.1 * gH, -0.12 * gR + 0.06 * gSwing * gR);
    d = max(sdTaper(p, hem, vec3(0.0, 0.74 * gH, 0.0), gR * 1.0, gR * 0.42), 0.03 - p.y) * 0.85;
  } else {
    d = leg(m, vec3(0.38 * gR, 0.45 * gH, 0.0), s, right ? gLiftR : gLiftL, 0.2 * gR);
    mat = 1.0;
  }
  // The upper body leans about the hips.
  m.yz -= vec2(0.45 * gH, 0.0);
  m.zy = gLean * m.zy;
  m.yz += vec2(0.45 * gH, 0.0);
  ADD(sdTaper(m, vec3(0.0, 0.5 * gH, 0.0), vec3(0.0, 0.7 * gH, 0.0), 0.46 * gR, 0.66 * gR), 0.0)
  float hr = 0.07 * gH + 0.12 * gR;
  ADD(sdEllipsoid(m - gHead, vec3(0.9, 1.05, 1.0) * hr), 4.0)
  vec3 hand = gHand;
  hand.z -= s * 0.13 * gH * (1.0 - gHit);
  vec3 elbow = mix(gFrom, hand, 0.5) + vec3(0.2 * gR, 0.0, -0.05 * gH);
  ADD(min(sdCapsule(m, gFrom, elbow, 0.19 * gR), sdCapsule(m, elbow, hand, 0.16 * gR)), 0.0)
  ADD(length(m - hand) - 0.27 * gR, 2.0)
  if (gHorn > 0.0) ADD(horns(m, hr), 3.0)
  return d;
}
float four(vec3 p, out float mat) {
  mat = 1.0;
  vec3 m = vec3(abs(p.x), p.yz);
  bool front = p.z > -0.1 * gR;
  // The far front leg goes with the near back one.
  bool with = (p.x > 0.0) == front;
  float d = leg(m, vec3(0.34 * gR, 0.46 * gH, (front ? 0.55 : -0.8) * gR), with ? gSwing : -gSwing, with ? gLiftR : gLiftL, 0.13 * gR);
  vec3 q = p;
  q.y -= 0.55 * gH;
  q.zy = gLean * q.zy;
  q.y += (0.55 + 0.1 * gLow) * gH;
  vec3 qm = vec3(abs(q.x), q.yz);
  float body = sdTaper(q, vec3(0.0, 0.55 * gH, -0.75 * gR), vec3(0.0, 0.58 * gH, 0.5 * gR), 0.36 * gR, 0.46 * gR);
  float hr = 0.08 * gH + 0.16 * gR;
  ADD(smin(body, sdTaper(q, gNeck, gHead, 0.32 * gR, hr * 0.8), 0.1 * gR), 0.0)
  ADD(min(length(q - gHead) - hr, sdTaper(q, gHead, gHead + vec3(0.0, -0.35, 1.75) * hr, hr * 0.75, hr * 0.42)), 4.0)
  if (gHorn > 0.0) ADD(horns(qm, hr), 3.0)
  if (gBulk > 0.0) {
    vec3 c = q - mix(gNeck, gHead, 0.5);
    float a = atan(c.y, c.x);
    ADD(sdEllipsoid(c, vec3(1.0, 1.0, 0.45) * gR * gBulk * (0.78 + 0.13 * cos(a * 9.0))) * 0.6, 3.0)
  }
  if (gTail != 0.0) ADD(tail(gTail > 0.0 ? q : p, vec3(0.0, 0.55 * gH, -gR), 0.17 * gR), 2.0)
  return d;
}
float winged(vec3 p, out float mat) {
  mat = 1.0;
  bool right = p.x > 0.0;
  vec3 m = vec3(abs(p.x), p.yz);
  float d = leg(m, vec3(0.34 * gR, 0.4 * gH, -0.1 * gR), right ? gSwing : -gSwing, right ? gLiftR : gLiftL, 0.18 * gR);
  float body = sdTaper(p, vec3(0.0, 0.42 * gH, -0.35 * gR), gNeck, 0.48 * gR, 0.42 * gR);
  float hr = 0.07 * gH + 0.1 * gR;
  ADD(smin(body, sdTaper(p, gNeck, gHead, 0.3 * gR, hr * 0.7), 0.12 * gR), 0.0)
  ADD(min(length(p - gHead) - hr, sdTaper(p, gHead, gHead + vec3(0.0, -0.4, 1.8) * hr, hr * 0.75, hr * 0.4)), 4.0)
  if (gHorn > 0.0) ADD(horns(m, hr), 3.0)
  if (gTail != 0.0) ADD(tail(p, vec3(0.0, 0.4 * gH, -0.6 * gR), 0.26 * gR), 0.0)
  // A wing: a thin sheet from the shoulder out, its trailing edge in points, and the bone along its leading edge.
  vec3 w = m - gFrom;
  w.xy = gLean * w.xy;
  w.zy = rot2(0.75) * w.zy;
  float span = 0.95 * gH, u = saturate(w.x / span);
  float chord = 0.62 * gH * (1.0 - 0.8 * u) * (0.72 + 0.28 * abs(cos(u * 3.0 * PI)));
  float sheet = max(max(abs(w.y) - 0.012 * gH, abs(w.z + chord * 0.5) - chord * 0.5), max(-w.x, w.x - span)) * 0.55;
  ADD(sheet, 5.0)
  ADD(sdTaper(w, vec3(0.0), vec3(span, 0.0, 0.0), 0.045 * gH, 0.018 * gH), 2.0)
  return d;
}
float lump(vec3 p, out float mat) {
  mat = 0.0;
  vec3 half_ = vec3(0.92 * gR, 0.29 * gH, 0.7 * gR);
  float r = mix(0.95, 0.12, gBulk) * min(half_.y, half_.z);
  float d = sdRoundBox(p - vec3(0.0, half_.y, 0.0), half_, r);
  // The lid turns about the top of its back.
  vec3 q = p - gHead;
  q.zy = gLean * q.zy;
  q -= vec3(0.0, 0.19 * gH, 0.7 * gR);
  float lid = sdRoundBox(q, vec3(half_.x * 1.04, 0.21 * gH, half_.z * 1.06), mix(0.95, 0.7, gBulk) * 0.21 * gH);
  ADD(lid, 4.0)
  vec3 m = vec3(abs(p.x), p.yz);
  // Teeth along the lip, and the tongue of a blow.
  float tx = clamp(floor(m.x / (0.2 * gR)), 0.0, 3.0) + 0.5;
  ADD(sdConeUp(m - vec3(tx * 0.2 * gR, 0.56 * gH, 0.56 * gR), 0.08 * gR, 0.13 * gH) * 0.8, 2.0)
  if (gHit > 0.01) ADD(sdTaper(p, vec3(0.0, 0.56 * gH, 0.0), vec3(0.0, 0.5 * gH, (0.5 + 0.75 * gHit) * gR), 0.16 * gR, 0.22 * gR), 2.0)
  return d;
}
float entMap(vec3 p, out float mat) {
  p = own(p);
  if (gBody == 0) return two(p, mat) * 0.9;
  if (gBody == 1) return four(p, mat) * 0.9;
  if (gBody == 2) return winged(p, mat) * 0.9;
  return lump(p, mat) * 0.9;
}
float hatch(vec3 q, float freq, float ang) {
  float u = q.x * cos(ang) + q.y * sin(ang) + q.z * 0.5;
  return penLine((fract(u * freq + vnoise(q.xz * 3.0 + q.y) * 0.4) - 0.5) / freq);
}
void entSurf(vec3 p, float mat, inout Surf s) {
  vec3 q = own(p);
  s.wrap = 0.35;
  if (mat > 4.5) { s.albedo = eColB; s.cover = 0.75; s.ink = hatch(q, 8.0, 0.4) * 0.45; return; }
  if (mat > 3.5) {
    s.albedo = eColA; s.cover = 0.8;
    // The eyes, on the front of the head and large enough to tell from afar where it looks.
    vec3 f;
    float r;
    if (gBody == 3) {
      f = q - gHead; f.zy = gLean * f.zy; f -= vec3(0.0, 0.2 * gH, 1.35 * gR);
      r = 0.19 * gR;
      if (gBulk > 0.5) {
        // A box has bands instead of a hide.
        if (abs(abs(q.x) - 0.55 * gR) < 0.1 * gR) { s.albedo = eColB; s.cover = 0.95; }
      }
      f.x = abs(f.x) - 0.36 * gR;
      if (mod(eExtra, 8.0) > 3.5) return;
    } else {
      f = q;
      if (gBody == 0) { f.yz -= vec2(0.45 * gH, 0.0); f.zy = gLean * f.zy; f.yz += vec2(0.45 * gH, 0.0); }
      if (gBody == 1) { f.y -= 0.55 * gH; f.zy = gLean * f.zy; f.y += (0.55 + 0.1 * gLow) * gH; }
      f -= gHead;
      float hr = 0.07 * gH + (gBody == 0 ? 0.12 : 0.1) * gR;
      r = 0.36 * hr;
      f = vec3(abs(f.x) - 0.45 * hr, f.y - 0.2 * hr, f.z);
    }
    if (f.z > 0.0) {
      float e = length(f.xy);
      if (e < r) { s.albedo = e < 0.5 * r ? INK_BLACK : P_MUSTARD; s.cover = 1.0; s.solid = 1.0; s.glow = e < 0.5 * r ? 0.0 : 0.6; return; }
    }
    s.ink = hatch(q, 11.0, 1.1) * 0.3;
    return;
  }
  if (mat > 2.5) {
    s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 0.85;
    // The Ink-Horned Warden's horn burns (baked/horned-warden.ts HORN_BURNS).
    if (mod(eExtra, 16.0) > 7.5) { s.albedo = eColC; s.glow = 0.8; }
    return;
  }
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.9; s.ink = hatch(q, 13.0, 0.7) * 0.25; return; }
  if (mat > 0.5) { s.albedo = eColB; s.cover = 0.85; s.ink = hatch(q, 12.0, 0.9) * 0.35; return; }
  s.albedo = eColA; s.cover = 0.82;
  if (gBody == 3 && gBulk > 0.5) {
    if (abs(abs(q.x) - 0.55 * gR) < 0.1 * gR) { s.albedo = eColB; s.cover = 0.95; return; }
    s.ink = penLine((fract(q.y * 6.0 / gH) - 0.5) / 6.0 * gH) * 0.6;
    return;
  }
  s.ink = max(hatch(q, 10.0, 1.15) * 0.45, hatch(q, 8.0, 2.2) * 0.4 * step(0.5, vnoise(q.xy * 3.0 + q.z)));
}
`,
};
