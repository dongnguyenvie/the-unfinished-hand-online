// The objects chapter 1's quests use and its cutscenes speak of (docs/story/quests/main-act-1.md): doorways, a mural,
// torn lines and the rest, drawn in the pencil style of the vendored figures. Every shape is procedural: no mesh, no
// bitmap. They are drawn by the entity pass as `PencilScene.props`, so they sit anywhere, can differ from one hero to
// the next, and leave the generated terrain (and its collision, shared with the server) as it is.
// Plain JavaScript like endgame-props.js: it registers into the vendored archetype table.
//
// Two archetypes, so only two programs compile: `story_object` (stands on the ground, inside a sphere of radius 1.25
// round (0, 1, 0)) and `story_mark` (lies flat, inside a disc of radius 1). `eExtra` picks the shape, the instance's
// `face` its state; `scale` sizes it. Materials are the `M_` numbers below.
import { registerArchetype } from './vendor/gfx/passes/entities.js';
import { glsl } from './vendor/gfx/shaderlib.js';

/** Shapes of `story_object` (`PencilEntity.extra`). */
export const STORY_OBJECT = {
  sweptDoorway: 0,
  atelierDoor: 1,
  keyholeDoor: 2,
  stashCounter: 3,
  noticeBoard: 4,
  still: 5,
  standingStone: 6,
  easel: 7,
  bench: 8,
  mural: 9,
  redStair: 10,
  redDoor: 11,
  cellarHatch: 12,
  hogPen: 13,
  banner: 14,
  ghostDoorframes: 15,
  ghostWell: 16,
  chalkHouse: 17,
  chalkWashing: 18,
  duelPost: 19,
  duelSign: 20,
};

/** Shapes of `story_mark` (`PencilEntity.extra`). */
export const STORY_MARK = {
  ghostRing: 0,
  ghostCross: 1,
  ghostFootprint: 2,
  inkStain: 3,
  seal: 4,
  /** `face`: 0 torn, 1 inked over, 2 a line drawn beside it, 3 wiped and drawn anew. */
  tornLine: 5,
  ghostLines: 6,
  wardInk: 7,
  inkPool: 8,
  wordScrap: 9,
  benchSketch: 10,
  chalkDash: 11,
};

const SHARED = glsl`
#define ADD(dd, mm) { float _t = (dd); if (_t < d) { d = _t; mat = mm; } }
#define M_STONE 0.0
#define M_WOOD 1.0
#define M_PAPER 2.0
#define M_INK 3.0
#define M_GLOW 4.0
#define M_CHALK 5.0
#define M_GHOST 6.0
#define M_LEAF 7.0
#define M_TINT 8.0
#define M_MUSTARD 9.0
#define M_VOID 10.0
void entPose() {}
float variant() { return floor(eSpare / 8.0 + 0.5); }
float hsh(float n) { return fract(sin(n * 91.7 + eLook.x * 7.1) * 43758.5); }
float seg(vec3 p, vec3 a, vec3 b, float r) { return sdCapsule(p, a, b, r); }
`;

const SURF = glsl`
void entSurf(vec3 p, float mat, inout Surf s) {
  float n = vnoise(p.xy * 6.0 + p.z * 4.0 + eLook.x * 9.0);
  int m = int(mat + 0.5);
  s.wrap = 0.35;
  if (m == 0) { s.albedo = mix(P_STONE, P_CLAY, 0.2 + 0.2 * n); s.cover = mix(0.55, 0.8, n);
    s.ink = penLine((fract(p.y * 3.1 + floor(p.x * 2.3) * 0.37) - 0.5) / 3.1) * 0.35; }
  else if (m == 1) { s.albedo = mix(P_BARK, P_UMBER, n * 0.6); s.cover = 0.8;
    s.ink = penLine((fract(p.x * 7.0 + vnoise(p.yz * 3.0) * 0.5) - 0.5) / 7.0) * 0.35; }
  else if (m == 2) { s.albedo = P_CREAM; s.cover = 0.35;
    s.ink = penLine((fract(p.y * 14.0 + p.z * 14.0) - 0.5) / 14.0) * step(0.45, vnoise(p.xz * 9.0 + p.y * 7.0)) * 0.7; }
  else if (m == 3) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 0.85; }
  else if (m == 4) { s.albedo = P_BUTTER; s.cover = 0.2; s.glow = 0.8; }
  else if (m == 5) { s.albedo = P_VERMILION; s.cover = mix(0.75, 0.95, n); s.glow = 0.12; }
  else if (m == 6) { s.albedo = mix(P_SKY, PAPER, 0.5); s.cover = mix(0.12, 0.34, n); s.glow = 0.2 + 0.3 * uNight; }
  else if (m == 7) { s.albedo = mix(P_SAGE, P_GREEN, n); s.cover = 0.8; }
  else if (m == 8) { s.albedo = eColA; s.cover = 0.85; }
  else if (m == 9) { s.albedo = P_MUSTARD; s.cover = 0.9; }
  else { s.albedo = P_INDIGO; s.cover = 0.97; s.occ = 0.4; }
}
`;

