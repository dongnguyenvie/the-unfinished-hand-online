// The ink flood of the open zone (mmo.md §14.11): the owner words say whether this zone is flooded, the hero's ink
// drops and where the ink chests stand; the quest notes announce floods and answer a chest. `onOwner` and `nearAt`
// run every owner message and every frame: they write primitive signals and arrays in place, and build objects only
// when the chests change.
import { content } from '@repo/contract';
import { ZONE_OWNER, INK_CHEST_SLOTS, type ZoneAction } from '@repo/engine';
import { makeEntity, STORY_OBJECT, type PencilEntity, type Vec3 } from '@repo/renderer-three/pencil';
import { batch, signal } from '@preact/signals';

import rules from '../../../../../content/ink_flood.json';
import { t, type MessageKey } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { showToast } from '../world/hud-store';

/** `rb_sim_world::zone::systems::flood::step`: the `other` of an `INK` quest event. */
const STEP = { started: 0, ended: 1, opened: 2, noInk: 3, far: 4, already: 5, nothing: 6 } as const;
/** `ZoneSim::zone_endgame` op of an ink chest: `chest | slot << 8`. */
const OP_INK_CHEST = 2;
/** The slots a chest rolls for, with their index in the sim's `BaseSlot`. Mounts are bought, not rolled. */
export const CHEST_SLOTS: readonly (readonly [number, MessageKey])[] = [
  [7, 'quest.slot.weapon'],
  [8, 'quest.slot.offhand'],
  [0, 'quest.slot.helm'],
  [1, 'quest.slot.chest'],
  [2, 'quest.slot.gloves'],
  [3, 'quest.slot.legs'],
  [4, 'quest.slot.boots'],
  [5, 'quest.slot.amulet'],
  [6, 'quest.slot.ring'],
];
export const CHEST_COST = rules.chests.cost;
const CHEST_RANGE = rules.chests.range;
/** The chest figure: the story's counter chest, in ink. */
const INK_TINT: Vec3 = [0.2, 0.22, 0.46];
const YAW = -Math.PI / 4;

export interface ChestSpot {
  x: number;
  z: number;
}

export class InkFlood {
  /** This zone is flooded. */
  readonly active = signal(false);
  /** Whole seconds left. */
  readonly seconds = signal(0);
  readonly ink = signal(0);
  /** Bit `i`: the hero opened chest `i`. */
  readonly opened = signal(0);
  readonly chests = signal(0);
  /** The unopened chest in reach, or -1. */
  readonly near = signal(-1);
  /** The chest whose sheet the player closed; it stays closed until the hero walks away. */
  readonly dismissed = signal(-1);

  /** The unopened chests, for the map and the minimap: rewritten in place when they change. */
  readonly blips: ChestSpot[] = [];
  /** What `PencilScene.props` draws for the chests: replaced whole when they change. */
  props: readonly PencilEntity[] = [];
  /** Called when `props` changed. */
  onProps: () => void = () => {};

  private readonly words = new Uint32Array(INK_CHEST_SLOTS);
  private readonly xs = new Float32Array(INK_CHEST_SLOTS);
  private readonly zs = new Float32Array(INK_CHEST_SLOTS);
  private count = 0;
  private openedBits = 0;
  private text: ContentText = {};
  private send: (action: ZoneAction) => void = () => {};
  private ground: (x: number, z: number) => number = () => 0;
  private announce: (line: string) => void = () => {};

  bind(
    send: (action: ZoneAction) => void,
    text: ContentText,
    ground: (x: number, z: number) => number,
    announce: (line: string) => void,
  ): void {
    this.send = send;
    this.text = text;
    this.ground = ground;
    this.announce = announce;
    this.clear();
  }

  dispose(): void {
    this.send = () => {};
    this.onProps = () => {};
    this.clear();
  }

