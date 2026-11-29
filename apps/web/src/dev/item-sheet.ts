// The item sheet (docs/content/items-sheet.png): every item base at every tier, every unique and set piece, as the
// gear pass draws its mesh and as the HUD draws its icon, plus figures wearing them. Not part of the game's build:
// `node apps/web/tools/item-sheet.mjs` serves item-sheet.html and screenshots it with headless Chrome.
import { content } from '@repo/contract';
import { CLASS_LOOKS, decodePiece, NO_PIECE, rarityClass } from '@repo/renderer-three/pencil';
import { GearPass } from '../../../../packages/renderer-three/src/pencil/gear/pass';
import { createContext } from '../../../../packages/renderer-three/src/pencil/vendor/gfx/gl.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/archetypes/humanoid.js';
import '../../../../packages/renderer-three/src/pencil/vendor/gfx/glsl/common.js';
import {
  EntityPass,
  INSTANCE_FLOATS,
} from '../../../../packages/renderer-three/src/pencil/vendor/gfx/passes/entities.js';
import text from '../../../../content/gen/text/en.json';
import { itemIcon } from '../features/world/icons';

const words = text as Record<string, string>;
const params = new URLSearchParams(location.search);
const page = document.getElementById('sheet') as HTMLDivElement;
const status = document.getElementById('status') as HTMLDivElement;

interface Figure {
  box: HTMLElement;
  archetype: string;
  extra: number;
  spare: number;
  yaw: number;
  /** A figure's outfit row, 0 for the class kit. */
  outfit?: number;
  /** World height the box shows, and the height at its middle. */
  span: number;
  mid: number;
  colors: readonly (readonly [number, number, number])[];
}

const figures: Figure[] = [];
const canvas = document.getElementById('gl') as HTMLCanvasElement;

function el(parent: HTMLElement, cls: string, html = ''): HTMLDivElement {
  const d = document.createElement('div');
  d.className = cls;
  d.innerHTML = html;
  parent.append(d);
  return d;
}

const WHITE = [
  [1, 1, 1],
  [1, 1, 1],
  [1, 1, 1],
] as const;

