# e2e flow `smooth-play`: passed

Smooth play on Windows (issue 168): cold and warm loads, the sign-in, the realm card, then minutes of play.

Run 2026-11-30T13:15:43.566Z, 1386 s, by `pnpm e2e smooth-play` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | chrome, cold: the loading screen to the sign-in card | ok | loading screen 0.05–18.70 s, sign-in card shown 0.81 s, usable 18.70 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([01](01-chrome-cold-loading.jpg) [02](02-chrome-cold-sign-in.jpg)) |
| 2 | chrome, cold: typing in the sign-in card, then the realm card at once | ok | 48 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2418 ms; the realm card's click to the next card 50 ms (click to paint 0 ms) |
| 3 | chrome, cold: the Tamer into the zone | ok | Tamchrlrwac (level 30, geared) in ow:0:0, 3.3 s from the click |
| 4 | chrome, cold: 5 min of play (town, field, fights, the companion) | ok | 6 rounds, 14 zone changes (first into each: ow:0:-1 3.3 s, ow:1:-1 3.0 s, ow:0:0 0.7 s; later ones median 639 ms), 8 monster types, figures seen: player monster, the companion {"pet:summon":134,"pet:attack":154,"pet:hurt":125,"pet:fell":6}; 13569 frames, 1 over 50 ms, 1 over 100 ms, worst 117 ms; first draws in play: minimap, final:paper, composite; 1 actions failed (round 6 to ow:0:0: page.evaluate: Error: waitFor timed out after 120000 ms: s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0) ([04](04-chrome-cold-fight.jpg)) |
| 5 | chrome, warm: the loading screen to the sign-in card | ok | loading screen 0.04–2.80 s, sign-in card shown 0.46 s, usable 2.80 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 6 | chrome, warm: typing in the sign-in card, then the realm card at once | ok | 31 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2376 ms; the realm card's click to the next card 45 ms (click to paint 0 ms) |
| 7 | chrome, warm: the Tamer into the zone | ok | Tamchrlrwac (level 30, geared) in ow:1:-1, 0.6 s from the click |
| 8 | chrome, warm: 5 min of play (town, field, fights, the companion) | ok | 4 rounds, 9 zone changes (first into each: ow:0:0 0.8 s, ow:0:-1 0.6 s, ow:1:-1 0.6 s; later ones median 636 ms), 8 monster types, figures seen: player monster, the companion {"pet:attack":125,"pet:summon":102,"pet:hurt":140,"pet:fell":3}; 9928 frames, 0 over 50 ms, 0 over 100 ms, worst 33 ms; first draws in play: minimap, final:paper, composite; 1 actions failed (round 1 to ow:1:-1: page.evaluate: Error: waitFor timed out after 120000 ms: s.zone.key === 'ow:1:-1' && s.probe && s.probe.tick > 0) |
| 9 | msedge, cold: the loading screen to the sign-in card | ok | loading screen 0.13–19.90 s, sign-in card shown 0.68 s, usable 19.90 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([09](09-msedge-cold-loading.jpg) |
| 10 | msedge, cold: typing in the sign-in card, then the realm card at once | ok | 48 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2393 ms; the realm card's click to the next card 51 ms (click to paint 0 ms) |
| 11 | msedge, cold: the Tamer into the zone | ok | Tammselrwac (level 30, geared) in ow:0:0, 2.8 s from the click |
| 12 | msedge, cold: 5 min of play (town, field, fights, the companion) | ok | 6 rounds, 17 zone changes (first into each: ow:0:-1 1.3 s, ow:1:-1 1.3 s, ow:0:0 0.6 s; later ones median 642 ms), 8 monster types, figures seen: player monster, the companion {"pet:summon":166,"pet:attack":189,"pet:hurt":417,"pet:fell":10}; 16311 frames, 0 over 50 ms, 0 over 100 ms, worst 33 ms; first draws in play: minimap, final:paper, composite |
| 13 | msedge, warm: the loading screen to the sign-in card | ok | loading screen 0.02–3.50 s, sign-in card shown 0.46 s, usable 3.51 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 14 | msedge, warm: typing in the sign-in card, then the realm card at once | ok | 31 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2376 ms; the realm card's click to the next card 38 ms (click to paint 0 ms) |
| 15 | msedge, warm: the Tamer into the zone | ok | Tammselrwac (level 30, geared) in ow:1:-1, 0.6 s from the click |
| 16 | msedge, warm: 5 min of play (town, field, fights, the companion) | ok | 6 rounds, 18 zone changes (first into each: ow:0:0 0.7 s, ow:0:-1 0.5 s, ow:1:-1 0.7 s; later ones median 635 ms), 8 monster types, figures seen: player monster, the companion {"pet:summon":163,"pet:attack":178,"pet:hurt":429,"pet:fell":15}; 16263 frames, 0 over 50 ms, 0 over 100 ms, worst 17 ms; first draws in play: minimap, final:paper, composite |

## Notes

- | Browser | Visit | Loading screen gone (s) | Sign-in usable (s) | Keys p50 / p95 / worst ms | Realm card click to the next card ms (click to paint) | Play: frames over 50 / 100 ms |
| --- | --- | --- | --- | --- | --- | --- |
| chrome 158.0.8127.88 | cold | 18.70 | 18.70 | 24 / 32 / 32 (0 over 200) | 50 (0) | 1 / 1 of 13569, worst 117 |
| chrome 158.0.8127.88 | warm | 2.80 | 2.80 | 24 / 32 / 32 (0 over 200) | 45 (0) | 0 / 0 of 9928, worst 33 |
| msedge 157.0.4341.46 | cold | 19.90 | 19.90 | 24 / 32 / 32 (0 over 200) | 51 (0) | 0 / 0 of 16311, worst 33 |
| msedge 157.0.4341.46 | warm | 3.50 | 3.51 | 24 / 32 / 32 (0 over 200) | 38 (0) | 0 / 0 of 16263, worst 17 |

## Screenshots

![01-chrome-cold-loading.jpg](01-chrome-cold-loading.jpg)

![02-chrome-cold-sign-in.jpg](02-chrome-cold-sign-in.jpg)

![04-chrome-cold-fight.jpg](04-chrome-cold-fight.jpg)

![09-msedge-cold-loading.jpg](09-msedge-cold-loading.jpg)


Ports: web 49807, api 49804, game 49805.

