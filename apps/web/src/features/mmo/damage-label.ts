// What the floating number of a blow says, and how often the story companion's may rise (`zone-impact.ts`, no DOM).

/** Seconds between two numbers of the story companion: a sweep or a piercing shot shows its first blow alone. */
export const COMPANION_NUMBER_GAP = 0.5;

/**
 * The number of a Damage or PetHurt event: the life `value` taken or, for a blow a barrier took whole, `soaked` of
 * what it `absorbed`. Null draws nothing: a floater never says 0.
 */
export function damageText(value: number, absorbed: number, soaked: (n: number) => string): string | null {
  if (value > 0) return String(value);
  return absorbed > 0 ? soaked(Math.max(1, Math.round(absorbed))) : null;
}

/** Whether a number of the companion's is due at `now`, `last` being when its latest rose (both in seconds). */
export function companionNumberDue(now: number, last: number): boolean {
  // A clock that went back is a new scene.
  return now - last >= COMPANION_NUMBER_GAP || now < last;
}
