# e2e flow `soak`: passed

A 30 min session (walk, panels, transfers, fights, reconnects, re-entry) checked for leaks.

Run 2026-11-29T13:03:52.558Z, 1824 s, by `pnpm e2e soak` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Tamer in the hearthmere market | ok | heap 8.1 MB, 309 nodes, 113 listeners, 85 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 407.8 MB, GPU process 137.5 MB |
| 2 | Round 1 | ok | 1.3 min, town, walk, panels, fight, reconnect, town: heap 10 MB, 326 nodes, 121 listeners, 95 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 391 MB, GPU process 129.2 MB |
| 3 | Round 2 | ok | 2.3 min, town, walk, panels, fight, reconnect, town: heap 10 MB, 322 nodes, 113 listeners, 85 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 399.6 MB, GPU process 132.2 MB |
| 4 | Round 3 | ok | 3.3 min, town, walk, panels, fight, reconnect, re-entry, town: heap 10.3 MB, 321 nodes, 123 listeners, 95 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 407.5 MB, GPU process 134.8 MB |
| 5 | Round 4 | ok | 4.2 min, town, walk, panels, fight, reconnect, town: heap 10.3 MB, 326 nodes, 111 listeners, 71 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 408.2 MB, GPU process 136.4 MB |
| 6 | Round 5 | ok | 5.2 min, town, walk, panels, fight, reconnect, town: heap 10.5 MB, 326 nodes, 107 listeners, 59 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 409.9 MB, GPU process 139.7 MB |
| 7 | Round 6 | ok | 6.2 min, town, walk, panels, fight, reconnect, re-entry, town: heap 10.7 MB, 321 nodes, 109 listeners, 65 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 411.1 MB, GPU process 140.8 MB |
| 8 | Round 7 | ok | 7.2 min, town, walk, panels, fight, reconnect, town: heap 10.7 MB, 326 nodes, 119 listeners, 97 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 411.9 MB, GPU process 141.4 MB |
| 9 | Round 8 | ok | 8.1 min, town, walk, panels, fight, reconnect, town: heap 10.8 MB, 321 nodes, 119 listeners, 89 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 414.6 MB, GPU process 142.4 MB |
| 10 | Round 9 | ok | 9.2 min, town, walk, panels, fight, reconnect, re-entry, town: heap 10.9 MB, 331 nodes, 111 listeners, 71 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 416 MB, GPU process 139.7 MB |
| 11 | Round 10 | ok | 10.2 min, town, walk, panels, fight, reconnect, town: heap 10.9 MB, 347 nodes, 114 listeners, 65 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 417 MB, GPU process 140.5 MB |
| 12 | Round 11 | ok | 11.1 min, town, walk, panels, fight, reconnect, town: heap 11 MB, 331 nodes, 111 listeners, 79 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 419.6 MB, GPU process 140.6 MB |
| 13 | Round 12 | ok | 12.2 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.2 MB, 347 nodes, 122 listeners, 101 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 419.6 MB, GPU process 144.9 MB |
| 14 | Round 13 | ok | 13.2 min, town, walk, panels, fight, reconnect, town: heap 11.1 MB, 331 nodes, 105 listeners, 53 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 419.9 MB, GPU process 142 MB |
| 15 | Round 14 | ok | 14.2 min, town, walk, panels, fight, reconnect, town: heap 11.2 MB, 326 nodes, 113 listeners, 77 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 420.8 MB, GPU process 145.3 MB |
| 16 | Round 15 | ok | 15.2 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.2 MB, 347 nodes, 115 listeners, 74 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 420.9 MB, GPU process 143.5 MB |
| 17 | Round 16 | ok | 16.2 min, town, walk, panels, fight, reconnect, town: heap 11.3 MB, 347 nodes, 113 listeners, 67 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 421.4 MB, GPU process 142 MB |
| 18 | Round 17 | ok | 17.2 min, town, walk, panels, fight, reconnect, town: heap 11.2 MB, 347 nodes, 126 listeners, 107 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 422.4 MB, GPU process 145.9 MB |
| 19 | Round 18 | ok | 18.3 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.2 MB, 347 nodes, 118 listeners, 77 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 425.7 MB, GPU process 147.3 MB |
| 20 | Round 19 | ok | 19.3 min, town, walk, panels, fight, reconnect, town: heap 11.2 MB, 343 nodes, 110 listeners, 59 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 426.1 MB, GPU process 148.3 MB |
| 21 | Round 20 | ok | 20.3 min, town, walk, panels, fight, reconnect, town: heap 11.3 MB, 326 nodes, 117 listeners, 538 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 428.2 MB, GPU process 149.5 MB |
| 22 | Round 21 | ok | 21.4 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.4 MB, 347 nodes, 118 listeners, 83 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 427.2 MB, GPU process 149.6 MB |
| 23 | Round 22 | ok | 22.4 min, town, walk, panels, fight, reconnect, town: heap 11.3 MB, 326 nodes, 115 listeners, 91 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 428.7 MB, GPU process 150.1 MB |
| 24 | Round 23 | ok | 23.4 min, town, walk, panels, fight, reconnect, town: heap 11.4 MB, 331 nodes, 109 listeners, 65 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 429.5 MB, GPU process 150.7 MB |
| 25 | Round 24 | ok | 24.5 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.5 MB, 347 nodes, 108 listeners, 53 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 431.6 MB, GPU process 149.5 MB |
| 26 | Round 25 | ok | 25.5 min, town, walk, panels, fight, reconnect, town: heap 11.5 MB, 326 nodes, 123 listeners, 101 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 431.7 MB, GPU process 148.7 MB |
| 27 | Round 26 | ok | 26.4 min, town, walk, panels, fight, reconnect, town: heap 11.6 MB, 345 nodes, 117 listeners, 83 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 431.8 MB, GPU process 150.4 MB |
| 28 | Round 27 | ok | 27.5 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.7 MB, 344 nodes, 111 listeners, 71 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 432 MB, GPU process 150.8 MB |
| 29 | Round 28 | ok | 28.4 min, town, walk, panels, fight, reconnect, town: heap 11.7 MB, 365 nodes, 116 listeners, 77 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 432.8 MB, GPU process 152.4 MB |
| 30 | Round 29 | ok | 29.3 min, town, walk, panels, fight, reconnect, town: heap 11.7 MB, 344 nodes, 107 listeners, 59 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 433.4 MB, GPU process 152.9 MB |
| 31 | Round 30 | ok | 30.4 min, town, walk, panels, fight, reconnect, re-entry, town: heap 11.6 MB, 344 nodes, 111 listeners, 71 audio nodes (1 contexts), 108 GL objects, worker 3.1 MB, renderer RSS 435.3 MB, GPU process 153.1 MB |

