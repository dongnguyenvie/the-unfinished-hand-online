// What a zone's events do to the picture when a blow lands (docs/content/skill-effects.md §4): hit sparks and
// damage numbers, the elite and boss kill burst, the telegraphs on the ground, chain jumps, the camera shake and the
// hit pause. It only draws: nothing here reaches the sim. An event allocates nothing but the number's text.
import { content } from '@repo/contract';
import {
  ELEMENT_FX,
  FX_COLORS,
  HIT_BLOCKED,
  HIT_CRIT,
  HIT_DOT,
  HIT_LIGHT,
  skillFxChain,
  telegraphHolds,
  WARN_LANE,
  WARN_SECTOR,
  type PencilEntity,
  type PencilView,
  type Telegraph,
  type Vec3,
} from '@repo/renderer-three/pencil';
import { t } from '../../shared/i18n';
import type { Plates } from '../world/plates';
import { companionNumberDue, damageText } from './damage-label';

/** `Meta.kind` of an avatar and of a monster. */
const KIND_AVATAR = 6;
const KIND_MONSTER = 7;
/** `ZEntity.flags` bits (rb_sim_netcode::zone::zflags): in a party with the owner, and dashing or leaping. */
const ZFLAG_PARTY = 1 << 8;
const ZFLAG_DASHING = 1 << 11;
/** `event_flags` bits of a Damage event. */
const EFLAG_FROM_MONSTER = 1 << 0;
const EFLAG_TO_MONSTER = 1 << 1;
const EFLAG_CRIT = 1 << 2;
const EFLAG_DOT = 1 << 3;
const EFLAG_BLOCKED = 1 << 4;
/** With `EFLAG_TO_MONSTER`: the blow is `actor`'s story companion's (`event_flags::BY_COMPANION`). */
const EFLAG_BY_COMPANION = 1 << 6;

// The number classes by element (features/world/styles/ui.css), made once.
const OWN_CLASS = ELEMENT_FX.map((_, i) => `e${i}`);
const CRIT_CLASS = ELEMENT_FX.map((_, i) => `crit e${i}`);
const DOT_CLASS = ELEMENT_FX.map((_, i) => `dot e${i}`);

/** The colour of a class's physical hits: its medium. */
const CLASS_MEDIUM: Readonly<Record<string, Vec3>> = {
  warden: FX_COLORS.WHITE,
  strider: FX_COLORS.INK,
  tamer: FX_COLORS.OCHRE,
  glossator: FX_COLORS.INDIGO,
  cyborg: FX_COLORS.CYAN,
  emberwright: FX_COLORS.FLAME,
};
/** The story companion's pencil, the gold of Corvin's trim (content/companions.json); its numbers are `.fl.ally`. */
const COMPANION_INK: Vec3 = [214 / 255, 170 / 255, 60 / 255];

/** The words of a blow a barrier took whole; also for a companion's wound (mmo-zone.ts). */
export const absorbedText = (n: number): string => t('zone.float.absorbed', { n });

const CLASS_COLORS: readonly Vec3[] = content.CLASS_KEYS.map((key) => CLASS_MEDIUM[key] ?? FX_COLORS.WHITE);

/** §4.3: hit pause in ms and shake amplitude. */
const PAUSE_ELITE = 60;
const PAUSE_BOSS = 110;
const PAUSE_CRIT_KILL = 40;
const SHAKE_ELITE = 0.22;
const SHAKE_BOSS = 0.35;
const SHAKE_CAUGHT = 0.25;

export class ZoneImpact {
  /** The class row and the party bit of each avatar slot, kept by the zone's frame (`avatar`). */
  private readonly slotClass: Uint8Array;
  private readonly slotParty: Uint8Array;
  // The player's hero, its zone flags and its target, as of the last frame (`own`, `target`).
  private ownId = -1;
  private ownFlags = 0;
  private targetSlot = -1;
  /** The monster whose last hit by the own hero was a crit, -1 for none: a death now is a crit kill. */
  private critOn = -1;
  private hero: PencilEntity | null = null;
  /** The scene's clock at this batch of events, and when the companion's latest number rose. */
  private now = 0;
  private allyNumberAt = Number.NEGATIVE_INFINITY;

