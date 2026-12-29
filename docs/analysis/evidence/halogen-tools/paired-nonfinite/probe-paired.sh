#!/usr/bin/env bash
# Live differential probe for the paired non-finite arms (scratch twin of the
# drift corpus's capture.sh, narrowed to the parity workstream).
# usage: probe-paired.sh <binary> <label>   -> ref-captures/<label>/<case>/{out,err,rc}
set -u
BIN="$1"
LABEL="$2"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ARMS="$HERE/arms"
OUT="$HERE/ref-captures/$LABEL"
mkdir -p "$OUT"

run_case() { # name arg1 arg2 ...
  local name="$1"; shift
  local dir="$OUT/$name"
  mkdir -p "$dir"
  env -i PATH="$PATH" "$BIN" "$@" >"$dir/out" 2>"$dir/err"
  echo $? >"$dir/rc"
}

pairs=(
  "nz-inf-inf:nz-inf-inf.bin:nz-inf-inf-b.bin"
  "pz-inf-zero:pz-inf-zero-a.bin:pz-inf-zero-b.bin"
  "pz-neginf-zero:pz-neginf-zero-a.bin:pn-zero-b.bin"
  "pn-posnan-zero:pn-posnan-zero-a.bin:pn-zero-b.bin"
  "pn-nanneg-zero:pn-nanneg-zero-a.bin:pn-zero-b.bin"
  "mix-inf:mix-inf-a.bin:mix-inf-b.bin"
  "n2-inf:n2-inf-a.bin:n2-zero-b.bin"
)
for entry in "${pairs[@]}"; do
  IFS=: read -r name fa fb <<<"$entry"
  run_case "$name" paired "$ARMS/$fa" "$ARMS/$fb"
  run_case "$name-json" paired "$ARMS/$fa" "$ARMS/$fb" --json
done
# Custom labels: pin every prose interpolation site (band/quartile headers,
# the paragraph, the summary winner label, the arm lines) [RV].
run_case labels-custom paired "$ARMS/pn-posnan-zero-a.bin" "$ARMS/pn-zero-b.bin" --label-a ALPHA --label-b BETA
run_case labels-custom-json paired "$ARMS/pn-posnan-zero-a.bin" "$ARMS/pn-zero-b.bin" --label-a ALPHA --label-b BETA --json
echo "probe done: $OUT"