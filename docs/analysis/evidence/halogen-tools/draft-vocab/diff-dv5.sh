#!/usr/bin/env bash
# Byte-parity diff between two dv5 capture trees. usage: diff-dv5.sh <ref-label> <subj-label>
set -u
BASE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/ref-captures"
REF="$BASE/${1:-dv5ref}"
SUBJ="$BASE/${2:-dv5subj}"
ok=0
bad=0
for c in "$REF"/*/; do
  n="$(basename "$c")"
  s="$SUBJ/$n/"
  diffrc=0
  for f in rc out err lists.sha lists.size; do
    if [ -e "$c$f" ] || [ -e "$s$f" ]; then
      if ! diff -q "$c$f" "$s$f" >/dev/null 2>&1; then
        diffrc=1
        echo "DIFF $n [$f]"
        diff "$c$f" "$s$f" 2>/dev/null | head -4
      fi
    fi
  done
  if [ -f "$c/lists.snap" ]; then
    if ! cmp -s "$c/lists.snap" "$s/lists.snap"; then
      diffrc=1
      echo "DIFF $n [snap bytes]"
    fi
  fi
  if [ "$diffrc" -eq 0 ]; then ok=$((ok + 1)); else bad=$((bad + 1)); fi
done
echo "PARITY: $ok ok / $bad divergent"
