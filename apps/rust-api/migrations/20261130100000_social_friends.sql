-- Friend requests and friendships between characters (docs/specs/mmo.md §11.7, rb_mod_social).
-- Never edit this file once it is applied: a later change is a new migration.

-- A waiting request; accept, decline or cancel deletes it. One per ordered pair.
CREATE TABLE friend_requests (
  id uuid PRIMARY KEY,
  from_character uuid NOT NULL,
  to_character uuid NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT friend_requests_not_self CHECK (from_character <> to_character),
  CONSTRAINT friend_requests_pair UNIQUE (from_character, to_character)
);
CREATE INDEX friend_requests_to ON friend_requests (to_character);

-- A friendship is two rows, one per side, so each list is one index range.
CREATE TABLE friends (
  character_id uuid NOT NULL,
  friend_id uuid NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (character_id, friend_id),
  CONSTRAINT friends_not_self CHECK (character_id <> friend_id)
);
CREATE INDEX friends_friend ON friends (friend_id);
