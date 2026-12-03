# e2e flow `tamer-branches`: passed

The Tamer's branches: chosen, played, changed, borrowed from and kept over a reload.

Run 2026-12-03T23:34:58.309Z, 326 s, by `pnpm e2e tamer-branches` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Level 14: the branches can be read, not chosen | ok | 72.5 s | three cards, no choice ([01](01-aria-branches-14.jpg)) |
| 2 | Level 15 by experience: The Pack is chosen, free and away from the sage | ok | 7.2 s | Make The Pack your main branch? 1 skill point comes back from what closes. · Lash, Sketch, Pounce, Fan Out, Sic, Bound ([02](02-aria-branches-15.jpg) [03](03-aria-pack-tree.jpg) [04](04-aria-pack-card.jpg)) |
| 3 | The Pack: every skill on the bar, used | ok | 17.6 s | the Sketch button drew Blot Mastiff and Quill Finch · lash, sketch_mastiff, fan_out, pounce, sic, bound ([05](05-aria-sketch-roster.jpg) [06](06-aria-sketched.jpg) [07](07-aria-lash.jpg) [08](08-aria-sketch-mastiff.jpg) [09](09-aria-fan-out.jpg) [10](10-aria-pounce.jpg) [11](11-aria-sic.jpg) [12](12-aria-bound.jpg)) |
| 4 | Great Beast: chosen at the sage, free below level 20, six slots filled | ok | 9.9 s | Make Great Beast your main branch? 4 skill points come back from what closes. · Lash, Sketch, Ram, Back to Back, Sic, Redraw ([13](13-aria-great-beast-tree.jpg)) |
| 5 | Great Beast: every skill on the bar, used | ok | 18.1 s | sketch_mastiff, ram, back_to_back, redraw, sic ([14](14-aria-sketch-mastiff.jpg) [15](15-aria-ram.jpg) [16](16-aria-back-to-back.jpg) [17](17-aria-redraw.jpg) [18](18-aria-sic.jpg)) |
| 6 | Lead-Lash: chosen at the sage, free below level 20, six slots filled | ok | 11.4 s | Make Lead-Lash your main branch? 3 skill points come back from what closes. · Lash, Sketch, The Lead, Whipcrack, Reel In, Set Them On ([19](19-aria-lead-lash-tree.jpg)) |
| 7 | Lead-Lash: every skill on the bar, used | ok | 17.6 s | sketch_mastiff, the_lead, whipcrack, set_them_on, reel_in ([20](20-aria-sketch-mastiff.jpg) [21](21-aria-the-lead.jpg) [22](22-aria-whipcrack.jpg) [23](23-aria-set-them-on.jpg) [24](24-aria-reel-in.jpg)) |
| 8 | Level 30: The Whole String, the ultimate of Lead-Lash | ok | 5.1 s | the_string ([25](25-aria-the-string.jpg)) |
| 9 | Back to Great Beast at the sage, now at a price; The Great Sketch | ok | 15.8 s | Make Great Beast your main branch? 12 skill points come back from what closes. It costs 90 gold. · 90 gold · great_sketch ([26](26-aria-great-sketch.jpg)) |
| 10 | Two skills borrowed from The Pack; a third is refused | ok | 27.5 s | Make The Pack your second branch? · refused: Your second branch has no more places on the bar.  · Lash, Sketch, Fan Out, Pounce, The Great Sketch, Redraw ([27](27-aria-third-refused.jpg) [28](28-aria-fan-out.jpg) [29](29-aria-pounce.jpg)) |
| 11 | A reload keeps the branches, the points and the bar | ok | 43.0 s | Lash, Sketch, Fan Out, Pounce, The Great Sketch, Redraw ([30](30-aria-after-reload.jpg)) |
| 12 | The debug presets: a level 60 hero of each branch | ok | 2.8 s | tamer-pack: Lash, Sketch, Fan Out, Pounce, Bound, Crowded Margin · tamer-beast: Lash, Sketch, Ram, Back to Back, Bold Strokes, The Great Sketch · tamer-lash: Lash, Sketch, The Lead, Whipcrack, Reel In, The Whole String ([31](31-aria-tamer-pack.jpg) [32](32-aria-tamer-beast.jpg) [33](33-aria-tamer-lash.jpg)) |
| 13 | On a phone held sideways, in Vietnamese: each level 60 hero at work | ok | 77.1 s | tamer-pack, tamer-beast, tamer-lash ([34](34-phone-phone-pack-2.jpg) [35](35-phone-phone-beast-2.jpg) [36](36-phone-phone-beast-3.jpg) [37](37-phone-phone-lash-2.jpg) [38](38-phone-phone-lash-5.jpg)) |

