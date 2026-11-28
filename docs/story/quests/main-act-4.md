# Main quest, Act IV: The Gutter (levels 45–70) and Graduation

Term 7 (the Margin), Term 8 (the Gutter, the capstone) and Graduation of [the saga](../saga.md#act-iv-the-gutter-levels-4570-ring-3-sides),
spec chapters 4 and 5 (§13.9). Ring 3's four sides, clockwise from the east: Umberlea, Sanguine March, Bistrewood,
Skyfell. Ends with the campaign-done flag (world tier III), the Journeyman title and the Dog-Ears opening. Format:
[README.md](README.md).

**Budget.** Term 7 is 45–70, the longest band in the game: its main quests sum to about 8.3 L (a third of 25
levels), in four parts of about two levels' worth each. Term 8 is one quest at the cap (1.0 L, the only main quest
at the validator's cap besides the Master's Piece). Graduation adds 0.6 L at 70. Between parts the chain asks for
real training: each part's first quest needs the part's minimum level (`level_ge`), and the gap is filled by the
zone's side quests, bounties, the Errand Roll and the scheduled events ([grind.md](grind.md), [events.md](events.md)).

**Who is with you.** From here the hero is rarely alone. Corvin guides 7a, Pell joins in 7c, Linnet is on the other
side until the stair, and in the Gutter everyone the player has met comes down into the fold. Allies are
`spawn(…, personal)` or `party` NPCs (spec §12.4) that follow, talk and fight a little; they never carry a fight.

**Training spots** (four per zone; content may add up to eight):

| Zone                  | Spots (family or tag, levels)                                                                                                                                                                       |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The Queen's Road      | `ts.qroad_hedgerows` (umber Sproutlings, 45–46), `ts.qroad_milestones` (Craglings, 45–47), `ts.qroad_goose_commons` (Shellsnaps, 46–47), `ts.qroad_toll_wood` (Bristlehogs, 47–48)                  |
| Old Court             | `ts.court_gardens` (court retainers, 47–48), `ts.court_moat` (Shellsnaps, 47–49), `ts.court_long_gallery` (portrait blots, 48–50), `ts.court_kennels` (Bristlehogs elite, 49–50)                    |
| The Orchards of Umber | `ts.orch_windfalls` (Puffcaps, 49–50), `ts.orch_hives` (Glimmerwisps, 50–51, night), `ts.orch_cider_barns` (cider blots, 50–52), `ts.orch_far_rows` (Scrapers, 51–52)                               |
| Redfield              | `ts.red_trenches` (sanguine revenants, 51–52), `ts.red_crosshatch_edge` (Craglings, 52–53), `ts.red_horse_lines` (red-chalk chargers, 52–54), `ts.red_poppy_banks` (Puffcaps, 53–54)                |
| The Muster            | `ts.muster_parade` (sleeping knights, 53–54), `ts.muster_armoury` (Craglings, 54–55), `ts.muster_camp_fires` (fire blots, 54–56), `ts.muster_drill_yard` (knight squires, 55–56)                    |
| Sanguine Keep         | `ts.keep_outer_bailey` (knights, 55–56), `ts.keep_well` (Shellsnaps, 55–57), `ts.keep_kneelers_yard` (Scrapers, 56–58), `ts.keep_battlements` (Glimmerwisps, 57–58, night)                          |
| The Washes            | `ts.washes_thin_wood` (washed Sproutlings, 57–58), `ts.washes_brown_pools` (Shellsnaps, 57–59), `ts.washes_drips` (ink blots, 58–60), `ts.washes_quillon_road` (Bristlehogs, 59–60)                 |
| The Studies           | `ts.studies_horse_field` (five-legged studies, 59–60), `ts.studies_hand_glade` (hand-studies, 60–61), `ts.studies_figure_ring` (lay-figure scraps, 60–62), `ts.studies_scrapings` (Scrapers, 61–62) |
| Hatchwood             | `ts.hatch_thicket` (crosshatch Sproutlings, 61–62), `ts.hatch_harts` (hatch harts, 62–63), `ts.hatch_dark_heart` (Glimmerwisps, 62–64, night), `ts.hatch_charcoal` (fire blots, 63–64)              |
| The Scree             | `ts.scree_slides` (Craglings, 63–64), `ts.scree_goat_ledges` (Bristlehogs, 64–65), `ts.scree_cloud_shelf` (Glimmerwisps, 64–66), `ts.scree_cairns` (Scrapers, 65–66)                                |
| The Hand's Stair      | `ts.stair_landings` (stair figures, 65–66), `ts.stair_double_steps` (drawn-twice knights, 66–67), `ts.stair_wind_gap` (Glimmerwisps, 66–68), `ts.stair_top_flight` (Scrapers elite, 67–68)          |
| The Margin            | `ts.margin_white_edge` (half-drawn things, 67–68), `ts.margin_last_grass` (Sproutlings, 68–69), `ts.margin_fold_mouth` (Gutter silt, 69–70), `ts.margin_overhang` (Craglings, 69–70)                |

---

## Term 7a: Umberlea, the Queen's Country (45–52)

A First-Draft country, alive, in umber. The emotional turn of the act: the player has spent forty-five levels
treating the First Draft as a ghost story, and here it is home, and the player is the ghost.

| #   | Id                           | Name                     | Lvl   | Where                      | Type                          | xp    |
| --- | ---------------------------- | ------------------------ | ----- | -------------------------- | ----------------------------- | ----- |
| 1   | `m7.01.the_locked_classroom` | The Locked Classroom     | 45    | Hearthmere                 | talk; Corvin's offer          | 0.10L |
| 2   | `m7.02.the_queens_road`      | The Queen's Road         | 45–46 | the Queen's Road           | explore, escort (Corvin)      | 0.25L |
| 3   | `m7.03.a_coat_for_the_ghost` | A Coat for the Ghost     | 46–47 | Umber Cross                | town intro, side hand-offs    | 0.20L |
| 4   | `m7.04.the_heralds_rolls`    | The Herald's Rolls       | 47–48 | Corvin's house             | puzzle (order)                | 0.25L |
| 5   | `m7.05.old_court`            | The Court With No Throne | 48–49 | Old Court                  | kill, discover                | 0.30L |
| 6   | `m7.06.goody_gosling`        | Goody Gosling's Orchard  | 49–50 | the Orchards of Umber      | talk, defend                  | 0.30L |
| 7   | `m7.07.mittens`              | Mittens                  | 50–51 | the Orchards (stone)       | Memory                        | 0.15L |
| 8   | `m7.08.the_long_table`       | The Long Table           | 51–52 | Old Court (story instance) | 7a boss: Lord Steward Umbrage | 0.55L |

Sum: 2.10 L.

### m7.01 The Locked Classroom

Hearthmere the morning after Pell's drawer. Grisaille's classroom is locked; his chair is warm. The masters meet in
the Critique Hall and cannot agree. Corvin comes up the road, under the white flag again, and this time asks for
nobody: he offers to take the player east.

```yaml
- id: m7.01.the_locked_classroom
  kind: main
  giver: auto(flag(chapter_3) & level_ge(45))
  stages:
    - id: door
      objectives: [Interact obj.grisaille_classroom_door @area.hearthmere.atelier_upper !]
    - id: masters
      on_enter: [spawn(grp.three_masters_arguing, area.hearthmere.critique_hall, personal)]
      objectives: [Talk npc.gall, Talk npc.plumb, Talk npc.whiting]
    - id: herald
      on_enter: [spawn(npc.corvin, area.hearthmere.commons_gate, personal)]
      objectives: [Talk npc.corvin]
      on_complete: [set_flag(f.corvin_guide), mark_map(ow:3:-1)]
  rewards: { xp: 0.10L, glint: 300 }
  dialogue: d.m7.01
```

```text
d.m7.01.masters (the Critique Hall; the three masters talking over each other)
  start   GALL       He's run. Say it. A master who leaves his students in the middle of a war has run.
          PLUMB      Or he's gone to look at something. He does that. He once went to look at a cloud for a week.
          WHITING    He's been running for a hundred winters, Aubrey. He just finally used his feet.
    c1 "He wrote in Pell's notes. About every one of us." → notes
    c2 "Where would he go?" → where
  notes   GALL       (Long pause.) Then he owes every one of us an explanation, and I mean to collect it.
          → where
  where   PLUMB      East. Everything that's waking up is waking up east. If I'd drawn the first world, that's where I'd
                     go to look at it.

d.m7.01.corvin (at the Commons gate; no flag this time)
  start   CORVIN     Good morning. I am not here officially. I have left my flag at home, which I have not done in a
                     hundred winters, and I feel underdressed.
    c1 "What do you want?" → want
    c2 "Is she coming?" → coming
  want    CORVIN     To show you where I live. You have walked over my country for forty-five years of your — ah. Levels.
                     Terms. Whatever you call it. You should see it standing up.
          → offer
  coming  CORVIN     She is drawing. She has not stopped since the snow. Three countries so far. They are very good.
          → offer
  offer   CORVIN     East, the Queen's Road. I will walk with you. I am off duty, so I may give advice. My advice is:
                     wipe your feet. People there are house-proud.
    c1 "Lead on." → End
```

