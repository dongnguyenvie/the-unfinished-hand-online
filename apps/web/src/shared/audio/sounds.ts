// Sounds of our own, added to the vendored table (docs/audio.md, "How to add a sound"). A sound is written with the
// kit's `tone`, `noise`, `bell` and `piano`; it runs once, when the event happens. The bigger groups have files of their
// own: class-voices.ts, branch-sounds.ts, gloss-sounds.ts, strider-sounds.ts, tamer-sounds.ts, pet-sounds.ts,
// quill-sounds.ts, story-sounds.ts and social-sounds.ts; the Emberwright's branches are kiln-sounds.ts, frost-sounds.ts
// and nib-sounds.ts.
import { BRANCH_SOUNDS } from './branch-sounds';
import { CLASS_SKILLS, CLASS_SOUNDS } from './class-voices';
import { CREATURE_SOUNDS } from './creature-sounds';
import { FROST_SKILLS, FROST_SOUNDS } from './frost-sounds';
import { GLOSS_SOUNDS, GLOSS_VOICES } from './gloss-sounds';
import { KILN_SKILLS, KILN_SOUNDS } from './kiln-sounds';
import { NIB_SKILLS, NIB_SOUNDS } from './nib-sounds';
import { PET_SOUNDS } from './pet-sounds';
import { QUILL_SOUNDS } from './quill-sounds';
import { SOCIAL_SOUNDS } from './social-sounds';
import { STORY_SOUNDS } from './story-sounds';
import { STRIDER_SKILLS, STRIDER_SOUNDS } from './strider-sounds';
import { TAMER_SOUNDS, TAMER_VOICES } from './tamer-sounds';
import type { Kit, SoundFn } from './vendor/audio';

/** New events. A name here replaces the vendored sound of the same name. */
export const GAME_SOUNDS: Record<string, SoundFn<never>> = {
  ...CLASS_SOUNDS,
  ...BRANCH_SOUNDS,
  ...KILN_SOUNDS,
  ...FROST_SOUNDS,
  ...NIB_SOUNDS,
  ...GLOSS_SOUNDS,
  ...TAMER_SOUNDS,
  ...STRIDER_SOUNDS,
  ...PET_SOUNDS,
  ...CREATURE_SOUNDS,
  ...QUILL_SOUNDS,
  ...STORY_SOUNDS,
  ...SOCIAL_SOUNDS,
  // Meditation: a bowl struck as the hero sits, one quiet ring a breath, two notes on getting up.
  'meditate:start'(k) {
    k.noise({ filter: 'lowpass', freq: 900, to: 260, attack: 0.5, decay: 1.1, gain: 0.035 });
    k.tone({ bus: 'chime', freq: k.key(0, 45), attack: 0.7, hold: 0.4, decay: 1.8, gain: 0.05 });
    k.bell(k.key(0, 57), { bus: 'chime', at: 0.15, decay: 3, gain: 0.06 });
    k.bell(k.key(3, 57), { bus: 'chime', at: 0.6, decay: 2.6, gain: 0.035 });
  },
  'meditate:tick'(k) {
    k.noise({ filter: 'lowpass', freq: 420, to: 700, glide: 0.9, attack: 0.9, decay: 1.2, gain: 0.014 });
    k.bell(k.key(3, 69), { bus: 'chime', at: 0.5, decay: 2.2, gain: 0.022 });
  },
  'meditate:end'(k) {
    k.bell(k.key(2, 62), { bus: 'chime', decay: 1.2, gain: 0.05 });
    k.bell(k.key(5, 62), { bus: 'chime', at: 0.2, decay: 1.6, gain: 0.05 });
  },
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
export const SKILLS: Record<string, (k: Kit) => void> = {
  ...CLASS_SKILLS,
  ...KILN_SKILLS,
  ...FROST_SKILLS,
  ...NIB_SKILLS,
  ...GLOSS_VOICES,
  ...TAMER_VOICES,
  ...STRIDER_SKILLS,
};
