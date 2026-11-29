// The duel grounds of a zone (content areas of kind `duel`, mmo.md §15.2), drawn in the pencil look: a dashed chalk
// circle on its edge, a ring of posts just outside it and a small sign on the side that faces town. Built once when
// the zone is entered and drawn as `PencilScene.props`; the minimap gets a paper blip at each centre.
import { content, story } from '@repo/contract';
import { makeEntity, STORY_MARK, STORY_OBJECT, type PencilEntity, type Vec3 } from '@repo/renderer-three/pencil';
import areas from '../../../../../content/areas.json';
import { zoneIndexOf } from './zone-map';

interface AreaRow {
  id: string;
  kind: string;
}

const POSTS = 8;
const DASHES = 16;
/** Facing the default camera, as the story's props do. */
const YAW = -Math.PI / 4;
const WOOD: Vec3 = [0.55, 0.38, 0.22];
/** The side of a zone cell, world units (zone-map.tsx). */
const ZONE_SIZE = 1024;

/** The duel grounds placed in this room's zone (an open-world cell; an instance has none). */
function groundsOf(zoneKey: string): { x: number; z: number; r: number }[] {
  const zone = zoneIndexOf(zoneKey);
  if (zone < 0 || !/^ow:/.test(zoneKey)) return [];
  const keys = content.AREA_KEYS as readonly string[];
  const out: { x: number; z: number; r: number }[] = [];
  for (const row of areas as unknown as AreaRow[]) {
    if (row.kind !== 'duel') continue;
    const a = story.AREAS[keys.indexOf(row.id)];
    if (a?.placed && a.zone === zone) out.push({ x: a.x, z: a.z, r: a.r });
  }
  return out;
}

export class DuelGrounds {
  /** What `PencilScene.props` draws, with the story's own props. */
  readonly list: readonly PencilEntity[];
  /** The centres, for `PencilScene.grounds`. */
  readonly centres: readonly { x: number; z: number }[];

  constructor(zoneKey: string, ground: (x: number, z: number) => number) {
    const grounds = groundsOf(zoneKey);
    const cell = story.ZONE_CELLS[zoneIndexOf(zoneKey)];
    const cx = (cell?.[0] ?? 0) * ZONE_SIZE;
    const cz = (cell?.[1] ?? 0) * ZONE_SIZE;
    const list: PencilEntity[] = [];
    let n = 0;
    const place = (archetype: string, extra: number, x: number, z: number, yaw: number, scale: number): void => {
      const e = makeEntity('drop', archetype);
      e.x = x;
      e.z = z;
      e.y = ground(x, z);
      e.yaw = yaw;
      e.scale = scale;
      e.extra = extra;
      e.seed = ((++n * 2654435761) >>> 0) / 4294967296;
      e.colors = [WOOD, WOOD, WOOD];
      list.push(e);
    };
    for (const g of grounds) {
      for (let i = 0; i < DASHES; i++) {
        // A dash lies along its local x: turned a quarter from the radius, it follows the circle.
        const a = ((i + 0.5) / DASHES) * Math.PI * 2;
        place(
          'story_mark',
          STORY_MARK.chalkDash,
          g.x + Math.cos(a) * g.r,
          g.z + Math.sin(a) * g.r,
          a + Math.PI / 2,
          1.4,
        );
      }
      for (let i = 0; i < POSTS; i++) {
        const a = (i / POSTS) * Math.PI * 2;
        const r = g.r + 0.4;
        place('story_object', STORY_OBJECT.duelPost, g.x + Math.cos(a) * r, g.z + Math.sin(a) * r, YAW, 1.25);
      }
      // The sign stands between two posts, on the side towards the zone's centre (where its town is).
      const a = Math.atan2(cz - g.z, cx - g.x) + Math.PI / POSTS;
      const r = g.r + 1.6;
      place('story_object', STORY_OBJECT.duelSign, g.x + Math.cos(a) * r, g.z + Math.sin(a) * r, YAW, 1.2);
    }
    this.list = list;
    this.centres = grounds.map((g) => ({ x: g.x, z: g.z }));
  }
}
