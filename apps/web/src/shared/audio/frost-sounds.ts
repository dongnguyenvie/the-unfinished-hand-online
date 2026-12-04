// Frost-Ink (docs/audio.md): chalk on slate, thin ice and high chimes, with none of the Storm-Nib's iron buzz.
// `FROST_SOUNDS` are cues (`frost:*`) the drawing asks for with a `weight` of 0 to 1; `FROST_SKILLS` replace a skill's
// cast sound, by content key.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** Chalk drawn on slate: a dry band of noise with the grain in it. */
function chalk(k: Kit, at: number, len: number, gain: number): void {
  k.noise({ freq: 2300, to: 3100, glide: len, q: 4.5, at, attack: len * 0.15, decay: len, gain });
  for (let i = 1; i * 0.037 < len; i++) {
    k.noise({ filter: 'highpass', freq: 5200, at: at + i * 0.037, attack: 0.001, decay: 0.012, gain: gain * 0.45 });
  }
}

/** Thin ice that breaks: small bright splinters, unevenly apart. */
function brittle(k: Kit, at: number, n: number, gain: number): void {
  for (let i = 0; i < n; i++) {
    const when = at + i * 0.021 + ((i * 5) % 4) * 0.008;
    k.noise({ filter: 'highpass', freq: 4600 + ((i * 3) % 5) * 650, at: when, attack: 0.001, decay: 0.03, gain });
    if (i % 2 === 0)
      k.tone({ freq: 3100 + ((i * 7) % 5) * 420, at: when, attack: 0.001, decay: 0.07, gain: gain * 0.4 });
  }
}

/** A crack through ice. */
function split(k: Kit, at: number, gain: number): void {
  k.noise({ filter: 'highpass', freq: 1500, at, attack: 0.001, decay: 0.04, gain });
  k.noise({ freq: 2600, to: 700, glide: 0.1, q: 2, at: at + 0.015, attack: 0.002, decay: 0.13, gain: gain * 0.8 });
}

