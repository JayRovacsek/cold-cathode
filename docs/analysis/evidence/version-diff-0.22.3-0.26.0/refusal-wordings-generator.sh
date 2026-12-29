#!/usr/bin/env bash
# extract-refusals.sh -- mechanically capture operator-facing wordings from the pinned entrypoint.
set -uo pipefail
EV=docs/analysis/evidence/version-diff-0.22.3-0.26.0
S=.tmp/vdiff23
EP=$S/src-v0.26.0/deploy/entrypoint.sh
OUT="$EV/refusal-wordings-0.26.0.txt"

{
cat <<HDR
# refusal-wordings-0.26.0.txt -- exact operator-facing wordings introduced or rewritten by v0.26.0's
# deploy/entrypoint.sh, captured MECHANICALLY from the pinned tag file (zero hand transcription).
# Format: [CATEGORY] LABEL @ L<lineno>:<verbatim line>. Category A = hard refusal (start refused);
# B = non-fatal stderr notice; C = startup announcement / behavioural line. Continuation sentences
# sharing a logical message appear as their OWN echo lines immediately following the quoted one
# (open the line number against entrypoint-v0.26.0.sh for the full paragraph). Line numbers are
# against deploy/entrypoint.sh @ v0.26.0 (commit 7eb2e888e2b37d4794cbee1e634999dd3ddca185).

===============================================================================
CATEGORY A -- HARD REFUSALS / FAIL-FAST
===============================================================================
HDR

grab () {  # grab <label> <category> <fixed-string-fingerprint>
  label="$1"; grp="$2"; fp="$3"
  match=$(grep -nF -- "$fp" "$EP" || true)
  if [ -z "$match" ]; then
    printf '[%s] %s @ FINGERPRINT-NOT-FOUND: %s\n\n' "$grp" "$label" "$fp"
    return
  fi
  printf '%s\n' "$match" | while IFS= read -r m; do
    ln=${m%%:*}; rest=${m#*:}
    printf '[%s] %s @ L%s:%s\n\n' "$grp" "$label" "$ln" "$rest"
  done
}

grab "GGUF architecture refusal (gguf_flash_only; wired into check_gguf AND the convert front-door path)" A "GGUF of architecture"
grab "GGUF geometry-mismatch refusal" A "expected \$want; this image reads"
grab "GGUF geometry-mismatch refusal, remedy line" A "makes one from BF16 safetensors"
grab "Wrong-GGUF-under-qwen4a3-build refusal (rewritten: now names BOTH ht4 and ht5)" A "this build serves qwen4-35b-a3b-ht4.hgn and qwen4-35b-a3b-ht5.hgn only"
grab "Usage hint rewritten for ht5 (image-engines block)" A "It serves Qwen4-35B-A3B too"
grab "Unknown HALOGEN_DRAFTER mode refusal" A "is not a Qwen4-35B-A3B drafter mode"
grab "HALOGEN_DRAFTER=block combined with HALOGEN_DF2_FILE=none/0 refusal" A "cannot be combined with HALOGEN_DF2_FILE="
grab "HALOGEN_DF2_FILE names a nonexistent file refusal" A 'HALOGEN_DF2_FILE=$HALOGEN_DF2_FILE does not exist.'
grab "HALOGEN_DRAFTER=block on a non-Qwen4-35B-A3B id refusal" A "applies to Qwen4-35B-A3B checkpoints only"
grab "Block drafter requested but sidecar absent refusal" A "requested, but \$Q4_DF2_NAME"
grab "Loom HALOGEN_KV_SLOTS non-positive-integer refusal" A "is the most requests served at once"
grab "Loom model.json with no usable model.id refusal" A "names no usable model.id"

echo "==============================================================================="
echo "CATEGORY B -- NON-FATAL NOTICES"
echo "==============================================================================="

grab "HALOGEN_THINK_PRESENCE_PENALTY dropped for non-qwen4a3 geometries (notice only)" B "it is not applied to this model"
grab "ht5 checkpoint: draft-head fallback when the block sidecar is absent" B "the draft head drafts instead"
grab "HALOGEN_DRAFTER=mtp ignores HALOGEN_DF2_FILE notice" B "ignoring HALOGEN_DF2_FILE"

echo "==============================================================================="
echo "CATEGORY C -- STARTUP ANNOUNCEMENTS / BEHAVIOURAL LINES"
echo "==============================================================================="

grab "Loom dispatch banner (flash_serve-loom engine selection)" C "serving the Loom program"
grab "Loom served-model-id echo" C "served model id \$HALOGEN_MODEL_ID"
grab "Loom self-tokenising package note (image/recognition/speech/mesh kinds)" C "handles its own tokenization"
grab "Loom own-tokenizer-instead-of-/tokenizer note" C "no /tokenizer mount, using the Loom program"
grab "Block drafter fetch announcement" C "fetching the block drafter"
grab "Block drafter fetch failure notice" C "was not fetched"
grab "Block drafter active line (HALOGEN_DF2_FILE env-path form)" C "(HALOGEN_DF2_FILE)\""
grab "Block drafter active line (HALOGEN_DRAFTER mode form)" C "drafts with the draft head instead)\""
grab "Sampling defaults announcement -- FIRST APPEARANCE IN THE TAG (feature itself dates to 0.22.3, see SCOPE CORRECTIONS)" C "samples with its card's settings"
grab "Concurrency bounds rewrite driven by HALOGEN_WD_SERVE (clamped 8..64)" C "requests at a time are served with drafting"
grab "MAX_TOK arena-fit cap wording, new qwen4a3 pool-vs-arena branch" C "keeps the larger arena"
grab "NPU host-memory floor line rewritten (share taken at start; speech model)" C "Part of it is taken at start, before any request"
grab "Loom KV_SLOTS set-but-empty unsetter guard (new first statement of the script)" C "unset HALOGEN_KV_SLOTS"
grab "Lookup-table prewarm: background warm announce" C "warming the lookup table in the background"
grab "Lookup-table prewarm skip: model carries no separate table" C "has no separate lookup table file"
grab "Lookup-table prewarm skip: table path not a file" C "is not a file"
grab "Lookup-table prewarm skip: host reads failed" C "could not read the table's size"
grab "Lookup-table prewarm skip: insufficient host memory" C "no room beside the 4 GiB margin"

echo "APPENDIX -- verbatim function bodies touched by this jump (anchors for porting work)"
fnbody () {  # fnbody <funcname>
  awk -v fn="$1() " 'index($0, fn)==1 && substr($0,1,length(fn))==fn {inf=1} inf {print NR": "$0} inf && /^}/{inf=0; print ""}' "$EP"
}
for f in loom_package loom_package_service_kind engine_bin engine_argv loom_need q4_drafter_check q4_df2_find q4_drafter_default df2_drafter df2_defaults gguf_header gguf_flash_only model_sampling_defaults q4_prefill_defaults ngram_prewarm arena_fits_q4; do
  printf -- "--- func %s ---\n" "$f"
  fnbody "$f"
done
} > "$OUT"

echo "captured entries: $(grep -c '@ L' "$OUT")"
echo "misses: $(grep -c 'NOT-FOUND' "$OUT" || true)"
wc -l "$OUT"
