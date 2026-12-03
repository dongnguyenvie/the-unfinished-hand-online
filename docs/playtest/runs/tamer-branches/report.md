# e2e flow `tamer-branches`: passed

The Tamer's branches: chosen, played, changed, borrowed from and kept over a reload.

Run 2026-12-03T21:36:52.399Z, 292 s, by `pnpm e2e tamer-branches` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Level 14: the branches can be read, not chosen | ok | 64.9 s | three cards, no choice ([01](01-tam-branches-14.jpg)) |
| 2 | Level 15 by experience: The Pack is chosen, free and away from the sage | ok | 7.2 s | Make The Pack your main branch? 1 skill point comes back from what closes. · Lash, Sketch, Pounce, Fan Out, Sic, Bound ([02](02-tam-branches-15.jpg) [03](03-tam-pack-tree.jpg) [04](04-tam-pack-node.jpg)) |
| 3 | The Pack: the skills on the bar, used | ok | 13.7 s | the Sketch button drew 2: Blot Mastiff, Quill Finch · lash, sketch_mastiff, fan_out, pounce, sic, bound ([05](05-tam-sketch-roster.jpg) [06](06-tam-sketched.jpg) [07](07-tam-lash.jpg) [08](08-tam-sketch-mastiff.jpg) [09](09-tam-fan-out.jpg) [10](10-tam-pounce.jpg) [11](11-tam-sic.jpg) [12](12-tam-bound.jpg)) |
| 4 | Great Beast: chosen at the sage, free below level 20, six slots filled | ok | 10.8 s | Make Great Beast your main branch? 4 skill points come back from what closes. · Lash, Sketch, Ram, Back to Back, Sic, Redraw ([13](13-tam-great-beast-tree.jpg)) |
| 5 | Great Beast: the skills on the bar, used | ok | 10.2 s | sketch_mastiff, ram, back_to_back, redraw, sic ([14](14-tam-sketch-mastiff.jpg) [15](15-tam-ram.jpg) [16](16-tam-back-to-back.jpg) [17](17-tam-redraw.jpg) [18](18-tam-sic.jpg)) |
| 6 | Lead-Lash: chosen at the sage, free below level 20, six slots filled | ok | 12.7 s | Make Lead-Lash your main branch? 3 skill points come back from what closes. · Lash, Sketch, The Lead, Whipcrack, Reel In, Set Them On ([19](19-tam-lead-lash-tree.jpg)) |
| 7 | Lead-Lash: the skills on the bar, used | ok | 10.5 s | sketch_mastiff, the_lead, whipcrack, set_them_on, reel_in ([20](20-tam-sketch-mastiff.jpg) [21](21-tam-the-lead.jpg) [22](22-tam-whipcrack.jpg) [23](23-tam-set-them-on.jpg) [24](24-tam-reel-in.jpg)) |
| 8 | Level 30: The Whole String, the ultimate of the Lead-Lash | ok | 6.7 s | the_string ([25](25-tam-the-string.jpg)) |
| 9 | Back to Great Beast at the sage, now at a price; The Great Sketch | ok | 18.1 s | Make Great Beast your main branch? 12 skill points come back from what closes. It costs 90 gold. · 90 gold · great_sketch, ram ([26](26-tam-great-sketch.jpg) [27](27-tam-ram.jpg)) |
| 10 | Two skills borrowed from The Pack; a third is refused | ok | 27.5 s | Make The Pack your second branch? · refused: Your second branch has no more places on the bar.  · Lash, Sketch, Fan Out, Pounce, The Great Sketch, Redraw ([28](28-tam-third-refused.jpg) [29](29-tam-fan-out.jpg) [30](30-tam-pounce.jpg)) |
| 11 | A reload keeps the branches, the points and the bar | ok | 40.5 s | Lash, Sketch, Fan Out, Pounce, The Great Sketch, Redraw ([31](31-tam-after-reload.jpg)) |
| 12 | The debug presets: a level 60 hero of each branch | ok | 2.9 s | tamer-pack: Lash, Sketch, Fan Out, Pounce, Bound, Crowded Margin · tamer-beast: Lash, Sketch, Ram, Back to Back, Bold Strokes, The Great Sketch · tamer-lash: Lash, Sketch, The Lead, Whipcrack, Reel In, The Whole String ([32](32-tam-tamer-pack.jpg) [33](33-tam-tamer-beast.jpg) [34](34-tam-tamer-lash.jpg)) |
| 13 | On a phone held sideways, in Vietnamese: each level 60 hero at work | ok | 66.0 s | tamer-pack, tamer-beast, tamer-lash ([35](35-tamph-phone-pack-1.jpg) [36](36-tamph-phone-pack-2.jpg) [37](37-tamph-phone-beast-1.jpg) [38](38-tamph-phone-beast-2.jpg) [39](39-tamph-phone-beast-3.jpg) [40](40-tamph-phone-lash-1.jpg) [41](41-tamph-phone-lash-2.jpg) [42](42-tamph-phone-lash-5.jpg)) |

