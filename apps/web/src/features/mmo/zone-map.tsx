// The zone map (M): the zone's square drawn in the minimap's pencil look (`ZoneChart`: terrain, biomes, water, roads,
// towns), with what content and the generator put there: towns and sites, dungeon doors and a dungeon's way out, the rift obelisk, the folk
// by what they do, the hunting areas by name and level, and on top, live, the hero's arrow, the party and the quest
// marks the tracker follows (`Quests.marks`, in its order). Drag pans, the wheel or a pinch zooms, a row of the side
// list centres its place, and a legend says what each mark means. In touch mode, or on a small map, a label that would
// overlap one drawn before it (by rank: towns, places, warfronts, hunting areas, folk, regions) is left out.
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
import type { Economy } from './economy';
import type { MapFrame } from './mmo-zone';
import { NPC_MARK, type Mark, type Quests } from './quests';
import { areaName, npcName, questTitle } from './story-text';
import { touchMode } from './touch-mode';
import { PinChoice } from './walk-ui';
import { WaystoneList } from './waystone-list';
import { AT_STONE_RANGE } from './waystones';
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
/** An ink flood (mmo.md §14.11): the wash over the whole zone, and its chests. */
const INK_FLOOD = '#3b338f';
const FLOOD_FILL = 'rgba(52, 46, 128, 0.2)';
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
/** A mouse press that moves less than this (CSS px) is a click, not a pan; a click this near a mark or the pin hits it. */
const CLICK_SLOP = 5;
/** The same for a finger (or a pen): a real tap jitters by a few pixels, and it must still drop the pin. */
const TAP_SLOP = 12;
const HIT_PX = 13;
/** Below this short side (CSS px) the map leaves out labels that overlap, as it always does in touch mode. */
const CULL_BELOW = 480;
/** Label boxes kept per drawing; past this, labels are drawn unchecked. */
const BOXES = 512;
/** Space kept clear around a label, CSS px. */
const LABEL_PAD = 2;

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
  | 'water'
  | 'inkChest';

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
  ['inkChest', 'map.lg.inkChest'],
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
function pinsOf(
  sheet: Sheet,
  c: ContentText,
  exit: { x: number; z: number } | null,
): { places: Pin[]; hunts: Pin[]; people: Pin[]; regions: Pin[] } {
  const places: Pin[] = [];
  const hunts: Pin[] = [];
  const people: Pin[] = [];
  const regions: Pin[] = [];
  const { chart, zone } = sheet;
  // A dungeon's way out (the entrance room) first: the place a lost hero looks for.
  if (exit)
    places.push({ icon: 'dungeon', x: exit.x, z: exit.z, r: 0, label: t('map.exit'), sub: t('map.exit.sub'), npc: -1 });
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
    case 'inkChest':
      // A lidded box in ink.
      g.beginPath();
      g.rect(x - h * 0.85, y - h * 0.2, h * 1.7, h * 1.0);
      g.moveTo(x - h * 0.85, y - h * 0.2);
      g.quadraticCurveTo(x, y - h * 1.35, x + h * 0.85, y - h * 0.2);
      g.fillStyle = INK_FLOOD;
      g.fill();
      g.stroke();
      g.fillStyle = MUSTARD;
      g.fillRect(x - h * 0.18, y - h * 0.15, h * 0.36, h * 0.45);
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
  /** Canvas size in css px (zoom 1 fits the square in the short side), and the device pixel ratio. */
  w: number;
  h: number;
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
  /** The press's click slop: `CLICK_SLOP` for a mouse, `TAP_SLOP` for a finger. */
  slop: number;
  /** A second finger (a pinch), or -1: where it is, the canvas's page offset, and the last finger spread. */
  pinch: number;
  p2x: number;
  p2y: number;
  left: number;
  top: number;
  spread: number;
}

