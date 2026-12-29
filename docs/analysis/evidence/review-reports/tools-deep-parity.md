# Adversarial review — cc-halogen-tools deep-parity lane (draft-vocab taxonomy + paired non-finite)

- Repo/HEAD: `/home/jay/dev/personal/cold-cathode` @ `b50f054` (siblings landed)
- Reviewed: uncommitted lane dirt only — `crates/cc-halogen-tools/{src/lib.rs, contract-fixtures/**}`, `docs/analysis/specs/halogen-tools.md`, `tests/contract/matrix/halogen-tools.toml`, `docs/analysis/evidence/halogen-tools/{draft-vocab,paired-nonfinite}/`. Tree-purity check PASSED before review (27 untracked = 25 fixtures + 2 evidence dirs; 4 modified lane files; nothing foreign).
- Reference resolved: `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-tools` (present, executed throughout). Subject: `target/debug/halogen-tools`.
- Reviewer scratch: `.tmp/tools-review/` (ladder.sh, cmp.sh, fuzz.sh, fuzz-extra.sh, rules.sh, paired-run.sh, hash-audit.sh, token-audit.sh, decode_dv.rs, census.rs, lane.diff, captures under ladder/ paired/ fuzz/ fuzz2/ overlap/ stress/).
- Environment note: `git diff` is corrupted by a repo-level difftastic `diff.external`; all diffs taken with `--no-ext-diff`. No `node`/`python` on this host — the lane's `.mjs` tools could not be executed (see Unverifiable).

## Verdict: **APPROVE** (three 🔴 defects found, fixed in-lane and re-verified; residuals honestly deferred and now documented more broadly)

The lane's submitted state was substantively excellent — 44/46 ladder parity, byte-exact
containers on 44 cases, pristine fixture ledger — but my adversarial battery surfaced
three genuine behavioural divergences the 46-probe ladder could not see by construction.
All three are FIXED in the lane's files, pinned by new unit tests, and the full
verification suite was re-run green afterwards. The remaining residuals are inherent
(unmodelled hash-table ordering / reference crash behaviour) and now documented honestly.

---

## What was done well (acknowledged first)

- Hand-rolled scanner is iterative everywhere (no recursion → no stack-overflow surface on
  200 000-deep nesting, 5 MB lines, NUL/unicode keys — all fail-closed, zero panics).
  Std-only confirmed (`Cargo.toml` has zero `[dependencies]`). No new `#[allow]`s — the
  sole lane-adjacent allow (`excessive_precision`) pre-exists at HEAD.
- Five squashed lints stayed squashed: `cargo clippy --workspace --all-targets -- -D
  warnings` is fully clean.
- Evidence archives are exemplary: draft-vocab manifest verifies 184/184, paired 99/99
  (`sha256sum -c`, zero failures); fixture ledger 46/46 rows re-hashed byte-exact with no
  orphans/ghosts; matrix token audit: **0 unresolved LIVE tokens**, 19 deferred-absent
  tokens all inside `deferred = true` cases (as designed); `mk-arms.rs` regenerates all
  12 arm files BYTE-IDENTICAL to the archived ones; committed `nf-inf.bin` == arm
  `nz-inf-inf.bin` (0x7F800000 ×4).
- My independent container decode (throwaway Rust, not their sim) reproduces the claimed
  layout exactly: `HGDVOC1\0` + 6×u32 (version, vocab, npool, 17, vocab_id, 0) + 4·npool
  payload words + 17×32-byte index (name16 | a,b,c,d as 4×u32 — layout disambiguated:
  the d-field reads 0 where a u64-a reading would leave garbage).
- w9 golden proves the seed-phase dedup law from first principles: payload
  `[1000,1001,10,8,9,…]` (added run first; colliding chat-en copies pruned; base 5→3;
  `a = extras_n + base_seen = 5` in the warned regime).
- Reference determinism spot-checked 3× on an ordering-sensitive input: identical shas
  (`6de106d5…`), so captures are reproducible, not ASLR luck.

