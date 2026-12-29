#!/usr/bin/env bash
# Live ground-truth probes: halogen-npu v0.22.3 reference under the xrt-stub,
# for the decompile-derived convert/probe argv shapes (including the
# interleaved ones the port deferred). Mimics the contract-runner env:
# env -i + PATH + the case LD_LIBRARY_PATH stub. Transcripts land in
# .tmp/npu-shapes/work/probes/ (one .out/.err/.status triplet per case).
set -u
ROOT=/home/jay/dev/personal/cold-cathode
REF=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
STUB=$ROOT/docs/analysis/evidence/halogen-npu/xrt-stub
OUT=$ROOT/.tmp/npu-shapes/work/probes
FIX=$OUT/lfm3-min
mkdir -p "$OUT"
mkdir -p "$FIX"
printf '{"model_type": "lfm3"}\n' > "$FIX/config.json"

probe() {
  local name=$1; shift
  local o="$OUT/$name.out" e="$OUT/$name.err" s="$OUT/$name.status"
  : >"$o"; : >"$e"
  env -i PATH="${PATH:-}" LD_LIBRARY_PATH="$STUB" "$REF" "$@" >"$o" 2>"$e"
  echo "exit=$?" >"$s"
  printf '%-26s %-4s | %s\n' "$name" "$(cat "$s")" "$(head -c 150 "$e" | tr '\n' '|')"
}

# Derivation sanity: positionals are raw argv slots; tail grammar starts at word 4.
probe s1-interleave-form-qad      convert --form qad M D O
probe s2-interleave-aaaa          convert AAAA --form BBBB CCCC DDDD EEEE
# Mid-walk guard ordering (the port's deferred divergence).
probe s3-qad-then-bogus           convert /nonexistent /nonexistent /nonexistent --form qad --bogus
probe s4-qad-then-form-zz         convert /nonexistent /nonexistent /nonexistent --form qad --form zz
probe s4b-bogus-then-qad          convert /nonexistent /nonexistent /nonexistent --bogus --form qad
# Guard-pass branches with a crafted lfm3-marker dir.
probe s5-probe-lfm3-rung1         probe "$FIX" --form qad
probe s6-convert-lfm3-qad         convert "$FIX" /nonexistent /nonexistent --form qad
probe s6b-probe-lfm3-plain        probe "$FIX"
# Blind-pairing evidence (operand may itself be flag-shaped).
probe s9-name-eats-form           convert M D O --name --form x y
probe s10-aud-eats-ifstale        convert M D O --aud --if-stale
# Boundary words.
probe s11-empty-word              convert M D O ""
probe s12-vis-as-devices-slot     convert M --vis D O
# Regressions (already-contracted shapes must not move).
probe s13-clean-nonexistent       convert /nonexistent /nonexistent /nonexistent
probe s14-probe-bogus             probe --bogus
probe s15-probe-form-zz           probe /nonexistent --form zz
echo PROBES-DONE
