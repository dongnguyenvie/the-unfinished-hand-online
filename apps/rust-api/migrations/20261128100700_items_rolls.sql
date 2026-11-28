-- The item rolls the sim keeps that P8 had no column for (docs/specs/mmo.md §4.2, P20 item saves):
-- a unique's power roll (0..65535) and a rare's two name indices.
-- Never edit this file once it is applied: a later change is a new migration.

ALTER TABLE items
  ADD COLUMN power_roll integer,          -- NULL = the default (32768)
  ADD COLUMN rare_name smallint[];        -- [first, second] or NULL
