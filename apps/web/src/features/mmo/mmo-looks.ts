// How heroes and townsfolk look in the zone view. A hero's look is packed by `pack_look` in
// rb_sim_content::items; the colours and shapes behind it come from content/looks.json.
import { content } from '@repo/contract';
import {
  CLASS_LOOKS,
  GEAR_PIECES,
  NAMED_NPC_LOOKS,
  NO_PIECE,
  NPC_LOOKS,
  tierOf,
  type PencilEntity,
  type Vec3,
} from '@repo/renderer-three/pencil';

import type { CharacterLook, WornItem } from './mmo-api';

/** `LOOK_INFO[row][0]`. */
export const LOOK_KIND = { tunic: 0, hair: 1, face: 2, hairStyle: 3, cloak: 4 } as const;

/** Every look's pencil, by look row. */
export const LOOK_RGB: readonly Vec3[] = content.LOOK_INFO.map(([, , r, g, b]): Vec3 => [r / 255, g / 255, b / 255]);

/** NPC roles in the order the zone sends them (`EntityInfo.rank`). */
const NPC_ROLES = ['alchemist', 'warden', 'smith', 'stash', 'tinker', 'sage'] as const;

/** `EntityInfo.rank` of a content NPC. A vendor a town site made has its role there, and no content row. */
export const CONTENT_NPC = 0xff;

function classKitGear(kit: number): number {
  if (kit === 0) return 1; // shield
  if (kit === 2) return 2; // two-handed staff/blade
  if (kit === 3) return 4; // daggers
  return 0;
}

/**
 * Dresses another player (or you) from the class row and an avatar's `EntityInfo`: tunic and hair are
 * the two low bytes of `look` (the high half is the worn-gear digest), the cloak is `rank`, and the
 * face and hair style are `affixMask`.
 */
export function applyHeroLook(e: PencilEntity, classRow: number, look: number, rank: number, affixMask: number): void {
  const cl = CLASS_LOOKS[content.CLASS_KEYS[classRow] ?? 'warden'] ?? CLASS_LOOKS.warden!;
  const tunic = look & 0xff;
  const hair = (look >>> 8) & 0xff;
  // 0 is no cloak, so the row is one less.
  const cloak = rank - 1;
  const cloakRgb = LOOK_RGB[cloak];
  e.extra = cl.kit;
  e.gear = classKitGear(cl.kit);
  e.face = affixMask & 0x7;
  e.hairStyle = (affixMask >>> 3) & 0x7;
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

/** A hero's look as the zone sends it (`EntityInfo` `look`, `rank`, `affixMask`): what `applyHeroLook` reads. */
export interface HeroLookWords {
  look: number;
  rank: number;
  affixMask: number;
}

const lookRow = (key: string | undefined): number => (key ? (content.LOOK_KEYS as readonly string[]).indexOf(key) : -1);

/**
 * The look words of a saved or chosen look, packed the way the server packs them (`look_word` in
 * rb_game_host zone/convert.rs, `pack_look`): an unknown or empty key is row 0, the face and hair style are their
 * shapes, and no cloak is rank 0. A house member's cloak is the server's to add.
 */
export function heroLookWords(look: CharacterLook, out: HeroLookWords): HeroLookWords {
  const shape = (key: string | undefined): number => content.LOOK_INFO[lookRow(key)]?.[1] ?? 0;
  const cloak = lookRow(look.cloak);
  out.look = (Math.max(0, lookRow(look.tunic)) & 0xff) | ((Math.max(0, lookRow(look.hair)) & 0xff) << 8);
  out.rank = cloak >= 0 ? cloak + 1 : 0;
  out.affixMask = (shape(look.face) & 0x7) | ((shape(look.hairStyle) & 0x7) << 3);
  return out;
}

/** The drawn slot of each item base slot (`GEAR_LOOK_SLOTS` in rb_sim_netcode zone/appearance.rs). */
const PIECE_OF_SLOT: Readonly<Record<string, number>> = {
  weapon: 0,
  offhand: 1,
  helm: 2,
  chest: 3,
  gloves: 4,
  legs: 5,
  boots: 6,
};

/**
 * The piece words of what a new hero of `classRow` wears (`build.rs` starter gear, `appearance.rs` `piece`): common
 * level-1 items, or legendary ones at the starting level of a class that begins high.
 */
export function starterGearWords(classRow: number, out: Uint16Array): Uint16Array {
  out.fill(NO_PIECE);
  const info = content.CLASS_INFO[classRow];
  if (!info) return out;
  const rarity = info.startLevel > 0 ? 3 : 0;
  const tier = tierOf(Math.max(1, info.startLevel));
  for (const base of info.gear) {
    const at = PIECE_OF_SLOT[content.ITEM_BASE_ART[base]?.slot ?? ''];
    if (at === undefined || at >= GEAR_PIECES) continue;
    out[at] = (base & 0x1ff) | (tier << 10) | (rarity << 13);
  }
  return out;
}

/** The drawn piece of each equip slot (`EQUIP_SLOTS` order), -1 for one not drawn (`appearance.rs` `GEAR_LOOK_SLOTS`). */
const PIECE_OF_EQUIP: readonly number[] = [2, 3, 4, 5, 6, -1, -1, -1, 0, 1, -1];

/**
 * The piece words of what a saved hero wears (`appearance.rs` `piece`), into `out`; returns the pieces' upgrade levels,
 * 4 bits each (`gear_upgrades`). An item this build's content does not have is left off.
 */
export function wornGearWords(worn: readonly WornItem[], out: Uint16Array): number {
  out.fill(NO_PIECE);
  let upgrades = 0;
  for (const it of worn) {
    const at = PIECE_OF_EQUIP[it.slot] ?? -1;
    if (at < 0 || at >= GEAR_PIECES) continue;
    let row: number;
    let unique = 0;
    if (it.unique) {
      row = (content.UNIQUE_KEYS as readonly string[]).indexOf(it.unique);
      unique = 1 << 9;
    } else row = (content.ITEM_BASE_KEYS as readonly string[]).indexOf(it.base);
    if (row < 0) continue;
    const rarity = Math.max(0, Math.min(7, it.rarity));
    out[at] = (row & 0x1ff) | unique | (tierOf(it.ilvl) << 10) | (rarity << 13);
    upgrades |= Math.min(15, Math.max(0, it.upgrade)) << (4 * at);
  }
  return upgrades >>> 0;
}

/** Dresses a tamer companion of `PET_KEYS` row `def`. */
export function applyPetLook(e: PencilEntity, def: number): void {
  const look = content.PET_LOOK[def];
  if (look) {
    e.colors[0] = [(look[2] ?? 0) / 255, (look[3] ?? 0) / 255, (look[4] ?? 0) / 255];
    e.colors[1] = [(look[5] ?? 0) / 255, (look[6] ?? 0) / 255, (look[7] ?? 0) / 255];
    e.colors[2] = [(look[8] ?? 0) / 255, (look[9] ?? 0) / 255, (look[10] ?? 0) / 255];
    e.scale = look[0] ?? 1;
  }
  e.height = 0.9;
  e.radius = 0.4;
  e.rank = 0;
}
