// What the three Tamer branches' marks share (docs/content/skill-effects.md §4.12): the host the zone gives them, whose
// a mark is, which branch each avatar is seen to be, the companions in view, who is Pointed, the pack's stance, and one
// record of particle options. Everything is made once: a frame or an event allocates nothing.
import { content, story } from '@repo/contract';
import { ZONE_OWNER } from '@repo/engine';
import {
  FX_NORMAL,
  FX_RESERVED,
  LINE_FOE,
  LINE_OTHER,
  LINE_OWN,
  STYLE_BEAST,
  STYLE_LASH,
  STYLE_NONE,
  STYLE_PACK,
  type FxOpts,
  type FxType,
  type PencilEntity,
  type PencilView,
  type SkillCastFx,
  type Vec3,
} from '@repo/renderer-three/pencil';

import type { Cue } from '../../branch-fx';
import type { TetherRow } from '../../tethers';

/** Avatar slots: the first wire ids. */
export const AVATARS = 128;
/** Companions in view kept in a frame. */
const PETS_SEEN = 256;
/** No entity. */
export const NO_WIRE = 0xffff;
/** `rb_sim_world::zone::pack_sign`. */
export const SIGN_POINT = 0;
export const SIGN_TANDEM = 1;
export const SIGN_TURN = 2;
export const SIGN_INSTEAD = 3;
export const SIGN_STANCE = 4;
/** `orders::Stance`. */
export const STANCE_FREE = 0;
export const STANCE_OUT = 1;
export const STANCE_IN = 2;
/** `rb_sim_netcode::zone::pet_bits` of the owner message's `PETS` word. */
const SHARED = 1 << 4;
const GREAT = 1 << 5;
const GONE = 1 << 6;
/** The point of its life a held shape is drawn at. */
export const POSE = 0.5;

const STYLE_OF: Readonly<Record<string, number>> = {
  pack: STYLE_PACK,
  great_beast: STYLE_BEAST,
  lead_lash: STYLE_LASH,
};
/** A `BRANCHES` row's look, `STYLE_NONE` for another class's or none. */
export const styleOfBranch = (row: number): number => STYLE_OF[content.BRANCH_KEYS[row] ?? ''] ?? STYLE_NONE;
/** Per skill row, the look of the Tamer branch it belongs to; `STYLE_NONE` for the trunk's and other classes'. */
export const SKILL_STYLE: Uint8Array = new Uint8Array(content.SKILL_KEYS.length).fill(STYLE_NONE);
for (const tree of story.SKILL_TREES) {
  for (const n of tree) if (n.kind === 'skill' && n.owner >= 0) SKILL_STYLE[n.id] = styleOfBranch(n.owner);
}

export interface TamerHost {
  readonly view: PencilView;
  readonly slots: readonly (PencilEntity | null)[];
  /** The generation of each wire slot: another one in it is another figure. */
  readonly gens: ArrayLike<number>;
  /** The tethers this client knows of (tethers.ts): `read` fills `out` with row `i`, false for an empty one. */
  readonly tethers: { read(i: number, out: TetherRow): boolean };
  /** A player the hero may be hurt by, or who struck the hero lately. */
  enemy(slot: number): boolean;
  /** An avatar of the hero's party. */
  party(slot: number): boolean;
  /** A short word rising over a point: a class of the damage numbers' (`crit debt`). */
  float(x: number, y: number, z: number, text: string, cls: string): void;
  readonly cue: Cue;
}

export class TamerKit {
  /** The effects' time of the last frame: what an event between frames is timed by. */
  now = 0;
  /** The own avatar slot, -1 before it is known. */
  ownId = -1;
  /** The own companions, from the owner words: the pack's stance, one life bar, a great beast, none may be drawn. */
  ownStance = STANCE_FREE;
  ownShared = false;
  ownGreat = false;
  ownGone = false;
  /** The own Rapport. */
  resource = 0;
  /** Each avatar's look (`STYLE_*`), from its casts and signs; the own one from the chosen branch. */
  private readonly style = new Uint8Array(AVATARS).fill(STYLE_NONE);
  private readonly styleGen = new Int32Array(AVATARS).fill(-1);
  private ownStyle = STYLE_NONE;
  /** Each avatar's pack stance (`STANCE_*`) as last told. */
  readonly stance = new Uint8Array(AVATARS);
  /** Each avatar's Pointed foe (wire slot, -1 none), that slot's generation, since when and until when. */
  private readonly pointFoe = new Int32Array(AVATARS).fill(-1);
  private readonly pointGen = new Int32Array(AVATARS);
  readonly pointFrom = new Float64Array(AVATARS);
  private readonly pointTo = new Float64Array(AVATARS);
  /** The companions in view this frame: wire slot, owner's avatar slot, and whether it is a great beast. */
  readonly petSlot = new Uint16Array(PETS_SEEN);
  readonly petOwner = new Uint16Array(PETS_SEEN);
  readonly petGreat = new Uint8Array(PETS_SEEN);
  pets = 0;
  private readonly opts: FxOpts = {};

