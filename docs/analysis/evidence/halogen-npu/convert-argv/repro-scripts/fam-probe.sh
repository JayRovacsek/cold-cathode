#!/usr/bin/env bash
# Family-dispatch probes: what the reference's checkpoint inspection says for
# crafted model_type classes (plain probe; convert inherits the same walk).
set -u
ROOT=/home/jay/dev/personal/cold-cathode
REF=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
STUB=$ROOT/docs/analysis/evidence/halogen-npu/xrt-stub
OUT=$ROOT/.tmp/npu-shapes/work/probes
mkdir -p "$OUT"

fam() {
  local name=$1 content=$2
  mkdir -p "$OUT/$name"
  printf '%s' "$content" > "$OUT/$name/config.json"
  local o="$OUT/$name.out" e="$OUT/$name.err" s="$OUT/$name.status"
  : >"$o"; : >"$e"
  env -i PATH="${PATH:-}" LD_LIBRARY_PATH="$STUB" "$REF" probe "$OUT/$name" >"$o" 2>"$e"
  echo "exit=$?" >"$s"
  printf '%-14s %-4s | %s\n' "$name" "$(cat "$s")" "$(cat "$e" | head -c 220 | tr '\n' '|')"
}

fam fam-qwen3-dense   '{"model_type": "qwen3_dense"}'
fam fam-qwen35-hybrid '{"model_type": "qwen35_hybrid"}'
fam fam-empty-obj     '{}'
fam fam-junk          'not json at all'
fam fam-wrong-type    '{"model_type": 5}'
fam fam-no-model-type '{"foo": 1}'
fam fam-lfm3-upper    '{"model_type": "LFM3"}'
echo FAMDONE