## Notes

- Browser errors (first 1): Tam: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-tam-branches-14.jpg](01-tam-branches-14.jpg)

![02-tam-branches-15.jpg](02-tam-branches-15.jpg)

![03-tam-pack-tree.jpg](03-tam-pack-tree.jpg)

![04-tam-pack-node.jpg](04-tam-pack-node.jpg)

![05-tam-sketch-roster.jpg](05-tam-sketch-roster.jpg)

![06-tam-sketched.jpg](06-tam-sketched.jpg)

![07-tam-lash.jpg](07-tam-lash.jpg)

![08-tam-sketch-mastiff.jpg](08-tam-sketch-mastiff.jpg)

![09-tam-fan-out.jpg](09-tam-fan-out.jpg)

![10-tam-pounce.jpg](10-tam-pounce.jpg)

![11-tam-sic.jpg](11-tam-sic.jpg)

![12-tam-bound.jpg](12-tam-bound.jpg)

![13-tam-great-beast-tree.jpg](13-tam-great-beast-tree.jpg)

![14-tam-sketch-mastiff.jpg](14-tam-sketch-mastiff.jpg)

![15-tam-ram.jpg](15-tam-ram.jpg)

![16-tam-back-to-back.jpg](16-tam-back-to-back.jpg)

![17-tam-redraw.jpg](17-tam-redraw.jpg)

![18-tam-sic.jpg](18-tam-sic.jpg)

![19-tam-lead-lash-tree.jpg](19-tam-lead-lash-tree.jpg)

![20-tam-sketch-mastiff.jpg](20-tam-sketch-mastiff.jpg)

![21-tam-the-lead.jpg](21-tam-the-lead.jpg)

![22-tam-whipcrack.jpg](22-tam-whipcrack.jpg)

![23-tam-set-them-on.jpg](23-tam-set-them-on.jpg)

![24-tam-reel-in.jpg](24-tam-reel-in.jpg)

![25-tam-the-string.jpg](25-tam-the-string.jpg)

![26-tam-great-sketch.jpg](26-tam-great-sketch.jpg)

![27-tam-ram.jpg](27-tam-ram.jpg)

![28-tam-third-refused.jpg](28-tam-third-refused.jpg)

![29-tam-fan-out.jpg](29-tam-fan-out.jpg)

![30-tam-pounce.jpg](30-tam-pounce.jpg)

![31-tam-after-reload.jpg](31-tam-after-reload.jpg)

![32-tam-tamer-pack.jpg](32-tam-tamer-pack.jpg)

![33-tam-tamer-beast.jpg](33-tam-tamer-beast.jpg)

![34-tam-tamer-lash.jpg](34-tam-tamer-lash.jpg)

![35-tamph-phone-pack-1.jpg](35-tamph-phone-pack-1.jpg)

![36-tamph-phone-pack-2.jpg](36-tamph-phone-pack-2.jpg)

![37-tamph-phone-beast-1.jpg](37-tamph-phone-beast-1.jpg)

![38-tamph-phone-beast-2.jpg](38-tamph-phone-beast-2.jpg)

![39-tamph-phone-beast-3.jpg](39-tamph-phone-beast-3.jpg)

![40-tamph-phone-lash-1.jpg](40-tamph-phone-lash-1.jpg)

![41-tamph-phone-lash-2.jpg](41-tamph-phone-lash-2.jpg)

![42-tamph-phone-lash-5.jpg](42-tamph-phone-lash-5.jpg)


Ports: web 53247, api 53244, game 53245.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| stack start-up | 8.4 s |  |
| &nbsp;&nbsp;- browser start | 0.6 s |  |
| &nbsp;&nbsp;- web dev | 2.5 s |  |
| &nbsp;&nbsp;- containers | 4.3 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.8 s |  |
| &nbsp;&nbsp;- game start | 0.1 s |  |
| &nbsp;&nbsp;- api start | 0.3 s |  |
| teardown | 4.5 s |  |
| **total** | **304.9 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 107.6 s |  |
| flow | 291.7 s |  |
| **total** | **296.2 s** | |


## Drawn with the shipped rows

Taken beside this run by a temporary flow (not committed): The Lead dragged ([desktop](drawn-desk-lead.jpg), [phone](drawn-phone-lead.jpg)), and the great beast with Back to Back and the ram ([desktop, with the lane](drawn-desk-beast-ram.jpg), [phone](drawn-phone-beast.jpg)).
