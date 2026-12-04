# Sound

Every sound and all the music are synthesised in the browser with WebAudio; the repository holds no audio file. The
synth is vendored from [procedural-rpg](https://github.com/kevintngo/procedural-rpg) `src/audio/audio.js` (MIT,
[notices](../THIRD_PARTY_NOTICES.md)). Only the MMO client (`/play`) has sound: the `?world` demo is
silent.

## Architecture

```text
zone events, the hero's walk, UI clicks
        │  features/mmo/zone-audio.ts, ui-audio.ts, mmo-boot.tsx
        ▼
gameAudio.play(name, payload)          shared/audio/engine.ts      ← settings (setMix), place (state)
        ▼
createAudio: sounds, music, ambience   shared/audio/vendor/audio.js
        ▼
buses sfx · chime · ui · music · amb · air → master (soft clip) → speakers
```

| File (under `apps/web/src`)  | What                                                                                       |
| ---------------------------- | ------------------------------------------------------------------------------------------ |
| `shared/audio/vendor/audio.js` | The reference's synth: kit (`tone`, `noise`, `bell`, `piano`), sound table, music, ambience. Its header lists every change from upstream; keep it close |
| `shared/audio/engine.ts`     | `gameAudio`: unlock on the first gesture, the schedule timer, mute and suspend on a hidden tab, `play` |
| `shared/audio/sounds.ts`     | Our sounds, and the registry of the six files below                                        |
| `shared/audio/class-voices.ts` | The six classes' instruments, one sound per skill, their blows, channels and resource    |
| `shared/audio/pet-sounds.ts` | The Tamer's companions                                                                     |
| `shared/audio/creature-sounds.ts` | Monster families, bosses, world events, rifts, great drops                            |
| `shared/audio/quill-sounds.ts` | The Bristlehog's two moves: stamp, roll, dizzy end, quill rattle and burst               |
| `shared/audio/story-sounds.ts` | Quests, titles, puzzles, dialogue, cutscenes, `play_cue` cues                            |
| `shared/audio/social-sounds.ts` | PK, duels, vendettas, trade, market, mail                                               |
| `shared/audio/scapes.ts`     | Music and ambience of each biome, town and instance kind                                   |
| `shared/audio/mix.ts`        | The stored settings (percentages and mute)                                                 |
| `features/mmo/zone-audio.ts` | Zone events → sounds, footsteps, heartbeat, which scape to play                            |
| `features/mmo/ui-audio.ts`   | Clicks, sheets opening and closing                                                         |
| `features/mmo/story-audio.ts` | Cutscene stings and dialogue blips, from the UI's state                                   |

- **Start.** Browsers refuse sound without a gesture: the `AudioContext` is made on the first `pointerup`, `touchend`,
  `click` or `keydown` (never `pointerdown` or `touchstart`: iOS does not count them as an activation and keeps the
  context suspended). Sounds asked for before that are dropped, not queued.
- **iOS.** Every such gesture retries `resume()` while the context is not `running` (iOS also has an `interrupted`
  state after a call, Siri, the app switcher or a screen lock; a `statechange` to it or to `suspended`, a
  `visibilitychange`, `pageshow` and `focus` try again while the page is visible and not muted), and starts one silent
  sample inside the gesture, which some iOS versions need to unlock Web Audio. Where `navigator.audioSession` exists
  (Safari 16.4+) its type is `playback`, set again on every return: the game plays like media, so **the ring/silent switch no longer mutes it;
  the in-game mute and volume do**, and the game's sound can pause another app's music. Nowhere else does any of this
  do anything.
