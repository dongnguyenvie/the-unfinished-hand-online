-- Rated arena matches already applied to `arena_ratings` (docs/specs/mmo.md §15.8, P28;
-- rb_mod_characters), so a repeated `arena.result` job changes nothing.
-- Never edit this file once it is applied: a later change is a new migration.
CREATE TABLE arena_results (
  match_id uuid PRIMARY KEY,
  bracket smallint NOT NULL,              -- players per side
  winner smallint,                        -- side 0 or 1; null: a draw
  at timestamptz NOT NULL DEFAULT now()
);
