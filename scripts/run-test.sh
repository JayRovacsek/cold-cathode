#!/usr/bin/env bash
# One-shot smoke test: boots the stack in the background with MTP + trace
# enabled, waits for the API, sends a short non-streaming and a streaming
# request, then prints the captured engine trace and tears the stack down.
# Everything (server output) lands in .tmp/ so nothing touches /tmp.
set -euo pipefail
cd "$(dirname "$0")/.."

: "${HALOGEN_API_PORT:=11435}"
: "${HALOGEN_CHECKPOINT:=/srv/halogen-models/qwen38-flash-next-v2.hgn}"
: "${HALOGEN_MTP_HEAD:=/srv/halogen-models/qwen38-flash-next-mtp.hgn}"
export HALOGEN_API_PORT HALOGEN_CHECKPOINT HALOGEN_MTP_HEAD
# Bind the front end to IPv4 so clients that dial 127.0.0.1 (e.g. opencode)
# reach it; the reference default `::` is IPv6-only in practice.
: "${HALOGEN_API_BIND:=0.0.0.0}"
export HALOGEN_API_BIND
export HALOGEN_MTP=1 HALOGEN_TRACE=1 HALOGEN_LOG=info

LOG_DIR=.tmp
LOG_FILE="$LOG_DIR/run-test-$(date +%Y%m%d-%H%M%S).log"
mkdir -p "$LOG_DIR"

# Build unless SKIP_BUILD=1.
if [ "${SKIP_BUILD:-0}" != "1" ]; then
  echo "==> nix build .#cold-cathode"
  nix build .#cold-cathode
fi

echo "==> starting server in background (log: $LOG_FILE)"
# setsid puts the launcher in its own process group so the trap can reap the
# engine and front-end children too, not just the launcher.
setsid ./result/bin/cold-cathode all >"$LOG_FILE" 2>&1 &
SERVER_PID=$!
cleanup() {
  echo "==> stopping server group $SERVER_PID"
  kill -TERM -- -"$SERVER_PID" 2>/dev/null || true
  wait "$SERVER_PID" 2>/dev/null || true
}
trap cleanup EXIT

echo "==> waiting for API on $HALOGEN_API_PORT (cold load can take ~40s)"
# The `all` mode binds the front end to IPv6 `::`, so probe [::1] first,
# then fall back to IPv4/localhost. Connectivity check only (no -f): curl
# exits 0 once the socket connects, regardless of HTTP status, so a 404 on
# /v1/models still counts as up.
HOST=""
for i in $(seq 1 120); do
  for h in "[::1]" "127.0.0.1" "localhost"; do
    if curl -s -o /dev/null --connect-timeout 2 "http://$h:$HALOGEN_API_PORT/v1/models" 2>/dev/null || \
       curl -s -o /dev/null --connect-timeout 2 "http://$h:$HALOGEN_API_PORT/health" 2>/dev/null; then
      HOST="$h"
      break
    fi
  done
  if [ -n "$HOST" ]; then
    echo "==> API ready after ${i}s via $HOST"
    break
  fi
  printf '.'
  sleep 1
done
echo
if [ -z "$HOST" ]; then
  echo "!! API never answered within 120s; dumping server log"
  cat "$LOG_FILE"
  exit 1
fi
API="http://$HOST:$HALOGEN_API_PORT"

echo "==> short non-streaming request"
curl -sS "$API/v1/chat/completions" \
  -H 'Content-Type: application/json' \
  -d '{"model":"qwen38-flash-next","messages":[{"role":"user","content":"Hi"}],"max_tokens":16,"stream":false}' \
  || echo "(chat request failed)"
echo

echo "==> streaming request"
curl -sN "$API/v1/chat/completions" \
  -H 'Content-Type: application/json' \
  -d '{"model":"qwen38-flash-next","messages":[{"role":"user","content":"Say hello."}],"max_tokens":32,"stream":true}' \
  || echo "(stream request failed)"
echo

# Give the engine a moment to flush its trace lines, then show them.
sleep 2
echo "==> server log ($LOG_FILE)"
cat "$LOG_FILE"