  constructor(
    private readonly view: PencilView,
    private readonly plates: Plates,
    private readonly slots: readonly (PencilEntity | null)[],
    private readonly slotKind: Uint8Array,
  ) {
    this.slotClass = new Uint8Array(slots.length);
    this.slotParty = new Uint8Array(slots.length);
    view.fx.warns.onResolve = this.resolved;
  }

  /** An avatar slot as this frame shows it. */
  avatar(slot: number, classRow: number, zflags: number): void {
    this.slotClass[slot] = classRow;
    this.slotParty[slot] = (zflags & ZFLAG_PARTY) !== 0 ? 1 : 0;
  }

  /** Before a batch of events: who the player is and what they aim at. */
  begin(ownId: number, ownFlags: number, targetSlot: number, hero: PencilEntity, now: number): void {
    this.now = now;
    this.ownId = ownId;
    this.ownFlags = ownFlags;
    this.targetSlot = targetSlot;
    this.hero = hero;
  }

  /** A Damage event that is not quiet; `ground` is the ground's height at (x, z). */
  damage(
    flags: number,
    actor: number,
    other: number,
    x: number,
    ground: number,
    z: number,
    element: number,
    value: number,
    absorbed: number,
  ): void {
    const el = element >= 0 && element < ELEMENT_FX.length ? element | 0 : 0;
    const crit = (flags & EFLAG_CRIT) !== 0;
    const dot = (flags & EFLAG_DOT) !== 0;
    const blocked = (flags & EFLAG_BLOCKED) !== 0;
    if ((flags & (EFLAG_TO_MONSTER | EFLAG_BY_COMPANION)) === (EFLAG_TO_MONSTER | EFLAG_BY_COMPANION)) {
      this.companionHit(actor === this.ownId, x, ground, z, el, value, absorbed, crit);
      return;
    }
    const mine = actor === this.ownId;
    const hurt = other === this.ownId;
    const toMonster = (flags & EFLAG_TO_MONSTER) !== 0;
    if (mine && toMonster) this.critOn = crit ? other : -1;

    // The number: the player's own hits and wounds, and a party member's hits on the player's target.
    const partyHit = this.slotKind[actor] === KIND_AVATAR && this.slotParty[actor] === 1;
    let cls: string | null = null;
    if (hurt) cls = blocked ? 'miss' : 'hurt';
    else if (mine) cls = blocked ? 'miss' : (dot ? DOT_CLASS : crit ? CRIT_CLASS : OWN_CLASS)[el]!;
    else if (partyHit && (flags & EFLAG_FROM_MONSTER) === 0 && other === this.targetSlot) cls = 'far';
    if (cls !== null) {
      const text = damageText(value, absorbed, absorbedText);
      // A blow the barrier took whole is the quiet grey of a block, whoever's it was.
      if (text !== null) this.plates.float(null, x, ground + 1.1, z, text, value > 0 || cls === 'far' ? cls : 'miss');
    }

    let form = (crit ? HIT_CRIT : 0) | (dot ? HIT_DOT : 0) | (blocked ? HIT_BLOCKED : 0);
    // A hit on the player's hero or on a party member is the one red burst.
    if (hurt || (!toMonster && this.slotKind[other] === KIND_AVATAR && this.slotParty[other] === 1)) {
      this.view.fx.hit(x, ground + 1, z, -1, FX_COLORS.RED, form);
      return;
    }
    if (mine || other === this.targetSlot) form |= HIT_LIGHT;
    const medium =
      el === 0 && (flags & EFLAG_FROM_MONSTER) === 0 && this.slotKind[actor] === KIND_AVATAR
        ? CLASS_COLORS[this.slotClass[actor]!]
        : undefined;
    this.view.fx.hit(x, ground + 1, z, el, medium ?? ELEMENT_FX[el]!, form);
  }