## Notes

- JS heap (MB): 8.1 at the start, 10 after warm-up, 11.6 at the end (max 11.7), 3 an hour after warm-up
DOM nodes: 309 at the start, 322 after warm-up, 344 at the end (max 365), 48.8 an hour after warm-up
JS event listeners: 113 at the start, 113 after warm-up, 111 at the end (max 126), -1.8 an hour after warm-up
audio nodes: 85 at the start, 85 after warm-up, 71 at the end (max 538), 40.4 an hour after warm-up
AudioContexts: 1 at the start, 1 after warm-up, 1 at the end (max 1), 0 an hour after warm-up
live WebGL objects: 108 at the start, 108 after warm-up, 108 at the end (max 108), 0 an hour after warm-up
worker memory (MB): 3.1 at the start, 3.1 after warm-up, 3.1 at the end (max 3.1), 0 an hour after warm-up
renderer process RSS (MB): 407.8 at the start, 399.6 after warm-up, 435.3 at the end (max 435.3), 63.3 an hour after warm-up
GPU process RSS (MB): 137.5 at the start, 132.2 after warm-up, 153.1 at the end (max 153.1), 37.6 an hour after warm-up
- Browser errors (first 2): Soak: console: Failed to load resource: the server responded with a status of 401 (Unauthorized) | Soak: console: Failed to load resource: the server responded with a status of 401 (Unauthorized)

Ports: web 53070, api 53067, game 53068.