- **Repair.** iOS can hand back a context that says `running` while its clock stands still, or whose `resume` never
  settles ([decisions](decisions.md), "Sound lost after coming back"). The 120 ms timer therefore compares the context's
  `currentTime` with the last tick's while the page is visible and not muted (two comparisons when healthy):
  1. the clock stands still for 0.5 s while `running`, or a resume takes 1.5 s: `suspend`, and `resume` 0.24 s later;
  2. still nothing: it stops and waits. A gesture retries `resume` if the context is not running; if that fails too, or
     if it claims to run, the gesture closes it and builds a new one (`reboot`: kit, music and ambience on the new clock,
     same mix and place), at most 3 times per return to the page. The old one is closed first: never two at once.

  Step 1 is also taken once, without waiting for a frozen clock, when the system interrupted the sound or the page was
  frozen before its own suspend: the context may then be silent although its clock moves. While the clock stands still
  `play` drops sounds, so they do not all start at once later. `pnpm --filter web test:audio` plays all of this on a fake
  `AudioContext`.
- **Hidden tab and mute.** The master fades to 0, nothing is scheduled and `play` drops every sound. 0.4 s later,
  once the fade is out, the `AudioContext` is suspended, so the audio thread (the reverb, the music and ambience
  voices) stops working for silence; it resumes when the tab is shown or the sound is turned on again
  ([performance](performance.md#heat-2026-11-29)). Muted before the first gesture, the context is still made (so a
  later unmute can sound) and goes straight to sleep.
- **Cost.** Nothing of the synth runs per frame: a 120 ms timer schedules music and ambience half a second ahead.
  `ZoneAudio.listen` runs every frame and writes numbers into objects that already exist; a footfall and the
  once-a-second look at the ground are the only things it does beyond that. `ZoneAudio.event` reuses one payload.
  Starting a sound creates WebAudio nodes (a source, a gain, a filter), which cannot be pooled: voice caps bound them
  (sfx 24, chime 32, ui 16, music 48, ambience 16), a repeat of the same name within 35 ms (steps 130 ms) is staggered
  or dropped. The allocation rules were applied by reading the code; no allocation profile was taken.
- **Space.** The listener is the camera's focus (the hero, or where a cutscene looks), turned with the camera's yaw. A
  sound with a place fades from full at 4 m to nothing at 30 m and pans left or right. Our own actions are full and
  centred; the same by another player is 60 % and placed.
- **Settings.** Settings → Sound: Mute all, and Master, Music, Effects, Ambience, Interface. Stored with the other
  settings, per device and per account (`mmo.settings.*` in `localStorage`); an `audioVolume` saved before there was
  sound becomes Master.

## Music and ambience

The reference's players: a slow piano over a pad, a violin line now and then, wind, water nearby, birds by day,
crickets by night, all in a key and weather that depend on the land. The hour picks the mood (morning, day, dusk,
night). A change of land starts a new section.

| Where (`scapeName`)              | What                                                                                      |
| -------------------------------- | ----------------------------------------------------------------------------------------- |
| `title`                          | soft piano and violin, little weather                                                     |
| `meadow` … `highland`            | the reference's six lands                                                                 |
| `wheat` `marsh` `frost` `heath` `capwood` `birchwood` `cinder` | our other lands, same kit                                   |
| `town:<land>`                    | a town or market: quieter, sparser, less wind                                             |
| `dg` `rd` `rf` `lr` `ev` `jail`  | dungeon, raid, rift, lair, event, jail: a `deep` mood (slower, lower, minor), drips and a low rumble, no birds; a rift adds a quiet drum pulse |
| `boss` / `boss:world`            | while a boss is fought, indoors / in the overworld: a `battle` mood (twice as fast, minor) with drums, which starts at once |

A boss's theme starts when a boss within 30 m notices, strikes, is struck or telegraphs, and ends when it falls, the
hero falls, it is 42 m away, or 10 s pass without such a sign.

The land is the pencil world's biome under the hero, and the town is its site, looked at once a second and taken once
seen twice. Instances go by the zone key's prefix.

## Events and sounds

`own` is the player's hero. "Placed" means heard from where it happens. Names are the keys of `gameAudio.play`.

| Game event (`ZoneEventKind` or client)   | When                                            | Sound                                                     |
| ---------------------------------------- | ----------------------------------------------- | --------------------------------------------------------- |
| the hero's walk                          | each footfall of the walk cycle                 | `step` on grass, water, stone, snow, sand, leaves or mud  |
| `SkillCast`, melee behaviour             | basic: light, any other: heavy                  | `swing`, then `skill` (others placed)                     |
| `SkillCast`, any behaviour               | the skill's own sound in its class's instrument | `skill` (others placed)                                   |
| `Damage`                                 | not a damage-over-time or cloud tick            | `damage` (a monster's, or a hero's heavier thud; crits ring) |
| `Damage`, `BLOCKED` or guard up          | on a monster                                    | `guard` instead of `damage`                               |
| `Damage` from a monster on a hero        | a boss / a family / any other                   | plus `boss:attack` / `<family>:attack` / `monster:strike` |
| `Damage` by an avatar                    | not on a guard; a companion's blow is its tamer's | `hit:<class>` at the target                             |
| `SkillCast` of a beam or a standing area | for as long as it lasts, 12 s at most           | `channel:<class>`: our beam centred, an area where it stands |
| own `SkillCast` of a builder             | the skill generates and the bar is not full     | `resource:gain:<class>`, higher the fuller                |
| own resource (owner message)             | full again after under half                     | `resource:full:<class>`                                   |
| own resource                             | spent to under a tenth, or a bar key that costs more than is left | `resource:empty:<class>`, at most every 0.45 s |
| own Debt (owner message)                 | a stroke more / at 5 / at 10 / about to lapse   | `debt:write` (higher with the count) / `debt:five` / `debt:ten` / `debt:lapse` |
| own Debt collected, Call It In back      | by how much was collected                       | `debt:collect`, `debt:back`                               |
| Debt on the own hero                     | somebody new writes it                          | `debt:onme`                                               |
| `Placed`                                 | laid / crossed / taken up (others placed)       | `oath:line` / `oath:cross` / `oath:take`                  |
| a wave of Cinder Oath                    | the large one deeper                            | `oath:wave`                                               |
| Keep the Door                            | up / a blow on it / a blow in its free time / its end, by what was soaked | `door:up` / `door:knock` / `door:free` / `door:shove` |
| `PetSummoned` / `PetFell`                | own centred                                     | `pet:summon` / `pet:fell`                                 |
| a companion's attack animation (frame)   | as it begins                                    | `pet:attack`                                              |
| `PetHurt` / `PetMend`                    | not a quiet or damage-over-time tick            | `pet:hurt` / `pet:mend`                                   |
| `PetOrder`                               | own (only the tamer is told)                    | `pet:command`: attack rising, guard held, heel falling    |
| `Damage` with an element                 | on a monster / on a hero                        | plus `bolt:hit` / `shot:hit`                              |
| `Miss` on the own hero                   |                                                 | `miss`                                                    |
| `Evade`                                  |                                                 | `evade`                                                   |
| `Blast` / `Chain`                        | by element, heavy from 3 m                      | `blast` / `chain`                                         |
| `Alert`                                  | a family / any other monster                    | `<family>:aggro` / `monster:alert`                        |
| `Special`                                | a boss / a family / any other monster           | `boss:attack` / `<family>:attack` / `monster:special`; shot and volley add `monster:shot`, cloud `hazard:cloud`, charge `charge:dust` |
| `Special` of a `bristlehog` figure       | a charge / a slam; the second as the wind-up ends | `quill:tuck` then `quill:roll` / `quill:rattle` then `quill:burst`, each at most every 0.3 s; nothing else |
| a boss's first sign of a fight           | `Alert`, `Damage`, `Special`, `Telegraph`       | `boss:aggro` and the boss theme                           |
| `Telegraph`                              | when the wind-up ends (`b` seconds later)       | `slam` (circle), `charge:dust` (lane, but not a `bristlehog`'s) |
| `MonsterDied`                            | a boss / a family / any other                   | `boss:death` / `<family>:death` / `monster:died`          |
| `MonsterDied` of a boss                  | overworld / dungeon, raid or lair               | after the death: `worldboss:slain` / `dungeon:cleared`    |
| `MonsterSpawned` of boss rank            |                                                 | `boss:spawn`                                              |
| `Enraged`                                | a boss's next phase                             | `boss:phase`                                              |
| low health (HUD)                         | every 1.6 s while low and alive                 | `lowhealth`                                               |
| `AvatarDied` / `AvatarRespawned`         | own                                             | `player:died` / `player:respawn`                          |
| `LevelUp` / `MasteryUp`                  | own (another's level up is placed)              | `levelup`; own `LevelUp` adds `levelup:<class>`, one fanfare in 1.5 s |
| `Meditation`                             | sat down or got up (another’s is placed)        | `meditate:start` / `meditate:end`                         |
| own meditation (client)                  | every 6 s while sitting                         | `meditate:tick`                                           |
| `Tonic`                                  | own adds the chime                              | `drink`, `heal`                                           |
| `Pickup`                                 | own; rare and better ring twice                 | `pickup`                                                  |
| `LootDropped`                            | own item: rare / legendary / unique             | `item:rare` / `item:legendary` / `item:unique`            |
| `BagFull`, `TransferRefused`, `PvpRefused` | own                                           | `deny`                                                    |
| `OpResult` (OpReject)                    | own: refused / vendor gold spent or gained      | `deny` / `trade`                                          |
| `OpResult`, the market clerk             | own: listed / bought / cancelled                | `market:list` / `market:buy` / `market:cancel`            |
| `OpResult`, mail                         | arrived: gold of a sale / any other; taken      | `market:sale` / `mail:arrive`; `mail:take`                |
| `Trade`                                  | asked of us / opened / offer / lock or confirm  | `trade:asked` / `trade:open` / `trade:offer` / `trade:lock` |
| `Trade`                                  | done / cancelled or refused                     | `trade:done` / `deny`                                     |
| `Quest`, own                             | accepted / stage / progress / ready / done / failed / refused | `quest:accept` / `quest:step` / `quest:progress` / `quest:ready` / `quest:complete` / `quest:fail` / `deny` |
| `Quest`, own                             | offer / title / puzzle right, wrong / dungeon key | `quest:offer` / `title:earned` / `puzzle:right`, `puzzle:wrong` / `item:key` |
| `Quest` `play_cue`, own or the zone's    | a `sound` or `music` cue (`CUE_SOUNDS`)         | `cue:spill_alarm`, `cue:inkwell_theme`                    |
| `Quest`, zone                            | world boss warning / event start / won / lost   | `worldboss:warn` / `event:start` / `event:won` / `event:lost` |
| `Quest`, rift cleared                    | own                                             | `rift:cleared`                                            |
| `PkMode`                                 | own: channel / on / Peace / broken off          | `pk:channel` / `pk:flag` / `pk:peace` / `deny`            |
| the own name's colour (zone flags)       | turns orange / red                              | `pk:aggressor` / `pk:red`                                 |
| `PkKill`                                 | we killed lawfully / unlawfully; we fell        | `pk:kill` / `pk:murder`; `pk:slain`                       |
| `Duel`                                   | asked / declined / countdown / fight / end      | `duel:invite` / `deny` / `duel:countdown` / `duel:fight` / `duel:won`, `duel:lost` |
| `Vendetta`                               | declared (either side) / ours done              | `pk:vendetta` / `pk:vendetta:done`                        |
| `Hunt`                                   | own: a Scraper is after the hero (mmo.md §11.9) | `pk:vendetta`                                             |
| a cutscene (UI state)                    | opens / next beat / closes                      | `cutscene:start` / `cutscene:beat` / `cutscene:end`       |
| a line of dialogue (UI state)            | each new node; the pitch is the speaker's       | `dialog:blip`                                             |
| `Found`                                  | site, cache, beacon / a new land                | `found` / `land`                                          |
| `Attuned`, `Boon`, `Recovered`           | own                                             | `attune`, `boon`, `recovered`                             |
| `Nightfall` / `Daybreak`                 | the zone's clock (overworld)                    | `nightfall` / `daybreak`                                  |
| entering a named site                    |                                                 | `site:enter`                                              |
| zone transfer                            | leaving / arriving outdoors / into a rift / another instance | `travel` / `travel:arrive` / `rift:enter` / `zone:enter` |
| a click on a button, tab or link; a setting changed | not the hotbar                       | `ui:click`                                                |
| a sheet, menu, map or dialogue           | opens / closes                                  | `ui:open` / `ui:close`                                    |

The six families are `scrawlhorn`, `wickmoth`, `needlewife`, `rubworm`, `midge` and `mantlet`
([content/bosses.md](content/bosses.md)). A bigger figure speaks lower; each boss has its own pitch.

Direct trade has its sounds, but the client has no way to start a trade yet.

## Classes

Each class is one instrument (`class-voices.ts`, `VOICES`): a note, a breath of noise, a blow and a drone.

| Class         | Instrument     | Made of                                                                |
| ------------- | -------------- | ---------------------------------------------------------------------- |
| `warden`      | iron and drum  | low filtered saw with an off-key partial, low-pass noise, a deep thud  |
| `emberwright` | glass and flame | high sines in the long reverb, band-pass fire noise                   |
| `strider`     | string and wood | plucked triangle, high-pass swish, a knock                            |
| `cyborg`      | circuit        | stepped squares, a narrow resonant sweep, a zap                        |
| `tamer`       | whistle and hide | sine whistle with vibrato, a whip's crack and a hand drum            |
| `glossator`   | pen and ink    | an ink drop's glide, three strokes of the nib, a blot                  |

A skill's sound is its behaviour's gesture (`GESTURES`) on its class's instrument, with a thin layer of its element, at
a pitch and length set by its place among the class's skills; an ultimate adds a deep blow and the octave below. Every
skill in `content/skills.json` gets one when the module loads. `emberbolt`, `mend` and `galestep` keep the
reference's own sounds.

The Warden's branches have a material each (`branch-sounds.ts`): a nib and paper for the Ledger, fire for the Oath, wood and
chalk for the Wall. [skill-effects.md §4.9](content/skill-effects.md) has what is drawn with them.

So have the Emberwright's (`kiln-sounds.ts`, `frost-sounds.ts`, `nib-sounds.ts`): a furnace and fired clay for the Kiln,
chalk, thin ice and high chimes for Frost-Ink, iron ticks and a crack of lightning for the Storm-Nib. Each file has the cues
(`kiln:*`, `frost:*`, `nib:*`) the drawing asks for and the cast sounds it replaces. What matters to timing has a cue of its
own: the heartbeat near the Kiln's floor, the Temper's ready chime, an enemy's Ruled Bolt. [skill-effects.md
§4.11](content/skill-effects.md) has what is drawn with them.

The Glossator's (`gloss-sounds.ts`) too: a teacher's nib and rubber stamp for the Red-Pen (a sound per new correction,
two bells when a foe holds all three), ruler, string and rubber for the Sketch-Guard, a soft pen and a small bell for the
Blank Page ([skill-effects.md §4.10](content/skill-effects.md)).

And the Tamer's (`tamer-sounds.ts` and a file a branch): whistles and light paws for the Pack, drums, heartbeats and torn
paper for the Great Beast, a whip, leather and a reed for the Lead-Lash. A Tandem blow, the class's reward, is two claps
over a low drum with a bright fifth ([skill-effects.md §4.12](content/skill-effects.md)).

The Strider's (`strider-sounds.ts`): a taut thread over cloth for the Needle, paper and moving air for the Wind-Bow, dry
thorn, twine and a pen for the Bramble. What matters to timing has a cue of its own: an Opening on the target
(`needle:open`), a loaded shot ready (`wind:loaded`), the Folded Arrow turning home (`wind:back`), a cord crossed
(`bramble:trip`), a trap laid again (`bramble:relay`), a dose written and doses popped (`bramble:dose`, `bramble:pop`).
Thread Through, Folded Arrow, Run the Wind, Trip Cord and Dead End have cast sounds of their own
([skill-effects.md §4.13](content/skill-effects.md)).

The resource cues are the client's reading of the owner message: the cost is the skill's base cost in content, so a
build that changes a cost can be off by that much.

## Pets

`pet-sounds.ts` has a call per kind (`blotmastiff` a woof, `quillfinch` chirps, `hatchbeetle` clicks, `smudgemoth` a
flutter), bent and pitched for summon (after three pencil strokes), attack, hurt and fall.

## How to add a sound

1. **Write it** in `shared/audio/sounds.ts`, in `GAME_SOUNDS` under a new name (`'guild:joined'`); a creature's, the
   story's, and a PvP or economy sound go in that group's file instead. It gets the kit and the payload and runs once:

   ```ts
   'market:sold'(k) {
     k.noise({ filter: 'lowpass', freq: 500, to: 1500, glide: 0.3, attack: 0.15, decay: 0.3, gain: 0.05 });
     k.bell(k.key(3, 69), { bus: 'chime', at: 0.2, decay: 1.2, gain: 0.05 });
   },
   ```

   - `k.tone` (oscillator with envelope, glide `to`, `cutoff`), `k.noise` (filtered noise), `k.bell`, `k.piano`.
     `gain` is 0.02 (faint) to 0.25 (a heavy blow). `at` is seconds into the sound.
   - `k.key(step, floor)` gives a pentatonic step in the land's key, so chimes fit the music.
   - Buses: `sfx` (default, dry), `chime` (long reverb). A name starting `ui:`, `dialog:`, `trade:`, `market:` or
     `mail:` goes to the Interface volume (as do `deny` and `trade`).
   - A name that exists replaces the vendored sound. Do not edit `vendor/audio.js` to add one.
2. **A skill** needs nothing: it gets a sound from its class, behaviour and element. For one of its own, add it to
   `SKILLS` after the spread, by its content key (`content/skills.json`). A new behaviour needs a row in `GESTURES`, a
   new class an instrument in `VOICES`, a new companion a call in `pet-sounds.ts`.
3. **Play it** from where the event is decoded. For a zone event: add the code to `EV` in `zone-audio.ts` and a
   `case` in `event`, using `this.play` (centred), `this.playAt` (placed) or `this.own` (centred for us, placed for
   others). Anywhere else: `gameAudio.play('name')`, or `gameAudio.play('name', { at: { x, z }, gain, delay })`.
   Reuse the payload object in anything that runs often.
4. **Music or ambience** of a place: a row in `scapes.ts`.
5. **Add it to the table above** and, if a flow can trigger it, to `scripts/e2e/flows/audio.mjs`.

No player-facing text belongs to a sound. A new setting label goes in the locale files (en and vi).

## Testing

`window.__debug.audio(reset?)` ([debug-kit.md](debug-kit.md)) reports the context state, the settings, the scape, how
often each sound was asked for (`counts`) and started a voice (`heard`; a `skill` is also counted as `skill:<key>`), the
last 80 triggers and the mix's peak level.
`pnpm e2e audio` drives the game and asserts them (its second part is `scripts/e2e/lib/audio-wave2.mjs`); sounds that
chance decides (a monster's special, a legendary drop) are reported as gaps when they do not come. It proves sounds are
scheduled and the mix carries a signal; how they sound is for a person to judge.

The flow does not assert `attune`, `boon`, `recovered`, `miss`, `chain`, `item:rare`, `item:unique`, `rift:cleared`, `puzzle:*`,
`quest:fail`, `quest:ready`, `quest:offer`, `title:earned`, `item:key`, `event:lost`, `pk:peace`, `pk:kill`,
`pk:vendetta:done`, a declined duel, `market:cancel`, `cue:spill_alarm`, a full bag or any `trade:*`.
