// Image metrics of the mesh compare harness (issue #338, P0a): pure functions over RGBA pixels, no DOM and no GL, so
// they run in the page, in Node (`tools/compare-mesh.mjs`) and in `test/compare-metrics.test.ts`. Debug tooling only:
// it allocates freely and never ships in a frame loop.
//
// FLIP: `flipApprox` follows the structure of NVIDIA's ꟻLIP (BSD-3, https://github.com/NVlabs/flip): a spatial filter,
// a colour difference (HyAB in CIELAB) and a feature (edge) difference, combined as colour^(1 - feature), with a
// heat map. It is NOT the reference implementation (no contrast-sensitivity filters in YCxCz, fixed sigmas instead
// of a pixels-per-degree model), so its numbers are comparable between runs of this harness, not with `flip.exe`.

/** RGBA, 4 bytes a pixel, row 0 at the top. */
export interface Img {
  w: number;
  h: number;
  data: Uint8Array | Uint8ClampedArray;
}

/** A float image of one channel, row 0 at the top. */
export interface Plane {
  w: number;
  h: number;
  data: Float32Array;
}

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Thresholds {
  /** Silhouette intersection over union, at least. */
  iou: number;
  /** Mean absolute depth difference in the shared mask, at most (world metres). */
  depth: number;
  /** SSIM on luminance, at least. */
  ssim: number;
  /** Mean FLIP-style error, at most. */
  flip: number;
  /** Ink-line chamfer distance (symmetric mean), at most, in pixels. */
  chamfer: number;
  /** Worst mean colour ΔE (CIE76) of a material region, at most. */
  deltaE: number;
}

/** Issue #338's bars; the phase-1 run tunes them. */
export const DEFAULT_THRESHOLDS: Thresholds = { iou: 0.97, depth: 0.05, ssim: 0.95, flip: 0.05, chamfer: 2, deltaE: 4 };

export interface Metrics {
  iou: number | null;
  depth: number | null;
  ssim: number;
  flip: number;
  chamfer: number | null;
  deltaE: number | null;
  /** Mean ΔE per material region (largest first): the share of the mask and the two mean colours as `#rrggbb`. */
  regions: { share: number; a: string; b: string; deltaE: number }[];
}

export type Verdict = Record<'iou' | 'depth' | 'ssim' | 'flip' | 'chamfer' | 'deltaE', 'pass' | 'fail' | 'n/a'>;

// ---- helpers ---------------------------------------------------------------------------------------------------------

const srgbToLinear = (v: number): number => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);

/** Relative luminance (0..1) of every pixel, from sRGB bytes. */
export function luminance(img: Img): Plane {
  const out = new Float32Array(img.w * img.h);
  const d = img.data;
  for (let i = 0, p = 0; i < out.length; i++, p += 4) {
    out[i] =
      0.2126 * srgbToLinear((d[p] as number) / 255) +
      0.7152 * srgbToLinear((d[p + 1] as number) / 255) +
      0.0722 * srgbToLinear((d[p + 2] as number) / 255);
  }
  return { w: img.w, h: img.h, data: out };
}

/** Perceptual lightness-like luma (gamma space, 0..1): what SSIM and edges are measured on. */
export function luma(img: Img): Plane {
  const out = new Float32Array(img.w * img.h);
  const d = img.data;
  for (let i = 0, p = 0; i < out.length; i++, p += 4) {
    out[i] = (0.2126 * (d[p] as number) + 0.7152 * (d[p + 1] as number) + 0.0722 * (d[p + 2] as number)) / 255;
  }
  return { w: img.w, h: img.h, data: out };
}

/** sRGB bytes to CIELAB (D65). */
export function rgbToLab(r: number, g: number, b: number, out: Float32Array | number[], o = 0): void {
  const lr = srgbToLinear(r / 255);
  const lg = srgbToLinear(g / 255);
  const lb = srgbToLinear(b / 255);
  const x = (0.4124564 * lr + 0.3575761 * lg + 0.1804375 * lb) / 0.95047;
  const y = 0.2126729 * lr + 0.7151522 * lg + 0.072175 * lb;
  const z = (0.0193339 * lr + 0.119192 * lg + 0.9503041 * lb) / 1.08883;
  const f = (t: number): number => (t > 216 / 24389 ? Math.cbrt(t) : ((24389 / 27) * t + 16) / 116);
  const fx = f(x);
  const fy = f(y);
  const fz = f(z);
  out[o] = 116 * fy - 16;
  out[o + 1] = 500 * (fx - fy);
  out[o + 2] = 200 * (fy - fz);
}

