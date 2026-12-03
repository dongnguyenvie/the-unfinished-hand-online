// The Kiln (docs/audio.md): a low furnace, fired clay that knocks and cracks. `KILN_SOUNDS` are cues (`kiln:*`)
// the drawing asks for with a `weight` of 0 to 1; `KILN_SKILLS` replace a skill's cast sound, by content key.
import type { Kit, SoundFn } from './vendor/audio';

export const KILN_SOUNDS: Record<string, SoundFn<never>> = {};

export const KILN_SKILLS: Record<string, (k: Kit) => void> = {};