  onOwner(w: Uint32Array, tickHz: number): void {
    const end = w[ZONE_OWNER.FLOOD_END_TICK] ?? 0;
    const packed = w[ZONE_OWNER.FLOOD_INK] ?? 0;
    const opened = (packed >>> 16) & 0xff;
    const count = end === 0 ? 0 : Math.min(INK_CHEST_SLOTS, packed >>> 24);
    let moved = count !== this.count || opened !== this.openedBits;
    for (let i = 0; i < count; i++) {
      const word = w[ZONE_OWNER.FLOOD_CHEST + i] ?? 0;
      if (this.words[i] === word) continue;
      this.words[i] = word;
      // Signed half metres.
      this.xs[i] = ((word << 16) >> 16) / 2;
      this.zs[i] = (word >> 16) / 2;
      moved = true;
    }
    this.count = count;
    this.openedBits = opened;
    this.setActive(end !== 0);
    this.ink.value = end === 0 ? 0 : packed & 0xffff;
    this.opened.value = opened;
    this.chests.value = count;
    this.seconds.value = end === 0 ? 0 : Math.max(0, Math.ceil((end - (w[ZONE_OWNER.TICK] ?? 0)) / tickHz));
    if (moved) this.rebuild();
  }

  /** The hero stands at (x, z): the chest it can open. */
  nearAt(x: number, z: number): void {
    let found = -1;
    for (let i = 0; i < this.count; i++) {
      if ((this.openedBits >> i) & 1) continue;
      const dx = (this.xs[i] as number) - x;
      const dz = (this.zs[i] as number) - z;
      if (dx * dx + dz * dz <= CHEST_RANGE * CHEST_RANGE) found = i;
    }
    this.near.value = found;
    if (found < 0) this.dismissed.value = -1;
  }

  open(slot: number): void {
    const chest = this.near.peek();
    if (chest >= 0) this.send({ kind: 'endgame', op: OP_INK_CHEST, a: chest | (slot << 8) });
  }

  /** An `INK_WARN` quest event, heard in every zone: the flood of zone row `zone` starts in `minutes`. */
  onWarn(zone: number, minutes: number): void {
    const name = this.text[`zone.${content.ZONE_KEYS[zone] ?? ''}.name`] ?? '';
    const line = t('flood.warn', { zone: name, minutes });
    showToast(line, t('flood.warnSub'), 6);
    this.announce(line);
  }

  /** An `INK` quest event: the flood here started or ended (`mine` false), or the answer to this hero's chest. */
  onNote(step: number, mine: boolean, b: number): void {
    if (step === STEP.started) {
      showToast(t('flood.started'), t('flood.startedSub'), 6);
    } else if (step === STEP.ended) {
      showToast(t('flood.ended'), t('flood.endedSub'), 5);
    } else if (!mine) {
      return;
    } else if (step === STEP.opened) {
      showToast(t('flood.opened'), t('flood.openedSub', { n: b }), 3);
    } else if (step === STEP.noInk) {
      showToast(t('flood.refused.ink', { n: b }), '', 3);
    } else if (step === STEP.far) {
      showToast(t('flood.refused.far'), '', 3);
    } else if (step === STEP.already) {
      showToast(t('flood.refused.already'), '', 3);
    } else if (step === STEP.nothing) {
      showToast(t('flood.refused.nothing'), '', 3);
    }
  }

  /** The minimap's tint follows the flood (ink-flood.css, on `body`: the HUD may mount the map ring again). */
  private setActive(on: boolean): void {
    if (this.active.peek() === on) return;
    this.active.value = on;
    document.body.classList.toggle('ink-flood', on);
  }

  private rebuild(): void {
    this.blips.length = 0;
    const props: PencilEntity[] = [];
    for (let i = 0; i < this.count; i++) {
      if ((this.openedBits >> i) & 1) continue;
      const x = this.xs[i] as number;
      const z = this.zs[i] as number;
      this.blips.push({ x, z });
      const e = makeEntity('drop', 'story_object');
      e.x = x;
      e.z = z;
      e.y = this.ground(x, z);
      e.yaw = YAW;
      e.scale = 1.1;
      e.extra = STORY_OBJECT.stashCounter;
      e.seed = ((i + 1) * 0.618) % 1;
      e.colors = [INK_TINT, INK_TINT, INK_TINT];
      e.glow = true;
      props.push(e);
    }
    this.props = props;
    this.onProps();
  }

  private clear(): void {
    this.words.fill(0);
    this.count = 0;
    this.openedBits = 0;
    batch(() => {
      this.setActive(false);
      this.seconds.value = 0;
      this.ink.value = 0;
      this.opened.value = 0;
      this.chests.value = 0;
      this.near.value = -1;
      this.dismissed.value = -1;
    });
    this.rebuild();
  }
}
