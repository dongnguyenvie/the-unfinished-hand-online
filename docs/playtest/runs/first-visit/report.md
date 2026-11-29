# e2e flow `first-visit`: passed

First visit (cold shader cache): the loading screen, the first world frame, entering the zone, a lost context.

Run 2026-11-29T19:20:38.029Z, 145 s, by `pnpm e2e first-visit` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | msedge: from the address bar to the first world frame | ok | loading screen at 1.5 s, world drawn at 8.2 s (WebGL context made at 0.7 s); ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 2 | msedge: the realm card and the hero into the zone | ok | in the zone 3.5 s after the click (20 s on the title first) |
| 3 | msedge: 20 s in the zone, walking | ok | frame gaps over 250 ms: none; main-thread stalls: none |
| 4 | msedge: the WebGL context lost | ok | the notice with Reload is up |
| 5 | chrome: from the address bar to the first world frame | ok | loading screen at 1.2 s, world drawn at 7.3 s (WebGL context made at 0.3 s); ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 6 | chrome: the realm card and the hero into the zone | ok | in the zone 1.8 s after the click (20 s on the title first) |
| 7 | chrome: 20 s in the zone, walking | ok | frame gaps over 250 ms: none; main-thread stalls: none |
| 8 | chrome: the WebGL context lost | ok | the notice with Reload is up |

## Notes

- | Browser | Renderer | Loading screen | WebGL context | World drawn | In the zone (after 20 s on the title) | Stalls before the world (ms) | Frame gaps in the zone (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| msedge 157.0.4341.46 (en) | ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) | 1.5 s | 0.7 s | 8.2 s | 31.6 s | 224 | none |
| chrome 158.0.8127.88 (vi) | ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) | 1.2 s | 0.3 s | 7.3 s | 29.1 s | 313 | none |

Ports: web 60369, api 60366, game 60367.