### m7.02 The Queen's Road

The Queen's Road (`ow:3:-1`) is the First Draft alive again, in brown ink. First-Draft travellers on the road nod to
Corvin and stare through the player: to them, a second-draft figure is faint, the way the Erased look to us. Corvin
walks with the player (a follow escort with no fail state: he cannot be hurt by anything here, which is the point).

```yaml
- id: m7.02.the_queens_road
  kind: main
  giver: npc.corvin
  requires: quest_state(m7.01.the_locked_classroom, done)
  stages:
    - id: road
      on_enter: [spawn(npc.corvin_guide, owner, personal)]
      objectives:
        [Reach area.qroad.milestone_one !, Reach area.qroad.milestone_two !, Reach area.qroad.umber_cross_gate !]
      mode: InOrder
    - id: travellers
      objectives: [Talk npc.qroad_carter, Talk npc.qroad_pedlar]
    - id: gate
      objectives: [Reach area.qroad.umber_cross !]
      on_complete: [unlock_waystone(ws.umber_cross), play_cue(cue.umber_cross_reveal)]
  rewards: { xp: 0.25L, glint: 320, items: [rolled(boots, magic)] }
  dialogue: d.m7.02
```

```text
d.m7.02.carter (a carter in umber, with a load of turnips, squinting at the player)
  start   CARTER     Morning, Herald. Is that — (He leans closer to the player.) Is that one of the faint ones?
          CORVIN     It is. It's very polite. You can talk to it.
          CARTER     (Loudly and slowly.) GOOD MORNING.
    c1 "Good morning." → morning
  morning CARTER     It talks! (To Corvin.) Does it eat?
          CORVIN     It eats. It mostly eats bread, I think, and something called "tonic".

d.m7.02.corvin (walking; he says this between the milestones, unprompted)
  road1   CORVIN     This road was here before your Hearthmere. Every stone of it. When the Pumice came the stones
                     forgot they were a road. Now they remember. It is a little like watching an old man stand up.
  road2   CORVIN     You look faint to them. Thin, like a sketch somebody meant to come back to. Now you know how we
                     look to you. I don't say that to make you sad. I say it so we are even.
```

### m7.03 A Coat for the Ghost

Umber Cross (the safe town of 7a, a First-Draft market town). The town intro: vendors (the brown-ink smith, the
tonic-seller, a First-Draft cosmetics stall), the waystone, and the side quest hand-offs of
[side-and-exploration.md](side-and-exploration.md#umberlea). The scene that sells the act: a child, **Nell Ambergate**,
tries to put her coat on the player because "you look cold, you're all thin at the edges".

```yaml
- id: m7.03.a_coat_for_the_ghost
  kind: main
  giver: auto(quest_state(m7.02.the_queens_road, done))
  stages:
    - id: town
      objectives: [Talk npc.umber_innkeeper_marl, Talk npc.umber_smith_ottery, Talk npc.tib_ambergate]
    - id: coat
      on_enter: [give_item(it.childs_umber_coat)]
      objectives: [Deliver it.childs_umber_coat → npc.tib_ambergate]
  rewards: { xp: 0.20L, glint: 300, items: [it.umber_cross_token] }
  dialogue: d.m7.03
```

`it.childs_umber_coat` is a quest item the player gives back. A player who keeps it past the turn-in instead (the
`Deliver` has a `c2` "Keep it a while." in dialogue that only delays) gets a joke: it does not fit, and it is still
warm when they finally return it.

```text
d.m7.03.nell (Nell, seven, holding out a brown wool coat)
  start   NELL       You're all thin at the edges. Are you cold? Mam says thin people are always cold.
    c1 "I'm not cold. I'm second-draft." → second
    c2 (Take the coat.) → take
  second  NELL       What's that?
    c1 "It means somebody drew me later. Over somebody else." → over
  over    NELL       Oh. (She thinks.) That's all right. My brother got my bed after me. He's nice in it.
          → take
  take    NELL       It's my coat. You can have a turn. Give it back after. {give_item(it.childs_umber_coat)}
  return  NELL       (Taking it back.) It went a bit thin where you had it. (Delighted.) Look! It's a bit thin!

d.m7.03.marl (Marl, the innkeeper of the Gander and Cross)
  start   MARL       Herald's friend, are you? Then there's a room. It's a faint room, mind. We keep it for faint folk.
                     Hasn't been used since the scraping. I aired it.
    c1 "What was the scraping, to you?" → scraping
  scraping MARL      The night the queen's father went mad and scraped the world. That's what we say. (He wipes a mug.)
                     That's what we were told. I wasn't there. I was being scraped.
```

### m7.04 The Herald's Rolls

Corvin's house in Umber Cross: tidy, small, full of rolled parchments. Every person he ever announced is on a roll.
An `order` puzzle: hang six rolls in the order of the court procession a standing stone shows (`cue.memory_procession`).
The last roll, which he has never unrolled, lists Aldo: _"Aldo, the Wayfarer, who is everywhere and will not stand
still to be announced."_

```yaml
- id: m7.04.the_heralds_rolls
  kind: puzzle
  giver: npc.corvin
  requires: quest_state(m7.03.a_coat_for_the_ghost, done) & level_ge(47)
  stages:
    - id: memory
      objectives: [Discover site.standing_stone ×1 @area.qroad.procession_stone !]
      on_complete: [play_cue(cue.memory_procession)]
    - id: rolls
      objectives: [Puzzle pz.heralds_rolls ×1 @area.umber_cross.corvins_house]
      on_complete: [set_flag(f.read_aldos_roll)]
    - id: talk
      objectives: [Talk npc.corvin]
  rewards: { xp: 0.25L, glint: 340, items: [it.heralds_roll_aldo] }
  dialogue: d.m7.04
```

```text
pz.heralds_rolls  kind: order, area: area.umber_cross.corvins_house, elements: six roll racks (rune),
                  solution: fixed [the procession order: the steward, the knights, the court ladies, the apothecary,
                  the Hand, the queen], reset_on_fail: true
```

```text
d.m7.04 (Corvin, with the last roll in his lap)
  start   CORVIN     I never unrolled this one. I wrote it the morning of the scraping. He came back to court that morning,
                     from the edge, and I could not catch him to announce him. He kept walking out of the hall.
    c1 "Aldo." → aldo
  aldo    CORVIN     You said it the way she does. (He rolls it up again.) He was kind. He was quick. He was the first
                     thing the Hand ever finished, and she loved him more than anything that had hands. Which was
                     everything, you understand. Everything but her.
    c1 "Corvin, what did the Hand do that night?" → night
  night   CORVIN     I announced him into the throne room at midnight. "The Hand, Your Majesty." Then I closed the door,
                     because heralds close doors. Then I was being scraped. (A pause.) I do not know what he did. I know
                     what she says he did. I have said it too, for a hundred winters. It is very tiring to say a thing
                     you only half know.
```

### m7.05 The Court With No Throne

Old Court (`ow:3:0`), Ysolde's court, half drawn: corridors that end in bare paper, a throne room with a dais and no
throne, court retainers in sanguine who guard rooms that do not have walls yet. Kill retainers to reach the dais;
find in the floor the marks of an easel's three feet (the Hand drew her here, first), and on a list pinned in the
steward's office, the queen's goose girls by name, one of them _Isel Gosling, of the Orchards_.

```yaml
- id: m7.05.old_court
  kind: main
  giver: npc.corvin
  requires: quest_state(m7.04.the_heralds_rolls, done) & level_ge(48)
  stages:
    - id: court
      objectives: [Kill tag.court_retainer ×14 @area.court.galleries !, Reach area.court.throne_room !]
    - id: marks
      objectives:
        [Interact obj.easel_marks @area.court.throne_room, Interact obj.goose_girl_list @area.court.stewards_office]
      on_complete: [set_flag(f.found_isels_name), mark_map(ow:3:1)]
  rewards: { xp: 0.30L, glint: 380, items: [rolled(any, rare)] }
```

The steward's office has a second document a careful player finds (an `Interact` with no objective): an order in
the Lord Steward's hand, dated this week, _"All faint persons found in the Queen's Country to be returned to the
paper."_ The boss of 7a, set up.

### m7.06 Goody Gosling's Orchard

The Orchards of Umber (`ow:3:1`). Isel's family is alive, in umber, picking windfalls. Her mother, **Goody
Gosling**, remembers her; First-Draft people remember everything after them. She asks after her daughter. The player
decides what to say, and every answer is kind in its own way; the flag only changes a line at Graduation. Then
Scrapers come up the far rows for the faint stranger, and the Goslings fight beside the player with pitchforks
(`Defend`, three waves).

```yaml
- id: m7.06.goody_gosling
  kind: main
  giver: auto(quest_state(m7.05.old_court, done) & in_area(area.orch.gosling_farm))
  stages:
    - id: mother
      objectives: [Talk npc.goody_gosling]
      next: { by_choice: [{ choice: 1, stage: rows }, { choice: 2, stage: rows }, { choice: 3, stage: rows }] }
    - id: rows
      objectives: [Defend [grp.scraper_rows_1, grp.scraper_rows_2, grp.scraper_rows_3] @area.orch.far_rows !]
    - id: after
      objectives: [Talk npc.goody_gosling]
  rewards: { xp: 0.30L, glint: 400, items: [it.gosling_apple ×5] }
  dialogue: d.m7.06
```

```text
d.m7.06 (Goody Gosling, a broad woman with a basket of windfalls)
  start   GOSLING    You've the look of somebody with news. Faint folk always have the look of news. It's the edges.
                     (She puts the basket down.) Is it Isel?
    c1 "She's alive. She walks beside a girl called Linnet." → alive  {set_flag(f.told_gosling_linnet), choose(1)}
    c2 "She's well. She laughs at everything." → laughs           {set_flag(f.told_gosling_laughs), choose(2)}
    c3 "I don't know how to tell you." → dontknow                 {set_flag(f.told_gosling_nothing), choose(3)}
  alive   GOSLING    Beside a girl. (She nods, slowly.) Not inside. Beside. Well, that's all right then. That's a
                     friend. She always wanted a friend who'd keep up.
  laughs  GOSLING    She would. She laughed when the goose bit her. She laughed when the world ended, I shouldn't
                     wonder. (She laughs herself, wetly.) Thank you.
  dontknow GOSLING   Then don't. I'll wait. I'm good at it now. (She picks up a windfall and gives it to you.) Here.
                     For later, when you know.
  after   GOSLING    They come for the faint ones. Every week now. Since she woke. (She leans on her fork.) If you see
                     her, the queen, tell her Goody Gosling says she was a dear little thing and she's to stop this.
```

### m7.07 Mittens

A standing stone at the top of the Gosling orchard shows the saga's warmest Memory (`cue.memory_mittens`, replayable
at the stone forever): a First-Draft fair, a girl queen of about nine with scribbled hands hidden in her sleeves, and
a boy in long boots drawing her a pair of mittens in the air so nobody can see her hands. She puts them on. They fit.
She holds a cup for the first time. Then the Memory is over and the mittens were only drawn in the air.

