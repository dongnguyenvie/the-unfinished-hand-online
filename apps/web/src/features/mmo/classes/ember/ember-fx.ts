// The Emberwright's branches in a fight (docs/content/skill-effects.md §4.11, mmo.md §15.14): what the Kiln, the
// Frost-Ink and the Storm-Nib show that lasts longer than a cast, and what their moments sound like. Marks on the ground
// (nibs and cold lines, event 50) are anybody's; the resource switches are the own hero's, from the owner words.
//
// Each branch is one part (`ember-kit.ts`); this file reads the words and the events and hands them out. Nothing is
// allocated by a frame, an owner frame or an event; a change of the learned nodes may.
import { content, story } from '@repo/contract';
import { ZONE_OWNER } from '@repo/engine';
import type { FxOpts, PencilEntity, SkillCastFx } from '@repo/renderer-three/pencil';

import { type EmberContext, type EmberHost, type EmberOwner, type EmberPart, newOwner } from './ember-kit';
import { clearEmberHud } from './ember-hud';
import { type EmberMark, EmberMarks, type MarkNews } from './ember-marks';
import { FrostFx } from '../frost/frost-fx';
import { KilnFx } from '../kiln/kiln-fx';
import { NibFx } from '../nib/nib-fx';
import type { GearItem } from '../../economy';
import { learnedParams, nodeChanges } from '../../skill-change';

const NONE_ROW = -1;

/** Whether skill row `skill` is the Emberwright's: whose casts and event-50 marks are drawn here. */
const emberwright = (skill: number): boolean => content.SKILL_INFO[skill]?.[3] === content.CLASS.emberwright;

export class EmberFx {
  private readonly owned: EmberOwner = newOwner();
  private readonly was: EmberOwner = newOwner();
  private readonly marks: EmberMarks;
  private readonly parts: readonly EmberPart[];
  private readonly opts: FxOpts = {};
  private readonly ctx: EmberContext;
  private readonly classRow: number;
  private readonly values = new Map<string, number>();
  private readonly built = new Map<number, Readonly<Record<string, number>>>();
  private treeSeen: readonly number[] | null = null;
  private wornSeen: readonly (GearItem | null)[] | null = null;
  private branchSeen = NONE_ROW;

  constructor(host: EmberHost, heroClass: string) {
    this.classRow = (content.CLASS_KEYS as readonly string[]).indexOf(heroClass);
    this.marks = new EmberMarks(host, (m, news) => this.mark(m, news));
    this.ctx = {
      host,
      marks: this.marks,
      now: 0,
      ownId: -1,
      branch: NONE_ROW,
      owner: this.owned,
      learned: (key) => this.values.get(key) ?? 0,
      params: (skill) => this.params(skill),
      options: (size, life, color) => this.options(size, life, color),
    };
    this.parts = [new KilnFx(this.ctx), new FrostFx(this.ctx), new NibFx(this.ctx)];
    clearEmberHud();
  }

  /** A new place: nothing of the old one is left. */
  reset(): void {
    this.marks.reset();
    Object.assign(this.owned, newOwner());
    Object.assign(this.was, this.owned);
    for (const p of this.parts) p.reset();
    clearEmberHud();
  }

  /** The own avatar's slot, main branch, learned nodes and gear. Cheap while none of them changed. */
  own(slot: number, branch: number, tree: readonly number[], worn: readonly (GearItem | null)[]): void {
    this.ctx.ownId = slot;
    if (tree === this.treeSeen && worn === this.wornSeen && branch === this.branchSeen) return;
    this.treeSeen = tree;
    this.wornSeen = worn;
    this.branchSeen = branch;
    this.ctx.branch = branch;
    this.values.clear();
    this.built.clear();
    const nodes = story.SKILL_TREES[this.classRow] ?? [];
    for (let i = 0; i < nodes.length; i++) {
      const n = nodes[i];
      if (!n || (tree[i] ?? 0) <= 0) continue;
      for (const c of nodeChanges(n)) {
        if (c.kind === 'param') this.values.set(c.key, Math.max(this.values.get(c.key) ?? 0, c.value));
      }
      if (n.kind === 'key') this.values.set(`key:${content.KEY_PASSIVE_KEYS[n.id]}`, 1);
    }
  }

