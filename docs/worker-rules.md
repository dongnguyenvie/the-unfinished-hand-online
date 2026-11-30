# Worker rules (every task)

[CLAUDE.md](../CLAUDE.md) is the entry point: project map, definition of done (`pnpm check` green + it builds, no
slow tests), conventions, **never trigger GitHub Actions**, docs to update. Follow it. This file adds what a
dispatched worker needs.

- Spec: `docs/web-game-boilerplate.md` (v4). Follow its structure, crate naming (`rb_<group>_<name>`), dependency rules (§3.2) and principles (§1). Where you must deviate, add an entry to `docs/decisions.md`.
- Design specs for implementation live in `docs/specs/`. Implementation tasks follow them; if a spec is wrong, fix it in the same PR and say so in the report.
- **Performance is the design goal**: budgets in §14 (client) and §16.6 (server). Zero allocation in hot loops (Rust and TS), no per-frame GC. Measuring happens in the final test tickets, not in implementation tasks.
- 3D only: `renderer-three` reads the render contract. The 2D `renderer-pixi` was removed with `pnpm gen renderer --keep 3d` (MMO phase P0).
- The game: the MMO-lite Brushwild (`docs/specs/mmo.md`), zone rooms with state sync at 20 Hz and client prediction of the own hero. The v4 demo arena shooter was removed (`docs/decisions.md`). ECS: hand-written SoA.
- Node: `nvm use` (.nvmrc) and the pnpm version the repo pins. Containers: Podman locally (named volumes only).
- **Perf compare:** a PR that touches the renderer (`packages/renderer-three`), the frame loop, the HUD or the netcode
  includes a `pnpm perf:compare` table made on the machine it was made on: `pnpm perf:bench --out <dir>` on
  `origin/main` and on the branch (same machine, same power state, nothing else heavy running), then
  `pnpm perf:compare <main>/bench.json <branch>/bench.json`. A regression it flags is fixed or explained in the PR.
  Never wired to GitHub Actions ([performance.md](performance.md#perf-bench-2026-11-30)).
- Deliverable: commits on your branch (based on latest origin/main), pushed, and a PR to `main` (`gh pr create`, body lists evidence). Do not merge; the coordinator merges.
- Report with worker_done: what was built, commands run and their results, known gaps. Keep it short.
