// The Glossator's branches (docs/audio.md): the Red-Pen is a teacher's nib and rubber stamp, the Sketch-Guard a ruler,
// graphite and an eraser, the Blank Page a soft pen, paper and a small bell. `weight` is 0 to 1.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

const sounds = {} satisfies Record<string, SoundFn<Weighed>>;

export const GLOSS_SOUNDS: Record<string, SoundFn<never>> = sounds;

/** Casts with a voice of their own, by skill key; the others keep class-voices.ts's. */
export const GLOSS_VOICES: Record<string, (k: Kit) => void> = {};
