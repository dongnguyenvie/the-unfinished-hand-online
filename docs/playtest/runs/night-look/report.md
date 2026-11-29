# e2e flow `night-look`: passed

The night look: noon, dusk, midnight and dawn outdoors with Dark nights off and on, a dungeon at midnight.

Run 2026-11-29T16:33:01.490Z, 59 s, by `pnpm e2e night-look` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 hero (Vietnamese UI) walks the world | ok | zone ow:0:0 |
| 2 | hearthmere, Dark nights off: noon, dusk, midnight, dawn | ok | noon 12h held=true, dusk 19.5h held=true, midnight 0h held=true, dawn 5.5h held=true ([01](01-night-hearthmere-noon-light.jpg) [02](02-night-hearthmere-dusk-light.jpg) [03](03-night-hearthmere-midnight-light.jpg) [04](04-night-hearthmere-dawn-light.jpg)) |
| 3 | hearthmere, Dark nights on: noon, dusk, midnight, dawn | ok | noon 12h held=false, dusk 19.5h held=false, midnight 0h held=false, dawn 5.5h held=false ([05](05-night-hearthmere-noon-dark.jpg) [06](06-night-hearthmere-dusk-dark.jpg) [07](07-night-hearthmere-midnight-dark.jpg) [08](08-night-hearthmere-dawn-dark.jpg)) |
| 4 | larkmeadow, Dark nights off: noon, dusk, midnight, dawn | ok | noon 12h held=true, dusk 19.5h held=true, midnight 0h held=true, dawn 5.5h held=true ([09](09-night-larkmeadow-noon-light.jpg) [10](10-night-larkmeadow-dusk-light.jpg) [11](11-night-larkmeadow-midnight-light.jpg) [12](12-night-larkmeadow-dawn-light.jpg)) |
| 5 | larkmeadow, Dark nights on: noon, dusk, midnight, dawn | ok | noon 12h held=false, dusk 19.5h held=false, midnight 0h held=false, dawn 5.5h held=false ([13](13-night-larkmeadow-noon-dark.jpg) [14](14-night-larkmeadow-dusk-dark.jpg) [15](15-night-larkmeadow-midnight-dark.jpg) [16](16-night-larkmeadow-dawn-dark.jpg)) |
| 6 | Settings in Vietnamese: the Dark nights (Đêm tối) toggle, Off by default | ok | Off pressed: true ([17](17-night-settings-vi.jpg)) |
| 7 | A dungeon behind the nearest hoarwood door at midnight, Dark nights off | ok | zone dg:2:-1:1:1, held=false ([18](18-night-dungeon-midnight.jpg) [19](19-night-dungeon-noon.jpg)) |

## Screenshots

![01-night-hearthmere-noon-light.jpg](01-night-hearthmere-noon-light.jpg)

![02-night-hearthmere-dusk-light.jpg](02-night-hearthmere-dusk-light.jpg)

![03-night-hearthmere-midnight-light.jpg](03-night-hearthmere-midnight-light.jpg)

![04-night-hearthmere-dawn-light.jpg](04-night-hearthmere-dawn-light.jpg)

![05-night-hearthmere-noon-dark.jpg](05-night-hearthmere-noon-dark.jpg)

![06-night-hearthmere-dusk-dark.jpg](06-night-hearthmere-dusk-dark.jpg)

![07-night-hearthmere-midnight-dark.jpg](07-night-hearthmere-midnight-dark.jpg)

![08-night-hearthmere-dawn-dark.jpg](08-night-hearthmere-dawn-dark.jpg)

![09-night-larkmeadow-noon-light.jpg](09-night-larkmeadow-noon-light.jpg)

![10-night-larkmeadow-dusk-light.jpg](10-night-larkmeadow-dusk-light.jpg)

![11-night-larkmeadow-midnight-light.jpg](11-night-larkmeadow-midnight-light.jpg)

![12-night-larkmeadow-dawn-light.jpg](12-night-larkmeadow-dawn-light.jpg)

![13-night-larkmeadow-noon-dark.jpg](13-night-larkmeadow-noon-dark.jpg)

![14-night-larkmeadow-dusk-dark.jpg](14-night-larkmeadow-dusk-dark.jpg)

![15-night-larkmeadow-midnight-dark.jpg](15-night-larkmeadow-midnight-dark.jpg)

![16-night-larkmeadow-dawn-dark.jpg](16-night-larkmeadow-dawn-dark.jpg)

![17-night-settings-vi.jpg](17-night-settings-vi.jpg)

![18-night-dungeon-midnight.jpg](18-night-dungeon-midnight.jpg)

![19-night-dungeon-noon.jpg](19-night-dungeon-noon.jpg)


Ports: web 52490, api 52487, game 52488.

