# e2e flow `hero-style`: passed

Hero style New and Classic: made, played, dressed, switched, reloaded, without its file, on a phone.

Run 2026-12-04T16:17:41.760Z, 55 s, by `pnpm e2e hero-style` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | A hero made on the title, in the new style | ok | 14.0 s | the title asked for hero; in the zone also for the townsfolk's: hero, humanoid-body, humanoid-hair, humanoid-kits, humanoid-cloaks ([01](01-desk-create-emberwright.jpg) [02](02-desk-create-warden.jpg) [03](03-desk-town.jpg)) |
| 2 | It walks, fights and puts on better gear | ok | 8.9 s | walked, fought a Bristlehog, then the level 30 preset ([04](04-desk-walk.jpg) [05](05-desk-fight-0.jpg) [06](06-desk-fight-1.jpg) [07](07-desk-fight-2.jpg) [08](08-desk-geared.jpg)) |
| 3 | Classic, and New again, with the hero in view | ok | 2.7 s | both ways without a reload ([09](09-desk-setting.jpg) [10](10-desk-classic.jpg) [11](11-desk-new-again.jpg)) |
| 4 | The choice is kept over a reload, and its page never asks for the other style | ok | 4.6 s | after the reload: humanoid-body, humanoid-hair, humanoid-kits, humanoid-cloaks, hero ([12](12-desk-reload-classic.jpg)) |
| 5 | ?hero=old, and a hero file that does not come | ok | 10.4 s | ?hero=old {"hero":"","humanoid":"on"}, 0 errors; without the file {"hero":"failed","humanoid":"on"} ([13](13-old-link-old.jpg) [14](14-lost-no-hero-file.jpg)) |
| 6 | No meshes (as iPhones and iPads have it): the classic hero, and no setting | ok | 4.0 s | the raymarched hero ([15](15-march-no-meshes.jpg)) |
| 7 | A phone, in Vietnamese | ok | 10.3 s | an 844x390 touch screen ([16](16-fon-phone.jpg) [17](17-fon-phone-setting.jpg) [18](18-fon-phone-classic.jpg)) |

## Screenshots

![01-desk-create-emberwright.jpg](01-desk-create-emberwright.jpg)

![02-desk-create-warden.jpg](02-desk-create-warden.jpg)

![03-desk-town.jpg](03-desk-town.jpg)

![04-desk-walk.jpg](04-desk-walk.jpg)

![05-desk-fight-0.jpg](05-desk-fight-0.jpg)

![06-desk-fight-1.jpg](06-desk-fight-1.jpg)

![07-desk-fight-2.jpg](07-desk-fight-2.jpg)

![08-desk-geared.jpg](08-desk-geared.jpg)

![09-desk-setting.jpg](09-desk-setting.jpg)

![10-desk-classic.jpg](10-desk-classic.jpg)

![11-desk-new-again.jpg](11-desk-new-again.jpg)

![12-desk-reload-classic.jpg](12-desk-reload-classic.jpg)

![13-old-link-old.jpg](13-old-link-old.jpg)

![14-lost-no-hero-file.jpg](14-lost-no-hero-file.jpg)

![15-march-no-meshes.jpg](15-march-no-meshes.jpg)

![16-fon-phone.jpg](16-fon-phone.jpg)

![17-fon-phone-setting.jpg](17-fon-phone-setting.jpg)

![18-fon-phone-classic.jpg](18-fon-phone-classic.jpg)


Ports: web 61245, api 61242, game 61243.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| stack start-up | 3.3 s |  |
| &nbsp;&nbsp;- browser start | 0.5 s |  |
| &nbsp;&nbsp;- web dev | 0.5 s |  |
| &nbsp;&nbsp;- containers | 1.2 s |  |
| &nbsp;&nbsp;- migrate and seed | 1.8 s |  |
| &nbsp;&nbsp;- game start | 0.2 s |  |
| &nbsp;&nbsp;- api start | 0.4 s |  |
| teardown | 0.5 s |  |
| **total** | **58.9 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 15.2 s |  |
| &nbsp;&nbsp;- presets, summed over players | 0.6 s |  |
| flow | 55.0 s |  |
| **total** | **55.5 s** | |

