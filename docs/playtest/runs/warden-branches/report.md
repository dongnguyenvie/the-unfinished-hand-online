# e2e flow `warden-branches`: passed

The Warden's branches: chosen, played, changed, borrowed from and kept over a reload.

Run 2026-12-03T17:52:24.368Z, 112 s, by `pnpm e2e warden-branches` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Level 14: the branches can be read, not chosen | ok | 5.1 s | three cards, no choice ([01](01-aria-branches-14.jpg)) |
| 2 | Level 15 by experience: the Wall is chosen, free and away from the sage | ok | 6.5 s | Make The Wall your main branch? · Shield Bash, Cleave, Shield Wall, Keep the Door, Rallying Cry, Earthsplitter ([02](02-aria-branches-15.jpg) [03](03-aria-wall-tree.jpg) [04](04-aria-wall-keep-door.jpg)) |
| 3 | The Wall: every skill on the bar, used | ok | 9.5 s | bash, rally, shieldwall, earthsplitter, keep_door ([05](05-aria-bash.jpg) [06](06-aria-rally.jpg) [07](07-aria-shieldwall.jpg) [08](08-aria-earthsplitter.jpg) [09](09-aria-keep-door.jpg)) |
| 4 | Debt Ledger: chosen at the sage, free below level 20, six slots filled | ok | 11.3 s | Make Debt Ledger your main branch? 9 skill points come back from what closes. · Write It Down, Cleave, Reaping, Whirl, Call It In, Leap ([10](10-aria-debt-ledger-tree.jpg)) |
| 5 | Debt Ledger: every skill on the bar, used | ok | 9.0 s | debt_cut, reaping, call_in, leap, whirl ([11](11-aria-debt-cut.jpg) [12](12-aria-reaping.jpg) [13](13-aria-call-in.jpg) [14](14-aria-leap.jpg) [15](15-aria-whirl.jpg)) |
| 6 | Cinder Oath: chosen at the sage, free below level 20, six slots filled | ok | 11.9 s | Make Cinder Oath your main branch? 8 skill points come back from what closes. · Cinder Stroke, Cleave, Pyre Line, Take Up the Fire, Gather the Line, Hearthfire Brand ([16](16-aria-cinder-oath-tree.jpg)) |
| 7 | Cinder Oath: every skill on the bar, used | ok | 9.0 s | cinderstroke, pyreline, hauling, take_fire, brand ([17](17-aria-cinderstroke.jpg) [18](18-aria-pyreline.jpg) [19](19-aria-hauling.jpg) [20](20-aria-take-fire.jpg) [21](21-aria-brand.jpg)) |
| 8 | Level 30: Avalanche, the ultimate of the Cinder Oath | ok | 4.1 s | avalanche ([22](22-aria-avalanche.jpg)) |
| 9 | Back to the Debt Ledger at the sage, now at a price; Page-Ripper | ok | 15.5 s | Make Debt Ledger your main branch? 14 skill points come back from what closes. It costs 90 gold. · 90 gold · page_ripper ([23](23-aria-page-ripper.jpg)) |
| 10 | Two skills borrowed from the Wall; a third is refused | ok | 22.9 s | Make The Wall your second branch? · refused: Your second branch has no more places on the bar.  · Write It Down, Shield Wall, Whirl, Earthsplitter, Page-Ripper, Reaping ([24](24-aria-third-refused.jpg) [25](25-aria-shieldwall.jpg) [26](26-aria-earthsplitter.jpg)) |
| 11 | A reload keeps the branches, the points and the bar | ok | 5.1 s | Write It Down, Shield Wall, Whirl, Earthsplitter, Page-Ripper, Reaping ([27](27-aria-after-reload.jpg)) |
| 12 | The debug presets: a level 60 Warden of each branch | ok | 2.7 s | warden-wall: Shield Bash, Earthsplitter, Keep the Door, Shield Wall, Rallying Cry, Last Stand · warden-ledger: Write It Down, Reaping, Whirl, Call It In, Leap, Page-Ripper · warden-cinder: Cinder Stroke, Pyre Line, Gather the Line, Take Up the Fire, Hearthfire Brand, Avalanche ([28](28-aria-warden-wall.jpg) [29](29-aria-warden-ledger.jpg) [30](30-aria-warden-cinder.jpg)) |

## Notes

- Browser errors (first 1): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-branches-14.jpg](01-aria-branches-14.jpg)

![02-aria-branches-15.jpg](02-aria-branches-15.jpg)

![03-aria-wall-tree.jpg](03-aria-wall-tree.jpg)

![04-aria-wall-keep-door.jpg](04-aria-wall-keep-door.jpg)

![05-aria-bash.jpg](05-aria-bash.jpg)

![06-aria-rally.jpg](06-aria-rally.jpg)

![07-aria-shieldwall.jpg](07-aria-shieldwall.jpg)

![08-aria-earthsplitter.jpg](08-aria-earthsplitter.jpg)

![09-aria-keep-door.jpg](09-aria-keep-door.jpg)

![10-aria-debt-ledger-tree.jpg](10-aria-debt-ledger-tree.jpg)

![11-aria-debt-cut.jpg](11-aria-debt-cut.jpg)

![12-aria-reaping.jpg](12-aria-reaping.jpg)

![13-aria-call-in.jpg](13-aria-call-in.jpg)

![14-aria-leap.jpg](14-aria-leap.jpg)

![15-aria-whirl.jpg](15-aria-whirl.jpg)

![16-aria-cinder-oath-tree.jpg](16-aria-cinder-oath-tree.jpg)

![17-aria-cinderstroke.jpg](17-aria-cinderstroke.jpg)

![18-aria-pyreline.jpg](18-aria-pyreline.jpg)

![19-aria-hauling.jpg](19-aria-hauling.jpg)

![20-aria-take-fire.jpg](20-aria-take-fire.jpg)

![21-aria-brand.jpg](21-aria-brand.jpg)

![22-aria-avalanche.jpg](22-aria-avalanche.jpg)

![23-aria-page-ripper.jpg](23-aria-page-ripper.jpg)

![24-aria-third-refused.jpg](24-aria-third-refused.jpg)

![25-aria-shieldwall.jpg](25-aria-shieldwall.jpg)

![26-aria-earthsplitter.jpg](26-aria-earthsplitter.jpg)

![27-aria-after-reload.jpg](27-aria-after-reload.jpg)

![28-aria-warden-wall.jpg](28-aria-warden-wall.jpg)

![29-aria-warden-ledger.jpg](29-aria-warden-ledger.jpg)

![30-aria-warden-cinder.jpg](30-aria-warden-cinder.jpg)


Ports: web 59166, api 59163, game 59164.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.0 s |  |
| stack start-up | 8.7 s |  |
| &nbsp;&nbsp;- browser start | 0.5 s |  |
| &nbsp;&nbsp;- web dev | 0.5 s |  |
| &nbsp;&nbsp;- cargo build | 0.6 s |  |
| &nbsp;&nbsp;- containers | 1.2 s |  |
| &nbsp;&nbsp;- migrate and seed | 4.1 s |  |
| &nbsp;&nbsp;- api start | 2.3 s |  |
| &nbsp;&nbsp;- game start | 3.4 s |  |
| teardown | 0.5 s |  |
| **total** | **121.8 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 4.6 s |  |
| flow | 112.4 s |  |
| **total** | **112.9 s** | |

