# e2e flow `zone-change`: passed

Zone changes, cold and later: how long each takes, and what holds the frames.

Run 2026-12-01T05:22:22.909Z, 292 s, by `pnpm e2e zone-change` ([docs/debug-kit.md](../../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A new hero enters ow:0:0 from the hero list, in a new browser profile | ok | on screen after 510 ms; ms from the start: ticket 69, warmed 69, engine 132, hero 134, ready 417, running 972; frames over 50 ms: 2 (283, 67); first draws: minimap; overlay: none; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 2 | Level 30, geared, god mode | ok |  |
| 3 | change 1: to ow:0:-1 (first time) | ok | on screen after 1732 ms; ms from the start: ticket 49, warmed 1681, engine 1701, hero 1716, ready 1732, running 2549; frames over 50 ms: 1 (750); first draws: entity:inkwell; overlay: 50 to 1732; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 4 | change 2: to ow:1:-1 (first time) | ok | on screen after 1713 ms; ms from the start: ticket 60, warmed 1496, engine 1513, hero 1530, ready 1712, running 2309; frames over 50 ms: 1 (683); first draws: entity:scrawlhorn; overlay: 61 to 1713; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 5 | change 3: to ow:0:0 (seen before) | ok | on screen after 67 ms; ms from the start: ticket 38, warmed 38, engine 55, hero 67, ready 249, running 467; frames over 50 ms: 1 (83); first draws: none; overlay: none; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 6 | change 4: to ow:0:-1 (seen before) | ok | on screen after 64 ms; ms from the start: ticket 41, warmed 42, engine 58, hero 64, ready 80, running 494; frames over 50 ms: 0 (); first draws: none; overlay: none; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 7 | change 5: to ow:2:-1 (first time) | ok | on screen after 81 ms; ms from the start: ticket 61, warmed 61, engine 78, hero 81, ready 263, running 854; frames over 50 ms: 0 (); first draws: none; overlay: none; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |
| 8 | change 6: to dungeon (first time) | ok | on screen after 1951 ms; ms from the start: ticket 40, warmed 1649, engine 1667, hero 1683, running 1736, ready 1950; frames over 50 ms: 1 (767); first draws: entity:pourer; overlay: 40 to 1951; then 30 s in the zone: 0 frames over 34 ms, 0 over 50 ms, worst 0 ms |

## Notes

- **after-no-preload.** ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); optimized servers. Times are ms from the change's start.

| Change to | First time | On screen | Ticket | Figures warmed | Engine up | Hero in a frame | Overlay (from, to) | Frames over 50 / 200 ms | Worst frame | Time in frames over 50 ms | Then in the zone: s, frames over 34 / 50 ms (worst) |
| --- | --- | --: | --: | --: | --: | --: | --- | --: | --: | --: | --- |
| ow:0:0 (hero list) | yes | 510 | 69 | 69 | 132 | 134 | – | 2 / 1 | 283 | 350 | 30, 0 / 0 (0) |
| ow:0:-1 | yes | 1732 | 49 | 1681 | 1701 | 1716 | 50, 1732 | 1 / 1 | 750 | 750 | 30, 0 / 0 (0) |
| ow:1:-1 | yes | 1713 | 60 | 1496 | 1513 | 1530 | 61, 1713 | 1 / 1 | 683 | 683 | 30, 0 / 0 (0) |
| ow:0:0 | no | 67 | 38 | 38 | 55 | 67 | – | 1 / 0 | 83 | 83 | 30, 0 / 0 (0) |
| ow:0:-1 | no | 64 | 41 | 42 | 58 | 64 | – | 0 / 0 | 0 | 0 | 30, 0 / 0 (0) |
| ow:2:-1 | yes | 81 | 61 | 61 | 78 | 81 | – | 0 / 0 | 0 | 0 | 30, 0 / 0 (0) |
| dungeon | yes | 1951 | 40 | 1649 | 1667 | 1683 | 40, 1951 | 1 / 1 | 767 | 767 | 30, 0 / 0 (0) |
- Browser errors (first 1): Zed: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep
