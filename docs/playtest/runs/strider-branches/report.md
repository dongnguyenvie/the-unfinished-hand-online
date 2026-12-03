# e2e flow `strider-branches`: passed

The Strider's branches: chosen, played, changed, borrowed from and kept over a reload.

Run 2026-12-03T22:36:09.451Z, 276 s, by `pnpm e2e strider-branches` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Level 14: the branches can be read, not chosen | ok | 59.9 s | three cards, no choice ([01](01-aria-branches-14.jpg)) |
| 2 | Level 15 by experience: The Needle is chosen, free and away from the sage | ok | 8.9 s | Make The Needle your main branch? · Twin Cut, Arrow Fan, Shadow Fang, Smoke Pouch, Hook and Line, Thread Through ([02](02-aria-branches-15.jpg) [03](03-aria-needle-tree.jpg) [04](04-aria-needle-card.jpg)) |
| 3 | The Needle: every skill on the bar, used | ok | 9.8 s | twincut, shadowfang, thread_through, grapple, smokepouch ([05](05-aria-twincut.jpg) [06](06-aria-shadowfang.jpg) [07](07-aria-thread-through.jpg) [08](08-aria-grapple.jpg) [09](09-aria-smokepouch.jpg)) |
| 4 | Wind-Bow: chosen at the sage, free below level 20, six slots filled | ok | 11.9 s | Make Wind-Bow your main branch? 11 skill points come back from what closes. · Quick Shot, Arrow Fan, Piercing Shot, Folded Arrow, Run the Wind, Longdraw ([10](10-aria-wind-bow-tree.jpg)) |
| 5 | Wind-Bow: every skill on the bar, used | ok | 41.4 s | quickshot, run_wind, folded_arrow, piercingshot, longdraw ([11](11-aria-quickshot.jpg) [12](12-aria-run-wind.jpg) [13](13-aria-folded-arrow.jpg) [14](14-aria-piercingshot.jpg) [15](15-aria-longdraw.jpg)) |
| 6 | The Bramble: chosen at the sage, free below level 20, six slots filled | ok | 12.9 s | Make The Bramble your main branch? 7 skill points come back from what closes. · Thorn Shot, Arrow Fan, Venom Burst, Snare Trap, Caltrops, Trip Cord ([16](16-aria-bramble-tree.jpg)) |
| 7 | The Bramble: every skill on the bar, used | ok | 9.6 s | thornshot, venomburst, snaretrap, caltrops, trip_cord ([17](17-aria-thornshot.jpg) [18](18-aria-venomburst.jpg) [19](19-aria-snaretrap.jpg) [20](20-aria-caltrops.jpg) [21](21-aria-trip-cord.jpg)) |
| 8 | Level 30: Dead End, the ultimate of The Bramble | ok | 6.9 s | dead_end ([22](22-aria-dead-end.jpg)) |
| 9 | Back to Wind-Bow at the sage, now at a price; Hundred Arrows | ok | 22.8 s | Make Wind-Bow your main branch? 18 skill points come back from what closes. It costs 90 gold. · 90 gold · hundredarrows ([23](23-aria-hundredarrows.jpg)) |
| 10 | Two skills borrowed from The Needle; a third is refused | ok | 44.6 s | Make The Needle your second branch? · refused: Your second branch has no more places on the bar.  · Quick Shot, Shadow Fang, Folded Arrow, Smoke Pouch, Longdraw, Hundred Arrows ([24](24-aria-third-refused.jpg) [25](25-aria-shadowfang.jpg) [26](26-aria-smokepouch.jpg)) |
| 11 | A reload keeps the branches, the points and the bar | ok | 43.2 s | Quick Shot, Shadow Fang, Folded Arrow, Smoke Pouch, Longdraw, Hundred Arrows ([27](27-aria-after-reload.jpg)) |
| 12 | The debug presets: a level 60 hero of each branch | ok | 4.2 s | strider-needle: Twin Cut, Shadow Fang, Thread Through, Smoke Pouch, Hunter’s Mark, Nightfall · strider-wind: Quick Shot, Folded Arrow, Run the Wind, Arrow Fan, Piercing Shot, Hundred Arrows · strider-bramble: Thorn Shot, Venom Burst, Snare Trap, Trip Cord, Rain of Arrows, Dead End ([28](28-aria-strider-needle.jpg) [29](29-aria-strider-wind.jpg) [30](30-aria-strider-bramble.jpg)) |

## Notes

- Browser errors (first 1): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-branches-14.jpg](01-aria-branches-14.jpg)

![02-aria-branches-15.jpg](02-aria-branches-15.jpg)

![03-aria-needle-tree.jpg](03-aria-needle-tree.jpg)

![04-aria-needle-card.jpg](04-aria-needle-card.jpg)

![05-aria-twincut.jpg](05-aria-twincut.jpg)

![06-aria-shadowfang.jpg](06-aria-shadowfang.jpg)

![07-aria-thread-through.jpg](07-aria-thread-through.jpg)

![08-aria-grapple.jpg](08-aria-grapple.jpg)

![09-aria-smokepouch.jpg](09-aria-smokepouch.jpg)

![10-aria-wind-bow-tree.jpg](10-aria-wind-bow-tree.jpg)

![11-aria-quickshot.jpg](11-aria-quickshot.jpg)

![12-aria-run-wind.jpg](12-aria-run-wind.jpg)

![13-aria-folded-arrow.jpg](13-aria-folded-arrow.jpg)

![14-aria-piercingshot.jpg](14-aria-piercingshot.jpg)

![15-aria-longdraw.jpg](15-aria-longdraw.jpg)

![16-aria-bramble-tree.jpg](16-aria-bramble-tree.jpg)

![17-aria-thornshot.jpg](17-aria-thornshot.jpg)

![18-aria-venomburst.jpg](18-aria-venomburst.jpg)

![19-aria-snaretrap.jpg](19-aria-snaretrap.jpg)

![20-aria-caltrops.jpg](20-aria-caltrops.jpg)

![21-aria-trip-cord.jpg](21-aria-trip-cord.jpg)

![22-aria-dead-end.jpg](22-aria-dead-end.jpg)

![23-aria-hundredarrows.jpg](23-aria-hundredarrows.jpg)

![24-aria-third-refused.jpg](24-aria-third-refused.jpg)

![25-aria-shadowfang.jpg](25-aria-shadowfang.jpg)

![26-aria-smokepouch.jpg](26-aria-smokepouch.jpg)

![27-aria-after-reload.jpg](27-aria-after-reload.jpg)

![28-aria-strider-needle.jpg](28-aria-strider-needle.jpg)

![29-aria-strider-wind.jpg](29-aria-strider-wind.jpg)

![30-aria-strider-bramble.jpg](30-aria-strider-bramble.jpg)


Ports: web 50829, api 50826, game 50827.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.1 s |  |
| stack start-up | 42.3 s |  |
| &nbsp;&nbsp;- browser start | 0.5 s |  |
| &nbsp;&nbsp;- web dev | 1.5 s |  |
| &nbsp;&nbsp;- containers | 4.1 s |  |
| &nbsp;&nbsp;- cargo build | 36.3 s |  |
| &nbsp;&nbsp;- migrate and seed | 4.5 s |  |
| &nbsp;&nbsp;- api start | 0.0 s |  |
| &nbsp;&nbsp;- game start | 0.1 s |  |
| teardown | 4.3 s |  |
| **total** | **323.1 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 59.3 s |  |
| flow | 276.1 s |  |
| **total** | **280.5 s** | |

