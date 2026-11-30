// The six classes' sounds (docs/audio.md, "Classes"), in the kit of the vendored synth (procedural-rpg, MIT,
// THIRD_PARTY_NOTICES.md). Each class is one instrument; a skill's sound is its behaviour's gesture played on its
// class's instrument, tinted by its element, at a pitch of its own. Every skill in content gets one without a line
// here. The tables are built once at import; a sound makes nodes only when it plays.
import { content, story } from '@repo/contract';

import type { Kit, SoundFn, SoundPayload } from './vendor/audio';

/** A class's instrument. Steps are pentatonic, in the land's key. */
export interface Voice {
  /** One pitched note. */
  note(k: Kit, step: number, at: number, len: number, gain: number): void;
  /** Its air: noise opening (`rise`) or closing over `len` seconds. */
  air(k: Kit, rise: boolean, at: number, len: number, gain: number): void;
  /** Its blow, `weight` 0..1. */
  strike(k: Kit, weight: number, at: number, amp?: number): void;
  /** What it holds while a channelled skill lasts. */
  drone(k: Kit, seconds: number, bright: number): void;
}

/** A held layer's envelope: in, hold, out, `seconds` long in all. */
const held = (seconds: number, gain: number) => ({
  attack: 0.15,
  hold: Math.max(0.05, seconds - 0.45),
  decay: 0.3,
  gain,
});

