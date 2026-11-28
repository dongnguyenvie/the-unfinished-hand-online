// How heroes and townsfolk look in the zone view. A hero's look word is packed by `pack_look` in
// rb_sim_content::items; the colours and shapes behind it come from content/looks.json.
import { content } from '@repo/contract';
import { CLASS_LOOKS, NAMED_NPC_LOOKS, NPC_LOOKS, type PencilEntity, type Vec3 } from '@repo/renderer-three/pencil';

/** `LOOK_INFO[row][0]`. */
export const LOOK_KIND = { tunic: 0, hair: 1, face: 2, hairStyle: 3, cloak: 4 } as const;

/** Every look's pencil, by look row. */
export const LOOK_RGB: readonly Vec3[] = content.LOOK_INFO.map(([, , r, g, b]): Vec3 => [r / 255, g / 255, b / 255]);

/** NPC roles in the order the zone sends them (`EntityInfo.rank`). */
const NPC_ROLES = ['alchemist', 'warden', 'smith', 'stash', 'tinker', 'sage'] as const;

/** `EntityInfo.rank` of a content NPC. A vendor a town site made has its role there, and no content row. */
const CONTENT_NPC = 0xff;

function classKitGear(kit: number): number {
  if (kit === 0) return 1; // shield
  if (kit === 2) return 2; // two-handed staff/blade
  if (kit === 3) return 4; // daggers
  return 0;
}

/** Dresses another player (or you) from the class row and the look word. */
export function applyHeroLook(e: PencilEntity, classRow: number, look: number): void {
  const cl = CLASS_LOOKS[content.CLASS_KEYS[classRow] ?? 'warden'] ?? CLASS_LOOKS.warden!;
  const tunic = look & 0x7f;
  const hair = (look >>> 7) & 0x7f;
  // 0 is no cloak, so the row is one less.
  const cloak = ((look >>> 14) & 0x7f) - 1;
  const cloakRgb = LOOK_RGB[cloak];
  e.extra = cl.kit;
  e.gear = classKitGear(cl.kit);
  e.face = (look >>> 21) & 0xf;
  e.hairStyle = (look >>> 25) & 0xf;
  e.cloak = cloakRgb ? (content.LOOK_INFO[cloak]?.[1] ?? 0) : 0;
  e.colors[0] = LOOK_RGB[tunic] ?? cl.pencils[0];
  e.colors[1] = cloakRgb ?? cl.pencils[1];
  e.colors[2] = LOOK_RGB[hair] ?? cl.pencils[2];
  e.scale = 1;
  e.height = 1.4;
  e.radius = 0.36;
}

/** Dresses a townsperson: the named look of its content row, or else the look of its role. */
export function applyNpcLook(e: PencilEntity, npcRow: number, roleRank: number): void {
  const role = NPC_ROLES[roleRank % NPC_ROLES.length] ?? 'warden';
  const named = roleRank === CONTENT_NPC ? NAMED_NPC_LOOKS[content.NPC_LOOK[npcRow] ?? ''] : undefined;
  const nl = named ?? NPC_LOOKS[role] ?? NPC_LOOKS.warden!;
  e.extra = nl.extra;
  e.colors = nl.pencils;
  e.gear = nl.gear ?? 0;
  e.face = nl.face ?? 0;
  e.hairStyle = nl.hairStyle ?? 0;
  e.cloak = nl.cloak ?? 0;
  e.scale = nl.scale ?? 1;
  e.height = 1.4 * e.scale;
  e.radius = 0.4;
}
