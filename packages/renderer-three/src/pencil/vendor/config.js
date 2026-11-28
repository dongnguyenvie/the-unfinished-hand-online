// Vendored from procedural-rpg src/config.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
export const WORLD = {
  TEX: 256,
  CHUNK: 32,
  CELL: 4,
  SEA: 0,
  PROP_HMAX: 9.5,
  VIEW: 108,
  ROAD_L: 256,
};

export const RENDER = {
  FOV: 34,
  SCALE_MIN: 0.45,
  SCALE_MAX: 1.5,
  SCALE_START: 0.8, SCALE_LITE: 0.62,
  ENTITY_DPR_MAX: 2,
  MAX_CASTERS: 24,
  MAX_LIGHTS: 8,
  MAX_BLIPS: 32,
};

export const VIEWS = { behind: [0.36, 10.5], above: [0.8, 15.5] };

export const GAME = {
  SEED: 20261123,
  DAY_SECONDS: 720,
  START_HOUR: 9.5,
  SAVE_KEY: 'brushwild.save.v1',
  MAX_MONSTERS: 26,
  PLAYER_SPEED: 5.4,
};
