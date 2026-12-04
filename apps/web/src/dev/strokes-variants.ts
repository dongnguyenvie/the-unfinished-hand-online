// Ways to draw the figures' pencil strokes, for `pnpm strokes:bench --variants=1`: each is a change to the text of the shaders of
// one view (strokes-bench.ts). `classic`: on the old strokes (PencilViewOptions.classicStrokes), else on strokes.js's.
type Patch = (source: string) => string;

function cut(source: string, from: string, to: string, put: string): string {
  const a = source.indexOf(from);
  if (a < 0) return source;
  const b = source.indexOf(to, a);
  if (b < 0) throw new Error(`no ${to}`);
  return source.slice(0, a) + put + source.slice(b);
}
const swap = (s: string, a: string, b: string): string => {
  if (!s.includes(a)) throw new Error(`no ${a}`);
  return s.replaceAll(a, b);
};

/** pencilLay's hard lay with the two neighbours asked as well: the stripes' mend. */
const neighbours: Patch = (s) =>
  !s.includes('float pencilLay(')
    ? s
    : cut(
        s,
        '  float i = floor(across + 0.5), fy = across - i;\n',
        '}',
        `  float v = 0.0;
  for (int n = -1; n <= 1; n++) {
    float i = floor(across + 0.5) + float(n), fy = across - i;
    float rh = hash11(i * exp2(lod.x) * 0.317 + seed * 11.0);
    float halfW = 0.5 * mix(0.6, 1.5, cover) * wide * (1.0 - 0.45 * mod(i, 2.0) * w);
    float shape = 1.0 - smoothstep(halfW - 0.3 * wide, halfW, abs(fy - (rh - 0.5) * 0.3 * wide));
    float p = mix(0.45, 1.0, cover) * pullPressure(i, along, lod, seed);
    v = max(v, max(shape, 0.3 * step(0.6, cover)) * smoothstep(tooth - 0.34, tooth + 0.22, p * 0.88));
  } return v;
`,
      );

const soft: Patch = (s) => (s.includes('float pencilLay(') ? swap(s, 'if (soft > 0.5) {', 'if (true) {') : s);

const TEXTURE = `uniform mediump sampler2D uStrokeNoise;
float tnoise(vec2 p) {
  vec2 i = floor(p), f = p - i;
  return textureLod(uStrokeNoise, (i + f * f * (3.0 - 2.0 * f) + 0.5) / 256.0, 0.0).r;
}
`;
const START = 'float linePress(';
const END = '#ifdef FORM_STROKES\n// A figure';
const strokesOf = (s: string): string => s.slice(s.indexOf(START), s.indexOf(END));
const texture = (make: (text: string) => string): Patch => {
  return (s) =>
    s.includes(START) ? cut(s, START, END, TEXTURE + make(strokesOf(s)).replaceAll('vnoise(', 'tnoise(')) : s;
};

/** Three reads of the noise for both layers, where strokes.js has nine: a wander, the hand's pressure in patches, the tooth. */
const ONE = `vec2 gPull;
float linePress(float id, float lo, float hi) { return mix(lo, hi, 0.45 * hash11(id * 0.0137 + 3.1) + 0.55 * gPull.y); }
float formLay(vec2 st, vec2 lod, float cover, float soft) {
  gPull = vec2(vnoise(st * 3.1) - 0.5, vnoise(st * vec2(23.0, 13.0)));
  if (cover < 0.015) return 0.0;
  float pitch = PITCH0 * 0.25 * exp2(lod.x), w = smoothstep(0.0, 1.0, lod.y);
  float a = (st.x + gPull.x * 0.014) / pitch;
  float i = floor(a + 0.5), e = 2.0 * floor(a * 0.5 + 0.5), k = exp2(lod.x);
  float fine = (0.5 + 0.5 * cos(TAU * a)) * linePress(i * k, 0.2, 1.3);
  float wide = (0.5 + 0.5 * cos(0.5 * TAU * a)) * linePress(e * k, 0.3, 1.35);
  float tooth = vnoise(st * vec2(1.0, 0.7) / pitch * 3.4);
  float line = mix(fine, wide, w) + (tooth - 0.5) * 0.95;
  return cover * mix(mix(0.52, 0.84, soft), 1.0, smoothstep(-0.15, 0.6, line));
}
float formHatch(vec2 st, vec2 lod, float dark, float g) {
  if (dark < 0.02) return 0.0;
  st = vec2(st.x * 0.94 + st.y * 0.34, st.y * 0.94 - st.x * 0.34);
  float pitch = PITCH0 * 0.25 * exp2(lod.x);
  float a = (st.x + gPull.x * 0.012) / pitch;
  float even = 2.0 * floor(a * 0.5 + 0.5), dE = abs(a - even), w = smoothstep(0.0, 1.0, lod.y), k = exp2(lod.x);
  float h = 0.5 * dark, px = max(g / pitch, 0.1);
  float e = smoothstep(px, -px, dE - h * mix(1.0, 2.0, w) * linePress(even * k, 0.6, 1.2));
  float o = smoothstep(px, -px, 1.0 - dE - h * (1.0 - w) * linePress((2.0 * floor(a * 0.5) + 1.0) * k, 0.6, 1.2)) * (1.0 - w * w);
  return max(e, o);
}

`;
/** The two grains of the tooth, and the two wanders, as one each; the hatching straight. Six reads. */
const fewer = (t: string): string =>
  swap(
    swap(
      swap(t, ' + (vnoise(st * 11.0) - 0.5) * 0.35 * pitch', ''),
      '0.6 * vnoise(st * vec2(1.0, 0.6) / pitch * 2.6) + 0.4 * vnoise(st / pitch * 5.3 + 7.7)',
      'vnoise(st * vec2(1.0, 0.7) / pitch * 3.4)',
    ),
    ' + (vnoise(st * 2.6) - 0.5) * 0.012',
    '',
  );
const text = (make: (t: string) => string): Patch => {
  return (s) => (s.includes(START) ? cut(s, START, END, make(strokesOf(s))) : s);
};

export const VARIANTS: Readonly<Record<string, { classic: boolean; patch?: Patch }>> = {
  'old (pencilLay)': { classic: true },
  'old, three strokes asked': { classic: true, patch: neighbours },
  'old, soft lay only': { classic: true, patch: soft },
  "the hero's": { classic: false },
  "the hero's, texture noise": { classic: false, patch: texture((t) => t) },
  "the hero's, 6 reads": { classic: false, patch: text(fewer) },
  'shared, 3 reads': { classic: false, patch: text(() => ONE) },
  'shared, 3 reads, texture noise': { classic: false, patch: texture(() => ONE) },
};