export const VOICES: Readonly<Record<string, Voice>> = {
  // Iron and drum: a low, rough saw with an anvil's off-key partial.
  warden: {
    note(k, step, at, len, gain) {
      const f = k.key(step, 43);
      k.tone({ type: 'sawtooth', cutoff: 900, freq: f, at, attack: 0.008, decay: len, gain });
      k.tone({ type: 'triangle', freq: f * 2.76, at, attack: 0.002, decay: len * 0.4, gain: gain * 0.45 });
    },
    air(k, rise, at, len, gain) {
      k.noise({
        filter: 'lowpass',
        freq: rise ? 220 : 1100,
        to: rise ? 1100 : 180,
        at,
        attack: len * 0.35,
        decay: len * 0.65,
        gain,
      });
    },
    strike(k, weight, at, amp = 1) {
      k.tone({ freq: 118, to: 44, at, decay: 0.16 + weight * 0.3, gain: (0.07 + weight * 0.1) * amp });
      k.tone({ type: 'square', cutoff: 2200, freq: 392, to: 370, at, attack: 0.002, decay: 0.07, gain: 0.03 * amp });
      k.noise({
        filter: 'lowpass',
        freq: 900,
        to: 200,
        at,
        attack: 0.003,
        decay: 0.1 + weight * 0.2,
        gain: 0.06 * amp,
      });
    },
    drone(k, seconds, bright) {
      k.noise({ filter: 'lowpass', freq: 260 * bright, ...held(seconds, 0.05) });
      k.tone({ type: 'sawtooth', cutoff: 480, freq: k.key(0, 38), ...held(seconds, 0.035) });
    },
  },
  // Glass and flame: high bells over a breath of fire.
  emberwright: {
    note(k, step, at, len, gain) {
      const f = k.key(step, 69);
      k.tone({ bus: 'chime', freq: f, at, attack: 0.005, decay: len * 1.3, gain: gain * 0.8 });
      k.tone({ bus: 'chime', freq: f * 2.01, at, attack: 0.005, decay: len * 0.6, gain: gain * 0.3 });
    },
    air(k, rise, at, len, gain) {
      k.noise({
        freq: rise ? 500 : 2200,
        to: rise ? 2400 : 420,
        q: 0.9,
        at,
        attack: len * 0.25,
        decay: len * 0.75,
        gain,
      });
    },
    strike(k, weight, at, amp = 1) {
      k.noise({ freq: 2100, q: 3, at, attack: 0.002, decay: 0.05 + weight * 0.08, gain: 0.05 * amp });
      k.tone({
        type: 'triangle',
        freq: 940,
        to: 380,
        at,
        attack: 0.002,
        decay: 0.08 + weight * 0.14,
        gain: 0.06 * amp,
      });
    },
    drone(k, seconds, bright) {
      k.noise({ freq: 1200 * bright, q: 0.6, ...held(seconds, 0.045) });
      k.tone({
        bus: 'chime',
        freq: k.key(0, 62),
        vibrato: { rate: 6, depth: 22 },
        ...held(seconds, 0.025),
      });
    },
  },
  // String and wood: a plucked string, a quick swish, a knock.
  strider: {
    note(k, step, at, len, gain) {
      const f = k.key(step, 57);
      k.tone({
        type: 'triangle',
        freq: f * 1.04,
        to: f,
        glide: 0.04,
        cutoff: Math.min(3200, f * 7),
        cutoffTo: f * 1.5,
        at,
        attack: 0.002,
        decay: len * 0.7,
        gain: gain * 1.2,
      });
    },
    air(k, rise, at, len, gain) {
      k.noise({
        filter: 'highpass',
        freq: rise ? 2200 : 5200,
        to: rise ? 5600 : 2000,
        q: 0.6,
        at,
        attack: len * 0.4,
        decay: len * 0.6,
        gain: gain * 0.7,
      });
    },
    strike(k, weight, at, amp = 1) {
      k.tone({ type: 'triangle', freq: 330, to: 170, at, attack: 0.002, decay: 0.05 + weight * 0.08, gain: 0.1 * amp });
      k.noise({ freq: 1400, q: 4, at, attack: 0.002, decay: 0.03 + weight * 0.04, gain: 0.04 * amp });
    },
    drone(k, seconds, bright) {
      k.noise({ filter: 'highpass', freq: 2600 * bright, q: 0.5, ...held(seconds, 0.022) });
      k.tone({
        type: 'triangle',
        freq: k.key(0, 50),
        vibrato: { rate: 9, depth: 30 },
        ...held(seconds, 0.03),
      });
    },
  },
  // Circuit: filtered squares that step up, a zap.
  cyborg: {
    note(k, step, at, len, gain) {
      const f = k.key(step, 62);
      const env = { type: 'square' as const, attack: 0.002, cutoff: 2600, cutoffTo: 600 };
      k.tone({ ...env, freq: f, at, decay: len * 0.7, gain: gain * 0.55 });
      k.tone({ ...env, freq: f * 2, at: at + 0.045, decay: len * 0.35, gain: gain * 0.3 });
    },
    air(k, rise, at, len, gain) {
      k.noise({
        freq: rise ? 600 : 3800,
        to: rise ? 3800 : 500,
        q: 7,
        at,
        attack: 0.01,
        decay: len,
        gain: gain * 0.6,
      });
    },
    strike(k, weight, at, amp = 1) {
      k.tone({
        type: 'square',
        cutoff: 3000,
        freq: 980,
        to: 66,
        glide: 0.09,
        at,
        decay: 0.07 + weight * 0.14,
        gain: 0.05 * amp,
      });
      k.noise({ filter: 'highpass', freq: 2400, at, attack: 0.002, decay: 0.025 + weight * 0.05, gain: 0.04 * amp });
    },
    drone(k, seconds, bright) {
      k.tone({ type: 'sawtooth', cutoff: 1500 * bright, freq: k.key(0, 45), ...held(seconds, 0.032) });
      k.tone({
        type: 'square',
        cutoff: 2000,
        freq: k.key(3, 57),
        vibrato: { rate: 18, depth: 45 },
        ...held(seconds, 0.014),
      });
    },
  },
  // Whistle and hide: a wavering whistle, a hand drum with a whip's crack.
  tamer: {
    note(k, step, at, len, gain) {
      const f = k.key(step, 76);
      k.tone({
        freq: f * 0.93,
        to: f,
        glide: 0.06,
        at,
        attack: 0.025,
        decay: len,
        gain: gain * 0.8,
        vibrato: { rate: 7, depth: 28 },
      });
    },
    air(k, rise, at, len, gain) {
      k.noise({
        filter: 'lowpass',
        freq: rise ? 420 : 1600,
        to: rise ? 1700 : 380,
        at,
        attack: len * 0.45,
        decay: len * 0.55,
        gain: gain * 0.8,
      });
    },
    strike(k, weight, at, amp = 1) {
      k.noise({ filter: 'highpass', freq: 3400, to: 1800, at, attack: 0.002, decay: 0.035, gain: 0.08 * amp });
      k.tone({ freq: 196, to: 92, at: at + 0.012, decay: 0.08 + weight * 0.16, gain: (0.06 + weight * 0.06) * amp });
    },
    drone(k, seconds, bright) {
      k.noise({ filter: 'lowpass', freq: 700 * bright, ...held(seconds, 0.03) });
      k.tone({ freq: k.key(0, 64), vibrato: { rate: 5, depth: 35 }, ...held(seconds, 0.03) });
    },
  },
  // Pen, ink and paper: a drop of ink, strokes of a nib, a blot.
  glossator: {
    note(k, step, at, len, gain) {
      const f = k.key(step, 57);
      k.tone({ freq: f * 0.5, to: f, glide: 0.05, at, attack: 0.003, decay: len, gain });
      k.tone({ type: 'triangle', freq: f * 3, at: at + 0.04, attack: 0.002, decay: len * 0.25, gain: gain * 0.25 });
    },
    air(k, rise, at, len, gain) {
      // Three strokes of the nib.
      for (let i = 0; i < 3; i++) {
        const f = 3000 + (rise ? i : 2 - i) * 700;
        k.noise({
          freq: f,
          to: f * (rise ? 1.35 : 0.7),
          q: 1.8,
          at: at + (i * len) / 3,
          attack: 0.008,
          decay: Math.max(0.03, len / 4),
          gain: gain * 0.55,
        });
      }
    },
    strike(k, weight, at, amp = 1) {
      k.noise({
        filter: 'lowpass',
        freq: 1700,
        to: 320,
        at,
        attack: 0.003,
        decay: 0.07 + weight * 0.14,
        gain: 0.07 * amp,
      });
      k.tone({ freq: 168, to: 58, at, decay: 0.09 + weight * 0.2, gain: (0.06 + weight * 0.07) * amp });
    },
    drone(k, seconds, bright) {
      k.noise({ freq: 3200 * bright, q: 2.4, ...held(seconds, 0.016) });
      k.tone({ freq: k.key(0, 45), vibrato: { rate: 3.5, depth: 18 }, ...held(seconds, 0.05) });
    },
  },
};

