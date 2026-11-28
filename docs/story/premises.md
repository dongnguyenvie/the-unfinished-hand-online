# Story premises

Three premises for the Brushwild Online saga. The owner picks one. Only then is the full saga written: chapters,
quests, dialogue and item text. Nothing here is built yet, and no code depends on it.

The world, names and tone come from the reference game, [kevintngo/procedural-rpg](https://github.com/kevintngo/procedural-rpg)
("Brushwild", MIT). This file reuses its names (Hearthmere, the thirteen countries, the four classes, the
creatures, the Inkbound, glint) and builds on them. It contains no ported code.

**Inspiration, feel only.** The owner asked for the feel of a school-of-magic saga (an academy, houses that act as
factions, mentors, a hidden world, a mystery that opens up term by term, friendship and rivalry, spell duels) and of
a dark action RPG (corruption spreading, rifts and dungeons, acts, loot builds, bosses, difficulty tiers, seasons).
Only those structures are borrowed. Every name, place, character, spell, creature and look here is original to
Brushwild, and two critics checked it for echoes (see each premise's critique log). Premises A and B use the blend;
premise C is the contrast.

## Contents

1. [What the reference world gives us](#what-the-reference-world-gives-us)
2. [Rules all three premises follow](#rules-all-three-premises-follow)
3. [PK and factions: the shared frame](#pk-and-factions-the-shared-frame)
4. [Progression and economy: the shared frame](#progression-and-economy-the-shared-frame)
5. [The three at a glance](#the-three-at-a-glance)
6. [Premise A: Pentimento](#premise-a-pentimento)
7. [Premise B: The Part That Hurts](#premise-b-the-part-that-hurts)
8. [Premise C: The Rule](#premise-c-the-rule)
9. [Quest types](#quest-types)
10. [How this was reviewed](#how-this-was-reviewed)
11. [Open questions for the owner](#open-questions-for-the-owner)

## What the reference world gives us

The reference has a world and a tone but no story. These are the hooks it leaves lying around, and each premise
takes up a few of them.

| In the reference                                                                                                                                          | Story hook                                                         |
| --------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| The world is drawn in ballpoint and coloured pencil on cream paper. Light is bare paper; shade is a second layer of deeper pencil.                       | The world _knows_ it is a drawing. Paper, ink and erasing can be physics. |
| The land is generated as you walk. **Hearthmere** sits at the centre; "the farther from Hearthmere, the stronger the wilds".                              | A frontier that grows. Chapters can sit in rings around the hub.   |
| Thirteen countries: Larkmeadow, Petalwood, Deepfir, Amberwood, Saltreach, Skyfell, Strawmere, Reedmarsh, Hoarwood, Roseheath, Capwood, Silverbirch, Cinderfell. | Every chapter has a country with its own colour of pencil.         |
| Every beast has one mustard-yellow part: the part that hurts.                                                                                             | Why? Nobody in the world has asked yet.                            |
| Dungeon bosses are **the Inkbound**. **Inkstone** is "a drop of the dark, set hard". Nightmare difficulty: "The ink runs deep."                            | Ink as the world's dark matter: a corruption.                      |
| Waystones, standing stones that lend boons, beacons, caches, shrines, ruins with elders, tinkers' camps, crypts and hollows.                              | Things already in the world that can turn out to be something else. |
| The town warden gives bounties (cull, gather, slay an elder, scout, delve). **The Long Walk** pays for every new country.                                  | A core loop the story can twist.                                   |
| Hearthmere's townsfolk: Odette (alchemist), Bram (warden), Tamsin (smith), Pell (keeps the stash, which every hero shares).                              | A small cast players see every day.                                |
| Uniques with one line of text: Hearthkeeper's Ward ("Hung over a door in Hearthmere for a hundred winters"), Boots of the Long Road ("Resoled more times than anyone can count"), Starglass Ring ("A sliver of night sky, set in brass"), Crown of the Long Walk ("Woven from a thread of every country"). | A history about a hundred winters old.                             |
| Four classes: **Warden** "the hearth's shield" (Resolve), **Emberwright** "keeper of the old fires" (Focus), **Strider** "who keeps the roads" (Breath), **Cyborg** "who was trained on everything" (Compute). He "arrived from somewhere past the edge of the map at level 99". | Each tagline is half a backstory.                                  |
| Night: creatures see farther and hit harder. A hero who falls drops glint where they fell.                                                                | Night and death can carry meaning.                                 |
| Four difficulties: Story, Normal, Veteran, Nightmare. Five rarities up to Unique; legendary powers; the Inkbound tier of gear.                            | Difficulty tiers and loot chase are already there for the endgame. |

**Voice.** The reference writes short, plain and warm, with a dry joke now and then: "Do not sneeze near it."
"Nobody has ever seen the bottom. Nobody has looked very hard." The saga keeps that voice. Even its darkest
chapter is told by someone who sounds like a person, not a prophecy. The contrast that drives all three premises is a
**warm sketchbook world against something that does not belong on the page**.

## Rules all three premises follow

- **The story fits a procedural world.** Chapters map to rings of distance from Hearthmere, which is how the
  reference already scales danger. A story site is a hand-made site kind (the reference has `registerSiteKind`).
  When the server builds the world from its seed, it places each story site in a cell that matches the site's
  country and ring. One server seed means every player shares the same map, so a guide written for one player
  works for everyone.
- **Three layers of world state, so a late joiner's story still works:**
  1. _Server state_ is set by the season, not by any one player's progress. It covers who holds which country,
     how far the corruption has spread, and which world event is running.
  2. _Personal phase_ is the player's own chapter. Story instances and the journal show the world as it is at
     that chapter. A level-5 hero in month three still meets the villain before the reveal.
  3. _Past world events_ can be replayed as memories (each premise gives memories a lore name). A one-time live
     event still happens for the players who join later.

  Beats that change the hub (an overdrawn Atelier, a besieged wall) happen in a phased copy of the hub or at an
  outpost. The real Hearthmere only shows a mark that grows with the server state, and the shared hub with its
  stash, market and smith is never taken away.

  The shared open world will show things ahead of a player's chapter: an overdrawn country, a high corruption
  meter. That is accepted. The journal frames such sightings as rumours, and the story never depends on the player
  not having seen them.
- **Acts, chapters and cliffhangers.** Eight chapters in four acts, each act with a boss and a change to the shared
  world. Each chapter answers the question the last one asked and ends on a new, sharper one. The saga runs on a
  ladder of reveals, not on lore dumps, and no two finales end on the same kind of hook.
- **Each premise twists something the player already does** (bounties, waystones, the stash), so the reveal
  lands in their hands, not just in a cutscene, and the twist changes how the loop works from then on.
- **Every class gets a personal thread.** It runs in class chapters between the main chapters and pays off in the
  finale.
- **Why players fight each other is part of the story**, not bolted on. Each premise gives its factions a real
  disagreement, and holding ground changes the game differently depending on who holds it (next section).
- **Mysteries are seeded per player where it matters.** Puzzles and some clues draw from a per-player seed, so a wiki
  can tell you _how_ to solve them but not the answer.
- **The finale opens the next season.** Seasons reset the faction war, add a new case or front, and bring new
  corruption tiers.

## PK and factions: the shared frame

The owner wants switchable PK modes in the style of classic wuxia MMOs. The rules are the same in every premise;
only the lore names change. The full system (server authority, persistence, zone flags) belongs to the MMO
architecture document. This section fixes the rules the story has to explain.

| Mechanic                         | Rule (all premises)                                                                                     | Story job                                                    |
| -------------------------------- | ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| **Peace mode**                   | Cannot attack players and cannot be attacked. The default, and forced below level 15.                   | "Training": the hero is still learning.                      |
| **Forced flags**                 | Standing on a war site in war hours, carrying cargo, or holding world-boss loot flags you hostile in any mode. You chose to be there. | War and robbery are never fought against empty peace-mode crowds. |
| **Party mode**                   | May attack anyone not in your party.                                                                    | Bands of adventurers with no larger loyalty.                 |
| **Faction mode**                 | May attack members of another faction, or of a guild at war with yours.                                 | The story's central disagreement, fought in the field.       |
| **Free-kill mode**               | May attack anyone. A temptation in the lore: the premise's corruption offers a buff that stacks with each unjust kill and also raises the damage you take. | Corruption with numbers attached, and a cost.  |
| **Vendetta**                     | Name one player; you may attack them in any mode outside safe zones for 24 hours. Costs glint. Once per target per week. | Personal grudges with a story name.              |
| **Duel and arena**               | Invite anyone to a duel outside towns; a ranked arena in the hub.                                       | Sanctioned fights: academy duels, honour bouts.              |
| **Safe zones**                   | Towns, town waystones and story instances: no PvP. Waystones in the wild are not safe, and can be fought over. | Hearthmere's protection has a lore reason.            |
| **Mode-switch cooldown**         | Leaving a hostile mode takes 5 minutes; no switching in combat.                                          | "A colour takes time to dry."                                |
| **Just and unjust kills**        | A kill is **just** if the victim is a red name, your vendetta target, an enemy faction member during war hours, or attacked you first. Every other kill is unjust and adds 1 PK point. | The line the world draws between war and murder. |
| **Red names**                    | 3 points or more makes a red name. Points fade with active play (not in towns or quiet spots) and with penance. A red name's death drops unbound items only, unequipped before equipped, scaled by points, and some experience. Town guards attack red names, and town vendors refuse them. | Red names are a red outline: the bold dark contour on figures, in red pencil. |
| **Binding**                      | Drops stay unbound when equipped. Story uniques, and gear upgraded past +7, bind to the hero.           | A red name's ordinary gear really is at risk.                |
| **Outlaw camps**                 | One per ring: a black market, repair at double price, a fence for loot, no stash. A red name can still play. | No death spiral: being red is costly, not the end.        |
| **Jail or penance**              | At 10 points: jail (a timed instance), or a penance quest chain that clears points faster.               | A story-flavoured way back.                                  |
| **Bounties on red names**        | Anyone may post glint on a red name; whoever kills them collects, minus a tax. A red name's own party or guild cannot collect. | Players police each other, and friends cannot launder bounties. |
| **Level protection**             | Below 15 a hero cannot be attacked and cannot attack.                                                   | Act I is about learning; the world is gentle there.          |
| **Choosing a faction**           | At level 15, through a story choice, not at character creation. Changing later costs glint and has a long cooldown. | Faction is a decision the story makes you think about. |
| **Guilds and territory**         | Guilds pledge to a faction. Factions decide which side holds a country; guilds hold outposts inside it. A siege is declared 24 hours ahead and fought in a weekly window; the winner holds the outpost for a week and takes a cut of its vendors' and market's tax. | Wars at two scales: the faction front and the guild siege. |
| **Balance**                      | The faction holding less ground gets an underdog bonus on war rewards and glint, never experience, so a three-way war does not become two-against-one for long and nobody gains by throwing a war. | Losing sides stay worth playing. |
| **War sites in every band**      | From level 15, each ring has something to fight over: stones, posts, wild waystones. War sites level-sync heroes down to the ring's band. | Faction mode is never empty, and high levels cannot camp low rings. |

## Progression and economy: the shared frame

The owner wants progression to feel like a classic dark action RPG and a classic wuxia MMO: grind levels on
monsters, spend points, chase gear from drops and shops, craft and trade. The reference already has most of the
pieces (levels to 99, a seven-branch skill tree, four attributes: Might, Mind, Grace and Vigor, five rarities,
smiths who salvage and enchant, alchemists who brew tonics, glint, a shared stash). The rules below apply to every
premise; the table after them gives each premise's names. The full economy design belongs to the MMO architecture
document.

**The loop.** Story chapter opens a ring → the ring's training spots fill the level band → drops and shop gear
carry you to the chapter boss → the boss's loot and the chapter's reward open the next ring. Main quests give about
a third of the experience of a band; the rest comes from grinding, bounties and dungeons, so the story never runs
ahead of the hero and grinding always has a story place to happen.

| Piece                          | Rule (all premises)                                                                                                    |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------------------- |
| **Level bands**                | Act I 1 to 15, Act II 15 to 35, Act III 35 to 60, Act IV 60 to 80. Each band has its own ring of countries.             |
| **80 to 99**                   | The post-saga ring: the countries the saga leaves unused, with an epilogue arc, world bosses, the faction front's hardest war sites and the corruption depth ladder. This is where players live for months. |
| **Training spots**             | Two or three named grind spots per band, built on ruins, camps and dens, with dense spawns and a waystone nearby. A few are "quiet" spots for AFK-safe grinding: experience only, no drops and no glint, no PvP, a daily allowance per account, and never past the middle of their band, so bots gain nothing to sell. |
| **Experience**                 | A steep curve, so each band takes real hours. Party experience is shared by level within a range, with a bonus for a full party. Night pays more, as in the reference. |
| **Points per level**           | One skill point (the reference's skill tree) and five attribute points (Might, Mind, Grace, Vigor). Respecs cost glint, rising with level. |
| **Drops**                      | Five rarities as in the reference, leaning to your class. Chapter bosses have named uniques tied to the story.          |
| **Shops**                      | Each town has a smith (weapons, armour, repair, salvage, enchant), an alchemist (tonics) and a general vendor. Shop stock rises with the ring: shop gear is the floor; drops are the ceiling. |
| **Repair**                     | Gear wears with use and death. Repair costs glint. The main steady sink.                                               |
| **Crafting and upgrading**     | Salvage gives materials; materials upgrade an item's tier (+1 to +10, with a growing chance to fail and lose the upgrade, never the item). |
| **Sockets**                    | Rare and better gear can have sockets; a smith adds one for a cost. Stones made from creature materials and inkstone go in them. |
| **Trading and market**         | Direct trades between players, and an auction house in Hearthmere and every market town, with a listing fee and a sales tax. Story-bound items cannot be traded. |
| **Glint faucets**              | Monster drops, bounties, quest rewards, selling to vendors, war rewards. Each is capped or scaled down per hour, per account, not per character, so alt armies do not multiply it. |
| **Glint sinks**                | Repair, listing fees and tax, upgrades, sockets, respecs, waystone travel fees, vendettas, faction-war upkeep, PK fines and bail, faction changes, cosmetic housing. Tuned against the faucets each season. |
| **Level-gated zones**          | A country's story content and dungeons open at its band. Higher-band countries can be entered early, but creatures scale with distance from Hearthmere as in the reference, so they are lethal. |
| **The Cyborg**                 | An account unlock once any hero on the account finishes chapter 8. Level-synced to the zone's band everywhere: story, open world, war sites and PvP brackets. Gives no shared experience to lower levels. His class thread is his own arc after the unlock: the saga again, from the side of someone who already knows how it ends, with his own dialogue. His progression is sideways: new, imperfect skills instead of levels. Each premise names that path. |

**Each premise's names for it:**

| Piece             | A: Pentimento                                              | B: The Part That Hurts                                     | C: The Rule                                                      |
| ----------------- | ---------------------------------------------------------- | ---------------------------------------------------------- | ---------------------------------------------------------------- |
| Levels and bands  | Terms; Masters at 80                                       | Seasons of the apprentice year                             | Ranks in the Freehand                                            |
| Training spots    | Practice fields, then Spill edges                          | Lamp posts, then Wound mouths                              | Front camps, then ruled cells                                     |
| Upgrades          | **Re-inking**: laying a second line over an item           | **Tempering** at Tamsin's forge                            | **Calibration** with salvaged Rule parts                          |
| Sockets           | **Inlays** of inkstone                                     | **Wicks**: stones of stored pain                           | **Ports** for blueprint cores                                     |
| Market            | **The Exhibition** in the Atelier's gallery                | **The Night Market** under the lamps                       | **The Exchange**, run by the Market League (League members pay less tax) |
| Signature sink    | Copy Room fines; Studio upkeep                             | Lamp oil for your order's posts                            | Outpost supply; Survey Office fines                               |
| Cyborg's path     | **Marginalia**: notes in the margin of his own design       | **Sensors**: each new feeling is a new skill               | **Freehand**: imperfect skills the Rule never specified          |

## The three at a glance

|                    | A: Pentimento                                                     | B: The Part That Hurts                                             | C: The Rule                                                        |
| ------------------ | ----------------------------------------------------------------- | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| **Genre**          | Academy coming-of-age and mythic mystery, under a spreading corruption | Dark folk-horror whodunit turning into a corruption war       | Epic war, frontier sci-fantasy                                     |
| **Blend**          | School-of-magic structure, strong; dark-RPG rifts and corruption  | Dark-RPG structure, strong; mentor, friendship and a hidden world  | None: the contrast option                                          |
| **About**          | What we owe what we replaced; a maker who would not finish his work | Pain is what gives us shape; you cannot remove it without removing us | Fear of being lost; the right to grow crooked                     |
| **Core twist**     | You were drawn over someone, and the mentor teaching you is the Hand | Every bounty you took fed the villain, and your count comes back as marks | The first survey was sent by the first hero who lit a waystone  |
| **Antagonist**     | Ysolde the Unfinished; the Hand's own failure; the Pumice         | The Lamplighter, Aurel Hollin                                      | Marshal Vantage of the Rule                                        |
| **Factions (PK)**  | Three Studios of the Atelier                                      | Three Lantern orders, heirs of the War of Colours                  | The Freehand and the Market League                                 |
| **Red names are**  | Corrections: a teacher's red pencil                               | A red mark that spreads like a beast's                             | "Out of true": names on the Survey of Renegades                    |
| **New art needed** | Ghost-line overlay, the Atelier, ink Spills, a second set per overdrawn country | Lantern light, a noon lighting state, Wounds          | A blueprint country, a Rule creature family, siege engines (the heaviest) |
| **Critics' view**  | Ranked first by both critics after round 2                        | Second: tightest emotional core, best server system (the pain meter) | Third: a fun war, the weakest mystery                             |

---

## Premise A: Pentimento

> _Pentimento: an earlier drawing that shows through the paint, because the artist changed their mind._

**Logline.** Brushwild is a drawing, and you are one of the last figures its Hand drew, drawn over the lines of
someone who was rubbed out. You come to the Atelier, the school where Wayfarers learn to draw on the world itself,
just as the erased world starts showing through the paper and the queen of that world starts looking for the face
she lost.

**Tone and genre.** Academy coming-of-age and mythic mystery. Wonder, rivalry and belonging in a warm school,
against a ruin that spreads term by term. The world's physics are the art's physics: ink is matter, paper is light,
erasing is death, a smudge is a wound, and a spill is corruption.

**What it is about.** What we owe the things we replaced, and a maker who could not bear to finish his work. Every
major character has been drawn over someone, or has drawn over someone, and the saga asks each of them, and the
player, what to do about it.

### World and regions

The Hand drew Hearthmere first, then the roads, then the countries around it. A hundred winters ago the Hand
stopped drawing. Since then the land has grown only where **Wayfarers** walk: the players. Townsfolk cannot go past
the last inked line. Wayfarers can, and the land sketches itself in under their feet. This is the reference's
"generated as you go", made part of the story. The Long Walk is not a hobby; it is how the world grows. But walking
only sketches a cell. Unless a Wayfarer goes over it by hand, it **fades** within a week, however often people walk
through it, and needs re-inking.

**The Atelier** stands above Hearthmere's plaza: the Hand's old workshop, now a school. Its masters teach
**linework**, the craft of drawing on the world: a Warden's ward, an Emberwright's flame and a Strider's trap are all
lines laid down with intent. The classes are disciplines taught there. At level 15 every student joins one of three
**Studios**, which disagree about the world's future. They are the factions.

Under the paper lies the **First Draft**, the world before this one. Its lines show through in faint grey
ghost-lines: a doorway in the middle of a field, a staircase up a hill that is no longer there. The First Draft was
scraped away with **the Pumice**, the stone scribes once used to scrape old writing off a page. The Pumice was never
put down. It still grinds at the paper wherever the two drafts meet, and where it grinds, ink seeps up: **Spills**,
black rifts of corruption that spread if nobody closes them.

| Ring | Countries                     | Role                                                                                       |
| ---- | ----------------------------- | ------------------------------------------------------------------------------------------ |
| 0    | Hearthmere and the Atelier    | Hub and school. The first ghost-lines appear in the plaza.                                 |
| 1    | Larkmeadow, Petalwood         | Field lessons; ghost-lines and standing stones; first Spills.                              |
| 2    | Saltreach, Reedmarsh          | A drowned First-Draft town you can read at low tide; standing stones on the tide flats as the first war sites. |
| 3    | Deepfir, Hoarwood             | The Hand's abandoned studio, buried in snow.                                               |
| 4    | Cinderfell, Amberwood         | The overdraw war: First-Draft lines spread over the land, and the Studios fight over it.   |
| 5    | Skyfell                       | The climb to the Margin, the edge of the page.                                             |
| 6    | The Gutter (new)              | The fold between two pages, where the Pumice grinds. Raid country.                         |
| 7    | Strawmere, Roseheath, Capwood, Silverbirch | Levels 80 to 99: the countries Ysolde drew first, waking up.                   |

### The three Studios (factions)

| Studio        | Creed                                                                 | What it wants for the First Draft | When it holds a country                                         |
| ------------- | --------------------------------------------------------------------- | --------------------------------- | ----------------------------------------------------------------- |
| **Sepia** (pen) | "What is inked stays inked." Tradition, duty, protecting what exists. | Keep it buried.                   | Stable spawns, cheaper repair, guarded roads, and a fixed rota of named elites with their own drop table: the safe, reliable farm. |
| **Graphite** (pencil) | "Every line can sit on another." Layers, curiosity, reconciliation. | Draw both worlds on one page.   | Ghost-towns open as extra dungeons with First-Draft uniques found nowhere else, and First-Draft vendors. |
| **Chalk**     | "Wipe it and do better." Change, boldness, ambition.                  | Wipe both drafts; draw better.    | Spawns and resource nodes are redrawn every week: rich but unpredictable farming, the least safety. Story sites, waystones and standing stones never move. |

Each holding has its own loot, so farmers, explorers and the careful really do want different Studios to win. None of them is a villains' house.
Each is right about something, and each is tempted in its own way: Sepia toward cruelty in defence, Graphite toward
letting the dead swallow the living, Chalk toward erasing people as well as lines.

### Central mystery and hook

**The question:** _Who scraped away the First Draft, and why is it coming back?_

**The hook, in the first ten minutes.** On your first day at the Atelier, Pell, who keeps the shared stash, hands you
a page no hero put there: a pencil sketch of _your_ hero, dated a hundred winters ago. Under it, unsigned, in a hand
someone has taken care to disguise: _"Wayfarer, the second. Do not let her see you."_ (Each player's page shows their
own hero, drawn from their look.)

**What the hook means** (paid off across the saga). When the First Draft was scraped away, the Hand drew the
Wayfarers on the bare places where First-Draft people had stood. Every Wayfarer is "the second": drawn over someone
who was rubbed out. Who that was is different for each player, chosen from a per-player seed and found out bit by bit
in a personal chain, _Who Were You Drawn Over?_ The first person ever erased was Ysolde's companion Aldo, the boy who
wore the Boots of the Long Road, and Ysolde sees him in every Wayfarer. That is her madness, and her threat. Her
**Scrapers** hunt Wayfarers to lift the figure underneath, hoping to find him.

### Chapters (eight terms in four acts)

**Act I: The New Page** (levels 1 to 15, peace mode)

1. **First Term** (Hearthmere, Larkmeadow). Arrival, first lessons in linework from Master Grisaille, the Atelier's
   oldest master, and a rival: Linnet, a gifted, proud Wayfarer. Ghost-lines appear in the plaza. A standing stone
   shows you a memory: a town on the same spot, drawn in another style. Odette, who teaches tonics, recognises it and
   won't say how.
   _Cliffhanger:_ the first Spill opens in the Atelier's own cellar, and the first Inkbound out of it calls you by a
   name that is not yours: the name of the person you were drawn over (seeded per player).
2. **What the Inkbound Are** (Petalwood). The Inkbound are not monsters. They are blots: what is left of First-Draft
   people, scraped and run together. You meet the first Erased who can still speak, the Herald Corvin, half graphite
   and polite to a fault. He serves _the Unfinished_. At the act's end, the three Studio masters each ask you to mend
   a ghost-line, and the way you mend it chooses your Studio (level 15: faction mode opens). Act boss: the Cellar
   Spill's heart.
   _Cliffhanger:_ Corvin says the mustard mark on every beast is where the Pumice slipped, and it still hurts.

**Act II: Low Tide** (levels 15 to 35)

3. **The Drowned Lesson** (Saltreach, Reedmarsh). The Studios' first field trial: reach a drowned First-Draft town
   that surfaces at the lowest tide. Its walls tell the history: Queen Ysolde, the Hand's first drawing, left
   unfinished, and the day the First Draft was scraped away. The Studios argue over the tide-flat stones. A
   heat-writing puzzle shows ghost-lines under Linnet's own outline: she, too, was drawn over an Erased girl.
   _Cliffhanger:_ Odette's outline is fading. She is an Erased woman, redrawn into Hearthmere out of mercy, and she is
   coming apart.
4. **The Winter Studio** (Deepfir, Hoarwood). Deep in the snow stands the Hand's studio: an easel, a cold stove, a
   chair with nobody in it, and on the easel, Ysolde, beautifully drawn except for her hands. The brush is still wet.
   Act boss: the studio's guardian, a drawing the Hand left to wait.
   _Cliffhanger:_ when you turn back from the guardian, the easel is empty. Ysolde has stepped off the page and taken
   the wet brush, and the new lines at the edge of the world are no longer all Wayfarers' walking. Some are hers.

**Act III: Overdrawn** (levels 35 to 60; the Studio war)

5. **Overdrawn** (Cinderfell, Amberwood). Ysolde draws the First Draft back over the land, one country at a time, and
   the Studios split on how to answer: Sepia holds the line, Graphite parleys, Chalk wants to wipe whole countries. In
   the phased **Atelier at Night**, the school becomes her palace, and its walls are hung with sketches of hundreds of
   Wayfarers, yours among them, each with a line of text: _"Not him."_ Her Scrapers begin hunting Wayfarers in the
   open world. Linnet must choose, on screen, between her Studio and the girl drawn beneath her, and she chooses the
   girl.
   _Cliffhanger:_ in your phase Pell is gone. The stash still works (a note on the counter: _"Back soon. Take what's
   yours."_), but its oldest drawer is open. Inside are a hundred winters of notes on every Wayfarer, in the same
   disguised hand as your page, and in the margins, corrections in Grisaille's ordinary handwriting.
6. **The Margin** (Skyfell). The climb to the edge of the page. Grisaille is the Hand: he lost his nerve, shrank himself
   into a teacher and has watched for a hundred winters. His last note turns the story over: the Hand did not scrape
   away the First Draft. Ysolde did, in a rage, because he would not finish her, and she has forgotten. He drew a new
   world over the wreck and let her believe he had destroyed hers, to spare her the truth. Act boss: Linnet, in a duel
   you can win but not end.
   _Cliffhanger:_ Ysolde comes to the Margin and sees you at last. _"Aldo,"_ she says, and her Scrapers close in to
   lift him out of you. Then she sees Grisaille, and she remembers what she did. The Pumice, loose for a hundred
   winters, comes grinding through the fold behind her.

**Act IV: The Gutter** (levels 60 to 80; raid)

7. **The Gutter** (raid). The Pumice has been feeding on every erasure since the first, and on every Studio war since.
   All three Studios, Ysolde, Linnet and Grisaille fight it together. Grisaille cannot finish Ysolde's hands; he has
   tried for a hundred winters. You can, because you were drawn with the last of his ink. The Pumice has worn, over a
   hundred winters, into the shape of the last hand that held it: Ysolde's, in her rage. So the raid fights her anger
   in stone. The finale is a drawing, not a kill: the raid holds the Pumice while one player per party draws Ysolde's
   hands, and she takes the Pumice in them and breaks it. (Each player sees their own hero do it; the raid is a
   personal-phase story with a shared fight.)
   _Cliffhanger:_ the Cyborgs, who came from "the next page" and "know how it ends", finally say what they know. The
   engine that drew them has started a copy of this page, and in the copy, Brushwild is already finished. Who asked
   for it?
8. **Graduation** (season close). Both drafts share the page: ghost-towns become living quarters, Erased townsfolk come
   home, Odette's outline holds, and Wayfarers are made Masters. The countries Ysolde drew first wake up at 80 to 99,
   and the endgame begins: deeper Spills, now fed by the engine's pages.

### Main cast

- **Ysolde the Unfinished.** Antagonist for five chapters, then the saga's tragedy, then an ally. A queen sketched in
  fast, loving lines, never finished, because the Hand could not get her right. She is grieving a world she destroyed
  herself and forgot. Her line: _"He never finished my hands. Do you know what it is to hold nothing for a hundred
  winters?"_
- **Master Grisaille, the Hand.** Your teacher. Gruff, funny, frightened. The true failure behind everything is his:
  he would not finish his daughter, and then he would not tell her the truth.
- **The Pumice.** The scraping stone that was never put down: the corruption's source and the raid boss. It has no
  will of its own; it is a tool that kept working after its owner let go, worn into the shape of her rage.
- **The Scrapers.** Ysolde's hunters, made from Erased who gave up hoping to come back. They lift Wayfarers' outlines
  to see who is underneath.
- **Linnet.** Your rival: brilliant, proud, lonely, drawn over an Erased girl. Friend by Act II, gone over in Act III
  for a reason you watched her find, back at your side in the Gutter.
- **Aldo.** The first Wayfarer, Ysolde's companion. Never met, always present: you are drawn over him.
- **Herald Corvin.** Ysolde's Erased envoy, courteous and sad. He becomes a reluctant guide.
- **Odette** (alchemist, tonics teacher). Secretly Erased. Her fading is the clock of chapters 3 to 6, and saving her
  is a side chain.
- **Pell** (stash keeper). Keeps every hero's things, Grisaille's secret and your page.

### How the classes fit

- **Warden.** The hearth's shield. Ysolde's First-Draft knights were Wardens too, and the order's oath is older than
  Hearthmere. The Warden thread: the Hearthkeeper's Ward "hung over a door for a hundred winters" was hung over _her_
  door.
- **Emberwright.** Keeper of the old fires: the last fires of the First Draft. Heat brings out ghost-lines the way heat
  brings out hidden ink, so Emberwrights read the buried world best (any class can use a torch, more slowly).
- **Strider.** Who keeps the roads, and the roads are the Hand's lines. Striders walk the Long Walk first and go past the
  Margin first. The Strider thread follows Aldo's road and ends with his Boots of the Long Road.
- **Cyborg.** Who was trained on everything. Cyborgs come from _the next page_, drawn by an engine that learned to draw
  from every drawing ever made. They arrive finished, at level 99, because they come from after this story; their path
  (Marginalia) is learning to add notes to a finished design. Their thread, played after the unlock, retells the saga
  from the next page and explains the chapter 7 cliffhanger.

### Corruption, rifts and the endgame

- **Spills** are rifts: procedurally drawn dungeons that open in the open world and spread ink over the cells around them
  if left alone (stronger creatures, worse light, better loot). Closing one is a party job; a big one is a world event.
  The real Hearthmere shows an ink stain that grows with the number of open Spills on the server.
- **Scraper hunts** are a world event from chapter 5: Scrapers sweep a country for Wayfarers. A hero who falls to them
  or dies in a Spill has a little of their outline scraped (a cosmetic that fades) and learns one more thing about the
  person underneath.
- **Odette's outline is a server clock.** Her fading tracks the number of open Spills on the server, so everyone
  shares one loss that closing Spills holds off.
- **Spill depth** is the endgame ladder at 80 to 99, on top of the reference's four difficulties. Inkbound-tier gear
  drops from depth bosses. **Second Draft** replays the saga at Veteran or Nightmare for its own uniques.
- **Memories.** Standing stones replay past world events as memories, so a player who joins later still plays the night
  the Atelier was overdrawn.
- **Seasons are pages.** Each season the engine turns a new page of countries, the Studio war resets, and a new kind of
  Spill appears.

### PK and factions

- **Why players fight.** The Studios disagree about the most important question in the world, and whoever holds a
  country changes how it plays (table above). War sites start on the ring 2 tide flats and grow to the overdrawn
  countries.
- **Modes in lore.** Peace = "training". Party = "free study". Faction = "Studio colours". Free-kill = "uncapped ink":
  each unjust kill stacks **Ink-drunk**, more damage dealt and taken, and a darker outline: the corruption made
  tempting.
- **Duels are Critiques**: formal linework duels, ranked in the Atelier's Critique Hall.
- **Red names are corrections.** An unjust kill puts a teacher's red-pencil mark on your outline. Guards are the
  Atelier's proctors. Jail is **the Copy Room**: a tracing minigame where you copy the Hand's lines until the red fades.
  The lines you copy hide a side mystery of their own. Outlaw camps are **Smudge Camps**.
- **Vendetta** is a _Challenge_: a formal grievance posted in the Critique Hall.
- **Wars.** A weekly **Hanging** decides who holds each contested country: the winning Studio's work hangs in the
  Atelier's gallery for the week. Spills closed by a Studio's members count toward it, so PvE players move the war
  too. Guilds hang linework emblems in the gallery (a cosmetic sink).

### Voice sample

> _A doorway, drawn in a field, with no house around it. The grass grows through it. Somebody has kept the step
> swept._

### Critique log

| Round | Objection                                                                                     | Resolution                                                                                                   |
| ----- | --------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| 1     | The hook "Do not let her see you" is never paid off (both critics).                            | Aldo, the first Wayfarer: you are drawn over him. Paid off in chapters 1, 5 and 6.                            |
| 1     | The Blot as a faceless bigger villain throws away Ysolde, and the "creator's cast-aside daughter returns" setup echoes a known dark-RPG villain (narrative). | The Blot is cut. The Hand is your teacher Grisaille, and Ysolde scraped the First Draft herself. The raid boss is a tool (the Pumice), and the finale is finishing her hands, not a kill. |
| 1     | Chapter 6's reveal ("the Hand's daughter") repeats chapter 3 (narrative).                     | Chapter 6 reveals Grisaille is the Hand and that Ysolde destroyed her own world.                             |
| 1     | Linnet's betrayal has no motive (narrative).                                                  | Ghost-lines under her outline in chapter 3; an on-screen choice in chapter 5.                                 |
| 1     | Sorting by medium and a "Studio Cup" read like a famous wizard school (narrative).            | The Studio is chosen at level 15 by how you mend a ghost-line. The weekly war is the Hanging.                 |
| 1     | The overdrawn hub breaks the shared hub and the stash (game).                                 | The overdraw happens in a phased Atelier at Night; the real hub only grows an ink stain.                     |
| 1     | The Studios disagree only in theory (game).                                                    | Each Studio changes a held country differently: safety, extra dungeons, or weekly rerolled farming.          |
| 1     | "Walk three new cells" stops working within a month (game).                                    | The daily re-inks faded cells near home.                                                                     |
| 1     | Faction mode opens at 15 with nothing to fight over until 35 (game).                          | Tide-flat standing stones in ring 2; war sites in every band.                                                |
| 1     | The ch.7 cliffhanger is stock sequel bait (narrative).                                        | Tied to the Cyborgs' thread: the engine that drew them is turning the page.                                  |
| 2     | The warning has no teeth, and "everyone is drawn over Aldo" breaks with thousands of players (narrative). | Each player is drawn over a different, seeded person; Ysolde sees Aldo in all of them, and her Scrapers hunt Wayfarers. |
| 2     | Ch.4 says new lines were never made by walking, contradicting the core loop; Ysolde is on the easel and loose at once (narrative). | She steps off the easel at the chapter's end; some new lines are hers, the rest are still the Wayfarers'. |
| 2     | A teacher's handwriting cannot be "a hand nobody knows" (narrative).                          | The page is in a disguised hand; the drawer in ch.5 has the same hand, corrected in Grisaille's own.         |
| 2     | The Pumice is a will-less boss (narrative).                                                   | It has worn into the shape of Ysolde's raging hand, so the raid fights her anger.                             |
| 2     | The ch.7 cliffhanger is a teaser, not a question (narrative).                                 | A copy of this page where Brushwild is already finished: who asked for it?                                   |
| 2     | "Pell is gone" leaks into the shared stash (game).                                            | Personal phase only; the stash keeps working.                                                                |
| 2     | Cells near the hub are always visited, so the re-ink daily never has work (game).             | Walking only sketches a cell; every cell fades within a week unless re-inked by hand.                         |
| 2     | Chalk's reroll breaks "a guide works for everyone", and Chalk wins on loot (game).            | Only spawns and nodes reroll. Sepia and Graphite holdings get their own drop tables.                          |
| 2     | A and B now share "your teacher is the secret" (narrative).                                   | Kept in both, since they are alternatives. If the owner mixes them, only one keeps it (open question 1).      |

---

## Premise B: The Part That Hurts

**Logline.** Every beast in Brushwild carries one mark of mustard yellow, where it hurts, and nobody has ever asked
why. Then a child of Hearthmere wakes with the same mark on her palm, the marks start spreading across the land, and
the Wayfarer has to find out who has been branding the world. The answer is in their own bounty count.

**Tone and genre.** Dark folk-horror whodunit that grows into a war against a spreading corruption: a cosy town with
something under the floorboards, and a beloved teacher who is not what he seems. It is intimate and character-driven,
since the suspects are people players see every day; later acts turn from dread to defiance.

**What it is about.** Pain is what gives us shape. The art says it: shade is what gives a drawing its form, and a
world with no pain would have none. The saga asks what you would give to stop hurting, and what you owe for the hurt
you caused.

### World and regions

The countries are those of the reference, seen through lanterns at night. A hundred winters ago the **War of Colours**
was fought between three orders over what to do with the land's pain: guard it, heal it, or use it. Every wound it left
became a mustard mark that never healed, and the land passes those marks to its beasts. Someone has started reopening
them, and the opened wounds spread: **the Yellowing**, a corruption that turns beasts savage, land sour, and loot
richer.

Where a wound is torn wide open, it becomes a **Wound**: a rift you can climb down into, a procedurally drawn dungeon
made of the memory of the injury (a burning farm, a battlefield, a drowned bell tower). Under Hearthmere is the
**Undercroft**, a hidden world of tunnels and chapels the Tallow Choir has kept for a century.

| Ring | Countries                     | Role                                                                                       |
| ---- | ----------------------------- | ------------------------------------------------------------------------------------------ |
| 0    | Hearthmere and the Undercroft | Hub and crime scene. Five suspects.                                                        |
| 1    | Larkmeadow, Strawmere         | Farms and fields: marked livestock, a Strider's journal, the first Wounds.                 |
| 2    | Reedmarsh, Capwood            | The Choir's candle processions in the gloom; the first lantern posts to fight over.        |
| 3    | Hoarwood, Silverbirch         | Battlefields of the War of Colours, frozen in place.                                       |
| 4    | Skyfell                       | The Great Lantern on the highest peak.                                                     |
| 5    | Cinderfell                    | The Lantern Forge, where pain is rendered into light. Raid country.                        |
| 6    | Deepfir, Amberwood, Saltreach, Roseheath, Petalwood | Levels 80 to 99: where the burned-away shade went.                  |

### Central mystery and hook

**The question:** _Who is marking the world, and what are they doing with the pain?_

**The hook.** Wren, Tamsin the smith's apprentice, wakes with a mustard mark on her palm. Beasts that come near her lie
down. That night every lamp in Hearthmere goes out at once, and every marked beast for a mile turns to face the town.

**The suspect board** (in the journal from chapter 1): Odette the alchemist, Bram the warden, Tamsin the smith, Pell
the stash keeper, and Aurel Hollin the Lamplighter. Each has a secret. Clues come from the town and from night-only
places; which clue proves what is seeded per player. The player can **accuse** at the end of chapters 4 and 5, and a
right accusation made before the reveal changes the scene and pays a unique.

**What a wiki does to it.** Season 1's culprit is fixed, and a wiki will name him. That is accepted: the reveals are
character beats, not a quiz, and the accusation rewards proving it, not knowing it. The live mystery is elsewhere.
Each season opens a **new case in a new town** with its own suspect board, run once on the whole server as an
Accusation: the server names a suspect, and a wrong guess closes that suspect's shop for a week. Hearthmere's cast
come back as allies, not as suspects again. A newcomer in season 3 plays the season 1 case as their personal story,
and the season 3 case live with everyone else.

### Chapters (eight chapters in four acts, one year of Wren's apprenticeship)

The saga follows one year, season by season. The hero, new to town, is taken on as the Lamplighter's student; Wren is
Tamsin's. The two apprentices become friends and partners in the investigation.

**Act I: Spring, Lamps Out** (levels 1 to 15)

1. **The Yellow Hand** (Hearthmere). Wren's mark, the night the lamps went out, and a town-defence night. The
   Lamplighter, who has lit Hearthmere's lamps for forty years, takes you on and teaches you to read light. He is on the
   suspect board like everyone else, and he jokes about it. Your first job is relighting the town's lamps in his order
   (the Lamp Code). Players who chart the order find it draws a sigil; nobody yet knows whose.
   _Cliffhanger:_ beside a dead Bristlehog you find a stitched cut: its mark was opened by a blade, on purpose.
2. **Larkmeadow Under Lantern** (Larkmeadow, Strawmere). Marked livestock on the farms, the first Wounds opening in the
   fields, and a missing Strider ranger whose journal tracks "the cutters". At level 15 three groups ask for your help,
   and the one you join is your faction: Bram's wardens (**the Oath**), Odette's healers (**the Menders**), or Sister
   Taper's lamp-keepers (**the Vigil**). Act boss: the first Wound's heart, a burning farmhouse that remembers.
   _Cliffhanger:_ the journal's last page names the **Tallow Choir**, and it is written in Bram's hand.

**Act II: Summer, the Ledger** (levels 15 to 35)

3. **The Warden's Ledger** (Hearthmere, the Undercroft). You confront Bram. He is a victim, not a villain: he bears a
   mark too, and for years the Choir has made him set bounties on marked beasts, so that each kill releases its pain to
   be gathered. A trapdoor under the bounty board leads to the Undercroft. From now on the board offers **Mend**
   bounties beside the kills, and every kill bounty taken anywhere feeds a server-wide **pain meter** that opens more
   Wounds.
   _Cliffhanger:_ Bram is gone, his ledger left open on the bounty board. It lists every hero who ever took a bounty,
   with a tally of what they killed. Your name is in it, with your real count.
4. **Reedmarsh Requiem** (Reedmarsh, Capwood). Candle processions in the marsh. The Choir are marked people who gave up
   their pain, and they seem at peace. In the Choir's chapel you find the Hearthkeeper's Ward, and the Lamplighter tells
   you, quietly, that it hung over his own door, and that his daughter died behind it in the old war. Wren is not taken.
   She goes to the Choir on her own, because there the mark stops hurting. Act boss: the chapel's keeper, a zealot who
   sets the chapel alight rather than give Wren up.
   _Cliffhanger:_ the Lamplighter pulls you and Wren out of the burning chapel, badly burned. He is cleared, for now: the
   board marks him innocent.

**Act III: Autumn, the Great Lantern** (levels 35 to 60)

5. **The Colours' Graves** (Hoarwood, Silverbirch). The War of Colours, told on frozen battlefields, and who fought
   it: the Oath's founders, the Menders' founders, and a third order that used pain as fuel. The Vigil is that third
   order. Sister Taper's lamp-keepers are the Choir's public face, and every player who joined the Vigil learns it
   here: they can stay, leave, or become **Penitents**.
   _Cliffhanger:_ Sister Taper did not found the Choir. She shows you the founder's seal, and it is the sigil the
   Lamp Code drew in chapter 1: the Lamplighter's. (Players who accused him first get a different scene: Taper comes
   to _them_.) The rescue was real, but he saved Wren because he needs her: she is the wick.
6. **The Great Lantern** (Skyfell). Wren is carried up the mountain in a Choir procession to light the Lantern, and
   she still wants to go. A race up the mountain, with all three orders, to reach her first. On the way she talks to
   you through her mark, and she is not sure any more. Act boss: the Lantern's keeper.
   _Cliffhanger:_ you are too late. Wren lights the Great Lantern, and night stops falling.

**Act IV: Winter, Where It Hurts** (levels 60 to 80; raid)

7. **Where It Hurts** (Cinderfell, raid). In your phase it is **the Endless Noon**: no night, and no shade. Things lose
   their form, creatures are faint outlines, and players carry charcoal to draw shade back. In the Lantern Forge, the
   Lamplighter has fused with his light as **the Painless**, with Wren burning at its heart as the wick. As you fight,
   your ledger comes back to you as mustard marks: the pain you released is yours to carry. Your tally decides which
   marks you get and where they sit, not how many, so the fight is personal without being harder for those who hunted
   most. Wren gives the land's pain back. You take back your share.
   _Cliffhanger:_ the shade the Lantern burned out of the world did not vanish. It pooled in the Forge's ash and stood
   up: a figure of pure shade, drawing marks of its own.
8. **Mending** (season close). Bram returns, and the Oath is remade. Wren's mark stays, and stops hurting the way any old
   scar does. The shade walks out into the far countries (80 to 99), and next season is a new case in a new town.
   Wren grows up one year per season, from twelve to fifteen: her scar, her trade and her choices carry on.

### Main cast

- **The Lamplighter, Aurel Hollin.** The antagonist, hidden in plain sight as the most helpful man in town and your own
  teacher, cleared once and then unmasked. A former Emberwright whose daughter died in the War of Colours. He wants a
  world where nothing ever hurts again, and he cannot see that it would also be a world where nothing has a shape. His
  line: _"I'm not taking anything from them. I'm taking it away."_
- **Wren.** Tamsin's apprentice, about twelve. Brave, rude, funny, your best friend in town. Her choice in chapter 4 (to
  join the Choir because it stops the hurt) is the saga's moral centre, and her choice in chapter 7 undoes it.
- **Bram** (warden). Guilty, ashamed, decent. His fall in chapter 3 and return in chapter 8 bracket the saga.
- **Sister Taper.** The Vigil's leader and the Choir's public face, serene and sincere. She believes in the cause and
  turns on the Lamplighter over Wren.
- **Odette** (alchemist). Leads the Menders. A red herring with a locked cabinet: she is hiding an affair, not a crime.
- **Tamsin** (smith). Wren's guardian, grim with grief and anger. She forges the weapon for chapter 7.
- **Pell** (stash keeper). Red herring: marked items keep turning up in the shared stash. Pell noticed, and has been
  quietly hiding them from the Choir.

### How the classes fit

- **Warden.** The bounty board is the Wardens' board. The Warden thread is about reclaiming a stained oath, and its last
  quest is to stand guard while Bram takes the oath again.
- **Emberwright.** The Lamplighter was one of them. Emberwrights keep the _old_ fires, which burn and hurt and give
  warmth; his light is cold and painless. The Emberwright thread finds his old teacher, who has never forgiven herself.
- **Strider.** The missing ranger was a Strider, and Striders read tracks. The Strider thread follows her trail and finds
  her alive in Capwood, hiding with the marked people the Choir rejected.
- **Cyborg.** Cyborgs come from past the edge of the map, where nothing hurts, so they carry no marks. The Lamplighter
  wants them as proof that a painless world can work. Their path (Sensors) is choosing to feel things, one sense at a
  time, and each new sense is a new skill.

### Corruption, rifts and the endgame

- **The Yellowing** spreads from open Wounds: cells around them turn sour, and their beasts gain elite affixes, which
  means better loot. Its spread is shown on the server map.
- **The pain meter** (from chapter 3) rises with kill bounties on the server and falls with Mends. Each account counts
  only up to a daily cap, so bots cannot drive it. A high meter opens more Wounds: richer and more dangerous. Mend
  bounties pay more glint than kills and give mend-only materials (the best Wicks), so mending pays too.
- **Ledger Nights.** The shade from chapter 7 stalks the top names on the public Ledger. A ledger's ratio of kills to
  mends gives outline cosmetics and rank in your order.
- **Wounds** are the rifts. **Wound depth** is the endgame ladder at 80 to 99, on top of the four difficulties.
- **Memories.** Lamps relit at old sites replay past world events (a Lamps Out night, the Great Lantern's lighting).
- **Seasons are years**: a new old wound reopens with a new culprit among the suspects, and the Lantern war resets.

### PK and factions

- **Why players fight.** Pain is power, and loot. The three orders are the heirs of the War of Colours, so Lantern Night
  is the old war fought again:

  | Order                         | Creed                                          | When it holds a country's lantern posts                             |
  | ----------------------------- | ---------------------------------------------- | ------------------------------------------------------------------- |
  | **The Oath**                  | "Guard the hurt; never use it."                 | Safe nights: protection boons, fewer elites.                        |
  | **The Menders**               | "Give it back to the land."                     | Wounds close faster, the Yellowing slows, healing boons.             |
  | **The Vigil**, then **the Penitents** | "Pain is a tool; we will use it better." | The Yellowing spreads: richer elites and loot, power boons at a cost. |

  Penitents profit from the spread, Menders from mending, and Lantern Night sets the server's corruption level for the
  week. The faction twist in chapter 5 is lived, not watched: players who joined the Vigil find out what they joined.
  It is one faction all along; "the Penitents" is what its members call themselves once they know. Chapter 5 gives each
  Vigil player one free faction change, the only exception to the change cost.
- **Modes in lore.** Peace = "unmarked". Party = "kin". Faction = "colours". Free-kill = "carrying the yellow": each
  unjust kill stacks **Numb**, which hides your health from you, raises damage dealt and taken, and spreads a mark up
  your arm.
- **Red names are marks.** An unjust kill puts a red mark on your outline, and it spreads with every kill, the way the
  Yellowing spreads on beasts. Guards are Bram's wardens. Jail is the **stocks** in the plaza; the way out is a Mend
  penance chain. Outlaw camps are **Lampless Camps**.
- **The Ledger records killers.** The public Ledger from chapter 3 lists PK counts. **Vendetta** is writing a name in the
  Ledger's back pages.
- **Wars.** A weekly **Lantern Night** decides who holds each country's lantern posts. **Lamps Out** rotates through
  the towns as a world event with PK open around it and war points for your order.

### Voice sample

> _Lamp oil, three jars. Bram signs for it every month. Nobody in Hearthmere uses that much oil._

### Critique log

| Round | Objection                                                                                     | Resolution                                                                                                   |
| ----- | --------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| 1     | "The kindly mentor did it" is the first guess, and the culprit was not even on the suspect list (narrative). | He is on the board from chapter 1, convincingly cleared in chapter 4, and unmasked in chapter 5 by the Vigil's leader, with a fair trail. |
| 1     | The whodunit dies on a wiki on day one (game).                                                | Clues are seeded per player, and each season is a new case with a new culprit.                              |
| 1     | The player is a bystander at the climax, and the Ledger beat is dropped (narrative).          | The raid's mechanic is your own ledger count, returned as marks: you carry your share.                       |
| 1     | Wren is a passive victim (narrative).                                                         | In chapter 4 she joins the Choir on her own, because it stops the hurt.                                      |
| 1     | Chapter 5 stacks four reveals in one beat (narrative).                                         | The daughter in chapter 4, the founder in chapter 5, the lit Lantern in chapter 6.                           |
| 1     | The War of Colours is a blank (narrative); the factions come from nowhere and arrive too late (game). | The three orders are the war's heirs, joinable at 15, and the Vigil's turn into the Choir is a faction twist players live through. |
| 1     | "Aurel Wick" gives the game away; "Mendicants" means beggars (narrative).                     | Aurel Hollin; the Menders.                                                                                   |
| 1     | The global Endless Noon punishes every newcomer (game).                                        | The Noon is the chapter 7 personal phase, replayable as a memory.                                           |
| 1     | The bounty twist has no follow-through in play (game).                                         | Mend bounties from chapter 3, and a server pain meter fed by kills.                                          |
| 1     | The loot-based conflict is buried (game).                                                      | Stated: Lantern Night sets the server's corruption level, and each order profits differently.                |
| 1     | "The only being with no mark" breaks with thousands of player Cyborgs (game).                 | Cyborgs, plural, carry no marks.                                                                             |
| 2     | The culprit is handed over by Taper; the player deduces nothing (narrative).                  | The Lamp Code in chapter 1 draws his sigil. Players can accuse in chapters 4 and 5, and a right early accusation changes the scene. |
| 2     | Season 1's mystery still dies on a wiki; "new culprit among the suspects" recycles five people (both). | Accepted for season 1 and stated. Each season is a new case in a new town, run live as a server Accusation; Hearthmere's cast become allies. |
| 2     | Wren vanishes in Act III, so her chapter 7 act comes from nowhere (narrative).                | She is carried up Skyfell as the wick in chapter 6, doubts on the way, lights the Lantern, and burns at its heart in chapter 7. |
| 2     | Why would the founder rescue Wren from his own chapel, and who set the fire? (narrative)      | The chapel's zealot keeper burns it rather than give Wren up; he saves her because he needs the wick.        |
| 2     | Chapter 5's title lost its Ward (narrative).                                                   | Renamed The Colours' Graves.                                                                                |
| 2     | The ledger mechanic punishes the heaviest hunters (game).                                     | The tally shapes which marks you get and where, not how many.                                                |
| 2     | Bots can drive the pain meter; the Menders are the "make the game pay less" faction (game).   | A daily cap per account; Mend bounties pay more and give mend-only materials.                                |
| 2     | The Vigil-to-Penitents switch breaks the faction-change rules (game).                         | One faction with a self-chosen name, and one free change in chapter 5, written as an exception.              |
| 2     | The shade figure echoes a classic fantasy's hero chasing his own shadow (narrative).          | Kept: it is the world's shade, not the hero's own, and it hunts the Ledger's top names.                      |

---

## Premise C: The Rule

**Logline.** Past the edge of the map lies the Drafting, a world of ruled blueprints, and its empire has decided that
Brushwild's wobbly hand-drawn lines are an error to be corrected. Their surveyors are already here, and they arrived on
roads a Brushwild hero opened for them a hundred winters ago.

**Tone and genre.** Epic war and frontier sci-fantasy with warmth and jokes: a big, sunny adventure with a
fish-out-of-water ally and battles on a map that changes. It is deliberately different from A and B: no school, no
corruption, an enemy you can talk to. The reference's Cyborg, with skills named Attention Beam, Gradient Descent and
Scaling Law, is already a joke about machines that learn. Here the Cyborgs are the emotional centre.

**What it is about.** Fear of being lost. The Rule is what happens when someone frightened of an endless world tries to
finish it, and the saga asks whether safety is worth never growing again. Both sides have a point, which is why
players can stand on either.

### World and regions

**The Drafting** is a finished world: cyan lines on dark paper, measured to a hair, every circle perfect. Because it is
finished, nothing new can be drawn in it, and it is cracking. The Rule finished it long ago, afraid of an edge
nobody could see past. Its engineers planted survey markers along the Margin to study worlds that still grow, hoping
to transplant that growth home. The markers lay dormant until somebody lit one from the Brushwild side.

The Rule is split, though most of Brushwild does not know it yet. The **engineers** want Brushwild's growth to save
the Drafting. The **Straightedge**, Marshal Vantage's loyalists, want Brushwild finished as well.

Rule country is a new biome: Brushwild ground overwritten with a grid, trees cut into clean prisms, beasts frozen as
labelled diagrams. Rule soldiers telegraph their blows as perfect cyan geometry, where Brushwild creatures use mustard
hatching. Players learn to read the two styles apart.

| Ring | Countries                     | Role                                                                                       |
| ---- | ----------------------------- | ------------------------------------------------------------------------------------------ |
| 0    | Hearthmere                    | Hub. Never besieged itself.                                                                |
| 1    | Larkmeadow                    | The first straight line.                                                                   |
| 2    | Strawmere, Roseheath          | The first ruled country: wheat fields cut into a grid; the first war sites.                |
| 3    | Skyfell and the Bastion       | The old Emberwrights' observatory, and the Bastion, the wall that guards Hearthmere's roads. |
| 4    | Saltreach, Cinderfell         | The front: Rule fortresses and freehand camps.                                             |
| 5    | The Drafting (new)            | Past the Margin, a blueprint world.                                                        |
| 6    | The Vanishing Point (new)     | Where every line in the Drafting meets. Raid country.                                      |
| 7    | Deepfir, Hoarwood, Reedmarsh, Capwood, Silverbirch, Amberwood, Petalwood | Levels 80 to 99: the crooked new Drafting grows into them. |

### Central mystery and hook

**The question:** _Why does a perfect world want a crooked one, and who let them in?_

**The hook.** A perfectly straight furrow cuts across Larkmeadow, slicing trees clean in half; a Sproutling in its path
is frozen as a labelled diagram. At the end of the line a Cyborg lies in the grass, smoking. He says: _"They have
surveyed you. You have nine days."_

### Chapters (eight chapters in four acts)

**Act I: Nine Days** (levels 1 to 15)

1. **A Straight Line in Larkmeadow.** The furrow, the frozen beasts, and Thariq, a Cyborg deserter, wounded. Your first
   Rule Surveyors: thin, polite, carrying set-squares. Hob, a Larkmeadow shepherd, takes you both in.
   _Cliffhanger:_ when you light the waystone to carry Thariq home, it turns cyan and speaks in the Rule's voice.
2. **Survey Markers** (around Hearthmere). The waystones were not built by Brushwild. The Rule planted them, and every
   one a hero lit sent home a survey. You take them back one by one, while Thariq learns what jokes are.
   _Cliffhanger:_ the ninth day dawns. Strawmere is ruled overnight.

**Act II: The Ruled Country** (levels 15 to 35)

3. **The Ruled Country** (Strawmere, Roseheath). Wheat in perfect rows. Ruled people can see only what has a label:
   a farmer looks straight through her own unlabelled child. Freeing a country means _redrawing_ it by hand: on foot,
   by fighting, and by carrying colour back. Hob was in Strawmere when it was ruled. You free the country; you cannot
   free all of him. For the rest of the saga he carries a notebook and labels things so that he can see them. At level
   15 you choose how to fight the Rule. The **Freehand** fight and redraw. Lord-Cartographer Fennick's **Market League**
   bargain, smuggle and buy time. Both fight the same enemy by different means, so the main story is the same for
   both, with different objectives in its fights.
   _Cliffhanger:_ Fennick shows you a Rule document a hundred winters old: the first survey ever sent from Brushwild,
   signed by a Brushwild hand.
4. **Skyfell Observatory.** The Starglass shows the Drafting from the outside: cracking, finished, dying. Thariq admits
   he was built to learn hand-drawing so the Rule could copy it, and that he learned to love it instead. He asks you to
   teach him one imperfect thing, and you pick a Freehand skill for him. It is your choice, and it matters later.
   _Cliffhanger:_ the Rule takes Thariq back and rewrites him. He returns as the Rule's champion, with the Cyborg's full
   kit (level-synced to your band).

**Act III: The Bastion** (levels 35 to 60)

5. **The Siege of the Bastion** (Skyfell and the Bastion, a recurring phased event). The Rule throws everything at the
   wall that guards Hearthmere's roads: walls to hold, wild waystones to cut, siege engines that draw perfect circles of
   fire. Freehand objectives hold the wall; League objectives run supplies through Rule lines and stall the engines at
   the parley table. One siege, two ways to win it.
   _Cliffhanger:_ the wall holds. Marshal Vantage takes off her helmet, and Bram knows her face. She was a Brushwild
   Strider who walked past the edge of the map a hundred winters ago, found a dormant Rule marker in the Margin, and lit
   it: the first waystone. Hers was the hand that signed the first survey. Her boots are the Boots of the Long Road.
6. **Past the Margin** (the Drafting). You cross into the Drafting to free Thariq. Nothing you do reaches him, until the
   rewrite hits the one skill you taught him in chapter 4. It was never in the Rule's specification, so the rewrite
   cannot delete it, and he finds his way back along it.
   _Cliffhanger:_ every line in the Drafting points to one place, the Vanishing Point, and it is moving toward
   Brushwild.

**Act IV: The Vanishing Point** (levels 60 to 80; raid)

7. **The Vanishing Point** (raid). The truth about Vantage: she walked the Long Walk until she was lost, so lost that
   she lit a stranger's marker just to see a straight line. The Rule took her in, and she rose because she knew
   Brushwild. She turned the engineers' rescue plan into her own: finish Brushwild too, so that nobody is ever lost again,
   though finishing is what is killing the Drafting. The fight breaks perspective itself, and the
   League's players can choose to talk her down at the last phase instead of breaking her.
   _Cliffhanger:_ with the Vanishing Point broken, the Drafting grows, crookedly, for the first time. Its first new
   drawing is a road, and someone is walking it toward Brushwild.
8. **Freehand** (season close). A treaty with the engineers opens the border. Rule refugees settle in a new quarter of
   Hearthmere. Hob teaches their children the names of things, and they teach him to see the ones that have none. But
   the Straightedge refuse the treaty, and the Rule's civil war, fought in the crooked new Drafting (80 to 99), is next
   season's front. Players can recruit defectors from either side.

### Main cast

- **Marshal Vantage.** The antagonist: precise, tired, honourable, and Brushwild's own. The lost Strider who lit the
  first waystone and wants to finish her home out of fear. Her line: _"Every road you walk is one more place to be lost. I am drawing
  you a world with an end."_
- **Thariq.** The first Cyborg deserter, built to copy freehand, who fell in love with it. Funny, literal, kind. Player
  Cyborgs are his batch: the deserters who followed him.
- **Lord-Cartographer Fennick.** The League's leader: sure he is the only adult in the room, and sometimes he is.
- **Hob.** A Larkmeadow shepherd, ruled in chapter 3, never fully restored. The saga's real loss.
- **Bram** (warden). He knew Vantage as a girl. His grief carries chapters 5 to 7.
- **The Surveyor Choir.** Nameless Rule officers who speak only in measurements, as a running joke, until one of them
  learns to say "I think". That one, **Ninety**, becomes a companion who grows across seasons.

### How the classes fit

- **Warden.** The shield line. Wardens hold the Bastion's walls and the front, and their thread is about holding a line
  that the enemy can measure perfectly but cannot move.
- **Emberwright.** Fire never burns in a straight line. Emberwright magic is the one force the Rule cannot predict, which
  makes them its top targets. Their thread reopens the Skyfell observatory.
- **Strider.** Who keeps the roads, and the roads were taken. Striders find the crooked paths that Rule maps do not show.
  Vantage was one of them, and the Strider thread is her trail, from the Long Walk to the Margin.
- **Cyborg.** Thariq's batch: finished designs, which is why they arrive at level 99. Their path (Freehand) is learning
  imperfect skills the Rule never specified, instead of levels. The Rule sends **recall broadcasts** to its deserters,
  and each one is a personal choice to defy.

### PK and factions

- **Why players fight.** The Rule is everyone's enemy in PvE. Brushwild is divided over how to survive it, and both
  sides have a real case. There are two factions, so the war never becomes two against one:

  | Faction               | Creed                                 | What it offers                                                                        |
  | --------------------- | ------------------------------------- | ------------------------------------------------------------------------------------- |
  | **The Freehand**      | "Draw crooked, draw free."            | Redraws countries: richer, wilder land, better drops, more danger, and colour-only crafting. |
  | **The Market League** | "Straight roads, safe roads."         | Free waystone travel between League countries, lower tax at the Exchange, and blueprint gear from Rule trade. The Rule honours League trade treaties, so League posts are spared Survey Drops, but Straightedge raiders ignore treaties. |

  **Margin Walkers** are not a faction but an explorers' society open to both: they scout and chart new cells.
- **Modes in lore.** Peace = "civilian". Party = "crew". Faction = "colours". Free-kill = "off the map": each unjust kill
  stacks **True Aim**, which straightens your shots and your outline and raises the damage you take.
- **Red names are "out of true".** The public **Survey of Renegades** lists every red name, with the bounties players
  have posted on them: the best red-name hunting loop of the three. Guards are town militia. Jail is the comic **Survey
  Office**, where a Surveyor re-educates you with forms until it learns something from you. Outlaw camps are **Off-Map
  Camps**.
- **Vendetta** is a **Writ**: a sealed order naming one target.
- **Wars.** Front countries flip weekly by what players do there: wild waystones, redrawing, escorting colour. Only wild
  waystones are contested, and losing one costs the travel bonus there, never a town's waystone. Guild outposts hold
  their country while their guild keeps them supplied. Supplies come by cargo run, so robbing a convoy starves an
  outpost. **Straightedge invasions** force truce windows in which both factions must hold the line together. A ranked
  bounty-hunters' society works the Survey of Renegades.

### Voice sample

> _The Surveyor bows, exactly ninety degrees. "Your tree," it says, "is four degrees out of true. We will fix it. You
> will not feel a thing." You will. So will the tree._

### Critique log

| Round | Objection                                                                                     | Resolution                                                                                                   |
| ----- | --------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| 1     | Order against freehand creativity echoes a well-known toy-brick film; "people who walk only in straight lines" echoes a classic children's novel; a child's drawing restoring a machine is a stock beat (narrative). | Thariq restores himself through a skill the player chose for him. The core becomes Vantage's tragedy: finishing a world out of fear, and the Rule's case is made sympathetic. The family resemblance remains: see round 2. |
| 1     | Vantage's motive contradicts the Rule's (narrative).                                          | She finished the Drafting, which is why it is dying, and she is about to do the same to her home.            |
| 1     | "Who let them in" is spent on a minor collaborator in chapter 3 (narrative).                  | Vantage signed the first survey and lit the first waystone, revealed at the siege.                           |
| 1     | No loss before chapter 4 (narrative).                                                         | Hob is ruled in chapter 3 and never fully restored.                                                          |
| 1     | The League is the side the plot calls wrong, so it will be empty (game).                      | Real benefits (safe travel, no night spawns) and a real case; the League can talk Vantage down in the raid.  |
| 1     | Siege in the hub brings level-35 combat to level-1 players (game).                            | The siege is at the Bastion, a recurring phased event.                                                       |
| 1     | Waystones are travel, safe zones and objectives at once (game).                                | Only wild waystones are contested; town waystones are always safe.                                           |
| 1     | Neutral Margin Walkers in a three-way war are gank food (game).                                | Two factions; the Margin Walkers are a society open to both.                                                 |
| 1     | The war is won at season close, so season 2 has nothing to fight (game).                      | The Straightedge refuse the treaty; the crooked new Drafting is the next front.                              |
| 1     | Generic ch.7 cliffhanger (narrative).                                                          | The new Drafting's first drawing is a road, and someone is walking it.                                       |
| 2     | Circular timeline: the Rule planted the waystones, yet only exists because Vantage finished it; one lost Strider finishing a world is implausible (narrative). | The Rule finished the Drafting long before her. She lit a dormant marker, rose in the Rule, and turned the engineers' rescue plan into her plan to finish Brushwild. |
| 2     | The engineers' goal and Vantage's never meet (narrative).                                     | The Rule is split into engineers and Straightedge. The treaty is with the engineers, and the civil war is season 2. |
| 2     | "People who walk only in straight lines" still echoes a classic children's novel (narrative). | Ruled people see only what has a label; Hob carries a notebook.                                              |
| 2     | Thariq rewritten as the enemy's champion and freed by a fragment the rewrite missed is a familiar comic-film arc (narrative). | Accepted and noted; the fragment is a skill the player chose, which makes it the player's beat.              |
| 2     | League players would play a story that fights their own faction (game).                       | The Rule is a common PvE enemy; the factions differ in method, and shared beats give each faction its own objectives. |
| 2     | League perks are overtuned (game).                                                            | Travel within League countries and lower tax only; no "no night spawns". The Freehand get colour-only crafting. |

---

## Quest types

The saga uses these kinds of quest. Each one reuses systems the reference already has where it can: bounties (cull,
gather, slay an elder, scout, delve), dungeons, waystones, standing stones, beacons, caches, the Long Walk, night, and
dropped glint.

| Type                          | What it is                                                                          | Built on                                        |
| ----------------------------- | ----------------------------------------------------------------------------------- | ----------------------------------------------- |
| **Main story**                | The chapter spine. Gated by level and ring. Its climax runs in an instance.         | New story site kinds, instanced zones           |
| **Side quest**                | A one-off story in a place, usually a few steps long.                               | Existing sites (farm, camp, shrine, ruin)       |
| **NPC chain**                 | A character's arc over several chapters.                                            | Townsfolk, the journal                          |
| **Exploration and discovery** | Find a place, read it, learn something. Rewards knowledge as well as loot.          | Scout bounties, the Long Walk, beacons          |
| **Hunt or bounty**            | Kill or gather. The board, plus named story elders.                                 | Cull, gather and elder bounties                 |
| **Escort**                    | Keep someone (or something) alive across a route.                                   | Roads, telegraphed attacks                      |
| **Puzzle**                    | A riddle in the world, solved with a mechanic rather than with damage. Seeded per player. | Standing stones, light and night, skills  |
| **Co-op and raid**            | A party dungeon (4) or a raid (8 or more) with mechanics for several players.       | Delve dungeons, Inkbound bosses with phases     |
| **World event**               | Timed or triggered, open to everyone nearby, changes the shared world.              | Shards, night, server-wide counters             |
| **Daily**                     | Small, repeatable, story-flavoured. Keeps the world moving between chapters.        | Bounty board refresh                            |
| **Faction war**               | PvP objectives for a faction: hold, take, siege. Weekly results change the map.     | PK modes, territory                             |
| **World boss**                | A timed boss in the open world, with open PK around it: cooperate to kill it, fight over the loot. | World events, PK modes              |
| **Cargo run**                 | Carry valuable cargo across country; other players may rob it.                      | Escort, PK modes                                |
| **Treasure map**              | A map piece from a drop points to a dig site; the dig draws a guardian, and rivals.  | Caches, drops                                   |
| **Faction task**              | Courier and assassination orders from your faction, against other players.          | Faction mode, vendetta                          |

**One example of each, per premise:**

| Type          | A: Pentimento                                                                                       | B: The Part That Hurts                                                                                   | C: The Rule                                                                                                   |
| ------------- | --------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| Main          | _The Winter Studio_: find the Hand's studio in Hoarwood and the unfinished Ysolde on the easel.      | _The Warden's Ledger_: confront Bram, then find the ledger on the bounty board.                          | _Survey Markers_: retake Hearthmere's waystone from the Rule, before its next survey is sent home.            |
| Side          | _The Swept Step_: who keeps sweeping the step of a doorway with no house?                           | _Odette's Cabinet_: open the alchemist's locked cabinet, and find love letters, not poison.              | _Four Degrees_: a farmer begs you to save one tree the Surveyors want to straighten.                          |
| NPC chain     | _Odette, Fading_: four steps, one per chapter, to keep her drawn.                                   | _Wren's Mark_: teach Wren to live with her mark, one lesson per chapter.                                 | _Hob's Labels_: help the ruled shepherd see one unlabelled thing each chapter.                                |
| Exploration   | _Ghost Roads_: walk a First-Draft road that is only visible at dusk, and map it.                    | _The Ranger's Trail_: follow the missing Strider's journal entries to each farm.                         | _Crooked Paths_: find the five routes no Rule map shows.                                                      |
| Hunt / bounty | _Blots_: cull Inkbound blots spilling from an overdrawn ruin.                                       | _The Choir's Elder_: slay the Choir-cut elder in a ruin before it is harvested (or Mend it).             | _Protractor_: hunt the Rule officer whose siege circles burn Saltreach.                                       |
| Escort        | _Corvin's Walk_: take the Erased Herald across Larkmeadow before his lines rub away in the sun.     | _The Last Lamp_: carry a lit lamp from Hearthmere to a farm on a Lamps Out night.                        | _Colour Run_: escort a cart of coloured pencils into ruled Strawmere.                                         |
| Puzzle        | _Heat Writing_: warm a wall with fire to show its hidden text, then put the words in order.         | _The Lamp Code_: relight Hearthmere's lamps in the order the Lamplighter always uses, to see what it spells. | _Out of True_: line up a blueprint vault's mirrors so the cyan beam opens the door.                        |
| Co-op / raid  | _The Gutter_ (raid): hold the Pumice while one player per party draws Ysolde's hands.               | _Lantern Hunt_ (party): raid a Choir chapel with one candle that must stay alight.                       | _The Vanishing Point_ (raid): fight Marshal Vantage as perspective itself bends.                              |
| World event   | _Spillover_: a Spill outgrows its cell and ink floods the country until enough players close it.    | _Lamps Out_: a town's lamps die, and everyone nearby defends it until dawn.                              | _Survey Drop_: a Rule tower lands; take it down before it rules the ground around it.                         |
| Daily         | _Re-ink_: redraw three faded cells near Hearthmere for Pell.                                        | _Mend Three_: soothe three marked beasts (from chapter 3).                                               | _Redraw_: hand-redraw a ruled cell near the front.                                                            |
| Faction war   | _The Hanging_: hold an overdrawn country's three standing stones for your Studio.                   | _Lantern Night_: hold a country's lantern posts until dawn.                                              | _The Front_: take a front country's wild waystones for your faction.                                          |
| World boss    | _The Inkwell_: a giant Inkbound wells up every few hours in a Spill-heavy country.                  | _The Old Hurt_: a beast carrying the war's oldest mark wakes on Hoarwood's battlefield.                  | _The Compass_: a Rule walker that draws perfect circles of fire strides across Saltreach.                     |
| Cargo run     | _Ink Barrels_: haul raw ink from a closed Spill to the Atelier; it fetches a price at the Exhibition. | _Oil Run_: carry lamp oil to your order's posts before Lantern Night.                                  | _Blueprint Cores_: smuggle salvaged Rule cores from the front to the Exchange.                                |
| Treasure map  | _Torn Folio_: a page of the Hand's sketchbook marks where he buried a drawing.                      | _The Ranger's Cache_: the missing Strider buried supplies; her journal is the map.                       | _Survey Sheet_: a stolen Rule survey shows where something was measured and hidden.                           |
| Faction task  | _Critique Notice_: deliver a Studio's challenge to a rival Studio's champion and survive the reply. | _Snuff Order_: put out an enemy order's lantern post, and its keeper.                                    | _Writ of Removal_: hunt a named enemy officer, a player, on the front.                                        |

## How this was reviewed

The owner asked for two independent critic agents with different lenses to attack the draft over at least two rounds.
Both critics were opus subagents. Each was given the draft only, not the author's reasoning.

- **Narrative critic:** theme and meaning, motivation, antagonist depth, pacing, cliffhangers, originality (echoes of
  known works, including the two inspirations), and whether players will keep going.
- **Game and MMO critic:** whether the story plays: quest variety, why players cooperate and fight, red-name lore, a
  shared persistent world and late joiners, replay and endgame, pacing against levels, the economy loop, the level-99
  Cyborg, and production cost.

Round 1 objections and their resolutions are in each premise's critique log. Round 1 also changed the shared frames:

- Just and unjust kills are now defined.
- Red-name penalties no longer stack into a death spiral: outlaw camps, and drop rules.
- Safe waystones and contested waystones are separated.
- Factions are chosen at level 15 by a story choice, with underdog bonuses.
- Guilds and factions hold ground at two scales.
- World state has three layers: server, personal phase, memories.
- 80 to 99 gets its own ring.
- Quiet AFK spots pay experience only.
- Glint faucets are named.
- New quest types: world bosses, cargo runs, treasure maps and faction tasks.
- Puzzles are seeded per player.
- The Cyborg is an account unlock with a level-sync rule.

Round 2 is recorded below.

### Round 2

Both critics read the revised draft against their round-1 objections. Most of those objections were resolved. The
new problems they found, and the fixes, are in each premise's critique log. Both critics now rank the premises the
same way: **A, then B, then C**. The narrative critic moved A up because its reveals now reframe the story and its
finale is a drawing, not a kill. The game critic keeps A as the best skeleton and calls B's pain meter the best
server-wide system in the document.

Round 2 changes to the shared frames:

- Peace-mode heroes cannot be attacked. Standing on a war site, carrying cargo or holding world-boss loot flags you
  hostile.
- The free-kill buffs grow only from unjust kills and raise the damage you take.
- War sites level-sync to their band.
- PK points do not fade in towns or quiet spots.
- Bounty payouts are taxed, and a red name's own party and guild cannot collect them.
- A vendetta is limited to once per target per week.
- Underdog bonuses pay war rewards and glint, never experience.
- A binding rule is set.
- Guild sieges have a schedule and a reward.
- Quiet spots have a daily allowance per account and stop at the middle of their band.
- Glint caps are per account.
- The Cyborg level-syncs everywhere, and his thread is his own arc after the unlock.

Still open, for the full design: content for levels 80 to 99 beyond the plan in each premise, and production cost,
which neither critic thinks the revision changed. The narrative critic was launched as the owner's requested
independent critic after one sanctioned retry. Both critics were independent of the author's reasoning in both
rounds.

## Open questions for the owner

1. **Which premise?** After two rounds both critics rank A first, B second and C third. A mix is possible: for example
   B's pain meter and Ledger inside A, or A's world physics (Wayfarers grow the world as they walk) as background lore
   in B. A and B both hide a secret in the hero's teacher; a mix keeps that in only one of them.
2. **The level-99 Cyborg.** The proposal here is an account unlock after chapter 8, level-sync in story and PvP, and
   sideways progression. The alternative is to start him at level 1 and drop the reference's joke.
3. **Story length and cadence.** Eight chapters as one season, or chapters released monthly with world events between
   them?
4. **Choices.** Do players' choices change the world (for example, the server-wide state of a country), or only the
   player's own story? The factions already change the world through war; story choices are personal in this draft.
5. **Content rating.** Premise B touches grief and a child who chooses a cult because it stops her pain. It is written
   for a general audience, but the tone needs a decision.
6. **Production cost.** C needs the most new art (a biome, a creature family, siege engines); A needs a ghost-line
   overlay and a second look per overdrawn country; B mostly needs lighting states.