function gaussKernel(sigma: number): Float32Array {
  const r = Math.max(1, Math.ceil(sigma * 3));
  const k = new Float32Array(2 * r + 1);
  let sum = 0;
  for (let i = -r; i <= r; i++) {
    const v = Math.exp(-(i * i) / (2 * sigma * sigma));
    k[i + r] = v;
    sum += v;
  }
  for (let i = 0; i < k.length; i++) k[i] = (k[i] as number) / sum;
  return k;
}

/** Separable Gaussian blur with clamped edges. */
export function blur(p: Plane, sigma: number): Plane {
  if (sigma <= 0) return p;
  const k = gaussKernel(sigma);
  const r = (k.length - 1) / 2;
  const { w, h } = p;
  const tmp = new Float32Array(w * h);
  const out = new Float32Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      let s = 0;
      for (let i = -r; i <= r; i++) {
        const xx = Math.min(w - 1, Math.max(0, x + i));
        s += (k[i + r] as number) * (p.data[y * w + xx] as number);
      }
      tmp[y * w + x] = s;
    }
  }
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      let s = 0;
      for (let i = -r; i <= r; i++) {
        const yy = Math.min(h - 1, Math.max(0, y + i));
        s += (k[i + r] as number) * (tmp[yy * w + x] as number);
      }
      out[y * w + x] = s;
    }
  }
  return { w, h, data: out };
}

function same(a: { w: number; h: number }, b: { w: number; h: number }): void {
  if (a.w !== b.w || a.h !== b.h) throw new Error(`image sizes differ: ${a.w}x${a.h} vs ${b.w}x${b.h}`);
}

// ---- masks and crops -------------------------------------------------------------------------------------------------

/** The pixels of `img` that differ from the same view without the figure (`empty`) by more than `threshold` of 255. */
export function coverageMask(img: Img, empty: Img, threshold = 10): Uint8Array {
  same(img, empty);
  const m = new Uint8Array(img.w * img.h);
  for (let i = 0, p = 0; i < m.length; i++, p += 4) {
    const d = Math.max(
      Math.abs((img.data[p] as number) - (empty.data[p] as number)),
      Math.abs((img.data[p + 1] as number) - (empty.data[p + 1] as number)),
      Math.abs((img.data[p + 2] as number) - (empty.data[p + 2] as number)),
    );
    m[i] = d > threshold ? 1 : 0;
  }
  return m;
}

/** Silhouette intersection over union of two masks; 1 when both are empty. */
export function iou(a: Uint8Array, b: Uint8Array): number {
  if (a.length !== b.length) throw new Error('mask sizes differ');
  let inter = 0;
  let union = 0;
  for (let i = 0; i < a.length; i++) {
    const x = a[i] as number;
    const y = b[i] as number;
    if (x && y) inter++;
    if (x || y) union++;
  }
  return union === 0 ? 1 : inter / union;
}

export function maskIntersection(a: Uint8Array, b: Uint8Array): Uint8Array {
  const m = new Uint8Array(a.length);
  for (let i = 0; i < m.length; i++) m[i] = (a[i] as number) && (b[i] as number) ? 1 : 0;
  return m;
}

/** The padded bounding box of a mask's pixels, kept inside the image; null for an empty mask. */
export function maskBounds(mask: Uint8Array, w: number, h: number, pad = 4): Rect | null {
  let x0 = w;
  let y0 = h;
  let x1 = -1;
  let y1 = -1;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (!mask[y * w + x]) continue;
      if (x < x0) x0 = x;
      if (x > x1) x1 = x;
      if (y < y0) y0 = y;
      if (y > y1) y1 = y;
    }
  }
  if (x1 < 0) return null;
  const x = Math.max(0, x0 - pad);
  const y = Math.max(0, y0 - pad);
  return { x, y, w: Math.min(w, x1 + 1 + pad) - x, h: Math.min(h, y1 + 1 + pad) - y };
}

