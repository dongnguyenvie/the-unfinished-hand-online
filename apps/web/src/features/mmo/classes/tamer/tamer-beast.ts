// The Great Beast's marks (docs/content/skill-effects.md §4.12). The host and what the branches share: tamer-kit.ts.
// What a cast recipe cannot draw: the skid marks a ram leaves as the beast charges and the ink splash under each foe it
// knocks down, the half-ring on both ends of Back to Back and its flash when a blow is split, the beast that bursts into
// ink in its Tamer's place with a pale line running back into the hero, and the mark under a hero whose beast is gone.
// All records are made in the constructor: a frame or an event allocates nothing.
import { content, story } from '@repo/contract';
import {
  BEAST_AMBER,
  BEAST_BROWN,
  FX_DECOR,
  FX_NORMAL,
  FX_RESERVED,
  LINE_FOE,
  LINE_OWN,
  STYLE_BEAST,
  TAMER_FOE,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import { AVATARS, SIGN_INSTEAD, type TamerBranch, type TamerKit } from './tamer-kit';
import { MAX_TETHERS, TETHER_LAID, type TetherRow } from '../../tethers';

/** A damage event's `flags`. */
const TO_MONSTER = 1 << 1;
const OVER_TIME = 1 << 3;
const BY_COMPANION = 1 << 6;
const FROM_MONSTER = 1 << 0;

const BACK = story.SKILLS[content.SKILL_KEYS.indexOf('back_to_back')]?.params;
/** Back to Back's reach of the split and the stretch it breaks at, without upgrades. */
const BACK_NEAR = BACK?.['tetherNear'] ?? 4;
const BACK_BREAK = BACK?.['tetherBreak'] ?? 6;

/** Rams running at once, and the foes one of them can splash. */
const RUSHES = 8;
const RUSH_HITS = 12;
/** Seconds past a charge's own time its marks and blows are still taken: figures are drawn a little behind the sim. */
const RUSH_SLACK = 0.45;
/** Metres of travel between two skid marks, the hero's own and another's. */
const SKID_GAP = 0.8;
const SKID_GAP_OTHER = 1.3;
/** A skid piece's length over its width. */
const SKID_LONG = 0.68;
/** A move of this much in one frame is no charge (a swap, a new place). */
const JUMP = 4;
/** Casts farther than this by others leave no skid. */
const FAR = 50;

/** The size of a half-ring about the least figure and the largest. */
const HALF_MIN = 1.05;
const HALF_MAX = 1.9;
const BEAST_ROOM = 0.4;
/** Seconds a half-ring flashes, the least between two flashes of a line, and between two claps, own and others'. */
const FLASH_S = 0.4;
const FLASH_EVERY = 0.18;
const CLAP_OWN = 0.28;
const CLAP_OTHER = 0.8;
/** A line's reach as seen this long ago still counts for a blow. */
const SEEN_S = 0.3;

/** Fallen beasts drawn at once. */
const THREADS = 6;
/** Seconds the line's head takes to reach the hero, when its tail leaves, and when it is all in. */
const RUN_S = 0.75;
const TAIL_FROM = 0.35;
const THREAD_END = 1.2;
const PIECES = 7;
/** The line's half quad width, own and another's (its stroke is a quarter of it). */
const THREAD_OWN = 0.36;
const THREAD_OTHER = 0.24;
/** How high it arcs and how far it swings aside, metres. */
const ARC = 1.4;
const SWING = 0.55;
const SHAKE = 0.25;
/** Seconds between two of others' bursts heard. */
const HEARD_EVERY = 1;

/** The mark of a beast that is gone: its half size, and the seconds it comes in. */
const GONE_SIZE = 1.45;
const GONE_IN = 0.6;

interface Rush {
  used: boolean;
  actor: number;
  from: number;
  to: number;
  length: number;
  half: number;
  /** Where the charge starts, its aim and its direction. */
  x: number;
  z: number;
  aimX: number;
  aimZ: number;
  dirX: number;
  dirZ: number;
  /** The last point a skid reached, and the metres skidded. */
  lastX: number;
  lastZ: number;
  run: number;
  readonly hits: Int32Array;
  nHits: number;
}

interface Thread {
  used: boolean;
  actor: number;
  gen: number;
  x: number;
  y: number;
  z: number;
  from: number;
  arrived: boolean;
}

function smooth(t: number): number {
  const c = t < 0 ? 0 : t > 1 ? 1 : t;
  return c * c * (3 - 2 * c);
}

export class GreatBeast implements TamerBranch {
  /** Each avatar's great beast as last seen: its wire slot and that slot's generation. */
  private readonly beastOf = new Int32Array(AVATARS).fill(-1);
  private readonly beastGen = new Int32Array(AVATARS);
  /** Each avatar's Back to Back as last drawn: the companion it ties, whether a blow splits, and when. */
  private readonly linePet = new Int32Array(AVATARS).fill(-1);
  private readonly lineOn = new Uint8Array(AVATARS);
  private readonly lineSeen = new Float64Array(AVATARS);
  private readonly flashAt = new Float64Array(AVATARS);
  private readonly row: TetherRow = { holder: 0, other: 0, ally: false, breakAt: 0 };
  private readonly rushes: Rush[] = [];
  private readonly threads: Thread[] = [];
  private clapOwn = 0;
  private clapOther = 0;
  private heardAt = 0;
  /** Since when the own beast has been gone, -1 while it is not. */
  private goneFrom = -1;
  /** A point on a thread (`along`). */
  private px = 0;
  private py = 0;
  private pz = 0;

  constructor(private readonly kit: TamerKit) {
    for (let i = 0; i < RUSHES; i++) {
      this.rushes.push({
        used: false,
        actor: -1,
        from: 0,
        to: 0,
        length: 0,
        half: 0,
        x: 0,
        z: 0,
        aimX: 0,
        aimZ: 0,
        dirX: 0,
        dirZ: 1,
        lastX: 0,
        lastZ: 0,
        run: 0,
        hits: new Int32Array(RUSH_HITS),
        nHits: 0,
      });
    }
    for (let i = 0; i < THREADS; i++) {
      this.threads.push({ used: false, actor: -1, gen: 0, x: 0, y: 0, z: 0, from: 0, arrived: false });
    }
    this.flashAt.fill(-100);
    this.lineSeen.fill(-100);
  }

  reset(): void {
    this.beastOf.fill(-1);
    this.linePet.fill(-1);
    this.lineSeen.fill(-100);
    this.flashAt.fill(-100);
    for (let i = 0; i < RUSHES; i++) (this.rushes[i] as Rush).used = false;
    for (let i = 0; i < THREADS; i++) (this.threads[i] as Thread).used = false;
    this.clapOwn = 0;
    this.clapOther = 0;
    this.heardAt = 0;
    this.goneFrom = -1;
  }

  companion(slot: number, _e: PencilEntity, owner: number, _life: number, great: boolean): void {
    if (!great || owner >= AVATARS) return;
    this.beastOf[owner] = slot;
    this.beastGen[owner] = this.kit.host.gens[slot] as number;
  }

  /** The great beast of avatar `actor`, if it is in view and alive. */
  private beast(actor: number): PencilEntity | null {
    if (actor < 0 || actor >= AVATARS) return null;
    const slot = this.beastOf[actor] as number;
    if (slot < 0 || this.kit.host.gens[slot] !== this.beastGen[actor]) return null;
    return this.kit.figure(slot);
  }

  cast(c: SkillCastFx, skill: number, key: string): void {
    if (key !== 'ram' || c.actor >= AVATARS) return;
    if (!c.own && !c.party && c.dist > FAR) return;
    const p = story.SKILLS[skill]?.params;
    if (!p) return;
    const r = this.freeRush(c.actor);
    const e = this.beast(c.actor);
    const length = p['length'] ?? 10;
    r.used = true;
    r.actor = c.actor;
    r.from = this.kit.now + c.delay;
    r.to = r.from + length / (p['speed'] ?? 20) + RUSH_SLACK;
    r.length = length;
    r.half = p['width'] ?? 1;
    r.aimX = c.target ? c.target.x : c.ax;
    r.aimZ = c.target ? c.target.z : c.az;
    r.dirX = 0;
    r.dirZ = 1;
    r.run = 0;
    r.nHits = 0;
    this.start(r, e ? e.x : c.x, e ? e.z : c.z);
  }

  /** A ram's lane from (x, z) toward its aim. */
  private start(r: Rush, x: number, z: number): void {
    r.x = x;
    r.z = z;
    r.lastX = x;
    r.lastZ = z;
    const dx = r.aimX - x;
    const dz = r.aimZ - z;
    const d = Math.sqrt(dx * dx + dz * dz);
    if (d < 0.05) return;
    r.dirX = dx / d;
    r.dirZ = dz / d;
  }

  /** The actor's own record, else a free one, else the one that ends first. */
  private freeRush(actor: number): Rush {
    let best = this.rushes[0] as Rush;
    for (let i = 0; i < RUSHES; i++) {
      const r = this.rushes[i] as Rush;
      if (r.used && r.actor === actor) return r;
      if (best.used && (!r.used || r.to < best.to)) best = r;
    }
    return best;
  }

  sign(kind: number, actor: number, other: number, x: number, z: number): void {
    if (kind === SIGN_INSTEAD && actor < AVATARS) this.instead(actor, other, x, z);
  }

  /** The beast fell in its Tamer's place: it bursts into ink, and a pale line runs back into the hero. */
  private instead(actor: number, pet: number, x: number, z: number): void {
    const kit = this.kit;
    kit.seen(actor, STYLE_BEAST);
    const whose = kit.whose(actor);
    const own = whose === LINE_OWN;
    const foe = whose === LINE_FOE;
    const scale = own ? 1 : foe ? 0.85 : 0.65;
    const band = own ? FX_RESERVED : FX_NORMAL;
    const color = foe ? TAMER_FOE : BEAST_AMBER;
    const dark = foe ? TAMER_FOE : BEAST_BROWN;
    const e = kit.host.slots[pet] ?? this.beast(actor);
    const tall = e ? Math.min(3, Math.max(1.2, e.height * e.scale)) : 1.8;
    const view = kit.host.view;
    const y = view.world.surface(x, z);
    // The standing splashes are pulled toward the camera, clear of the body that falls there.
    const fwd = view.camera.fwd;
    const nx = x - (fwd[0] as number) * 1.1;
    const nz = z - (fwd[2] as number) * 1.1;
    const ny = y - (fwd[1] as number) * 1.1;
    kit.burst('tmbsplat', x, y + 0.08, z, 3.1 * scale, 2.4, color, true, 1, (actor * 0.9) % 6.28, 1, band);
    kit.burst('tmbsplat', nx, ny + tall * 0.65, nz, 2.1 * scale, 0.85, color, false, 1, 0.4, 1, band);
    kit.burst('tmbsplat', nx, ny + tall * 1.25, nz, 1.15 * scale, 0.6, color, false, 1, 2.3, 1, band);
    kit.burst('shock', x, y + 0.11, z, 3.4 * scale, 0.55, dark, true, 1, 0, 1, band);
    kit.scatter('bit', x, y + tall * 0.7, z, own ? 12 : 6, 0.22 * scale, dark);
    if (own) {
      kit.scatter('bit', x, y + tall, z, 6, 0.15, color);
      view.fx.light(x, y + 1, z, 6, 0.35);
      view.fx.shake(SHAKE);
      kit.host.cue('beast:instead', x, z, true, 1);
    } else if (kit.now >= this.heardAt) {
      this.heardAt = kit.now + HEARD_EVERY;
      kit.host.cue('beast:instead', x, z, false, 0.45);
    }
    let t = this.threads[0] as Thread;
    for (let i = 0; i < THREADS; i++) {
      const q = this.threads[i] as Thread;
      if (!q.used) {
        t = q;
        break;
      }
      if (q.from < t.from) t = q;
    }
    t.used = true;
    t.actor = actor;
    t.gen = kit.host.gens[actor] as number;
    t.x = x;
    t.y = y + tall * 0.55;
    t.z = z;
    t.from = kit.now;
    t.arrived = false;
  }

  tether(change: number, holder: number, _other: number, ally: boolean): void {
    // A line just laid flashes once, without a clap.
    if (ally && change === TETHER_LAID && holder < AVATARS) this.flashAt[holder] = this.kit.now;
  }

  petHurt(pet: number): void {
    for (let a = 0; a < AVATARS; a++) {
      if (this.linePet[a] === pet) this.split(a);
    }
  }

  damage(flags: number, actor: number, other: number): void {
    // A blow on a Tamer that is tied: the beast takes its share.
    if ((flags & (TO_MONSTER | OVER_TIME)) === 0 && other < AVATARS) this.split(other);
    // A ram's blow: ink splashes under what it knocks down.
    if ((flags & (FROM_MONSTER | OVER_TIME)) !== 0 || actor >= AVATARS || other === actor) return;
    if ((flags & TO_MONSTER) !== 0 && (flags & BY_COMPANION) === 0) return;
    for (let i = 0; i < RUSHES; i++) {
      const r = this.rushes[i] as Rush;
      if (r.used && r.actor === actor && this.kit.now >= r.from - 0.15 && this.kit.now < r.to) this.knocked(r, other);
    }
  }

  /** Ram `r` struck the figure in slot `slot`: a splash under it, once a charge, if it stands in the lane. */
  private knocked(r: Rush, slot: number): void {
    const kit = this.kit;
    const e = kit.host.slots[slot];
    if (!e || r.nHits >= RUSH_HITS) return;
    for (let i = 0; i < r.nHits; i++) if (r.hits[i] === slot) return;
    const dx = e.x - r.x;
    const dz = e.z - r.z;
    const at = dx * r.dirX + dz * r.dirZ;
    const aside = Math.abs(dx * r.dirZ - dz * r.dirX);
    const wide = e.radius * e.scale;
    if (at < -1.5 || at > r.length + 1.5 || aside > r.half + wide + 1.2) return;
    r.hits[r.nHits++] = slot;
    const whose = kit.whose(r.actor);
    const own = whose === LINE_OWN;
    const foe = whose === LINE_FOE;
    const size = Math.min(2.3, Math.max(1.15, wide * 2.6)) * (own || foe ? 1 : 0.72);
    const y = kit.host.view.world.surface(e.x, e.z);
    const color = foe ? TAMER_FOE : BEAST_AMBER;
    const alpha = own || foe ? 1 : 0.7;
    kit.burst('tmbsplat', e.x, y + 0.09, e.z, size, own ? 1.7 : 1.1, color, true, alpha, slot % 6, 1, FX_NORMAL);
    if (own) kit.scatter('bit', e.x, y + 0.4, e.z, 3, 0.16, BEAST_BROWN);
  }

  /** A blow was split between avatar `a` and its beast, if the two are near enough: both half-rings flash. */
  private split(a: number): void {
    const kit = this.kit;
    const now = kit.now;
    if (!this.lineOn[a] || now - (this.lineSeen[a] as number) > SEEN_S) return;
    if (now - (this.flashAt[a] as number) < FLASH_EVERY) return;
    const hero = kit.figure(a);
    if (!hero) return;
    this.flashAt[a] = now;
    if (a === kit.ownId) {
      if (now < this.clapOwn) return;
      this.clapOwn = now + CLAP_OWN;
      kit.host.cue('beast:split', hero.x, hero.z, true, 1);
    } else if (now >= this.clapOther) {
      this.clapOther = now + CLAP_OTHER;
      kit.host.cue('beast:split', hero.x, hero.z, false, 0.4);
    }
  }

  draw(hero: PencilEntity, time: number): void {
    this.drawRushes();
    this.drawBacks(time);
    this.drawThreads(time);
    this.drawGone(hero, time);
  }

  /** Each charge in flight: a skid mark behind the beast every so far it runs. */
  private drawRushes(): void {
    const kit = this.kit;
    const now = kit.now;
    for (let i = 0; i < RUSHES; i++) {
      const r = this.rushes[i] as Rush;
      if (!r.used) continue;
      if (now >= r.to) {
        r.used = false;
        continue;
      }
      const e = this.beast(r.actor);
      if (!e) continue;
      // While the beast gathers itself, the lane starts where it stands.
      if (now < r.from) {
        this.start(r, e.x, e.z);
        continue;
      }
      const dx = e.x - r.lastX;
      const dz = e.z - r.lastZ;
      const d = Math.sqrt(dx * dx + dz * dz);
      const gap = r.actor === kit.ownId ? SKID_GAP : SKID_GAP_OTHER;
      if (d < gap) continue;
      // Only what runs down the lane skids.
      if (d > JUMP || dx * r.dirX + dz * r.dirZ < 0.5 * d) {
        r.lastX = e.x;
        r.lastZ = e.z;
        continue;
      }
      const ux = dx / d;
      const uz = dz / d;
      const rot = Math.atan2(ux, uz);
      for (let left = d; left >= gap && r.run < r.length; left -= gap) {
        this.skid(r.actor, r.lastX + ux * gap * 0.5, r.lastZ + uz * gap * 0.5, rot);
        r.lastX += ux * gap;
        r.lastZ += uz * gap;
        r.run += gap;
      }
    }
  }

  private skid(actor: number, x: number, z: number, rot: number): void {
    const kit = this.kit;
    const whose = kit.whose(actor);
    const own = whose === LINE_OWN;
    const foe = whose === LINE_FOE;
    const size = own || foe ? 0.9 : 0.68;
    const y = kit.host.view.world.surface(x, z) + 0.075;
    kit.burst(
      'tmbskid',
      x,
      y,
      z,
      size,
      own ? 1.8 : 1.2,
      foe ? TAMER_FOE : BEAST_AMBER,
      true,
      own || foe ? 1 : 0.65,
      rot,
      SKID_LONG,
      own || foe ? FX_NORMAL : FX_DECOR,
    );
  }

  /** The half-rings on both ends of every Back to Back in view, and what a blow now would find. */
  private drawBacks(time: number): void {
    const kit = this.kit;
    const row = this.row;
    for (let i = 0; i < MAX_TETHERS; i++) {
      if (!kit.host.tethers.read(i, row) || !row.ally) continue;
      const a = row.holder;
      if (a >= AVATARS) continue;
      const from = kit.figure(a);
      const to = kit.figure(row.other);
      if (!from || !to) continue;
      const dx = to.x - from.x;
      const dz = to.z - from.z;
      const away = Math.sqrt(dx * dx + dz * dz);
      // An upgrade that stretches the line past its own break makes the reach as long.
      const near = row.breakAt > BACK_BREAK + 0.1 ? row.breakAt : Math.min(BACK_NEAR, row.breakAt);
      const on = away - to.radius * to.scale <= near + 0.05;
      this.linePet[a] = row.other;
      this.lineOn[a] = on ? 1 : 0;
      this.lineSeen[a] = time;
      const whose = kit.whose(a);
      const flash = Math.max(0, 1 - (time - (this.flashAt[a] as number)) / FLASH_S);
      const data = (on ? 1 : 0) + (whose === LINE_FOE ? 2 : 0) + 0.9 * Math.min(1, flash);
      const rot = Math.atan2(dx, dz);
      // Each stands at the other's back: its half ring is on the far side, so the two close round the pair.
      this.half(from, 0, rot + Math.PI, whose, on, data, (a * 0.173) % 1);
      // A great beast's body would stand over a ring of its own size.
      this.half(to, BEAST_ROOM, rot, whose, on, data, (a * 0.173 + 0.5) % 1);
    }
  }

  private half(
    e: PencilEntity,
    room: number,
    rot: number,
    whose: number,
    on: boolean,
    data: number,
    seed: number,
  ): void {
    const own = whose === LINE_OWN;
    const foe = whose === LINE_FOE;
    const full = own || foe;
    const size = (Math.min(HALF_MAX, Math.max(HALF_MIN, e.radius * e.scale * 2.1)) + room) * (full ? 1 : 0.82);
    const y = this.kit.host.view.world.surface(e.x, e.z) + 0.085;
    const alpha = own ? 1 : foe ? 0.95 : on ? 0.62 : 0.45;
    this.kit.host.view.fx.put(
      'tmbback',
      e.x,
      y,
      e.z,
      size,
      rot,
      1,
      foe ? TAMER_FOE : BEAST_AMBER,
      alpha,
      true,
      seed,
      data,
    );
  }

  /** The pale lines running from fallen beasts into their Tamers. */
  private drawThreads(time: number): void {
    const kit = this.kit;
    for (let i = 0; i < THREADS; i++) {
      const t = this.threads[i] as Thread;
      if (!t.used) continue;
      const age = time - t.from;
      if (age >= THREAD_END || kit.host.gens[t.actor] !== t.gen) {
        t.used = false;
        continue;
      }
      const e = kit.figure(t.actor);
      if (!e) continue;
      const whose = kit.whose(t.actor);
      const own = whose === LINE_OWN;
      const color = whose === LINE_FOE ? TAMER_FOE : BEAST_AMBER;
      const head = smooth(age / RUN_S);
      const tail = smooth((age - TAIL_FROM) / (THREAD_END - TAIL_FROM));
      if (head >= 1 && !t.arrived) {
        t.arrived = true;
        const y = kit.host.view.world.surface(e.x, e.z) + 0.1;
        kit.burst('shock', e.x, y, e.z, own ? 1.7 : 1.1, 0.45, color, true, own ? 1 : 0.7);
      }
      if (head - tail < 0.015) continue;
      const half = own ? THREAD_OWN : THREAD_OTHER;
      this.point(t, e, tail);
      let ax = this.px;
      let ay = this.py;
      let az = this.pz;
      for (let k = 1; k <= PIECES; k++) {
        this.point(t, e, tail + ((head - tail) * k) / PIECES);
        const dx = this.px - ax;
        const dy = this.py - ay;
        const dz = this.pz - az;
        const flat = Math.sqrt(dx * dx + dz * dz);
        const len = Math.sqrt(flat * flat + dy * dy);
        kit.host.view.fx.along(
          'tmbthread',
          (ax + this.px) * 0.5,
          (ay + this.py) * 0.5,
          (az + this.pz) * 0.5,
          half,
          (len * 0.5 + half * 0.5) / half,
          Math.atan2(dx, dz),
          Math.atan2(dy, flat),
          color,
          own ? 1 : 0.7,
          k * 0.137,
          k === PIECES ? 1 : 0,
        );
        ax = this.px;
        ay = this.py;
        az = this.pz;
      }
    }
  }

  /** The point `s` (0 the beast, 1 the hero's chest) of thread `t`, into `px`, `py`, `pz`. */
  private point(t: Thread, e: PencilEntity, s: number): void {
    const dx = e.x - t.x;
    const dz = e.z - t.z;
    const d = Math.sqrt(dx * dx + dz * dz);
    const swing = d > 0.01 ? (Math.sin(s * Math.PI * 2) * SWING) / d : 0;
    const chest = e.y + e.lift + e.height * e.scale * 0.6;
    this.px = t.x + dx * s - dz * swing;
    this.py = t.y + (chest - t.y) * s + Math.sin(s * Math.PI) * ARC;
    this.pz = t.z + dz * s + dx * swing;
  }

  /** While the own beast is gone: the mark under the hero. */
  private drawGone(hero: PencilEntity, time: number): void {
    const kit = this.kit;
    if (!kit.ownGone || hero.dead || kit.styleOf(kit.ownId) !== STYLE_BEAST) {
      this.goneFrom = -1;
      return;
    }
    if (this.goneFrom < 0) this.goneFrom = time;
    const come = Math.min(1, (time - this.goneFrom) / GONE_IN);
    const view = kit.host.view;
    const fwd = view.camera.fwd;
    view.fx.put(
      'tmbgone',
      hero.x,
      view.world.surface(hero.x, hero.z) + 0.07,
      hero.z,
      GONE_SIZE,
      Math.atan2(fwd[0] as number, fwd[2] as number),
      1,
      BEAST_AMBER,
      come,
      true,
      0.37,
      1 - come,
    );
  }
}
