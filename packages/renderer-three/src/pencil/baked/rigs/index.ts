// Every rig the creature bake knows (issue 338, phase P3), in file order.
import type { Rig } from '../rig';
import { CRITTER_RIGS } from './critters';
import { MISSILE_RIGS } from './missiles';
import { PET_RIGS } from './pets';
import { VARIETY_RIGS } from './variety';

export const RIGS: readonly Rig[] = [...CRITTER_RIGS, ...MISSILE_RIGS, ...PET_RIGS, ...VARIETY_RIGS];
