# Review report — cc-halogen-tools v0.22.3 re-base (Phase 8 close wave)

- **Reviewer:** dispatched review subagent (recovery run after host outage)
- **Completed:** 2026-12-29 13:42 +1100
- **Tree reviewed:** uncommitted lane WIP on top of `4985193` (siblings
  `ad44a6b`, `f988031`, `1d67075` confirmed at HEAD); scope
  `crates/cc-halogen-tools/**`, `tests/contract/matrix/halogen-tools.toml`,
  `docs/analysis/specs/halogen-tools.md`. No commits made (per brief).
- **Reference:** `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-tools` (verified present + gcroot-protected; contrast 0.20.5 binary also present).

## Verdict: **approve-with-changes**

The lane's work is largely excellent — 16-verb dispatch, the 2394-byte help
block, the fourteen usage strings, the forged-HGN1 loader class, the paired
renderers and the phased ppl/niah validation chains all re-derived
**byte-identical** under independent probing. But the HEADLINE repair — the
ids-vocabulary scan — had its **boundary direction backwards**: the reference
refuses the FIRST word **AT OR ABOVE** 248320 (largest legal word 248319);
the port refused only words strictly above. That off-by-one was invisible to
every gate because the matrix never fed a boundary word and the lane's own
boundary fixture contained a mis-encoded 246272. Fixed in-lane (F1 below),
registry gaps closed (F2/F3), full gauntlet re-run green afterwards.

## Outage recovery note

The interrupted 2026-12-15 run left **zero persisted artefacts** (no report,
no notes, no on-disk fixes — it had only reached reading). Everything in this
report was re-established from scratch on 2026-12-29: environment revalidated
(siblings at HEAD, references intact, lane WIP byte-unchanged — `git diff
--stat` identical to pre-outage: 5 files, +3404/−491, `contract-fixtures/`
untracked). No lane fixes were lost because none had been applied yet.

## Findings

### 🔴 F1 — ids-vocabulary boundary direction inverted (fixed in-lane)

**Claim under review (lane report + `lib.rs` comments + spec):** "STRICT
boundary (248320 legal, 248321 refuses)", "[RV] boundary bisection
2026-12-15: 248320 itself passes on BOTH verbs".

**Measured truth (own construction, this review):**

| probe | words | reference | port (pre-fix) |
|---|---|---|---|
| `L_248319_*` | [7, 248319] | gate, exit 1 | gate, exit 1 ✔ |
| `L_248320_ppl` | [7, **248320**] | **REFUSES**: `ppl: …/d_248320.bin carries the id 248320, outside the vocabulary of 248320`, exit 2 | gate, exit 1 ✘ |
| `L_248320_niah` | [7, 248320] via manifest field 2 | **REFUSES unprefixed**, exit 2 | gate, exit 1 ✘ |
| `L_248321_*` | [7, 248321] | refuses (both verbs, prefix asymmetry) | refuses ✔ |
| `S_2147483648_niah` | single word 0x80000000 (no floor) | refuses `-2147483648` unprefixed | ✔ |
| `S_4294967295_niah` | single word 0xFFFFFFFF | refuses `-1` unprefixed | ✔ |
| `D/E_ppl_neg*` | [7, 0x80000000]/[7, 0xFFFFFFFF] | refuses signed, `ppl: `-prefixed | ✔ |

So the law is `id >= 248320` refuses (bound = nominal vocabulary SIZE; legal
range [0, 248319]); signed `%d` rendering, ppl/niah prefix divergence and
niah's missing count floor were all correctly ported — only the inequality
was wrong, in `first_vocab_violation()` (`>` where `>=` belonged) and in
three comments, one doc-block, the unit test and the spec.

**Why the lane's forensics went wrong (documented, not speculative):**
1. `vocab_probe2.sh`'s bisection seeded `lo=248320` as an ASSUMPTION and its
   loop (`while hi-lo > 1`) terminated with the lower edge never probed — the
   last tested mid was 248321 (refuses). `e-bisect-*` captures corroborate:
   every recorded probe is a mid, none is 248320.
