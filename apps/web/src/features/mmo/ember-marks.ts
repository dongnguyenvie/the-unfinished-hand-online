// The placed marks of the Emberwright's branches (event 50, mmo.md §15.14 and §15.15): the Storm-Nib's nibs and the
// Frost-Ink's cold lines, kept from the events for as long as the sim says. Whose a mark is (own, a stranger's, an
// enemy's) is looked up a few times a second. All records are made in the constructor.
import { content, story } from '@repo/contract';
import { LINE_FOE, LINE_OTHER, LINE_OWN, type PencilEntity } from '@repo/renderer-three/pencil';

import { FROST, type EmberHost } from './ember-kit';

/** A nib, a point; or a cold line from its one end to the other. */
export const MARK_NIB = 0;
export const MARK_RULE = 1;

/**
 * What an event said of a mark: `laid` now; `told` that it lies there already (to somebody who came near); `moved` to
 * another place with the time it had (`m.fx`, `m.fz` are the new ones, `m.wasX`, `m.wasZ` the old); `taken` before its
 * time (pulled up, snapped, struck away or replaced); `ended` with its time over.
 */
export type MarkNews = 'laid' | 'told' | 'moved' | 'taken' | 'ended';

/** Marks kept at once; past it the one farthest from the hero that is not the hero's own goes. */
const MARKS = 64;
/** Seconds between two looks whether a mark's owner is an enemy. */
const KIND_EVERY = 0.4;
/** Seconds a player who struck the hero stays an enemy for their marks. */
const FOE_S = 30;

export interface EmberMark {
  used: boolean;
  actor: number;
  /** The owner's mark number, 0 to 3. */
  no: number;
  /** `SKILLS` row. */
  skill: number;
  form: number;
  element: number;
  /** Its ends; a nib has one. */
  fx: number;
  fz: number;
  tx: number;
  tz: number;
  wasX: number;
  wasZ: number;
  /** Half width, metres. */
  r: number;
  /** When it was laid (effects' time), when it ends, and the seconds it lies in all. */
  from: number;
  until: number;
  total: number;
  /** `LINE_OWN`, `LINE_OTHER` or `LINE_FOE`, as `kindOf` last found. */
  kind: number;
  kindAt: number;
  /** 0..1, its own for as long as it lies. */
  seed: number;
  /** The ground at its first end, at its second and half way. */
  y0: number;
  y1: number;
  ym: number;
}

export class EmberMarks {
  readonly list: readonly EmberMark[];
  /** Until when a player who struck the hero counts as an enemy, whatever the modes say. */
  private readonly foeTo = new Float64Array(128);

  constructor(
    private readonly host: EmberHost,
    private readonly tell: (m: EmberMark, news: MarkNews) => void,
  ) {
    this.list = Array.from({ length: MARKS }, () => ({
      used: false,
      actor: 0,
      no: 0,
      skill: 0,
      form: MARK_NIB,
      element: 0,
      fx: 0,
      fz: 0,
      tx: 0,
      tz: 0,
      wasX: 0,
      wasZ: 0,
      r: 0.5,
      from: 0,
      until: 0,
      total: 1,
      kind: LINE_OTHER,
      kindAt: 0,
      seed: 0,
      y0: 0,
      y1: 0,
      ym: 0,
    }));
  }

  reset(): void {
    for (let i = 0; i < MARKS; i++) (this.list[i] as EmberMark).used = false;
    this.foeTo.fill(0);
  }

  /** Avatar `actor` struck the hero. */
  struckOwn(actor: number, now: number): void {
    if (actor < 128) this.foeTo[actor] = now + FOE_S;
  }

  /** Whose mark: `LINE_OWN`, `LINE_OTHER` or `LINE_FOE`. */
  kindOf(m: EmberMark, ownId: number, now: number): number {
    if (m.actor === ownId) return LINE_OWN;
    if (now >= m.kindAt) {
      m.kindAt = now + KIND_EVERY;
      m.kind = this.hostile(m.actor, now) ? LINE_FOE : LINE_OTHER;
    }
    return m.kind;
  }

