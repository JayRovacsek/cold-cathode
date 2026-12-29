#!/usr/bin/env bash
# Second boundary battery: scalar/array/document-level JSON classes + convert-side inheritance.
set -u
ROOT=/home/jay/dev/personal/cold-cathode
REF=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
STUB=$ROOT/docs/analysis/evidence/halogen-npu/xrt-stub
OUT=$ROOT/.tmp/npu-shapes/work/probes
mkdir -p "$OUT"

cap() { # cap <name> <content> [extra args...]
  local name=$1 content=$2; shift 2
  mkdir -p "$OUT/$name"
  printf '%s' "$content" > "$OUT/$name/config.json"
  local o="$OUT/$name.out" e="$OUT/$name.err" s="$OUT/$name.status"
  : >"$o"; : >"$e"
  env -i PATH="${PATH:-}" LD_LIBRARY_PATH="$STUB" "$REF" "$@" >"$o" 2>"$e"
  echo "exit=$?" >"$s"
  printf '%-18s %-4s | %s\n' "$name" "$(cat "$s")" "$(cat "$e" | head -c 200 | tr '\n' '|')"
}

cap b-bool-true    '{"model_type": true}'    probe "$OUT/b-bool-true"
cap b-null         '{"model_type": null}'    probe "$OUT/b-null"
cap b-array-doc    '[1,2]'                   probe "$OUT/b-array-doc"
cap b-string-doc   '"just a string"'         probe "$OUT/b-string-doc"
cap b-number-doc   '5'                       probe "$OUT/b-number-doc"
cap b-trailing     '{"model_type": "qwen3_dense"} junk' probe "$OUT/b-trailing"
cap b-convert-junk 'not json at all'         convert "$OUT/b-convert-junk" D O
cap b-convert-arr  '[1,2]'                   convert "$OUT/b-convert-arr" D O
# config.json exists but is a directory (read failure class)
mkdir -p "$OUT/b-config-is-dir/config.json"
: >"$OUT/b-config-is-dir.out"; : >"$OUT/b-config-is-dir.err"
env -i PATH="${PATH:-}" LD_LIBRARY_PATH="$STUB" "$REF" probe "$OUT/b-config-is-dir" >"$OUT/b-config-is-dir.out" 2>"$OUT/b-config-is-dir.err"
echo "exit=$?" >"$OUT/b-config-is-dir.status"
printf '%-18s %-4s | %s\n' b-config-is-dir "$(cat "$OUT/b-config-is-dir.status")" "$(head -c 200 "$OUT/b-config-is-dir.err" | tr '\n' '|')"
echo BATTERY2-DONE