/** What a skill's gesture is told. */
interface Shape {
  step: number;
  /** 0..1 by the skill's category: how big it sounds. */
  weight: number;
  /** Stretches its notes, so two skills of one behaviour differ. */
  stretch: number;
}

type Gesture = (k: Kit, v: Voice, s: Shape) => void;

/** One shape per `SkillBehavior`. What lands later (a blast, a bolt) sounds again from its own event. */
const GESTURES: Readonly<Record<string, Gesture>> = {
  melee(k, v, { step, weight, stretch }) {
    v.strike(k, weight, 0.05);
    v.note(k, step, 0.05, (0.1 + weight * 0.2) * stretch, 0.035);
  },
  projectile(k, v, { step, weight, stretch }) {
    v.air(k, true, 0, 0.16 + weight * 0.12, 0.055);
    v.note(k, step, 0.02, (0.18 + weight * 0.22) * stretch, 0.05);
  },
  nova(k, v, { step, weight, stretch }) {
    v.strike(k, weight, 0);
    v.air(k, false, 0, 0.25 + weight * 0.45, 0.07);
    v.note(k, step - 5, 0, 0.5 * stretch, 0.05);
  },
  blast(k, v, { step, stretch }) {
    v.air(k, true, 0, 0.4 * stretch, 0.065);
    v.note(k, step - 2, 0.05, 0.4 * stretch, 0.045);
    v.note(k, step + 1, 0.2, 0.25, 0.03);
  },
  beam(k, v, { step, stretch }) {
    v.air(k, true, 0, 0.18, 0.045);
    v.note(k, step, 0, 0.26 * stretch, 0.045);
    v.note(k, step + 2, 0.07, 0.3 * stretch, 0.035);
  },
  chain(k, v, { step, stretch }) {
    v.air(k, true, 0, 0.09, 0.045);
    v.note(k, step, 0, 0.12 * stretch, 0.05);
    v.note(k, step + 3, 0.055, 0.12 * stretch, 0.045);
    v.note(k, step + 1, 0.11, 0.16 * stretch, 0.04);
  },
  zone(k, v, { step, stretch }) {
    v.air(k, false, 0, 0.8 * stretch, 0.06);
    v.note(k, step - 5, 0, 0.9 * stretch, 0.045);
    v.note(k, step, 0.24, 0.7 * stretch, 0.032);
  },
  buff(k, v, { step, stretch }) {
    for (let i = 0; i < 3; i++) v.note(k, step + i * 2, i * 0.09, (0.3 + i * 0.1) * stretch, 0.045);
  },
  barrier(k, v, { step, stretch }) {
    v.strike(k, 0.35, 0, 0.7);
    v.note(k, step - 3, 0, 0.9 * stretch, 0.05);
    v.note(k, step, 0.03, 0.9 * stretch, 0.035);
  },
  heal(k, v, { step, stretch }) {
    for (let i = 0; i < 4; i++) v.note(k, step + i, i * 0.11, 0.5 * stretch, 0.035);
  },
  dash(k, v, { step, stretch }) {
    v.air(k, true, 0, 0.22 * stretch, 0.085);
    v.note(k, step, 0, 0.1, 0.03);
  },
  swap(k, v, { step, stretch }) {
    v.air(k, true, 0, 0.16 * stretch, 0.07);
    v.note(k, step + 4, 0, 0.12, 0.04);
    v.note(k, step, 0.09, 0.18 * stretch, 0.035);
  },
  leap(k, v, { step, weight, stretch }) {
    v.air(k, true, 0, 0.34 * stretch, 0.065);
    v.note(k, step, 0, 0.2, 0.035);
    v.strike(k, weight, 0.38 * stretch);
  },
  trap(k, v, { step, stretch }) {
    v.strike(k, 0.15, 0, 0.7);
    v.strike(k, 0.15, 0.11, 0.7);
    v.note(k, step + 3, 0.22, 0.18 * stretch, 0.03);
  },
  inscribe(k, v, { step, stretch }) {
    v.air(k, true, 0, 0.12 * stretch, 0.05);
    v.air(k, true, 0.1, 0.18 * stretch, 0.045);
    v.note(k, step + 2, 0.24, 0.35 * stretch, 0.035);
  },
  mark(k, v, { step, stretch }) {
    v.note(k, step + 5, 0, 0.7 * stretch, 0.05);
    v.note(k, step + 5, 0.17, 0.5 * stretch, 0.024);
  },
  summon(k, v, { step, stretch }) {
    v.air(k, true, 0, 0.42 * stretch, 0.045);
    for (let i = 0; i < 3; i++) v.note(k, step + i * 2, 0.08 + i * 0.08, 0.4 * stretch, 0.032);
  },
  command(k, v, { step, stretch }) {
    v.note(k, step, 0, 0.13 * stretch, 0.055);
    v.note(k, step + 3, 0.12, 0.2 * stretch, 0.05);
  },
  rally(k, v, { step, weight, stretch }) {
    v.strike(k, weight, 0);
    v.note(k, step, 0.02, 0.6 * stretch, 0.04);
    v.note(k, step + 2, 0.02, 0.6 * stretch, 0.032);
    v.note(k, step + 4, 0.02, 0.6 * stretch, 0.028);
  },
};