  /** Whether avatar `actor` is an enemy of the own hero. */
  hostile(actor: number, now: number): boolean {
    return this.host.enemy(actor) || now < (this.foeTo[actor] ?? 0);
  }

  find(actor: number, no: number): EmberMark | null {
    for (let i = 0; i < MARKS; i++) {
      const m = this.list[i] as EmberMark;
      if (m.used && m.actor === actor && m.no === no) return m;
    }
    return null;
  }

  /** The form event 50 of `skill` has here, or -1: another class's mark. */
  static formOf(skill: number): number {
    const row = story.SKILLS[skill];
    if (!row) return -1;
    if ((row.params['rod'] ?? 0) > 0) return MARK_NIB;
    // A cold line (Frost Rule, Rime Beam): only the Frost-Ink lays marks of frost.
    return content.SKILL_INFO[skill]?.[1] === FROST ? MARK_RULE : -1;
  }

  /** Event 50: a mark was laid, told again, moved, or (no time left) taken up. */
  placed(
    now: number,
    ownId: number,
    form: number,
    actor: number,
    skill: number,
    x: number,
    z: number,
    a: number,
    b: number,
    value: number,
    hz: number,
  ): void {
    const left = (value & 0xffff) / hz;
    const no = (value >>> 16) & 3;
    let m = this.find(actor, no);
    if (left <= 0) {
      if (m) this.drop(m, m.until - now > 0.3 ? 'taken' : 'ended');
      return;
    }
    const same = m !== null && m.skill === skill && Math.abs(m.until - now - left) < 0.6;
    if (m && same && Math.abs(m.fx - x) < 0.2 && Math.abs(m.fz - z) < 0.2 && Math.abs(m.tx - a) < 0.2) {
      m.until = now + left;
      return;
    }
    const moved = m !== null && same;
    // Replaced in its slot: the old one is gone first.
    if (m && !moved) this.drop(m, 'taken');
    if (!m) m = this.free(ownId);
    if (!m) return;
    const content = story.SKILLS[skill]?.params['lineDur'] ?? left;
    if (moved) {
      m.wasX = m.fx;
      m.wasZ = m.fz;
    } else {
      m.total = Math.max(left, content);
      m.from = left < content - 0.5 ? now - 1 : now;
      m.seed = ((actor * 7 + no * 3 + skill) % 17) / 17;
      m.wasX = x;
      m.wasZ = z;
    }
    m.used = true;
    m.actor = actor;
    m.no = no;
    m.skill = skill;
    m.form = form;
    m.element = (value >>> 18) & 7;
    m.r = ((value >>> 21) & 0xff) / 10;
    m.fx = x;
    m.fz = z;
    m.tx = a;
    m.tz = b;
    m.until = now + left;
    m.kindAt = 0;
    const world = this.host.view.world;
    m.y0 = world.surface(x, z);
    m.y1 = world.surface(a, b);
    m.ym = world.surface((x + a) / 2, (z + b) / 2);
    this.tell(m, moved ? 'moved' : now - m.from > 0.5 ? 'told' : 'laid');
  }

  /** Drops the marks whose time is over. Once a frame. */
  expire(now: number): void {
    for (let i = 0; i < MARKS; i++) {
      const m = this.list[i] as EmberMark;
      if (m.used && now >= m.until) this.drop(m, 'ended');
    }
  }

  /** The mark is told gone while its record still reads, then freed. */
  private drop(m: EmberMark, news: MarkNews): void {
    this.tell(m, news);
    m.used = false;
  }

  private free(ownId: number): EmberMark | null {
    const hero: PencilEntity | null = this.host.slots[ownId] ?? null;
    let far: EmberMark | null = null;
    let most = -1;
    for (let i = 0; i < MARKS; i++) {
      const m = this.list[i] as EmberMark;
      if (!m.used) return m;
      if (m.actor === ownId) continue;
      const d = hero ? (m.fx - hero.x) ** 2 + (m.fz - hero.z) ** 2 : 0;
      if (d > most) {
        most = d;
        far = m;
      }
    }
    return far;
  }
}
