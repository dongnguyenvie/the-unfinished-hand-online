// Keeps of a GLSL source only the functions a few roots reach (issue 338, P3 drawing). A figure's `def.glsl` is one text
// with its pose, its SDF and its surface; the mesh path's vertex shader needs the pose (`entPose`) and the rig's
// `partFrame` and nothing else, and a vertex shader has no `gl_FragCoord` or derivatives for the rest to use, so what
// the roots do not reach is cut. Its fragment shader needs the pose and the surface (`entSurf`), not the SDF.
//
// Top level only: a preprocessor line, a global declaration or a struct is always kept; a function is kept when a kept
// text names it (a name is matched as a word, overloads together). Run once when a pass is made, never per frame.

interface Chunk {
  text: string;
  /** The function's name, '' for a directive, a declaration or a struct. */
  fn: string;
}

function chunks(source: string): Chunk[] {
  const out: Chunk[] = [];
  let cur = '';
  let depth = 0;
  const flush = (): void => {
    const text = cur.trim();
    cur = '';
    if (!text) return;
    const brace = text.indexOf('{');
    const head = brace < 0 ? '' : text.slice(0, brace);
    const m = /([A-Za-z_]\w*)\s*\([^)]*\)\s*$/.exec(head);
    out.push({ text, fn: m && !/^\s*struct\b/.test(head) ? m[1]! : '' });
  };
  for (const raw of source.replace(/\/\*[\s\S]*?\*\//g, '').split('\n')) {
    const line = raw.replace(/\/\/.*$/, '');
    if (depth === 0 && cur.trim() === '' && line.trim().startsWith('#')) {
      out.push({ text: line.trim(), fn: '' });
      continue;
    }
    for (let i = 0; i < line.length; i++) {
      const ch = line[i]!;
      cur += ch;
      if (ch === '{') depth++;
      else if (ch === '}') {
        depth--;
        if (depth === 0) {
          // A struct ends with `};`.
          const rest = line.slice(i + 1).trimStart();
          if (rest.startsWith(';')) {
            cur += ';';
            i = line.indexOf(';', i);
          }
          flush();
        }
      } else if (ch === ';' && depth === 0) flush();
    }
    cur += '\n';
  }
  flush();
  return out;
}

/** `source` with every top-level function cut that the functions named in `roots` do not reach. */
export function pruneGlsl(source: string, roots: readonly string[]): string {
  const all = chunks(source);
  const byName = new Map<string, Chunk[]>();
  for (const c of all) if (c.fn) byName.set(c.fn, [...(byName.get(c.fn) ?? []), c]);
  const keep = new Set<Chunk>();
  const queue: string[] = [...roots];
  const seen = new Set<string>();
  const scan = (text: string): void => {
    for (const w of text.match(/[A-Za-z_]\w*/g) ?? []) if (byName.has(w) && !seen.has(w)) queue.push(w);
  };
  // What is not a function reaches functions too (an initialiser).
  for (const c of all)
    if (!c.fn) {
      keep.add(c);
      scan(c.text);
    }
  while (queue.length) {
    const name = queue.pop()!;
    if (seen.has(name)) continue;
    seen.add(name);
    for (const c of byName.get(name) ?? []) {
      keep.add(c);
      scan(c.text);
    }
  }
  return all
    .filter((c) => keep.has(c))
    .map((c) => c.text)
    .join('\n');
}
