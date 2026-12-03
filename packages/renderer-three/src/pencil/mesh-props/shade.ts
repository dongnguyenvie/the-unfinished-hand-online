// The paint of the world's props as a shader chunk (issue 338, P4b): `mat_*` and its helpers, as the registry has them
// (vendor/world/props.js, endgame-props.js). The shapes are baked: their distance fields are vendor/world/prop-shapes.js,
// which only the bake imports.
import '../vendor/gfx/glsl/common.js';
import { PROPS } from '../vendor/world/props.js';
import '../endgame-props.js';
import { registerChunk } from '../vendor/gfx/shaderlib.js';

// `Prop`, `propMat` and `propSeeThrough` are as in the bake's `props` chunk.
registerChunk(
  'props-shade',
  () => `
struct Prop { int type; vec3 base; float rot; float scale; float seed; float pal; };
${(PROPS as { glsl: string }[]).map((p) => p.glsl).join('\n')}
bool propSeeThrough(int type, float mat) {
  if (mat < 0.5 || mat > 1.5) return false;
  return ${
    (PROPS as { seeThrough?: boolean; type: number }[])
      .filter((p) => p.seeThrough)
      .map((p) => `type == ${p.type}`)
      .join(' || ') || 'false'
  };
}
void propMat(vec3 q, float mat, Prop pr, inout Surf s) {
  switch (pr.type) {
${(PROPS as { id: string; type: number }[]).map((p) => `    case ${p.type}: mat_${p.id}(q, mat, pr, s); break;`).join('\n')}
  }
}
`,
);
