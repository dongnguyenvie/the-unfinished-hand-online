// The Tamer's branches (docs/audio.md), a file a branch, and here what all three share: a Tandem blow. The Pack is
// whistles and light paws, the Great Beast drums and a deep breath, the Lead-Lash leather, metal and a reed. `weight`
// is 0 to 1.
import { BEAST_SOUNDS, BEAST_VOICES } from './tamer-beast-sounds';
import { LASH_SOUNDS, LASH_VOICES } from './tamer-lash-sounds';
import { PACK_SOUNDS, PACK_VOICES } from './tamer-pack-sounds';
import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

type Weighed = SoundPayload & { weight?: number };

const shared = {
  // Two hands on one foe: two claps a hair apart over a low drum, and a bright fifth that rings out. The reward of the
  // class, so it stands out of a fight.
  'tamer:tandem'(k, { weight = 1 }) {
    k.noise({ freq: 1900, to: 700, q: 0.9, attack: 0.001, decay: 0.05, gain: 0.07 + 0.05 * weight });
    k.noise({ freq: 1500, to: 500, q: 0.9, at: 0.045, attack: 0.001, decay: 0.07, gain: 0.08 + 0.06 * weight });
    k.tone({ type: 'sine', freq: 130, to: 55, at: 0.045, decay: 0.2, gain: 0.07 + 0.08 * weight });
    k.bell(k.key(2, 72), { at: 0.06, decay: 0.35, gain: 0.025 + 0.025 * weight });
    k.bell(k.key(7, 72), { at: 0.11, decay: 0.55, gain: 0.025 + 0.03 * weight });
  },
} satisfies Record<string, SoundFn<Weighed>>;

export const TAMER_SOUNDS: Record<string, SoundFn<never>> = {
  ...shared,
  ...PACK_SOUNDS,
  ...BEAST_SOUNDS,
  ...LASH_SOUNDS,
};

export const TAMER_VOICES: Record<string, (k: Kit) => void> = { ...PACK_VOICES, ...BEAST_VOICES, ...LASH_VOICES };
