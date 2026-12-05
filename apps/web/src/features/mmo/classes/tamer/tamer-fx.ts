// The marks of the Tamer's branches that a cast recipe cannot draw (docs/content/skill-effects.md §4.12): here what all
// three share, who is Pointed, a Tandem blow landing and an enemy Tamer's blow; a file a branch for the rest
// (tamer-pack.ts, tamer-beast.ts, tamer-lash.ts). The zone hands everything to this one. The Pointed foe, a Tandem blow,
// a turned foe, a beast that falls in its owner's place and the pack's stance come in the sim's `PackSign` event.
// What a skill is, its key and params say. All records are made in the constructors: a frame or an event allocates
// nothing but a short text that rises.
import { content, story } from '@repo/contract';
import {
  LINE_FOE,
  STYLE_NONE,
  TAMER_FOE,
  TAMER_MAIN,
  type PencilEntity,
  type SkillCastFx,
} from '@repo/renderer-three/pencil';

import { t } from '../../../../shared/i18n';
import { GreatBeast } from './tamer-beast';
import {
  AVATARS,
  NO_WIRE,
  SIGN_POINT,
  SIGN_STANCE,
  SIGN_TANDEM,
  SKILL_STYLE,
  TamerKit,
  type TamerBranch,
  type TamerHost,
} from './tamer-kit';
import { LeadLash } from './tamer-lash';
import { Pack } from './tamer-pack';

/** The Pointed mark's half size, the hero's own and another's, and how far over the foe's head it hangs. */
const POINT_OWN = 0.46;
const POINT_OTHER = 0.3;
const POINT_UP = 0.95;
/** Seconds a mark just made pops. */
const POP_S = 0.3;
/** A Tandem blow's half size, the hero's own and another's, and its life. */
const TANDEM_OWN = 0.92;
const TANDEM_OTHER = 0.55;
const TANDEM_S = 0.5;
const TANDEM_SHAKE = 0.12;
/** Seconds between two of the hero's own "Tandem!" words, and between two of others' sounds. */
const WORD_EVERY = 1.4;
const HEARD_EVERY = 0.3;

const TANDEM_WORD = t('zone.float.tandem');
/**
 * The Tamer branches' skills that may reach players: a swing, a leap, the ram (`order` 3) and a line that drags
 * (`tether` 2).
 */
const REACHES_PLAYERS: readonly boolean[] = content.SKILL_KEYS.map((_, skill) => {
  if (SKILL_STYLE[skill] === STYLE_NONE) return false;
  const behavior = content.SKILL_INFO[skill]?.[2] ?? '';
  const params = story.SKILLS[skill]?.params;
  if (behavior === 'melee' || behavior === 'leap') return true;
  return (behavior === 'command' && params?.['order'] === 3) || (behavior === 'tether' && params?.['tether'] === 2);
});

export class TamerFx {
  readonly kit: TamerKit;
  private readonly branches: readonly TamerBranch[];
  private wordAt = 0;
  private heardAt = 0;

  constructor(host: TamerHost) {
    this.kit = new TamerKit(host);
    this.branches = [new Pack(this.kit), new GreatBeast(this.kit), new LeadLash(this.kit)];
  }

  /** The hero's class branch (`BRANCHES` row, -1 none). */
  setBranch(main: number): void {
    this.kit.setBranch(main);
  }

  /** A new place: nothing of the old one is left. */
  reset(): void {
    this.kit.reset();
    for (const b of this.branches) b.reset();
  }

  own(slot: number): void {
    this.kit.ownId = slot;
  }

  /** One owner frame: `w` its words, and the Rapport. */
  owner(w: Uint32Array, resource: number): void {
    this.kit.owner(w, resource);
  }

  /** Any avatar's cast of `skill` (fork 0, 1 `:a` or 2 `:b`). */
  cast(c: SkillCastFx, skill: number, fork: number): void {
    if (!story.SKILLS[skill]) return;
    this.kit.cast(c, skill);
    const key = content.SKILL_KEYS[skill] ?? '';
    // An enemy Tamer's blow that may reach players is ringed where it lands, whatever its branch's colours.
    if (!c.own && REACHES_PLAYERS[skill]) this.hostile(c, skill);
    for (const b of this.branches) b.cast?.(c, skill, key, fork);
  }

  /** The `PackSign` event: `value` its kind in bits 0 to 7, the rest the kind's own. */
  sign(actor: number, other: number, x: number, z: number, seconds: number, value: number): void {
    const kind = value & 0xff;
    const rest = value >>> 8;
    if (kind === SIGN_POINT) this.kit.point(actor, other, seconds);
    else if (kind === SIGN_TANDEM) this.tandem(actor, other, x, z);
    else if (kind === SIGN_STANCE && actor < AVATARS) this.kit.stance[actor] = rest & 3;
    for (const b of this.branches) b.sign?.(kind, actor, other, x, z, seconds, rest);
  }

  /** tethers.ts's word of a line of `holder` to `other` that was laid, snapped or ran out. */
  tether(change: number, holder: number, other: number, ally: boolean): void {
    for (const b of this.branches) b.tether?.(change, holder, other, ally);
  }

