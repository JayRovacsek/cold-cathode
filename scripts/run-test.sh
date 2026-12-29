#!/usr/bin/env bash
# One-shot smoke test: boots the stack in the background with MTP + trace
# enabled, waits for the API, sends a short non-streaming and a streaming
# request, then prints the captured engine trace and tears the stack down.
# Everything (server output) lands in .tmp/ so nothing touches /tmp.
#
# Doubles as a smoke oracle (strengthening the 2026-12-13 review's deferred
# item): rather than only asking "did it stay up", it asserts the expected
# observable outcomes —
#   * the front end's /health answers per the vendored serve_api.py contract
#     (HTTP 200 with a compact "status":"ok" body — cc-launcher only spawns
#     the front end once wait_for_engine has seen the engine accept, so the
#     engine leg is thereby exercised too);
#   * the combined log carries both boot anchors: the engine's bind line
#     (`halogen: checkpoint resident, binding …`, emitted under HALOGEN_LOG
#     =info) and the launcher's success wording (`halogen: engine listening
#     after Ns`);
#   * both chat requests answer 200 with the expected envelope shape
#     (non-streaming: a "choices" array; streaming: SSE data frames ending
#     in a literal `data: [DONE]` frame);
#   * the scripted teardown releases both sockets (the API port and the
#     engine port refuse connections once the TERM'd process group is gone).
# Failures accumulate instead of aborting mid-run, and they decide the
# script's exit code. Scratch artefacts live beside the log under .tmp/.
set -euo pipefail
cd "$(dirname "$0")/.."

# curl is the only external dependency the probes rely on; fail early and
# loudly rather than letting every stage misfire obliquely.
command -v curl >/dev/null 2>&1 || { echo "run-test: curl not on PATH" >&2; exit 1; }

# Default deliberately AWAY from 11435: an ambient, non-cold-cathode API
# provider (Ollama-style) lives on 127.0.0.1:11435 on shared dev hosts, and a
# smoke run aimed there would probe — and then assert against — that foreign
# endpoint instead of the stack we boot here. 21435 sits below the typical
# ephemeral allocation range (net.ipv4.ip_local_port_range = 32768-60999 here)
# and outside well-known service bands; check for local availability with
# `fuser 21435/tcp` or a connection probe before adopting a new default.
: "${HALOGEN_API_PORT:=21435}"
: "${HALOGEN_CHECKPOINT:=/srv/halogen-models/qwen38-flash-next-v2.hgn}"
: "${HALOGEN_MTP_HEAD:=/srv/halogen-models/qwen38-flash-next-mtp.hgn}"
if ! [[ "$HALOGEN_API_PORT" =~ ^[1-9][0-9]*$ ]]; then
  echo "run-test: HALOGEN_API_PORT must be a positive integer (got: $HALOGEN_API_PORT)" >&2
  exit 2
fi
export HALOGEN_API_PORT HALOGEN_CHECKPOINT HALOGEN_MTP_HEAD

# Pre-flight occupancy guard: if anything already ACCEPTS on the API port
# before our stack boots, refuse to run rather than smoke-testing a stranger.
# Without this, a colliding ambient provider (historically 11435) would
# silently become the measured subject — connectivity, /health and even the
# chat-envelope assertions would answer for the wrong implementation. Our
# teardown only TERMs our own process group, so we could never release the
# occupant's socket either; failing fast keeps the oracle honest. Override the
# port (above validation) to point at something you control.
for guard_host in "[::1]" "127.0.0.1"; do
  if curl -s -o /dev/null --connect-timeout 1 "http://$guard_host:$HALOGEN_API_PORT/" 2>/dev/null; then
    echo "run-test: something already listens on [$guard_host]:$HALOGEN_API_PORT before the stack booted; refusing to probe a foreign endpoint (set HALOGEN_API_PORT to a free port)" >&2
    exit 3
  fi
done
# Pin the engine port explicitly so the teardown oracle can verify its
# socket closure even if the wrapper default ever moves (the value matches
# the documented WRAPPER_DEFAULTS HALOGEN_PORT=8730, so this is
# behaviour-neutral today).
: "${HALOGEN_PORT:=8730}"
export HALOGEN_PORT
# Bind the front end to IPv4 so clients that dial 127.0.0.1 (e.g. opencode)
# reach it; the reference default `::` is IPv6-only in practice.
: "${HALOGEN_API_BIND:=0.0.0.0}"
export HALOGEN_API_BIND
export HALOGEN_MTP=1 HALOGEN_TRACE=1 HALOGEN_LOG=info

