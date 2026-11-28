#!/usr/bin/env bash
# MMO transfer end to end on a local stack (docs/specs/mmo.md §19 T1): boots rb_bin_api, rb_bin_worker
# and two rb_bin_game zone nodes on a local Postgres and Redis, then runs
# crates/game/app/tests/stack_transfer.rs against them: sign in with the e-mailed code, walk through
# road gates, lose a transfer token to a later /mmo/enter, drain a node.
#
#   DATABASE_URL=postgresql://... REDIS_URL=redis://127.0.0.1:6379/0 scripts/transfer-e2e.sh
# With scripts/test-stack.sh: eval "$(bash scripts/test-stack.sh env)" first.
# Needs content/gen/content.bin (pnpm generate:content). The run applies the migrations and the seed,
# makes one new account and character, and keeps its Redis keys under its own prefix (so the test
# first moves the item uid block counter to blocks the database has not used).
# Optional: E2E_PORT (the first of five ports, default 17201), E2E_DIR (logs, default a mktemp
# dir), CARGO_TARGET_DIR.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
: "${DATABASE_URL:?set DATABASE_URL (a local Postgres)}"
: "${REDIS_URL:?set REDIS_URL (redis://...)}"
BASE="${E2E_PORT:-17201}"
DIR="${E2E_DIR:-$(mktemp -d)}"
mkdir -p "$DIR"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
CONTENT="$ROOT/../../content/gen/content.bin"
[ -f "$CONTENT" ] || { echo "no $CONTENT: run pnpm generate:content" >&2; exit 1; }
PIDS=""

fail() {
  echo "FAIL: $*" >&2
  echo "logs: $DIR" >&2
  exit 1
}

cleanup() {
  for pid in $PIDS; do
    kill -0 "$pid" 2>/dev/null && kill -KILL "$pid" 2>/dev/null || true
  done
}
trap cleanup EXIT

# Waits until `needle` is in `file`, at most `secs` seconds.
wait_for_log() {
  local file="$1" needle="$2" secs="$3"
  for _ in $(seq 1 $((secs * 4))); do
    grep -q -- "$needle" "$file" 2>/dev/null && return 0
    sleep 0.25
  done
  return 1
}

cd "$ROOT"
cargo build -q -p rb_bin_cli -p rb_bin_api -p rb_bin_worker -p rb_bin_game

# The dev defaults (with the public dev ticket keys, local use only), then what this stack changes.
DB="$DATABASE_URL"
RD="$REDIS_URL"
set -a
. ./.env.example
set +a
export DATABASE_URL="$DB" REDIS_URL="$RD" REDIS_KEY_PREFIX="e2e-$$:"
export CACHE_DRIVER=redis PUBSUB_DRIVER=redis QUEUE_DRIVER=redis
export APP_ENV=development RUST_LOG="${RUST_LOG:-info}"
# The real e-mail code sign-in; with no SMTP host the worker writes the mail to its log.
export AUTH_EMAIL_BYPASS=false SMTP_HOST=
AUTH_OTP_SECRET="e2e-$(openssl rand -hex 24)"
export AUTH_OTP_SECRET
# Server ids of this run only: instance rows of an earlier run name servers that are gone.
NODE_A="e2e-a-$$"
NODE_B="e2e-b-$$"
export MATCHMAKING_GAME_SERVERS="$NODE_A,$NODE_B"
export PORT="$BASE" PUBLIC_API_URL="http://127.0.0.1:$BASE"

"$TARGET/debug/rb_bin_cli" migrate up >"$DIR/migrate.log" 2>&1 || fail "migrations"
"$TARGET/debug/rb_bin_cli" seed >"$DIR/seed.log" 2>&1 || fail "seed"

"$TARGET/debug/rb_bin_api" --worker=false >"$DIR/api.log" 2>&1 &
API_PID=$!
PIDS="$PIDS $API_PID"
"$TARGET/debug/rb_bin_worker" >"$DIR/worker.log" 2>&1 &
WORKER_PID=$!
PIDS="$PIDS $WORKER_PID"

# One zone node: id, game port, admin port, log.
node() {
  GAME_SERVER_ID="$1" GAME_BIND="127.0.0.1:$2" GAME_PUBLIC_URL="ws://127.0.0.1:$2/play" \
    GAME_ADMIN_BIND="127.0.0.1:$3" GAME_ZONES=1 GAME_DIRECTORY=redis GAME_ALLOWED_ORIGINS= \
    GAME_CONTENT_PATH="$CONTENT" exec "$TARGET/debug/rb_bin_game" >"$4" 2>&1
}
node "$NODE_A" $((BASE + 1)) $((BASE + 2)) "$DIR/node-a.log" &
A_PID=$!
PIDS="$PIDS $A_PID"
node "$NODE_B" $((BASE + 3)) $((BASE + 4)) "$DIR/node-b.log" &
B_PID=$!
PIDS="$PIDS $B_PID"

wait_for_log "$DIR/api.log" "listening" 60 || fail "api did not listen"
wait_for_log "$DIR/worker.log" "workers, schedules and events relay running" 60 \
  || fail "worker did not start its workers"
sleep 2 # one heartbeat of each node
kill -0 "$A_PID" 2>/dev/null || fail "node a exited"
kill -0 "$B_PID" 2>/dev/null || fail "node b exited"

STACK_API_URL="http://127.0.0.1:$BASE/v1" \
  STACK_DATABASE_URL="$DATABASE_URL" \
  STACK_REDIS_URL="$REDIS_URL" STACK_REDIS_PREFIX="$REDIS_KEY_PREFIX" \
  STACK_MAIL_LOG="$DIR/worker.log" \
  STACK_NODES="ws://127.0.0.1:$((BASE + 1))/play=$A_PID,ws://127.0.0.1:$((BASE + 3))/play=$B_PID" \
  cargo test -q -p rb_game_app --test stack_transfer -- --nocapture || fail "the transfer test"

# Both drained nodes, the api and the worker must have stopped or stop cleanly.
kill -TERM "$API_PID" "$WORKER_PID" 2>/dev/null || true
for pid in $A_PID $B_PID $API_PID $WORKER_PID; do
  deadline=$((SECONDS + 30))
  while kill -0 "$pid" 2>/dev/null; do
    [ "$SECONDS" -lt "$deadline" ] || fail "process $pid still running 30s after SIGTERM"
    sleep 0.25
  done
  wait "$pid" || fail "process $pid exit status $?"
done
PIDS=""
if grep -l "panicked at" "$DIR"/*.log; then
  fail "a process panicked"
fi

echo "PASS: transfer end to end on the local stack (logs: $DIR)"
