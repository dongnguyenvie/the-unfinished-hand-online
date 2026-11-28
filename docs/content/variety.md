# Content variety

Design notes for the work that adds more heroes, skills, looks and people. Each worker owns one section.

## Skills, the fifth class, looks and townsfolk

### Reserved ids (read before adding a class)

| What                          | Taken here                                                            |
| ----------------------------- | --------------------------------------------------------------------- |
| Class id                      | `glossator` (the Glossator, a margin-scribe who writes on the world)  |
| Pencil humanoid kit (`kit`)   | `5`. Kits `0`, `2`, `3`, `4` are the other classes, `1` is townsfolk  |
| Weapon type and item base     | `quill`                                                               |
| Off-hand type and item base   | `inkwell`                                                             |
| Mastery board                 | `colophon`, the Glossator's own board                                 |
| Resource                      | Wet Ink                                                               |

The `tamer` class and its companions belong to another worker and are not built here.

### Shared limits this work changes

- `MasteryBoardDef` gains an optional `class`: a board with it belongs to that class only. A second class board
  should use the same field.
- `MAX_MASTERY_NODES` (now 64, with 32 used) goes up to 128.
- The class creation screen is built from the class list, so that it holds six classes.
