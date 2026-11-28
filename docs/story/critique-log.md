# Critique log

The story was reviewed by two independent critics (opus subagents), each in at least two rounds:

- **Narrative critic:** timeline, who knows what when, character logic, clue chains, flags set and read, names.
- **Game critic:** MMO and grind design, pace and xp budget, PK and war rules, exploits, fit to the P1 content format
  (`apps/rust-api/crates/sim/content`).

Each finding below says what changed, or why it was declined. File references are to `docs/story/`.

## Round 1

### Narrative critic

| #   | Severity | Finding                                                                                                                          | Change                                                                                                                                                                                                      |
| --- | -------- | -------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| N1  | blocker  | Ysolde sleeps until Term 5, but Corvin is "her envoy" and her Scrapers hunt in Terms 2–4                                         | Corvin speaks for the court "for her, for when she wakes" (`cue.keyhole`, `d.m2.03`); the early Scrapers are Mother Rasp's own band and become Ysolde's when she wakes (main-act-2 `m3.07`, saga cast, dungeons) |
| N2  | major    | "She sees you at last" at the Margin, but she says "Not him" to the player's face in `cue.linnets_choice`                        | the player is hidden behind the gallery screen; she says "Not him" to the player's sketch, held up by Corvin                                                                                                |
| N3  | major    | Aldo is in Capwood's circles and in Silverbirch's last corner at once                                                            | the circles are his first winter, before he went north to hold the corner; Proof: "a hundred winters old, and one winter deep"                                                                              |
| N4  | major    | "Brushwild" (the reference's name) is still used in-world                                                                        | "the world" / "this world" (saga logline, Proof's cliffhanger)                                                                                                                                              |
| N5  | minor    | The First Study (a tea cup) contradicts "his first drawing was a girl"                                                           | "the first thing he drew after the scraping"                                                                                                                                                                |
| N6  | major    | Emberwright chapter 2 (the Kilns, 25) sits on a road of Term 6 (40–45); chapter 3 (the Cold Stove) is in the Term 5 dungeon       | swapped: the Cold Stove is chapter 2 at 35, after `m5.10`; the Kilns are chapter 3 at 45 in Kilnside (class-threads, saga)                                                                                  |
| N7  | minor    | Corvin says Aldo came to court "for the first time" the morning of the scraping, and calls him "the only thing the Hand finished" | "came back to court that morning, from the edge"; "the first thing"                                                                                                                                         |
| N8  | major    | The clue chain: the stash notes are in the disguised hand, which makes Pell the author; Grisaille's "warning her about you" reads backwards | the notes are in Pell's hand, with copies of each page in the disguised hand; Grisaille: "I was keeping you from her"                                                                                       |
| N9  | minor    | Pell's reveal has no callback to his first scene                                                                                 | `d.m7.16` part three ends "I told you it doesn't happen… He asked me to say that" (main-act-1 `d.m1.03`)                                                                                                    |
| N10 | major    | Choices and gates: Grandmother Blot's "let her finish" has no branch; Odette step 6 reads a flag nothing sets; Proof's arc quotes the md3 answer in the md3 row; Strider chapter 5 "with" vs "after" md3.04 | `d.m4.03.let` and `f.let_blot_finish`; the gate is `m6.09.atelier_at_night` done; `{proof_answer}` moved to the md4 row; "after md3.04"                                                                    |
| N11 | minor    | "Six walls" with four listed; Reeve Hollis vs Dame Hollis; Tib Ambergate vs Master Tib Farrow                                    | four walls; Reeve Wendle; Nell Ambergate                                                                                                                                                                    |
| N12 | minor    | Hask's first scene (the blot that speaks a name) has no payoff                                                                   | at the Margin, Grisaille waits with Hask's list of every name a blot has spoken                                                                                                                             |

### Game critic