export function cropImg(img: Img, r: Rect): Img {
  const out = new Uint8Array(r.w * r.h * 4);
  for (let y = 0; y < r.h; y++) {
    const from = ((r.y + y) * img.w + r.x) * 4;
    out.set(img.data.subarray(from, from + r.w * 4), y * r.w * 4);
  }
  return { w: r.w, h: r.h, data: out };
}

export function cropMask(mask: Uint8Array, w: number, r: Rect): Uint8Array {
  const out = new Uint8Array(r.w * r.h);
  for (let y = 0; y < r.h; y++) out.set(mask.subarray((r.y + y) * w + r.x, (r.y + y) * w + r.x + r.w), y * r.w);
  return out;
}

export function cropPlane(p: Plane, r: Rect): Plane {
  const out = new Float32Array(r.w * r.h);
  for (let y = 0; y < r.h; y++) out.set(p.data.subarray((r.y + y) * p.w + r.x, (r.y + y) * p.w + r.x + r.w), y * r.w);
  return { w: r.w, h: r.h, data: out };
}

// ---- metrics ---------------------------------------------------------------------------------------------------------

/**
 * Mean absolute depth difference inside `mask`, and the largest one. Depths in world metres; a pixel with no depth on
 * either side (NaN: no figure there, as a shadow or a line beside it) is left out.
 */
export function depthDiff(a: Plane, b: Plane, mask: Uint8Array): { mean: number; max: number } {
  same(a, b);
  let sum = 0;
  let max = 0;
  let n = 0;
  for (let i = 0; i < mask.length; i++) {
    if (!mask[i]) continue;
    const d = Math.abs((a.data[i] as number) - (b.data[i] as number));
    if (!Number.isFinite(d)) continue;
    sum += d;
    if (d > max) max = d;
    n++;
  }
  return { mean: n ? sum / n : 0, max };
}

/** Mean SSIM (Gaussian window, sigma 1.5, the usual constants) of two planes in 0..1, and its map. */
export function ssim(a: Plane, b: Plane): { mean: number; map: Plane } {
  same(a, b);
  const { w, h } = a;
  const c1 = 0.01 ** 2;
  const c2 = 0.03 ** 2;
  const sq = (p: Plane, q: Plane): Plane => {
    const o = new Float32Array(w * h);
    for (let i = 0; i < o.length; i++) o[i] = (p.data[i] as number) * (q.data[i] as number);
    return { w, h, data: o };
  };
  const s = 1.5;
  const muA = blur(a, s);
  const muB = blur(b, s);
  const aa = blur(sq(a, a), s);
  const bb = blur(sq(b, b), s);
  const ab = blur(sq(a, b), s);
  const map = new Float32Array(w * h);
  let sum = 0;
  for (let i = 0; i < map.length; i++) {
    const ma = muA.data[i] as number;
    const mb = muB.data[i] as number;
    const va = (aa.data[i] as number) - ma * ma;
    const vb = (bb.data[i] as number) - mb * mb;
    const cov = (ab.data[i] as number) - ma * mb;
    const v = ((2 * ma * mb + c1) * (2 * cov + c2)) / ((ma * ma + mb * mb + c1) * (va + vb + c2));
    map[i] = v;
    sum += v;
  }
  return { mean: sum / map.length, map: { w, h, data: map } };
}

function gradientMagnitude(p: Plane): Plane {
  const { w, h } = p;
  const o = new Float32Array(w * h);
  const at = (x: number, y: number): number =>
    p.data[Math.min(h - 1, Math.max(0, y)) * w + Math.min(w - 1, Math.max(0, x))] as number;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const gx =
        at(x + 1, y - 1) + 2 * at(x + 1, y) + at(x + 1, y + 1) - at(x - 1, y - 1) - 2 * at(x - 1, y) - at(x - 1, y + 1);
      const gy =
        at(x - 1, y + 1) + 2 * at(x, y + 1) + at(x + 1, y + 1) - at(x - 1, y - 1) - 2 * at(x, y - 1) - at(x + 1, y - 1);
      o[y * w + x] = Math.hypot(gx, gy) / 4;
    }
  }
  return { w, h, data: o };
}

/** Largest HyAB distance (black to white, plus the chroma of a saturated pair): maps colour error to 0..1. */
const HYAB_MAX = 150;

/** A FLIP-style error per pixel (0 identical .. 1 worst) and its mean. See the header: not the reference ꟻLIP. */
export function flipApprox(a: Img, b: Img): { mean: number; map: Plane } {
  same(a, b);
  const { w, h } = a;
  const n = w * h;
  const planes = (img: Img): Plane[] => {
    const l = new Float32Array(n);
    const aa = new Float32Array(n);
    const bb = new Float32Array(n);
    const lab = [0, 0, 0];
    for (let i = 0, p = 0; i < n; i++, p += 4) {
      rgbToLab(img.data[p] as number, img.data[p + 1] as number, img.data[p + 2] as number, lab);
      l[i] = lab[0] as number;
      aa[i] = lab[1] as number;
      bb[i] = lab[2] as number;
    }
    // Chroma is seen more coarsely than lightness: a wider blur there (fixed sigmas, in pixels).
    return [blur({ w, h, data: l }, 0.5), blur({ w, h, data: aa }, 1.2), blur({ w, h, data: bb }, 1.2)];
  };
  const [la, aa, ba] = planes(a) as [Plane, Plane, Plane];
  const [lb, ab, bb] = planes(b) as [Plane, Plane, Plane];
  const ga = gradientMagnitude(luma(a));
  const gb = gradientMagnitude(luma(b));
  const map = new Float32Array(n);
  let sum = 0;
  for (let i = 0; i < n; i++) {
    const hyab =
      Math.abs((la.data[i] as number) - (lb.data[i] as number)) +
      Math.hypot((aa.data[i] as number) - (ab.data[i] as number), (ba.data[i] as number) - (bb.data[i] as number));
    const c = Math.min(1, hyab / HYAB_MAX) ** 0.7;
    const f = Math.min(1, Math.abs((ga.data[i] as number) - (gb.data[i] as number)) * 2);
    const e = c === 0 ? 0 : c ** (1 - f);
    map[i] = e;
    sum += e;
  }
  return { mean: sum / n, map: { w, h, data: map } };
}

/** Ink and crease lines: pixels whose luma gradient passes `threshold` (of a 0..1 luma step). */
export function edgeMask(img: Img, threshold = 0.12): Uint8Array {
  const g = gradientMagnitude(luma(img));
  const m = new Uint8Array(g.data.length);
  for (let i = 0; i < m.length; i++) m[i] = (g.data[i] as number) > threshold ? 1 : 0;
  return m;
}

/** Distance (pixels) from each pixel to the nearest set pixel of `mask`: a two-pass 1/√2 chamfer transform. */
export function distanceTransform(mask: Uint8Array, w: number, h: number): Float32Array {
  const INF = 1e9;
  const d = new Float32Array(w * h);
  for (let i = 0; i < d.length; i++) d[i] = mask[i] ? 0 : INF;
  const S = Math.SQRT2;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      let v = d[i] as number;
      if (x > 0) v = Math.min(v, (d[i - 1] as number) + 1);
      if (y > 0) {
        v = Math.min(v, (d[i - w] as number) + 1);
        if (x > 0) v = Math.min(v, (d[i - w - 1] as number) + S);
        if (x < w - 1) v = Math.min(v, (d[i - w + 1] as number) + S);
      }
      d[i] = v;
    }
  }
  for (let y = h - 1; y >= 0; y--) {
    for (let x = w - 1; x >= 0; x--) {
      const i = y * w + x;
      let v = d[i] as number;
      if (x < w - 1) v = Math.min(v, (d[i + 1] as number) + 1);
      if (y < h - 1) {
        v = Math.min(v, (d[i + w] as number) + 1);
        if (x < w - 1) v = Math.min(v, (d[i + w + 1] as number) + S);
        if (x > 0) v = Math.min(v, (d[i + w - 1] as number) + S);
      }
      d[i] = v;
    }
  }
  return d;
}

/**
 * Symmetric chamfer distance between the edge sets of two images, in pixels: the mean distance from each edge pixel
 * to the other image's nearest edge, averaged over both directions. 0 when neither has edges; Infinity when only one has.
 */
