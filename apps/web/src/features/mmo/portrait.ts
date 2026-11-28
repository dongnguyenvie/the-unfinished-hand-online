// Pencil portraits for the dialogue window: head-and-shoulders drawings laid down the way the reference paints its
// item and class pictures. The drawing engine (`runsOf`, `penRun`, `lay`, `fill`, `render`) is ported from
// procedural-rpg src/ui/art.ts (MIT, THIRD_PARTY_NOTICES.md); the busts are this game's. A portrait is painted once
// and cached.
import { NAMED_NPC_LOOKS } from '@repo/renderer-three/pencil';

type Rand = () => number;
interface Pt {
  x: number;
  y: number;
}
interface Box {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}
interface Mat {
  base: string;
  deep: string;
}
interface Run {
  pts: Pt[];
  closed: boolean;
}
type Prim =
  { t: 'shape'; d: string; mat: Mat; shade: number; pen: number } | { t: 'line'; d: string; w: number; color: string };
interface Unit {
  gap: number;
  lw: number;
  pen: number;
  wob: number;
  mis: number;
  minW: number;
}

const INK = '#3b2414';
const PAPER = '#f6f0e1';
const SLANT = -1.08;
const LIGHT = { x: 0.62, y: 0.78 };

function rng(seed: number): Rand {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let x = a;
    x = Math.imul(x ^ (x >>> 15), x | 1);
    x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}

function hash(s: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193) >>> 0;
  return h >>> 0;
}

function shadeOf(hex: string, k: number): string {
  const n = parseInt(hex.slice(1), 16);
  const f = (v: number): string =>
    Math.max(0, Math.min(255, Math.round(k < 0 ? v * (1 + k) : v + (255 - v) * k)))
      .toString(16)
      .padStart(2, '0');
  return `#${f(n >> 16)}${f((n >> 8) & 255)}${f(n & 255)}`;
}

const flat = (hex: string): Mat => ({ base: hex, deep: shadeOf(hex, -0.45) });
const smooth = (a: number, b: number, x: number): number => {
  const v = Math.max(0, Math.min(1, (x - a) / (b - a)));
  return v * v * (3 - 2 * v);
};

let probe: SVGPathElement | null = null;
const runCache = new Map<string, Run[]>();

function runsOf(d: string): Run[] {
  const hit = runCache.get(d);
  if (hit) return hit;
  if (!probe) {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('aria-hidden', 'true');
    svg.style.cssText = 'position:absolute;width:0;height:0;overflow:hidden;visibility:hidden;pointer-events:none';
    probe = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    svg.appendChild(probe);
    document.body.appendChild(svg);
  }
  const runs: Run[] = [];
  for (const part of d.split(/(?=M)/)) {
    const sub = part.trim();
    if (!sub) continue;
    probe.setAttribute('d', sub);
    const len = probe.getTotalLength();
    const n = Math.max(6, Math.min(260, Math.ceil(len / 1.1)));
    const pts: Pt[] = [];
    for (let i = 0; i <= n; i++) {
      const p = probe.getPointAtLength((len * i) / n);
      pts.push({ x: p.x, y: p.y });
    }
    runs.push({ pts, closed: /z\s*$/i.test(sub) });
  }
  runCache.set(d, runs);
  return runs;
}

function noise(r: Rand): (t: number) => number {
  const tab = Array.from({ length: 64 }, () => r() * 2 - 1);
  return (v) => {
    const i = Math.floor(v);
    const f = v - i;
    const s = f * f * (3 - 2 * f);
    const a = tab[((i % 64) + 64) % 64] as number;
    const b = tab[(((i + 1) % 64) + 64) % 64] as number;
    return a + (b - a) * s;
  };
}

