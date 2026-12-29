#!/usr/bin/env bash
source /home/jay/dev/personal/cold-cathode/.tmp/rea/env.sh >/dev/null 2>&1
export PATH="/nix/store/n7v8ykgw081y9xs9mi0bwmwnm6a6zinn-rea-agents-6.8.0/bin:$PATH"
BIN=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
W=/home/jay/dev/personal/cold-cathode/.tmp/npu-shapes/work
for A in 0x465ef4 0x46e648 0x46e5c0 0x465f0f 0x465eae 0x465ea3; do
  ( rea xrefs "$BIN" --address "$A" --format json > "$W/xref-$A.json" 2> "$W/xref-$A.err"; echo "[xref $A] rc=$?" ) &
done
wait
echo BATCH-DONE