  /** One owner frame. */
  owner(
    w: Uint32Array,
    hp: number,
    maxHp: number,
    heat: number,
    maxHeat: number,
    barrier: number,
    tick: number,
    hz: number,
  ): void {
    if (this.classRow !== content.CLASS.emberwright) return;
    const o = this.owned;
    Object.assign(this.was, o);
    const head = w[ZONE_OWNER.SWITCHES] ?? 0;
    o.tick = tick;
    o.hz = hz;
    o.hp = hp;
    o.maxHp = maxHp;
    o.heat = heat;
    o.maxHeat = maxHeat;
    o.barrier = barrier;
    o.hotCasts = (head & 0xff) - 1;
    o.count = (head >>> 8) & 0xff;
    o.target = (head >>> 16) & 0xff;
    o.element = ((head >>> 24) & 0xf) - 1;
    o.ventElement = (head >>> 28) - 1;
    o.windowEnd = w[ZONE_OWNER.SWITCHES + 1] ?? 0;
    o.readyEnd = w[ZONE_OWNER.SWITCHES + 2] ?? 0;
    o.vent = w[ZONE_OWNER.SWITCHES + 3] ?? 0;
    for (const p of this.parts) p.owner?.(o, this.was);
  }

  /** Event kind 50. True when the mark is drawn here (a nib or a cold line), false for another class's. */
  placed(actor: number, skill: number, x: number, z: number, a: number, b: number, value: number, hz: number): boolean {
    if (!emberwright(skill)) return false;
    const form = EmberMarks.formOf(skill);
    if (form < 0) return false;
    this.marks.placed(this.ctx.now, this.ctx.ownId, form, actor, skill, x, z, a, b, value, hz);
    return true;
  }

  /** Before the cast's recipe is drawn: `c` may be moved. */
  aim(c: SkillCastFx, skill: number, fork: number): void {
    if (!emberwright(skill) || c.actor >= 128) return;
    const key = content.SKILL_KEYS[skill] ?? '';
    for (const p of this.parts) p.aim?.(c, skill, key, fork);
  }

  /** Any avatar's cast of `skill`, `fork` 0, 1 `:a` or 2 `:b`. */
  cast(c: SkillCastFx, skill: number, fork: number): void {
    if (!emberwright(skill) || c.actor >= 128) return;
    const key = content.SKILL_KEYS[skill] ?? '';
    for (const p of this.parts) p.cast?.(c, skill, key, fork);
  }

  struck(actor: number, other: number, element: number, dot: boolean, value: number): void {
    if (other === this.ctx.ownId && actor < 128) this.marks.struckOwn(actor, this.ctx.now);
    for (const p of this.parts) p.struck?.(actor, other, element, dot, value);
  }

  /** A Blast. True when it is drawn here whole. */
  blast(actor: number, x: number, z: number, r: number, element: number): boolean {
    for (const p of this.parts) if (p.blast?.(actor, x, z, r, element)) return true;
    return false;
  }

  /** One jump of a Chain. True when it is drawn here whole. */
  chain(actor: number, x: number, z: number, ax: number, az: number, other: number): boolean {
    for (const p of this.parts) if (p.chain?.(actor, x, z, ax, az, other)) return true;
    return false;
  }

  evade(actor: number): void {
    for (const p of this.parts) p.evade?.(actor);
  }

  /** One frame, after the view has packed its particles: `hero` is the player's own figure. */
  draw(hero: PencilEntity, time: number): void {
    this.ctx.now = time;
    this.marks.expire(time);
    for (let i = 0; i < this.parts.length; i++) (this.parts[i] as EmberPart).draw(hero, time);
  }

  /** The slot of `skill` has something ready for it: it glows. */
  glows(skill: number, ready: boolean): boolean {
    for (let i = 0; i < this.parts.length; i++) if ((this.parts[i] as EmberPart).glows?.(skill, ready)) return true;
    return false;
  }

  /** The number on the slot of `skill`, -1 for none (a 0 would read as an empty slot). */
  badge(skill: number): number {
    for (let i = 0; i < this.parts.length; i++) {
      const n = (this.parts[i] as EmberPart).badge?.(skill) ?? -1;
      if (n > 0) return n;
    }
    return -1;
  }

  /** Whether a cast of `skill` would do nothing now: the slot is dimmed. */
  blocked(skill: number): boolean {
    for (let i = 0; i < this.parts.length; i++) if ((this.parts[i] as EmberPart).blocked?.(skill)) return true;
    return false;
  }

  private mark(m: EmberMark, news: MarkNews): void {
    for (let i = 0; i < this.parts.length; i++) (this.parts[i] as EmberPart).mark?.(m, news);
  }

  private params(skill: number): Readonly<Record<string, number>> {
    let p = this.built.get(skill);
    if (p) return p;
    const nodes = story.SKILL_TREES[this.classRow] ?? [];
    p = learnedParams(nodes, this.treeSeen ?? [], skill);
    this.built.set(skill, p);
    return p;
  }

  private options(size: number, life: number, color: FxOpts['color']): FxOpts {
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
}
