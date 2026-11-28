// Hand-drawn SVG icons, from procedural-rpg src/ui/icons.ts (MIT, THIRD_PARTY_NOTICES.md). Only the glyphs this
// HUD shows are kept; the strings are built once at load.
import {
  ACCENTS,
  HATCH,
  Hold,
  itemArt,
  LINE_WEIGHT,
  Mat,
  PartKind,
  RarityClass,
  rarityClass,
  type ItemArt,
  type ItemRef,
  type Part,
  type Rgb,
} from '@repo/renderer-three/gear';

const PEN = '#623c1e';
const PAPER = '#f1ebdc';
const RED = '#d64634';

const svg = (body: string, cls = ''): string =>
  `<svg viewBox="0 0 40 40" aria-hidden="true" ${cls ? `class="${cls}"` : ''} fill="none" stroke="${PEN}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;

/** Pencil colour of each damage element (the fill of a skill icon). */
export const ELEMENT_PENCIL = {
  physical: '#e2bc82',
  fire: '#f09e4a',
  frost: '#88b4d8',
  storm: '#f4be3e',
  poison: '#86c06a',
  shadow: '#8a7aa8',
} as const;

const GLYPHS: Record<string, (c: string) => string> = {
  slash: (c) =>
    `<path d="M7 33L31 9" stroke-width="5" stroke="${c}"/><path d="M7 33L31 9"/><path d="M26 7l7 0 0 7"/><path d="M10 24l-4 6 6-4"/>`,
  cleave: (c) =>
    `<path d="M6 31C9 15 21 6 35 7 25 12 17 21 15 34z" fill="${c}"/><path d="M9 25c4-8 10-13 18-15" stroke-width="1.4"/><path d="M27 30l6 4M30 26l5 2" stroke="${RED}"/>`,
  shield: (c) =>
    `<path d="M20 5l12 4v9c0 9-6 14-12 17C14 32 8 27 8 18V9z" fill="${c}"/><path d="M20 9v22M12 17h16" stroke-width="1.4"/>`,
  charge: (c) =>
    `<path d="M6 20h18l-5-7M24 20l-5 7" stroke-width="3" stroke="${c}"/><path d="M6 20h18l-5-7M24 20l-5 7"/><path d="M28 12v16M33 14v12" stroke="${RED}"/>`,
  heart: (c) =>
    `<path d="M20 34C8 25 6 18 9 13c3-5 9-4 11 0 2-4 8-5 11 0 3 5 1 12-11 21z" fill="${c}"/><path d="M20 15v10M15 20h10" stroke="${PAPER}" stroke-width="3.2"/>`,
  drop: (c) =>
    `<path d="M20 5c6 9 11 15 11 21a11 11 0 0 1-22 0c0-6 5-12 11-21z" fill="${c === '#e2bc82' ? '#d8584a' : c}"/><path d="M15 26a5 5 0 0 0 4 5" stroke="${PAPER}" stroke-width="2.4"/>`,
  orb: (c) =>
    `<circle cx="20" cy="20" r="13" fill="${c}"/><path d="M14 16a7 7 0 0 1 7-5" stroke="${PAPER}" stroke-width="3"/>`,
  star: (c) => `<path d="M20 4l5 10 11 2-8 8 2 11-10-5-10 5 2-11-8-8 11-2z" fill="${c}"/>`,
  flask: (c) =>
    `<path d="M12.5 24h15l3.5 6a3 3 0 0 1-3 5H12a3 3 0 0 1-3-5z" fill="${c}" stroke="none"/><path d="M16 8v7L9 27a5 5 0 0 0 4 8h14a5 5 0 0 0 4-8l-7-12V8"/><rect x="15" y="4" width="10" height="4" rx="1.5" fill="#b08054"/>`,
};

export function glyph(name: string, color: string, cls = ''): string {
  const draw = GLYPHS[name] ?? GLYPHS['star'];
  return svg(draw ? draw(color) : '', cls);
}

export const MENU_ICONS: Record<string, string> = {
  character: svg(
    `<circle cx="20" cy="13" r="7" fill="${PAPER}"/><path d="M7 35c0-9 6-13 13-13s13 4 13 13z" fill="#d64634"/>`,
  ),
  inventory: svg(
    `<path d="M9 16h22l2 17a3 3 0 0 1-3 3H10a3 3 0 0 1-3-3z" fill="#e2bc82"/><path d="M14 16v-3a6 6 0 0 1 12 0v3"/>`,
  ),
  skills: svg(
    `<path d="M20 35V20M20 20l-9-9M20 20l9-9M20 27l-7-4M20 27l7-4" stroke-width="2.2"/><circle cx="11" cy="10" r="4" fill="#f4be3e"/><circle cx="29" cy="10" r="4" fill="#f4be3e"/><circle cx="20" cy="20" r="4" fill="#d64634"/>`,
  ),
  journal: svg(
    `<path d="M9 6h20a2 2 0 0 1 2 2v26H11a2 2 0 0 1-2-2z" fill="#e2bc82"/><path d="M14 13h12M14 19h12M14 25h8" stroke-width="1.6"/>`,
  ),
  menu: svg(`<path d="M8 12h24M8 20h24M8 28h24" stroke-width="3"/>`),
};

export const EVADE_ICON = svg(
  `<path d="M6 28c8 2 16-2 22-12" stroke-dasharray="3 3"/><path d="M24 10l8 4-4 8" stroke-width="2.6"/><circle cx="10" cy="26" r="4" fill="#88b4d8"/>`,
);

// ---- Item icons (docs/content/variety.md) ------------------------------------------------------------------------
// Pencil drawings of the same part lists the 3D meshes are raymarched from (renderer-three `pencil/gear`), so an
// icon cannot drift from its mesh. Rarity reads as on the mesh: accent pencil, line weight and hatching. Strings are
// built once per look and kept.

type Point = [number, number];

const MAT_PENCIL: Record<number, string> = {
  [Mat.metal]: '#c3cbdc',
  [Mat.iron]: '#6c6f82',
  [Mat.wood]: '#b08054',
  [Mat.leather]: '#8a4c38',
  [Mat.paper]: '#f6ecd2',
  [Mat.ink]: '#2a2932',
};

const hex = (c: Rgb, k = 1): string =>
  `#${c
    .map((v) =>
      Math.round(v * k)
        .toString(16)
        .padStart(2, '0'),
    )
    .join('')}`;

function matColor(m: number, art: ItemArt, cls: number): string {
  const accent = ACCENTS[cls] as Rgb;
  if (m === Mat.cloth) return hex(art.tint);
  if (m === Mat.deep) return hex(art.tint, 0.65);
  if (m === Mat.trim) return hex(accent);
  if (m === Mat.glow) return cls === 0 ? '#a8d0ea' : hex(accent);
  // The finer the item, the more of its accent shows in the steel.
  if (m === Mat.metal && cls >= 2) {
    return hex([195, 203, 220].map((v, i) => v + ((accent[i] as number) - v) * 0.45) as unknown as Rgb);
  }
  return MAT_PENCIL[m] ?? '#c3cbdc';
}

const around = (cx: number, cy: number, rx: number, ry: number, from = 0, to = Math.PI * 2, n = 14): Point[] =>
  Array.from({ length: n + 1 }, (_, i) => {
    const a = from + ((to - from) * i) / n;
    return [cx + Math.cos(a) * rx, cy + Math.sin(a) * ry];
  });

/** The closed outlines of a part in item space (a second one is a hole). */
function outlines(p: Part): Point[][] {
  const { ax, ay, bx, by, r1, r2 } = p;
  switch (p.k) {
    case PartKind.taper:
    case PartKind.blade: {
      const a = Math.atan2(by - ay, bx - ax);
      const nx = -Math.sin(a);
      const ny = Math.cos(a);
      if (p.k === PartKind.blade) {
        const tip: Point[] =
          r2 > 0
            ? [
                [bx + nx * r2, by + ny * r2],
                [bx - nx * r2, by - ny * r2],
              ]
            : [[bx, by]];
        return [[[ax + nx * r1, ay + ny * r1], ...tip, [ax - nx * r1, ay - ny * r1]]];
      }
      return [
        [
          ...around(bx, by, r2, r2, a - Math.PI / 2, a + Math.PI / 2, 6),
          ...around(ax, ay, r1, r1, a + Math.PI / 2, a + (Math.PI * 3) / 2, 6),
        ],
      ];
    }
    case PartKind.ball:
    case PartKind.disc:
      return [around(ax, ay, r1, r1, 0, Math.PI * 2, 18)];
    case PartKind.ring:
      return [
        around(ax, ay, r1 + r2, r1 + r2, 0, Math.PI * 2, 22),
        around(ax, ay, r1 - r2, r1 - r2, 0, Math.PI * 2, 22),
      ];
    case PartKind.box:
      return [
        [
          [ax - bx, ay - by],
          [ax + bx, ay - by],
          [ax + bx, ay + by],
          [ax - bx, ay + by],
        ],
      ];
    case PartKind.arc:
    case PartKind.fan: {
      const n = 14;
      const outer: Point[] = [];
      const inner: Point[] = [];
      for (let i = 0; i <= n; i++) {
        const u = (i / n) * 2 - 1;
        const a = bx + by * u;
        const w = p.k === PartKind.arc ? r2 : r2 * (1 - 0.8 * u * u);
        outer.push([ax + Math.cos(a) * (r1 + w), ay + Math.sin(a) * (r1 + w)]);
        inner.push([ax + Math.cos(a) * (r1 - w), ay + Math.sin(a) * (r1 - w)]);
      }
      return [[...outer, ...inner.reverse()]];
    }
    case PartKind.dome: {
      // The shell above its cut line.
      const low = Math.asin(Math.max(-1, Math.min(1, bx / r1)));
      const shell = around(ax, ay, r1, r1, low, Math.PI - low, 18);
      if (by > r1) return [shell];
      const w = Math.sqrt(Math.max(0, r1 * r1 - by * by)) * 0.92;
      return [shell, around(ax, ay + bx, w, 0.2 - bx, 0, Math.PI, 12)];
    }
    default:
      return [
        [
          [ax - r1, ay - by],
          [ax + r1, ay - by],
          [ax + r2, ay + by],
          [ax - r2, ay + by],
        ],
      ];
  }
}

/** A hand does not draw a straight line: a small fixed wobble. */
const wobble = (i: number, amount: number): number => (((i * 7919 + 104729) % 97) / 97 - 0.5) * amount;

/** The segments of parallel lines `slope` x + y = c inside a polygon (even-odd). */
function hatchLines(poly: Point[], slope: number, pitch: number): string {
  const value = ([x, y]: Point): number => y + slope * x;
  let lo = Infinity;
  let hi = -Infinity;
  for (const p of poly) {
    lo = Math.min(lo, value(p));
    hi = Math.max(hi, value(p));
  }
  let d = '';
  for (let c = lo + pitch * 0.6; c < hi; c += pitch) {
    const hits: Point[] = [];
    poly.forEach((a, i) => {
      const b = poly[(i + 1) % poly.length] as Point;
      const va = value(a) - c;
      const vb = value(b) - c;
      if (va < 0 === vb < 0) return;
      const t = va / (va - vb);
      hits.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    });
    hits.sort((a, b) => a[0] - b[0]);
    for (let i = 0; i + 1 < hits.length; i += 2) {
      const [a, b] = [hits[i] as Point, hits[i + 1] as Point];
      d += `M${a[0].toFixed(3)} ${a[1].toFixed(3)}L${b[0].toFixed(3)} ${b[1].toFixed(3)}`;
    }
  }
  return d;
}

function drawItem(art: ItemArt, cls: number): string {
  const tilted = art.hold === Hold.hand || art.hold === Hold.upright || art.hold === Hold.arm;
  const turn = tilted ? 0.7 : 0;
  const cos = Math.cos(turn);
  const sin = Math.sin(turn);
  // Back to front; a stable sort keeps the builder's order at one depth.
  const parts = [...art.parts].sort((a, b) => a.z - b.z);
  const flip = (loops: Point[][]): Point[][] => loops.map((o) => o.map(([x, y]): Point => [-x, y]).reverse());
  const shift = (loops: Point[][], by: number): Point[][] => loops.map((o) => o.map(([x, y]): Point => [x + by, y]));
  const shapes = parts.map((part) => {
    const own = outlines(part);
    let loops = part.mirror ? [own, flip(own)] : [own];
    // Worn on both limbs: the pair, the left one mirrored.
    if (art.pair > 0) loops = loops.flatMap((o) => [shift(o, art.pair), shift(flip(o), -art.pair)]);
    return { part, loops };
  });
  const turned = ([x, y]: Point): Point => [x * cos - y * sin, x * sin + y * cos];
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  const grow = (p: Point): void => {
    const [x, y] = turned(p);
    x0 = Math.min(x0, x);
    y0 = Math.min(y0, y);
    x1 = Math.max(x1, x);
    y1 = Math.max(y1, y);
  };
  for (const s of shapes) for (const group of s.loops) for (const loop of group) loop.forEach(grow);
  if (art.tip) {
    grow([art.tip[0], art.tip[1]]);
    grow([art.tip[0], -art.tip[1]]);
  }
  const scale = 35 / Math.max(x1 - x0, y1 - y0, 0.2);
  const px = (v: number): string => (v / scale).toFixed(4);
  // At icon size the outline weights are spread wider than on the mesh, to read apart.
  const line = 0.7 + ((LINE_WEIGHT[cls] as number) - 1) * 1.4;
  let n = 0;
  const path = (loop: Point[]): string =>
    `M${loop.map(([x, y]) => `${(x + wobble(n++, 0.5 / scale)).toFixed(3)} ${(y + wobble(n++, 0.5 / scale)).toFixed(3)}`).join('L')}Z`;
  let body = '';
  if (art.tip) {
    body += `<path d="M${art.tip[0]} ${art.tip[1]}L${art.tip[0]} ${-art.tip[1]}" fill="none" stroke-width="${px(0.7)}"/>`;
  }
  // A thin shaft must still show at icon size.
  const least = 0.75 / scale;
  for (const { part, loops } of shapes) {
    const thin =
      (part.k === PartKind.taper && Math.max(part.r1, part.r2) < least) || (part.k === PartKind.arc && part.r2 < least);
    if (thin) {
      const color = matColor(part.m, art, cls);
      for (const group of loops) {
        const d = group.map(path).join('');
        body += `<path d="${d}" fill="${color}" stroke="${color}" stroke-width="${px(1.5)}"/>`;
        body += `<path d="${d}" fill="none" stroke-width="${px(line * 0.4)}"/>`;
      }
      continue;
    }
    const color = matColor(part.m, art, cls);
    const hatched = part.m !== Mat.ink && part.m !== Mat.glow && part.m !== Mat.paper;
    for (const group of loops) {
      const d = group.map(path).join('');
      // A dome's second loop is its face opening, shaded rather than cut out.
      const evenOdd = part.k === PartKind.ring ? ' fill-rule="evenodd"' : '';
      if (part.k === PartKind.dome) {
        body += `<path d="${path(group[0] as Point[])}" fill="${color}" stroke-width="${px(line)}"/>`;
        if (group[1]) body += `<path d="${path(group[1])}" fill="#4a3a34" stroke-width="${px(line * 0.7)}"/>`;
      } else {
        body += `<path d="${d}" fill="${color}"${evenOdd} stroke-width="${px(line)}"/>`;
      }
      const ways = HATCH[cls] as number;
      if (ways > 0 && hatched) {
        const outer = group[0] as Point[];
        const pitch = (cls === RarityClass.set ? 3.6 : 2.7) / scale;
        const lines = hatchLines(outer, -1, pitch) + (ways > 1 ? hatchLines(outer, 1, pitch) : '');
        if (lines) body += `<path d="${lines}" fill="none" stroke-width="${px(0.45)}" opacity="0.55"/>`;
      }
    }
  }
  const cx = (x0 + x1) / 2;
  const cy = (y0 + y1) / 2;
  const matrix = [scale * cos, -scale * sin, -scale * sin, -scale * cos, 20 - scale * cx, 20 + scale * cy];
  return `<svg viewBox="0 0 40 40" aria-hidden="true" class="item-icon" stroke="${PEN}" stroke-linejoin="round" stroke-linecap="round"><g transform="matrix(${matrix.map((v) => v.toFixed(4)).join(' ')})">${body}</g></svg>`;
}

const itemIcons = new Map<string, string>();

/**
 * The icon of an item: `ref` names its base or unique and its tier, `rarity` is 0..4. Empty for an item this
 * build's content does not know.
 */
export function itemIcon(ref: ItemRef, rarity: number): string {
  const cls = rarityClass(rarity, ref.unique);
  const key = `${ref.base}:${ref.unique}:${ref.tier}:${cls}`;
  let svgText = itemIcons.get(key);
  if (svgText === undefined) {
    const art = itemArt(ref);
    svgText = art ? drawItem(art, cls) : '';
    itemIcons.set(key, svgText);
  }
  return svgText;
}