| #   | Severity | Finding                                                                                                                           | Change                                                                                                                                                                                         |
| --- | -------- | --------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| G-1 | blocker  | The pace table and the daily repeatables did not add up: repeatable xp alone passed the late-band pace                            | the pace is 1.0–1.3 levels a day at 70–85 and 0.6–0.8 at 85–99 (99 in about 9–10 weeks); every repeatable has one row per band; the 45–70 budget sums to 0.8 L                                 |
| G-2 | blocker  | One `quest_xp_k` (0.6) cannot both let term bosses pay 1.0 L and keep dailies small                                               | proposed `quest_xp_k_by_kind` (main/raid/coop 1.0, repeatables 0.1); saga contract 12, README Q1, `docs/decisions.md`                                                                          |
| G-3 | major    | Events paid xp "outside the daily cap", so tickets bought xp                                                                      | all event xp comes from the band's row inside the daily sum; only the first two ticketed runs a day pay xp; Triptych writs past the first pay merit and rep only                                |
| G-4 | major    | Bought or dropped Red Pencil Notices were an xp tap                                                                               | they pay no quest xp, only their kills and drops                                                                                                                                               |
| G-5 | major    | Snippets did not match P1: tickets as `base`, the `choose` shape, `xp_scale.json`, a `chance` field                               | tickets are `{"material": …}`; `{"choose": {"quest", "choice"}}`; `progression.json`; chance is gap G9 / E9                                                                                    |
| G-6 | major    | The reset was 20:00 UTC; P1 resets at 00:00 UTC and Monday 00:00                                                                  | events.md follows P1                                                                                                                                                                           |
| G-7 | major    | Level-gap farming: a 99 in ring 1's Gilding, the Old Hog, the Muster                                                              | Gilding credit to every party with ≥ 10 % damage and no casket from a gilt more than 10 levels below the killer; world bosses enter at level −5..+10; the Muster pays fixed xp at 58, none above 68 |
| G-8 | major    | PK: territory without level windows, Hook capture tradeable between alts, war spilling onto non-participants                     | windows per territory; capture scores only if held ≥ 2 min by another Studio, at most once per 5 min, same victim within 2 min scores nothing; war channels, non-participants on a pve channel  |
| G-9 | major    | The Challenge could reach Peace players (owner answer 4)                                                                          | a Challenge needs PK ≥ 1 or a combat mode, within 15 levels (W8); saga deviation 3 closed                                                                                                      |
| G-10| major    | Ink Post Fence and sealed runs: robbing your own cart with an alt, switching to Training mid-run                                  | the Fence pays ≤ 40 % of delivery, no casket, nothing for the same account or a party in the last 30 min; sealed runs need a combat mode and a switch fails the run (W7)                        |
| G-11| minor    | The Triptych at 40 per Studio passes the channel's soft cap                                                                       | 25 per Studio, 75 an instance; sign-up stops at the smallest Studio + 10; the Grand Triptych replaces Sunday's 14:00 run                                                                       |
| G-12| minor    | `every 840, offset 120` for the Old Hog does not repeat cleanly over a day; the P1 `the_inkwell` sample uses `every 240`          | two `daily` rows (120, 960); the sample is noted as a format test                                                                                                                              |

Declined in round 1: none. The first draft proposed a single `quest_xp_k` of 1.0; after G-2 it became a per-kind
cap, because one value of 1.0 would let a repeatable pay far more than its band's budget.

## Round 2

Both critics re-read the files after the round-1 commit (`4d196c2`). Both gave the verdict "ship after fixes" and found no
blocker.

### Narrative critic

Nine of the twelve round-1 fixes landed cleanly; three were only half done.