function penRun(
  ctx: CanvasRenderingContext2D,
  pts: readonly Pt[],
  closed: boolean,
  width: number,
  color: string,
  alpha: number,
  wob: number,
  r: Rand,
): void {
  const n = pts.length;
  if (n < 2) return;
  const bend = noise(r);
  const press = noise(r);
  const out: Pt[] = [];
  for (let i = 0; i < n; i++) {
    const a = pts[Math.max(0, i - 1)] as Pt;
    const b = pts[Math.min(n - 1, i + 1)] as Pt;
    const p = pts[i] as Pt;
    const tx = b.x - a.x;
    const ty = b.y - a.y;
    const l = Math.hypot(tx, ty) || 1;
    const off = wob * bend(i * 0.09);
    out.push({ x: p.x - (ty / l) * off, y: p.y + (tx / l) * off });
  }
  if (closed) {
    const extra = Math.min(n - 1, 2 + Math.floor(r() * 4));
    for (let i = 1; i <= extra; i++) {
      const p = out[i] as Pt;
      out.push({ x: p.x + (r() - 0.5) * wob, y: p.y + (r() - 0.5) * wob });
    }
  }
  ctx.strokeStyle = color;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  const step = 6;
  for (let i = 0; i < out.length - 1; i += step) {
    ctx.globalAlpha = alpha * (0.84 + 0.16 * press(i * 0.05 + 7));
    ctx.lineWidth = width * (0.74 + 0.4 * (press(i * 0.04) * 0.5 + 0.5));
    ctx.beginPath();
    ctx.moveTo((out[i] as Pt).x, (out[i] as Pt).y);
    for (let j = i + 1; j <= Math.min(out.length - 1, i + step); j++) ctx.lineTo((out[j] as Pt).x, (out[j] as Pt).y);
    ctx.stroke();
  }
}

function lay(
  ctx: CanvasRenderingContext2D,
  box: Box,
  gap: number,
  angle: number,
  density: number,
  keep: (x: number, y: number) => number,
  color: string,
  alpha: number,
  width: number,
  r: Rand,
): void {
  const dx = Math.cos(angle);
  const dy = Math.sin(angle);
  const nx = -dy;
  const ny = dx;
  const cx = (box.x0 + box.x1) / 2;
  const cy = (box.y0 + box.y1) / 2;
  const reach = Math.hypot(box.x1 - box.x0, box.y1 - box.y0) / 2 + gap;
  const paths = [new Path2D(), new Path2D(), new Path2D()];
  const seg = gap * 2.4;
  for (let s = -reach; s <= reach; s += gap) {
    if (r() > density) continue;
    const o = s + (r() - 0.5) * gap * 0.6;
    const bx = cx + nx * o;
    const by = cy + ny * o;
    const path = paths[Math.floor(r() * 3)] as Path2D;
    let v = -reach - r() * gap * 2;
    let drawing = false;
    while (v < reach) {
      const v2 = v + seg * (0.7 + r() * 0.6);
      const mid = (v + v2) / 2;
      if (keep(bx + dx * mid, by + dy * mid) > r()) {
        if (!drawing) path.moveTo(bx + dx * v, by + dy * v);
        path.lineTo(bx + dx * v2 + (r() - 0.5) * gap * 0.18, by + dy * v2 + (r() - 0.5) * gap * 0.18);
        drawing = true;
      } else drawing = false;
      v = v2;
    }
  }
  ctx.strokeStyle = color;
  ctx.lineCap = 'round';
  paths.forEach((p, i) => {
    ctx.globalAlpha = alpha * (0.6 + i * 0.2);
    ctx.lineWidth = width * (0.8 + i * 0.22);
    ctx.stroke(p);
  });
}

function boxOf(runs: readonly Run[]): Box {
  const b = { x0: 1e9, y0: 1e9, x1: -1e9, y1: -1e9 };
  for (const run of runs) {
    for (const p of run.pts) {
      b.x0 = Math.min(b.x0, p.x);
      b.y0 = Math.min(b.y0, p.y);
      b.x1 = Math.max(b.x1, p.x);
      b.y1 = Math.max(b.y1, p.y);
    }
  }
  return b;
}

function fill(ctx: CanvasRenderingContext2D, p: Extract<Prim, { t: 'shape' }>, box: Box, u: Unit, r: Rand): void {
  const path = new Path2D(p.d);
  ctx.save();
  ctx.translate(u.mis, u.mis * 0.8);
  ctx.clip(path);
  ctx.globalAlpha = 0.2;
  ctx.fillStyle = p.mat.base;
  ctx.fill(path);
  lay(ctx, box, u.gap, SLANT, 0.96, () => 0.93, p.mat.base, 0.92, u.lw, r);
  const cx = (box.x0 + box.x1) / 2;
  const cy = (box.y0 + box.y1) / 2;
  const ext = ((box.x1 - box.x0) * LIGHT.x + (box.y1 - box.y0) * LIGHT.y) / 2 || 1;
  const amount = 0.45 + p.shade;
  const keep = (x: number, y: number): number =>
    smooth(-0.2, 0.5, ((x - cx) * LIGHT.x + (y - cy) * LIGHT.y) / ext) * amount;
  lay(ctx, box, u.gap * 1.12, SLANT + 0.16, 0.92, keep, p.mat.deep, 0.8, u.lw, r);
  ctx.restore();
}

function tooth(ctx: CanvasRenderingContext2D, vw: number, vh: number, r: Rand): void {
  const n = Math.floor((vw * vh) / 28);
  ctx.fillStyle = INK;
  for (let i = 0; i < n; i++) {
    ctx.globalAlpha = 0.02 + r() * 0.05;
    const s = 0.3 + r() * 0.5;
    ctx.fillRect(r() * vw, r() * vh, s, s * (0.5 + r()));
  }
  ctx.fillStyle = PAPER;
  for (let i = 0; i < n * 0.6; i++) {
    ctx.globalAlpha = 0.2 + r() * 0.35;
    const s = 0.25 + r() * 0.45;
    ctx.fillRect(r() * vw, r() * vh, s, s);
  }
  ctx.globalAlpha = 1;
}

function unitFor(scale: number): Unit {
  const gap = Math.min(2.8, Math.max(1.25, scale * 1.6));
  return {
    gap: gap / scale,
    lw: (gap * 0.62) / scale,
    pen: Math.min(2.6, Math.max(0.95, scale * 1.4)) / scale,
    wob: 0.55,
    mis: 0.45,
    minW: 0.75 / scale,
  };
}

function render(prims: readonly Prim[], px: number, seed: number): HTMLCanvasElement {
  const cv = document.createElement('canvas');
  cv.width = px;
  cv.height = px;
  const ctx = cv.getContext('2d');
  if (!ctx) return cv;
  const scale = px / 100;
  ctx.setTransform(scale, 0, 0, scale, 0, 0);
  const u = unitFor(scale);
  const r = rng(seed ^ 0x9e3779b9);
  ctx.fillStyle = PAPER;
  ctx.fillRect(0, 0, 100, 100);
  for (const p of prims) {
    const runs = runsOf(p.d);
    if (p.t === 'shape') {
      fill(ctx, p, boxOf(runs), u, r);
      for (const run of runs) penRun(ctx, run.pts, run.closed, (u.pen * p.pen) / 2, INK, 1, u.wob, r);
      if (r() < 0.4) {
        for (const run of runs) penRun(ctx, run.pts, run.closed, u.pen * p.pen * 0.22, INK, 0.32, u.wob * 1.8, r);
      }
    } else {
      for (const run of runs) penRun(ctx, run.pts, false, Math.max(p.w, u.minW), p.color, 1, u.wob * 0.8, r);
    }
  }
  tooth(ctx, 100, 100, r);
  return cv;
}

// ---- The busts -------------------------------------------------------------------------------------------------

type Hair = 'short' | 'long' | 'bun' | 'bald' | 'tail';
type Hat = 'none' | 'hood' | 'cap' | 'helm' | 'brim';

interface Bust {
  skin: string;
  hair: string;
  cloth: string;
  trim: string;
  style: Hair;
  hat: Hat;
  beard?: boolean;
  glasses?: boolean;
}

