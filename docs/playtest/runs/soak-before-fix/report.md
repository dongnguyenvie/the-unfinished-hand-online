# e2e flow `soak`: passed

A 30 min session (walk, panels, transfers, fights, reconnects, re-entry) checked for leaks.

Run 2026-11-29T12:28:45.143Z, 1804 s, by `pnpm e2e soak` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Tamer in the hearthmere market | ok | heap 8.2 MB, 342 nodes, 111 listeners, 79 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 330 MB, GPU process 105.1 MB |
| 2 | Round 1 | ok | 1.5 min, town, walk, panels, fight, reconnect, town: heap 9.9 MB, 462 nodes, 115 listeners, 91 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 389.4 MB, GPU process 120.4 MB |
| 3 | Round 2 | ok | 2.5 min, town, walk, panels, fight, reconnect, town: heap 10 MB, 572 nodes, 107 listeners, 59 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 407.7 MB, GPU process 127.3 MB |
| 4 | Round 3 | ok | 3.7 min, town, walk, panels, fight, reconnect, re-entry, town: heap 10.4 MB, 717 nodes, 121 listeners, 103 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 395.6 MB, GPU process 124.6 MB |
| 5 | Round 4 | ok | 4.6 min, town, walk, panels, fight, reconnect, town: heap 10.4 MB, 826 nodes, 105 listeners, 53 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 351.2 MB, GPU process 102.8 MB |
| 6 | Round 5 | ok | 5.6 min, town, walk, panels, fight, reconnect, town: heap 10.6 MB, 948 nodes, 112 listeners, 65 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 357.1 MB, GPU process 100.9 MB |
| 7 | Round 6 | ok | 6.7 min, town, walk, panels, fight, reconnect, re-entry, town: heap 10.9 MB, 1110 nodes, 124 listeners, 89 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 365.2 MB, GPU process 112.4 MB |
| 8 | Round 7 | ok | 7.7 min, town, walk, panels, fight, reconnect, town: heap 10.8 MB, 1212 nodes, 115 listeners, 77 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 333.8 MB, GPU process 89.9 MB |
| 9 | Round 8 | ok | 8.8 min, town, walk, panels, fight, reconnect, town: heap 10.8 MB, 1329 nodes, 115 listeners, 83 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 347.4 MB, GPU process 93.9 MB |
| 10 | Round 9 | ok | 9.9 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11 MB, 1491 nodes, 111 listeners, 71 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 343.5 MB, GPU process 98.6 MB |
| 11 | Round 10 | ok | 10.9 min, town, walk, panels, fight, reconnect, town: heap 11.1 MB, 1611 nodes, 107 listeners, 59 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 363.2 MB, GPU process 99 MB |
| 12 | Round 11 | ok | 11.8 min, town, walk, panels, fight, reconnect, town: heap 11.2 MB, 1730 nodes, 115 listeners, 77 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 369.6 MB, GPU process 113.2 MB |
| 13 | Round 12 | ok | 12.9 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.2 MB, 1900 nodes, 124 listeners, 104 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 370.7 MB, GPU process 116.9 MB |
| 14 | Round 13 | ok | 14 min, town, walk, panels, fight, reconnect, town: heap 11.3 MB, 2022 nodes, 115 listeners, 77 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 374.8 MB, GPU process 119.5 MB |
| 15 | Round 14 | ok | 15 min, town, walk, panels, fight, reconnect, town: heap 11.5 MB, 2150 nodes, 111 listeners, 71 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 376.9 MB, GPU process 121.4 MB |
| 16 | Round 15 | ok | 16.2 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.3 MB, 2334 nodes, 115 listeners, 83 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 381.2 MB, GPU process 122.5 MB |
| 17 | Round 16 | ok | 17.2 min, town, walk, panels, fight, reconnect, town: heap 11.4 MB, 2462 nodes, 117 listeners, 83 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 382.2 MB, GPU process 124.6 MB |
| 18 | Round 17 | ok | 18.2 min, town, walk, panels, fight, reconnect, town: heap 11.4 MB, 2590 nodes, 123 listeners, 113 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 383.9 MB, GPU process 118.3 MB |
| 19 | Round 18 | ok | 19.2 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.3 MB, 2775 nodes, 111 listeners, 71 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 386.5 MB, GPU process 123.9 MB |
| 20 | Round 19 | ok | 20.2 min, town, walk, panels, fight, reconnect, town: heap 11.4 MB, 2898 nodes, 105 listeners, 53 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 391.6 MB, GPU process 128.3 MB |
| 21 | Round 20 | ok | 21.2 min, town, walk, panels, fight, reconnect, town: heap 11.5 MB, 3031 nodes, 115 listeners, 77 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 381.6 MB, GPU process 108.1 MB |
| 22 | Round 21 | ok | 22.2 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.5 MB, 3218 nodes, 113 listeners, 77 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 387.7 MB, GPU process 118.7 MB |
| 23 | Round 22 | ok | 23.2 min, town, walk, panels, fight, reconnect, town: heap 11.6 MB, 3372 nodes, 110 listeners, 59 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 394.9 MB, GPU process 121.2 MB |
| 24 | Round 23 | ok | 24.2 min, town, walk, panels, fight, reconnect, town: heap 11.6 MB, 3479 nodes, 113 listeners, 71 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 397.7 MB, GPU process 120.8 MB |
| 25 | Round 24 | ok | 25.3 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.7 MB, 3663 nodes, 123 listeners, 109 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 404.7 MB, GPU process 122.6 MB |
| 26 | Round 25 | ok | 26.1 min, town, walk, panels, fight, reconnect, town: heap 11.6 MB, 3791 nodes, 107 listeners, 59 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 402.7 MB, GPU process 118 MB |
| 27 | Round 26 | ok | 27.1 min, town, walk, panels, fight, reconnect, town: heap 11.8 MB, 3924 nodes, 109 listeners, 65 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 405.9 MB, GPU process 116.2 MB |
| 28 | Round 27 | ok | 28.1 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.8 MB, 4116 nodes, 109 listeners, 65 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 406.4 MB, GPU process 124.4 MB |
| 29 | Round 28 | ok | 29 min, town, walk, panels, fight, reconnect, town: heap 11.9 MB, 4239 nodes, 123 listeners, 101 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 396.5 MB, GPU process 119.4 MB |
| 30 | Round 29 | ok | 30.1 min, town, walk, panels, fight, reconnect, town: heap 11.8 MB, 4372 nodes, 111 listeners, 72 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 402.5 MB, GPU process 121.8 MB |

