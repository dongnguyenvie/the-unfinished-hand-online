# e2e flow `site-shots`: passed

The site's pictures: scenes, a geared hero of every class, the HUD and the panels.

Run 2026-11-29T04:30:57.865Z, 63 s, by `pnpm e2e site-shots` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 60 Glossator at world tier 3 walks the world (HUD hidden) | ok | scenes skipped (SITE_SHOTS) |
| 2 | A crowd in the hearthmere market, and a fight in the larkmeadow basin | ok | skipped (SITE_SHOTS) |
| 3 | The HUD and the panels of the guide | ok | skipped (SITE_SHOTS) |
| 4 | warden: a geared level 60 hero close up (HUD hidden) | ok | class-warden.webp 56 KB |
| 5 | emberwright: a geared level 60 hero close up (HUD hidden) | ok | class-emberwright.webp 53 KB |
| 6 | strider: a geared level 60 hero close up (HUD hidden) | ok | class-strider.webp 51 KB |
| 7 | tamer: a geared level 60 hero close up (HUD hidden) | ok | class-tamer.webp 52 KB |
| 8 | glossator: a geared level 60 hero close up (HUD hidden) | ok | class-glossator.webp 55 KB |
| 9 | cyborg: a geared level 60 hero close up (HUD hidden) | ok | class-cyborg.webp 55 KB |

Ports: web 52171, api 52168, game 52169.

