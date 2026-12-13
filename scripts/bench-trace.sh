#!/usr/bin/env bash
# Timed benchmark against a cold-cathode stack: boots the engine + front end
# in the background, fires N timed chat requests, then harvests the
# HALOGEN_TRACE lines the engine writes to its stderr (captured into
# .tmp/bench-trace-<stamp>/) into a per-run latency summary: first-token
# latency and tokens/s per request.
#
# Guardrails (deliberately conservative — the weight set is huge):
#   * refuses to boot unless the checkpoint exists AND the host's available
#     memory comfortably exceeds the checkpoint's size (weights are resident);
#   * refuses on a GPU-less host (the engine exits before binding there);
#   * never touches system temp dirs — every artefact lives in .tmp/.
#
# Usage:
#   scripts/bench-trace.sh              # precondition-check + live run
#   MODE=dry scripts/bench-trace.sh     # precondition-check only
#   REQUESTS=5 TOKENS=32 scripts/bench-trace.sh
# Override any default by exporting it first: HALOGEN_API_PORT,
# HALOGEN_CHECKPOINT, HALOGEN_MTP_HEAD, SKIP_BUILD, BENCH_FORCE=1.
set -euo pipefail
cd "$(dirname "$0")/.."

REQUESTS="${REQUESTS:-3}"
TOKENS="${TOKENS:-16}"
MODE="${MODE:-live}"

# Validate the numeric overrides before anything expensive starts (a bad
# value would otherwise fail mid-loop after the stack is already booted).
[[ "$REQUESTS" =~ ^[1-9][0-9]*$ ]] || { echo "REQUESTS must be a positive integer (got: $REQUESTS)" >&2; exit 2; }
[[ "$TOKENS" =~ ^[1-9][0-9]*$ ]] || { echo "TOKENS must be a positive integer (got: $TOKENS)" >&2; exit 2; }
: "${HALOGEN_API_PORT:=11436}"
: "${HALOGEN_CHECKPOINT:=/srv/halogen-models/qwen38-flash-next-v2.hgn}"
: "${HALOGEN_MTP_HEAD:=/srv/halogen-models/qwen38-flash-next-mtp.hgn}"

die() {
  echo "bench-trace: $*" >&2
  exit 1
}

# ---------------------------------------------------------------------------
# Preconditions (both MODE=dry and live runs check these).
# ---------------------------------------------------------------------------

echo "==> checking preconditions"

# 1. Checkpoint present, and its resident footprint fits the host memory.
if [ ! -f "$HALOGEN_CHECKPOINT" ]; then
  if [ "$MODE" = "dry" ]; then
    echo "    (dry run) checkpoint $HALOGEN_CHECKPOINT is MISSING — a live run would stop here"
  else
    die "checkpoint not found: $HALOGEN_CHECKPOINT (set HALOGEN_CHECKPOINT)"
  fi
else
  WEIGHT_BYTES=$(stat -c %s "$HALOGEN_CHECKPOINT")
  AVAIL_KB=$(awk '/^MemAvailable:/ {print $2}' /proc/meminfo)
  # Require the available memory to exceed the weight size by 10 % (the
  # mapped pages plus the runtime heap must not thrash the page cache).
  if awk -v w="$WEIGHT_BYTES" -v a="$AVAIL_KB" 'BEGIN {exit !(a * 1024 < w * 1.1)}'; then
    if [ "$MODE" = "dry" ]; then
      echo "    (dry run) only $((AVAIL_KB / 1024 / 1024)) GiB available vs a $((WEIGHT_BYTES / 1024 / 1024 / 1024)) GiB weight set — a live run would stop here (BENCH_FORCE=1 overrides)"
    elif [ "${BENCH_FORCE:-0}" != "1" ]; then
      die "insufficient headroom: $((AVAIL_KB / 1024 / 1024)) GiB available, checkpoint is $((WEIGHT_BYTES / 1024 / 1024 / 1024)) GiB (set BENCH_FORCE=1 to proceed anyway)"
    fi
  else
    echo "    memory headroom OK: $((AVAIL_KB / 1024 / 1024)) GiB available"
  fi
fi

# 2. GPU: the engine's serve path exits 1 before binding on a GPU-less host.
if [ ! -e /dev/kfd ] && [ ! -e /dev/dri ]; then
  if [ "$MODE" = "dry" ]; then
    echo "    (dry run) no /dev/kfd or /dev/dri — a live run would stop here"
  else
    die "no ROCm device on this host (/dev/kfd, /dev/dri missing): the engine will not bind"
  fi
fi

