# PK, the Studios at war, cargo and penance

The PvP content of the saga. The rules are mmo.md §15 with the owner's answers; [the saga](../saga.md#pk-and-war-in-the-story)
gives each rule its lore name (Training, Studio colours, Uncapped ink, Smudged, Corrected, Struck through, the Copy
Room, the Wash, Confiscation). This file is the content built on them: the weekly territory war, the battlefields'
PK side, cargo runs, Challenges and bounties on red names, the arena, and the way back from red. Nothing here changes
a rule; where content needs something the rules do not give, it is listed as a gap.

**Three content rules** keep PK from eating the game (the owner wants PK, not griefing):

1. **No one is a target without choosing.** Below 20 nobody is (spec §15.2). Above it, a player in **Training**
   (Peace) is untouchable outside war zones (owner answer 4). Every PK reward in this file needs the player to opt in:
   a combat mode, a Studio war, a cargo run, a Challenge filed against a struck-through name.
2. **Kill quests only where killing is lawful.** A `kill_player` objective is only ever in a `war`, `arena` or event
   area, or names a Challenge target. No quest pays for killing players in a `normal` area.
3. **The story never stops for PK.** Story instances, dungeons and the main quest's personal phases are `pve`. A red
   name can always finish the story.

---

## 1. Where PK is, at a glance

