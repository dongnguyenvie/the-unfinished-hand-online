// The Pack's heard (docs/audio.md): a sharp two-note whistle, up to fan out and down to close in, and light paws on
// earth. `weight` is 0 to 1.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** One note of the Tamer's whistle through the teeth: it slides up into its pitch, with a hiss of breath. */
function whistle(k: Kit, step: number, at: number, len: number, gain: number): void {
  const f = k.key(step, 79);
  k.tone({
    type: 'sine',
    freq: f * 0.94,
    to: f,
    glide: 0.05,
    at,
    attack: 0.012,
    decay: len,
    gain,
    vibrato: { rate: 8, depth: 20 },
  });
  k.noise({ freq: f * 2, q: 6, at, attack: 0.02, decay: len * 0.7, gain: gain * 0.25 });
}

/** One light paw on earth. */
function pat(k: Kit, at: number, gain: number): void {
  k.noise({ filter: 'lowpass', freq: 950, to: 260, at, attack: 0.002, decay: 0.05, gain });
}

const sounds = {
  // Two notes rising: the pack runs out.
  'pack:out'(k, { weight = 1 }) {
    const gain = 0.015 + 0.04 * weight;
    whistle(k, 3, 0, 0.09, gain);
    whistle(k, 7, 0.11, 0.22, gain * 1.1);
  },
  // Two notes falling, and the paws that come together after them.
  'pack:in'(k, { weight = 1 }) {
    const gain = 0.015 + 0.04 * weight;
    whistle(k, 7, 0, 0.09, gain);
    whistle(k, 3, 0.11, 0.18, gain * 1.1);
    pat(k, 0.27, 0.02 + 0.05 * weight);
    pat(k, 0.33, 0.015 + 0.04 * weight);
  },
  // The whole pack down at once: paws scattering unevenly under one long falling whimper.
  'pack:down'(k, { weight = 1 }) {
    pat(k, 0, 0.04 + 0.07 * weight);
    pat(k, 0.07, 0.03 + 0.05 * weight);
    pat(k, 0.12, 0.03 + 0.06 * weight);
    pat(k, 0.23, 0.02 + 0.03 * weight);
    k.tone({
      type: 'triangle',
      freq: k.key(4, 69),
      to: k.key(0, 57),
      glide: 0.45,
      at: 0.04,
      attack: 0.02,
      decay: 0.5,
      gain: 0.02 + 0.04 * weight,
      vibrato: { rate: 10, depth: 35 },
    });
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const PACK_SOUNDS: Record<string, SoundFn<never>> = sounds;

/** Casts with a voice of their own, by skill key; the others keep class-voices.ts's. */
export const PACK_VOICES: Record<string, (k: Kit) => void> = {
  // Only the breath drawn: the whistle itself is played as the stance changes.
  fan_out: (k) => k.noise({ freq: 2800, to: 4200, glide: 0.1, q: 2, attack: 0.05, decay: 0.08, gain: 0.008 }),
};
