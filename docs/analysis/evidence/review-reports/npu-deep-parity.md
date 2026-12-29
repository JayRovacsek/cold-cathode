# cc-halogen-npu convert-argv deep-parity lane — adversarial review report

**Reviewer session:** 2026-12-29, ~16:40–17:30 +11:00 (subagent, orchestrator-spawned).
**Repo:** /home/jay/dev/personal/cold-cathode · **Rule honoured:** no commits; fixes confined to lane files; `.tmp/npu-review/` scratch (never /tmp).
**Reference:** `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu`, SHA-256 `98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f` (re-verified in-session), executed under `env -i` + `LD_LIBRARY_PATH=docs/analysis/evidence/halogen-npu/xrt-stub` — the PRE-vendoring canonical binary, per relay: all gate runs carry that PATH prepend and the `HALOGEN_HALOGEN_NPU` override, so F2 (vendored-wrapper dominance) cannot contaminate this certification.

## Verdict

**APPROVE-WITH-CHANGES.** The lane's derived contract is substantially correct and independently re-witnessed (33/33 probes reproduce three-way; the 47-test pre-review claim reconciles exactly). The review DID find one 🔴 — the lane documented the Flux2-Klein dispatch (with an [RV] claim) but ported none of it, leaving an observable reference↔subject divergence on live stub-host paths — and fixed it in place under the delegated conservative-fix authority, together with two 🟡 evidence-integrity gaps. The lane owner should acknowledge the patched hunks (table below) before merge; no re-derivation work is outstanding.

## 1. Probe re-witnessing (Priority 1) — outcome: CLEAN, then a discovered hole filled

Script: `.tmp/npu-review/rerun.sh` (logs: `rerun-stdout.log`, `rerun-stderr.log`; per-case artefacts `witness/reports/`). Started 16:51:36.

- **All 33 lane transcripts re-executed three-way**: recorded block (exit + stderr) ↔ live reference ↔ live subject — **33/33 PASS, zero divergence**, stdout empty on every error path as documented. Included every gnarly class demanded by the brief: mid-walk guard ordering (`s3`/`s4`/`s4b` — guard beats later words both ways), blind pairing (`s9` name-eats-`--form`; unit-level `--source --vis`), `--aud` discard (`s10`, clean walk naming literal `M`), empty tail word (`s11`, trailing space echoed), scalar/number/true renders (`fam-wrong-type` `5`, `b-bool-true`/`b-null` empty token), JSON-not-valid tail suppression (`fam-junk`, `b-config-is-dir`, `b-empty-file`, `b-whitespace`), slot raw-index fills (`s1`/`s2`/`s12`), and the LFM3 stage-1 convergence (`s5` ≡ `s6` ≡ `s6b`).
- **Three [RV] citations existed nowhere in the archive** (`b-dup-keys`, `b-mt-array`, `b-mt-obj` — cited by derivation §parser-tolerance, spec, fixture README and four lib.rs comments). Synthesised and attested the reference ground truth myself: reference == subject, byte-exact, on all three, matching the claimed taxonomy (first-wins → `qwen3_dense` family line; composite model_types → empty render + tail). Folded into the transcript appendix (§3, 🟡-1 fix).
- **The re-witnessing surfaced the 🔴 below**: while extending attestation to the Flux2 surface the derivation's own dispatch law implies, the subject diverged from the reference on live paths.

## 2. Findings

### 🔴-1 Flux2-Klein dispatch documented but never ported (FIXED in place)

Chain of evidence: `excerpt/handler-FUN_00299ba0.c` line ~206 emits `printf("family=flux2 task=image base=flux2-klein-4b sig=%s\n", &UNK_0046d6f0)` behind the `param_1 == 2` gate whenever `FUN_00252480` (model_index sniffer, bundle `func-FUN_00252480` — contains both `model_index.json` and `Flux2KleinPipeline`) passes; derivation §post-clean-walk-dispatch ranks it dispatch-item 1 **before** the LFM3 marker; the spec at the time called it "not observable with the stub library (escalated; residual)" — self-contradicting the derivation's own [RV] claim. Empirical resolution (all attested, `f2-*` blocks): the short-circuit IS observable with stub + zero weights:

