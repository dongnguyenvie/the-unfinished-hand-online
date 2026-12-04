-- Who picked an item up from the ground (docs/specs/mmo.md §15.5): every save with a pick-up or a
-- trade asks for a uid's pk-loot rows (LedgerKind 10) of all characters.
-- Never edit this file once it is applied: a later change is a new migration.

CREATE INDEX character_ledger_loot ON character_ledger (item_uid) WHERE kind = 10;
