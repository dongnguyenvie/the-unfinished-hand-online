# e2e flow `player-menu`: FAILED

Left click targets a player and shows the hint, right click opens the menu, a right drag does not, the target frame button and a long press open it, and a click on a duel opponent attacks.

Run 2026-11-30T03:53:06.099Z, 18 s, by `pnpm e2e player-menu` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two heroes in Vietnamese in Hearthmere, B in view of A | ok | both in view |
| 2 | A left click on B targets them: no menu, the hint and the frame button show | ok | target only ([01](01-aria-targeted-no-menu.jpg)) |
| 3 | A right click (no drag) on B opens the menu | ok | menu open ([02](02-aria-menu-after-right-click.jpg)) |
| 4 | A right drag over B turns the camera and opens nothing | ok | orbit only |
| 5 | The target frame button opens the menu | ok | menu open from the frame ([03](03-aria-target-frame-button.jpg)) |
| 6 | A finger: a tap targets only, a long press opens the menu | ok | tap targets, long press opens ([04](04-aria-long-press.jpg)) |
| 7 | In a duel the left click on the opponent attacks, without a menu | **FAIL** | assertion failed: the menu opened during the duel ([05](05-bryn-failure.jpg) [06](06-aria-failure.jpg)) |

## Screenshots

![01-aria-targeted-no-menu.jpg](01-aria-targeted-no-menu.jpg)

![02-aria-menu-after-right-click.jpg](02-aria-menu-after-right-click.jpg)

![03-aria-target-frame-button.jpg](03-aria-target-frame-button.jpg)

![04-aria-long-press.jpg](04-aria-long-press.jpg)

![05-bryn-failure.jpg](05-bryn-failure.jpg)

![06-aria-failure.jpg](06-aria-failure.jpg)

## Log tail: api

```
[2m2026-11-30T03:53:14.628092Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mop[0m[32m: {"base":"amulet","equip":true,"ilvl":30,"op":"giveItem","rarity":3}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T03:53:14.628730Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mop[0m[32m: {"base":"ring","equip":true,"ilvl":30,"op":"giveItem","rarity":3}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T03:53:14.629323Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mop[0m[32m: {"gold":5000,"op":"setGold"}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T03:53:14.629854Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mop[0m[32m: {"op":"heal"}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T03:53:14.629937Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a95-d9d1-76a8-8d0b-370e71bc820a/preset/lvl30-geared, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T03:53:18.386713Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mop[0m[32m: {"op":"heal"}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T03:53:18.386713Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a95-c01d-70c7-8b9f-43df067a45ab, [1;32mop[0m[32m: {"op":"heal"}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T03:53:18.386788Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a95-d9d1-76a8-8d0b-370e71bc820a/op/heal, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T03:53:18.386795Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a95-c01d-70c7-8b9f-43df067a45ab/op/heal, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T03:53:18.389650Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mop[0m[32m: {"op":"teleport","x":-37,"z":-64}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T03:53:18.389704Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a95-d9d1-76a8-8d0b-370e71bc820a/op/teleport, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T03:53:18.391751Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a95-c01d-70c7-8b9f-43df067a45ab, [1;32mop[0m[32m: {"op":"teleport","x":-35,"z":-64}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T03:53:18.392027Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a95-c01d-70c7-8b9f-43df067a45ab/op/teleport, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171
```

## Log tail: game

```
[2m2026-11-30T03:53:14.625330Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: GiveItem { base: "hood", ilvl: Some(30), rarity: Some(3), equip: Some(true) }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:14.625864Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: GiveItem { base: "plating", ilvl: Some(30), rarity: Some(3), equip: Some(true) }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:14.626408Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: GiveItem { base: "gloves", ilvl: Some(30), rarity: Some(3), equip: Some(true) }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:14.626991Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: GiveItem { base: "breeches", ilvl: Some(30), rarity: Some(3), equip: Some(true) }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:14.627498Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: GiveItem { base: "boots", ilvl: Some(30), rarity: Some(3), equip: Some(true) }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:14.628182Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: GiveItem { base: "amulet", ilvl: Some(30), rarity: Some(3), equip: Some(true) }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:14.628860Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: GiveItem { base: "ring", ilvl: Some(30), rarity: Some(3), equip: Some(true) }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:14.629384Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: SetGold { gold: 5000 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:14.629889Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: Heal[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:18.386838Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: Heal[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:18.386917Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-c01d-70c7-8b9f-43df067a45ab, [1;32mdto[0m[32m: Heal[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:18.389752Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-d9d1-76a8-8d0b-370e71bc820a, [1;32mdto[0m[32m: Teleport { x: -37, z: -64 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T03:53:18.391778Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a95-c01d-70c7-8b9f-43df067a45ab, [1;32mdto[0m[32m: Teleport { x: -35, z: -64 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468
```


Ports: web 64452, api 64449, game 64450.