| Probe | Reference | Pre-fix subject | Law now ported |
|---|---|---|---|
| `probe <marker-dir>` (marker = top-level `_class_name` exactly `"Flux2KleinPipeline"`) | stdout banner `family=flux2 … sig=d3072.h24x128.b5x20.m9216.c7680`, exit 0, no inspection | inspection error, exit 2 🔴 | sniffer first, bare-road only |
| clean `convert` walk on marker | `halogen-npu: cannot open <M>/transformer/config.json` exit 2 | generic inspection 🔴 | transformer ladder rung 1 |
| …transformer config readable-but-unparsable | `<M>/transformer/config.json is not valid JSON` exit 2 | generic inspection 🔴 | ladder rung 2 (inspection class re-applied to the transformer path) |
| …any parsable transformer config (`{}` ≡ `5` witnessed) | `<M> is not FLUX.2-klein-4B's transformer shape (24 x 128 heads, 5 + 20 blocks, 128 in, 7,680 context)` exit 2 | generic inspection 🔴 | ladder rung 3 — all-content refusal = documented approximation (real shape grammar is engine territory, stays deferred) |
| `probe <marker> --form qad` / both-markers dir | sniffer INVISIBLE on the form road: strict-tail + LFM3 guard run first (guard passes on lfm3 marker → stage-1 refusal) | (matched by luck: guard body identical) | asymmetry pinned by `f2-probe-form-guard`, `f2-both-markers-probe-form-qad-stage1` |
| both markers on bare probe / clean convert | Flux2 wins both (`f2-both-markers-*`) | (n/a pre-fix) | sniffer precedence |
| near-miss case / truncated / non-object model_index | falls through to inspection (`f2-probe-nearmiss`; unparsable falls to `holds no config.json`) | matched | exact-string matcher |

Sig token witnessed **static** (`f2-sig-static-junkfields`: identical banner with junked extra fields — consistent with the `&UNK_0046d6f0` static operand). **Fix applied**: `flux2_marker_dir` / `probe_bare` / `flux2_transformer_refusal` / `flux2_converter_code` + convert-side family dispatch in `crates/cc-halogen-npu/src/lib.rs` (std-only, reuses `read_json_file` + `parse_first_json`; ~60 LOC + comments); four new unit tests; four promoted fixtures `contract-fixtures/flux2-{class-name,near-miss,tf-empty-obj,tf-junk}/` with README rows + F1 byte-manifest; five live matrix cases (matrix 84→89); transcripts appendix `f2-*`; spec + derivation corrections (retiring the false "not observable" escalation). **Post-fix differential: 15/15 attested probes MATCH reference↔subject byte-exact (exit/stdout/stderr) — 17:22:51.** The lane's zero-FFI claim re-verified: `git diff HEAD -- crates/cc-halogen-npu/src/xrt/` empty; Cargo.toml has NO dependencies (no serde leak possible).

### 🟡-1 Citation gaps in the evidence archive (FIXED)

`b-dup-keys`, `b-mt-array`, `b-mt-obj` carried [RV] markers across derivation.md, spec, fixtures README and lib.rs comments but had no archived transcripts. Fix: appended a clearly-provenanced **"REVIEW ATTESTATIONS"** section to `live-probes/transcripts.txt` (15 blocks total: the trio + twelve `f2-*`; each with args, inline fixture contents, exit, stdout/stderr; originals untouched). Regen script `.tmp/npu-review/f2-attest.sh` (scratch, cited-not-committed pattern) added to the derivation's reproduction recipe. Cumulative corpus: 48 blocks.

