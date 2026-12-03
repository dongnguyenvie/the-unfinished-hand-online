// Baked motion for a figure drawn only as meshes (issue 338: a monster with no raymarched version). Its model is rigid
// parts as a creature's (creature-pass.ts), and where each part is, key by key, comes from a clip file instead of the
// archetype's GLSL: `<model>.clips.bin`, the BWC1 format of the monster research's bake.
//
// BWC1, little-endian: the magic 0x31435742 ('BWC1'), the header's length in bytes (u32), the header as JSON (padded
// with spaces to a multiple of 4), then `width` x `height` RGBA half floats. A row is a key; a part has two texels, at
// x = 2 part (its rotation, a quaternion xyzw) and 2 part + 1 (its joint's place, xyz). A vertex of the part is at
// `place + rotate(quaternion, local)`. A clip is `count` rows from `first`: a loop's key i is at i / count, another's
// at i / (count - 1). Keys mix by a lerp of the quaternions (the other one negated when they point apart), normalized.
// The header: `{ model, parts: [name...], width, height, clips: [{ name, first, count, loop, seconds, stride }] }`;
// `parts` names the .glb's nodes in the texture's order, and the archetype's surface may name them as `P_<NAME>`.
//
// What plays (the rig below): the idle clip at its own `seconds`, offset by the figure's seed (eLook.x) so a pack does
// not breathe as one; the walk and run by the distance walked (ePose.x / 2.2 m, one cycle a `stride` m), mixed in by
// ePose.w (above 0 walking, above 1 running); an action by its progress (ePose.z): 1 attack and 3 special play the
// attack clip, 7 hurt the hurt clip, 5 death the death clip alone. A clip of a move (MOVE_POSES) plays by its own
// pose, which the client gives the figure (../horned-warden-moves.ts, ../strike-moves.ts); one that loops takes the progress as its turns.
// A figure with a wild clip stands in that one instead of the idle while `WILD_IDLE` is set in its `extra`.
import type { Rig } from './rig';

export const CLIPS_MAGIC = 0x31435742;

/** The pose (`e.action`) that plays a move's clip, by the clip's name. */
export const MOVE_POSES = {
  slam: 12,
  brace: 13,
  rush: 14,
  winded: 15,
  rip: 16,
  stomp: 17,
  gust: 18,
  seal: 19,
  spit: 20,
} as const;

/** The bit of `PencilEntity.extra` that puts the wild clip in the idle's place (1, 2, 4 and 8 are other states). */
export const WILD_IDLE = 16;

export interface Clip {
  name: string;
  first: number;
  count: number;
  loop: boolean;
  seconds: number;
  /** Metres a cycle (walk, run); 0 for the others. */
  stride: number;
}

export interface ClipFile {
  model: string;
  parts: string[];
  width: number;
  height: number;
  clips: Clip[];
  /** The texture's half floats, RGBA. */
  texels: Uint16Array;
}

/** Reads a `.clips.bin`; throws on another file or a header that does not fit its texels. */
export function readClips(buf: ArrayBuffer): ClipFile {
  if (buf.byteLength < 8) throw new Error('not a clip file');
  const [magic, len] = new Uint32Array(buf, 0, 2) as unknown as [number, number];
  if (magic !== CLIPS_MAGIC) throw new Error('not a clip file');
  const head = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 8, len))) as Omit<ClipFile, 'texels'>;
  const texels = head.width * head.height * 4;
  if (8 + len + texels * 2 > buf.byteLength) throw new Error(`${head.model}: the clip file is cut short`);
  if (head.width < head.parts.length * 2)
    throw new Error(`${head.model}: ${head.parts.length} parts, ${head.width} texels a row`);
  if (!head.clips.some((c) => c.name === 'idle')) throw new Error(`${head.model}: no idle clip`);
  for (const c of head.clips)
    if (c.first < 0 || c.count < 1 || c.first + c.count > head.height)
      throw new Error(`${head.model}: clip ${c.name} is out of the texture`);
  return { ...head, texels: new Uint16Array(buf.slice(8 + len, 8 + len + texels * 2)) };
}

/** Writes a `.clips.bin` (a test's, made in code; the bake writes its own): `texels` as half floats, RGBA. */
export function writeClips(head: Omit<ClipFile, 'texels'>, texels: Uint16Array): Uint8Array {
  let text = new TextEncoder().encode(JSON.stringify(head));
  const padded = (text.length + 3) & ~3;
  if (padded !== text.length) {
    const t = new Uint8Array(padded).fill(0x20);
    t.set(text);
    text = t;
  }
  const out = new Uint8Array(8 + text.length + texels.byteLength);
  const words = new Uint32Array(out.buffer, 0, 2);
  words[0] = CLIPS_MAGIC;
  words[1] = text.length;
  out.set(text, 8);
  out.set(new Uint8Array(texels.buffer, texels.byteOffset, texels.byteLength), 8 + text.length);
  return out;
}

/** The clips as a texture (RGBA16F, nearest: the shader reads it with texelFetch). */
export function uploadClips(gl: WebGL2RenderingContext, c: ClipFile): WebGLTexture {
  const tex = gl.createTexture()!;
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, c.width, c.height, 0, gl.RGBA, gl.HALF_FLOAT, c.texels);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
  for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.NEAREST);
  for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
  gl.bindTexture(gl.TEXTURE_2D, null);
  return tex;
}