---

## Findings

### 🔴 RES-1 — cross-language id SHARING was wrongly deduped (FIXED)
**Discovery path**: decode of the shipped production asset (795 612 B) showed thousands
of "pre-existing" words inside each stream's `[b,b+c)` segment (`census`: e.g. entry 10
`dups_before=5264`, `selfdup=0` everywhere) — incompatible with a global-first-wins set.
Control probes (w31, trio-overlap ov1) showed zero duplicates, isolating the phase.
Live ov2 probe (12 languages sharing id 21000; de/es sharing 20002; de colliding with
agent's 10) proved the reference law: **seed phase** (added run + trio groups) dedups
globally, then membership FREEZES and **each stream block appends every member absent
from the frozen base with NO cross-stream dedup** — 12 shared words appended, `es`
`extra_rows=2`, `de` `extra_rows=1` (its agent-colliding member pruned), npool 54.
**Impact pre-fix**: any realistic multilingual roster (shared tokens between translations
are the norm — the shipped asset proves it) produced a wrong container AND wrong summary
counters. All 46 ladder probes used disjoint per-language ids, so none could see it.
**Fix**: frozen-base stream append in `dv_plan_core` (+ two-phase comment), unit test
`shared_language_ids_keep_their_multiplicity_under_a_frozen_base` pins the ref-observed
totals (npool 54 / base_seen 4 / rows_in 23 / dump_rows 19 / multiplicities / a-law).
**Post-fix**: ov2 container + full stdout summary identical to the reference except two
swapped seed-phase words, which belong to the known ORDER residual (RES-4) — i.e. the
semantic gap is closed.

### 🔴 RES-2 — `ids` comma gaps silently ADMITTED; interior-whitespace class wrong (FIXED)
Reference refuses `[10,]`, `[,10]`, `[,,10]` as `"ids" holds a non-integer`; the port's
separator-collapsing splitter accepted them (rows sailed to the trio gate). Also
`[10 11]`/`[1\t0]`/`[10+]` are `bad "ids" array` in the reference but classified
`"ids" holds a non-integer` by the port. Surrounding space/TAB/CR trims inertly in both
(`[ 10 ,␍20 ]` admits both members — reference-probed).
**Fix**: strict top-level-comma tokenisation with empty-segment → NonInteger, hollow-span
zero-member special case, alphabet/quote/brace guard, and interior-whitespace/trailing-
sign → BadNumbers in `classify_elem`; pinned by new test
`ids_comma_gaps_and_interior_whitespace_refuse_like_the_reference`. Battery re-run:
14/14 cases byte-identical ref↔subj (fuzz-extra.sh), ladder unchanged 44/46.

### 🔴 RES-3 — `--vocab` lacked the low-32 funnel: divergence + memory-blowup shape (FIXED)
Reference folds the vocabulary through the same low-32 reinterpretation as ids:
`--vocab 4294967296` acts as 0, `--vocab 5000000000` as 705032704, `--vocab -5` as
4294967291 (all reference-probed; the last two refuse wide `--added` with rc 2). The
port gated on the full i64 while its own writer truncated to u32 (internally
inconsistent), so `--vocab 9223372036854775807 --added 0:…` passed the gate and ground
towards multi-GB allocation (OOM-abort rc 134 after 14 s under a 400 MB cap) where the
reference refuses instantly with rc 2.
**Fix**: `let vocab_u = u64::from(vocab as u32);` in `dv_plan_core` (writer cast becomes
identity); fold laws asserted in `dv_pipeline_version_and_gate_laws`; extreme-OOO witness
now rc=2 and byte-identical to the reference.

### 🟡 RES-4 — pool-WORD ORDER residual family is BROADER than the lane described (documented, not fixable)
Beyond the declared w3-multirow/w39b topologies, even SINGLETON trios reorder: reference
emits `agent{10}`/`code{8}` as `8, 10` against the port's insertion order — deterministic
(3× identical sha), summary/counters/index geometry unaffected. Consistent with
libstdc++ `_Hashtable` bucket-layout sensitivity to table growth, which `sim-hashtable.mjs`
honestly reports resisting six permutations. Not asserted anywhere (the two ladder
outliers sit solely behind `deferred = true`); spec "Deferred depths" cell and the matrix
case's spec string widened during this review to name the singleton family.

### 🟡 RES-5 — extreme-vocab resource behaviour diverges (documented, deliberately not mirrored)
Once list-building is actually reached, the reference dies of `std::bad_alloc` (abort,
rc 134) for vocab ≥ 2³¹ under a 3 GB cap; the port completes promptly. Recorded in the
spec/lib.rs "unprobed corners" lists rather than replicated.

### 💡 Suggestions (non-blocking)
1. Add a committed DEFERRED matrix witness (tiny shared-id roster) for RES-1/RES-4 so the
   residual family is machine-visible, not just prose.
2. The lane's `.mjs` tooling (audit-tokens, screen-matrix, sim-hashtable, decode-any)
   needs `node`, absent from this host — consider a std-only Rust twin for CI-host portability.
3. Contract-fixtures README says "47 live invocations" while the ledger holds 46 FILES —
   the numbers are both right but conflated; a one-line clarification would prevent doubt.
4. Spec's amended unprobed-corner sentence grew a double "…, and …, and …" — cosmetic.
5. `git diff` corruption via `diff.external` (difftastic) bites every reviewer here; worth a
   repo-level `diff.noprefix`/tooling note.

---

## Fixes applied (table)

| # | File(s) | Change | Verification |
|---|---------|--------|--------------|
| F1 | `src/lib.rs` | Strict comma-tokenised `ids` splitting; empty gap → NonInteger; hollow span → zero members; space/TAB/CR trim inert | fuzz-extra 14/14; unit test; ladder 44/46 preserved |
| F2 | `src/lib.rs` | `classify_elem`: leading letter/quote/brace guard; interior whitespace & trailing sign → BadNumbers | same battery; old pins still green |
| F3 | `src/lib.rs` | Vocabulary low-32 funnel (`vocab_u = u64::from(vocab as u32)`) | fold probes rc-identical to ref incl. extreme witness; unit asserts |
| F4 | `src/lib.rs` | Two-phase membership: frozen seed base; stream blocks append without cross-stream dedup | ov2 container+summary ≡ ref (mod RES-4 order words); unit test pins ref totals |
| F5 | `src/lib.rs` | +2 unit tests (38 total; nextest 372) | `cargo test -p` 38/38; nextest 372/372 |
| F6 | `src/lib.rs`, spec, matrix TOML | Doc/spec truthfulness: §2 funnel note, §3 gap/space laws, §7 two-phase pool, corners lists (truncated ends, extreme vocab), deferred-order wording widened (singleton family) | prose re-read against probes; fmt clean |

No commits made; dirt remains confined to the four lane files (+ unchanged evidence dirs).

---

## Priority-1 ladder re-run (independent)

46/46 cases re-executed by my own harness against the live reference and the patched port
(`.tmp/tools-review/ladder.sh`, captures in `ladder/{ref,subj}/`): **136/140 channel
comparisons identical**; the only divergences are `w3-multirow` and
`w39b-eff-bound-vocab` — payload-word ORDER only (10 and 7 differing bytes respectively,
all ≥ word 33; rc/stderr/index-geometry/summary counters identical; w39b's live matrix
case never writes a container because it fatals at the trio gate). Both appear solely as
the DEFERRED `draft-vocab-pool-order-residual` case. **44/46 claim UPHELD.** Cross-check:
my subject's container shas reproduce the lane's archived captures exactly (w1
`6271d805…`, w9 `5d4dba3b…`, w5 `a6f00dae…`), and my reference's w1 sha equals the
evidence MANIFEST row.

## Priority-2 container forensics

Independently decoded (Rust throwaway, never their sim): w1 (792 B, v1, npool 54: added
33 + pool {10,8,9,1000,1001} + 16 deltas; every `[b,b+c)` segment verified first-insert-
fresh and internally unique; `a=38` warned-regime law), w9 (660 B, dedup pruning,
`a=5=extras(2)+base(3)`), w31-full (192 904 B, npool 48 082, dense full-satisfaction
`a=R+33`), shipped asset (795 612 B, header/geometry valid; segment census exposed
RES-1). Subject reproduces w1/w9/w31 byte-for-byte from fixture inputs. Index layout
settled as name16+4×u32. Deferral sanity: PASS (see ladder above; ordering genuinely
resists insertion-order modelling — I could not construct a counter-model either).

## Priority-4 paired re-verification

16/16 crafted arms × 3 channels byte-identical (48/48) on regenerated arms, PLUS the 9
matrix LIVE paired cases on the committed fixtures AND the finite regression pins
(pa/pb crafted, unequal-length truncation) — 13/13 identical. NaN ties to input order,
`c_cell` printf-words (`-nan` real, `+`-flag law), JSON nulls with original Q numbering,
zero-count suppression in both modes: all confirmed live against the reference.

## Priority-5/6/7 hygiene & truthfulness

- Fixture ledger: 46/46 rows re-hashed, 0 mismatches, 0 orphans, 0 ghosts.
- Evidence manifests: 184/184 + 99/99 `sha256sum -c` OK (full, not sampled).
- Token audit: 178 cases = 164 LIVE (0 unresolved tokens — silent-green impossible) + 14
  deferred (19 absent-path tokens, all in deferred cases).
- Spec citations: wave-5 evidence links resolve on disk; `ev_48d31313…` anchor appears in
  both ANALYSIS.md and the spec; `dv-hot.c` is a bona-fide Ghidra excerpt headed
  `undefined4 FUN_0702bc30(int, long)` with handler message strings present.
- Generators peeked: `screen-matrix.sh` (raw 3-channel diff — note: no argv0
  normalisation, benign for non-usage cases), `audit-tokens.mjs` (mirrors my shell audit,
  deferred-exemption logic correct).

## Priority-8 gates (final state, post-fix)

| Gate | Result | UTC |
|------|--------|-----|
| `cargo build --workspace --bins` | PASS (finished, no warnings) | 2026-12-29T07:08:31Z |
| `cargo test -p cc-halogen-tools` | **38/38** passed (lane claimed 36; +2 review tests) | 07:08:33Z |
| `cargo fmt --all -- --check` | clean | 07:08:2xZ |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean (zero warnings) | 07:08:32Z |
| `PATH="<gncm…>/bin:$PATH" cargo nextest run --workspace` | **372/372 passed, 0 skipped** (ambient vendored binary never consulted for gating) | 2026-12-29T07:08:33Z |

Reference path used for every differential: `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-tools`.

## Explicitly unverifiable on this host

1. Re-execution of the lane's five `.mjs`/node tools (no node interpreter) — logic
   inspected and equivalently re-implemented in shell/Rust for this review instead.
2. Line-by-line semantic mapping of all 1 729 lines of `dv-hot.c` against the port's laws
   (spot coherence only: symbol, message strings, types).
3. Provenance/authenticity of the Ghidra snapshot behind `ev_48d31313…` (anchor citations
   cross-check; underlying REA artefact not present locally).
4. Byte-level validation of the RES-1 fix against the shipped asset ITSELF (its input
   roster is unrecoverable); validated instead by live ov1/ov2 reference probes whose
   totals the fix reproduces exactly.
5. Anything outside the probed space (CRLF tails, escapes in `cat`, >2⁶⁴ values, duplicate
   tokens inside ONE stream block, stream-vs-added-run pruning direction): reasoned
   fail-closed from the code, not differentially proved.
6. Whether the reference's bad_alloc threshold for extreme vocab sits exactly at 2³¹ (one
   observation under a 3 GB cap; documented as observed, not law).
