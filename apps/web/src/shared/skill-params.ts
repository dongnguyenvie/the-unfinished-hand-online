// A skill line's `{slots}` filled from its params, the way the skill tree shows them. Import-free, so the site's
// build-time pages (src/site) use the same rule.

/** Params shown as a percent besides every `*coef`. */
export const PCT_PARAMS = new Set([
  'healPerEat',
  'returnPerS',
  'returnMax',
  'stunChance',
  'potency',
  'pct',
  'wallTough',
  'barrierPct',
  'chill',
  'slow',
  'burn',
  'bleed',
  'poison',
  'zoneCoef',
  'echo',
  'crit',
  'vulnChance',
  'hasteSelf',
  'falloff',
  'reflect',
  'pctPerFoe',
  'spendBarrier',
  'undyingHeal',
  'allyHeal',
  'drum',
  'ward',
  'barrierPerFoe',
  'reflectChill',
  'mark',
  'coefWord',
  'coefBlot',
  'runOn',
  'markedInk',
  'petStrike',
  'coefCash',
  'coefFinal',
  'coefLink',
  'coefBreak',
  'breakRefund',
  'perHotCast',
  'hotCastMax',
  'barrierAtMore',
  'spendBarrierMax',
  'coefTriangle',
  'coefCross',
  'coefWave',
  'stillMore',
  'consumeChill',
  'consumeFreeze',
  'coefStep',
  'coefOpen',
  'openMore',
  'openCritDamage',
  'less',
  'soakMax',
  'tetherLess',
  'setOnBlow',
  'tetherHit',
  'tetherTangle',
  'tetherSplash',
  'tetherShare',
  'tetherSlow',
  'greatSize',
  'closeMore',
  'fanLess',
  'heldMore',
  'wordMend',
  'wordStrike',
]);

/** Shares so small that a whole percent would hide them (per point of a resource). */
const FINE_PCT_PARAMS = new Set(['perUnit', 'barrierPerUnit', 'barrierPerHeld']);

/** `line` with each `{param}` written as the skill tree writes it; a slot with no param stays. */
export function fillSkillParams(line: string, params: Readonly<Record<string, number>>): string {
  return line.replace(/\{(\w+)\}/g, (slot, k: string) => {
    const v = params[k];
    if (v === undefined) return slot;
    if (FINE_PCT_PARAMS.has(k)) return `${+(v * 100).toFixed(1)}%`;
    if (/coef$/i.test(k) || PCT_PARAMS.has(k)) return `${Math.round(v * 100)}%`;
    return String(+v.toFixed(1));
  });
}
