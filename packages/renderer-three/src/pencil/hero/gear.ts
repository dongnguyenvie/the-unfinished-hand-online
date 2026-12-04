// Worn items on the modelled hero: the same meshes (gear/mesh.ts) on its skeleton, each slot turned with its bone and scaled
// to its body, in the hero's strokes and line. The old figure's pieces are drawn as before (gear/pass.ts GearStyle).
import { Hold } from '../gear/forms';
import type { GearStyle } from '../gear/pass';
import type { HeroModel } from './model';
import { heroSkeleton } from './pose';
import { HERO_SLICES, HERO_STROKES } from './surface';

type V3 = [number, number, number];
interface Fit {
  /** Size against the old figure's, and how far the piece is moved, in its bone's turn. */
  scale: Readonly<V3>;
  at: Readonly<V3>;
}

/** The pieces were made for a skull of 0.33 and the old figure's drum of a trunk. */
const FIT = {
  head: { scale: [0.88, 0.85, 0.9], at: [0, 0.008, -0.004] },
  chest: { scale: [1.07, 1.0, 0.86], at: [0, -0.01, 0] },
  hips: { scale: [1.02, 0.95, 0.95], at: [0, -0.02, 0] },
  hands: { scale: [0.68, 0.74, 0.74], at: [0, 0.012, 0] },
  legs: { scale: [1.0, 1.0, 1.0], at: [0, 0, 0] },
  feet: { scale: [0.96, 0.94, 1.06], at: [0, -0.01, 0.012] },
  shield: { scale: [0.9, 0.9, 0.9], at: [-0.03, 0.02, 0.06] },
  held: { scale: [0.76, 0.84, 0.76], at: [0, 0, 0] },
  back: { scale: [0.9, 0.9, 0.9], at: [0.08, 0.02, -0.2] },
} as const satisfies Record<string, Fit>;

const vec = (v: Readonly<V3>): string => `vec3(${v.map((x) => x.toFixed(4)).join(', ')})`;

export function heroGear(m: HeroModel): GearStyle {
  const put = (f: Fit): string => `k = ${vec(f.scale)}; off = ${vec(f.at)};`;
  return {
    skeleton: `${heroSkeleton(m)}${HERO_SLICES}out vec2 vStroke;`,
    tip: `uTip * vec2(${FIT.held.scale[0].toFixed(2)}, ${FIT.held.scale[1].toFixed(2)})`,
    line: 'max(1.15 * pix, 0.012)',
    place: `
    mat3 turn = mat3(1.0);
    vec3 at = vec3(0.0), k = vec3(1.0), off = vec3(0.0), J;
    if (uHold == ${Hold.hand}) {
      ${put(FIT.held)}
      // A robe hides what is on the legs (below). The blade runs along the fist's grip, its edge the way the knuckles go.
      mat3 R;
      boneAt(8, R, J, at);
      turn = R * mat3(0.72, 0.70, 0.0, 0.0, 0.0, 1.0, 0.70, -0.72, 0.0);
    }
    else if (uHold == ${Hold.upright}) { ${put(FIT.held)} boneAt(B_staff, turn, J, at); }
    else if (uHold == ${Hold.bow}) { ${put(FIT.held)} turn = mat3(vec3(0.0, 0.0, -1.0), vec3(0.0, 1.0, 0.0), vec3(1.0, 0.0, 0.0)); at = hHandL; }
    else if (uHold == ${Hold.arm}) { ${put(FIT.held)} turn = mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), vec3(0.0, -1.0, 0.0)); at = hHandR; }
    else if (uHold == ${Hold.shield}) { ${put(FIT.shield)} turn = gChest * turnY(-0.35); at = hHandL; }
    else if (uHold == ${Hold.float}) { ${put(FIT.held)} at = hHandL + vec3(-0.11, 0.15 + 0.025 * sin(uTime * 2.2 + eLook.x * 6.28), 0.07); }
    else if (uHold == ${Hold.back}) { ${put(FIT.back)} turn = gChest; at = hChest; }
    else if (uHold == ${Hold.head}) { ${put(FIT.head)} turn = gHeadR; at = hHead; }
    else if (uHold == ${Hold.chest}) { ${put(FIT.chest)} turn = gChest; at = hChest; }
    else if (uHold == ${Hold.hips}) { ${put(FIT.hips)} turn = gHips; at = hHip; }
    else if (uHold == ${Hold.hands}) { ${put(FIT.hands)} boneAt(limb < 0.0 ? 7 : 8, turn, J, at); }
    else if (uHold == ${Hold.legs}) { ${put(FIT.legs)} vec3 P; boneAt(limb < 0.0 ? 11 : 12, turn, J, P); at = mix(P, limb < 0.0 ? hFootL : hFootR, 0.5); if (robed()) k = vec3(0.001); }
    else { ${put(FIT.feet)} boneAt(limb < 0.0 ? 13 : 14, turn, J, at); }
    p = turn * (q * k + off) + at;
    n = turn * normalize(n / k);
    o = turn * normalize(o / k);
    vec3 toEye = uCamPos - iPosScale.xyz - vec3(0.0, 0.8 * scale, 0.0);
    float yc = cos(iPose.x), ys = sin(iPose.x);
    vStroke = heroSlices(q, vec3(mat2(yc, -ys, ys, yc) * toEye.xz, toEye.y).xzy);`,
    head: `in vec2 vStroke;${HERO_STROKES}`,
    lay: `
    float px = uPixel * dist / scale;
    vec2 st = vStroke;
    float g = length(vec2(dFdx(st.x), dFdy(st.x)));
    float flatly = max(smoothstep(0.55, 0.25, g / px), 0.92 * smoothstep(0.005, 0.013, px));
    g = clamp(g, 0.45 * px, 6.0 * px);
    vec2 lod = strokeLod(g);
    vec3 page = paperSheet(gl_FragCoord.xy);
    col = layOn(page, pig, mix(heroLay(st, lod, cover, g, flatly), step(0.02, cover), s.solid));
    vec3 dark = shadowPencil(pig);
    vec3 sun = normalize(vec3(uSunDir.x * 0.8, 1.0, uSunDir.z * 0.8));
    shade = max(shade, smoothstep(0.62, -0.5, dot(N, sun)) * 0.9 * (1.0 - lift) * (1.0 - 0.5 * pool)) * (1.0 - s.solid);
    col = shadeOn(col, dark, shade * mix(0.42, 0.6, flatly));
    col = shadeOn(col, dark, heroHatch(st, lod, smoothstep(0.15, 0.9, shade) * 0.7, g) * 0.6 * (1.0 - flatly));`,
  };
}
