# e2e flow `strider-branches`: passed

The Strider's branches: chosen, played, changed, borrowed from and kept over a reload.

Run 2026-12-03T20:52:17.133Z, 258 s, by `pnpm e2e strider-branches` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Level 14: the branches can be read, not chosen | ok | 61.1 s | three cards, no choice ([01](01-aria-branches-14.jpg)) |
| 2 | Level 15 by experience: The Bramble is chosen, free and away from the sage | ok | 7.2 s | Make The Bramble your main branch? · Thorn Shot, Arrow Fan, Venom Burst, Snare Trap, Caltrops, Trip Cord ([02](02-aria-branches-15.jpg) [03](03-aria-bramble-tree.jpg) [04](04-aria-bramble-node.jpg)) |
| 3 | The Bramble: every skill on the bar, used | ok | 9.7 s | thornshot, venomburst, snaretrap, caltrops, trip_cord ([05](05-aria-thornshot.jpg) [06](06-aria-venomburst.jpg) [07](07-aria-snaretrap.jpg) [08](08-aria-caltrops.jpg) [09](09-aria-trip-cord.jpg)) |
| 4 | The Needle: chosen at the sage, free below level 20, six slots filled | ok | 15.0 s | Make The Needle your main branch? 10 skill points come back from what closes. · Twin Cut, Arrow Fan, Shadow Fang, Smoke Pouch, Hook and Line, Thread Through ([10](10-aria-needle-tree.jpg)) |
| 5 | The Needle: every skill on the bar, used | ok | 9.2 s | twincut, shadowfang, thread_through, grapple, smokepouch ([11](11-aria-twincut.jpg) [12](12-aria-shadowfang.jpg) [13](13-aria-thread-through.jpg) [14](14-aria-grapple.jpg) [15](15-aria-smokepouch.jpg)) |
| 6 | Wind-Bow: chosen at the sage, free below level 20, six slots filled | ok | 11.8 s | Make Wind-Bow your main branch? 11 skill points come back from what closes. · Quick Shot, Arrow Fan, Piercing Shot, Folded Arrow, Run the Wind, Longdraw ([16](16-aria-wind-bow-tree.jpg)) |
| 7 | Wind-Bow: every skill on the bar, used | ok | 41.9 s | quickshot, run_wind, folded_arrow, piercingshot, longdraw ([17](17-aria-quickshot.jpg) [18](18-aria-run-wind.jpg) [19](19-aria-folded-arrow.jpg) [20](20-aria-piercingshot.jpg) [21](21-aria-longdraw.jpg)) |
| 8 | Level 30: Hundred Arrows, an ultimate | ok | 10.6 s | hundredarrows ([22](22-aria-hundredarrows.jpg)) |
| 9 | Back to The Needle at the sage, now at a price; Nightfall | ok | 16.5 s | Make The Needle your main branch? 11 skill points come back from what closes. It costs 90 gold. · 90 gold · nightfall · asked again after: Not while you are fighting. ([23](23-aria-nightfall.jpg)) |
| 10 | Two skills borrowed from The Bramble; a third is refused | ok | 26.6 s | Make The Bramble your second branch? · refused: Your second branch has no more places on the bar.  · Twin Cut, Venom Burst, Smoke Pouch, Snare Trap, Thread Through, Nightfall ([24](24-aria-third-refused.jpg) [25](25-aria-venomburst.jpg) [26](26-aria-snaretrap.jpg)) |
| 11 | A reload keeps the branches, the points and the bar | ok | 45.3 s | Twin Cut, Venom Burst, Smoke Pouch, Snare Trap, Thread Through, Nightfall ([27](27-aria-after-reload.jpg)) |
| 12 | The debug presets: a level 60 hero of each branch | ok | 2.9 s | strider-needle: Twin Cut, Shadow Fang, Thread Through, Smoke Pouch, Hunter’s Mark, Nightfall · strider-wind: Quick Shot, Folded Arrow, Run the Wind, Arrow Fan, Piercing Shot, Hundred Arrows · strider-bramble: Thorn Shot, Venom Burst, Snare Trap, Trip Cord, Rain of Arrows, Dead End ([28](28-aria-strider-needle.jpg) [29](29-aria-strider-wind.jpg) [30](30-aria-strider-bramble.jpg)) |

## Notes

- Browser errors (first 1): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-branches-14.jpg](01-aria-branches-14.jpg)

![02-aria-branches-15.jpg](02-aria-branches-15.jpg)

![03-aria-bramble-tree.jpg](03-aria-bramble-tree.jpg)

![04-aria-bramble-node.jpg](04-aria-bramble-node.jpg)

![05-aria-thornshot.jpg](05-aria-thornshot.jpg)

![06-aria-venomburst.jpg](06-aria-venomburst.jpg)

![07-aria-snaretrap.jpg](07-aria-snaretrap.jpg)

![08-aria-caltrops.jpg](08-aria-caltrops.jpg)

![09-aria-trip-cord.jpg](09-aria-trip-cord.jpg)

![10-aria-needle-tree.jpg](10-aria-needle-tree.jpg)

![11-aria-twincut.jpg](11-aria-twincut.jpg)

![12-aria-shadowfang.jpg](12-aria-shadowfang.jpg)

![13-aria-thread-through.jpg](13-aria-thread-through.jpg)

![14-aria-grapple.jpg](14-aria-grapple.jpg)

![15-aria-smokepouch.jpg](15-aria-smokepouch.jpg)

![16-aria-wind-bow-tree.jpg](16-aria-wind-bow-tree.jpg)

![17-aria-quickshot.jpg](17-aria-quickshot.jpg)

![18-aria-run-wind.jpg](18-aria-run-wind.jpg)

![19-aria-folded-arrow.jpg](19-aria-folded-arrow.jpg)

![20-aria-piercingshot.jpg](20-aria-piercingshot.jpg)

![21-aria-longdraw.jpg](21-aria-longdraw.jpg)

![22-aria-hundredarrows.jpg](22-aria-hundredarrows.jpg)

![23-aria-nightfall.jpg](23-aria-nightfall.jpg)

![24-aria-third-refused.jpg](24-aria-third-refused.jpg)

![25-aria-venomburst.jpg](25-aria-venomburst.jpg)

![26-aria-snaretrap.jpg](26-aria-snaretrap.jpg)

![27-aria-after-reload.jpg](27-aria-after-reload.jpg)

![28-aria-strider-needle.jpg](28-aria-strider-needle.jpg)

![29-aria-strider-wind.jpg](29-aria-strider-wind.jpg)

![30-aria-strider-bramble.jpg](30-aria-strider-bramble.jpg)


Ports: web 55286, api 55283, game 55284.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| stack start-up | 8.6 s |  |
| &nbsp;&nbsp;- browser start | 0.5 s |  |
| &nbsp;&nbsp;- web dev | 1.4 s |  |
| &nbsp;&nbsp;- containers | 4.2 s |  |
| &nbsp;&nbsp;- migrate and seed | 4.0 s |  |
| &nbsp;&nbsp;- game start | 0.1 s |  |
| &nbsp;&nbsp;- api start | 0.5 s |  |
| teardown | 4.0 s |  |
| **total** | **270.6 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 60.4 s |  |
| flow | 257.8 s |  |
| **total** | **261.7 s** | |

