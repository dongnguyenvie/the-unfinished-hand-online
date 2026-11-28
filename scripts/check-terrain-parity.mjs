#!/usr/bin/env node
// MMO P4 terrain parity check (docs/specs/mmo.md §5.3, §19 P4):
// 1. Native <-> WASM parity: replays every row in `terrain-chunks.txt` (held natively by
//    `cargo test -p rb_sim_world --test terrain`) through the compiled WASM `ZoneChunks` and
//    asserts bit-identical 64-bit hashes.
// 2. Pencil demo parity: compares WASM `ZoneChunks` output directly against the vendored
//    `packages/renderer-three/src/pencil/vendor/world/worldgen.js` on `GAME.SEED` (`20261123`),
//    verifying heights, biomes, ground colors, ground materials, prop textures and placed props.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

import { loadSim, root } from './lib/sim-wasm.mjs';

const FIXTURE = join(root, 'apps/rust-api/crates/sim/world/tests/fixtures/terrain-chunks.txt');
const VENDOR_WORLDGEN = join(root, 'packages/renderer-three/src/pencil/vendor/world/worldgen.js');

const hex = (v) => (v >>> 0).toString(16).padStart(8, '0');

export async function checkTerrainParity(rawArg) {
  const raw = rawArg ?? (await loadSim());
  const lines = readFileSync(FIXTURE, 'utf8')
    .split('\n')
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith('#'));

  if (lines.length < 30) {
    console.error(`check-terrain-parity: expected >= 30 fixture rows, found ${lines.length}`);
    return false;
  }

  // ---- 1. Native <-> WASM bit-exact chunk hash parity ------------------------------------------
  const gens = new Map();
  const getWasmGen = (kind, seed) => {
    const key = `${kind}:${seed}`;
    let g = gens.get(key);
    if (!g) {
      g = kind === 'overworld' ? new raw.ZoneChunks(seed) : raw.ZoneChunks.new_dungeon(seed, kind === 'cave' ? 1 : 0);
      gens.set(key, g);
    }
    return g;
  };

  const overworldRows = [];
  try {
    for (const line of lines) {
      const [kind, seedStr, cxStr, czStr, want] = line.split(/\s+/);
      const seed = Number(seedStr);
      const cx = Number(cxStr);
      const cz = Number(czStr);
      const zc = getWasmGen(kind, seed);
      zc.zone_chunk(cx, cz);
      const got = hex(zc.chunk_hash_hi()) + hex(zc.chunk_hash_lo());
      if (got !== want) {
        console.error(
          `check-terrain-parity: hash mismatch on ${kind} seed=${seed} (${cx},${cz}): wasm ${got} != native ${want}`,
        );
        return false;
      }
      if (kind === 'overworld') overworldRows.push({ seed, cx, cz });
    }
    console.log(`check-terrain-parity: ${lines.length} chunk hashes equal native`);

    // ---- 2. WASM <-> Pencil look demo terrain (`packages/renderer-three/src/pencil/vendor`) -----
    const { createWorldGen } = await import(pathToFileURL(VENDOR_WORLDGEN).href);
    const jsGens = new Map();
    const getJsGen = (seed) => {
      let g = jsGens.get(seed);
      if (!g) {
        g = createWorldGen(seed);
        jsGens.set(seed, g);
      }
      return g;
    };

    let maxHeightErr = 0;
    let maxColorErr = 0;
    let maxMatErr = 0;
    let biomePixels = 0;
    let biomeMatches = 0;
    let totalPropsChecked = 0;

    for (const { seed, cx, cz } of overworldRows) {
      const zc = getWasmGen('overworld', seed);
      const propCount = zc.zone_chunk(cx, cz);
      const mem = raw.wasm_memory().buffer;
      const wHeight = new Float32Array(mem, zc.height_ptr(), 32 * 32 * 4);
      const wColor = new Uint8Array(mem, zc.color_ptr(), 32 * 32 * 4);
      const wMat = new Uint8Array(mem, zc.mat_ptr(), 32 * 32 * 4);
      const wPropsB = new Uint8Array(mem, zc.props_b_ptr(), 8 * 8 * 4);
      const wBiome = new Uint8Array(mem, zc.biome_ptr(), 32 * 32);
      const wProps = new Float32Array(mem, zc.props_ptr(), propCount * 8);

      const ref = getJsGen(seed).generateChunk(cx, cz);

      if (Math.abs(zc.min_h() - ref.minH) > 0.02 || Math.abs(zc.max_h() - ref.maxH) > 0.02) {
        console.error(
          `check-terrain-parity: minH/maxH mismatch at (${cx},${cz}): wasm [${zc.min_h()}, ${zc.max_h()}] vs pencil [${ref.minH}, ${ref.maxH}]`,
        );
        return false;
      }

      for (let i = 0; i < wHeight.length; i++) {
        const d = Math.abs(wHeight[i] - ref.height[i]);
        if (d > maxHeightErr) maxHeightErr = d;
        if (d > 0.02) {
          console.error(
            `check-terrain-parity: height[${i}] diff ${d} at (${cx},${cz}): wasm ${wHeight[i]} vs pencil ${ref.height[i]}`,
          );
          return false;
        }
      }

      for (let i = 0; i < wColor.length; i++) {
        const dc = Math.abs(wColor[i] - ref.color[i]);
        const dm = Math.abs(wMat[i] - ref.mat[i]);
        if (dc > maxColorErr) maxColorErr = dc;
        if (dm > maxMatErr) maxMatErr = dm;
        if (dc > 2 || dm > 2) {
          console.error(`check-terrain-parity: rgba/mat diff at (${cx},${cz})[${i}]: color diff=${dc}, mat diff=${dm}`);
          return false;
        }
      }

      for (let i = 0; i < wBiome.length; i++) {
        biomePixels++;
        if (wBiome[i] === ref.biome[i]) biomeMatches++;
      }

      if (propCount !== ref.props.length) {
        console.error(
          `check-terrain-parity: prop count mismatch at (${cx},${cz}): wasm ${propCount} vs pencil ${ref.props.length}`,
        );
        return false;
      }

      for (let i = 0; i < propCount; i++) {
        const o = i * 8;
        const rp = ref.props[i];
        const wantCollide = rp.def.collide * rp.scale;
        if (
          wProps[o] !== rp.type ||
          Math.abs(wProps[o + 1] - rp.x) > 0.01 ||
          Math.abs(wProps[o + 2] - rp.y) > 0.01 ||
          Math.abs(wProps[o + 3] - rp.z) > 0.01 ||
          Math.abs(wProps[o + 4] - rp.scale) > 0.005 ||
          Math.abs(wProps[o + 5] - rp.rot) > 0.005 ||
          Math.abs(wProps[o + 7] - wantCollide) > 0.005
        ) {
          console.error(`check-terrain-parity: prop[${i}] mismatch at (${cx},${cz})`);
          return false;
        }
        totalPropsChecked++;
      }

      for (let i = 0; i < wPropsB.length; i += 4) {
        if (wPropsB[i + 3] !== ref.propsB[i + 3]) {
          console.error(`check-terrain-parity: prop palette mismatch at (${cx},${cz}) cell ${i / 4}`);
          return false;
        }
      }
    }

    const biomePct = ((biomeMatches / biomePixels) * 100).toFixed(3);
    if (biomeMatches / biomePixels < 0.999) {
      console.error(`check-terrain-parity: biome agreement ${biomePct}% below 99.9%`);
      return false;
    }

    console.log(
      `check-terrain-parity: ${overworldRows.length} overworld chunks match pencil demo ` +
        `(max |dh|=${maxHeightErr.toExponential(2)}, max |dColor|=${maxColorErr}, max |dMat|=${maxMatErr}, ` +
        `biome=${biomePct}%, ${totalPropsChecked} props matched)`,
    );
    return true;
  } finally {
    for (const g of gens.values()) g.free();
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const ok = await checkTerrainParity();
  process.exit(ok ? 0 : 1);
}
