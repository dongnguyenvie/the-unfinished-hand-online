# e2e flow `smooth-play`: passed

Smooth play on Windows (issue 168): cold and warm loads, the sign-in, the realm card, then minutes of play.

Run 2026-12-01T03:08:42.090Z, 1456 s, by `pnpm e2e smooth-play` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | chrome, cold: the loading screen to the sign-in card | ok | loading screen 0.06–25.87 s, sign-in card shown 0.89 s, usable 25.87 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([01](01-chrome-cold-loading.jpg) [02](02-chrome-cold-sign-in.jpg)) |
| 2 | chrome, cold: typing in the sign-in card, then the realm card at once | ok | 48 of the keys over 16 ms (p50 32, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2400 ms; the realm card's click to the next card 47 ms (click to paint 0 ms) ([03](03-chrome-cold-heroes.jpg)) |
| 3 | chrome, cold: the Tamer into the zone | ok | Tamchryujoa (level 30, geared) in ow:0:0, 4.8 s from the click |
| 4 | chrome, cold: 5 min of play (town, field, fights, the companion) | ok | 6 rounds, 17 zone changes (first into each: ow:0:-1 3.7 s, ow:1:-1 3.5 s, ow:0:0 0.7 s; later ones median 732 ms), 8 monster types, figures seen: player monster, the companion {"pet:summon":439,"pet:attack":460,"pet:hurt":184}; 16286 frames, 4 over 50 ms, 2 over 100 ms, worst 150 ms; first draws in play: minimap, final:paper, composite ([04](04-chrome-cold-fight.jpg)) |
| 5 | chrome, warm: the loading screen to the sign-in card | ok | loading screen 0.03–2.47 s, sign-in card shown 0.45 s, usable 2.48 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([05](05-chrome-warm-sign-in.jpg)) |
| 6 | chrome, warm: typing in the sign-in card, then the realm card at once | ok | 31 of the keys over 16 ms (p50 32, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2395 ms; the realm card's click to the next card 44 ms (click to paint 0 ms) ([06](06-chrome-warm-heroes.jpg)) |
| 7 | chrome, warm: the Tamer into the zone | ok | Tamchryujoa (level 30, geared) in ow:1:-1, 0.6 s from the click |
| 8 | chrome, warm: 5 min of play (town, field, fights, the companion) | ok | 4 rounds, 8 zone changes (first into each: ow:0:0 0.6 s, ow:0:-1 0.7 s, ow:1:-1 0.7 s; later ones median 728 ms), 8 monster types, figures seen: player monster, the companion {"pet:summon":242,"pet:attack":244,"pet:hurt":157}; 9036 frames, 0 over 50 ms, 0 over 100 ms, worst 33 ms; first draws in play: minimap, final:paper, composite; 2 actions failed (round 1 to ow:1:-1: page.evaluate: Error: waitFor timed out after 120000 ms: s.zone.key === 'ow:1:-1' && s.probe && s.probe.tick > 0) ([07](07-chrome-warm-fight.jpg)) |
| 9 | msedge, cold: the loading screen to the sign-in card | ok | loading screen 0.13–34.04 s, sign-in card shown 0.62 s, usable 34.05 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([08](08-msedge-cold-loading.jpg) [09](09-msedge-cold-sign-in.jpg)) |
| 10 | msedge, cold: typing in the sign-in card, then the realm card at once | ok | 48 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2406 ms; the realm card's click to the next card 46 ms (click to paint 0 ms) ([10](10-msedge-cold-heroes.jpg)) |
| 11 | msedge, cold: the Tamer into the zone | ok | Tammseyujoa (level 30, geared) in ow:0:0, 4.4 s from the click |
| 12 | msedge, cold: 5 min of play (town, field, fights, the companion) | ok | 4 rounds, 8 zone changes (first into each: ow:0:-1 1.5 s, ow:1:-1 1.5 s, ow:0:0 0.6 s; later ones median 631 ms), 8 monster types, figures seen: player monster, the companion {"pet:summon":247,"pet:attack":251,"pet:hurt":232,"pet:fell":1}; 9946 frames, 1 over 50 ms, 0 over 100 ms, worst 67 ms; first draws in play: minimap, final:paper, composite; 1 actions failed (round 3 to ow:1:-1: page.evaluate: Error: waitFor timed out after 120000 ms: s.zone.key === 'ow:1:-1' && s.probe && s.probe.tick > 0) ([11](11-msedge-cold-fight.jpg)) |
| 13 | msedge, warm: the loading screen to the sign-in card | ok | loading screen 0.03–2.67 s, sign-in card shown 0.44 s, usable 2.67 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([12](12-msedge-warm-loading.jpg) [13](13-msedge-warm-sign-in.jpg)) |
| 14 | msedge, warm: typing in the sign-in card, then the realm card at once | ok | 31 of the keys over 16 ms (p50 32, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2370 ms; the realm card's click to the next card 37 ms (click to paint 0 ms) ([14](14-msedge-warm-heroes.jpg)) |
| 15 | msedge, warm: the Tamer into the zone | ok | Tammseyujoa (level 30, geared) in ow:1:-1, 0.7 s from the click |
| 16 | msedge, warm: 5 min of play (town, field, fights, the companion) | ok | 6 rounds, 18 zone changes (first into each: ow:0:0 0.6 s, ow:0:-1 0.6 s, ow:1:-1 0.6 s; later ones median 648 ms), 8 monster types, figures seen: player monster, the companion {"pet:summon":389,"pet:attack":341,"pet:hurt":398,"pet:fell":6}; 16251 frames, 2 over 50 ms, 0 over 100 ms, worst 67 ms; first draws in play: minimap, final:paper, composite ([15](15-msedge-warm-fight.jpg)) |

## Notes

- | Browser | Visit | Loading screen gone (s) | Sign-in usable (s) | Keys p50 / p95 / worst ms | Realm card click to the next card ms (click to paint) | Play: frames over 50 / 100 ms |
| --- | --- | --- | --- | --- | --- | --- |
| chrome 158.0.8127.88 | cold | 25.87 | 25.87 | 32 / 32 / 32 (0 over 200) | 47 (0) | 4 / 2 of 16286, worst 150 |
| chrome 158.0.8127.88 | warm | 2.47 | 2.48 | 32 / 32 / 32 (0 over 200) | 44 (0) | 0 / 0 of 9036, worst 33 |
| msedge 157.0.4341.46 | cold | 34.04 | 34.05 | 24 / 32 / 32 (0 over 200) | 46 (0) | 1 / 0 of 9946, worst 67 |
| msedge 157.0.4341.46 | warm | 2.67 | 2.67 | 32 / 32 / 32 (0 over 200) | 37 (0) | 2 / 0 of 16251, worst 67 |

## Screenshots

![01-chrome-cold-loading.jpg](01-chrome-cold-loading.jpg)

![02-chrome-cold-sign-in.jpg](02-chrome-cold-sign-in.jpg)

![03-chrome-cold-heroes.jpg](03-chrome-cold-heroes.jpg)

![04-chrome-cold-fight.jpg](04-chrome-cold-fight.jpg)

![05-chrome-warm-sign-in.jpg](05-chrome-warm-sign-in.jpg)

![06-chrome-warm-heroes.jpg](06-chrome-warm-heroes.jpg)

![07-chrome-warm-fight.jpg](07-chrome-warm-fight.jpg)

![08-msedge-cold-loading.jpg](08-msedge-cold-loading.jpg)

![09-msedge-cold-sign-in.jpg](09-msedge-cold-sign-in.jpg)

![10-msedge-cold-heroes.jpg](10-msedge-cold-heroes.jpg)

![11-msedge-cold-fight.jpg](11-msedge-cold-fight.jpg)

![12-msedge-warm-loading.jpg](12-msedge-warm-loading.jpg)

![13-msedge-warm-sign-in.jpg](13-msedge-warm-sign-in.jpg)

![14-msedge-warm-heroes.jpg](14-msedge-warm-heroes.jpg)

![15-msedge-warm-fight.jpg](15-msedge-warm-fight.jpg)


Ports: web 57838, api 57835, game 57836.

