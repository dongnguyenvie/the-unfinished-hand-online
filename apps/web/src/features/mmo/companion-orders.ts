// What the client reads of the companion orders (docs/specs/mmo.md §15.17): which skills are Fan Out, the ram and the
// Sketch button, what a closed-in pack drains, how much larger a great beast is drawn, and the badge each of those
// skills wears on the bar. All from the content tables; the server decides. The badges and names are built once, so
// reading them allocates nothing.
import { content, story } from '@repo/contract';

import { t } from '../../shared/i18n';
import { SLOT_TAG_NONE, type SlotTag } from '../world/hud-store';
import { learnedParams } from './skill-change';
import { skillIcon, SKETCH_ICON } from './skill-icons';
import type { TreeNode } from './skill-rules';

/** `pets::PET_SLOTS`. */
const ENTRIES = 3;
/** `PetOrder` values of a `command` skill's `order` param. */
const ORDER_RAM = 3;
const ORDER_FAN = 4;

const param = (skill: number, key: string): number => story.SKILLS[skill]?.params[key] ?? 0;
const isCommand = (skill: number): boolean => content.SKILL_INFO[skill]?.[2] === 'command';

export const isFanSkill = (skill: number): boolean => isCommand(skill) && param(skill, 'order') === ORDER_FAN;
export const isRamSkill = (skill: number): boolean => isCommand(skill) && param(skill, 'order') === ORDER_RAM;
export const isSketchSkill = (skill: number): boolean => param(skill, 'sketchButton') > 0;

/** The one name of the Sketch button, whichever of its skills sits on the bar. */
const SKETCH_NAME = t('skills.sketch');
export const barName = (skill: number, name: string): string => (isSketchSkill(skill) ? SKETCH_NAME : name);
export const barIcon = (skill: number): string => (isSketchSkill(skill) ? SKETCH_ICON : skillIcon(skill));

/** Per `PET_KEYS` row: how many times as large a great beast of it is drawn (`greatSize` of its summon skill). */
export const GREAT_SCALE: readonly number[] = content.PET_KEYS.map((_, pet) => {
  const summon = story.SKILLS.find((s) => s.pet === pet && (s.params['greatSize'] ?? 0) > 0);
  return 1 + (summon?.params['greatSize'] ?? 0);
});

/** A ram's lane: its length, half its width and the speed it is run at (`pets::orders`' defaults). */
export function ramLane(skill: number): { length: number; half: number; speed: number } {
  return {
    length: param(skill, 'length') || 10,
    half: param(skill, 'width') || 1,
    speed: param(skill, 'speed') || 20,
  };
}

/** What a closed-in pack drains a second, from the Fan Out skill on the bar with its learned nodes; 0 without one. */
export function fanDrain(tree: readonly TreeNode[], ranks: readonly number[], bar: ArrayLike<number>): number {
  for (let i = 0; i < bar.length; i++) {
    const skill = bar[i] ?? -1;
    if (skill >= 0 && isFanSkill(skill)) return learnedParams(tree, ranks, skill)['drain'] ?? 0;
  }
  return 0;
}

const FAN_TAGS: readonly SlotTag[] = [
  SLOT_TAG_NONE,
  { text: t('pets.stance.outShort'), tone: 'out' },
  { text: t('pets.stance.inShort'), tone: 'in' },
];
/** The Fan Out button's badge for `PET_STANCE`. */
export const fanTag = (stance: number): SlotTag => FAN_TAGS[stance] ?? SLOT_TAG_NONE;

/** `DRAWN[out][wanted]`. */
const DRAWN: readonly (readonly SlotTag[])[] = Array.from({ length: ENTRIES + 1 }, (_, out) =>
  Array.from({ length: ENTRIES + 1 }, (_, wanted): SlotTag => ({ text: `${out}/${wanted}`, tone: 'count' })),
);

/**
 * The Sketch button's badge: how many of the companions it draws are out. `roster` holds `PET_KEYS` rows (-1 none;
 * all empty: the kind of `skill`), `standing` the row of each roster entry's live companion (-1 none), `slots` the
 * entries the build opens. A great beast is one.
 */
export function sketchTag(
  skill: number,
  roster: readonly number[],
  standing: ArrayLike<number>,
  slots: number,
  great: boolean,
): SlotTag {
  let picks = 0;
  for (let i = 0; i < ENTRIES; i++) if ((roster[i] ?? -1) >= 0) picks++;
  const wanted = great ? 1 : Math.min(picks || 1, slots || ENTRIES);
  let used = 0;
  let out = 0;
  for (let i = 0; i < ENTRIES && out < wanted; i++) {
    // With no pick, the one draw is the skill's own companion.
    const pet = picks > 0 ? (roster[i] ?? -1) : i === 0 ? (story.SKILLS[skill]?.pet ?? -1) : -1;
    if (pet < 0 && !great) continue;
    for (let j = 0; j < ENTRIES; j++) {
      if ((used & (1 << j)) !== 0 || (standing[j] ?? -1) < 0 || (!great && standing[j] !== pet)) continue;
      used |= 1 << j;
      out++;
      break;
    }
  }
  return (DRAWN[Math.min(out, wanted)] as readonly SlotTag[])[wanted] as SlotTag;
}
