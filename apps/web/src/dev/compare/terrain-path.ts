// The terrain's mesh path for the compare harness (issue #338 P4a): the case is drawn with PencilView.meshTerrain on
// (the ground as meshes, the sun's shadow from a shadow map), the figures and props as before. Debug only (runner.ts).
import { registerMeshPath } from './mesh-path';

interface MeshView {
  meshTerrain(on: boolean): Promise<boolean>;
  meshTerrainInfo(): { linked: boolean } | null;
}

const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));

registerMeshPath({
  name: 'terrain',
  async enable(view, on) {
    const v = view as MeshView;
    await v.meshTerrain(on);
    if (on) while (!v.meshTerrainInfo()?.linked) await nextFrame();
  },
});
