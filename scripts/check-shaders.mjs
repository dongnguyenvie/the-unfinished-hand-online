#!/usr/bin/env node
// `pnpm check` step `shaders`: a lint of the GLSL in the renderer for calls that old ANGLE Metal translators (Safari
// on older iOS) cannot turn into Metal, where WebGL on every other platform compiles them. Such a program fails to
// link on those iPhones only ("Internal error compiling shader with Metal backend ... call to 'min' is ambiguous").
//
// Rules (each hit is printed as `check-shaders: <file>:<line>: <rule>: <message>`):
//   vertex-id         gl_VertexID / gl_InstanceID must be read as `int(gl_VertexID)`. ANGLE Metal gives them as the
//                     `uint` of [[vertex_id]], so `min(gl_VertexID, 3)` became `metal::min(uint, int)`, which Metal
//                     calls ambiguous (WebKit bug 244152). This is what broke "entity:humanoid" on iOS.
//   scalar-broadcast  min/max/clamp with a vector argument and a bare number (`max(q, 0.0)` with `vec3 q`). GLSL has
//                     the (genType, float) overload, Metal does not: write the vector out (`max(q, vec3(0.0))`).
//                     The macro `saturate(x)` (clamp(x, 0.0, 1.0)) counts as clamp.
//
// The vector check is a heuristic: an argument is a vector when it is a vecN/ivecN constructor, a 2-4 letter swizzle,
// or a name whose nearest declaration above the call (in the same file) is a vector. Integer literals in float builtins need no rule: GLSL ES 3.00 has no implicit int -> float, so every
// compiler rejects them already. A line that is a false positive can end with the comment `// shader-lint: allow`.
//   fx-page           an effect shape (`registerFx`, outside the vendored effect pass) names its page, and a page holds
//                     at most 20 shapes, `core` too, in at most 12 pages besides it. A program of the effect pass holds
//                     `core` and one page, and ANGLE D3D11's compile time grows much faster than its shapes
//                     (docs/content/skill-effects.md §6.5). Only in a run over the whole tree.
//
//   node scripts/check-shaders.mjs          lint packages/renderer-three/src and apps/web/src
//   node scripts/check-shaders.mjs <files>  lint these files only
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const DIRS = ['packages/renderer-three/src', 'apps/web/src'];
const ALLOW = /\/\/\s*shader-lint:\s*allow/;
const VEC = /^[iu]?vec[234]$|^bvec[234]$/;
const TYPES = /^(?:[iub]?vec[234]|float|int|uint|bool|mat[234])$/;

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    if (name === 'node_modules' || name.startsWith('.')) continue;
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p, out);
    else if (/\.(js|ts|mjs)$/.test(name) && !/\.d\.ts$/.test(name)) out.push(p);
  }
  return out;
}

// Every GLSL declaration in this file as [offset, isVector] per name, in source order. Covers locals, globals,
// parameters (`in`/`out`/`inout`/`flat`/`uniform` qualifiers) and comma lists (`vec3 a = ..., b;`).
function declarations(src) {
  const kinds = new Map();
  const note = (name, vec, at) => {
    if (!kinds.has(name)) kinds.set(name, []);
    kinds.get(name).push([at, vec]);
  };
  const decl = /\b((?:[iub]?vec[234])|float|int|uint|bool|mat[234])\s+([A-Za-z_]\w*)/g;
  for (const m of src.matchAll(decl)) {
    const vec = VEC.test(m[1]);
    note(m[2], vec, m.index);
    // A comma list after the first name: walk on at depth 0 until `;`, `)` or `{`.
    let i = m.index + m[0].length;
    let depth = 0;
    for (; i < src.length; i++) {
      const c = src[i];
      if (c === '(' || c === '[') depth++;
      else if (c === ')' || c === ']') {
        if (depth === 0) break;
        depth--;
      } else if (depth === 0 && (c === ';' || c === '{' || c === '\n')) break;
      else if (depth === 0 && c === ',') {
        const next = /^\s*([A-Za-z_]\w*)/.exec(src.slice(i + 1, i + 80));
        // `vec3 a, float b` in a parameter list starts a new declaration: the decl regex sees that one.
        if (next && !TYPES.test(next[1]) && !/^(in|out|inout|const|flat|highp|mediump|lowp)$/.test(next[1]))
          note(next[1], vec, i);
      }
    }
  }
  return kinds;
}

// The arguments of the call whose `(` is at `open`, split at depth-0 commas; null if unbalanced.
function args(src, open) {
  const out = [];
  let depth = 0;
  let start = open + 1;
  for (let i = open; i < src.length; i++) {
    const c = src[i];
    if (c === '(' || c === '[') depth++;
    else if (c === ')' || c === ']') {
      depth--;
      if (depth === 0) {
        out.push(src.slice(start, i).trim());
        return out;
      }
    } else if (c === ',' && depth === 1) {
      out.push(src.slice(start, i).trim());
      start = i + 1;
    }
  }
  return null;
}

