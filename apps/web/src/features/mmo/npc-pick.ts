// Which person the interact prompt, the touch Talk button and E name (client.md §9.5): pure and free of allocation,
// for it runs every frame (`Quests.frame`). The tests are `test/npc-pick.test.ts`.

/** A person in view, as the zone session fills its pool. */
export interface Talkable {
  readonly slot: number;
  /** The NPC's content id (-1: a figure that is no NPC). */
  readonly def: number;
  readonly x: number;
  readonly z: number;
}

/** A person this near, in units, can be named by the prompt (the server takes a talk up to `TALK_RANGE`, 4). */
export const NPC_REACH = 3.75;
/** The person already named stays named a little farther out, so one on the edge of the reach does not flicker. */
export const NPC_KEEP_REACH = 3.9;
/** The person already named counts this much nearer than they stand, so two people about as near do not swap. */
export const NPC_KEEP_BONUS = 0.5;
/** Someone with no quest this near is "right beside" the hero. */
export const NPC_BESIDE = 1.5;
/** A person with a quest must stand this much farther than the one right beside before the near one gives way. */
export const NPC_CLEAR = 1.5;

/** The exception's two limits (`NPC_BESIDE`, `NPC_CLEAR`) give this much towards the person already named. */
const NPC_EXCEPTION_GIVE = 0.4;

/**
 * The index in `npcs[0..count)` the prompt names, or -1. A person with a quest for this player (`marks[def] > 0`: to
 * take, continue or hand over) comes before one with none, wherever each stands in reach. The exception is the shop and
 * the counter: someone with no quest standing right beside the hero (`NPC_BESIDE`) keeps the prompt when the quest
 * person is clearly farther (`NPC_CLEAR`), so a hero at a stall does not lose it to a quest giver across the square.
 * `keepSlot` is the wire slot named last frame: it holds a little longer in reach and counts a little nearer
 * (`NPC_KEEP_*`), so nothing flickers while the hero stands still or on a boundary. `skip(def)` leaves out a figure
 * that is no one to talk to (a companion).
 */
export function pickNpc(
  hx: number,
  hz: number,
  npcs: readonly Talkable[],
  count: number,
  marks: ArrayLike<number>,
  skip: (def: number) => boolean,
  keepSlot: number,
): number {
  let quest = -1;
  let questAt = Infinity;
  let questD = 0;
  let plain = -1;
  let plainAt = Infinity;
  let plainD = 0;
  for (let i = 0; i < count; i++) {
    const n = npcs[i] as Talkable;
    if (n.def < 0 || skip(n.def)) continue;
    const dx = n.x - hx;
    const dz = n.z - hz;
    const d = Math.sqrt(dx * dx + dz * dz);
    const kept = n.slot === keepSlot;
    if (d > (kept ? NPC_KEEP_REACH : NPC_REACH)) continue;
    const e = kept ? d - NPC_KEEP_BONUS : d;
    if ((marks[n.def] ?? 0) > 0) {
      if (e < questAt) {
        questAt = e;
        questD = d;
        quest = i;
      }
    } else if (e < plainAt) {
      plainAt = e;
      plainD = d;
      plain = i;
    }
  }
  if (quest < 0) return plain;
  if (plain < 0) return quest;
  // The exception, with the same give: whichever of the two was named holds across its own boundary.
  const keptPlain = (npcs[plain] as Talkable).slot === keepSlot ? 1 : 0;
  const keptQuest = (npcs[quest] as Talkable).slot === keepSlot ? 1 : 0;
  const give = NPC_EXCEPTION_GIVE * (keptPlain - keptQuest);
  return plainD <= NPC_BESIDE + give && questD - plainD >= NPC_CLEAR - give ? plain : quest;
}
