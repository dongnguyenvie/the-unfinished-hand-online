// The Pack's marks (docs/content/skill-effects.md §4.11), above all the pack out or in: the ink arrows of the whistle
// (from the Tamer to each companion as it runs out, or from each companion onto the Pointed foe as it folds in), the
// mark under each companion while a stance holds, the ring of paws round the prey of a closed pack, its flicker as the
// own Rapport runs dry, the paws scattered when a shared life bar empties, and Fan Out's glow when there is enough to
// close in. The stance comes in the sim's `PackSign`; of a pack that took its stance out of view nothing is known.
// The host and what the branches share: tamer-kit.ts. Everything is made once: a frame or an event allocates nothing.
import { content, story } from '@repo/contract';
import {
  FX_DECOR,
  FX_NORMAL,
  FX_RESERVED,
  LINE_FOE,
  LINE_OWN,
  PACK_GREEN,
  PACK_LIGHT,
  STYLE_PACK,
  TAMER_FOE,
  type PencilEntity,
  type Vec3,
} from '@repo/renderer-three/pencil';

import { AVATARS, SIGN_STANCE, STANCE_FREE, STANCE_IN, STANCE_OUT, type TamerBranch, type TamerKit } from './tamer-kit';

/** `packmark`'s code and `packarrow`'s (tamer-pack-glyphs.ts). */
const MARK_OUT = 0;
const MARK_IN = 1;
const MARK_PREY = 2;
const MARK_OWN = 4;
const MARK_FOE = 8;
const MARK_WARN = 16;
const ARROW_OUT = 0;
const ARROW_IN = 1;
const ARROW_FOE = 2;

/** Whose a mark is drawn as: the index of the tables below. */
const OWN = 0;
const FOE = 1;
const PARTY = 2;
const STRANGER = 3;
const ALPHA: readonly number[] = [1, 0.85, 0.55, 0.32];
const SCALE: readonly number[] = [1, 0.95, 0.8, 0.66];
/** Paws scattered by each companion of a pack that falls, and the sound's weight of another's whistle. */
const PRINTS: readonly number[] = [6, 5, 3, 2];
const HEARD: readonly number[] = [1, 0.6, 0.45, 0.25];

/** Others' companions marked in a frame at most, and how near the hero they must be. */
const CROWD = 15;
const RANGE = 28;
/** Seconds an arrow runs out and one folds in; the head of either is there after `HEAD_S`. */
const OUT_S = 1.1;
const IN_S = 0.75;
const HEAD_S = 0.28;
/** When the tail of an arrow running out starts after it. */
const TAIL_S = 0.65;
/** An arrow's half width, where it starts from the Tamer, how far past its companion it points and its least reach. */
const ARROW_HALF = 0.36;
const FROM = 0.4;
const PAST = 0.7;
const REACH_MIN = 1.8;
/** Seconds a stance just taken pops. */
const POP_S = 0.35;
/** The closed pack's mark flickers while the own Rapport lasts less than this many seconds. */
const WARN_S = 2.5;
/** Companions that fall within this long of the first fell together. */
const TOGETHER_S = 0.3;
const NEVER = -100;
const PRINT = 0.36;

const FAN = story.SKILLS[content.SKILL_KEYS.indexOf('fan_out')]?.params;
/** Rapport a closed pack takes a second. */
const DRAIN = FAN?.['drain'] ?? 6;
/** The Rapport the Pack's Lash asks before it calls the pack in. The branch sets it, so the skill row has none. */
const CALL_IN = story.SKILLS[content.SKILL_KEYS.indexOf('lash')]?.params['callIn'] ?? 40;

/** Fast at first, then slow. */
const ease = (t: number): number => 1 - (1 - t) * (1 - t);
const unit = (t: number): number => Math.min(1, Math.max(0, t));

export class Pack implements TamerBranch {
  /** Per avatar: when its pack last took a stance, which, and the generation of the slot then. */
  private readonly from = new Float64Array(AVATARS).fill(NEVER);
  private readonly mode = new Uint8Array(AVATARS);
  private readonly gen = new Int32Array(AVATARS).fill(-1);
  /** Whether the arrows of the last fold have met, and the frame the avatar's prey was last ringed. */
  private readonly met = new Uint8Array(AVATARS);
  private readonly ringed = new Int32Array(AVATARS);
  private frames = 0;
  /** Per avatar: the first companion of a fall, when and where, and how many fell with it. */
  private readonly fellAt = new Float64Array(AVATARS).fill(NEVER);
  private readonly fellN = new Uint8Array(AVATARS);
  private readonly fellX = new Float64Array(AVATARS);
  private readonly fellZ = new Float64Array(AVATARS);
  private whistleOwn = 0;
  private whistleOther = 0;
  private downOther = 0;