/** A thin layer of the element over the class's instrument; physical has none. */
function tint(k: Kit, element: string, step: number, at: number): void {
  switch (element) {
    case 'fire':
      k.noise({ freq: 1900, to: 600, q: 1.1, at, attack: 0.02, decay: 0.28, gain: 0.032 });
      break;
    case 'frost':
      k.bell(k.key(step, 81), { bus: 'chime', at, decay: 0.55, gain: 0.025 });
      break;
    case 'storm':
      k.tone({ type: 'square', freq: 1400, to: 2900, glide: 0.04, at, decay: 0.05, gain: 0.018 });
      k.noise({ freq: 3600, q: 2.5, at: at + 0.05, attack: 0.002, decay: 0.05, gain: 0.025 });
      break;
    case 'poison':
      k.tone({ freq: 220, to: 540, glide: 0.08, at: at + 0.05, decay: 0.12, gain: 0.035 });
      k.tone({ freq: 300, to: 640, glide: 0.07, at: at + 0.14, decay: 0.09, gain: 0.025 });
      break;
    case 'shadow':
      k.tone({ freq: k.key(step - 5, 38), at, attack: 0.09, decay: 0.55, gain: 0.04 });
      break;
  }
}

const WEIGHT: Readonly<Record<string, number>> = {
  basic: 0.3,
  core: 0.6,
  defensive: 0.55,
  mobility: 0.5,
  mastery: 0.8,
  ultimate: 1,
};

const ELEMENTS = ['physical', 'fire', 'frost', 'storm', 'poison', 'shadow'] as const;
/** Skills with a sound of the reference's own, which is the Emberwright's already. */
const UPSTREAM = new Set(['emberbolt', 'mend', 'galestep']);

