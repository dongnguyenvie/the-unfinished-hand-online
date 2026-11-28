-- The economy rollup (docs/specs/mmo.md §13.8, P22): job characters.economy-daily reads one day of
-- the ledger and of the market sales every hour on the worker.
-- Never edit this file once it is applied: a later change is a new migration.

CREATE INDEX character_ledger_at ON character_ledger (at);
CREATE INDEX market_sold ON market_listings (sold_at) WHERE status = 1;
