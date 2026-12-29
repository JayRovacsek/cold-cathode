#!/usr/bin/env bash
source /home/jay/dev/personal/cold-cathode/.tmp/rea/env.sh >/dev/null 2>&1
export PATH="/nix/store/n7v8ykgw081y9xs9mi0bwmwnm6a6zinn-rea-agents-6.8.0/bin:$PATH"
BIN=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
ARCH=/home/jay/dev/personal/cold-cathode/docs/analysis/evidence/halogen-npu/convert-argv
for F in FUN_00252210 FUN_00252480 FUN_0027e640; do
  ( rea function "$BIN" "$F" --evidence_output "$ARCH/func-$F" --format json > "/home/jay/dev/personal/cold-cathode/.tmp/npu-shapes/work/func-$F.json" 2>&1; echo "[func $F] rc=$?" ) &
done
wait
echo FUNC-BATCH-DONE
