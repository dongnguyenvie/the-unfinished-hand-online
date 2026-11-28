# The grind: dailies, weeklies, random chains and training

The repeatable loop that carries a character from the end of the story to level 99, in the spirit of the classic
Vietnamese-server MMOs (Võ Lâm Truyền Kỳ's random errand chains and courier runs, MU Online's ticketed events and
gold invasions), with this world's names and reasons. Scheduled events are in [events.md](events.md); the PK-side
repeatables (cargo, the Triptych, Rub-Out, penance) are in [pk-and-war.md](pk-and-war.md). Format of the blocks:
[README.md](README.md); P1 data shapes: [README.md](README.md#mapping-to-content-p1).

**Why the grind exists** ([saga](../saga.md#economy-items-and-the-grind-in-the-story)): a line is only real if you go
over it. Every repeatable has a story owner (an NPC who asks), a place, and a reason it comes back tomorrow.

---

## 1. The pace it aims for

xp per level is `xp_to_next(l) = round(36 · l^1.55)` (`content/progression.json`). Everything below is written in
**L**, the xp to the next level at the player's level, so the numbers hold at every band. The target, for a player
who plays about **two hours a day** and does their dailies:

| Levels | Levels per day (2 h) | Days in band | Where the xp comes from                                                                         |
| ------ | -------------------- | ------------ | ----------------------------------------------------------------------------------------------- |
| 1–20   | 8–10                 | 2–3          | Story and side quests (about 60 %), first dailies, the first events                             |
| 20–45  | 2–3                  | 9–11         | Story (a third), dailies and events (a third), training spots and the Life Room (a third)       |
| 45–70  | 1.0–1.5              | 18–22        | Story (a third, spread over 25 levels), the full daily loop, the Cast Hall, prime-time events   |
| 70–85  | 0.5–0.7              | 22–28        | The Dog-Ears' story (a fifth), the daily loop, Red Pencil Notices, the Gallery and Spill Square |
| 85–99  | 0.25–0.35            | 40–50        | The daily loop, Spills, the Still Life, world bosses                                            |

Level 70 in about five weeks, 99 in about a season (three months, owner answer 10) for a two-hour player; a player
who grinds training spots all evening gets there in half the time, which is the MU contract: time spent is always
rewarded, and the daily loop lets a short-session player keep up. **Nothing caps kill xp.** What is capped is the
_repeatable quest_ xp per day (below), so the dailies cannot be farmed by alts and do not dwarf the story.

### The daily budget at a glance

At level 45–70, one full day of the loop (about 2 h with travel) is worth about **1.3 L** of repeatable xp plus the
kills made on the way. Counts are per character per day unless marked weekly.

| Activity                                                    | Levels | Entry rule                               | Per day     | Time        | Quest xp (L)   | Other rewards                                              |
| ----------------------------------------------------------- | ------ | ---------------------------------------- | ----------- | ----------- | -------------- | ---------------------------------------------------------- |
| [The Register](#the-register) (login)                       | 1+     | log in, 10 min active                    | 1 box       | —           | 0              | glint, Soot, Strong Tea, slips, Fixative; day-28 cosmetic  |
| [Hours Kept](#hours-kept)                                   | 1+     | active time (AFK off)                    | 4 chests    | —           | 0              | glint, Rag/Fibre, Inlay Grain                              |
| [Bram's Board](#brams-board)                                | 3+     | the town board                           | 3 bounties  | 15 min      | 0.12           | glint, materials                                           |
| [Zone dailies](#zone-dailies) (Re-ink the Walk, …)          | 2+     | the zone's town NPC                      | 2 of a pool | 10 min      | 0.10           | glint, zone materials                                      |
| [The Errand Roll](#the-errand-roll)                         | 20+    | Errand Clerk at any Ink Post             | 20 links    | 40 min      | 0.30           | glint, caskets each 10th link, weekly milestones           |
| [Ink Post Rounds](#ink-post-rounds)                         | 15+    | Postmistress                             | 3 letters   | 10 min      | 0.06           | glint (the best glint per minute in the loop), Post stamps |
| [Red Pencil Notices](#red-pencil-notices)                   | 30+    | a Notice (2 free a day, more from drops) | 5           | 20 min      | 0.15           | Red Pencil Seals, roll magic → legendary                   |
| [Studio work](#studio-work)                                 | 10+    | your Studio's common room                | 3           | 10 min      | 0.09           | Studio rep, Studio tokens                                  |
| [Training rooms](#4-training-rooms-party-training-dungeons) | 15+    | a Sitting Slip (1 free a day)            | 1–4 runs    | 20 min each | 0.25 a run     | magic and rare rolls, re-inking materials                  |
| Scheduled events ([events.md](events.md))                   | 10+    | ticket for the ticketed ones             | 2–4         | 15 min each | 0.10–0.20 each | see events.md                                              |
| **Cap: repeatable quest xp per day**                        |        |                                          |             |             | **1.5 L**      | above the cap the quests still pay glint and items, not xp |

The cap is the sum of every repeatable kind's xp (`daily`, `weekly`, `bounty`, the Errand Roll, Notices, training-room
quests); scheduled-event tier rewards and kill xp are outside it. It is a format gap (G4 below).

---

## 2. Every day

### The Register

The Atelier's attendance sheet, kept by **Clerk Mottram** in Hearthmere's front hall (a copy hangs in every town's Ink
Post). "Present" is a box ticked by the first ten minutes of active play each day. A sheet has 28 boxes; a missed day
is not lost, it is late: **late slips** (three per sheet, from the Hours Kept chest) tick a missed box. The sheet
resets every 28 days with a new cosmetic for box 28.

| Box   | Reward                             | Box    | Reward                                                                       |
| ----- | ---------------------------------- | ------ | ---------------------------------------------------------------------------- |
| 1, 15 | glint × band                       | 8, 22  | Fixative ×1                                                                  |
| 2, 16 | Soot ×3 (or Oak Gall ×1 at 50+)    | 9, 23  | Inlay Chip (random pigment)                                                  |
| 3, 17 | Strong Tea ×1                      | 10, 24 | Gallery Pass ingredients (Frame Nail ×2)                                     |
| 4, 18 | Sitting Slip ×1                    | 11, 25 | Blotter ×2                                                                   |
| 5, 19 | Red Pencil Notice ×1               | 12, 26 | Strong Tea ×2                                                                |
| 6, 20 | Burin Point ×1 (every other sheet) | 13, 27 | Sitting Slip ×2                                                              |
| 7, 21 | **A week's mark**: Errand casket   | 14     | **Half sheet**: a Studio-coloured cosmetic dye                               |
|       |                                    | 28     | **Full sheet**: the sheet's cosmetic (a quill trail, a cape, a mount ribbon) |

Nothing on the Register is power you cannot earn otherwise; it only saves time. **Story tie:** Mottram's ledger is the
first place the player sees the Atelier keeping count of them (Term 1), and the Register's 28th box of the
first sheet has a margin note in Grisaille's hand: "Good. Keep coming." (a one-off line).

### Hours Kept

Four small chests in a day for _active_ time online (input in the last 5 minutes; AFK meditation is off by default,
owner answer 8): at 15, 30, 60 and 120 minutes. Glint, Rag or Fibre, an Inlay Grain, and on the 120-minute chest one
late slip a week. Kept by the same clerk; the reason is a pun on "keeping hours" in a school.

### Bram's Board

The bounty board that Bram, the Warden quartermaster, nails up in Hearthmere (Term 1 `m1.05`), with a copy in every
town from then on. It is the reference's `bounties.ts` ported as data (P1 `bounties.json`, `board.json`): three slots,
templates `cull`, `gather`, `elder`, `scout`, `delve`, targets picked from the player's level band.

| Slot | Rotates                                    | Typical ask at 50                                                                                                                        |
| ---- | ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | cull                                       | "Twenty-two Shellsnaps in the Old Court moat."                                                                                           |
| 2    | gather, cull                               | "Fourteen cider-blot rinds from the Orchards."                                                                                           |
| 3    | elder, scout, delve (fallback scout, cull) | "The elder Bristlehog in the Court kennels." / "Read the stone at the Queen's Road procession." / "Clear the cellars under Umber Cross." |

Three bounties a day count toward the cap (0.04 L each at the template's formula); a player may keep taking board
bounties after the third for glint only. **Story tie:** Bram writes each notice himself; the `track` text has his
voice ("{n} {name}. In {place}. Don't be clever about it.").

### Zone dailies

Each town has one **zone daily NPC** with a pool of 3–5 short dailies (`daily_pools`, `pick: 2`). They are the
"come back tomorrow" chores of the zone's story, so they read as the story continuing:

| Town / zone                                   | NPC                         | Pool (examples)                                                                                       | Levels |
| --------------------------------------------- | --------------------------- | ----------------------------------------------------------------------------------------------------- | ------ |
| Hearthmere                                    | Pell                        | `reink_near`, `reink_lanes` (P1 sample rows): re-ink the faded stones by the cells and the ghost road | 2–10   |
| Fallowgate (Larkmeadow)                       | Kite-maker Orrin            | Mend kites (collect), chase lark-blots off the barrows, read a stone that moved                       | 10–15  |
| Marrowby (Petalwood)                          | Hen's mother, Bel           | Press flowers for luck, clear Puffcaps from the drying racks                                          | 13–18  |
| Sallow Ferry (Reedmarsh)                      | Ferrywoman Sedge            | Clear eel-blots from the weirs, carry reed bundles, a lullaby check on Grandmother Blot's mire        | 17–22  |
| Gullhaven (Saltreach)                         | Harbourmaster Tolly         | Light the low-tide markers, net Shellsnaps, find a drowned bell                                       | 21–25  |
| Hob's Halt (Deepfir)                          | Hob                         | **Re-ink the Walk**: the Long Walk's markers fade in fresh snow (see below)                           | 25–30  |
| Rimewick (Hoarwood)                           | Reeve Alder                 | Charcoal-burner escorts, wallow clearing, lantern trimming at night                                   | 30–35  |
| Tollbridge (Amberwood)                        | Toll-keeper Prue            | Count the overdrawn houses (discover), unstick a figure from the amber, Puffcap burning               | 35–40  |
| Kilnside (Cinderfell)                         | Kiln-master Doe             | Feed the kilns (collect), sweep the Ashfall, hold the Cinder Wall gate (defend)                       | 40–45  |
| Umber Cross (Umberlea)                        | Innkeeper Marl              | Air the faint rooms, Gosling windfalls, chase court retainers out of the orchards                     | 45–52  |
| Ruddock (Sanguine March)                      | the three quartermasters    | One per Studio (see [Studio work](#studio-work)); plus "Bury a knight" (an interact at the trenches)  | 51–58  |
| Quillon (Bistrewood)                          | Pell's stand-in, Clerk Abel | Catalogue walking studies (discover), pick up tea cups, re-ink the Washes road                        | 57–64  |
| Last Light (Skyfell)                          | Keeper Wynn Corrie          | Light the lamp-houses (interact at night), re-set anchor stones, carry oil up the Scree               | 63–70  |
| Haywick, Thornby, Morel, Birchmoot (Dog-Ears) | each town's reeve           | 4 per town; see [dog-ears.md](dog-ears.md)                                                            | 70–99  |

#### Re-ink the Walk

Hob's Halt's daily, from `m5.02` ([main-act-3](main-act-3.md)): fresh snow rubs out the Long Walk's road markers.
Re-ink 6 markers along a stretch of the Walk picked by the day (`interact` `stone` ×6 in one of four areas), with
Glimmerwisps drawn to the fresh ink. 0.05 L, glint, and on the seventh day in a row Hob's "Snow Boots" cosmetic.
It is the template for every "re-ink" daily: an `interact` on the zone's fading markers.

### The Errand Roll

**The Võ Lâm-style random chain.** At every town's Ink Post an **Errand Clerk** keeps the Roll: a long paper scroll
of errands the Erased left undone when they were scraped. They cannot do them (the Erased cannot hold things for long),
so they pay the living to. The clerk in Hearthmere is **Mags Ferrule**; the others are her cousins, and say so.

**How it runs.**

- Talk to any Errand Clerk (level 20+). She unrolls the next **link**: one errand picked at random from the templates
  below for the player's level band. Finish it, come back to any clerk, get paid, take the next.
- **20 links a day.** Each link pays more than the one before (`0.010 L × (1 + link/20)` and glint the same way);
  link 10 pays an **Errand casket**, link 20 a **Long Errand casket**.
- **The Roll length** counts links done this week (up to 140). Weekly milestones at 40, 80 and 120 links pay a
  milestone casket (Oak Gall, Fixative, a guaranteed rare roll at 120); 140 pays a title once (_Errand-Runner_, then
  _Good as Your Word_ at 140 links in four separate weeks).
- **Skipping.** A link the player cannot or will not do can be **blotted out** with a Blotter (Register, Errand
  caskets, or 200 glint × band from the clerk: a glint sink). The Roll moves on, that link pays nothing. **Abandoning**
  a link without a Blotter ends the day's Roll: no more links until reset. This is the chain's tension, as in the
  original: the deeper in, the more it costs to walk away.
- Errands never send the player outside their level band's zones, and the deliver and ask errands always name a town
  the player has unlocked.

**Templates** (each link is one of these; the weights shift with the band):

| Template | What it asks                                                                | Weight 20–45 | 45–70 | 70+ | Format                                                            |
| -------- | --------------------------------------------------------------------------- | ------------ | ----- | --- | ----------------------------------------------------------------- |
| Cull     | "Old Tam was scared of Bristlehogs his whole life. Kill twelve for him."    | 30           | 25    | 20  | bounty `cull`                                                     |
| Gather   | "She never finished her quilt. Bring eight bolls of Fen cotton."            | 20           | 15    | 15  | bounty `gather` (consumed)                                        |
| Fetch    | "Buy a loaf at Marl's in Umber Cross and leave it on the step at bunk six." | 15           | 15    | 10  | **new `courier` template** (G2)                                   |
| Ask      | "Ask the ferrywoman whether she remembers a man in a green hat."            | 15           | 15    | 10  | `talk` to an NPC from a pool (G2)                                 |
| Find     | A rough sketch of a place; dig where it matches.                            | 10           | 15    | 20  | bounty `scout` with a `dig` object                                |
| Elder    | "There's one that took his name. It's still using it. Make it stop."        | 5            | 10    | 15  | bounty `elder`                                                    |
| Pay      | "He owed the smith 300 glint when he went. He'd like it paid."              | 5            | 5     | 10  | **new `pay` template** (G2): a glint sink, optional (blot it out) |

**Story tie.** Every errand's text is a little life: a Cull errand says who was afraid of what, a Pay errand who owed
whom. Once in a while (1 % of links, once per character per errand), the errand belongs to someone the player knows:
Dunstan's unpaid tab at Marl's, Grisaille's library book at Fallowgate, Isel's lost goose. These are hand-written
links (`r.d.errand_known_*`) mixed into the pool, and they pay a cosmetic. **PK tie:** none in the chain itself. The
Roll is the safe grind; a player who wants risk takes the Ink Post's registered letters ([pk-and-war.md](pk-and-war.md#4-cargo)).

```yaml
- id: r.d.errand_roll # the clerk's link; content: one bounty quest per template, see the mapping below
  kind: bounty
  giver: npc.errand_clerk # any clerk (the `quest_giver` role on each)
  requires: level_ge(20) & counter_lt(errand_today, 20) # G1
  repeat: { cooldown: 0 }
  stages:
    - id: errand
      objectives: [Bounty] # filled from the template the roll picked
  rewards: { xp: 0.010L × (1 + link/20), glint: 20 × band × (1 + link/20) } # G3: a reward that scales with a counter
```

### Ink Post Rounds

The Ink Post's courier work. The **Postmistress** in each town has three sealed letters a day for the player's band:
each goes to an NPC one or two zones away, on a timer (`timer_s`: 8 to 15 minutes, by distance, with mounts in mind).
On time: glint (the best glint per minute in the daily loop), 0.02 L, and **Post stamps** (a small currency for Ink
Post cosmetics: wax seals, a satchel, a pigeon pet). Late: half pay. Dying does not lose the letter (a lost letter on
death is a PK mechanic; it lives in [registered letters](pk-and-war.md#4-cargo)).

**Story tie:** the letters are from the living to the living, and each has a line of text the player may read
(a Studio student writing home; a Gosling to an Atelier cook, after Term 7). The Postmistress of Hearthmere,
**Ada Inkle**, is the first NPC who says the Ink Post carries letters "even to faint folk now" after Act IV.

### Red Pencil Notices

**The assassin missions.** At Hearthmere's **Correctors' Desk** (and a desk in every ring's outpost), **Proctor Hask**
issues Notices in red pencil: each names one **Scraped Figure**, an Erased who has taken a name that is not theirs and
grown dangerous with it (a lone elite with a made-up name, 1–3 elite affixes and a seeded place in the player's band).
The player hunts it, alone or with a party (`party` visibility: the party sees the figure, nobody else does).

| Grade | Levels | Figure                           | Affixes | Rewards (besides xp 0.03 L and glint)                                |
| ----- | ------ | -------------------------------- | ------- | -------------------------------------------------------------------- |
| I     | 30–44  | elite of the band                | 1       | 3 Seals, magic roll, Soot                                            |
| II    | 45–59  | elite, with two adds             | 1–2     | 5 Seals, rare roll 30 %, Soot or Oak Gall                            |
| III   | 60–74  | elite champion                   | 2       | 8 Seals, rare roll, Oak Gall                                         |
| IV    | 75–89  | champion with a ghost-line affix | 2–3     | 12 Seals, rare roll, legendary 4 %, Lampblack 30 %                   |
| V     | 90–99  | named champion with a lair       | 3       | 18 Seals, two rare rolls, legendary 8 %, Lampblack, a Folio Key 10 % |

- **Entry:** one **Notice** (an item per grade) per hunt; the Desk gives two a day, more drop from elites of the band
  and trade on the Exhibition (the MU ticket economy: tickets are tradable, hunts are not). Five hunts a day count
  toward the cap.
- **Red Pencil Seals** buy, at the Desk: Fixative, Burin Points, Inlay Chips, Notices of the next grade, and the
  Proctors' cosmetics (a red-pencil quill, a Proctor's sash).
- **PK tie.** Grade IV and V figures walk in `normal` areas, and while one is hunted it shows on the map of everyone
  in the zone ("A Scraped Figure is loose in the Hips"). Only the Notice holder's party gets the kill credit, but
  rivals in a combat mode can come for the hunters. Red names cannot take Notices (they are "not on the register").
- **Story tie.** Hask is the first adult in the game who treats the player as a colleague. After Term 6, the Notices'
  figures are sometimes ones the player has met (a Tollbridge overdrawn shopkeeper who went wrong); after Act IV, a
  grade III Notice can name **Brother Flay's** missing novices, and the hunt ends in a talk, not a kill (a hand-written
  Notice; Flay asks to be told).

```yaml
- id: r.d.red_pencil_ii
  kind: bounty
  giver: npc.proctor_hask # and the outpost desks
  requires: level_ge(45) & item_count_ge(it.red_pencil_notice_ii, 1)
  repeat: { cooldown: 0 }
  stages:
    - id: hunt
      on_enter: [take_item(it.red_pencil_notice_ii)]
      objectives: [Bounty] # template `elder` over the band's figure pool; spawn visibility party
  rewards: { xp: 0.03L, glint: 40 × band, items: [mat.red_pencil_seal ×5, rolled(any, rare, 0.30)] }
```

### Studio work

Each Studio's common room (the Scriptorium for Sepia, the Tracing Loft for Graphite, the Slate Yard for Chalk) has a
work board with a pool of Studio dailies (`daily_pools` with `requires: house_is(…)`, `pick: 3`). They pay Studio
reputation (toward Fellow and Laureate) and **Studio tokens** for the Studio's vendor (Bede, Old Lettice, Kit
Chalker). They are where each Studio's creed is played rather than said:

| Studio   | Work (examples)                                                                                                            |
| -------- | -------------------------------------------------------------------------------------------------------------------------- |
| Sepia    | Ink the boundary stones of the Cinder Wall; walk a frightened townsperson home; hold a gate for 60 s (defend)              |
| Graphite | Trace a standing stone's Memory into the Loft's book (discover + interact); bring a study fragment back unbroken           |
| Chalk    | Wipe a sanguine creep patch (interact); clear a Spill's mouth before it opens (kill); erase graffiti off a Hearthmere wall |

---

## 3. Every week

| Weekly                                        | Levels | Who gives it                | What                                                                               | Rewards                                                                                                  |
| --------------------------------------------- | ------ | --------------------------- | ---------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| **Critique Week** (P1 sample `critique_week`) | 10+    | Clerk Mottram               | Do 10 dailies, 2 events, 1 dungeon this week                                       | 0.40 L, Fixative ×2, Studio rep                                                                          |
| **The Errand Roll milestones**                | 20+    | Errand Clerks               | 40, 80, 120, 140 links                                                             | milestone caskets (above)                                                                                |
| **A Folio a Week**                            | 45+    | Pell (Quillon after Term 7) | Clear any Folio Key dungeon with at least one Stain                                | a Folio Key with 2 Stains, Oak Gall                                                                      |
| **The Hanging**                               | 20+    | your Studio master          | Take part in the weekly territory war (score ≥ 100)                                | Studio tokens, a title per season ([pk-and-war.md](pk-and-war.md#2-the-hanging))                         |
| **The Gutter (raid)**                         | 70     | the Margin's door           | Weekly loot lockout                                                                | raid uniques, Inkbound pieces in tier III+ ([dungeons-and-raids.md](dungeons-and-raids.md#6-the-gutter)) |
| **Sealed Studies**                            | 70+    | the Easels                  | Summon and kill one boss lair                                                      | lair uniques, Gold Leaf                                                                                  |
| **Low Tide Ledger**                           | 21+    | Harbourmaster Tolly         | Cross at low tide three times this week ([events.md](events.md#low-tide-crossing)) | a drowned-bell cosmetic piece per week (five to a set)                                                   |

---

## 4. Training rooms (party training dungeons)

Three party instances built for xp, nothing else: dense waves of monsters at the party's average level in a room you
clear in 20 minutes. They are the MU-style "go and grind with friends" place, given a reason: the Atelier's **life
class**. Students draw from life; the life class's models are blots that hold a pose and then attack.

| Room               | Levels | Where                                    | Model (end boss)                                                     | Waves                                                                                             |
| ------------------ | ------ | ---------------------------------------- | -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| **The Life Room**  | 15–45  | the Atelier's top floor (Hearthmere)     | **The Sitter**: a blot in a chair who copies the party's last skill  | 6 waves of the reference's six families in poses (still until a wave starts)                      |
| **The Cast Hall**  | 45–70  | Umber Cross, the old court academy       | **The Antique**: a plaster colossus; its broken arm is a second boss | 6 waves of plaster casts (Craglings in plaster), 2 elite pairs, a timed "hold the pose" wave      |
| **The Still Life** | 70–99  | Birchmoot (Silverbirch), opened by `md4` | **The Arrangement**: a bowl of fruit and a skull that swap roles     | 6 waves of the Dog-Ears' families, a ghost-line affix on every elite (season 1), a shrinking room |

- **Party 1–5.** Monster count and hp scale with party size; xp per kill is the open-world rate plus a party bonus
  (spec §13.1) and +20 % for a full party of 5 in the room. A solo run is possible and slower.
- **Entry: a Sitting Slip** (one free a day from the Register's daily box; more from Errand caskets, the Register,
  Hours Kept, and the Exhibition; Slips are bound to the account, not tradable, so the room cannot be sold). Each
  member spends one slip.
- **Rewards:** about 0.25 L per run in a party of 5 (kills plus a 0.05 L completion quest), a magic roll per member, a
  rare roll from the Model, re-inking materials of the band (Soot, Oak Gall, Lampblack). A "time left" bonus pays more
  materials for a fast clear.
- **Story tie:** Master Plumb runs the life class ("Draw what you see, not what you know. And duck."). The Cast Hall
  opens after `m7.03`: the First Draft had an academy too, and its casts remember the old court. The Still Life is in
  the last Dog-Ear, where Aldo's things are arranged on a table nobody will clear.

```yaml
- id: r.d.life_room
  kind: coop
  giver: npc.plumb
  requires: level_ge(15) & item_count_ge(it.sitting_slip, 1)
  repeat: { cooldown: 0 }
  group: Party { min: 1, max: 5, shared_credit: true }
  timer_s: 1200
  stages:
    - id: room
      on_enter: [take_item(it.sitting_slip), teleport(dn.life_room)]
      objectives: [ClearDungeon site.life_room ×1]
  rewards: { xp: 0.05L, items: [rolled(any, magic)] }
```

---

## 5. Boosts: North Light and Strong Tea

**North Light** (the exp-bonus hours). Artists paint by north light because it is steady; the world's light turns
north twice a day and drawing goes better. Server-wide, **+50 % kill xp** (not quest xp), shown by a cool white tint
on the HUD's sky and a bell from the Atelier:

| Window                | UTC         | UTC+7 (the owner's region, example) |
| --------------------- | ----------- | ----------------------------------- |
| Noon light            | 05:00–06:00 | 12:00–13:00                         |
| Evening light         | 13:00–14:30 | 20:00–21:30                         |
| Long light (Sat, Sun) | 07:00–09:00 | 14:00–16:00                         |

Times are minutes after 00:00 UTC in content (P1 schedules); a realm in another region shifts them by its offset (one
region at launch, owner answer 6). North Light is a server-wide xp window, a format gap (G5).

**Strong Tea** (the personal xp potion). Tamsin's brew: **+25 % kill xp for 60 minutes** of play time (paused when
offline). It does not stack with itself; it stacks additively with North Light and rested xp ("a good night's
sleep", spec §13.1). From the Register, Errand caskets, the alchemist (a glint sink, priced so a day's tea costs about
a quarter of a day's dailies' glint) and the Exhibition. A **Pot of Strong Tea** (+25 % for the whole party, 60
minutes) is a crafted version (Commonplace recipe after `n.tamsin.*`).

**Rested xp** stays spec §13.1: an offline character fills a bar that doubles kill xp until spent.

---

## 6. Caskets

The grind pays in **caskets**: sealed paper parcels opened from the inventory. They are where tickets, materials and
the occasional rare roll come from, so the loop feeds the events and the crafting.

| Casket             | From                                               | Contents (one roll per line)                                                                      |
| ------------------ | -------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Errand casket      | Errand link 10, the Register's box 7               | glint; Soot ×2–4 or Oak Gall ×1 (50+); Strong Tea or a Blotter; Frame Nail or Varnish Drop (10 %) |
| Long Errand casket | Errand link 20                                     | as above ×2; a Sitting Slip; Inlay Chip; rare roll 15 %                                           |
| Milestone casket   | Roll length 40 / 80 / 120                          | Oak Gall ×2 / Fixative ×1 / guaranteed rare roll; a Gallery Pass at 120                           |
| Gilt casket        | gilt monsters ([events.md](events.md#the-gilding)) | glint ×5; Gold Leaf 5 %; Inlay Flake 10 %; a ticket ingredient 25 %                               |
| Hanging chest      | the weekly war's winning Studio                    | Studio tokens; Lampblack; a Studio cosmetic                                                       |

Caskets are items whose use runs a loot roll (a format gap: G6).

---

## 7. The daily loop, as a player sees it

A two-hour evening at level 55, Graphite, in the owner's prime time (UTC+7):

1. **19:30** Log in at Quillon. The Register box ticks (Strong Tea). Drink it.
2. **19:35** Clerk Abel's two zone dailies, Bram's three bounties in the Studies, with the Studio work on the way.
3. **20:00** **North Light** comes on. Into the Cast Hall with the Circle (five slips; one run, 20 minutes).
4. **20:30** [The Unfinished Gallery](events.md#the-unfinished-gallery) (the 20:30 run, Gallery IV, with a pass
   bought on the Exhibition).
5. **20:50** Errand Roll links 1–12 between the Washes and Umber Cross; the casket at link 10.
6. **21:30** Three Ink Post letters on the way back; two Red Pencil Notices (grade II) with a friend.
7. **21:55** [The Triptych](events.md#3-the-triptych) at 22:00 if it's a war night; otherwise Errand links 13–20 and
   bed in an inn (rested xp).

---

## 8. Format gaps (P1 → P15/P23)

What the grind needs that `content/` does not express yet. Each has a workaround in P1 terms so content can start.

| #   | Gap                                                                                                                         | Workaround in P1                                                                            | Proposed field                                                                                                            |
| --- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| G1  | **Counters** with a daily or weekly reset (Errand links today, Roll length)                                                 | a stackable bound tally item, `give_item` per link, `item_count_ge` gates; no reset         | `counters` table `{id, reset: daily \| weekly \| season, max}`; condition `counter_ge`/`counter_lt`; action `counter_add` |
| G2  | Bounty templates **`courier`** (fetch an item to an NPC), **`ask`** (talk to an NPC from a pool) and **`pay`** (glint sink) | hand-written `deliver` and `talk` quests in a `daily_pools` row with a large `pick`         | `BountyKind::{courier, ask, pay}` with an NPC pool and a glint formula                                                    |
| G3  | A reward that **scales with a counter** (link n pays more)                                                                  | 4 quest rows for link bands 1–5, 6–10, 11–15, 16–20, picked by `item_count_ge` on the tally | `Num` `{"counter": c, "x": m, "add": a}` in `xp_pct` and `gold`                                                           |
| G4  | A **daily cap** on repeatable quest xp                                                                                      | none (budget by design: the counts above sum to 1.3 L)                                      | `progression.json` `repeat_xp_cap_pct`; the sim pays glint only above it                                                  |
| G5  | **Server-wide xp windows** (North Light)                                                                                    | an event in each town area whose stage grants a boon (only covers towns)                    | `xp_windows` table `{id, schedule, duration_s, kill_xp_pct}`                                                              |
| G6  | **Caskets**: an item whose use rolls a loot table; **consumable boons** (Strong Tea)                                        | none                                                                                        | P7 item `use: {roll: loot_table}` / `use: {boon, duration_s}`                                                             |
| G7  | **Attendance** (the Register: 28 boxes, late slips) and **active-time chests**                                              | a daily quest with `auto` giver; no sheet                                                   | `attendance` table `{id, days, boxes: [rewards], late_item}`; `hours_kept` list                                           |
| G8  | **Spawn of a named elite at a seeded place** for a Notice (party visibility, map ping)                                      | the `elder` template's target, place picked from the band's areas                           | `elder` target `site_pick` + `announce` flag                                                                              |
