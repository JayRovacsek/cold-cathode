# draft-vocab re-base — evidence bundle (2026-12-29)

Retires the deferred "multilingual taxonomy" depth of the `cc-halogen-tools`
port. Reference: `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-tools`
(sha256 `7dc2e6016599101b1ad26a9ec999070ae49769758cf90a8e6fc5f1ffe4bb4822`,
120 680 681 bytes).

## Provenance

- Static anchor: REA analyse evidence
  `ev_48d31313ce61288b949d02ad787b9ea0efa472bd356b8cfd78ebebe0ccb3e578`
  (Ghidra 12.1.4, snapshot `.tmp/tools-parity/ht-analysis.snapshot`); the
  handler decompile `FUN_0702bc30` is archived here as `dv-hot.c` (71 286
  bytes of pseudocode). String xrefs located the handler cluster
  0x702d956–0x702fdd6.
- Black-box confirmation: the wave-5 ladder — `mk-dv-probes5.mjs` mints 46
  discriminating cases (`dv5-manifest.tsv`), `probe-dv5.sh` runs a binary
  against all of them under an emptied environment, `diff-dv5.sh` compares
  rc/stdout/stderr/container bytes between the reference tree (`dv5ref/`
  summaries mirrored under `captures/`) and the port tree.
- Result: **44/46 byte-exact**; the two outliers (`w3-multirow`,
  `w39b-eff-bound-vocab`) differ only in container payload words — see
  "Residual" below. Their stdout summaries, counters and index geometry all
  match.
- Matrix honesty: `audit-tokens.mjs` verifies every live `@repo/`/`@fixture/`
  token in `tests/contract/matrix/halogen-tools.toml` resolves (a miss would
  skip green silently); `screen-matrix.sh` pre-screens each promoted case
  against the live reference before it is committed.

## Laws established (spec §"Flag table — draft-vocab" carries the full text)

1. Argument scan: unknown option / dangling value flag → `unknown option X`
   + usage, rc 2. Colon-less `--added` is a usage refusal; parsed halves go
   through C-`strto LL` prefix semantics (`12x34` → 12, `x` → 0).
2. Added-range admission: `(u64)lo < (u64)hi && (u64)hi <= (u64)vocab`;
   refusal echoes the parsed pair (w8/w10/w34/w42/w43).
3. Rows classes: `a line is not a JSON object` (non-`{` head, w16/w37),
   `expected a string` (structural break incl. trailing comma and non-string
   `cat`, w21/numcat), `a row needs "cat" and "ids"` (w18),
   `"ids" is not an array` (scalar/null/object `ids`, w17/t5/w20),
   `"ids" holds a non-integer` (string/object/bool/null elements,
   t2/w36/w45), `bad "ids" array` (float-shaped elements, t1/w19).
   Duplicate `cat` keys are last-wins (w22). Structure validates for the
   whole array before any range check (w44).
4. Id gate: low-32-bit funnel — 2³²/2⁴⁰ admit as id 0; literals above
   `i64::MAX` become the `u64::MAX` ERANGE sentinel (probe-lit pair);
   bound is the effective `--vocab` (w39a/w39b); refusal renders through a
   signed 32-bit reinterpretation (w23/w24/w25, `-2147483648` corner).
5. Taxonomy: 17 streams `en,ar,de,es,fr,hi,id,it,ja,ko,pt,ru,th,tr,vi,zh,code`
   with requirements 48049/32000/48000×9/40000/24000/48049; per-iteration
   shortfall warning against the shared pool prints BEFORE the absent-category
   fatality (w13). Plain `code` feeds the pool but never satisfies the
   `code` stream. Trio presence is key-presence only — empty id lists
   qualify (t4).
6. Writer: `HGDVOC1\0`; version 2 iff `--vocab-id != 0` (w4–w6); payload =
   added run ++ shared pool ++ per-stream deltas, one insertion-ordered
   set with global first-wins dedup (added-id collisions prune trio copies,
   w9: base 5→3); group feed order agent→code→chat-en, file order
   irrelevant (w2 reversal is byte-identical); index `a` = declared capacity
   (`R + added_n`, or `added_n + base_seen` when the stream's shortfall
   fired), `b`/`c` = delta offset/length collapsing to `0,0` when the stream
   added nothing; summary counters `rows_in` = Σ id tokens, `dump_rows` =
   lines parsed (w1: 19 lines → 21 tokens; w35 blanks inert).
7. Container decode tooling: `decode-any.mjs` / `inspect-seg.mjs` re-derive
   header/payload/index geometry from any `.lists` file; the shipped
   production asset (`.tmp/tools-parity/draft-vocab.lists.shipped`,
   795 612 B, npool 198 759) obeys the same laws in its segmented regime.
   Golden containers archived: `captures/w1-base/lists.golden.snap` (792 B),
   `captures/w9-added-collide/lists.golden.snap` (660 B),
   `captures/w31-full/lists.golden.snap` (192 904 B, dense 48 049-id
   full-satisfaction regime).

## Residual (honestly deferred)

Pool WORD ordering under adversarial trio topologies: multi-row categories
(w3/d3/d4) and six-figure group magnitudes (w39b) permute beyond the
insertion model. `sim-hashtable.mjs` attempts an exact libstdc++
`_Hashtable<u32>` reconstruction (prime bucket ladder, insert-front
chaining, rehash walk) across all six group permutations — none fits both
w1 and w39b, so the mechanism resists black-box modelling; the port keeps
the insertion model (44/46 byte-exact, summaries exact everywhere) and the
matrix case `draft-vocab-pool-order-residual` stays deferred with this
reason.

## Regeneration

```sh
node .tmp/tools-parity/mk-dv-probes5.mjs        # mints ladder + manifest
bash .tmp/tools-parity/probe-dv5.sh <binary> <label>
bash .tmp/tools-parity/diff-dv5.sh dv5ref <label>
```
