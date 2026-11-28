# NPC chains and personal threads

The chains that follow one person through the saga (`kind: chain`, ids `n.<chain>.<nn>.<slug>`). Each step is
offered where the main quest already takes the player, so a chain never needs a detour of more than one zone, and
every chain can be skipped without breaking the main quest. Steps give 0.1–0.3 L at their level; each chain ends in
a title, a cosmetic or a unique ([reward budget](README.md#reward-budget)).

| Chain                                                | Steps | Levels | Starts                           | Ends                       | End reward                                     |
| ---------------------------------------------------- | ----- | ------ | -------------------------------- | -------------------------- | ---------------------------------------------- |
| [Who Were You Drawn Over?](#who-were-you-drawn-over) | 8     | 1–70   | `m1.10` (the blot that speaks)   | `mg.02.the_one_under_you`  | _the Twice-Drawn_ or _the Rememberer_          |
| [Odette Fading](#odette-fading)                      | 8     | 22–70  | `m4.11` (the world change)       | after `mg.05`              | _Fixed_ title, Odette's Satchel (bag cosmetic) |
| [Linnet and Isel](#linnet-and-isel)                  | 7     | 15–70  | `m3.06` (Linnet's notebook)      | `mg.04.linnet_and_isel`    | _Second Line_ title, the goose (a pet)         |
| [The Empty Bunk](#the-empty-bunk)                    | 6     | 41–70  | `m6.08.the_blank_bunk`           | `mg.03.bunk_nine`          | Dunstan back, or his page                      |
| [Corvin's Announcements](#corvins-announcements)     | 4     | 35–70  | `m6.*` (the white flag)          | `mg.05` (he announces you) | _Announced_ title, a herald's tabard           |
| [Pell's First Page](#pells-first-page)               | 4     | 30–70  | `m6.11.pells_drawer`             | after `mg.05`              | a stash tab, _Kept_ title                      |
| [Tamsin's Iron](#tamsins-iron)                       | 3     | 20–50  | after the first +4               | Kilnside                   | Pot of Strong Tea recipe                       |
| [The Copy Room](#the-copy-room)                      | 5     | 20+    | the Copy Room or its public desk | any time in a season       | _the Hand's Copyist_ title                     |

**Text conventions** are [README.md](README.md#the-block-format): `{player_name}`, `{under_name}`, `{under_trade}`,
`{under_country}`, `{under_manner}` are template slots the client fills from the character and its seed.

---

## Who Were You Drawn Over?

Every Wayfarer is drawn over a First-Draft person, picked from a per-player seed (the tables are in the
[saga](../saga.md#who-were-you-drawn-over): name, trade, country, manner, three Memories). The chain is the player
learning who, one step per term, in places the story already goes. Guides can say _how_ to find each step, never
_what_ it says: the content is the seed's.

| #   | Id                         | Level | Where (term)                           | What the player learns       | How                                                                                                |
| --- | -------------------------- | ----- | -------------------------------------- | ---------------------------- | -------------------------------------------------------------------------------------------------- |
| 1   | `n.under.01.the_name`      | 8     | Hearthmere cellar (`m1.10`, Term 1)    | the name                     | the blot that speaks says it; auto-started                                                         |
| 2   | `n.under.02.the_trade`     | 10    | the Old Orchard (Term 2)               | the trade                    | a scrap from a blot of the trade's colour (`collect` 1, seeded drop)                               |
| 3   | `n.under.03.the_country`   | 14    | a standing stone of the Lea (Term 3)   | the country                  | `interact` the stone at night (`world_hour_in`), it shows a map with one place lit                 |
| 4   | `n.under.04.first_memory`  | 23    | Brinewick's walls at low tide (Term 4) | the first Memory             | a mural of the Memory among the town's; `interact` the seeded wall                                 |
| 5   | `n.under.05.second_memory` | 28    | Coldframe's glasshouses (Term 5)       | the second Memory            | a glasshouse fogged with the Memory; wipe the panes in the seed's order (`puzzle`, seeded `order`) |
| 6   | `n.under.06.their_face`    | 45    | the Atelier at Night (`m6.09`, Term 6) | their face                   | the back of the player's own sketch                                                                |
| 7   | `n.under.07.home`          | 50–64 | their country (Term 7)                 | the third Memory, their home | someone in the country remembers them (a seeded NPC row per country)                               |
| 8   | `mg.02.the_one_under_you`  | 70    | the Long Wall (Graduation)             | the choice                   | share the outline, or let them rest                                                                |

**Step 7 per country.** Each First-Draft country has a rememberer, so the seed's country picks one row:

| Country        | Zone (level)                               | Rememberer                                                            | Where they keep the memory                                                                                       |
| -------------- | ------------------------------------------ | --------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Umberlea       | the Orchards (50)                          | **Granny Wick**, who mends nets for the court                         | a mended thing of the under-figure's trade                                                                       |
| Sanguine March | the Muster's camp (54)                     | **Sergeant Ochre**, who called the knights' roll                      | the roll, with the name crossed out and written back                                                             |
| Bistrewood     | the Washes (58)                            | **Old Teasel**, a washerwoman of brown ink                            | a washed-out shirt with the name in the collar                                                                   |
| a Dog-Ear      | the Margin (67), then the Dog-Ear after 70 | **the Crease-Keeper**, a figure who came out of the fold for a moment | a pressed leaf from the fold; the home itself is an epilogue step `n.under.07b.home_in_the_fold` in that Dog-Ear |

A Dog-Ear under-figure still reaches the choice at 70: step 7 gives the third Memory at the Margin, and the home is
visited after Graduation (`n.under.07b`, 72–92 by corner).

**The debuff.** A Scraper's lift or a death in a Spill scrapes a little of the player's outline (a cosmetic that
fades in an hour) and shows one more line of the under-figure's journal: 60 lines per manner, never repeated until
all are seen.

```yaml
- id: n.under.03.the_country
  kind: chain
  level: 14
  giver: auto(quest_state(n.under.02.the_trade, done) & in_area(area.lea.standing_stones))
  stages:
    - id: night
      objectives: [Interact obj.standing_stone @area.lea.standing_stones !]
      on_enter: [mark_map(area.lea.standing_stones)]
      # the stone only answers at night: the objective's area is lit by world_hour_in(20, 4)
      on_complete: [play_cue(cue.under_country), set_flag(f.under_country_known)]
  rewards: { xp: 0.15L, glint: 60 }
  dialogue: d.n.under.03
```

```text
d.n.under.03 (the standing stone, at night; its voice is the under-figure's, in their manner)
  start   STONE      (The stone's lichen moves into a map. One place on it is lit, far away, beyond the edge of the
                     map the player knows.) {under_manner:counts} One. One place. One, and it's mine.
    c1 "Where is that?" → where
    c2 (Touch the lit place.) → touch
  where   STONE      {under_country}. You'll know it when you get there. It'll smell of {under_country.smell}.
  touch   STONE      Warm. It used to be warm.
```

The manner slot `{under_manner:counts}` picks the line's version for each of the twelve manners (the template slot
of `mg.02`); the version shown is the "counts things" manner.

---

## Odette Fading

**Terms 4–7 and Graduation.** Odette is Erased: Ysolde's apothecary in the First Draft, the only First-Draft person the
Hand redrew into the second, because she begged him to let her keep an eye on the girl. From the Act II world change
her outline tracks the server's open Spills ([Odette's Clock](events.md#odettes-clock)); this chain is the personal
side: the player finds out what she is, gathers a **Fixative** from a First-Draft recipe to hold her outline, and
carries a letter she has been writing for a hundred winters.

| #   | Id                                 | Level | Where                  | What                                                                                                          | Reward                                       |
| --- | ---------------------------------- | ----- | ---------------------- | ------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| 1   | `n.odette.01.thin_at_the_edges`    | 22    | Hearthmere             | after `m4.11`: her outline is thin; she laughs it off. Bring sea-lavender from the Strand (`collect` 5)       | 0.15L, a tonic                               |
| 2   | `n.odette.02.the_recipe`           | 26    | Hob's Halt (Firstsnow) | `m5.01`: she gives the player a recipe in a hand nobody writes any more (First-Draft script); Hob reads it    | 0.10L                                        |
| 3   | `n.odette.03.fixative`             | 28    | Coldframe              | frost-gum from the glasshouses (`collect` 6, elites), brewed at her counter: the first Fixative               | 0.20L, **Fixative recipe** (the ward scroll) |
| 4   | `n.odette.04.what_is_in_the_amber` | 37    | the Amber              | a resin tree with a locket caught in it; break it free (`interact`, a defend while it cracks)                 | 0.20L                                        |
| 5   | `n.odette.05.the_apothecary`       | 49    | Umber Cross            | her old shop in the First-Draft town, kept by the Erased; they remember her. She cannot come (she would fade) | 0.20L, her shop's sign (housing cosmetic)    |
| 6   | `n.odette.06.the_confession`       | 52    | Hearthmere, at night   | she tells the player who redrew her, and that she remembers Ysolde as a child                                 | 0.15L                                        |
| 7   | `n.odette.07.a_letter`             | 62    | Last Light             | she gives the player a letter "for the girl"; it is carried to the Gutter and given after                     | 0.20L                                        |
| 8   | `n.odette.08.fixed`                | 70    | Hearthmere             | after Graduation: her outline holds. She visits Ysolde. The player sees them talk, from across the plaza      | 0.20L, title _Fixed_, Odette's Satchel       |

```text
d.n.odette.06 (Odette, in her shop after closing; she has a cup she is not drinking)
  start   ODETTE     Sit down, love. No, there. Where I can see you. (A pause.) You've been to Umber Cross. They
                     remembered me. Of course they did. I made their cough drops for thirty years.
    c1 "You're Erased." → erased
    c2 "Who redrew you?" → who [if flag(f.margin_stance_seen) | quest_state(m7.04.the_heralds_rolls, done)]
  erased  ODETTE     I was. Then I begged. (She looks at the cup.) He's a soft man, the Hand. Soft men do terrible
                     things to stop feeling soft. But he did this one kind thing, and he did it for me.
    → who
  who     ODETTE     Grisaille. He let me keep an eye on her. On the girl. (She smiles.) Ysolde used to steal
                     liquorice off my counter and put it back when she was caught, one piece at a time, because she
                     couldn't close her hand to hold them all. I never told her I knew. I never told her a lot of
                     things. {set_flag(f.odette_confessed)}
    c1 "Will you tell her now?" → now
    c2 "Does Grisaille know you remember?" → know
  now     ODETTE     Not yet. When she can hold a letter. (She gets one out of the drawer, very old.) I'll want you
                     to carry it, when it's time.
  know    ODETTE     He asked me not to. A hundred winters. That's the longest I've ever done anything anybody asked.
```

```text
d.n.odette.08 (after Graduation; the player is across the plaza; Odette and Ysolde on the bench by the Long Wall)
  (No dialogue for the player. A cue: Odette gives Ysolde a piece of liquorice. Ysolde closes her new hand on it,
  and keeps it. Odette's outline, for the first time since Term 4, is solid all the way round.)
```

Odette's Fixative recipe is the economy's ward scroll (saga economy table); before step 3 the player buys
Fixative at a fixed price, after it they can craft it.

---

## Linnet and Isel

**Terms 3–7 and Graduation.** Linnet is the player's rival and mirror: the best student of her year, drawn over the
goose girl Isel, and terrified of being ordinary. This chain is her side of the main quest: what she leaves behind
each time she goes ahead. Each step that the player answers kindly sets a trust flag; the flags decide what she does
at Graduation (`mg.04`).

| #   | Id                               | Level | Where                 | What                                                                                                                       | Flag                                 |
| --- | -------------------------------- | ----- | --------------------- | -------------------------------------------------------------------------------------------------------------------------- | ------------------------------------ |
| 1   | `n.linnet.01.the_notebook`       | 16    | the Pressing          | after `m3.06`: Linnet drops her notebook; the player returns it unread or reads it                                         | `f.linnet_trust_3` (returned unread) |
| 2   | `n.linnet.02.keep_it`            | 24    | Brinewick             | after `m4.07` (where the name _Isel_ comes up): she asks the player to tell nobody; Corvin later asks the player about it  | `f.linnet_kept_secret` (told nobody) |
| 3   | `n.linnet.03.her_hands`          | 31    | the Winter Studio     | after `m5.10`: Linnet goes back to the easel and draws Ysolde's hands, over and over, badly; the player sits with her      | —                                    |
| 4   | `n.linnet.04.the_violet`         | 45    | the Atelier, her bunk | after she goes with Ysolde (`m6.09`): a pressed violet in her notebook, and a note to the player                           | —                                    |
| 5   | `n.linnet.05.notes_on_waystones` | 50–64 | Term 7 waystones      | Linnet leaves notes at five waystones ahead of the player (`discover` ×5); each answers a question the player asked her    | `f.linnet_trust_4` (all five)        |
| 6   | `n.linnet.06.the_goose`          | 50    | the Orchards of Umber | Isel's goose, still alive, very old, and furious; bring it home to Goody Gosling (`escort`, a goose that bites the escort) | `f.goose_home`                       |
| 7   | `mg.04.linnet_and_isel`          | 70    | the Atelier           | the choice: her Studio, with Isel beside her, or Umberlea with the Goslings                                                | —                                    |

**At Graduation** (`mg.04`): with `f.told_gosling_beside` (the answer to Goody Gosling in `m7.06`), Linnet goes home to
Umberlea with Isel's mother; otherwise she stays at the Atelier and Goody Gosling visits on Sundays. With three or
more trust flags she tells the player first and asks what they think; with fewer, the player hears it from Corvin.
The **goose** (a pet cosmetic) is the chain's end reward if `f.goose_home` is set: Isel's goose had a gosling.

```text
d.n.linnet.04 (the note in Linnet's notebook, in her writing, under the violet)
  note    LINNET     {player_name}. If you're reading this you did read my notebook, so we're even. I kept the
                     violet from the Press. I don't know why. I think because it was the first thing I ever did that
                     you did too. Don't follow me. (Underneath, in a different hand, round and laughing:) She means
                     do. — I.
```

```yaml
- id: n.linnet.06.the_goose
  kind: escort
  level: 50
  giver: npc.goody_gosling
  requires: quest_state(m7.06.goody_gosling, done)
  stages:
    - id: find
      objectives: [Reach area.umber_orchards.goose_pond !]
    - id: home
      objectives: [Escort npc.isels_goose path.goose_pond_to_gosling_farm r12]
      on_enter: [spawn(grp.isels_goose, area.umber_orchards.goose_pond, personal)]
  fail_if: escort_lost(npc.isels_goose)
  rewards: { xp: 0.20L, glint: 400 }
  on_complete: [set_flag(f.goose_home)]
```

---

## The Empty Bunk

**Term 6 to Graduation.** Dunstan held a bridge so the younger students could escape a Scraper Sweep and was scraped
(`m6.07.the_bridge`). The next day nobody remembers him except Wayfarers and Odette; his bunk is blank and his name is gone from
the Register (`m6.08.the_blank_bunk`). The chain is about keeping a person alive in a world that has forgotten him.

| #   | Id                            | Level | Where                  | What                                                                                                                                      |
| --- | ----------------------------- | ----- | ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | `n.bunk.01.the_dented_shield` | 41    | the Ashfall            | his training shield, dented where he held the bridge; it is in a Scraper's nest (`kill` the nest's elite, `collect`)                      |
| 2   | `n.bunk.02.the_library_card`  | 43    | Fallowgate's library   | his handwriting on a library card (he took out the same book on linework eleven times)                                                    |
| 3   | `n.bunk.03.the_song`          | 45    | Hearthmere             | a song the younger students half remember; ask five of them for a line each (`talk` ×5)                                                   |
| 4   | `n.bunk.04.the_tab`           | 47    | Marl's inn             | his unpaid tab; pay it (`deliver` glint). Marl doesn't know who it was for, and is moved anyway                                           |
| 5   | `n.bunk.05.hale_reads`        | 50    | the Atelier            | make Master Hale read the player's notes about Dunstan aloud; Hale weeps and does not know why (a Warden plays this as their thread step) |
| 6   | `n.bunk.06.the_register`      | 60    | the Registrar's office | bring every item; the Registrar writes his name back in the Register by hand                                                              |

**At Graduation** (`mg.03.bunk_nine`), with step 6 done, the player can draw Dunstan back (he remembers nothing of
the Atelier and is cheerful about it) or let the bunk stay empty and keep **Dunstan's Page**, a journal item that holds
every note the player wrote in the chain. Either way his name stays in the Register in the player's phase.

```text
d.n.bunk.06 (the Registrar, at the Register; the player has laid out the shield, the card, the song, the receipt)
  start   REGISTRAR  (They look at each thing for a long time.) I don't remember him. (They open the Register.)
                     I don't need to. (They dip a pen.) The Register is for people who were here. These say he was.
                     Spell it for me.
    c1 "D-U-N-S-T-A-N." → spell
  spell   REGISTRAR  (They write it, slowly, in a hand nobody has seen them use: it is very beautiful.) There. If
                     anybody asks, he was late. Everybody's late sometimes. {set_flag(f.dunstan_registered)}
```

---

## Corvin's Announcements

**Terms 6–7 and Graduation.** Herald Corvin, Ysolde's envoy, announces people when they enter a room whether they want
him to or not. A short chain about the one person he has never announced: himself.

| #   | Id                           | Level | Where          | What                                                                                              |
| --- | ---------------------------- | ----- | -------------- | ------------------------------------------------------------------------------------------------- |
| 1   | `n.corvin.01.the_white_flag` | 40    | Kilnside       | the first parley; he announces the player to a room with no one in it ("for the record")          |
| 2   | `n.corvin.02.the_rolls`      | 48    | Corvin's house | after `m7.04`: the Herald's Rolls name every court member but him; find his own entry, scraped    |
| 3   | `n.corvin.03.his_own_name`   | 56    | Ruddock        | he asks the player to announce _him_, once, at the Muster; he has forgotten how it sounds         |
| 4   | `n.corvin.04.announce_me`    | 70    | the great hall | at Graduation he asks to announce the player's name; with step 3 done, he announces himself first |

Reward: the title _Announced_, a herald's tabard cosmetic. At `mg.05` the line is: "Wayfarer {player_name}, of the
Studio of {house}, Journeyman of the Atelier, who once announced a herald." (The last clause only with step 3.)

---

## Pell's First Page

**From Term 6.** Pell, keeper of the stash, was the first figure drawn in the second draft, before Hearthmere, so that
someone would be there to keep things (`m6.11.pells_drawer` shows the drawer with the player's page). The chain: what
Pell keeps for themself.

| #   | Id                         | Level | Where         | What                                                                                                |
| --- | -------------------------- | ----- | ------------- | --------------------------------------------------------------------------------------------------- |
| 1   | `n.pell.01.the_inventory`  | 30    | Hearthmere    | Pell's own inventory, a ledger that starts with one entry: "1 page, blank, mine"                    |
| 2   | `n.pell.02.what_pell_lost` | 46    | Pell's drawer | after `m6.11`: the one thing Pell has ever lost, a button, in the Atelier's cellars (a Cellars run) |
| 3   | `n.pell.03.the_first_line` | 60    | Quillon       | Pell tells the player what was there before Pell: nothing, and a hand, shaking                      |
| 4   | `n.pell.04.kept`           | 70    | Hearthmere    | after Graduation, Pell gives the player a stash tab "kept for you since before you were drawn"      |

Reward: a stash tab (the spec's free tab, once per account) and the title _Kept_.

---

## Tamsin's Iron

**Terms 4–6.** Tamsin the smith talks to iron like a nervous horse. A three-step crafting chain that teaches the upper
Re-ink grades and the Pot of Strong Tea.

| #   | Id                             | Level | What                                                                                    | Reward                              |
| --- | ------------------------------ | ----- | --------------------------------------------------------------------------------------- | ----------------------------------- |
| 1   | `n.tamsin.01.it_sulks`         | 20    | after the player's first +4: try a +5 with Fixative (`craft upgrade`)                   | 0.10L, 3 Oak Gall                   |
| 2   | `n.tamsin.02.first_draft_iron` | 35    | Tamsin's anvil is First-Draft iron; bring a coal from Kilnside to keep it warm          | 0.15L                               |
| 3   | `n.tamsin.03.the_kettle`       | 48    | her kettle is older than the anvil; mend it (a Kiln Vaults drop) and she shares her tea | 0.15L, **Pot of Strong Tea** recipe |

---

## The Copy Room

**A slow, optional mystery** (saga [personal threads](../saga.md#the-copy-room)). Clerk Mottram has copied the Hand's
lines for sixty years. The practice sheets red names trace in the jail ([pk-and-war.md](pk-and-war.md#the-copy-room))
are copies of the Hand's own, and the oldest ones shake. The chain advances by sheets copied, in jail or at the Copy
Room's public desk (the same tracing, no penance, open to anyone at 20+).

| #   | Id                          | Sheets | What Mottram says                                                                                                  |
| --- | --------------------------- | ------ | ------------------------------------------------------------------------------------------------------------------ |
| 1   | `n.copy.01.the_sheets`      | 10     | "Lovely line. Look at the fourth stroke. Wobbly. Every sheet. Same place."                                         |
| 2   | `n.copy.02.the_oldest`      | 30     | the oldest sheets shake worse; he has sorted them by date                                                          |
| 3   | `n.copy.03.the_tea`         | 60     | the shake is the exact shake of Grisaille's hand when he holds his tea; Mottram watched for a month                |
| 4   | `n.copy.04.the_still_sheet` | 100    | one sheet does not shake: the first drawing of Pell                                                                |
| 5   | `n.copy.05.why`             | 150    | the player asks Grisaille (after the Gutter); Grisaille: "Pell was the only one I wasn't afraid of getting wrong." |

Reward: the title _the Hand's Copyist_ and, at the end, Mottram's copy of the still sheet (a wall cosmetic). Sheets
count across the season (gap G1, a counter).
