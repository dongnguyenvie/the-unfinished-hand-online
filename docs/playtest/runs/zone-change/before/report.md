# e2e flow `zone-change`: passed

Zone changes, cold and later: how long each takes, and what holds the frames.

Run 2026-12-01T04:58:17.210Z, 113 s, by `pnpm e2e zone-change` ([docs/debug-kit.md](../../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A new hero enters ow:0:0 from the hero list, in a new browser profile | ok | ms from the start: ticket 69, warmed 70, engine 141, hero 143, running 984; frames over 50 ms: 2 (283, 67); first draws: minimap; overlay: none; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 2 | Level 30, geared, god mode | ok |  |
| 3 | change 1: to ow:0:-1 (first time) | ok | ms from the start: ticket 60, warmed 866, engine 885, hero 902, running 1755; frames over 50 ms: 1 (767); first draws: entity:inkwell; overlay: none |
| 4 | change 2: to ow:1:-1 (first time) | ok | ms from the start: ticket 69, warmed 829, engine 850, hero 862, running 1664; frames over 50 ms: 1 (700); first draws: entity:scrawlhorn; overlay: none |
| 5 | change 3: to ow:0:0 (seen before) | ok | ms from the start: ticket 23, warmed 24, engine 41, hero 49, running 456; frames over 50 ms: 1 (217); first draws: none; overlay: none |
| 6 | change 4: to ow:0:-1 (seen before) | ok | ms from the start: ticket 26, warmed 26, engine 42, hero 53, running 451; frames over 50 ms: 0 (); first draws: none; overlay: none |
| 7 | change 5: to ow:2:-1 (first time) | ok | ms from the start: ticket 50, warmed 50, engine 66, hero 81, running 896; frames over 50 ms: 0 (); first draws: none; overlay: none |
| 8 | change 6: to dungeon (first time) | ok | ms from the start: ticket 338, warmed 13184, engine 13202, running 13269, hero 15221; frames over 50 ms: 4 (233, 1467, 200, 2017); first draws: entity:mantlet, entity:amber_matron, entity:wickmoth, entity:needlewife, entity:rubworm, entity:midge, entity:old_hog, entity:hush_poser, entity:lantern_mother, entity:gall, entity:thread_widow, entity:last_frame, entity:cellar_heart, entity:varnam_shroud, entity:undermarker, entity:pourer, entity:gilt_kite, entity:hatchbeetle, entity:smudgemoth, entity:ink_stag, entity:quillwing, entity:blot_grandmother, entity:colossus, entity:rasp_mother, entity:pumice_gutter, entity:study_flood, entity:study_fire, entity:study_grief, entity:study_road, entity:study_pumice, entity:blotmastiff, entity:quillfinch; overlay: none |

## Notes

- **before-1.** ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); optimized servers. Times are ms from the change's start.

| Change to | First time | Ticket | Figures warmed | Engine up | Zone running | Hero in a frame | Frames over 50 / 200 ms | Worst frame | Time in frames over 50 ms |
| --- | --- | --: | --: | --: | --: | --: | --: | --: | --: |
| ow:0:0 (hero list) | yes | 69 | 70 | 141 | 984 | 143 | 2 / 1 | 283 | 350 |
| ow:0:-1 | yes | 60 | 866 | 885 | 1755 | 902 | 1 / 1 | 767 | 767 |
| ow:1:-1 | yes | 69 | 829 | 850 | 1664 | 862 | 1 / 1 | 700 | 700 |
| ow:0:0 | no | 23 | 24 | 41 | 456 | 49 | 1 / 1 | 217 | 217 |
| ow:0:-1 | no | 26 | 26 | 42 | 451 | 53 | 0 / 0 | 0 | 0 |
| ow:2:-1 | yes | 50 | 50 | 66 | 896 | 81 | 0 / 0 | 0 | 0 |
| dungeon | yes | 338 | 13184 | 13202 | 13269 | 15221 | 4 / 3 | 2017 | 3917 |
