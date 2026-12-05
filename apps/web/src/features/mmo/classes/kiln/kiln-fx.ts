// The Kiln (docs/content/skill-effects.md §4.11, mmo.md §15.14): the Overheat that holds. While the hero's own door is
// shut: a ring of bricks at the feet, one fired for each cast that burned, with the life left above the floor inside it;
// the plate (`kilnHud`); a heartbeat near the floor; the Vent slot's number and glow. The moments it shuts, takes a
// brick, and opens, by a Vent, by the floor or by another cast. Another hero's Overheat is not told to this client.
// Crackle Glaze's shells, own and others', are `kiln-glaze.ts`.
import { content, story } from '@repo/contract';
import {
  FX_COLORS,
  FX_DECOR,
  FX_NORMAL,
  FX_RESERVED,
  KILN_FLAGS,
  KILN_FROM,
  KILN_FULL,
  KILN_LOW,
  KILN_SAFE,
  KILN_WHITE,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import type { EmberContext, EmberOwner, EmberPart } from '../ember/ember-kit';
import { kilnHud } from '../ember/ember-hud';
import { GLAZE, KILN_ASH, KILN_CLAY, KILN_HOT, KilnGlaze, shards } from './kiln-glaze';

const VENT = content.SKILL.vent;
const RESOURCE = story.BRANCHES[content.BRANCH.kiln]?.resource;
/** The share of life a hot cast burns, what each one before it adds, and the share the door gives way at. */
const BURN = RESOURCE?.burn ?? 0;
const STEP = RESOURCE?.burnStep ?? 0;
const FLOOR = RESOURCE?.holdAt ?? 0;
const { WHITE, FLAME, CHAR } = FX_COLORS;
/** The ring's size at the feet, the middle of its bricks as a share of it, and the places on it. */
const RING = 1.3;
const BRICK_AT = 0.78;
const PLACES = 10;
/** Life this far above the floor, or less than two casts' burn, is near it. */
const NEAR_FLOOR = 0.15;
/** Seconds between heartbeats: far from the floor, and how much sooner right on it. */
const BEAT = 1.15;
const BEAT_SOONER = 0.6;
/** Seconds the door's opening waits to learn what opened it, and how near a Vent's cast must be. */
const WAIT_S = 0.15;
const VENT_NEAR = 0.6;
/** Seconds between two white flecks of White-Hot. */
const FLECK_EVERY = 0.22;
const SHUT_UP = 2.9;

export class KilnFx implements EmberPart {
  private readonly glaze: KilnGlaze;
  /** An owner frame has come since the place was entered: what differs from it is news. */
  private seen = false;
  /** The door opened and what opened it is not yet drawn: when, the casts it held, and the life then. */
  private openAt = -1;
  private openCasts = 0;
  private openShare = 1;
  /** The own last Vent: its cast and release, and the casts that had burned then. */
  private ventAt = -1e9;
  private ventTo = 0;
  /** Until when casts burn nothing (Flame Wreath, Firestorm). */
  private safeTo = 0;
  private beatAt = 0;
  private fleckAt = 0;
  private shown = -1;
  /** What the last frame found, for the slots. */
  private casts = -1;
  private full = false;
  private low = false;
  /** An own hot Inkfall: the drop behind the hero, when it lands and how wide it is. */
  private dropAt = 0;
  private dropX = 0;
  private dropZ = 0;
  private dropR = 0;

  constructor(private readonly ctx: EmberContext) {
    this.glaze = new KilnGlaze(ctx);
  }

  reset(): void {
    this.glaze.reset();
    this.seen = false;
    this.openAt = -1;
    this.ventAt = -1e9;
    this.safeTo = 0;
    this.beatAt = 0;
    this.shown = -1;
    this.casts = -1;
    this.full = false;
    this.low = false;
    this.dropAt = 0;
  }

  owner(now: Readonly<EmberOwner>, was: Readonly<EmberOwner>): void {
    this.glaze.owner(now);
    const first = !this.seen;
    this.seen = true;
    const hero = this.ctx.host.slots[this.ctx.ownId];
    if (first || !hero) return;
    if (now.hp <= 0) {
      this.openAt = -1;
      this.safeTo = 0;
      return;
    }
    if (was.hotCasts < 0) {
      if (now.hotCasts >= 0) this.shut(hero);
    } else if (now.hotCasts < 0) {
      this.openAt = this.ctx.now;
      this.openCasts = was.hotCasts;
      this.openShare = now.maxHp > 0 ? now.hp / now.maxHp : 1;
    } else if (now.hotCasts > was.hotCasts) this.brick(hero, now.hotCasts);
  }

  /** Inkfall while Overheated falls before and behind the hero, not on the aim: the recipe is moved to the first drop. */
  aim(c: SkillCastFx, skill: number, key: string): void {
    if (key !== 'inkfall' || !c.own) return;
    const p = this.ctx.params(skill);
    if (!this.hot(p['fill'] ?? 0)) return;
    const around = p['hotAround'] ?? 0;
    const len = Math.hypot(c.ax - c.x, c.az - c.z);
    if (around <= 0 || (p['count'] ?? 1) < 2 || (p['onAim'] ?? 0) > 0 || len < 0.01) return;
    const x = ((c.ax - c.x) / len) * around;
    const z = ((c.az - c.z) / len) * around;
    c.target = null;
    c.ax = c.x + x;
    c.az = c.z + z;
    this.dropX = c.x - x;
    this.dropZ = c.z - z;
    this.dropR = p['radius'] ?? 3.2;
    this.dropAt = this.ctx.now + c.delay + (p['delay'] ?? 0.85) + (p['stagger'] ?? 0);
    this.guide(c.delay + (p['delay'] ?? 0.85));
  }

  /** Whether the own hero is Overheated as a cast that builds `fill` Heat goes out: a held door, or a full bar. */
  private hot(fill: number): boolean {
    const o = this.ctx.owner;
    if (o.hotCasts >= 0) return true;
    // Permafrost never overheats.
    return o.maxHeat > 0 && o.heat + fill >= o.maxHeat - 0.01 && this.ctx.learned('key:shatter') <= 0;
  }

  cast(c: SkillCastFx, skill: number, key: string, fork: number): void {
    if (key === 'crackle_glaze') this.glaze.cast(c, fork);
    if (!c.own) return;
    if (skill === VENT) {
      this.ventAt = this.ctx.now;
      this.ventTo = this.ctx.now + c.delay;
    }
    const p = this.ctx.params(skill);
    // `noBurn`, and an `overheat` cast for as long as it lasts.
    const safe = Math.max(p['noBurn'] ?? 0, (p['overheat'] ?? 0) > 0 ? (p['duration'] ?? 0) : 0);
    if (safe > 0) this.safeTo = Math.max(this.safeTo, this.ctx.now + safe);
  }

  blast(actor: number, x: number, z: number, r: number, element: number): boolean {
    return this.glaze.blast(actor, x, z, r, element);
  }

  evade(actor: number): void {
    this.glaze.evade(actor);
    if (actor !== this.ctx.ownId) return;
    this.dropAt = 0;
    // A Vent cut short has opened the door and never goes out.
    if (this.ctx.now < this.ventTo) this.ventAt = -1e9;
  }

  glows(skill: number, ready: boolean): boolean {
    if (!ready) return false;
    if (skill === VENT) return this.casts >= 0 && (this.full || this.low);
    if (skill !== GLAZE) return false;
    // Thick Ash: the shell is thicker with this much Heat.
    const at = this.ctx.params(skill)['barrierAt'] ?? 0;
    return at > 0 && this.ctx.owner.heat >= at;
  }

  /** The casts that burned, over the Vent's slot. */
  badge(skill: number): number {
    return skill === VENT ? this.casts : -1;
  }

  draw(hero: PencilEntity, time: number): void {
    this.glaze.draw(hero, time);
    if (hero.dead) {
      this.openAt = -1;
      this.dropAt = 0;
    }
    if (this.openAt >= 0) this.opened(hero, time);
    if (this.dropAt > 0 && time >= this.dropAt) this.dropped();
    this.door(hero, time);
  }

  /** The shut door, each frame: the ring, the plate, the heartbeat. */
  private door(hero: PencilEntity, time: number): void {
    const o = this.ctx.owner;
    if (hero.dead || o.hotCasts < 0 || o.hp <= 0 || o.maxHp <= 0) {
      this.casts = -1;
      this.full = false;
      this.low = false;
      this.beatAt = 0;
      if (kilnHud.peek()) kilnHud.value = null;
      return;
    }
    const casts = o.hotCasts;
    const p = this.ctx.params(VENT);
    const per = p['perHotCast'] ?? 0;
    const most = p['hotCastMax'] ?? Infinity;
    const min = Math.round(p['hotCastMin'] ?? 0);
    const hot = casts >= min ? Math.min(most, casts * per) : 0;
    // Kiln Shell: a Vent breaks what is left of the Barrier for more.
    const broken = p['spendBarrier'] ?? 0;
    const shell = broken > 0 ? Math.min(p['spendBarrierMax'] ?? Infinity, (broken * o.barrier) / (o.maxHp * 0.1)) : 0;
    const full = per > 0 && hot >= most - 1e-6;
    const safe = Math.max(0, this.safeTo - time);
    const burn = BURN + STEP * casts;
    const room = Math.max(0, o.hp / o.maxHp - FLOOR);
    // The burn takes the Barrier before life.
    const shield = o.barrier / o.maxHp;
    const low = room < NEAR_FLOOR || room + shield < burn * 2;
    const last = safe <= 0 && burn > 0 && room + shield <= burn;
    if (full && !this.full && this.casts >= 0) this.ctx.host.cue('kiln:full', hero.x, hero.z, true, 1);
    this.casts = casts;
    this.full = full;
    this.low = low;
    this.plate(casts, burn, safe, hot + shell, full, casts < min ? min : 0, low, last);
    this.ring(hero, casts, min, room / Math.max(0.01, 1 - FLOOR), full, low, safe > 0);
    if (low) this.beat(hero, time, last ? 1 : 1 - Math.min(1, room / NEAR_FLOOR));
    else this.beatAt = 0;
  }

  private plate(
    casts: number,
    burn: number,
    safe: number,
    vent: number,
    full: boolean,
    from: number,
    low: boolean,
    last: boolean,
  ): void {
    const percent = Math.round(vent * 100);
    const seconds = Math.ceil(safe);
    const flags = (full ? 1 : 0) + (low ? 2 : 0) + (last ? 4 : 0);
    const key = casts + 256 * (percent + 1024 * (seconds + 64 * (flags + 8 * from)));
    if (key === this.shown && kilnHud.peek()) return;
    this.shown = key;
    kilnHud.value = {
      casts,
      burn: Math.round(burn * 100),
      safe: seconds,
      vent: percent,
      full,
      from,
      low,
      floor: Math.round(FLOOR * 100),
      last,
    };
  }

  private ring(
    hero: PencilEntity,
    casts: number,
    from: number,
    room: number,
    full: boolean,
    low: boolean,
    safe: boolean,
  ): void {
    const { fx } = this.ctx.host.view;
    const white = this.ctx.learned('key:conflagration') > 0;
    const flags = (full ? KILN_FULL : 0) + (low ? KILN_LOW : 0) + (white ? KILN_WHITE : 0) + (safe ? KILN_SAFE : 0);
    const code = Math.min(PLACES + 1, casts) + KILN_FLAGS * flags + KILN_FROM * Math.min(PLACES, from);
    const part = Math.max(0, Math.min(0.99, room));
    fx.put('kilnring', hero.x, hero.y + 0.08, hero.z, RING, this.turn(), 1, KILN_CLAY, 1, true, 0.43, code + part);
    // White-Hot: the cooldowns run twice as fast, and white flecks leave the bricks.
    if (!white || fx.low || this.ctx.now < this.fleckAt) return;
    this.fleckAt = this.ctx.now + FLECK_EVERY;
    const turn = this.ctx.now * 7.3;
    const o = this.ctx.options(0.09, 0.55, WHITE);
    o.vy = 2.2;
    fx.spawn('mote', hero.x + Math.sin(turn), hero.y + 0.15, hero.z + Math.cos(turn), o, FX_DECOR);
  }

  /** The turn that puts the ring's first brick on the camera's side of the feet. */
  private turn(): number {
    const { camera } = this.ctx.host.view;
    return Math.atan2(-(camera.fwd[0] as number), -(camera.fwd[2] as number));
  }

  private beat(hero: PencilEntity, time: number, urgency: number): void {
    if (time < this.beatAt) return;
    this.beatAt = time + BEAT - BEAT_SOONER * urgency;
    this.ctx.host.cue('kiln:heart', hero.x, hero.z, true, urgency);
  }

  /** The door shuts: the kiln's mouth over the head, closing. */
  private shut(hero: PencilEntity): void {
    this.openAt = -1;
    const { fx } = this.ctx.host.view;
    const o = this.ctx.options(0.85, 1.1, KILN_CLAY);
    o.follow = hero;
    o.dy = SHUT_UP;
    fx.spawn('kilnshut', hero.x, hero.y + SHUT_UP, hero.z, o, FX_RESERVED);
    o.follow = null;
    fx.dust(hero.x, hero.y, hero.z, 4, CHAR);
    fx.light(hero.x, hero.y + 1.2, hero.z, 5, 0.3);
    fx.shake(0.1);
    this.ctx.host.cue('kiln:shut', hero.x, hero.z, true, 1);
  }

  /** One more cast burned: its brick drops into the ring. */
  private brick(hero: PencilEntity, casts: number): void {
    const { fx } = this.ctx.host.view;
    const place = (Math.min(PLACES, casts) - 0.5) * ((Math.PI * 2) / PLACES) + this.turn();
    const x = hero.x + Math.sin(place) * RING * BRICK_AT;
    const z = hero.z + Math.cos(place) * RING * BRICK_AT;
    const o = this.ctx.options(0.3, 0.45, KILN_CLAY);
    o.vy = -5.5;
    o.gravity = -12;
    fx.spawn('kilnbrick', x, hero.y + 1.45, z, o, FX_RESERVED);
    fx.light(x, hero.y + 0.5, z, 2.5, 0.2);
    this.ctx.host.cue('kiln:brick', hero.x, hero.z, true, Math.min(1, casts / PLACES));
  }

  /** What opened the door, once the frame's events have said: a Vent, the floor, or another cast. */
  private opened(hero: PencilEntity, time: number): void {
    if (Math.abs(this.ventAt - this.openAt) < VENT_NEAR) {
      if (time < this.ventTo) return;
      this.vented(hero, this.openCasts);
    } else if (this.openShare <= FLOOR + 0.003) this.burnedOut(hero);
    else if (time - this.openAt < WAIT_S) return;
    else {
      shards(this.ctx, hero.x, hero.y + 0.6, hero.z, 5, 3, KILN_CLAY, 1);
      this.ctx.host.cue('kiln:open', hero.x, hero.z, true, 0.5);
    }
    this.openAt = -1;
  }

  /** The Vent of a shut door: the whole kiln goes out, larger for every cast that burned in it. */
  private vented(hero: PencilEntity, casts: number): void {
    const { fx } = this.ctx.host.view;
    const weight = Math.min(1, casts / PLACES);
    const radius = this.ctx.params(VENT)['radius'] ?? 4;
    const burst = this.ctx.options(radius * (0.8 + 0.35 * weight), 0.7 + 0.5 * weight, KILN_CLAY);
    burst.ground = true;
    burst.rot = casts * 0.7;
    fx.spawn('kilnburst', hero.x, hero.y + 0.1, hero.z, burst, FX_RESERVED);
    const column = this.ctx.options(0.6 + 0.65 * weight, 0.65 + 0.4 * weight, KILN_CLAY);
    column.aspect = 2 + 1.4 * weight;
    column.follow = hero;
    column.dy = (0.6 + 0.65 * weight) * (2 + 1.4 * weight) * 0.85;
    fx.spawn('kilnchimney', hero.x, hero.y + column.dy, hero.z, column, FX_RESERVED);
    column.follow = null;
    if (weight >= 0.5) {
      const second = this.ctx.options(radius * 0.65, 0.55, KILN_HOT);
      second.ground = true;
      second.rot = casts * 1.9;
      fx.spawn('kilnburst', hero.x, hero.y + 0.12, hero.z, second, FX_NORMAL);
    }
    shards(this.ctx, hero.x, hero.y + 1, hero.z, 6 + 2 * Math.min(PLACES, casts), 4 + 4 * weight, KILN_CLAY, 1);
    fx.light(hero.x, hero.y + 1.5, hero.z, 6 + 7 * weight, 0.3 + 0.25 * weight);
    fx.shake(0.12 + 0.22 * weight);
    this.ctx.host.cue('kiln:vent', hero.x, hero.z, true, weight);
  }

  /** Life fell to the floor: the bricks crumble to ash, and nothing is gained. */
  private burnedOut(hero: PencilEntity): void {
    const { fx } = this.ctx.host.view;
    const o = this.ctx.options(2, 1.1, KILN_ASH);
    o.ground = true;
    fx.spawn('kilnburst', hero.x, hero.y + 0.1, hero.z, o, FX_RESERVED);
    shards(this.ctx, hero.x, hero.y + 0.4, hero.z, 9, 1.8, KILN_ASH, 1);
    fx.dust(hero.x, hero.y, hero.z, 8, KILN_ASH);
    this.ctx.host.cue('kiln:burnout', hero.x, hero.z, true, 1);
  }

  /** The ring on the ground where the second hot drop will fall. */
  private guide(life: number): void {
    const { fx, world } = this.ctx.host.view;
    const y = world.surface(this.dropX, this.dropZ) + 0.09;
    const ring = this.ctx.options(this.dropR, life, CHAR);
    ring.ground = true;
    fx.spawn('dashring', this.dropX, y, this.dropZ, ring, FX_RESERVED);
    const mark = this.ctx.options(this.dropR, life, FLAME);
    mark.ground = true;
    fx.spawn('mark', this.dropX, y, this.dropZ, mark, FX_NORMAL);
  }

  private dropped(): void {
    this.dropAt = 0;
    const { fx, world } = this.ctx.host.view;
    const y = world.surface(this.dropX, this.dropZ) + 0.09;
    const blot = this.ctx.options(this.dropR, 1.4, CHAR);
    blot.ground = true;
    fx.spawn('inkblot', this.dropX, y, this.dropZ, blot, FX_NORMAL);
    const flames = this.ctx.options(this.dropR * 0.8, 0.5, FLAME);
    flames.ground = true;
    fx.spawn('flames', this.dropX, y + 0.01, this.dropZ, flames, FX_NORMAL);
    fx.light(this.dropX, y + 1, this.dropZ, 5, 0.2);
  }
}
