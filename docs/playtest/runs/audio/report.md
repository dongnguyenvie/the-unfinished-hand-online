# e2e flow `audio`: passed

The game sounds: title music, zone events, scapes and the sound settings, read through __debug.audio().

Run 2026-11-29T03:56:16.637Z, 101 s, by `pnpm e2e audio` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The title is silent until the first click, then plays soft music | ok | locked → running, scape title, peak 0.080 ([01](01-aria-title.jpg)) |
| 2 | Entering the game: button clicks, then the town’s scape | ok | ui:click×2; scape town:meadow ([02](02-aria-town.jpg)) |
| 3 | Walking makes footsteps; a sheet opens and closes with a sound | ok | step×5, ui:open×1, ui:close×1 |
| 4 | A fight: swing or skill, blows, the monster falls | ok | step×2, swing×2, damage×1, monster:died×1, pickup×2 ([03](03-aria-fight.jpg)) |
| 5 | A skill, an evade and a tonic each sound | ok | evade×1, drink×1, heal×1 |
| 6 | Kills bring a level 1 hero its level up, with the fanfare | ok | levelup×1 |
| 7 | Night falls and day breaks on the zone’s clock | ok | nightfall×1, daybreak×1 |
| 8 | Low health beats, death and respawn sound | ok | lowhealth×1, monster:strike×8, player:died×1, player:respawn×1 ([04](04-aria-dead.jpg)) |
| 9 | Travel to another zone, then into a dungeon with its darker scape | ok | travel×1, zone:enter×1; scape marsh → dg, peak 0.403 ([05](05-aria-dungeon.jpg)) |
| 10 | Settings: levels, mute and a hidden tab | ok | music 35%, interface 60%; muted is silent; a hidden tab drops every sound ([06](06-aria-settings.jpg)) |
| 11 | A reload keeps the settings; the labels in Vietnamese | ok | music 35, interface 60 after the reload; Vietnamese labels ([07](07-aria-settings-vi.jpg)) |
| 12 | A caster’s bolt plays its behaviour’s sound, not a swing | ok | skill×1 ([08](08-ember-bolt.jpg)) |

## Screenshots

![01-aria-title.jpg](01-aria-title.jpg)

![02-aria-town.jpg](02-aria-town.jpg)

![03-aria-fight.jpg](03-aria-fight.jpg)

![04-aria-dead.jpg](04-aria-dead.jpg)

![05-aria-dungeon.jpg](05-aria-dungeon.jpg)

![06-aria-settings.jpg](06-aria-settings.jpg)

![07-aria-settings-vi.jpg](07-aria-settings-vi.jpg)

![08-ember-bolt.jpg](08-ember-bolt.jpg)


Ports: web 64715, api 64712, game 64713.

