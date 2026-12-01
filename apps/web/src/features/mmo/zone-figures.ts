// The figure archetypes a zone shows, for ANGLE D3D11's warm-up (client.md §12.3, issue 168): there a figure program's
// first draw holds the page for 0.5–3 s on a cold shader cache, so the loading screen and each zone's entry build only
// what that zone needs (`PencilView.wantFigures`), never every figure. While a zone is played, its neighbours' programs
// compile ahead of time (zone-preload.ts).
import { content } from '@repo/contract';

/** The zone a new hero starts in: the loading screen warms its figures. */
export const START_ZONE = 'ow:0:0';

/**
 * Every zone's figures: heroes and townsfolk, the story's objects and marks, the biomes' ambient monsters (biomes.rs:
 * every overworld zone spawns them), loot on the ground, arrows and the treasure creature.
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
] as const;

/** An overworld zone's side, metres (the sim's zone grid: zone (zx, zz) is centred at `zx`, `zz` times it). */
const ZONE_M = 1024;
const SIDES = [
  [1, 0],
  [-1, 0],
  [0, 1],
  [0, -1],
] as const;

/**
 * The `MONSTER_KEYS` rows an instance can hold: an overworld zone's own (`ZONE_MONSTERS`); a dungeon's or raid's
 * theme roster and what it summons (`DELVE_MONSTERS`; `dg:<zx>:<zz>:<site>:<theme>`); a rift's, of either theme (its
 * key does not say which); a lair's boss and its summons (`lr:<zx>:<zz>:<boss>:<nonce>`); none in a PvP arena
 * (`ar:<team>`). Null where the client cannot tell (the jail, an event instance).
 */
function instanceMonsters(zoneKey: string): readonly number[] | null {
  const own = content.ZONE_MONSTERS[zoneKey];
  if (own) return own;
  const part = zoneKey.split(':');
  switch (part[0]) {
    case 'dg':
    case 'rd':
      return content.DELVE_MONSTERS[Number(part[4])] ?? null;
    case 'rf':
    case 'wr':
      return content.DELVE_MONSTERS.flat();
    case 'lr':
      return content.LAIR_MONSTERS[Number(part[3])] ?? null;
    case 'ar':
      return [];
    default:
      return null;
  }
}

/**
 * The archetypes to warm for `zoneKey` (an instance key such as `ow:0:-1`), in order: the base set, then the zone's
 * monsters (an overworld zone's spots, nearest its centre first, and its events' world bosses; an instance's roster:
 * `instanceMonsters`), then the sketch soldiers (an aspect lets any class call them, and other players bring theirs)
 * and a Tamer's companions. Null where the client cannot tell what the zone shows: every figure.
 */
export function zoneFigures(zoneKey: string, heroClass: string): string[] | null {
  const monsters = instanceMonsters(zoneKey);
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

/**
 * The figures of the overworld zones beside `zoneKey` (the road gates lead there) that `zoneKey` itself does not show,
 * those of the zone nearest the hero at world (x, z) first. Empty outside the overworld.
 */
export function neighbourFigures(zoneKey: string, heroClass: string, x: number, z: number): string[] {
  const here = content.ZONE_MONSTERS[zoneKey] ? zoneFigures(zoneKey, heroClass) : null;
  if (!here) return [];
  const [, zx = 0, zz = 0] = zoneKey.split(':').map(Number);
  const out: string[] = [];
  SIDES.map(([dx, dz]) => ({ zx: zx + dx, zz: zz + dz }))
    .sort((a, b) => Math.hypot(a.zx * ZONE_M - x, a.zz * ZONE_M - z) - Math.hypot(b.zx * ZONE_M - x, b.zz * ZONE_M - z))
    .forEach((n) => {
      const key = `ow:${n.zx}:${n.zz}`;
      if (!content.ZONE_MONSTERS[key]) return;
      for (const id of zoneFigures(key, heroClass) ?? []) if (!here.includes(id) && !out.includes(id)) out.push(id);
    });
  return out;
}