const OBJECT = glsl`
${SHARED}
// A door frame: jambs and lintel of half width w and height h, thickness t.
float doorFrame(vec3 p, float w, float h, float t) {
  vec3 q = vec3(abs(p.x), p.yz);
  float jamb = sdRoundBox(q - vec3(w, h * 0.5, 0.0), vec3(t, h * 0.5, t), 0.02);
  float lintel = sdRoundBox(p - vec3(0.0, h, 0.0), vec3(w + t * 1.8, t, t * 1.15), 0.02);
  return min(jamb, lintel);
}
float grass(vec3 p, vec3 at, float k) {
  vec3 q = p - at;
  float d = seg(q, vec3(0.0), vec3(0.05, 0.2 + 0.05 * k, 0.02), 0.012);
  d = min(d, seg(q, vec3(0.03, 0.0, 0.0), vec3(-0.08, 0.16, 0.0), 0.01));
  return min(d, seg(q, vec3(-0.02, 0.0, 0.01), vec3(0.11, 0.12, -0.02), 0.01));
}
float entMap(vec3 p, out float mat) {
  float d = 1e3; mat = M_STONE;
  int k = int(eExtra + 0.5);
  vec3 q = vec3(abs(p.x), p.yz);
  if (k == 0) {
    // A doorway alone in a field: a frame with nothing round it, a clean step, grass through it, a broom.
    d = doorFrame(p, 0.5, 1.8, 0.09);
    ADD(sdRoundBox(p - vec3(0.0, 0.05, 0.22), vec3(0.62, 0.05, 0.24), 0.02), M_PAPER)
    for (int i = 0; i < 5; i++) {
      float f = float(i);
      ADD(grass(p, vec3(-0.38 + 0.19 * f, 0.0, -0.12 - 0.08 * hsh(f)), hsh(f + 2.0)), M_LEAF)
    }
    ADD(seg(p, vec3(0.66, 0.05, 0.16), vec3(0.56, 1.05, 0.02), 0.022), M_WOOD)
    ADD(sdTaper(p, vec3(0.68, 0.0, 0.18), vec3(0.65, 0.24, 0.15), 0.11, 0.04), M_MUSTARD)
  } else if (k == 1 || k == 2) {
    // A door in a short wall; the master's has a keyhole with light behind it.
    float wall = sdRoundBox(p - vec3(0.0, 0.95, -0.1), vec3(0.72, 0.95, 0.1), 0.03);
    wall = max(wall, -sdBox(p - vec3(0.0, 0.8, -0.1), vec3(0.4, 0.8, 0.3)));
    d = wall;
    ADD(sdRoundBox(p - vec3(0.0, 0.8, -0.12), vec3(0.39, 0.79, 0.04), 0.01), M_WOOD)
    ADD(doorFrame(p - vec3(0.0, 0.0, -0.02), 0.44, 1.64, 0.05), M_STONE)
    ADD(sdRoundBox(p - vec3(0.0, 0.05, 0.1), vec3(0.55, 0.05, 0.16), 0.02), M_STONE)
    if (k == 1) {
      ADD(length(p - vec3(0.24, 0.8, -0.06)) - 0.045, M_MUSTARD)
      ADD(sdRoundBox(p - vec3(0.0, 1.78, -0.02), vec3(0.3, 0.1, 0.05), 0.02), M_PAPER)
    } else {
      float hole = min(length(p.xy - vec2(0.2, 0.86)) - 0.05, sdBox(vec3(p.xy - vec2(0.2, 0.78), 0.0), vec3(0.022, 0.08, 1.0)));
      ADD(max(hole, abs(p.z + 0.075) - 0.012), M_GLOW)
    }
  } else if (k == 3) {
    // Pell's counter: a stash chest and the open book.
    d = sdRoundBox(p - vec3(0.0, 0.36, 0.0), vec3(0.78, 0.36, 0.28), 0.03); mat = M_WOOD;
    ADD(sdRoundBox(p - vec3(0.0, 0.74, 0.0), vec3(0.86, 0.04, 0.34), 0.01), M_WOOD)
    ADD(sdRoundBox(p - vec3(-0.4, 0.94, 0.0), vec3(0.24, 0.16, 0.18), 0.07), M_TINT)
    ADD(sdBox(p - vec3(-0.4, 0.97, 0.19), vec3(0.04, 0.06, 0.02)), M_MUSTARD)
    vec3 b = p - vec3(0.34, 0.81, 0.04);
    b.y -= abs(b.x) * 0.18;
    ADD(sdRoundBox(b, vec3(0.28, 0.025, 0.2), 0.01), M_PAPER)
  } else if (k == 4) {
    // The warden's board on two posts, papers pinned to it.
    d = seg(q, vec3(0.6, 0.0, 0.0), vec3(0.6, 1.7, 0.0), 0.06); mat = M_WOOD;
    ADD(sdRoundBox(p - vec3(0.0, 1.18, 0.0), vec3(0.64, 0.44, 0.05), 0.02), M_WOOD)
    ADD(sdRoundBox(p - vec3(0.0, 1.7, 0.0), vec3(0.72, 0.05, 0.13), 0.02), M_WOOD)
    ADD(sdBox(p - vec3(-0.32, 1.26, 0.065), vec3(0.2, 0.24, 0.006)), M_PAPER)
    ADD(sdBox(p - vec3(0.14, 1.1, 0.065), vec3(0.18, 0.2, 0.006)), M_PAPER)
    ADD(sdBox(p - vec3(0.4, 1.38, 0.065), vec3(0.14, 0.14, 0.006)), M_PAPER)
    ADD(length(p - vec3(-0.32, 1.46, 0.08)) - 0.025, M_CHALK)
  } else if (k == 5) {
    // Odette's still: a brazier, a round flask over it, a coil of pipe to a jar.
    d = sdCylinder(p - vec3(-0.25, 0.0, 0.0), 0.28, 0.4); mat = M_STONE;
    ADD(sdEllipsoid(p - vec3(-0.25, 0.45, 0.0), vec3(0.2, 0.08, 0.2)), M_GLOW)
    ADD(length(p - vec3(-0.25, 0.78, 0.0)) - 0.28, M_TINT)
    ADD(seg(p, vec3(-0.25, 1.0, 0.0), vec3(-0.25, 1.35, 0.0), 0.06), M_TINT)
    ADD(seg(p, vec3(-0.25, 1.35, 0.0), vec3(0.4, 0.9, 0.0), 0.03), M_MUSTARD)
    ADD(sdRoundBox(p - vec3(0.45, 0.3, 0.0), vec3(0.17, 0.3, 0.17), 0.1), M_PAPER)
    ADD(seg(p, vec3(0.4, 0.9, 0.0), vec3(0.45, 0.6, 0.0), 0.03), M_MUSTARD)
  } else if (k == 6) {
    // The standing stone, with a mark in red chalk.
    vec3 s = p; s.x += s.y * 0.07;
    d = sdTaper(s, vec3(0.0, 0.0, 0.0), vec3(0.0, 1.7, 0.0), 0.42, 0.24) + 0.03 * sin(p.x * 11.0 + p.y * 7.0) * sin(p.z * 9.0);
    float rune = min(abs(length(p.xy - vec2(-0.07, 1.05)) - 0.14), sdBox(vec3(p.xy - vec2(-0.07, 0.78), 0.0), vec3(0.012, 0.2, 1.0))) - 0.022;
    ADD(max(rune, d - 0.02), M_CHALK)
    ADD(grass(p, vec3(0.45, 0.0, 0.2), 1.0), M_LEAF)
    ADD(grass(p, vec3(-0.5, 0.0, 0.1), 0.0), M_LEAF)
  } else if (k == 7) {
    // An easel with a sheet of vellum on it.
    d = seg(q, vec3(0.42, 0.0, 0.14), vec3(0.06, 1.75, 0.0), 0.035); mat = M_WOOD;
    ADD(seg(p, vec3(0.0, 0.0, -0.5), vec3(0.0, 1.7, -0.02), 0.035), M_WOOD)
    ADD(sdBox(p - vec3(0.0, 0.66, 0.12), vec3(0.42, 0.03, 0.05)), M_WOOD)
    vec3 v = p - vec3(0.0, 1.1, 0.07);
    ADD(sdRoundBox(v, vec3(0.38, 0.42, 0.012), 0.005), M_PAPER)
    ADD(max(doorFrame(v + vec3(0.0, 0.26, -0.016), 0.13, 0.46, 0.016), abs(v.z - 0.016) - 0.006), M_INK)
  } else if (k == 8) {
    // A new bench.
    d = sdRoundBox(p - vec3(0.0, 0.46, 0.04), vec3(0.8, 0.05, 0.24), 0.02); mat = M_WOOD;
    ADD(sdRoundBox(p - vec3(0.0, 0.86, -0.22), vec3(0.8, 0.14, 0.035), 0.02), M_WOOD)
    ADD(seg(q, vec3(0.68, 0.0, 0.2), vec3(0.68, 0.45, 0.2), 0.05), M_WOOD)
    ADD(seg(q, vec3(0.68, 0.0, -0.2), vec3(0.68, 0.96, -0.22), 0.05), M_WOOD)
  } else if (k == 9) {
    // The mural: a girl in red chalk, drawn with care (face, hair, apron folds), her hands only scribbles.
    d = sdRoundBox(p - vec3(0.0, 0.92, -0.12), vec3(0.8, 0.92, 0.1), 0.05) + 0.012 * sin(p.x * 13.0) * sin(p.y * 11.0);
    vec3 a = vec3(abs(p.x), p.y, 0.0);
    vec3 c = vec3(p.xy, 0.0);
    float f = abs(length(p.xy - vec2(0.0, 1.4)) - 0.17) - 0.022;
    // Hair over the head and two braids.
    f = min(f, max(abs(length(p.xy - vec2(0.0, 1.41)) - 0.23) - 0.026, 1.38 - p.y));
    f = min(f, seg(a, vec3(0.22, 1.4, 0.0), vec3(0.27, 1.14, 0.0), 0.03));
    f = min(f, length(a - vec3(0.27, 1.1, 0.0)) - 0.045);
    f = min(f, length(vec2(a.x - 0.065, p.y - 1.42)) - 0.024);
    f = min(f, seg(c, vec3(-0.05, 1.31, 0.0), vec3(0.05, 1.31, 0.0), 0.014));
    // Dress, apron and its folds.
    f = min(f, seg(a, vec3(0.08, 1.2, 0.0), vec3(0.38, 0.38, 0.0), 0.026));
    f = min(f, seg(c, vec3(-0.38, 0.38, 0.0), vec3(0.38, 0.38, 0.0), 0.026));
    f = min(f, seg(c, vec3(-0.14, 0.92, 0.0), vec3(0.14, 0.92, 0.0), 0.02));
    f = min(f, seg(a, vec3(0.1, 0.92, 0.0), vec3(0.17, 0.46, 0.0), 0.016));
    f = min(f, seg(c, vec3(0.0, 0.88, 0.0), vec3(0.0, 0.48, 0.0), 0.012));
    f = min(f, seg(a, vec3(0.1, 0.38, 0.0), vec3(0.11, 0.18, 0.0), 0.022));
    // Arms out.
    f = min(f, seg(a, vec3(0.1, 1.15, 0.0), vec3(0.44, 0.9, 0.0), 0.024));
    // The hands: loops that never became fingers.
    vec2 h = vec2(a.x - 0.54, p.y - 0.83);
    for (int i = 0; i < 4; i++) {
      float fi = float(i);
      vec2 o = vec2(hsh(fi) - 0.5, hsh(fi + 5.0) - 0.5) * 0.13;
      f = min(f, abs(length((h - o) * vec2(1.0, 1.0 + 0.6 * hsh(fi + 9.0))) - 0.06 - 0.04 * hsh(fi + 3.0)) - 0.012);
    }
    ADD(max(f, abs(p.z + 0.015) - 0.015), M_CHALK)
  } else if (k == 10) {
    // The red stair: solid steps, their edges in red chalk.
    for (int i = 0; i < 5; i++) {
      float fi = float(i);
      float h = 0.16 + 0.2 * (4.0 - fi), z = -0.5 + 0.25 * fi;
      ADD(sdBox(p - vec3(0.0, h * 0.5, z), vec3(0.55, h * 0.5, 0.125)), M_STONE)
      ADD(seg(p, vec3(-0.56, h, z + 0.125), vec3(0.56, h, z + 0.125), 0.03), M_CHALK)
      ADD(seg(q, vec3(0.56, h, z - 0.125), vec3(0.56, h, z + 0.125), 0.025), M_CHALK)
    }
  } else if (k == 11) {
    // A door drawn in red chalk, standing in the dark.
    d = max(doorFrame(p, 0.5, 1.8, 0.035), abs(p.z) - 0.03); mat = M_CHALK;
    ADD(sdRoundBox(p - vec3(0.0, 0.89, -0.05), vec3(0.47, 0.89, 0.012), 0.005), M_VOID)
    ADD(abs(length(p - vec3(0.26, 0.85, 0.0)) - 0.06) - 0.016, M_CHALK)
  } else if (k == 12) {
    // The cellar hatch, standing open.
    d = max(sdBox(p - vec3(0.0, 0.1, 0.0), vec3(0.7, 0.1, 0.55)), -sdBox(p - vec3(0.0, 0.1, 0.0), vec3(0.54, 0.3, 0.39)));
    ADD(sdBox(p - vec3(0.0, 0.02, 0.0), vec3(0.54, 0.02, 0.39)), M_VOID)
    vec3 l = p - vec3(0.0, 0.2, -0.5);
    l.yz = rot2(-1.2) * l.yz;
    ADD(sdRoundBox(l - vec3(0.0, 0.0, 0.42), vec3(0.56, 0.04, 0.4), 0.015), M_WOOD)
  } else if (k == 13) {
    // A small pen: posts and two rails, open to the front.
    vec3 a = vec3(abs(p.x), p.y, p.z);
    d = seg(a, vec3(0.78, 0.0, 0.42), vec3(0.78, 0.62, 0.42), 0.055); mat = M_WOOD;
    ADD(seg(a, vec3(0.78, 0.0, -0.42), vec3(0.78, 0.62, -0.42), 0.055), M_WOOD)
    ADD(seg(p, vec3(0.0, 0.0, -0.42), vec3(0.0, 0.62, -0.42), 0.055), M_WOOD)
    for (int i = 0; i < 2; i++) {
      float y = 0.26 + 0.26 * float(i);
      ADD(seg(p, vec3(-0.78, y, -0.42), vec3(0.78, y, -0.42), 0.035), M_WOOD)
      ADD(seg(a, vec3(0.78, y, -0.42), vec3(0.78, y, 0.42), 0.035), M_WOOD)
    }
  } else if (k == 14) {
    // A studio's banner, in its colour.
    d = seg(p, vec3(0.0, 0.0, 0.0), vec3(0.0, 2.0, 0.0), 0.04); mat = M_WOOD;
    ADD(seg(p, vec3(0.0, 1.95, 0.0), vec3(0.55, 1.95, 0.0), 0.025), M_WOOD)
    vec3 c = p - vec3(0.3, 1.52, 0.0);
    c.z += 0.05 * sin(c.x * 7.0 + uTime * 1.6);
    float cloth = max(sdBox(c, vec3(0.24, 0.4, 0.014)), -(c.y + 0.4) + 0.16 - abs(c.x) * 0.65);
    ADD(cloth, M_TINT)
    ADD(max(abs(length(c.xy - vec2(0.0, 0.08)) - 0.1) - 0.022, abs(c.z) - 0.022), M_PAPER)
  } else if (k == 15) {
    // Doorframes nobody hung: pale chalk, three of them.
    mat = M_GHOST;
    d = max(doorFrame(p - vec3(-0.55, 0.0, 0.1), 0.2, 0.9, 0.018), abs(p.z - 0.1) - 0.016);
    ADD(max(doorFrame(p - vec3(0.08, 0.0, -0.2), 0.24, 1.25, 0.018), abs(p.z + 0.2) - 0.016), M_GHOST)
    ADD(max(doorFrame(p - vec3(0.62, 0.0, 0.16), 0.15, 0.68, 0.016), abs(p.z - 0.16) - 0.014), M_GHOST)
  } else if (k == 16) {
    // A well that is only its outline: a ghost of one, or (state 1) drawn in red chalk.
    float line = variant() < 0.5 ? M_GHOST : M_CHALK;
    d = sdTorusY(p - vec3(0.0, 0.02, 0.0), 0.55, 0.018); mat = line;
    ADD(sdTorusY(p - vec3(0.0, 0.5, 0.0), 0.55, 0.018), line)
    for (int i = 0; i < 6; i++) {
      float a = float(i) * 1.047;
      vec3 c = vec3(cos(a) * 0.55, 0.0, sin(a) * 0.55);
      ADD(seg(p, c, c + vec3(0.0, 0.5, 0.0), 0.014), line)
    }
    ADD(seg(q, vec3(0.55, 0.5, 0.0), vec3(0.55, 1.25, 0.0), 0.018), line)
    ADD(seg(q, vec3(0.7, 1.15, 0.0), vec3(0.0, 1.6, 0.0), 0.018), line)
  } else if (k == 17) {
    // A house of the town that was, in red chalk lines.
    mat = M_CHALK;
    vec3 a = vec3(abs(p.x), p.y, abs(p.z));
    d = seg(a, vec3(0.55, 0.0, 0.38), vec3(0.55, 0.95, 0.38), 0.022);
    ADD(seg(a, vec3(0.0, 0.95, 0.38), vec3(0.55, 0.95, 0.38), 0.022), M_CHALK)
    ADD(seg(a, vec3(0.55, 0.95, 0.0), vec3(0.55, 0.95, 0.38), 0.022), M_CHALK)
    ADD(seg(a, vec3(0.62, 0.92, 0.38), vec3(0.0, 1.55, 0.38), 0.022), M_CHALK)
    ADD(seg(a, vec3(0.0, 1.55, 0.0), vec3(0.0, 1.55, 0.38), 0.022), M_CHALK)
    ADD(max(doorFrame(p - vec3(0.0, 0.0, 0.38), 0.15, 0.55, 0.018), abs(p.z - 0.38) - 0.016), M_CHALK)
  } else if (k == 19) {
    // A post of a duel ground: rough wood, a rope wound under its head, a band of red chalk.
    vec3 s = p; s.x += s.y * 0.04 * (hsh(3.0) - 0.5);
    d = sdTaper(s, vec3(0.0), vec3(0.0, 1.25, 0.0), 0.11, 0.08); mat = M_WOOD;
    ADD(sdTorusY(p - vec3(0.0, 1.06, 0.0), 0.095, 0.028), M_MUSTARD)
    ADD(sdTorusY(p - vec3(0.0, 0.94, 0.0), 0.1, 0.026), M_MUSTARD)
    ADD(max(sdTaper(s, vec3(0.0), vec3(0.0, 1.25, 0.0), 0.122, 0.092), abs(p.y - 0.52) - 0.07), M_CHALK)
    ADD(grass(p, vec3(0.2, 0.0, 0.12), 0.5), M_LEAF)
  } else if (k == 20) {
    // A duel ground's sign: a board on a post, two crossed blades inked on it in a red chalk frame.
    d = seg(p, vec3(0.0), vec3(0.0, 1.3, 0.0), 0.045); mat = M_WOOD;
    vec3 b = p - vec3(0.0, 1.34, 0.0);
    ADD(sdRoundBox(b, vec3(0.42, 0.24, 0.025), 0.01), M_PAPER)
    float face = abs(b.z - 0.028) - 0.008;
    vec2 u = b.xy;
    float x = min(abs(dot(u, vec2(0.707, -0.707))), abs(dot(u, vec2(0.707, 0.707))));
    ADD(max(max(x - 0.02, length(u) - 0.17), face), M_INK)
    ADD(max(abs(sdBox(vec3(u, 0.0), vec3(0.35, 0.18, 1.0))) - 0.014, face), M_CHALK)
    ADD(grass(p, vec3(-0.16, 0.0, 0.1), 1.0), M_LEAF)
  } else {
    // Washing on a line between two posts.
    mat = M_CHALK;
    d = seg(q, vec3(0.72, 0.0, 0.0), vec3(0.72, 1.3, 0.0), 0.024);
    ADD(seg(p, vec3(-0.72, 1.25, 0.0), vec3(0.72, 1.25, 0.0), 0.012), M_CHALK)
    for (int i = 0; i < 3; i++) {
      float x = -0.45 + 0.45 * float(i);
      float hang = 0.22 + 0.08 * hsh(float(i));
      vec3 c = p - vec3(x, 1.25 - hang, 0.04 * sin(uTime * 1.5 + x * 5.0));
      ADD(max(abs(sdBox(c, vec3(0.13, hang, 0.012))) - 0.014, abs(c.z) - 0.014), M_CHALK)
    }
  }
  return d * 0.9;
}
`;

