// Hand-drawn SVG icons, from procedural-rpg src/ui/icons.ts (MIT, THIRD_PARTY_NOTICES.md); the strings are built once
// at load.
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

/** The icon frame: a 40x40 pen drawing. */
export const iconFrame = (body: string, cls = ''): string =>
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
  spiral: (c) =>
    `<circle cx="20" cy="20" r="13" fill="${c}"/><path d="M20 20c3 0 4 3 2 5s-7 1-7-4 5-9 10-7 8 9 4 13" stroke-width="1.6"/>`,
  horn: (c) =>
    `<path d="M6 26c8-1 16-8 22-18l5 3c-3 10-11 20-24 21z" fill="${c}"/><path d="M31 9c2 2 3 4 2 6"/><path d="M8 33l-2 3M12 34l0 3" stroke="${RED}"/>`,
  armor: (c) =>
    `<path d="M12 7l8 3 8-3 6 6-4 5v15H10V18l-4-5z" fill="${c}"/><path d="M20 10v23M14 18h12" stroke-width="1.4"/>`,
  leap: (c) =>
    `<path d="M6 32c6-18 18-24 28-22" stroke-dasharray="3 3"/><circle cx="31" cy="11" r="5" fill="${c}"/><path d="M4 34h12" stroke-width="2.6"/>`,
  charge: (c) =>
    `<path d="M6 20h18l-5-7M24 20l-5 7" stroke-width="3" stroke="${c}"/><path d="M6 20h18l-5-7M24 20l-5 7"/><path d="M28 12v16M33 14v12" stroke="${RED}"/>`,
  quake: (c) =>
    `<path d="M4 28h32" stroke-width="2.4"/><path d="M20 28l-4-8 5-4-3-8" stroke="${RED}" stroke-width="2.4"/><path d="M8 28c2-6 6-8 8-8M32 28c-2-6-6-8-9-8" fill="${c}"/>`,
  flame: (c) =>
    `<path d="M20 35c-8 0-12-6-10-12 2-5 6-7 6-13 5 3 6 7 6 10 2-2 3-4 3-6 4 4 6 8 5 12-1 5-5 9-10 9z" fill="${c}"/><path d="M20 33c-3 0-5-3-4-6 1-2 3-3 3-6 3 2 5 5 4 8-1 2-1 4-3 4z" fill="${PAPER}"/>`,
  banner: (c) => `<path d="M11 5v32"/><path d="M11 7h20l-5 6 5 6H11" fill="${c}"/>`,
  meteor: (c) =>
    `<circle cx="25" cy="25" r="8" fill="${c}"/><path d="M5 5l14 14M10 4l10 10M4 10l10 10" stroke="${RED}"/>`,
  spark: (c) => `<path d="M22 4L10 22h9l-3 14 14-19h-9z" fill="${c}"/>`,
  shard: (c) =>
    `<path d="M8 32L28 6l5 5L12 34z" fill="${c}"/><path d="M14 26l10-12" stroke-width="1.3"/><path d="M30 26l4 2M32 21l4-1" stroke="${'#88b4d8'}"/>`,
  bolt: (c) =>
    `<circle cx="24" cy="16" r="9.5" fill="${c}"/><path d="M24 11c3 1 4 4 3 6s-4 3-6 1 0-5 3-3" stroke-width="1.5"/><path d="M5 35l9-9M9 27l5-2M13 35l3-6" stroke="${RED}"/>`,
  lance: (c) =>
    `<path d="M5 35L33 7" stroke-width="5" stroke="${c}"/><path d="M5 35L33 7"/><path d="M27 6l7 0 0 7z" fill="${c}"/>`,
  chain: (c) => `<path d="M6 8l9 9-4 2 10 9-3 2 12 6-8-11 3-1-9-9 3-2z" fill="${c}"/>`,
  heart: (c) =>
    `<path d="M20 34C8 25 6 18 9 13c3-5 9-4 11 0 2-4 8-5 11 0 3 5 1 12-11 21z" fill="${c}"/><path d="M20 15v10M15 20h10" stroke="${PAPER}" stroke-width="3.2"/>`,
  snow: (c) =>
    `<circle cx="20" cy="20" r="14" fill="${c}"/><path d="M20 8v24M9.6 14l20.8 12M9.6 26l20.8-12" stroke="${PAPER}" stroke-width="2.4"/><path d="M20 8v24M9.6 14l20.8 12M9.6 26l20.8-12" stroke-width="1"/>`,
  step: (c) =>
    `<path d="M8 10l11 10L8 30M20 10l11 10-11 10" stroke="${c === '#e2bc82' ? '#546c9c' : c}" stroke-width="4.2"/><path d="M4 16h6M3 24h6" stroke-width="1.5"/>`,
  cloud: (c) =>
    `<path d="M10 26a6 6 0 0 1 1-12 9 9 0 0 1 17 2 5 5 0 0 1 2 10z" fill="${c}"/><path d="M13 31l-2 4M20 31l-2 4M27 31l-2 4" stroke="#88b4d8"/>`,
  arrow: (c) =>
    `<path d="M6 34L30 10" stroke-width="2.2"/><path d="M24 8l9-1-1 9z" fill="${c}"/><path d="M6 34l1-6M6 34l6-1M10 30l1-6M10 30l6-1" stroke="${RED}"/>`,
  daggers: (c) =>
    `<path d="M9 31L24 12l3 3L12 34z" fill="${c}"/><path d="M31 31L16 12l-3 3 15 19z" fill="${c}"/><path d="M7 33l3-3M33 33l-3-3" stroke-width="3"/>`,
  fan: (c) =>
    `<path d="M20 34L8 8M20 34L20 6M20 34L32 8" stroke-width="1.8"/><path d="M6 6l4 1-1 4zM18 4h4l-2 4zM34 6l-4 1 1 4z" fill="${c}"/>`,
  smoke: (c) =>
    `<path d="M8 28a6 6 0 0 1 3-11 8 8 0 0 1 15-2 6 6 0 0 1 6 9 5 5 0 0 1-4 6H12a5 5 0 0 1-4-2z" fill="${c}"/><path d="M14 22c2-2 5-2 7 0" stroke-width="1.4"/>`,
  trap: (c) =>
    `<path d="M6 26h28" stroke-width="2.4"/><path d="M9 26l3-12 3 12M17 26l3-14 3 14M25 26l3-12 3 12" fill="${c}"/>`,
  rain: (c) =>
    `<path d="M8 6l-3 9M16 4l-3 9M24 6l-3 9M32 4l-3 9M12 20l-3 9M20 18l-3 9M28 20l-3 9" stroke="${c === '#e2bc82' ? PEN : c}" stroke-width="2.2"/><path d="M4 34h32" stroke-width="2"/>`,
  eye: (c) =>
    `<path d="M4 20c5-8 11-11 16-11s11 3 16 11c-5 8-11 11-16 11S9 28 4 20z" fill="${PAPER}"/><circle cx="20" cy="20" r="6" fill="${c}"/><circle cx="20" cy="20" r="2" fill="${PEN}"/>`,
  // A speech bubble with its tail at the lower left and three lines of talk: the Talk button (issue 122), made to read
  // as talk and not as the bag beside it.
  speech: (c) =>
    `<path d="M7 9a4 4 0 0 1 4-4h18a4 4 0 0 1 4 4v14a4 4 0 0 1-4 4H19l-9 8v-8h-1a4 4 0 0 1-2-4z" fill="${c}"/><path d="M12 13h16M12 19h11" stroke-width="2.2"/>`,
  fist: (c) =>
    `<path d="M10 14h18l4 6v8l-6 6H14l-4-6z" fill="${c}"/><path d="M15 14v8M21 14v8M27 15v7" stroke-width="1.4"/>`,
  drop: (c) =>
    `<path d="M20 5c6 9 11 15 11 21a11 11 0 0 1-22 0c0-6 5-12 11-21z" fill="${c === '#e2bc82' ? '#d8584a' : c}"/><path d="M15 26a5 5 0 0 0 4 5" stroke="${PAPER}" stroke-width="2.4"/>`,
  boot: (c) => `<path d="M12 6h10v16l10 5v6H8V24l4-2z" fill="${c}"/><path d="M8 29h24" stroke-width="1.4"/>`,
  skull: (c) =>
    `<path d="M8 18a12 12 0 0 1 24 0v6l-4 2v6H12v-6l-4-2z" fill="${c}"/><circle cx="15" cy="19" r="3" fill="${PEN}"/><circle cx="25" cy="19" r="3" fill="${PEN}"/>`,
  burst: (c) => `<path d="M20 3l4 10 11-4-7 9 9 6-11 1 1 11-7-8-7 8 1-11-11-1 9-6-7-9 11 4z" fill="${c}"/>`,
  orb: (c) =>
    `<circle cx="20" cy="20" r="13" fill="${c}"/><path d="M14 16a7 7 0 0 1 7-5" stroke="${PAPER}" stroke-width="3"/>`,
  hourglass: (c) =>
    `<path d="M10 5h20M10 35h20M12 5c0 9 8 10 8 15s-8 6-8 15M28 5c0 9-8 10-8 15s8 6 8 15"/><path d="M13 33c2-5 5-7 7-8 2 1 5 3 7 8z" fill="${c}"/>`,
  star: (c) => `<path d="M20 4l5 10 11 2-8 8 2 11-10-5-10 5 2-11-8-8 11-2z" fill="${c}"/>`,
  sword: (c) => `<path d="M24 6l10 0 0 10L14 26l-4-4z" fill="${c}"/><path d="M8 20l12 12M6 34l7-7" stroke-width="3"/>`,
  helm: (c) => `<path d="M8 26a12 12 0 0 1 24 0v6H8z" fill="${c}"/><path d="M20 14v18M8 26h24" stroke-width="1.4"/>`,
  chest: (c) => `<path d="M12 7l8 3 8-3 6 6-4 5v15H10V18l-4-5z" fill="${c}"/><path d="M20 10v23" stroke-width="1.4"/>`,
  gloves: (c) =>
    `<path d="M12 34V16l2-6 3 1 1-4 3 1 1 4 3-1 2 6v18z" fill="${c}"/><path d="M12 28h16" stroke-width="1.4"/>`,
  legs: (c) => `<path d="M11 6h18l-1 28h-6l-2-16-2 16h-6z" fill="${c}"/><path d="M11 10h18" stroke-width="1.4"/>`,
  boots: (c) => `<path d="M12 6h10v16l10 5v6H8V24l4-2z" fill="${c}"/><path d="M8 29h24" stroke-width="1.4"/>`,
  amulet: (c) =>
    `<path d="M10 6c0 10 4 14 10 14s10-4 10-14" stroke-width="1.6"/><path d="M20 18l7 8-7 10-7-10z" fill="${c}"/>`,
  ring: (c) =>
    `<circle cx="20" cy="24" r="10" stroke-width="3.4" stroke="${c}"/><circle cx="20" cy="24" r="10"/><path d="M20 6l5 6-5 5-5-5z" fill="${c}"/>`,
  flask: (c) =>
    `<path d="M12.5 24h15l3.5 6a3 3 0 0 1-3 5H12a3 3 0 0 1-3-5z" fill="${c}" stroke="none"/><path d="M16 8v7L9 27a5 5 0 0 0 4 8h14a5 5 0 0 0 4-8l-7-12V8"/><rect x="15" y="4" width="10" height="4" rx="1.5" fill="#b08054"/>`,
  pouch: (c) =>
    `<path d="M12 14c-6 6-8 20 8 20s14-14 8-20z" fill="${c}"/><path d="M13 14c2-3 1-6-1-8h16c-2 2-3 5-1 8z" fill="${PAPER}"/><path d="M12 14h16" stroke="${RED}" stroke-width="2.4"/>`,
  // brushwild-online: the mount mark by a rider's name (issue 211): a folded paper horse's head.
  mount: (c) =>
    `<path d="M9 35l3-13c1-8 6-14 13-16l2-3 2 5c4 3 6 8 5 13l-5 1-4-4-3 5 1 12z" fill="${c}"/><path d="M19 9c-2 4-4 7-5 12M25 16l3 1" stroke-width="1.4"/><circle cx="26" cy="12" r="1.4" fill="${PEN}"/>`,
  gem: (c) =>
    `<path d="M20 4l12 10-12 22L8 14z" fill="${c}"/><path d="M8 14h24M20 36V14M20 4l-5 10M20 4l5 10" stroke-width="1.4"/>`,
};

