// The Brushwild pen-and-pencil renderer: a raymarched paper world with hatched figures and ink outlines, ported
// from procedural-rpg (MIT, THIRD_PARTY_NOTICES.md). docs/specs/look-port.md maps the reference files to these.
export {
  PencilView,
  type Biome,
  type Landmark,
  type PencilViewOptions,
  type ScreenPoint,
  type Site,
} from './pencil-view';
export { PencilFx, FX_COLORS, type FxOpts, type FxType, type Particle } from './pencil-fx';
export { createEnv, hourName, updateEnv, type PencilEnv } from './pencil-env';
export {
  CLASS_LOOKS,
  CREATURES,
  FLYING_ARCHETYPES,
  EXTRA_HAIRS,
  EXTRA_TUNICS,
  HAIRS,
  NPC_LOOKS,
  TUNICS,
  creatureFromRow,
  pencilOf,
  type ClassLook,
  type CreatureLook,
  type MonsterLookRow,
  type NpcLook,
  type Pencil,
} from './pencil-looks';
export {
  makeEntity,
  type PencilEntity,
  type PencilKind,
  type PencilScene,
  type Pencils,
  type Vec3,
} from './pencil-types';
export * from './gear';
export { GearAtlas } from './gear/atlas';
export { GAME as PENCIL_GAME, VIEWS as PENCIL_VIEWS } from './vendor/config.js';
export { VARIETY_ARCHETYPES } from './variety-archetypes.js';
