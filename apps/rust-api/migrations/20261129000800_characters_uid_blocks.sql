-- Item uid blocks are reserved in Postgres (docs/specs/mmo.md §8.6). Until now the Redis counter
-- `mmo:uidblock` alone handed them out, so a lost Redis started again at 1 and issued uids the
-- database already held. high_water is the highest block anyone has been given. A block is
-- recorded here before anything can use it, a block a running room holds and has saved no item
-- of included, so max(uid) of the items is never enough to start from.
-- Never edit this file once it is applied: a later change is a new migration.

CREATE TABLE item_uid_blocks (
  one boolean PRIMARY KEY DEFAULT true CHECK (one),  -- a single row
  high_water bigint NOT NULL CHECK (high_water BETWEEN 0 AND 16777215)
);

-- A database that already holds items starts 10000 blocks above the highest one in them, for the
-- rooms that run during the upgrade with blocks no row shows yet. The first reservation also
-- starts above the old Redis counter when it is still there. (LEAST ignores a NULL, so the
-- COALESCE of an empty database goes inside it.)
INSERT INTO item_uid_blocks (high_water)
SELECT LEAST(COALESCE(max(block) + 10000, 0), 16777215)
FROM (
  SELECT (uid >> 40) & 16777215 AS block FROM items
  UNION ALL
  SELECT (item_uid >> 40) & 16777215 FROM character_ledger WHERE item_uid IS NOT NULL
  UNION ALL
  SELECT (stripped >> 40) & 16777215 FROM trade_aborts, unnest(strip) AS stripped
) AS used;
