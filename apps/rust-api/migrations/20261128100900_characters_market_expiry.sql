-- Market and mail expiry (docs/specs/mmo.md §13.7, P21): job characters.market-expiry reads these every
-- minute on the worker (open listings past 48 h go back by mail; unclaimed mail past 30 days is deleted).
-- Never edit this file once it is applied: a later change is a new migration.

CREATE INDEX market_expiry ON market_listings (expires_at) WHERE status = 0;
CREATE INDEX mail_expiry ON mail (expires_at) WHERE claimed_at IS NULL;
