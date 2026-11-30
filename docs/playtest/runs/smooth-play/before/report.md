# e2e flow `smooth-play`: passed

Smooth play on Windows (issue 168): cold and warm loads, the sign-in, the realm card, then minutes of play.

Run 2026-11-30T11:21:30.291Z, 1401 s, by `pnpm e2e smooth-play` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | chrome, cold: the loading screen to the sign-in card | ok | loading screen 0.05–1.14 s, sign-in card shown 0.80 s, usable 1.14 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) ([01](01-chrome-cold-sign-in.jpg)) |
| 2 | chrome, cold: typing in the sign-in card, then the realm card at once | ok | 48 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 1882 ms; the realm card's click to the next card 88 ms (click to paint 0 ms) |
| 3 | chrome, cold: the Tamer into the zone | ok | Tamchrnwlyr (level 30, geared) in ow:0:0 |
| 4 | chrome, cold: 5 min of play (town, field, fights, the companion) | ok | 10 rounds, 20 zone changes, 15 monster types, figures seen: player monster, the companion {"pet:summon":195,"pet:attack":204,"pet:hurt":172,"pet:fell":1}; 18897 frames, 20 over 50 ms, 19 over 100 ms, worst 7283 ms; no hitch log in this build ([03](03-chrome-cold-fight.jpg)) |
| 5 | chrome, warm: the loading screen to the sign-in card | ok | loading screen 0.02–0.33 s, sign-in card shown 0.33 s, usable 0.33 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 6 | chrome, warm: typing in the sign-in card, then the realm card at once | ok | 31 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 2411 ms; the realm card's click to the next card 33 ms (click to paint 0 ms) |
| 7 | chrome, warm: the Tamer into the zone | ok | Tamchrnwlyr (level 30, geared) in ow:0:-1 |
| 8 | chrome, warm: 5 min of play (town, field, fights, the companion) | ok | 10 rounds, 20 zone changes, 15 monster types, figures seen: player monster, the companion {"pet:summon":205,"pet:attack":216,"pet:hurt":365,"pet:fell":17}; 19687 frames, 0 over 50 ms, 0 over 100 ms, worst 17 ms; no hitch log in this build |
| 9 | msedge, cold: the loading screen to the sign-in card | ok | loading screen 0.10–1.08 s, sign-in card shown 0.67 s, usable 1.08 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 10 | msedge, cold: typing in the sign-in card, then the realm card at once | ok | 48 of the keys over 16 ms (p50 24, p95 32, worst 32 ms, 0 over 200 ms); signed in in 1892 ms; the realm card's click to the next card 55 ms (click to paint 0 ms) |
| 11 | msedge, cold: the Tamer into the zone | ok | Tammsenwlyr (level 30, geared) in ow:0:0 |
| 12 | msedge, cold: 5 min of play (town, field, fights, the companion) | ok | 10 rounds, 20 zone changes, 15 monster types, figures seen: player monster, the companion {"pet:summon":210,"pet:attack":217,"pet:hurt":457,"pet:fell":18}; 18565 frames, 11 over 50 ms, 10 over 100 ms, worst 4717 ms; no hitch log in this build ([09](09-msedge-cold-fight.jpg)) |
| 13 | msedge, warm: the loading screen to the sign-in card | ok | loading screen 0.03–0.84 s, sign-in card shown 0.50 s, usable 0.84 s; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11) |
| 14 | msedge, warm: typing in the sign-in card, then the realm card at once | ok | 31 of the keys over 16 ms (p50 24, p95 40, worst 56 ms, 0 over 200 ms); signed in in 2389 ms; the realm card's click to the next card 35 ms (click to paint 0 ms) |
| 15 | msedge, warm: the Tamer into the zone | ok | Tammsenwlyr (level 30, geared) in ow:0:-1 |
| 16 | msedge, warm: 5 min of play (town, field, fights, the companion) | ok | 10 rounds, 20 zone changes, 15 monster types, figures seen: player monster, the companion {"pet:summon":231,"pet:hurt":516,"pet:attack":238,"pet:fell":24}; 19051 frames, 1 over 50 ms, 0 over 100 ms, worst 50 ms; no hitch log in this build |

## Notes

- | Browser | Visit | Loading screen gone (s) | Sign-in usable (s) | Keys p50 / p95 / worst ms | Realm card click to the next card ms (click to paint) | Play: frames over 50 / 100 ms |
| --- | --- | --- | --- | --- | --- | --- |
| chrome 158.0.8127.88 | cold | 1.14 | 1.14 | 24 / 32 / 32 (0 over 200) | 88 (0) | 20 / 19 of 18897, worst 7283 |
| chrome 158.0.8127.88 | warm | 0.33 | 0.33 | 24 / 32 / 32 (0 over 200) | 33 (0) | 0 / 0 of 19687, worst 17 |
| msedge 157.0.4341.46 | cold | 1.08 | 1.08 | 24 / 32 / 32 (0 over 200) | 55 (0) | 11 / 10 of 18565, worst 4717 |
| msedge 157.0.4341.46 | warm | 0.84 | 0.84 | 24 / 40 / 56 (0 over 200) | 35 (0) | 1 / 0 of 19051, worst 50 |

## Screenshots

![01-chrome-cold-sign-in.jpg](01-chrome-cold-sign-in.jpg)

![03-chrome-cold-fight.jpg](03-chrome-cold-fight.jpg)

![09-msedge-cold-fight.jpg](09-msedge-cold-fight.jpg)


Ports: web 49291, api 49288, game 49289.