## Notes

- JS heap (MB): 8.2 at the start, 10 after warm-up, 11.8 at the end (max 11.9), 3.2 an hour after warm-up
DOM nodes: 342 at the start, 572 after warm-up, 4372 at the end (max 4372), 8342.1 an hour after warm-up
JS event listeners: 111 at the start, 107 after warm-up, 111 at the end (max 124), -1.4 an hour after warm-up
audio nodes: 79 at the start, 59 after warm-up, 72 at the end (max 113), 2.8 an hour after warm-up
AudioContexts: 1 at the start, 1 after warm-up, 1 at the end (max 1), 0 an hour after warm-up
live WebGL objects: 108 at the start, 108 after warm-up, 108 at the end (max 108), 0 an hour after warm-up
worker memory (MB): 3.1 at the start, 3.1 after warm-up, 3.1 at the end (max 3.1), 0 an hour after warm-up
renderer process RSS (MB): 330 at the start, 407.7 after warm-up, 402.5 at the end (max 407.7), 98.2 an hour after warm-up
GPU process RSS (MB): 105.1 at the start, 127.3 after warm-up, 121.8 at the end (max 128.3), 35 an hour after warm-up
- Browser errors (first 2): Soak: console: Failed to load resource: the server responded with a status of 401 (Unauthorized) | Soak: console: Failed to load resource: the server responded with a status of 401 (Unauthorized)

Ports: web 63646, api 63643, game 63644.