const SKIN = ['#f0c9a0', '#e3b184', '#c98f63', '#a86f48'];
const LOOKS: Record<string, Partial<Bust>> = {
  bram: { cloth: '#546c9c', trim: '#749c8a', hair: '#968e84', style: 'short', beard: true },
  grisaille: { cloth: '#6b6f80', trim: '#e8e2d4', hair: '#c4c4cc', style: 'bun', glasses: true },
  pell: { cloth: '#b08054', trim: '#e2bc82', hair: '#4a4d5e', style: 'short', hat: 'cap' },
  odette: { cloth: '#96b278', trim: '#deb26e', hair: '#7a3e2c', style: 'long' },
  corvin: { cloth: '#4a4d5e', trim: '#b3341f', hair: '#36343c', style: 'short' },
  guard: { cloth: '#8f97a3', trim: '#546c9c', hair: '#7a3e2c', style: 'short', hat: 'helm' },
  tamsin: { cloth: '#c49434', trim: '#885478', hair: '#a84c2e', style: 'tail' },
  sage: { cloth: '#885a78', trim: '#e2b034', hair: '#e8e2d4', style: 'long', hat: 'hood' },
  jeweller: { cloth: '#885478', trim: '#e9bd48', hair: '#36343c', style: 'bun', glasses: true },
  rowan: { cloth: '#5e8c4e', trim: '#deb26e', hair: '#d69a46', style: 'tail' },
  tinker: { cloth: '#b08054', trim: '#749c8a', hair: '#968e84', style: 'bald', beard: true },
  market_clerk: { cloth: '#469696', trim: '#e2bc82', hair: '#4a4d5e', style: 'bun', hat: 'brim' },
  townsfolk: { cloth: '#c8b48a', trim: '#b84a3a', hair: '#7a3e2c', style: 'short' },
  warden: { cloth: '#546c9c', trim: '#749c8a', hair: '#968e84', style: 'short', hat: 'brim' },
};

/** `FigureLook.hairStyle` as the bust's nearest hair. */
const STYLE_OF: readonly Hair[] = ['short', 'long', 'bun', 'tail', 'long', 'short', 'short', 'bun'];

const hex = (c: readonly number[]): string =>
  `#${c
    .map((v) =>
      Math.round(v * 255)
        .toString(16)
        .padStart(2, '0'),
    )
    .join('')}`;

/** A named townsperson's bust in the pencils of their figure, so both are the same person. */
function namedBust(look: string): Partial<Bust> | undefined {
  const named = NAMED_NPC_LOOKS[look];
  if (!named) return undefined;
  const [cloth, trim, hair] = named.pencils;
  return { cloth: hex(cloth), trim: hex(trim), hair: hex(hair), style: STYLE_OF[named.hairStyle ?? 0] ?? 'short' };
}

function bustOf(look: string, seed: number): Bust {
  const r = rng(seed);
  const pick = <T>(list: readonly T[]): T => list[Math.floor(r() * list.length)] as T;
  return {
    skin: pick(SKIN),
    hair: pick(['#7a3e2c', '#e2bc82', '#36343c', '#a84c2e', '#c4c4cc']),
    cloth: pick(['#b84a3a', '#4f6c9e', '#5e8c4e', '#c49434', '#885478', '#469696']),
    trim: pick(['#e2bc82', '#deb26e', '#e8e2d4']),
    style: pick<Hair>(['short', 'long', 'bun', 'tail']),
    hat: 'none',
    ...(LOOKS[look] ?? namedBust(look)),
  };
}

const ring = (cx: number, cy: number, rx: number, ry = rx): string =>
  `M${cx - rx} ${cy}a${rx} ${ry} 0 1 0 ${rx * 2} 0a${rx} ${ry} 0 1 0 ${-rx * 2} 0z`;