| #    | Severity | Finding                                                                                                          | Change                                                                                                                                                                  |
| ---- | -------- | ---------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| N3'  | major    | Four places still had Aldo circling for a hundred winters (saga Act IV, dog-ears md3 row, md4 intro, his line)    | all four now match: one winter of circles in Capwood, then a hundred winters sitting still in Silverbirch, "saying his name every hour"                                  |
| N8'  | minor    | saga.md's Term 6 cliffhanger still put the drawer notes in the disguised hand                                    | Pell's hand, with a copy of each page in the disguised hand                                                                                                             |
| N12' | minor    | Hask's list: who reads it, and how Grisaille has it                                                             | Hask sent it up to the Margin with the Studios; Grisaille reads it aloud                                                                                                |
| R2-1 | major    | The player is "hidden", yet Linnet turns and talks with them in front of the throne                              | `d.m6.09` now runs first, in whispers behind the screen; Linnet then steps out alone and the cue plays on the stage's completion (main-act-3 `m6.09`)                   |
| R2-2 | minor    | Ysolde has already marked the player's sketch "Not him", so "Aldo" at the Margin needs a reason                 | `cue.aldo`: "A sketch is paper. I said not him to paper. You walk like him."                                                                                           |
| R2-3 | minor    | Flags read but never set: `f.linnet_words_*`, `f.told_gosling_beside`, `f.proof_not_yet`, `f.linnet_trust_3/4`, `f.linnet_kept_secret` | the three `d.m6.09` choices set `f.linnet_words_*`; readers use `f.told_gosling_linnet`; `md4.06` sets `f.proof_not_yet`. Declined for the Linnet trust flags: `npc-chains.md`'s Linnet table already sets `f.linnet_trust_3`, `_4` and `f.linnet_kept_secret` (its flag column) |
| R2-4 | minor    | Corvin mixes "is not" and "will not be" looking for you                                                         | "will not be" in both lines and in saga.md                                                                                                                              |
| R2-5 | nit      | `c.strider.5` is at 88 but requires `md3.04` (89)                                                               | level 89                                                                                                                                                                |

### Game critic

The critic re-checked the numbers and found that grind.md adds up: level 70 in 29–36 days and 99 in 59–74 days.
The PK rules, the README snippets and most of events.md were OK.

| #    | Severity | Finding                                                                                                                     | Change                                                                                                                                                                 |
| ---- | -------- | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| R2-6 | major    | The Gallery and Spill Square paid a flat xp_pct 0.10–0.20 at every grade, which is 0.40 L a day at 90–99 against a 0.25 budget | each grade has its own xp column, falling by band (I 0.15–0.25 … VI 0.03–0.05)                                                                                        |
| R2-7 | major    | Scraper Sweeps (every 150 min, no ticket) were an uncapped xp source                                                        | only the first Sweep of the day pays xp (`repeat: Daily`); later Sweeps pay glint and tokens                                                                           |
| R2-8 | major    | A per-kind cap of 0.1 for `weekly` and `event` would reject rows the docs ship (Mottram's Week 0.30, the Hanging 0.30, P1's `critique_week` 0.5) | the caps are 1.0 for main/raid/coop, 0.3 for weekly/event and 0.1 for daily/bounty; `critique_week` drops to 0.3 (README, saga 12, decisions). The critic suggested 0.2 for events; 0.3 was chosen instead, because the Hanging and the Grand Triptych are weekly-scheduled events whose top tier pays 0.30 at low bands |
| R2-9 | minor    | The Oral Exam still paid xp "outside the daily cap"                                                                         | xp_pct 0.005 per answer, max 0.10, from the band's sum                                                                                                                 |
| R2-10| minor    | Several new rules existed only in prose                                                                                     | gaps E10 (two ticketed runs a day), E11 (shared credit, gilt level gap) and W9 (the Fence's checks)                                                                     |
| R2-11| minor    | Crossing a band mid-day reopened the dailies (`.b45` and `.b70` are separate ids)                                          | G1: a quest's band rows share one daily counter                                                                                                                        |
| R2-12| minor    | The Muster's fixed xp at level 58 overpaid a level-40 player                                                                | tiers pay nothing below 45 and above 68                                                                                                                                |

Declined in round 2: the budget's top end at 45–70 (1.02 L, with every event attended) passes the 1.0 safety cap
by 2 %. It is left as it is: the cap is the safety net (G4), so on the rare full-attendance day it simply trims the
last 0.02 L.

## Where it ends

Both critics found no blockers in round 2, and every major finding was fixed in the same commit as this log. What is
left are the format gaps (Q, G, E, W, D, C, X, M lists), each with a workaround and the phase that removes it.
