// What each of hero-sheet.mjs' sheets shows.
/* global window -- the callbacks handed to the page run in it */
const STYLES = ['classic', 'new'];
const NAME = { classic: 'Classic', new: 'New' };
const CLASSES = {
  Warden: { kit: 0, gear: 1 },
  Emberwright: { kit: 2 },
  Strider: { kit: 3, gear: 4 },
  Tamer: { kit: 6 },
  Glossator: { kit: 5 },
};
// A clear field (the compare harness's turntable spot) and the town square.
const FIELD = [-30.5, 60.5];
const PLACES = { town: [3, 14], field: FIELD };
const ALT = [
  [96, 150, 110],
  [226, 176, 52],
  [66, 52, 60],
];
const ALT2 = [
  [84, 108, 156],
  [224, 112, 128],
  [232, 168, 72],
];
// Worn items: weapon, offhand, helm, chest, gloves, legs, boots.
const LIGHT = ['fisher_cap', 'jerkin', 'gloves', 'breeches', 'boots'];
const ROBE = ['hood', 'robe', 'gloves', 'breeches', 'tide_sandals'];
const MAIL = ['umber_casque', 'needle_mail', 'kiln_gauntlets', 'weir_greaves', 'boots'];
const PLATE = ['umber_casque', 'bark_plate', 'kiln_gauntlets', 'weir_greaves', 'boots'];
const HANDS = {
  Warden: [
    ['sword', 'shield'],
    ['greatsword', null],
    ['mace', 'kite_board'],
  ],
  Emberwright: [
    ['staff', null],
    ['wand', 'focus'],
    ['eel_lantern', null],
  ],
  Strider: [
    ['shortbow', 'quiver'],
    ['dagger', null],
    ['straw_longbow', 'quiver'],
  ],
  Tamer: [
    ['rawhide_lash', 'bone_whistle'],
    ['axe', null],
    ['rawhide_lash', null],
  ],
  Glossator: [
    ['quill', 'inkwell'],
    ['lark_quill', 'inkwell'],
    ['chalk_wand', 'brine_inkpot'],
  ],
};
const SETS = (cls) => [
  { name: 'worn at the start', tier: 0, rarity: 0, wear: [...HANDS[cls][0], null, 'jerkin', null, null, 'boots'] },
  {
    name: 'light',
    tier: 1,
    rarity: 1,
    wear: [...HANDS[cls][0], ...(cls === 'Emberwright' || cls === 'Glossator' ? ROBE : LIGHT)],
  },
  { name: 'mail +5', tier: 2, rarity: 2, up: 5, wear: [...HANDS[cls][1], ...MAIL] },
  { name: 'plate +7', tier: 4, rarity: 3, up: 7, wear: [...HANDS[cls][2], ...PLATE] },
];
const ODD = [
  {
    name: 'hat, smock, kilt',
    wear: ['sabre', null, 'brim_hat', 'studio_smock', 'gloves', 'gill_kilt', 'tide_sandals'],
  },
  {
    name: 'circlet, plating',
    wear: ['leaf_blade', 'gate_shutter', 'thorn_circlet', 'plating', 'kiln_gauntlets', 'breeches', 'boots'],
  },
];
const POSES = [
  { name: 'idle', fig: {} },
  { name: 'walk', fig: { move: 0.6, walk: 1.2 }, yaw: 1.3 },
  { name: 'run', fig: { move: 1, walk: 1.5 }, yaw: 1.3 },
  { name: 'run back', fig: { move: 1, walk: 1.5, way: Math.PI }, yaw: 1.0 },
  { name: 'run aside', fig: { move: 1, walk: 1.5, way: Math.PI / 2 } },
  { name: 'swing, wind-up', fig: { action: 1, actionT: 0.22 } },
  { name: 'swing, cut', fig: { action: 1, actionT: 0.46 } },
  { name: 'cast', fig: { action: 2, actionT: 0.55 } },
  { name: 'bow', fig: { action: 5, actionT: 0.45 }, yaw: 1.0 },
  { name: 'hit', fig: { action: 3, actionT: 0.2 } },
  { name: 'lunge', fig: { action: 4, actionT: 0.5 }, yaw: 1.3 },
];
const HAIR = ['classic', 'crop', 'long', 'topknot', 'braids', 'curls', 'shaved', 'bob'];
const FACES = ['cheerful', 'determined', 'squint', 'grin', 'worried', 'wonder'];
const CLOAKS = ['none', 'short', 'long', 'ragged', 'house'];

const close = (fig, o = {}) => ({
  w: 460,
  h: 560,
  at: FIELD,
  look: [0, 0],
  yaw: 0,
  pitch: 0.3,
  distance: 3.7,
  aim: 0.78,
  figs: [{ x: 0, z: 0, ...fig }],
  ...o,
});
const face = (fig) => close(fig, { w: 300, h: 300, distance: 2.1, aim: 1.2, pitch: 0.1 });

