// PK, duels, vendettas, direct trade, the market and the mail (docs/audio.md). `trade:*`, `market:*` and `mail:*` play
// on the Interface volume.
import type { Kit, SoundFn } from './vendor/audio';

/** Two coins on a counter. */
function coins(k: Kit, at: number, gain = 0.045): void {
  k.bell(2093, { at, decay: 0.18, gain });
  k.bell(2637, { at: at + 0.07, decay: 0.28, gain });
}

/** Paper handled: an envelope, a stall's ledger. */
function paper(k: Kit, at = 0): void {
  k.noise({ freq: 2600, to: 1200, glide: 0.12, q: 0.9, at, attack: 0.02, decay: 0.13, gain: 0.045 });
}

export const SOCIAL_SOUNDS: Record<string, SoundFn> = {
  // The 10 s channel into a combat mode has begun.
  'pk:channel'(k) {
    k.tone({ type: 'sawtooth', cutoff: 700, freq: 98, to: 147, glide: 0.8, attack: 0.3, decay: 0.7, gain: 0.07 });
  },
  // A combat mode is on: a blade drawn.
  'pk:flag'(k) {
    k.noise({ freq: 1800, to: 6200, glide: 0.18, q: 3.5, attack: 0.04, decay: 0.28, gain: 0.07 });
    k.bell(1480, { bus: 'chime', at: 0.17, decay: 0.9, gain: 0.045 });
    k.tone({ freq: 110, to: 82, at: 0.02, decay: 0.35, gain: 0.09 });
  },
  'pk:peace'(k) {
    for (const [i, step] of [3, 0].entries())
      k.bell(k.key(step, 69), { bus: 'chime', at: i * 0.16, decay: 1.2, gain: 0.045 });
  },
  // The name turns orange: attacked first.
  'pk:aggressor'(k) {
    for (const at of [0, 0.15])
      k.tone({ type: 'sawtooth', cutoff: 1100, freq: 277, at, attack: 0.01, decay: 0.13, gain: 0.07 });
  },
  // The name turns red.
  'pk:red'(k) {
    k.tone({ type: 'sawtooth', cutoff: 600, freq: 123, to: 92, attack: 0.05, hold: 0.2, decay: 0.9, gain: 0.11 });
    k.tone({ type: 'sawtooth', cutoff: 600, freq: 130.8, to: 98, attack: 0.05, hold: 0.2, decay: 0.9, gain: 0.08 });
    k.bell(98 * 2, { bus: 'chime', decay: 2, gain: 0.07 });
  },
  // A lawful kill of another player.
  'pk:kill'(k) {
    k.tone({ freq: 140, to: 48, decay: 0.45, gain: 0.18 });
    k.bell(k.key(3, 62), { bus: 'chime', at: 0.2, decay: 1.4, gain: 0.055 });
  },
  // An unlawful one: the same blow and a sour toll.
  'pk:murder'(k) {
    k.tone({ freq: 140, to: 40, decay: 0.55, gain: 0.2 });
    k.bell(185, { bus: 'chime', at: 0.22, decay: 2.6, gain: 0.09 });
    k.bell(196, { bus: 'chime', at: 0.22, decay: 2.2, gain: 0.06 });
  },
  // Another player brought us down (`player:died` sounds too).
  'pk:slain'(k) {
    k.bell(147, { bus: 'chime', at: 0.5, decay: 2.8, gain: 0.08 });
  },
  'pk:vendetta'(k) {
    for (const [i, freq] of [196, 185].entries())
      k.tone({
        bus: 'chime',
        type: 'sawtooth',
        cutoff: 900,
        freq,
        at: i * 0.28,
        attack: 0.04,
        hold: 0.1,
        decay: 0.8,
        gain: 0.065,
      });
  },
  'pk:vendetta:done'(k) {
    k.bell(k.key(0, 50), { bus: 'chime', decay: 3, gain: 0.09 });
    k.bell(k.key(3, 62), { bus: 'chime', at: 0.4, decay: 2, gain: 0.05 });
  },

  'duel:invite'(k) {
    for (const at of [0, 0.2])
      k.tone({ bus: 'chime', type: 'triangle', freq: k.key(3, 62), at, attack: 0.01, decay: 0.2, gain: 0.08 });
  },
  // Three beats of the countdown.
  'duel:countdown'(k) {
    for (let i = 0; i < 3; i++) {
      k.tone({ type: 'triangle', freq: 440, at: i, attack: 0.004, decay: 0.14, gain: 0.09 });
      k.tone({ freq: 98, to: 60, at: i, decay: 0.2, gain: 0.1 });
    }
  },
  'duel:fight'(k) {
    k.tone({
      type: 'sawtooth',
      cutoff: 1500,
      freq: 440,
      to: 880,
      glide: 0.1,
      attack: 0.01,
      hold: 0.12,
      decay: 0.4,
      gain: 0.07,
    });
    k.noise({ freq: 4200, q: 2, attack: 0.004, decay: 0.35, gain: 0.05 });
  },
  'duel:won'(k) {
    for (const [i, step] of [0, 3, 5, 8].entries())
      k.bell(k.key(step, 62), { bus: 'chime', at: i * 0.1, decay: 1.8, gain: 0.065 });
  },
  'duel:lost'(k) {
    for (const [i, freq] of [294, 247, 196].entries())
      k.tone({ bus: 'chime', type: 'triangle', freq, at: i * 0.2, attack: 0.02, decay: 0.6, gain: 0.07 });
  },

  'trade:asked'(k) {
    k.bell(k.key(3, 74), { decay: 0.5, gain: 0.055 });
    k.bell(k.key(3, 74), { at: 0.18, decay: 0.7, gain: 0.055 });
  },
  'trade:open'(k) {
    paper(k);
    k.bell(k.key(2, 74), { at: 0.09, decay: 0.6, gain: 0.04 });
  },
  'trade:offer'(k) {
    paper(k);
    k.tone({ type: 'triangle', freq: 520, to: 600, at: 0.05, decay: 0.07, gain: 0.04 });
  },
  'trade:lock'(k) {
    k.tone({ type: 'square', freq: 210, to: 150, attack: 0.002, decay: 0.05, gain: 0.045 });
    k.noise({ freq: 3200, q: 3, at: 0.035, attack: 0.002, decay: 0.035, gain: 0.05 });
  },
  'trade:done'(k) {
    coins(k, 0);
    coins(k, 0.16);
    k.bell(k.key(5, 74), { at: 0.34, decay: 0.9, gain: 0.05 });
  },

  'market:list'(k) {
    paper(k);
    k.tone({ freq: 180, to: 120, at: 0.12, decay: 0.1, gain: 0.09 });
  },
  'market:buy'(k) {
    coins(k, 0);
    paper(k, 0.12);
  },
  'market:cancel'(k) {
    paper(k);
    k.tone({ type: 'triangle', freq: 480, to: 320, at: 0.08, decay: 0.14, gain: 0.05 });
  },
  // Something of ours sold: the gold waits in the mail.
  'market:sale'(k) {
    for (let i = 0; i < 3; i++) coins(k, i * 0.11, 0.04);
    k.bell(k.key(5, 69), { bus: 'chime', at: 0.4, decay: 1.4, gain: 0.05 });
  },
  'mail:arrive'(k) {
    paper(k);
    k.bell(k.key(3, 69), { bus: 'chime', at: 0.12, decay: 0.9, gain: 0.06 });
    k.bell(k.key(7, 69), { bus: 'chime', at: 0.28, decay: 1.2, gain: 0.05 });
  },
  'mail:take'(k) {
    paper(k);
    paper(k, 0.1);
    k.bell(k.key(5, 74), { at: 0.2, decay: 0.5, gain: 0.04 });
  },
};
