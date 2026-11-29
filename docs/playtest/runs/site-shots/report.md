# e2e flow `site-shots`: passed

The site's pictures: scenes, a geared hero of every class, the HUD and the panels.

Run 2026-11-29T16:13:49.507Z, 150 s, by `pnpm e2e site-shots` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 60 Glossator at world tier 3 walks the world (HUD hidden) | ok | scene-hearthmere.webp 96 KB, scene-hearthmere-sm.webp 51 KB; scene-atelier.webp 134 KB, scene-atelier-sm.webp 61 KB; scene-cellar.webp 129 KB, scene-cellar-sm.webp 56 KB; scene-larkmeadow.webp 174 KB, scene-larkmeadow-sm.webp 72 KB; scene-shallows.webp 141 KB, scene-shallows-sm.webp 63 KB; scene-winter.webp 122 KB, scene-winter-sm.webp 54 KB; scene-overdraw.webp 171 KB, scene-overdraw-sm.webp 74 KB; scene-ashfall.webp 132 KB, scene-ashfall-sm.webp 60 KB; scene-margin.webp 119 KB, scene-margin-sm.webp 53 KB; scene-amber.webp 143 KB, scene-amber-sm.webp 61 KB; scene-redfield.webp 157 KB, scene-redfield-sm.webp 69 KB; scene-studies.webp 174 KB, scene-studies-sm.webp 71 KB |
| 2 | A crowd in the hearthmere market, and a fight in the larkmeadow basin | ok | scene-market.webp 140 KB, scene-market-sm.webp 63 KB; scene-fight.webp 166 KB, scene-fight-sm.webp 69 KB |
| 3 | The HUD and the panels of the guide | ok | hud-fight.webp 120 KB; panel-journal.webp 111 KB; panel-skills.webp 53 KB; panel-bag.webp 91 KB; panel-character.webp 97 KB; panel-pk.webp 99 KB; panel-map.webp 71 KB; panel-tier.webp 91 KB; panel-market.webp 84 KB; panel-rift.webp 82 KB |
| 4 | warden: a geared level 60 hero close up (HUD hidden) | ok | class-warden.webp 65 KB |
| 5 | emberwright: a geared level 60 hero close up (HUD hidden) | ok | class-emberwright.webp 63 KB |
| 6 | strider: a geared level 60 hero close up (HUD hidden) | ok | class-strider.webp 65 KB |
| 7 | tamer: a geared level 60 hero close up (HUD hidden) | ok | class-tamer.webp 63 KB |
| 8 | glossator: a geared level 60 hero close up (HUD hidden) | ok | class-glossator.webp 63 KB |
| 9 | cyborg: a geared level 60 hero close up (HUD hidden) | ok | class-cyborg.webp 67 KB |

Ports: web 64140, api 64137, game 64138.

