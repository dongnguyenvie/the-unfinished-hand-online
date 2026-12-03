-- Repair of the academy house (docs/specs/mmo.md §11.4): `character_houses` (rb_mod_social) owns
-- it and `characters.faction` is its copy. A zone save wrote the copy back as the session had
-- loaded it, so a house joined during a session was erased by the next save. Safe to repeat; only
-- the erased rows are locked, each for the length of this statement. A server from before
-- this change may still erase a copy after this ran: the lease of the new one restores it.
-- Only an erased (null) copy is filled in; a copy that names a house is left as it is.
-- Never edit this file once it is applied: a later change is a new migration.

UPDATE characters c SET faction = h.house, updated_at = now()
FROM character_houses h
WHERE h.character_id = c.id AND c.faction IS NULL;
