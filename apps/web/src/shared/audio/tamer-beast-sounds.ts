// The Great Beast's heard (docs/audio.md). `weight` is 0 to 1.
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

const sounds = {} satisfies Record<string, SoundFn<Weighed>>;

export const BEAST_SOUNDS: Record<string, SoundFn<never>> = sounds;

/** Casts with a voice of their own, by skill key; the others keep class-voices.ts's. */
export const BEAST_VOICES: Record<string, (k: Kit) => void> = {};
