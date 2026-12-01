# e2e flow `drop-labels`: passed

Drop labels: counted labels for a pack, none inside the magnet, shown after the drop then hidden, back on demand (Alt, hover, the touch row, the settings); desktop and phone upright.

Run 2026-12-01T03:44:38.959Z, 90 s, by `pnpm e2e drop-labels` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Warden on a desktop page, in a field at noon | ok | zone ow:0:-1 |
| 2 | desktop: the camera on the drops' place | ok | yaw 4.71 |
| 3 | desktop: a pack of tonics, gold and a material out of reach, labelled at once | ok | Tonic ×6 \| 90 gold \| Odette’s Minor Tonic ×3 \| Sword \| Axe ([01](01-labels-desktop-pack.jpg)) |
| 4 | desktop: 8 s after the drop the labels fade out | ok | no label ([02](02-labels-desktop-hidden.jpg)) |
| 5 | desktop: while Alt is held every label is back, and gone again on release | ok | 0 labels after release ([03](03-labels-desktop-alt.jpg)) |
| 6 | desktop: the mouse on a drop shows that drop's group | ok | hovered ([04](04-labels-desktop-hover.jpg)) |
| 7 | desktop: Settings > Drop labels > Always on keeps them on | ok | 5 labels ([05](05-labels-desktop-always.jpg)) |
| 8 | desktop: Settings > Drop labels > Only when held: a new drop shows no label until Alt | ok | 5 labels while held ([06](06-labels-desktop-hold.jpg)) |
| 9 | desktop: inside the magnet (4 m) the auto-picked kinds have no label, labels asked for | ok | Sword \| Axe \| Mace ([07](07-labels-desktop-magnet.jpg)) |
| 10 | A phone held upright (390x844), the same field | ok | zone ow:0:-1 |
| 11 | phone: the camera on the drops' place | ok | yaw 4.71 |
| 12 | phone: a pack of tonics, gold and a material out of reach, labelled at once | ok | Tonic ×6 \| 90 gold \| Odette’s Minor Tonic ×3 \| Sword \| Axe ([08](08-ray-phone-pack.jpg)) |
| 13 | phone: 8 s after the drop the labels fade out | ok | no label ([09](09-ray-phone-hidden.jpg)) |
| 14 | phone: the touch menu's Labels row shows every label; off again hides them | ok | off again ([10](10-ray-touch-menu-labels.jpg) [11](11-ray-phone-touch-labels.jpg)) |
| 15 | phone: inside the magnet (4 m) the auto-picked kinds have no label, labels asked for | ok | Mace ([12](12-ray-phone-magnet.jpg)) |

## Screenshots

![01-labels-desktop-pack.jpg](01-labels-desktop-pack.jpg)

![02-labels-desktop-hidden.jpg](02-labels-desktop-hidden.jpg)

![03-labels-desktop-alt.jpg](03-labels-desktop-alt.jpg)

![04-labels-desktop-hover.jpg](04-labels-desktop-hover.jpg)

![05-labels-desktop-always.jpg](05-labels-desktop-always.jpg)

![06-labels-desktop-hold.jpg](06-labels-desktop-hold.jpg)

![07-labels-desktop-magnet.jpg](07-labels-desktop-magnet.jpg)

![08-ray-phone-pack.jpg](08-ray-phone-pack.jpg)

![09-ray-phone-hidden.jpg](09-ray-phone-hidden.jpg)

![10-ray-touch-menu-labels.jpg](10-ray-touch-menu-labels.jpg)

![11-ray-phone-touch-labels.jpg](11-ray-phone-touch-labels.jpg)

![12-ray-phone-magnet.jpg](12-ray-phone-magnet.jpg)


Ports: web 56125, api 56122, game 56123.

