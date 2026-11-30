-- Crafting state a save carried but no column kept (docs/specs/mmo.md §13.6, P19): the loose gems
-- (`CharacterStateDto.gems`) and an item's reroll lock and count (`ItemDto.reroll_slot`,
-- `reroll_count`). Without them a relog or a zone transfer emptied the gem pouch and reset rerolls.
-- Additive: to undo, `ALTER TABLE characters DROP COLUMN gems;
-- ALTER TABLE items DROP COLUMN reroll_slot, DROP COLUMN reroll_count;`.
-- Never edit this file once it is applied: a later change is a new migration.

ALTER TABLE characters ADD COLUMN gems jsonb NOT NULL DEFAULT '{}';  -- gem key -> count

ALTER TABLE items
  ADD COLUMN reroll_slot smallint,                     -- the affix slot locked by the first reroll, NULL = none
  ADD COLUMN reroll_count smallint NOT NULL DEFAULT 0; -- rerolls done on this item (cost doubles per reroll)
