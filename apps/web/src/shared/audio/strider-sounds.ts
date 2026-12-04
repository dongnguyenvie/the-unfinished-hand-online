// The Strider's branches (docs/audio.md): each has a material of its own, told apart by ear as by eye. The Needle is a
// taut thread through cloth, the Wind-Bow paper and moving air, the Bramble dry thorn, twine and a pen. `weight` is 0
// to 1: how many doses wait or pop.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** A short taut string: its note dies fast, a little flat as it goes. */
function pluck(k: Kit, freq: number, at: number, len: number, gain: number): void {
  k.tone({ type: 'triangle', freq, to: freq * 0.96, at, attack: 0.002, decay: len, gain });
  k.tone({ type: 'sine', freq: freq * 3.01, at, attack: 0.001, decay: len * 0.35, gain: gain * 0.35 });
}

/** Cloth drawn past cloth. */
function rustle(k: Kit, at: number, len: number, gain: number): void {
  k.noise({ freq: 1500, to: 700, glide: len, q: 0.7, at, attack: len * 0.35, decay: len * 0.65, gain });
}

/** Paper creased or snapped. */
function paper(k: Kit, at: number, gain: number): void {
  k.noise({ filter: 'highpass', freq: 3200, at, attack: 0.001, decay: 0.035, gain });
  k.noise({ freq: 1900, q: 2, at: at + 0.012, attack: 0.001, decay: 0.05, gain: gain * 0.6 });
}

/** A foot on the road. */
function step(k: Kit, at: number, gain: number): void {
  k.noise({ filter: 'lowpass', freq: 520, to: 180, at, attack: 0.002, decay: 0.05, gain });
}

/** A dry thorn breaking. */
function snap(k: Kit, at: number, freq: number, gain: number): void {
  k.noise({ freq, q: 6, at, attack: 0.001, decay: 0.022, gain });
}

/** One quick stroke of a pen. */
function nib(k: Kit, at: number, len: number, gain: number): void {
  k.noise({ freq: 3300, to: 2100, glide: len, q: 3.2, at, attack: 0.005, decay: len, gain });
}

const sounds = {
  // An Opening shows on the hero's target: a single tight tick of the thread.
  'needle:open'(k) {
    pluck(k, k.key(7, 74), 0, 0.09, 0.035);
  },
  // A loaded shot waits on the string.
  'wind:loaded'(k) {
    k.noise({ freq: 600, to: 2600, glide: 0.18, q: 2, attack: 0.1, decay: 0.1, gain: 0.025 });
    pluck(k, k.key(4, 69), 0.19, 0.22, 0.045);
  },
  // The folded arrow turns at the far end: a whistle that rises all the way home.
  'wind:back'(k) {
    paper(k, 0, 0.05);
    k.tone({ type: 'sine', freq: 640, to: 1750, glide: 0.55, at: 0.03, attack: 0.1, decay: 0.5, gain: 0.04 });
    k.noise({ freq: 900, to: 2700, glide: 0.55, q: 5, at: 0.03, attack: 0.2, decay: 0.38, gain: 0.025 });
  },
  // A dose written on a foe: a wet drop, higher with each one waiting.
  'bramble:dose'(k, { weight = 0 }) {
    k.tone({ freq: 360 + 380 * weight, to: 620 + 520 * weight, glide: 0.05, decay: 0.07, gain: 0.025 });
  },
  // Waiting doses land: they burst, the more the deeper and the longer.
  'bramble:pop'(k, { weight = 0 }) {
    const drops = 2 + Math.round(weight * 5);
    for (let i = 0; i < drops; i++) {
      k.tone({ freq: 240 + 70 * i, to: 520 + 110 * i, glide: 0.05, at: i * 0.035, decay: 0.07, gain: 0.03 });
    }
    k.noise({ filter: 'lowpass', freq: 1200, to: 240, attack: 0.004, decay: 0.14 + 0.2 * weight, gain: 0.07 });
    k.tone({ freq: 130, to: 58, at: 0.02, decay: 0.12 + 0.25 * weight, gain: 0.05 + 0.09 * weight });
  },
  // A cord is crossed: the twang, and the foe's stumble.
  'bramble:trip'(k) {
    k.tone({ type: 'sawtooth', cutoff: 1500, cutoffTo: 500, freq: 262, to: 168, glide: 0.2, decay: 0.24, gain: 0.06 });
    snap(k, 0, 2400, 0.05);
    k.tone({ freq: 104, to: 46, at: 0.11, decay: 0.16, gain: 0.13 });
    k.noise({ filter: 'lowpass', freq: 420, to: 140, at: 0.11, attack: 0.003, decay: 0.14, gain: 0.08 });
  },
  // A trap is laid again: a quick scratch of the pen.
  'bramble:relay'(k) {
    nib(k, 0, 0.06, 0.05);
    nib(k, 0.075, 0.1, 0.06);
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const STRIDER_SOUNDS: Record<string, SoundFn<never>> = sounds;

/** The new skills' own cast sounds, over their class voice (class-voices.ts). Each release falls at its cast time. */
export const STRIDER_SKILLS: Readonly<Record<string, (k: Kit) => void>> = {
  // A short taut string pluck over a cloth rustle.
  thread_through(k) {
    rustle(k, 0, 0.3, 0.07);
    pluck(k, k.key(5, 64), 0.18, 0.16, 0.085);
  },
  // The string creaks back, and paper snaps off it.
  folded_arrow(k) {
    k.tone({ type: 'sawtooth', cutoff: 700, freq: 96, to: 150, glide: 0.38, attack: 0.15, decay: 0.2, gain: 0.025 });
    paper(k, 0.39, 0.11);
    pluck(k, k.key(2, 62), 0.4, 0.14, 0.05);
  },
  // A rush of wind, and feet that come faster.
  run_wind(k) {
    k.noise({ freq: 380, to: 2300, glide: 0.75, q: 0.8, at: 0.1, attack: 0.35, decay: 0.55, gain: 0.075 });
    let at = 0.16;
    for (let i = 0; i < 6; i++) {
      step(k, at, 0.05 + 0.006 * i);
      at += 0.17 - 0.022 * i;
    }
  },
  // Twine pulled tight between two stakes.
  trip_cord(k) {
    k.tone({ type: 'sawtooth', cutoff: 900, freq: 138, to: 214, glide: 0.24, attack: 0.04, decay: 0.24, gain: 0.04 });
    k.noise({ freq: 900, to: 1600, glide: 0.25, q: 7, attack: 0.1, decay: 0.2, gain: 0.045 });
    pluck(k, k.key(0, 52), 0.3, 0.2, 0.06);
    step(k, 0.3, 0.07);
  },
  // Dry thorns crackle shut.
  dead_end(k) {
    k.noise({ filter: 'lowpass', freq: 300, to: 900, glide: 0.4, attack: 0.25, decay: 0.45, gain: 0.07 });
    for (let i = 0; i < 11; i++) snap(k, 0.22 + 0.045 * i + (i % 3) * 0.017, 1700 + ((i * 7) % 5) * 520, 0.075);
    k.tone({ type: 'sawtooth', cutoff: 420, freq: k.key(0, 34), at: 0.4, attack: 0.05, decay: 0.8, gain: 0.05 });
  },
};
