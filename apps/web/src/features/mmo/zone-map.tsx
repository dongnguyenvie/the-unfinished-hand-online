// The zone map (M): the zone's square drawn in the minimap's pencil look (`ZoneChart`: terrain, biomes, water, roads,
// towns), with what content and the generator put there: towns and sites, dungeon doors and the rift obelisk, the folk
// by what they do, the hunting areas by name and level, and on top, live, the hero's arrow, the party and the quest
// marks the tracker follows (`Quests.marks`, in its order). Drag pans, the wheel zooms, a row of the side list centres
// its place, and a legend says what each mark means.
//
// Drawing: the chart is painted once per zone and cached (`sheets`), across openings. The base canvas (chart, places,
// labels) is redrawn when the view pans or zooms or the chart paints more rows; the marker canvas is redrawn every frame
// from `MapFrame` and `Quests.minimap`/`npcMarks`, which allocates nothing (strings are built when the map opens).
import { content as ids, story } from '@repo/contract';
import { FramePacer } from '@repo/engine';
import { ZoneChart, type ChartBiome, type PencilView } from '@repo/renderer-three/pencil';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';

import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { placeName } from '../world/names';
import type { AutoWalk } from './auto-walk';
import type { MapFrame } from './mmo-zone';
import { NPC_MARK, type Mark, type Quests } from './quests';
import { areaName, npcName, questTitle } from './story-text';
import { PinChoice } from './walk-ui';
import areas from '../../../../../content/areas.json';
import spots from '../../../../../content/spots.json';

const ZONE_SIZE = 1024;
/** An instance (a dungeon, a rift) has no zone cell: the map shows this square around where the hero stood. */
const AWAY_SIZE = 256;
/** Zone charts kept painted. */
const KEEP = 3;
const ZOOM_MIN = 1;
const ZOOM_MAX = 6;
/** Milliseconds of painting per frame while the chart fills in. */
const PAINT_MS = 6;
/** The marks redraw at the quiet frame rate (frame-rate.ts) while the map is not dragged: the world behind is at 30. */
const MARKS_FPS = 30;
/** A focused place rings for this long. */
const FOCUS_MS = 1600;

/** `vendor/gfx/glsl/pencil.js`, as the minimap uses them (`passes/minimap.js` `blipColor`). */
const INK_DARK = '#2e2426';
const INK_SEPIA = '#623c1e';
const PAPER = '#e8e2d4';
const MUSTARD = '#e2b034';
const SLATE = '#546c9c';
const TEAL = '#469696';
const VERMILION = '#d64634';
/** The wash over a quest's area (`Quests.minimap` with a radius). */
const QUEST_FILL = 'rgba(214, 70, 52, 0.16)';
const DUSK = '#424c9c';
const SKY = '#88b4d8';
const PATH = '#e2bc82';
const HAND = "'Patrick Hand', 'Comic Sans MS', 'Segoe Print', cursive";
const FONT = `13px ${HAND}`;
const FONT_SMALL = `11px ${HAND}`;
const FONT_REGION = `italic 14px ${HAND}`;
const FONT_PIN = `bold 11px ${HAND}`;
const FONT_MARK = `bold 18px ${HAND}`;
const HUNT_FILL = 'rgba(226,176,52,0.22)';
const WAR_FILL = 'rgba(214,70,52,0.12)';
const DUEL_FILL = 'rgba(70,150,150,0.16)';
const DASH = [5, 4];
const DOTS = [2, 3];
const SOLID: number[] = [];
/** The auto-walk route on the map: a pencil dash. */
const ROUTE_DASH = [7, 5];
/** A press that moves less than this (CSS px) is a click, not a pan; a click this near a mark or the pin hits it. */
const CLICK_SLOP = 5;
const HIT_PX = 13;

/** The map pin: a vermilion teardrop standing on its point at (x, y). */
function drawPin(g: CanvasRenderingContext2D, x: number, y: number): void {
  g.beginPath();
  g.moveTo(x, y);
  g.bezierCurveTo(x - 4, y - 7, x - 8, y - 11, x - 8, y - 16);
  g.arc(x, y - 16, 8, Math.PI, 0);
  g.bezierCurveTo(x + 8, y - 11, x + 4, y - 7, x, y);
  g.closePath();
  g.fillStyle = VERMILION;
  g.fill();
  g.lineWidth = 1.6;
  g.strokeStyle = INK_DARK;
  g.setLineDash(SOLID);
  g.stroke();
  g.beginPath();
  g.arc(x, y - 16, 3, 0, Math.PI * 2);
  g.fillStyle = PAPER;
  g.fill();
}
/** Pin numbers, built once. */
const NUMS = Array.from({ length: 32 }, (_, i) => String(i + 1));

export type MapIcon =
  | 'you'
  | 'party'
  | 'quest'
  | 'offer'
  | 'turnin'
  | 'town'
  | 'site'
  | 'dungeon'
  | 'rift'
  | 'vendor'
  | 'service'
  | 'giver'
  | 'folk'
  | 'hunt'
  | 'war'
  | 'duel'
  | 'road'
  | 'water';

/** `NPC_ROLE` indices (content-ids) by name, and how the map draws them. */
const ROLES: readonly { key: MessageKey; icon: MapIcon }[] = [
  { key: 'map.role.smith', icon: 'vendor' },
  { key: 'map.role.alchemist', icon: 'vendor' },
  { key: 'map.role.warden', icon: 'service' },
  { key: 'map.role.stash', icon: 'service' },
  { key: 'map.role.tinker', icon: 'vendor' },
  { key: 'map.role.sage', icon: 'service' },
  { key: 'map.role.jeweller', icon: 'vendor' },
  { key: 'map.role.clerk', icon: 'vendor' },
  { key: 'map.role.guard', icon: 'folk' },
  { key: 'map.role.giver', icon: 'giver' },
  { key: 'map.role.folk', icon: 'folk' },
];