  /** A blow that is not quiet. */
  damage(flags: number, actor: number, other: number, element: number, amount: number): void {
    for (const b of this.branches) b.damage?.(flags, actor, other, element, amount);
  }

  petHurt(pet: number, attacker: number, amount: number): void {
    for (const b of this.branches) b.petHurt?.(pet, attacker, amount);
  }

  petFell(actor: number, pet: number, x: number, z: number): void {
    for (const b of this.branches) b.petFell?.(actor, pet, x, z);
  }

  /** A new frame, before the figures in view are told. */
  frame(): void {
    this.kit.frame();
    for (const b of this.branches) b.frame?.();
  }

  /** A companion in view: its owner's slot, its life 0 to 1 and whether it is a great beast. */
  companion(slot: number, e: PencilEntity, owner: number, life: number, great: boolean): void {
    this.kit.companion(slot, owner, great);
    for (const b of this.branches) b.companion?.(slot, e, owner, life, great);
  }

  /** Whether `skill` on the hero's bar, `cooling` or not, is worth casting right now: its slot glows. */
  ready(skill: number, cooling: boolean): boolean {
    if (skill < 0) return false;
    const key = content.SKILL_KEYS[skill] ?? '';
    let yes = false;
    for (const b of this.branches) if (b.ready?.(skill, key, cooling)) yes = true;
    return yes;
  }

  /** One frame, after the view has packed its particles: `hero` is the player's own figure. */
  draw(hero: PencilEntity, time: number): void {
    this.kit.now = time;
    this.drawPoints();
    for (const b of this.branches) b.draw?.(hero, time);
  }

  /** Who is Pointed: the hero's own mark full and over every other, one of another Tamer small and pale. */
  private drawPoints(): void {
    const kit = this.kit;
    const own = kit.pointed(kit.ownId);
    for (let a = 0; a < AVATARS; a++) {
      const foe = kit.pointed(a);
      if (foe < 0) continue;
      const mine = a === kit.ownId;
      // A foe the hero Pointed wears the hero's mark alone.
      if (!mine && foe === own) continue;
      const e = kit.figure(foe);
      if (!e) continue;
      const style = kit.styleOf(a);
      const pop = Math.max(0, 1 - (kit.now - (kit.pointFrom[a] as number)) / POP_S);
      const size = mine ? POINT_OWN : POINT_OTHER;
      kit.host.view.fx.put(
        'pointmark',
        e.x,
        e.y + e.lift + e.height * e.scale + POINT_UP + size * 0.5,
        e.z,
        size,
        0,
        1,
        TAMER_MAIN[style] ?? TAMER_FOE,
        mine ? 1 : 0.6,
        false,
        (a * 0.137) % 1,
        style + (mine ? 4 : 0) + 0.9 * pop,
      );
    }
  }

  private tandem(actor: number, foe: number, x: number, z: number): void {
    const kit = this.kit;
    const e = foe === NO_WIRE ? null : kit.host.slots[foe];
    const mine = actor === kit.ownId;
    const tall = e ? e.height * e.scale : 1.2;
    // High on the foe: a big body would bury strokes drawn about its middle.
    const foot = e ? e.y + e.lift : kit.host.view.world.surface(x, z);
    const y = foot + tall * 0.9;
    const color = TAMER_MAIN[kit.styleOf(actor)] ?? TAMER_FOE;
    const size = (mine ? TANDEM_OWN : TANDEM_OTHER) * Math.min(1.2, Math.max(0.9, tall / 1.3));
    kit.burst('tandemhit', e?.x ?? x, y, e?.z ?? z, size, TANDEM_S, color, false, mine ? 1 : 0.65);
    if (mine) {
      kit.host.view.fx.shake(TANDEM_SHAKE);
      if (kit.now >= this.wordAt) {
        this.wordAt = kit.now + WORD_EVERY;
        // Not far over a tall foe's head: higher, the word would be under a phone's target card.
        kit.host.float(e?.x ?? x, foot + Math.min(tall + 0.7, 2.6), e?.z ?? z, TANDEM_WORD, 'crit tandem');
      }
      kit.host.cue('tamer:tandem', x, z, true, 1);
    } else if (kit.now >= this.heardAt) {
      this.heardAt = kit.now + HEARD_EVERY;
      kit.host.cue('tamer:tandem', x, z, false, 0.4);
    }
  }

  private hostile(c: SkillCastFx, skill: number): void {
    const kit = this.kit;
    if (kit.whose(c.actor) !== LINE_FOE) return;
    // A cast about the caster has its aim on the caster.
    const r = Math.max(1.3, story.SKILLS[skill]?.params['radius'] ?? 0, c.radius);
    const y = kit.host.view.world.surface(c.ax, c.az) + 0.08;
    kit.burst('foering', c.ax, y, c.az, r, 0.65 + c.delay, TAMER_FOE, true, 1, (c.actor * 0.7) % 6.28);
  }
}
