-- The story companion (docs/specs/mmo.md §13.10, rb_mod_characters): its role, the tree nodes of
-- each role and its down timer. Its two gear items are ordinary `items` rows of the character at
-- the new `place` 4 (slot 0 weapon, 1 relic), so uid ownership and epoch fencing (§4.4) cover them.
-- Additive: to undo, delete `items` rows with `place = 4` (or move them to a bag), then
-- `ALTER TABLE characters DROP COLUMN companion;`.
-- Never edit this file once it is applied: a later change is a new migration.

ALTER TABLE characters ADD COLUMN companion jsonb NOT NULL DEFAULT '{}';
