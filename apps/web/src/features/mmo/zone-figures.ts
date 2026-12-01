// The figure archetypes a zone shows, for ANGLE D3D11's warm-up (client.md §12.3, issue 168): there a figure program's
// first draw holds the page for 0.5–3 s on a cold shader cache, so the loading screen and each zone's entry build only
// what that zone needs (`PencilView.wantFigures`), never every figure.
import { content } from '@repo/contract';

/** The zone a new hero starts in: the loading screen warms its figures. */
export const START_ZONE = 'ow:0:0';

/**
 * Every zone's figures: heroes and townsfolk, the story's objects and marks, the biomes' ambient monsters (biomes.rs:
 * every overworld zone spawns them), loot on the ground, arrows, the treasure creature and the mount.
 */
const BASE = [
  'humanoid',
  'sproutling',
  'puffcap',
  'bristlehog',
  'wisp',
  'cragling',
  'shellsnap',
  'story_object',
  'story_mark',
  'drop',
  'arrow',
  // The treasure creature can join a pack at any training spot (`spot_rules.json` `treasure`).
  'blot_thief',
  // Any hero can ride in any zone (mmo.md §13.3, mount-archetypes.js).
  'paper_steed',
] as const;

/**
 * The archetypes to warm for `zoneKey` (an instance key such as `ow:0:-1`), in order: the base set, then the monsters
 * of its spots, nearest the zone's centre first, and its events' world bosses (`ZONE_MONSTERS`), then the sketch
 * soldiers (an aspect lets any class call them, and other players bring theirs) and a Tamer's companions. Null for a zone without that data (a dungeon, rift or lair): every figure.
 */
export function zoneFigures(zoneKey: string, heroClass: string): string[] | null {
  const monsters = content.ZONE_MONSTERS[zoneKey];
  if (!monsters) return null;
  const out: string[] = [...BASE];
  for (const m of monsters) {
    const arch = content.MONSTER_LOOK[m]?.[0];
    if (arch && !out.includes(arch)) out.push(arch);
  }
  content.PET_KEYS.forEach((k, i) => {
    if ((content.PET_SKETCH[i] || heroClass === 'tamer') && !out.includes(k)) out.push(k);
  });
  return out;
}
