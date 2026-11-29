# e2e flow `story-ch1`: passed

A new warden plays the tutorial and chapter 1 to its end through the quest UI.

Run 2026-11-29T05:34:28.435Z, 750 s, by `pnpm e2e story-ch1` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Sign in with the e-mail code (read from /debug/otp), create a warden, enter hearthmere | ok | zone ow:0:0, level 1, at (3.5, 6.5) ([01](01-aria-arrival.jpg)) |
| 2 | The story opens on the Wet Ink cutscene | ok | wet_ink_intro, skipped with Escape |
| 3 | Click-to-move: moveTo a point 10 units away and arrive (playtest bug 9) | ok | from (3.5, 6.5) to (12.1, 6.5) ([03](03-aria-moved.jpg)) |
| 4 | Walk to Bram, the first person the story names, and talk to him | ok | Bram at (-4, -6), role 2 ([04](04-aria-bram.jpg)) |
| 5 | Bram’s dialogue opens: pick the first choice, then close it | ok | ([05](05-aria-choice.jpg)) |
| 6 | Fight: spawn a sproutling, target it, cast until it dies, xp goes up | ok | killed a monster in 1.8 s; xp 0.28 to 0.31 ([06](06-aria-target.jpg) [07](07-aria-dead.jpg)) |
| 7 | A strong hero for the fights (kit: level 20, no deaths); the quests stay unplayed | ok | level 20, god mode |
| 8 | Quest 1/22 `m1_01_wet_ink` through the quest UI | ok | done in 3 s ([09](09-aria-m1-01-wet-ink.jpg)) |
| 9 | Quest 2/22 `m1_02_swept_step` through the quest UI | ok | done in 17 s ([13](13-aria-m1-02-swept-step.jpg)) |
| 10 | Quest 3/22 `m1_03_pells_page` through the quest UI | ok | done in 12 s ([14](14-aria-m1-03-pells-page.jpg)) |
| 11 | Quest 4/22 `m1_04_first_line_warden` through the quest UI | ok | done in 34 s ([15](15-aria-m1-04-first-line-warden.jpg)) |
| 12 | Quest 5/22 `m1_05_the_board` through the quest UI | ok | done in 129 s ([16](16-aria-m1-05-the-board.jpg)) |
| 13 | Quest 6/22 `m1_06_odettes_tonics` through the quest UI | ok | done in 31 s ([17](17-aria-m1-06-odettes-tonics.jpg)) |
| 14 | Quest 7/22 `m1_07_linnets_critique` through the quest UI | ok | done in 20 s ([18](18-aria-m1-07-linnets-critique.jpg)) |
| 15 | Quest 8/22 `m1_08_the_stone` through the quest UI | ok | done in 6 s ([20](20-aria-m1-08-the-stone.jpg)) |
| 16 | Quest 9/22 `m1_09_lines_in_the_plaza` through the quest UI | ok | done in 36 s ([21](21-aria-m1-09-lines-in-the-plaza.jpg)) |
| 17 | Quest 10/22 `m1_10_the_cellar` through the quest UI | ok | done in 20 s ([23](23-aria-m1-10-the-cellar.jpg)) |
| 18 | Quest 11/22 `m2_01_blots` through the quest UI | ok | done in 89 s ([24](24-aria-m2-01-blots.jpg)) |
| 19 | Quest 12/22 `m2_02_the_herald` through the quest UI | ok | done in 35 s ([26](26-aria-m2-02-the-herald.jpg)) |
| 20 | Quest 13/22 `m2_03_through_the_keyhole` through the quest UI | ok | done in 9 s ([28](28-aria-m2-03-through-the-keyhole.jpg)) |
| 21 | Quest 14/22 `m2_04_what_the_inkbound_are` through the quest UI | ok | done in 39 s ([29](29-aria-m2-04-what-the-inkbound-are.jpg)) |
| 22 | Quest 15/22 `m2_05_heat_writing` through the quest UI | ok | done in 50 s ([32](32-aria-m2-05-heat-writing.jpg)) |
| 23 | Quest 16/22 `m2_06_gall_night_watch` through the quest UI | ok | done in 37 s ([34](34-aria-m2-06-gall-night-watch.jpg)) |
| 24 | Quest 17/22 `m2_06_plumb_tracing` through the quest UI | ok | done in 18 s ([35](35-aria-m2-06-plumb-tracing.jpg)) |
| 25 | Quest 18/22 `m2_06_whiting_bench` through the quest UI | ok | done in 50 s ([36](36-aria-m2-06-whiting-bench.jpg)) |
| 26 | Quest 19/22 `m2_07_into_the_cellar` through the quest UI | ok | done in 19 s ([39](39-aria-m2-07-into-the-cellar.jpg)) |
| 27 | Quest 20/22 `m2_08_heart_of_the_cellar` through the quest UI | ok | done in 28 s ([41](41-aria-m2-08-heart-of-the-cellar.jpg)) |
| 28 | Quest 21/22 `m2_09_the_mending` through the quest UI | ok | done in 11 s ([43](43-aria-m2-09-the-mending.jpg)) |
| 29 | Quest 22/22 `m2_10_ask_your_master` through the quest UI | ok | done in 4 s ([45](45-aria-m2-10-ask-your-master.jpg)) |
| 30 | The chapter’s cutscenes played, and Linnet and Dunstan walked the cellar | ok | 10 cutscenes: wet_ink_intro, swept_step_reveal, memory_lowmere, hask_cuts_blot, keyhole, heat_writing_reveal, mural, heart_settles, mend_ink, act1_world_change; companions linnet_ally, dunstan |
| 31 | Journal, skill tree and character sheet: one button each, a point spent by clicks | ok | skill points 23 to 22; one stat point spent ([46](46-aria-journal.jpg) [47](47-aria-skills.jpg) [48](48-aria-character.jpg)) |
| 32 | The save lands: the database holds the whole chapter as done | ok | 22 chapter quests saved as done, after 10 s |
| 33 | Chapter 2 land: the debug zone op puts the hero in larkmeadow | ok | zone ow:0:-1 ([49](49-aria-larkmeadow.jpg)) |