LOG_DIR=.tmp
RUN_STAMP="$(date +%Y%m%d-%H%M%S)"
LOG_FILE="$LOG_DIR/run-test-$RUN_STAMP.log"
HEALTH_FILE="$LOG_DIR/run-test-$RUN_STAMP-health.json"
CHAT_FILE="$LOG_DIR/run-test-$RUN_STAMP-chat.json"
STREAM_FILE="$LOG_DIR/run-test-$RUN_STAMP-sse.txt"
mkdir -p "$LOG_DIR"

# Build unless SKIP_BUILD=1.
if [ "${SKIP_BUILD:-0}" != "1" ]; then
  echo "==> nix build .#cold-cathode"
  nix build .#cold-cathode
fi

FAILURES=0
FAIL_NOTES=()
note_failure() {
  FAILURES=$((FAILURES + 1))
  FAIL_NOTES+=("$1")
  echo "!! $1" >&2
}

echo "==> starting server in background (log: $LOG_FILE)"
# setsid puts the launcher in its own process group so the trap can reap the
# engine and front-end children too, not just the launcher.
setsid ./result/bin/cold-cathode all >"$LOG_FILE" 2>&1 &
SERVER_PID=$!
STOPPED=0
cleanup() {
  # Quiet fallback for abnormal exits only; the happy path shuts the stack
  # down through shutdown_and_verify so its outcome feeds the final report.
  if [ "$STOPPED" = 1 ]; then
    return 0
  fi
  echo "==> stopping server group $SERVER_PID"
  kill -TERM -- -"$SERVER_PID" 2>/dev/null || true
  wait "$SERVER_PID" 2>/dev/null || true
}
trap cleanup EXIT

# Happy-path teardown: TERM the whole process group, reap the leader, then
# assert the observable consequence of the shutdown — neither socket accepts
# connections any more (polled for up to 10 s per port; a lingering accept
# means the teardown leaked, which the oracle must catch).
shutdown_and_verify() {
  echo "==> tearing down server group $SERVER_PID and verifying socket release"
  local rc=0 port host i reachable
  kill -TERM -- -"$SERVER_PID" 2>/dev/null || true
  wait "$SERVER_PID" 2>/dev/null || rc=$?
  echo "    launcher exited with status $rc"
  STOPPED=1
  for port in "$HALOGEN_API_PORT" "$HALOGEN_PORT"; do
    # Poll up to 10 s; each round is conclusive only when EVERY probe host
    # refuses the connection — any single accept keeps the port "reachable"
    # and earns another round (kernel socket close lags process death).
    reachable=1
    for i in $(seq 1 10); do
      reachable=0
      for host in "[::1]" "127.0.0.1" "localhost"; do
        if curl -s -o /dev/null --connect-timeout 1 "http://$host:$port/" 2>/dev/null; then
          reachable=1
          break
        fi
      done
      if [ "$reachable" = 0 ]; then
        break
      fi
      sleep 1
    done
    if [ "$reachable" = 1 ]; then
      note_failure "port $port still accepted connections after the SIGTERM teardown"
    else
      echo "    port $port closed after teardown"
    fi
  done
}

echo "==> waiting for API on $HALOGEN_API_PORT (cold load can take ~40s)"
# This script pins HALOGEN_API_BIND=0.0.0.0 by default, so probe 127.0.0.1
# first; keep [::1]/localhost in the rotation for overrides that bind `::`
# or a hostname-resolved dual-stack address. Connectivity check only (no
# -f): curl exits 0 once the socket connects, regardless of HTTP status, so
# a 404 on /v1/models still counts as up.
HOST=""
for i in $(seq 1 120); do
  for h in "127.0.0.1" "[::1]" "localhost"; do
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

echo "==> asserting the /health contract (serve_api.py: 200 + compact status ok)"
HEALTH_RC=0
HEALTH_CODE=$(curl -sS --max-time 10 -o "$HEALTH_FILE" -w '%{http_code}' "$API/health") || HEALTH_RC=$?
if [ "$HEALTH_RC" != 0 ]; then
  note_failure "GET /health transport failure (curl rc=$HEALTH_RC)"
