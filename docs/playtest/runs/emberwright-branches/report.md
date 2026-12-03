# e2e flow `emberwright-branches`: passed

The Emberwright's branches: chosen, played, changed, borrowed from and kept over a reload.

Run 2026-12-03T21:21:41.674Z, 162 s, by `pnpm e2e emberwright-branches` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Level 14: the branches can be read, not chosen | ok | 5.1 s | three cards, no choice ([01](01-aria-branches-14.jpg)) |
| 2 | Level 15 by experience: The Kiln is chosen, free and away from the sage | ok | 9.9 s | Make The Kiln your main branch? · Cinderling, Crackle Glaze, Flame Wreath, Ember Step, Inkfall, Vent ([02](02-aria-branches-15.jpg) [03](03-aria-kiln-tree.jpg) [04](04-aria-kiln-card.jpg)) |
| 3 | The Kiln: every skill on the bar, used | ok | 11.2 s | cinderling, crackle_glaze, flamewreath, emberstep, inkfall, vent ([05](05-aria-cinderling.jpg) [06](06-aria-crackle-glaze.jpg) [07](07-aria-flamewreath.jpg) [08](08-aria-emberstep.jpg) [09](09-aria-inkfall.jpg) [10](10-aria-vent.jpg)) |
| 4 | Frost-Ink: chosen at the sage, free below level 20, six slots filled | ok | 20.1 s | Make Frost-Ink your main branch? 12 skill points come back from what closes. · Frost Shard, Hammer-Tap, Ice Lance, Frost Ward, Ember Bolt, Frost Rule ([11](11-aria-frost-ink-tree.jpg)) |
| 5 | Frost-Ink: every skill on the bar, used | ok | 14.4 s | frostshard, frost_rule, icelance, hammer_tap, frostward, emberbolt ([12](12-aria-frostshard.jpg) [13](13-aria-frost-rule.jpg) [14](14-aria-icelance.jpg) [15](15-aria-hammer-tap.jpg) [16](16-aria-frostward.jpg) [17](17-aria-emberbolt.jpg)) |
| 6 | Storm-Nib: chosen at the sage, free below level 20, six slots filled | ok | 19.6 s | Make Storm-Nib your main branch? 11 skill points come back from what closes. · Spark, Set the Nib, Back to the Nib, Chain Lightning, Ruled Bolt, Static Margin ([18](18-aria-storm-nib-tree.jpg)) |
| 7 | Storm-Nib: every skill on the bar, used | ok | 14.4 s | spark, set_nib, back_to_nib, chainlightning, ruled_bolt, stormring ([19](19-aria-spark.jpg) [20](20-aria-set-nib.jpg) [21](21-aria-back-to-nib.jpg) [22](22-aria-chainlightning.jpg) [23](23-aria-ruled-bolt.jpg) [24](24-aria-stormring.jpg)) |
| 8 | Level 30: Call the Storm, the ultimate of Storm-Nib | ok | 4.8 s | stormcall ([25](25-aria-stormcall.jpg)) |
| 9 | Back to Frost-Ink at the sage, now at a price; Deep Freeze | ok | 20.9 s | Make Frost-Ink your main branch? 13 skill points come back from what closes. It costs 90 gold. · 90 gold · deepfreeze · asked again after: Not while you are fighting. ([26](26-aria-deepfreeze.jpg)) |
| 10 | Two skills borrowed from The Kiln; a third is refused | ok | 33.3 s | Make The Kiln your second branch? · refused: Your second branch has no more places on the bar.  · Frost Shard, Flame Wreath, Frost Ward, Inkfall, Frost Rule, Deep Freeze ([27](27-aria-third-refused.jpg) [28](28-aria-flamewreath.jpg) [29](29-aria-inkfall.jpg)) |
| 11 | A reload keeps the branches, the points and the bar | ok | 5.1 s | Frost Shard, Flame Wreath, Frost Ward, Inkfall, Frost Rule, Deep Freeze ([30](30-aria-after-reload.jpg)) |
| 12 | The debug presets: a level 60 hero of each branch | ok | 2.6 s | emberwright-kiln: Cinderling, Flame Wreath, Crackle Glaze, Inkfall, Vent, Firestorm · emberwright-frost: Frost Shard, Ember Bolt, Ice Lance, Gale Step, Hammer-Tap, Deep Freeze · emberwright-storm: Spark, Set the Nib, Back to the Nib, Chain Lightning, Static Margin, Call the Storm ([31](31-aria-emberwright-kiln.jpg) [32](32-aria-emberwright-frost.jpg) [33](33-aria-emberwright-storm.jpg)) |

