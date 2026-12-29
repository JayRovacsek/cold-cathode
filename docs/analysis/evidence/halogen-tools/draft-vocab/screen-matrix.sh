#!/usr/bin/env bash
# Pre-screen candidate matrix cases: run reference + port on identical args,
# compare rc/stdout/stderr raw (harness-equivalent modulo argv0 normalisation).
set -u
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
FX="$ROOT/crates/cc-halogen-tools/contract-fixtures"
REF=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-tools
SUBJ="$ROOT/target/debug/halogen-tools"
OUT="$ROOT/.tmp/screen"
mkdir -p "$OUT"

screen() { # name args...
  local name="$1"; shift
  rm -f "$OUT/a.lists" "$OUT/b.lists"
  ( cd "$OUT" && env -i PATH="$PATH" "$REF" "$@" ) >"$OUT/ref.out" 2>"$OUT/ref.err"; echo $? >"$OUT/ref.rc"
  ( cd "$OUT" && env -i PATH="$PATH" "$SUBJ" "$@" ) >"$OUT/sub.out" 2>"$OUT/sub.err"; echo $? >"$OUT/sub.rc"
  local ok=1
  for f in rc out err; do
    if ! diff -q "$OUT/ref.$f" "$OUT/sub.$f" >/dev/null; then ok=0; echo "SCREEN FAIL $name [$f]"; diff "$OUT/ref.$f" "$OUT/sub.$f" | head -6; fi
  done
  [ $ok -eq 1 ] && echo "SCREEN OK $name"
  rm -f "$OUT/a.lists" "$OUT/b.lists"
}

screen dv-cat3        draft-vocab "$OUT/a.lists" "$FX/dv-cat3.jsonl"
screen dv-tinybase   draft-vocab "$OUT/a.lists" "$FX/dv-tinybase.jsonl"
screen dv-vid7       draft-vocab "$OUT/a.lists" "$FX/dv-tinybase.jsonl" --vocab-id 7
screen dv-unknown    draft-vocab "$OUT/a.lists" "$FX/dv-cat3.jsonl" --bogus
screen dv-dangling   draft-vocab "$OUT/a.lists" "$FX/dv-cat3.jsonl" --added
screen dv-added-zero draft-vocab "$OUT/a.lists" "$FX/dv-cat3.jsonl" --added 248050:248050
screen dv-added-rev  draft-vocab "$OUT/a.lists" "$FX/dv-cat3.jsonl" --added 248077:248044
screen dv-added-neg  draft-vocab "$OUT/a.lists" "$FX/dv-cat3.jsonl" --added -1:5
screen dv-vocab-junk draft-vocab "$OUT/a.lists" "$FX/dv-cat3.jsonl" --vocab xyz
screen dv-vocab-prefix draft-vocab "$OUT/a.lists" "$FX/dv-cat3.jsonl" --vocab 12x34 --added 10:20
screen dv-notjson    draft-vocab "$OUT/a.lists" "$FX/dv-notjson.jsonl"
screen dv-toparray   draft-vocab "$OUT/a.lists" "$FX/dv-toparray.jsonl"
screen dv-trailcomma draft-vocab "$OUT/a.lists" "$FX/dv-trailingcomma.jsonl"
screen dv-boolid     draft-vocab "$OUT/a.lists" "$FX/dv-boolid.jsonl"
screen dv-nullids    draft-vocab "$OUT/a.lists" "$FX/dv-nullids.jsonl"
screen dv-floatid    draft-vocab "$OUT/a.lists" "$FX/dv-floatid.jsonl"
screen dv-sciid      draft-vocab "$OUT/a.lists" "$FX/dv-sciid.jsonl"
screen dv-negid      draft-vocab "$OUT/a.lists" "$FX/dv-negid.jsonl"
screen dv-wrapid     draft-vocab "$OUT/a.lists" "$FX/dv-wrapid.jsonl"
screen dv-sentinel   draft-vocab "$OUT/a.lists" "$FX/dv-sentinel.jsonl"
screen dv-oob-top    draft-vocab "$OUT/a.lists" "$FX/dv-oob-id.jsonl"
screen dv-numcat     draft-vocab "$OUT/a.lists" "$FX/dv-numcat.jsonl"
screen dv-nested     draft-vocab "$OUT/a.lists" "$FX/dv-nested.jsonl"
screen dv-gzip       draft-vocab "$OUT/a.lists" "$FX/dv-gzip.jsonl.gz"
screen dv-emptyroster draft-vocab "$OUT/a.lists" "$FX/dv-emptyroster.jsonl"
screen dv-dupkey     draft-vocab "$OUT/a.lists" "$FX/dv-dupkey.jsonl"
screen dv-bound260   draft-vocab "$OUT/a.lists" "$FX/dv-bound260.jsonl"
screen dv-bound260-ok draft-vocab "$OUT/a.lists" "$FX/dv-bound260.jsonl" --vocab 300000
screen dv-cannot-write draft-vocab "$OUT/nodir/x.lists" "$FX/dv-tinybase.jsonl"
screen paired-inf    paired "$FX/nf-inf.bin" "$FX/nf-zeros.bin"
screen paired-inf-js paired "$FX/nf-inf.bin" "$FX/nf-zeros.bin" --json
screen paired-pnan   paired "$FX/nf-pnan.bin" "$FX/nf-nnan.bin"
screen paired-pnan-js paired "$FX/nf-pnan.bin" "$FX/nf-nnan.bin" --json
screen paired-mix    paired "$FX/nf-mix.bin" "$FX/nf-zeros.bin"
screen paired-mix-js paired "$FX/nf-mix.bin" "$FX/nf-zeros.bin" --json
screen paired-short  paired "$FX/nf2-inf.bin" "$FX/nf-zeros.bin"
screen paired-short-js paired "$FX/nf2-inf.bin" "$FX/nf-zeros.bin" --json
screen paired-zeros  paired "$FX/nf-zeros.bin" "$FX/nf-zeros.bin"
# Regression set: the five PRE-EXISTING draft-vocab matrix cases.
screen legacy-alpha     draft-vocab "$OUT/a.lists" "$FX/dv-alpha.jsonl"
screen legacy-badkeys   draft-vocab "$OUT/a.lists" "$FX/dv-badkeys.jsonl"
screen legacy-badjson   draft-vocab "$OUT/a.lists" "$FX/dv-badjson.jsonl"
screen legacy-added-junk draft-vocab "$OUT/a.lists" "$FX/dv-alpha.jsonl" --added z
screen legacy-added-outside draft-vocab "$OUT/a.lists" "$FX/dv-alpha.jsonl" --vocab 100
screen dv-vocab-prefix-bound draft-vocab "$OUT/a.lists" "$FX/dv-tinybase.jsonl" --vocab 12x34 --added 5:10
screen dv-cannot-write2   draft-vocab "$OUT/nodir2/x.lists" "$FX/dv-tinybase.jsonl"
screen dv-oob-topword    draft-vocab "$OUT/a.lists" "$FX/dv-oob-id.jsonl"
echo SCREEN-DONE
