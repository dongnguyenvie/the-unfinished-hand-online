# e2e flow `cutscenes`: passed

Cutscenes play their beats, hold the hero, and can be skipped.

Run 2026-11-29T01:47:39.328Z, 28 s, by `pnpm e2e cutscenes` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A new hero opens on Wet Ink: the HUD steps aside and the hero stands | ok | beat 1: “A pencil line draws itself across the cobbles. Then a shoulder, a hand, an eye: you.” ([01](01-aria-wet-ink-1.jpg)) |
| 2 | Space and Next pass the beats; then the hero walks | ok | walked 3.8 afterwards ([02](02-aria-wet-ink-bram.jpg)) |
| 3 | The Swept Step reveal runs on by itself, the camera on the step; Escape ends it | ok | passed by itself 3.5 s after the screenshot, then Escape ([05](05-aria-swept-step.jpg)) |
| 4 | In Vietnamese, ended by the Skip button | ok | “Một nét chì tự vạch ngang sân đá cuội. Rồi một bờ vai, một bàn tay, một con mắt: là bạn.” ([06](06-bich-wet-ink-vi.jpg)) |

## Screenshots

![01-aria-wet-ink-1.jpg](01-aria-wet-ink-1.jpg)

![02-aria-wet-ink-bram.jpg](02-aria-wet-ink-bram.jpg)

![05-aria-swept-step.jpg](05-aria-swept-step.jpg)

![06-bich-wet-ink-vi.jpg](06-bich-wet-ink-vi.jpg)


Ports: web 58373, api 58370, game 58371.