  constructor(private readonly kit: TamerKit) {}

  reset(): void {
    this.from.fill(NEVER);
    this.gen.fill(-1);
    this.fellAt.fill(NEVER);
    this.whistleOwn = 0;
    this.whistleOther = 0;
    this.downOther = 0;
  }

  sign(kind: number, actor: number, _other: number, x: number, z: number, _seconds: number, rest: number): void {
    if (kind !== SIGN_STANCE || actor >= AVATARS) return;
    const kit = this.kit;
    const stance = rest & 3;
    this.gen[actor] = kit.host.gens[actor] as number;
    this.met[actor] = 0;
    if (stance !== STANCE_OUT && stance !== STANCE_IN) {
      this.from[actor] = NEVER;
      return;
    }
    kit.seen(actor, STYLE_PACK);
    this.from[actor] = kit.now;
    this.mode[actor] = stance;
    const name = stance === STANCE_OUT ? 'pack:out' : 'pack:in';
    const grade = this.grade(actor);
    if (grade === OWN) {
      if (kit.now < this.whistleOwn) return;
      this.whistleOwn = kit.now + 0.25;
      kit.host.cue(name, x, z, true, 1);
    } else if (kit.now >= this.whistleOther) {
      this.whistleOther = kit.now + 0.7;
      kit.host.cue(name, x, z, false, HEARD[grade] as number);
    }
  }

  /** Two companions of a pack that fall at once are a shared life bar emptied: paws scatter from each that fell. */
  petFell(actor: number, _pet: number, x: number, z: number): void {
    const kit = this.kit;
    if (actor >= AVATARS) return;
    if (actor === kit.ownId ? !kit.ownShared : kit.styleOf(actor) !== STYLE_PACK) return;
    if (kit.now - (this.fellAt[actor] as number) > TOGETHER_S) {
      this.fellAt[actor] = kit.now;
      this.fellN[actor] = 1;
      this.fellX[actor] = x;
      this.fellZ[actor] = z;
      return;
    }
    const grade = this.grade(actor);
    this.fellN[actor] = (this.fellN[actor] as number) + 1;
    if (this.fellN[actor] === 2) {
      this.scatterPrints(this.fellX[actor] as number, this.fellZ[actor] as number, grade);
      if (grade === OWN) {
        kit.host.cue('pack:down', x, z, true, 1);
      } else if (kit.now >= this.downOther) {
        this.downOther = kit.now + 0.8;
        kit.host.cue('pack:down', x, z, false, HEARD[grade] as number);
      }
    }
    this.scatterPrints(x, z, grade);
  }

  ready(_skill: number, key: string, cooling: boolean): boolean {
    const kit = this.kit;
    return !cooling && key === 'fan_out' && !kit.ownGone && kit.ownStance === STANCE_OUT && kit.resource >= CALL_IN;
  }

  draw(hero: PencilEntity, time: number): void {
    const kit = this.kit;
    this.frames++;
    let crowd = CROWD;
    for (let i = 0; i < kit.pets; i++) {
      const a = kit.petOwner[i] as number;
      if (a >= AVATARS) continue;
      const mine = a === kit.ownId;
      if (!mine && this.gen[a] !== kit.host.gens[a]) continue;
      const owner = kit.host.slots[a] ?? null;
      if (owner?.dead) {
        // The sim ends the order of a Tamer that falls without a word of it.
        if (!mine) {
          kit.stance[a] = STANCE_FREE;
          this.gen[a] = -1;
        }
        this.from[a] = NEVER;
        continue;
      }
      const slot = kit.petSlot[i] as number;
      const pet = kit.figure(slot);
      if (!pet) continue;
      const stance = mine ? kit.ownStance : (kit.stance[a] as number);
      const age = time - (this.from[a] as number);
      const running = age >= 0 && age < (this.mode[a] === STANCE_OUT ? OUT_S : IN_S);
      if (stance === STANCE_FREE && !running) continue;
      if (!mine) {
        const dx = pet.x - hero.x;
        const dz = pet.z - hero.z;
        if (crowd <= 0 || dx * dx + dz * dz > RANGE * RANGE) continue;
        crowd--;
      }
      const grade = this.grade(a);
      if (stance !== STANCE_FREE) {
        this.under(pet, slot, grade, stance, age);
        if (stance === STANCE_IN && this.ringed[a] !== this.frames) {
          this.ringed[a] = this.frames;
          this.prey(a, grade, age);
        }
      }
      if (!running) continue;
      if (this.mode[a] === STANCE_OUT) {
        if (owner) this.runOut(owner, pet, slot, grade, age);
      } else {
        this.foldIn(a, owner, pet, slot, grade, age);
      }
    }
  }

