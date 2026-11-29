# e2e flow `leak-dom`: passed

Which action leaves DOM nodes behind: the soak actions three times each.

Run 2026-11-29T13:01:51.247Z, 113 s, by `pnpm e2e leak-dom` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | idle ×3 | ok | CDP nodes 309 → 309, elements 227 → 227, listeners 113 → 107, heap 8.1 → 8.4 MB; no class changed |
| 2 | panels ×3 | ok | CDP nodes 309 → 308, elements 227 → 227, listeners 107 → 101, heap 8.4 → 9.1 MB; no class changed |
| 3 | transfer ×3 | ok | CDP nodes 308 → 310, elements 227 → 227, listeners 101 → 111, heap 9.1 → 9.5 MB; no class changed |
| 4 | fight ×3 | ok | CDP nodes 310 → 327, elements 227 → 233, listeners 111 → 112, heap 9.5 → 9.9 MB; div. -8, div.fl +8, span. +1, section.plate +1, i. +1, span.dim +1, span.bar +1, button.key +1 |
| 5 | reconnect ×3 | ok | CDP nodes 327 → 325, elements 233 → 233, listeners 112 → 112, heap 9.9 → 9.9 MB; no class changed |

Ports: web 52646, api 52643, game 52644.