  /**
   * A blow of a story companion on a monster. The player's own companion has its number in its own pencil and, with
   * each number, a stroke across the target; another's draws its sparks alone. It is not the hero's blow: no crit
   * kill pause.
   */
  private companionHit(
    own: boolean,
    x: number,
    ground: number,
    z: number,
    element: number,
    value: number,
    absorbed: number,
    crit: boolean,
  ): void {
    this.view.fx.hit(x, ground + 1, z, element, COMPANION_INK, crit ? HIT_CRIT : 0);
    if (!own || !companionNumberDue(this.now, this.allyNumberAt)) return;
    const text = damageText(value, absorbed, absorbedText);
    if (text === null) return;
    this.allyNumberAt = this.now;
    this.view.fx.stroke(x, ground + 1, z, COMPANION_INK);
    // A little under the hero's numbers, so the two stay apart on one target.
    this.plates.float(null, x, ground + 0.7, z, text, crit && value > 0 ? 'ally crit' : 'ally');
  }

  /** A MonsterDied event: `killer` is the avatar that landed the blow. */
  monsterDied(monster: number, killer: number, x: number, ground: number, z: number): void {
    this.view.fx.warns.cancel(monster);
    const rank = this.slotKind[monster] === KIND_MONSTER ? (this.slots[monster]?.rank ?? 0) : 0;
    const boss = rank === 2;
    if (rank > 0) this.view.fx.killBurst(x, ground, z, boss);
    if (killer !== this.ownId) return;
    if (rank > 0) this.view.shake(boss ? SHAKE_BOSS : SHAKE_ELITE);
    const ms = boss ? PAUSE_BOSS : rank > 0 ? PAUSE_ELITE : this.critOn === monster ? PAUSE_CRIT_KILL : 0;
    // A pause in a dash or a leap would stop the hero's own movement on screen.
    if (ms > 0 && (this.ownFlags & ZFLAG_DASHING) === 0) this.view.pause(ms);
  }

  /**
   * A Telegraph event: a circle of radius `size` at (x, z), a lane of length `size` from there that reaches `half`
   * decimetres to each side, or a sector of radius `size` that opens `half` degrees to each. The direction is not on the wire: it turns with the monster, which faces
   * its special while it winds up. `target` is the avatar aimed at, the direction when the monster is not in
   * view.
   */
  telegraph(
    monster: number,
    target: number,
    x: number,
    ground: number,
    z: number,
    size: number,
    seconds: number,
    shape: number,
    half: number,
  ): void {
    const from = this.slotKind[monster] === KIND_MONSTER ? (this.slots[monster] ?? null) : null;
    const rank = from?.rank ?? 0;
    let dirX = 0;
    let dirZ = 1;
    const at = from ? null : this.slots[target];
    if (at) {
      // Not Math.hypot, which allocates in V8.
      const len = Math.sqrt((at.x - x) ** 2 + (at.z - z) ** 2);
      if (len > 0.01) {
        dirX = (at.x - x) / len;
        dirZ = (at.z - z) / len;
      }
    }
    this.view.fx.warns.add(
      this.view.fx,
      monster,
      rank === 2,
      x,
      ground + 0.08,
      z,
      shape,
      size,
      shape === WARN_SECTOR ? (half * Math.PI) / 180 : shape === WARN_LANE ? half / 10 : 0,
      seconds,
      // The Ink-Horned Warden warns in its own sanguine.
      from?.archetype === 'colossus' ? from.colors[2] : rank === 1 ? FX_COLORS.MUSTARD : FX_COLORS.RED,
      dirX,
      dirZ,
      from,
    );
  }

  /** One jump of a chain, from (x, z) to (ax, az). */
  chain(actor: number, x: number, z: number, ax: number, az: number): void {
    skillFxChain(this.view.fx, this.view.world, actor, x, z, ax, az);
  }

  dispose(): void {
    this.view.fx.warns.clear();
    this.view.fx.warns.onResolve = null;
  }

  private readonly resolved = (warn: Telegraph): void => {
    const hero = this.hero;
    if (warn.boss && hero && !hero.dead && telegraphHolds(warn, hero.x, hero.z)) this.view.shake(SHAKE_CAUGHT);
  };
}
