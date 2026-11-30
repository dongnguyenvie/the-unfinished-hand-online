// The music and ambience of each of our places (docs/audio.md): the reference's six lands, ours beside them, calmer
// towns, a darker, minor variant underground and a driven one while a boss is fought. Every scape is built once, so
// asking again allocates nothing and a change of place is a change of object.
import { BIOME_SOUND, type Scape } from './vendor/audio';

/** The pencil world's biomes (`renderer-three/src/pencil/vendor/world/biomes.js`). */
const LANDS: Readonly<Record<string, Scape>> = {
  ...BIOME_SOUND,
  wheat: { shift: 3, violin: 1, space: 1, wind: 0.9, birds: 0.9, crickets: 1.4 },
  marsh: { shift: -4, violin: 0.7, space: 1.4, wind: 0.5, birds: 0.5, crickets: 1.6, drips: 0.25 },
  frost: { shift: -1, violin: 1.1, space: 1.6, wind: 1.2, birds: 0.15, crickets: 0, density: 0.8 },
  heath: { shift: 4, violin: 1.3, space: 1.2, wind: 1, birds: 0.6, crickets: 0.9 },
  capwood: { shift: -6, violin: 0.8, space: 1.3, wind: 0.45, birds: 0.3, crickets: 1, drips: 0.4 },
  birchwood: { shift: 1, violin: 1.1, space: 1, wind: 0.7, birds: 1.2, crickets: 0.7 },
  cinder: { shift: -7, violin: 0.6, space: 1.5, wind: 1.1, birds: 0, crickets: 0.1, density: 0.8, rumble: 0.35 },
};

const deep = (over: Partial<Scape>): Scape => ({
  shift: 0,
  violin: 0.9,
  space: 1.3,
  wind: 0.3,
  birds: 0,
  crickets: 0,
  mood: 'deep',
  drips: 1,
  rumble: 0.45,
  water: 0,
  ...over,
});

/** Places that are not part of the overworld, by the instance key's prefix (`ZoneKey::parse`). */
const INSIDE: Readonly<Record<string, Scape>> = {
  dg: deep({}),
  rd: deep({ shift: -5, violin: 1.3, rumble: 0.7, drips: 0.5 }),
  rf: deep({ shift: -6, violin: 1.4, space: 0.7, density: 1.25, rumble: 0.8, drips: 0, wind: 0.6, drums: 0.5 }),
  lr: deep({ shift: -4, violin: 1.4, rumble: 0.75, drips: 0.4 }),
  ev: deep({ shift: -2, violin: 1.2, drips: 0.3 }),
  jail: deep({ shift: -3, violin: 0.3, space: 2, density: 0.6, gain: 0.7 }),
};

/** A boss fought indoors, and one under the open sky (world, zone and story bosses). */
const BOSS = deep({ mood: 'battle', violin: 1.5, space: 0.3, density: 1.1, drips: 0, rumble: 0.5, drums: 1 });
const WORLD_BOSS = deep({
  mood: 'battle',
  shift: -2,
  violin: 1.8,
  space: 0.25,
  density: 1.25,
  drips: 0,
  rumble: 0.7,
  wind: 0.9,
  drums: 1.3,
});

/** The theme while a boss is fought in a zone of `prefix`. */
export const bossScape = (prefix: string): Scape => (prefix === 'ow' ? WORLD_BOSS : BOSS);

/** The title: soft piano and violin, hardly any weather. */
export const TITLE_SCAPE: Scape = {
  shift: 0,
  violin: 1.2,
  space: 1,
  wind: 0.25,
  birds: 0.35,
  crickets: 0,
  density: 0.85,
  gain: 0.75,
  water: 0,
};

/** The scape of a town in each land: quieter music, less weather. */
const TOWNS: Readonly<Record<string, Scape>> = Object.fromEntries(
  Object.entries(LANDS).map(([id, land]) => [
    id,
    {
      ...land,
      violin: land.violin * 0.7,
      wind: land.wind * 0.55,
      birds: land.birds * 0.8,
      density: (land.density ?? 1) * 0.75,
      gain: 0.8,
      rumble: 0,
      drips: 0,
    },
  ]),
);

/** The instance-key prefix of a zone (`ow`, `dg`, `rf`, `jail`, ...). A weekly rift (`wr`) sounds as any rift. */
export const zonePrefix = (zoneKey: string): string => {
  const prefix = zoneKey.split(':')[0] ?? '';
  return prefix === 'wr' ? 'rf' : prefix;
};

/** The scape at a spot of a zone: `prefix` from `zonePrefix`, the pencil biome there, and whether it is in a town. */
export function scapeFor(prefix: string, biome: string, town: boolean): Scape {
  const inside = INSIDE[prefix];
  if (inside) return inside;
  return (town ? TOWNS[biome] : LANDS[biome]) ?? (LANDS.meadow as Scape);
}

/** A name for the debug kit: which table a scape came from. */
export function scapeName(scape: Scape | null): string {
  if (!scape) return '';
  if (scape === TITLE_SCAPE) return 'title';
  if (scape === BOSS) return 'boss';
  if (scape === WORLD_BOSS) return 'boss:world';
  for (const [prefix, s] of Object.entries(INSIDE)) if (s === scape) return prefix;
  for (const [id, s] of Object.entries(TOWNS)) if (s === scape) return `town:${id}`;
  for (const [id, s] of Object.entries(LANDS)) if (s === scape) return id;
  return '?';
}