```yaml
- id: m7.07.mittens
  kind: main
  giver: auto(quest_state(m7.06.goody_gosling, done))
  stages:
    - id: stone
      objectives: [Discover site.standing_stone ×1 @area.orch.hill_stone !]
      on_complete: [play_cue(cue.memory_mittens), set_flag(f.saw_mittens)]
  rewards: { xp: 0.15L, glint: 200 }
```

No dialogue. Corvin, if the player talks to him after, says only: "Yes. I was there. I announced the mittens."

### m7.08 The Long Table

The 7a boss, in a story instance (`dn.long_table`, personal phase, party 1–5). **Lord Steward Ambry Umbrage** has
held Old Court for the queen for a hundred winters of being scraped, and now that it is back he means to keep it
real: in the great hall a feast has been laid for a century, frozen, and is thawing; he has had the "faint persons"
of the second draft rounded up to be "returned to the paper". He is the Sepia temptation from the other side: _they're
only ghosts_. He is not wrong that his people were here first.

**Fight** (level 52, elite boss): Umbrage fights from the head of the Long Table; servants carry the courses in (adds
that heal him if they reach him); at 60 % he sets the table cloth alight (ground fire along the table); at 30 % he
calls the faint prisoners "furniture" and makes them stand still between him and the party (freeing them, an
`Interact` each, removes his shield).

```yaml
- id: m7.08.the_long_table
  kind: main
  giver: npc.corvin
  requires: quest_state(m7.07.mittens, done) & level_ge(51)
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: hall
      on_enter: [teleport(dn.long_table)]
      objectives: [Interact obj.prisoner_cage ×4 @area.lt.cellars, Reach area.lt.great_hall !]
    - id: steward
      objectives: [Kill npc.lord_steward_umbrage ×1]
    - id: after
      objectives: [Talk npc.corvin]
      on_complete: [set_flag(f.umbrage_beaten), mark_map(ow:1:3)]
  rewards: { xp: 0.55L, glint: 900, items: [rolled(any, rare, class), unique_roll(ut.stewards_carving_knife, 0.25)] }
  dialogue: d.m7.08
```

```text
d.m7.08.umbrage (at the head of the table, standing)
  start   UMBRAGE    Sit, sit. No — not you. You're furniture. (To the party.) Do you know how long this table has been
                     laid? A hundred winters. The bread is very stale. And still it is more real than you.
    c1 "We were drawn here. Same as you." → same
    c2 "Let them go." → go
  same    UMBRAGE    Same as me? I was drawn by a man who loved his work. You were drawn by a man who was sorry. It
                     shows. It's in the line.
  go      UMBRAGE    Go where? Back to the paper. That's where faint things go. It's not cruel, it's tidy.
  (at the end, kneeling among the broken dishes)
  end     UMBRAGE    I kept her table for a hundred winters. Nobody came to eat. (He picks up a cup.) You'd think one
                     of you would have the manners to sit down.
    c1 (Sit down at the table.) → sit
    c2 (Leave him.) → End
  sit     UMBRAGE    (After a moment, he pours. It's water. It's been water for a century.) Thank you.
                     {set_flag(f.sat_with_umbrage)}

d.m7.08.corvin (outside, after)
  start   CORVIN     He was a good steward. He was a good steward of the wrong thing. (He looks south.) She's in the
                     March. Her knights are waking. Your Studios are already there, quarrelling over who gets to be
                     brave first. I'll come as far as the border. After that I'm on duty again, and I'll have to
                     announce you to her, and you won't like the wording.
```

`f.sat_with_umbrage` makes Umbrage a vendor in Old Court after the act (First-Draft dishes and a table cosmetic for
player housing, if housing ever exists; until then a title, _Guest of the Long Table_).

---

## Term 7b: Sanguine March, the Muster (51–58)

The most contested ground in the game: two territories (Redfield, Sanguine Keep) and the Studios' war camps side by
side at Ruddock. Ysolde's knights wake. Linnet leads them.

| #   | Id                    | Name                         | Lvl   | Where                   | Type                           | xp    |
| --- | --------------------- | ---------------------------- | ----- | ----------------------- | ------------------------------ | ----- |
| 9   | `m7.09.ruddock`       | Three Camps                  | 51–52 | Ruddock (Redfield)      | town intro, Studio brief       | 0.20L |
| 10  | `m7.10.red_chalk`     | Red Chalk                    | 52–53 | Redfield                | Studio branch (3 versions)     | 0.30L |
| 11  | `m7.11.the_muster`    | The Muster Wakes             | 53–54 | the Muster              | event-style; Linnet spares you | 0.35L |
| 12  | `m7.12.dame_hollis`   | The Knight Who Wanted to See | 54–55 | the Muster → Ruddock    | escort                         | 0.30L |
| 13  | `m7.13.sanguine_keep` | Sanguine Keep                | 56–57 | Sanguine Keep (dungeon) | party dungeon, story run       | 0.65L |
| 14  | `m7.14.the_kneelers`  | The Kneelers                 | 57–58 | Sanguine Keep chapel    | talk; the Scrapers' origin     | 0.15L |

Sum: 1.95 L.

### m7.09 Three Camps

