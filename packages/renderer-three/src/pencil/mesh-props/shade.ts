// The shading half of the prop shaders (issue 338, P4b): the world's prop chunk (`props` in vendor/world/props.js) without
// the SDFs. `mat_*` (the paint of each prop) and its helpers are the world pass' own source, so a mesh prop is painted by
// the same code as a marched one; the `sdf_*` functions, which are most of that chunk, are cut, so the program holds no
// distance field at all.
import '../vendor/gfx/glsl/common.js';
import { PROPS } from '../vendor/world/props.js';
import '../endgame-props.js';
import { registerChunk } from '../vendor/gfx/shaderlib.js';

/** `source` without the definitions of `sdf_*` functions (a balanced-brace scan). */
export function withoutSdf(source: string): string {
  const head = /^[ \t]*(?:float|vec2|vec3|vec4)\s+sdf_\w+\s*\([^)]*\)\s*\{/gm;
  let out = '';
  let at = 0;
  for (let m = head.exec(source); m; m = head.exec(source)) {
    if (m.index < at) continue;
    let depth = 1;
    let i = m.index + m[0].length;
    for (; i < source.length && depth > 0; i++) {
      if (source[i] === '{') depth++;
      else if (source[i] === '}') depth--;
    }
    out += source.slice(at, m.index);
    at = i;
    head.lastIndex = i;
  }
  return out + source.slice(at);
}

// `Prop`, `propMat` and `propSeeThrough` have the signatures of the world's `props` chunk.
registerChunk(
  'props-shade',
  () => `
struct Prop { int type; vec3 base; float rot; float scale; float seed; float pal; };
${(PROPS as { glsl: string }[]).map((p) => withoutSdf(p.glsl)).join('\n')}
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
