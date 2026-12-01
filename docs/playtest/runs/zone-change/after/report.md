# e2e flow `zone-change`: passed

Zone changes, cold and later: how long each takes, and what holds the frames.

Run 2026-12-01T05:35:03.717Z, 290 s, by `pnpm e2e zone-change` ([docs/debug-kit.md](../../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A new hero enters ow:0:0 from the hero list, in a new browser profile | ok | on screen after 613 ms; ms from the start: ticket 162, warmed 162, engine 230, hero 232, ready 520, running 1069; frames over 50 ms: 2 (283, 67); first draws: minimap; overlay: none; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 2 | Level 30, geared, god mode | ok |  |
| 3 | change 1: to ow:0:-1 (first time) | ok | on screen after 947 ms; ms from the start: ticket 112, warmed 902, engine 922, hero 930, ready 947, running 1768; frames over 50 ms: 1 (717); first draws: entity:inkwell; overlay: 113 to 947; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 4 | change 2: to ow:1:-1 (first time) | ok | on screen after 1046 ms; ms from the start: ticket 47, warmed 829, engine 849, hero 863, ready 1046, running 1640; frames over 50 ms: 1 (683); first draws: entity:scrawlhorn; overlay: 48 to 1046; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 5 | change 3: to ow:0:0 (seen before) | ok | on screen after 71 ms; ms from the start: ticket 37, warmed 37, engine 56, hero 71, ready 255, running 496; frames over 50 ms: 0 (); first draws: none; overlay: none; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 6 | change 4: to ow:0:-1 (seen before) | ok | on screen after 67 ms; ms from the start: ticket 38, warmed 39, engine 57, hero 67, ready 83, running 461; frames over 50 ms: 0 (); first draws: none; overlay: none; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 7 | change 5: to ow:2:-1 (first time) | ok | on screen after 66 ms; ms from the start: ticket 43, warmed 43, engine 64, hero 66, ready 248, running 855; frames over 50 ms: 0 (); first draws: none; overlay: none; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 8 | change 6: to dungeon (first time) | ok | on screen after 1893 ms; ms from the start: ticket 37, warmed 1594, engine 1613, hero 1625, running 1680, ready 1892; frames over 50 ms: 1 (717); first draws: entity:pourer; overlay: 37 to 1893; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |

## Notes

- **after-final-cast.** ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); optimized servers. Times are ms from the change's start.

| Change to | First time | On screen | Ticket | Figures warmed | Engine up | Hero in a frame | Overlay (from, to) | Frames over 50 / 200 ms | Worst frame | Time in frames over 50 ms | Then in the zone: s, frames over 34 / 50 ms (worst) |
| --- | --- | --: | --: | --: | --: | --: | --- | --: | --: | --: | --- |
| ow:0:0 (hero list) | yes | 613 | 162 | 162 | 230 | 232 | – | 2 / 1 | 283 | 350 | 30, 0 / 0 (0) |
| ow:0:-1 | yes | 947 | 112 | 902 | 922 | 930 | 113, 947 | 1 / 1 | 717 | 717 | 30, 0 / 0 (0) |
| ow:1:-1 | yes | 1046 | 47 | 829 | 849 | 863 | 48, 1046 | 1 / 1 | 683 | 683 | 30, 0 / 0 (0) |
| ow:0:0 | no | 71 | 37 | 37 | 56 | 71 | – | 0 / 0 | 0 | 0 | 30, 0 / 0 (0) |
| ow:0:-1 | no | 67 | 38 | 39 | 57 | 67 | – | 0 / 0 | 0 | 0 | 30, 0 / 0 (0) |
| ow:2:-1 | yes | 66 | 43 | 43 | 64 | 66 | – | 0 / 0 | 0 | 0 | 30, 0 / 0 (0) |
| dungeon | yes | 1893 | 37 | 1594 | 1613 | 1625 | 37, 1893 | 1 / 1 | 717 | 717 | 30, 0 / 0 (0) |
- Browser errors (first 1): Zed: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

## What stayed on the screen through the longest freeze (CDP screencast)

![held-overworld.jpg](held-overworld.jpg)

![held-dungeon.jpg](held-dungeon.jpg)
