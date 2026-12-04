// The Great Beast's heard (docs/audio.md): drums and a deep breath. `weight` is 0 to 1.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** A hand on a low drum. */
function drum(k: Kit, at: number, gain: number): void {
  k.tone({ type: 'triangle', freq: 150, to: 82, at, attack: 0.002, decay: 0.07, gain });
  k.noise({ filter: 'lowpass', freq: 900, to: 280, at, attack: 0.001, decay: 0.04, gain: gain * 0.7 });
}

/** One beat of a heart: a soft, very low thump. */
function heart(k: Kit, at: number, gain: number): void {
  k.tone({ type: 'sine', freq: 92, to: 44, at, attack: 0.008, decay: 0.13, gain });
  k.noise({ filter: 'lowpass', freq: 240, to: 90, at, attack: 0.006, decay: 0.09, gain: gain * 0.6 });
}

const sounds = {
  // A blow split between two: one muffled clap.
  'beast:split'(k, { weight = 1 }) {
    k.noise({ filter: 'lowpass', freq: 1100, to: 320, attack: 0.002, decay: 0.07, gain: 0.05 + 0.05 * weight });
    k.tone({ type: 'sine', freq: 135, to: 72, attack: 0.002, decay: 0.1, gain: 0.04 + 0.04 * weight });
  },
  // The beast falls in its Tamer's place: two heartbeats, and a page torn across.
  'beast:instead'(k, { weight = 1 }) {
    heart(k, 0, 0.1 + 0.1 * weight);
    heart(k, 0.15, 0.07 + 0.07 * weight);
    heart(k, 0.48, 0.09 + 0.09 * weight);
    heart(k, 0.63, 0.06 + 0.06 * weight);
    k.noise({
      freq: 3100,
      to: 750,
      glide: 0.4,
      q: 0.8,
      at: 0.82,
      attack: 0.02,
      decay: 0.4,
      gain: 0.04 + 0.05 * weight,
    });
    for (let i = 0; i < 5; i++) {
      k.noise({ freq: 2800 - 330 * i, q: 3, at: 0.84 + 0.065 * i, attack: 0.001, decay: 0.025, gain: 0.06 * weight });
    }
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const BEAST_SOUNDS: Record<string, SoundFn<never>> = sounds;

/** Casts with a voice of their own, by skill key; the others keep class-voices.ts's. */
export const BEAST_VOICES: Record<string, (k: Kit) => void> = {
  // A drum roll that quickens through the wind-up and ends in a thud.
  ram(k) {
    let at = 0;
    for (let i = 0; i < 7; i++) {
      drum(k, at, 0.035 + 0.009 * i);
      at += 0.078 - 0.0075 * i;
    }
    k.tone({ type: 'sine', freq: 96, to: 36, at: 0.42, attack: 0.003, decay: 0.34, gain: 0.17 });
    k.noise({ filter: 'lowpass', freq: 620, to: 90, at: 0.42, attack: 0.002, decay: 0.2, gain: 0.12 });
  },
  // A soft chord of two notes, the Tamer's and the beast's.
  back_to_back(k) {
    k.tone({ type: 'triangle', freq: k.key(0, 50), attack: 0.04, hold: 0.1, decay: 0.55, gain: 0.045 });
    k.tone({ type: 'triangle', freq: k.key(3, 50), at: 0.06, attack: 0.04, hold: 0.08, decay: 0.6, gain: 0.038 });
    k.tone({ type: 'sine', freq: k.key(0, 38), attack: 0.05, decay: 0.5, gain: 0.035 });
  },
};
