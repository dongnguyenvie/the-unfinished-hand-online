// Sounds of our own, added to the vendored table (docs/audio.md, "How to add a sound"). A sound is written with the
// kit's `tone`, `noise`, `bell` and `piano`; it runs once, when the event happens.
import type { Kit, SoundFn } from './vendor/audio';

/** New events. A name here replaces the vendored sound of the same name. */
export const GAME_SOUNDS: Record<string, SoundFn> = {
  // Names starting `ui:` play on the UI bus.
  'ui:open'(k) {
    k.noise({ freq: 900, to: 2400, glide: 0.1, q: 1.1, attack: 0.02, decay: 0.12, gain: 0.04 });
    k.tone({ type: 'triangle', freq: 440, to: 660, glide: 0.08, attack: 0.005, decay: 0.12, gain: 0.04 });
  },
  'ui:close'(k) {
    k.noise({ freq: 2000, to: 800, glide: 0.1, q: 1.1, attack: 0.01, decay: 0.11, gain: 0.035 });
    k.tone({ type: 'triangle', freq: 560, to: 380, glide: 0.08, attack: 0.005, decay: 0.1, gain: 0.035 });
  },
};

/** Skill behaviours the reference does not have, by `SkillBehavior` name. `melee` plays `swing` instead. */
export const BEHAVIORS: Record<string, (k: Kit, element: string) => void> = {
  beam(k, element) {
    const base = element === 'frost' ? 780 : element === 'fire' ? 220 : element === 'storm' ? 520 : 330;
    k.tone({
      type: 'sawtooth',
      cutoff: 1600,
      freq: base,
      to: base * 1.06,
      attack: 0.05,
      hold: 0.35,
      decay: 0.3,
      gain: 0.04,
    });
    k.noise({ freq: 2200, to: 1600, q: 1.4, attack: 0.05, hold: 0.3, decay: 0.3, gain: 0.05 });
  },
  summon(k) {
    for (const [i, step] of [0, 2, 4].entries()) {
      k.tone({ bus: 'chime', freq: k.key(step, 50), at: i * 0.08, attack: 0.12, decay: 0.8, gain: 0.045 });
    }
    k.noise({ filter: 'lowpass', freq: 500, to: 1600, glide: 0.35, attack: 0.2, decay: 0.35, gain: 0.05 });
  },
  rally(k) {
    for (const step of [0, 3, 5]) {
      k.tone({
        type: 'sawtooth',
        cutoff: 1100,
        freq: k.key(step, 55),
        attack: 0.06,
        hold: 0.2,
        decay: 0.6,
        gain: 0.032,
      });
    }
  },
  command(k) {
    k.tone({ type: 'triangle', freq: 520, to: 780, glide: 0.09, attack: 0.01, decay: 0.16, gain: 0.07 });
    k.tone({ type: 'triangle', freq: 780, to: 620, glide: 0.09, attack: 0.01, decay: 0.18, gain: 0.05, at: 0.14 });
  },
};

/** One skill's own sound, by its content key; it wins over its behaviour's. */
export const SKILLS: Record<string, (k: Kit) => void> = {};
