# e2e flow `audio`: passed with gaps

The game sounds: title music, zone events, scapes and the sound settings, read through __debug.audio().

Run 2026-11-29T05:31:14.380Z, 348 s, by `pnpm e2e audio` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The title is silent until the first click, then plays soft music | ok | locked → running, scape title, peak 0.090 ([01](01-aria-title.jpg)) |
| 2 | Entering the game: button clicks, then the town’s scape | ok | ui:click×2; scape town:meadow ([02](02-aria-town.jpg)) |
| 3 | Walking makes footsteps; a sheet opens and closes with a sound | ok | step×5, ui:open×1, ui:close×1 |
| 4 | A fight: swing or skill, blows, the monster falls | ok | step×2, swing×2, skill×2, skill:strike×2, resource:gain:warden×2, damage×1, hit:warden×1, monster:died×1, blast×1, pickup×2 ([03](03-aria-fight.jpg)) |
| 5 | A skill, an evade and a tonic each sound | ok | evade×1, drink×1, heal×1 |
| 6 | Experience from the debug kit levels the hero up, with the fanfare | ok | level 7; levelup×1, levelup:warden×1 |
| 7 | Warden: not enough rage, then a builder, its blow and the rage it gains | ok | swing×1, skill:strike×1, hit:warden×1, resource:gain:warden×1 |
| 8 | Night falls and day breaks on the zone’s clock | ok | nightfall×1, daybreak×1 |
| 9 | Low health beats, death and respawn sound | ok | lowhealth×2, monster:strike×8, player:died×1, player:respawn×1 ([04](04-aria-dead.jpg)) |
| 10 | Travel to another zone, then into a dungeon with its darker scape | ok | travel×1, zone:enter×1; scape marsh → dg, peak 0.359 ([05](05-aria-dungeon.jpg)) |
| 11 | Settings: levels, mute and a hidden tab | ok | music 35%, interface 60%; muted is silent; a hidden tab drops every sound ([06](06-aria-settings.jpg)) |
| 12 | A reload keeps the settings; the labels in Vietnamese | ok | music 35, interface 60 after the reload; Vietnamese labels ([07](07-aria-settings-vi.jpg)) |
| 13 | A caster’s bolt plays its behaviour’s sound, not a swing | ok | skill×2, bolt:hit×1 ([08](08-ember-bolt.jpg)) |
| 14 | Emberwright: its blow, mana run dry, then full again | ok | skill:spark×1, hit:emberwright×1; empty, then resource:gain:emberwright×6, resource:full:emberwright×1 |
| 15 | Strider: arrows and their blows | ok | skill:arrowfan×1 |
| 16 | Cyborg and Glossator: their blows and a channelled beam | ok | skill:attentionbeam×1, channel:cyborg×1; skill:strikethrough×1, channel:glossator×1 |
| 17 | Tamer: a companion is sketched, attacks, is hurt and is ordered | ok | hit:tamer×1, pet:attack×1, pet:hurt×1, pet:command×1 ([09](09-tamsin-companion.jpg)) |
| 18 | The six monster families each have their own aggro, attack and death | ok | scrawlhorn:aggro×2, scrawlhorn:attack×1, scrawlhorn:death×1; wickmoth:aggro×1, wickmoth:attack×1, wickmoth:death×1; needlewife:aggro×1, needlewife:attack×2, needlewife:death×1; rubworm:aggro×1, rubworm:attack×1, rubworm:death×1; midge:aggro×1, midge:attack×1, midge:death×1; mantlet:aggro×1, mantlet:attack×2, mantlet:death×1 ([10](10-kite-family.jpg)) |
| 19 | A shot landing and a blow on a shield | **gap** | not heard in 25 s: guard |
| 20 | Other monsters: specials, shots, clouds, charges, slams and a shield | ok | monster:alert×8, monster:special×37, monster:shot×23, hazard:cloud×5, charge:dust×27, slam×94, shot:hit×16, guard×0 |
| 21 | A boss: spawn, war cry, its theme, attacks, phases and its fall | ok | boss:spawn×1, boss:aggro×1, boss:attack×2, boss:phase×3, boss:death×1, worldboss:slain×1; scape boss:world → meadow ([11](11-kite-boss.jpg)) |
| 22 | A dungeon boss has the indoor theme and clears the dungeon; great drops | ok | boss:aggro×1, boss:death×1, dungeon:cleared×1; item:legendary×2, item:unique×0 after 1 bosses ([12](12-kite-dungeon-boss.jpg)) |
| 23 | A rift opens with its own rush and pulse | ok | rift:enter×1; scape rf |
| 24 | A new hero: the cutscene’s stings and a line of dialogue | ok | cutscene:start×1, cutscene:beat×1, cutscene:end×1, dialog:blip×4 ([13](13-cael-cutscene.jpg)) |
| 25 | A quest accepted at its giver, played through and completed | ok | quest:accept×1, quest:progress×7, quest:step×3, quest:ready×0, quest:complete×1 ([17](17-cael-quest.jpg)) |
| 26 | A refused PK switch is denied | ok | deny×1 |
| 27 | A duel: the invite, the countdown, the start and the end | ok | A duel:countdown×1, duel:fight×1, duel:won×1; B duel:invite×1, duel:lost×1 ([20](20-dara-duel.jpg)) |
| 28 | PK: the channel, the flag, the orange and red name, a murder and a vendetta | ok | killer pk:channel×1, pk:flag×1, pk:aggressor×1, pk:murder×1, pk:red×1, pk:vendetta×1; victim pk:slain×1 ([21](21-dara-red-name.jpg)) |
| 29 | The market: a listing, a sale, the mail arriving and taken | ok | seller market:list×1, market:sale×1, mail:take×1; buyer market:buy×1, mail:arrive×1 ([22](22-sela-sale.jpg)) |
| 30 | The first part’s other rows: vendor coins, a new land and a site | ok | trade×1, land×1, found×1, site:enter×1 |
| 31 | The world boss’s fall | **gap** | not heard in 15 s: event:won |
| 32 | The world boss: the warning horn, the event, its cue and its theme | ok | worldboss:warn×1, boss:aggro×1, boss:spawn×1, event:start×1, cue:inkwell_theme×1, boss:death×1, worldboss:slain×1, event:won×0 ([23](23-wren-world-boss.jpg)) |

## Screenshots

![01-aria-title.jpg](01-aria-title.jpg)

![02-aria-town.jpg](02-aria-town.jpg)

![03-aria-fight.jpg](03-aria-fight.jpg)

![04-aria-dead.jpg](04-aria-dead.jpg)

![05-aria-dungeon.jpg](05-aria-dungeon.jpg)

![06-aria-settings.jpg](06-aria-settings.jpg)

![07-aria-settings-vi.jpg](07-aria-settings-vi.jpg)

![08-ember-bolt.jpg](08-ember-bolt.jpg)

![09-tamsin-companion.jpg](09-tamsin-companion.jpg)

![10-kite-family.jpg](10-kite-family.jpg)

![11-kite-boss.jpg](11-kite-boss.jpg)

![12-kite-dungeon-boss.jpg](12-kite-dungeon-boss.jpg)

![13-cael-cutscene.jpg](13-cael-cutscene.jpg)

![17-cael-quest.jpg](17-cael-quest.jpg)

![20-dara-duel.jpg](20-dara-duel.jpg)

![21-dara-red-name.jpg](21-dara-red-name.jpg)

![22-sela-sale.jpg](22-sela-sale.jpg)

![23-wren-world-boss.jpg](23-wren-world-boss.jpg)


Ports: web 53860, api 53857, game 53858.