# 3. MTP head is optional: enable MTP only when the head file is staged.
if [ -f "$HALOGEN_MTP_HEAD" ]; then
  export HALOGEN_MTP=1
  echo "    MTP head staged: enabling HALOGEN_MTP=1"
else
  export HALOGEN_MTP=0
  echo "    (MTP head $HALOGEN_MTP_HEAD absent: running without MTP)"
fi

if [ "$MODE" = "dry" ]; then
  echo "==> dry run: preconditions checked; no stack would be booted in this environment"
  exit 0
fi

# ---------------------------------------------------------------------------
# Live run: build, boot, probe, fire N requests, harvest TRACE.
# ---------------------------------------------------------------------------

OUT=".tmp/bench-trace-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$OUT"
LOG_FILE="$OUT/server.log"

export HALOGEN_API_PORT HALOGEN_CHECKPOINT HALOGEN_MTP_HEAD
# Bind the front end to IPv4 so the local curl client reaches it (the
# reference default `::` is IPv6-only in practice on this host).
: "${HALOGEN_API_BIND:=0.0.0.0}"
export HALOGEN_API_BIND
# The benchmark *is* the diagnostics consumer: this is the only channel the
# script reads back (the engine's stderr lands in LOG_FILE via the launcher).
export HALOGEN_TRACE=1 HALOGEN_LOG=info

if [ "${SKIP_BUILD:-0}" != "1" ]; then
  echo "==> nix build .#cold-cathode"
  nix build .#cold-cathode
fi

echo "==> starting stack in background (log: $LOG_FILE)"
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

echo "==> waiting for API on $HALOGEN_API_PORT (cold load can take minutes)"
HOST=""
for i in $(seq 1 300); do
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
[ -n "$HOST" ] || die "front end never answered on port $HALOGEN_API_PORT (see $LOG_FILE)"
API="http://$HOST:$HALOGEN_API_PORT"

# Cycle a few short prompts so each request's token budget is honoured from a
# different cold-prefix state; time each round-trip wall clock client-side.
PROMPTS=("Hi" "Say hello." "Describe a vacuum tube amplifier.")
echo "==> firing $REQUESTS requests (max_tokens $TOKENS)"
for n in $(seq 1 "$REQUESTS"); do
  CONTENT=${PROMPTS[$(((n - 1) % ${#PROMPTS[@]}))]}
  BODY=$(printf '{"model":"qwen38-flash-next","messages":[{"role":"user","content":"%s"}],"max_tokens":%d,"stream":false}' "$CONTENT" "$TOKENS")
  START_NS=$(date +%s%N)
  RESP_FILE="$OUT/response-$n.json"
  if curl -sS --max-time 3600 "$API/v1/chat/completions" \
    -H 'Content-Type: application/json' \
    -d "$BODY" -o "$RESP_FILE"; then
    ELAPSED_MS=$(( ($(date +%s%N) - START_NS) / 1000000 ))
    echo "    request $n: wall ${ELAPSED_MS} ms (body: $RESP_FILE)"
  else
    echo "    request $n FAILED (see $LOG_FILE)"
  fi
done

# Harvest the engine's TRACE lines out of the combined log and summarise the
# per-request lifecycle marks (first token latency + throughput from the
# `request complete` lines).
TRACE_FILE="$OUT/trace-lines.txt"
grep -F " trace: " "$LOG_FILE" >"$TRACE_FILE" || true
echo
echo "==> collected $(wc -l < "$TRACE_FILE") TRACE lines into $TRACE_FILE"
awk '
  /first token .* after [0-9]+ ms/ {
    match($0, /after [0-9]+ ms/); ttft = substr($0, RSTART + 6, RLENGTH - 9) + 0
    ttft_sum += ttft; ttft_n++; next
  }
  /request complete/ {
    if (match($0, /\([0-9.]+ tok\/s\)/)) {
      rate = substr($0, RSTART + 1, RLENGTH - 7) + 0
      rate_sum += rate; rate_n++
    }
    match($0, /[0-9]+ tokens/); toks = substr($0, RSTART, RLENGTH - 7) + 0
    gen_sum += toks
    next
  }
  END {
    if (ttft_n) printf "first-token latency: mean %d ms over %d requests\n", ttft_sum / ttft_n, ttft_n
    else print "first-token latency: no samples"
    if (rate_n) printf "throughput: mean %.2f tok/s over %d requests\n", rate_sum / rate_n, rate_n
    else print "throughput: no samples"
    printf "generated tokens total: %d\n", gen_sum
  }
' "$TRACE_FILE"
echo "==> done (artefacts: $OUT)"