export function chamfer(ea: Uint8Array, eb: Uint8Array, w: number, h: number): number {
  let na = 0;
  let nb = 0;
  for (let i = 0; i < ea.length; i++) {
    na += ea[i] as number;
    nb += eb[i] as number;
  }
  if (na === 0 && nb === 0) return 0;
  if (na === 0 || nb === 0) return Infinity;
  const da = distanceTransform(ea, w, h);
  const db = distanceTransform(eb, w, h);
  let sab = 0;
  let sba = 0;
  for (let i = 0; i < ea.length; i++) {
    if (ea[i]) sab += db[i] as number;
    if (eb[i]) sba += da[i] as number;
  }
  return (sab / na + sba / nb) / 2;
}

const hex = (r: number, g: number, b: number): string =>
  '#' + [r, g, b].map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');

/**
 * Mean colour per material region inside `mask`. Until the mesh path writes material ids, a region is a class of the
 * reference image's colour (4 bits a channel); the biggest few that hold at least `minShare` of the mask are compared.
 */
export function regionDeltaE(
  a: Img,
  b: Img,
  mask: Uint8Array,
  maxRegions = 8,
  minShare = 0.02,
): { worst: number; weighted: number; regions: Metrics['regions'] } {
  same(a, b);
  interface Acc {
    n: number;
    ar: number;
    ag: number;
    ab: number;
    br: number;
    bg: number;
    bb: number;
  }
  const bins = new Map<number, Acc>();
  let total = 0;
  for (let i = 0, p = 0; i < mask.length; i++, p += 4) {
    if (!mask[i]) continue;
    total++;
    const key =
      ((a.data[p] as number) >> 4) * 256 + ((a.data[p + 1] as number) >> 4) * 16 + ((a.data[p + 2] as number) >> 4);
    let s = bins.get(key);
    if (!s) bins.set(key, (s = { n: 0, ar: 0, ag: 0, ab: 0, br: 0, bg: 0, bb: 0 }));
    s.n++;
    s.ar += a.data[p] as number;
    s.ag += a.data[p + 1] as number;
    s.ab += a.data[p + 2] as number;
    s.br += b.data[p] as number;
    s.bg += b.data[p + 1] as number;
    s.bb += b.data[p + 2] as number;
  }
  const list = [...bins.values()]
    .filter((s) => s.n >= minShare * total)
    .sort((x, y) => y.n - x.n)
    .slice(0, maxRegions);
  const la = [0, 0, 0];
  const lb = [0, 0, 0];
  let worst = 0;
  let wsum = 0;
  let wn = 0;
  const regions: Metrics['regions'] = [];
  for (const s of list) {
    rgbToLab(s.ar / s.n, s.ag / s.n, s.ab / s.n, la);
    rgbToLab(s.br / s.n, s.bg / s.n, s.bb / s.n, lb);
    const de = Math.hypot(
      (la[0] as number) - (lb[0] as number),
      (la[1] as number) - (lb[1] as number),
      (la[2] as number) - (lb[2] as number),
    );
    worst = Math.max(worst, de);
    wsum += de * s.n;
    wn += s.n;
    regions.push({
      share: s.n / total,
      a: hex(s.ar / s.n, s.ag / s.n, s.ab / s.n),
      b: hex(s.br / s.n, s.bg / s.n, s.bb / s.n),
      deltaE: de,
    });
  }
  return { worst, weighted: wn ? wsum / wn : 0, regions };
}

// ---- one comparison --------------------------------------------------------------------------------------------------

export interface CompareInput {
  a: Img;
  b: Img;
  /** Coverage masks of the figure in each image (a figure case); omit for a whole-frame view. */
  maskA?: Uint8Array;
  maskB?: Uint8Array;
  /** Linear depth in metres, when both paths can give it. */
  depthA?: Plane;
  depthB?: Plane;
}

export interface CompareOutput {
  metrics: Metrics;
  /** FLIP-style error per pixel, 0..1. */
  flipMap: Plane;
}

