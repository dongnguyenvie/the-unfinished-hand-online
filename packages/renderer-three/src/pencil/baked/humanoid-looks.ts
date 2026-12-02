// The humanoid's look table (issue 338, P2): which baked part meshes a look wears. The look variants are separate
// parts (kit, hair style, cloak, helm, gear flags), never a mesh per combination; this table is the one place that
// knows the SDF's rules for them (vendor/gfx/archetypes/humanoid.js, `eSpare` in its header), so the drawing path asks
// it and holds no variant logic of its own. The part names are those of `apps/web/src/dev/bake/humanoid-parts.ts`
// (the bake); `pnpm bake:humanoid` fails on a name the baked files lack and checks, for a list of looks, that these
// parts together are the figure the SDF makes.
//
// Not per-part, per-instance: the face, the pencil colours (`eColA/B/C` through the vertex's material) and the surface
// patterns (belt, hem, hair streaks) are the shading's, from the material id and the position.

/** What a figure wears, as the entity carries it. */
export interface HumanoidLook {
  /** The humanoid kit (`eExtra`): 0 Warden, 1 townsfolk, 2 Emberwright, 3 and 4 Strider, 5 Glossator, 6 Tamer. */
  kit: number;
  /**
   * Gear flags of the entity: Warden 1 shield, 2 two-handed blade; townsfolk 1 bare head, 2 small cap, 4 no apron;
   * robed 1 no staff; Strider 4 daggers instead of the bow.
   */
  gear?: number;
  /** Wearing gear: the gear pass draws the kit's weapons (`eSpare` 64). */
  geared?: boolean;
  /** Wearing a helm: the kit's hood or cap is put away (`eSpare` 128). */
  helm?: boolean;
  /** 0 to 7. */
  hairStyle?: number;
  /** 0 none, 1 capelet, 2 long, 3 ragged, 4 house. */
  cloak?: number;
}

/** The parts of each baked file (`humanoid-<set>.glb`). */
export const HUMANOID_SETS = ['body', 'hair', 'kits', 'cloaks'] as const;
export type HumanoidSet = (typeof HUMANOID_SETS)[number];

/** `eSpare` of a look, without the face (8 a face): the same number `pencil-view.ts` packs. */
export function humanoidSpare(look: HumanoidLook): number {
  return (
    (look.gear ?? 0) +
    (look.geared ? 64 : 0) +
    (look.helm ? 128 : 0) +
    16384 * (look.hairStyle ?? 0) +
    131072 * (look.cloak ?? 0)
  );
}

/** A robe (the Emberwright, the Glossator): a longer skirt, and a longer back for a cloak. */
export const isRobed = (kit: number): boolean => kit === 2 || kit === 5;
/** Tall boots (the Strider and the Tamer; the Glossator's are short). */
export const hasTallBoots = (kit: number): boolean => kit > 2.5 && kit !== 5;

const cache = new Map<number, readonly string[]>();

/**
 * The part names a look wears, in a fixed order: body, hair, cloak, then the kit's. The array is the cache's (built on
 * a look's first use; frozen): a frame that asks again allocates nothing.
 */
export function humanoidLookParts(look: HumanoidLook): readonly string[] {
  const kit = Math.min(Math.max(Math.round(look.kit), 0), 6);
  const gear = (look.gear ?? 0) & 7;
  const geared = !!look.geared;
  const helm = !!look.helm;
  const hair = Math.min(Math.max(look.hairStyle ?? 0, 0), 7);
  const cloak = Math.min(Math.max(look.cloak ?? 0, 0), 4);
  const key = kit | (gear << 3) | ((geared ? 1 : 0) << 6) | ((helm ? 1 : 0) << 7) | (hair << 8) | (cloak << 11);
  const hit = cache.get(key);
  if (hit) return hit;
  const out: string[] = ['head', 'chest', isRobed(kit) ? 'hipRobe' : 'hip', 'armL', 'armR', 'handL', 'handR'];
  if (hasTallBoots(kit)) out.push('legTallL', 'legTallR', 'footTallL', 'footTallR');
  else out.push('legL', 'legR', 'footL', 'footR');
  // Style 0 has a tuft, which the Glossator's flat cap (a kit 5 without a helm) hides, and a ponytail only the Warden
  // wears; style 3's knot is tucked away under a helm.
  if (hair === 0) out.push(kit === 0 ? 'hair0Tail' : kit === 5 && !helm ? 'hair0Bare' : 'hair0');
  else if (hair === 3) out.push(helm ? 'hair3Helm' : 'hair3');
  else out.push(`hair${hair}`);
  if (cloak) out.push(cloak === 1 || !isRobed(kit) ? `cloak${cloak}` : `cloak${cloak}Robe`);
  switch (kit) {
    case 0:
      out.push('k0Scarf');
      if (!geared) {
        out.push(gear & 2 ? 'k0Blade2' : 'k0Blade');
        if (gear & 1) out.push('k0Shield');
      }
      break;
    case 1:
      if (!(gear & 1)) out.push(gear & 2 ? 'k1Cap' : 'k1Hat');
      if (!(gear & 4)) out.push('k1Apron');
      break;
    case 2:
      if (!helm) out.push('k2Hood');
      out.push('k2Mantle');
      if (!(gear & 1) && !geared) out.push('k2Staff');
      break;
    case 3:
    case 4:
      if (!helm) out.push('k3Hood');
      out.push('k3Cowl');
      if (!geared) out.push(...(gear & 4 ? ['k3Dagger'] : ['k3Bow', 'k3String']));
      break;
    case 5:
      if (!helm) out.push('k5Cap');
      out.push('k5Strap', 'k5HipBag');
      if (!geared) out.push('k5Quill', 'k5Pot');
      break;
    default:
      if (!helm) out.push('k6Hat');
      out.push('k6Strap', 'k6HipBag');
      if (!geared) out.push('k6Lash');
  }
  Object.freeze(out);
  cache.set(key, out);
  return out;
}
