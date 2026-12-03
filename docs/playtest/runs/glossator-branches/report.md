# e2e flow `glossator-branches`: passed

The Glossator's branches: chosen, played, changed, borrowed from and kept over a reload.

Run 2026-12-03T21:40:24.040Z, 118 s, by `pnpm e2e glossator-branches` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Level 14: the branches can be read, not chosen | ok | 5.1 s | three cards, no choice ([01](01-aria-branches-14.jpg)) |
| 2 | Level 15 by experience: Sketch-Guard is chosen, free and away from the sage | ok | 6.9 s | Make Sketch-Guard your main branch? 1 skill point comes back from what closes. · Flick of the Nib, Strikethrough, Draft: Swordsman, Rub Out, Draft: Archer, Form Up ([02](02-aria-branches-15.jpg) [03](03-aria-sketch-guard-tree.jpg)) |
| 3 | Sketch-Guard: every skill on the bar, used | ok | 9.5 s | inkflick, draft_sword, draft_archer, form_up, rub_out ([04](04-aria-inkflick.jpg) [05](05-aria-draft-sword.jpg) [06](06-aria-draft-archer.jpg) [07](07-aria-form-up.jpg) [08](08-aria-rub-out.jpg)) |
| 4 | Red-Pen: chosen at the sage, free below level 20, six slots filled | ok | 11.6 s | Make Red-Pen your main branch? 6 skill points come back from what closes. · Two Strokes, Strikethrough, Rubric, Hand It Back, Circle It, Redline ([09](09-aria-red-pen-tree.jpg)) |
| 5 | Red-Pen: every skill on the bar, used | ok | 10.8 s | nibstroke, rubric, circle, redline, hand_back, strikethrough ([10](10-aria-nibstroke.jpg) [11](11-aria-rubric.jpg) [12](12-aria-circle.jpg) [13](13-aria-redline.jpg) [14](14-aria-hand-back.jpg) [15](15-aria-strikethrough.jpg)) |
| 6 | Blank Page: chosen at the sage, free below level 20, six slots filled | ok | 11.2 s | Make Blank Page your main branch? 10 skill points come back from what closes. · Flick of the Nib, Strikethrough, Write a Word, Word of Mending, Stand By You, Read Aloud ([16](16-aria-blank-page-tree.jpg)) |
| 7 | Blank Page: every skill on the bar, used | ok | 8.3 s | write_word, word_mending, stet_other, read_aloud ([17](17-aria-write-word.jpg) [18](18-aria-word-mending.jpg) [19](19-aria-stet-other.jpg) [20](20-aria-read-aloud.jpg)) |
| 8 | Level 30: Palimpsest, the ultimate of Blank Page | ok | 3.9 s | palimpsest ([21](21-aria-palimpsest.jpg)) |
| 9 | Back to Sketch-Guard at the sage, now at a price; The First Draft | ok | 18.9 s | Make Sketch-Guard your main branch? 12 skill points come back from what closes. It costs 90 gold. · 90 gold · first_draft · asked again after: Not while you are fighting. ([22](22-aria-first-draft.jpg)) |
| 10 | Two skills borrowed from Red-Pen; a third is refused | ok | 23.1 s | Make Red-Pen your second branch? · refused: Your second branch has no more places on the bar.  · Flick of the Nib, Rubric, Draft: Archer, Circle It, Form Up, The First Draft ([23](23-aria-third-refused.jpg) [24](24-aria-rubric.jpg) [25](25-aria-circle.jpg)) |
| 11 | A reload keeps the branches, the points and the bar | ok | 5.7 s | Flick of the Nib, Rubric, Draft: Archer, Circle It, Form Up, The First Draft ([26](26-aria-after-reload.jpg)) |
| 12 | The debug presets: a level 60 Glossator of each branch | ok | 2.7 s | glossator-guard: Flick of the Nib, Draft: Swordsman, Draft: Archer, Rub Out, Form Up, The First Draft · glossator-red: Two Strokes, Rubric, Circle It, Hand It Back, Strikethrough, The Red Pen · glossator-blank: Flick of the Nib, Write a Word, Word of Mending, Stand By You, Read Aloud, Palimpsest ([27](27-aria-glossator-guard.jpg) [28](28-aria-glossator-red.jpg) [29](29-aria-glossator-blank.jpg)) |

## Notes

- Browser errors (first 1): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-branches-14.jpg](01-aria-branches-14.jpg)

![02-aria-branches-15.jpg](02-aria-branches-15.jpg)

![03-aria-sketch-guard-tree.jpg](03-aria-sketch-guard-tree.jpg)

![04-aria-inkflick.jpg](04-aria-inkflick.jpg)

![05-aria-draft-sword.jpg](05-aria-draft-sword.jpg)

![06-aria-draft-archer.jpg](06-aria-draft-archer.jpg)

![07-aria-form-up.jpg](07-aria-form-up.jpg)

![08-aria-rub-out.jpg](08-aria-rub-out.jpg)

![09-aria-red-pen-tree.jpg](09-aria-red-pen-tree.jpg)

![10-aria-nibstroke.jpg](10-aria-nibstroke.jpg)

![11-aria-rubric.jpg](11-aria-rubric.jpg)

![12-aria-circle.jpg](12-aria-circle.jpg)

![13-aria-redline.jpg](13-aria-redline.jpg)

![14-aria-hand-back.jpg](14-aria-hand-back.jpg)

![15-aria-strikethrough.jpg](15-aria-strikethrough.jpg)

![16-aria-blank-page-tree.jpg](16-aria-blank-page-tree.jpg)

![17-aria-write-word.jpg](17-aria-write-word.jpg)

![18-aria-word-mending.jpg](18-aria-word-mending.jpg)

![19-aria-stet-other.jpg](19-aria-stet-other.jpg)

![20-aria-read-aloud.jpg](20-aria-read-aloud.jpg)

![21-aria-palimpsest.jpg](21-aria-palimpsest.jpg)

![22-aria-first-draft.jpg](22-aria-first-draft.jpg)

![23-aria-third-refused.jpg](23-aria-third-refused.jpg)

![24-aria-rubric.jpg](24-aria-rubric.jpg)

![25-aria-circle.jpg](25-aria-circle.jpg)

![26-aria-after-reload.jpg](26-aria-after-reload.jpg)

![27-aria-glossator-guard.jpg](27-aria-glossator-guard.jpg)

![28-aria-glossator-red.jpg](28-aria-glossator-red.jpg)

![29-aria-glossator-blank.jpg](29-aria-glossator-blank.jpg)


Ports: web 49557, api 49554, game 49555.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| stack start-up | 3.1 s |  |
| &nbsp;&nbsp;- browser start | 0.4 s |  |
| &nbsp;&nbsp;- web dev | 0.6 s |  |
| &nbsp;&nbsp;- containers | 1.2 s |  |
| &nbsp;&nbsp;- migrate and seed | 1.7 s |  |
| &nbsp;&nbsp;- game start | 0.1 s |  |
| &nbsp;&nbsp;- api start | 0.2 s |  |
| teardown | 0.6 s |  |
| **total** | **121.4 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 4.6 s |  |
| flow | 117.6 s |  |
| **total** | **118.2 s** | |

