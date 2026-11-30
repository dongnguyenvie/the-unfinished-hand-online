# e2e flow `drop-beams`: passed

Drop beams and upgrade glow: drops and a +5/+7 sword at Graphics Low and High, desktop and phone upright.

Run 2026-11-30T14:21:25.801Z, 95 s, by `pnpm e2e drop-beams` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Warden on a desktop page, in a field at noon, three swords dropped | ok | zone ow:0:-1 |
| 2 | desktop, Graphics low: rare, legendary and unique drops | ok | shot ([01](01-beam-desktop-low-drops.jpg)) |
| 3 | desktop, Graphics low: the hero holds a +5 sword | ok | shot ([02](02-beam-desktop-low-weapon-plus5.jpg)) |
| 4 | desktop, Graphics low: the hero holds a +7 sword | ok | shot ([03](03-beam-desktop-low-weapon-plus7.jpg)) |
| 5 | desktop, Graphics high: rare, legendary and unique drops | ok | shot ([04](04-beam-desktop-high-drops.jpg)) |
| 6 | desktop, Graphics high: the hero holds a +5 sword | ok | shot ([05](05-beam-desktop-high-weapon-plus5.jpg)) |
| 7 | desktop, Graphics high: the hero holds a +7 sword | ok | shot ([06](06-beam-desktop-high-weapon-plus7.jpg)) |
| 8 | Desktop: the bag with the +7 sword worn and a +7 in the bag | ok | 5 glowing icons ([07](07-beam-desktop-bag.jpg)) |
| 9 | A phone held upright (390x844), the same field and drops | ok | zone ow:0:-1 |
| 10 | phone, Graphics low: rare, legendary and unique drops | ok | shot ([08](08-ray-phone-low-drops.jpg)) |
| 11 | phone, Graphics low: the hero holds a +5 sword | ok | shot ([09](09-ray-phone-low-weapon-plus5.jpg)) |
| 12 | phone, Graphics low: the hero holds a +7 sword | ok | shot ([10](10-ray-phone-low-weapon-plus7.jpg)) |
| 13 | phone, Graphics high: rare, legendary and unique drops | ok | shot ([11](11-ray-phone-high-drops.jpg)) |
| 14 | phone, Graphics high: the hero holds a +5 sword | ok | shot ([12](12-ray-phone-high-weapon-plus5.jpg)) |
| 15 | phone, Graphics high: the hero holds a +7 sword | ok | shot ([13](13-ray-phone-high-weapon-plus7.jpg)) |

## Screenshots

![01-beam-desktop-low-drops.jpg](01-beam-desktop-low-drops.jpg)

![02-beam-desktop-low-weapon-plus5.jpg](02-beam-desktop-low-weapon-plus5.jpg)

![03-beam-desktop-low-weapon-plus7.jpg](03-beam-desktop-low-weapon-plus7.jpg)

![04-beam-desktop-high-drops.jpg](04-beam-desktop-high-drops.jpg)

![05-beam-desktop-high-weapon-plus5.jpg](05-beam-desktop-high-weapon-plus5.jpg)

![06-beam-desktop-high-weapon-plus7.jpg](06-beam-desktop-high-weapon-plus7.jpg)

![07-beam-desktop-bag.jpg](07-beam-desktop-bag.jpg)

![08-ray-phone-low-drops.jpg](08-ray-phone-low-drops.jpg)

![09-ray-phone-low-weapon-plus5.jpg](09-ray-phone-low-weapon-plus5.jpg)

![10-ray-phone-low-weapon-plus7.jpg](10-ray-phone-low-weapon-plus7.jpg)

![11-ray-phone-high-drops.jpg](11-ray-phone-high-drops.jpg)

![12-ray-phone-high-weapon-plus5.jpg](12-ray-phone-high-weapon-plus5.jpg)

![13-ray-phone-high-weapon-plus7.jpg](13-ray-phone-high-weapon-plus7.jpg)


Ports: web 60429, api 60426, game 60427.

