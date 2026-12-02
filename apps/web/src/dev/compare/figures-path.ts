// The figures' mesh path for the compare harness (issue #338 P1): the case is drawn with the humanoid's baked part
// meshes on (features/debug/mesh-figures.ts, `__debug.meshFigures(['humanoid'])`); a figure they do not cover stays
// raymarched, and the runner says how many each render drew as meshes. Debug only (runner.ts).
import type { PencilView } from '@repo/renderer-three/pencil';

import { useMeshFigures } from '../../features/debug/mesh-figures';
import { registerMeshPath } from './mesh-path';

const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));

registerMeshPath({
  name: 'figures',
  async enable(view, on, spec) {
    const v = view as PencilView;
    if (!on) {
      v.useMeshFigures(null);
      return;
    }
    // A creature case draws its own archetype as meshes (P3), a figure case the humanoid.
    await useMeshFigures(v, spec?.creature ? [spec.creature.archetype] : ['humanoid']);
    // The program links in the background; until it has, every figure would stay raymarched.
    const pass = (v as unknown as { frame: { meshFigures: { ready(): boolean } | null } }).frame.meshFigures;
    for (let i = 0; pass && !pass.ready(); i++) {
      if (i > 600) throw new Error('the mesh figure program did not link');
      await nextFrame();
    }
  },
});