const num = (x: number): string => (Number.isInteger(x) ? `${x}.0` : String(x));

/**
 * The rig that plays `c`'s clips for archetype `archetype` (rig.ts: its `partFrame`), parts in the file's order. A
 * clip the file lacks plays the nearest one it has (no run: the walk, faster; no hurt or death: the idle).
 */
export function clipRig(c: ClipFile, archetype: string): Rig {
  const find = (name: string): Clip | undefined => c.clips.find((x) => x.name === name);
  const idle = find('idle')!;
  const wild = find('wild');
  const walk = find('walk');
  const run = find('run');
  const attack = find('attack');
  const hurt = find('hurt');
  const death = find('death');
  const call = (r: Clip, f: string): string => `clipAt(part, ${r.first}, ${r.count}, ${r.loop}, ${f}, q, t);`;
  const gait = (r: Clip): string => call(r, `fract(ePose.x / 2.2 / ${num(r.stride || 1)})`);
  const stand = (r: Clip): string => call(r, `fract(uTime / ${num(r.seconds || 1)} + eLook.x)`);
  const prog = 'clamp(ePose.z, 0.0, 1.0)';
  // A move follows on from another or from the idle: it blends in and out of what the figure does besides.
  const moves = Object.entries(MOVE_POSES)
    .map(([name, id]) => {
      const c = find(name);
      if (!c) return '';
      if (c.loop) return `if (clip == ${id}) { ${call(c, 'fract(ePose.z)')} Q = q; T = t; }`;
      return `if (clip == ${id}) { ${call(c, prog)} clipBlend(Q, T, q, t, smoothstep(0.0, 0.06, ${prog}) * smoothstep(1.0, 0.94, ${prog})); }`;
    })
    .filter(Boolean)
    .join('\n  ');
  const glsl = `
uniform highp sampler2D uClips;
void clipAt(int part, int first, int count, bool loop, float f, out vec4 q, out vec3 t) {
  float x = loop ? f * float(count) : min(f, 0.9999) * float(count - 1);
  int i = min(int(x), count - 1);
  int j = loop ? (i + 1) % count : min(i + 1, count - 1);
  vec4 qa = texelFetch(uClips, ivec2(part * 2, first + i), 0), qb = texelFetch(uClips, ivec2(part * 2, first + j), 0);
  q = normalize(mix(qa, dot(qa, qb) < 0.0 ? -qb : qb, fract(x)));
  t = mix(texelFetch(uClips, ivec2(part * 2 + 1, first + i), 0).xyz, texelFetch(uClips, ivec2(part * 2 + 1, first + j), 0).xyz, fract(x));
}
void clipBlend(inout vec4 q, inout vec3 t, vec4 q2, vec3 t2, float w) {
  q = normalize(mix(q, dot(q, q2) < 0.0 ? -q2 : q2, w));
  t = mix(t, t2, w);
}
void partFrame(int part, out vec3 o, out mat3 b) {
  vec4 q, Q;
  vec3 t, T;
  int clip = int(ePose.y + 0.5);
  ${wild ? `if (mod(eExtra, ${WILD_IDLE * 2}.0) > ${WILD_IDLE - 1}.5) { ${stand(wild)} } else { ${stand(idle)} }` : stand(idle)} Q = q; T = t;
  ${walk ? `if (ePose.w > 0.001) { ${gait(walk)} clipBlend(Q, T, q, t, min(ePose.w, 1.0)); }` : ''}
  ${run && walk ? `if (ePose.w > 1.001) { ${gait(run)} clipBlend(Q, T, q, t, min(ePose.w - 1.0, 1.0)); }` : ''}
  ${attack ? `if (clip == 1 || clip == 3) { ${call(attack, prog)} clipBlend(Q, T, q, t, smoothstep(0.0, 0.08, ${prog}) * smoothstep(1.0, 0.92, ${prog})); }` : ''}
  ${hurt ? `if (clip == 7) { ${call(hurt, prog)} clipBlend(Q, T, q, t, smoothstep(0.0, 0.08, ${prog}) * smoothstep(1.0, 0.85, ${prog})); }` : ''}
  ${death ? `if (clip == 5) { ${call(death, prog)} Q = q; T = t; }` : ''}
  ${moves}
  q = Q;
  o = T;
  b = mat3(1.0 - 2.0 * (q.y * q.y + q.z * q.z), 2.0 * (q.x * q.y + q.w * q.z), 2.0 * (q.x * q.z - q.w * q.y),
           2.0 * (q.x * q.y - q.w * q.z), 1.0 - 2.0 * (q.x * q.x + q.z * q.z), 2.0 * (q.y * q.z + q.w * q.x),
           2.0 * (q.x * q.z + q.w * q.y), 2.0 * (q.y * q.z - q.w * q.x), 1.0 - 2.0 * (q.x * q.x + q.y * q.y));
}
int ownerOf(vec3 p, float mat, float d) { return 0; }
`;
  return {
    name: c.model,
    archetype,
    family: 'variety',
    extra: 0,
    parts: c.parts.map((name) => ({ name })),
    glsl,
    moves: 'baked clips',
    still: '',
  };
}

/** The part macros (`#define P_<NAME> i`) of a clip file's parts, for the archetype's surface. */
export function partDefines(parts: readonly { name: string }[]): string {
  return parts.map((p, i) => `#define P_${p.name.toUpperCase()} ${i}`).join('\n');
}