export function ZoneMap({
  zoneKey,
  view,
  frame,
  quests,
  walk,
  economy,
  onTravel,
  focus,
  onShare,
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
  /** The purse, for the teleport buttons. */
  economy: Economy | null;
  /** Teleports to the attuned waystone of zone `ow:<zx>:<zz>`. */
  onTravel: (zx: number, zz: number) => void;
  /** Where the map opens instead of on the hero (a shared location's Show on map; issue 305). */
  focus?: { x: number; z: number } | null;
  /** Share location: the chat's next line goes with the hero's position (issue 305). */
  onShare?: () => void;
  content: ContentText;
  onClose: () => void;
}) {
  const sheet = useMemo(() => sheetFor(view, zoneKey, frame.x, frame.z), [view, zoneKey]);
  const exit = frame.exit;
  const pins = useMemo(() => pinsOf(sheet, content, exit), [sheet, content, exit]);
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
  // The zone's waystones, and whether the hero is at one (travel is then free): watched by the paint loop.
  const stones = useMemo(() => sheet.chart.places().filter((p) => p.waystone), [sheet]);
  const [atStone, setAtStone] = useState(false);
  const zoneName = sheet.zone >= 0 ? (content[`zone.${ids.ZONE_KEYS[sheet.zone] ?? ''}.name`] ?? '') : '';
  const marks: readonly Mark[] = quests?.marks.value ?? [];
  const [biomes, setBiomes] = useState<ChartBiome[]>(() => (sheet.chart.done ? sheet.chart.biomes() : []));
  const [painting, setPainting] = useState(!sheet.chart.done);
  /** Where the pin's choice opens, in CSS pixels inside the map, and the side and edge away from the pin (touch). */
  const [ask, setAsk] = useState<{ x: number; y: number; side: 'left' | 'right'; edge: 'top' | 'bottom' }>({
    x: 0,
    y: 0,
    side: 'left',
    edge: 'bottom',
  });
  const wrap = useRef<HTMLDivElement>(null);
  const baseRef = useRef<HTMLCanvasElement>(null);
  const marksRef = useRef<HTMLCanvasElement>(null);
  const st = useRef<ViewState | null>(null);
  if (!st.current) {
    st.current = {
      cx: focus?.x ?? frame.x,
      cz: focus?.z ?? frame.z,
      zoom: sheet.chart.size > AWAY_SIZE ? 2.5 : 1,
      w: 0,
      h: 0,
      dpr: 1,
      dirty: true,
      drag: -1,
      lastX: 0,
      lastY: 0,
      focusX: focus?.x ?? 0,
      focusZ: focus?.z ?? 0,
      focusUntil: focus ? performance.now() + FOCUS_MS : 0,
      downX: 0,
      downY: 0,
      moved: 0,
      slop: CLICK_SLOP,
      pinch: -1,
      p2x: 0,
      p2y: 0,
      left: 0,
      top: 0,
      spread: 0,
    };
  }

  const clamp = (s: ViewState): void => {
    const { x0, z0, size } = sheet.chart;
    s.zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, s.zoom));
    // Half the view in world units on each axis; a side longer than the square shows it whole, centred.
    const kk = s.w > 0 ? (Math.min(s.w, s.h) / size) * s.zoom : 0;
    const hx = kk > 0 ? s.w / (2 * kk) : size / (2 * s.zoom);
    const hz = kk > 0 ? s.h / (2 * kk) : size / (2 * s.zoom);
    s.cx = hx * 2 >= size ? x0 + size / 2 : Math.min(x0 + size - hx, Math.max(x0 + hx, s.cx));
    s.cz = hz * 2 >= size ? z0 + size / 2 : Math.min(z0 + size - hz, Math.max(z0 + hz, s.cz));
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
  /** The pin's choice opens for the point (px, py) of the map: in touch mode in the corner, or along the edge, away
   *  from it. */
  const askAt = (px: number, py: number): void => {
    const s = st.current as ViewState;
    setAsk({ x: px, y: py, side: px < s.w / 2 ? 'right' : 'left', edge: py < s.h / 2 ? 'bottom' : 'top' });
  };
  /** The side list's pin row: the map centres on the pin and its choice opens again. */
  const openPin = (): void => {
    const p = walk?.pin.peek();
    if (!walk || !p) return;
    const s = st.current as ViewState;
    centre(p.x, p.z, 1);
    const kk = (Math.min(s.w, s.h) / sheet.chart.size) * s.zoom;
    askAt((p.x - s.cx) * kk + s.w / 2, (p.z - s.cz) * kk + s.h / 2);
    walk.pinAsk.value = true;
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
      const h = Math.max(64, Math.round(box.clientHeight));
      const dpr = Math.min(devicePixelRatio || 1, 2);
      if (w === s.w && h === s.h && dpr === s.dpr) return;
      s.w = w;
      s.h = h;
      s.dpr = dpr;
      base.width = top.width = Math.round(w * dpr);
      base.height = top.height = Math.round(h * dpr);
      clamp(s);
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(box);

    const k = (): number => (Math.min(s.w, s.h) / chart.size) * s.zoom;
    const { places, hunts, people, regions } = pins;
    const peopleN = people.length;

    // Label widths, measured once (and again when the hand font arrives), so placing labels allocates nothing.
    const nameW = { places: new Float32Array(places.length), hunts: new Float32Array(hunts.length) };
    const subW = { places: new Float32Array(places.length), hunts: new Float32Array(hunts.length) };
    const peopleW = new Float32Array(people.length);
    const regionW = new Float32Array(regions.length);
    const measure = (): void => {
      const w = (font: string, text: string): number => {
        bg.font = font;
        return bg.measureText(text).width;
      };
      places.forEach((p, i) => {
        nameW.places[i] = w(p.r > 0 || p.icon === 'town' ? FONT : FONT_SMALL, p.label);
        subW.places[i] = p.r > 0 ? w(FONT_SMALL, p.sub) : 0;
      });
      hunts.forEach((p, i) => {
        nameW.hunts[i] = w(FONT, p.label);
        subW.hunts[i] = w(FONT_SMALL, p.sub);
      });
      people.forEach((p, i) => (peopleW[i] = w(FONT_SMALL, p.label)));
      regions.forEach((p, i) => (regionW[i] = w(FONT_REGION, p.label)));
      s.dirty = true;
    };
    measure();
    let live = true;
    void document.fonts?.ready.then(() => {
      if (live) measure();
    });
    // Which labels the next drawing shows (1) or leaves out (0), and the boxes taken so far (x0, y0, x1, y1).
    const showPlace = new Uint8Array(places.length);
    const showHunt = new Uint8Array(hunts.length);
    const showFolk = new Uint8Array(people.length);
    const showRegion = new Uint8Array(regions.length);
    const boxes = new Float32Array(BOXES * 4);
    let boxN = 0;
    /** Takes the box if it is on the canvas and clear of every box taken; with `cull` off, takes it anyway. */
    const take = (cull: boolean, x0: number, y0: number, x1: number, y1: number): number => {
      if (x1 < 0 || y1 < 0 || x0 > s.w || y0 > s.h) return cull ? 0 : 1;
      if (cull) {
        for (let i = 0; i < boxN; i++) {
          const o = i * 4;
          if (x0 < (boxes[o + 2] ?? 0) && (boxes[o] ?? 0) < x1 && y0 < (boxes[o + 3] ?? 0) && (boxes[o + 1] ?? 0) < y1)
            return 0;
        }
      }
      if (boxN < BOXES) {
        const o = boxN * 4;
        boxes[o] = x0 - LABEL_PAD;
        boxes[o + 1] = y0 - LABEL_PAD;
        boxes[o + 2] = x1 + LABEL_PAD;
        boxes[o + 3] = y1 + LABEL_PAD;
        boxN++;
      }
      return 1;
    };
    /** A centred label box of width `w` (and a second line `w2`) whose first line's middle is at (x, y). */
    const takeAt = (cull: boolean, x: number, y: number, w: number, h: number, w2 = 0, h2 = 0): number => {
      const half = Math.max(w, w2) / 2;
      return take(cull, x - half, y - h / 2, x + half, y + h / 2 + h2);
    };
    /** Decides which labels this view shows, by rank, before anything is drawn (the drawing order stays). */
    const placeLabels = (kk: number, ox: number, oz: number): void => {
      const cull = touchMode.peek() || Math.min(s.w, s.h) < CULL_BELOW;
      boxN = 0;
      // The places' own marks first: no label covers a town, a door or a shrine.
      if (cull) {
        for (let i = 0; i < places.length; i++) {
          const p = places[i] as Pin;
          if (p.r > 0) continue;
          const h = p.icon === 'town' ? 9 : 7;
          take(true, p.x * kk + ox - h, p.z * kk + oz - h, p.x * kk + ox + h, p.z * kk + oz + h);
        }
      }
      for (let pass = 0; pass < 2; pass++) {
        for (let i = 0; i < places.length; i++) {
          const p = places[i] as Pin;
          if (p.r > 0 || (p.icon === 'town') !== (pass === 0)) continue;
          if (p.icon === 'rift' && kk < 1.5) {
            showPlace[i] = 0;
            continue;
          }
          const x = p.x * kk + ox;
          const y = p.z * kk + oz + (p.icon === 'town' ? 17 : 14);
          showPlace[i] = takeAt(cull, x, y, nameW.places[i] ?? 0, p.icon === 'town' ? 15 : 13);
        }
      }
      for (let i = 0; i < places.length; i++) {
        const p = places[i] as Pin;
        if (p.r <= 0) continue;
        const r = Math.max(6, p.r * kk);
        const x = p.x * kk + ox;
        const y = p.z * kk + oz;
        showPlace[i] =
          p.icon === 'duel'
            ? takeAt(cull, x, y + r + 9, nameW.places[i] ?? 0, 15, subW.places[i] ?? 0, 13)
            : takeAt(cull, x, y - 7, nameW.places[i] ?? 0, 15, subW.places[i] ?? 0, 13);
      }
      for (let i = 0; i < hunts.length; i++) {
        const p = hunts[i] as Pin;
        showHunt[i] = takeAt(cull, p.x * kk + ox, p.z * kk + oz - 7, nameW.hunts[i] ?? 0, 15, subW.hunts[i] ?? 0, 13);
      }
      const folkLabels = kk >= 2.4;
      for (let i = 0; i < people.length; i++) {
        const p = people[i] as Pin;
        showFolk[i] =
          folkLabels && p.icon !== 'folk' ? takeAt(cull, p.x * kk + ox, p.z * kk + oz + 12, peopleW[i] ?? 0, 13) : 0;
      }
      for (let i = 0; i < regions.length; i++) {
        const p = regions[i] as Pin;
        showRegion[i] = kk > 0.9 ? takeAt(cull, p.x * kk + ox, p.z * kk + oz, regionW[i] ?? 0, 16) : 0;
      }
    };

    const drawBase = (): void => {
      const w = s.w;
      const kk = k();
      const ox = w / 2 - s.cx * kk;
      const oz = s.h / 2 - s.cz * kk;
      placeLabels(kk, ox, oz);
      bg.setTransform(s.dpr, 0, 0, s.dpr, 0, 0);
      bg.fillStyle = PAPER;
      bg.fillRect(0, 0, w, s.h);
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
          if (showRegion[i]) label(bg, r.label, r.x * kk + ox, r.z * kk + oz, INK_SEPIA);
        }
      }
      // Hunting areas and warfronts: a dashed ring, a name and a level band.
      rings(hunts, showHunt, kk, ox, oz);
      rings(places, showPlace, kk, ox, oz);
      // Folk, then places over them.
      for (let i = 0; i < people.length; i++) {
        const p = people[i] as Pin;
        const x = p.x * kk + ox;
        const y = p.z * kk + oz;
        drawIcon(bg, p.icon, x, y, kk >= 2 ? 12 : 8);
        if (showFolk[i]) {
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
        if (!showPlace[i]) continue;
        bg.font = p.icon === 'town' ? FONT : FONT_SMALL;
        bg.textAlign = 'center';
        bg.textBaseline = 'middle';
        label(bg, p.label, x, y + (p.icon === 'town' ? 17 : 14));
      }
    };

    const rings = (list: readonly Pin[], show: Uint8Array, kk: number, ox: number, oz: number): void => {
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
          if (!show[i]) continue;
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
        if (!show[i]) continue;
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
      const oz = s.h / 2 - s.cz * kk;
      mg.setTransform(s.dpr, 0, 0, s.dpr, 0, 0);
      mg.clearRect(0, 0, w, s.h);
      // The flooded zone, washed in ink under every mark.
      if (frame.flooded) {
        mg.fillStyle = FLOOD_FILL;
        mg.fillRect(chart.x0 * kk + ox, chart.z0 * kk + oz, chart.size * kk, chart.size * kk);
        mg.setLineDash(DASH);
        mg.strokeStyle = INK_FLOOD;
        mg.lineWidth = 3;
        mg.strokeRect(chart.x0 * kk + ox + 2, chart.z0 * kk + oz + 2, chart.size * kk - 4, chart.size * kk - 4);
        mg.setLineDash(SOLID);
        for (let i = 0; i < frame.chests.length; i++) {
          const c = frame.chests[i] as { x: number; z: number };
          drawIcon(mg, 'inkChest', c.x * kk + ox, c.z * kk + oz, 15);
        }
      }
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
    let stoneNear: boolean | null = null;
    const watchStones = (): void => {
      let near = false;
      for (let i = 0; i < stones.length; i++) {
        const p = stones[i] as (typeof stones)[number];
        const dx = p.x - frame.x;
        const dz = p.z - frame.z;
        if (dx * dx + dz * dz < AT_STONE_RANGE * AT_STONE_RANGE) near = true;
      }
      if (near !== stoneNear) {
        stoneNear = near;
        setAtStone(near);
      }
    };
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
      watchStones();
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
      if (s.drag >= 0) {
        // A second finger: a pinch, until one of the two lifts. It is never a click.
        if (s.pinch >= 0 || e.pointerId === s.drag) return;
        s.pinch = e.pointerId;
        s.p2x = e.clientX;
        s.p2y = e.clientY;
        s.spread = Math.max(1, Math.hypot(s.p2x - s.lastX, s.p2y - s.lastY));
        s.moved = Infinity;
        top.setPointerCapture(e.pointerId);
        return;
      }
      const rect = top.getBoundingClientRect();
      s.left = rect.left;
      s.top = rect.top;
      s.drag = e.pointerId;
      s.lastX = e.clientX;
      s.lastY = e.clientY;
      s.downX = e.clientX;
      s.downY = e.clientY;
      s.moved = 0;
      s.slop = e.pointerType === 'mouse' ? CLICK_SLOP : TAP_SLOP;
      top.setPointerCapture(e.pointerId);
      top.classList.add('drag');
    };
    /** One finger of the pinch moved to (x, y): zoom by the change of spread about the old midpoint, which follows
     *  the new one (so the pinch pans too). */
    const pinchTo = (first: boolean, x: number, y: number): void => {
      const mx = (s.lastX + s.p2x) / 2 - s.left - s.w / 2;
      const my = (s.lastY + s.p2y) / 2 - s.top - s.h / 2;
      const before = k();
      const wx = s.cx + mx / before;
      const wz = s.cz + my / before;
      if (first) {
        s.lastX = x;
        s.lastY = y;
      } else {
        s.p2x = x;
        s.p2y = y;
      }
      const spread = Math.max(1, Math.hypot(s.p2x - s.lastX, s.p2y - s.lastY));
      s.zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, (s.zoom * spread) / s.spread));
      s.spread = spread;
      const after = k();
      s.cx = wx - ((s.lastX + s.p2x) / 2 - s.left - s.w / 2) / after;
      s.cz = wz - ((s.lastY + s.p2y) / 2 - s.top - s.h / 2) / after;
      clamp(s);
    };
    const move = (e: PointerEvent): void => {
      if (s.pinch === e.pointerId) {
        pinchTo(false, e.clientX, e.clientY);
        return;
      }
      if (s.drag !== e.pointerId) return;
      if (s.pinch >= 0) {
        pinchTo(true, e.clientX, e.clientY);
        return;
      }
      const kk = k();
      s.moved = Math.max(s.moved, Math.hypot(e.clientX - s.downX, e.clientY - s.downY));
      if (s.moved < s.slop) return;
      s.cx -= (e.clientX - s.lastX) / kk;
      s.cz -= (e.clientY - s.lastY) / kk;
      s.lastX = e.clientX;
      s.lastY = e.clientY;
      clamp(s);
    };
    const up = (e: PointerEvent): void => {
      if (s.pinch === e.pointerId) {
        s.pinch = -1;
        return;
      }
      if (s.drag !== e.pointerId) return;
      if (s.pinch >= 0) {
        // The first finger lifted: the second one drags on.
        s.drag = s.pinch;
        s.lastX = s.p2x;
        s.lastY = s.p2y;
        s.pinch = -1;
        return;
      }
      s.drag = -1;
      top.classList.remove('drag');
      if (e.type === 'pointerup' && s.moved < s.slop) click(e);
    };
    /** A click that did not pan: a quest mark walks there, the pin opens its choice again, the ground takes the pin. */
    const click = (e: PointerEvent): void => {
      if (!walk) return;
      const rect = top.getBoundingClientRect();
      const px = e.clientX - rect.left;
      const py = e.clientY - rect.top;
      const kk = k();
      const ox = s.w / 2 - s.cx * kk;
      const oz = s.h / 2 - s.cz * kk;
      const near = (x: number, z: number, lift: number): boolean =>
        Math.hypot(x * kk + ox - px, z * kk + oz - lift - py) <= HIT_PX;
      const pin = walk.pin.peek();
      if (pin && near(pin.x, pin.z, 10)) {
        askAt(pin.x * kk + ox, pin.z * kk + oz);
        walk.pinAsk.value = true;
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
      const wz = s.cz + (py - s.h / 2) / kk;
      if (wx < chart.x0 || wz < chart.z0 || wx > chart.x0 + chart.size || wz > chart.z0 + chart.size) return;
      askAt(px, py);
      walk.dropPin(wx, wz);
    };
    const wheel = (e: WheelEvent): void => {
      e.preventDefault();
      e.stopPropagation();
      const rect = top.getBoundingClientRect();
      const mx = e.clientX - rect.left - s.w / 2;
      const my = e.clientY - rect.top - s.h / 2;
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
    // end-to-end flow can click a quest mark or the ground like a player does; and the boxes of the labels drawn.
    if (import.meta.env.VITE_DEBUG_TOOLS === '1') {
      const dbg = top as unknown as {
        toPx?: (x: number, z: number) => { x: number; y: number };
        labelBoxes?: () => number[][];
      };
      dbg.toPx = (x, z) => {
        const kk = k();
        return { x: x * kk + s.w / 2 - s.cx * kk, y: z * kk + s.h / 2 - s.cz * kk };
      };
      // Without the pad each box keeps around it; in cull mode the places' own marks come first.
      dbg.labelBoxes = () => {
        const out: number[][] = [];
        for (let i = 0; i < boxN; i++) {
          const o = i * 4;
          const b = Array.from(boxes.subarray(o, o + 4));
          out.push([
            (b[0] ?? 0) + LABEL_PAD,
            (b[1] ?? 0) + LABEL_PAD,
            (b[2] ?? 0) - LABEL_PAD,
            (b[3] ?? 0) - LABEL_PAD,
          ]);
        }
        return out;
      };
    }
    top.addEventListener('pointerdown', down);
    top.addEventListener('pointermove', move);
    top.addEventListener('pointerup', up);
    top.addEventListener('pointercancel', up);
    top.addEventListener('wheel', wheel, { passive: false });
    return () => {
      live = false;
      cancelAnimationFrame(raf);
      ro.disconnect();
      top.removeEventListener('pointerdown', down);
      top.removeEventListener('pointermove', move);
      top.removeEventListener('pointerup', up);
      top.removeEventListener('pointercancel', up);
      top.removeEventListener('wheel', wheel);
      if (walk) walk.pinAsk.value = false;
    };
  }, [sheet, pins, stones, quests, frame, walk]);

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
        {onShare && (
          <button type="button" class="btn small map-share" data-testid="map-share" onClick={onShare}>
            <span aria-hidden="true">📍</span> {t('social.share.button')}
          </button>
        )}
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
            {walk && (
              <PinChoice
                walk={walk}
                x={ask.x}
                y={ask.y}
                side={touchMode.value ? ask.side : undefined}
                edge={ask.edge}
                onDone={onClose}
              />
            )}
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
          <p class="mmo-hint map-hint">{touchMode.value ? t('map.hintTouch') : t('map.hint')}</p>
        </div>
        <aside class="map-side">
          {walk?.pin.value && !walk.pinAsk.value && (
            <>
              <h3>{t('walk.pin.title')}</h3>
              <button type="button" class="map-row map-pin-row" data-act="pin-open" onClick={openPin}>
                <span class="map-pin-mark" aria-hidden="true" />
                <span>{t('walk.pin.open')}</span>
              </button>
            </>
          )}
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
          {quests && (
            <WaystoneList
              zoneKey={zoneKey}
              atStone={atStone}
              quests={quests}
              gold={economy?.gold.value ?? 0}
              content={content}
              onTravel={(zx, zz) => {
                onTravel(zx, zz);
                onClose();
              }}
            />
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