2. `vocab_probe.sh`'s two "boundary" single-word fixtures were hex-mis-
   encoded: `\x00\xc2\x03\x00` = 0x3C200 = **246272** (commented `# 248320`)
   and `\xff\xc1\x03\x00` = **246271** (commented `# 248319`). Being single
   words they were masked by the count floor (both `.err` files are 29 B =
   `need >= 2 ids and chunk >= 1`) — neither boundary result was ever read.
3. The committed fixture `ids-clean.bin` carried the same 0x3C200 slip
   (SHA-proven: this review's independently encoded [7, 246272] hashed
   identically to the manifest's recorded `ecf5fe8f…`), while its README role
   text claimed "7 and exactly 248320".
4. Irony for the record: the ORIGINAL pre-2026-12-15 [RV] claim ("≥248320",
   quoted in the lane's own `lib.rs` comment) was RIGHT; the lane's
   "correction" flipped it the wrong way on faulty evidence.

**Gate visibility:** the harness stayed green because (a) the matrix's only
boundary-adjacent live case fed `ids-clean.bin` (246272 — legal under either
predicate → gate) and (b) `ppl-ids-vocab-refusal` feeds `junk.bin` (first
word 544501614 — refuses under either predicate). No live case spanned the
{248320} residue class. Fixed by F1 repairs + new witness case.

### 🟡 F2 — paired non-finite score class divergent, previously unregistered (registered in-lane)

Adversarial audit with crafted f32 word pairs (±inf/NaN bit patterns) found
systematic divergences the lane never probed: reference prints C-style
`nan`/`-nan`/`+nan`/`inf` tokens in mean/CI/band renderings where the port
prints Rust-style `NaN`; reference SUPPRESSES zero-count quartile rows where
the port emits them; NaN tie/comparator semantics flip the A-B vs B-A
direction label and better/worse counts. IMPORTANT boundary of the finding:
every FINITE class matches byte-for-byte — including the harness's own
`junk.bin`-as-scores cases (verified `JK-PARITY-OK`; ref already prints
`t = +nan` there and the port matches). Reimplementing the C printf nan
semantics + quartile-suppression was judged beyond "conservative in-scope
fixes" (renderer surgery with regression risk on matched surfaces); instead
the spec's Deferred depths `paired` row was UPGRADED from "unprobed" to
"probed-and-divergent 2026-12-29" with evidence anchors
(`.tmp/review-tools-0.22.3/probes/pn_*`, `nn_*`). Follow-up lane recommended
if bit-exactness on degenerate scores is ever required.

### 🟡 F3 — fixture/README/matrix truthfulness defects riding on F1 (fixed in-lane)

`ids-clean.bin` re-minted as [7, **248319**] (true largest-legal-word
witness; sha `ce93fe9e…`), new `ids-bound-refuse.bin` [7, **248320**] (sha
`fa4636a7…`) added with README row + Construction provenance; README role
text and the two matrix spec citations that echoed "exactly 248320"/"strictly
above" corrected. Post-change parity re-verified live: clean → gate exit 1
both binaries; bound-refuse → identical refusal bytes both binaries
(exit 2, `carries the id 248320, outside the vocabulary of 248320`).

### 💡 Considerations (no action taken)

- **F4 — version-gate view difference (not a contradiction).** The reference's
  *tools* `inspect` accepts forged HGN1 files carrying version 3 and 7
  (both render, ref==subj), while `cc-flash-serve/src/hgn.rs` documents the
  *engine* gating version to {1,2}. Consumers legitimately differ; the
  @24 payload-start / @32 declared-size slot layout is consistent across both
  crates (od-verified on `hgn-fc`: 0x14500 = 83200 at @32; `hgn-ovl` overlap
  guard fires exactly as documented; `hgn-fit` does-not-fit guard fires).
- **F5 — stray scratch** at `crates/cc-halogen-tools/.tmp/` (Dec 15 00:10
  probe files, gitignored). Left untouched — not mine to purge; orchestrator
  may fold into phase-close cleanup.
- **F6 — `full-plan.md` shows as modified** in the working tree; outside this
  review's scope; flagged for the orchestrator (belongs to another lane's
  pending bookkeeping).
- **F7 — evidence anchors are `.tmp/`-relative** (house style; the fixtures
  README itself declares `.tmp/` ephemeral). Durable truth now lives in the
  spec text, the unit tests and the committed fixtures.
- **F8 — ambient devshell unverified from this session:** `.envrc` reports
  blocked under `direnv exec` here; the brief's "devshell now serves 0.22.3"
  could not be confirmed without mutating user config (refused). The codified
  canonical gate (explicit PATH prepend) is green, which is what matters.

## Fixes applied (all in-lane, all re-verified)

| # | File(s) | Change | Verification |
|---|---|---|---|
| 1 | `src/lib.rs` | `first_vocab_violation`: `> NIAH_VOCABULARY` → `>= NIAH_VOCABULARY` | live ref-vs-subj parity on 248319/248320/248321/negatives, both verbs |
| 2 | `src/lib.rs` | boundary-law doc comments corrected (const block, ppl chain comment, niah doc) incl. forensics chronology | read-through; clippy clean |
| 3 | `src/lib.rs` | unit test renamed/inverted: 248319→None, 248320→Some(248320), 248321→Some; negative-wrap + partial-tail asserts kept | `cargo test -p cc-halogen-tools` 27/27 |
| 4 | `contract-fixtures/ids-clean.bin` | re-minted [7, 248319] (was mis-encoded [7, 246272]) | od + sha; live gate parity both binaries |
| 5 | `contract-fixtures/ids-bound-refuse.bin` | NEW [7, 248320] first-outlaw-word witness | od + sha; live refusal parity both binaries |
| 6 | `contract-fixtures/README.md` | inventory rows (new sha/role for ids-clean; new row), Construction provenance paragraph | hash audit 21/21, 0 mismatches, no unmanifested files |
| 7 | `tests/contract/matrix/halogen-tools.toml` | NEW live case `ppl-ids-boundary-refusal` (pins the refusal through the harness); `ppl-engine-gate-unreadable-file` + `ppl-ids-vocab-refusal` citations corrected to the at-or-above law | nextest workspace 350/350 (case executed, ref==subj) |
| 8 | `docs/analysis/specs/halogen-tools.md` | banner (2026-12-29 re-derivation), Baseline-change item 4 history, ppl step 6, ppl + niah flag-table rows, summary item 5, Deferred depths: ids-corners row (partial tail now WITNESSED via Q_tail11 probe) + paired row (non-finite class registered, F2) | citation audit 20/20 bases resolve; read-through |

Overflow/cast safety re-audited while in there: comparison is pure `u32`
(no widening); `violator as i32` is well-defined Rust wrapping (matches the
reference's C `%d` two's-complement rendering, witnessed at 0x80000000 →
`-2147483648` and 0xFFFFFFFF → `-1`); `parse_int` saturates before negation
so `-i64::MIN` cannot overflow; `scan_json_row`/`split_manifest_lines`/
hgn loader slice only at `bytes.get()`-guarded positions and ASCII
delimiters (UTF-8 boundary safe); `#[allow(clippy::excessive_precision)]`
confirmed attached to `#[cfg(test)] mod tests` ONLY; `Cargo.toml` unchanged —
still zero dependencies (std-only).

## Independent-derivation ledger (this review, not the lane's)

- **Help/usage:** no-args → stderr 2394 B (sha `c317847f…`), stdout empty,
  exit 2; `--help`/`-h`/`help` → same 2394 B, exit 0; port byte-identical on
  all four paths; 14 per-verb synopsis strings extracted from the reference
  with per-line lengths + SHA-256 prefix (`inspect` 53 B … `head-file` 138 B).
- **Verb sweep:** all 14 verbs with no args — exit/stdout/stderr triples
  byte-identical ref vs port (14/14 SAME).
- **Boundary ladder:** 248319 ✔ gate · 248320 ✘→fixed · 248321 ✔ refuse ·
  16 Mi/50 M/INT_MAX-1/INT_MAX refuse (both verbs) · singles via niah prove
  NO count floor and unprefixed rendering.
- **Ordering discriminators (all ref==subj):** `--seq` range check precedes
  ids open (K: bad seq + missing file → seq error); open precedes floor
  (L: `cannot open`); chunk-vs-seq precedes scan (M); junk chunk lands at
  floor (N/O); scan precedes engine gate (A/Q vs B-family); `--topk` range,
  `--ref`/`--ref-out` mutex, `--ids`-required, dash-leading FILE → usage.
- **Partial tail:** [7, 7]+3 loose bytes → engine gate on BOTH binaries
  (Q) — upgrades the spec's "inferred" tail note to witnessed.
- **Forged HGN class:** inspect/verify × {hgn-empty, hgn-fit, hgn-ovl,
  hgn-fc} = 8/8 triples MATCH; od-parsed slot layout confirms
  count@8/table@16=104/payload@24/declared@32 (=0x14500 on fc); overlap and
  does-not-fit guards fire exactly as claimed.
- **Paired:** crafted/unequal/empty/missing-B/crafted-json 5/5 MATCH;
  junk-vs-junk prose MATCH (`JK-PARITY-OK`); crafted ±inf/NaN pairs DIVERGE
  (F2, registered).
- **Mechanical audits (own scripts, `.tmp/review-tools-0.22.3/`):** matrix
  token mirror of `resolve_token` semantics → 140 cases = 126 live + 14
  deferred; **82/82 live @repo+@fixture refs resolve, 0 missing** (silient-
  green-skip hazard eliminated; 24 @tmp refs auto-pass by harness design);
  spec-citation audit → all 20 unique citation bases resolve to real spec
  sections; fixture manifest re-hash → **21/21 verified**; every deferred
  case maps to a Deferred-depths register row carrying reason + evidence
  anchor.

## Final tallies (post-fix, 2026-12-29 13:41:58 +1100)

- `cargo build -p cc-halogen-tools --bins` ✔ (fresh compile after fixes)
- `cargo test -p cc-halogen-tools` ✔ 27/27
- `PATH=<0.22.3 bin>:… cargo nextest run --workspace` ✔ **350 tests, 350
  passed, 0 skipped** (prepend-order honoured; logs
  `.tmp/review-tools-0.22.3/gate-nextest-{canonical,postfix}.log`)
- `cargo fmt --check` ✔ · `cargo clippy --workspace --all-targets -- -D
  warnings` ✔ (fully clean, as claimed)
- Matrix: 140 cases / 16 modes / 126 live / 14 deferred (was 139/16/125/14)
- Fixtures: 21 files, manifest-verified; citations 20/20; tokens 82/82.

## Contradictions with the lane's report

1. **"STRICT boundary (248320 legal, 248321 refuses)" — FALSE as shipped and
   as argued.** Reference refuses AT 248320. See F1 for the full forensic
   chain (unprobed bisection edge, floor-masked mis-encoded probes, SHA-proven
   fixture corruption) and the in-lane repair.
2. **"Post-repair differential 187/188"** — the corpus parity count is not
   disputed for the surfaces it covered, but the ids-vocabulary conclusions
   drawn FROM it were wrong; the 14 appended probe-parity cases cannot certify
   a law their own fixtures never exercised correctly.
3. **Silent gaps the report didn't mention:** the non-finite paired class
   (F2) and the tools-vs-engine version-gate view difference (F4) — neither
   was claimed, both are now documented in-spec.
4. Everything else in the report re-derived true: 16-verb dispatch, verbatim
   constants (2394 B help; 14 usage strings), gated ppl/niah handlers,
   paired prose/JSON renderers, fmt_g %.17g emulation with test-scoped
   allow, verify dual-channel plumbing, draft-vocab row grammar, std-only
   SHA-256, HGN1 @24/@32 slots, phased ordering, prefix divergence, niah
   floor absence, signed rendering.

## Recommended follow-ups (not blocking)

- Fold `.tmp/review-tools-0.22.3/` probe artefacts into the phase-close
  evidence bundle before the `.tmp/` purge (they are cited as anchors).
- If bit-exact degenerate-score rendering is ever wanted: a dedicated lane
  for the C printf nan/inf token laws + quartile suppression (F2).
- Orchestrator: resolve the out-of-scope `full-plan.md` modification (F6)
  and the crate-local `.tmp/` debris (F5) at commit time.
