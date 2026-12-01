# Wave 2026-12-01: final test pass, screenshots

The screenshots looked at in the final test pass of `wave/2026-12-01` (2026-12-01, Mac M4, headless Chrome on the
real GPU), as contact sheets. Each flow ran with `pnpm e2e <flow> --out <scratch folder>`, so the earlier per-flow
runs beside this folder are untouched.

## Class skills

Every skill of all six classes (103) was learned and cast once at level 99 beside sturdy monsters, by a script that
is not committed. A cast counted when the zone sent its SkillCast event (`__debug.audio().heard['skill:<key>']`).
Each skill has three frames (about 0.2, 0.5 and 1.1 s after the press), two skills a row.

| Class       | Sheets (skills in order: content order)                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Warden      | [1](skills-warden-1.jpg) [2](skills-warden-2.jpg)                                                                              |
| Emberwright | [1](skills-emberwright-1.jpg) [2](skills-emberwright-2.jpg)                                                                    |
| Strider     | [1](skills-strider-1.jpg) [2](skills-strider-2.jpg)                                                                            |
| Tamer       | [1](skills-tamer-1.jpg) [2](skills-tamer-2.jpg) (Mastiff, Finch, Beetle, Moth)                                                 |
| Glossator   | [1](skills-glossator-1.jpg) [2](skills-glossator-2.jpg) (Words, Read Aloud, drafts)                                            |
| Cyborg      | [1](skills-cyborg-1.jpg) [2](skills-cyborg-2.jpg)                                                                              |
| The rest    | [ultimates](skills-other-ultimates.jpg) the tree allows only in a second or third build: three frames each, three skills a row |

## Corvin, the ink flood, bosses

- Corvin: [sheet and roles](corvin-sheet-and-idle.jpg) (idle monsters are left alone, by design), [with a target](corvin-in-a-fight.jpg).
- Ink flood: [warning, plate, map, ink, chest sheet, opened](ink-flood.jpg), [chests in the world](ink-flood-chests.jpg).
- [The flat maroon quad](boss-ring-tick.jpg) beside a boss is one tick of the boss ground ring (`rank-rings.ts`, #246),
  large because the boss is.

## Phone HUD

[Companion strip, target frame, bare chat preview](mobile-companion-and-target.jpg), [fight, skill tree, desktop](mobile-fight-tree-desktop.jpg),
[upright](mobile-upright.jpg).

## Flows

[skill-trees](flow-skill-trees.jpg), [loadouts](flow-loadouts.jpg), [dungeon, rift, world-boss](flow-dungeon-rift-boss.jpg),
[pk-duel and allies](flow-pk-allies.jpg), [drop-labels and drop-beams](flow-drops.jpg), [hp-bars (a passing run)](flow-hp-bars.jpg),
[party-chat](flow-party-chat.jpg), [story-ch1](flow-story-ch1.jpg), [story-props](flow-story-props.jpg),
[cutscenes, transfer, first-visit](flow-cutscenes-transfer-first-visit.jpg), [auth](flow-auth.jpg),
[reconnect](flow-reconnect.jpg). `leak-dom` takes no pictures.
