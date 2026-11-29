// Quests, titles, puzzles, dialogue, cutscenes and the `play_cue` sound and music cues (docs/audio.md). `dialog:*`
// plays on the Interface volume.
import type { SoundFn } from './vendor/audio';

/** A `cues.json` row of kind `sound` or `music`, by its id: the sound it plays. */
export const CUE_SOUNDS: Readonly<Record<string, string>> = {
  spill_alarm: 'cue:spill_alarm',
  inkwell_theme: 'cue:inkwell_theme',
};

export const STORY_SOUNDS: Record<string, SoundFn> = {
  'quest:offer'(k) {
    k.bell(k.key(2, 74), { bus: 'chime', decay: 0.7, gain: 0.04 });
    k.bell(k.key(4, 74), { bus: 'chime', at: 0.16, decay: 1, gain: 0.035 });
  },
  'quest:accept'(k) {
    // A pencil stroke, then two notes going up.
    k.noise({ freq: 2600, to: 4200, glide: 0.14, q: 2, attack: 0.03, decay: 0.14, gain: 0.04 });
    k.piano(k.key(0, 57), { bus: 'chime', strings: 1, at: 0.12, gain: 0.16 });
    k.piano(k.key(3, 57), { bus: 'chime', strings: 1, at: 0.32, gain: 0.17 });
  },
  'quest:progress'(k) {
    k.bell(k.key(5, 74), { decay: 0.35, gain: 0.04 });
  },
  'quest:step'(k) {
    k.noise({ freq: 3000, to: 1800, q: 2, attack: 0.01, decay: 0.1, gain: 0.035 });
    k.bell(k.key(2, 74), { bus: 'chime', at: 0.08, decay: 0.7, gain: 0.05 });
    k.bell(k.key(5, 74), { bus: 'chime', at: 0.2, decay: 1, gain: 0.05 });
  },
  'quest:ready'(k) {
    for (const [i, step] of [3, 5, 8].entries())
      k.bell(k.key(step, 69), { bus: 'chime', at: i * 0.12, decay: 1.4, gain: 0.055 });
  },
  'quest:complete'(k) {
    for (const [i, step] of [0, 2, 3, 5].entries())
      k.piano(k.key(step, 57), { bus: 'chime', strings: 1, ring: 0.6, at: i * 0.13, gain: 0.16 });
    for (const step of [0, 3, 5, 7])
      k.piano(k.key(step, 57), { bus: 'chime', strings: 1, ring: 1, at: 0.65, gain: 0.13 });
    k.bell(k.key(10, 57), { bus: 'chime', at: 0.85, decay: 2, gain: 0.035 });
  },
  'quest:fail'(k) {
    for (const [i, freq] of [330, 311, 247].entries())
      k.tone({ bus: 'chime', type: 'triangle', cutoff: 800, freq, at: i * 0.24, attack: 0.04, decay: 0.7, gain: 0.07 });
  },
  'title:earned'(k) {
    for (const [i, step] of [0, 3, 5, 8].entries())
      k.tone({
        bus: 'chime',
        type: 'sawtooth',
        cutoff: 1400,
        freq: k.key(step, 55),
        at: i * 0.14,
        attack: 0.03,
        hold: 0.1,
        decay: 0.7,
        gain: 0.045,
      });
    k.bell(k.key(10, 62), { bus: 'chime', at: 0.6, decay: 2.2, gain: 0.05 });
  },
  'puzzle:right'(k) {
    k.bell(k.key(3, 69), { bus: 'chime', decay: 0.9, gain: 0.06 });
    k.bell(k.key(7, 69), { bus: 'chime', at: 0.1, decay: 1.3, gain: 0.05 });
  },
  'puzzle:wrong'(k) {
    k.tone({ type: 'triangle', cutoff: 600, freq: 208, to: 156, glide: 0.2, decay: 0.34, gain: 0.1 });
  },

  // A few soft syllables for a line of dialogue; `pitch` is the speaker's.
  'dialog:blip'(k, { pitch }) {
    const base = 340 * (typeof pitch === 'number' ? pitch : 1);
    for (let i = 0; i < 4; i++) {
      const freq = base * (0.88 + Math.random() * 0.3);
      k.tone({
        type: 'triangle',
        cutoff: 1600,
        freq,
        to: freq * 0.9,
        at: i * 0.075,
        attack: 0.006,
        decay: 0.05,
        gain: 0.04,
      });
    }
  },

  'cutscene:start'(k) {
    k.noise({ filter: 'lowpass', freq: 200, to: 1400, glide: 0.9, attack: 0.7, decay: 0.6, gain: 0.06 });
    for (const step of [0, 3, 5])
      k.tone({ bus: 'chime', freq: k.key(step, 50), at: 0.2, attack: 0.7, hold: 0.3, decay: 1.6, gain: 0.04 });
    k.bell(k.key(0, 62), { bus: 'chime', at: 0.9, decay: 2.4, gain: 0.05 });
  },
  // A page turning.
  'cutscene:beat'(k) {
    k.noise({ freq: 1400, to: 3800, glide: 0.16, q: 0.8, attack: 0.04, decay: 0.16, gain: 0.04 });
    k.piano(k.key(2, 57), { bus: 'chime', strings: 1, at: 0.1, gain: 0.08 });
  },
  'cutscene:end'(k) {
    k.noise({ freq: 2400, to: 400, glide: 0.4, q: 0.7, attack: 0.05, decay: 0.45, gain: 0.045 });
    k.bell(k.key(0, 69), { bus: 'chime', at: 0.15, decay: 1.4, gain: 0.04 });
  },

  'cue:spill_alarm'(k) {
    for (let i = 0; i < 6; i++) k.bell(i % 2 ? 622 : 830, { bus: 'chime', at: i * 0.2, decay: 0.35, gain: 0.07 });
    k.noise({ filter: 'lowpass', freq: 500, to: 150, attack: 0.4, hold: 0.4, decay: 0.8, gain: 0.07 });
  },
  // The Inkwell's few notes: low, slow, falling.
  'cue:inkwell_theme'(k) {
    for (const [i, freq] of [220, 207.65, 164.81, 146.83, 110].entries())
      k.piano(freq, { bus: 'chime', strings: 1, ring: 0.9, at: i * 0.55, gain: 0.2 });
    k.tone({ bus: 'chime', type: 'sawtooth', cutoff: 380, freq: 55, attack: 0.8, hold: 1.8, decay: 1.8, gain: 0.07 });
  },
};
