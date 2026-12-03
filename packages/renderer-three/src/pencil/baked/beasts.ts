// Five monsters drawn only as meshes (issue 338, `def.meshOnly`): the Sketch-Wyvern, the Charcoal Manticore, the Ink-Drake,
// the Crosshatch Fiend and the Tatter-Cloak. Their models and clips are made from CC0 models (THIRD_PARTY_NOTICES.md) by
// apps/web/tools/monsters; their pencils are their rows' `colors`, their moves ../strike-moves.ts.
// `boundY` and `boundR` are the sphere round every clip, `lodR` the standing body's (which level is drawn).
import { registerArchetype } from '../vendor/gfx/passes/entities.js';
import { beastSurface, crossed, laid, pressed } from './beast-surface';

registerArchetype({
  id: 'sketch_wyvern',
  meshOnly: true,
  boundY: 0.75,
  boundR: 2.3,
  lodR: 1.05,
  standIn: { body: 'winged', height: 1.5, radius: 0.5, stride: 1.05, tail: -1 },
  glsl: beastSurface({
    body: 's.albedo = mix(eColA, eColA * 0.45, max(lay(u, 13.0, turn + 0.6), lay(u, 10.0, turn - 0.7) * step(0.55, vnoise(u * 3.0))) * 0.8); s.cover = 0.75;',
    second: 's.albedo = mix(eColB, eColA * 0.7, lay(u, 11.0, 0.9) * 0.7); s.cover = 0.5;',
    accent: 's.albedo = mix(eColC, eColC * 0.5, lay(u, 12.0, turn + 0.5) * 0.7); s.cover = 0.95; s.solid = 0.2;',
  }),
});

registerArchetype({
  id: 'crosshatch_fiend',
  meshOnly: true,
  boundY: 0.85,
  boundR: 2.45,
  lodR: 0.95,
  standIn: { body: 'two', height: 1.65, radius: 0.55, stride: 1.32, horns: 0.5 },
  glsl: beastSurface({ body: crossed(9, 7, 0.25, 0.95), second: laid(11), accent: pressed(0.5) }),
});

registerArchetype({
  id: 'charcoal_manticore',
  meshOnly: true,
  boundY: 0.45,
  boundR: 2.3,
  lodR: 0.95,
  standIn: { body: 'four', height: 1.15, radius: 0.6, stride: 1.21, tail: 1, bulk: 1 },
  glsl: beastSurface({
    // Charcoal rubbed along the body with the side of the stick, darkest on the back; the grain of the page shows where
    // it skipped.
    body: 'float rub = vnoise(vec2(eLocal.z * 4.0, (eLocal.y + eLocal.x) * 22.0)); float back = smoothstep(0.65, 1.1, p.y); s.albedo = mix(eColA, eColA * 0.38, clamp(back * 0.22 + smoothstep(0.40, 0.80, rub) * 0.4 + lay(u, 11.0, turn + 0.65) * 0.4, 0.0, 1.0)); s.cover = 0.9;',
    second: laid(11, 0.5, 0.7),
    accent: pressed(0.7),
    horn: 'P_HONEY, P_UMBER',
  }),
});

registerArchetype({
  id: 'ink_drake',
  meshOnly: true,
  boundY: 0.45,
  boundR: 2.98,
  lodR: 1.05,
  standIn: { body: 'four', height: 0.95, radius: 0.5, stride: 2.29, horns: 0.25, tail: -1.5 },
  glsl: beastSurface({
    body: crossed(11, 9, 0.3, 0.85),
    second: laid(11),
    accent:
      's.albedo = mix(eColC, eColC * 0.5, lay(u, 14.0, 0.3) * 0.5); s.cover = 0.95; s.solid = 0.4; s.glow = 0.25;',
  }),
});

registerArchetype({
  id: 'tatter_cloak',
  meshOnly: true,
  boundY: 1.2,
  boundR: 1.74,
  lodR: 0.95,
  standIn: { body: 'two', height: 2.1, radius: 0.42, stride: 1.98, bulk: 1 },
  glsl: beastSurface({ body: crossed(10, 8, 0.4, 0.8), second: laid(11), accent: pressed(0.5) }),
});
