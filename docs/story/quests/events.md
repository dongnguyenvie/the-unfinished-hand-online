# Scheduled events, invasions and world bosses

Every timed thing that happens in the world: the ticketed instance events that run several times a day (the MU
Online pattern: Blood Castle, Devil Square, Chaos Castle), the three-Studio battlefield (the Võ Lâm Tống–Kim
pattern), gold and invasion monster events, world bosses on timers, and the small clocks of the story. The daily
loop around them is [grind.md](grind.md); PK rules in events are in [pk-and-war.md](pk-and-war.md). P1 data shapes:
[README.md](README.md#mapping-to-content-p1).

**Times.** P1 schedules are minutes after 00:00 UTC, real time (`every`, `daily`, `weekly`, `world_hour`, `trigger`).
There is one region at launch (owner answer 6); the tables give UTC and, as the example prime time, UTC+7. A realm in
another region shifts every time by its offset. The daily reset is P1's: **00:00 UTC** (07:00 UTC+7, after the night's last
events), the weekly reset Monday 00:00 UTC (`Repeat::Daily`, `Repeat::Weekly`).

**Xp.** Every event tier below pays `xp_pct` from the band's row and counts in the band's daily repeatable sum
([grind.md](grind.md#1-the-pace-it-aims-for)): an event is a better way to spend the day's budget, not an extra one. A
player's first two ticketed runs a day pay tier xp; later runs pay the tier's items and glint only, so buying
tickets is not buying levels.

**Entry rule pattern** (every ticketed event): the event's quest has `requires: all[level band, item_count_ge(ticket, 1),
not red name]`, and its first stage's `on_enter` takes the ticket. The gate opens 5 minutes before the start
(`schedule` time minus 300 s, a pre-phase stage), and closes at the start.

---

## 1. The calendar

One day, UTC. Bold rows fall in the UTC+7 prime time (12:00–16:00 UTC = 19:00–23:00).

| UTC                     | UTC+7 | Event                                                                                 | Levels | Length     | Entry                    |
| ----------------------- | ----- | ------------------------------------------------------------------------------------- | ------ | ---------- | ------------------------ |
| every :30 on even hours |       | [The Unfinished Gallery](#the-unfinished-gallery)                                     | 15–99  | 15 min     | Gallery Pass             |
| every :30 on odd hours  |       | [Spill Square](#spill-square)                                                         | 15–99  | 15 min     | Square Ticket            |
| 00:00                   | 07:00 | [The Gilding](#the-gilding), ring 1                                                   | 5–25   | 20 min     | open world               |
| 01:00                   | 08:00 | [The Rub-Out](#the-rub-out)                                                           | 30–99  | 20 min     | Eraser Stub + glint      |
| 02:00                   | 09:00 | [World bosses](#5-world-bosses): Grandmother Blot, the Old Hog                        | 20, 33 | until dead | open world               |
| 03:00                   | 10:00 | The Gilding, ring 2                                                                   | 25–45  | 20 min     | open world               |
| 03:20                   | 10:20 | [The Muster](#the-muster) (invasion)                                                  | 51–58  | 25 min     | open world               |
| 04:00                   | 11:00 | World bosses: the Inkwell, Gall the Unwashed                                          | 25, 45 | until dead | open world               |
| 05:00                   | 12:00 | [North Light](grind.md#5-boosts-north-light-and-strong-tea) (1 h), Rub-Out            | all    | 60 min     | —                        |
| 06:00                   | 13:00 | [The Triptych](#3-the-triptych), The Gilding ring 3                                   | 40–99  | 45 min     | Studio, level 40, a Writ |
| 08:00                   | 15:00 | World bosses: the Red Chalk Knight, the Five-Legged Horse                             | 54, 62 | until dead | open world               |
| 09:00                   | 16:00 | The Gilding, Dog-Ears; Rub-Out                                                        | 70–99  | 20 min     | open world               |
| 09:20                   | 16:20 | The Muster                                                                            | 51–58  | 25 min     | open world               |
| 10:00                   | 17:00 | World bosses: the Cairn, the Thumbprint                                               | 68, 78 | until dead | open world               |
| 11:00                   | 18:00 | [The Oral Exam](#the-oral-exam)                                                       | 10–99  | 15 min     | any town plaza           |
| **12:00**               | 19:00 | **The Triptych**; **The Gilding, ring 1**                                             | 40–99  | 45 min     | as above                 |
| **12:30**               | 19:30 | **The Unfinished Gallery**                                                            | 15–99  | 15 min     | Gallery Pass             |
| **13:00**               | 20:00 | **North Light** (90 min); **The Rub-Out**                                             | all    |            |                          |
| **13:30**               | 20:30 | **Spill Square**                                                                      | 15–99  | 15 min     | Square Ticket            |
| **14:00**               | 21:00 | **The Triptych**; **world bosses: Rose That Was Finished, the Footprint, the Crease** | 40–99  |            |                          |
| **14:30**               | 21:30 | **The Unfinished Gallery**                                                            |        |            |                          |
| **15:00**               | 22:00 | **The Gilding, ring 2**                                                               | 25–45  | 20 min     | open world               |
| **15:20**               | 22:20 | **The Muster**                                                                        | 51–58  | 25 min     | open world               |
| 16:00                   | 23:00 | World bosses: Grandmother Blot, the Old Hog                                           |        |            |                          |
| 17:00                   | 00:00 | The Rub-Out                                                                           |        |            |                          |
| 18:00                   | 01:00 | The Gilding, ring 3; world bosses: the Inkwell, Gall                                  |        |            |                          |
| 21:00                   | 04:00 | The Gilding, Dog-Ears; Rub-Out                                                        |        |            |                          |
| 21:20                   | 04:20 | The Muster                                                                            |        |            |                          |
| 22:00                   | 05:00 | World bosses: the Red Chalk Knight, the Five-Legged Horse, the Cairn, the Thumbprint  |        |            |                          |

Plus, all day: [Low Tide Crossing](#low-tide-crossing) twice per world day (every real hour), [Spillover and the
other Spill events](#odettes-clock) every three hours, [Scraper Sweeps](#scraper-sweeps) every 150 minutes in rings 2
and 3, and the gilt stragglers of [the Gilding](#the-gilding).

**Weekly:** Saturday 13:00 UTC [The Wall Holds](#the-wall-holds) (30 min); Sunday 13:00 UTC [The Hanging](pk-and-war.md#2-the-hanging)
(60 min, the territory war); Sunday 14:30 UTC the Triptych's **Grand Triptych** (60 min, weekly merit doubled).

**Season:** the season's world boss on the next page ([saga](../saga.md#seasons-every-season-is-a-new-page)) and,
in season 2, the [Tracer Tide](#seasonal-the-tracer-tide).

A player at 55 can do, in one prime-time evening, a Triptych, a Gallery, a Spill Square and a Muster, or swap any of
them for a world boss. Nobody can do everything; that is on purpose: the calendar is a menu.

---

## 2. Ticketed instance events

All three run in instances made for the event (one per group of entrants, more instances as players come: a format
gap, E1). Below 15 nobody needs them: the story is faster.

### The Unfinished Gallery

**The Blood Castle analogue.** Behind the Atelier's Long Gallery is a door that is only there on the half hour: the
Hand's gallery of **unfinished commissions**, every painting he was paid for in the First Draft and never delivered.
Its **Curator**, the ghost of the court's gallerist (**Master Varnam**), is still trying to deliver one, any one, to
anybody, so that the Hand's name is clean. He lets Wayfarers in on the half hour to fetch one.

| Grade | Levels | Pass             | Monsters                            | Shroud hp × | Rewards (all who finish)                   | The bearer (who delivers the brush)                               |
| ----- | ------ | ---------------- | ----------------------------------- | ----------- | ------------------------------------------ | ----------------------------------------------------------------- |
| I     | 15–29  | Gallery Pass I   | frame-blots, hangers (families 1–2) | 1           | xp_pct 0.15–0.25 by time left, glint       | Fibre ×3, magic roll, Frame Nail                                  |
| II    | 30–44  | Gallery Pass II  | + varnish wisps                     | 1.5         | xp_pct 0.12–0.18, Soot                     | Vellum ×1, rare roll 50 %                                         |
| III   | 45–59  | Gallery Pass III | + gilt-frame elites                 | 2           | xp_pct 0.08–0.12, Soot / Oak Gall          | rare roll, Inlay Chip                                             |
| IV    | 60–74  | Gallery Pass IV  | + the commission's figures (elites) | 3           | xp_pct 0.06–0.10, Oak Gall                 | rare roll, legendary 8 %, Fixative                                |
| V     | 75–89  | Gallery Pass V   | + champions with ghost-line affixes | 4           | xp_pct 0.05–0.08, Oak Gall, Lampblack 20 % | legendary 15 %, Gold Leaf 10 %                                    |
| VI    | 90–99  | Gallery Pass VI  | + a named commission each run       | 5           | xp_pct 0.03–0.05, Lampblack                | legendary 25 %, Gold Leaf 20 %, the season's Gallery cosmetic 2 % |

**Entry.** A **Gallery Pass** of the grade, combined at Tamsin's bench (`craft combine`) from one **Frame Nail** and one
**Varnish Drop** (both drop from any monster of the band at about 1 in 400, more from elites) and glint; or bought on
the Exhibition (passes and their parts trade; this is the MU ticket economy and a glint sink through the market tax).
Up to 10 players per instance, solo or in parties (parties share credit). Red names are refused ("Varnam does not
admit corrections").

**Phases** (the event quest's stages, 15 minutes in all):

1. **The Hangers** (up to 5 min): the gallery's doors are boarded from inside by frame-blots; kill 40 (shared count)
   to open the doors.
2. **The Shroud** (up to 5 min): the painting at the far end is covered with a dust sheet that fights back (a
   stationary boss-object with hp; adds pour out of its folds). Tear it down.
3. **The Brush** (the rest): behind the shroud, the painting is unfinished, and in its frame lies the commission's
   brush. One player picks it up (the **bearer**) and must carry it back to Varnam at the entrance. Every monster in
   the gallery hunts the bearer; if the bearer dies the brush drops where they fell. Everyone else's job is to keep
   the bearer alive.

**Rewards.** On delivery, everyone in the instance gets the tier rewards, scaled by the time left (MU's "remaining
time" bonus); the bearer and the bearer's party get the bearer column. No delivery: half xp for the phases cleared.

**Story tie.** Each grade's painting is a commission the player has heard of in the story: a portrait of the Lord
Steward (III), the Muster before the battle (IV), Ysolde's wedding portrait for a wedding that never happened (V).
After Act IV, Varnam says "Ah, you. He _did_ finish one, in the end. Her hands. I heard." **PK tie:** none: `pve`.

```json
{
  "id": "unfinished_gallery_iii",
  "zone": "hearthmere",
  "area": "long_gallery_door",
  "schedule": { "every": { "minutes": 120, "offset": 30 } },
  "duration_s": 900,
  "quest": "unfinished_gallery_iii",
  "requires": {
    "all": [
      { "level_ge": 45 },
      { "not": { "level_ge": 60 } },
      { "item_count_ge": { "item": { "material": "gallery_pass_iii" }, "count": 1 } },
      { "pk_points_le": 0 }
    ]
  },
  "scoring": [
    { "on": "kill", "points": 2 },
    { "on": "damage", "points": 0.002 },
    { "on": "deliver", "points": 500 }
  ],
  "tiers": [
    { "min": 40, "rewards": [{ "xp_pct": 0.1 }, { "gold": 300 }] },
    { "min": 400, "rewards": [{ "xp_pct": 0.15 }, { "item": { "material": "soot" } }] },
    { "min": 800, "rewards": [{ "xp_pct": 0.2 }, { "roll": { "rarity": "rare" } }] }
  ],
  "pvp": "pve"
}
```

The bearer's column is a `deliver` scoring of 500: only a delivery reaches the top tier. The "time left" bonus is a
format gap (E2); until then the tiers stand in for it.

### Spill Square

**The Devil Square analogue.** Odette's own event, from Act II: a **Spill** caught and held open in a square of old
paving at the bottom of Hearthmere's cellar, so the Atelier can drain it on the half hour instead of letting it pour
into the town. Wayfarers go down into the square and fight what comes out, wave after wave, for score.

| Grade | Levels | Ticket            | Waves (3 min each) and the Pourer                               | Rank rewards (top 3 of the instance)              |
| ----- | ------ | ----------------- | --------------------------------------------------------------- | ------------------------------------------------- |
| I     | 15–29  | Square Ticket I   | blots of families 1–3; the Pourer: a blot that splits           | magic roll; 1st: rare roll                        |
| II    | 30–44  | Square Ticket II  | + ink wisps; the Pourer gains a pool that slows                 | rare roll 50 %; 1st: rare roll, Inlay Chip        |
| III   | 45–59  | Square Ticket III | + overdrawn elites; the Pourer splits twice                     | rare roll; 1st: legendary 5 %                     |
| IV    | 60–74  | Square Ticket IV  | + Scrapers; the Pourer lifts players off the square (knockback) | rare roll ×2; 1st: legendary 10 %                 |
| V     | 75–89  | Square Ticket V   | + ghost-line champions                                          | legendary 8 %; 1st: legendary 20 %, Gold Leaf     |
| VI    | 90–99  | Square Ticket VI  | + one random world boss's echo as the fourth wave               | legendary 15 %; 1st: legendary 30 %, Gold Leaf ×2 |

- **Entry:** a **Square Ticket** of the grade, combined from **Blotting Sand** and a **Cork** (band drops, like the
  Gallery's parts) at Odette's counter. Up to 15 players per instance; solo entry; party members' scores add for the
  party's rank but rewards are per player. Red names refused.
- **Scoring:** kills (2 normal, 10 elite, 50 the Pourer's pieces), damage, healing done to others (Odette's rule: "A
  student who keeps others standing gets marked up").
- **Rewards:** every player gets xp_pct by score from the grade's band row, the same as the Gallery's (I 0.15–0.25,
  II 0.12–0.18, III 0.08–0.12, IV 0.06–0.10, V 0.05–0.08, VI 0.03–0.05), only for the first two ticketed runs of the
  day; the top three of the instance get the rank column.
- **Story tie, the clock:** a Spill Square instance that kills the Pourer drains one point off **Odette's Clock**
  ([below](#odettes-clock)). Players feel the shared stake: on bad days the Square is full. **PK tie:** none: `pve`.

### The Rub-Out

**The Chaos Castle analogue.** Chalk's exam. In the Slate Yard's cellar is a slate floor that Master Whiting wipes
from the edges in, and only what is still standing at the end has been drawn properly. Every Studio may enter; the
Rub-Out is the one Atelier event that admits red names ("The eraser doesn't read names").

- **Levels:** three brackets, 30–59, 60–79, 80–99. Up to 40 players per instance.
- **Entry:** an **Eraser Stub** (drop, Exhibition) and a glint fee that scales with the bracket (a sink).
- **Policy:** `arena` (spec §15): every player may hit every other player, no PK points, no item loss, no penalties.
  Party and Studio do not protect (it is every Wayfarer for themselves; party members are told so at the door).
- **Phases** (20 minutes): the floor shrinks in four steps (minutes 5, 10, 14, 17); outside the line is the wiped
  slate, which pulls players off (falling out is a loss). **Wipers** (erasure-blots) patrol and must be killed to
  loot the **chalk** that heals. The last player standing wins; at time, the player with the most kills.
- **Rewards:** winner: legendary roll, Gold Leaf, a token toward the title _The Last Line_ (5 wins) and the bracket's
  season cosmetic; top 5: rare roll; everyone: xp for Wiper kills, glint for player kills.
- **Story tie:** Whiting watches from a stool with a duster. After the Graduation she says: "You were still standing.
  That's all it ever was." **PK tie:** the safest place in the game to kill other players; outlaws come to train.

---

## 3. The Triptych

**The Tống–Kim analogue: a three-Studio battlefield.** A painting in three panels hangs in the Critique Hall; each
Studio's masters have painted their panel, and once a day the three panels are opened and the students fight in them
about the question the saga asks: what to do with the First Draft. The map is three panels joined at two **hinges**:

```text
  [ Sepia panel ]═hinge═[ Centre panel: the Easels ]═hinge═[ Graphite panel ]
          ╲                                                     ╱
           ╲════════════════[ Chalk panel ]════════════════════╱
```

Each Studio has a camp at the back of its panel (respawn, safe), and the centre has **three Easels** to capture.

| Bracket           | Levels | Entry                                                                                        | Instance size       |
| ----------------- | ------ | -------------------------------------------------------------------------------------------- | ------------------- |
| Novice Triptych   | 40–59  | a Studio member; a **Triptych Writ** (one free a day from the Studio master, more for glint) | up to 25 per Studio |
| Fellow Triptych   | 60–79  | the same                                                                                     | up to 25 per Studio |
| Laureate Triptych | 80–99  | the same; Fellow rep or higher                                                               | up to 25 per Studio |

**Schedule:** 06:00, 12:00 and 14:00 UTC, 45 minutes (10 minutes of sign-up at the Studio master before each); the
**Grand Triptych** on Sunday at 14:30 UTC, 60 minutes, merit doubled; it replaces Sunday's 14:00 run. An instance
holds at most 75 (spec §0: soft cap 80 per channel); more players open more instances.

**Scoring** (Studio score and personal **merit**):

| Action                                                                                                    | Studio points | Merit                                                        |
| --------------------------------------------------------------------------------------------------------- | ------------- | ------------------------------------------------------------ |
| Kill a player of another Studio                                                                           | 3             | 10, +2 per streak step (max +10); the victim's streak breaks |
| Kill a rival Studio's **Proxy** (a figure the master drew to lead; one per Studio, respawns every 10 min) | 30            | 50 to every attacker with ≥ 1 % damage                       |
| Hold an Easel (per minute)                                                                                | 2             | 1 per minute nearby                                          |
| Carry a pot of the centre's ink to your camp (`carry`; the carrier is slowed and marked)                  | 10            | 20                                                           |
| Heal or shield a Studio-mate                                                                              | —             | 1 per 1 % of their hp, capped                                |

**Balance.** A Studio with fewer players in the instance gets **Underdrawn** (a stacking buff, +5 % damage and
healing per 10 % of headcount behind the largest Studio, up to +25 %), and sign-up stops a Studio at 25 or at the
smallest Studio + 10, whichever is lower, with a queue for the next instance.

**Rewards:** the winning Studio's players: Studio rep, xp_pct 0.10 at 45–70 (the band's row; inside the daily sum);
the second: 0.07; the third: 0.05. Writs past the first of the day pay merit and rep, not xp. Personal merit buys **Triptych gear** at the Studio vendor (PvP sets with a Triptych
affix: less damage taken from players) and counts toward weekly ranks with titles (\_Underpainter*, _Glazer_, _Master
of the Panel_, a cape for the week's top 10 per Studio).

**Policy.** `war` (spec §15): Studio colours apply in the panel regardless of the player's mode, no PK points, no item
loss, death sends the player to their camp. **Story tie:** the panels are painted from the saga: the Sepia panel shows
the Cinder Wall, Graphite's the walking Studies, Chalk's the Slate Yard's wiped slates. After Act IV the centre panel's
Easels hold Ysolde's new hands, three times over (a memory of the event: `memory: true`).

---

## 4. Open-world events

### The Gilding

**The golden-invasion analogue.** Mistress **Ormolu**, an Erased illuminator from the First Draft court, wakes twice
a day per ring and gilds whatever she passes, then forgets she did it. For 20 minutes, gilt versions of the ring's
monster families spawn across the ring's zones (about 6 per zone, plus one **gilt elite** per zone at a known spot);
they shine on the minimap.

| Ring               | Times (UTC)  | Levels | Gilt elite example             |
| ------------------ | ------------ | ------ | ------------------------------ |
| 1 (the inner ring) | 00:00, 12:00 | 5–25   | the Gilt Kite (Kitefield)      |
| 2                  | 03:00, 15:00 | 25–45  | the Gilt Hog (the Rooting)     |
| 3, the sides       | 06:00, 18:00 | 45–70  | the Gilt Retainer (Old Court)  |
| The Dog-Ears       | 09:00, 21:00 | 70–99  | the Gilt Scarecrow (Strawmere) |

- **Entry:** none; any player in the ring. Kill credit is shared by every party with ≥ 10 % of the damage (spec §8.4
  threat credit), and a gilt monster more than 10 levels below the killer drops no casket, so a 99 gains nothing in
  ring 1.
- **Rewards:** each gilt monster drops a **Gilt casket** ([grind.md](grind.md#6-caskets)); a gilt elite drops three
  and a rare roll. Gilt monsters are where Gallery Pass and Square Ticket parts mostly come from.
- **Story tie:** Ormolu herself walks the ring during the event and can be talked to; she gilds the player's weapon
  (a 20-minute glow cosmetic) and asks each time whose it is. **PK tie:** the event uses each area's own policy: in
  territories (`normal`) players in combat modes fight over the gilt elites. That is the point of putting them there.

### Invasions

**The White Wizard / Red Dragon analogue: armies on timers.**

#### The Muster

From Term 7b on, every six hours (03:20, 09:20, 15:20, 21:20 UTC), Ysolde's sleeping knights wake in the Muster and
march on Ruddock in three columns (`ow:0:3` → `ow:1:3`). 25 minutes. Players hold three bridges (defend), kill the
column captains (each a named knight), and the last column's **Knight-Marshal** at the Ruddock gate.

- **Levels:** 51–58 (others may come, from 45: below 45 and above 68 the tiers pay nothing, so the fixed xp never
  overpays a low player). **Entry:** open world.
- **Rewards:** tiers by score (kills, defend, damage to captains): a fixed `xp` of 0.05/0.08/0.12 L at level 58 (not
  `xp_pct`, which would scale with a higher player's level), Studio rep, a rare roll at
  the top tier; the Knight-Marshal drops a **Muster Banner** (a material for Triptych gear) for every player with ≥ 1 %
  damage.
- **Fail:** if a column reaches Ruddock, the Studio camps are sacked for an hour (vendors leave; the waystone stays).
  `success_flag`: `muster_held`. **Story tie:** after `m7.11`, Linnet is sometimes at the head of a column; she never
  fights the player (her phase-aware AI picks another target), and Isel waves. After Graduation, Dame Hollis leads
  the columns home instead, and the event becomes **The Homecoming**: escort the knights back to the Keep (same
  times, same rewards). **PK tie:** Redfield is a territory (`normal`); the Muster itself is `pve`.

#### Scraper Sweeps

From Act III, every 150 minutes in one zone of rings 2 and 3 (picked by the hour), a Sweep of Scrapers comes through,
lifting NPCs and figures like pages. 15 minutes. Players protect the zone's NPCs (each an escort-in-place: stand near
them, kill the lifters), break the **Sweep-Mother**'s lifting frame, and put back what was lifted (an `interact` on
lifted outlines: Flay's glove from `m7.14` makes it faster).

- **Levels:** the zone's band. **Rewards:** tiers by NPCs saved and kills: xp_pct 0.05–0.15 for the first Sweep of the
  day only (the reward quest is `repeat: Daily`; later Sweeps pay glint and tokens), glint, a Kneeler's
  token (Flay's vendor in Sanguine Keep after Act IV: cosmetic hands, a Scraper-glove mount ribbon).
- **Fail:** lifted NPCs are gone for an hour; their shop or quest is closed with a note ("Back soon. I think.").
  **Story tie:** the first Sweep is `m6.04` (Leafmould). After the Gutter, Sweeps become **Put-Backs**: Scrapers who
  stopped hoping come asking to be put back themselves (same event, the enemies become escorts). **PK tie:** none
  extra; the zone's own policy.

### Odette's Clock

**The shared state of the Spills.** From the Act II world change (`m4.11`), Odette's outline in her shop tracks the
number of **open Spills on the server** (a server counter, format gap E3). Spills open on their own timers in every
ring (the Spill events: P1's `spillover`, every 180 minutes, offset 30, is the ring-1 one) and close when players
close them.

| Open Spills (server) | Odette                     | What changes                                           |
| -------------------- | -------------------------- | ------------------------------------------------------ |
| 0–4                  | solid, cheerful, humming   | her tonics 10 % cheaper                                |
| 5–9                  | a little thin at the edges | nothing                                                |
| 10–14                | faint; she sits down a lot | her daily changes to "Close one for me" (+50 % reward) |
| 15+                  | barely there; she whispers | **Spill Night** triggers (below)                       |

**Spill Night** (`trigger`): every open Spill pours at once for 20 minutes across all rings; Spill Square's next run
is free (no ticket); closing a Spill in the open world pays triple. It ends by itself; the counter resets to 5.
**Story tie:** Odette never says what happens if she fades all the way; the [Odette Fading](npc-chains.md#odette-fading)
chain is about the player finding out. **PK tie:** the Pumice eats wars: unlawful kills in the last day add to the
Spill spawn rate ([saga](../saga.md#pk-and-war-in-the-story)), so a bloody day makes Spill Night likelier.

### Low Tide Crossing

At Gullhaven (Saltreach), the causeway to drowned Brinewick is dry only at low tide: twice per world day (world
hours 5–8 and 17–20; a world day is two real hours, so each low tide is 15 real minutes, every real hour). P1
`world_hour` schedule.

- **Levels:** 21–25 (rewards scale to 25; anyone may cross). **Entry:** open world.
- **What:** Brinewick's drowned market opens for the tide: an Erased market with **drowned bells** for sale (a
  five-piece cosmetic set), salvage spots, and Shellsnaps in the streets. When the tide turns, a `survive`: get back
  across before the water closes over the causeway (the sea pulls players into Brinewick Deep's entrance).
- **Rewards:** salvage materials, glint, drowned-bell pieces (weekly, [grind.md](grind.md#3-every-week)).
- **Story tie:** Sir Brannoc's door is at the end of the causeway (Act II); at low tide a player can knock. **PK
  tie:** Tidestones is a territory (`normal`); the causeway is narrow.

### The Oral Exam

**The quiz event.** Daily at 11:00 UTC (18:00 UTC+7), the **Registrar** appears in every town's plaza and asks twenty
questions about the world, one every 40 seconds. Players answer by standing in one of four chalk circles (A–D) when
the bell rings (a `plates`-like answer, format gap E4: a `quiz` table of questions and answers).

- **Levels:** 10+. **Entry:** be in a plaza.
- **Rewards:** xp_pct 0.005 per right answer (max 0.10, from the band's daily sum), Strong Tea for 15+, and the title \_Top of
  the Class* for a 20/20 (once).
- **Questions** come from the story the player can know (a pool per level band, never spoilers above the band): "What
  does a red pencil mark mean at the Atelier?", "How many legs does the Hand's horse study have?", "Who kept the door at
  Brinewick?". **Story tie:** the Registrar is the Atelier's oldest functionary and remembers every answer anyone
  gave; after Graduation, one question is about the player ("What did the Wayfarer say to Goody Gosling?" with the
  player's own answer as the right one).

### The Wall Holds

**Weekly, Saturday 13:00 UTC, 30 minutes.** The overdraw throws a horde at Sepia's **Cinder Wall** (`ow:-2:-1`). Every
Studio defends (the one event where the Studios' banners fly together), on three gates and the wall-walk. Ends with
the **Overdrawn Colossus** at the main gate.

- **Levels:** 40+ (scaled to 45–70 for rewards; Dog-Ears players get Dog-Ears materials). **Entry:** open world.
- **Rewards:** tiers by score: xp_pct 0.10/0.15/0.20 (a weekly; inside the band's sum), a rare roll, a legendary
  roll at the top tier (10 %, G9), Studio rep for all three Studios.
- **Memory:** if the wall falls (`success_flag` not set), Kilnside is scorched for the week (a look; its smith charges
  more) and a weekly "Rebuild the Wall" quest opens for all. **Story tie:** Master Gall, in person, on the main gate;
  her line when it holds: "There. That's what a wall is for." **PK tie:** `pve` during the event (no Studio fights on
  the wall; it is the only truce in the calendar).

### Seasonal: the Tracer Tide

Season 2 only (Tracing Paper). Tracer Spills that finish the cells around them; a server-wide tide of Tracers once a
day at 13:30 UTC replaces that slot's Spill Square for the season. Designed with the season.

---

## 5. World bosses

**One or two per ring, on timers** (spec §14.4: a 20-minute warning to the zone, contribution ≥ 1 % of the boss's hp
in damage or healing to qualify, personal loot once a day per boss, rolled per player). Each is a story figure met
first in the story as a personal or co-op fight, then made a world boss: the player meets it once alone and then
for real with everyone.

| Boss                           | Zone                        | Level | Spawns (UTC)                                             | Met first in       | Policy at the spot | Signature loot (once a day per boss)                               |
| ------------------------------ | --------------------------- | ----- | -------------------------------------------------------- | ------------------ | ------------------ | ------------------------------------------------------------------ |
| **Grandmother Blot**           | the Shallows (Reedmarsh)    | 20    | 02:00, 16:00                                             | Act II             | safe (below PK)    | rare roll; _Lullaby_ emote (1 %); Inlay Grain ×3                   |
| **The Inkwell**                | the Tidestones              | 25    | 04:00, 18:00                                             | Act II (Brinewick) | normal (territory) | rare roll; ink-black dye 2 %; Soot ×5                              |
| **The Old Hog of Hoarwood**    | the Rooting                 | 33    | 02:00, 16:00                                             | `m5.07`            | normal (territory) | rare roll; _Old Hog's Tusk_ unique 1 %; Soot ×5                    |
| **Gall the Unwashed**          | the Clinker                 | 45    | 04:00, 18:00                                             | Act III (`m6.*`)   | normal             | rare roll ×2; legendary 3 %; Oak Gall ×2                           |
| **The Red Chalk Knight**       | Redfield                    | 54    | 08:00, 22:00                                             | `m7.10`            | normal (territory) | rare roll ×2; legendary 4 %; Muster Banner ×3                      |
| **The Five-Legged Horse**      | the Studies                 | 62    | 08:00, 22:00                                             | `m7.17`            | normal (territory) | rare roll ×2; legendary 5 %; a five-legged mount cosmetic 0.5 %    |
| **The Cairn**                  | the Scree                   | 68    | 10:00, 22:00                                             | `m7.22`            | normal             | legendary 6 %; Lampblack ×1                                        |
| **The Thumbprint**             | the Rick (Strawmere)        | 78    | 10:00, 22:00                                             | `md1.*`            | normal (territory) | legendary 8 %; Lampblack ×2; Gold Leaf 5 %                         |
| **The Rose That Was Finished** | Stillgarden (Roseheath)     | 85    | 14:00                                                    | `md2.*`            | normal             | legendary 10 %; a Stillgarden unique 1 %                           |
| **The Footprint**              | Ring Hollow (Capwood)       | 92    | 14:00                                                    | `md3.*`            | normal (territory) | legendary 12 %; Inkbound piece (tier III+) 3 %                     |
| **The Crease**                 | the Last Fold (Silverbirch) | 99    | 14:00; and Sun 15:30 (the week's "Great Crease", hp × 3) | `md4.*`            | normal (territory) | legendary 15 %; Inkbound 5 %; the season's world-boss cosmetic 1 % |

- **Entry:** open world, inside the boss's level window (level − 5 to level + 10). Contribution ≥ 1 %. Kill credit for the zone's "first kill of the day" is recorded on the
  Long Wall in Hearthmere (the top party's names, `memory: true`).
- **Tier scaling:** in world tier III and IV the same bosses drop tier loot (spec §14.1) and their hp scales with the
  number of qualifying players (up to 60).
- **Story tie:** each boss has one line it says when the 20-minute warning goes out, heard by the whole zone
  ("Grandmother Blot is humming."; "The Old Hog has smelt you."; "Somebody has put a thumb on the page.").
- **PK tie:** bosses in territories are where the Studios meet outside the war: players in Studio colours fight for
  the spot while the boss is up (the boss does not care). Lawful kills only; the area's policy applies.

```json
{
  "id": "old_hog",
  "zone": "hoarwood",
  "area": "the_rooting_wallow",
  "schedule": { "daily": { "at": 120 } },
  "duration_s": 1800,
  "quest": "old_hog",
  "requires": { "all": [{ "level_ge": 28 }, { "not": { "level_ge": 44 } }] },
  "scoring": [
    { "on": "damage", "points": 0.01 },
    { "on": "heal", "points": 0.01 }
  ],
  "tiers": [{ "min": 1, "rewards": [{ "roll": { "rarity": "rare" } }, { "gold": 400 }] }],
  "success_flag": "old_hog_down",
  "memory": true
}
```

(Two rows, `old_hog_a` at 120 and `old_hog_b` at 960 (`daily`), give 02:00 and 16:00; `every` only fits intervals
that divide the day. The band ceiling (33 + 10) keeps a 99 from taking the kill before the band qualifies. Every world
boss has the same rule: its level − 5 to its level + 10. P1's sample `the_inkwell` row (`every 240`) is a format test;
the story's Inkwell is two `daily` rows at 04:00 and 18:00. The "1 % of hp" contribution floor and once-a-day personal
loot are spec §14.4 rules in the sim, not event fields; `tiers.min` stands in for the floor in P1: format gap E5.)

---

## 6. Format gaps (P1 → P23/P24)

**P23 closed E1, E6, E8 and E2's time-left bonus** (`instance`, `zones` / `zone_pick`, `gate_s`, `tiers[].time_left_mul`; as built: [mmo.md §12.6c](../../specs/mmo.md)). **P15 closed E2** (rank part: `tiers[].rank_le`), **E3** (world `counters` and the
`counter` schedule), **E4** (puzzle kind `quiz`, one row per question set) and **E9** (`chance`); **E10** can use a G1
counter.

| #   | Gap                                                                                           | Workaround in P1                                                                 | Proposed                                                                                  |
| --- | --------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| E1  | **Event instances** (one instance per entrant group, more as players come; party/solo entry)  | the event's quest teleports into a dungeon (`teleport(dn.*)`), one row per grade | `EventDef.instance: {dungeon, max_players, gate_s}` (saga deviation 5)                    |
| E2  | **Time-left bonus** (Gallery) and **rank rewards** (Spill Square, Rub-Out top 1/3/5)          | score tiers                                                                      | `tiers` gains `rank_le` and `time_left_mul`                                               |
| E3  | **Server counters** (Odette's Clock: open Spills) and a **trigger** that fires on a threshold | a `trigger` event started by an admin                                            | `server_counters` table + condition `server_counter_ge` + `start_event` from the counter  |
| E4  | **Quiz** (the Oral Exam)                                                                      | none                                                                             | `quiz` table `{id, band, questions: [{text key, answers: 4, right}]}`; puzzle kind `quiz` |
| E5  | World boss contribution floor as a **percentage of hp**                                       | `tiers.min` on damage points                                                     | scoring `damage_pct` or a boss-side rule (spec §14.4, P24)                                |
| E6  | **Multi-zone events** (the Gilding covers a ring; Sweeps pick a zone)                         | one event row per zone with the same schedule (generated rows)                   | `EventDef.zones: [..]` or `zone_pick: {pool, by: hour}`                                   |
| E7  | **A Studio battlefield**: per-Studio scores, caps, Underdrawn buff, merit currency            | the event's `scoring` per player only                                            | `EventDef.sides: house` with per-side score, caps and a balance boon (P28)                |
| E8  | A **pre-phase gate** that opens 5 minutes before the start                                    | a schedule 5 minutes earlier and a first stage that waits                        | `EventDef.gate_s`                                                                         |
| E9  | A **chance** on an event reward (a 10 % legendary roll, a casket's Gold Leaf)                | the same as [grind.md](grind.md#8-format-gaps-p1--p15p23) G9: a `roll` on a drop table | `Reward::Chance` (G9)                                                                     |
| E10 | **Only the first two ticketed runs a day pay xp**; Triptych Writs past the first pay no xp     | a bound tally item per run (G1)                                                   | a G1 counter per event family, read by the reward step                                     |
| E11 | **Shared kill credit** (every party with ≥ 10 % of the damage) and **no casket from a gilt more than 10 levels below** the killer | event code in the spawner                                                         | `EventDef.credit: { min_damage_pct, max_level_gap }`                                       |