function main(): void {
  // The first request sets the context's attributes: transparent, unlike the game's, so the page shows through.
  canvas.getContext('webgl2', { alpha: true, antialias: false, preserveDrawingBuffer: true });
  const { gl } = createContext(canvas) as { gl: WebGL2RenderingContext };
  const gear = new GearPass(gl);
  const pass = new EntityPass(gl);

  const item = (box: HTMLElement, base: number, unique: number, tier: number, rarity: number): void => {
    figures.push({
      box,
      archetype: 'gear_item',
      extra: gear.look({ base, unique, tier }),
      spare: rarityClass(rarity, unique),
      yaw: 0.28,
      span: 1.12,
      mid: 0.5,
      colors: WHITE,
    });
  };

  const section = (title: string, cls: string): HTMLDivElement => {
    el(page, 'title', title);
    return el(page, cls);
  };

  const only = params.get('only');

  // ---- Figures wearing gear --------------------------------------------------------------------------------------
  if (!only || only === 'worn') {
    const grid = section(
      'Worn on the figure: class kit, then Rough to Inkbound gear, then the sets (Tamer and Glossator have none)',
      'heroes',
    );
    const baseId = content.ITEM_BASE as Readonly<Record<string, number>>;
    const uniqueId = content.UNIQUE as Readonly<Record<string, number>>;
    const piece = (key: string, tier: number, rarity: number): number => {
      const u = uniqueId[key];
      return u !== undefined
        ? u | 0x200 | (tier << 10) | (4 << 13)
        : (baseId[key] as number) | (tier << 10) | (rarity << 13);
    };
    const N = NO_PIECE;
    const outfits: Record<string, string[][]> = {
      warden: [
        ['sword', 'shield', 'cap', 'jerkin', 'gloves', 'breeches', 'boots'],
        ['axe', 'kite_board', 'helm_', 'needle_mail', 'gloves', 'weir_greaves', 'boots'],
        ['mace', 'shield', 'umber_casque', 'needle_mail', 'kiln_gauntlets', 'weir_greaves', 'boots'],
        ['greatsword', '', 'umber_casque', 'bark_plate', 'kiln_gauntlets', 'weir_greaves', 'boots'],
        ['greataxe', '', 'umber_casque', 'bark_plate', 'kiln_gauntlets', 'weir_greaves', 'boots'],
        ['sword', 'sepia_gate', 'sepia_casque', 'needle_mail', 'sepia_grips', 'weir_greaves', 'boots'],
      ],
      emberwright: [
        ['staff', '', 'hood', 'robe', 'wraps_', 'breeches', 'boots'],
        ['loaded_brush', '', 'fisher_cap', 'studio_smock', 'gloves', 'gill_kilt', 'tide_sandals'],
        ['eel_lantern', '', 'brim_hat', 'robe', 'gloves', 'gill_kilt', 'tide_sandals'],
        ['lark_quill', 'brine_inkpot', 'thorn_circlet', 'robe', 'gloves', 'breeches', 'boots'],
        ['fir_bough', '', 'brim_hat', 'robe', 'gloves', 'breeches', 'boots'],
        ['slate_stick', 'focus', 'slate_hood', 'slate_robe', 'gloves', 'breeches', 'boots'],
      ],
      strider: [
        ['shortbow', 'quiver', 'hood', 'jerkin', 'gloves', 'breeches', 'boots'],
        ['straw_longbow', 'quiver', 'brim_hat', 'jerkin', 'gloves', 'breeches', 'tide_sandals'],
        ['hog_recurve', 'map_tube', 'fisher_cap', 'needle_mail', 'gloves', 'weir_greaves', 'boots'],
        ['dagger', '', 'thorn_circlet', 'studio_smock', 'kiln_gauntlets', 'gill_kilt', 'boots'],
        ['engravers_burin', '', 'umber_casque', 'jerkin', 'gloves', 'breeches', 'boots'],
        ['shortbow', 'graphite_case', 'graphite_brim', 'road_coat', 'graphite_wraps', 'breeches', 'road_sandals'],
      ],
    };
    // The Tamer's own two bases, then dressed from the rest.
    outfits['tamer'] = [0, 1, 2, 3, 4, 5].map((i) => [
      'rawhide_lash',
      'bone_whistle',
      ['cap', 'brim_hat', 'hood', 'fisher_cap', 'thorn_circlet', 'brim_hat'][i] as string,
      i < 3 ? 'jerkin' : 'needle_mail',
      'gloves',
      'breeches',
      'boots',
    ]);
    outfits['glossator'] = [0, 1, 2, 3, 4, 5].map((i) => [
      i < 3 ? 'quill' : 'wand',
      i < 3 ? 'inkwell' : 'focus',
      ['hood', 'slate_hood', 'thorn_circlet', 'brim_hat', 'cap', 'hood'][i] as string,
      i < 3 ? 'robe' : 'studio_smock',
      'gloves',
      'breeches',
      'boots',
    ]);
    let row = 1;
    for (const [cls, list] of Object.entries(outfits)) {
      const look = CLASS_LOOKS[cls]!;
      for (const [i, keys] of [null, ...list].entries()) {
        const box = el(grid, 'hero');
        let outfit = 0;
        let label = `${cls}: class kit`;
        if (keys) {
          const tier = Math.min(4, i - 1);
          const rarity = Math.min(3, i - 1);
          const pieces = keys.map((k) => {
            const key = k === 'helm_' ? 'umber_casque' : k === 'wraps_' ? 'gloves' : k;
            return key && (baseId[key] !== undefined || uniqueId[key] !== undefined) ? piece(key, tier, rarity) : N;
          });
          outfit = gear.outfit(row++, pieces);
          label =
            i === 6 && cls !== 'tamer' && cls !== 'glossator'
              ? `${cls}: set pieces`
              : `${cls}: tier ${tier + 1}, ${content.ITEM_BASE_KEYS[decodePiece(pieces[0]!)!.base] ?? ''}`;
        }
        el(box, 'label', label);
        // The humanoid's gear flags of the class kit, as the zone sets them (mmo-zone.ts `classKitGear`).
        const kit = look.kit === 0 ? 1 : look.kit === 2 ? 2 : look.kit === 3 ? 4 : 0;
        figures.push({
          box,
          archetype: 'humanoid',
          extra: look.kit,
          spare: kit + gear.bodyBits(outfit),
          outfit,
          yaw: 0.45,
          span: 2.5,
          mid: 0.84,
          colors: look.pencils,
        });
      }
    }
  }

  // ---- Rarity ----------------------------------------------------------------------------------------------------
  if (!only || only === 'rarity') {
    const grid = section('Rarity: common, magic, rare, legendary (accent pencil, line weight, hatching)', 'rarity');
    for (const key of ['sword', 'kite_board', 'umber_casque', 'shortbow', 'staff']) {
      const base = (content.ITEM_BASE as Readonly<Record<string, number>>)[key] as number;
      for (let rarity = 0; rarity < 4; rarity++) {
        const cell = el(grid, 'cell');
        item(el(cell, 'mesh'), base, -1, 2, rarity);
        el(cell, 'icon', itemIcon({ base, unique: -1, tier: 2 }, rarity));
      }
    }
  }

  // ---- Every base at every tier ----------------------------------------------------------------------------------
  if (!only || only === 'bases') {
    const grid = section(`Every base (${content.ITEM_BASE_KEYS.length}) at tiers 1 to 5: mesh above icon`, 'bases');
    content.ITEM_BASE_KEYS.forEach((key, base) => {
      const row = el(grid, 'row');
      el(row, 'name', words[`item_base.${key}.name`] ?? key);
      for (let tier = 0; tier < 5; tier++) {
        const cell = el(row, 'cell');
        const rarity = Math.min(3, tier);
        item(el(cell, 'mesh'), base, -1, tier, rarity);
        el(cell, 'icon', itemIcon({ base, unique: -1, tier }, rarity));
      }
    });
  }

  // ---- Uniques and set pieces -------------------------------------------------------------------------------------
  if (!only || only === 'uniques') {
    const grid = section(`Uniques and set pieces (${content.UNIQUE_KEYS.length})`, 'uniques');
    content.UNIQUE_KEYS.forEach((key, unique) => {
      const art = content.UNIQUE_ART[unique]!;
      const cell = el(grid, 'cell wide');
      item(el(cell, 'mesh'), art.base, unique, 2, 4);
      el(cell, 'icon', itemIcon({ base: art.base, unique, tier: 2 }, 4));
      const set = art.set >= 0 ? (words[`item_set.${content.ITEM_SET_KEYS[art.set]}.name`] ?? '') : '';
      el(cell, 'label', `${words[`unique.${key}.name`] ?? key}${set ? `<br><i>${set}</i>` : ''}`);
    });
  }

  render(gl, pass, gear);
}

