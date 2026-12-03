// The Warden's branches (docs/audio.md): each has a material of its own, so they are told apart by ear as by eye. The
// Ledger is a nib and paper, the Oath fire in iron, the Wall oak and chalk. `weight` is 0 to 1: how much was written,
// collected or soaked.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** A nib across paper. */
function scratch(k: Kit, at: number, len: number, gain: number): void {
  k.noise({ freq: 3400, to: 1900, glide: len, q: 3, at, attack: 0.006, decay: len, gain });
}

/** A blow on boards. */
function knock(k: Kit, at: number, weight: number, gain: number): void {
  k.tone({ type: 'triangle', freq: 196 - 70 * weight, to: 92 - 30 * weight, at, decay: 0.12 + 0.16 * weight, gain });
  k.noise({ filter: 'lowpass', freq: 1500, to: 320, at, attack: 0.002, decay: 0.07 + 0.08 * weight, gain: gain * 0.7 });
}

/** Flames caught by the air. */
function flare(k: Kit, at: number, len: number, gain: number, rise: boolean): void {
  k.noise({
    freq: rise ? 500 : 1800,
    to: rise ? 2200 : 420,
    glide: len,
    q: 0.9,
    at,
    attack: len * 0.3,
    decay: len,
    gain,
  });
}

const sounds = {
  'debt:write'(k, { weight = 0 }) {
    scratch(k, 0, 0.07, 0.03);
    k.tone({ type: 'triangle', freq: k.key(Math.round(weight * 9), 60), at: 0.03, decay: 0.06, gain: 0.018 });
  },
  // The stroke across the four, then the same twice for ten.
  'debt:five'(k) {
    scratch(k, 0, 0.16, 0.06);
    k.bell(k.key(4, 69), { at: 0.09, decay: 0.5, gain: 0.04 });
  },
  'debt:ten'(k) {
    scratch(k, 0, 0.12, 0.06);
    scratch(k, 0.11, 0.16, 0.06);
    k.bell(k.key(4, 69), { at: 0.1, decay: 0.5, gain: 0.04 });
    k.bell(k.key(7, 69), { at: 0.2, decay: 0.9, gain: 0.05 });
  },
  'debt:lapse'(k) {
    k.tone({ type: 'triangle', freq: 330, to: 196, glide: 0.2, attack: 0.01, decay: 0.24, gain: 0.03 });
  },
  // Paper torn across and coin on the counter: the more was owed, the longer.
  'debt:collect'(k, { weight = 0 }) {
    k.noise({ freq: 2600, to: 900, glide: 0.2, q: 0.8, attack: 0.01, decay: 0.16 + 0.22 * weight, gain: 0.07 });
    const coins = 1 + Math.round(weight * 5);
    for (let i = 0; i < coins; i++) k.bell(1760 + 196 * i, { at: 0.07 + i * 0.045, decay: 0.2, gain: 0.032 });
    k.tone({ freq: 110, to: 55, at: 0.02, decay: 0.16 + 0.24 * weight, gain: 0.06 + 0.1 * weight });
  },
  'debt:back'(k) {
    k.bell(k.key(2, 69), { decay: 0.3, gain: 0.045 });
    k.bell(k.key(6, 69), { at: 0.08, decay: 0.5, gain: 0.05 });
  },
  // Somebody wrote on the hero.
  'debt:onme'(k) {
    scratch(k, 0, 0.14, 0.06);
    k.tone({ type: 'sawtooth', cutoff: 800, freq: 185, to: 174, at: 0.05, attack: 0.01, decay: 0.3, gain: 0.06 });
  },
  'oath:line'(k) {
    flare(k, 0, 0.5, 0.05, true);
    k.noise({ freq: 4200, q: 5, at: 0.2, attack: 0.002, decay: 0.03, gain: 0.03 });
    k.noise({ freq: 3600, q: 5, at: 0.31, attack: 0.002, decay: 0.03, gain: 0.025 });
  },
  'oath:cross'(k) {
    flare(k, 0, 0.18, 0.075, false);
    k.tone({ freq: 150, to: 60, decay: 0.16, gain: 0.09 });
  },
  'oath:take'(k) {
    flare(k, 0, 0.3, 0.06, true);
    k.tone({ type: 'sawtooth', cutoff: 1200, freq: 220, to: 440, glide: 0.24, attack: 0.02, decay: 0.26, gain: 0.04 });
  },
  'oath:wave'(k, { weight = 0 }) {
    flare(k, 0, 0.25 + 0.3 * weight, 0.06 + 0.04 * weight, false);
    if (weight > 0.6) k.tone({ freq: 92, to: 41, at: 0.02, decay: 0.5, gain: 0.16 });
  },
  'door:up'(k) {
    knock(k, 0, 0.2, 0.09);
    knock(k, 0.07, 0.4, 0.11);
  },
  'door:knock'(k, { weight = 0 }) {
    knock(k, 0, weight, 0.12);
  },
  // Caught at once: the bar drops, and iron rings over it.
  'door:free'(k) {
    knock(k, 0, 0.8, 0.16);
    k.bell(k.key(5, 69), { at: 0.02, decay: 1.1, gain: 0.07 });
    k.bell(k.key(9, 69), { at: 0.07, decay: 1.4, gain: 0.05 });
  },
  'door:shove'(k, { weight = 0 }) {
    knock(k, 0, 0.4 + 0.6 * weight, 0.14 + 0.1 * weight);
    k.noise({ filter: 'lowpass', freq: 700, to: 120, at: 0.02, attack: 0.02, decay: 0.2 + 0.5 * weight, gain: 0.08 });
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const BRANCH_SOUNDS: Record<string, SoundFn<never>> = sounds;
