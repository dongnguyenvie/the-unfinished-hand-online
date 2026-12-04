// What `pnpm strokes:bench --sheets=<dir>` shows: each scene with the old strokes and the new (docs/decisions.md "The new
// strokes are on every figure"). `marched`: from the page where no figure is a mesh, as on iPhones and iPads.
const STYLES = [
  ['old', 'before'],
  ['new', 'after'],
];
const FAR = [6, 7, 8, 9.5, 11, 13, 15.5, 18, 20];

/** A scene in both styles, one above the other. */
const pair = (scene, title, o = {}, sheet = {}) => ({
  title,
  columns: sheet.columns ?? 2,
  ...sheet,
  cells: STYLES.map(([style, label]) => ({ style, scene, label, o: { w: 1280, h: 720, ...o } })),
});

/** One figure at distances between 6 and 20 m, the same size of cut-out at each. */
const distances = (who, o = {}) =>
  STYLES.flatMap(([style, label]) =>
    FAR.map((distance) => ({
      style,
      scene: 'one',
      label: `${label}, ${distance} m`,
      o: { w: 1280, h: 800, who: [who], distance, pitch: 0.6, cut: 240, ...o },
    })),
  );

export const SHEETS = {
  town: pair('townsfolk', 'Town, play distance'),
  'town-night': pair('townsfolk', 'Town by night, play distance', { hour: 23 }),
  gear: pair('geared', 'Worn gear, play distance', {}),
  'gear-close': pair('geared', 'Worn gear, close', { distance: 5.5, pitch: 0.4, count: 12, apart: 1.1 }),
  field: pair('monsters', 'Field with monsters, play distance'),
  'field-night': pair('monsters', 'Field with monsters by night', { hour: 23 }),
  'field-close': pair('monsters', 'Monsters, 8 m', { distance: 8, pitch: 0.5, count: 12 }),
  boss: pair('boss', 'A boss, close'),
  'boss-play': pair('boss', 'A boss, play distance', { distance: 15.5, pitch: 0.8 }),
  'boss-night': pair('boss', 'A boss by night', { hour: 23 }),
  far: {
    title: 'A townsman, a hog and a hound from 6 to 20 m',
    columns: FAR.length,
    cells: ['humanoid', 'bristlehog', 'charcoal_hound'].flatMap((w) => distances(w)),
  },
  walk: {
    title: 'A walk, 4 frames apart',
    columns: 8,
    cells: ['humanoid', 'bristlehog'].flatMap((who) =>
      STYLES.map(([style, label]) => ({
        style,
        scene: 'one',
        label,
        o: { w: 1280, h: 800, who: [who], distance: 8, pitch: 0.5, cut: 240, strip: 8, pose: { move: 1 } },
      })),
    ),
  },
  'iphone-town': { marched: true, ...pair('townsfolk', 'Town, every figure raymarched (iPhone, iPad)') },
  'iphone-field': { marched: true, ...pair('marched', 'Monsters, every figure raymarched (iPhone, iPad)') },
  'iphone-gear': {
    marched: true,
    ...pair('geared', 'Worn gear on raymarched heroes, close', { distance: 5.5, pitch: 0.4, count: 12, apart: 1.1 }),
  },
  'iphone-boss': { marched: true, ...pair('boss-marched', 'A raymarched boss, close') },
  'iphone-far': {
    marched: true,
    title: 'Raymarched: a hero, a cragling and an inkwell from 6 to 20 m',
    columns: FAR.length,
    cells: ['humanoid', 'cragling', 'inkwell'].flatMap((w) => distances(w)),
  },
  'iphone-walk': {
    marched: true,
    title: 'Raymarched: a walk, 4 frames apart',
    columns: 8,
    cells: ['humanoid', 'bristlehog'].flatMap((who) =>
      STYLES.map(([style, label]) => ({
        style,
        scene: 'one',
        label,
        o: { w: 1280, h: 800, who: [who], distance: 8, pitch: 0.5, cut: 240, strip: 8, pose: { move: 1 } },
      })),
    ),
  },
  'world-town': pair('world-town', 'The world: the town'),
  'world-field': pair('world-field', 'The world: a field'),
  'world-forest': pair('world-forest', 'The world: a forest'),
  'world-night': pair('world-town', 'The world: the town by night', { hour: 23 }),
};
