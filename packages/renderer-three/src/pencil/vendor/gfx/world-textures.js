// Vendored from procedural-rpg src/gfx/worldTextures.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
import { WORLD } from '../config.js';
import { createTexture } from './gl.js';

const T = WORLD.TEX, N = WORLD.CHUNK, S = T / N;
const C = T / WORLD.CELL, CN = N / WORLD.CELL;
const byDist = (a, b) => a.d - b.d;
// brushwild-online: the next row is made ahead from this near to where it is needed (chunks), one chunk in so many frames.
const AHEAD = 0.3, AHEAD_FRAMES = 3;

export class WorldTextures {
  constructor(gl, world) {
    this.gl = gl;
    this.world = world;
    const tex = (size, internal, type, filter) => createTexture(gl, {
      width: size, height: size, internal, format: gl.RGBA, type, filter, wrap: gl.REPEAT,
    });
    this.height = tex(T, gl.RGBA16F, gl.FLOAT, gl.LINEAR);
    this.color = tex(T, gl.RGBA8, gl.UNSIGNED_BYTE, gl.LINEAR);
    this.mat = tex(T, gl.RGBA8, gl.UNSIGNED_BYTE, gl.LINEAR);
    this.propsA = tex(C, gl.RGBA16F, gl.FLOAT, gl.NEAREST);
    this.propsB = tex(C, gl.RGBA8, gl.UNSIGNED_BYTE, gl.NEAREST);
    this.slots = new Array(S * S).fill(null);
    this.maxY = 40;
    // brushwild-online: maxY for the uniform, in an array (a number passed to Program.set is boxed).
    this.maxYv = new Float32Array([40]);
    this.pending = [];
    // brushwild-online: counts uploads, so a held frame (held-frame.js) knows the world it cached is out of date.
    this.gen = 0;
    // brushwild-online: frames since a chunk was made.
    this.sinceMade = 0;
  }

  setWorld(world) {
    this.world = world;
    this.slots.fill(null);
  }

  update(x, z, budget = 2) {
    const pcx = Math.floor(x / N + 0.5), pcz = Math.floor(z / N + 0.5);
    const missing = this.pending;
    missing.length = 0;
    let maxY = -1e9;
    for (let cz = pcz - S / 2; cz < pcz + S / 2; cz++) for (let cx = pcx - S / 2; cx < pcx + S / 2; cx++) {
      const si = ((cz % S + S) % S) * S + ((cx % S + S) % S);
      const slot = this.slots[si];
      if (slot && slot.cx === cx && slot.cz === cz) { if (slot.maxH > maxY) maxY = slot.maxH; continue; }
      missing.push({ cx, cz, si, d: Math.hypot(cx + 0.5 - x / N, cz + 0.5 - z / N) });
    }
    // brushwild-online: a module comparator, not a closure a frame.
    missing.sort(byDist);
    // brushwild-online: a frame of play (a small budget) makes one new chunk at most, about 1 ms on a desktop and 6 to 10 on
    // a phone; those made ahead only have to be uploaded.
    const most = budget > 2 ? budget : 1;
    let made = 0, n = 0;
    for (; n < budget && n < missing.length; n++) {
      const m = missing[n];
      if (!this.world.has(m.cx, m.cz) && ++made > most) break;
      const chunk = this.world.chunk(m.cx, m.cz);
      this.upload(chunk, m.si);
      if (chunk.maxH > maxY) maxY = chunk.maxH;
    }
    this.maxY = maxY + 0.5;
    this.maxYv[0] = this.maxY;
    this.sinceMade = made > 0 ? 0 : this.sinceMade + 1;
    if (missing.length === 0 && this.sinceMade >= AHEAD_FRAMES) this.ahead(x / N + 0.5, z / N + 0.5, pcx, pcz);
    return missing.length - n;
  }

  // brushwild-online: makes one chunk of the row or column that comes into the textures next, when its edge is near, so that
  // a run does not need a whole row made in the frames after it crosses the edge.
  ahead(fx, fz, pcx, pcz) {
    const ox = fx - pcx, oz = fz - pcz;
    const dx = ox < AHEAD ? -1 : ox > 1 - AHEAD ? 1 : 0, dz = oz < AHEAD ? -1 : oz > 1 - AHEAD ? 1 : 0;
    const cx = dx < 0 ? pcx - S / 2 - 1 : pcx + S / 2, cz = dz < 0 ? pcz - S / 2 - 1 : pcz + S / 2;
    for (let i = -S / 2; i < S / 2; i++) {
      if (dx !== 0 && this.make(cx, pcz + i)) return;
      if (dz !== 0 && this.make(pcx + i, cz)) return;
    }
    if (dx !== 0 && dz !== 0) this.make(cx, cz);
  }

  make(cx, cz) {
    if (this.world.has(cx, cz)) return false;
    this.world.chunk(cx, cz);
    this.sinceMade = 0;
    return true;
  }

  refresh(cx, cz) {
    const si = ((cz % S + S) % S) * S + ((cx % S + S) % S);
    const slot = this.slots[si];
    if (slot && slot.cx === cx && slot.cz === cz) this.upload(this.world.chunk(cx, cz), si);
  }

  upload(chunk, si) {
    const gl = this.gl;
    this.gen++;
    const sx = si % S, sz = (si / S) | 0;
    const put = (tex, size, type, data) => {
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, sx * size, sz * size, size, size, gl.RGBA, type, data);
    };
    put(this.height, N, gl.FLOAT, chunk.height);
    put(this.color, N, gl.UNSIGNED_BYTE, chunk.color);
    put(this.mat, N, gl.UNSIGNED_BYTE, chunk.mat);
    put(this.propsA, CN, gl.FLOAT, chunk.propsA);
    put(this.propsB, CN, gl.UNSIGNED_BYTE, chunk.propsB);
    this.slots[si] = { cx: chunk.cx, cz: chunk.cz, maxH: chunk.maxH };
  }

  bind(program) {
    program.tex('uHeightTex', this.height).tex('uColorTex', this.color).tex('uMatTex', this.mat)
      .tex('uPropTexA', this.propsA).tex('uPropTexB', this.propsB).set('uMaxY', this.maxYv);
  }
}
