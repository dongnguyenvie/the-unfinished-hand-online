// The voices of the six monster families (docs/content/bosses.md), the bosses, and the cues of events, world bosses,
// rifts and great drops. Written with the vendored kit (docs/audio.md). A creature's sound is placed by the payload's
// `at`; `pitch` lowers a big one.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

export const FAMILIES = ['scrawlhorn', 'wickmoth', 'needlewife', 'rubworm', 'midge', 'mantlet'] as const;
export type Family = (typeof FAMILIES)[number];

export interface FamilyCues {
  aggro: string;
  attack: string;
  death: string;
}

/** The sound names of each family, built once: an event looks its name up and concatenates nothing. */
export const FAMILY_CUES: Readonly<Record<string, FamilyCues>> = Object.fromEntries(
  FAMILIES.map((f) => [f, { aggro: `${f}:aggro`, attack: `${f}:attack`, death: `${f}:death` }]),
);

const pitchOf = (p: SoundPayload): number => (typeof p.pitch === 'number' ? p.pitch : 1) * (0.95 + Math.random() * 0.1);

/** A voice whose pitch follows the creature. */
const voiced =
  (play: (k: Kit, p: number) => void): SoundFn =>
  (k, payload) =>
    play(k, pitchOf(payload));

/** The six families: what each says when it notices a hero, strikes and dies. */
const VOICES: Record<Family, Record<keyof FamilyCues, (k: Kit, p: number) => void>> = {
  // A charger: a snorted horn over a scratch of charcoal.
  scrawlhorn: {
    aggro(k, p) {
      const horn = { type: 'sawtooth', cutoff: 900, attack: 0.04, hold: 0.08 } as const;
      k.tone({ ...horn, freq: 130 * p, to: 138 * p, decay: 0.18, gain: 0.07 });
      k.tone({ ...horn, freq: 174 * p, to: 196 * p, at: 0.18, decay: 0.34, gain: 0.08 });
      k.noise({ freq: 900 * p, to: 2600 * p, q: 2.4, attack: 0.02, decay: 0.2, gain: 0.05 });
    },
    attack(k, p) {
      k.tone({ type: 'sawtooth', cutoff: 700, freq: 150 * p, to: 82 * p, decay: 0.22, gain: 0.09 });
      k.noise({ filter: 'lowpass', freq: 900 * p, to: 240, attack: 0.004, decay: 0.18, gain: 0.1 });
    },
    death(k, p) {
      k.tone({
        type: 'sawtooth',
        cutoff: 800,
        freq: 190 * p,
        to: 52 * p,
        glide: 0.5,
        hold: 0.06,
        decay: 0.6,
        gain: 0.09,
      });
      k.noise({ freq: 2200 * p, to: 500, q: 1.8, attack: 0.03, decay: 0.45, gain: 0.05 });
    },
  },
  // A caster: wings against paper and a wick catching.
  wickmoth: {
    aggro(k, p) {
      for (let i = 0; i < 4; i++)
        k.noise({ freq: 1900 * p, q: 3, at: i * 0.055, attack: 0.008, decay: 0.035, gain: 0.05 });
      k.tone({ freq: 820 * p, to: 1240 * p, at: 0.1, attack: 0.03, decay: 0.3, gain: 0.04 });
    },
    attack(k, p) {
      k.noise({ freq: 520 * p, to: 2700 * p, glide: 0.16, q: 0.9, attack: 0.03, decay: 0.24, gain: 0.08 });
      k.tone({ type: 'triangle', freq: 660 * p, to: 430 * p, decay: 0.2, gain: 0.045 });
    },
    death(k, p) {
      for (let i = 0; i < 5; i++)
        k.noise({ freq: 2800 - i * 420, q: 2, at: i * 0.08, attack: 0.003, decay: 0.05, gain: 0.07 - i * 0.008 });
      k.tone({ freq: 700 * p, to: 190 * p, glide: 0.45, decay: 0.55, gain: 0.05 });
    },
  },
  // A summoner: needle ticks and a thread drawn through.
  needlewife: {
    aggro(k, p) {
      for (let i = 0; i < 3; i++)
        k.tone({ type: 'square', freq: (2100 + i * 260) * p, at: i * 0.09, attack: 0.002, decay: 0.04, gain: 0.025 });
      k.tone({
        bus: 'chime',
        type: 'triangle',
        freq: 392 * p,
        to: 370 * p,
        at: 0.24,
        attack: 0.04,
        decay: 0.5,
        gain: 0.05,
      });
    },
    attack(k, p) {
      k.noise({ freq: 1300 * p, to: 5200 * p, glide: 0.09, q: 5, attack: 0.012, decay: 0.12, gain: 0.07 });
      k.tone({ type: 'square', freq: 2400 * p, at: 0.1, attack: 0.002, decay: 0.035, gain: 0.025 });
    },
    death(k, p) {
      k.tone({ type: 'triangle', freq: 940 * p, to: 120 * p, glide: 0.32, decay: 0.42, gain: 0.07 });
      for (let i = 0; i < 3; i++)
        k.tone({
          type: 'square',
          freq: (1700 - i * 300) * p,
          at: 0.12 + i * 0.12,
          attack: 0.002,
          decay: 0.05,
          gain: 0.025,
        });
    },
  },
  // A burrower: grit and a gurgle from underground.
  rubworm: {
    aggro(k, p) {
      k.tone({
        freq: 72 * p,
        to: 138 * p,
        attack: 0.08,
        hold: 0.1,
        decay: 0.3,
        gain: 0.13,
        vibrato: { rate: 14, depth: 90 },
      });
      k.noise({ filter: 'lowpass', freq: 260, to: 700 * p, attack: 0.1, decay: 0.32, gain: 0.07 });
    },
    attack(k, p) {
      k.noise({ filter: 'lowpass', freq: 1000 * p, to: 130, attack: 0.004, decay: 0.34, gain: 0.12 });
      k.tone({ freq: 112 * p, to: 44 * p, decay: 0.3, gain: 0.15 });
    },
    death(k, p) {
      k.noise({ filter: 'lowpass', freq: 620 * p, to: 90, attack: 0.03, hold: 0.1, decay: 0.6, gain: 0.11 });
      k.tone({
        type: 'triangle',
        freq: 165 * p,
        to: 48 * p,
        glide: 0.4,
        decay: 0.55,
        gain: 0.1,
        vibrato: { rate: 9, depth: 70 },
      });
    },
  },
  // A swarm: a thin, fast buzz.
  midge: {
    aggro(k, p) {
      const buzz = { type: 'sawtooth', cutoff: 2400, attack: 0.02, vibrato: { rate: 28, depth: 90 } } as const;
      k.tone({ ...buzz, freq: 420 * p, to: 560 * p, hold: 0.14, decay: 0.2, gain: 0.04 });
      k.tone({ ...buzz, freq: 447 * p, to: 610 * p, hold: 0.1, decay: 0.2, at: 0.06, gain: 0.03 });
    },
    attack(k, p) {
      k.tone({ type: 'sawtooth', cutoff: 3000, freq: 620 * p, to: 930 * p, glide: 0.07, decay: 0.1, gain: 0.045 });
      k.noise({ freq: 3600 * p, q: 2.5, attack: 0.003, decay: 0.05, gain: 0.04 });
    },
    death(k, p) {
      k.tone({
        type: 'sawtooth',
        cutoff: 2000,
        freq: 520 * p,
        to: 105 * p,
        glide: 0.3,
        decay: 0.34,
        gain: 0.05,
        vibrato: { rate: 18, depth: 120 },
      });
      k.noise({ freq: 1400 * p, q: 1.2, at: 0.28, attack: 0.002, decay: 0.07, gain: 0.07 });
    },
  },
  // A shield-bearer: knocks on a wooden frame and its gilt.
  mantlet: {
    aggro(k, p) {
      for (const at of [0, 0.17]) {
        k.tone({ type: 'triangle', freq: 230 * p, to: 180 * p, at, attack: 0.002, decay: 0.12, gain: 0.11 });
        k.noise({ freq: 1500 * p, q: 3, at, attack: 0.002, decay: 0.04, gain: 0.06 });
      }
    },
    attack(k, p) {
      k.tone({ freq: 165 * p, to: 68 * p, decay: 0.24, gain: 0.15 });
      k.tone({ type: 'triangle', freq: 610 * p, to: 540 * p, attack: 0.002, decay: 0.28, gain: 0.05 });
      k.noise({ freq: 2400, q: 2, attack: 0.002, decay: 0.06, gain: 0.06 });
    },
    death(k, p) {
      for (let i = 0; i < 4; i++)
        k.noise({ freq: (1900 - i * 380) * p, q: 2.2, at: i * 0.07, attack: 0.002, decay: 0.07, gain: 0.08 });
      k.tone({ freq: 120 * p, to: 40 * p, at: 0.26, decay: 0.45, gain: 0.15 });
    },
  },
};

