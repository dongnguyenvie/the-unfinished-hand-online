// What the three Glossator branches' marks share (docs/content/skill-effects.md §4.10): the host the zone gives them,
// whose a mark is, the last cast of each avatar, and one record of particle options. Everything is made once.
import { story } from '@repo/contract';
import {
  FX_RESERVED,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  type FxGround,
  type FxOpts,
  type FxType,
  type PencilEntity,
  type PencilView,
  type SkillCastFx,
  type Vec3,
} from '@repo/renderer-three/pencil';

import type { Cue } from '../../branch-fx';

/** Avatar slots: the first wire ids. */
export const AVATARS = 128;
/** The point of its life a held shape is drawn at. */
export const POSE = 0.5;
/** The Blank Page's green-ochre ink (skill-vfx.ts has the same colour for the casts). */
export const PAGE_GREEN: Vec3 = [0.42, 0.5, 0.17];
/** The corrections, the kind bits of an owned tally (`tallyKind` 1 to 3). */
export const KIND_CUT = 1;
export const KIND_RED = 2;
export const KIND_RING = 4;
export const KINDS_ALL = KIND_CUT | KIND_RED | KIND_RING;

/** The hero's own written Words, as the Blank Page's marks need them (resource-fx.ts). */
export interface OwnPage {
  /** The radius of the own mending Word that a blast of `element` at (x, z) would read, 0 for none. */
  mendingAt(x: number, z: number, element: number): number;
  /** Drying ink soaks into the oldest own Word. */
  soak(amount: number): void;
  /** Where the oldest own Word lies, into `out`; false when the page is empty. */
  oldest(out: { x: number; y: number; z: number }): boolean;
  /** A mending Word written under (x, z) by the hero's Margin Note, `delay` seconds from now; `floor` gives the ground. */
  margin(floor: FxGround, x: number, z: number, r: number, delay: number): void;
}

export interface GlossHost {
  readonly view: PencilView;
  readonly slots: readonly (PencilEntity | null)[];
  readonly page: OwnPage;
  /** A player the hero may be hurt by, or who struck the hero lately. */
  enemy(slot: number): boolean;
  /** An avatar of the hero's party. */
  party(slot: number): boolean;
  /** An avatar's life, 0 to 1, as last seen; 1 for one never seen. */
  life(slot: number): number;
  name(slot: number): string;
  /** The kinds `slot` writes beside its points are a Bramble's venom doses, never corrections. */
  venom(slot: number): boolean;
  /** A short word rising over a point: a class of the damage numbers' (`crit debt`). */
  float(x: number, y: number, z: number, text: string, cls: string): void;
  readonly cue: Cue;
}

export class GlossKit {
  /** The effects' time of the last frame: what an event between frames is timed by. */
  now = 0;
  /** The own avatar slot, -1 before it is known. */
  ownId = -1;
  /** The last skill row each avatar cast (-1 none), its fork (0 to 2), and when it releases. */
  readonly lastSkill = new Int16Array(AVATARS).fill(-1);
  readonly lastFork = new Uint8Array(AVATARS);
  readonly lastAt = new Float64Array(AVATARS);
  private readonly opts: FxOpts = {};

  constructor(readonly host: GlossHost) {}

  reset(): void {
    this.lastSkill.fill(-1);
  }

  /** Whose a mark of avatar `actor` is, as `LINE_*`: the hero's own, an enemy's, or anyone else's. */
  whose(actor: number): number {
    if (actor === this.ownId) return LINE_OWN;
    return this.host.enemy(actor) ? LINE_FOE : LINE_OTHER;
  }

  cast(c: SkillCastFx, skill: number, fork: number): void {
    if (c.actor >= AVATARS) return;
    this.lastSkill[c.actor] = skill;
    this.lastFork[c.actor] = fork;
    this.lastAt[c.actor] = this.now + c.delay;
  }

  /** The params of the last skill `actor` cast, if it releases or released within `within` seconds before now. */
  recent(actor: number, within: number): Readonly<Record<string, number>> | null {
    if (actor >= AVATARS) return null;
    const skill = this.lastSkill[actor] as number;
    if (skill < 0 || this.now > (this.lastAt[actor] as number) + within) return null;
    return story.SKILLS[skill]?.params ?? null;
  }

  /** The shared particle options, set back to plain. Valid until the next call. */
  options(size: number, life: number, color: FxOpts['color']): FxOpts {
    const o = this.opts;
    o.size = size;
    o.life = life;
    o.color = color;
    o.alpha = 1;
    o.vx = 0;
    o.vy = 0;
    o.vz = 0;
    o.grow = 0;
    o.gravity = 0;
    o.drag = 0;
    o.rot = 0;
    o.spin = 0;
    o.ground = false;
    o.aspect = 1;
    return o;
  }

  /** One particle that stays where it is. */
  burst(
    type: FxType,
    x: number,
    y: number,
    z: number,
    size: number,
    life: number,
    color: FxOpts['color'],
    ground: boolean,
    rot = 0,
    aspect = 1,
    band: number = FX_RESERVED,
  ): void {
    const o = this.options(size, life, color);
    o.ground = ground;
    o.rot = rot;
    o.aspect = aspect;
    this.host.view.fx.spawn(type, x, y, z, o, band);
  }
}