### 🟡-2 Spec/internal contradiction on Flux2 observability (FIXED)

See 🔴-1 table: spec's "needs real weights … not observable with the stub library (escalated; residual)" replaced with the attested observability facts + a dedicated "Flux2-Klein dispatch rows" subsection (road/body/exit/attestation), exit-code-table row 0 extended, Method-and-limitations bullet (b) rescoped to interiors past the observable rungs, evidence bullet + archive README counts bumped (33 → 33 + attestation appendix). The retired-Divergent-shapes history remains coherent; every residual deferral now carries an explicit reason (qad success path, deeper LFM3 gates, GGUF census, shape/signature interiors, S-inventory strings "unevidenced beyond strings", JSON escape/exotic-tolerance corners, stage-1 strict-bool truthiness).

### Language-bleed scan (Priority 4) — CLEAN

Scanner: `.tmp/npu-review/tools/langscan` (rustc-built; PCRE grep proved byte-wise-unreliable here — documented). Result across all lane files (crate src, spec, matrix, evidence MD/TXT/excerpts): **zero Han/CJK, zero Cyrillic, zero Kana, zero Hangul** — the stray "注释" from the lane report never entered any committed file. Complete non-ASCII inventory justified: em/en dashes, curly quotes, ellipsis, `…`×N `·` `×` `≈` `±` arrows `≥≤≠≡` `§` (plan-section refs) `→` and one intentional `😀` (surrogate-pair decoder test literal — fixture data, not prose). Post-edit rescan: sole flag `ç` (U+00E7) ×1 — the "façade" loanword in the new spec prose; legitimate.

### Mini-parser audit (Priority 3) — sound; residuals already declared

- Depth cap `JSON_DEPTH_CAP = 128`, checked in `value()` before descent; worst-case stack ≈ 128×3 frames — no overflow on 10 MB adversarial nesting (fails closed → `is not valid JSON`; test `json_parser_classes` pins `[`×(cap+8) → None). Reference's own cap uncertified — declared residual in code comment; acceptable conservatism.
- Escape decoding verified correct including the subtle `b'u'`-arm index compensation (`self.i -= 1` before the trailing `+= 1`): `\" \\ \/ \b \f \n \r \t` decode; `\uXXXX` pairs combine (`😀` test); lone high/low surrogate → U+FFFD; surrogate-looking `\uD800\u0041` (non-low second) → FFFD (correct strict reading); invalid escapes/unterminated → None. Multi-byte UTF-8 raw runs pass through — slicing stays on char boundaries because every delimiter/slice point is ASCII-validated. `hex4` bounds-checked via `peek()?`.
- First-wins duplicates via insertion-ordered `Vec<(String,_)>` + `find` ✓ (now [RV]-attested end-to-end). Numbers keep source text (`5`, `-3.14e+10` ✓); true/false/null/array/object → empty render ✓ taxonomy-complete. No `unwrap/expect/panic` on any malformed-input path (truncation, BOM→None via unmatched token, NUL bytes→None, unicode keys benign). `literal()` uses `starts_with` on the byte slice — no OOB.
- Std-only confirmed structurally (zero `[dependencies]`).
- Residuals already declared in code/spec: trailing-comma/`01`-number lenience uncertified; BOM-leading documents unprobed (would render `is not valid JSON` — plausibly right, unattested); depth-cap value vs reference uncertified. All listed in §6.

### Fixture discipline (Priority 5) — enforced harder than asked

