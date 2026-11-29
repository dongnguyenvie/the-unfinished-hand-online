# Sound

Every sound and all the music are synthesised in the browser with WebAudio; the repository holds no audio file. The
synth is vendored from [procedural-rpg](https://github.com/kevintngo/procedural-rpg) `src/audio/audio.js` (MIT,
[notices](../THIRD_PARTY_NOTICES.md)). Only the MMO client (`?mmo`) has sound: the arena and the `?world` demo are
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
| `shared/audio/engine.ts`     | `gameAudio`: unlock on the first gesture, the schedule timer, mute on a hidden tab, `play` |
| `shared/audio/sounds.ts`     | Our sounds, skill behaviours the reference lacks, per-skill sounds                         |
| `shared/audio/scapes.ts`     | Music and ambience of each biome, town and instance kind                                   |
| `shared/audio/mix.ts`        | The stored settings (percentages and mute)                                                 |
| `features/mmo/zone-audio.ts` | Zone events → sounds, footsteps, heartbeat, which scape to play                            |
| `features/mmo/ui-audio.ts`   | Clicks, sheets opening and closing                                                         |

- **Start.** Browsers refuse sound without a gesture: the `AudioContext` is made on the first pointer or key event.
  Sounds asked for before that are dropped, not queued.
- **Hidden tab.** The master fades to 0, nothing is scheduled and `play` drops every sound.
- **Cost.** Nothing of the synth runs per frame: a 120 ms timer schedules music and ambience half a second ahead.
  `ZoneAudio.listen` runs every frame and writes numbers into objects that already exist; a footfall and the
  once-a-second look at the ground are the only things it does beyond that. `ZoneAudio.event` reuses one payload.
  Starting a sound creates WebAudio nodes (a source, a gain, a filter), which cannot be pooled: voice caps bound them
  (sfx 24, chime 16, ui 8, music 48, ambience 16), a repeat of the same name within 35 ms (steps 130 ms) is staggered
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
| `dg` `rd` `rf` `lr` `ev` `jail`  | dungeon, raid, rift, lair, event, jail: a `deep` mood (slower, lower, minor), drips and a low rumble, no birds |

The land is the pencil world's biome under the hero, and the town is its site, looked at once a second and taken once
seen twice. Instances go by the zone key's prefix.

## Events and sounds

`own` is the player's hero. "Placed" means heard from where it happens. Names are the keys of `gameAudio.play`.

