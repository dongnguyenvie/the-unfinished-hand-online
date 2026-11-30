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
  // brushwild-online (issue 170): Graphics auto climbs to 1.2 on a desktop GPU (was 1.5), 1.0 on an integrated one (the
  // renderer string: Intel, an AMD APU, Apple), and 0.8 on battery; an integrated GPU starts at 0.7. GPU_BUDGET is the
  // share of a 60 Hz frame auto aims to keep the GPU busy (0.5 on battery), not the late-frame edge.
  SCALE_MAX: 1.2,
  SCALE_START: 0.8, SCALE_LITE: 0.62,
  SCALE_MAX_IGPU: 1.0, SCALE_START_IGPU: 0.7, SCALE_BATTERY: 0.8,
  GPU_BUDGET: 0.65, GPU_BUDGET_BATTERY: 0.5,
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
