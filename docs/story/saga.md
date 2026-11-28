# The saga: Pentimento

> _Pentimento: an earlier drawing that shows through the paint, because the artist changed their mind._

The full story for premise A ([premises.md](premises.md#premise-a-pentimento)), which the owner picked. This file is the
world bible, the map, the Studios, the cast and the plot from the first minute to level 99 and the season after. The
quests that carry it, with draft dialogue and the repeatable grind, are in [quests/](quests/README.md). How it was
reviewed is in [critique-log.md](critique-log.md).

Nothing here is built yet. The progression and PK rules are the contract in [docs/specs/mmo.md](../specs/mmo.md),
including the owner's answers in its §20. Where this story needs something the spec does not have, or where the spec
contradicts itself, it says so in [the contract section](#contract-with-mmomd).

The world, its tone and some names come from the reference game, kevintngo/procedural-rpg ("Brushwild", MIT): Hearthmere,
the thirteen countries, the classes, the creature families, Odette, Bram, Tamsin, Pell, the Inkbound, inkstone, glint
and the named uniques. "Brushwild" is the reference's name and cannot be ours; [three game names](#game-name) are
proposed below. No code is ported by this file; the credit is in `THIRD_PARTY_NOTICES.md`.

## Contents

1. [The saga in one page](#the-saga-in-one-page)
2. [World bible](#world-bible)
3. [The map: 7 × 7 zones and level bands](#the-map-7--7-zones-and-level-bands)
4. [The Studios (the houses)](#the-studios-the-houses)
5. [Cast](#cast)
6. [The plot, term by term](#the-plot-term-by-term)
7. [Graduation, the Dog-Ears and the Master's Piece](#graduation-the-dog-ears-and-the-masters-piece)
8. [Class threads](#class-threads)
9. [Personal threads](#personal-threads)
10. [Seasons: every season is a new page](#seasons-every-season-is-a-new-page)
11. [PK and war in the story](#pk-and-war-in-the-story)
12. [Economy, items and the grind in the story](#economy-items-and-the-grind-in-the-story)
13. [Game name](#game-name)
14. [Contract with mmo.md](#contract-with-mmomd)

---

## The saga in one page

**Logline.** The world is a drawing, and you are one of the last figures its Hand drew, drawn over the bare place
where someone was rubbed out. You come to the Atelier, the school where Wayfarers learn to draw on the world itself,
just as the erased world starts to show through the paper and its queen starts looking for the face she lost.

**What it is about.** What we owe the people we replaced. A maker who could not bear to finish his work, and a
daughter who could not bear that he would not. Every major character has been drawn over someone, or has drawn over
someone, and the saga asks each of them, and the player, what to do about it. The answer it gives is not "erase it"
and not "go back"; it is "draw both, and keep walking".

**The three questions**, one per stretch of the game:

| Levels | The question                                                                    | Answered                                       |
| ------ | ------------------------------------------------------------------------------- | ---------------------------------------------- |
| 1–45   | _Who scraped away the First Draft, and why is it coming back?_                  | Term 7, at the Margin: Ysolde did, and forgot. |
| 45–70  | _Can a drawing that was never finished be finished now?_                        | Term 8, in the Gutter: yes, by you.            |
| 70–99  | _Who asked for the Fair Copy, a version of this page that is already finished?_ | Left open on purpose: the season hook.         |

**The ladder of reveals.** Each term answers the question the last one asked and ends on a sharper one.

| Term     | Cliffhanger (the new question)                                                                                     |
| -------- | ------------------------------------------------------------------------------------------------------------------ |
| 1        | The first Inkbound out of the Atelier cellar calls you by a name that is not yours. _Whose?_                       |
| 2        | Corvin: the mustard mark on every beast is where the Pumice slipped. "Ask your master when he last drew a line."   |
| 3        | A road you never walked is drawn on your Field Term map: _"Aldo's road. Low tide only."_                           |
| 4        | Odette's outline is fading. She is Erased, redrawn by mercy, and will not say by whom.                             |
| 5        | The easel in the Winter Studio is empty, and the brush is gone.                                                    |
| 6        | Pell is gone. His oldest drawer holds a hundred winters of notes on every Wayfarer, corrected in Grisaille's hand. |
| 7        | Ysolde sees you at last: _"Aldo."_ Then she sees Grisaille, and remembers. The Pumice comes through the fold.      |
| 8        | Proof, a stranger from the next page, steps out of the closing Gutter carrying a finished copy of the world.       |
| Dog-Ears | On the back of the page, in a hand with no hesitation in it at all, one word: _"Approved."_                        |

**Voice.** Short, plain and warm, with a dry joke now and then, as in the reference ("Do not sneeze near it."). The
darkest scene in the game is still told by someone who sounds like a person. The contrast that drives everything is a
warm sketchbook world against something that does not belong on the page.

> _A doorway, drawn in a field, with no house around it. The grass grows through it. Somebody has kept the step
> swept._

---

## World bible

### The physics of the page

The world knows it is a drawing. Its physics are the physics of the art, and every system in the game has a reason
in them.

| On the page                            | In the world                                                                                        | In the game                                                            |
| -------------------------------------- | --------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| Ink                                    | Matter that stays. What is inked is real and lasting.                                               | Inkstone, Inkbound gear, Re-inking (upgrades).                         |
| Pencil                                 | Matter that can still change. Most of the living world is pencil over ink.                          | Shade, weathering, the soft light of the reference look.               |
| Bare paper                             | Light. Where the paper shows, it is day.                                                            | Day and night; the reference's night bonus.                            |
| Erasing                                | Death without a body. The erased are forgotten by everyone drawn after them.                        | The Erased, the Scrapers, the Empty Bunk thread.                       |
| A smudge                               | A wound. Smudges heal, or spread.                                                                   | Damage over time, Smudge Camps (outlaws), the Copy Room.               |
| A spill                                | Corruption. Ink from under the page wells up where the paper is worn thin.                          | Spills (rifts), spreading darkness, the server's open-Spill count.     |
| A fold                                 | A place the eraser cannot reach. Inside a fold, things last.                                        | The Gutter (the fold between pages) and the Dog-Ears (folded corners). |
| A ghost-line                           | A line that was rubbed out but left a groove in the paper. You can see it at a slant, or with heat. | The First Draft showing through: puzzles, story sites, Memories.       |
| Red pencil                             | A teacher's correction.                                                                             | Red names (PK).                                                        |
| The mustard-yellow mark on every beast | The place where the Pumice slipped and nicked the drawing underneath. It still hurts.               | The reference's weak spot, given a reason.                             |

### How the world was made, and unmade

This is the truth. The player learns it in pieces over seventy levels and believes three different wrong versions on
the way.

1. **The First Draft.** A hundred and some winters ago, an artist the world calls the Hand drew a world in old,
   warm media: sanguine (red chalk), bistre and umber (brown inks). His first drawing was a girl, fast and loving, and
   he could not get her hands right. He tried for years. He drew a world around her instead, so she would have
   somewhere to stand: a queen's country, her knights, her people, her apothecary Odette, and a boy who could walk off
   the edge of a drawing and make more of it by walking. That boy was **Aldo**, the first Wayfarer. He was the first
   figure the Hand ever finished.
2. **The scraping.** Ysolde, still unfinished, watched her father finish a boy, a road, a hundred countries, everything
   but her. One night she took the **Pumice**, the stone scribes used to scrape old writing off vellum, and she
   scraped. Aldo first, because she loved him most and could not bear that he was finished and she was not. Then
   everything. Before the Pumice reached the corners, Aldo, already half gone, folded the four corners of the page
   over to protect them. Then he was gone. The Pumice takes memory from the one who holds it as well as lines from the
   page, so when it slipped from Ysolde's fingers that could not hold it, she forgot what she had done.
3. **The second draft.** The Hand found her in the ruin, asking who had done this. He could not tell her. A daughter
   who hates her father can live; a daughter who knows she did that cannot. So he let her believe that **he** had
   scraped her world, and he put her on an easel in a studio in the snow, asleep, with the brush left wet: a promise
   to finish her one day. He drew a new world over the wreck in the medium he had left, ballpoint and coloured
   pencil: Hearthmere first, then the roads, then the countries. Where First-Draft people had stood, the paper was
   worn too thin to draw on cleanly, so he drew new walking figures there, the **Wayfarers**, and for every one of
   them he used the only pattern he knew for a figure who walks: Aldo's. Every Wayfarer is _"the second"_: Aldo's
   shape, drawn over someone else's place.
4. **The hiding.** Then the Hand lost his nerve. He shrank himself into a teacher, Master Grisaille of the Atelier,
   and stopped drawing. He has not drawn a line in a hundred winters. The world has grown since then only where
   Wayfarers walk.
5. **The Pumice was never put down.** It fell into the Gutter, the fold between this page and the next, and it kept
   grinding. Wherever the two drafts meet, it wears the paper thin and ink wells up: Spills. Over a hundred winters
   it has worn into the shape of the last hand that held it: Ysolde's, in her rage.

The three wrong versions the player believes on the way: "the Inkbound are monsters" (until Term 2), "the Hand scraped
the First Draft and Ysolde wants revenge" (Terms 3 to 6), and "Grisaille is guilty of everything" (the middle of Term
7). The last one is half true, which is why it is the hardest to let go of.

### Places that matter

- **Hearthmere** is the first thing the Hand drew in the second draft. It is the only town every Wayfarer shares: the
  stash, the market, the smith. It is never taken away from anyone (spec §5, the hub stays shared). Story beats that
  change the hub happen in phased copies of it.
- **The Atelier** stands above Hearthmere's plaza: the Hand's old workshop, now the school where Wayfarers learn
  **linework**, the craft of drawing on the world with intent. A Warden's ward, an Emberwright's flame and a Strider's
  snare are all lines laid down on purpose. Its wings: the Studios' three common rooms, the Critique Hall (arena), the
  Gallery (the market, called the Exhibition), the Copy Room (jail), the Register (the attendance desk) and the
  cellars.
- **The First Draft** is under everything. You see it as grey **ghost-lines**: a doorway in the middle of a field, a
  staircase up a hill that is no longer there. **Standing stones** are where the First Draft's lines were cut deepest;
  touching one shows a **Memory**.
- **Spills** are black rifts where the Pumice wears through. A closed Spill leaves a stain that fades in a day. An open
  one spreads.
- **The Margin** is the edge of the page, past Skyfell, where the paper ends in white.
- **The Gutter** is the fold between this page and the next. The Pumice is in it.
- **The Dog-Ears** are the four corners of the page that Aldo folded over. The countries inside them, the first ones
  Ysolde was ever given, have been asleep in the fold for a hundred winters.

### The rules of the Erased

- An erased figure is forgotten by everyone drawn **after** them. First-Draft people remember; second-draft people do
  not. When a second-draft person is erased (it happens in Term 6), everyone forgets them except Wayfarers, because
  Wayfarers are drawn on Aldo's pattern and Aldo was the one figure who remembered everything he walked past.
- The **Erased** are what is left of scraped people: ghost-lines with some will. Most are mute. A few can still talk:
  Herald Corvin, the Scrapers, and the under-figures beneath Wayfarers.
- **Inkbound** are blots: several scraped people run together by ink until they are one angry shape. They are not
  monsters. They are crowds that lost their edges. Killing one does not hurt anyone; it lets the ink settle, and each
  blot that settles gives back a scrap of something (the game's materials). This is said once, plainly, in Term 2, and
  then the game lets you fight them without guilt, because that is what the Erased in the story ask you to do.
- **Under-figures.** Beneath every Wayfarer is the person whose place they were drawn on. Each player's is different,
  picked from a per-player seed (a name, a trade, a country, a manner of speaking, three memories). You learn about
  yours one piece at a time in _Who Were You Drawn Over?_ (see [personal threads](#personal-threads)).

### Time, light and tide

- **The world clock** runs a day in two real hours (spec M15). Night is when ink is strongest: creatures see farther
  and hit harder, and pay more (the reference's night rule). Ghost-lines are easiest to see at dawn and dusk, when the
  light is low and slanting, so some quests want those hours (`world_hour_in`).
- **The tide** at Saltreach follows the world clock: two low tides per world day, about 15 real minutes each. The
  drowned town of Brinewick can be walked only then.
- **Terms.** In the story, the levels are the Atelier's terms. Levels 1 to 70 are eight terms; 70 is Graduation, when a
  Wayfarer becomes a Journeyman; 99 is the Master's Piece, when they become a Master.

### Names and words

| Word           | Meaning                                                                    |
| -------------- | -------------------------------------------------------------------------- |
| Wayfarer       | A player character. "Wayfarer, the second."                                |
| Linework       | The craft of drawing on the world; what classes and skills are.            |
| The Hand       | The artist who drew both drafts. Grisaille.                                |
| Glint          | Money (the reference's word; the spec's "gold").                           |
| Re-inking      | Upgrading an item (+0 to +10).                                             |
| Inlay          | A gem in a socket.                                                         |
| The Exhibition | The marketplace, held in the Atelier's gallery.                            |
| The Ink Post   | Mail.                                                                      |
| A Critique     | A duel. The Critique Hall is the arena.                                    |
| A Challenge    | A vendetta.                                                                |
| Corrections    | PK points. A red name is "corrected"; a dark red name is "struck through". |
| The Copy Room  | Jail.                                                                      |
| Circle         | A guild.                                                                   |
| The Hanging    | The weekly territory war.                                                  |
| The Laurel     | The season's house cup.                                                    |
| A Memory       | A past world event replayed at a standing stone.                           |

---

## The map: 7 × 7 zones and level bands

The world at launch is 7 × 7 zones (spec §0), `ow:<zx>:<zz>`, Hearthmere at (0, 0). In this file **zx grows east and zz
grows south**, so the north row is zz = −3. The thirteen reference countries all appear, plus three First-Draft
countries that Ysolde draws back in Term 7. Ring 3 is split: its four **sides** are levels 45 to 70, its four
**corners** (three zones each) are the Dog-Ears, 70 to 99.

```text
        zx:  -3            -2            -1             0             1             2             3
zz -3   [Silverbirch]  [Silverbirch]   Skyfell       Skyfell       Skyfell     [Strawmere]   [Strawmere]
zz -2   [Silverbirch]   Cinderfell    Deepfir       Deepfir       Deepfir       Deepfir     [Strawmere]
zz -1    Bistrewood     Cinderfell    Saltreach     Larkmeadow    Larkmeadow    Hoarwood      Umberlea
zz  0    Bistrewood     Cinderfell    Saltreach    HEARTHMERE     Petalwood     Hoarwood      Umberlea
zz  1    Bistrewood     Cinderfell    Reedmarsh     Reedmarsh     Petalwood     Hoarwood      Umberlea
zz  2    [Capwood]      Amberwood     Amberwood     Amberwood     Amberwood     Hoarwood    [Roseheath]
zz  3    [Capwood]     [Capwood]     Sanguine M.   Sanguine M.   Sanguine M.  [Roseheath]   [Roseheath]
```

`[ ]` marks the Dog-Ears. The walk goes clockwise from the north in every ring, so a player heads out of Hearthmere
north into Larkmeadow and spirals outward.

### Zone table

Bands are content-set per zone (spec §5.1 reads `levelAt(dist)` ± 3; see [the contract](#contract-with-mmomd) for why
this story overrides it). "Term" is the story term that brings you there; "Spec ch" is the progression chapter of spec
§13.9. Territories are fought over in the weekly Hanging (spec §15.7).

| Zone                               | Country        | Zone name                           | Levels | Term | Spec ch | Town (safe) / hub              | Territory  | Notes                                                          |
| ---------------------------------- | -------------- | ----------------------------------- | ------ | ---- | ------- | ------------------------------ | ---------- | -------------------------------------------------------------- |
| `ow:0:0`                           | Hearthmere     | Hearthmere and the Commons          | 1–10   | 1–2  | 1       | Hearthmere, the Atelier        | no         | Hub. The Commons, Millrace, the Old Orchard, the cellar Spill. |
| `ow:0:-1`                          | Larkmeadow     | The Lea                             | 10–13  | 3    | 2       | Fallowgate                     | no         | Kites, larks, the first standing stones.                       |
| `ow:1:-1`                          | Larkmeadow     | Kitefield                           | 12–15  | 3    | 2       | —                              | no         | Barrows, high wind, the first open Spill.                      |
| `ow:1:0`                           | Petalwood      | Petalwood Verge                     | 13–16  | 3    | 2       | Marrowby                       | no         | Pressed-flower wood.                                           |
| `ow:1:1`                           | Petalwood      | The Pressing                        | 15–18  | 3    | 2       | —                              | no         | Where the pages press together; the Flower Press dungeon.      |
| `ow:0:1`                           | Reedmarsh      | The Shallows                        | 17–20  | 4    | 2       | Sallow Ferry                   | no         | Reed beds, eel weirs, Grandmother Blot.                        |
| `ow:-1:1`                          | Reedmarsh      | The Withy Fens                      | 19–22  | 4    | 2       | —                              | yes        | First territory: PK opens at 20.                               |
| `ow:-1:0`                          | Saltreach      | The Strand                          | 21–24  | 4    | 2       | Gullhaven                      | no         | Aldo's road starts here; Low Tide Crossing.                    |
| `ow:-1:-1`                         | Saltreach      | The Tidestones                      | 22–25  | 4    | 2       | —                              | yes        | Brinewick, the drowned town; the Inkwell.                      |
| `ow:-1:-2`                         | Deepfir        | Firstsnow                           | 25–27  | 5    | 3       | Hob's Halt                     | no         | Snow that rubs out footprints.                                 |
| `ow:0:-2`                          | Deepfir        | The Hush                            | 26–28  | 5    | 3       | —                              | yes        | Old fir, no birdsong.                                          |
| `ow:1:-2`                          | Deepfir        | Coldframe                           | 27–29  | 5    | 3       | —                              | no         | Abandoned glasshouses.                                         |
| `ow:2:-2`                          | Deepfir        | The Winter Studio                   | 28–30  | 5    | 3       | —                              | no         | The Hand's studio under the snow.                              |
| `ow:2:-1`                          | Hoarwood       | Rimeholt                            | 30–32  | 5    | 3       | Rimewick                       | no         | Frost-white wood.                                              |
| `ow:2:0`                           | Hoarwood       | The Rooting                         | 31–33  | 5    | 3       | —                              | yes        | Bristlehog wallows; the Old Hog.                               |
| `ow:2:1`                           | Hoarwood       | Lantern Hollow                      | 32–34  | 5    | 3       | —                              | no         | Glimmerwisp hollows.                                           |
| `ow:2:2`                           | Hoarwood       | The Thaw                            | 33–35  | 5    | 3       | —                              | no         | Where Hoarwood melts into Amberwood.                           |
| `ow:1:2`                           | Amberwood      | Tollbridge                          | 35–37  | 6    | 3       | Tollbridge                     | no         | The first overdrawn town.                                      |
| `ow:0:2`                           | Amberwood      | The Amber                           | 36–38  | 6    | 3       | —                              | yes        | Resin trees with things caught in them.                        |
| `ow:-1:2`                          | Amberwood      | Leafmould                           | 37–39  | 6    | 3       | —                              | no         | Rotting gold; Puffcap fields.                                  |
| `ow:-2:2`                          | Amberwood      | The Overdraw                        | 38–40  | 6    | 3       | —                              | no         | Sanguine lines eating the amber.                               |
| `ow:-2:1`                          | Cinderfell     | Kilnside                            | 40–42  | 6    | 3       | Kilnside                       | no         | Kilns and ash, the old fires.                                  |
| `ow:-2:0`                          | Cinderfell     | The Ashfall                         | 41–43  | 6    | 3       | —                              | yes        | Grey snow that is not snow.                                    |
| `ow:-2:-1`                         | Cinderfell     | Cinder Wall                         | 42–44  | 6    | 3       | —                              | no         | Sepia's wall against the overdraw.                             |
| `ow:-2:-2`                         | Cinderfell     | The Clinker                         | 43–45  | 6    | 3       | —                              | no         | Slag hills; Gall the Unwashed.                                 |
| `ow:3:-1`                          | Umberlea       | The Queen's Road                    | 45–48  | 7    | 4       | Umber Cross (First-Draft town) | no         | The First Draft, alive again, in brown ink.                    |
| `ow:3:0`                           | Umberlea       | Old Court                           | 47–50  | 7    | 4       | —                              | yes        | Ysolde's court, half drawn.                                    |
| `ow:3:1`                           | Umberlea       | The Orchards of Umber               | 49–52  | 7    | 4       | —                              | no         |                                                                |
| `ow:1:3`                           | Sanguine March | Redfield                            | 51–54  | 7    | 4       | Ruddock (outpost)              | yes        | Red-chalk battlefields; the Crosshatch.                        |
| `ow:0:3`                           | Sanguine March | The Muster                          | 53–56  | 7    | 4       | —                              | no         | Where Ysolde's knights wake.                                   |
| `ow:-1:3`                          | Sanguine March | Sanguine Keep                       | 55–58  | 7    | 4       | —                              | yes        | Sir Brannoc's keep; Sanguine Keep dungeon.                     |
| `ow:-3:1`                          | Bistrewood     | The Washes                          | 57–60  | 7    | 4       | Quillon (Graphite outpost)     | no         | Brown-ink wood, washed thin.                                   |
| `ow:-3:0`                          | Bistrewood     | The Studies                         | 59–62  | 7    | 4       | —                              | yes        | The Hand's early studies, walking about.                       |
| `ow:-3:-1`                         | Bistrewood     | Hatchwood                           | 61–64  | 7    | 4       | —                              | no         | Trees drawn in crosshatch, very dense.                         |
| `ow:-1:-3`                         | Skyfell        | The Scree                           | 63–66  | 7    | 4       | Last Light (outpost)           | no         | The climb begins.                                              |
| `ow:0:-3`                          | Skyfell        | The Hand's Stair                    | 65–68  | 7    | 4       | —                              | yes        | A staircase that was there in both drafts.                     |
| `ow:1:-3`                          | Skyfell        | The Margin                          | 67–70  | 7–8  | 4–5     | —                              | no         | The edge of the page; the door to the Gutter.                  |
| `ow:2:-3`, `ow:3:-3`, `ow:3:-2`    | Strawmere      | Stubble, the Rick, Gleaning         | 70–78  | D1   | 5       | Haywick (in the Rick)          | `ow:3:-3`  | The first Dog-Ear.                                             |
| `ow:3:2`, `ow:3:3`, `ow:2:3`       | Roseheath      | Briar, the Hips, Stillgarden        | 77–85  | D2   | 5       | Thornby (in the Hips)          | `ow:3:3`   | The finished town (Stillgarden).                               |
| `ow:-2:3`, `ow:-3:3`, `ow:-3:2`    | Capwood        | the Gills, Ring Hollow, the Spores  | 84–92  | D3   | 5       | Morel (in Ring Hollow)         | `ow:-3:3`  | Aldo's footprints.                                             |
| `ow:-3:-2`, `ow:-3:-3`, `ow:-2:-3` | Silverbirch    | Paperbark, the Last Fold, Whitewood | 91–99  | D4   | 5       | Birchmoot (in Paperbark)       | `ow:-3:-3` | The last fold. Aldo.                                           |

Each zone has 4 to 8 training spots (spec §13.2); the quest files name them per zone. A gate warden at each hard gate
refuses characters below the zone's minimum level with a line in their voice ("The road's not drawn for your feet yet.
Come back taller.").

**The Gutter** is not a zone: it is an instance reached from the Margin (`ow:1:-3`) after Term 7: the story capstone
(party, 1–5) and the raid (6–20).

**Why the Dog-Ears are at the corners.** They are literally the page's folded corners. They open only after Graduation
(flag `chapter_5_gutter`) and level 70; before that their gates show a crease in the world, and the gate wardens say
"That bit's folded. Someone folded it on purpose, and folks who fold things on purpose usually have reasons."

---

## The Studios (the houses)

The three Studios of the Atelier are the game's houses, its factions (spec §11.4; owner answer 2). They disagree about
the most important question in the world: _what do we do about the First Draft?_ None of them is the villains' house.
Each is right about something and tempted toward its own cruelty.

|                           | **Sepia**                                                                                                            | **Graphite**                                                                                                                       | **Chalk**                                                                                                               |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Medium                    | Pen and ink                                                                                                          | Pencil                                                                                                                             | Chalk on slate                                                                                                          |
| Creed                     | _"What is inked stays inked."_                                                                                       | _"Every line can sit on another."_                                                                                                 | _"Wipe it and do better."_                                                                                              |
| For the First Draft       | Keep it buried. We owe the living first.                                                                             | Draw both worlds on one page.                                                                                                      | Wipe both drafts and draw a better one.                                                                                 |
| Values                    | Duty, protection, promises kept                                                                                      | Curiosity, layers, reconciliation                                                                                                  | Change, boldness, ambition                                                                                              |
| Temptation                | Cruelty in defence: "they're only ghosts"                                                                            | Letting the dead swallow the living                                                                                                | Erasing people as well as lines                                                                                         |
| Colours                   | Sepia brown on cream                                                                                                 | Graphite grey and silver                                                                                                           | White on slate blue-black                                                                                               |
| Crest                     | A nib crossed with a quill over a closed inkwell                                                                     | A pencil split lengthwise to show its core, ringed by three overlapping circles                                                    | An open hand wiping a slate, leaving one bright line                                                                    |
| Common room               | **The Scriptorium**: east wing, long desks, a fire, a ledger of every promise the Studio has made                    | **The Tracing Loft**: under the roof, light tables, sketches pinned in layers on every wall                                        | **The Slate Yard**: an open courtyard of chalkboards, rubbed clean every dawn                                           |
| Master                    | Master Aubrey Gall                                                                                                   | Master Tobiah Plumb                                                                                                                | Master Ione Whiting                                                                                                     |
| Vendor                    | Quartermaster Bede                                                                                                   | Old Lettice                                                                                                                        | Kit Chalker                                                                                                             |
| Boon flavour (small)      | Ward and endurance (toughness)                                                                                       | Insight (ghost-line reading, a little crit)                                                                                        | Momentum (move speed, a little attack speed)                                                                            |
| When it holds a territory | Stable spawns, cheaper repair, guarded roads (proctor patrols), and a rota of named elites with their own drop table | First-Draft ghost-shops and a ghost-cache per territory with First-Draft cosmetics and recipes; standing-stone Memories pay double | Spawns and gathering nodes redrawn each week: richer but less predictable; story sites, waystones and stones never move |

Holding effects stay inside the spec's rule: the owner house gets "a buff in that zone, house points and a share of
the zone's vendor and market tax" (§15.7). The flavours above are the content form of that buff; none of them changes
xp, so no Studio is a required pick.

**Sorting: the Mending.** At level 10, at the end of Term 2 (spec ch1), the three masters each ask you to mend a torn
ghost-line in the Atelier's plaza. You choose how: ink it fast (Sepia), draw your line beside it so both show
(Graphite), or wipe it and draw a new one (Chalk). The dialogue before it asks three questions through the term and
recommends the Studio your answers lean toward; you can always pick another (spec §11.4). The quest is
`kind: faction`.

**Changing Studio: re-matriculation.** Once per season, at a glint cost and a reset of Studio reputation (spec §11.4),
at the Atelier registrar. The registrar is sympathetic: "People change their minds. It's the whole subject."

**Studio reputation** runs neutral → honoured → exalted (spec §11.4). Lore names: _Student_ (neutral), _Fellow_
(honoured), _Laureate_ (exalted). Rep comes from Studio dailies and weeklies, the Triptych, the Hanging, Spills closed
in Studio colours and Studio chains. Tiers unlock Studio vendor stock (recipes, cosmetics, a few aspects) and titles.

**The Laurel** (the spec's house cup). Every quest, event score, Spill closed and lawful war kill gives Studio points.
At season end the winning Studio's laurel is hung over the Atelier's great door for the next season, its members get
the season's laurel cosmetic and a small xp buff (spec §11.4). The Laurel is a wreath of real leaves; it is the only
thing in the Atelier nobody drew.

**Circles** (guilds) may declare a Studio (spec §11.3); then every member must be of that Studio. A Circle hangs its
emblem in the Gallery while it holds a territory.

---

## Cast

### The family at the centre

**Ysolde the Unfinished.** Antagonist for six terms, then the saga's tragedy, then an ally. A queen sketched in fast,
loving sanguine lines, beautifully drawn except for her hands, which are scribbles that cannot close. She cannot hold
a cup, a brush, a hand. She is grieving a world she destroyed herself and does not remember destroying. She sees Aldo
in every Wayfarer, because every Wayfarer is drawn on his pattern, and she has her Scrapers lift Wayfarers' outlines
to see whether he is underneath. She is never cruel for fun. She is a person who has held nothing for a hundred
winters.

- _"He never finished my hands. Do you know what it is to hold nothing for a hundred winters?"_
- _"Not him. Not him. Not him. How many of you did he make?"_
- (Term 8, when her hands are finished, she does not say anything. She picks up a stone.)

**Master Grisaille, the Hand.** Your teacher. Old, gruff, funny, frightened, and always busy with something that is
not drawing. He teaches linework by talking about it; he has not drawn a line in front of a student in living memory,
and nobody has noticed, because he is very good at talking. He loves his students and is ashamed of them, because
every one of them is a figure he drew on a grave. The true failure behind the saga is his: he would not finish his
daughter, and then he would not tell her the truth.

- _"A line is a promise. Don't make one you're not going to keep. Now, again, and this time look at the paper, not at
  me."_
- _"I am not a coward. I am a very careful man who has been careful for a long time."_
- (Term 7) _"I let her hate me. It was the only thing I ever finished for her."_

**Aldo.** The first Wayfarer, the boy who could walk off the edge of a drawing and make more of it. He wore the Boots of
the Long Road. He folded the corners. Never met until level 99, always present: you are drawn on his shape.

### Hearthmere and the Atelier

- **Pell**, keeper of the stash. Keeps every Wayfarer's things, and Grisaille's secret, and your page. Pell was the
  first figure drawn in the second draft, before Hearthmere, so that someone would be there to keep things. Dry,
  patient, kind; speaks in inventory. _"One page, unsigned, yours. Mind the corner, it's older than you are."_
- **Odette**, the alchemist, who teaches tonics. Secretly Erased: Ysolde's apothecary in the First Draft, the only
  First-Draft person the Hand redrew into the second, out of mercy, because she begged him to let her keep an eye on
  the girl. She remembers Ysolde as a child. Her fading is the clock of Terms 4 to 7.
- **Bram**, the warden, who runs the bounty board. Practical, cheerful, has never once been surprised. _"Blots in the
  orchard again. Take a bucket."_
- **Tamsin**, the smith. Re-inking, Inlays, salvage, repair. Talks to iron like it's a nervous horse. _"Plus seven.
  Plus seven's where it starts arguing back. It won't break, mind. It'll just sulk."_
- **Master Aubrey Gall** (Sepia). Stern, dutiful, kind underneath. Lost family to a Spill. _"I'm not against the dead.
  I'm for the living. Somebody has to be."_
- **Master Tobiah Plumb** (Graphite). Curious, absent-minded, delighted by everything, including things that are trying
  to kill him. _"Oh, look at that. Look at it. No, don't touch it."_
- **Master Ione Whiting** (Chalk). Bold, impatient, brilliant, the youngest master. _"You can spend your life fixing a
  bad drawing, or you can draw a good one. I know which I'd rather be remembered for."_
- **The class masters:** Master Oswin Hale (Wardens), Master Brannagh Coale (Emberwrights) and Master Tib Farrow
  (Striders). They run the class chapters.
- **Proctor Hask**, head of the proctors (the guards). Fair, humourless, red pencil behind one ear.
- **Clerk Mottram**, keeper of the Copy Room (jail). Has copied the Hand's lines for sixty years and noticed something
  odd about them that nobody believes (the Copy Room mystery).
- **The Registrar**, who keeps the Register (attendance) and re-matriculation. Never named. Smells of glue.

### Classmates

- **Linnet.** Your rival: brilliant, proud, lonely, the best student of her year and terrified of being ordinary.
  She is drawn over an Erased girl, **Isel**, and finds out in Term 4. She goes over to Ysolde in Term 6, on screen,
  for a reason you watched her find: she cannot bear to live on top of someone. She fights you at the Margin and is
  back at your side in the Gutter. She is the player's mirror: what you might do if you cared too much and too alone.
  _"I'm not running from you. I'm running from her. She's under every step I take."_
- **Isel.** The girl under Linnet. A First-Draft goose girl from Umberlea who laughs at everything, including being
  erased. _"Can I have a turn? Just a little one?"_
- **Dunstan.** A Warden student, big, cheerful, bad at linework, good at everything else. He holds a bridge in Term 6 so
  the younger students escape a Scraper Sweep, and he is scraped. The next day nobody remembers him except you and
  Odette. His bunk is blank; his name is gone from the Register. The _Empty Bunk_ chain is about keeping him.
- **Pip Marrow.** A Strider student, quick and nervous. The Scrapers lift his outline in Term 3, look underneath, say
  _"Not him,"_ and leave him with a grey patch on his shoulder that never quite colours back in. He becomes a trail
  guide and a recurring helper in Strider quests.

### The other side

- **Herald Corvin.** Ysolde's envoy, an Erased man who can still speak: half graphite, courteous to a fault, sad. He was
  the First Draft's court herald and still announces people when they enter a room, whether they want him to or not.
  He becomes your reluctant guide. _"I announce. I don't advise. But if I did advise, I would advise running."_
- **Mother Rasp**, captain of the Scrapers, the Term 6 boss. An Erased woman who gave up hoping to come back and decided
  nobody else should have what she lost. _"I wanted to come back too. Then I wanted nobody to have what I lost. That's
  the whole of it. Don't make it a story."_
- **The Scrapers.** Mother Rasp's band of Erased who gave up hope. While Ysolde sleeps (to Term 5) they lift outlines
  for her court; when she wakes they are her hunters. Long, thin, grey figures with flat hands like
  palette knives. They lift Wayfarers' outlines to see who is underneath. They are the open-world threat from Term 6.
- **Sir Brannoc of Brinewick.** A First-Draft Warden, drowned with his town, still guarding a door that is no longer
  there: Ysolde's. The Term 4 boss and the heart of the Warden thread.
- **The Lay Figure.** A jointed wooden artist's model the Hand drew to guard the Winter Studio. It takes the pose of
  whatever you fear. The Term 5 boss.
- **The Pumice.** The scraping stone that was never put down. No will of its own; a tool that kept working after its
  owner let go, worn over a hundred winters into the shape of the hand that held it last. The Term 8 capstone and raid
  boss.

### The next page

- **Proof.** A Cyborg: a figure from the next page, drawn by an engine that learned to draw from every drawing ever
  made. He arrives at level 99, finished, because he comes from after this story. Polite, exact, curious about
  everything he was never trained on (doubt, jokes, the smell of rain). He steps out of the Gutter at the end of Term 8
  carrying the **Fair Copy**: a finished version of this page. He is the setup for the Cyborg class, which is not
  creatable at launch (owner answer 1) and comes later as an end-game unlock.
- **The Tracers.** The Fair Copy's hands: colourless, perfect figures that trace a stretch of the world and leave it
  finished, every line final. In a finished field nothing grows, nothing respawns, nobody changes their mind. They are
  the Dog-Ears' threat.
- **The Fair Hand.** A perfect copy of Grisaille's hand, without the hesitation. The Master's Piece boss at 99.

---

## The plot, term by term

The story has **eight terms in four acts** to level 70, then Graduation, then the **Dog-Ears** to 99. Main quests give
about a third of a band's experience (the shared progression frame); training spots, bounties, dungeons and the grind
fill the rest, so the story never outruns the hero. Every term ends on a boss and a cliffhanger. Each act ends with a
change to the shared world.

| Act | Term | Name                  | Levels | Where                                         | Spec ch (§13.9) | Ends with                                        |
| --- | ---- | --------------------- | ------ | --------------------------------------------- | --------------- | ------------------------------------------------ |
| I   | 1    | First Term            | 1–5    | Hearthmere, the Atelier, the Commons          | 1               | The cellar Spill opens                           |
| I   | 2    | What the Inkbound Are | 5–10   | Hearthmere, the cellar Spill                  | 1               | The Mending (sorting); ring 1 opens              |
| II  | 3    | Field Term            | 10–17  | Larkmeadow, Petalwood                         | 2               | A road you never walked                          |
| II  | 4    | The Drowned Lesson    | 17–25  | Reedmarsh, Saltreach                          | 2               | Odette fading; PK at 20, market, sockets, ring 2 |
| III | 5    | The Winter Studio     | 25–35  | Deepfir, Hoarwood                             | 3               | The empty easel                                  |
| III | 6    | Overdrawn             | 35–45  | Amberwood, Cinderfell; the Atelier at Night   | 3               | Pell's drawer; ring 3 sides, +7, tier II         |
| IV  | 7    | The Margin            | 45–70  | Umberlea, Sanguine March, Bistrewood, Skyfell | 4               | "Aldo."; raids open                              |
| IV  | 8    | The Gutter            | 70     | The Gutter (capstone and raid)                | 5               | Proof and the Fair Copy; tier III                |
| —   | —    | Graduation            | 70     | Hearthmere, every country                     | 5               | Journeyman; the Dog-Ears open                    |
| —   | D1–4 | The Dog-Ears          | 70–99  | Strawmere, Roseheath, Capwood, Silverbirch    | 5               | The Master's Piece; Master; tier IV path         |

Between terms run the **class chapters** (after Terms 2, 4, 6 and 7, and the finale in the Dog-Ears) and the NPC
chains, which open as their term's flags are set.

### Act I: The New Page (levels 1–10, Hearthmere)

Peace only (below 20, spec §15.2). Act I is about wonder and belonging: a warm school, a gentle world and a door in a
field. The darkness arrives as a rumour, then as a voice in a cellar.

#### Term 1: First Term (1–5)

**Opening.** The screen is cream paper. A pencil line draws a figure on the cobbles of a plaza: your hero, as you made
them. The line ends. Colour washes in. A big man with a broom steps around you. "Another one," says Bram. "Mind the
wet bits." That is the tutorial's first line, and it teaches walking.

**Beats.**

1. **Wet Ink.** Walk, look, talk (the reference tutorial steps, spec §12.6). Bram sends you up the Atelier steps.
2. **The Swept Step.** Master Grisaille's first lesson is not in a classroom. He takes the new students to the Commons,
   to a doorway standing alone in a field, the grass growing through it, the step swept clean. "Somebody keeps that
   swept," he says. "Nobody in Hearthmere will admit to it. Your first lesson: notice things." The class's first skill
   is taught here, on a practice dummy that a student drew badly.
3. **Pell's Page.** Pell opens your stash for the first time (spec: account-wide, owner answer 3). Inside is something
   no hero put there: a pencil sketch of _you_, as you look now, dated a hundred winters ago. Under it, in a hand
   somebody has taken trouble to disguise: _"Wayfarer, the second. Do not let her see you."_ Pell: "Not mine. Not
   yours, either, I'd guess. Things turn up in the stash. It's a very old stash." Ten minutes in, the hook is set.
4. **First Lesson: Line.** Your class master teaches your discipline (Warden, Emberwright or Strider; each has its own
   short tutorial quest and voice).
5. **The Board.** Bram's bounty board (cull, gather): the first repeatable loop.
6. **A Rival.** Linnet watches you practise and offers a Critique (a duel; allowed below 20, spec §15.2). Win or lose,
   she says the same thing: "You hold your line like you're apologising for it." Then, quieter: "Did you get a page?
   In the stash?" She did too. She won't show you hers.
7. **The Stone in the Commons.** A standing stone shows its first Memory: a town on this very spot, drawn in warm red
   chalk. Odette, gathering herbs nearby, goes still. "That's Lowmere," she says, and then, "I mean, it looks like it
   could be called Lowmere. Doesn't it? Names." She won't say more.
8. **Lines in the Plaza.** Ghost-lines appear across Hearthmere's plaza overnight: grey grooves of a fountain that is
   not there, a well, a market cross. Students trace them. You find a groove shaped like a footprint, your size.
9. **The Cellar.** A noise under the Atelier. The cellars have flooded with ink. The first Spill on the page has
   opened in the Atelier itself. Something comes up the stairs: a blot, a slumped black shape with a mustard-yellow
   scar. It stops in front of you.

**Cliffhanger.** The Inkbound looks at you and says a name that is not yours. It is the name of the person you were
drawn over, seeded per player: "**Hesk?** Hesk, it's me. It's dark down here, Hesk." Then a proctor's ward line cuts
it in half and it settles into ink on the step.

#### Term 2: What the Inkbound Are (5–10)

The Atelier seals the cellar and pretends it is a plumbing problem. The students do not believe it.

**Beats.**

1. **Blots.** Blots in the Old Orchard and the Millrace. Bram: "Take a bucket." When a blot settles it leaves a scrap:
   a button, a ribbon, a word written in red chalk. Odette asks you to bring her the words. She arranges them on her
   counter, very carefully, in an order only she understands.
2. **The Herald.** A tall grey figure walks up the Hearthmere road under a white flag and announces himself: "Herald
   Corvin, of the Court of the Unfinished, to speak with the Atelier. I am harmless. I am very sorry about your
   cellar." Proctors want to cut him down. Grisaille says let him in. You escort him through the Commons (an escort
   quest), past blots that flinch from him.
3. **What Corvin Asked.** Corvin speaks to the masters behind a closed door. Through the keyhole: he asks for "the
   second." Grisaille's voice, very calm: "There are hundreds of them. You can't have any." On his way out Corvin
   stops by you. "She will not be looking for you," he says. "Please remember that later. It will matter to you that she was
   not looking for you."
4. **What the Inkbound Are.** Corvin, waiting at the edge of the Commons for an answer that does not come, tells you
   plainly: the Inkbound are not monsters. They are blots: what is left of First-Draft people, scraped and run
   together until they forget whose edges are whose. "Settling them is a kindness. Truly. Please do not feel bad. We
   would very much like to be settled."
5. **Heat Writing.** Odette's arranged words make a sentence only when warmed. A puzzle (any class can use a torch;
   Emberwrights read it faster): _"The Hand scraped us. The queen is waiting. The step is swept."_ The first wrong
   version of the truth, and the player believes it.
6. **Three Masters.** The Studio masters each ask you for one task, to see your hands. Gall: guard the cellar seal
   through a night (Defend). Plumb: trace the swept doorway onto vellum and bring it back (Discover and Interact).
   Whiting: wipe the ink stain from the plaza and draw a new bench there (Interact). Each comes with one of the
   sorting questions.
7. **Into the Cellar.** The seal fails. You go down with Linnet and Dunstan (a story instance, personal phase). The
   cellars of the Atelier go deeper than the Atelier: you walk down a First-Draft staircase into rooms drawn in red
   chalk. On a wall, in grey ghost-line, a mural of a girl with scribbled hands.
8. **The Heart of the Cellar** (Act I boss). A blot the size of a room, made of dozens of people. When it settles it
   says many names at once, and among them is your under-figure's name, and among them is a word nobody recognises:
   "Aldo."
9. **The Mending** (`kind: faction`, level 10). The three masters, the plaza, three torn ghost-lines. You mend one, and
   how you mend it chooses your Studio.

**Cliffhanger.** Corvin, leaving Hearthmere without his answer, stops by a Bristlehog in a pen and touches its
mustard-yellow scar. "Do you know what this is? Every beast has one. It's where the Pumice slipped. It nicked them,
underneath. It still hurts." He looks up at the Atelier windows. "Ask your master when he last drew a line."

**Act I world change.** The ghost-lines in Hearthmere's plaza become permanent and visible to everyone: a fountain that
is not there. Ring 1 opens. The first open-world Spills appear on the server, and the ink stain on the Atelier's front
step begins (it grows and shrinks with the server's open-Spill count, forever).

### Act II: Low Tide (levels 10–25, ring 1)

The world opens out. The Studios begin to compete. At 20, PK modes open, and the first territory is a tide-flat of
standing stones. The question changes from "what are the Inkbound?" to "who is she, and who was he?"

#### Term 3: Field Term (10–17)

Every first-year spends a term in the field, sketching the world and walking it bigger. Grisaille pairs you with
Linnet. Neither of you is pleased.

**Beats.**

1. **Field Term.** Grisaille's brief: "Bring back three things you've never seen. Not the same three as her." Your
   Field Term map is a quest item: a blank sheet that fills as you walk (the Long Walk starts here, spec §12.6).
2. **Fallowgate.** Larkmeadow's town, all kites and windmills. The people cannot go past the last inked line; you can,
   and the land sketches itself in under your feet. They watch you do it the way you would watch someone walk on
   water.
3. **The Lea's Stones.** Standing stones in a ring on the Lea. Their Memories show the First Draft's Larkmeadow: the same
   hills, different people, a queen's banner. A child in the Memory waves at you. Children in Memories should not be
   able to see you.
4. **Kitefield.** The first open Spill near a barrow. A co-op quest: close it with other Wayfarers or a party
   (optional, a solo path exists at lower reward).
5. **Petalwood.** A wood of pressed flowers, flat and bright, where two pages press together. Marrowby's people press
   flowers for luck. The Pressing has an order puzzle (press the flowers in the order the Memory shows).
6. **Linnet Freezes.** Grey figures in the Pressing: Mother Rasp's Scrapers, hunting for a sleeping queen's court, long and thin, with flat hands like palette knives. They
   have Pip Marrow pinned to a tree. You and Linnet fight; Linnet freezes; you hold them off alone until she moves.
7. **Not Him.** The Scrapers lift a corner of Pip's outline, like lifting a page. Underneath is a First-Draft man,
   bewildered, drawn in umber. The Scrapers look at him, say _"Not him,"_ and let the outline fall. They leave. Pip
   lives, with a grey patch on his shoulder that will never quite colour back in.
8. **Linnet's Thanks.** That night at the Marrowby inn, Linnet tells you she froze because she saw something under
   Pip and thought, for a second, it was her. "Don't tell anyone. I'm the best in our year. I'm not allowed to be
   frightened."
9. **The Flower Press** (term boss, Petalwood dungeon). Bindweed, a blot woven of a hundred pressed flowers and the
   people who pressed them. Its unique drop is a pressed rose that never browns.

**Cliffhanger.** Back at the Atelier, the Field Term maps are pinned up in Grisaille's classroom. On yours, beside the
roads you walked, someone has drawn a road you never walked: straight west from Hearthmere, across Saltreach, into the
sea, in old red chalk. Along it, in the disguised hand from your page: _"Aldo's road. Low tide only."_

#### Term 4: The Drowned Lesson (17–25)

The Studios' first field trial: reach the drowned First-Draft town that surfaces at the lowest tide, and bring back
what is written on its walls. House points ride on it, and the Studios want it badly.

**Beats.**

1. **The Field Trial.** Each Studio briefs its students differently: Sepia to record and seal, Graphite to copy
   everything, Chalk to get there first. (One quest with three Studio branches.)
2. **Sallow Ferry.** Reedmarsh: reed beds, eel weirs, a ferry town on stilts. The ferryman will not go west at low
   tide, "not since my gran's gran's day." The Withy Fens are the first territory, and at 20 your Studio's colours
   become a PK mode.
3. **Grandmother Blot.** Reedmarsh's world boss is introduced as a story fight: a vast, slow blot in the reeds that
   hums lullabies. (Then it becomes a scheduled world boss.)
4. **Ghost Roads.** You follow Aldo's road out across the Strand at low tide. Ghost-lines show a road under the water:
   footprints, a boy's, walking out to sea. It is only walkable in the low-tide window, and the tide comes in.
5. **Brinewick.** At the lowest tide the drowned town surfaces, dripping, drawn in red chalk gone pink with salt.
   Its walls tell the history in pictures: a queen with scribbled hands; a boy in long boots who walks off the edge of
   every picture; and, on the last wall, a great hand holding a stone, scraping. _"The Hand scraped us."_ The
   second-draft students read it as proof. Linnet reads it and goes very quiet.
6. **Linnet's Lines.** In a tide-pool, in the low light, you see ghost-lines under Linnet's outline: a girl in an umber
   apron, laughing. Linnet sees them too. Heat writing on her own arm says a name: **Isel**. Linnet asks you to keep it
   secret, again. This time she is not frightened. She is ashamed.
7. **The Tidestones.** Standing stones on the tide flats are the first war site: the Studios fight for them in the
   weekly Hanging (from level 20). Gall wants them sealed, Plumb wants them read, Whiting wants them broken up for the
   ink inside. You are sent to hold one for your Studio for one tide.
8. **Market and Smith.** Gullhaven opens a branch of the Exhibition; Tamsin teaches Re-inking and Inlays (spec ch2
   unlocks: crafting, sockets, market).
9. **Sir Brannoc** (Act II boss). Under Brinewick, in the drowned keep, a First-Draft Warden in barnacled armour
   guards a door that is no longer there. He does not want to fight. He has to. He asks, dying, if the queen is safe.
   You do not know what to tell him. (Warden players get a different last line; see class threads.)

**Cliffhanger.** You come home to Hearthmere and Odette is sitting on her shop step with her hands in her lap. Her
outline is fading at the edges, like a drawing left in the sun. "I'm Erased," she says. "I was Ysolde's apothecary. I
was there. Somebody drew me back so I could keep an eye on her. Somebody kind." She will not say who. "It's the
Spills. Every Spill that stays open pulls a little of me down. Close them, would you? I'd like to see how this ends."

**Act II world change.** Odette's outline becomes a **server clock**: her fading tracks the number of open Spills on the
server, so everyone shares one loss that closing Spills holds off. Spills now open in every ring. Ring 2 opens.
Re-inking, Inlays and the Exhibition open; PK modes are live from 20.

### Act III: Overdrawn (levels 25–45, ring 2)

The Studio war starts in earnest. Ysolde wakes. The First Draft comes back over the land, and the Studios split on what
to do about it. This act is where the saga stops being a mystery and becomes a moral problem.

#### Term 5: The Winter Studio (25–35)

**Beats.**

1. **Odette's Recipe.** To slow Odette's fading she needs a fixative: the spray that holds a drawing to its paper.
   Its ingredients grow only in the deep snow of Deepfir. (This is the lore of the ward scroll, the item that stops a
   Re-ink from slipping back: it is called **Fixative**.) The Odette chain starts.
2. **Snow Is Paper Too.** In Deepfir, fresh snow rubs out footprints, and the Long Walk fades fast. Hob's Halt hires
   Wayfarers to keep the road inked. You learn that some roads here never fade: perfect lines, unhesitating, not
   walked by any Wayfarer. A master hand drew them.
3. **The Hush.** An old fir wood with no birdsong. Something follows you, posing like a statue whenever you look back.
4. **Coldframe.** Glasshouses full of the Hand's early studies, still growing: a hundred attempts at a pair of hands,
   in red chalk, each one wrong.
5. **Rimeholt and the Rooting.** Hoarwood, frost-white, all Bristlehog wallows. The Old Hog, Hoarwood's world boss, is
   met here.
6. **Linnet Goes Ahead.** Linnet has not slept since Brinewick. She leaves a note ("Gone to find out. Don't follow.
   You'll follow. Bring a coat.") and heads for the studio alone. You follow.
7. **The Winter Studio** (story dungeon, then a repeatable party dungeon). Deep in the snow: a studio with a cold
   stove, a chair with nobody in it, unsent letters on the mantel ("Y. — Today I tried the left hand again. — G."), and
   on the easel, Ysolde, asleep, beautifully drawn except for her hands. The brush on the ledge is still wet. Linnet is
   standing in front of the easel, crying, and does not know why.
8. **The Lay Figure** (term boss). The wooden model the Hand drew to guard her. It takes your pose, then Linnet's, then
   the pose of whatever you fear most (it uses the player's under-figure name in one taunt).

**Cliffhanger.** You turn back from the broken Lay Figure, and the easel is empty. The brush is gone. Bare footprints
lead out into the snow, and each one is a little more finished than the last. Linnet: "I think we woke her. I think we
woke her by being here." Corvin, from the doorway, very softly: "Yes. You look like him. All of you look like him."

#### Term 6: Overdrawn (35–45)

Ysolde, awake and holding the wet brush in hands that cannot hold it, begins to draw the First Draft back over the
land, one country at a time, starting in the south. Some new lines at the edge of the world are no longer Wayfarers'.
Some are hers.

**Beats.**

1. **Overdraw.** Tollbridge, Amberwood's town, wakes up drawn twice: its living people in pencil and, over them, the
   First-Draft people who lived there before, in sanguine, coming back. They are not monsters. They are confused
   families who want their houses back.
2. **Two Keys.** A First-Draft family and a living family claim one house. You decide, and your Studio's creed is one
   of the answers: Sepia (the living keep it; the returned are housed at the Studio's cost), Graphite (both share it;
   the house is drawn with two doors), Chalk (wipe the house and draw a bigger one, which costs you materials). The
   choice changes only that house and its people's lines, never the world: everyone's Tollbridge is the same town.
3. **Scraper Sweeps.** The Scrapers, Ysolde's now that she is awake, come out of hiding and hunt Wayfarers across the
   open world (a world event from this term on).
4. **The Studio Split** (one chain per Studio). Sepia holds the Cinder Wall against the overdraw. Graphite sends you to
   parley with Corvin under a white flag in the Amber. Chalk asks you to help wipe the Overdraw zone clean, sanguine
   and pencil both, and start again, and shows you exactly what that costs: the people in it.
5. **Kilnside.** Cinderfell is ash country, the country of the old fires: kilns built in the First Draft that never went
   out. Emberwrights hear them hum.
6. **Dunstan.** A Scraper Sweep hits a party of first-years on the Ashfall road. Dunstan holds the bridge so they get
   across. You arrive as the Scrapers lift his outline, look underneath, say _"Not him,"_ and this time do not let it
   fall: they scrape. Dunstan is gone. When you log in next, his bunk in the Warden dormitory is blank paper. His name
   is not in the Register. Nobody remembers him. Except you, and Odette, who takes your hand and says, "I know. Write
   it down. Write everything down." (The _Empty Bunk_ chain starts.)
7. **The Atelier at Night** (phased story dungeon). At night, in your phase, the Atelier becomes Ysolde's palace: the
   corridors drawn over in sanguine, the classrooms turned into a court. Its walls are hung with sketches of hundreds of
   Wayfarers, every one with the same note in Ysolde's scrawled hand: _"Not him."_ Yours is there. So is Dunstan's.
8. **Linnet's Choice.** In the throne room Linnet faces Ysolde, and Isel's ghost-lines rise out of her and stand beside
   her. Isel: "Can I have a turn? Just a little one?" Ysolde offers to lift Linnet off, gently, and let Isel back.
   Linnet looks at you, and chooses the girl. She does not let herself be scraped; she goes with Ysolde, so that Isel
   can walk with her. "I'm not leaving you," she says. "I'm leaving her underneath. I can't anymore."
9. **Mother Rasp** (Act III boss). The Scraper captain holds the Gallery of Not Him. When she falls she tells you her
   whole story in four sentences and asks you not to make it a story.

**Cliffhanger.** In your phase, in the morning, Pell is gone. The stash still works (a note on the counter: _"Back soon.
Take what's yours."_). But its oldest drawer, the one nobody has ever seen open, is open. Inside are a hundred winters
of notes on every Wayfarer who ever lived, yours and Dunstan's among them, in Pell's careful clerk's hand, each with a copy of
that Wayfarer's page in the disguised hand. And in the margins, correcting the notes, small, impatient and unmistakable: Grisaille's ordinary handwriting.

**Act III world change.** The overdrawn country on the server is shown as sanguine creep on the shared map (server
state, set by the season, not by any player). Scraper Sweeps run as world events. Ring 3's sides open; Re-inking to +7
and world tier II open (spec ch3).

### Act IV: The Gutter (levels 45–70, ring 3 sides)

Grisaille is gone from the Atelier; his classroom is locked and his chair is warm. Ysolde has drawn three whole
First-Draft countries back at the rim, in old brown and red media, and they are alive. The act is a chase to the edge
of the page, through a world that used to exist.

#### Term 7: The Margin (45–70)

The longest term: four countries, in four parts. Its main chain is a third of the band's experience; the rest of 45 to
70 is the grind, the dungeons and the Hanging.

**7a. Umberlea: The Queen's Country (45–52).** A First-Draft country, warm and alive, drawn in umber. Its people are
not confused here: they are home. You are the stranger, and the second-draft people are the ghosts to them. Corvin
guides you, for once off duty. You learn the First Draft from the people who lived it: Ysolde as a child, Aldo as a boy
who walked off every map, the Hand who drew all day and never finished his girl. Umber Cross's people love their queen
and are afraid of her. Isel's home is here; Linnet is not. An orchard of Isel's family's trees.

**7b. Sanguine March: The Muster (51–58).** Ysolde's knights wake in red chalk: First-Draft Wardens, sworn to her. The
Studios fight each other over the March (it is the most contested ground in the game, two territories). Linnet appears
as Ysolde's champion, leading knights, and spares you once. In Sanguine Keep you find the origin of the Scrapers: Erased
who knelt to Ysolde and asked to be made useful. She made them hands that can lift, because hers cannot.

**7c. Bistrewood: The Studies (57–64).** A wood of the Hand's early studies, drawn in bistre and washed thin, walking
about. Grisaille's trail. At Quillon you find Pell, with a bag, looking for him too. Pell tells you what he is: the
first figure drawn in the second draft, before Hearthmere, so that somebody would be there to keep things. "He drew me
first so he'd have someone to tell. Then he didn't tell me either. I worked it out. You do, keeping a stash." Pell joins
you.

**7d. Skyfell: The Hand's Stair (63–70).** The climb to the Margin, the edge of the page, up a staircase that exists in
both drafts. At the top, where the paper ends in white, Grisaille sits on the edge with his feet over nothing.

**The Margin reveal.** Grisaille tells you, and the player is meant to believe for a few lines that he is confessing to
the scraping. He is not. He is the Hand: he drew both drafts, he drew you, on Aldo's pattern, on a stranger's grave, and
he has not drawn a line in a hundred winters because he is afraid of what his hand does. And then the turn: he did not
scrape the First Draft. Ysolde did, in a rage, because he would not finish her, and the Pumice took the memory from her
as it took the lines from the page. He let her believe it was him. "I let her hate me. It was the only thing I ever
finished for her." His last note, which he gives you, is the original of your page: _"Wayfarer, the second. Do not let
her see you."_ He wrote it on every Wayfarer's page. He was not warning you about her. He was warning her about you:
about what she would see.

**Linnet** (Act IV first boss, a duel). Linnet comes up the stair at the head of Ysolde's knights to stop you reaching
him. The duel can be won but not ended: at the last hit, Isel steps out between you, laughing, and catches Linnet's
falling line, and Linnet stops. "I don't know whose side I'm on," she says. "I know whose side she's on." She means
Isel. Isel means you.

**Cliffhanger.** Ysolde comes to the Margin. She sees you, finally, the Aldo-shaped Wayfarer standing next to the Hand,
and she says _"Aldo,"_ with a hundred winters in it, and her Scrapers close in to lift him out of you. Then she sees
Grisaille, and the Pumice's theft cannot hold against the sight of him, and she remembers. All of it. The scraping,
Aldo first. She makes a sound that is not a word. And behind her, out of the fold at the edge of the page, the Pumice
comes grinding, the size of a hill, shaped like a raging hand.

**Act IV world change.** Raids open (spec ch4). The Margin's door to the Gutter appears on the shared map for everyone
at Term 7's end.

#### Term 8: The Gutter (70, the capstone)

The Gutter is the fold between this page and the next, where the Pumice has been grinding for a hundred winters. It
has been feeding on every erasure since the first, and on every Studio war since: every unjust kill in the open world
is a little scraping, and the Pumice has eaten them all. All three Studios, Ysolde, Linnet, Isel, Pell and Grisaille go
down into it together.

**The two versions** (spec ch5 capstone):

- **The Gutter (story)**, party 1–5. The campaign's capstone: clearing it sets the campaign-done flag that opens
  world tier III (spec §14.1). Allied NPCs fill a short party. Tuned so a solo player with the NPCs can finish it at
  level 70 in decent gear.
- **The Gutter (raid)**, raid 6–20. The same fight with all its phases, role checks and raid-only uniques (spec
  §14.4). Weekly lockout on loot. Not needed for the story.

**The fight.** Phase one: the Gutter's lower fold, where everything ever erased has silted up: the party fights through
blots of people from both drafts. Phase two: the Pumice itself, a hand of grey stone, scraping the arena from the edges
in (the arena shrinks). Phase three: it turns its scrape on Ysolde, and Grisaille holds his old hand out to finish
her, and cannot: his hand shakes, and the line won't come, as it hasn't for a hundred winters. "I can't. I never
could." He gives the last of his ink to you instead: you were drawn with it, so you can hold it. The raid holds the
Pumice while one player per party draws Ysolde's hands (a short drawing minigame along her ghost-lines, scored but
never failed: the worst drawing is still hands).

**The finish.** Ysolde closes her new hands for the first time. She does not say anything. She picks up the Pumice,
which is the size of a stone again, and breaks it on her knee. (Each player sees their own hero draw the hands; the
raid is a personal-phase story with a shared fight.)

**Cliffhanger.** As the Gutter closes, something steps out of the other side of the fold, from the next page: a tall,
exact figure with a seam down the middle of his face, carrying a rolled sheet under one arm. "Good evening. I am Proof.
I come from the next page. There, this world is already finished: every road ends, every figure is final, nobody walks
off the edge of anything. I was asked to bring you the copy." He unrolls it. It is this world, finished, perfect, and
still. "So you can stop." _Who asked for it?_

---

## Graduation, the Dog-Ears and the Master's Piece

### Graduation (70)

Both drafts share the page. The ghost-towns become living quarters; Brinewick is a town at high tide and low; the
Erased townsfolk come home and the overdrawn countries settle into two-coloured places where pencil and sanguine live
on the same street. Odette's outline holds. Grisaille is spent: he gave his ink away, and his outline is grey and thin.
At the ceremony, Ysolde, with her new hands, draws his outline firm again: the daughter finishing the father. Nobody
says anything clever.

Three personal choices close the first saga (each is a flag; none changes the shared world):

1. **The one under you.** Your under-figure, whose life you have been learning in pieces since level 1, can **share your
   outline** (a faint second line follows yours forever; title _the Twice-Drawn_; they comment now and then in your
   journal) or **rest** (their name is cut into the Long Wall in Hearthmere's plaza, where anyone can read it; title
   _the Rememberer_). Neither is the good ending.
2. **Dunstan.** If you kept the _Empty Bunk_ chain going, you can draw him back. He comes back changed: he remembers
   nothing of the Atelier, and you have to introduce yourself. He is cheerful about it. ("Sorry. Were we close? You look
   like we were close.") Or you can let the bunk stay empty and keep his page.
3. **Linnet and Isel.** Linnet can come back to her Studio with Isel walking beside her as a second line, or leave the
   Atelier to live in Umberlea with Isel's family. You help her choose; she decides.

Wayfarers who graduate become **Journeymen** of the Atelier: the title, a Studio robe cosmetic and world tier III.

### The Dog-Ears (70–99)

The four corners of the page open at Graduation. They are the first countries Ysolde was ever given, folded over by
Aldo a hundred winters ago to keep them from the Pumice; they have been asleep in the fold since. Ysolde did not know
they were there. She had forgotten Aldo did it, along with everything else. The Dog-Ears are a four-part arc, each
about seven to nine levels, and the setting for the endgame's heaviest grind.

The threat is the **Fair Copy**: the engine on the next page has started tracing this page into a finished copy, and
its **Tracers** are tracing in from the corners, the one place the paper is loose. Wherever a Tracer finishes a stretch
of the world, it becomes perfect and still: nothing grows, no beast respawns, nobody changes their mind. Proof came to
offer it; Proof is not sure anymore that it should be accepted. He travels with you, asking questions he was not trained
for.

- **D1 Strawmere (70–78): the Rick.** Straw country, ricks and stubble, all gold. The Tracers arrive as a harvest that
  does not stop. Haywick's people think the finished fields are a blessing: no more bad years. You show them what a
  finished field does to a child who wants to grow up.
- **D2 Roseheath (77–85): Stillgarden.** The Tracers have finished a whole town. Its people are happy, perfectly and
  forever, and cannot do anything else. Ysolde, who knows what it is to be stuck, holds the gate of Stillgarden open
  with her new hands while you go in. Some of the people choose to stay finished. The game lets them.
- **D3 Capwood (84–92): the footprints.** A forest of caps and gills, all Puffcap spore and Ring Hollow mushrooms. The
  fold here is creased deepest. In it, footprints: a boy's, in long boots, a hundred winters old, walking in circles,
  as if someone were pacing to keep warm. The Strider thread ends here with the **Boots of the Long Road**.
- **D4 Silverbirch (91–99): the Last Fold.** Paperbark and white birch. Under the last folded corner, holding it down
  so it will not unfold and let the Fair Copy in, sits **Aldo**: not erased; he folded himself into the corner when the
  Pumice came, and he has held it for a hundred winters. He is still a boy. He walked his first winter in circles in
  Capwood's fold to keep warm, then came north and has sat still ever since, saying his name to stay awake. He knows you are not him. He is very glad to see you anyway.

### The Master's Piece (99)

The Fair Hand, a perfect copy of Grisaille's hand without any of his hesitation, comes to the last fold to trace it
shut (the Dog-Ears finale; a dungeon at 99 with a raid version as a lair). It is the most dangerous thing in the game
because it never doubts. You hold the corner. Ysolde comes, and sees Aldo, and Aldo sees her, and nobody makes a speech.
Aldo cannot let go of the corner without someone else holding it. Ysolde takes it. "I held nothing for a hundred
winters," she says. "Let me hold this." Aldo steps out into the light for the first time in a hundred winters, takes
off his boots and puts his feet in the grass.

Grisaille names you a **Master** of the Atelier. Your master's piece hangs in the Gallery (a player-made cosmetic: your
hero's portrait, framed in your Studio's colours). World tier IV opens to those who have also finished the Gutter on
tier III (spec §14.1).

**The last image of the first saga.** You turn the page over. The back of this world is blank paper, and on it, in a
hand with no hesitation in it at all, one word: _"Approved."_ Somebody, somewhere, is still waiting for the Fair Copy.

---

## Class threads

Each class has a personal thread in five class chapters: after Terms 2, 4, 6 and 7, and a finale in the Dog-Ears.
They pay off in the finale and give the class's story unique.

### Warden: the hearth's shield (Resolve)

Ysolde's First-Draft knights were Wardens too; the order's oath is older than Hearthmere. Master Oswin Hale teaches it
as tradition. It is a promise to a particular person.

1. **The Oath (10).** Hale teaches the oath: _"I keep the door."_ Which door? "Whichever one you're standing in front of."
2. **Sir Brannoc (25).** At Sir Brannoc's death a Warden hears his oath in full: _"I keep the door. Hers."_ He gives you
   his rusted door-ward.
3. **The Bridge (45).** After Dunstan, the thread is about him: a Warden student who kept a door nobody asked him to.
   Hale does not remember him. You make Hale read your notes. He weeps without knowing why.
4. **Hearthkeeper's Ward (70).** The unique "hung over a door in Hearthmere for a hundred winters" was hung over _her_
   door first: Ysolde's, in the First Draft. Grisaille hung it over Hearthmere's when he drew the town, because it was
   the only First-Draft thing he kept. A Warden takes it down and carries it into the Gutter.
5. **The Last Door (D4).** A Warden is the one who stands at the last fold's door while Ysolde takes the corner, and the
   oath gets its last line: _"I keep the door. Hers. Until she can keep it herself."_

### Emberwright: keeper of the old fires (Focus)

Emberwrights keep the last fires of the First Draft, and heat brings out ghost-lines the way heat brings out hidden
ink. They read the buried world best (any class can use a torch, more slowly).

1. **Hidden Ink (10).** Master Brannagh Coale teaches heat-reading on a lemon-juice letter. It's a recipe for scones.
2. **The Cold Stove (35).** The Winter Studio's stove is cold. An Emberwright can relight it, and its warmth makes the
   unsent letters on the mantel readable: a hundred winters of a father failing to finish his daughter's left hand.
   (The only chapter 2 that waits past 25: it needs the Winter Studio, `m5.10`.)
3. **The Kilns (45).** Cinderfell's kilns have been burning since the First Draft. An Emberwright can hear which ones
   are lit from the First Draft and which from the second; the old ones are dying.
4. **The Ashen Staff (70).** The unique, "warm to hold, even in the snow", is the Winter Studio's poker, the one the Hand
   used to stir the stove while he worked up the nerve to draw. An Emberwright takes it into the Gutter, and in phase
   three it lights the line Grisaille cannot draw.
5. **The Old Fires (D4).** In Silverbirch the Emberwright finds the fire Aldo kept in the fold for a hundred winters:
   a stub of a candle he drew himself. They relight Hearthmere's hearth with it.

### Strider: who keeps the roads (Breath)

The roads are the Hand's lines, and Striders walk them first. The Strider thread follows Aldo's road.

1. **The Long Walk (10).** Master Tib Farrow: "Walk till you're bored. Then walk a bit more. That's the job."
2. **Aldo's Road (25).** The Strider who walks Aldo's road at low tide sees one more set of footprints than anyone else:
   Aldo's, and beside them, smaller, a girl's, with scribbled hands held out to the side for balance.
3. **Pip (45).** Pip Marrow, grey-shouldered, becomes a trail guide and teaches the Strider the routes Scrapers do not
   use. He asks the Strider to walk him to the Margin one day, so he can say he saw the edge.
4. **The Margin (70).** The Strider goes past the Margin first, a few steps onto bare white, and comes back with their
   boots grey with the dust of nothing.
5. **Boots of the Long Road (D3).** In Capwood's fold the Strider finds Aldo's circling footprints and, at their centre,
   his spare pair of boots, "resoled more times than anyone can count". In Silverbirch the Strider gives Aldo back the
   road: they walk out together, first, onto the new page's edge.

### Cyborg: who was trained on everything (Compute), later

Not creatable at launch (owner answer 1). The story sets the class up through Proof. When the class is unlocked later
as an end-game unlock, a Cyborg arrives "from somewhere past the edge of the map at level 99" (the reference text) and
plays **Marginalia**: the saga again, from the side of someone who already knows how it ends, adding notes to a
finished design (his progression is sideways: new, imperfect skills instead of levels). His thread answers the
Dog-Ears' question from the next page's side. This file does not fix the unlock rule; the spec does when the class is
designed.

---

## Personal threads

### Who Were You Drawn Over?

Each player is drawn over a different First-Draft person, picked from a per-player seed (spec: puzzles and some clues
draw from a per-player seed, so a guide can say _how_, not _what_). The seed picks from content tables:

| Field          | Pool (examples)                                                                     |
| -------------- | ----------------------------------------------------------------------------------- |
| Name           | 200 First-Draft names: Hesk, Maudry, Tobe, Ansel, Quenna, Rook, Edda, Wim, Saffy …  |
| Trade          | 24: goose-keeper, rope-walker, lamp-trimmer, bell-founder, miller, court scribe …   |
| Country        | Umberlea, Sanguine March, Bistrewood, or one of the four Dog-Ears                   |
| Manner         | 12 speech patterns for their journal comments (laughs at bad news; counts things …) |
| Three Memories | from 60 small scenes (a wedding, a lost dog, a flood, a first kite …)               |

The chain runs from level 1 to 70 in eight steps, one per term, each found where the story already takes you: the name
(Term 1, the cellar Inkbound), the trade (Term 2, a scrap from a blot), the country (Term 3, a standing stone), their
first Memory (Term 4, Brinewick's walls), the second (Term 5, Coldframe), their face (Term 6, the Atelier at Night,
behind your own sketch), the third Memory and their home (Term 7, in their country, where somebody still remembers
them), and the choice (Graduation). A Scraper defeat or a death in a Spill scrapes a little of your outline (a cosmetic
that fades in an hour) and shows you one more line of their journal.

### The Empty Bunk

From Term 6 to Graduation. Dunstan is forgotten by everyone but Wayfarers and Odette. The chain is about keeping a
person alive in a world that has forgotten him: you collect what is left of him (a dented shield in the Ashfall, his
handwriting on a library card, a song the younger students half remember), you make the Register's clerk write his
name back in by hand, you make Hale read your notes. Its end is the Graduation choice.

### Odette Fading

From Term 4 to Graduation. Fixative from Deepfir, a recipe from the First Draft, a confession. Odette knows who
redrew her (Grisaille) and has kept it for a hundred winters because he asked. Her outline is the server's open-Spill
clock; her chain's steps are personal, but the fading everyone sees is shared.

### The Copy Room

Clerk Mottram has copied the Hand's lines for sixty years. The lines red-named players trace in jail are copies of the
Hand's own practice sheets, and over a season of jail-time Mottram has pieced together that the hand on the oldest
sheets shakes in exactly the way Grisaille's does when he holds his tea. It is a slow, optional mystery for players who
spend time in the Copy Room (and for the curious, a penance-free variant at the Copy Room's public desk).

---

## Seasons: every season is a new page

A season lasts about three months (owner answer 10, spec §14.5) and opens a new realm with seasonal characters. In the
story, **each season is a page**: the engine on the next page turns a page and something new comes through the Gutter.
Seasonal characters replay the saga from level 1 (the personal phase makes it fresh); eternal characters keep the
world they made.

Each season has one theme (spec §14.5: one seasonal mechanic) and a **season journey** with cosmetic rewards. The
first four pages are sketched:

| Season | Page           | Theme (the one seasonal mechanic)                                                                | Story hook                                                            |
| ------ | -------------- | ------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------- |
| 1      | The First Page | **Ghost-line affixes**: elites carry First-Draft affixes that can be read for bonus loot         | The launch saga as written here.                                      |
| 2      | Tracing Paper  | **Tracer Spills**: Spills that finish the cells around them; close them before the field freezes | Who asked for the Fair Copy? Proof looks for the engine's commission. |
| 3      | The Overleaf   | **Mirror countries**: the back of the page, drawn in reverse; zones flip at night                | What is on the back of this world, and who wrote "Approved"?          |
| 4      | The Index      | **Named figures**: every player's under-figure becomes a summonable ally for a season            | Every figure ever drawn is listed somewhere. Who keeps the list?      |

New Spills each season, new corruption depth tiers, a new world boss on the next page, and the Laurel and ladders
reset (spec §14.5–14.6). The Cyborg class is the natural content of a later season once it is designed.

---

## PK and war in the story

The PK rules are spec §15 with the owner's answers; the story gives each one a reason and a name. Nothing here changes
a number.

| Spec rule                                                                                   | Lore name                                            | Why, in the story                                                                              |
| ------------------------------------------------------------------------------------------- | ---------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| Peace mode (default; below 20 forced, §15.2; untouchable outside war zones, owner answer 4) | **Training**                                         | You are still a student; the Atelier's rules hold you, and the world agrees not to hurt you.   |
| Party mode                                                                                  | **Free study**                                       | Bands of students with no larger loyalty.                                                      |
| Guild mode                                                                                  | **Circle colours**                                   | Your Circle against the rest.                                                                  |
| Faction mode                                                                                | **Studio colours**                                   | The question of the First Draft, fought in the field.                                          |
| Free-kill mode                                                                              | **Uncapped ink**                                     | The ink in you, uncapped: your outline darkens while it is on (a cosmetic only).               |
| Vendetta (30 min, 3 per day, level 30+, costs glint)                                        | **A Challenge**                                      | A formal grievance filed at the Critique Hall's desk. The target is told, in writing, in red.  |
| Aggressor flag (60 s)                                                                       | **Smudged**                                          | You've put your hand in someone's work; it shows on you for a minute.                          |
| Unlawful kill (+1 point)                                                                    | **A correction**                                     | A teacher's red pencil on your outline.                                                        |
| Red name 1–4                                                                                | **Corrected**                                        | Red outline.                                                                                   |
| Dark red ≥ 5                                                                                | **Struck through**                                   | A red line through your name.                                                                  |
| Decay (−1 per 2 h online)                                                                   | **Fading the red**                                   | Red pencil fades with honest work.                                                             |
| Guards attack ≥ 3                                                                           | **Proctors**                                         | Proctor Hask's people, red pencil behind the ear.                                              |
| Refused by waystones, vendors and market at ≥ 3                                             | **Not on the register**                              | The Atelier's services are for students in good standing.                                      |
| Jail (≥ 5, 10 min × points)                                                                 | **The Copy Room**                                    | Copy the Hand's lines until the red fades (a tracing minigame; the Copy Room mystery).         |
| Penance shrines (−1 per daily)                                                              | **The Wash**                                         | A basin by the roadside where red pencil washes out with water carried from somewhere awkward. |
| Red names drop items publicly (owner answer 5)                                              | **Confiscation**                                     | A struck-through name's things are not theirs anymore; anyone may pick them up.                |
| Weekly territory war (§15.7)                                                                | **The Hanging**                                      | The winning Studio's work hangs in the Gallery for the week.                                   |
| House cup (§11.4)                                                                           | **The Laurel**                                       | See [the Studios](#the-studios-the-houses).                                                    |
| Duel (§15.8)                                                                                | **A Critique**                                       | A formal linework duel; nobody dies; to 1 hp.                                                  |
| Arena 1v1, 2v2, 3v3                                                                         | **The Critique Hall**: Solo, Pair and Trio Critiques | The Atelier's ranked bouts.                                                                    |

**Why the Studios fight**, in one sentence each: Sepia fights so the overdrawn countries do not swallow the living;
Graphite fights to keep the ghost-towns open long enough to learn from them; Chalk fights to be allowed to wipe what
cannot be saved. Holding a territory changes how it plays ([the Studios](#the-studios-the-houses)), so farmers,
explorers and the careful really do want different Studios to win.

**The Pumice eats wars.** The story ties PK to the corruption without changing a rule: the Gutter's lore says every
unlawful kill is a little scraping the Pumice feeds on. The game shows it: the server's count of unlawful kills in the
last day nudges the open-Spill rate a little (a content knob in the Spill spawner, not a PK rule). Lawful war kills
do not count: war is a disagreement; murder is erasing.

**Smudge Camps** (outlaw camps). The spec refuses red names at waystones, town vendors and the market clerk (§15.4).
To keep a red name playable without a death spiral, each ring has one **Smudge Camp**: a normal-policy area with a
fence, a repairer at double price and a penance shrine, and no stash or market. It is content (NPCs in a normal area),
not a new rule. They are dangerous places: anyone in a combat mode may be there.

The full PK and war content (the Triptych, the Hanging, Rub-Out, Challenges, cargo, penance) is in
[quests/pk-and-war.md](quests/pk-and-war.md).

---

## Economy, items and the grind in the story

The economy is spec §13 with these names. Every material is something a draughtsman would know.

| Spec                         | Lore name                                                                                                                                | Notes                                                                                                                |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| Gold                         | **Glint**                                                                                                                                | The reference's coin.                                                                                                |
| Salvage materials            | **Rag** (common), **Fibre** (magic), **Vellum** (rare), **Gold Leaf** (legendary)                                                        | Paper is made from rag; the best is vellum; gold leaf is for illumination.                                           |
| Upgrade (+0 → +10)           | **Re-inking**                                                                                                                            | Going over a line a second time. Materials: **Soot** (+1 to +4), **Oak Gall** (+5 to +7), **Lampblack** (+8 to +10). |
| Upgrade failure at +7 and up | **The line slips**                                                                                                                       | Drops one level, never destroys (owner answer 9). Tamsin: "It'll sulk."                                              |
| Ward scroll                  | **Fixative**                                                                                                                             | Sprayed on before the Re-ink; holds the line if it slips.                                                            |
| Gems (5 kinds × 5 grades)    | **Inlays** of pigment: **Vermilion**, **Ultramarine**, **Viridian**, **Ochre**, **Bone-white**; grades **Grain, Chip, Flake, Cake, Pan** | Three of a grade make one of the next (spec §13.6).                                                                  |
| Add-a-socket material        | **Burin Point**                                                                                                                          | The engraver's tool; cuts a new socket.                                                                              |
| Aspect codex                 | **The Commonplace Book**                                                                                                                 | Where a Wayfarer copies a legendary's trick after salvaging it.                                                      |
| Imprint                      | **Tipping in**                                                                                                                           | Pasting a page into a book.                                                                                          |
| Reroll (enchant)             | **Erasing a stroke**                                                                                                                     |                                                                                                                      |
| Marketplace                  | **The Exhibition**                                                                                                                       | 8 % tax and 2 % listing fee (owner answer 11): "the hanging fee" and "the Gallery's cut".                            |
| Mail                         | **The Ink Post**                                                                                                                         |                                                                                                                      |
| Rift / rift key / keystone   | **Spill** / **Stopper** / **Depth Stopper** (Spill depth 1–150)                                                                          | A Stopper plugs a Spill's mouth so a party can go down and close it from inside.                                     |
| Dungeon keys and key affixes | **Folio Keys** with 1–3 **Stains**                                                                                                       | A torn folio leads to a sealed dungeon; stains make it worse and richer.                                             |
| Boss lair materials          | **Studies**                                                                                                                              | The Hand's sealed studies of the worst things he drew; summoned at the Easels.                                       |
| Mastery board (after 99)     | **The Sketchbook**: four boards, **Line**, **Tone**, **Colour**, **Composition**                                                         |                                                                                                                      |
| Rested xp                    | **A good night's sleep**                                                                                                                 |                                                                                                                      |
| Durability and repair        | **Wear** and **mending**                                                                                                                 | The main glint sink.                                                                                                 |
| Respec                       | **Starting over at the sage**                                                                                                            |                                                                                                                      |
| Item tiers                   | Rough, Fine, Masterwork, Starforged, **Inkbound**                                                                                        | The reference's tiers; Inkbound gear drops from depth bosses.                                                        |
| World tiers                  | I _Sketch_, II _Study_, III _Nightmare_ ("the ink runs deep"), IV _Torment_                                                              | Spec names are the UI; the lore names are flavour.                                                                   |

**Why the grind exists, in the story.** The Atelier teaches that a line is only real if you go over it, so the world
asks Wayfarers to go over things: the Long Walk fades unless re-inked, Spills reopen, blots come back, the errands of the
Erased are never all done. The repeatable content is named and placed so it always has a story reason, and it is
listed with level ranges, entry rules and rewards in [quests/grind.md](quests/grind.md) and
[quests/events.md](quests/events.md).

---

## Game name

"Brushwild" is the reference's name and cannot be ours. "Pentimento", the premise's working title, is too close to
Obsidian's _Pentiment_ (2022), and a small itch.io game is already called _Pentimento_; "Ghostline" and "Overdrawn"
are also taken by small games. A light web search found nothing for the three below; a trademark search is still
needed before any is used.

1. **Second Draft** (recommended; _Second Draft Online_ where a longer name is needed). It says the whole premise:
   this world is drawn over another one, and every player is "the second". Short, plain, memorable, and it works for
   seasons ("Second Draft: Tracing Paper").
2. **The Unfinished Hand.** The family at the centre: a father who would not finish, a daughter who could not hold.
   Literary; a little long.
3. **Wayfarers of the Margin.** The players' name and the edge of the page. Reads most like an MMO title, least like
   the story's voice.

---

## Contract with mmo.md

How this story maps onto [docs/specs/mmo.md](../specs/mmo.md), and where it needs a change. Each item is also in
`docs/decisions.md`.

**Followed as written.**

- Chapters and levels (§13.9): spec ch1 = Terms 1–2 (1–10, sorting at 10); ch2 = Terms 3–4 (10–25; PK at 20, market,
  sockets, crafting); ch3 = Terms 5–6 (25–45; ring 3, +7, tier II); ch4 = Term 7 (45–70; far zones, raids, aspects);
  ch5 = Term 8, Graduation and the Dog-Ears (70–99; the Gutter is the capstone → tier III; rifts and keys).
- Houses (§11.4, owner answer 2): three Studios, sorting at level 10 through a `kind: faction` quest, re-matriculation
  once per season.
- PK (§15) with owner answers 4 (Peace untouchable outside war zones), 5 (red names drop publicly) and 9 (upgrades
  never destroy). Cyborg not creatable at launch (answer 1). AFK meditation off (answer 8): no story content relies on
  it. Account-wide stash (answer 3): Pell's page is in it.
- Quest content uses only the QuestDef, DialogueDef, objective kinds, conditions and actions of §12 (see
  [quests/README.md](quests/README.md)).

**Deviations and gaps** (proposed here; the spec owner decides):

1. **Zone bands vs `levelAt`.** §5.1 sets a zone's band from `levelAt(dist)` ± 3, and §0 says `levelAt` reaches about
   37 at the rim. §13.9's chapters run to 99 in the same 7 × 7 world. They cannot both hold. This story sets each
   zone's band in content (the zone table above) and asks that `zones.json` own the band, with `levelAt` only as the
   generator's default. Monster levels then come from the zone band, not from distance.
2. **Clockwise bands inside a ring.** Bands rise clockwise around each ring, so two zones at the same distance can
   differ by up to 10 levels. This follows from (1).
3. **Peace row in §15.1 contradicts owner answer 4.** §15.1 says Peace players "can still be attacked by Free-kill
   players and vendetta hunters outside safe areas"; answer 4 says Peace players are untouchable outside war zones. The
   story follows answer 4. A **Challenge** (vendetta) reaches only a target with PK ≥ 1 or in a combat mode, within 15
   levels ([quests/pk-and-war.md](quests/pk-and-war.md), W8), so it never reaches a Peace player outside war zones.
   The §15.3 "+2 for Free-kill on Peace" rule can then only fire in war zones, where kills give no points, so it is
   dead; the spec should drop it.
4. **Event schedules on real time.** _Resolved by P1._ §12.6 had "cron over world time", which drifts against
   players' evenings (a world day is two real hours). P1's closed schedule set (`every`, `daily`, `weekly` in minutes
   after 00:00 UTC; `world_hour` for dawn, dusk and tide; `trigger`) is what [quests/events.md](quests/events.md)
   uses. The calendar is written in UTC; a realm in another time zone shifts `at`.
5. **Event instances.** Several timed events (the Unfinished Gallery, Spill Square, Rub-Out, the Triptych) are
   instances that open on a schedule for 1 to 20 (Rub-Out up to 40; the Triptych up to 25 per Studio, 75 an instance)
   players and close at the end. §5.2 has dungeons
   (1–5), raids (≥ 6) and arenas. They need an **event** instance kind: created by the schedule, `pve`, `war` or
   `arena` policy per event, entry by ticket item, closed at the end.
6. **Cargo flag.** The Ink Post's open runs carry cargo that may be robbed. Owner answer 4 forbids attacking Peace
   players outside war zones, so an open run requires a combat mode for its whole length (a stage condition that fails
   on a switch to Peace) and the carrier counts as hostile to everyone in a combat mode while carrying (a `carrying`
   state treated like the aggressor flag in `can_damage`, §15.1). The safe run has no such flag and pays less.
7. **Studio count.** §11.4 assumes 4 houses; owner answer 2 makes it 3. The spec text should say 3.
8. **Free-kill's Ink-drunk buff** from the premise is dropped: the spec has no such buff, and a damage buff for
   unlawful kills fights answer 4's intent. "Uncapped ink" keeps only the darker outline, a cosmetic.
9. **Unlawful kills and Spills.** The tie in [PK and war](#pk-and-war-in-the-story) is a content knob on the Spill
   spawner (unlawful kills in the last 24 h nudge the open-Spill rate, capped), not a PK rule.
10. **Masters at 99.** The premise had "Masters at 80"; the spec's cap is 99, so Graduation (Journeyman) is at 70 and
    Master at 99.
11. **Name colours.** §15.3 makes names red at 1–4 and §15.4/§15.6 apply refusals and guards from 3. The story names
    1–2 "a correction in the margin" (red, still served) and 3–4 "corrected" (red, refused), which matches both.
12. **Per-quest xp cap by kind.** P1's single `quest_xp_k` is 0.6; the term bosses (0.5–1.0 L), the Gutter (1.0 L)
    and the Master's Piece need 1.0, while repeatables must stay far below that. The proposal is
    `quest_xp_k_by_kind`: `main`, `raid` and `coop` 1.0; `weekly` and `event` 0.3; `daily` and `bounty` 0.1
    ([quests/README.md](quests/README.md#gaps), Q1). Until it lands, a big main reward is split across stages plus a
    `studied` boon. The daily sums in [quests/grind.md](quests/grind.md#the-daily-budget-at-a-glance) are the design
    budget; the per-kind cap is the safety net (G4).
13. **Format gaps.** Everything the story needs that P1 cannot say yet is listed with its workaround, once per file:
    Q1–Q9 ([quests/README.md](quests/README.md#gaps)), G1–G10 ([grind](quests/grind.md#8-format-gaps-p1--p15p23)),
    E1–E9 ([events](quests/events.md#6-format-gaps-p1--p23p24)), W1–W8 ([PK and war](quests/pk-and-war.md)),
    D1–D5 ([dungeons](quests/dungeons-and-raids.md)), C1–C3 ([class threads](quests/class-threads.md)), X1–X4
    ([side and exploration](quests/side-and-exploration.md)), M1–M3 ([Dog-Ears](quests/dog-ears.md#gaps)). None
    blocks writing the content as JSON; each names the phase (P15, P23, P24) that removes the workaround.

The critics' rounds and what changed are in [critique-log.md](critique-log.md).
