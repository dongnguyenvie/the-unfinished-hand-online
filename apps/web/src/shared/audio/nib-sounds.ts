// The Storm-Nib (docs/audio.md): iron pen nibs, small metal ticks and the crack of their lightning. `NIB_SOUNDS` are cues
// (`nib:*`) the drawing asks for with a `weight` of 0 to 1; `NIB_SKILLS` replace a skill's cast sound, by content key.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** Iron on iron: a nib's small tick. */
function tick(k: Kit, at: number, freq: number, gain: number): void {
  k.tone({ type: 'square', cutoff: 5200, freq, to: freq * 0.96, at, attack: 0.001, decay: 0.035, gain });
  k.bell(freq * 0.81, { at, decay: 0.16, gain: gain * 0.9 });
}

/** Lightning that crackles: `n` very short snaps, unevenly apart. */
function crackle(k: Kit, at: number, n: number, gain: number): void {
  for (let i = 0; i < n; i++) {
    const when = at + i * 0.027 + ((i * 7) % 3) * 0.009;
    k.noise({ filter: 'highpass', freq: 3200 + ((i * 5) % 4) * 700, at: when, attack: 0.001, decay: 0.016, gain });
  }
}

/** A thin hard crack: the air torn along a line. */
function crack(k: Kit, at: number, gain: number): void {
  k.noise({ filter: 'highpass', freq: 2100, at, attack: 0.001, decay: 0.065, gain });
  k.noise({ freq: 5200, to: 1100, glide: 0.14, q: 1.3, at: at + 0.012, attack: 0.002, decay: 0.17, gain: gain * 0.6 });
  k.tone({ type: 'sawtooth', cutoff: 4200, freq: 1700, to: 180, glide: 0.08, at, decay: 0.11, gain: gain * 0.4 });
}

/** A nib drawn hard along the page. */
function drag(k: Kit, at: number, len: number, from: number, to: number, gain: number): void {
  k.noise({ freq: from, to, glide: len, q: 2.4, at, attack: len * 0.25, decay: len, gain });
}

const sounds = {
  // The stab, and the tick as the nib sinks in.
  'nib:set'(k) {
    drag(k, 0, 0.09, 2800, 1500, 0.035);
    k.tone({ type: 'triangle', freq: 190, to: 88, at: 0.13, decay: 0.1, gain: 0.07 });
    tick(k, 0.15, 2900, 0.025);
  },
  'nib:link'(k) {
    crackle(k, 0.16, 5, 0.045);
    k.tone({ type: 'sawtooth', cutoff: 900, freq: 118, to: 104, at: 0.16, attack: 0.01, decay: 0.18, gain: 0.025 });
  },
  'nib:struck'(k) {
    crackle(k, 0, 3, 0.032);
    tick(k, 0.02, 3300, 0.009);
  },
  // Heat near the top with two nibs down: the triangle is about to strike.
  'nib:armed'(k) {
    k.tone({ type: 'sawtooth', cutoff: 1500, freq: 147, to: 175, glide: 0.4, attack: 0.18, decay: 0.3, gain: 0.025 });
    k.bell(k.key(4, 69), { at: 0.05, decay: 0.35, gain: 0.032 });
    k.bell(k.key(7, 69), { at: 0.15, decay: 0.6, gain: 0.038 });
  },
  // The line ruled while the bolt is charged; Overcharge (weight 1) takes longer.
  'nib:rule'(k, { weight = 0 }) {
    const len = weight > 0.6 ? 1.65 : 0.98;
    drag(k, 0, len * 0.22, 3600, 2400, 0.03);
    k.noise({ freq: 900, to: 4300, glide: len, q: 5, attack: len * 0.9, decay: 0.09, gain: 0.04 });
    k.tone({
      type: 'sawtooth',
      cutoff: 1500,
      freq: 82,
      to: 330,
      glide: len,
      attack: len * 0.9,
      decay: 0.08,
      gain: 0.03,
    });
    for (let at = 0.24; at < len - 0.08; at += 0.24) tick(k, at, 2200 + 900 * (at / len), 0.007);
  },
  // Somebody rules a line through the hero.
  'nib:warn'(k) {
    for (let i = 0; i < 2; i++) {
      k.tone({
        type: 'sawtooth',
        cutoff: 1100,
        freq: 233,
        to: 214,
        at: i * 0.17,
        attack: 0.006,
        decay: 0.12,
        gain: 0.07,
      });
    }
  },
  'nib:beam'(k, { weight = 0 }) {
    crack(k, 0, 0.11 + 0.03 * weight);
    k.tone({ freq: 128, to: 46, at: 0.015, decay: 0.2 + 0.35 * weight, gain: 0.07 + 0.09 * weight });
    if (weight > 0.6) k.noise({ filter: 'lowpass', freq: 520, to: 85, at: 0.03, attack: 0.012, decay: 0.7, gain: 0.1 });
  },
  'nib:fork'(k) {
    crack(k, 0.03, 0.045);
  },
  // A short hiss as the nib comes out of the page.
  'nib:pull'(k) {
    tick(k, 0, 2400, 0.018);
    k.noise({ filter: 'highpass', freq: 4200, to: 2600, glide: 0.2, at: 0.02, attack: 0.02, decay: 0.18, gain: 0.055 });
  },
  'nib:drag'(k) {
    drag(k, 0, 0.24, 850, 2300, 0.05);
    tick(k, 0.22, 2700, 0.02);
  },
  'nib:swap'(k) {
    tick(k, 0, 2500, 0.018);
    drag(k, 0.02, 0.18, 2400, 900, 0.035);
    tick(k, 0.2, 3100, 0.022);
  },
  'nib:triangle'(k) {
    crack(k, 0, 0.1);
    crack(k, 0.055, 0.075);
    crack(k, 0.11, 0.065);
    crackle(k, 0.16, 7, 0.04);
    k.tone({ freq: 98, to: 41, at: 0.02, decay: 0.55, gain: 0.14 });
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const NIB_SOUNDS: Record<string, SoundFn<never>> = sounds;

export const NIB_SKILLS: Record<string, (k: Kit) => void> = {
  // The arm comes down; `nib:set` has the tick.
  set_nib(k) {
    drag(k, 0, 0.1, 1300, 3400, 0.035);
  },
  // The pen is put to the page; `nib:rule` and `nib:beam` follow.
  ruled_bolt(k) {
    tick(k, 0, 1900, 0.016);
  },
  // The lunge along sparks.
  back_to_nib(k) {
    k.noise({ freq: 620, to: 3100, glide: 0.18, q: 1.1, attack: 0.04, decay: 0.16, gain: 0.06 });
    crackle(k, 0.03, 4, 0.028);
  },
};
