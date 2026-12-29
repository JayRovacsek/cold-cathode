#!/usr/bin/env bash
# Fire test requests at a RUNNING stack. Start the server first in another
# terminal (scripts/start-server.sh), or just use scripts/run-test.sh which
# starts, tests and stops in one go.
#
# The `all` mode binds the front end to IPv6 `::` (see the server log line
# "listening on :::PORT"), so curl to 127.0.0.1 (IPv4) gets "connection
# refused". This script probes [::1], 127.0.0.1 and localhost and uses the
# first that answers.
set -euo pipefail
# Default matches run-test.sh/start-server.sh — 11435 hosts an ambient foreign
# provider on shared dev hosts (see docs/dev-environment.md).
: "${HALOGEN_API_PORT:=21435}"

HOST=""
for h in "[::1]" "127.0.0.1" "localhost"; do
  # Connectivity check only (no -f): curl exits 0 if the socket connects,
  # regardless of HTTP status, so a 404 on /v1/models still counts as up.
  if curl -s -o /dev/null --connect-timeout 2 "http://$h:$HALOGEN_API_PORT/v1/models" 2>/dev/null; then
    HOST="$h"
    break
  fi
done
if [ -z "$HOST" ]; then
  echo "No front end answering on port $HALOGEN_API_PORT (tried [::1], 127.0.0.1, localhost)."
  echo "Start the server first in another terminal:  scripts/start-server.sh"
  echo "Or run scripts/run-test.sh, which starts, tests and stops in one go."
  exit 1
fi
API="http://$HOST:$HALOGEN_API_PORT"
echo "==> using $API"

echo "==> GET /v1/models"
curl -sS "$API/v1/models" || echo "(models request failed)"
echo

echo "==> short non-streaming request (max_tokens 16)"
curl -sS "$API/v1/chat/completions" \
  -H 'Content-Type: application/json' \
  -d '{"model":"qwen38-flash-next","messages":[{"role":"user","content":"Hi"}],"max_tokens":16,"stream":false}' \
  || echo "(chat request failed)"
echo

echo "==> streaming request (max_tokens 32)"
curl -sN "$API/v1/chat/completions" \
  -H 'Content-Type: application/json' \
  -d '{"model":"qwen38-flash-next","messages":[{"role":"user","content":"Say hello."}],"max_tokens":32,"stream":true}' \
  || echo "(stream request failed)"
echo