  private grade(actor: number): number {
    const whose = this.kit.whose(actor);
    if (whose === LINE_OWN) return OWN;
    if (whose === LINE_FOE) return FOE;
    return this.kit.host.party(actor) ? PARTY : STRANGER;
  }

  private color(grade: number, stance: number): Vec3 {
    if (grade === FOE) return TAMER_FOE;
    return stance === STANCE_OUT ? PACK_LIGHT : PACK_GREEN;
  }

  /** The bits of a `packmark` for whose it is, and the own warning as a closed pack's Rapport runs dry. */
  private flags(grade: number, stance: number): number {
    if (grade === FOE) return MARK_FOE;
    if (grade !== OWN) return 0;
    return stance === STANCE_IN && this.kit.resource < DRAIN * WARN_S ? MARK_OWN + MARK_WARN : MARK_OWN;
  }

  /** The mark under a companion: loose and open out, small and tight in. */
  private under(pet: PencilEntity, slot: number, grade: number, stance: number, age: number): void {
    const { view } = this.kit.host;
    const out = stance === STANCE_OUT;
    const pop = Math.max(0, 1 - age / POP_S);
    view.fx.put(
      'packmark',
      pet.x,
      view.world.surface(pet.x, pet.z) + 0.07,
      pet.z,
      (pet.radius * pet.scale + (out ? 0.66 : 0.46)) * (SCALE[grade] as number),
      0,
      1,
      this.color(grade, stance),
      (ALPHA[grade] as number) * (out ? 0.88 : 1),
      true,
      (slot * 0.137) % 1,
      (out ? MARK_OUT : MARK_IN) + this.flags(grade, stance) + 0.9 * pop,
    );
  }

  /** The ring of paws round the foe a closed pack is on. Another's is left out where the own pack already rings. */
  private prey(actor: number, grade: number, age: number): void {
    const kit = this.kit;
    const foe = kit.pointed(actor);
    if (foe < 0) return;
    if (grade !== OWN && kit.ownStance === STANCE_IN && foe === kit.pointed(kit.ownId)) return;
    const e = kit.figure(foe);
    if (!e) return;
    const { view } = kit.host;
    const pop = Math.max(0, 1 - age / POP_S);
    view.fx.put(
      'packmark',
      e.x,
      view.world.surface(e.x, e.z) + 0.085,
      e.z,
      Math.max(1.2, e.radius * e.scale + 0.85) * (SCALE[grade] as number),
      0,
      1,
      this.color(grade, STANCE_IN),
      ALPHA[grade] as number,
      true,
      (actor * 0.37) % 1,
      MARK_PREY + this.flags(grade, STANCE_IN) + 0.9 * pop,
    );
  }

  /** An arrow from the Tamer to a companion, following it as it runs: the head flies first, the tail catches up. */
  private runOut(owner: PencilEntity, pet: PencilEntity, slot: number, grade: number, age: number): void {
    const dx = pet.x - owner.x;
    const dz = pet.z - owner.z;
    const d = Math.sqrt(dx * dx + dz * dz);
    // A companion at the Tamer's feet gets a way of its own, so the arrows still fan.
    const ux = d > 0.2 ? dx / d : Math.sin(slot * 2.4);
    const uz = d > 0.2 ? dz / d : Math.cos(slot * 2.4);
    const reach = Math.max(d + PAST, REACH_MIN);
    const gone = unit((age - TAIL_S) / (OUT_S - TAIL_S));
    const head = FROM + (reach - FROM) * ease(unit(age / HEAD_S));
    const tail = FROM + (reach - FROM) * 0.75 * gone;
    const y = owner.y + 0.75;
    const rise = pet.y + 0.5 - y;
    this.shot(
      owner.x + ux * tail,
      y + (rise * tail) / reach,
      owner.z + uz * tail,
      owner.x + ux * head,
      y + (rise * head) / reach,
      owner.z + uz * head,
      grade,
      STANCE_OUT,
      1 - gone * gone,
      slot,
    );
  }

