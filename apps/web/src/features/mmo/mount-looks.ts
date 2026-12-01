// How a mount base looks as a 3D mount (mount-archetypes.js): its figure and pencils, and how high its rider sits.
// Shared by the zone (mmo-zone.ts) and the `?bestiary&riders=n` sheet, so both draw the same mounts.
import { content } from '@repo/contract';
import { makeEntity, type PencilEntity } from '@repo/renderer-three/pencil';

/** How high a rider sits on a mount (mount-archetypes.js: each saddle is about 1.1 m up). */
export const MOUNT_LIFT = 0.62;
/** A mount's default pencils: the sheet, the saddle cloth with mane and tail (a base's `trim`), the hooves and eye. */
const MOUNT_PENCILS: readonly [number, number, number][] = [
  [0.88, 0.84, 0.74],
  [0.6, 0.25, 0.2],
  [0.18, 0.17, 0.2],
];
/** The figure of each mount form (`ITEM_BASE_ART.form`), mount-archetypes.js. */
const MOUNT_FIGURE: Readonly<Record<string, string>> = {
  steed: 'paper_steed',
  stag: 'ink_stag',
  quillbird: 'quillwing',
};

/** A new mount figure for an item base row (-1 or not a mount: the paper steed in its default pencils). */
export function makeMountEntity(row: number): PencilEntity {
  const art = row >= 0 ? content.ITEM_BASE_ART[row] : undefined;
  const m = makeEntity('mount', MOUNT_FIGURE[art?.form ?? ''] ?? 'paper_steed');
  for (let i = 0; i < 3; i++) m.colors[i] = [...(MOUNT_PENCILS[i] as [number, number, number])];
  if (art?.slot === 'mount') {
    m.colors[0] = [art.tint[0] / 255, art.tint[1] / 255, art.tint[2] / 255];
    if (art.trim) m.colors[1] = [art.trim[0] / 255, art.trim[1] / 255, art.trim[2] / 255];
  }
  m.radius = 0.5;
  m.height = 1.5;
  return m;
}