const SUN = [0.37, 0.82, 0.43];

function render(gl: WebGL2RenderingContext, pass: InstanceType<typeof EntityPass>, gear: GearPass): void {
  const dpr = window.devicePixelRatio || 1;
  const width = document.documentElement.scrollWidth;
  const height = document.documentElement.scrollHeight;
  canvas.style.width = `${width}px`;
  canvas.style.height = `${height}px`;
  canvas.width = Math.round(width * dpr);
  canvas.height = Math.round(height * dpr);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.disable(gl.SCISSOR_TEST);
  gl.clearColor(0, 0, 0, 0);
  gl.clear(gl.COLOR_BUFFER_BIT);
  const data = new Float32Array(INSTANCE_FLOATS);
  const batch = { data, count: 1 };
  const zeros4 = new Float32Array(8 * 4);
  const zeros3 = new Float32Array(8 * 3);
  const leaves = new Float32Array(6 * 3).fill(0.5);
  for (const f of figures) {
    const r = f.box.getBoundingClientRect();
    const w = Math.round(r.width * dpr);
    const h = Math.round(r.height * dpr);
    const x = Math.round((r.left + window.scrollX) * dpr);
    const y = canvas.height - Math.round((r.top + window.scrollY) * dpr) - h;
    const aspect = w / h;
    const tanY = Math.tan((14 * Math.PI) / 360);
    const dist = f.span / 2 / tanY;
    // A camera on +z looking back, as column-major projection times view.
    const near = 0.1;
    const far = 200;
    const fx = 1 / (tanY * aspect);
    const fy = 1 / tanY;
    const a = (far + near) / (near - far);
    const b = (2 * far * near) / (near - far);
    const viewProj = new Float32Array([fx, 0, 0, 0, 0, fy, 0, 0, 0, 0, a, -1, 0, -fy * f.mid, b - a * dist, dist]);
    const camera = {
      viewProj,
      tan: [tanY * aspect, tanY],
      pos: [0, f.mid, dist],
      right: [1, 0, 0],
      up: [0, 1, 0],
      fwd: [0, 0, -1],
    };
    data.set([0, 0, 0, 1, f.yaw, 0, 0, 0, 0.3, 0, 1, 0]);
    const c = f.colors;
    data.set([...c[0]!, 0, ...c[1]!, f.extra, ...c[2]!, f.spare], 12);
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(x, y, w, h);
    const target = {
      height: h,
      bind: () => {
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(x, y, w, h);
      },
    };
    // The same path as the game: a figure is raymarched, its gear and a lone item are the gear pass's meshes.
    const item = f.archetype === 'gear_item';
    gear.begin();
    if (item) gear.alone(f.extra, f.spare, data, 0);
    else if (f.outfit) gear.wear(f.outfit, data, 0);
    pass.render(
      target as never,
      { camera, far, timeTwos: 0, gear } as never,
      new Map(item ? [] : [[f.archetype, batch]]) as never,
      (p: { set(name: string, value: unknown): unknown }) => {
        p.set('uCamPos', camera.pos);
        p.set('uCamRight', camera.right);
        p.set('uCamUp', camera.up);
        p.set('uCamFwd', camera.fwd);
        p.set('uTanFov', camera.tan);
        p.set('uFocus', [0, f.mid, 0]);
        p.set('uReveal', [0, 0, 0, 0]);
        p.set('uSunDir', SUN);
        p.set('uSunDisk', SUN);
        p.set('uMoonDisk', SUN);
        p.set('uNight', 0);
        p.set('uGold', 0);
        p.set('uCloud', 0);
        p.set('uWind', [0, 0]);
        p.set('uRockCol', [0.6, 0.55, 0.5]);
        p.set('uLeafPal', leaves);
        p.set('uLightPos', zeros4);
        p.set('uLightCol', zeros3);
        p.set('uLightCount', 0);
        p.set('uPencil', [(2 * tanY) / h, 4.6 * dpr, 0, dpr]);
        p.set('uPaperAnchor', [0, 0, 0]);
        p.set('uPaperRight', camera.right);
        p.set('uPaperUp', camera.up);
        p.set('uPaperFwd', camera.fwd);
        p.set('uPaperRightB', camera.right);
        p.set('uPaperUpB', camera.up);
        p.set('uPaperFwdB', camera.fwd);
        p.set('uPaperMix', 0);
      },
    );
  }
  const err = gl.getError();
  status.textContent = err ? `GL error 0x${err.toString(16)}` : `drawn ${figures.length} figures`;
}

try {
  main();
} catch (e) {
  status.textContent = String(e instanceof Error ? e.message : e).slice(0, 4000);
  status.style.color = '#b00';
}
