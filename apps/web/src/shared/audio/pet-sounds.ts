// The Tamer's companions (docs/audio.md, "Pets"): each kind has a call of its own, drawn from the vendored synth's
// kit (procedural-rpg, MIT). A companion is sketched, so it arrives with a scratch of the pencil.
import { VOICES } from './class-voices';
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

/** `{pet}` is a `pets.json` key. */
type Pet = SoundPayload & { pet?: string };
/** `{order}` is a `PetOrder`: 0 attack, 1 guard, 2 heel. */
type Order = SoundPayload & { order?: number };

/** One call of a companion: `pitch` scales it, `bend` > 1 rises and < 1 falls. */
type Call = (k: Kit, at: number, pitch: number, bend: number, gain: number) => void;

const CALLS: Readonly<Record<string, Call>> = {
  // A woof.
  blotmastiff(k, at, pitch, bend, gain) {
    k.tone({
      type: 'sawtooth',
      cutoff: 760,
      freq: 178 * pitch,
      to: 124 * pitch * bend,
      at,
      attack: 0.012,
      decay: 0.16,
      gain,
    });
    k.noise({ filter: 'lowpass', freq: 640 * pitch, to: 240, at, attack: 0.008, decay: 0.11, gain: gain * 0.5 });
  },
  // Two chirps.
  quillfinch(k, at, pitch, bend, gain) {
    for (let i = 0; i < 2; i++) {
      const f = 2150 * pitch * (1 + i * 0.12);
      k.tone({
        freq: f,
        to: f * 1.38 * bend,
        glide: 0.05,
        at: at + i * 0.085,
        attack: 0.006,
        decay: 0.06,
        gain: gain * 0.5,
      });
    }
  },
  // A run of shell clicks.
  hatchbeetle(k, at, pitch, bend, gain) {
    for (let i = 0; i < 4; i++) {
      k.noise({
        freq: 2500 * pitch * bend ** i,
        q: 6,
        at: at + i * 0.036,
        attack: 0.002,
        decay: 0.022,
        gain: gain * 0.3,
      });
    }
    k.tone({
      type: 'square',
      cutoff: 900,
      freq: 150 * pitch,
      to: 120 * pitch * bend,
      at,
      decay: 0.14,
      gain: gain * 0.35,
    });
  },
  // A flutter and a hum.
  smudgemoth(k, at, pitch, bend, gain) {
    k.tone({
      freq: 480 * pitch,
      to: 480 * pitch * bend,
      at,
      attack: 0.04,
      decay: 0.28,
      gain: gain * 0.6,
      vibrato: { rate: 15, depth: 70 },
    });
    for (let i = 0; i < 3; i++) {
      k.noise({ freq: 900 * pitch, q: 1.2, at: at + i * 0.07, attack: 0.02, decay: 0.045, gain: gain * 0.3 });
    }
  },
};

const scrapes = (k: Kit, at: number, from: number, to: number, count: number, gap: number, gain: number): void => {
  for (let i = 0; i < count; i++) {
    k.noise({ freq: from, to, glide: 0.05, q: 2.4, at: at + i * gap, attack: 0.004, decay: 0.05, gain });
  }
};

// The sketch soldiers (#189) have no voice, only paper and pencil: two rough strokes, and a plucked line.
const DRAFTS: Readonly<Record<string, Call>> = {
  draftsword(k, at, pitch, bend, gain) {
    scrapes(k, at, 1500 * pitch, 3200 * pitch * bend, 2, 0.07, gain * 0.55);
  },
  draftbow(k, at, pitch, bend, gain) {
    scrapes(k, at, 2800 * pitch, 3900 * pitch * bend, 1, 0, gain * 0.4);
    k.tone({ type: 'triangle', freq: 330 * pitch, to: 300 * pitch * bend, at, attack: 0.003, decay: 0.12, gain });
  },
};

const callOf = (pet: string | undefined): Call => CALLS[pet ?? ''] ?? DRAFTS[pet ?? ''] ?? (CALLS.blotmastiff as Call);

export const PET_SOUNDS: Readonly<Record<string, SoundFn<never>>> = {
  'pet:summon': ((k, { pet }) => {
    // Three strokes of the pencil, then it speaks.
    for (let i = 0; i < 3; i++) {
      k.noise({
        freq: 2600 + i * 500,
        to: 3600 + i * 500,
        q: 1.8,
        at: i * 0.09,
        attack: 0.01,
        decay: 0.07,
        gain: 0.03,
      });
    }
    callOf(pet)(k, 0.3, 1, 1.12, 0.09);
    k.bell(k.key(5, 74), { bus: 'chime', at: 0.3, decay: 1, gain: 0.035 });
  }) satisfies SoundFn<Pet>,
  'pet:attack': ((k, { pet }) => {
    k.noise({ freq: 700, to: 2100, glide: 0.09, q: 1.5, attack: 0.03, decay: 0.1, gain: 0.045 });
    callOf(pet)(k, 0.05, 1.12, 0.9, 0.055);
  }) satisfies SoundFn<Pet>,
  'pet:hurt': ((k, { pet }) => {
    // A yelp: higher, and falling away.
    callOf(pet)(k, 0, 1.45, 0.65, 0.07);
  }) satisfies SoundFn<Pet>,
  'pet:fell': ((k, { pet }) => {
    callOf(pet)(k, 0, 1, 0.6, 0.08);
    callOf(pet)(k, 0.22, 0.7, 0.6, 0.05);
    k.noise({ filter: 'lowpass', freq: 1100, to: 220, at: 0.1, attack: 0.05, decay: 0.55, gain: 0.05 });
  }) satisfies SoundFn<Pet>,
  'pet:mend'(k) {
    k.bell(k.key(3, 74), { bus: 'chime', decay: 0.7, gain: 0.025 });
    k.bell(k.key(5, 74), { bus: 'chime', at: 0.09, decay: 0.9, gain: 0.025 });
  },
  // The tamer whistles: two rising to attack, one held to guard, two falling to heel.
  'pet:command': ((k, { order }) => {
    const v = VOICES.tamer;
    if (!v) return;
    if (order === 1) {
      v.note(k, 3, 0, 0.5, 0.08);
    } else {
      const heel = order === 2;
      v.note(k, heel ? 5 : 2, 0, 0.12, 0.075);
      v.note(k, heel ? 1 : 6, 0.14, 0.22, 0.08);
    }
  }) satisfies SoundFn<Order>,
};