  /** An arrow from a companion onto the Pointed foe, or the Tamer, that folds into that one point. */
  private foldIn(
    actor: number,
    owner: PencilEntity | null,
    pet: PencilEntity,
    slot: number,
    grade: number,
    age: number,
  ): void {
    const kit = this.kit;
    const foe = kit.pointed(actor);
    const to = foe >= 0 ? kit.figure(foe) : owner;
    if (!to) return;
    const ty = to.y + to.lift + Math.min(1.3, Math.max(0.5, to.height * to.scale * 0.5));
    if (age >= HEAD_S && !this.met[actor]) {
      this.met[actor] = 1;
      const size = 0.6 * (SCALE[grade] as number);
      const color = this.color(grade, STANCE_IN);
      const band = grade === OWN ? FX_RESERVED : FX_DECOR;
      kit.burst('packpaw', to.x, ty + 0.2, to.z, size, 0.5, color, false, ALPHA[grade] as number, 0, 1, band);
    }
    const head = ease(unit(age / HEAD_S));
    const tail = unit((age - HEAD_S) / (IN_S - HEAD_S)) ** 2;
    const y = pet.y + 0.5;
    const dx = to.x - pet.x;
    const dz = to.z - pet.z;
    this.shot(
      pet.x + dx * tail,
      y + (ty - y) * tail,
      pet.z + dz * tail,
      pet.x + dx * head,
      y + (ty - y) * head,
      pet.z + dz * head,
      grade,
      STANCE_IN,
      1,
      slot,
    );
  }

  /** One arrow with its tail at (ax, ay, az) and its head at (bx, by, bz); one too short to read is left out. */
  private shot(
    ax: number,
    ay: number,
    az: number,
    bx: number,
    by: number,
    bz: number,
    grade: number,
    stance: number,
    alpha: number,
    slot: number,
  ): void {
    const dx = bx - ax;
    const dy = by - ay;
    const dz = bz - az;
    const flat = Math.sqrt(dx * dx + dz * dz);
    const half = ARROW_HALF * (SCALE[grade] as number);
    const aspect = (Math.sqrt(flat * flat + dy * dy) * 0.5) / half;
    if (aspect < 0.7) return;
    this.kit.host.view.fx.along(
      'packarrow',
      (ax + bx) * 0.5,
      (ay + by) * 0.5,
      (az + bz) * 0.5,
      half,
      aspect,
      Math.atan2(dx, dz),
      Math.atan2(dy, flat),
      this.color(grade, stance),
      alpha * (ALPHA[grade] as number),
      (slot * 0.291) % 1,
      (stance === STANCE_OUT ? ARROW_OUT : ARROW_IN) + (grade === FOE ? ARROW_FOE : 0),
    );
  }

  /** Paw prints that scatter over the ground from where a companion fell; the own ones with one rising over them. */
  private scatterPrints(x: number, z: number, grade: number): void {
    const kit = this.kit;
    const { view } = kit.host;
    const n = PRINTS[grade] as number;
    const color = grade === FOE ? TAMER_FOE : PACK_GREEN;
    const band = grade === OWN ? FX_RESERVED : grade === STRANGER ? FX_DECOR : FX_NORMAL;
    const y = view.world.surface(x, z) + 0.09;
    for (let i = 0; i < n; i++) {
      const a = ((i + Math.random() * 0.7) / n) * Math.PI * 2;
      const speed = 2.6 + Math.random() * 2.6;
      const o = kit.options(PRINT * (SCALE[grade] as number), 0.9 + Math.random() * 0.5, color);
      o.ground = true;
      o.alpha = ALPHA[grade] as number;
      o.vx = Math.sin(a) * speed;
      o.vz = Math.cos(a) * speed;
      o.drag = 3.2;
      o.rot = a;
      view.fx.spawn('packpaw', x + Math.sin(a) * 0.25, y, z + Math.cos(a) * 0.25, o, band);
    }
    if (grade !== OWN) return;
    const o = kit.options(0.55, 0.85, PACK_LIGHT);
    o.vy = 1.6;
    o.rot = Math.random() - 0.5;
    view.fx.spawn('packpaw', x, y + 0.9, z, o, band);
  }
}