/** One sound per skill in content, by its key. */
function buildSkills(): Record<string, (k: Kit) => void> {
  const out: Record<string, (k: Kit) => void> = {};
  const seen = new Map<number, number>();
  content.SKILL_KEYS.forEach((key, i) => {
    const info = content.SKILL_INFO[i];
    if (!info) return;
    const [, element, behavior, cls] = info;
    const nth = seen.get(cls) ?? 0;
    seen.set(cls, nth + 1);
    const voice = VOICES[content.CLASS_KEYS[cls] ?? ''];
    if (!voice || UPSTREAM.has(key)) return;
    const category = story.SKILLS[i]?.category ?? 'core';
    const shape: Shape = {
      step: (nth * 3) % 10,
      weight: WEIGHT[category] ?? 0.6,
      stretch: 1 + (nth % 4) * 0.11,
    };
    const gesture = GESTURES[behavior] ?? (GESTURES.buff as Gesture);
    const tag = ELEMENTS[element] ?? 'physical';
    const ultimate = category === 'ultimate';
    out[key] = (k) => {
      gesture(k, voice, shape);
      tint(k, tag, shape.step, 0);
      if (ultimate) {
        // An ultimate is announced: a deep blow and the class's note an octave down, ringing on.
        voice.strike(k, 1, 0.02, 0.8);
        voice.note(k, shape.step - 10, 0.02, 1.6, 0.05);
        voice.note(k, shape.step, 0.34, 1.1, 0.03);
      }
    };
  });
  return out;
}

export const CLASS_SKILLS: Readonly<Record<string, (k: Kit) => void>> = buildSkills();

/** A blow of the class's landing: `{element, crit}`. */
type Impact = SoundPayload & { element?: string; crit?: boolean };
/** A channelled skill: `{seconds, element}`. */
type Channel = SoundPayload & { seconds?: number; element?: string };
/** The resource: `{fill}` 0..1. */
type Fill = SoundPayload & { fill?: number };

/** Bright or dull, for the drone's filter. */
const BRIGHT: Readonly<Record<string, number>> = { frost: 1.5, storm: 1.3, fire: 0.85, shadow: 0.6, poison: 0.75 };

/** `hit:`, `channel:`, `resource:gain:`, `resource:full:`, `resource:empty:` and `levelup:` of every class. */
function buildClassSounds(): Record<string, SoundFn<never>> {
  const out: Record<string, SoundFn<never>> = {};
  for (const [cls, v] of Object.entries(VOICES)) {
    out[`hit:${cls}`] = ((k, { element, crit }) => {
      v.strike(k, crit ? 0.6 : 0.25, 0, 0.75);
      v.note(k, crit ? 5 : 0, 0, crit ? 0.22 : 0.08, 0.025);
      if (element) tint(k, element, 0, 0.01);
    }) satisfies SoundFn<Impact>;
    out[`channel:${cls}`] = ((k, { seconds, element }) => {
      v.drone(k, Math.max(0.4, Math.min(12, seconds ?? 1)), BRIGHT[element ?? ''] ?? 1);
    }) satisfies SoundFn<Channel>;
    // Quiet: it plays at every blow of a builder. Higher the fuller the bar is.
    out[`resource:gain:${cls}`] = ((k, { fill }) => {
      v.note(k, 3 + Math.round((fill ?? 0) * 5), 0.09, 0.09, 0.028);
    }) satisfies SoundFn<Fill>;
    out[`resource:full:${cls}`] = (k) => {
      v.note(k, 3, 0, 0.3, 0.032);
      v.note(k, 7, 0.1, 0.5, 0.036);
    };
    out[`resource:empty:${cls}`] = (k) => {
      v.strike(k, 0, 0, 0.35);
      v.note(k, 1, 0.02, 0.1, 0.045);
      v.note(k, -2, 0.12, 0.2, 0.045);
    };
    // After the reference's `levelup` piano, in the hero's own instrument.
    out[`levelup:${cls}`] = (k) => {
      v.strike(k, 0.8, 1.16, 0.7);
      v.note(k, 5, 1.16, 0.4, 0.04);
      v.note(k, 7, 1.32, 0.4, 0.04);
      v.note(k, 10, 1.48, 1.1, 0.045);
    };
  }
  return out;
}

export const CLASS_SOUNDS: Readonly<Record<string, SoundFn<never>>> = buildClassSounds();
