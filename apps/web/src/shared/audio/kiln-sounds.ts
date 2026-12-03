// The Kiln (docs/audio.md): a low furnace, fired clay that knocks and cracks. `KILN_SOUNDS` are cues (`kiln:*`)
// the drawing asks for with a `weight` of 0 to 1; `KILN_SKILLS` replace a skill's cast sound, by content key.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

/** Fired clay struck: a short hollow note with grit on it. */
function clay(k: Kit, at: number, freq: number, gain: number): void {
  k.tone({ type: 'triangle', freq, to: freq * 0.82, at, attack: 0.001, decay: 0.07, gain });
  k.tone({ freq: freq * 2.63, at, attack: 0.001, decay: 0.035, gain: gain * 0.45 });
  k.noise({ freq: freq * 4.1, q: 3, at, attack: 0.001, decay: 0.018, gain: gain * 0.6 });
}

/** The furnace: a low roar that swells and dies. */
function roar(k: Kit, at: number, len: number, gain: number, from: number, to: number): void {
  k.noise({ filter: 'lowpass', freq: from, to, glide: len, at, attack: len * 0.25, decay: len, gain });
}

/** Glaze giving way: a hard ceramic crack, then thin pieces ringing as they fall. */
function crack(k: Kit, at: number, pieces: number, gain: number): void {
  k.noise({ filter: 'highpass', freq: 2400, at, attack: 0.001, decay: 0.035, gain });
  k.noise({ freq: 1500, to: 800, glide: 0.07, q: 2.2, at: at + 0.008, attack: 0.001, decay: 0.08, gain: gain * 0.8 });
  for (let i = 0; i < pieces; i++) {
    const when = at + 0.035 + i * 0.029 + ((i * 5) % 3) * 0.011;
    clay(k, when, 900 + ((i * 7) % 5) * 190, gain * 0.25);
  }
}

const sounds = {
  // The low hum of the shell, higher and fuller with more Heat.
  'kiln:hum'(k, { weight = 0 }) {
    const base = 62 + 42 * weight;
    k.tone({ freq: base, to: base * 1.06, glide: 0.7, attack: 0.25, decay: 0.6, gain: 0.022 + 0.022 * weight });
    k.tone({
      type: 'sawtooth',
      cutoff: 320 + 380 * weight,
      freq: base * 1.5,
      to: base * 1.58,
      glide: 0.7,
      attack: 0.3,
      decay: 0.5,
      gain: 0.007 + 0.008 * weight,
    });
  },
  // The ceramic crack of a shell that bursts, and the ring of embers going out.
  'kiln:crack'(k) {
    crack(k, 0, 6, 0.1);
    k.tone({ freq: 128, to: 48, at: 0.012, decay: 0.26, gain: 0.1 });
    roar(k, 0.03, 0.3, 0.07, 1700, 240);
  },
  // An enemy's: the same, with a harsh falling note under it.
  'kiln:danger'(k) {
    crack(k, 0, 5, 0.11);
    k.tone({ type: 'sawtooth', cutoff: 1100, freq: 233, to: 116, glide: 0.24, at: 0.01, decay: 0.3, gain: 0.07 });
    roar(k, 0.03, 0.3, 0.08, 2000, 260);
  },
  // The shell gone without a burst: dry pieces.
  'kiln:crumble'(k) {
    crack(k, 0, 3, 0.04);
  },
  // The door dropped and latched, and the fire shut in behind it.
  'kiln:shut'(k) {
    k.noise({ filter: 'lowpass', freq: 900, to: 2600, glide: 0.2, attack: 0.18, decay: 0.03, gain: 0.05 });
    k.tone({ freq: 104, to: 38, at: 0.22, attack: 0.002, decay: 0.34, gain: 0.15 });
    clay(k, 0.22, 196, 0.1);
    clay(k, 0.32, 392, 0.045);
    roar(k, 0.34, 0.8, 0.06, 240, 120);
  },
  // One more cast burned: a brick set, each a step higher.
  'kiln:brick'(k, { weight = 0 }) {
    clay(k, 0.2, 262 * (1 + 0.9 * weight), 0.05 + 0.025 * weight);
    k.noise({ freq: 3600, to: 5200, glide: 0.18, q: 1.2, at: 0.21, attack: 0.02, decay: 0.14, gain: 0.012 });
  },
  // The Vent adds all it can: the kiln rings.
  'kiln:full'(k) {
    k.bell(k.key(2, 62), { at: 0.26, decay: 0.5, gain: 0.04 });
    k.bell(k.key(7, 62), { at: 0.35, decay: 0.9, gain: 0.046 });
    clay(k, 0.26, 620, 0.04);
  },
  // Two thumps: life is near the floor. Louder and a little higher the nearer.
  'kiln:heart'(k, { weight = 0 }) {
    const gain = 0.055 + 0.065 * weight;
    k.tone({ freq: 72 + 14 * weight, to: 44, attack: 0.006, decay: 0.12, gain });
    k.tone({ freq: 60 + 12 * weight, to: 38, at: 0.17, attack: 0.006, decay: 0.15, gain: gain * 0.75 });
    clay(k, 0, 150, gain * 0.14);
  },
  // The door thrown open on all of it: longer, deeper and with more pieces for more casts.
  'kiln:vent'(k, { weight = 0 }) {
    crack(k, 0, 3 + Math.round(8 * weight), 0.08 + 0.04 * weight);
    roar(k, 0.01, 0.4 + 0.7 * weight, 0.1 + 0.08 * weight, 2600 + 1800 * weight, 180);
    k.tone({ freq: 118 - 30 * weight, to: 32, at: 0.01, decay: 0.35 + 0.55 * weight, gain: 0.11 + 0.08 * weight });
    if (weight < 0.45) return;
    k.tone({ type: 'sawtooth', cutoff: 1400, freq: 98, to: 294, glide: 0.35, attack: 0.1, decay: 0.4, gain: 0.04 });
    if (weight < 0.9) return;
    k.bell(k.key(2, 62), { at: 0.08, decay: 1.3, gain: 0.055 });
    k.bell(k.key(9, 62), { at: 0.15, decay: 1.5, gain: 0.04 });
  },
  // The floor: the fire sighs out and the bricks slump. Nothing rings.
  'kiln:burnout'(k) {
    roar(k, 0, 0.7, 0.07, 900, 70);
    k.tone({ type: 'triangle', freq: 196, to: 65, glide: 0.55, attack: 0.02, decay: 0.6, gain: 0.07 });
    for (let i = 0; i < 5; i++) clay(k, 0.12 + i * 0.085, 230 - i * 27, 0.035 - i * 0.004);
  },
  // The door opened by another cast: the latch, and the heat let go.
  'kiln:open'(k) {
    clay(k, 0, 330, 0.05);
    roar(k, 0.04, 0.35, 0.05, 1800, 200);
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const KILN_SOUNDS: Record<string, SoundFn<never>> = sounds;

export const KILN_SKILLS: Record<string, (k: Kit) => void> = {
  // Wet glaze drawn over, then it sets with a high tick of cooling clay. `kiln:hum` is under it.
  crackle_glaze(k) {
    k.noise({ freq: 600, to: 2300, glide: 0.18, q: 1.8, attack: 0.1, decay: 0.12, gain: 0.04 });
    clay(k, 0.18, 523, 0.055);
    clay(k, 0.27, 1175, 0.022);
    k.noise({ filter: 'highpass', freq: 5200, at: 0.34, attack: 0.001, decay: 0.014, gain: 0.02 });
  },
};