function draw(b: Bust, mood: 'blot' | null): Prim[] {
  const out: Prim[] = [];
  const shape = (d: string, color: string, shade = 0.3, pen = 2): void => {
    out.push({ t: 'shape', d, mat: flat(color), shade, pen });
  };
  const line = (d: string, w = 1.4, color = INK): void => {
    out.push({ t: 'line', d, w, color });
  };
  if (mood === 'blot') {
    // The thing in the cellar: a slumped black shape with a mustard scar.
    shape('M14 94Q10 62 30 48Q34 24 52 24Q74 26 72 50Q92 62 88 94Z', '#2f2c38', 0.4);
    shape(ring(42, 50, 4, 5), '#f4fbff', 0.05, 1.2);
    shape(ring(60, 52, 3.4, 4.4), '#f4fbff', 0.05, 1.2);
    line('M30 68Q48 60 66 76', 4, '#c49434');
    line('M24 88q8 6 14 0M62 90q8 6 14-2', 2, '#2f2c38');
    return out;
  }
  // Hair behind the head.
  if (b.style === 'long') shape('M28 36Q26 14 50 14Q74 14 72 36L78 74Q64 80 60 66L40 66Q36 80 22 74Z', b.hair, 0.35);
  if (b.style === 'tail') shape('M64 30Q86 34 80 66Q74 62 72 54Q70 42 62 40Z', b.hair, 0.35);
  if (b.style === 'bun') shape(ring(50, 16, 10, 8), b.hair, 0.3);
  if (b.hat === 'hood') shape('M24 62Q16 10 50 8Q84 10 76 62Q64 52 50 52Q36 52 24 62Z', b.cloth, 0.4);
  // Shoulders and collar.
  shape('M12 100Q14 70 38 66L50 74L62 66Q86 70 88 100Z', b.cloth, 0.3);
  shape('M38 66L50 74L62 66L58 80L50 76L42 80Z', b.trim, 0.2, 1.6);
  // Neck and head.
  shape('M43 56h14v14q-7 6-14 0z', b.skin, 0.3, 1.6);
  shape('M32 38Q32 19 50 19Q68 19 68 38Q68 54 59 60Q50 66 41 60Q32 54 32 38Z', b.skin, 0.18);
  shape(ring(31, 42, 3, 5), b.skin, 0.2, 1.4);
  shape(ring(69, 42, 3, 5), b.skin, 0.2, 1.4);
  // Hair on top.
  if (b.style === 'short' || b.style === 'tail') {
    shape('M31 40Q28 16 50 16Q72 16 69 40Q66 28 58 26Q50 34 34 30Z', b.hair, 0.3);
  } else if (b.style === 'long' || b.style === 'bun') {
    shape('M31 42Q28 17 50 17Q72 17 69 42Q62 24 50 24Q38 28 31 42Z', b.hair, 0.3);
  } else {
    line('M36 26q6-5 12-5M33 38q0-6 3-9', 1.2, b.hair);
  }
  // Face.
  line('M39 37q4-2.4 8-0.4M53 36.6q4-2 8 0.4', 1.6, b.hair);
  shape(ring(43, 42, 1.7, 2), '#3b2414', 0, 1);
  shape(ring(57, 42, 1.7, 2), '#3b2414', 0, 1);
  line('M50 42q-1 6-2.6 8q2 1.6 4.6 0.6', 1.2);
  line('M43 55q7 3.6 14-0.4', 1.5, '#8c261b');
  line('M36 49l5-1M59 48l5 1', 1, '#d8584a');
  if (b.glasses) line(`${ring(43, 42, 6, 5)}${ring(57, 42, 6, 5)}M49 41h2M37 41l-5-2M63 41l5-2`, 1.2);
  if (b.beard) {
    shape('M36 48Q38 72 50 74Q62 72 64 48Q58 54 50 52Q42 54 36 48Z', b.hair, 0.3, 1.6);
    line('M44 56q6 2.6 12 0', 1.3);
  }
  // Hats.
  if (b.hat === 'cap') shape('M30 32Q30 12 50 12Q70 12 70 32L82 34Q72 40 66 34Q50 28 34 34Z', b.trim, 0.3);
  if (b.hat === 'helm') {
    shape('M28 36Q28 10 50 10Q72 10 72 36L66 36Q50 30 34 36Z', '#b7c0cc', 0.25);
    line('M50 11v22', 1.6);
  }
  if (b.hat === 'brim') {
    shape('M16 32Q50 20 84 32Q50 42 16 32Z', b.trim, 0.3);
    shape('M34 30Q34 8 50 8Q66 8 66 30Q50 26 34 30Z', b.trim, 0.25);
  }
  return out;
}

const cache = new Map<string, HTMLCanvasElement>();

/** The portrait of an NPC with look `look` (content/npcs), `key` its content key, `px` pixels square. */
export function portrait(key: string, look: string, px: number): HTMLCanvasElement {
  const id = `${key}|${look}|${px}`;
  let hit = cache.get(id);
  if (!hit) {
    const seed = hash(key);
    const mood = key === 'blot_that_speaks' || key === 'heart_settles' ? 'blot' : null;
    hit = render(draw(bustOf(key in LOOKS ? key : look, seed), mood), px, seed);
    cache.set(id, hit);
  }
  return hit;
}
