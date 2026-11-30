# Main quest, Act I: The New Page (levels 1–10)

Terms 1 and 2 of [the saga](../saga.md#act-i-the-new-page-levels-110-hearthmere), spec chapter 1 (§13.9). Everything happens in
Hearthmere (`ow:0:0`): the plaza, the Atelier, the Commons, the Millrace, the Old Orchard and the cellar Spill. Peace
only: nobody below 20 can be attacked (spec §15.2). Format: [README.md](README.md).

**Budget.** Term 1 is levels 1–5, so its main quests sum to about 1.3 L; Term 2 is 5–10, about 1.7 L. The tutorial
steps (spec §12.6: walk, look, fight, skill, bounty) are folded into Term 1's first five quests with `play_cue` hints.

**Training spots** (spec §13.2, 4–8 per zone): `ts.commons_hedges` (Sproutlings, 1–3), `ts.millrace_weir` (Shellsnaps,
2–4), `ts.old_orchard` (Puffcaps, 3–5), `ts.orchard_wall` (Bristlehogs, 4–6), `ts.commons_barrow` (Craglings, 7–10),
`ts.cellar_steps` (blots, 5–8, the ground of `m1.10` and `m2.01`), `ts.millpond_lights` (Glimmerwisps, 8–10, night only).

---

## Term 1: First Term (1–5)

| #   | Id                         | Name                     | Lvl | Giver        | Teaches (tutorial)        | xp    |
| --- | -------------------------- | ------------------------ | --- | ------------ | ------------------------- | ----- |
| 1   | `m1.01.wet_ink`            | Wet Ink                  | 1   | auto         | walk, look                | 0.10L |
| 2   | `m1.02.swept_step`         | The Swept Step           | 1   | Grisaille    | first skill               | 0.15L |
| 3   | `m1.03.pells_page`         | Pell's Page              | 2   | Pell         | the stash                 | 0.10L |
| 4   | `m1.04.first_line`         | First Line               | 2   | class master | skill, stat points        | 0.15L |
| 5   | `m1.05.the_board`          | The Board                | 3   | Bram         | bounties                  | 0.10L |
| 6   | `m1.06.odettes_tonics`     | Something for the Cut    | 3   | Odette       | potions, the alchemist    | 0.10L |
| 7   | `m1.07.linnets_critique`   | A Critique               | 4   | Linnet       | duels (spec §15.8)        | 0.15L |
| 8   | `m1.08.the_stone`          | The Stone in the Commons | 4   | auto (area)  | standing stones, Memories | 0.15L |
| 9   | `m1.09.lines_in_the_plaza` | Lines in the Plaza       | 5   | Grisaille    | ghost-lines               | 0.15L |
| 10  | `m1.10.the_cellar`         | Noise in the Cellar      | 5   | Proctor Hask | the first boss-like fight | 0.25L |

Sum: 1.40 L.

### m1.01 Wet Ink

The opening. A pencil line draws the player's hero on the plaza cobbles; colour washes in (`cue.wet_ink_intro`, a
client cutscene that uses the character's own look).

```yaml
- id: m1.01.wet_ink
  kind: main
  giver: auto(level_ge(1))
  requires: '!quest_state(m1.01.wet_ink, done)'
  repeat: Once
  group: Solo
  stages:
    - id: wake
      on_enter: [play_cue(cue.wet_ink_intro), spawn(grp.bram_sweeping, area.hearthmere.plaza, personal)]
      objectives: [Talk npc.bram]
    - id: walk
      on_enter: [play_cue(hint.move)]
      objectives: [Reach area.hearthmere.atelier_steps !]
    - id: look
      on_enter: [play_cue(hint.camera)]
      objectives: [Interact obj.atelier_door]
  rewards: { xp: 0.10L, glint: 10, items: [it.student_satchel] }
  dialogue: d.m1.01
```

```text
d.m1.01 (Bram, sweeping the plaza around you)
  start   BRAM       Another one. Mind the wet bits.
    c1 "Wet bits?" → wet
    c2 "Where am I?" → where
  wet     BRAM       You. You're the wet bits. You'll dry. Everyone does. Takes about a minute, and don't touch your face.
          → where
  where   BRAM       Hearthmere. That's the Atelier up the steps, the big house with too many windows. They'll want you.
                     They always want the new ones. Go on. I'll sweep round you.
    c1 "Who drew me?" → who
    c2 "Thanks." → End
  who     BRAM       That's a question for upstairs. I just sweep.
```

### m1.02 The Swept Step

Grisaille's first lesson, outdoors. The doorway in the Commons is the saga's voice sample made playable.

```yaml
- id: m1.02.swept_step
  kind: main
  giver: npc.grisaille
  requires: quest_state(m1.01.wet_ink, done)
  repeat: Once
  group: Solo
  stages:
    - id: walk
      objectives: [Reach area.hearthmere.swept_step !]
      on_complete: [play_cue(cue.swept_step_reveal)]
    - id: notice
      objectives: [Interact obj.swept_step, Talk npc.grisaille]
      mode: InOrder
    - id: dummy
      on_enter: [spawn(grp.bad_dummy, area.hearthmere.swept_step, personal), play_cue(hint.attack)]
      objectives: [Kill grp.bad_dummy ×1, UseSkill tag.class_basic ×3]
  rewards: { xp: 0.15L, glint: 20, items: [it.chalk_stub] }
  dialogue: d.m1.02
```

```text
d.m1.02 (Grisaille, beside the doorway in the field)
  start   GRISAILLE  Look at it. No, properly. A doorway, in a field, with no house around it. The grass grows through it.
                     Somebody keeps that step swept.
    c1 "Who?" → who
    c2 "Why does it matter?" → matter
  who     GRISAILLE  Nobody in Hearthmere will admit to it. I've asked them all. Twice. Bram looked at me as if I'd asked
                     him to dance.
          → lesson
  matter  GRISAILLE  Because nobody sweeps a step for no reason. That is the whole of drawing, by the way. Nothing is
                     there for no reason.
          → lesson
  lesson  GRISAILLE  Your first lesson: notice things. Your second: hit that. A student drew it. Badly. It's suffering.
                     {set_flag(f.swept_step)}
  after   GRISAILLE  (after the dummy) Good. You held your line. Not well, but you held it. A line is a promise. Don't
                     make one you're not going to keep.
    c1 "Will you show us? How you draw?" → show
    c2 "Thank you, Master." → End
  show    GRISAILLE  Ah. Later. Much later. Today we are noticing. Off you go.
```

The `show` branch is the first plant: the player can ask the Hand to draw from the first minute, and he always has a
reason not to.

### m1.03 Pell's Page

The hook (the saga's ladder, Term 1). The stash is account-wide (owner answer 3), so the page is in every character's
stash the first time; each character's copy shows that character's own look (a client render of the hero in pencil).

```yaml
- id: m1.03.pells_page
  kind: main
  giver: npc.pell
  requires: quest_state(m1.02.swept_step, done)
  repeat: Once
  group: Solo
  stages:
    - id: open
      on_enter: [play_cue(hint.stash)]
      objectives: [Interact obj.stash_counter]
    - id: page
      on_enter: [give_item(it.unsigned_page)]
      objectives: [Interact it.unsigned_page, Talk npc.pell]
      mode: InOrder
      on_complete: [set_flag(f.has_page)]
  rewards: { xp: 0.10L, glint: 15 }
  dialogue: d.m1.03
```

```text
d.m1.03 (Pell, at the stash counter)
  start   PELL       New stash. One drawer, one shelf, room to grow. Everything you put in it, everyone you are can take
                     out. Very convenient. Very old. Oh.
    c1 "Oh?" → oh
  oh      PELL       There's something in it already. That doesn't happen. That happens about once in a hundred winters.
                     {give_item(it.unsigned_page)}
  read    (the page: a pencil sketch of you, as you look now. A date a hundred winters gone. Under it, in a careful,
           disguised hand: "Wayfarer, the second. Do not let her see you.")
          → pell2
  pell2   PELL       Not mine. Not yours either, I'd guess. Things turn up in the stash. It's a very old stash.
    c1 "Who is 'her'?" → her
    c2 "Who wrote it?" → wrote
    c3 "The second what?" → second
  her     PELL       Couldn't say. I keep things. I don't read them. (He has read it.)
          → end
  wrote   PELL       Somebody who didn't want you to know who wrote it. That's what a disguised hand is for.
          → end
  second  PELL       There's a first of everything. Usually nobody remembers it.
          → end
  end     PELL       Keep it. Mind the corner. It's older than you are.
```

`it.unsigned_page` is a bound, unsellable quest item with no slot cost; the journal can show it any time. Linnet's
dialogue in `m1.07` checks `f.has_page`.

### m1.04 First Line

The class tutorial. One quest id, three stage sets by `class_is`; each class master speaks their own lines. Spends the
first skill point and the first stat points (spec §13.1).

```yaml
- id: m1.04.first_line
  kind: main
  giver: npc.hale | npc.coale | npc.farrow # by class_is; the Atelier sends you to yours
  requires: quest_state(m1.03.pells_page, done)
  repeat: Once
  group: Solo
  stages:
    - id: lesson
      objectives: [Talk npc.<class master>, UseSkill tag.class_signature ×5]
    - id: points
      on_enter: [play_cue(hint.skill_tree), play_cue(hint.stat_points)]
      objectives: [UseSkill tag.class_second ×3] # the skill bought with the first point
    - id: hedges
      objectives: [Kill fam.sproutling ×8 @area.hearthmere.commons_hedges !]
  rewards: { xp: 0.15L, glint: 25, items: [rolled(weapon, magic, class)] }
  dialogue: d.m1.04.warden | d.m1.04.emberwright | d.m1.04.strider
```

```text
d.m1.04.warden (Master Oswin Hale, in the Wardens' yard)
  start   HALE       A Warden keeps a door. Say it.
    c1 "A Warden keeps a door." → which
  which   HALE       Good. Which door?
    c1 "Which door?" → any
  any     HALE       Whichever one you're standing in front of. That's the joke. It is also the oath. Raise your ward.

d.m1.04.emberwright (Master Brannagh Coale, at the Atelier's hearth)
  start   COALE      Fire is a line that won't sit still. Ink is a line that won't move. You will learn to be both.
    c1 "How?" → how
  how     COALE      Badly, at first. Mind your eyebrows. Light that brazier, and that one, and then that hedge, which
                     has been rude to me all week.

d.m1.04.strider (Master Tib Farrow, on the Atelier roof)
  start   FARROW     Striders keep the roads. You know what keeps a road? Walking it. Walk till you're bored.
    c1 "And then?" → then
  then    FARROW     Then walk a bit more. That's the job. Now: snare. Drop one. No, in front of the thing. In front.
```

### m1.05 The Board

Bram's bounty board (spec §12.6, the ported `bounties.ts`). Takes one `cull` and one `gather` bounty from the board
and turns them in; after this the board is a daily repeatable ([grind.md](grind.md#brams-board)).

```yaml
- id: m1.05.the_board
  kind: main
  giver: npc.bram
  requires: quest_state(m1.04.first_line, done)
  stages:
    - id: take
      on_enter: [play_cue(hint.bounty_board)]
      objectives: [Interact obj.board_hearthmere]
    - id: do
      objectives:
        [Kill fam.shellsnap ×6 @area.hearthmere.millrace !, Collect mat.puffcap_spore ×4 @area.hearthmere.orchard !]
    - id: turn_in
      objectives: [Talk npc.bram]
  rewards: { xp: 0.10L, glint: 40 }
  dialogue: d.m1.05
```

```text
d.m1.05 (Bram, at the board)
  start   BRAM       Board's got work on it. Shellsnaps in the Millrace nipping the miller. Spores in the orchard; Odette
                     wants them for something she won't tell me. Take a bucket.
    c1 "For the spores?" → bucket
    c2 "On it." → End
  bucket  BRAM       For everything. A bucket's never wrong.
  done    BRAM       That's the board. It fills up every morning. Never once been empty. Never once been surprised.
```

### m1.06 Something for the Cut

Odette, potions and the alchemist role. First plant of her secret: she knows the old name of the place.

```yaml
- id: m1.06.odettes_tonics
  kind: main
  giver: npc.odette
  requires: quest_state(m1.05.the_board, done)
  stages:
    - id: herbs
      objectives:
        [Collect mat.feverfew ×5 @area.hearthmere.commons !, Collect mat.millrace_mint ×3 @area.hearthmere.millrace !]
    - id: brew
      objectives: [Talk npc.odette, Craft tag.tonic_minor ×1]
      mode: InOrder
  rewards: { xp: 0.10L, glint: 20, items: [it.tonic_minor ×5] }
  dialogue: d.m1.06
```

```text
d.m1.06 (Odette, behind a counter crowded with jars)
  start   ODETTE     You've cut yourself. Everybody does in the first week. The line's still wet, so it smudges. Here,
                     hold still.
    c1 "Is it bad?" → bad
    c2 "You sell tonics?" → tonics
  bad     ODETTE     It's a smudge. Smudges heal, or spread. This one will heal. Most do, if you look after them.
          → tonics
  tonics  ODETTE     I make them. Feverfew from the Commons, mint from the race. I'll show you once; then you'll buy them
                     from me forever, which is how I like it.
  done    ODETTE     There. Drink one when the edges go fuzzy. Not before; you'll only get the hiccups.
```

### m1.07 A Critique

Linnet and the first duel (spec §15.8: duels are allowed below 20; the ring, countdown and 1 hp end are the spec's).
Win or lose, the quest completes.

```yaml
- id: m1.07.linnets_critique
  kind: main
  giver: npc.linnet
  requires: quest_state(m1.06.odettes_tonics, done) & level_ge(4)
  stages:
    - id: critique
      on_enter: [spawn(grp.linnet_duelist, area.hearthmere.practice_yard, personal)]
      objectives: [Kill grp.linnet_duelist ×1 | Survive 45 @area.hearthmere.practice_yard] # an NPC duel to 1 hp
      mode: Any
    - id: after
      objectives: [Talk npc.linnet]
  rewards: { xp: 0.15L, glint: 20, title: null }
  dialogue: d.m1.07
```

The real player duel is offered after this as a hint (`play_cue(hint.duel)`); it is not required.

```text
d.m1.07 (Linnet, practice yard, after the bout)
  start   LINNET     You hold your line like you're apologising for it.
    c1 "And you hold yours like you're showing off." → show
    c2 "Thanks. I think." → think
  show    LINNET     I am showing off. I'm the best in our year. Somebody has to be.
          → page
  think   LINNET     It wasn't a compliment. Don't look so pleased.
          → page
  page    LINNET     [if flag(f.has_page)] (quieter) Did you get a page? In the stash?
    c1 "'Wayfarer, the second.'" → same
    c2 "Did you?" → same
  same    LINNET     Mine says the same. Not the same picture. The same words. (She does not show you hers.) Everyone's
                     does, I asked around. Nobody else thinks it's strange. Don't you think it's strange?
```

### m1.08 The Stone in the Commons

The first standing stone and the first Memory: a short replayed scene (`cue.memory_lowmere`) of a town on this spot in
red chalk. Given by entering the area, like every standing stone (spec §12.6, `Discover(standing stone)`).

```yaml
- id: m1.08.the_stone
  kind: main
  giver: area(area.hearthmere.commons_stone)
  requires: quest_state(m1.07.linnets_critique, done)
  stages:
    - id: touch
      objectives: [Discover site.standing_stone ×1 @area.hearthmere.commons_stone !]
      on_complete: [play_cue(cue.memory_lowmere)]
    - id: odette
      on_enter: [spawn(grp.odette_gathering, area.hearthmere.commons_stone, personal)]
      objectives: [Talk npc.odette_gathering]
  rewards: { xp: 0.15L, glint: 15 }
  dialogue: d.m1.08
```

```text
d.m1.08 (Odette, with a basket, near the stone)
  start   ODETTE     You touched it. I saw your face. What did you see?
    c1 "A town. Right here. Drawn in red." → red
  red     ODETTE     (very still) That's Lowmere.
    c1 "Lowmere?" → names
  names   ODETTE     I mean, it looks like it could be called Lowmere. Doesn't it? Names. Some places just look like
                     their names. (She picks up her basket.) Mind the Puffcaps, they've been sneezing all morning.
                     {set_flag(f.heard_lowmere)}
```

### m1.09 Lines in the Plaza

Overnight (on the player's next login or after a world dawn), grey ghost-lines appear across Hearthmere's plaza: a
fountain, a well, a market cross. In Act I they are a **personal phase** (`spawn(grp.plaza_ghostlines, …, personal)`);
they become shared and permanent at the end of Act I.

```yaml
- id: m1.09.lines_in_the_plaza
  kind: main
  giver: npc.grisaille
  requires: quest_state(m1.08.the_stone, done) & level_ge(5)
  stages:
    - id: trace
      on_enter: [spawn(grp.plaza_ghostlines, area.hearthmere.plaza, personal), play_cue(hint.ghostline)]
      objectives: [Interact obj.ghost_fountain, Interact obj.ghost_well, Interact obj.ghost_cross]
    - id: footprint
      objectives: [Discover site.ghost_footprint ×1 @area.hearthmere.plaza]
    - id: report
      objectives: [Talk npc.grisaille]
  rewards: { xp: 0.15L, glint: 25 }
  dialogue: d.m1.09
```

Ghost-lines are seen best at a slant: the client draws them stronger at dawn and dusk (`world_hour_in`, no rule).

```text
d.m1.09 (Grisaille, at the classroom window, looking down at the plaza)
  start   GRISAILLE  Students are tracing them. Half the year is out there on its knees. Did you find anything?
    c1 "A footprint. My size." → foot
    c2 "A fountain that isn't there." → fountain
  fountain GRISAILLE There was a fountain. Isn't now. Things leave grooves. Paper remembers. (He has stopped smiling.)
          → foot
  foot    GRISAILLE  (a long pause) Lots of people have your size of feet.
    c1 "Master, what is under Hearthmere?" → under
    c2 "Yes, Master." → End
  under   GRISAILLE  Cellars. Damp ones. Go and have your supper.
```

### m1.10 Noise in the Cellar

The term's end. The Atelier's cellars have flooded with ink: the first Spill on the page is inside the school. A short
fight on the cellar steps (personal), then the cliffhanger.

```yaml
- id: m1.10.the_cellar
  kind: main
  giver: npc.hask
  requires: quest_state(m1.09.lines_in_the_plaza, done)
  stages:
    - id: steps
      on_enter: [spawn(grp.cellar_blots_small, area.hearthmere.cellar_steps, personal)]
      objectives: [Kill grp.cellar_blots_small ×5 @area.hearthmere.cellar_steps !]
    - id: the_one
      on_enter: [spawn(grp.blot_that_speaks, area.hearthmere.cellar_door, personal)]
      objectives: [Talk npc.blot_that_speaks]
      on_complete: [play_cue(cue.hask_cuts_blot), despawn(grp.blot_that_speaks), set_flag(f.heard_under_name)]
    - id: report
      objectives: [Talk npc.hask]
  rewards: { xp: 0.25L, glint: 40, items: [rolled(armour, magic, class)] }
  dialogue: d.m1.10
```

`npc.blot_that_speaks` reads the per-player under-figure seed ([npc-chains.md](npc-chains.md#who-were-you-drawn-over)):
its line uses the text key `q.d.m1.10.blot` with the parameter `{under_name}`. This is the first of the eight steps
of _Who Were You Drawn Over?_

```text
d.m1.10
  blot    BLOT       (a slumped black shape with a mustard-yellow scar. It stops in front of you. It has a voice like
                     someone talking through a wet cloth.) {under_name}? {under_name}, it's me. It's dark down here,
                     {under_name}.
    c1 "That's not my name." → notname
    c2 (Say nothing.) → nothing
  notname BLOT       It's dark. Why is it so dark. You were right here. You were right —
          → cut
  nothing BLOT       You're wearing them. You're wearing them like a coat. Where did you put them?
          → cut
  cut     (Proctor Hask's ward line cuts it in half. It settles into ink on the step.)
  hask    HASK       Up. Upstairs. Now. It was a blot. They make noises. It did not say anything, and if it did, you did
                     not hear it, and if you heard it, you'll tell me and nobody else. (He has red pencil behind one ear
                     and his hand is shaking.) Did it say anything?
    c1 "It said a name." → name
    c2 "No." → no
  name    HASK       (He writes it down.) Thank you. Bed.
  no      HASK       Good. Bed.
```

**Cliffhanger.** `f.heard_under_name`. The journal's last line for Term 1: _"Something in the cellar knew a name. It
wasn't mine. It thought it was."_

---

## Term 2: What the Inkbound Are (5–10)

| #   | Id                            | Name                    | Lvl  | Giver             | Type                   | xp    |
| --- | ----------------------------- | ----------------------- | ---- | ----------------- | ---------------------- | ----- |
| 1   | `m2.01.blots`                 | Take a Bucket           | 5    | Bram              | kill, collect          | 0.15L |
| 2   | `m2.02.the_herald`            | The Herald              | 6    | auto (area)       | escort                 | 0.20L |
| 3   | `m2.03.through_the_keyhole`   | Through the Keyhole     | 6    | auto              | talk, reach            | 0.10L |
| 4   | `m2.04.what_the_inkbound_are` | What the Inkbound Are   | 7    | Corvin            | talk, kill             | 0.20L |
| 5   | `m2.05.heat_writing`          | Heat Writing            | 7    | Odette            | puzzle                 | 0.15L |
| 6a  | `m2.06.gall_night_watch`      | The Night Watch         | 8    | Master Gall       | defend                 | 0.15L |
| 6b  | `m2.06.plumb_tracing`         | A Tracing               | 8    | Master Plumb      | discover               | 0.15L |
| 6c  | `m2.06.whiting_bench`         | A New Bench             | 8    | Master Whiting    | interact               | 0.15L |
| 7   | `m2.07.into_the_cellar`       | Into the Cellar         | 9    | Grisaille         | story instance         | 0.20L |
| 8   | `m2.08.heart_of_the_cellar`   | The Heart of the Cellar | 9–10 | auto (instance)   | boss                   | 0.60L |
| 9   | `m2.09.the_mending`           | The Mending             | 10   | the three masters | **faction** (sorting)  | 0.20L |
| 10  | `m2.10.ask_your_master`       | Ask Your Master         | 10   | Corvin            | talk; sets `chapter_1` | 0.05L |

Sum: about 2.3 L (6a–6c are all three required; each asks one sorting question). That is above the 1.7 L guide on
purpose: the term boss carries the Act I finale.

### m2.01 Take a Bucket

```yaml
- id: m2.01.blots
  kind: main
  giver: npc.bram
  requires: quest_state(m1.10.the_cellar, done)
  stages:
    - id: settle
      on_enter: [spawn(grp.orchard_blots, area.hearthmere.orchard, personal)]
      objectives: [Kill tag.blot ×10 @area.hearthmere.orchard !, Kill tag.blot ×6 @area.hearthmere.millrace !]
    - id: scraps
      objectives: [Collect it.blot_scrap_word ×5]
    - id: odette
      objectives: [Deliver it.blot_scrap_word ×5 → npc.odette]
  rewards: { xp: 0.15L, glint: 50, materials: [mat.rag ×5] }
  dialogue: d.m2.01
```

Blots settle and leave scraps: a button, a ribbon, a word in red chalk (`it.blot_scrap_word`, quest-only).

```text
d.m2.01.bram
  start   BRAM       Blots in the orchard. Blots in the race. The Atelier says it's plumbing. I've seen plumbing.
                     Plumbing doesn't sulk. Take a bucket.
d.m2.01.odette
  start   ODETTE     Words? They left words? Give them here. (She arranges them on her counter, very carefully, in an
                     order only she understands.) Thank you. Bring me any more you find. Any. Even the rude ones.
```

### m2.02 The Herald

Herald Corvin walks up the Hearthmere road under a white flag. Proctors want to cut him down; Grisaille, on the
steps, says to let him in. The player escorts him across the Commons (spec §12.4 escort: follow behaviour, waits when
nobody is near, fails after 60 s alone; ambushes at waypoints). Blots flinch from him; Puffcaps do not.

```yaml
- id: m2.02.the_herald
  kind: escort
  giver: area(area.hearthmere.south_road)
  requires: quest_state(m2.01.blots, done) & level_ge(6)
  stages:
    - id: meet
      on_enter: [spawn(grp.corvin_escort, area.hearthmere.south_road, personal)]
      objectives: [Talk npc.corvin]
    - id: walk
      objectives: [Escort npc.corvin → area.hearthmere.atelier_steps !]
      on_enter:
        [
          spawn(grp.commons_ambush_puffcap,
          wp.commons_2,
          personal),
          spawn(grp.commons_ambush_hog,
          wp.commons_4,
          personal),
        ]
  # no fail_if needed: the Escort objective fails the quest if Corvin dies or waits 60 s alone (spec §12.4); re-offered at once
  rewards: { xp: 0.20L, glint: 40 }
  dialogue: d.m2.02
```

The main chain uses `kind: escort` here because the spec's escort machinery lives on the quest; the journal still
files it under the main story (it is in the `m` id family).

```text
d.m2.02 (Corvin, on the road, under a white flag)
  start   CORVIN     Herald Corvin, of the Court of the Unfinished, to speak with the Atelier. I am harmless. I am very
                     sorry about your cellar.
    c1 "What are you?" → what
    c2 "Follow me." → follow
  what    CORVIN     A herald. Mostly graphite, these days. The rest of me is wherever the rest of me went. I announce
                     people. It is a hard habit to break. (He looks at you.) You, for instance, are —. No. Not my place.
          → follow
  follow  CORVIN     Lead on. I shall keep up. I always keep up; it's in the job.
  steps   CORVIN     (at the Atelier steps, to the doors, loudly) Herald Corvin, of the Court of the Unfinished! And
                     a student. (To you, quietly.) Thank you. They would have cut me in half without you. Many people
                     have. It never takes.
```

### m2.03 Through the Keyhole

Corvin talks to the masters behind a closed door. The player overhears through the keyhole (a short `cue` and three
lines; no choices).

```yaml
- id: m2.03.through_the_keyhole
  kind: main
  giver: auto(quest_state(m2.02.the_herald, done))
  stages:
    - id: keyhole
      objectives: [Reach area.atelier.masters_door, Interact obj.masters_keyhole]
      mode: InOrder
      on_complete: [play_cue(cue.keyhole), set_flag(f.heard_the_second)]
    - id: corridor
      on_enter: [spawn(grp.corvin_leaving, area.atelier.great_hall, personal)]
      objectives: [Talk npc.corvin]
  rewards: { xp: 0.10L }
  dialogue: d.m2.03
```

```text
cue.keyhole (voices through a door)
  CORVIN     — the court asks only for the second. For her. For when she wakes.
  GRISAILLE  (very calm) There are hundreds of them. You can't have any.
  CORVIN     Then the court will come and look for itself.
  GRISAILLE  She's asleep, Corvin. She can't hold anything. She can't open a door.
  CORVIN     Mother Rasp can. She has people for doors now.

d.m2.03 (Corvin, in the great hall, on his way out)
  start   CORVIN     Ah. The student. (He stops.) She will not be looking for you. Please remember that later. It will matter
                     to you that she will not be looking for you.
    c1 "Who is she?" → who
    c2 "Who is she looking for?" → for
  who     CORVIN     The queen. My queen. I am not supposed to say that indoors.
  for     CORVIN     For someone who walked. (He pats your arm, kindly, as if you were a dog that had done well.)
```

### m2.04 What the Inkbound Are

Corvin waits at the edge of the Commons for an answer that does not come. He explains, plainly, once, what blots are,
so the game can let the player fight them without guilt from here on.

```yaml
- id: m2.04.what_the_inkbound_are
  kind: main
  giver: npc.corvin_waiting
  requires: quest_state(m2.03.through_the_keyhole, done) & level_ge(7)
  stages:
    - id: listen
      objectives: [Talk npc.corvin_waiting]
    - id: settle
      objectives: [Kill tag.blot ×8 @area.hearthmere.commons !]
      on_complete: [set_flag(f.knows_blots)]
    - id: back
      objectives: [Talk npc.corvin_waiting]
  rewards: { xp: 0.20L, glint: 50, items: [rolled(any, magic, class)] }
  dialogue: d.m2.04
```

```text
d.m2.04 (Corvin, sitting on the swept step)
  start   CORVIN     They won't see me again today. I shall wait. I am good at waiting.
    c1 "What are the blots?" → blots
    c2 "Did you sweep this step?" → step
  step    CORVIN     No. I wish I had. Whoever does it has better manners than I have.
          → blots
  blots   CORVIN     Not monsters. People. What is left of people, when they have been scraped, and run together, and
                     forgotten whose edges are whose. A dozen in one, sometimes. A hundred, in the big ones.
    c1 "Then I shouldn't fight them." → kind
    c2 "Does it hurt them?" → hurt
  hurt    CORVIN     Being a blot hurts. Being settled doesn't. The ink lies down. A little of what they were comes back
                     up, a button, a word, and the rest goes quiet.
          → kind
  kind    CORVIN     Settling them is a kindness. Truly. Please do not feel bad. We would very much like to be settled.
                     Go on. I'll watch. I have nothing else on.
  back    CORVIN     You were gentle. You needn't be. It's kinder to be quick.
```

### m2.05 Heat Writing

Odette's arranged words form a sentence only when warmed: a `Match` puzzle. Any class can use the brazier; an
Emberwright can warm the paper with a skill instead (`class_is(emberwright)` shows a quicker path, same result).

```yaml
- id: m2.05.heat_writing
  kind: puzzle
  giver: npc.odette
  requires: quest_state(m2.04.what_the_inkbound_are, done)
  stages:
    - id: warm
      objectives: [Puzzle pz.odettes_words]
      on_complete: [play_cue(cue.heat_writing_reveal), set_flag(f.read_the_hand_scraped_us)]
    - id: ask
      objectives: [Talk npc.odette]
  rewards: { xp: 0.15L, glint: 30, items: [it.tonic_minor ×5] }
  dialogue: d.m2.05
```

`pz.odettes_words`: `PuzzleDef { kind: Match, elements: 9 word-scraps on the counter and 3 brazier spots, solution:
three lines of three, in the order their scorch marks match }`. Per-player seed shuffles the scraps (spec §13.8: a
guide can say how, not what).

The revealed sentence: _"The Hand scraped us. The queen is waiting. The step is swept."_ This is the first wrong
version of the truth (the saga's three wrong versions), and the player should believe it.

```text
d.m2.05 (Odette)
  start   ODETTE     I can't make them say anything. They want warming, I think. Old ink's like that. Shy.
  done    ODETTE     (reading it, her lips moving) "The Hand scraped us." (She sits down.)
    c1 "What's the Hand?" → hand
    c2 "Who is the queen?" → queen
    c3 "Odette, are you all right?" → ok
  hand    ODETTE     The one who drew everything. Children's story. (She doesn't look up.)
          → ok
  queen   ODETTE     I couldn't tell you. (It is the only time in the game Odette says something that is plainly a lie.)
          → ok
  ok      ODETTE     I'm fine. I'm a bit tired. The step is swept, it says. Well. Somebody sweeps it.
```

### m2.06 Three Masters

Three short quests, all required, any order. Each master asks one of the three sorting questions; the answers are
stored as flags (`f.sort_q1_*` …) that `m2.09` reads to recommend a Studio. Each is a different objective kind so the
masters' characters show in what they ask.

```yaml
- id: m2.06.gall_night_watch
  kind: main
  giver: npc.gall
  requires: quest_state(m2.05.heat_writing, done) & world_hour_in(18, 4) # Gall offers the watch from dusk only
  stages:
    - id: watch
      objectives: [Defend area.atelier.cellar_seal ×3] # three waves of small blots against the seal
      on_enter: [spawn(grp.seal_waves, area.atelier.cellar_seal, personal)]
  rewards: { xp: 0.15L, glint: 40 }
  dialogue: d.m2.06.gall

- id: m2.06.plumb_tracing
  kind: main
  giver: npc.plumb
  requires: quest_state(m2.05.heat_writing, done)
  stages:
    - id: trace
      objectives: [Interact obj.swept_step_tracing, Discover site.ghost_doorframe ×3 @area.hearthmere.commons]
    - id: bring
      objectives: [Deliver it.vellum_tracing → npc.plumb]
  rewards: { xp: 0.15L, glint: 40 }
  dialogue: d.m2.06.plumb

- id: m2.06.whiting_bench
  kind: main
  giver: npc.whiting
  requires: quest_state(m2.05.heat_writing, done)
  stages:
    - id: wipe
      objectives: [Interact obj.plaza_ink_stain]
    - id: draw
      objectives: [Collect mat.oak_plank ×4, Interact obj.plaza_new_bench]
      mode: InOrder
  rewards: { xp: 0.15L, glint: 40 }
  dialogue: d.m2.06.whiting
```

World dusk to 04:00 is about 50 real minutes of each two-hour world day (spec M15), so the wait is short; the
journal says "Master Gall wants you at the cellar seal after dusk". No Studio rep is given before sorting.

```text
d.m2.06.gall (Master Aubrey Gall, at the cellar seal, at dusk)
  start   GALL       Somebody has to stand here all night and keep the dead in the cellar. Tonight it's you.
    c1 "Are they dangerous?" → danger
  danger  GALL       They're sad, and there are a lot of them, and they're under a school full of children. I lost my
                     mother to a Spill. She was sad too. Question for you, since we've got all night.
          → q
  q       GALL       Someone you love made a promise to a stranger. It'll cost your family to keep it. Do they keep it?
    c1 "A promise is a promise." {set_flag(f.sort_q1_sepia)} → end
    c2 "Depends on the stranger. Talk to them first." {set_flag(f.sort_q1_graphite)} → end
    c3 "Make a better promise and keep that one." {set_flag(f.sort_q1_chalk)} → end
  end     GALL       Hm. Watch the left. They always come up the left.

d.m2.06.plumb (Master Tobiah Plumb, in the Tracing Loft, surrounded by layers)
  start   PLUMB      The doorway! Trace it. Not the door, the groove. And any other grooves you find. Oh, I'd give a year
                     of my life to know what was on the other side of it. Don't touch the ghost-lines with your fingers,
                     use the vellum. Question, while you work —
  q       PLUMB      You find an old letter in your house, written by whoever lived there before. Do you read it?
    c1 "Keep it safe. It isn't mine." {set_flag(f.sort_q2_sepia)} → end
    c2 "Read it, and put it back where I found it." {set_flag(f.sort_q2_graphite)} → end
    c3 "Read it, then decide if it's worth keeping." {set_flag(f.sort_q2_chalk)} → end
  end     PLUMB      Lovely. Lovely answer. They're all lovely answers. That's the trouble with this job.

d.m2.06.whiting (Master Ione Whiting, in the plaza, with a rag)
  start   WHITING    That stain's been there since the cellar. People walk around it. It's a stain! Wipe it. Then put
                     something useful there. A bench. People like benches.
  q       WHITING    Your town drew itself wrong a hundred years ago. Everyone's used to it. Do you fix it?
    c1 "Not if fixing it hurts the people in it." {set_flag(f.sort_q3_sepia)} → end
    c2 "Draw the fix beside it and let people choose." {set_flag(f.sort_q3_graphite)} → end
    c3 "Yes. Somebody has to go first." {set_flag(f.sort_q3_chalk)} → end
  end     WHITING    Good. Fast. I like fast. Fast and wrong beats slow and wrong. Sit on your bench, you've earned it.
```

### m2.07 Into the Cellar

The seal fails. The player goes down with Linnet and Dunstan into the Atelier's cellars, which go deeper than the
Atelier: a First-Draft staircase into rooms drawn in red chalk. A short story instance (`dn.cellar_story`, 1 player
plus two NPC allies; a party of real players may enter together and each sees their own NPCs). On a wall, a mural of
a girl with scribbled hands.

```yaml
- id: m2.07.into_the_cellar
  kind: main
  giver: npc.grisaille
  requires: quest_state(m2.06.gall_night_watch, done) & quest_state(m2.06.plumb_tracing, done) & quest_state(m2.06.whiting_bench, done) & level_ge(9)
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: down
      on_enter: [teleport(dn.cellar_story)]
      objectives: [Reach area.cellar.red_stair !, Kill tag.blot ×12]
    - id: mural
      objectives: [Interact obj.mural_scribbled_hands]
      on_complete: [play_cue(cue.mural), set_flag(f.saw_mural)]
    - id: deeper
      objectives: [Reach area.cellar.heart_door !]
  rewards: { xp: 0.20L, glint: 60 }
  dialogue: d.m2.07
```

```text
d.m2.07
  grisaille GRISAILLE (at the cellar door, not going in) Linnet, Dunstan, and you. Don't be brave. Be quick. If it's bad,
                     come back up and I'll — (he stops) — I'll send for somebody.
  dunstan  DUNSTAN   (at the red stair) These steps weren't here when we hid the cider. I'd remember. I remember all the
                     cider.
  mural    LINNET    (at the mural) Look at her hands. Somebody drew everything else so carefully. Why would you stop at
                     the hands?
    c1 "Maybe they couldn't get them right." → right
    c2 "Maybe they meant to come back to it." → back
  right    LINNET    Then they should have practised. (Quietly.) That's what I'd do. I'd practise until I died.
  back     DUNSTAN   Somebody's late, then. A hundred years late. That's late even for me.
```

### m2.08 The Heart of the Cellar

The Act I boss, in the cellar instance. A blot the size of a room, made of dozens of people.

```yaml
- id: m2.08.heart_of_the_cellar
  kind: main
  giver: auto(quest_state(m2.07.into_the_cellar, done))
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: boss
      on_enter: [spawn(boss.heart_of_the_cellar, area.cellar.heart, instance)]
      objectives: [Kill boss.heart_of_the_cellar ×1]
      on_complete: [play_cue(cue.heart_settles), set_flag(f.heard_aldo)]
  rewards: { xp: 0.60L, glint: 120, items: [it.cellar_lantern, rolled(any, rare, class)] }
```

Boss sketch (data in the boss table, spec §8.4): level 10, three phases. Phase 1: it lurches and splits off small
blots. Phase 2 (60 %): it shouts, a ring attack telegraphed by every face in it opening its mouth. Phase 3 (25 %): it
tries to hide in the floor; ink puddles show where it will come up. Its weak spot is the reference's mustard mark.
Unique: **Cellar Lantern** (off-hand, story-bound): "It lights the floor, not the room. That's where things come up."

`cue.heart_settles`: as it settles, it says many names at once, overlapping; among them the player's under-figure's
name (`{under_name}`), and among them a word that Linnet and Dunstan, and the player, do not recognise: _"Aldo."_

### m2.09 The Mending (sorting)

`kind: faction`, level 10 (spec §11.4). The three masters, the plaza, three torn ghost-lines. The player mends one, and
how they mend it chooses their Studio. The dialogue first tells the player which Studio their three answers lean to,
then lets them pick any (spec: "a recommended house the player may override").

```yaml
- id: m2.09.the_mending
  kind: faction
  giver: npc.grisaille
  requires: quest_state(m2.08.heart_of_the_cellar, done) & level_ge(10)
  stages:
    - id: plaza
      on_enter:
        [
          spawn(grp.three_masters_plaza,
          area.hearthmere.plaza,
          personal),
          spawn(grp.torn_ghostlines,
          area.hearthmere.plaza,
          personal),
        ]
      objectives: [Talk npc.grisaille]
    - id: mend
      objectives: [Talk npc.mending_choice]
      next: ByChoice([(sepia, ink), (graphite, beside), (chalk, wipe)])
    - id: ink
      objectives: [Interact obj.torn_line_ink]
      on_complete: [faction_rep(sepia, +200), set_flag(f.studio_sepia), play_cue(cue.mend_ink)]
      next: robes
    - id: beside
      objectives: [Interact obj.torn_line_beside]
      on_complete: [faction_rep(graphite, +200), set_flag(f.studio_graphite), play_cue(cue.mend_beside)]
      next: robes
    - id: wipe
      objectives: [Interact obj.torn_line_wipe]
      on_complete: [faction_rep(chalk, +200), set_flag(f.studio_chalk), play_cue(cue.mend_wipe)]
      next: robes
    - id: robes
      objectives: [Reach area.atelier.common_room_mine] # the Scriptorium, Tracing Loft or Slate Yard, by faction_is
  rewards: { xp: 0.20L, glint: 100, items: [it.studio_robe_cosmetic, it.studio_crest_badge] }
  dialogue: d.m2.09
```

Setting the player's faction itself is the faction quest's job in the server (spec §11.4: the sorting quest sets
`faction`); the flags above are for dialogue entry nodes.

```text
d.m2.09 (the plaza, three masters, three torn ghost-lines in the cobbles)
  start   GRISAILLE  The masters want to see your hands. Mend a line. Any way you like. There isn't a wrong way. (He
                     looks at the masters.) There are three right ones, and they will each tell you the others are wrong.
          → lean
  lean    GRISAILLE  [the recommendation: the Studio with two or more of the player's three answers; if all three
                     differ, "You're a puzzle. Good."] From what you've told them, I'd guess {studio}. But I've guessed
                     wrong before. Often. Choose.
    c1 (Ink over the torn line, fast, so it can't tear again.) → sepia
    c2 (Draw your own line beside it, so both show.) → graphite
    c3 (Wipe it clean and draw a new one.) → chalk
  sepia   GALL       What's inked stays inked. Welcome to the Scriptorium. Mind the ledger; we write down every promise.
  graphite PLUMB     Every line can sit on another! Oh, look, both of them, you can see both. Welcome to the Loft.
  chalk   WHITING    Wipe it and do better. Ha! Welcome to the Yard. We rub the boards clean at dawn; don't leave
                     anything on them you want to keep.
```

### m2.10 Ask Your Master

The Act I cliffhanger and the chapter flag. Corvin, leaving Hearthmere without his answer, stops at a Bristlehog pen.

```yaml
- id: m2.10.ask_your_master
  kind: main
  giver: auto(quest_state(m2.09.the_mending, done))
  stages:
    - id: pen
      on_enter: [spawn(grp.corvin_at_pen, area.hearthmere.south_road_pen, personal)]
      objectives: [Talk npc.corvin_at_pen]
      on_complete:
        [set_flag(chapter_1), unlock_waystone(ws.fallowgate), mark_map(ow:0:-1), play_cue(cue.act1_world_change)]
  rewards: { xp: 0.05L, glint: 20 }
  dialogue: d.m2.10
```

```text
d.m2.10 (Corvin, by a Bristlehog in a pen; it leans on him like a dog)
  start   CORVIN     Do you know what this is? (He touches the mustard-yellow scar on its flank.) Every beast has one.
                     Every single one, in every country. Have you ever wondered why?
    c1 "It's where you hit them." → hit
    c2 "Tell me." → tell
  hit     CORVIN     Yes. That is why it is there. Why it is there is a different question.
          → tell
  tell    CORVIN     It's where the Pumice slipped. It nicked them, underneath. It still hurts. (He looks up at the
                     Atelier windows, where a light is on in Grisaille's classroom.) Ask your master when he last drew a
                     line.
```

**Act I world change** (`cue.act1_world_change`, then shared state): the ghost-lines in Hearthmere's plaza become
shared and permanent for everyone who has finished Act I (client draws them for anyone with `chapter_1`; players
without it see the old plaza, which is a client-side difference, not a phased town). Ring 1 opens (spec ch1 unlocks:
ring 1, first dungeon, vendor tier 1, salvage and repair). The ink stain on the Atelier's front step appears and from
now on grows and shrinks with the server's open-Spill count.

**Unlocks named in the story:** Tamsin opens salvage and repair ("Bring me what you break. I'll tell you what it was.");
the Cellars dungeon (10–15) opens as a repeatable party dungeon ([dungeons-and-raids.md](dungeons-and-raids.md#the-cellars));
vendor tier 1 stock.
