// The marks of the Strider's branches that last longer than a cast (docs/content/skill-effects.md §4.13, mmo.md §15.15
// and §15.16): what each branch holds is in a part of its own (strider-needle.ts, strider-wind.ts,
// strider-bramble.ts), and this hands each part the events it reads. As branch-fx.ts: every mark that is there is a held
// quad put again each frame in the effect pass, what happens once takes a few particles, and all records are made in the
// constructors, so an event or a frame allocates nothing. What a skill is, its content key and params say.
import { content, story } from '@repo/contract';
import {
  FX_RESERVED,
  type FxOpts,
  type FxType,
  type PencilEntity,
  type PencilView,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import type { Cue, DoseMarks } from '../../branch-fx';
import { BrambleFx } from './strider-bramble';
import { NeedleFx } from './strider-needle';
import { WindFx } from './strider-wind';
import type { Foes } from '../../target-pick';

export interface StriderHost {
  readonly view: PencilView;
  readonly slots: readonly (PencilEntity | null)[];
  /** `LINE_OWN`, `LINE_OTHER` or `LINE_FOE`: what the marks of the avatar in `slot` are to the player. */
  whose(slot: number): number;
  /** Whether the avatar in `slot` is a Strider. */
  strider(slot: number): boolean;
  /** The wire id of the player's target, -1 for none. */
  target(): number;
  /** The live monsters in view this frame, and the other players in view who are not in the party. */
  readonly foes: Foes;
  readonly rivals: Foes;
  readonly cue: Cue;
}

/** What the parts share: the time of the last frame, the player's slot and one options record for particles. */
export class StriderCtx {
  now = 0;
  ownId = -1;
  private readonly opts: FxOpts = {};

  constructor(readonly host: StriderHost) {}

  /** The shared particle options, set to a still upright mark; the caller changes what differs and spawns at once. */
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
    o.follow = null;
    o.dy = 0;
    return o;
  }

  /** One short mark that must be read. */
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
  ): void {
    const o = this.options(size, life, color);
    o.ground = ground;
    o.rot = rot;
    o.aspect = aspect;
    this.host.view.fx.spawn(type, x, y, z, o, FX_RESERVED);
  }
}

/** One branch's marks. Every hook but `reset` and `draw` is for the parts that need it. */
export interface StriderPart {
  /** A new place: nothing of the old one is left. */
  reset(): void;
  /** Any avatar's cast, by the skill's content key and the upgrade taken on it (0 none). */
  cast?(c: SkillCastFx, skill: number, key: string, fork: number): void;
  /** One owner frame (the openings block: `ZONE_OWNER.OPENINGS`). */
  owner?(w: Uint32Array): void;
  /** A blow by `actor` on `other`. */
  struck?(actor: number, other: number, element: number, dot: boolean, value: number): void;
  /** A blast of `actor`. */
  blast?(actor: number, x: number, z: number, r: number, element: number): void;
  /** Event 50, a mark on the ground laid, told again or (no time left) gone. True when the mark is this part's. */
  placed?(actor: number, skill: number, x: number, z: number, a: number, b: number, value: number, hz: number): boolean;
  /** Event 52, a missile turning back from (x, z) to (a, b). True when this part draws its way home. */
  turnedBack?(actor: number, skill: number, x: number, z: number, a: number, b: number, seconds: number): boolean;
  /** One frame, after the view has packed its particles: `hero` is the player's own figure. */
  draw(hero: PencilEntity): void;
}

export class StriderFx {
  private readonly ctx: StriderCtx;
  private readonly bramble: BrambleFx;
  private readonly parts: readonly StriderPart[];

  constructor(host: StriderHost) {
    this.ctx = new StriderCtx(host);
    this.bramble = new BrambleFx(this.ctx);
    this.parts = [new NeedleFx(this.ctx), new WindFx(this.ctx), this.bramble];
  }

  /** The doses a Bramble writes, which branch-fx.ts reads out of the tally. */
  get doses(): DoseMarks {
    return this.bramble;
  }

  reset(): void {
    for (let i = 0; i < this.parts.length; i++) (this.parts[i] as StriderPart).reset();
  }

  own(slot: number): void {
    this.ctx.ownId = slot;
  }

  owner(w: Uint32Array): void {
    for (let i = 0; i < this.parts.length; i++) (this.parts[i] as StriderPart).owner?.(w);
  }

  cast(c: SkillCastFx, skill: number, fork: number): void {
    const key = content.SKILL_KEYS[skill];
    if (key === undefined || c.actor >= 128 || !story.SKILLS[skill]) return;
    for (let i = 0; i < this.parts.length; i++) (this.parts[i] as StriderPart).cast?.(c, skill, key, fork);
  }

  struck(actor: number, other: number, element: number, dot: boolean, value: number): void {
    if (actor >= 128) return;
    for (let i = 0; i < this.parts.length; i++)
      (this.parts[i] as StriderPart).struck?.(actor, other, element, dot, value);
  }

  blast(actor: number, x: number, z: number, r: number, element: number): void {
    for (let i = 0; i < this.parts.length; i++) (this.parts[i] as StriderPart).blast?.(actor, x, z, r, element);
  }

  /** True when the mark is the Strider's (a cord), and nobody else draws it. */
  placed(actor: number, skill: number, x: number, z: number, a: number, b: number, value: number, hz: number): boolean {
    for (let i = 0; i < this.parts.length; i++) {
      if ((this.parts[i] as StriderPart).placed?.(actor, skill, x, z, a, b, value, hz)) return true;
    }
    return false;
  }

  /** True when the way home of the missile is drawn here. */
  turnedBack(actor: number, skill: number, x: number, z: number, a: number, b: number, seconds: number): boolean {
    for (let i = 0; i < this.parts.length; i++) {
      if ((this.parts[i] as StriderPart).turnedBack?.(actor, skill, x, z, a, b, seconds)) return true;
    }
    return false;
  }

  draw(hero: PencilEntity, time: number): void {
    this.ctx.now = time;
    for (let i = 0; i < this.parts.length; i++) (this.parts[i] as StriderPart).draw(hero);
  }
}
