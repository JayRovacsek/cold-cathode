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

: "${HALOGEN_API_PORT:=11435}"
: "${HALOGEN_CHECKPOINT:=/srv/halogen-models/qwen38-flash-next-v2.hgn}"
: "${HALOGEN_MTP_HEAD:=/srv/halogen-models/qwen38-flash-next-mtp.hgn}"
export HALOGEN_API_PORT HALOGEN_CHECKPOINT HALOGEN_MTP_HEAD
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
