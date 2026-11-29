// Sounds of our own, added to the vendored table (docs/audio.md, "How to add a sound"). A sound is written with the
// kit's `tone`, `noise`, `bell` and `piano`; it runs once, when the event happens. The classes' are in
// class-voices.ts, the companions' in pet-sounds.ts.
import { CLASS_SKILLS, CLASS_SOUNDS } from './class-voices';
import { PET_SOUNDS } from './pet-sounds';
import type { Kit, SoundFn } from './vendor/audio';

/** New events. A name here replaces the vendored sound of the same name. */
export const GAME_SOUNDS: Record<string, SoundFn<never>> = {
  ...CLASS_SOUNDS,
  ...PET_SOUNDS,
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

/**
 * One skill's own sound, by its content key; it wins over its behaviour's. Every skill in content has one, built from
 * its class, behaviour and element (class-voices.ts); a hand-written one goes after the spread.
 */
export const SKILLS: Record<string, (k: Kit) => void> = { ...CLASS_SKILLS };