const KIND_KEYS: Readonly<Record<string, MessageKey>> = {
  town: 'map.kind.town',
  market: 'map.kind.market',
  shrine: 'map.kind.shrine',
  camp: 'map.kind.camp',
  ruin: 'map.kind.ruin',
  farm: 'map.kind.farm',
  dungeon: 'map.kind.dungeon',
  waystone: 'map.kind.waystone',
  war: 'map.kind.war',
  duel: 'map.kind.duel',
};
const KIND_ICON: Readonly<Record<string, MapIcon>> = {
  town: 'town',
  market: 'town',
  waystone: 'site',
  shrine: 'site',
  camp: 'site',
  ruin: 'site',
  farm: 'site',
  dungeon: 'dungeon',
  war: 'war',
  duel: 'duel',
};

const LEGEND: readonly (readonly [MapIcon, MessageKey])[] = [
  ['you', 'map.lg.you'],
  ['party', 'map.lg.party'],
  ['quest', 'map.lg.quest'],
  ['offer', 'map.lg.offer'],
  ['turnin', 'map.lg.turnin'],
  ['town', 'map.lg.town'],
  ['site', 'map.lg.site'],
  ['dungeon', 'map.lg.dungeon'],
  ['rift', 'map.lg.rift'],
  ['vendor', 'map.lg.vendor'],
  ['service', 'map.lg.service'],
  ['giver', 'map.lg.giver'],
  ['folk', 'map.lg.folk'],
  ['hunt', 'map.lg.hunt'],
  ['war', 'map.kind.war'],
  ['duel', 'map.lg.duel'],
  ['road', 'map.lg.road'],
  ['water', 'map.lg.water'],
];

interface AreaDef {
  id: string;
  zone: string;
  kind: string;
  shape: unknown;
}
interface SpotDef {
  id: string;
  zone: string;
  level: [number, number];
  at: [number, number];
  r: number;
}

/** Something the map marks and the side list names. */
interface Pin {
  icon: MapIcon;
  x: number;
  z: number;
  /** World radius of a ring (a hunting area, a warfront, a duel ground), 0 for a point. */
  r: number;
  label: string;
  sub: string;
  /** NPC content id, or -1. */
  npc: number;
}

interface Sheet {
  key: string;
  chart: ZoneChart;
  /** `story.ZONE_CELLS` index, or -1. */
  zone: number;
}

const sheets: Sheet[] = [];

/** The `story.ZONE_CELLS` index of a room key: `ow:<cx>:<cz>` by its cell, an instance by `ZONE_BY_INSTANCE`. */
export function zoneIndexOf(key: string): number {
  const m = /^ow:(-?\d+):(-?\d+)$/.exec(key);
  if (m) return story.ZONE_CELLS.findIndex((at) => at?.[0] === Number(m[1]) && at[1] === Number(m[2]));
  const id = ids.ZONE_BY_INSTANCE[key];
  return id ? ((ids.ZONE as Readonly<Record<string, number>>)[id] ?? -1) : -1;
}

/** The cached chart of a zone, or a new one (the oldest is dropped past `KEEP`). */
function sheetFor(view: PencilView, key: string, heroX: number, heroZ: number): Sheet {
  const at = sheets.findIndex((s) => s.key === key);
  if (at >= 0) {
    const s = sheets[at] as Sheet;
    sheets.splice(at, 1);
    sheets.push(s);
    return s;
  }
  const zone = zoneIndexOf(key);
  const cell = /^ow:/.test(key) && zone >= 0 ? story.ZONE_CELLS[zone] : null;
  const chart = cell
    ? new ZoneChart(
        view.world,
        (cell[0] ?? 0) * ZONE_SIZE - ZONE_SIZE / 2,
        (cell[1] ?? 0) * ZONE_SIZE - ZONE_SIZE / 2,
        ZONE_SIZE,
        640,
      )
    : new ZoneChart(view.world, Math.round(heroX - AWAY_SIZE / 2), Math.round(heroZ - AWAY_SIZE / 2), AWAY_SIZE, 384);
  const s: Sheet = { key, chart, zone };
  sheets.push(s);
  if (sheets.length > KEEP) sheets.shift();
  return s;
}