| Game event (`ZoneEventKind` or client)   | When                                            | Sound                                                     |
| ---------------------------------------- | ----------------------------------------------- | --------------------------------------------------------- |
| the hero's walk                          | each footfall of the walk cycle                 | `step` on grass, water, stone, snow, sand, leaves or mud  |
| `SkillCast`, melee behaviour             | basic: light, any other: heavy                  | `swing` (others placed)                                   |
| `SkillCast`, other behaviour             | the skill's own sound, else behaviour × element | `skill` (others placed)                                   |
| `Damage`                                 | not a damage-over-time or cloud tick            | `damage` (a monster's, or a hero's heavier thud; crits ring) |
| `Damage`, `BLOCKED` or guard up          | on a monster                                    | `guard` instead of `damage`                               |
| `Damage` from a monster on a hero        |                                                 | plus `monster:strike`                                     |
| `Damage` with an element                 | on a monster / on a hero                        | plus `bolt:hit` / `shot:hit`                              |
| `Miss` on the own hero                   |                                                 | `miss`                                                    |
| `Evade`                                  |                                                 | `evade`                                                   |
| `Blast` / `Chain`                        | by element, heavy from 3 m                      | `blast` / `chain`                                         |
| `Alert`                                  |                                                 | `monster:alert`                                           |
| `Special`                                |                                                 | `monster:special`; shot and volley add `monster:shot`, cloud `hazard:cloud`, charge `charge:dust` |
| `Telegraph`                              | when the wind-up ends (`b` seconds later)       | `slam` (circle), `charge:dust` (lane)                     |
| `MonsterDied`                            | a boss in a dungeon or raid adds the fanfare    | `monster:died`, `dungeon:cleared`                         |
| `MonsterSpawned` of boss rank, `Enraged` |                                                 | `boss:spawn`                                              |
| low health (HUD)                         | every 1.6 s while low and alive                 | `lowhealth`                                               |
| `AvatarDied` / `AvatarRespawned`         | own                                             | `player:died` / `player:respawn`                          |
| `LevelUp` / `MasteryUp`                  | own (another's level up is placed)              | `levelup`                                                 |
| `Tonic`                                  | own adds the chime                              | `drink`, `heal`                                           |
| `Pickup`                                 | own; rare and better ring twice                 | `pickup`                                                  |
| `LootDropped`                            | own item of legendary or unique rarity          | `item:legendary`                                          |
| `BagFull`, `TransferRefused`, `PvpRefused` | own                                           | `deny`                                                    |
| `OpResult` (OpReject)                    | own: refused / gold spent or gained             | `deny` / `trade`                                          |
| `Trade`                                  | done / asked of us / cancelled or refused       | `trade` / `guide:step` / `deny`                           |
| `Quest`                                  | done / accepted or ready / refused              | `bounty:claimed` / `guide:step` / `deny`                  |
| `Quest`, rift cleared / boss warning     |                                                 | `dungeon:cleared` / `boss:spawn`                          |
| `Found`                                  | site, cache, beacon / a new land                | `found` / `land`                                          |
| `Attuned`, `Boon`, `Recovered`           | own                                             | `attune`, `boon`, `recovered`                             |
| `Nightfall` / `Daybreak`                 | the zone's clock (overworld)                    | `nightfall` / `daybreak`                                  |
| entering a named site                    |                                                 | `site:enter`                                              |
| zone transfer                            | leaving / arriving outdoors / into an instance  | `travel` / `travel:arrive` / `zone:enter`                 |
| a click on a button, tab or link; a setting changed | not the hotbar                       | `ui:click`                                                |
| a sheet, menu, map or dialogue           | opens / closes                                  | `ui:open` / `ui:close`                                    |

Not wired yet (wave 2): the six classes' own skill sounds, pets (`Pet*`), boss phases, quest steps and objectives,
duels and PK (`PkMode`, `PkKill`, `Duel`, `Vendetta`), the market and mail panels, cutscenes and `play_cue` sound
cues, meditation.

## How to add a sound

1. **Write it** in `shared/audio/sounds.ts`, in `GAME_SOUNDS` under a new name (`'pet:summon'`). It gets the kit and
   the payload and runs once:

   ```ts
   'pet:summon'(k) {
     k.noise({ filter: 'lowpass', freq: 500, to: 1500, glide: 0.3, attack: 0.15, decay: 0.3, gain: 0.05 });
     k.bell(k.key(3, 69), { bus: 'chime', at: 0.2, decay: 1.2, gain: 0.05 });
   },
   ```

   - `k.tone` (oscillator with envelope, glide `to`, `cutoff`), `k.noise` (filtered noise), `k.bell`, `k.piano`.
     `gain` is 0.02 (faint) to 0.25 (a heavy blow). `at` is seconds into the sound.
   - `k.key(step, floor)` gives a pentatonic step in the land's key, so chimes fit the music.
   - Buses: `sfx` (default, dry), `chime` (long reverb). A name starting `ui:` goes to the Interface volume.
   - A name that exists replaces the vendored sound. Do not edit `vendor/audio.js` to add one.
2. **A skill** needs no event: add it to `SKILLS` by its content key (`content/skills.json`). A new behaviour goes in
   `BEHAVIORS`.
3. **Play it** from where the event is decoded. For a zone event: add the code to `EV` in `zone-audio.ts` and a
   `case` in `event`, using `this.play` (centred), `this.playAt` (placed) or `this.own` (centred for us, placed for
   others). Anywhere else: `gameAudio.play('name')`, or `gameAudio.play('name', { at: { x, z }, gain, delay })`.
   Reuse the payload object in anything that runs often.
4. **Music or ambience** of a place: a row in `scapes.ts`.
5. **Add it to the table above** and, if a flow can trigger it, to `scripts/e2e/flows/audio.mjs`.

No player-facing text belongs to a sound. A new setting label goes in the locale files (en and vi).

## Testing

`window.__debug.audio(reset?)` ([debug-kit.md](debug-kit.md)) reports the context state, the settings, the scape, how
often each sound was asked for (`counts`) and started a voice (`heard`), the last 80 triggers and the mix's peak level.
`pnpm e2e audio` drives the game and asserts them. It proves sounds are scheduled and the mix carries a signal; how
they sound is for a person to judge.
