# e2e flow `drop-labels`: passed

Drop labels: same-kind drops share a counted label, none inside the magnet, desktop and phone upright.

Run 2026-11-30T18:41:02.552Z, 49 s, by `pnpm e2e drop-labels` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Warden on a desktop page, in a field at noon | ok | zone ow:0:-1 |
| 2 | desktop: the camera on the drops' place | ok | yaw 4.71 |
| 3 | desktop: a pack of tonics, gold and a material out of reach | ok | Thuốc ×6 \| 90 vàng \| Thuốc Bổ Nhỏ Của Odette ×3 \| Kiếm \| Rìu ([01](01-labels-desktop-pack.jpg)) |
| 4 | desktop: inside the magnet (4 m) the auto-picked kinds have no label | ok | no label ([02](02-labels-desktop-magnet.jpg)) |
| 5 | A phone held upright (390x844), the same field | ok | zone ow:0:-1 |
| 6 | phone: the camera on the drops' place | ok | yaw 4.71 |
| 7 | phone: a pack of tonics, gold and a material out of reach | ok | Thuốc ×6 \| 90 vàng \| Thuốc Bổ Nhỏ Của Odette ×3 \| Kiếm \| Rìu ([03](03-ray-phone-pack.jpg)) |
| 8 | phone: inside the magnet (4 m) the auto-picked kinds have no label | ok | no label ([04](04-ray-phone-magnet.jpg)) |

## Screenshots

![01-labels-desktop-pack.jpg](01-labels-desktop-pack.jpg)

![02-labels-desktop-magnet.jpg](02-labels-desktop-magnet.jpg)

![03-ray-phone-pack.jpg](03-ray-phone-pack.jpg)

![04-ray-phone-magnet.jpg](04-ray-phone-magnet.jpg)


Ports: web 65330, api 65327, game 65328.