  constructor(readonly host: TamerHost) {}

  reset(): void {
    this.style.fill(STYLE_NONE);
    this.styleGen.fill(-1);
    this.stance.fill(STANCE_FREE);
    this.pointFoe.fill(-1);
    this.pets = 0;
    this.ownStance = STANCE_FREE;
    this.ownShared = false;
    this.ownGreat = false;
    this.ownGone = false;
    this.resource = 0;
  }

  /** The owner message: `w` its words, and the Rapport. */
  owner(w: Uint32Array, resource: number): void {
    const head = w[ZONE_OWNER.PETS] ?? 0;
    this.ownStance = (head >>> 2) & 3;
    this.ownShared = (head & SHARED) !== 0;
    this.ownGreat = (head & GREAT) !== 0;
    this.ownGone = (head & GONE) !== 0;
    if (this.ownId >= 0 && this.ownId < AVATARS) this.stance[this.ownId] = this.ownStance;
    this.resource = resource;
  }

  /** The hero's own branch (`BRANCHES` row, -1 none). */
  setBranch(row: number): void {
    this.ownStyle = styleOfBranch(row);
  }

  /** The look of avatar `actor` (`STYLE_*`). */
  styleOf(actor: number): number {
    if (actor === this.ownId) return this.ownStyle;
    if (actor < 0 || actor >= AVATARS || this.styleGen[actor] !== this.host.gens[actor]) return STYLE_NONE;
    return this.style[actor] as number;
  }

  /** Avatar `actor` showed itself to be of look `style`. */
  seen(actor: number, style: number): void {
    if (actor < 0 || actor >= AVATARS || style === STYLE_NONE) return;
    this.style[actor] = style;
    this.styleGen[actor] = this.host.gens[actor] as number;
  }

  /** Avatar `c.actor` cast skill row `skill`: a branch skill tells its look. */
  cast(c: SkillCastFx, skill: number): void {
    this.seen(c.actor, SKILL_STYLE[skill] ?? STYLE_NONE);
  }

  /** Whose a mark of avatar `actor` is, as `LINE_*`: the hero's own, an enemy's, or anyone else's. */
  whose(actor: number): number {
    if (actor === this.ownId) return LINE_OWN;
    return this.host.enemy(actor) ? LINE_FOE : LINE_OTHER;
  }

  /** The figure in wire slot `slot`, if it is there and alive. */
  figure(slot: number): PencilEntity | null {
    if (slot < 0 || slot === NO_WIRE) return null;
    const e = this.host.slots[slot];
    return e && !e.dead ? e : null;
  }

  /** Avatar `actor`'s Pointed foe is monster slot `foe` for `seconds`. */
  point(actor: number, foe: number, seconds: number): void {
    if (actor >= AVATARS || foe === NO_WIRE) return;
    const gen = this.host.gens[foe] as number;
    if (this.pointFoe[actor] !== foe || this.pointGen[actor] !== gen || this.now > (this.pointTo[actor] as number)) {
      this.pointFrom[actor] = this.now;
    }
    this.pointFoe[actor] = foe;
    this.pointGen[actor] = gen;
    // A renewal is told only every half second.
    this.pointTo[actor] = this.now + seconds + 0.5;
  }

  /** Avatar `actor`'s Pointed foe's wire slot while it is in view and alive, else -1. */
  pointed(actor: number): number {
    if (actor < 0 || actor >= AVATARS) return -1;
    const foe = this.pointFoe[actor] as number;
    if (foe < 0 || this.now > (this.pointTo[actor] as number)) return -1;
    if (this.host.gens[foe] !== this.pointGen[actor] || !this.figure(foe)) return -1;
    return foe;
  }

