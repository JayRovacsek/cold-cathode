#!/usr/bin/env bash
# Unified draft-vocab probe runner. Identical invocation shape for the
# reference binary and the Rust port so captures diff byte-for-byte.
# usage: probe-dv5.sh <binary> <label>   (label: capture subdir, e.g. dv5ref)
set -u
BIN="$1"
LABEL="$2"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"   # .tmp/tools-parity
MAN="$ROOT/dv5-manifest.tsv"
CAP="$ROOT/ref-captures/$LABEL"
mkdir -p "$CAP" "$ROOT/dv5-out"

run_case() { # name args...
  local name="$1"; shift
  local dir="$CAP/$name"
  rm -rf "$dir"; mkdir -p "$dir"
  local out="$ROOT/dv5-out/live.lists"
  local relout="dv5-out/live.lists"
  case "$name" in
    w38-badout) relout="dv5-out/nope/x.lists" ;;
  esac
  rm -f "$out"
  ( cd "$ROOT" && env -i PATH="$PATH" HOME=/home/jay "$BIN" draft-vocab "$relout" "$@" ) \
    >"$dir/out" 2>"$dir/err"
  echo $? >"$dir/rc"
  date -u +%Y-%m-%dT%H:%M:%SZ >"$dir/ts"
  if [ -f "$out" ]; then
    cp "$out" "$dir/lists.snap"
    sha256sum "$out" | cut -d' ' -f1 >"$dir/lists.sha"
    stat -c%s "$out" >"$dir/lists.size"
    rm -f "$out"
  fi
}

while IFS=$'\t' read -r -a parts; do
  [ "${#parts[@]}" -eq 0 ] && continue
  name="${parts[0]}"
  args=()
  for a in "${parts[@]:1}"; do
    a="${a//@P@/dv5-probes}"
    a="${a//@O@/dv5-out}"
    args+=("$a")
  done
  run_case "$name" "${args[@]}"
done < "$MAN"

echo "dv5 captures: $CAP ($(ls "$CAP" | wc -l) cases)"