| Place or event                                                  | Policy (spec §15.4)             | PK points  | Items drop     | Levels   |
| --------------------------------------------------------------- | ------------------------------- | ---------- | -------------- | -------- |
| Towns, waystone rings, quest hubs, the Atelier                  | `safe`                          | —          | —              | all      |
| Open zones that are not territories                             | `normal`                        | yes        | red names only | 20+      |
| Territories ([list](#territories)) outside the Hanging          | `normal`, Studio holdings apply | yes        | red names only | 20+      |
| A territory during [the Hanging](#2-the-hanging)                | `war`                           | no         | no             | 20+      |
| [The Triptych](events.md#3-the-triptych)                        | `war`                           | no         | no             | 40+      |
| [The Rub-Out](events.md#the-rub-out)                            | `arena` (free-for-all)          | no         | no             | 30+      |
| The Critique Hall (arena 1v1, 2v2, 3v3), duels                  | `arena` / duel                  | no         | no             | 20+      |
| [Cargo runs](#4-cargo) (the carrier)                            | the area's, carrier opted in    | lawful     | the cargo only | 30+      |
| [Smudge Camps](#smudge-camps)                                   | `normal`                        | yes        | red names only | 20+      |
| Dungeons, raids, Spills, Gallery, Spill Square, story instances | `pve`                           | —          | —              | all      |
| World boss spots, the Gilding, the Muster, Sweeps               | the area's own                  | the area's | red names only | the band |

---

## 2. The Hanging

**The weekly territory war** (spec §15.7). Every Sunday, the Atelier hangs the week's best work in the Gallery, and the
week's best work is decided in the field: each **territory** is a wall of the Gallery, and the Studio that holds it
hangs its work there for the week. Students call the whole Sunday "the Hanging".

### Territories

Fifteen zones, by band (the zone table's `Territory` column). The Hanging runs in all of them at once. Each
territory has a **level window**: its joining level to 15 above it (the last two Dog-Ears run to 99), so a 99 cannot
farm the Withy Fens' 20s and each band has its own war.

| Ring    | Territory                  | Levels (window) | Keeper (neutral elite, respawns every 15 min in the war) |
| ------- | -------------------------- | -------------- | -------------------------------------------------------- |
| 1       | The Withy Fens `ow:-1:1`   | 20–35            | the Eel-King of the Weirs                                |
| 1       | The Tidestones `ow:-1:-1`  | 20–35            | a Drowned Bellman                                        |
| 2       | The Hush `ow:0:-2`         | 25–40            | the Hush (a fir that walks)                              |
| 2       | The Rooting `ow:2:0`       | 28–43            | a Bristlehog sow                                         |
| 2       | The Amber `ow:0:2`         | 33–48            | a thing caught in resin                                  |
| 2       | The Ashfall `ow:-2:0`      | 38–53            | an Ash Warden                                            |
| 3       | Old Court `ow:3:0`         | 45–60            | a Retainer of the Long Table                             |
| 3       | Redfield `ow:1:3`          | 48–63            | a Red Chalk Knight's squire                              |
| 3       | Sanguine Keep `ow:-1:3`    | 52–67            | a drowned-armour Warden                                  |
| 3       | The Studies `ow:-3:0`      | 56–71            | a walking Study of a dog                                 |
| 3       | The Hand's Stair `ow:0:-3` | 62–77            | the Stair's Usher                                        |
| Dog-Ear | The Rick `ow:3:-3`         | 70–85            | a Tracer of the Harvest                                  |
| Dog-Ear | The Hips `ow:3:3`          | 77–92            | a Thorn Gardener                                         |
| Dog-Ear | Ring Hollow `ow:-3:3`      | 84–99            | a Fairy-Ring Dancer                                      |
| Dog-Ear | The Last Fold `ow:-3:-3`   | 91–99            | a Folded Man                                             |

### How it runs

- **When:** Sunday 13:00–14:00 UTC (20:00 UTC+7); sign-up is not needed. At 12:50 every territory warns its zone;
  at 13:00 its areas switch to `war`: Studio colours apply to everyone in a Studio whatever their mode, no PK points,
  no item drop, death sends the player to the nearest waystone outside the zone (a 30-second walk back).
- **Who:** any Studio member inside the territory's level window. The war runs on the zone's **war channels**;
  everyone else in the zone (no Studio, outside the window, or in a story phase) is moved at 12:59 to a `pve` channel
  of the same zone ("The Proctors are clearing the hall for the hanging."), so the story never stops for PK (content
  rule 3): the Tidestones' Low Tide Crossing and the Brinewick Deep entrance stay open on that channel.
- **Hooks:** each territory has three **Hooks** (great picture hooks in iron frames, at fixed spots). Capturing a Hook
  is `interact` (5 s, broken by damage) and then `hold`: the Hook carries the Studio's colour until another Studio
  takes it.
- **Score** (`EventDef.scoring`, per Studio, summed over the zone's channels by the API, spec §15.7):

  | Action                                            | Studio points |
  | ------------------------------------------------- | ------------- |
  | Each Hook held, per minute                        | 5             |
  | Capture a Hook (it was another Studio's for ≥ 2 min; a Hook scores a capture at most once per 5 min) | 20 |
  | Kill the Keeper (top-damage Studio)               | 40            |
  | Kill a player of another Studio (not the same victim again within 2 min) | 2 |
  | Hold all three Hooks at the end (the "full wall") | 100           |

- **End:** the highest score takes the territory for the week; ties go to the holder. The result is announced on
  `mmo:world` and the Gallery wall of each territory changes to the winner's work (its Studio's colours, and the
  emblem of the Circle that scored most for it).

### What holding gives

The holder's buff in that zone is the Studio flavour of [the Studios table](../saga.md#the-studios-the-houses)
(Sepia: stable spawns, cheaper repair, proctor patrols, a named-elite rota; Graphite: ghost-shops and ghost-caches,
double Memories; Chalk: spawns and nodes redrawn weekly), plus Laurel points and a share of the zone's vendor and
market tax (spec §15.7). The Circle whose emblem hangs gets the share for its treasury.

### Rewards

Per player, by personal score in any one territory (kills, captures, holds, damage to the Keeper):

| Tier | Personal score | Rewards                                                                                 |
| ---- | -------------- | --------------------------------------------------------------------------------------- |
| 1    | 20             | xp_pct 0.10, Studio rep 50                                                              |
| 2    | 120            | xp_pct 0.20, Studio rep 150, a **Hanging chest** ([grind.md](grind.md#6-caskets))       |
| 3    | 300            | xp_pct 0.30, Studio rep 300, Hanging chest, a rare roll                                 |
| win  | the Studio won | + 100 rep, the territory's weekly title (_Hung in the Withy_ … _Hung at the Last Fold_) |

```yaml
- id: p.hanging.withy
  kind: faction
  level: 22
  giver: event(e.hanging.withy)
  requires: level_ge(20) & !level_ge(36) & (house_is(sepia) | house_is(graphite) | house_is(chalk))
  repeat: Weekly
  group: Solo
  stages:
    - id: hang
      objectives: [Contribute e.hanging.withy]
  # rewards come from the event tiers
```

```json
{
  "id": "hanging_withy",
  "zone": "withy",
  "area": "withy_hooks",
  "schedule": { "weekly": { "day": "sun", "at": 780 } },
  "duration_s": 3600,
  "quest": "p_hanging_withy",
  "requires": { "all": [{ "level_ge": 20 }, { "not": { "level_ge": 36 } }] },
  "scoring": [
    { "on": "capture", "points": 20 },
    { "on": "defend", "points": 5 },
    { "on": "player_kill", "points": 2 },
    { "on": "kill", "points": 1 }
  ],
  "tiers": [
    { "min": 20, "rewards": [{ "xp_pct": 0.1 }, { "faction_rep": 50 }] },
    { "min": 120, "rewards": [{ "xp_pct": 0.2 }, { "item": { "material": "hanging_chest" } }] },
    { "min": 300, "rewards": [{ "xp_pct": 0.3 }, { "roll": { "rarity": "rare" } }] }
  ],
  "pvp": "war",
  "memory": true
}
```

(One row per territory; the per-Studio score, the territory owner and the tax share are spec §15.7's, not event
fields: gap W1.)

**Story tie.** The Hanging starts in Term 4 with the first territory: `m4.04.the_withy_fens`
([main-act-2.md](main-act-2.md)) brings the player to the Withy Fens' first Hook as a tour at level 20. After the Gutter the
Gallery's walls show what the Pumice ate: every territory lost in a week with many unlawful kills hangs a grey patch
("The Pumice was here first"). **Linnet** hung a Graphite wall in Term 5 and is proud of it; after Act IV a
player who wins the Hanging at the Hand's Stair finds her name pencilled beside theirs.

---

## 3. Battlefields and free-for-all

- **[The Triptych](events.md#3-the-triptych)** (daily, 40+): the three-Studio battlefield; `war` policy. Its PK
  rules: kills of other Studios score merit with streaks, killing the same player again within 2 minutes scores
  nothing (anti-farming), and respawn protection is 5 s at the camp (spec §15.2). Merit buys Triptych gear (less damage
  from players), which also helps in the Hanging.
- **[The Rub-Out](events.md#the-rub-out)** (six times a day, every four hours, 30+): the free-for-all on the shrinking slate floor;
  `arena` policy with every player their own team. The only Atelier event that admits red names.
- **The Critique Hall** (always open, 20+): Solo, Pair and Trio Critiques (arena 1v1, 2v2, 3v3, spec §15.8; gear
  normalised to the bracket). The season ladder's ranks are **Sketch, Study, Drawing, Painting, Masterpiece**; each
  win pays **Critique marks** (a currency for PvP cosmetics and the arena set), and the season's top 100 per bracket
  get the title _Hung in the Hall_ and a frame for their portrait.
- **Critiques (duels):** any two players, the chalk circles in every town square and anywhere outside a safe area
  (spec §15.8: to 1 hp, no penalty). The Atelier's flavour: the loser's outline gets a red tick for an hour, which
  is only a cosmetic.

---

## 4. Cargo

**The Võ Lâm escort-run pattern: carry something valuable across dangerous ground, and anyone may try to take it.**
Two kinds, both opt-in, both at 30+.

### Registered letters

Postmistress **Ada Inkle**'s most valuable post ([the Ink Post](grind.md#ink-post-rounds)) goes **registered**: a
sealed satchel of wax-stamped letters, too valuable for a courier blot, for a town two or three zones away, over at
least one territory.

- **Take:** at any Ink Post counter, 3 a day, level 30+, **in a combat mode** (not Training: owner answer 4 makes a
  Peace player untouchable outside war zones, and that holds here too). Switching to Training during the run fails it
  and returns the satchel to Ada (gap W7). Taking it puts the carrier into **Sealed** for the run: a red-wax mark over
  their head, and **anyone in a combat mode may attack a Sealed carrier lawfully** (as if they were an aggressor, spec
  §15.3). The carrier cannot use waystones or mounts faster than a walk while Sealed (a 25 % slow). That is the
  consent: the satchel says so on its label ("Registered. Do not carry unless you mean it.").
- **Timer:** 15–25 minutes by distance (`timer_s`); late delivery pays half.
- **Death:** the satchel drops as **public** loot (the cargo only; the carrier's own items are safe unless they are
  red). Whoever picks it up becomes Sealed in turn and has two choices:
  - deliver it to the addressee: a **finder's fee** (half the reward), and Ada marks them a "good neighbour";
  - take it to the fence at a [Smudge Camp](#smudge-camps) and open it: **glint worth at most 40 % of the delivery
    pay**, no casket, and +1 PK point ("Opening the post. Shame on you."). The fence pays **nothing** when the opener
    and the carrier share an account or were in a party in the last 30 minutes, so robbing your own runs never beats
    delivering them. The fence never asks; the server does.
- **Reward:** xp_pct 0.04, glint (high: a registered run is the best glint per hour of any repeatable in its band),
  2 Post stamps, and a 10 % chance of a **Wax Seal** (a material for the Ink Post cosmetics).

```yaml
- id: p.cargo.registered
  kind: cargo
  level: 40 # one row per band: 30, 40, 50, 60, 70, 80, 90
  giver: npc.ada_inkle
  requires: level_ge(30) & pk_points_le(2) # & in a combat mode: gap W7
  repeat: { cooldown: 0 } # 3 a day: a counter (gap G1)
  timer_s: 1200
  stages:
    - id: seal
      objectives: [Talk npc.ada_inkle]
      on_complete: [give_item(it.registered_satchel), grant_boon(boon.sealed)]
    - id: carry
      objectives: [Carry it.registered_satchel @area.<town>.ink_post]
  fail_if: !item_count_ge(it.registered_satchel , 1)
  rewards: { xp: 0.04L, glint: 600, items: [it.post_stamp ×2] }
```

### Studio supply carts

Each Studio's quartermaster (Bede, Old Lettice, Kit Chalker) sends a **supply cart** from the Studio's camp in a
territory's nearest town to its outpost in the territory: ink for Sepia's wall, tracing paper for Graphite's ghost-shops,
fresh slates for Chalk. A party escorts it.

- **Take:** party of 2–5 of the Studio, 2 a day, the territory's joining level. The cart is an escort NPC on a path
  (`escort`, follow radius 15); players of the other two Studios in a combat mode see it on the minimap and may attack
  it (and its escorts, lawfully, while they are within 20 units of it: they are **Carting**).
- **Fail:** the cart's hp reaches 0; its load spills as **public** material piles (Soot, Oak Gall, Lampblack by band)
  that anyone can pick up. The attackers' Studio gets 10 Laurel points.
- **Reward:** Studio rep 100, glint, a material bundle of the band, and 5 Laurel points; if the Studio holds the
  territory the outpost's buff lasts an hour longer.

**Story tie.** In Term 6, Sepia's carts to the Cinder Wall are the reason the Wall holds ([The Wall Holds](events.md#the-wall-holds));
a Studio that runs no carts in a week fights the Wall with fewer defences (a −10 % gate hp, `memory`). After Act IV,
Graphite's carts carry First-Draft townsfolk's letters home, and its quartermaster reads one out every time.

---

## 5. Challenges and red-pencil bounties

### A Challenge

The spec's **vendetta** (§15.1: 30 minutes, 3 a day, level 30+, costs gold, shown to the target). It is filed at the
**Desk of Grievances** in the Critique Hall, kept by **Clerk Quire**, who reads every grievance aloud.

- **Target:** only a player with PK points ≥ 1 or in a combat mode (the open point of saga deviation 3 is closed
  this way: a Challenge never reaches a Peace player with a clean name), within 15 levels of the challenger.
- **Cost:** 50 glint × the challenger's level (a sink). The target gets a red-ink letter on screen ("A Challenge has
  been filed against you by …") and the challenger's position on their map for the 30 minutes; the challenger sees
  the target's zone.
- **Content:** a `pk` quest wraps it so it shows in the journal and the kill is recorded:

```yaml
- id: p.challenge
  kind: pk
  level: 30
  giver: npc.clerk_quire
  requires: level_ge(30)
  repeat: { cooldown: 0 } # the spec's 3-a-day limit holds
  timer_s: 1800
  stages:
    - id: file
      objectives: [Signal] # the vendetta action runs signal(p.challenge): gap W8
    - id: settle
      objectives: [KillPlayer] # only the vendetta's target counts: gap W8
  rewards: {} # no reward: a grievance is not a job
```

### Red Pencil Notices on struck-through names

Proctor Hask's [Red Pencil Notices](grind.md#red-pencil-notices) grades IV and V include, at random, a **notice on a
struck-through name** (a player at ≥ 5 points who has been online in the last day). Taking one **files a free
Challenge** against that player (the spec's vendetta, its cost waived), so the kill is lawful through the existing
rule.

- One such notice per hunter a day; at most three open notices on any one name; the named player is told "Hask has
  posted your name", and their minimap shows the hunters within 40 units.
- **Reward** for the kill: Red Pencil Seals, glint, and the notice's xp (0.03 L). The named player loses nothing more
  than a red name's death already costs (spec §15.5: xp, and public item drops: Confiscation).
- **Lore:** Hask: "I don't approve of bounty hunters. I approve of correction. You'll find the difference is
  paperwork."

---

## 6. Penance: the way back from red

Red has to be survivable without becoming a dead end (saga: Smudge Camps). Three ways down, all cheap in time.

### The Wash

A **penance shrine** outside every town (spec §15.6): a stone basin with a dipper. A red name takes the day's Wash: carry
water from somewhere awkward (a spring on a cliff, a fountain in a Spill-touched yard, the sea at Gullhaven at low tide)
and pour it in. −1 point; once a day per shrine, three shrines a day at most.

```yaml
- id: p.the_wash
  kind: pk
  level: 20 # one row per ring, the water source in the ring
  giver: area(area.<town>.wash_basin)
  requires: !pk_points_le(0)
  repeat: Daily
  stages:
    - id: fetch
      objectives: [Carry it.wash_dipper @area.<town>.wash_basin]
      on_enter: [give_item(it.wash_dipper), mark_map(area.<ring>.awkward_spring)]
  rewards: { pk_points: -1 }
```

The basin's water shows a little more of the player's outline every time; after ten Washes in a season, the title
_Washed Clean_ (cosmetic).

### The Copy Room

The jail (spec §15.6: killed by a proctor at ≥ 5 points, 10 minutes × points of online time). Clerk **Mottram** sets
each prisoner to copy the Hand's practice sheets: a tracing minigame (a seeded `order` puzzle: trace the strokes in
the order the Hand drew them). Each sheet copied takes a point off (`p.copy_room.sheet`, repeatable in the jail, at
most one per 5 minutes) and shortens the sentence. Over a season the sheets are the [Copy Room mystery](npc-chains.md#the-copy-room):
the oldest ones shake.

### Smudge Camps

One per ring and one in the Dog-Ears: a fenced `normal` area outside a territory with a **fence** (buys loot,
opens stolen post), a repairer at double price, a Wash basin, a waystone that admits red names, and **no stash and no
market**. Dangerous: anyone in a combat mode may be there.

| Ring    | Camp             | Where                                  | Fence               |
| ------- | ---------------- | -------------------------------------- | ------------------- |
| 1       | the Blot Yard    | the Withy Fens, by the weirs           | Nib Sallow          |
| 2       | Soot Hollow      | the Ashfall's old charcoal pits        | Mother Kettle       |
| 3       | the Underdrawing | the Studies, under a study of a bridge | the Crossed-Out Man |
| Dog-Ear | the Chaff        | the Rick, behind the last stook        | Hayward Snell       |

The fences have a daily of their own, **Smudge Work** (`r.d.smudge_work`: gather or kill in the territory, no PK), so
a red name can earn while they fade.

---

## 7. PK in the story

- **Term 4 (level 20):** the first territory. `m4.04.the_withy_fens` brings the player to a Hook in the Withy Fens, and Proctor Hask
  explains the modes (the tutorial for the mode button, `kind: pk`, no kills needed): "You can go out in Studio
  colours, or Circle colours, or with your ink uncapped. You will be judged for all three, but only the last one by
  me."
- **Term 6:** Mother Rasp's Scrapers lift outlines; the story explains why the Pumice feeds on unlawful kills (the saga
  rule: unlawful kills in a day nudge the Spill rate). The first Triptych opens at 40.
- **Term 7:** Redfield is a territory and the Muster's columns march past its Hooks; Studio fights over the Hooks while
  the Muster runs are common, and the event stays `pve` itself.
- **Graduation:** Journeymen's names are read at the Hanging's next Sunday, before the war starts.

## 8. Gaps

| #   | Gap                                                                             | Workaround                                                                   |
| --- | ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| W1  | Per-Studio event score, territory owner election and tax share in data          | spec §15.7 code; the event row holds the per-player tiers only               |
| W2  | **Sealed** / **Carting**: a temporary state that makes a player a lawful target | a boon that the PvP check reads (a coded boon flag, like the aggressor flag) |
| W3  | The cart's load as public material piles (the satchel is covered: P1 `carry` drops cargo on death for anyone) | a coded spill on the escort NPC's death           |
| W4  | A Red Pencil Notice that files a vendetta at no cost                            | a `start_vendetta(target)` action                                            |
| W5  | Daily limits by count (3 registered letters, 2 carts, 3 Washes)                 | three (two) `repeat: daily` rows chained by `offer_quest`; counters (G1) later |
| W6  | Same-victim anti-farming window (Triptych and Hanging), Hook capture cooldown  | a scoring rule in the battlefield code (gap E7)                              |
| W7  | A condition on the player's **PK mode** (cargo needs a combat mode; Peace fails it) | `fail_if` on a coded `boon.sealed` that the mode switch removes            |
| W8  | **Vendetta** in quests: a `signal` from the vendetta action and `KillPlayer {vendetta_target}` | the vendetta code completes the quest directly |
| W9  | **The Fence's checks**: nothing for the same account, or for a carrier partied with the opener in the last 30 min | the Fence's vendor code                                          |