## Notes

- Browser errors (first 1): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-branches-14.jpg](01-aria-branches-14.jpg)

![02-aria-branches-15.jpg](02-aria-branches-15.jpg)

![03-aria-pack-tree.jpg](03-aria-pack-tree.jpg)

![04-aria-pack-card.jpg](04-aria-pack-card.jpg)

![05-aria-sketch-roster.jpg](05-aria-sketch-roster.jpg)

![06-aria-sketched.jpg](06-aria-sketched.jpg)

![07-aria-lash.jpg](07-aria-lash.jpg)

![08-aria-sketch-mastiff.jpg](08-aria-sketch-mastiff.jpg)

![09-aria-fan-out.jpg](09-aria-fan-out.jpg)

![10-aria-pounce.jpg](10-aria-pounce.jpg)

![11-aria-sic.jpg](11-aria-sic.jpg)

![12-aria-bound.jpg](12-aria-bound.jpg)

![13-aria-great-beast-tree.jpg](13-aria-great-beast-tree.jpg)

![14-aria-sketch-mastiff.jpg](14-aria-sketch-mastiff.jpg)

![15-aria-ram.jpg](15-aria-ram.jpg)

![16-aria-back-to-back.jpg](16-aria-back-to-back.jpg)

![17-aria-redraw.jpg](17-aria-redraw.jpg)

![18-aria-sic.jpg](18-aria-sic.jpg)

![19-aria-lead-lash-tree.jpg](19-aria-lead-lash-tree.jpg)

![20-aria-sketch-mastiff.jpg](20-aria-sketch-mastiff.jpg)

![21-aria-the-lead.jpg](21-aria-the-lead.jpg)

![22-aria-whipcrack.jpg](22-aria-whipcrack.jpg)

![23-aria-set-them-on.jpg](23-aria-set-them-on.jpg)

![24-aria-reel-in.jpg](24-aria-reel-in.jpg)

![25-aria-the-string.jpg](25-aria-the-string.jpg)

![26-aria-great-sketch.jpg](26-aria-great-sketch.jpg)

![27-aria-third-refused.jpg](27-aria-third-refused.jpg)

![28-aria-fan-out.jpg](28-aria-fan-out.jpg)

![29-aria-pounce.jpg](29-aria-pounce.jpg)

![30-aria-after-reload.jpg](30-aria-after-reload.jpg)

![31-aria-tamer-pack.jpg](31-aria-tamer-pack.jpg)

![32-aria-tamer-beast.jpg](32-aria-tamer-beast.jpg)

![33-aria-tamer-lash.jpg](33-aria-tamer-lash.jpg)

![34-phone-phone-pack-2.jpg](34-phone-phone-pack-2.jpg)

![35-phone-phone-beast-2.jpg](35-phone-phone-beast-2.jpg)

![36-phone-phone-beast-3.jpg](36-phone-phone-beast-3.jpg)

![37-phone-phone-lash-2.jpg](37-phone-phone-lash-2.jpg)

![38-phone-phone-lash-5.jpg](38-phone-phone-lash-5.jpg)


Ports: web 62946, api 62943, game 62944.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.1 s |  |
| stack start-up | 50.5 s |  |
| &nbsp;&nbsp;- browser start | 0.5 s |  |
| &nbsp;&nbsp;- web dev | 1.4 s |  |
| &nbsp;&nbsp;- containers | 4.0 s |  |
| &nbsp;&nbsp;- cargo build | 44.8 s |  |
| &nbsp;&nbsp;- migrate and seed | 4.1 s |  |
| &nbsp;&nbsp;- api start | 0.0 s |  |
| &nbsp;&nbsp;- game start | 0.1 s |  |
| teardown | 4.1 s |  |
| **total** | **380.4 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 131.8 s |  |
| flow | 325.6 s |  |
| **total** | **329.6 s** | |


## Drawn with the shipped rows

Taken beside an earlier run of this branch by a temporary flow (not committed): The Lead dragged ([desktop](drawn-desk-lead.jpg), [phone](drawn-phone-lead.jpg)), and the great beast with Back to Back and the ram ([desktop, with the lane](drawn-desk-beast-ram.jpg), [phone](drawn-phone-beast.jpg)).