elif [ "$HEALTH_CODE" != "200" ]; then
  note_failure "GET /health returned HTTP $HEALTH_CODE, expected 200 (body: $HEALTH_FILE)"
elif ! grep -q '"status":"ok"' "$HEALTH_FILE"; then
  note_failure "/health body lacks the engine-responsive status token: $(cat "$HEALTH_FILE" | head -c 160)"
else
  echo "    /health answered 200 with status ok (body: $HEALTH_FILE)"
fi

echo "==> checking boot anchors in the log"
# The engine binds only after a successful checkpoint load (its serve path
# logs the bind line under HALOGEN_LOG=info); the launcher prints its exact
# success wording once the engine socket accepts. Both funnel into LOG_FILE.
if ! grep -qF 'halogen: checkpoint resident, binding' "$LOG_FILE"; then
  note_failure "log lacks the engine bind line (\"halogen: checkpoint resident, binding ...\")"
else
  echo "    engine bind line present"
fi
if ! grep -qF 'halogen: engine listening after' "$LOG_FILE"; then
  note_failure "log lacks the launcher engine-listening line (\"halogen: engine listening after ...\"); cold load may still have been in flight when it was read"
else
  echo "    launcher engine-listening line present"
fi

echo "==> short non-streaming request"
RC=0
NONSTREAM_CODE=$(curl -sS --max-time 3600 -o "$CHAT_FILE" -w '%{http_code}' \
  "$API/v1/chat/completions" \
  -H 'Content-Type: application/json' \
  -d '{"model":"qwen38-flash-next","messages":[{"role":"user","content":"Hi"}],"max_tokens":16,"stream":false}') || RC=$?
if [ "$RC" != 0 ]; then
  note_failure "chat request (non-streaming) transport failure (curl rc=$RC)"
elif [ "$NONSTREAM_CODE" != "200" ]; then
  note_failure "chat request (non-streaming) returned HTTP $NONSTREAM_CODE, expected 200"
elif ! grep -q '"choices"' "$CHAT_FILE"; then
  note_failure "non-streaming response lacks a \"choices\" array (body: $CHAT_FILE)"
elif ! grep -q '"finish_reason"' "$CHAT_FILE"; then
  note_failure "non-streaming response lacks a \"finish_reason\" field (body: $CHAT_FILE)"
else
  echo "    non-streaming request answered 200 with a completion envelope (body: $CHAT_FILE)"
fi

echo "==> streaming request"
RC=0
STREAM_CODE=$(curl -sSN --max-time 3600 -o "$STREAM_FILE" -w '%{http_code}' \
  "$API/v1/chat/completions" \
  -H 'Content-Type: application/json' \
  -d '{"model":"qwen38-flash-next","messages":[{"role":"user","content":"Say hello."}],"max_tokens":32,"stream":true}') || RC=$?
if [ "$RC" != 0 ]; then
  note_failure "chat request (streaming) transport failure (curl rc=$RC)"
elif [ "$STREAM_CODE" != "200" ]; then
  note_failure "chat request (streaming) returned HTTP $STREAM_CODE, expected 200"
elif ! grep -q '^data:' "$STREAM_FILE"; then
  note_failure "streaming response carried no SSE data frames (body: $STREAM_FILE)"
elif ! grep -qFx 'data: [DONE]' "$STREAM_FILE"; then
  note_failure "streaming response never terminated with a literal \"data: [DONE]\" frame (body: $STREAM_FILE)"
else
  echo "    streaming request answered 200 with SSE frames terminating in [DONE] (body: $STREAM_FILE)"
fi

# Requests are done dispatching; the scripted shutdown (and its socket-release
# assertion) is now a legitimate observable outcome to test.
shutdown_and_verify

# Give any straggler trace lines a moment to flush, then show the log.
sleep 2
echo "==> server log ($LOG_FILE)"
cat "$LOG_FILE"

if [ "$FAILURES" -gt 0 ]; then
  echo "!! oracle failures: $FAILURES" >&2
  exit 1
fi
echo "==> all oracle checks passed"