/** The pins of a zone: places (content areas first, then the generator's sites), hunting areas, folk, regions. */
function pinsOf(sheet: Sheet, c: ContentText): { places: Pin[]; hunts: Pin[]; people: Pin[]; regions: Pin[] } {
  const places: Pin[] = [];
  const hunts: Pin[] = [];
  const people: Pin[] = [];
  const regions: Pin[] = [];
  const { chart, zone } = sheet;
  const inside = (x: number, z: number): boolean =>
    x >= chart.x0 && z >= chart.z0 && x < chart.x0 + chart.size && z < chart.z0 + chart.size;
  const defs = new Map<string, AreaDef>();
  for (const a of areas as unknown as AreaDef[]) defs.set(a.id, a);
  ids.AREA_KEYS.forEach((key, i) => {
    const a = story.AREAS[i];
    const def = defs.get(key);
    if (!a?.placed || a.zone !== zone || !def || !inside(a.x, a.z)) return;
    const kind = def.kind;
    if (kind === 'wild' && typeof def.shape === 'object') {
      regions.push({ icon: 'site', x: a.x, z: a.z, r: a.r, label: areaName(c, i), sub: '', npc: -1 });
      return;
    }
    const icon = KIND_ICON[kind];
    const sub = KIND_KEYS[kind];
    if (!icon || !sub) return;
    const r = kind === 'war' || kind === 'duel' ? a.r : 0;
    places.push({ icon, x: a.x, z: a.z, r, label: areaName(c, i), sub: t(sub), npc: -1 });
  });
  const near = (x: number, z: number, d: number): boolean =>
    places.some((p) => (p.x - x) * (p.x - x) + (p.z - z) * (p.z - z) < d * d);
  for (const p of chart.places()) {
    const sub = KIND_KEYS[p.kind];
    const icon = KIND_ICON[p.kind];
    if (p.rift)
      places.push({ icon: 'rift', ...p.rift, r: 0, label: t('map.lg.rift'), sub: t('map.kind.rift'), npc: -1 });
    if (!sub || !icon || near(p.x, p.z, 30)) continue;
    const at = p.door ?? p;
    places.push({ icon, x: at.x, z: at.z, r: 0, label: placeName(p.name), sub: t(sub), npc: -1 });
  }
  const zoneKey = zone >= 0 ? (ids.ZONE_KEYS[zone] ?? '') : '';
  for (const s of spots as unknown as SpotDef[]) {
    if (s.zone !== zoneKey) continue;
    hunts.push({
      icon: 'hunt',
      x: s.at[0],
      z: s.at[1],
      r: s.r,
      label: c[`spot.${s.id}.name`] ?? s.id,
      sub: t('map.spot.level', { lo: s.level[0], hi: s.level[1] }),
      npc: -1,
    });
  }
  // A wild region that is also a hunting area keeps only the hunting area's name.
  for (let i = regions.length - 1; i >= 0; i--)
    if (hunts.some((h) => h.label === (regions[i] as Pin).label)) regions.splice(i, 1);
  hunts.sort((a, b) => a.sub.localeCompare(b.sub, undefined, { numeric: true }) || a.label.localeCompare(b.label));
  story.NPCS.forEach((n, i) => {
    const a = story.AREAS[n.area];
    if (n.ally || !a?.placed || a.zone !== zone) return;
    const x = a.x + (n.at[0] ?? 0);
    const z = a.z + (n.at[1] ?? 0);
    if (!inside(x, z)) return;
    const role = ROLES[ids.NPC_ROLE[i] ?? 10] ?? (ROLES[10] as (typeof ROLES)[number]);
    people.push({ icon: role.icon, x, z, r: 0, label: npcName(c, i), sub: t(role.key), npc: i });
  });
  people.sort((a, b) => a.label.localeCompare(b.label));
  return { places, hunts, people, regions };
}

// ---------------------------------------------------------------------------------------------------------------- icons

