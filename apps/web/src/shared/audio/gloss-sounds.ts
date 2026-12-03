// The Glossator's branches (docs/audio.md): the Red-Pen is a teacher's nib and rubber stamp, the Sketch-Guard a ruler,
// graphite and an eraser, the Blank Page a soft pen, paper and a small bell. `weight` is 0 to 1.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** A nib across paper. */
function scratch(k: Kit, at: number, len: number, gain: number): void {
  k.noise({ freq: 3400, to: 1900, glide: len, q: 3, at, attack: 0.006, decay: len, gain });
}

/** A ruler's edge tapped on paper, then two quick graphite strokes: the soldiers snap to the line. */
function snapVoice(k: Kit): void {
  k.noise({ freq: 4200, to: 2600, q: 4, attack: 0.001, decay: 0.03, gain: 0.08 });
  scratch(k, 0.05, 0.05, 0.04);
  scratch(k, 0.11, 0.05, 0.04);
}

/** A rubber dragged over paper, a squeak and a rub. */
function rubber(k: Kit, at: number): void {
  k.noise({ freq: 1800, to: 900, glide: 0.25, at, q: 1.5, attack: 0.01, decay: 0.25, gain: 0.05 });
}

/** A page flicked over, ending in a rubber stamp. Also the cast voice of Hand It Back. */
export function flickStamp(k: Kit): void {
  k.noise({ freq: 2600, to: 700, glide: 0.12, q: 0.9, attack: 0.01, decay: 0.12, gain: 0.05 });
  k.noise({ filter: 'lowpass', freq: 900, to: 260, at: 0.13, attack: 0.002, decay: 0.09, gain: 0.12 });
  k.tone({ type: 'triangle', freq: 150, to: 70, at: 0.13, decay: 0.16, gain: 0.1 });
}

const sounds = {
  // Two quick scratches: the cut sign.
  'red:cut'(k) {
    scratch(k, 0, 0.05, 0.05);
    scratch(k, 0.07, 0.05, 0.05);
  },
  // A wet dab of ink on paper.
  'red:wet'(k) {
    k.noise({ filter: 'lowpass', freq: 700, to: 220, attack: 0.004, decay: 0.12, gain: 0.1 });
    k.tone({ type: 'sine', freq: 190, to: 95, decay: 0.1, gain: 0.05 });
  },
  // A nib circling: the ring sign.
  'red:ring'(k) {
    k.noise({ freq: 2000, to: 3000, glide: 0.3, q: 2, attack: 0.02, decay: 0.3, gain: 0.04 });
    k.bell(k.key(0, 69), { at: 0.26, decay: 0.4, gain: 0.03 });
  },
  // The ready moment: two clear bells, the most noticeable sound of the branch.
  'red:full'(k) {
    k.bell(k.key(4, 69), { decay: 0.8, gain: 0.11 });
    k.bell(k.key(9, 69), { at: 0.12, decay: 1.2, gain: 0.12 });
  },
  // A correction that lapsed: a quiet falling note.
  'red:lose'(k) {
    k.tone({ type: 'triangle', freq: 260, to: 150, glide: 0.2, attack: 0.01, decay: 0.2, gain: 0.025 });
  },
  // A heavy stroke and a stamp: the more was struck, the heavier.
  'red:strike'(k, { weight = 0 }) {
    scratch(k, 0, 0.14, 0.05 + 0.06 * weight);
    k.noise({
      filter: 'lowpass',
      freq: 500,
      to: 150,
      at: 0.1,
      attack: 0.004,
      decay: 0.12 + 0.12 * weight,
      gain: 0.05 + 0.1 * weight,
    });
    k.tone({ freq: 120, to: 60, at: 0.1, decay: 0.16 + 0.16 * weight, gain: 0.05 + 0.1 * weight });
  },
  // Somebody wrote a correction on the hero: hostile and low.
  'red:onme'(k) {
    k.tone({ type: 'sawtooth', cutoff: 600, freq: 150, to: 140, attack: 0.01, decay: 0.35, gain: 0.06 });
  },
  'red:stamp'(k) {
    flickStamp(k);
  },
  // A last stroke's thud.
  'red:final'(k, { weight = 1 }) {
    k.tone({ freq: 90, to: 40, decay: 0.3, gain: 0.1 + 0.08 * weight });
    k.noise({ filter: 'lowpass', freq: 400, to: 120, attack: 0.003, decay: 0.2, gain: 0.08 * weight });
  },
  // The Sketch-Guard: a ruler's tap and two strokes as the Wall snaps.
  'guard:snap'(k) {
    snapVoice(k);
  },
  // One shared bow twang for the whole volley.
  'guard:volley'(k) {
    k.tone({ type: 'triangle', freq: 230, to: 110, attack: 0.002, decay: 0.3, gain: 0.07 });
    k.noise({ freq: 2400, to: 900, attack: 0.002, decay: 0.07, gain: 0.035 });
  },
  // Rubber on paper, then a soft wet pop as the soldier goes.
  'guard:erase'(k) {
    rubber(k, 0);
    k.tone({ type: 'sine', freq: 320, to: 120, at: 0.27, decay: 0.12, gain: 0.07 });
  },
  // Two soft rising strokes: the soldier's ink goes to the others.
  'guard:share'(k) {
    k.tone({ type: 'sine', freq: 330, to: 520, glide: 0.1, attack: 0.01, decay: 0.12, gain: 0.035 });
    k.tone({ type: 'sine', freq: 392, to: 588, at: 0.12, glide: 0.1, attack: 0.01, decay: 0.12, gain: 0.035 });
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const GLOSS_SOUNDS: Record<string, SoundFn<never>> = sounds;

/** Casts with a voice of their own, by skill key; the others keep class-voices.ts's. */
export const GLOSS_VOICES: Record<string, (k: Kit) => void> = {
  hand_back: flickStamp,
  form_up: snapVoice,
  rub_out: (k) => rubber(k, 0),
};