const MARK = glsl`
${SHARED}
// A stroke of width r from a to b on the ground, in the disc of radius 1.
float stroke(vec2 u, vec2 a, vec2 b, float r) {
  vec2 pa = u - a, ba = b - a;
  float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  return length(pa - ba * h) - r * (0.75 + 0.5 * vnoise(u * 9.0 + eLook.x * 5.0));
}
float blot(vec2 u, vec2 c, float r) {
  vec2 v = u - c;
  float a = atan(v.y, v.x);
  return length(v) - r * (0.8 + 0.4 * vnoise(vec2(a * 2.2 + eLook.x * 3.0, r * 9.0)));
}
float entMap(vec3 p, out float mat) {
  vec2 u = p.xz;
  mat = M_INK;
  float d = 1e3;
  int k = int(eExtra + 0.5);
  float v = variant();
  if (k == 0) {
    d = min(abs(length(u) - 0.82), abs(length(u) - 0.5)) - 0.028; mat = M_GHOST;
    for (int i = 0; i < 8; i++) {
      float a = float(i) * 0.785;
      ADD(stroke(u, vec2(cos(a), sin(a)) * 0.52, vec2(cos(a), sin(a)) * 0.8, 0.018), M_GHOST)
    }
  } else if (k == 1) {
    mat = M_GHOST;
    d = min(stroke(u, vec2(-0.9, -0.12), vec2(0.9, -0.12), 0.026), stroke(u, vec2(-0.9, 0.2), vec2(0.9, 0.2), 0.026));
    ADD(min(stroke(u, vec2(-0.12, -0.9), vec2(-0.12, 0.9), 0.026), stroke(u, vec2(0.2, -0.9), vec2(0.2, 0.9), 0.026)), M_GHOST)
  } else if (k == 2) {
    mat = M_GHOST;
    d = abs(blot(u, vec2(0.0, -0.12), 0.34)) - 0.03;
    ADD(abs(length(u - vec2(0.02, 0.46)) - 0.18) - 0.028, M_GHOST)
    for (int i = 0; i < 4; i++) {
      ADD(length(u - vec2(-0.3 + 0.19 * float(i), -0.62 - 0.07 * sin(float(i) * 1.1))) - 0.08, M_GHOST)
    }
  } else if (k == 3) {
    d = blot(u, vec2(0.0), 0.7);
    ADD(blot(u, vec2(0.66, 0.3), 0.18), M_INK)
    ADD(blot(u, vec2(-0.55, -0.55), 0.14), M_INK)
    ADD(blot(u, vec2(-0.74, 0.34), 0.07), M_INK)
  } else if (k == 4) {
    d = blot(u, vec2(0.0), 0.92) + 0.02; mat = M_STONE;
    float ring = min(abs(length(u) - 0.68), abs(length(u) - 0.34)) - 0.035;
    ring = min(ring, stroke(u, vec2(-0.48, -0.48), vec2(0.48, 0.48), 0.03));
    ring = min(ring, stroke(u, vec2(-0.48, 0.48), vec2(0.48, -0.48), 0.03));
    if (ring < 0.0) mat = M_INK;
  } else if (k == 5) {
    // A torn ghost line across the disc, its two ends not meeting.
    float torn = min(stroke(u, vec2(-0.95, 0.04), vec2(-0.14, -0.02), 0.05), stroke(u, vec2(0.16, 0.14), vec2(0.95, 0.02), 0.05));
    torn = min(torn, stroke(u, vec2(-0.14, -0.02), vec2(-0.02, 0.13), 0.026));
    torn = min(torn, stroke(u, vec2(0.16, 0.14), vec2(0.02, -0.08), 0.026));
    if (v < 0.5) { d = torn; mat = M_GHOST;
      ADD(stroke(u, vec2(-0.06, -0.26), vec2(-0.12, -0.38), 0.022), M_GHOST)
      ADD(stroke(u, vec2(0.08, 0.3), vec2(0.15, 0.42), 0.022), M_GHOST)
    } else if (v < 1.5) {
      // Inked over: one fast black stroke.
      d = torn; mat = M_GHOST;
      ADD(stroke(u, vec2(-0.98, 0.0), vec2(0.98, 0.06), 0.06), M_INK)
    } else if (v < 2.5) {
      // A line of one's own beside it: both show.
      d = torn; mat = M_GHOST;
      ADD(stroke(u, vec2(-0.95, -0.34), vec2(0.0, -0.4), 0.06), M_CHALK)
      ADD(stroke(u, vec2(0.0, -0.4), vec2(0.95, -0.3), 0.06), M_CHALK)
    } else {
      // Wiped, and drawn anew: a smear and a clean line.
      d = stroke(u, vec2(-0.98, 0.02), vec2(0.98, 0.0), 0.055); mat = M_INK;
      ADD(abs(blot(u, vec2(0.0), 0.36)) - 0.012, M_GHOST)
    }
  } else if (k == 6) {
    // The plaza's old lines, there to stay.
    mat = M_GHOST;
    d = stroke(u, vec2(-0.92, -0.2), vec2(0.9, -0.34), 0.008);
    for (int i = 0; i < 3; i++) {
      float x = -0.6 + 0.55 * float(i);
      ADD(stroke(u, vec2(x - 0.18, 0.5), vec2(x - 0.18, -0.02), 0.006), M_GHOST)
      ADD(stroke(u, vec2(x + 0.18, 0.5), vec2(x + 0.18, -0.02), 0.006), M_GHOST)
      ADD(stroke(u, vec2(x - 0.18, -0.02), vec2(x, -0.2), 0.006), M_GHOST)
      ADD(stroke(u, vec2(x, -0.2), vec2(x + 0.18, -0.02), 0.006), M_GHOST)
    }
    ADD(abs(length(u - vec2(0.55, 0.62)) - 0.12) - 0.006, M_GHOST)
    ADD(stroke(u, vec2(-0.85, 0.5), vec2(0.4, 0.58), 0.006), M_GHOST)
  } else if (k == 7) {
    // A ward line in red, and what it cut lying as two pools of ink.
    d = stroke(u, vec2(-0.9, 0.3), vec2(0.9, -0.3), 0.045); mat = M_CHALK;
    ADD(blot(u, vec2(-0.18, -0.26), 0.3), M_INK)
    ADD(blot(u, vec2(0.22, 0.34), 0.26), M_INK)
  } else if (k == 8) {
    d = blot(u, vec2(0.0), 0.86);
    ADD(blot(u, vec2(0.62, -0.5), 0.17), M_INK)
    float scar = stroke(u, vec2(-0.2, 0.12), vec2(0.26, -0.06), 0.05);
    if (scar < 0.0) mat = M_MUSTARD;
  } else if (k == 9) {
    // A scrap of paper with a word on it, scorched at one edge.
    vec2 w = rot2((hsh(1.0) - 0.5) * 1.2) * u;
    d = max(abs(w.x) - 0.78, abs(w.y) - 0.48); mat = M_PAPER;
    if (stroke(w, vec2(-0.5, 0.0), vec2(0.45, 0.03), 0.07) < 0.0 && fract(w.x * 3.4) < 0.7) mat = M_INK;
    if (w.x > 0.62 + 0.1 * vnoise(w * 7.0)) mat = M_WOOD;
  } else if (k == 11) {
    // A dash of a duel ground's chalk circle, sketched twice along its length.
    d = stroke(u, vec2(-0.92, 0.0), vec2(0.92, 0.02), 0.06); mat = M_CHALK;
    ADD(stroke(u, vec2(-0.6, 0.1), vec2(0.7, 0.08), 0.022), M_CHALK)
  } else {
    // A bench, not yet made: its outline in chalk.
    mat = M_GHOST;
    vec2 a = abs(u);
    d = abs(max(a.x - 0.82, a.y - 0.3)) - 0.02;
    ADD(stroke(u, vec2(-0.82, -0.52), vec2(0.82, -0.52), 0.02), M_GHOST)
    ADD(stroke(a, vec2(0.7, 0.3), vec2(0.7, 0.55), 0.02), M_GHOST)
  }
  // The shape is a thin slab on the ground (the pass marches distances in the same unit space).
  float slab = abs(p.y - 0.02) - 0.02;
  return max(d, slab) * 0.9;
}
`;

registerArchetype({ id: 'story_object', boundY: 1.0, boundR: 1.25, glsl: OBJECT + SURF, steps: 72, again: 0.2 });
// A flat mark fills only a thin slab on the ground: march the ray where it crosses that, not the whole sphere.
const SLAB = glsl`
  if (ld.y > -1e-4) discard;
  t = max(t, (0.07 - lo.y) / ld.y);
  tEnd = min(tEnd, (-0.03 - lo.y) / ld.y);
  if (t > tEnd) discard;
`;

registerArchetype({
  id: 'story_mark',
  boundY: 0.02,
  boundR: 1.0,
  glsl: MARK + SURF,
  span: SLAB,
  steps: 48,
  again: 0,
  outline: 0.25,
});

export const STORY_ARCHETYPES = ['story_object', 'story_mark'];