export const SHEETS = {
  classes: {
    async run({ shot, compose }) {
      const cells = [];
      for (const style of STYLES)
        for (const [cls, c] of Object.entries(CLASSES))
          for (const [v, yaw] of [
            ['', 0.35],
            [' back', 3.4],
          ])
            cells.push({ label: `${NAME[style]} ${cls}${v}`, url: await shot(close({ style, yaw, ...c })) });
      await compose('a-classes.png', { title: 'The five classes, nothing worn', cells, columns: 10, scale: 0.6 });
    },
  },
  looks: {
    async run({ shot, compose }) {
      const cells = [];
      for (const [i, name] of HAIR.entries())
        for (const yaw of [0.4, 1.7, 3.4])
          cells.push({
            label: `${name}`,
            url: await shot(
              close(
                { style: 'new', yaw, kit: 0, gear: 0, hair: i, colors: i % 2 ? ALT2 : undefined },
                { w: 300, h: 330, distance: 2.3, aim: 1.05, pitch: 0.18 },
              ),
            ),
          });
      await compose('a-hair.png', { title: 'Hair styles', cells, columns: 12, scale: 0.75 });
      const under = [];
      for (const [cls, o] of [
        ['Glossator', { kit: 5 }],
        ['Tamer', { kit: 6 }],
        ['Strider', { kit: 3 }],
        ['Warden', { kit: 0, tier: 1, rarity: 1, wear: ['sword', null, ...MAIL] }],
      ])
        for (const [i, name] of HAIR.entries())
          under.push({
            label: `${cls}: ${name}`,
            url: await shot(
              close(
                { style: 'new', yaw: 2.2 - (i % 2) * 1.5, hair: i, ...o },
                { w: 300, h: 330, distance: 2.3, aim: 1.05, pitch: 0.18 },
              ),
            ),
          });
      await compose('a-hair-under-hats.png', { title: 'Hair under hats', cells: under, columns: 8, scale: 0.75 });
      const faces = [];
      for (const style of STYLES)
        for (const [i, name] of FACES.entries())
          faces.push({
            label: `${NAME[style]}: ${name}`,
            url: await shot(face({ style, yaw: 0.2, kit: 0, gear: 0, face: i, seed: i / 6 })),
          });
      await compose('a-faces.png', { title: 'Faces', cells: faces, columns: 6 });
      const cloaks = [];
      for (const [i, name] of CLOAKS.entries())
        for (const [v, f] of [
          ['', { yaw: 2.9 }],
          [', run', { yaw: 2.4, move: 1, walk: 1.5 }],
        ])
          cloaks.push({
            label: `${name}${v}`,
            url: await shot(
              close({ style: 'new', kit: i % 2 ? 2 : 0, gear: 1, cloak: i, colors: i % 2 ? undefined : ALT, ...f }),
            ),
          });
      await compose('a-cloaks.png', { title: 'Cloaks', cells: cloaks, columns: 10, scale: 0.6 });
    },
  },
  play: {
    async run({ shot, compose }) {
      for (const [place, at] of Object.entries(PLACES)) {
        const cells = [];
        for (const style of STYLES) {
          const figs = Object.values(CLASSES).flatMap((c, i) => [
            { style, x: (i - 2) * 1.7, z: 0.4, yaw: 0.6 + i, ...c },
            { style, x: (i - 2) * 1.7 + 0.5, z: 2.4, yaw: 2.2 - i, move: 1, walk: 1.5 + i, ...c },
            {
              style,
              x: (i - 2) * 1.7,
              z: -1.7,
              yaw: -0.4 + i * 0.4,
              ...c,
              ...SETS(Object.keys(CLASSES)[i])[1 + (i % 3)],
            },
          ]);
          cells.push({
            label: NAME[style],
            url: await shot({ w: 1280, h: 720, at, yaw: 0, pitch: 0.8, distance: 15.5, figs }),
          });
        }
        await compose(`b-play-${place}.png`, { title: `Play distance, ${place}`, cells, columns: 1 });
      }
    },
  },
  poses: {
    async run({ shot, compose }) {
      for (const [cls, c] of Object.entries(CLASSES)) {
        const cells = [];
        for (const style of STYLES)
          for (const p of POSES) {
            const bow = p.name === 'bow' && cls === 'Strider' ? SETS(cls)[0] : {};
            cells.push({
              label: `${NAME[style]}: ${p.name}`,
              url: await shot(close({ style, yaw: p.yaw ?? 0.5, ...c, ...bow, ...p.fig })),
            });
          }
        await compose(`c-poses-${cls}.png`, { title: `${cls}: poses`, cells, columns: POSES.length, scale: 0.6 });
      }
    },
  },
  gear: {
    async run({ shot, compose }) {
      for (const [cls, c] of Object.entries(CLASSES)) {
        const cells = [];
        for (const style of STYLES)
          for (const set of SETS(cls))
            for (const yaw of [0.45, 3.5])
              cells.push({
                label: `${NAME[style]}: ${set.name}`,
                url: await shot(close({ style, yaw, ...c, ...set })),
              });
        await compose(`d-gear-${cls}.png`, { title: `${cls}: worn items`, cells, columns: 8, scale: 0.7 });
      }
      const cells = [];
      for (const style of STYLES)
        for (const set of ODD)
          for (const [cls, yaw] of [
            ['Warden', 0.45],
            ['Emberwright', 0.45],
            ['Tamer', 3.5],
          ])
            cells.push({
              label: `${NAME[style]} ${cls}: ${set.name}`,
              url: await shot(close({ style, yaw, tier: 2, rarity: 1, ...CLASSES[cls], ...set })),
            });
      // The Cyborg: the Warden's look, an arm cannon in place of the sword; at rest and firing.
      const cannon = { ...CLASSES.Warden, wear: ['armcannon', null, null, 'plating', null, null, null] };
      const fires = [];
      for (const style of STYLES)
        for (const [label, fig] of [
          ['at rest', {}],
          ['firing', { action: 5, actionT: 0.4 }],
        ])
          fires.push({
            label: `${NAME[style]} Cyborg ${label}`,
            url: await shot(close({ style, yaw: 0.6, tier: 2, rarity: 1, ...cannon, ...fig })),
          });
      await compose('d-gear-Cyborg.png', { title: 'Cyborg: the arm cannon', cells: fires, columns: 4, scale: 0.7 });
      await compose('d-gear-other-forms.png', { title: 'Worn items: the other forms', cells, columns: 6, scale: 0.7 });
    },
  },
  motion: {
    async run({ shot, compose }) {
      for (const [act, frames] of [
        ['run', Array.from({ length: 12 }, (_, i) => ({ move: 1, walk: (i / 12) * Math.PI * 2, yaw: 1.2 }))],
        ['swing', Array.from({ length: 12 }, (_, i) => ({ action: 1, actionT: (i + 0.5) / 12, yaw: 0.5 }))],
      ]) {
        const cells = [];
        for (const cls of ['Strider', 'Glossator'])
          for (const [i, f] of frames.entries())
            cells.push({
              label: `${cls} ${i + 1}`,
              url: await shot(close({ style: 'new', ...CLASSES[cls], ...f }, { w: 320, h: 400 })),
            });
        await compose(`e-${act}.png`, { title: `${act}, 12 steps`, cells, columns: 12, scale: 0.6 });
      }
    },
  },
  together: {
    async run({ shot, compose }) {
      const cells = [];
      for (const [place, at] of Object.entries(PLACES))
        for (const style of STYLES) {
          const list = Object.entries(CLASSES);
          const figs = [
            ...list.map(([, c], i) => ({ style, x: (i - 2) * 1.25, z: 1.1, yaw: -0.3 + i * 0.2, ...c })),
            ...list.map(([cls, c], i) => ({
              style,
              x: (i - 2) * 1.25 + 0.4,
              z: -0.7,
              yaw: 0.5 - i * 0.2,
              ...c,
              ...SETS(cls)[1 + (i % 3)],
            })),
            { style, npc: true, x: -3.6, z: 0.2, yaw: 0.4, kit: 1, gear: 2 },
            { style, npc: true, x: 3.7, z: 0.3, yaw: -0.4, kit: 1, gear: 1, colors: ALT },
            { style: 'sproutling', x: -2.4, z: 2.9, yaw: 0.3 },
            { style: 'bristlehog', x: 2.6, z: 3.2, yaw: -0.6 },
          ];
          cells.push({
            label: `${NAME[style]} heroes, ${place}`,
            url: await shot({ w: 900, h: 620, at, yaw: 0, pitch: 0.7, distance: 11, figs }),
          });
        }
      await compose('g-together.png', {
        title: 'Ten heroes (five in worn items) with townsfolk and monsters',
        cells,
        columns: 2,
      });
    },
  },
  /** Frame times: printed, no picture. */
  cost: {
    debug: true,
    async run({ page }) {
      const spec = { w: 1280, h: 720, at: FIELD, yaw: Math.PI * 0.25, pitch: 0.8, distance: 15.5, figs: [] };
      for (let round = 0; round < 3; round++)
        for (const count of [1, 40])
          for (const style of STYLES) {
            const ms = await page.evaluate(([s, n, at]) => window.__sheet.bench(s, n, 240, at), [style, count, spec]);
            console.log(`${count} ${style}: ${ms.toFixed(2)} ms`);
          }
      for (const [k, v] of Object.entries(await page.evaluate(() => window.__sheet.stats())))
        console.log(k, JSON.stringify(v));
    },
  },
};
