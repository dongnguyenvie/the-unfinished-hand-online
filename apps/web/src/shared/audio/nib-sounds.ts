// The Storm-Nib (docs/audio.md): iron pen nibs, small metal ticks and the crack of their lightning. `NIB_SOUNDS` are cues (`nib:*`)
// the drawing asks for with a `weight` of 0 to 1; `NIB_SKILLS` replace a skill's cast sound, by content key.
import type { Kit, SoundFn } from './vendor/audio';

export const NIB_SOUNDS: Record<string, SoundFn<never>> = {};

export const NIB_SKILLS: Record<string, (k: Kit) => void> = {};
