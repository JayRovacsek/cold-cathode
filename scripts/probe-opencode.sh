#!/usr/bin/env bash
# Reproduce an opencode-style request against a RUNNING stack (start
# scripts/start-server.sh in another terminal first). opencode sends a large
# system prompt + tool definitions with stream:true; this mimics that and
# times each stage so we can see whether the stall is the prompt replay.
#
# Probes [::1] first (the reference `::` bind), then 127.0.0.1, localhost.
set -euo pipefail
# Default matches run-test.sh/start-server.sh — 11435 hosts an ambient foreign
# provider on shared dev hosts (see docs/dev-environment.md).
: "${HALOGEN_API_PORT:=21435}"

HOST=""
for h in "[::1]" "127.0.0.1" "localhost"; do
  if curl -s -o /dev/null --connect-timeout 2 "http://$h:$HALOGEN_API_PORT/v1/models" 2>/dev/null; then
    HOST="$h"
    break
  fi
done
if [ -z "$HOST" ]; then
  echo "No front end on port $HALOGEN_API_PORT. Start scripts/start-server.sh first."
  exit 1
fi
API="http://$HOST:$HALOGEN_API_PORT"
echo "==> using $API"

# Stage 1: tiny prompt (baseline — should answer quickly).
echo "==> stage 1: tiny non-streaming (max_tokens 8)"
t0=$(date +%s)
curl -sS --max-time 120 "$API/v1/chat/completions" \
  -H 'Content-Type: application/json' \
  -d '{"model":"qwen38-flash-next","messages":[{"role":"user","content":"Hi"}],"max_tokens":8,"stream":false}' \
  || echo "(failed)"
echo " [$(($(date +%s) - t0))s]"

# Stage 2: opencode-style — a ~few-hundred-token system prompt + a tool def,
# streaming. This is what opencode actually sends. Times to first byte.
echo "==> stage 2: opencode-style streaming (system + tools, max_tokens 64)"
SYS="You are an AI coding assistant operating inside an agent harness. You have access to tools for reading files, running shell commands, editing files, and searching the codebase. Use tools when needed. Be concise. Follow the user's instructions precisely. When you need to inspect the project, call the appropriate tool rather than guessing. Keep responses focused and avoid unnecessary preamble."
TOOLS='[{"type":"function","function":{"name":"bash","description":"Run a shell command","parameters":{"type":"object","properties":{"command":{"type":"string"}},"required":["command"]}}}]'
BODY=$(printf '{"model":"qwen38-flash-next","messages":[{"role":"system","content":"%s"},{"role":"user","content":"List the files in the project root."}],"tools":%s,"max_tokens":64,"stream":true}' "$SYS" "$TOOLS")
t0=$(date +%s)
curl -sN --max-time 180 "$API/v1/chat/completions" \
  -H 'Content-Type: application/json' \
  -d "$BODY" \
  || echo "(failed or timed out)"
echo " [$(($(date +%s) - t0))s]"
