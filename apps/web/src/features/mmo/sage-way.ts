// Where the nearest sage stands, for the "Show the way" line away from one. The data is the story's NPC table (the
// map's pins read the same): a sage in this zone wins by distance; with none here, the sage in the nearest overworld
// zone, and the caller shows the way there as it does for a shared location.
import { content, story } from '@repo/contract';

import type { SharedLoc } from './chat-share';
import { ROLE } from './economy';
import { zoneIndexOf } from './zone-map';

/** The nearest sage's place as a shared location, or null when no sage is placed. `hero` is where the hero stands. */
export function nearestSage(zoneKey: string, hero: { x: number; z: number } | null): SharedLoc | null {
  const here = zoneIndexOf(zoneKey);
  const cell = here >= 0 ? story.ZONE_CELLS[here] : null;
  let best: SharedLoc | null = null;
  let bestScore = Infinity;
  story.NPCS.forEach((n, i) => {
    if (n.ally || content.NPC_ROLE[i] !== ROLE.sage) return;
    const a = story.AREAS[n.area];
    const at = a?.placed ? story.ZONE_CELLS[a.zone] : null;
    if (!a || !at) return;
    const x = Math.round(a.x + (n.at[0] ?? 0));
    const z = Math.round(a.z + (n.at[1] ?? 0));
    const zx = at[0] ?? 0;
    const zz = at[1] ?? 0;
    // Zones are ranked first (this one, then by cell distance), the walk inside a zone second.
    const zoneDist =
      a.zone === here ? 0 : 1 + (cell ? Math.abs(zx - (cell[0] ?? 0)) + Math.abs(zz - (cell[1] ?? 0)) : 0);
    const walk = hero && a.zone === here ? Math.hypot(x - hero.x, z - hero.z) : 0;
    const score = zoneDist * 1e6 + walk;
    if (score < bestScore) {
      bestScore = score;
      best = { zx, zz, x, z, instance: false, key: `ow:${zx}:${zz}` };
    }
  });
  return best;
}