/** Draws `icon` centred at (x, y), about `s` css px across; `pin` is a quest mark's number. Allocates nothing. */
export function drawIcon(g: CanvasRenderingContext2D, icon: MapIcon, x: number, y: number, s: number, pin = ''): void {
  const h = s / 2;
  g.lineWidth = 1.4;
  g.strokeStyle = INK_DARK;
  g.setLineDash(SOLID);
  switch (icon) {
    case 'you': {
      // The minimap's arrow (`passes/minimap.js`): vermilion, an ink rim; points +x here, the caller rotates.
      g.beginPath();
      g.moveTo(x + h * 1.25, y);
      g.lineTo(x - h * 0.85, y - h * 0.85);
      g.lineTo(x - h * 0.35, y);
      g.lineTo(x - h * 0.85, y + h * 0.85);
      g.closePath();
      g.fillStyle = VERMILION;
      g.lineWidth = 2;
      g.fill();
      g.stroke();
      return;
    }
    case 'party':
      disc(g, x, y, h * 0.75, TEAL);
      g.beginPath();
      g.arc(x, y, h * 0.3, 0, Math.PI * 2);
      g.fillStyle = PAPER;
      g.fill();
      return;
    case 'quest': {
      g.beginPath();
      g.moveTo(x, y + h * 1.2);
      g.bezierCurveTo(x - h * 1.1, y - h * 0.1, x - h * 0.8, y - h * 1.3, x, y - h * 1.3);
      g.bezierCurveTo(x + h * 0.8, y - h * 1.3, x + h * 1.1, y - h * 0.1, x, y + h * 1.2);
      g.fillStyle = VERMILION;
      g.fill();
      g.stroke();
      if (pin) {
        g.fillStyle = PAPER;
        g.font = FONT_PIN;
        g.textAlign = 'center';
        g.textBaseline = 'middle';
        g.fillText(pin, x, y - h * 0.4);
      }
      return;
    }
    case 'offer':
    case 'turnin':
      g.font = FONT_MARK;
      g.textAlign = 'center';
      g.textBaseline = 'middle';
      g.lineWidth = 3;
      g.strokeText(icon === 'offer' ? '!' : '?', x, y);
      g.fillStyle = MUSTARD;
      g.fillText(icon === 'offer' ? '!' : '?', x, y);
      return;
    case 'town':
      // A paved square with a roof: the minimap's teal site, bigger.
      g.beginPath();
      g.moveTo(x - h, y - h * 0.1);
      g.lineTo(x, y - h * 1.05);
      g.lineTo(x + h, y - h * 0.1);
      g.lineTo(x + h * 0.75, y - h * 0.1);
      g.lineTo(x + h * 0.75, y + h * 0.85);
      g.lineTo(x - h * 0.75, y + h * 0.85);
      g.lineTo(x - h * 0.75, y - h * 0.1);
      g.closePath();
      g.fillStyle = TEAL;
      g.fill();
      g.stroke();
      g.fillStyle = PAPER;
      g.fillRect(x - h * 0.2, y + h * 0.25, h * 0.4, h * 0.6);
      return;
    case 'site':
      g.beginPath();
      g.moveTo(x, y - h * 0.85);
      g.lineTo(x + h * 0.85, y);
      g.lineTo(x, y + h * 0.85);
      g.lineTo(x - h * 0.85, y);
      g.closePath();
      g.fillStyle = TEAL;
      g.fill();
      g.stroke();
      return;
    case 'dungeon':
      // An arched door, vermilion like the minimap's dungeon blip.
      g.beginPath();
      g.moveTo(x - h * 0.8, y + h * 0.85);
      g.lineTo(x - h * 0.8, y - h * 0.1);
      g.arc(x, y - h * 0.1, h * 0.8, Math.PI, 0);
      g.lineTo(x + h * 0.8, y + h * 0.85);
      g.closePath();
      g.fillStyle = VERMILION;
      g.fill();
      g.stroke();
      g.beginPath();
      g.moveTo(x - h * 0.3, y + h * 0.85);
      g.lineTo(x - h * 0.3, y + h * 0.05);
      g.arc(x, y + h * 0.05, h * 0.3, Math.PI, 0);
      g.lineTo(x + h * 0.3, y + h * 0.85);
      g.fillStyle = INK_DARK;
      g.fill();
      return;
    case 'rift':
      g.beginPath();
      g.moveTo(x, y - h * 1.15);
      g.lineTo(x + h * 0.5, y);
      g.lineTo(x, y + h * 1.0);
      g.lineTo(x - h * 0.5, y);
      g.closePath();
      g.fillStyle = DUSK;
      g.fill();
      g.stroke();
      g.beginPath();
      g.moveTo(x, y - h * 0.6);
      g.lineTo(x + h * 0.15, y);
      g.lineTo(x, y + h * 0.5);
      g.strokeStyle = SKY;
      g.stroke();
      return;
    case 'vendor':
      disc(g, x, y, h * 0.75, SLATE);
      g.beginPath();
      g.arc(x, y, h * 0.32, 0, Math.PI * 2);
      g.fillStyle = MUSTARD;
      g.fill();
      return;
    case 'service':
      disc(g, x, y, h * 0.75, SLATE);
      g.fillStyle = PAPER;
      g.fillRect(x - h * 0.35, y - h * 0.1, h * 0.7, h * 0.2);
      g.fillRect(x - h * 0.1, y - h * 0.35, h * 0.2, h * 0.7);
      return;
    case 'giver':
      disc(g, x, y, h * 0.75, SLATE);
      g.beginPath();
      g.arc(x, y, h * 0.75, 0, Math.PI * 2);
      g.strokeStyle = MUSTARD;
      g.lineWidth = 2;
      g.stroke();
      return;
    case 'folk':
      disc(g, x, y, h * 0.45, SLATE);
      return;
    case 'hunt':
    case 'war':
      g.beginPath();
      g.arc(x, y, h * 0.8, 0, Math.PI * 2);
      g.setLineDash(DOTS);
      g.strokeStyle = icon === 'hunt' ? INK_SEPIA : VERMILION;
      g.lineWidth = 1.6;
      g.fillStyle = icon === 'hunt' ? 'rgba(226,176,52,0.35)' : 'rgba(214,70,52,0.2)';
      g.fill();
      g.stroke();
      g.setLineDash(SOLID);
      return;
    case 'duel':
      // Two crossed blades on a chalk disc: the duel ground.
      disc(g, x, y, h * 0.95, PAPER);
      g.strokeStyle = TEAL;
      g.lineWidth = 1.6;
      g.stroke();
      g.beginPath();
      g.moveTo(x - h * 0.55, y + h * 0.55);
      g.lineTo(x + h * 0.55, y - h * 0.55);
      g.moveTo(x + h * 0.55, y + h * 0.55);
      g.lineTo(x - h * 0.55, y - h * 0.55);
      g.moveTo(x - h * 0.6, y + h * 0.2);
      g.lineTo(x - h * 0.2, y + h * 0.6);
      g.moveTo(x + h * 0.6, y + h * 0.2);
      g.lineTo(x + h * 0.2, y + h * 0.6);
      g.strokeStyle = INK_DARK;
      g.lineWidth = 1.5;
      g.stroke();
      return;
    case 'road':
      g.beginPath();
      g.moveTo(x - h, y + h * 0.4);
      g.quadraticCurveTo(x, y - h * 0.8, x + h, y + h * 0.1);
      g.strokeStyle = PATH;
      g.lineWidth = 4;
      g.stroke();
      return;
    case 'water':
      g.fillStyle = SKY;
      g.fillRect(x - h, y - h * 0.6, s, h * 1.2);
      g.beginPath();
      g.moveTo(x - h * 0.7, y);
      g.quadraticCurveTo(x - h * 0.35, y - h * 0.3, x, y);
      g.quadraticCurveTo(x + h * 0.35, y + h * 0.3, x + h * 0.7, y);
      g.strokeStyle = SLATE;
      g.lineWidth = 1;
      g.stroke();
      return;
  }
}

function disc(g: CanvasRenderingContext2D, x: number, y: number, r: number, fill: string): void {
  g.beginPath();
  g.arc(x, y, r, 0, Math.PI * 2);
  g.fillStyle = fill;
  g.fill();
  g.stroke();
}

/** Text with a paper halo, so it reads over any ground. */
function label(g: CanvasRenderingContext2D, text: string, x: number, y: number, ink = INK_DARK): void {
  g.lineWidth = 3;
  g.strokeStyle = PAPER;
  g.lineJoin = 'round';
  g.strokeText(text, x, y);
  g.fillStyle = ink;
  g.fillText(text, x, y);
}

function LegendIcon({ icon }: { icon: MapIcon }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = ref.current;
    const g = c?.getContext('2d');
    if (!c || !g) return;
    const dpr = Math.min(devicePixelRatio || 1, 2);
    c.width = 22 * dpr;
    c.height = 22 * dpr;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    if (icon === 'you') {
      g.translate(11, 11);
      g.rotate(-Math.PI / 2);
      drawIcon(g, icon, 0, 0, 14);
    } else drawIcon(g, icon, 11, icon === 'quest' ? 12 : 11, 14, icon === 'quest' ? '1' : '');
  }, [icon]);
  return <canvas ref={ref} class="map-icon" aria-hidden="true" />;
}