Ruddock is a burnt-out First-Draft outpost on the Redfield road where the three Studios have each pitched a camp
within shouting distance of the others (a `safe` hub with three Studio quartermasters). Every Studio gives the same
brief in its own creed: hold the March so it does not swallow the living (Sepia), keep it open long enough to learn
from it (Graphite), be allowed to wipe what cannot be saved (Chalk). Redfield is a territory; the Hanging runs here
weekly ([pk-and-war.md](pk-and-war.md#2-the-hanging)).

```yaml
- id: m7.09.ruddock
  kind: main
  giver: auto(flag(f.umbrage_beaten) & level_ge(51))
  stages:
    - id: camp
      objectives: [Reach area.redfield.ruddock !]
      on_complete: [unlock_waystone(ws.ruddock)]
    - id: brief
      objectives: [Talk npc.ruddock_qm_sepia]
      # the objective's NPC is picked by the player's Studio in content: three rows m7.09.ruddock_{sepia,graphite,chalk}
      # with house_is(...) in requires, or one row with a Studio-neutral talk to npc.ruddock_herald (see note)
  rewards: { xp: 0.20L, glint: 400, faction_rep: 250 }
```

**Note (format).** A quest whose talk target depends on the player's Studio is written as three rows with
`requires: house_is(sepia)` (and so on) and the same title key. This pattern is used for every Studio-branched main
quest from here on (`m7.10`, the Studio chains); the journal shows one quest because only one row is ever offered.

### m7.10 Red Chalk

Three versions, one per Studio (`m7.10.red_chalk_sepia`, `_graphite`, `_chalk`). Each sends the player into the
Redfield trenches where First-Draft knights lie asleep in red chalk, in rows, like a drawing of an army before
anyone has drawn the battle.

| Studio   | Ask                                                                                                                                                    | Objectives                                                                                                      |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| Sepia    | Quartermaster Bede: ink the sleepers' boots to the ground so they cannot march. "It doesn't hurt them. It's a promise in advance."                     | `Interact obj.sleeper_boots ×8 @area.redfield.trenches !`, `Kill tag.sanguine_revenant ×12`                     |
| Graphite | Old Lettice: trace the sleepers' faces before they wake, so somebody remembers who they were if this goes badly.                                       | `Interact obj.sleeper_face ×8 @area.redfield.trenches !`, `Collect mat.red_chalk_dust ×10`                      |
| Chalk    | Kit Chalker: wipe the trench lines so the knights wake in an empty field, with nothing to fight for. Shows what it costs: a knight wakes with no face. | `Interact obj.trench_line ×6 @area.redfield.trenches !`, `Defend [grp.faceless_knight] @area.redfield.trenches` |

All three end at the same place: the Muster's edge, where the knights are already waking.

### m7.11 The Muster Wakes

The Muster (`ow:0:3`): the drill ground where Ysolde's knights stand up out of the chalk. The quest runs as a
personal phase of the world event _The Muster_ ([events.md](events.md#invasions)): waves of knight squires, then a
knight-captain, then Linnet, on horseback at the head of a column, in sanguine armour that was drawn for someone
else. She disarms the player in three moves (a scripted fight; the player cannot win it and does not lose anything),
looks at them, and rides on. Isel, riding pillion and laughing, waves.

```yaml
- id: m7.11.the_muster
  kind: main
  giver: auto(quest_state(m7.10.red_chalk, done))
  stages:
    - id: squires
      objectives: [Kill tag.knight_squire ×16 @area.muster.drill_yard !]
    - id: captain
      on_enter: [spawn(grp.knight_captain_ruadh, area.muster.drill_yard, personal)]
      objectives: [Kill npc.knight_captain_ruadh ×1]
    - id: linnet
      on_enter: [spawn(npc.linnet_mounted, area.muster.drill_yard, personal), play_cue(cue.linnet_disarms)]
      objectives: [Talk npc.linnet_mounted]
      on_complete: [set_flag(f.linnet_spared_you)]
  rewards: { xp: 0.35L, glint: 450, items: [rolled(weapon, rare, class)] }
  dialogue: d.m7.11
```

```text
d.m7.11 (Linnet, mounted, the player's weapon on the grass between them)
  start   LINNET     You still hold your line like you're apologising for it. (She does not pick up the weapon.) I've
                     been told to bring you in. I've been told by somebody who can't hold a cup.
    c1 "Then bring me in." → bring
    c2 "Come home, Linnet." → home
    c3 [if f.linnet_words_said_nothing] (Say nothing, again.) → nothing
  bring   LINNET     No. (Quiet.) Not today.
  home    LINNET     Which one? (She turns the horse.) Ask her. She's got two.
  nothing LINNET     (Almost smiles.) You did that last time. It worked last time. It's not fair that it still works.
  end     ISEL       (Over Linnet's shoulder, waving.) Bye! She likes you really!
          LINNET     Isel.
```

### m7.12 The Knight Who Wanted to See

An escort. **Dame Hollis Redd**, a First-Draft knight wounded in the Muster, surrenders to the player and asks one
thing: to be walked to Ruddock to see a second-draft town before she is "put back on the paper". She is slow, in
armour, and the road crosses the open March, where other Wayfarers in combat modes may be (the escort itself is PvE:
Scrapers and knight patrols attack her, `fail_if: escort_lost`). At Ruddock, all three Studio camps come out to look
at her. She is the first First-Draft knight any of them has seen up close not trying to kill them.

```yaml
- id: m7.12.dame_hollis
  kind: escort
  giver: npc.dame_hollis
  requires: quest_state(m7.11.the_muster, done)
  fail_if: escort_lost
  stages:
    - id: walk
      on_enter: [spawn(npc.dame_hollis, path.muster_to_ruddock, personal)]
      objectives: [Escort npc.dame_hollis → path.muster_to_ruddock (follow 18) !]
    - id: camp
      objectives: [Talk npc.dame_hollis]
      on_complete: [set_flag(f.hollis_at_ruddock)]
  rewards: { xp: 0.30L, glint: 420 }
  dialogue: d.m7.12
```

```text
d.m7.12 (Dame Hollis, at Ruddock, looking at three Studio banners)
  start   HOLLIS     Three banners. You've three banners and you're all one town. We had one banner and we were a
                     hundred. (She sits on a crate, heavily.) Which one of you is in charge?
    c1 "None of them. All of them. It's complicated." → complicated
  complicated HOLLIS You've no queen.
    c1 "No." → noqueen
  noqueen HOLLIS     (After a long time.) I keep the door. That's the oath. Hers. (She looks at the Sepia camp, the
                     Graphite tents, the Chalk boards.) Who keeps yours?
```

Wardens get one more line ([class-threads.md](class-threads.md#warden)): Hollis recognises the oath in how a Warden
stands, and finishes it differently from Brannoc: _"I keep the door. Hers. I never asked her if she wanted it kept."_

### m7.13 Sanguine Keep

Sir Brannoc's keep, a party dungeon ([dungeons-and-raids.md](dungeons-and-raids.md#sanguine-keep), 55–58,
repeatable after the story run). The story run is the first clear: the keep is where Ysolde's knights were knighted
and where, after she woke, the Erased came to kneel. Bosses: the **Castellan** (a knight-shaped blot of the keep's old
garrison), the **Well-Keeper** (a Shellsnap queen in the drowned well), and the **Knight of the Empty Door**, Brannoc's
sworn brother, who still keeps the door Brannoc died keeping in Brinewick: he fights holding a door frame as a
shield.

```yaml
- id: m7.13.sanguine_keep
  kind: main
  giver: npc.dame_hollis
  requires: quest_state(m7.12.dame_hollis, done) & level_ge(56)
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: keep
      objectives: [ClearDungeon site.sanguine_keep ×1 @area.keep.gate !]
      on_complete: [set_flag(f.cleared_sanguine_keep)]
  rewards: { xp: 0.65L, glint: 1100, items: [rolled(any, rare, class) ×2] }
```

### m7.14 The Kneelers

In the keep's chapel, behind the altar: the first Scraper, still kneeling. **Brother Flay** is not a hunter. He was
the first Erased to come to Ysolde after she woke and ask to be made useful; she gave him hands that could lift,
because hers could not, and he has knelt here since, because the first thing he lifted was a child's outline and he
saw who was under it and it was not who she was looking for, and he put it back, and he has been unable to stand up
since. He tells the player where the Scrapers came from. He gives the player his glove.

```yaml
- id: m7.14.the_kneelers
  kind: main
  giver: auto(flag(f.cleared_sanguine_keep))
  stages:
    - id: chapel
      objectives: [Reach area.keep.chapel !, Talk npc.brother_flay]
      on_complete: [give_item(it.kneelers_glove), set_flag(f.scraper_origin), set_flag(f.part_7b), mark_map(ow:-3:1)]
  rewards: { xp: 0.15L, glint: 300 }
  dialogue: d.m7.14
```

```text
d.m7.14 (Brother Flay, kneeling; long palette-knife hands folded)
  start   FLAY       She asked who would help her look. I said I would. I didn't have hands. She drew me these. (He
                     turns them over. They are very thin.) She did her best. They are very good hands. They lift.
    c1 "What did you lift?" → lifted
  lifted  FLAY       A little boy in Ruddock. I lifted him like a page. Underneath was a woman I knew, a baker. She
                     looked up at me. She knew me. (He is quiet.) I put him back. I've knelt since. I can't seem to get up.
    c1 "The others didn't stop." → others
  others  FLAY       The others had stopped hoping before they came. Hope's what makes you put a page back. They
                     hadn't any. Mother Rasp hadn't any. I had a little. It's why I'm still here. (He holds out a glove.)
                     Take this. It's how they lift. You might need to know how to put something back.
```

`it.kneelers_glove` is the key item for the Gutter's phase three: it lets the player "lift" Ysolde's scribbled hands
off the paper so new ones can be drawn ([m8.02](#m802-the-gutter)).

---

## Term 7c: Bistrewood, the Studies (57–64)

A wood of the Hand's early studies, in bistre, washed thin, walking about. Grisaille's trail. Pell.

| #   | Id                          | Name                | Lvl   | Where                  | Type                     | xp    |
| --- | --------------------------- | ------------------- | ----- | ---------------------- | ------------------------ | ----- |
| 15  | `m7.15.quillon`             | Pell, With a Bag    | 57–58 | Quillon (the Washes)   | town intro; Pell joins   | 0.25L |
| 16  | `m7.16.pells_inventory`     | Inventory           | 58–59 | Quillon                | talk (Pell's confession) | 0.15L |
| 17  | `m7.17.the_walking_studies` | The Walking Studies | 59–60 | the Studies            | collect, kill            | 0.30L |
| 18  | `m7.18.the_first_sketch`    | The First Sketch    | 60–61 | the Studies (glade)    | puzzle (toggle)          | 0.30L |
| 19  | `m7.19.hatchwood`           | Don't Follow        | 61–63 | Hatchwood              | explore, track           | 0.30L |
| 20  | `m7.20.the_young_hand`      | The Young Hand      | 63–64 | Hatchwood (dark heart) | 7c boss: a self-portrait | 0.55L |

Sum: 1.85 L.

### m7.15 Pell, With a Bag

Quillon, a Graphite outpost in the Washes (all Studios welcome; Graphite's vendor stock is cheaper here for
Graphite). At the outpost's well, Pell, with a carpet bag and walking boots nobody has ever seen him wear. He has
shut the drawer and come to look for Grisaille himself. He joins the player as a personal follower for the rest of
Term 7 (an NPC who carries the stash: the player can open their stash anywhere Pell is standing, a story perk that
lasts until Graduation).

```yaml
- id: m7.15.quillon
  kind: main
  giver: auto(flag(f.part_7b) & level_ge(57))
  stages:
    - id: outpost
      objectives: [Reach area.washes.quillon !]
      on_complete: [unlock_waystone(ws.quillon)]
    - id: pell
      objectives: [Talk npc.pell_travelling]
      on_complete: [set_flag(f.pell_travelling), spawn(npc.pell_follower, owner, personal)]
  rewards: { xp: 0.25L, glint: 500 }
  dialogue: d.m7.15
```

```text
d.m7.15 (Pell, sitting on the well's edge with his bag)
  start   PELL       One Wayfarer, slightly dusty. One stash-keeper, very dusty. Mind the bag, it's older than the
                     outpost.
    c1 "Who's minding the stash?" → stash
    c2 "You read the drawer. Did you know?" → know
  stash   PELL       A nice young man from the Register. He's labelling everything. I'll be finding things in the wrong
                     drawers for a year. (He stands.) It's worth it.
          → know
  know    PELL       Some. Not all. I'll tell you on the road. Things are easier to say when you're both looking at a
                     path and not at each other.
```

### m7.16 Inventory

Walking with Pell through the Washes, at three points on the road (`Reach` ×3, he talks at each). Pell tells the
player what he is: the first figure drawn in the second draft, before Hearthmere, so that somebody would be there to
keep things. He worked the rest out from a hundred winters of keeping a stash. The quest is the conversation.

```text
d.m7.16 (Pell, on the road, in three parts)
  one     PELL       He drew me first. Before the town. Before the roads. A man, a counter, a set of drawers. I asked
                     him what I was for and he said, "Keeping." I asked keeping what, and he said, "Everything I can't."
  two     PELL       He drew me first so he'd have someone to tell. Then he didn't tell me either. A hundred winters. I
                     worked it out. You do, keeping a stash. People's things tell you who they were. His things told me
                     he was sorry. I didn't know what for.
  three   PELL       Your page. The note. "Do not let her see you." I put one in every Wayfarer's stash, the morning
                     they were drawn. He'd leave them on my counter. I never read them. (Beat.) I read them all last
                     week. Every one of them says the same. He wrote that a hundred thousand times and never once
                     drew a line. (Beat.) I told you it doesn't happen, the morning you came. Something in the stash.
                     He asked me to say that.
    c1 "Do you forgive him?" → forgive
  forgive PELL       I'm a stash-keeper. I keep. Forgiving's somebody else's drawer. (Then, quieter.) Yes. Probably.
                     Don't tell him yet.
```

### m7.17 The Walking Studies

The Studies (`ow:-3:0`, a territory): the Hand's early studies, washed thin and walking about: a horse with five legs
because he could not decide where the fifth should go, a hand-study that crawls, a lay figure with no face. They are
not hostile until struck; the training spots here are the game's strangest (`ts.studies_*`). Master Plumb (by Ink
Post) wants study fragments to read; the player also finds Grisaille's trail: a tea cup on a stone, still warm.

```yaml
- id: m7.17.the_walking_studies
  kind: main
  giver: npc.pell_follower
  requires: quest_state(m7.16.pells_inventory, done) & level_ge(59)
  stages:
    - id: studies
      objectives:
        [
          Collect mat.study_fragment ×12 @area.studies.horse_field !,
          Kill tag.walking_study ×20 @area.studies.horse_field,
        ]
    - id: trail
      objectives: [Interact obj.warm_tea_cup @area.studies.hand_glade !]
      on_complete: [set_flag(f.grisailles_trail)]
    - id: post
      objectives: [Deliver mat.study_fragment ×12 → npc.plumb]
  rewards: { xp: 0.30L, glint: 520, items: [rolled(any, rare)] }
```

### m7.18 The First Sketch

In the hand glade, under a thousand hand-studies, the first sketch the Hand ever made: Ysolde's face, in the fast,
loving lines of the opening of the saga. It can be seen only in the right light. A `toggle` puzzle of five lanterns
(each toggles its neighbours) seeded per player; when all are lit, their light rakes across the paper and the
ghost-lines stand up (`cue.first_sketch`).

```yaml
- id: m7.18.the_first_sketch
  kind: puzzle
  giver: auto(flag(f.grisailles_trail))
  stages:
    - id: lamps
      objectives: [Puzzle pz.first_sketch_lamps ×1 @area.studies.hand_glade !]
      on_complete: [play_cue(cue.first_sketch), set_flag(f.saw_first_sketch)]
    - id: pell
      objectives: [Talk npc.pell_follower]
  rewards: { xp: 0.30L, glint: 500 }
  dialogue: d.m7.18
```

```text
pz.first_sketch_lamps  kind: toggle, elements: five lamps (lamp) in a ring, solution: seeded { len: 5 }, reset_on_fail: false
```

```text
d.m7.18 (Pell, looking at the face in the raking light)
  start   PELL       Oh. (He takes his hat off.) Oh, that's her. That's the first thing he ever drew. Look how fast he
                     went. He wasn't sorry yet. He was just happy.
    c1 "Her hands aren't in it." → hands
  hands   PELL       No. He started with her face. Everybody starts with the face. (He puts his hat back on.) He just
                     never got further down.
```

### m7.19 Don't Follow

Hatchwood (`ow:-3:-1`): trees drawn in crosshatch so dense the light comes through in grids. The player loses the
path (the minimap fills with hatching; `discover` caches restore it), tracks Grisaille by his tea cups, and finds his
camp, cold, with a note addressed to Pell: _"Don't follow. You'll follow. Bring a coat."_ Linnet's note from Term 5,
word for word. She learned it from him. Pell laughs for the first time in the game.

```yaml
- id: m7.19.hatchwood
  kind: main
  giver: auto(flag(f.saw_first_sketch) & level_ge(61))
  stages:
    - id: lost
      objectives: [Discover site.cache ×3 @area.hatch.thicket !]
    - id: cups
      objectives: [Interact obj.tea_cup ×3 @area.hatch.thicket]
    - id: camp
      objectives: [Reach area.hatch.cold_camp !, Interact obj.grisailles_note]
      on_complete: [set_flag(f.found_cold_camp)]
  rewards: { xp: 0.30L, glint: 560 }
```

Strider players have Pip Marrow with them here ([class-threads.md](class-threads.md#strider), step 3): he knows the
routes Scrapers do not use, and the `lost` stage is one cache shorter.

### m7.20 The Young Hand

The 7c boss, at Hatchwood's dark heart. A self-portrait the Hand drew of himself as a young man, the first time he
tried to draw what he looked like with a daughter, and abandoned. It has walked the wood for a hundred winters
believing it _is_ the Hand. It defends "his" daughter's first sketch from the player and Pell. It fights with the
Hand's own lines, fast and confident, everything Grisaille is not: perfect straight strokes that cut across the arena
(telegraphed lines), and at 50 % it draws copies of the player's party in bistre that fight with their skills, badly.

```yaml
- id: m7.20.the_young_hand
  kind: main
  giver: auto(flag(f.found_cold_camp))
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: heart
      on_enter: [spawn(grp.young_hand, area.hatch.dark_heart, party)]
      objectives: [Kill npc.the_young_hand ×1 @area.hatch.dark_heart !]
    - id: after
      objectives: [Talk npc.pell_follower]
      on_complete: [set_flag(f.part_7c), mark_map(ow:-1:-3)]
  rewards: { xp: 0.55L, glint: 1200, items: [rolled(any, rare, class), unique_roll(ut.bistre_quill, 0.25)] }
  dialogue: d.m7.20
```

```text
d.m7.20 (the Young Hand, settling into bistre on the moss)
  end     YOUNG HAND Tell him I tried. (A smile, confident, wrong.) No. Tell him I didn't need to try. I'd have finished
                     her by spring. I was going to do the hands in spring.
          PELL       (Quietly, after.) He said that. Every spring. I used to put it in the ledger. "Hands: spring."
```

---

## Term 7d: Skyfell, the Hand's Stair (63–70)

The climb to the edge of the page. Every Studio, Ysolde's knights and the player converge on the one staircase that
exists in both drafts.

| #   | Id                          | Name                  | Lvl   | Where                     | Type                          | xp    |
| --- | --------------------------- | --------------------- | ----- | ------------------------- | ----------------------------- | ----- |
| 21  | `m7.21.last_light`          | Last Light            | 63–64 | Last Light (the Scree)    | town intro; the masters argue | 0.20L |
| 22  | `m7.22.the_scree`           | Anchors               | 64–65 | the Scree                 | interact under hazard         | 0.30L |
| 23  | `m7.23.the_hands_stair`     | One Stair, Two Drafts | 65–67 | the Hand's Stair          | explore, hold                 | 0.35L |
| 24  | `m7.24.linnet_on_the_stair` | Linnet on the Stair   | 67–68 | the top flight (instance) | Act IV first boss: the duel   | 0.60L |
| 25  | `m7.25.the_margin`          | The Edge of the Page  | 68–69 | the Margin                | the reveal                    | 0.45L |
| 26  | `m7.26.aldo`                | Aldo                  | 70    | the Margin                | cliffhanger; sets `chapter_4` | 0.10L |

Sum: 2.00 L. Term 7 total: 7.90 L.

### m7.21 Last Light

Last Light, an outpost of lamp-houses at the foot of the Scree, kept by **Keeper Wynn Corrie**, who keeps the lamps
lit so the paper above stays visible. The three Studio masters arrive, each with their students, and argue in the
lamp-house about what to do with Grisaille when they find him. The player is asked to speak; the answer is a flag
quoted at the Margin, and none of them changes their mind.

```text
d.m7.21 (the lamp-house; Gall, Plumb and Whiting round a brazier)
  start   GALL       When we find him he comes back and answers to the Atelier. He drew us. He owes us.
          WHITING    When we find him we ask him to draw. Once. In front of us. And if he can't, we stop calling him
                     Master.
          PLUMB      When we find him we ask him how he did the trees. (They both look at him.) What? I've always
                     wanted to know.
    c1 "He should answer for it." → answer   {set_flag(f.margin_stance_answer)}
    c2 "He should be asked to draw." → draw   {set_flag(f.margin_stance_draw)}
    c3 "He should be let alone." → alone      {set_flag(f.margin_stance_alone)}
  answer  GALL       Thank you.
  draw    WHITING    There. A student with sense.
  alone   PLUMB      (Softly.) I'd like that too, really. I just also want to know about the trees.
```

### m7.22 Anchors

The Scree rubs away under your feet like charcoal under a thumb. Anchor stones hold the slope; the Scrapers are
lifting them to bring the slope down on the Studios' climbers. Re-ink six anchors (`Interact`, 3 s channel each,
interrupted by damage) under telegraphed rockfalls while Scraper cairn-teams try to lift them back.

```yaml
- id: m7.22.the_scree
  kind: main
  giver: npc.keeper_wynn
  requires: quest_state(m7.21.last_light, done) & level_ge(64)
  stages:
    - id: anchors
      objectives: [Interact obj.anchor_stone ×6 @area.scree.slides !, Kill tag.scraper ×10 @area.scree.slides]
  rewards: { xp: 0.30L, glint: 600, items: [mat.lampblack ×2] }
```

### m7.23 One Stair, Two Drafts

The Hand's Stair (`ow:0:-3`, a territory): a staircase that was there in both drafts, so every step shows both,
pencil over sanguine, and on some steps the two disagree (a step that is there in one and missing in the other: the
player falls back two landings if they misread the ghost-lines, which is the zone's light platforming). Halfway up,
the stair's waystone is a war site; the quest asks the player to hold it for one of their Studio's tides (a `hold`
for 120 s, PvE; in a war week it is contested by players, [pk-and-war.md](pk-and-war.md#2-the-hanging)).

```yaml
- id: m7.23.the_hands_stair
  kind: main
  giver: auto(quest_state(m7.22.the_scree, done) & level_ge(65))
  stages:
    - id: climb
      objectives: [Reach area.stair.landing_100 !]
    - id: waystone
      objectives: [Hold ×120 @area.stair.waystone_ring !]
      on_complete: [unlock_waystone(ws.hands_stair)]
    - id: top
      objectives: [Reach area.stair.top_flight !]
  rewards: { xp: 0.35L, glint: 700 }
```

### m7.24 Linnet on the Stair

The Act IV first boss: a duel on the top flight (story instance, personal phase; the party waits on the landing
below, by design: this one is the player's). Linnet comes up the stair at the head of Ysolde's knights to stop the
player reaching Grisaille.

**Fight** (level 68). Linnet fights as the player's mirror: she uses a version of the player's own class kit
(`class_is` picks her loadout), with the best student's timing. Phases: 100–60 % straight duel; 60–30 % Isel's
ghost-lines step out and _help the player_ (she trips Linnet, laughing; a small window of bonus damage); 30–1 %
Linnet stops holding back. **The duel can be won but not ended**: at 1 % the fight stops (`survive` ends the stage),
Isel steps between them and catches Linnet's falling line, and Linnet stops.

```yaml
- id: m7.24.linnet_on_the_stair
  kind: main
  giver: auto(quest_state(m7.23.the_hands_stair, done) & level_ge(67))
  stages:
    - id: duel
      on_enter: [teleport(dn.top_flight), spawn(npc.linnet_champion, area.tf.flight, personal)]
      objectives: [Kill npc.linnet_champion ×1] # her hp floor is 1 %; the kill event fires at the floor
      on_complete: [play_cue(cue.isel_catches_the_line)]
    - id: words
      objectives: [Talk npc.linnet_champion]
      on_complete: [set_flag(f.linnet_stopped)]
  rewards: { xp: 0.60L, glint: 1300, items: [rolled(any, legendary, class)] }
  dialogue: d.m7.24
```

```text
d.m7.24 (Linnet, on one knee; Isel holding her falling line like a ribbon)
  start   LINNET     (To the player.) You said — at the throne. You said something. I've been arguing with it for
                     twenty levels.
          [if f.linnet_words_said_nothing]  LINNET  You didn't say anything. That was worse. I had to argue with myself.
          [if f.linnet_words_dont_let]      LINNET  "Don't let her scrape you." I didn't. You were right. I hate it.
          [if f.linnet_words_still_here]    LINNET  "I'm still here." You are. That's the problem with you.
    c1 "Whose side are you on?" → side
  side    LINNET     I don't know whose side I'm on. (She looks at Isel.) I know whose side she's on.
          ISEL       Yours! (To the player.) And yours! Everybody's! Can we stop now? My arms are tired.
    c1 "Come up with me. He's at the top." → up
  up      LINNET     (Standing.) I'll come. I won't help. (A beat.) I'll help a bit.
```

The spoken line is conditional text, not a choice: in content it is three nodes with `if` entries on the flags
(dialogue `entries`), all leading to `side`.

### m7.25 The Edge of the Page

The Margin (`ow:1:-3`). The paper ends in white. Grisaille sits on the edge with his feet over nothing. The reveal is
written to make the player believe for a few lines that he is confessing to the scraping. He is not.

```yaml
- id: m7.25.the_margin
  kind: main
  giver: auto(flag(f.linnet_stopped))
  stages:
    - id: edge
      objectives: [Reach area.margin.edge !]
      on_enter: [spawn(grp.margin_reveal, area.margin.edge, personal)]
    - id: grisaille
      objectives: [Talk npc.grisaille_margin]
      on_complete: [give_item(it.original_page), set_flag(f.margin_reveal)]
  rewards: { xp: 0.45L, glint: 1000 }
  dialogue: d.m7.25
```

```text
d.m7.25 (Grisaille, sitting on the edge of the page; Pell a little way back; Linnet and Isel on the last step)
  start   GRISAILLE  You came up the stair. Good. Sit. Not too close to the edge, it's — well. It's the edge.
                     [if f.margin_stance_answer] Aubrey wants me to answer for it. She's right.
                     [if f.margin_stance_draw]   Ione wants me to draw. She's right too. That's the trouble with them.
                     [if f.margin_stance_alone]  Tobiah wants to know about the trees. (Almost a laugh.) Oak gall and
                                                 a dry brush, Tobiah.
    c1 "Did you scrape the First Draft?" → scrape
    c2 "Who are you?" → who
  who     GRISAILLE  I'm the Hand. You'd worked that out. I drew both drafts. I drew the town, and the roads, and Pell,
                     and every one of you. On a pattern. A boy's. On graves.
          → scrape
  scrape  GRISAILLE  I took the stone out of the drawer that night. I'll say that. I took it out because I was going to
                     do what I should have done years before: scrape her hands and start them again, properly. I
                     couldn't. I put it down on the table. I went for a walk. (A long pause.) When I came back the world
                     was gone.
    c1 "Then who —" → who_did
  who_did GRISAILLE  She did. She'd watched me finish a boy and a road and a hundred countries and not her. She
                     picked up the stone I left on the table and she scraped. Aldo first, because she loved him most.
                     Then everything. And the stone takes from the hand that holds it, as well as from the page. She
                     forgot. She was sitting in the ruin asking who had done it.
    c1 "And you told her it was you." → told
  told    GRISAILLE  I didn't tell her anything. She looked at me and decided. I let her. (He looks at his hands.) A
                     girl who hates her father can live. A girl who knows she did that can't. I let her hate me. It was
                     the only thing I ever finished for her.
    c1 "Why haven't you drawn since?" → since
  since   GRISAILLE  Because the last time I put something down unfinished, she picked it up. (He takes a folded page
                     from his coat.) Here. This is yours. The first one. I wrote it on every Wayfarer's page.
                     {give_item(it.original_page)}
          (The page: "Wayfarer, the second. Do not let her see you.")
    c1 "You were warning me about her." → warning
  warning GRISAILLE  No. I was keeping you from her. So she'd never look at you and see him. A hundred thousand
                     times, him, walking about, and none of you him.
          PELL       (From behind.) You could have told me.
          GRISAILLE  I could have told everybody, Pell. That's the whole trouble. I'm a very careful man.
```

### m7.26 Aldo

The cliffhanger. Ysolde comes up out of the fold at the edge of the page, with her Scrapers. She sees the player,
finally: the Aldo-shaped Wayfarer standing next to the Hand. She says _"Aldo,"_ with a hundred winters in it, and her
Scrapers close in to lift him out of the player. Then she sees Grisaille, and the Pumice's theft cannot hold against
the sight of him, and she remembers. All of it. She makes a sound that is not a word. Behind her, out of the fold, the
Pumice comes grinding, the size of a hill, shaped like a raging hand.

```yaml
- id: m7.26.aldo
  kind: main
  giver: auto(flag(f.margin_reveal) & level_ge(70))
  stages:
    - id: queen
      on_enter: [play_cue(cue.aldo)]
      objectives: [Signal]
      on_complete: [set_flag(chapter_4), set_flag(f.ysolde_remembers), play_cue(cue.act4_world_change)]
  rewards: { xp: 0.10L, glint: 500, title: t.the_second }
```

The `Signal` is completed by the end of `cue.aldo` (the cutscene's last frame sends `signal`). The level gate is the
one hard gate of Term 7: a player who reached the Margin early waits at 69 with Grisaille, who has things to say
while they wait (three idle lines, a tea cup, a joke about the edge, and Proctor Hask's list: every name a blot has
spoken since `m1.10`, which Hask sent up to the Margin with the Studios, kept on one long sheet, the player's
under-name among them; Grisaille reads it aloud, name by name, without comment).

```text
cue.aldo (the Margin, at dusk)
  YSOLDE     (Coming up out of the fold, the wet brush in her scribbled fist. She sees the player.) Aldo.
             (Softer.) A sketch is paper. I said not him to paper. You walk like him.
  (Her Scrapers move. Long thin hands reach for the player's outline. One lifts a corner.)
  YSOLDE     Aldo, it's me, it's — (She sees Grisaille. Everything stops.)
  GRISAILLE  Hello, love.
  (Her face. The Pumice's theft breaks like a seal. In her eyes, quickly, the night: the stone on the table, Aldo's
   face as she scraped him first, the world going white.)
  YSOLDE     (A sound that is not a word.)
  (Behind her, the fold at the edge of the page splits. Something grey comes up out of it, grinding: a hand of stone
   the size of a hill, fingers clawed in a rage that is hers.)
  PELL       (Very quietly.) Oh, that's not good.
```

**Act IV world change** (`cue.act4_world_change`): the Margin's door to the Gutter appears on the shared map for
everyone who has finished Term 7; raids open (spec ch4: raids, far zones, aspects).

---

## Term 8: The Gutter (70, the capstone)

The fold between this page and the next, where the Pumice has ground for a hundred winters, feeding on every erasure
and every unlawful kill since. Two versions, the same fight ([dungeons-and-raids.md](dungeons-and-raids.md#6-the-gutter)):

- **The Gutter (story)**, party 1–5, `dn.gutter_story`. Allied NPCs fill a short party: Linnet (with Isel), Pell,
  and the player's Studio master. Tuned so a solo player with the NPCs can finish it at 70 in decent gear (rare
  items at +5). Clearing it sets the campaign-done flag (`chapter_5`, world tier III, spec §14.1).
- **The Gutter (raid)**, raid 6–20, `rd.gutter`: every phase with its role checks and the raid-only uniques; weekly
  loot lockout; not needed for the story.

| #   | Id                    | Name          | Lvl | Where                       | Type                 | xp    |
| --- | --------------------- | ------------- | --- | --------------------------- | -------------------- | ----- |
| 1   | `m8.01.into_the_fold` | Into the Fold | 70  | the Margin                  | assemble             | 0.10L |
| 2   | `m8.02.the_gutter`    | The Gutter    | 70  | the Gutter (story instance) | capstone: the Pumice | 1.00L |
| 3   | `m8.03.proof`         | Good Evening  | 70  | the Margin                  | cliffhanger; Proof   | 0.05L |

### m8.01 Into the Fold

Everyone comes to the Margin: the three Studios, the knights of the March with Dame Hollis, Linnet and Isel, Pell,
Corvin with his flag, and Ysolde, who has not said a word since she remembered. The player talks to each (any order,
`mode: all`); each says one thing. The last is Ysolde, who says nothing; the player can sit beside her, or not.

```text
d.m8.01 (at the fold; one line each)
  gall      GALL       I'm for the living. Today that's all of us. Don't make me say it twice.
  plumb     PLUMB      I've never been inside a fold. (Delighted, frightened.) Look at it. No, don't touch it.
  whiting   WHITING    If it can't be fixed, we wipe it. If it can, I'll hold your coat.
  hollis    HOLLIS     I keep the door. (She looks at Ysolde.) Still hers.
  corvin    CORVIN     I would like it noted that I am announcing nobody. I have never been so frightened in my life.
  ysolde    (Ysolde sits on the edge, her scribbled hands in her lap. She does not look at the player.)
    c1 (Sit beside her.) → sit
    c2 (Leave her be.) → End
  sit       (She does not speak. After a while she leans, very slightly, against the player's shoulder.)
            {set_flag(f.sat_with_ysolde)}
```

### m8.02 The Gutter

```yaml
- id: m8.02.the_gutter
  kind: main
  giver: auto(quest_state(m8.01.into_the_fold, done))
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: silt
      on_enter: [teleport(dn.gutter_story)]
      objectives: [Kill tag.gutter_silt ×30 @area.gutter.lower_fold !, Reach area.gutter.grinding_floor !]
    - id: pumice
      objectives: [Kill npc.the_pumice ×1]      # phases two and three are its hp thresholds (boss data, spec §14.4)
    - id: hands
      on_enter: [play_cue(cue.grisaille_cannot)]
      objectives: [UseSkill it.kneelers_glove ×1, Puzzle pz.ysoldes_hands ×1]
      mode: InOrder
    - id: stone
      on_enter: [play_cue(cue.ysolde_breaks_the_pumice)]
      objectives: [Signal]
      on_complete: [set_flag(chapter_5), set_flag(chapter_5_gutter), set_flag(f.drew_ysoldes_hands)]
  rewards: { xp: 1.00L, glint: 3000, items: [rolled(any, legendary, class)], title: t.who_drew_the_hands }
  dialogue: d.m8.02
```

**The fight** (spec §14.4 boss data; the raid version is in [dungeons-and-raids.md](dungeons-and-raids.md#6-the-gutter)):

1. **The lower fold.** Everything ever erased has silted up here: blots of people from both drafts, Scrapers who gave
   up, scraps of the player's own under-figure (a one-off add that says the under-figure's name in the player's
   under-figure's manner). Thirty silt kills open the grinding floor.
2. **The Pumice** (level 70, raid-boss rank in the story version scaled to the party): a hand of grey stone scraping
   the arena from the edges in (the floor shrinks in steps at 80, 60 and 40 %). Its specials: _scrape_ (a sweep of
   the palm across a third of the arena, telegraphed by dust), _grind_ (a knuckle slam that leaves erased ground: no
   healing on it), _forget_ (a debuff that hides the player's skill bar icons for 6 s; the skills still work). It
   heals on every add that dies on erased ground.
3. **The hands.** At 25 % the Pumice turns its scrape on Ysolde. Grisaille holds out his old hand to finish her
   hands, and cannot: his hand shakes, and the line won't come (`cue.grisaille_cannot`). "I can't. I never could." He
   gives the last of his ink to the player: they were drawn with it, so they can hold it. The player uses the
   **Kneeler's Glove** to lift her scribbled hands off the paper and draws new ones along her ghost-lines
   (`pz.ysoldes_hands`, an `order` puzzle along twelve ghost-line points with no fail: a wrong point is just a wobbly
   line, and the drawing is scored for the title tier, never failed). The allies hold the Pumice off meanwhile.
4. **The stone.** Ysolde closes her new hands for the first time. She does not say anything. She picks up the Pumice,
   which is the size of a stone again, and breaks it on her knee.

Every player sees their own hero draw the hands. The drawing the player makes is saved (a 12-point polyline) and
shown on the Long Wall's portrait of Ysolde in their phase: each player's Ysolde has the hands they drew.

```text
cue.grisaille_cannot
  (The Pumice's palm comes down over Ysolde. Grisaille steps in front of her and holds out his hand, a brush in it.)
  GRISAILLE  Hold still, love. I'll do them now. I'll do them properly now.
  (His hand shakes. The brush touches the paper. Nothing comes. He tries again. Nothing.)
  GRISAILLE  I can't. (Softly.) I never could. (He turns to the player and holds out the brush, ink end first.) You
             were drawn with this. You can hold it. I can't anymore. Please.

d.m8.02 (Ysolde, after; she says nothing, so the only node is the player's)
  start   (Ysolde opens and closes her new hands. She looks at them for a long time.)
    c1 "They're yours." → End
    c2 (Say nothing.) → End
```

**Personal variants.** A Warden carries the Hearthkeeper's Ward down and hangs it on the fold's mouth (Ysolde's door,
again); an Emberwright's Ashen Staff lights the line Grisaille cannot draw (the ghost-line points glow, the puzzle's
points are easier to see); a Strider is the one who goes ahead into the lower fold and comes back with the route
([class-threads.md](class-threads.md)).

### m8.03 Good Evening

As the Gutter closes, something steps out of the other side of the fold, from the next page: a tall, exact figure with
a seam down the middle of his face, carrying a rolled sheet under one arm.

```yaml
- id: m8.03.proof
  kind: main
  giver: auto(flag(chapter_5_gutter))
  stages:
    - id: proof
      on_enter: [teleport(ow:1:-3), spawn(npc.proof, area.margin.edge, personal), play_cue(cue.proof_arrives)]
      objectives: [Talk npc.proof]
      on_complete: [set_flag(f.met_proof), offer_quest(mg.01.both_drafts)]
  rewards: { xp: 0.05L, glint: 300 }
  dialogue: d.m8.03
```

```text
d.m8.03 (Proof, at the edge; he unrolls the sheet; it is this world, finished, perfect, and still)
  start   PROOF      Good evening. I am Proof. I come from the next page. There, this world is already finished: every
                     road ends, every figure is final, nobody walks off the edge of anything. I was asked to bring you
                     the copy. (He holds it out.) So you can stop.
    c1 "Who asked you?" → who
    c2 "We don't want to stop." → stop
  who     PROOF      It was in the commission. (He checks.) The commission does not say. That is unusual. Commissions
                     usually say.
  stop    PROOF      Ah. (He looks at the copy, then at the player, then at Ysolde, who is opening and closing her
                     hands.) That was not in my training. Would you explain it? I have time. I have, in fact, all of it.
```

---

## Graduation (70)

Both drafts share the page. The quests are personal (every change is a phase or a flag); the shared world only gets
its Act IV change. The ids are `mg.*`.

| #   | Id                        | Name              | Lvl | Where                              | Type                     | xp    |
| --- | ------------------------- | ----------------- | --- | ---------------------------------- | ------------------------ | ----- |
| 1   | `mg.01.both_drafts`       | Both Drafts       | 70  | Brinewick, Tollbridge, Umber Cross | tour (personal phases)   | 0.15L |
| 2   | `mg.02.the_one_under_you` | The One Under You | 70  | Hearthmere, the Long Wall          | the under-figure choice  | 0.10L |
| 3   | `mg.03.bunk_nine`         | Bunk Nine         | 70  | the Warden dormitory               | the Empty Bunk choice    | 0.10L |
| 4   | `mg.04.linnet_and_isel`   | Two Lines         | 70  | Umber Cross / the Atelier          | Linnet's choice          | 0.10L |
| 5   | `mg.05.the_ceremony`      | Graduation        | 70  | the Atelier                        | the ceremony; Journeyman | 0.15L |

Sum: 0.60 L.

### mg.01 Both Drafts

A walk through the changed world (each stop a personal phase: `spawn(…, personal)` of the returned townsfolk):
Brinewick standing at high tide and low; Tollbridge's two-coloured street, where the Two Keys house has the version
the player chose; Umber Cross, where Nell's coat fits. Odette's outline holds: she is at her shop, solid at the edges
for the first time since Term 4 (in the player's phase; the shared Odette still tracks the server's Spills, because
the Spills never stop).

### mg.02 The One Under You

At the Long Wall in Hearthmere's plaza (a new wall where the ghost fountain stood), the player's under-figure, whose
life they have learned in eight pieces, stands beside them for the first time as a full figure in umber. The choice
closes _Who Were You Drawn Over?_ ([npc-chains.md](npc-chains.md#who-were-you-drawn-over)).

```yaml
- id: mg.02.the_one_under_you
  kind: main
  giver: auto(quest_state(mg.01.both_drafts, done))
  stages:
    - id: wall
      objectives: [Reach area.hearthmere.long_wall !, Talk npc.under_figure]
      next: { by_choice: [{ choice: 1, stage: share }, { choice: 2, stage: rest }] }
    - id: share
      objectives: [Signal]
      on_complete: [set_flag(f.under_shared)]
      rewards_note: title t.twice_drawn
    - id: rest
      objectives: [Interact obj.long_wall]
      on_complete: [set_flag(f.under_rested)]
      rewards_note: title t.rememberer
  rewards: { xp: 0.10L, glint: 500 }
  dialogue: d.mg.02
```

`rewards_note` is not a field: in content the two titles are given by the dialogue choice's actions (a reward that
depends on a branch cannot sit in `rewards`). Both have `show_if: quest_state(mg.02, active)`.

```text
d.mg.02 (the under-figure, in their own manner of speaking, picked by the seed; written here for the manner
         "counts things" with the name Hesk)
  start   HESK       Seventy. You took seventy of my — your — of somebody's levels to get here. I counted.
    c1 "Walk with me. Share the line." → share   {choose(1), set_flag(f.under_shared), title(t.twice_drawn)}
    c2 "Rest. I'll cut your name where people can read it." → rest {choose(2), title(t.rememberer)}
  share   HESK       Two lines, then. (A faint second outline settles beside yours.) I'll be quiet. Mostly. I'll count
                     things for you.
  rest    HESK       Cut it deep. People's eyes slide off shallow names. (They put their hand on the Wall.) Hesk. One
                     S. Some people put two.
```

Each of the twelve manners has its own version of these three nodes, keyed by `under_manner` (a template slot, like
`{under_name}`: the client fills it; the server only knows the choice).

### mg.03 Bunk Nine

If the player kept _The Empty Bunk_ going (`quest_state(n.bunk.06.the_register, done)`), they can draw Dunstan back:
he returns with no memory of the Atelier and is cheerful about it ("Sorry. Were we close? You look like we were
close."). Or they can let the bunk stay empty and keep his page (a journal item that holds every note the player
wrote). Without the chain, the quest is only the second branch. Full text in
[npc-chains.md](npc-chains.md#the-empty-bunk).

### mg.04 Two Lines

Linnet can come back to her Studio with Isel walking beside her as a second line, or leave the Atelier to live in
Umberlea with the Goslings. The player helps her choose; she decides (her choice is drawn from the player's
`f.linnet_trust_*` flags and the `f.told_gosling_*` answer: told `f.told_gosling_linnet` ("she walks beside a girl called Linnet"), she goes home with Isel's mother; otherwise
she stays, and Goody Gosling visits). Text in [npc-chains.md](npc-chains.md#linnet-and-isel).

### mg.05 Graduation

The ceremony in the Atelier's great hall. Ysolde, with her new hands, draws Grisaille's thin grey outline firm again:
the daughter finishing the father. Nobody says anything clever. Then the masters call the year's names, one at a
time; the player's is called last, and Corvin, who has asked to do this, announces it.

```yaml
- id: mg.05.the_ceremony
  kind: main
  giver: auto(quest_state(mg.02.the_one_under_you, done) & quest_state(mg.04.linnet_and_isel, done))
  stages:
    - id: hall
      objectives: [Reach area.hearthmere.great_hall !]
      on_enter: [play_cue(cue.graduation)]
    - id: name
      objectives: [Talk npc.corvin_announcing]
      on_complete: [set_flag(f.journeyman), set_flag(f.dog_ears_open), mark_map(ow:2:-3)]
  rewards: { xp: 0.15L, glint: 1500, title: t.journeyman, items: [it.studio_robe] }
  dialogue: d.mg.05
```

```text
cue.graduation
  (The great hall. Grisaille in a chair, thin and grey, the colour gone out of his outline. Ysolde kneels beside him.
   She lifts a brush with her new hands. She is not good at it yet. She draws his outline, slowly, from the shoulder
   down, and the colour comes back where her line goes.)
  GRISAILLE  (When she reaches his hands.) Leave those. (Beat.) No. Do them. Do them properly.
  (She does them properly. Nobody says anything clever.)

d.mg.05 (Corvin, at the lectern, with a roll)
  start   CORVIN     (To the hall.) I have announced kings, and a queen, and a boy who would not stand still. I have
                     never announced a Wayfarer. (He unrolls.) {player_name}, of {studio_name}. The second. (He looks up.)
                     Journeyman of the Atelier. (He rolls it up.) That one I've kept. I'll hang it next to his.
```

**After Graduation.** The player is a Journeyman (title, Studio robe, world tier III). The Dog-Ears' creased gates
open for them (`f.dog_ears_open` & level 70), and Proof is waiting at Haywick's gate in Strawmere with his rolled-up
copy, asking questions ([dog-ears.md](dog-ears.md)).
