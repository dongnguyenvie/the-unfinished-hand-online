// Frost-Ink (docs/audio.md): chalk on slate, thin ice and high chimes. `FROST_SOUNDS` are cues (`frost:*`)
// the drawing asks for with a `weight` of 0 to 1; `FROST_SKILLS` replace a skill's cast sound, by content key.
import type { Kit, SoundFn } from './vendor/audio';

export const FROST_SOUNDS: Record<string, SoundFn<never>> = {};

export const FROST_SKILLS: Record<string, (k: Kit) => void> = {};