## Screenshots

![01-aria-arrival.jpg](01-aria-arrival.jpg)

![03-aria-moved.jpg](03-aria-moved.jpg)

![04-aria-bram.jpg](04-aria-bram.jpg)

![05-aria-choice.jpg](05-aria-choice.jpg)

![06-aria-target.jpg](06-aria-target.jpg)

![07-aria-dead.jpg](07-aria-dead.jpg)

![09-aria-m1-01-wet-ink.jpg](09-aria-m1-01-wet-ink.jpg)

![13-aria-m1-02-swept-step.jpg](13-aria-m1-02-swept-step.jpg)

![14-aria-m1-03-pells-page.jpg](14-aria-m1-03-pells-page.jpg)

![15-aria-m1-04-first-line-warden.jpg](15-aria-m1-04-first-line-warden.jpg)

![16-aria-m1-05-the-board.jpg](16-aria-m1-05-the-board.jpg)

![17-aria-m1-06-odettes-tonics.jpg](17-aria-m1-06-odettes-tonics.jpg)

![18-aria-m1-07-linnets-critique.jpg](18-aria-m1-07-linnets-critique.jpg)

![20-aria-m1-08-the-stone.jpg](20-aria-m1-08-the-stone.jpg)

![21-aria-m1-09-lines-in-the-plaza.jpg](21-aria-m1-09-lines-in-the-plaza.jpg)

![23-aria-m1-10-the-cellar.jpg](23-aria-m1-10-the-cellar.jpg)

![24-aria-m2-01-blots.jpg](24-aria-m2-01-blots.jpg)

![26-aria-m2-02-the-herald.jpg](26-aria-m2-02-the-herald.jpg)

![28-aria-m2-03-through-the-keyhole.jpg](28-aria-m2-03-through-the-keyhole.jpg)

![29-aria-m2-04-what-the-inkbound-are.jpg](29-aria-m2-04-what-the-inkbound-are.jpg)

![32-aria-m2-05-heat-writing.jpg](32-aria-m2-05-heat-writing.jpg)

![34-aria-m2-06-gall-night-watch.jpg](34-aria-m2-06-gall-night-watch.jpg)

![35-aria-m2-06-plumb-tracing.jpg](35-aria-m2-06-plumb-tracing.jpg)

![36-aria-m2-06-whiting-bench.jpg](36-aria-m2-06-whiting-bench.jpg)

![39-aria-m2-07-into-the-cellar.jpg](39-aria-m2-07-into-the-cellar.jpg)

![41-aria-m2-08-heart-of-the-cellar.jpg](41-aria-m2-08-heart-of-the-cellar.jpg)

![43-aria-m2-09-the-mending.jpg](43-aria-m2-09-the-mending.jpg)

![45-aria-m2-10-ask-your-master.jpg](45-aria-m2-10-ask-your-master.jpg)

![46-aria-journal.jpg](46-aria-journal.jpg)

![47-aria-skills.jpg](47-aria-skills.jpg)

![48-aria-character.jpg](48-aria-character.jpg)

![49-aria-larkmeadow.jpg](49-aria-larkmeadow.jpg)


Ports: web 51534, api 51531, game 51532.

