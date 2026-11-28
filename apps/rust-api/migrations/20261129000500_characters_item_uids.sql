-- Item uids are u64 (block << 40 | counter, §8.6). Blocks run to 2^24 - 1, so a uid from block
-- 2^23 on is 2^63 or more and does not fit bigint. P26 stores the same 64 bits instead (two's
-- complement): such uids are negative bigints and read back exactly (rb_mod_characters
-- `infra::uid_db` / `uid_of`). Rows written before are all below 2^63 and keep their value, so
-- no data moves. Uid order in SQL (slot numbering of mail) is only a stable tie order.

COMMENT ON COLUMN items.uid IS 'u64 item uid stored as its 64 bits (two''s complement); item_uid_u64() reads it';
COMMENT ON COLUMN market_listings.item_uid IS 'u64 item uid stored as its 64 bits (two''s complement)';
COMMENT ON COLUMN character_ledger.item_uid IS 'u64 item uid stored as its 64 bits (two''s complement)';
COMMENT ON COLUMN trade_aborts.strip IS 'u64 item uids stored as their 64 bits (two''s complement)';

-- The u64 value of a stored uid, for reports and support queries.
CREATE FUNCTION item_uid_u64(b bigint) RETURNS numeric
  LANGUAGE sql IMMUTABLE STRICT PARALLEL SAFE
  AS $$ SELECT CASE WHEN b < 0 THEN b::numeric + 18446744073709551616 ELSE b::numeric END $$;
