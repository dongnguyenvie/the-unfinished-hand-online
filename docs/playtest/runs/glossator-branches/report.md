# e2e flow `glossator-branches`: passed

The Glossator's branches: chosen, played, changed, borrowed from and kept over a reload.

Run 2026-12-03T22:06:42.197Z, 148 s, by `pnpm e2e glossator-branches` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Level 14: the branches can be read, not chosen | ok | 5.9 s | three cards, no choice ([01](01-aria-branches-14.jpg)) |
| 2 | Level 15 by experience: Sketch-Guard is chosen, free and away from the sage | ok | 7.2 s | Make Sketch-Guard your main branch? 1 skill point comes back from what closes. · Flick of the Nib, Strikethrough, Draft: Swordsman, Rub Out, Draft: Archer, Form Up ([02](02-aria-branches-15.jpg) [03](03-aria-sketch-guard-tree.jpg) [04](04-aria-sketch-guard-card.jpg)) |
| 3 | Sketch-Guard: every skill on the bar, used | ok | 13.3 s | inkflick, draft_sword, draft_archer, form_up, rub_out ([05](05-aria-inkflick.jpg) [06](06-aria-draft-sword.jpg) [07](07-aria-draft-archer.jpg) [08](08-aria-form-up.jpg) [09](09-aria-rub-out.jpg)) |
| 4 | Red-Pen: chosen at the sage, free below level 20, six slots filled | ok | 11.3 s | Make Red-Pen your main branch? 6 skill points come back from what closes. · Two Strokes, Strikethrough, Rubric, Hand It Back, Circle It, Redline ([10](10-aria-red-pen-tree.jpg)) |
| 5 | Red-Pen: every skill on the bar, used | ok | 11.4 s | nibstroke, rubric, circle, redline, hand_back, strikethrough ([11](11-aria-nibstroke.jpg) [12](12-aria-rubric.jpg) [13](13-aria-circle.jpg) [14](14-aria-redline.jpg) [15](15-aria-hand-back.jpg) [16](16-aria-strikethrough.jpg)) |
| 6 | Blank Page: chosen at the sage, free below level 20, six slots filled | ok | 11.1 s | Make Blank Page your main branch? 10 skill points come back from what closes. · Flick of the Nib, Strikethrough, Write a Word, Word of Mending, Stand By You, Read Aloud ([17](17-aria-blank-page-tree.jpg)) |
| 7 | Blank Page: every skill on the bar, used | ok | 12.0 s | write_word, word_mending, stet_other, read_aloud ([18](18-aria-write-word.jpg) [19](19-aria-word-mending.jpg) [20](20-aria-stet-other.jpg) [21](21-aria-read-aloud.jpg)) |
| 8 | Level 30: Palimpsest, the ultimate of Blank Page | ok | 3.9 s | palimpsest ([22](22-aria-palimpsest.jpg)) |
| 9 | Back to Red-Pen at the sage, now at a price; The Red Pen | ok | 19.5 s | Make Red-Pen your main branch? 11 skill points come back from what closes. It costs 90 gold. · 90 gold · redpen · asked again after: Not while you are fighting. ([23](23-aria-redpen.jpg)) |
| 10 | Two skills borrowed from Sketch-Guard; a third is refused | ok | 43.4 s | Make Sketch-Guard your second branch? · refused: Your second branch has no more places on the bar.  · Two Strokes, Draft: Swordsman, Hand It Back, Rub Out, Rubric, The Red Pen ([24](24-aria-third-refused.jpg) [25](25-aria-draft-sword.jpg) [26](26-aria-rub-out.jpg)) |
| 11 | A reload keeps the branches, the points and the bar | ok | 6.2 s | Two Strokes, Draft: Swordsman, Hand It Back, Rub Out, Rubric, The Red Pen ([27](27-aria-after-reload.jpg)) |
| 12 | The debug presets: a level 60 hero of each branch | ok | 2.8 s | glossator-guard: Flick of the Nib, Draft: Swordsman, Draft: Archer, Rub Out, Form Up, The First Draft · glossator-red: Two Strokes, Rubric, Circle It, Hand It Back, Strikethrough, The Red Pen · glossator-blank: Flick of the Nib, Write a Word, Word of Mending, Stand By You, Read Aloud, Palimpsest ([28](28-aria-glossator-guard.jpg) [29](29-aria-glossator-red.jpg) [30](30-aria-glossator-blank.jpg)) |

## Notes

- Browser errors (first 1): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-branches-14.jpg](01-aria-branches-14.jpg)

![02-aria-branches-15.jpg](02-aria-branches-15.jpg)

![03-aria-sketch-guard-tree.jpg](03-aria-sketch-guard-tree.jpg)

![04-aria-sketch-guard-card.jpg](04-aria-sketch-guard-card.jpg)

![05-aria-inkflick.jpg](05-aria-inkflick.jpg)

![06-aria-draft-sword.jpg](06-aria-draft-sword.jpg)

![07-aria-draft-archer.jpg](07-aria-draft-archer.jpg)

![08-aria-form-up.jpg](08-aria-form-up.jpg)

![09-aria-rub-out.jpg](09-aria-rub-out.jpg)

![10-aria-red-pen-tree.jpg](10-aria-red-pen-tree.jpg)

![11-aria-nibstroke.jpg](11-aria-nibstroke.jpg)

![12-aria-rubric.jpg](12-aria-rubric.jpg)

![13-aria-circle.jpg](13-aria-circle.jpg)

![14-aria-redline.jpg](14-aria-redline.jpg)

![15-aria-hand-back.jpg](15-aria-hand-back.jpg)

![16-aria-strikethrough.jpg](16-aria-strikethrough.jpg)

![17-aria-blank-page-tree.jpg](17-aria-blank-page-tree.jpg)

![18-aria-write-word.jpg](18-aria-write-word.jpg)

![19-aria-word-mending.jpg](19-aria-word-mending.jpg)

![20-aria-stet-other.jpg](20-aria-stet-other.jpg)

![21-aria-read-aloud.jpg](21-aria-read-aloud.jpg)

![22-aria-palimpsest.jpg](22-aria-palimpsest.jpg)

![23-aria-redpen.jpg](23-aria-redpen.jpg)

![24-aria-third-refused.jpg](24-aria-third-refused.jpg)

![25-aria-draft-sword.jpg](25-aria-draft-sword.jpg)

![26-aria-rub-out.jpg](26-aria-rub-out.jpg)

![27-aria-after-reload.jpg](27-aria-after-reload.jpg)

![28-aria-glossator-guard.jpg](28-aria-glossator-guard.jpg)

![29-aria-glossator-red.jpg](29-aria-glossator-red.jpg)

![30-aria-glossator-blank.jpg](30-aria-glossator-blank.jpg)


Ports: web 50011, api 50008, game 50009.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.0 s |  |
| stack start-up | 14.1 s |  |
| &nbsp;&nbsp;- browser start | 0.7 s |  |
| &nbsp;&nbsp;- web dev | 0.7 s |  |
| &nbsp;&nbsp;- containers | 1.3 s |  |
| &nbsp;&nbsp;- cargo build | 9.4 s |  |
| &nbsp;&nbsp;- migrate and seed | 2.8 s |  |
| &nbsp;&nbsp;- api start | 1.3 s |  |
| &nbsp;&nbsp;- game start | 1.9 s |  |
| teardown | 0.6 s |  |
| **total** | **162.9 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 5.4 s |  |
| flow | 148.0 s |  |
| **total** | **148.6 s** | |

