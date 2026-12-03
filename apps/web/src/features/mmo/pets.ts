// The tamer's companions on the HUD (docs/content/variety.md): one frame per roster entry with its life and the
// time until a fallen one comes back, and the three orders. `onOwner` runs for every owner message and writes
// primitive signals only, so nothing redraws until a value changes; names are looked up when an entry changes.
import { batch, signal, type Signal } from '@preact/signals';
import { content } from '@repo/contract';
import { ZONE_OWNER, type ZoneAction } from '@repo/engine';

import type { ContentText } from '../../shared/i18n/content-text';

/** `rb_sim_world::zone::systems::pets::PetOrder`. */
export const PET_ORDER = { attack: 0, guard: 1, heel: 2, town: 3 } as const;
/** Roster entries (`pets::PET_SLOTS`). */
export const PET_ENTRIES = 3;
const NONE = 0xffff;

/** The pack's stance (`orders::Stance`). */
export const PET_STANCE = { free: 0, fan: 1, close: 2 } as const;
/** `rb_sim_netcode::zone::pet_bits`, above the order and the stance in the order byte. */
const SHARED = 1 << 4;
const GREAT = 1 << 5;
const GONE = 1 << 6;

export interface PetFrame {
  /** `PET_KEYS` row, or -1 for an empty entry. */
  pet: Signal<number>;
  name: Signal<string>;
  /** 0..1, two decimals; 0 while it is down. */
  hp: Signal<number>;
  bond: Signal<number>;
  /** Whole seconds until a fallen one comes back, 0 while it is out. */
  back: Signal<number>;
}

export class Pets {
  /** Entries the build opens (0: not a tamer). */
  readonly slots = signal(0);
  readonly order = signal<number>(PET_ORDER.attack);
  /** `PET_STANCE`. */
  readonly stance = signal<number>(PET_STANCE.free);
  /** The roster shares one life bar; it is one great beast; nothing may be drawn (the pack is down, or the beast
   *  fell in its owner's place). */
  readonly shared = signal(false);
  readonly great = signal(false);
  readonly gone = signal(false);
  /** Closed in: about how many seconds the resource still pays for it, 0 when not known. */
  readonly hold = signal(0);
  readonly frames: readonly PetFrame[];
  private send: (a: ZoneAction) => void = () => {};
  private readonly text: ContentText;

  constructor(text: ContentText) {
    this.text = text;
    const f: PetFrame[] = [];
    for (let i = 0; i < PET_ENTRIES; i++) {
      f.push({ pet: signal(-1), name: signal(''), hp: signal(0), bond: signal(0), back: signal(0) });
    }
    this.frames = f;
  }

  bind(send: (a: ZoneAction) => void): void {
    this.send = send;
  }

  /** Sends an order (`PET_ORDER`). */
  command(order: number): void {
    this.send({ kind: 'pet', order });
  }

  /** Reads the owner words of one message. */
  onOwner(w: Uint32Array, tick: number, tickHz: number): void {
    const head = w[ZONE_OWNER.PETS] ?? 0;
    batch(() => {
      this.order.value = head & 3;
      this.stance.value = (head >>> 2) & 3;
      this.shared.value = (head & SHARED) !== 0;
      this.great.value = (head & GREAT) !== 0;
      this.gone.value = (head & GONE) !== 0;
      this.slots.value = (head >>> 8) & 0xff;
      for (let i = 0; i < PET_ENTRIES; i++) {
        const f = this.frames[i] as PetFrame;
        const at = ZONE_OWNER.PET + i * 3;
        const a = w[at] ?? 0;
        const b = w[at + 1] ?? 0;
        const ready = w[at + 2] ?? 0;
        const row = (a >>> 16) & 0xffff;
        const pet = row === NONE ? -1 : row;
        if (f.pet.value !== pet) {
          f.pet.value = pet;
          const key = pet >= 0 ? content.PET_KEYS[pet] : undefined;
          f.name.value = key ? (this.text[`pet.${key}.name`] ?? key) : '';
        }
        f.hp.value = Math.round(((b & 0xff) / 255) * 100) / 100;
        f.bond.value = (b >>> 8) & 0xff;
        f.back.value = ready > tick ? Math.ceil((ready - tick) / Math.max(1, tickHz)) : 0;
      }
    });
  }
}
