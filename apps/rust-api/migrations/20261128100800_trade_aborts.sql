-- Trades that never committed (docs/specs/mmo.md §4.4, P20): a characters.save-pair job dropped because the
-- other side's lease was replaced, or refused. One row per side that still holds its lease. Its later saves of
-- that epoch no longer wait for the trade save: they apply with what it got taken back out (strip, gold_in);
-- what it gave came back by a refund mail at the abort.
-- Never edit this file once it is applied: a later change is a new migration.

CREATE TABLE trade_aborts (
  character_id uuid NOT NULL,
  epoch bigint NOT NULL,
  trade_seq bigint NOT NULL,              -- the seq of this side's trade save
  trade_id bigint NOT NULL,
  strip bigint[] NOT NULL DEFAULT '{}',   -- uids it got in the trade: kept out of its later saves
  gold_in bigint NOT NULL DEFAULT 0,      -- gold it got: taken off its later saves
  mail_id uuid,                           -- the refund of what it gave, if anything
  reason text NOT NULL,
  at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (character_id, epoch, trade_seq)
);