export function glyph(name: string, color: string, cls = ''): string {
  const draw = GLYPHS[name] ?? GLYPHS['star'];
  return iconFrame(draw ? draw(color) : '', cls);
}

export const MENU_ICONS: Record<string, string> = {
  character: iconFrame(
    `<circle cx="20" cy="13" r="7" fill="${PAPER}"/><path d="M7 35c0-9 6-13 13-13s13 4 13 13z" fill="#d64634"/>`,
  ),
  inventory: iconFrame(
    `<path d="M9 16h22l2 17a3 3 0 0 1-3 3H10a3 3 0 0 1-3-3z" fill="#e2bc82"/><path d="M14 16v-3a6 6 0 0 1 12 0v3"/>`,
  ),
  skills: iconFrame(
    `<path d="M20 35V20M20 20l-9-9M20 20l9-9M20 27l-7-4M20 27l7-4" stroke-width="2.2"/><circle cx="11" cy="10" r="4" fill="#f4be3e"/><circle cx="29" cy="10" r="4" fill="#f4be3e"/><circle cx="20" cy="20" r="4" fill="#d64634"/>`,
  ),
  journal: iconFrame(
    `<path d="M9 6h20a2 2 0 0 1 2 2v26H11a2 2 0 0 1-2-2z" fill="#e2bc82"/><path d="M14 13h12M14 19h12M14 25h8" stroke-width="1.6"/>`,
  ),
  map: iconFrame(
    `<path d="M6 10l9-3 10 3 9-3v23l-9 3-10-3-9 3z" fill="#e2bc82"/><path d="M15 7v23M25 10v23" stroke-width="1.6"/><path d="M10 22c3-1 4-5 8-5s5 4 9 3" stroke="#d64634" stroke-width="1.8" stroke-dasharray="2.5 2.5"/>`,
  ),
  fullscreen: iconFrame(
    `<rect x="9" y="11" width="22" height="18" rx="2" fill="#88b4d8"/><path d="M6 14V8h7M27 8h7v6M34 26v6h-7M13 32H6v-6" stroke-width="2.6"/>`,
  ),
  menu: iconFrame(`<path d="M8 12h24M8 20h24M8 28h24" stroke-width="3"/>`),
};

export const EVADE_ICON = iconFrame(
  `<path d="M6 28c8 2 16-2 22-12" stroke-dasharray="3 3"/><path d="M24 10l8 4-4 8" stroke-width="2.6"/><circle cx="10" cy="26" r="4" fill="#88b4d8"/>`,
);

// ---- Item icons (docs/content/variety.md) ------------------------------------------------------------------------
// Pencil drawings of the same part lists the 3D meshes are built from (renderer-three `pencil/gear`), so an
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