  /** A new frame, before the figures in view are told. */
  frame(): void {
    this.pets = 0;
  }

  /** A companion in view. */
  companion(slot: number, owner: number, great: boolean): void {
    if (this.pets >= PETS_SEEN) return;
    this.petSlot[this.pets] = slot;
    this.petOwner[this.pets] = owner;
    this.petGreat[this.pets] = great ? 1 : 0;
    this.pets++;
    if (great) this.seen(owner, STYLE_BEAST);
  }

  /** The wire slots of `owner`'s live companions in view, into `out`; how many. */
  companionsOf(owner: number, out: Int32Array): number {
    let n = 0;
    for (let i = 0; i < this.pets && n < out.length; i++) {
      if (this.petOwner[i] !== owner || !this.figure(this.petSlot[i] as number)) continue;
      out[n++] = this.petSlot[i] as number;
    }
    return n;
  }

  /** The shared particle options, set back to plain. Valid until the next call. */
  options(size: number, life: number, color: Vec3): FxOpts {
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

  /** One particle that stays where it is: `ground` lies on the ground turned `rot`, else it faces the camera. */
  burst(
    type: FxType,
    x: number,
    y: number,
    z: number,
    size: number,
    life: number,
    color: Vec3,
    ground: boolean,
    alpha = 1,
    rot = 0,
    aspect = 1,
    band: number = FX_RESERVED,
  ): void {
    const o = this.options(size, life, color);
    o.ground = ground;
    o.alpha = alpha;
    o.rot = rot;
    o.aspect = aspect;
    this.host.view.fx.spawn(type, x, y, z, o, band);
  }

  /** `n` loose crumbs of `type` flung from a point. */
  scatter(type: FxType, x: number, y: number, z: number, n: number, size: number, color: Vec3): void {
    for (let i = 0; i < n; i++) {
      const o = this.options(size * (0.7 + 0.6 * Math.random()), 0.45 + 0.25 * Math.random(), color);
      const a = Math.random() * Math.PI * 2;
      const out = 1 + Math.random() * 1.6;
      o.vx = Math.sin(a) * out;
      o.vz = Math.cos(a) * out;
      o.vy = 1 + Math.random() * 1.8;
      o.gravity = 6;
      o.spin = (Math.random() - 0.5) * 8;
      this.host.view.fx.spawn(type, x, y, z, o, FX_NORMAL);
    }
  }
}

/** What a branch's layer is told; each takes what it draws. */
export interface TamerBranch {
  /** A new place: nothing of the old one is left. */
  reset(): void;
  /** A new frame, before the figures in view are told. */
  frame?(): void;
  /** Any avatar's cast of skill row `skill` (its content key `key`; fork 0, 1 `:a` or 2 `:b`). */
  cast?(c: SkillCastFx, skill: number, key: string, fork: number): void;
  /** A `PackSign` (`SIGN_*`): `other` its wire slot, `seconds` its time, `rest` the bits of its value above the kind. */
  sign?(kind: number, actor: number, other: number, x: number, z: number, seconds: number, rest: number): void;
  /** A line was laid, snapped before its time or ran out (`TETHER_LAID`, `TETHER_SNAPPED`, `TETHER_CUT`). */
  tether?(change: number, holder: number, other: number, ally: boolean): void;
  /** A blow landed that is not quiet: `flags` the event's, `actor` and `other` wire slots. */
  damage?(flags: number, actor: number, other: number, element: number, amount: number): void;
  /** Companion `pet` (wire slot) was hurt by `attacker`. */
  petHurt?(pet: number, attacker: number, amount: number): void;
  /** Companion `pet` of avatar `actor` fell at (x, z). */
  petFell?(actor: number, pet: number, x: number, z: number): void;
  /** A companion in view this frame, of avatar `owner`: its figure, its life 0 to 1 and whether it is a great beast. */
  companion?(slot: number, e: PencilEntity, owner: number, life: number, great: boolean): void;
  /** Whether `skill` on the hero's bar, `cooling` or not, is worth casting right now: its slot glows. */
  ready?(skill: number, key: string, cooling: boolean): boolean;
  /** One frame, after the view has packed its particles: `hero` is the player's own figure. */
  draw?(hero: PencilEntity, time: number): void;
}