const sounds = {
  // The line ruled in one stroke, and the cold settling on it.
  'frost:line'(k) {
    chalk(k, 0, 0.17, 0.035);
    k.bell(k.key(7, 76), { at: 0.15, decay: 0.45, gain: 0.014 });
  },
  // The high chime: something stepped over the line. The same two notes every time, so that it is known.
  'frost:cross'(k, { weight = 0 }) {
    k.bell(k.key(9, 76), { decay: 0.4, gain: 0.022 + 0.028 * weight });
    k.bell(k.key(13, 76), { at: 0.045, decay: 0.6, gain: 0.016 + 0.022 * weight });
  },
  // The hero stepped into an enemy's: the same chime, falling and sour.
  'frost:caught'(k) {
    k.bell(1480, { decay: 0.3, gain: 0.05 });
    k.bell(1046, { at: 0.07, decay: 0.45, gain: 0.05 });
    split(k, 0, 0.04);
  },
  'frost:snap'(k, { weight = 0 }) {
    split(k, 0, 0.09 + 0.03 * weight);
    split(k, 0.06, 0.05);
    brittle(k, 0.08, 6, 0.028);
    k.tone({ freq: 150, to: 62, at: 0.01, decay: 0.24, gain: 0.07 });
  },
  'frost:strike'(k) {
    split(k, 0, 0.075);
    brittle(k, 0.03, 7, 0.03);
  },
  // The hammer rings: a struck bar of ice over a dull knock.
  'frost:ring'(k) {
    k.tone({ type: 'triangle', freq: 210, to: 96, decay: 0.12, gain: 0.07 });
    k.bell(k.key(0, 76), { at: 0.005, decay: 0.55, gain: 0.038 });
    k.bell(k.key(6, 76) * 1.012, { at: 0.005, decay: 0.3, gain: 0.018 });
  },
  // What the hammer ate: a Chill (weight low) splinters, a Freeze (weight 1) bursts and rings out.
  'frost:shatter'(k, { weight = 0 }) {
    brittle(k, 0, 4 + Math.round(8 * weight), 0.024 + 0.022 * weight);
    if (weight < 0.8) return;
    split(k, 0, 0.1);
    k.tone({ freq: 118, to: 48, at: 0.01, decay: 0.3, gain: 0.1 });
    k.bell(k.key(9, 76), { at: 0.03, decay: 0.8, gain: 0.034 });
    k.bell(k.key(16, 76), { at: 0.09, decay: 0.7, gain: 0.022 });
  },
  // One more change counted: a note a step higher for each.
  'frost:pip'(k, { weight = 0 }) {
    chalk(k, 0, 0.05, 0.018);
    k.bell(k.key(Math.round(weight * 6), 76), { at: 0.02, decay: 0.28, gain: 0.034 });
  },
  // The next change freezes: a rising shimmer that stays in the ear.
  'frost:ready'(k) {
    k.bell(k.key(7, 76), { decay: 0.35, gain: 0.036 });
    k.bell(k.key(9, 76), { at: 0.08, decay: 0.45, gain: 0.038 });
    k.bell(k.key(14, 76), { at: 0.16, decay: 0.9, gain: 0.044 });
    k.noise({ filter: 'highpass', freq: 6400, at: 0.14, attack: 0.1, decay: 0.3, gain: 0.014 });
  },
  // The Freeze falls: the air drawn in, the crack, and a chord of ice that hangs.
  'frost:freeze'(k) {
    k.noise({ freq: 700, to: 5600, glide: 0.14, q: 1.6, attack: 0.12, decay: 0.05, gain: 0.07 });
    split(k, 0.15, 0.13);
    brittle(k, 0.17, 9, 0.032);
    k.tone({ freq: 132, to: 44, at: 0.15, decay: 0.5, gain: 0.13 });
    const chord = [0, 4, 7, 12];
    for (let i = 0; i < chord.length; i++) {
      k.bell(k.key(chord[i] ?? 0, 76), { at: 0.18 + i * 0.03, decay: 1.2 - i * 0.12, gain: 0.032 });
    }
  },
  // The count is lost: the chalk wiped off.
  'frost:lapse'(k) {
    k.noise({ freq: 2400, to: 700, glide: 0.2, q: 0.9, attack: 0.03, decay: 0.2, gain: 0.025 });
    k.tone({ type: 'triangle', freq: 440, to: 262, glide: 0.18, attack: 0.01, decay: 0.2, gain: 0.018 });
  },
  // The vented Heat goes into the cast: a short hiss on ice, longer with more.
  'frost:vented'(k, { weight = 0 }) {
    k.noise({
      filter: 'highpass',
      freq: 5000,
      to: 2200,
      glide: 0.25,
      attack: 0.012,
      decay: 0.12 + 0.2 * weight,
      gain: 0.045,
    });
    k.bell(k.key(11, 76), { at: 0.02, decay: 0.35, gain: 0.018 + 0.018 * weight });
  },
  // Clean Break: the fire skills are ready again.
  'frost:thaw'(k) {
    k.bell(k.key(4, 69), { at: 0.12, decay: 0.3, gain: 0.04 });
    k.bell(k.key(11, 69), { at: 0.2, decay: 0.6, gain: 0.044 });
    k.noise({ freq: 380, to: 1500, glide: 0.25, q: 0.9, at: 0.12, attack: 0.1, decay: 0.2, gain: 0.04 });
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const FROST_SOUNDS: Record<string, SoundFn<never>> = sounds;

export const FROST_SKILLS: Record<string, (k: Kit) => void> = {
  // The chalk put to the slate; `frost:line` rules it.
  frost_rule(k) {
    chalk(k, 0, 0.08, 0.024);
    k.tone({ type: 'triangle', freq: 523, to: 784, glide: 0.3, attack: 0.15, decay: 0.18, gain: 0.016 });
  },
  // A heavy head swung wide; `frost:ring` has the hit.
  hammer_tap(k) {
    k.noise({ freq: 320, to: 1250, glide: 0.4, q: 1.4, attack: 0.3, decay: 0.14, gain: 0.06 });
    k.tone({ type: 'triangle', freq: 98, to: 156, glide: 0.42, attack: 0.3, decay: 0.1, gain: 0.03 });
  },
};
