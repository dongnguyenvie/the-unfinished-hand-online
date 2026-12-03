# e2e flow `tether-lines`: passed

Tether lines: slack, taut, snapped, five at once, to a companion, and another player’s.

**This run used a temporary content fixture and a flow that are not in the repository** (no shipped skill raises a line yet):
the 34 tether parameter names added to `content/params.json`; the Tamer's `sic`, `pounce` and `redraw` turned into The Lead,
The Whole String and Back to Back; and the practice dummy's leap put off. So `pnpm e2e tether-lines` does not run here.
Windows 11, AMD Radeon 780M (ANGLE, Direct3D 11), headless Chrome; the phone is 844x390 with touch at a pixel ratio of 2.

Run 2026-12-03T21:00:38.143Z, 323 s, by `pnpm e2e tether-lines` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | The title comes up (warms the browser) | ok | 45.2 s | page errors: none |
| 2 | A desktop Tamer: a lead slack, taut and snapped | ok | 75.2 s | ([01](01-tess-desktop-slack.jpg) [02](02-tess-desktop-taut.jpg) [03](03-tess-desktop-snap.jpg)) |
| 3 | Desktop: Back to Back with the Mastiff | ok | 7.8 s | 1 line(s) after the step ([04](04-tess-desktop-ally-slack.jpg) [05](05-tess-desktop-ally-stretched.jpg)) |
| 4 | A phone held sideways: a lead slack, taut and snapped | ok | 132.3 s | ([06](06-tom-phone-slack.jpg) [07](07-tom-phone-taut.jpg) [08](08-tom-phone-snap.jpg)) |
| 5 | Phone: Back to Back with the Mastiff | ok | 7.8 s | 1 line(s) after the step ([09](09-tom-phone-ally-slack.jpg) [10](10-tom-phone-ally-stretched.jpg)) |
| 6 | Five lines at once on the desktop, seen by the phone too | ok | 22.5 s | ([11](11-tess-desktop-five.jpg) [12](12-tom-others-five.jpg) [13](13-tess-desktop-five-walking.jpg)) |
| 7 | Five lines at once on the phone, seen by the desktop too | ok | 31.9 s | ([14](14-tom-phone-five.jpg) [15](15-tess-others-five.jpg) [16](16-tom-phone-five-walking.jpg)) |
| 8 | No page error | ok | 0.0 s |  |

## Screenshots

![01-tess-desktop-slack.jpg](01-tess-desktop-slack.jpg)

![02-tess-desktop-taut.jpg](02-tess-desktop-taut.jpg)

![03-tess-desktop-snap.jpg](03-tess-desktop-snap.jpg)

![04-tess-desktop-ally-slack.jpg](04-tess-desktop-ally-slack.jpg)

![05-tess-desktop-ally-stretched.jpg](05-tess-desktop-ally-stretched.jpg)

![06-tom-phone-slack.jpg](06-tom-phone-slack.jpg)

![07-tom-phone-taut.jpg](07-tom-phone-taut.jpg)

![08-tom-phone-snap.jpg](08-tom-phone-snap.jpg)

![09-tom-phone-ally-slack.jpg](09-tom-phone-ally-slack.jpg)

![10-tom-phone-ally-stretched.jpg](10-tom-phone-ally-stretched.jpg)

![11-tess-desktop-five.jpg](11-tess-desktop-five.jpg)

![12-tom-others-five.jpg](12-tom-others-five.jpg)

![13-tess-desktop-five-walking.jpg](13-tess-desktop-five-walking.jpg)

![14-tom-phone-five.jpg](14-tom-phone-five.jpg)

![15-tess-others-five.jpg](15-tess-others-five.jpg)

![16-tom-phone-five-walking.jpg](16-tom-phone-five-walking.jpg)


Ports: web 56641, api 56638, game 56639.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| stack start-up | 8.0 s |  |
| &nbsp;&nbsp;- browser start | 0.5 s |  |
| &nbsp;&nbsp;- web dev | 1.6 s |  |
| &nbsp;&nbsp;- containers | 4.1 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.6 s |  |
| &nbsp;&nbsp;- game start | 0.1 s |  |
| &nbsp;&nbsp;- api start | 0.2 s |  |
| teardown | 4.1 s |  |
| **total** | **334.9 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 117.0 s |  |
| flow | 322.7 s |  |
| **total** | **326.7 s** | |

