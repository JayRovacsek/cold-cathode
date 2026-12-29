#!/usr/bin/env bash
# Regeneration script for the REVIEW ATTESTATION blocks in
# docs/analysis/evidence/halogen-npu/convert-argv/live-probes/transcripts.txt
# (2026-12-29 adversarial review; scratch — cited-not-committed, like the lane's
# own .tmp/npu-shapes scripts). Rebuilds the witness fixtures under
# .tmp/npu-review/witness/ and re-executes each probe against the gcroot-
# canonical v0.22.3 reference under the committed xrt-stub.
set -euo pipefail
ROOT=/home/jay/dev/personal/cold-cathode
REF=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
STUB="$ROOT/docs/analysis/evidence/halogen-npu/xrt-stub"
W="$ROOT/.tmp/npu-review/witness"

[ "$(sha256sum "$REF" | cut -d' ' -f1)" = "98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f" ] || {
  echo "FATAL: reference hash drift" >&2; exit 9; }

# Citation-gap trio (probe transcripts the derivation cited but never archived).
mkdir -p "$W/b-dup-keys" "$W/b-mt-array" "$W/b-mt-obj"
printf '{"model_type": "qwen3_dense", "model_type": "lfm3"}' > "$W/b-dup-keys/config.json"
printf '{"model_type": [1]}'                                  > "$W/b-mt-array/config.json"
printf '{"model_type": {}}'                                  > "$W/b-mt-obj/config.json"

# Flux2-Klein fixtures (sniffer + transformer ladder + precedence + near-miss).
mkdir -p "$W"/{flux2-sniff,flux2-nearmiss,flux2-junk,flux2-badjson} \
         "$W/flux2-tf/transformer" "$W/flux2-tfe/transformer" \
         "$W/flux2-tfj/transformer" "$W/flux2-plus-lfm3"
printf '{"_class_name": "Flux2KleinPipeline"}'                        > "$W/flux2-sniff/model_index.json"
printf '{"_class_name": "flux2kleinpipeline"}'                        > "$W/flux2-nearmiss/model_index.json"
printf '{"_class_name": "Flux2KleinPipeline", "zzz": [1,2,3], "note": "anything"}' > "$W/flux2-junk/model_index.json"
printf '{"_class_name": "Flux2'                                       > "$W/flux2-badjson/model_index.json"
printf '{"_class_name": "Flux2KleinPipeline"}'                        > "$W/flux2-tf/model_index.json"
printf '{}'                                                           > "$W/flux2-tf/transformer/config.json"
printf '{"_class_name": "Flux2KleinPipeline"}'                        > "$W/flux2-tfe/model_index.json"
printf '{"_class_name": "Flux2KleinPipeline"}'                        > "$W/flux2-tfj/model_index.json"
printf 'not json'                                                     > "$W/flux2-tfj/transformer/config.json"
printf '{"_class_name": "Flux2KleinPipeline"}'                        > "$W/flux2-plus-lfm3/model_index.json"
printf '{"model_type": "lfm3"}'                                      > "$W/flux2-plus-lfm3/config.json"

run() { printf '\n== %s\n' "$*"; env -i LD_LIBRARY_PATH="$STUB" "$@" || true; }

run "$REF" probe    "$W/b-dup-keys"
run "$REF" probe    "$W/b-mt-array"
run "$REF" probe    "$W/b-mt-obj"
run "$REF" probe    "$W/flux2-sniff"
run "$REF" probe    "$W/flux2-nearmiss"
run "$REF" probe    "$W/flux2-sniff" --form qad
run "$REF" probe    "$W/flux2-junk"
run "$REF" convert  "$W/flux2-sniff" /nonexistent /nonexistent
run "$REF" convert  "$W/flux2-tfe"   /nonexistent /nonexistent
run "$REF" convert  "$W/flux2-tfj"   /nonexistent /nonexistent          # tf == "not json"
printf '5'                                                              > "$W/flux2-tfj/transformer/config.json"
run "$REF" convert  "$W/flux2-tfj"   /nonexistent /nonexistent          # tf == 5 → shape gate
run "$REF" probe    "$W/flux2-plus-lfm3"
run "$REF" convert  "$W/flux2-plus-lfm3" /nonexistent /nonexistent
run "$REF" probe    "$W/flux2-plus-lfm3" --form qad