// ------------------------------------------------------------------------------------------------------------------ view

interface ViewState {
  /** World point at the canvas centre, and zoom (1: the whole square fits). */
  cx: number;
  cz: number;
  zoom: number;
  /** Canvas size in css px, and the device pixel ratio. */
  w: number;
  dpr: number;
  dirty: boolean;
  drag: number;
  lastX: number;
  lastY: number;
  focusX: number;
  focusZ: number;
  focusUntil: number;
  /** Where the pointer went down and how far it went since (a click is a press that did not pan). */
  downX: number;
  downY: number;
  moved: number;
}

export function ZoneMap({
  zoneKey,
  view,
  frame,
  quests,
  walk,
  content,
  onClose,
}: {
  zoneKey: string;
  view: PencilView;
  /** The hero and the party, written by the zone loop each frame. */
  frame: MapFrame;
  quests: Quests | null;
  /** Auto-walk: a click on a quest mark walks there, one on the ground drops the pin (client spec §9.6). */
  walk: AutoWalk | null;
  content: ContentText;
  onClose: () => void;
}) {
  const sheet = useMemo(() => sheetFor(view, zoneKey, frame.x, frame.z), [view, zoneKey]);
  const pins = useMemo(() => pinsOf(sheet, content), [sheet, content]);
  // One row per name and role: a story NPC stands in several areas (one per chapter); the map still marks each.
  const peopleRows = useMemo(() => {
    const seen = new Set<string>();
    return pins.people.filter((p) => {
      const key = `${p.label}\u0000${p.sub}`;
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    });
  }, [pins]);
  const zoneName = sheet.zone >= 0 ? (content[`zone.${ids.ZONE_KEYS[sheet.zone] ?? ''}.name`] ?? '') : '';
  const marks: readonly Mark[] = quests?.marks.value ?? [];
  const [biomes, setBiomes] = useState<ChartBiome[]>(() => (sheet.chart.done ? sheet.chart.biomes() : []));
  const [painting, setPainting] = useState(!sheet.chart.done);
  /** Where the pin's choice opens, in CSS pixels inside the map. */
  const [ask, setAsk] = useState({ x: 0, y: 0 });
  const wrap = useRef<HTMLDivElement>(null);
  const baseRef = useRef<HTMLCanvasElement>(null);
  const marksRef = useRef<HTMLCanvasElement>(null);
  const st = useRef<ViewState | null>(null);
  if (!st.current) {
    st.current = {
      cx: frame.x,
      cz: frame.z,
      zoom: sheet.chart.size > AWAY_SIZE ? 2.5 : 1,
      w: 0,
      dpr: 1,
      dirty: true,
      drag: -1,
      lastX: 0,
      lastY: 0,
      focusX: 0,
      focusZ: 0,
      focusUntil: 0,
      downX: 0,
      downY: 0,
      moved: 0,
    };
  }

  const clamp = (s: ViewState): void => {
    const { x0, z0, size } = sheet.chart;
    s.zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, s.zoom));
    const half = size / (2 * s.zoom);
    s.cx = Math.min(x0 + size - half, Math.max(x0 + half, s.cx));
    s.cz = Math.min(z0 + size - half, Math.max(z0 + half, s.cz));
    s.dirty = true;
  };
  const centre = (x: number, z: number, zoom: number): void => {
    const s = st.current as ViewState;
    s.cx = x;
    s.cz = z;
    s.zoom = Math.max(s.zoom, zoom);
    s.focusX = x;
    s.focusZ = z;
    s.focusUntil = performance.now() + FOCUS_MS;
    clamp(s);
  };
  const zoomBy = (f: number): void => {
    const s = st.current as ViewState;
    s.zoom *= f;
    clamp(s);
  };

  useEffect(() => {
    const s = st.current as ViewState;
    const base = baseRef.current;
    const top = marksRef.current;
    const box = wrap.current;
    const bg = base?.getContext('2d');
    const mg = top?.getContext('2d');
    if (!base || !top || !box || !bg || !mg) return;
    const chart = sheet.chart;
    clamp(s);

    const fit = (): void => {
      const w = Math.max(64, Math.round(box.clientWidth));
      const dpr = Math.min(devicePixelRatio || 1, 2);
      if (w === s.w && dpr === s.dpr) return;
      s.w = w;
      s.dpr = dpr;
      base.width = base.height = top.width = top.height = Math.round(w * dpr);
      s.dirty = true;
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(box);

    const k = (): number => (s.w / chart.size) * s.zoom;
    const { places, hunts, people, regions } = pins;
    const peopleN = people.length;

    const drawBase = (): void => {
      const w = s.w;
      const kk = k();
      const ox = w / 2 - s.cx * kk;
      const oz = w / 2 - s.cz * kk;
      bg.setTransform(s.dpr, 0, 0, s.dpr, 0, 0);
      bg.fillStyle = PAPER;
      bg.fillRect(0, 0, w, w);
      bg.imageSmoothingEnabled = true;
      bg.drawImage(chart.canvas, chart.x0 * kk + ox, chart.z0 * kk + oz, chart.size * kk, chart.size * kk);
      // The zone's edge.
      bg.setLineDash(DASH);
      bg.strokeStyle = INK_SEPIA;
      bg.lineWidth = 1.5;
      bg.strokeRect(chart.x0 * kk + ox + 1, chart.z0 * kk + oz + 1, chart.size * kk - 2, chart.size * kk - 2);
      bg.setLineDash(SOLID);
      bg.textAlign = 'center';
      bg.textBaseline = 'middle';
      // Named regions, under everything.
      if (kk > 0.9) {
        bg.font = FONT_REGION;
        for (let i = 0; i < regions.length; i++) {
          const r = regions[i] as Pin;
          label(bg, r.label, r.x * kk + ox, r.z * kk + oz, INK_SEPIA);
        }
      }
      // Hunting areas and warfronts: a dashed ring, a name and a level band.
      rings(hunts, kk, ox, oz);
      rings(places, kk, ox, oz);
      // Folk, then places over them.
      const folkLabels = kk >= 2.4;
      for (let i = 0; i < people.length; i++) {
        const p = people[i] as Pin;
        const x = p.x * kk + ox;
        const y = p.z * kk + oz;
        drawIcon(bg, p.icon, x, y, kk >= 2 ? 12 : 8);
        if (folkLabels && p.icon !== 'folk') {
          bg.font = FONT_SMALL;
          bg.textAlign = 'center';
          bg.textBaseline = 'middle';
          label(bg, p.label, x, y + 12);
        }
      }
      for (let i = 0; i < places.length; i++) {
        const p = places[i] as Pin;
        if (p.r > 0) continue;
        const x = p.x * kk + ox;
        const y = p.z * kk + oz;
        drawIcon(bg, p.icon, x, y, p.icon === 'town' ? 18 : 14);
        if (p.icon === 'rift' && kk < 1.5) continue;
        bg.font = p.icon === 'town' ? FONT : FONT_SMALL;
        bg.textAlign = 'center';
        bg.textBaseline = 'middle';
        label(bg, p.label, x, y + (p.icon === 'town' ? 17 : 14));
      }
    };

    const rings = (list: readonly Pin[], kk: number, ox: number, oz: number): void => {
      for (let i = 0; i < list.length; i++) {
        const p = list[i] as Pin;
        if (p.r <= 0) continue;
        const x = p.x * kk + ox;
        const y = p.z * kk + oz;
        const r = Math.max(6, p.r * kk);
        bg.beginPath();
        bg.arc(x, y, r, 0, Math.PI * 2);
        if (p.icon === 'duel') {
          // A chalk ring of posts, the crossed blades inside, the name under it.
          bg.fillStyle = DUEL_FILL;
          bg.fill();
          bg.setLineDash(DASH);
          bg.strokeStyle = TEAL;
          bg.lineWidth = 2;
          bg.stroke();
          bg.setLineDash(SOLID);
          drawIcon(bg, 'duel', x, y, Math.min(16, r * 1.2));
          bg.font = FONT;
          bg.textAlign = 'center';
          bg.textBaseline = 'middle';
          label(bg, p.label, x, y + r + 9);
          bg.font = FONT_SMALL;
          label(bg, p.sub, x, y + r + 22, INK_SEPIA);
          continue;
        }
        bg.fillStyle = p.icon === 'hunt' ? HUNT_FILL : WAR_FILL;
        bg.fill();
        bg.setLineDash(DOTS);
        bg.strokeStyle = p.icon === 'hunt' ? INK_SEPIA : VERMILION;
        bg.lineWidth = 1.6;
        bg.stroke();
        bg.setLineDash(SOLID);
        bg.font = FONT;
        bg.textAlign = 'center';
        bg.textBaseline = 'middle';
        label(bg, p.label, x, y - 7);
        bg.font = FONT_SMALL;
        label(bg, p.sub, x, y + 7, INK_SEPIA);
      }
    };

    const drawMarks = (now: number): void => {
      const w = s.w;
      const kk = k();
      const ox = w / 2 - s.cx * kk;
      const oz = w / 2 - s.cz * kk;
      mg.setTransform(s.dpr, 0, 0, s.dpr, 0, 0);
      mg.clearRect(0, 0, w, w);
      if (now < s.focusUntil) {
        const f = (s.focusUntil - now) / FOCUS_MS;
        mg.beginPath();
        mg.arc(s.focusX * kk + ox, s.focusZ * kk + oz, 10 + (1 - f) * 18, 0, Math.PI * 2);
        mg.strokeStyle = VERMILION;
        mg.globalAlpha = f;
        mg.lineWidth = 2.5;
        mg.setLineDash(SOLID);
        mg.stroke();
        mg.globalAlpha = 1;
      }
      const q = quests;
      if (q) {
        for (let i = 0; i < peopleN; i++) {
          const p = people[i] as Pin;
          const m = q.npcMarks[p.npc] ?? NPC_MARK.none;
          if (m === NPC_MARK.none) continue;
          drawIcon(mg, m === NPC_MARK.offer ? 'offer' : 'turnin', p.x * kk + ox, p.z * kk + oz - 12, 12);
        }
        const list = q.minimap;
        // A kill or collect spread over an area: the area washed in red under its pin.
        for (let i = 0; i < list.length; i++) {
          const m = list[i] as { x: number; z: number; r: number };
          if (m.r <= 0) continue;
          mg.beginPath();
          mg.arc(m.x * kk + ox, m.z * kk + oz, Math.max(8, m.r * kk), 0, Math.PI * 2);
          mg.fillStyle = QUEST_FILL;
          mg.fill();
          mg.setLineDash(DASH);
          mg.strokeStyle = VERMILION;
          mg.lineWidth = 1.6;
          mg.stroke();
          mg.setLineDash(SOLID);
        }
        for (let i = list.length - 1; i >= 0; i--) {
          const m = list[i] as { x: number; z: number };
          drawIcon(mg, 'quest', m.x * kk + ox, m.z * kk + oz - 9, 16, NUMS[i] ?? '');
        }
      }
      if (walk) {
        // The route ahead, dashed from the hero; then the pin.
        const r = walk.route;
        const n = walk.routeCount;
        if (n > 0) {
          mg.beginPath();
          mg.moveTo(frame.x * kk + ox, frame.z * kk + oz);
          for (let i = walk.routeNext; i < n; i++) mg.lineTo((r[i * 2] ?? 0) * kk + ox, (r[i * 2 + 1] ?? 0) * kk + oz);
          mg.setLineDash(ROUTE_DASH);
          mg.lineDashOffset = -now * 0.02;
          mg.strokeStyle = PAPER;
          mg.lineWidth = 5;
          mg.stroke();
          mg.strokeStyle = VERMILION;
          mg.lineWidth = 2.5;
          mg.stroke();
          mg.setLineDash(SOLID);
          mg.lineDashOffset = 0;
        }
        const pin = walk.pin.peek();
        if (pin) drawPin(mg, pin.x * kk + ox, pin.z * kk + oz);
      }
      mg.font = FONT_SMALL;
      for (let i = 0; i < frame.partyN; i++) {
        const x = (frame.party[i * 2] ?? 0) * kk + ox;
        const y = (frame.party[i * 2 + 1] ?? 0) * kk + oz;
        drawIcon(mg, 'party', x, y, 12);
        mg.font = FONT_SMALL;
        mg.textAlign = 'center';
        mg.textBaseline = 'middle';
        label(mg, frame.partyNames[i] ?? '', x, y - 12, TEAL);
      }
      // The hero: the minimap's arrow, facing (-sin yaw, cos yaw) in world x, z (+z is down the map).
      mg.save();
      mg.translate(frame.x * kk + ox, frame.z * kk + oz);
      mg.rotate(Math.atan2(Math.cos(frame.yaw), -Math.sin(frame.yaw)));
      drawIcon(mg, 'you', 0, 0, 16);
      mg.restore();
    };

    let raf = 0;
    let wasDone = chart.done;
    const pacer = new FramePacer(MARKS_FPS);
    const tick = (now: number): void => {
      raf = requestAnimationFrame(tick);
      if (!chart.done) {
        const row = chart.row;
        chart.step(PAINT_MS);
        if (chart.row !== row) s.dirty = true;
      }
      if (chart.done && !wasDone) {
        wasDone = true;
        setBiomes(chart.biomes());
        setPainting(false);
      }
      if (!pacer.due(now) && s.drag < 0 && !s.dirty) return;
      if (s.dirty) {
        s.dirty = false;
        drawBase();
      }
      drawMarks(performance.now());
    };
    raf = requestAnimationFrame(tick);

    const down = (e: PointerEvent): void => {
      if (e.button !== 0) return;
      s.drag = e.pointerId;
      s.lastX = e.clientX;
      s.lastY = e.clientY;
      s.downX = e.clientX;
      s.downY = e.clientY;
      s.moved = 0;
      top.setPointerCapture(e.pointerId);
      top.classList.add('drag');
    };
    const move = (e: PointerEvent): void => {
      if (s.drag !== e.pointerId) return;
      const kk = k();
      s.moved = Math.max(s.moved, Math.hypot(e.clientX - s.downX, e.clientY - s.downY));
      if (s.moved < CLICK_SLOP) return;
      s.cx -= (e.clientX - s.lastX) / kk;
      s.cz -= (e.clientY - s.lastY) / kk;
      s.lastX = e.clientX;
      s.lastY = e.clientY;
      clamp(s);
    };
    const up = (e: PointerEvent): void => {
      if (s.drag !== e.pointerId) return;
      s.drag = -1;
      top.classList.remove('drag');
      if (e.type === 'pointerup' && s.moved < CLICK_SLOP) click(e);
    };
    /** A click that did not pan: a quest mark walks there, the pin goes, the ground takes the pin. */
    const click = (e: PointerEvent): void => {
      if (!walk) return;
      const rect = top.getBoundingClientRect();
      const px = e.clientX - rect.left;
      const py = e.clientY - rect.top;
      const kk = k();
      const ox = s.w / 2 - s.cx * kk;
      const oz = s.w / 2 - s.cz * kk;
      const near = (x: number, z: number, lift: number): boolean =>
        Math.hypot(x * kk + ox - px, z * kk + oz - lift - py) <= HIT_PX;
      const pin = walk.pin.peek();
      if (pin && near(pin.x, pin.z, 10)) {
        walk.clearPin();
        return;
      }
      const list = quests?.marks.peek() ?? [];
      for (let i = 0; i < list.length; i++) {
        const m = list[i] as Mark;
        if (near(m.x, m.z, 9) || near(m.x, m.z, 0)) {
          walk.goMark(m);
          onClose();
          return;
        }
      }
      const wx = s.cx + (px - s.w / 2) / kk;
      const wz = s.cz + (py - s.w / 2) / kk;
      if (wx < chart.x0 || wz < chart.z0 || wx > chart.x0 + chart.size || wz > chart.z0 + chart.size) return;
      setAsk({ x: px, y: py });
      walk.dropPin(wx, wz);
    };
    const wheel = (e: WheelEvent): void => {
      e.preventDefault();
      e.stopPropagation();
      const rect = top.getBoundingClientRect();
      const mx = e.clientX - rect.left - s.w / 2;
      const my = e.clientY - rect.top - s.w / 2;
      const before = k();
      const wx = s.cx + mx / before;
      const wz = s.cz + my / before;
      s.zoom *= Math.exp(-Math.max(-200, Math.min(200, e.deltaY)) * 0.0025);
      s.zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, s.zoom));
      const after = k();
      s.cx = wx - mx / after;
      s.cz = wz - my / after;
      clamp(s);
    };
    // Debug kit only (docs/debug-kit.md): where a world point sits on the canvas, in CSS px from its top left, so an
    // end-to-end flow can click a quest mark or the ground like a player does.
    if (import.meta.env.VITE_DEBUG_TOOLS === '1') {
      (top as unknown as { toPx?: (x: number, z: number) => { x: number; y: number } }).toPx = (x, z) => {
        const kk = k();
        return { x: x * kk + s.w / 2 - s.cx * kk, y: z * kk + s.w / 2 - s.cz * kk };
      };
    }
    top.addEventListener('pointerdown', down);
    top.addEventListener('pointermove', move);
    top.addEventListener('pointerup', up);
    top.addEventListener('pointercancel', up);
    top.addEventListener('wheel', wheel, { passive: false });
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      top.removeEventListener('pointerdown', down);
      top.removeEventListener('pointermove', move);
      top.removeEventListener('pointerup', up);
      top.removeEventListener('pointercancel', up);
      top.removeEventListener('wheel', wheel);
      if (walk) walk.pinAsk.value = false;
    };
  }, [sheet, pins, quests, frame, walk]);

  // Quest marks grouped by quest, in the tracker's order (`Quests.marks`: the next story step, the tracked quest, …).
  const groups: { quest: number; rows: { mark: Mark; n: number }[] }[] = [];
  marks.forEach((mark, n) => {
    const last = groups[groups.length - 1];
    if (last && last.quest === mark.quest) last.rows.push({ mark, n });
    else groups.push({ quest: mark.quest, rows: [{ mark, n }] });
  });
  const row = (p: Pin, zoom: number) => (
    <li key={`${p.label}:${p.x}:${p.z}`}>
      <button type="button" class="map-row" data-testid="map-row" onClick={() => centre(p.x, p.z, zoom)}>
        <LegendIcon icon={p.icon} />
        <span>{p.label}</span>
        <small>{p.sub}</small>
      </button>
    </li>
  );

  return (
    <section class="plate mmo-panel map-panel" role="dialog" aria-label={t('map.title')} id="zone-map">
      <header>
        <h2>
          {t('map.title')}
          {zoneName && <small class="map-zone"> · {zoneName}</small>}
        </h2>
        <button type="button" class="btn small" aria-label={t('social.close')} onClick={onClose}>
          ✕
        </button>
      </header>
      <div class="body map-body">
        <div class="map-frame">
          <div class="map-canvas" ref={wrap} data-testid="map-canvas">
            <canvas ref={baseRef} aria-hidden="true" />
            <canvas ref={marksRef} class="map-top" aria-label={t('map.hint')} />
            {painting && <p class="map-drawing">{t('map.drawing')}</p>}
            {walk && <PinChoice walk={walk} x={ask.x} y={ask.y} onDone={onClose} />}
            <div class="map-tools">
              <button
                type="button"
                class="btn small"
                title={t('map.zoomIn')}
                aria-label={t('map.zoomIn')}
                onClick={() => zoomBy(1.5)}
              >
                +
              </button>
              <button
                type="button"
                class="btn small"
                title={t('map.zoomOut')}
                aria-label={t('map.zoomOut')}
                onClick={() => zoomBy(1 / 1.5)}
              >
                −
              </button>
              <button
                type="button"
                class="btn small"
                data-testid="map-centre"
                title={t('map.centre')}
                aria-label={t('map.centre')}
                onClick={() => centre(frame.x, frame.z, 1)}
              >
                ◎
              </button>
            </div>
          </div>
          <p class="mmo-hint">{t('map.hint')}</p>
        </div>
        <aside class="map-side">
          {groups.length > 0 && (
            <>
              <h3>{t('map.quests')}</h3>
              <ol class="map-list" data-testid="map-quests">
                {groups.map((g) => (
                  <li key={g.quest} class="map-group">
                    <b>{questTitle(content, g.quest)}</b>
                    <ul>
                      {g.rows.map(({ mark, n }) => (
                        <li key={n}>
                          <button
                            type="button"
                            class="map-row"
                            data-testid="map-row"
                            onClick={() => centre(mark.x, mark.z, 3)}
                          >
                            <i class="map-pin">{n + 1}</i>
                            <span>{mark.label}</span>
                          </button>
                          {walk && (
                            <button
                              type="button"
                              class="btn small map-walk"
                              data-act="map-walk"
                              title={t('walk.tracker', { name: mark.label })}
                              onClick={() => {
                                walk.goMark(mark);
                                onClose();
                              }}
                            >
                              {t('walk.map.walk')}
                            </button>
                          )}
                        </li>
                      ))}
                    </ul>
                  </li>
                ))}
              </ol>
            </>
          )}
          <h3>{t('map.hunting')}</h3>
          {pins.hunts.length === 0 ? (
            <p class="mmo-hint">{t('map.none')}</p>
          ) : (
            <ul class="map-list" data-testid="map-hunts">
              {pins.hunts.map((p) => row(p, 2.5))}
            </ul>
          )}
          {pins.places.length > 0 && (
            <>
              <h3>{t('map.places')}</h3>
              <ul class="map-list" data-testid="map-places">
                {pins.places.map((p) => row(p, 3))}
              </ul>
            </>
          )}
          {peopleRows.length > 0 && (
            <>
              <h3>{t('map.people')}</h3>
              <ul class="map-list" data-testid="map-people">
                {peopleRows.map((p) => row(p, 5))}
              </ul>
            </>
          )}
          <details class="map-legend" open data-testid="map-legend">
            <summary>{t('map.legend')}</summary>
            <ul>
              {LEGEND.map(([icon, key]) => (
                <li key={icon}>
                  <LegendIcon icon={icon} />
                  {t(key)}
                </li>
              ))}
            </ul>
            {biomes.length > 0 && (
              <>
                <h4>{t('map.lands')}</h4>
                <ul>
                  {biomes.map((b) => (
                    <li key={b.id}>
                      <i class="map-swatch" style={{ background: b.color }} />
                      {b.name}
                    </li>
                  ))}
                </ul>
              </>
            )}
          </details>
        </aside>
      </div>
    </section>
  );
}
