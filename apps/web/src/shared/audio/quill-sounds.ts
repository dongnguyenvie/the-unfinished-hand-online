// The Bristlehog's two moves (docs/audio.md, docs/content/skill-effects.md §4.6), written with the vendored kit: dry
// quills on paper. Each has a repeat gap in `vendor/audio.js`, so a pack winding up together is heard as one or two.
import type { SoundFn, SoundPayload } from './vendor/audio';

const pitchOf = (p: SoundPayload): number => (typeof p.pitch === 'number' ? p.pitch : 1) * (0.95 + Math.random() * 0.1);

export const QUILL_SOUNDS: Readonly<Record<string, SoundFn>> = {
  // Two stamps and a grunt, then the quills close up.
  'quill:tuck'(k, payload) {
    const p = pitchOf(payload);
    for (let i = 0; i < 2; i++) {
      k.noise({ filter: 'lowpass', freq: 420 * p, to: 130, at: i * 0.17, attack: 0.003, decay: 0.1, gain: 0.11 });
    }
    k.tone({ type: 'sawtooth', cutoff: 620, freq: 150 * p, to: 205 * p, attack: 0.02, decay: 0.2, gain: 0.05 });
    k.noise({ freq: 1500 * p, to: 4200 * p, glide: 0.3, q: 3, at: 0.36, attack: 0.16, decay: 0.12, gain: 0.04 });
  },
  // The ball on the paper: a low rumble, and the quills tick by slower and slower.
  'quill:roll'(k, payload) {
    const p = pitchOf(payload);
    k.noise({ filter: 'lowpass', freq: 520 * p, to: 190, attack: 0.04, hold: 0.45, decay: 0.35, gain: 0.1 });
    for (let i = 0; i < 4; i++) {
      const at = 0.05 + i * 0.14 + i * i * 0.02;
      k.noise({ freq: (2900 - i * 260) * p, q: 5, at, attack: 0.002, decay: 0.04, gain: 0.045 });
    }
  },
  // The quills stand up and shake.
  'quill:rattle'(k, payload) {
    const p = pitchOf(payload);
    for (let i = 0; i < 5; i++) {
      const freq = (2500 + i * 330) * p;
      k.noise({ freq, q: 7, at: i * 0.13, attack: 0.002, decay: 0.05, gain: 0.03 + i * 0.008 });
    }
    k.tone({
      type: 'sawtooth',
      cutoff: 560,
      freq: 118 * p,
      to: 176 * p,
      attack: 0.12,
      hold: 0.3,
      decay: 0.2,
      gain: 0.04,
    });
  },
  // They fly, and stick in the ground.
  'quill:burst'(k, payload) {
    const p = pitchOf(payload);
    k.noise({ freq: 1300 * p, to: 4600 * p, glide: 0.1, q: 1.2, attack: 0.004, decay: 0.15, gain: 0.13 });
    k.tone({ type: 'triangle', freq: 240 * p, to: 95 * p, attack: 0.003, decay: 0.13, gain: 0.08 });
    for (let i = 0; i < 3; i++) {
      k.noise({ freq: (1750 - i * 210) * p, q: 8, at: 0.17 + i * 0.045, attack: 0.002, decay: 0.05, gain: 0.05 });
    }
  },
};
