// The Lead-Lash's heard (docs/audio.md): leather, metal and a reed. A whip cracks, a taut lead creaks, a turned foe is
// a reed's snarl, a reel a rising zip and a snap. `weight` is 0 to 1.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** A whip: the swish of the lash through the air and the dry crack at its end, `lead` seconds apart. */
function crack(k: Kit, at: number, gain: number, lead: number): void {
  k.noise({ freq: 500, to: 2800, glide: lead, q: 1.4, at, attack: lead * 0.7, decay: lead * 0.5, gain: gain * 0.35 });
  k.noise({ filter: 'highpass', freq: 2600, at: at + lead, attack: 0.001, decay: 0.028, gain });
  k.tone({ type: 'triangle', freq: 1900, to: 240, glide: 0.03, at: at + lead, decay: 0.045, gain: gain * 0.45 });
}

/** Leather drawn tight: a run of slow, narrow ticks that quicken, over a low strain. */
function strain(k: Kit, weight: number): void {
  const gain = 0.025 + 0.03 * weight;
  k.noise({ freq: 620, to: 700, q: 11, at: 0, attack: 0.004, decay: 0.035, gain: gain * 1.6 });
  k.noise({ freq: 690, to: 760, q: 11, at: 0.075, attack: 0.004, decay: 0.03, gain: gain * 1.3 });
  k.noise({ freq: 760, to: 850, q: 11, at: 0.13, attack: 0.004, decay: 0.03, gain: gain * 1.5 });
  k.noise({ freq: 850, to: 980, q: 11, at: 0.17, attack: 0.004, decay: 0.045, gain: gain * 1.8 });
  k.tone({
    type: 'sawtooth',
    cutoff: 520,
    freq: 96,
    to: 128 + 30 * weight,
    glide: 0.2,
    attack: 0.04,
    decay: 0.2,
    gain,
  });
}

/** A reed blown hard: two that beat against each other and sag. */
function snarl(k: Kit): void {
  k.tone({
    type: 'sawtooth',
    cutoff: 1500,
    cutoffTo: 600,
    freq: 233,
    to: 185,
    glide: 0.3,
    attack: 0.025,
    hold: 0.08,
    decay: 0.24,
    gain: 0.05,
  });
  k.tone({
    type: 'square',
    cutoff: 1100,
    cutoffTo: 500,
    freq: 247,
    to: 175,
    glide: 0.3,
    attack: 0.025,
    hold: 0.08,
    decay: 0.24,
    gain: 0.032,
  });
  k.noise({ freq: 1300, to: 700, q: 2.5, attack: 0.02, decay: 0.26, gain: 0.025 });
}

/** The line wound in: a zip that climbs. */
function zip(k: Kit): void {
  k.noise({ freq: 600, to: 4200, glide: 0.4, q: 3.5, attack: 0.08, decay: 0.34, gain: 0.06 });
  k.tone({ type: 'sawtooth', cutoff: 1800, freq: 150, to: 720, glide: 0.4, attack: 0.05, decay: 0.38, gain: 0.025 });
}

/** The Whole String: a bow drawn, humming, and five quick cracks over it. */
function stringVoice(k: Kit): void {
  k.tone({
    type: 'sawtooth',
    cutoff: 420,
    cutoffTo: 900,
    freq: 98,
    to: 110,
    glide: 0.5,
    attack: 0.1,
    hold: 0.3,
    decay: 0.4,
    gain: 0.05,
  });
  k.tone({ type: 'triangle', freq: 196, to: 220, glide: 0.5, attack: 0.1, hold: 0.3, decay: 0.35, gain: 0.03 });
  crack(k, 0.12, 0.08, 0.07);
  crack(k, 0.19, 0.075, 0.07);
  crack(k, 0.255, 0.085, 0.07);
  crack(k, 0.33, 0.08, 0.07);
  crack(k, 0.4, 0.11, 0.07);
}

const sounds = {
  // A taut lead near its break; it comes again while it stays taut.
  'lash:creak'(k, { weight = 0 }) {
    strain(k, weight);
  },
  // A lead can be reeled in: a small metal tick, twice.
  'lash:reelable'(k) {
    k.noise({ freq: 3600, q: 7, attack: 0.001, decay: 0.022, gain: 0.05 });
    k.tone({ type: 'triangle', freq: k.key(4, 81), at: 0.07, attack: 0.002, decay: 0.09, gain: 0.028 });
  },
  // A lead gave way: a plucked cord falling and a loose end.
  'lash:snap'(k, { weight = 1 }) {
    k.tone({ type: 'triangle', freq: 420, to: 90, glide: 0.16, attack: 0.001, decay: 0.2, gain: 0.07 * weight });
    k.noise({ freq: 1800, to: 500, q: 1.2, at: 0.02, attack: 0.002, decay: 0.09, gain: 0.05 * weight });
  },
  // Whipcrack round a held foe: the crack, doubled.
  'lash:double'(k, { weight = 1 }) {
    crack(k, 0, 0.07 + 0.07 * weight, 0.03);
    crack(k, 0.085, 0.06 + 0.07 * weight, 0.03);
  },
  // The reel's landing: a snap and the weight of the boots.
  'lash:land'(k, { weight = 1 }) {
    k.noise({ filter: 'highpass', freq: 2000, attack: 0.001, decay: 0.03, gain: 0.07 + 0.05 * weight });
    k.tone({ freq: 140, to: 52, glide: 0.1, at: 0.01, decay: 0.15, gain: 0.07 + 0.07 * weight });
    k.noise({
      filter: 'lowpass',
      freq: 900,
      to: 220,
      at: 0.015,
      attack: 0.004,
      decay: 0.14,
      gain: 0.05 + 0.04 * weight,
    });
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const LASH_SOUNDS: Record<string, SoundFn<never>> = sounds;

/** Casts with a voice of their own, by skill key; the others keep class-voices.ts's. */
export const LASH_VOICES: Record<string, (k: Kit) => void> = {
  the_lead: (k) => crack(k, 0.03, 0.12, 0.13),
  set_them_on: snarl,
  whipcrack: (k) => crack(k, 0.2, 0.13, 0.2),
  reel_in: zip,
  the_string: stringVoice,
};
