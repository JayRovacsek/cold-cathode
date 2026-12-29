#!/usr/bin/env bash
# Start the cold-cathode stack (engine + front end) in the foreground with
# MTP and the port-original trace channel enabled. Watch this terminal for
# the `trace:` lines when a request arrives. Run scripts/send-request.sh in
# a second terminal to fire the test requests.
#
# Override any value by exporting it before calling, e.g.
#   HALOGEN_API_PORT=8731 scripts/start-server.sh
set -euo pipefail
cd "$(dirname "$0")/.."

command -v curl >/dev/null 2>&1 || { echo "start-server: curl not on PATH" >&2; exit 1; }

# Default deliberately AWAY from 11435: an ambient foreign API provider
# (Ollama-style) listens there on shared dev hosts, so a stack booted at the
# colliding default would fight the stranger for the endpoint (see
# run-test.sh's occupancy guard and docs/dev-environment.md). 21435 sits
# below this host's ephemeral allocation band.
: "${HALOGEN_API_PORT:=21435}"
: "${HALOGEN_CHECKPOINT:=/srv/halogen-models/qwen38-flash-next-v2.hgn}"
: "${HALOGEN_MTP_HEAD:=/srv/halogen-models/qwen38-flash-next-mtp.hgn}"
if ! [[ "$HALOGEN_API_PORT" =~ ^[1-9][0-9]*$ ]]; then
  echo "start-server: HALOGEN_API_PORT must be a positive integer (got: $HALOGEN_API_PORT)" >&2
  exit 2
fi
export HALOGEN_API_PORT HALOGEN_CHECKPOINT HALOGEN_MTP_HEAD

# Pre-boot occupancy guard: refuse to start when anything already ACCEPTS on
# the API port, so we never displace or smoke-test a foreign endpoint.
for guard_host in "[::1]" "127.0.0.1"; do
  if curl -s -o /dev/null --connect-timeout 1 "http://$guard_host:$HALOGEN_API_PORT/" 2>/dev/null; then
    echo "start-server: something already listens on [$guard_host]:$HALOGEN_API_PORT; pick a free port (set HALOGEN_API_PORT)" >&2
    exit 3
  fi
done
# Bind the front end to IPv4 so clients that dial 127.0.0.1 (e.g. opencode)
# reach it; the reference default `::` is IPv6-only in practice.
: "${HALOGEN_API_BIND:=0.0.0.0}"
export HALOGEN_API_BIND
export HALOGEN_MTP=1 HALOGEN_TRACE=1 HALOGEN_LOG=info

# Build unless SKIP_BUILD=1 (cached, fast when the source is unchanged).
if [ "${SKIP_BUILD:-0}" != "1" ]; then
  echo "==> nix build .#cold-cathode"
  nix build .#cold-cathode
fi

echo "==> starting ./result/bin/cold-cathode all (MTP=1, TRACE=1, API $HALOGEN_API_PORT)"
exec ./result/bin/cold-cathode all
