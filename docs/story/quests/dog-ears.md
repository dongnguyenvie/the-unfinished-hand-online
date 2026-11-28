# The Dog-Ears and the Master's Piece (70–99)

The saga's [Dog-Ears](../saga.md#the-dog-ears-7099) as quests: four parts (`md1`–`md4`, ids `md<part>.<nn>.<slug>`),
each a country in a corner of the page, opened after Graduation (`f.dog_ears_open` & `level_ge(70)`, world tier III).
Proof travels with the player through all four. The threat is the **Fair Copy**: its **Tracers** trace in from the
corners and leave a place finished, perfect and still.

**Pacing.** Each part is 6 quests over 7–9 levels and gives about a fifth of those levels' xp (0.15–0.4 L each, about
1.6 L per part), as [grind.md](grind.md#1-the-pace-it-aims-for) plans: the rest comes from the
grind loop, Red Pencil Notices, the Gallery, Spill Square and the world bosses. A part's later quests ask for the
part's top level (`level_ge`), so the story waits for the grind rather than the other way round. The last quest of
parts 1–3 is the part's dungeon's first clear ([dungeons-and-raids.md](dungeons-and-raids.md#2-dog-ear-dungeons)).

| Part | Country     | Levels | Town (safe)              | Story                                   | Dungeon (story run)                    | Territory (Hanging)      |
| ---- | ----------- | ------ | ------------------------ | --------------------------------------- | -------------------------------------- | ------------------------ |
| md1  | Strawmere   | 70–78  | Haywick (in the Rick)    | the harvest that does not stop          | the Granary                            | the Rick `ow:3:-3`       |
| md2  | Roseheath   | 77–85  | Thornby (in the Hips)    | Stillgarden, the finished town          | the Hothouse                           | the Hips `ow:3:3`        |
| md3  | Capwood     | 84–92  | Morel (in Ring Hollow)   | the footprints in the fold              | the Fairy Ring                         | Ring Hollow `ow:-3:3`    |
| md4  | Silverbirch | 91–99  | Birchmoot (in Paperbark) | Aldo, the last fold, the Master's Piece | the Last Fold, then the Master's Piece | the Last Fold `ow:-3:-3` |

**Finished patches (the open world).** In the story, a Tracer-finished place is a personal phase: what the player
saves, they see saved. In the shared open world, each Dog-Ear zone has a **Finished patch** event every 60 minutes
at a random training spot: Tracers walk in and finish a circle 40 m across (inside it monsters stop respawning and
kills give no xp); players kill the Tracers to unfinish it (`contribute`, 8 minutes, damage share pays). It is the
Dog-Ears' open-world grind tie, and in territory zones the patch is `normal` PK, so Studios fight over who unfinishes
it (merit for the Hanging's holding Studio). Season 2's [Tracer Tide](events.md#seasonal-the-tracer-tide) scales it
up.

---

## md1 Strawmere: the Rick (70–78)

Straw country, ricks and stubble, all gold. Haywick's people think the finished fields are a blessing: no more bad
years. Proof agrees with them, at first.

| #   | Id                                  | Title                      | Level | Where                   | Objectives (short)                                                                                                                            | XP    |
| --- | ----------------------------------- | -------------------------- | ----- | ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| 1   | `md1.01.good_evening_again`         | Good Evening Again         | 70    | Haywick's gate          | talk Proof; enter Strawmere; `unlock_waystone(ws.haywick)`                                                                                    | 0.15L |
| 2   | `md1.02.the_blessed_field`          | The Blessed Field          | 71    | Stubble                 | walk a finished field with Reeve Thatcher (`escort` reversed: she shows it); nothing moves                                                    | 0.25L |
| 3   | `md1.03.the_girl_who_wants_to_grow` | The Girl Who Wants to Grow | 73    | the Rick                | Corn, a girl of ten in a finished cottage, has been ten for a year; unfinish the cottage (kill Tracers of the Harvest ×12, `defend` the door) | 0.30L |
| 4   | `md1.04.what_proof_saw`             | What Proof Saw             | 75    | Gleaning                | Proof asks to see a bad harvest; walk the gleaning fields where the Tracers have not reached (`reach` ×3, `talk` gleaners)                    | 0.25L |
| 5   | `md1.05.the_thresher`               | The Thresher's Barn        | 77    | the Rick                | track the harvest to the Granary's doors; Thatcher chooses to keep one field finished (her husband's), and the game lets her                  | 0.25L |
| 6   | `md1.06.the_granary`                | The Granary                | 78    | the Granary (story run) | `ClearDungeon site.granary`; the Thresher                                                                                                     | 0.40L |

```text
d.md1.01 (Proof, at Haywick's gate, the rolled copy under his arm; behind him the fields shine)
  start   PROOF      Good evening. Again. (He bows a little; he has learnt it from Corvin.) I have been here a week.
                     They like the copy here. Look at the fields. No blight, no hail, no bad years. Everyone says
                     thank you.
    c1 "Do they mean it?" → mean
    c2 "Show me." → show
  mean    PROOF      I believe so. I have no way to tell when people do not mean things. (A pause.) That is a gap in my
                     training. I am told there are many.
          → show
  show    PROOF      This way. Walk on the path. The stubble is finished: it will not bend, and it is quite sharp.
```

```text
d.md1.03 (Corn, at the window of a finished cottage; everything inside is perfect and still, except her)
  start   CORN       Are you from the Atelier? Can you make me eleven? Mum says it's a blessing. Nothing goes off.
                     The milk stays milk. (She looks at her hands.) I was going to be tall.
    c1 "I'll unfinish it." → yes
  yes     CORN       Will it hurt?
    c1 "It'll be untidy." → untidy
  untidy  CORN       (Delighted.) Good.
```

```text
d.md1.05 (Reeve Thatcher at the edge of one finished field, her husband's)
  start   THATCHER   Leave this one. He planted it the spring before he went. It's the last thing of his that's
                     right. (She does not look at Proof.) I know what it costs. I'll walk round it.
    c1 "It's yours to keep." → keep {set_flag(f.thatcher_field_kept)}
    c2 "He'd want it to grow." → grow
  keep    THATCHER   Thank you.
  grow    THATCHER   He'd want a lot of things. (Beat.) Leave it anyway.
  (Either answer: the field stays finished. Proof writes something on the back of the copy.)
```

---

## md2 Roseheath: Stillgarden (77–85)

Briar, hips and a whole finished town. Stillgarden's people are happy, perfectly and forever, and cannot do anything
else. Ysolde, who knows what it is to be stuck, holds the gate open with her new hands while the player goes in.

| #   | Id                                  | Title                      | Level | Where              | Objectives (short)                                                                              | XP    |
| --- | ----------------------------------- | -------------------------- | ----- | ------------------ | ----------------------------------------------------------------------------------------------- | ----- |
| 1   | `md2.01.thornby`                    | Thornby                    | 77    | Thornby, the Hips  | the town intro; Proof and the hedge-witch Bryony argue about roses                              | 0.15L |
| 2   | `md2.02.the_briar_wall`             | The Briar Wall             | 79    | Briar              | cut a way through the briar the Tracers drew round Stillgarden (`interact` ×6, Thorn Gardeners) | 0.25L |
| 3   | `md2.03.ysolde_at_the_gate`         | She Holds the Gate         | 81    | Stillgarden's gate | Ysolde holds the gate (`defend` her, 3 waves, 4 min)                                            | 0.30L |
| 4   | `md2.04.the_happy_people`           | The Happy People           | 82    | Stillgarden        | talk to six finished townsfolk; three can be woken (a `toggle` each), three choose to stay      | 0.25L |
| 5   | `md2.05.the_rose_that_was_finished` | The Rose That Was Finished | 84    | the Hips           | the world boss's story kill (a personal-phase version, party 1–5)                               | 0.30L |
| 6   | `md2.06.the_hothouse`               | The Hothouse               | 85    | the Hothouse       | `ClearDungeon site.hothouse`; the Head Gardener                                                 | 0.40L |

```text
d.md2.03 (Ysolde, at Stillgarden's gate, both new hands on the bars; the gate wants to close)
  start   YSOLDE     Go on. I've got it. (The gate pushes. She pushes back.) A hundred winters I couldn't hold a cup.
                     I can hold a gate.
    c1 "Are you all right?" → ok
    c2 "What's it like in there?" → like
  ok      YSOLDE     I'm cross. I'm very cross. It's wonderful. (Beat.) Go.
  like    YSOLDE     Like the easel. Everything lovely and nothing happens. Go and make something happen.
```

```text
d.md2.04.stay (Mistress Pomander, finished, smiling, at her finished tea table)
  start   POMANDER   Oh, a visitor. How lovely. Everything is lovely. Would you like some tea? It's always the right
                     temperature.
    c1 "You could wake up." → wake
  wake    POMANDER   (She thinks about it, perfectly.) I was very unhappy before. I remember that. I'd rather not, dear.
                     Do have a biscuit.
  (She stays finished. The game lets her. Proof sits down and has a biscuit, and asks her about being unhappy, for a
  long time.)
```

---

## md3 Capwood: the footprints (84–92)

A forest of caps and gills, Puffcap spore and Ring Hollow mushrooms. The fold is creased deepest here, and in it,
footprints: a boy's, in long boots, a hundred winters old, walking in circles. They are Aldo's first winter, pacing to
keep warm before he went on to hold the last corner in Silverbirch (md4); he has not walked here since.

| #   | Id                      | Title                 | Level | Where                 | Objectives (short)                                                                                        | XP    |
| --- | ----------------------- | --------------------- | ----- | --------------------- | --------------------------------------------------------------------------------------------------------- | ----- |
| 1   | `md3.01.morel`          | Morel                 | 84    | Morel, Ring Hollow    | the town intro; the mushroom-folk count time in rings; nobody has seen the boy                            | 0.15L |
| 2   | `md3.02.the_gills`      | The Gills             | 86    | the Gills             | spores show old paths; walk the spore-lit route (`reach` ×5, night)                                       | 0.25L |
| 3   | `md3.03.proof_asks`     | Proof Asks a Question | 87    | the Spores            | Proof asks the player why they keep going; four answers, each a flag Proof quotes in md4                  | 0.20L |
| 4   | `md3.04.the_footprints` | The Footprints        | 89    | the fold, Ring Hollow | follow Aldo's circling footprints in (`reach` on a spiral); at their centre, one winter of circles, a straight line north | 0.30L |
| 5   | `md3.05.the_dancers`    | The Dancers           | 90    | Ring Hollow           | the Fairy-Ring Dancers are Tracers who learnt to dance; they want to finish the fold (party `defend`)     | 0.30L |
| 6   | `md3.06.the_fairy_ring` | The Fairy Ring        | 92    | the Fairy Ring        | `ClearDungeon site.fairy_ring`; the Dancers (four)                                                        | 0.40L |

Strider players take their class chapter after md3.04, in the same spiral ([class-threads.md](class-threads.md#strider), `c.strider.5`).

```text
d.md3.03 (Proof, sitting on a Puffcap, which is not finished and keeps sagging under him)
  start   PROOF      May I ask you a question? It is not in the commission. Why do you keep going? You could stop.
                     The copy is very good.
    c1 "Because it isn't finished." → unfinished {set_flag(f.proof_answer_unfinished)}
    c2 "Because people change their minds." → minds {set_flag(f.proof_answer_minds)}
    c3 "Because someone is waiting." → waiting {set_flag(f.proof_answer_waiting)}
    c4 "I don't know." → dunno {set_flag(f.proof_answer_dunno)}
  unfinished PROOF   That is the reason I was given for stopping. (He writes it down.) It works both ways. How odd.
  minds   PROOF      I have changed mine twice this week. It was unpleasant. I would like to do it again.
  waiting PROOF      Who? (He looks at the footprints.) Oh. Yes.
  dunno   PROOF      Good. Neither do I. I thought that was a fault.
```

```text
cue.md3.04 (the centre of the spiral; circles worn into the fold's floor, a boot-heel print at every turn. In the
  middle, the circles stop and go on, north, into the dark, in a straight line. Proof kneels and puts his hand in one
  print.)
  PROOF      He was keeping warm. (Beat.) A hundred winters old, and one winter deep. He walked here one winter, and
             then he went north and stood still. (He looks along the straight line.) He is still keeping warm.
```

---

## md4 Silverbirch: the Last Fold (91–99)

Paperbark and white birch. Under the last folded corner, holding it down, sits **Aldo**: not erased, still a boy, who
has sat in the dark for a hundred winters saying his name to stay awake (his one winter of circles is in Capwood). He knows the player is not him. He is very glad
to see them anyway.

| #   | Id                         | Title              | Level | Where                              | Objectives (short)                                                                                         | XP    |
| --- | -------------------------- | ------------------ | ----- | ---------------------------------- | ---------------------------------------------------------------------------------------------------------- | ----- |
| 1   | `md4.01.birchmoot`         | Birchmoot          | 91    | Birchmoot, Paperbark               | the town intro; the birch-folk write on their own bark and peel it off to forget                           | 0.15L |
| 2   | `md4.02.whitewood`         | Whitewood          | 93    | Whitewood                          | the wood is going white: Tracers have reached the trunks; fight to the fold's mouth                        | 0.30L |
| 3   | `md4.03.the_last_fold`     | The Last Fold      | 95    | the Last Fold                      | `ClearDungeon site.last_fold` (the Folded Men); at the end, a door in the fold                             | 0.40L |
| 4   | `md4.04.aldo`              | Aldo               | 96    | under the corner                   | meet Aldo (no fight); he cannot let go of the corner                                                       | 0.25L |
| 5   | `md4.05.send_for_her`      | Send for Her       | 97    | Birchmoot → Hearthmere → Birchmoot | carry Aldo's message to Ysolde (`deliver`); Grisaille comes too, slowly                                    | 0.25L |
| 6   | `md4.06.the_masters_piece` | The Master's Piece | 99    | the last fold                      | the Fair Hand ([dungeons-and-raids.md](dungeons-and-raids.md#2-dog-ear-dungeons)); Ysolde takes the corner | 0.60L |
| 7   | `md4.07.approved`          | Approved           | 99    | Hearthmere, the Gallery            | Grisaille names the player Master; the master's piece hangs; turn the page over                            | —     |

```text
d.md4.04 (Aldo, sitting on the folded corner, his hands flat on it; long boots worn through; a boy of twelve)
  start   ALDO       (He looks up. A long look.) You're not me. (He smiles, wide.) Hello! I'm so glad. I've been
                     talking to myself for ages and I'm sick of me.
    c1 "You're Aldo." → aldo
    c2 "You've been here a hundred winters." → winters
  aldo    ALDO       Still? Good. I was worried I'd forget. You sit still, you say your name every hour. (Beat.)
                     Is she all right? Did she get her hands?
    c1 "She did." → hands
    c2 "She's coming." → coming
  hands   ALDO       (He laughs, and then he cries a bit, and then he laughs.) I knew he'd do it. He's slow, but he
                     does it.
          → corner
  coming  ALDO       Here? Oh no. I haven't washed for a hundred years.
          → corner
  winters ALDO       I know. I counted. I lost count around sixty and started again. So it might be more.
          → corner
  corner  ALDO       I can't let go, though. If I let go it unfolds, and the copy comes in. Somebody has to hold it.
                     (He looks at his hands.) I'd quite like to stop, if somebody else could.
```

```text
cue.md4.06.end (after the Fair Hand; the corner; Ysolde arrives with Grisaille behind her)
  (Ysolde sees Aldo. Aldo sees her. Nobody makes a speech. She kneels and puts her new hands on the corner beside his.)
  YSOLDE     I held nothing for a hundred winters. Let me hold this.
  (Aldo lets go. The corner stays down. He stands up, very stiff, and steps out into the light, and takes off his
  boots, and puts his feet in the grass.)
  ALDO       Oh. It's cold. (He wiggles his toes.) It's cold!
  (Proof, at the back, unrolls the copy, looks at it, and rolls it back up. He does not give it to anyone.)
```

`md4.07.approved` closes the first saga: in the Gallery, the player's master's piece (their hero's portrait, framed in
their Studio's colours, a cosmetic) is hung; Grisaille says the title; then the camera turns the page over, and on the
blank back, in a hand with no hesitation at all: _"Approved."_ It sets `f.master` and opens world tier IV for players
who also finished the Gutter on tier III (spec §14.1).

```yaml
- id: md4.06.the_masters_piece
  kind: main
  level: 99
  giver: auto(quest_state(md4.05.send_for_her, done))
  requires: level_ge(99)
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: the_corner
      objectives: [ClearDungeon site.masters_piece ×1]
      on_enter: [teleport(dn.masters_piece)]
      on_complete: [play_cue(cue.md4_06_end), set_flag(f.aldo_free), set_flag(f.proof_not_yet)]
  rewards: { xp: 0.60L, glint: 20000, items: [rolled(any, legendary)], title: t.the_corner_held }
  dialogue: d.md4.06
```

**The lair version** of the Fair Hand is the Sealed Study uber's last ingredient ([dungeons-and-raids.md](dungeons-and-raids.md#5-sealed-studies)).

---

## Proof's arc

Proof changes with what the player shows him; each part ends with one line he writes on the back of the copy (a
journal page that fills in). His md4 lines quote the md3.03 answer the player gave.

| After | Proof writes                                                        |
| ----- | ------------------------------------------------------------------- |
| md1   | "Strawmere: they like it. One field kept on purpose. Find out why." |
| md2   | "Stillgarden: some woke. Some stayed. Both were asked. Ask more."   |
| md3   | "Capwood: he walked here to keep warm. Keep this."                  |
| md4   | `{proof_answer}`, then: "Do not deliver." (Then, crossed out and written again:) "Not yet." |

Proof is the setup for the Cyborg class (later, owner answer 1): `f.proof_not_yet` is the flag a Cyborg character's
**Marginalia** opens from.

---

## Dog-Ear repeatables

Each town's reeve has 4 dailies (the [grind.md](grind.md#2-every-day) town table). Haywick: bind ricks before the
Tracers finish them, glean, unfinish a scarecrow, carry Corn's letters. Thornby: cut briar, deadhead the Hips'
finished roses, walk a woken townsperson home, water Bryony's unfinished bed. Morel: count rings, light the Gills at
night, gather spore, find the Morel children's lost dance. Birchmoot: peel bark, carry Aldo's boots to the cobbler,
fight Whitewood's white, stand a watch at the corner with Ysolde (`survive` 120 s; she talks).

## Gaps

| #   | Gap                                                                          | Workaround                                                        |
| --- | ---------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| M1  | A shared-world event that stops respawns and xp in a circle (Finished patch) | an EventDef per zone with a spawn-suppress area (P24, mmo.md §14) |
| M2  | A template slot for a flag-chosen line (`{proof_answer}`)                    | four lines with `show_if` per flag                                |
| M3  | A camera cue that "turns the page over"                                      | a `cue` (client)                                                  |
