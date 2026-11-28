# Class threads

Each class has five class chapters (`kind: chain`, ids `c.<class>.<n>.<slug>`), the saga's
[class threads](../saga.md#class-threads) written out as quests. Chapters open after Terms 2, 4, 6 and 7 and in the
Dog-Ears; each is two to four steps, given by the class master in the Atelier (Master Oswin Hale for Wardens, Master
Brannagh Coale for Emberwrights, Master Tib Farrow for Striders) and played mostly in places the main quest already
visits. Requirement on every step: `class_is(<class>)`. Reward per chapter 0.3–0.6 L at its level, and the class's
story unique at its payoff step. The Cyborg (later, owner answer 1) has no chapters at launch; its thread
(**Marginalia**) is designed with the class.

Other classes see the same places without the class lines: the main quest's text never needs a class chapter, and a
class line is always one more line, never a different outcome (one exception, cosmetic: who stands where in the
Gutter's personal variants, [main-act-4.md](main-act-4.md#term-8-the-gutter-70-the-capstone)).

| Chapter | Opens after | Level | Warden                              | Emberwright                              | Strider                                         |
| ------- | ----------- | ----- | ----------------------------------- | ---------------------------------------- | ----------------------------------------------- |
| 1       | Term 2      | 10    | `c.warden.1.the_oath`               | `c.emberwright.1.hidden_ink`             | `c.strider.1.the_long_walk`                     |
| 2       | Term 4      | 25    | `c.warden.2.sir_brannoc`            | `c.emberwright.2.the_cold_stove` (35)    | `c.strider.2.aldos_road`                        |
| 3       | Term 6      | 45    | `c.warden.3.the_bridge`             | `c.emberwright.3.the_kilns`              | `c.strider.3.pip`                               |
| 4       | Term 7      | 70    | `c.warden.4.hearthkeepers_ward` ★   | `c.emberwright.4.the_ashen_staff` ★      | `c.strider.4.the_margin`                        |
| 5       | Dog-Ears    | D3–D4 | `c.warden.5.the_last_door` (D4, 99) | `c.emberwright.5.the_old_fires` (D4, 97) | `c.strider.5.boots_of_the_long_road` (D3, 88) ★ |

★ the class's story unique. Chapter 4 opens at the end of Term 7 and is finished in the Gutter (`m8.02`); chapter 5
needs the Dog-Ear's main chain up to its town.

---

## Warden

**The hearth's shield (Resolve).** The oath is older than Hearthmere: Ysolde's First-Draft knights swore it. Hale
teaches it as a tradition; the Warden learns it is a promise to a particular person, and earns its last line.

| Id                              | Level | Steps                                                                                                                                                      | Reward                                                  |
| ------------------------------- | ----- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| `c.warden.1.the_oath`           | 10    | Hale's yard: hold the training door against three waves of practice dummies (`defend`, 90 s); say the oath                                                 | 0.3L, _Oath-Sworn_ shield cosmetic                      |
| `c.warden.2.sir_brannoc`        | 25    | in `m4.10`: Brannoc's full oath at his death (class line); take his door-ward to Hale; Hale cannot read the rust                                           | 0.4L, _Brannoc's Door-Ward_ (rare off-hand)             |
| `c.warden.3.the_bridge`         | 45    | the Ashfall bridge Dunstan held: stand on it at dawn; bring Hale the notes (completes `n.bunk.05.hale_reads`)                                              | 0.4L                                                    |
| `c.warden.4.hearthkeepers_ward` | 70    | the Ward over Hearthmere's door is First-Draft; take it down (`interact` obj.door, Hale's leave); carry it into the Gutter and hang it on the fold's mouth | 0.5L, ★ **Hearthkeeper's Ward** (`unique.hearthkeeper`) |
| `c.warden.5.the_last_door`      | 99    | in `md4.06.the_masters_piece`: stand at the last fold's door while Ysolde takes the corner (`defend` in the Master's Piece's pre-phase)                    | 0.6L, title _the Door Kept_                             |

Hollis's line in `m7.12` is the Warden's mid-thread beat ([main-act-4.md](main-act-4.md#m712-the-knight-who-wanted-to-see)): _"I keep the door. Hers.
I never asked her if she wanted it kept."_

```yaml
- id: c.warden.2.sir_brannoc
  kind: chain
  level: 25
  giver: npc.oswin_hale
  requires: class_is(warden) & quest_state(m4.10.sir_brannoc, done)
  stages:
    - id: the_ward
      objectives: [Deliver it.brannocs_door_ward → npc.oswin_hale]
      on_complete: [set_flag(f.warden_brannoc)]
  rewards: { xp: 0.40L, glint: 220, items: [it.brannocs_door_ward] }
  dialogue: d.c.warden.2
```

```text
d.m4.10.warden (Sir Brannoc, on one knee in the doorway he kept; class line, Wardens only)
  last    BRANNOC    (He looks at your shield, not at you.) You hold it like we did. Who taught you? (He does not
                     wait.) I keep the door. (A breath.) Hers. (He holds out a door-ward, rusted to a lump.) She
                     never came back through it. Somebody should keep it anyway.

d.c.warden.2 (Master Hale, turning the door-ward over in the yard)
  start   HALE       I can't read it. It's rusted through. (He keeps looking.) "Hers." He said "hers"?
    c1 "He said it was a promise to someone." → someone
    c2 "Whose door was it?" → whose
  someone HALE       I teach it as a tradition. Forty years. (He hands it back.) You'd better keep it. I'd only put
                     it on a shelf.
  whose   HALE       I don't know. I'm starting to think I was supposed to.
```

```text
d.c.warden.5 (the last fold; Ysolde takes the corner; the Warden at the door)
  start   YSOLDE     You're standing in my door.
    c1 "I keep the door." → oath
  oath    YSOLDE     Whose?
    c1 "Yours. Until you can keep it yourself." → last
  last    YSOLDE     (She holds the corner. Her hands do not shake.) Then you can stop now. (She smiles.) Thank you
                     for not asking.
```

---

## Emberwright

**Keeper of the old fires (Focus).** Heat brings out ghost-lines as it brings out hidden ink: Emberwrights read the
buried world best. The thread follows the last fires of the First Draft and ends with Aldo's candle relighting
Hearthmere's hearth.

| Id                                | Level | Steps                                                                                                                                                                                                   | Reward                                                                                                  |
| --------------------------------- | ----- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| `c.emberwright.1.hidden_ink`      | 10    | Coale's lemon-juice letter (`interact` with a held flame); it is a recipe for scones; bake them (`deliver` to Marl)                                                                                     | 0.3L, _Scorch-Marked Gloves_ cosmetic                                                                   |
| `c.emberwright.2.the_cold_stove`  | 35    | after `m5.10`: the Winter Studio's stove: relight it (a run of the Winter Studio, carrying a coal from Hearthmere's hearth); read the unsent letters (one per week after)                                | 0.4L, the letters (a journal set)                                                                       |
| `c.emberwright.3.the_kilns`       | 45    | Kilnside (`m6.06`): listen to five kilns (`interact` ×5, `discover`); two are First-Draft and dying; coal from the Kiln Vaults' Firing feeds the oldest                                                 | 0.4L, recipe _Kiln-Fired Ink_ (a Re-ink material)                                                       |
| `c.emberwright.4.the_ashen_staff` | 70    | take the Winter Studio's poker; carry it into the Gutter, where in phase three it lights the line Grisaille cannot draw                                                                                 | 0.5L, ★ **Ashen Staff** (`unique.ashenstaff`)                                                           |
| `c.emberwright.5.the_old_fires`   | 97    | in Silverbirch, after `md4.04.aldo`: the candle stub Aldo drew to keep warm in the fold; carry it lit across the Last Fold (`carry`, it goes out if the player sprints) and relight Hearthmere's hearth | 0.6L, title _Hearth-Lighter_, the hearth's flame turns First-Draft red for the server for a day (`cue`) |

```text
d.c.emberwright.2 (the Winter Studio, the stove lit; letters on the mantel warm into readability one by one)
  start   LETTER     Y. — Today I tried the left hand again. The thumb was right. The rest was not. I took it out. — G.
    c1 (Read the next.) → next
  next    LETTER     Y. — Today I did not try. I sat by this stove and was warm, and I hated that I was warm. — G.
    c1 (Read the next.) → last
  last    LETTER     Y. — If someone reads these, it is because the stove is lit, and if the stove is lit, someone
                     came in from the cold for you. Good. Good. — G.
```

`c.emberwright.2` unlocks the weekly letter: after it, each Winter Studio clear by an Emberwright shows one more letter
(52 letters, one year; text keys `dlg.winter_letters.<n>`).

---

## Strider

**Who keeps the roads (Breath).** The roads are the Hand's lines, and Striders walk them first. The thread follows
Aldo's road from the Lea's tide-flats to the Last Fold.

| Id                                   | Level | Steps                                                                                                                                                                                                    | Reward                                                 |
| ------------------------------------ | ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| `c.strider.1.the_long_walk`          | 10    | Tib Farrow: walk the ring-1 road loop without a waystone (`reach` ×6; [the Long Walk](side-and-exploration.md#the-long-walk))                                                                            | 0.3L, _Road-Dust Cloak_ cosmetic                       |
| `c.strider.2.aldos_road`             | 25    | in `m4.05.ghost_roads` at low tide: the extra footprints (class line); follow them (`reach` on a hidden path, `world_hour_in(tide_low_*)`) to a girl's ribbon in the sand                                | 0.4L, _Aldo's Ribbon_ (an amulet, rare)                |
| `c.strider.3.pip`                    | 45    | Pip Marrow, grey-shouldered, a trail guide since `m5.08`: learn three Scraper-free routes (`escort` reversed: Pip escorts the player, then the player leads him back); from here Pip joins Term 7 stages | 0.4L, a road-map item (marks Scraper-free routes)      |
| `c.strider.4.the_margin`             | 70    | walk Pip to the Margin (`escort`); go a few steps onto bare white past it (`reach` area.margin.bare); come back grey-booted                                                                              | 0.5L, _Boots of Nothing_ cosmetic (grey dust trail)    |
| `c.strider.5.boots_of_the_long_road` | 88    | in Capwood's fold: follow Aldo's circling footprints (`reach` ×8, a spiral) to his spare boots; later, in Silverbirch, walk out with Aldo first onto the new page's edge                                 | 0.6L, ★ **Boots of the Long Road** (`unique.wayboots`) |

```text
d.c.strider.4 (the Margin. Pip at the last stone; past it, white)
  start   PIP        That's it, then. (He looks at the white for a long time.) I thought it would be scarier.
    c1 "Want to go further?" → further
    c2 "You can say you saw the edge." → saw
  further PIP        No. You go. You're the one who walks. (He sits on the last stone.) Tell me what it's like.
          → back
  saw     PIP        I saw the edge. (He laughs.) I saw the edge! Nobody in Marrowby will believe me.
          → back
  back    PIP        (When you come back, he looks at your boots.) Grey. Like my shoulder. (He brushes them off,
                     carefully.) Don't tell anybody it doesn't come off.
```

```yaml
- id: c.strider.5.boots_of_the_long_road
  kind: chain
  level: 89
  giver: npc.tib_farrow
  requires: class_is(strider) & quest_state(md3.04.the_footprints, done)
  stages:
    - id: spiral
      objectives: [Reach area.capwood.fold_ring_1..8 ×8 !]
    - id: boots
      objectives: [Interact obj.chest @area.capwood.fold_centre]
      on_complete: [give_item(it.boots_of_the_long_road)]
    - id: first_steps
      requires: quest_state(md4.06.the_masters_piece, done)
      objectives: [Reach area.silverbirch.new_edge, Talk npc.aldo]
  rewards: { xp: 0.60L, glint: 3000 }
```

---

## Gaps

**P15 closed C1** (`carry.fragile`, broken by an evade) and **C3** (stage `requires`).

Class lines inside main-quest dialogue need nothing new: P1 has the `class_is` condition for `show_if`.

| #   | Gap                                                                      | Workaround                                   |
| --- | ------------------------------------------------------------------------ | -------------------------------------------- |
| C1  | `carry` that fails on sprint (the candle)                                | a `carry` objective flag `fragile`           |
| C2  | A server-wide cosmetic cue from one player's quest (the hearth's flame)  | an event `success_flag` with a 24 h duration |
| C3  | A chapter step that waits on a later main quest (Strider 5's last stage) | stage `requires`, as in the block above      |