Eight lane fixture dirs + README re-hashed: contents match the README class table byte-for-byte (all 14 fixture files' SHA-256s now pinned in a new README **"Bytes manifest (F1 doctrine)"** section — drift = loud, per doctrine). The three activated cases' deferral reasons genuinely retired: fixture ownership now in-repo (`@repo/crates/cc-halogen-npu/contract-fixtures/…`), cases live-compared. Mechanical `@repo`/`@tmp`/`@fixture` token audit: **every token resolves on disk** (zero SKIPs in any gate run — the harness's skip-with-note semantics mean a broken token degrades green, so this audit mattered; independent runner reproduces the existence-check path).

### Decompilation sanity (Priority 2) — valid, anchored, consistent

Four bundles parse as valid JSON with the REA envelope schema (`artifacts/captures/environments/providers/records/scenarios/unknowns`; `records[0]` carries `analysis_profile` etc.); sizes 2,278,306 / 307,762 / 281,475 / 1,478,667 B — sum **4,346,210 B ≈ 4.3 MB**, matching the "committed-destined ~4.3MB" claim. Ten anchor spot-checks all resolve in-bundle: `/config.json`+`lfm3` with the `model_type` comparator present as little-endian immediates `0x79745f6c65646f6d`/`0x6570` (the apparent "missing `model_type` string" is decompiler numeric-fold — not a gap); guard-arm addresses `0x29a9d7`/`0x29ae33`, rodata xrefs `0x465ea3/--form`, `0x465eaa/qad`, `0x465ef4/unknown argument`, `0x465f0f/unknown form`, `0x46e5c0`, printer site `LAB_0029a70d`, global `DAT_004dedf8`, stage-1 keys `layer_types`/`norm_eps`/`tie_word_embeddings`/`conv_bias` + `not an LFM3 text config` + GGUF census strings in `FUN_0027e640`, `model_index.json`+`Flux2KleinPipeline` in `FUN_00252480`, and the verbatim `convert`-cascade pseudocode (length-prefiltered `--source`/`--tokenizer`/`--if-stale`/`--enc` arms, `needs_value` bounds, immediate form validation, mid-walk guard) matching derivation's quoted algorithm line-for-line. Function IDs consistent across derivation/spec/lib-comments/archive-README/matrix (core quadruple everywhere; `FUN_0022f180` consistently framed as the v0.18.21-era alias; lineage funcs `FUN_00273bf0`/`FUN_00170740`/`FUN_0013c2f0` coherent). Two derivation xref addresses (`0x46cde8`→`0x273cd0` inspector site; `0x46da58` GGUF string) cite functions NOT among the four exported bundles — the GGUF text is nonetheless present in `func-FUN_0027e640`; the inspector-fragment claim rests on the un-exported `FUN_00273bf0` and is [S]-level only (note, not defect).

### Evidence-archive hygiene (Priority 8) — PASS with one unverifiable

- `.tmp/rea/` PRESERVED zone: **no file modified after 15:40** (lane ended 15:37); dir mtime 14:58 — untouched this session ✓.
- Repro scripts live in `.tmp/npu-shapes/` as claimed (`live-probe.sh`, `fam-probe.sh`, `fam-probe2.sh` named by the recipe — all present; plus `func-batch.sh`/`xrefs-batch.sh`); review adds `.tmp/npu-review/f2-attest.sh`. Scratch-cited-not-committed pattern consistent with derivation's own note.
- "Bulky-intermediate pruning" claim: **partially unverifiable** — the directory contains no loose intermediates and bundles are schema-intact, but absence-of-everything-else cannot be proven from inside the archive; recorded in §6.

## 3. Fixes applied (table)

| # | File(s) | Change | Verification |
|---|---|---|---|
| 1 | `crates/cc-halogen-npu/src/lib.rs` | Flux2-Klein dispatch: `flux2_marker_dir`, `probe_bare` (banner, stdout, 0), `flux2_transformer_refusal` + `flux2_converter_code` (ladder: cannot-open / transformer-path not-valid-JSON / all-content shape refusal), convert-side family dispatch, `read_config`→`read_json_file` refactor; [D]/[RV] citations throughout | unit tests ×4; 15/15 attested-probe differential MATCH; matrix green |
| 2 | same | +4 unit tests (`flux2_marker_requires_exact_top_level_class_name`, `probe_bare_short_circuits_only_on_a_flux2_marker`, `flux2_transformer_ladder_rungs_are_pinned`, `flux2_precedence_over_lfm3_marker_on_both_roads`) — tests 47→51 | `cargo test -p cc-halogen-npu`: 51/51 (17:22:25) |
| 3 | `crates/cc-halogen-npu/contract-fixtures/{flux2-class-name,flux2-near-miss,flux2-tf-empty-obj,flux2-tf-junk}/` | 4 new inert fixtures (model_index ± transformer/config.json) | F1 manifest below |
| 4 | `crates/cc-halogen-npu/contract-fixtures/README.md` | +4 class-table rows (attestation citations); new SHA-256 byte-manifest for ALL 14 fixture files | `sha256sum` re-run clean |
| 5 | `tests/contract/matrix/halogen-npu.toml` | +5 live cases (probe-banner w/ stdout compare, near-miss fall-through, cannot-open, tf-unparsable, shape-refusal); header provenance note | official nextest 89/89 green; independent runner 89/89 |
| 6 | `docs/analysis/evidence/halogen-npu/convert-argv/live-probes/transcripts.txt` | appended REVIEW-ATTESTATIONS section: 15 blocks (b-dup-keys/b-mt-*/f2-*), provenance + method + inline fixture contents; originals untouched | parser-compatible; regen script cited |
| 7 | `…/convert-argv/derivation.md` | inventory row update; new §"The Flux2-Klein ladder, mapped end-to-end"; recipe += `f2-attest.sh` | reviewed in place |
| 8 | `docs/analysis/specs/halogen-npu.md` | Flux2 dispatch-rows subsection; parser-tolerance paragraph corrected (b-dup-keys attested; "not observable" escalation RETIRED); Method bullet (b) rescoped; exit-code row 0; evidence-bullet count | every touched citation resolves |
| 9 | `…/convert-argv/README.md` | transcripts row updated (33 + appendix) | — |

Foreign files: **none touched** (no commits made; `crates/cc-halogen-tools/**`, `packages/**`, `docs/analysis/evidence/xrt-vendor/**`, `flake.nix` untouched by this review).

## 4. Gate tallies (all +11:00, 2026-12-29)

| Gate | Result | Time |
|---|---|---|
| `cargo fmt -p cc-halogen-npu --check` | CLEAN (after applying fmt to my inserted hunks — crate-scoped) | 17:22:18 |
| `cargo clippy -p cc-halogen-npu --all-targets -- -D warnings` | CLEAN, zero warnings | ~17:22 |
| `cargo build -p cc-halogen-npu --bins` | OK | 17:22:2x |
| `cargo test -p cc-halogen-npu` | **51 passed / 0 failed** (lane's 47 + review's 4; reconciles the 40→47 claim for the pre-review state) | 17:22:25 |
| `cargo build --workspace --bins --exclude cc-halogen-tools` | OK (cc-halogen-tools EXCLUDED — foreign WIP, see §5) | ~17:23 |
| Official `cargo nextest run -p cc-contract-tests -E 'test(halogen_npu_matrix)'` with `PATH=<nextest-0.9.146>:/nix/store/gncmmh5332…-bin:$PATH` | **89 pass / 0 fail / 0 skip / 0 deferred** across 12 modes (usage 12, selftest 3, replay 2, serve 2, listen 2, probe 47, flux 3, gemma 2, tts 3, asr 5, vis 5, cache 3); 1 test passed, 11 filtered out | 17:27:52 |
| Independent runner (`.tmp/npu-review/tools/matriprun`, harness-semantics replica, `HALOGEN_HALOGEN_NPU`-pinned) | 89 parsed / **89 pass / 0 fail / 0 skip / 0 deferred**; zero token-resolution failures | ~17:24 |
| Probe re-witnessing | 33/33 three-way PASS (16:51:36); post-fix differential 15/15 MATCH (17:22:51) | — |

## 5. Foreign-churn notes (report-not-fix)

- **cc-halogen-tools WIP**: first workspace build/nextest attempts hit genuine compile errors in `crates/cc-halogen-tools/src/lib.rs` (E0308, undeclared `RowScan`, ×4 errors + 3 warnings) — the tools-parity agent's in-flight state. By 17:27 the crate compiled (sibling landed), letting the OFFICIAL nextest gate run green. Attribution: transient sibling state, not the npu lane's doing.
- **F2 (relay-reported, XRT lane)**: the devshell's vendored `36y1vwsq…` wrapper force-prepends real-XRT onto `LD_LIBRARY_PATH`, which can flip `serve-nonexistent`-class diagnostics under ambient runs. **Not attributable to this lane**: every gate here pins the pre-vendoring `gncm…` reference (PATH prepend + `HALOGEN_HALOGEN_NPU` override), and the official matrix run is fully green under that pin — reproducing the lane's 361/361-class baseline expectation (89/89 for the npu matrix specifically). Recorded as known-transitional churn for phase 9.
- **Workspace fmt/clippy**: knowingly dirty from tools WIP — untouched; only `-p cc-halogen-npu` gates were run/asserted, per brief.
- **Phase-9 re-grounding judgement (as requested)**: none of the lane's 18 new cases (nor my 5 Flux2 additions) need re-grounding under wrapper-visible semantics — every convert/probe CLI-surface assertion errors or banners BEFORE any `xrt::` call engages (argv parse, fs inspection, static sig), and the banner path exits 0 without touching XRT even in principle on this host. The wrapper-dominance risk concentrates in modes whose diagnostics include loader/XRT-init ordering (`serve`/`listen` neighbourhood — outside the npu diff). Recommendation: pin stub-injection against the pre-vendor 0.22.3 reference indefinitely while the baseline is 0.22.3; revisit only at the 0.26.0 baseline swap.

## 6. Unverifiable claims (explicit)

1. Bulky-intermediate pruning inside the REA session (directory-level tidiness yes; absence-proof no).
2. The xref/search/function export census ("six xrefs, one search, four function exports") — bundle-internal metadata only.
3. Reference's own JSON depth cap and its behaviour beyond it (port fails closed; residual declared).
4. BOM-prefixed / latin-1 / NUL-containing config.json rendering tolerance (unprobed both sides; port would say `is not valid JSON`).
5. Derivation of the `sig=` token beyond witnessed static-ness (one mutation class attested).
6. The real transformer-shape grammar (all-content refusal on this host is the documented approximation; `{}` ≡ `5` witnessed only).
7. Whether the weights-stamp path ever executes under real XRT weights (locally every inspection class exits 2, so `convert` never reaches `write_weights_stamp`; unit-tested at the seam — pre-existing design, consistent with reference's observable stub-host behaviour).
8. The v0.18.21-era `FUN_0022f180` alias lineage (historical, not checkable against the current binary).
9. Inspector-fragment xrefs `0x46cde8→0x273cd0` inside the un-exported `FUN_00273bf0` ([S]-level; corroborated indirectly by every inspection transcript).
10. `.tmp/rea` untouched *before* the lane started (only the post-15:40 window is provable from here).

## 7. Evidence index (this review)

`.tmp/npu-review/`: `review-report.md` (this file) · `rerun.sh` + `rerun-stdout.log`/`rerun-stderr.log`/`rerun-timestamps.txt` + `witness/reports/` (33-case three-way artefacts) · `postfix-differential.log` (15/15 MATCH) · `witness/{b-dup-keys,b-mt-*,flux2-*}/` fixtures · `f2-attest.sh` (transcript-regen) · `tools/{langscan,langscan.rs,matriprun,matriprun.rs}` · `gate-log.txt`.

*Review conducted adversarially per brief: independent re-execution over trust, every citation chased to ground, conservative fixes only inside lane scope, zero commits, zero foreign-file edits.*