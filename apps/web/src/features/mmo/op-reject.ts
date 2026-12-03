// Why a zone action was refused (`rb_sim_world::zone::systems::vendors::OpResult`): the `OpResult` event carries the
// code in its flags, 0 meaning done. Order must match the Rust enum.
import { t, type MessageKey } from '../../shared/i18n';

/** `ZoneEventKind::OpResult`. */
export const ZEV_OP_RESULT = 19;

const REJECT: readonly MessageKey[] = [
  'zone.op.nothingThere',
  'zone.op.notNearVendor',
  'zone.op.unknownVendor',
  'zone.op.wrongVendor',
  'zone.op.noGold',
  'zone.op.bagFull',
  'zone.op.nothingWorn',
  'zone.op.cannotEquip',
  'zone.op.wrongSlot',
  'zone.op.nothingToRepair',
  'zone.op.nothingToRefill',
  'zone.op.atMaxTier',
  'zone.op.missingMaterials',
  'zone.op.noStock',
  'zone.op.boonActive',
  'zone.op.bound',
  'zone.op.noRoom',
  'zone.op.noPoints',
  'zone.op.maxRank',
  'zone.op.locked',
  'zone.op.nothingToRefund',
  'zone.op.notSafe',
  'zone.op.disabled',
  'zone.op.tooHigh',
  'zone.op.dailyCap',
  'zone.op.inCombat',
  'zone.op.wrongRarity',
  'zone.op.noSockets',
  'zone.op.maxSockets',
  'zone.op.outlaw',
  'zone.op.badPrice',
  'zone.op.tooManyListings',
  'zone.op.busy',
  'zone.op.noMail',
  'zone.op.secondFull',
  'zone.op.tooLow',
];

// Index 0 of the enum is Ok, so `REJECT[code - 1]`; the first entry is code 1.
export function opRejectLine(code: number): string | null {
  const key = code > 0 ? REJECT[code - 1] : undefined;
  return key ? t(key) : null;
}