## Notes

- Browser errors (first 1): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-branches-14.jpg](01-aria-branches-14.jpg)

![02-aria-branches-15.jpg](02-aria-branches-15.jpg)

![03-aria-kiln-tree.jpg](03-aria-kiln-tree.jpg)

![04-aria-kiln-card.jpg](04-aria-kiln-card.jpg)

![05-aria-cinderling.jpg](05-aria-cinderling.jpg)

![06-aria-crackle-glaze.jpg](06-aria-crackle-glaze.jpg)

![07-aria-flamewreath.jpg](07-aria-flamewreath.jpg)

![08-aria-emberstep.jpg](08-aria-emberstep.jpg)

![09-aria-inkfall.jpg](09-aria-inkfall.jpg)

![10-aria-vent.jpg](10-aria-vent.jpg)

![11-aria-frost-ink-tree.jpg](11-aria-frost-ink-tree.jpg)

![12-aria-frostshard.jpg](12-aria-frostshard.jpg)

![13-aria-frost-rule.jpg](13-aria-frost-rule.jpg)

![14-aria-icelance.jpg](14-aria-icelance.jpg)

![15-aria-hammer-tap.jpg](15-aria-hammer-tap.jpg)

![16-aria-frostward.jpg](16-aria-frostward.jpg)

![17-aria-emberbolt.jpg](17-aria-emberbolt.jpg)

![18-aria-storm-nib-tree.jpg](18-aria-storm-nib-tree.jpg)

![19-aria-spark.jpg](19-aria-spark.jpg)

![20-aria-set-nib.jpg](20-aria-set-nib.jpg)

![21-aria-back-to-nib.jpg](21-aria-back-to-nib.jpg)

![22-aria-chainlightning.jpg](22-aria-chainlightning.jpg)

![23-aria-ruled-bolt.jpg](23-aria-ruled-bolt.jpg)

![24-aria-stormring.jpg](24-aria-stormring.jpg)

![25-aria-stormcall.jpg](25-aria-stormcall.jpg)

![26-aria-deepfreeze.jpg](26-aria-deepfreeze.jpg)

![27-aria-third-refused.jpg](27-aria-third-refused.jpg)

![28-aria-flamewreath.jpg](28-aria-flamewreath.jpg)

![29-aria-inkfall.jpg](29-aria-inkfall.jpg)

![30-aria-after-reload.jpg](30-aria-after-reload.jpg)

![31-aria-emberwright-kiln.jpg](31-aria-emberwright-kiln.jpg)

![32-aria-emberwright-frost.jpg](32-aria-emberwright-frost.jpg)

![33-aria-emberwright-storm.jpg](33-aria-emberwright-storm.jpg)


Ports: web 51269, api 51266, game 51267.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 5.5 s | ran pnpm generate |
| stack start-up | 7.2 s |  |
| &nbsp;&nbsp;- browser start | 0.4 s |  |
| &nbsp;&nbsp;- web dev | 0.4 s |  |
| &nbsp;&nbsp;- cargo build | 0.7 s |  |
| &nbsp;&nbsp;- containers | 1.1 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.2 s |  |
| &nbsp;&nbsp;- api start | 2.1 s |  |
| &nbsp;&nbsp;- game start | 2.9 s |  |
| teardown | 0.5 s |  |
| **total** | **175.0 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 4.6 s |  |
| flow | 161.6 s |  |
| **total** | **162.1 s** | |

