# Windows re-check of PR 124 at 19342c7 (ENT_ONE_LOOP), 2026-11-30

GEEKOM A8 MAX (Ryzen 9 8945HS, Radeon 780M, driver 32.0.21030.2001, Windows 11 Pro 26200), Chrome 158.0.8127.88 and
Edge 157.0.4341.46 on ANGLE D3D11. Numbers and method: [docs/performance.md](../../../../performance.md), "Windows
re-check after ENT_ONE_LOOP". `main` is `1de515d`.

- `ENT_ONE_LOOP` is 1 here (`ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11)`), and
  each of the 43 figure programs is built once (53 programs in all, no `ENT_ONE_LOOP 0` source).
- First visit, `pnpm e2e first-visit`, 3 runs: the world is drawn at 7.5 to 8.3 s, and at 4.3 s for a browser that ran
  second. Console errors: none.
- `main` in the same bench: the world link blocks the page 79.3 s (Chrome) and 73.4 s (Edge), then the context is lost.

## Shots

| File | What |
| --- | --- |
| `01-chrome-en-loading.jpg`, `02-msedge-vi-loading.jpg` | the loading screen, en and vi (run 3, driver caches cleared) |
| `03-msedge-vi-title-world.jpg` | the first world frame behind the realm card |
| `04-chrome-en-zone.jpg` | a new hero in the zone |
| `05-town.jpg`, `06-market-crowd.jpg` | `render-perf` (Auto): Hearthmere market, then 40 extra geared avatars and pets |
| `07-boss.jpg`, `08-boss-tamer.jpg` | `render-perf`: the inkwell boss with inkblot elites and wisps, a Glossator and a Tamer |
