# e2e flow `smooth-play`: passed

Smooth play on Windows (issue 168): cold and warm loads, the sign-in, the realm card, then minutes of play.

Run 2026-11-30T11:45:11.075Z, 1462 s, by `pnpm e2e smooth-play` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | chrome, cold: the loading screen to the sign-in card | ok | loading screen 0.05–45.02 s, sign-in card shown 0.83 s, usable 45.02 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([01](01-chrome-cold-loading.jpg) [02](02-chrome-cold-sign-in.jpg)) |
| 2 | chrome, cold: typing in the sign-in card, then the realm card at once | ok | 48 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2388 ms; the realm card's click to the next card 42 ms (click to paint 0 ms) |
| 3 | chrome, cold: the Tamer into the zone | ok | Tamchrpvuhg (level 30, geared) in ow:0:0 |
| 4 | chrome, cold: 5 min of play (town, field, fights, the companion) | ok | 10 rounds, 20 zone changes, 15 monster types, figures seen: player monster, the companion {"pet:summon":176,"pet:attack":181,"pet:hurt":133,"pet:fell":6}; 19567 frames, 1 over 50 ms, 1 over 100 ms, worst 133 ms; first draws in play: minimap, final:paper, composite ([04](04-chrome-cold-fight.jpg)) |
| 5 | chrome, warm: the loading screen to the sign-in card | ok | loading screen 0.04–2.93 s, sign-in card shown 0.47 s, usable 2.93 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 6 | chrome, warm: typing in the sign-in card, then the realm card at once | ok | 31 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2379 ms; the realm card's click to the next card 42 ms (click to paint 0 ms) |
| 7 | chrome, warm: the Tamer into the zone | ok | Tamchrpvuhg (level 30, geared) in ow:0:-1 |
| 8 | chrome, warm: 5 min of play (town, field, fights, the companion) | ok | 10 rounds, 20 zone changes, 15 monster types, figures seen: player monster, the companion {"pet:attack":215,"pet:summon":206,"pet:hurt":329,"pet:fell":25}; 19577 frames, 0 over 50 ms, 0 over 100 ms, worst 50 ms; first draws in play: minimap, final:paper, composite |
| 9 | msedge, cold: the loading screen to the sign-in card | ok | loading screen 0.12–42.42 s, sign-in card shown 0.67 s, usable 42.42 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([09](09-msedge-cold-loading.jpg) |
| 10 | msedge, cold: typing in the sign-in card, then the realm card at once | ok | 48 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2406 ms; the realm card's click to the next card 45 ms (click to paint 0 ms) |
| 11 | msedge, cold: the Tamer into the zone | ok | Tammsepvuhg (level 30, geared) in ow:0:0 |
| 12 | msedge, cold: 5 min of play (town, field, fights, the companion) | ok | 10 rounds, 20 zone changes, 15 monster types, figures seen: player monster, the companion {"pet:summon":204,"pet:attack":208,"pet:hurt":461,"pet:fell":39}; 19459 frames, 0 over 50 ms, 0 over 100 ms, worst 50 ms; first draws in play: minimap, final:paper, composite ([12](12-msedge-cold-fight.jpg)) |
| 13 | msedge, warm: the loading screen to the sign-in card | ok | loading screen 0.03–2.63 s, sign-in card shown 0.39 s, usable 2.63 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 14 | msedge, warm: typing in the sign-in card, then the realm card at once | ok | 31 of the keys over 16 ms (p50 24, p95 32, worst 40 ms, 0 over 200 ms); signed in in 2368 ms; the realm card's click to the next card 46 ms (click to paint 0 ms) |
| 15 | msedge, warm: the Tamer into the zone | ok | Tammsepvuhg (level 30, geared) in ow:0:-1 |
| 16 | msedge, warm: 5 min of play (town, field, fights, the companion) | ok | 10 rounds, 20 zone changes, 15 monster types, figures seen: player monster, the companion {"pet:summon":227,"pet:hurt":491,"pet:attack":231,"pet:fell":43}; 18864 frames, 1 over 50 ms, 0 over 100 ms, worst 67 ms; first draws in play: minimap, final:paper, composite |

## Notes

- | Browser | Visit | Loading screen gone (s) | Sign-in usable (s) | Keys p50 / p95 / worst ms | Realm card click to the next card ms (click to paint) | Play: frames over 50 / 100 ms |
| --- | --- | --- | --- | --- | --- | --- |
| chrome 158.0.8127.88 | cold | 45.02 | 45.02 | 24 / 32 / 32 (0 over 200) | 42 (0) | 1 / 1 of 19567, worst 133 |
| chrome 158.0.8127.88 | warm | 2.93 | 2.93 | 24 / 32 / 32 (0 over 200) | 42 (0) | 0 / 0 of 19577, worst 50 |
| msedge 157.0.4341.46 | cold | 42.42 | 42.42 | 24 / 32 / 32 (0 over 200) | 45 (0) | 0 / 0 of 19459, worst 50 |
| msedge 157.0.4341.46 | warm | 2.63 | 2.63 | 24 / 32 / 40 (0 over 200) | 46 (0) | 1 / 0 of 18864, worst 67 |

## Screenshots

![01-chrome-cold-loading.jpg](01-chrome-cold-loading.jpg)

![02-chrome-cold-sign-in.jpg](02-chrome-cold-sign-in.jpg)

![04-chrome-cold-fight.jpg](04-chrome-cold-fight.jpg)

![09-msedge-cold-loading.jpg](09-msedge-cold-loading.jpg)

![12-msedge-cold-fight.jpg](12-msedge-cold-fight.jpg)


Ports: web 61267, api 61264, game 61265.