/** Every metric for one pair of images (a figure crop or a whole frame). */
export function compareImages(input: CompareInput): CompareOutput {
  const { a, b } = input;
  same(a, b);
  const hasMask = !!input.maskA && !!input.maskB;
  const shared = hasMask ? maskIntersection(input.maskA as Uint8Array, input.maskB as Uint8Array) : null;
  const full = new Uint8Array(a.w * a.h).fill(1);
  const region = regionDeltaE(a, b, shared ?? full);
  const flip = flipApprox(a, b);
  const edgeA = edgeMask(a);
  const edgeB = edgeMask(b);
  return {
    metrics: {
      iou: hasMask ? iou(input.maskA as Uint8Array, input.maskB as Uint8Array) : null,
      depth: input.depthA && input.depthB ? depthDiff(input.depthA, input.depthB, shared ?? full).mean : null,
      ssim: ssim(luma(a), luma(b)).mean,
      flip: flip.mean,
      chamfer: chamfer(edgeA, edgeB, a.w, a.h),
      deltaE: region.regions.length ? region.worst : null,
      regions: region.regions,
    },
    flipMap: flip.map,
  };
}

/** Pass or fail per metric; a metric that could not be measured is `n/a` and does not fail the case. */
export function judge(m: Metrics, t: Thresholds = DEFAULT_THRESHOLDS): { verdict: Verdict; pass: boolean } {
  const v: Verdict = {
    iou: m.iou === null ? 'n/a' : m.iou >= t.iou ? 'pass' : 'fail',
    depth: m.depth === null ? 'n/a' : m.depth <= t.depth ? 'pass' : 'fail',
    ssim: m.ssim >= t.ssim ? 'pass' : 'fail',
    flip: m.flip <= t.flip ? 'pass' : 'fail',
    chamfer: m.chamfer === null ? 'n/a' : m.chamfer <= t.chamfer ? 'pass' : 'fail',
    deltaE: m.deltaE === null ? 'n/a' : m.deltaE <= t.deltaE ? 'pass' : 'fail',
  };
  return { verdict: v, pass: Object.values(v).every((x) => x !== 'fail') };
}

// ---- heat map and the deliberate perturbation ------------------------------------------------------------------------

/** A dark-to-bright ramp (black, purple, orange, pale yellow) for 0..1 errors. */
export function heatColor(t: number, out: Uint8Array | Uint8ClampedArray, o: number): void {
  const x = Math.min(1, Math.max(0, t));
  const stops: [number, number, number][] = [
    [0, 0, 0],
    [90, 20, 120],
    [220, 70, 60],
    [252, 200, 90],
    [255, 255, 220],
  ];
  const f = x * (stops.length - 1);
  const i = Math.min(stops.length - 2, Math.floor(f));
  const k = f - i;
  const s0 = stops[i] as [number, number, number];
  const s1 = stops[i + 1] as [number, number, number];
  out[o] = s0[0] + (s1[0] - s0[0]) * k;
  out[o + 1] = s0[1] + (s1[1] - s0[1]) * k;
  out[o + 2] = s0[2] + (s1[2] - s0[2]) * k;
  out[o + 3] = 255;
}

/** A heat image of an error plane; `gain` stretches small errors so a faint drift shows. */
export function heatImage(p: Plane, gain = 4): Img {
  const data = new Uint8Array(p.w * p.h * 4);
  for (let i = 0; i < p.data.length; i++) heatColor((p.data[i] as number) * gain, data, i * 4);
  return { w: p.w, h: p.h, data };
}

export interface Perturbation {
  /** Whole-pixel shift right and down; vacated pixels repeat the edge. */
  dx: number;
  dy: number;
  /** Multiplies the red channel and divides the blue (a palette drift). */
  tint: number;
}

/** The deliberately wrong copy that proves the metrics bite: a 2 px shift and a warm tint. */
export const DEFAULT_PERTURBATION: Perturbation = { dx: 2, dy: 1, tint: 1.08 };

export function perturb(img: Img, p: Perturbation = DEFAULT_PERTURBATION): Img {
  const out = new Uint8Array(img.data.length);
  for (let y = 0; y < img.h; y++) {
    const sy = Math.min(img.h - 1, Math.max(0, y - p.dy));
    for (let x = 0; x < img.w; x++) {
      const sx = Math.min(img.w - 1, Math.max(0, x - p.dx));
      const s = (sy * img.w + sx) * 4;
      const o = (y * img.w + x) * 4;
      out[o] = Math.min(255, (img.data[s] as number) * p.tint);
      out[o + 1] = img.data[s + 1] as number;
      out[o + 2] = Math.min(255, (img.data[s + 2] as number) / p.tint);
      out[o + 3] = img.data[s + 3] as number;
    }
  }
  return { w: img.w, h: img.h, data: out };
}
