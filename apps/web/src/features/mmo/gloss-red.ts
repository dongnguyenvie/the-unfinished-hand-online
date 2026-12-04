// The Red-Pen's marks (docs/content/skill-effects.md §4.10): the corrections over each foe's head (cut, red and ring, held,
// missing or fading), the stamp of a correction landing on the foe, the verdict of a finisher, the lines of Redline, the
// final strikes of The Red Pen, the wet puddle of the Blotch and the corrections written on the hero (`marksOnMe`).
// Every mark is a held quad put again each frame or a few particles at an event, and every record is made here once:
// a frame or an event allocates nothing but the text of a verdict's number.
import { content, story } from '@repo/contract';
import { TALLIES_ON, TALLY_SLOTS, ZONE_OWNER } from '@repo/engine';
import {
  CORRECTION_ALL,
  CORRECTION_ASPECT,
  CORRECTION_FADING,
  CORRECTION_ON_ME,
  CORRECTION_POP,
  FX_COLORS,
  FX_DECOR,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';
import { signal } from '@preact/signals';

import { AVATARS, KIND_CUT, KIND_RED, KIND_RING, type GlossKit } from './gloss-kit';

const { RED } = FX_COLORS;
/** The corrections' kinds in the order the sign row shows them, and the finisher's multipliers' params. */
const KINDS = [KIND_CUT, KIND_RED, KIND_RING] as const;
const MULS = ['kindMul1', 'kindMul2', 'kindMul3'] as const;
/** The corrections' height on the screen in CSS pixels at least, and the least size in metres close up. */
const MARK_PX = 36;
const MARK_SIZE = 0.5;
/** Half a name plate and half a damage number, CSS pixels: the marks stand clear of them. */
const PLATE_PX = 54;
const NUMBERS_PX = 30;
/** Metres the hero is past a foe before the marks change sides. */
const SIDE_KEEP = 0.5;
/** Seconds the newest sign pops, a finisher's verdict counts after its release, a Redline's copy likewise. */
const POP_S = 0.22;
const FINISH_S = 1.5;
const REDLINE_S = 1.5;
/** Seconds after an own Hand It Back in which a stamp is drawn large. */
const HAND_BACK_S = 1.0;
/** How long a stamp of a correction takes to land, and the most at once. */
const STAMP_S = 0.45;
const STAMPS = 8;
/** Puddles kept at once, and the most a foe's crumbs of a lapse. */
const PUDDLES = 32;
/** A puddle dries over its last second. */
const DRY_S = 1;
/** Seconds a verdict stands, the most at once, and the number of a last strike's cross. */
const VERDICT_S = 0.9;
const VERDICTS = 12;
const CROSS = 4;

const CRUMB: [number, number, number] = [0.6, 0.32, 0.28];
const LAST = content.SKILL_KEYS.indexOf('strikethrough');

interface Puddle {
  used: boolean;
  actor: number;
  no: number;
  x: number;
  z: number;
  r: number;
  until: number;
}

/** A verdict over a foe or a spot: `n` strokes (4: a last strike's cross). */
interface Verdict {
  used: boolean;
  x: number;
  y: number;
  z: number;
  n: number;
  size: number;
  from: number;
}

interface Stamp {
  used: boolean;
  id: number;
  sign: number;
  size: number;
  from: number;
}

/** What others wrote corrections on the player: for the HUD; a new list only when something in it changed. */
export interface MarkOnMe {
  name: string;
  kinds: number;
  fading: boolean;
}
export const marksOnMe = signal<readonly MarkOnMe[]>([]);

/**
 * The corrections of a tally entry: its kind bits when it holds no points. A kind beside points is another class's (the
 * Bramble's doses), and nothing of ours.
 */
function corrections(e: number): number {
  return ((e >>> 16) & 0x7f) === 0 ? (e >>> 24) & 7 : 0;
}

/** The lowest set bit's place: 0 the cut, 1 the red, 2 the ring. */
function signOf(bits: number): number {
  return bits & 1 ? 0 : bits & 2 ? 1 : 2;
}

function count(bits: number): number {
  return (bits & 1) + ((bits >> 1) & 1) + ((bits >> 2) & 1);
}

export class RedPen {
  // The own tally as the last owner frame had it, and the same as this one has it.
  private len = 0;
  private readonly ids = new Int32Array(TALLY_SLOTS).fill(-1);
  private readonly kinds = new Uint8Array(TALLY_SLOTS);
  private readonly fade = new Uint8Array(TALLY_SLOTS);
  private readonly popTo = new Float64Array(TALLY_SLOTS);
  private readonly popSign = new Uint8Array(TALLY_SLOTS);
  private readonly side = new Int8Array(TALLY_SLOTS + TALLIES_ON);
  private readonly nIds = new Int32Array(TALLY_SLOTS).fill(-1);
  private readonly nKinds = new Uint8Array(TALLY_SLOTS);
  private readonly nFade = new Uint8Array(TALLY_SLOTS);
  private readonly nGain = new Uint8Array(TALLY_SLOTS);
  private readonly nPopTo = new Float64Array(TALLY_SLOTS);
  private readonly nPopSign = new Uint8Array(TALLY_SLOTS);
  private full = false;
  // The writers of corrections on the player.
  private readonly on = new Uint32Array(TALLIES_ON);
  private onLen = 0;
  /** The kinds each avatar had written on the hero when last told. */
  private readonly onKinds = new Uint8Array(AVATARS);
  private readonly stamps: Stamp[] = [];
  private readonly verdicts: Verdict[] = [];
  private lastFinal = -1;
  private readonly puddles: Puddle[] = [];
  /** Until when a finisher's verdict counts, its params, and until when Hand It Back's stamps are large. */
  private finishTo = -1;
  private finishP: Readonly<Record<string, number>> = {};
  private backTo = -1;
  /** Until when Redline copies and pulls, and whose it is from (the slot, or -1). */
  private redTo = -1;
  private redTarget = -1;
  private cueLeft = 0;
  // Where a mark stands: the metres from the camera to the foe and the placement it was given.
  private px = 0;
  private py = 0;
  private pz = 0;

  constructor(private readonly kit: GlossKit) {
    for (let i = 0; i < STAMPS; i++) this.stamps.push({ used: false, id: -1, sign: 0, size: 1, from: 0 });
    for (let i = 0; i < VERDICTS; i++) {
      this.verdicts.push({ used: false, x: 0, y: 0, z: 0, n: 1, size: 1, from: 0 });
    }
    for (let i = 0; i < PUDDLES; i++) {
      this.puddles.push({ used: false, actor: -1, no: 0, x: 0, z: 0, r: 1, until: 0 });
    }
  }

  reset(): void {
    this.len = 0;
    this.ids.fill(-1);
    this.kinds.fill(0);
    this.onLen = 0;
    this.onKinds.fill(0);
    this.full = false;
    for (let i = 0; i < STAMPS; i++) (this.stamps[i] as Stamp).used = false;
    for (let i = 0; i < VERDICTS; i++) (this.verdicts[i] as Verdict).used = false;
    this.lastFinal = -1;
    for (let i = 0; i < PUDDLES; i++) (this.puddles[i] as Puddle).used = false;
    this.finishTo = -1;
    this.backTo = -1;
    this.redTo = -1;
    if (marksOnMe.peek().length) marksOnMe.value = [];
  }

  /** One owner frame: the tally from `ZONE_OWNER.TALLY`, its own entries and those written on the hero. */
  owner(w: Uint32Array): void {
    const head = w[ZONE_OWNER.TALLY] ?? 0;
    // A dose that was popped leaves its kind behind, with no points: no correction.
    const mine = this.kit.host.venom(this.kit.ownId) ? 0 : Math.min(TALLY_SLOTS, head & 0xff);
    this.cueLeft = 1;
    let n = 0;
    for (let i = 0; i < mine; i++) {
      const e = w[ZONE_OWNER.TALLY + 1 + i] ?? 0;
      const k = corrections(e);
      // An entry without a correction is Debt or a dose.
      if (k === 0) continue;
      this.nIds[n] = e & 0xffff;
      this.nKinds[n] = k;
      this.nFade[n] = e >>> 31;
      n++;
    }
    this.writtenOnUs(w, Math.min(TALLIES_ON, (head >>> 8) & 0xff));
    this.changed(n);
  }

  /** The own tally changed: what came, what went and what was gained, from the last frame's to this one's. */
  private changed(n: number): void {
    const now = this.kit.now;
    const redOn = now < this.redTo;
    let targetGained = false;
    for (let j = 0; j < n; j++) {
      const id = this.nIds[j] as number;
      const was = this.wasKinds(id);
      const gain = (this.nKinds[j] as number) & ~was & 7;
      this.nGain[j] = gain;
      const prev = this.prevAt(id);
      this.nPopTo[j] = prev >= 0 ? (this.popTo[prev] as number) : 0;
      this.nPopSign[j] = prev >= 0 ? (this.popSign[prev] as number) : 0;
      if (id === this.redTarget && gain) targetGained = true;
    }
    for (let j = 0; j < n; j++) {
      const id = this.nIds[j] as number;
      const gain = this.nGain[j] as number;
      if (!gain) continue;
      const was = this.wasKinds(id);
      this.nPopSign[j] = signOf(gain);
      this.nPopTo[j] = now + POP_S;
      this.gained(id, gain, (this.nKinds[j] as number) === CORRECTION_ALL && was !== CORRECTION_ALL);
      if (redOn && id !== this.redTarget && this.redTarget >= 0) this.line(this.redTarget, id);
    }
    // What left: a finisher's verdict, or what lapsed.
    for (let i = 0; i < this.len; i++) {
      const id = this.ids[i] as number;
      const was = this.kinds[i] as number;
      let left = 0;
      for (let j = 0; j < n; j++) if (this.nIds[j] === id) left = this.nKinds[j] as number;
      const lost = was & ~left & 7;
      if (!lost) continue;
      if (now < this.finishTo) this.verdict(id, count(lost));
      else this.lapse(id);
      if (redOn && targetGained && id !== this.redTarget && this.redTarget >= 0) this.line(id, this.redTarget);
    }
    // The new tally is the old one from now on.
    this.len = n;
    for (let j = 0; j < n; j++) {
      this.ids[j] = this.nIds[j] as number;
      this.kinds[j] = this.nKinds[j] as number;
      this.fade[j] = this.nFade[j] as number;
      this.popTo[j] = this.nPopTo[j] as number;
      this.popSign[j] = this.nPopSign[j] as number;
    }
    this.full = false;
    for (let j = 0; j < n; j++) if ((this.kinds[j] as number) === CORRECTION_ALL) this.full = true;
  }

  private wasKinds(id: number): number {
    const at = this.prevAt(id);
    return at < 0 ? 0 : (this.kinds[at] as number);
  }

  private prevAt(id: number): number {
    for (let i = 0; i < this.len; i++) if (this.ids[i] === id) return i;
    return -1;
  }

  /** A foe gained `gain` bits: a stamp of each new sign lands on it, and a set that is complete is ready. */
  private gained(id: number, gain: number, complete: boolean): void {
    const e = this.kit.host.slots[id];
    if (!e) return;
    const big = this.kit.now < this.backTo;
    for (let i = 0; i < 3; i++) {
      if (!(gain & (KINDS[i] as number))) continue;
      this.stamp(id, i, big);
    }
    const sign = signOf(gain);
    if (this.cueLeft > 0) {
      this.cueLeft = 0;
      const name = big ? 'red:stamp' : sign === 0 ? 'red:cut' : sign === 1 ? 'red:wet' : 'red:ring';
      this.kit.host.cue(name, e.x, e.z, true, 0.6);
    }
    if (complete) {
      this.kit.burst('shock', e.x, e.y + 0.09, e.z, 2.2, 0.4, RED, true);
      this.kit.burst('spikes', e.x, e.y + e.height * e.scale * 0.6, e.z, 1.2, 0.3, RED, false);
      this.kit.host.cue('red:full', e.x, e.z, true, 1);
    }
  }

  private stamp(id: number, sign: number, big: boolean): void {
    for (let i = 0; i < STAMPS; i++) {
      const s = this.stamps[i] as Stamp;
      if (s.used && this.kit.now - s.from < STAMP_S) continue;
      s.used = true;
      s.id = id;
      s.sign = sign;
      s.size = big ? 1.6 : 0.9;
      s.from = this.kit.now;
      return;
    }
  }

  /** A finisher's verdict on a foe that lost `spent` kinds: as many strokes across it, the number, and a shake at three. */
  private verdict(id: number, spent: number): void {
    const e = this.kit.host.slots[id];
    if (!e) return;
    const { fx } = this.kit.host.view;
    const y = e.y + e.height * e.scale * 0.55;
    this.judge(e.x, y, e.z, spent, 0.9 + 0.25 * spent);
    if (spent >= 3) {
      this.kit.burst('ring', e.x, e.y + 0.09, e.z, 2.4, 0.5, RED, true);
      this.kit.burst('spikes', e.x, y, e.z, 1.6, 0.3, RED, false);
      fx.shake(0.14);
    }
    const mul = this.finishP[MULS[spent - 1] as string] ?? this.strikeParam(MULS[spent - 1] as string);
    this.kit.host.float(e.x, e.y + e.height * e.scale + 0.4, e.z, `×${mul.toFixed(1)}`, 'crit debt');
    this.kit.host.cue('red:strike', e.x, e.z, true, spent / 3);
  }

  /** A verdict at a point; the oldest gives way. */
  private judge(x: number, y: number, z: number, n: number, size: number): void {
    let v = this.verdicts[0] as Verdict;
    for (let i = 0; i < VERDICTS; i++) {
      const q = this.verdicts[i] as Verdict;
      if (!q.used) {
        v = q;
        break;
      }
      if (q.from < v.from) v = q;
    }
    v.used = true;
    v.x = x;
    v.y = y;
    v.z = z;
    v.n = n;
    v.size = size;
    v.from = this.kit.now;
  }

  private strikeParam(key: string): number {
    return story.SKILLS[LAST]?.params[key] ?? 1;
  }

  /** The kinds left a foe with no finisher near: a few crumbs fall and a quiet sound. */
  private lapse(id: number): void {
    const e = this.kit.host.slots[id];
    if (!e || e.dead) return;
    const o = this.kit.options(0.08, 0.6, CRUMB);
    o.gravity = 8;
    for (let i = 0; i < 3; i++) {
      o.vx = (i - 1) * 0.5;
      this.kit.host.view.fx.spawn('mote', e.x, e.y + e.height * e.scale * 0.5, e.z, o, FX_DECOR);
    }
    this.kit.host.cue('red:lose', e.x, e.z, true, 0);
  }

  /** A line of strokes from one foe to another (Redline's copy and pull). */
  private line(from: number, to: number): void {
    const a = this.kit.host.slots[from];
    const b = this.kit.host.slots[to];
    if (!a || !b) return;
    const dx = b.x - a.x;
    const dz = b.z - a.z;
    const rot = Math.atan2(dx, dz) + Math.PI / 2;
    const n = 5;
    for (let i = 0; i < n; i++) {
      const f = (i + 0.5) / n;
      const y = a.y + a.height * a.scale * 0.5 + (b.y - a.y) * f;
      this.kit.burst('strike', a.x + dx * f, y, a.z + dz * f, 0.4, 0.5, RED, false, rot, 0.2);
    }
    this.kit.host.cue('red:cut', a.x + dx / 2, a.z + dz / 2, true, 0.3);
  }

  /** The own cast of a Red-Pen skill: what its finisher, its Hand It Back's stamp and its Redline do. */
  cast(c: SkillCastFx, skill: number, key: string, fork: number): void {
    if (!c.own) return;
    const p = story.SKILLS[skill]?.params;
    if (!p) return;
    const at = this.kit.now + c.delay;
    if (key === 'hand_back') {
      this.backTo = at + HAND_BACK_S;
      if (fork === 1) this.finish(at, p);
    }
    if ((p['kindClear'] ?? 0) > 0 || (p['finals'] ?? 0) > 0) this.finish(at, p);
    if (key === 'redline') {
      // What a pull takes from a foe is no verdict.
      this.finishTo = -1;
      this.redTo = at + REDLINE_S;
      this.redTarget = c.target ? this.kit.host.slots.indexOf(c.target) : -1;
    }
  }

  private finish(at: number, p: Readonly<Record<string, number>>): void {
    this.redTo = -1;
    this.finishTo = at + FINISH_S;
    this.finishP = p;
  }

  /** Event kind 50: a blotch's puddle is laid, told again, or (no time left) taken up. True for ours. */
  placed(
    actor: number,
    skill: number,
    x: number,
    z: number,
    _a: number,
    _b: number,
    value: number,
    hz: number,
  ): boolean {
    const p = story.SKILLS[skill]?.params;
    // A mark that writes a kind and no points: the Strider's cords write doses, which have both.
    if (!p || (p['tallyKind'] ?? 0) <= 0 || (p['tally'] ?? 0) > 0) return false;
    const left = (value & 0xffff) / hz;
    const no = (value >>> 16) & 3;
    let q = this.puddleOf(actor, no);
    if (left <= 0) {
      if (q) q.used = false;
      return true;
    }
    if (!q) {
      q = this.freePuddle();
      q.used = true;
      q.actor = actor;
      q.no = no;
      this.kit.host.cue('red:wet', x, z, actor === this.kit.ownId, 0.5);
    }
    q.x = x;
    q.z = z;
    q.r = Math.max(0.5, ((value >>> 21) & 0xff) / 10);
    q.until = this.kit.now + left;
    return true;
  }

  private puddleOf(actor: number, no: number): Puddle | null {
    for (let i = 0; i < PUDDLES; i++) {
      const q = this.puddles[i] as Puddle;
      if (q.used && q.actor === actor && q.no === no) return q;
    }
    return null;
  }

  /** A free puddle, or the one that dries first when there is none. */
  private freePuddle(): Puddle {
    let soonest = this.puddles[0] as Puddle;
    for (let i = 0; i < PUDDLES; i++) {
      const q = this.puddles[i] as Puddle;
      if (!q.used) return q;
      if (q.until < soonest.until) soonest = q;
    }
    return soonest;
  }

  /** The last strikes of The Red Pen (`finals`): a red cross in a circle over the spot, one for each blast. */
  blast(actor: number, x: number, z: number, r: number): boolean {
    const p = this.kit.recent(actor, 1.5);
    if (!p || (p['finals'] ?? 0) <= 0 || r >= 1) return false;
    const own = actor === this.kit.ownId;
    const y = this.kit.host.view.world.surface(x, z) + 1.0;
    // Several on one foe (`finalOne`) stand beside each other.
    let beside = 0;
    for (let i = 0; i < VERDICTS; i++) {
      const v = this.verdicts[i] as Verdict;
      if (v.used && v.n === CROSS && this.kit.now - v.from < 0.1 && Math.abs(v.z - z) < 1) beside++;
    }
    this.judge(x + ((beside % 3) - (beside > 0 ? 1 : 0)) * 0.8, y + (beside % 2) * 0.7, z, CROSS, own ? 1.25 : 0.8);
    this.kit.burst('ring', x, y - 0.9, z, own ? 1.6 : 0.9, 0.45, RED, true);
    if (this.kit.now - this.lastFinal > 0.08) {
      this.lastFinal = this.kit.now;
      if (own) this.kit.host.view.fx.shake(0.12);
      this.kit.host.cue('red:final', x, z, own, own ? 1 : 0.4);
    }
    return true;
  }

  /** Whether `skill`, on the bar, has something to finish: a full set of corrections, and ink for the strike. */
  ready(skill: number, ink: number): boolean {
    if (!this.full) return false;
    const p = story.SKILLS[skill]?.params;
    return !!p && (p['kindClear'] ?? 0) > 0 && ink >= (p['minUnit'] ?? 0);
  }

  /** Corrections written on the hero: a list only when it changed, and a sound when one is new. */
  private writtenOnUs(w: Uint32Array, len: number): void {
    let same = len === this.onLen;
    for (let i = 0; i < len; i++) {
      const e = w[ZONE_OWNER.TALLY + 1 + TALLY_SLOTS + i] ?? 0;
      same = same && e === this.on[i];
      this.on[i] = e;
    }
    if (same) return;
    this.onLen = len;
    const list: MarkOnMe[] = [];
    let fresh = false;
    for (let i = 0; i < len; i++) {
      const e = this.on[i] as number;
      const id = e & 0xffff;
      const k = corrections(e);
      if (k === 0 || id >= AVATARS || this.kit.host.venom(id)) continue;
      if ((k & ~(this.onKinds[id] as number)) !== 0) fresh = true;
      list.push({ name: this.kit.host.name(id), kinds: k, fading: e >>> 31 === 1 });
    }
    // Who is gone from the list starts again.
    this.onKinds.fill(0);
    for (let i = 0; i < len; i++) {
      const e = this.on[i] as number;
      if ((e & 0xffff) < AVATARS) this.onKinds[e & 0xffff] = corrections(e);
    }
    if (list.length > 0 || marksOnMe.peek().length > 0) marksOnMe.value = list;
    const hero = this.kit.host.slots[this.kit.ownId];
    if (fresh && hero) this.kit.host.cue('red:onme', hero.x, hero.z, true, 0.6);
  }

  /** How far over a figure's feet its mark stands. */
  private over(e: PencilEntity): number {
    return e.height * e.scale + e.lift + 0.62;
  }

  /** Metres from the camera to a figure, as a thumb's eye sees them on the screen. */
  private metres(e: PencilEntity): number {
    const view = this.kit.host.view;
    const cam = view.camera;
    const dx = e.x - (cam.pos[0] as number);
    const dy = e.y + 1.5 - (cam.pos[1] as number);
    const dz = e.z - (cam.pos[2] as number);
    const dist = Math.sqrt(dx * dx + dy * dy + dz * dz);
    return (dist * 2 * (cam.tan[1] as number)) / Math.max(1, view.renderer.size.cssH);
  }

  /** Beside the head, on the side away from the hero: the place (`px`, `py`, `pz`) and the mark's size. */
  private place(e: PencilEntity, hero: PencilEntity, at: number, out: number, metres: number): number {
    const cam = this.kit.host.view.camera;
    const size = Math.max(MARK_SIZE, MARK_PX * metres);
    const hx = (hero.x - e.x) * (cam.right[0] as number) + (hero.z - e.z) * (cam.right[2] as number);
    if (hx > SIDE_KEEP) this.side[at] = -1;
    else if (hx < -SIDE_KEEP || this.side[at] === 0) this.side[at] = 1;
    // Clear of a player's name plate, and of the numbers that rise over a monster.
    const clear = e.kind === 'player' ? PLATE_PX * metres : Math.max(e.radius * 0.6 + 0.1, NUMBERS_PX * metres);
    const aside = out * (this.side[at] as number) * (clear + size);
    this.px = e.x + (cam.right[0] as number) * aside;
    this.pz = e.z + (cam.right[2] as number) * aside;
    this.py = e.y + this.over(e) + size * CORRECTION_ASPECT - 0.45;
    return size;
  }

  /** One frame: the marks on the foes, on the hero, the stamps and the puddles. */
  draw(hero: PencilEntity): void {
    const kit = this.kit;
    const now = kit.now;
    const { fx } = kit.host.view;
    for (let i = 0; i < this.len; i++) {
      const id = this.ids[i] as number;
      const e = kit.host.slots[id];
      if (!e || e.dead) continue;
      const pop = this.popTo[i] as number;
      const code =
        (this.kinds[i] as number) +
        (this.fade[i] ? CORRECTION_FADING : 0) +
        (pop > now ? ((this.popSign[i] as number) + 1) * CORRECTION_POP : 0);
      const size = this.place(e, hero, i, 1, this.metres(e));
      fx.put('corrections', this.px, this.py, this.pz, size, 0, CORRECTION_ASPECT, RED, 1, false, 0.3, code);
    }
    for (let i = 0; i < this.onLen; i++) {
      const w = this.on[i] as number;
      const e = kit.host.slots[w & 0xffff];
      const k = corrections(w);
      if (!e || e.dead || k === 0 || kit.host.venom(w & 0xffff)) continue;
      const code = k + CORRECTION_ON_ME + (w >>> 31 ? CORRECTION_FADING : 0);
      const size = this.place(e, hero, TALLY_SLOTS + i, 1, this.metres(e));
      fx.put('corrections', this.px, this.py, this.pz, size, 0, CORRECTION_ASPECT, RED, 1, false, 0.7, code);
    }
    for (let i = 0; i < STAMPS; i++) {
      const s = this.stamps[i] as Stamp;
      if (!s.used) continue;
      const age = now - s.from;
      const e = kit.host.slots[s.id];
      if (age >= STAMP_S || !e || e.dead) {
        s.used = false;
        continue;
      }
      // The sign shrinks onto the foe's body as it lands.
      const land = 1 + 1.5 * Math.max(0, 1 - age / 0.25);
      fx.put(
        'corstamp',
        e.x,
        e.y + e.height * e.scale * 0.6,
        e.z,
        s.size * land * 0.5,
        0,
        1,
        RED,
        1,
        false,
        0.5,
        s.sign,
      );
    }
    for (let i = 0; i < VERDICTS; i++) {
      const v = this.verdicts[i] as Verdict;
      if (!v.used) continue;
      const run = (now - v.from) / VERDICT_S;
      if (run >= 1) v.used = false;
      // The number in the whole part, how far it has run in the fraction.
      else fx.put('redverdict', v.x, v.y, v.z, v.size, 0, 1, RED, 1, false, 0.4, v.n + 0.9 * run);
    }
    for (let i = 0; i < PUDDLES; i++) {
      const q = this.puddles[i] as Puddle;
      if (!q.used) continue;
      const left = q.until - now;
      if (left <= 0) {
        q.used = false;
        continue;
      }
      const whose = kit.whose(q.actor);
      const dry = Math.min(DRY_S, left) / DRY_S;
      const y = kit.host.view.world.surface(q.x, q.z) + 0.07;
      // Whose it is in the whole part, how wet in the fraction (`dry` times 0.9, so the parts stay apart).
      fx.put('redpool', q.x, y, q.z, q.r, 0, 1, RED, 1, true, (q.actor * 0.137) % 1, whose + 0.9 * dry);
    }
  }
}