const family: Record<string, SoundFn> = {};
for (const name of FAMILIES) {
  const cues = FAMILY_CUES[name] as FamilyCues;
  for (const phase of ['aggro', 'attack', 'death'] as const) family[cues[phase]] = voiced(VOICES[name][phase]);
}

export const CREATURE_SOUNDS: Record<string, SoundFn> = {
  ...family,

  // Bosses. `boss:spawn` is the reference's.
  'boss:aggro': voiced((k, p) => {
    k.tone({
      type: 'sawtooth',
      cutoff: 620,
      freq: 72 * p,
      to: 112 * p,
      attack: 0.12,
      hold: 0.35,
      decay: 0.7,
      gain: 0.11,
      vibrato: { rate: 11, depth: 60, delay: 0.1 },
    });
    k.noise({ filter: 'lowpass', freq: 300, to: 1100 * p, attack: 0.2, hold: 0.2, decay: 0.5, gain: 0.09 });
    for (const step of [0, 1])
      k.tone({ bus: 'chime', type: 'triangle', freq: k.key(step, 50), at: 0.5, attack: 0.02, decay: 1.4, gain: 0.05 });
  }),
  'boss:attack': voiced((k, p) => {
    k.tone({ freq: 96 * p, to: 34, decay: 0.45, gain: 0.2 });
    k.tone({ type: 'sawtooth', cutoff: 500, freq: 128 * p, to: 84 * p, attack: 0.03, decay: 0.32, gain: 0.08 });
    k.noise({ filter: 'lowpass', freq: 760, to: 180, attack: 0.006, decay: 0.3, gain: 0.11 });
  }),
  'boss:phase': voiced((k, p) => {
    k.noise({ freq: 220, to: 2400 * p, glide: 0.8, q: 1.1, attack: 0.55, decay: 0.35, gain: 0.1 });
    for (const [i, freq] of [98, 103.8, 146.8].entries())
      k.tone({
        type: 'sawtooth',
        cutoff: 900,
        freq: freq * p,
        at: 0.7,
        attack: 0.02,
        hold: 0.2,
        decay: 1.2,
        gain: 0.055 - i * 0.008,
      });
    k.bell(k.key(0, 45), { bus: 'chime', at: 0.72, decay: 2.8, gain: 0.1 });
    k.tone({ freq: 74, to: 38, at: 0.7, decay: 0.8, gain: 0.2 });
  }),
  'boss:death': voiced((k, p) => {
    k.tone({
      type: 'sawtooth',
      cutoff: 800,
      freq: 210 * p,
      to: 34,
      glide: 1.7,
      hold: 0.4,
      decay: 1.5,
      gain: 0.1,
      vibrato: { rate: 6, depth: 80 },
    });
    k.noise({ filter: 'lowpass', freq: 1500, to: 110, attack: 0.05, hold: 0.5, decay: 1.6, gain: 0.12 });
    k.tone({ freq: 68, to: 30, at: 1.1, decay: 0.9, gain: 0.22 });
    for (const step of [0, 3, 5]) k.bell(k.key(step, 57), { bus: 'chime', at: 1.9, decay: 2.6, gain: 0.045 });
  }),

  // World bosses and zone events.
  'worldboss:warn'(k) {
    for (const [i, step] of [0, 3, 0].entries()) {
      k.tone({
        bus: 'chime',
        type: 'sawtooth',
        cutoff: 800,
        freq: k.key(step, 45),
        at: i * 0.75,
        attack: 0.18,
        hold: 0.28,
        decay: 0.5,
        gain: 0.09,
      });
    }
    k.tone({ freq: 55, attack: 0.5, hold: 1.2, decay: 1.4, gain: 0.07 });
  },
  'worldboss:slain'(k) {
    for (const [i, step] of [0, 3, 5, 8, 10].entries())
      k.piano(k.key(step, 50), { bus: 'chime', strings: 1, ring: 1, at: i * 0.2, gain: 0.17 });
    for (const step of [5, 8, 10]) k.bell(k.key(step, 62), { bus: 'chime', at: 1.15, decay: 3, gain: 0.055 });
    k.tone({
      bus: 'chime',
      type: 'sawtooth',
      cutoff: 700,
      freq: k.key(0, 45),
      at: 1.1,
      attack: 0.15,
      hold: 0.7,
      decay: 1.2,
      gain: 0.07,
    });
  },
  'event:start'(k) {
    for (let i = 0; i < 6; i++)
      k.tone({ freq: 104, to: 62, at: i * (0.14 - i * 0.012), decay: 0.12, gain: 0.07 + i * 0.015 });
    for (const [i, step] of [0, 3].entries())
      k.tone({
        bus: 'chime',
        type: 'sawtooth',
        cutoff: 1000,
        freq: k.key(step, 55),
        at: 0.6 + i * 0.22,
        attack: 0.05,
        hold: 0.15,
        decay: 0.6,
        gain: 0.06,
      });
  },
  'event:won'(k) {
    for (const [i, step] of [0, 2, 3, 5].entries())
      k.bell(k.key(step, 62), { bus: 'chime', at: i * 0.13, decay: 2, gain: 0.065 });
  },
  'event:lost'(k) {
    for (const [i, freq] of [220, 185, 147].entries())
      k.tone({
        bus: 'chime',
        type: 'triangle',
        cutoff: 700,
        freq,
        at: i * 0.3,
        attack: 0.05,
        hold: 0.1,
        decay: 0.8,
        gain: 0.07,
      });
  },

  // Rifts.
  'rift:enter'(k) {
    k.noise({ freq: 180, to: 3200, glide: 1.1, q: 2.4, attack: 0.8, decay: 0.5, gain: 0.08 });
    for (const detune of [-18, 18])
      k.tone({
        bus: 'chime',
        type: 'sawtooth',
        cutoff: 900,
        freq: k.key(0, 45),
        detune,
        attack: 0.6,
        hold: 0.4,
        decay: 1.2,
        gain: 0.05,
      });
    k.bell(k.key(8, 62), { bus: 'chime', at: 1.1, decay: 2.4, gain: 0.05 });
  },
  'rift:cleared'(k) {
    for (const [i, step] of [0, 3, 5, 7, 10, 12].entries())
      k.bell(k.key(step, 69), { bus: 'chime', at: i * 0.09, decay: 2.4, gain: 0.055 });
    k.noise({ freq: 2800, to: 320, glide: 1, q: 2, attack: 0.04, decay: 1.2, gain: 0.05 });
    k.tone({ bus: 'chime', freq: k.key(0, 45), attack: 0.3, hold: 0.4, decay: 1.6, gain: 0.06 });
  },

  // Drops by rarity: a rare two bells, `item:legendary` the reference's, a unique the longest.
  'item:rare'(k) {
    k.bell(k.key(0, 69), { bus: 'chime', decay: 1.2, gain: 0.045 });
    k.bell(k.key(7, 69), { bus: 'chime', at: 0.08, decay: 1.4, gain: 0.04 });
  },
  'item:unique'(k) {
    for (const [i, step] of [0, 5, 7, 10, 12, 15].entries())
      k.bell(k.key(step, 69), { bus: 'chime', at: i * 0.1, decay: 2.8, gain: 0.055 });
    for (const step of [0, 5])
      k.tone({ bus: 'chime', freq: k.key(step, 45), attack: 0.35, hold: 0.4, decay: 2, gain: 0.05 });
    k.noise({ freq: 5200, q: 3, at: 0.6, attack: 0.15, decay: 0.8, gain: 0.025 });
  },
  'item:key'(k) {
    for (let i = 0; i < 3; i++) k.bell(1720 + i * 215, { at: i * 0.055, decay: 0.22, gain: 0.04 });
    k.bell(k.key(0, 62), { bus: 'chime', at: 0.24, decay: 1.8, gain: 0.07 });
  },
};
