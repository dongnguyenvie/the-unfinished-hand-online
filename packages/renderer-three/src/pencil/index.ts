// The Brushwild pen-and-pencil renderer: a paper world of meshes with hatched, raymarched figures and ink outlines, ported
// from procedural-rpg (MIT, THIRD_PARTY_NOTICES.md). docs/specs/look-port.md maps the reference files to these.
export {
  PencilView,
  type Biome,
  type Landmark,
  type PencilViewOptions,
  type PencilGraphics,
  type RenderProfile,
  type ScreenPoint,
  type Site,
  type ViewFailure,
} from './pencil-view';
export { PencilGuide } from './pencil-guide';
export { strideCadence, turnBetween, wayOfStep } from './gait';
export { TETHER_ALLY, TETHER_FOE, TetherLines } from './tether-lines';
export {
  PencilFx,
  ELEMENT_FX,
  FX_COLORS,
  FX_RESERVED,
  HIT_BLOCKED,
  HIT_CRIT,
  HIT_DOT,
  HIT_LIGHT,
  FX_NORMAL,
  FX_DECOR,
  type FxOpts,
  type FxType,
  type Particle,
} from './pencil-fx';
export { LINE_FOE, LINE_OTHER, LINE_OWN, TALLY_FADING, TALLY_ON_ME, TALLY_TALL } from './branch-glyphs';
export {
  FROST_ICE,
  FROST_PAIR,
  FROST_PIPS_STATE,
  FROST_PIPS_TARGET,
  FROST_SNAP,
  KILN_CRACK,
  KILN_FLAGS,
  KILN_FROM,
  KILN_FULL,
  KILN_LOW,
  KILN_SAFE,
  KILN_WHITE,
  NIB_OVER,
  NIB_STRUCK,
  WIRE_ARMED,
  WIRE_BROKEN,
  WIRE_FOE,
  WIRE_HOT,
  WIRE_JOINED,
  WIRE_OTHER,
  WIRE_SPARK,
  WIRE_STRIKE,
} from './ember-glyphs';
export {
  CORRECTION_ALL,
  CORRECTION_ASPECT,
  CORRECTION_FADING,
  CORRECTION_ON_ME,
  CORRECTION_POP,
  GLOSS_FX,
} from './gloss-glyphs';
export {
  BEAST_AMBER,
  BEAST_BROWN,
  LASH_PEWTER,
  LASH_RUST,
  PACK_GREEN,
  PACK_LIGHT,
  STYLE_BEAST,
  STYLE_LASH,
  STYLE_NONE,
  STYLE_PACK,
  TAMER_FOE,
  TAMER_MAIN,
  TAMER_OCHRE,
  TAMER_SECOND,
} from './tamer-colors';
export { TAMER_FX } from './tamer-glyphs';
export { DISGUISED } from './strike-moves';
export { STRIDER_COLORS } from './strider-glyphs';
export { putOpeningMark } from './opening-marks';
export { MonsterMoves, SPECIAL_CHARGE, SPECIAL_SLAM, type MoveGround } from './pencil-moves';
export { telegraphHolds, WARN_LANE, WARN_SECTOR, type Telegraph } from './pencil-telegraphs';
export {
  castSkillFx,
  checkSkillFxBudget,
  petFellFx,
  petMendFx,
  petSummonedFx,
  skillFxBlast,
  skillFxChain,
  skillFxHit,
  skillFxIndex,
  SKILL_FX,
  UNTIL_RELEASE,
  type FxGround,
  type SkillFxRecipe,
} from './skill-vfx';
export { newSkillCastFx, type SkillCastFx } from './skill-schedule';
export { createEnv, hourName, READABLE_NIGHT, updateEnv, type PencilEnv } from './pencil-env';
export {
  CLASS_LOOKS,
  CREATURES,
  FLYING_ARCHETYPES,
  HAIRS,
  NAMED_NPC_LOOKS,
  NPC_LOOKS,
  TUNICS,
  creatureFromRow,
  pencilOf,
  type ClassLook,
  type CreatureLook,
  type FigureLook,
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
export { GearPass } from './gear/pass';
export type { MeshFigureState, MeshFiguresInfo } from './mesh-figures';
export { PROPS } from './vendor/world/props.js';
export { registerArchetype } from './vendor/gfx/passes/entities.js';
export { GAME as PENCIL_GAME, VIEWS as PENCIL_VIEWS } from './vendor/config.js';
export { VARIETY_ARCHETYPES } from './variety-archetypes.js';
export { STORY_ARCHETYPES, STORY_MARK, STORY_OBJECT } from './story-props.js';
export { dungeonGen, type DungeonGen, type GroundChunkOut, type GroundFill } from './dungeon-ground';
export { ZoneChart, type ChartBiome, type ChartPlace } from './zone-chart';