const SCALAR = /^[-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?$/i;
// The declaration of `name` in scope at `at`, taken as the nearest one before it (GLSL declares before use).
function declaredVector(kinds, name, at) {
  let vec = false;
  for (const [i, v] of kinds.get(name) ?? []) {
    if (i > at) break;
    vec = v;
  }
  return vec;
}

function isVector(arg, kinds, at) {
  const a = arg.replace(/^\((.*)\)$/s, '$1').trim();
  if (/^[iub]?vec[234]\s*\(/.test(a)) return true;
  if (/^-?[A-Za-z_]\w*(?:\[[^\]]*\])?\.[xyzwrgbastpq]{2,4}$/.test(a)) return true;
  const name = /^-?([A-Za-z_]\w*)$/.exec(a);
  return !!name && declaredVector(kinds, name[1], at);
}

function lint(file) {
  const src = readFileSync(file, 'utf8');
  if (!/\bvec[234]\b/.test(src)) return [];
  const lines = src.split('\n');
  const lineOf = (i) => src.slice(0, i).split('\n').length;
  const allowed = (i) => ALLOW.test(lines[lineOf(i) - 1]);
  const hits = [];
  const hit = (i, rule, msg) => {
    if (!allowed(i)) hits.push(`${relative(root, file).split('\\').join('/')}:${lineOf(i)}: ${rule}: ${msg}`);
  };

  // Text after `//` on its line is a comment (GLSL and JS alike), not code.
  const inComment = (i) => src.slice(src.lastIndexOf('\n', i) + 1, i).includes('//');

  for (const m of src.matchAll(/\bgl_(VertexID|InstanceID)\b/g)) {
    if (inComment(m.index)) continue;
    if (!/\bint\s*\(\s*$/.test(src.slice(Math.max(0, m.index - 12), m.index)))
      hit(m.index, 'vertex-id', `read ${m[0]} as int(${m[0]}): ANGLE Metal makes it a uint`);
  }

  const kinds = declarations(src);
  for (const m of src.matchAll(/(?<![.\w])(min|max|clamp|saturate)\s*\(/g)) {
    if (inComment(m.index)) continue;
    const a = args(src, m.index + m[0].length - 1);
    if (!a || a.length < (m[1] === 'saturate' ? 1 : 2)) continue;
    const all = m[1] === 'saturate' ? [a[0], '0.0', '1.0'] : a;
    const vecAt = all.findIndex((x) => isVector(x, kinds, m.index));
    const scalarAt = all.findIndex((x) => SCALAR.test(x));
    if (vecAt >= 0 && scalarAt >= 0)
      hit(
        m.index,
        'scalar-broadcast',
        `${m[1]}(${all.join(', ')}): vector ${all[vecAt]} with bare number ${all[scalarAt]} (write vecN(${all[scalarAt]}))`,
      );
  }
  return hits;
}

const FX_PASS = 'packages/renderer-three/src/pencil/vendor/gfx/passes/fx.js';
const FX_PAGE_MAX = 20;
const FX_PAGES_MAX = 12;

function fxPages(files) {
  const hits = [];
  const pages = new Map([['core', 0]]);
  for (const file of files) {
    const src = readFileSync(file, 'utf8');
    const name = relative(root, file).split('\\').join('/');
    const vendored = name === FX_PASS;
    const coreHere = vendored ? (/const CORE_HERE = \[([^\]]*)\]/.exec(src)?.[1] ?? '') : '';
    for (const m of src.matchAll(/^registerFx\(/gm)) {
      const at = `${name}:${src.slice(0, m.index).split('\n').length}: fx-page:`;
      const head = /registerFx\(\s*'(\w+)'\s*,\s*(?:glsl)?`/y;
      head.lastIndex = m.index;
      const id = head.exec(src)?.[1];
      let end = id ? src.indexOf('`', head.lastIndex) : -1;
      while (end > 0 && src[end - 1] === '\\') end = src.indexOf('`', end + 1);
      const tail = /\s*(?:,\s*(FX_CORE|'[\w-]+'))?\s*,?\s*\)/y;
      tail.lastIndex = end + 1;
      const t = end > 0 ? tail.exec(src) : null;
      if (!t) {
        hits.push(`${at} write the shape as registerFx('id', a template literal, FX_CORE or 'page')`);
        continue;
      }
      let page = t[1] === 'FX_CORE' ? 'core' : t[1]?.slice(1, -1);
      if (!page && vendored) page = coreHere.includes(`'${id}'`) ? 'core' : 'reference';
      if (!page) {
        hits.push(`${at} "${id}" names no page (FX_CORE or a page's name as the third argument)`);
        continue;
      }
      const n = (pages.get(page) ?? 0) + 1;
      pages.set(page, n);
      if (n === FX_PAGE_MAX + 1)
        hits.push(`${at} "${id}" is shape ${n} of page "${page}", which holds ${FX_PAGE_MAX}: start another page`);
      if (n === 1 && page !== 'core' && pages.size - 1 === FX_PAGES_MAX + 1)
        hits.push(`${at} page "${page}" is one more than the ${FX_PAGES_MAX} there may be`);
    }
  }
  return hits;
}

const all = process.argv.length <= 2;
const files = all ? DIRS.flatMap((d) => walk(join(root, d))) : process.argv.slice(2).map((f) => resolve(f));
const hits = files.flatMap(lint);
if (all) hits.push(...fxPages(files));
for (const h of hits) console.log(`check-shaders: ${h}`);
if (hits.length) {
  console.log(`check-shaders: ${hits.length} problem(s) in ${files.length} files`);
  process.exit(1);
}
console.log(`check-shaders: ok, ${files.length} files`);
