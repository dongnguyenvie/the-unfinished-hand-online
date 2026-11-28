# Game content

Everything the MMO-lite authors without code: classes, skills, items, monsters, the world's zones and NPCs, quests,
dialogue, world events, bounties, puzzles and daily pools ([mmo.md](../docs/specs/mmo.md) M4, §12). The JSON here is
the source. `pnpm generate:content` (part of `pnpm generate`) and `pnpm check` compile it with `rb_bin_content_gen`:

| Output                                     | What                                                                        |
| ------------------------------------------ | --------------------------------------------------------------------------- |
| `content/gen/content.bin`                  | every table, for the sim, the zone server and (later) the client            |
| `content/gen/text/<lang>.json`             | a client text bundle per language (`en`, `vi`), keys sorted                 |
| `packages/contract/src/gen/content-ids.ts` | `CONTENT_HASH`, and per table `<TABLE>_KEYS`, a key type and a key → id map |

All three are gitignored and written only when their bytes change. A broken reference, a missing text key, an
unreachable stage and the other checks below fail `pnpm check` with one `check-content:` line per problem.

The Rust types in `apps/rust-api/crates/sim/content/src` are the schema: every struct denies unknown fields, so the
compiler names a typo where it is written. This file is the summary. The sample rows are a vertical slice: one class
(the Warden) and the first chapter, with at least one quest of every kind. Their numbers and names are ported from
[procedural-rpg](https://github.com/kevintngo/procedural-rpg) (MIT, [notices](../THIRD_PARTY_NOTICES.md)).

## Files

- A table `<name>` is `content/<name>.json`, every `content/<name>/*.json` in file name order, or both. Each file is a
  JSON array of rows. A table with no file is empty. Quests live in `quests/<kind>.json`, dialogue in
  `dialogue/<npc>.json`.
- Five files are one object (or list) each, not rows, and must exist: `clusters.json`, `item_rules.json`,
  `monster_rules.json`, `progression.json`, `board.json`.
- `text/<lang>.json` is a flat map of text key to prose, for each language: `en` (the source) and `vi`.
  [Languages](#languages) has the rules.
- File and folder names are snake_case (`ls-lint`); files are Prettier-formatted (`pnpm format`).

## Ids, keys and text

- Every row has an `id`: a key matching `[A-Za-z][A-Za-z0-9_]*`, unique in its table. Content ids are snake_case;
  stat and parameter ids keep the reference's camelCase (`lifePct`). Rows point at each other by key, in any order and
  across files.
- In `content.bin` a reference is a dense id: the row's index in the table, in file order. **Ids change when rows
  move**: saves and the journal keep keys (mmo.md M5), the sim keeps ids, and both sides must load the same
  `CONTENT_HASH`.
- Stage ids (inside a quest) and node ids (inside a dialogue) are local to their row.
- No prose goes in the tables. Each row's names come from derived keys `<kind>.<id>.<field>`, which must exist:

  | Table                                                                                                                              | Keys                                                                 |
  | ---------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
  | `class`                                                                                                                            | `name`, `tagline`, `about`, `resource`                               |
  | `skill`                                                                                                                            | `name`, `desc`, `enhance`, `upgrade.0.name` / `.desc`, `upgrade.1.*` |
  | `passive`, `key_passive`, `status`, `boon`, `aspect`, `material`, `gem`, `elite_affix`                                             | `name`, `desc`                                                       |
  | `stat`, `item_base`, `recipe`, `monster`, `tag`, `look`, `site_kind`, `zone`, `area`, `npc`, `chapter`, `title`, `event`, `puzzle` | `name`                                                               |
  | `affix`                                                                                                                            | `text`, `adj`                                                        |
  | `unique`                                                                                                                           | `name`, `flavor`, `power`                                            |
  | `house`                                                                                                                            | `name`, `motto`                                                      |
  | `mastery_board`, `mastery_node`                                                                                                    | `name`                                                               |
  | `quest`                                                                                                                            | `title`, `summary`                                                   |
  | `bounty`                                                                                                                           | `title`, `track` (slots `{n}`, `{name}`, `{place}`)                  |

  Also `cluster.<c>.name`, `tier.<n>.name` per item tier, `rare.first.<n>` and `rare.<slot>.<n>` (rare item names).
  Dialogue names its text keys explicitly (`dlg.<npc>.<line>`). A `TextId` is the key's index in the sorted bundle.

## Languages

**Every new key needs an `en` line; add the `vi` line in the same change** (mmo.md §18.4).

- `text/en.json` holds every key. A derived or dialogue key it lacks is an error.
- `text/vi.json` translates the same keys. A key it lacks falls back to English in `gen/text/vi.json`; the compiler
  prints how many (`check-content: warning: …`) and succeeds. So every bundle has the same keys, and a `TextId` holds
  in all of them.
- Errors in a translation: a key `en.json` does not have, an empty line, and `{slots}` other than the English line's.
  The order of the slots is free. A file in `text/` for no language in `LANGS` (`bins/content_gen/src/text.rs`) is an
  error too.
- Keep the story's proper names (Hearthmere, Larkmeadow, Hoarwood, Odette, Ysolde, the Studios) as they are, and use
  the words the file already uses for game terms (Choáng for Stun, Sơ Hở for Vulnerable, lá chắn for barrier, Ý Chí,
  Tập Trung and Hơi Sức for Resolve, Focus and Breath, Vết Loang for the Spill).
- `affix.*.adj` and `rare.*` are parts of item names. The client that joins them takes their order from the language.

## How values are written

- Closed sets are snake_case strings: `"physical"`, `"elite"`, `"in_order"`.
- A tagged choice is a one-key object, `{"<case>": value}`, or a plain string when the case has no value:
  `{"kill": {"monster": "sproutling"}}`, `{"level_ge": 5}`, `"reach"`, `"always"`, `"done"`.
- `self` means the caster (`"to": "self"`, `"targeting": "self"`).
- A number that scales (`Num`) is a plain number, or `{"x": m, "add": a, "min": lo, "max": hi, "round": true}`
  (`m·x + a`, `x` the roll or the status potency), or `{"stacks": m}`.
- `params` is a map of parameter key (from `params.json`) to number.
- An optional field may be left out; a list defaults to empty, `requires` to `"always"`, `count` to 1.

## Tables

| Group      | Tables                                                                                                                          |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Combat     | `stats`, `params`, `classes`, `skills`, `passives`, `key_passives`, `statuses`, `boons`, `clusters`                             |
| Items      | `item_bases`, `affixes`, `aspects`, `uniques`, `materials`, `item_rules` (rarities, tiers, rare names)                          |
| Monsters   | `monsters`, `tags`, `elite_affixes`, `monster_rules` (rank and difficulty scaling, per-level growth), `looks`                   |
| World      | `site_kinds`, `zones`, `areas`, `npcs`, `spawn_groups`, `paths`, `houses`, `chapters`, `flags`, `titles`, `cues`, `progression` |
| Story      | `quests`, `dialogue`                                                                                                            |
| Repeatable | `events`, `bounties`, `board`, `puzzles`, `daily_pools`                                                                         |
| Endgame    | `mastery_boards`, `mastery_nodes`                                                                                               |

Effects (skills, passives, aspects, uniques, boons) are `stat`, `param`, `ranks`, `on_hit` or `trigger` (on `cast`,
`hit`, `crit`, `kill`, `hurt`, `evade`, with `status`, `resource`, `heal`, `refund`, `explode`, `cooldowns`, `barrier`
actions). A skill's behaviour is one of 14 coded behaviours (`melee` … `beam`) with data parameters.

`progression.json` gives `xp_to_next(l) = round(xp_base · l^xp_exp)`; the compiler writes the table so the sim never
calls `powf`. Its blocks `mastery` (`cap`, `growth`; the compiler also writes the mastery xp table
`xp_to_next(cap) · growth^m`), `rested`, `respec` and `meditation` tune mmo.md §13.1–§13.3.

A mastery node is `{ id, board, kind: small | rare, max, requires_points?, effects }`: one point per rank, only
unconditional `stat` effects, `requires_points` counts points on other nodes of the same board, at most 64 nodes in
all. Saves name nodes by key.

## Quests

```text
quest   { id, kind, level, chapter?, giver, turn_in?, requires?, repeat?, group?, timer_s?, stages, rewards?, fail_if?, bounty? }
stage   { id, objectives (1–4), mode? (all | any | in_order), on_enter?, on_complete?, next }
objective { kind, count?, area?, show_on_map? }
next    = {"stage": id} | {"by_choice": [{choice, stage}]} | "done"
```

- `kind`: `main`, `side`, `chain`, `explore`, `bounty`, `escort`, `puzzle`, `coop`, `raid`, `event`, `daily`, `weekly`,
  `pk`, `faction`, `world_boss`, `cargo`, `treasure`.
- `giver`: `{"npc"}`, `{"board": site kind}`, `{"auto": condition}`, `{"area"}`, `{"item": item}`, `{"event"}`.
- `repeat`: `"once"`, `"daily"`, `"weekly"`, `{"cooldown": seconds}`. `group`: `"solo"`,
  `{"party": {min, max, shared_credit}}`, `{"raid": {min}}`.
- Objectives: `kill` (monster, tag or rank), `kill_player`, `collect`, `deliver`, `talk`, `signal`, `reach`,
  `discover`, `interact`, `puzzle`, `escort`, `defend`, `survive`, `clear_dungeon`, `clear_rift`, `craft`,
  `reach_level`, `use_skill`, `contribute`, `reputation`, `hold`, `carry`, `bounty`.
- Conditions: `always`, `all`, `any`, `not`, `level_ge`, `class_is`, `house_is`, `realm_is`, `world_tier_ge`,
  `chapter_ge`, `quest_state`, `flag`, `item_count_ge`, `party_size_ge`, `in_area`, `world_hour_in`, `pk_points_le`,
  `guild_rank_ge`, `event_phase`, `rep_ge`, `escort_lost`.
- Actions (stage enter and complete, dialogue): `spawn` (`at` an area, `"owner"` or a path start; `visibility`
  `instance`, `party` or `personal`), `despawn`, `give_item`, `take_item`, `give_gold`, `xp`, `set_flag`,
  `clear_flag`, `start_dialogue`, `start_event`, `teleport`, `open_door`, `mark_map`, `unlock_waystone`, `grant_boon`,
  `play_cue`, `pk_points`, `faction_rep`, `offer_quest`, `signal` (completes a `signal` objective), `choose` (picks a
  `by_choice` branch).
- Rewards: `xp`, `xp_pct` (of the level), `gold`, `item`, `roll` (rarity, slot, count), `flag`, `title`,
  `faction_rep`, `pk_points`, `boon`, `choose` (the player picks one).

Items are `{"base"}`, `{"material"}` or `{"unique"}`.

## Dialogue

```text
dialogue { id, entries: [{if?, node}], nodes: [{id, speaker, text, actions?, choices?}] }
choice   { text, show_if?, actions?, goto: {"node": id} | "end" }
```

Talking to an NPC opens the first entry whose `if` holds; the last entry has no `if`. The server holds the graph and
the text keys, never the text.

## Repeatable content

- **Events** (world events, world bosses, house wars): `{id, zone, area, schedule, duration_s, quest, requires?,
scoring, tiers, pvp?, success_flag?, memory?}`. `schedule` is `{"every": {minutes, offset}}`, `{"daily": {at}}`,
  `{"weekly": {day, at}}`, `{"world_hour": {from, to}}` or `"trigger"` (times in minutes after 00:00 UTC). The event's
  quest (giver `{"event"}`) holds its phases as stages; `scoring` turns `damage`, `kill`, `heal`, `defend`,
  `capture`, `deliver`, `player_kill` or `objective` into points, and the best tier reached pays.
- **Bounties**: templates `cull`, `gather`, `elder`, `scout`, `delve` with a target pool or site pick, a need formula
  and xp and gold formulas (the reference `bounties.ts`). `board.json` lists the board's slots; a `bounty` quest with
  a `"bounty"` objective takes its target and rewards from its template.
- **Puzzles**: `{id, kind (order | toggle | plates | match), area, elements: [{object, at}], solution, reset_on_fail?}`;
  `solution` is `{"fixed": [indices]}` or `{"seeded": {len}}` (drawn per owner). Never sent to the client.
- **Daily pools**: `{id, quests, pick, period (daily | weekly), requires?}`: each character gets `pick` of `quests` per
  period, by hash.

## What the compiler checks

- Every key resolves, every id is unique, every derived text key exists and no text is empty; translations pass the
  checks under [Languages](#languages). A file or folder no
  table reads (`quest.json` for `quests`) is an error; `gen/` and `*.md` are allowed.
- Classes: start and bar skills belong to the class. Passives: `max` ≥ 1.
- Quests: 1–16 stages of 1–4 objectives; every stage is reachable from the first and can reach `done`; `by_choice`
  choices are distinct; `reach`, `survive`, `hold` and `carry` name an area; an escort has a `fail_if`; a `signal`
  objective has a `signal` action somewhere; a `contribute` objective names its own event; no prerequisite cycles
  (through `quest_state`); xp rewards and actions stay within `quest_xp_k · xp_to_next(level)` (`xp_pct` within
  `quest_xp_k`); `daily` and `weekly` kinds repeat that way; `bounty` kind ⇔ a bounty template; event givers match.
- Dialogue: 1–255 nodes, every node reachable, the last entry unconditional, and every choice that grants something
  (items, gold, xp, boons, PK points, reputation) has a `show_if` the server can check. A `quest_giver` NPC has a
  dialogue.
- Events: one per quest, area inside the zone, rising tiers. Bounties, puzzles, pools and item rules: ranges and
  sizes.
