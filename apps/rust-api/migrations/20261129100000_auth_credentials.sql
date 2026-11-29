-- Username and password sign-in (docs/specs/mmo.md §3.1). One row per member who has a username, a
-- password or both; a member who only ever used a code or a provider has none, so existing accounts
-- keep working unchanged. The password is an Argon2id PHC string; the username is unique case
-- insensitively through username_key (its lower case form).
-- Never edit this file once it is applied: a later change is a new migration.

CREATE TABLE credentials (
  user_id uuid PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE ON UPDATE CASCADE,
  username text,
  username_key text,
  password_hash text,
  password_changed_at timestamptz(6),
  created_at timestamptz(6) NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at timestamptz(6) NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CHECK ((username IS NULL) = (username_key IS NULL)),
  CHECK (username_key IS NULL OR username_key = lower(username))
);

CREATE UNIQUE INDEX credentials_username_key_key ON credentials (username_key);
