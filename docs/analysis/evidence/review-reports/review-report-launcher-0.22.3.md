# Review report — cc-launcher v0.22.3 dispatch-layer port

- **Reviewer:** senior code-review subagent (spawned session, 2026-12-14)
- **Scope (exclusive review-and-fix domain):** `crates/cc-launcher/src/lib.rs`,
  `tests/contract/matrix/cold-cathode.toml`, `docs/analysis/specs/launcher.md`
- **Change reviewed:** the sibling agent's UNCOMMITTED port of the dispatch
  layer to reference v0.22.3 (lib.rs 4 358 → ~4 700 lines with review fixes;
  matrix re-based to 41 cases; spec re-based to 723 → ~730 lines)
- **Reference contract walked:** `docs/analysis/evidence/version-diff-0.20.5-0.22.3/entrypoint-repo.diff`
  (tag view) cross-checked line-by-line against the normative **installed**
  file `.gcroot/halogen-flash-server-0.22.3/libexec/halogen-entrypoint.sh`
  (2 599 lines), the gcroot `bin/` listing, the archived differential captures
  (`.tmp/drift-0.22.3/launcher-new/`, spot-re-checked) and the engine probes
  (`probes/`: `flash_serve --ctx-info` → `ctx 262144 262144 1048576 0 4`;
  `flash_serve-qwen4a3 --ctx-info` → `ctx 1048576 1048576 1048576 0 4`).
- **Verdict: APPROVE-WITH-CHANGES** (all in-scope changes applied in place by
  this review; nothing committed; one foreign red reported, not fixed).

---

## 1. Findings

### 🔴 Critical (fixed in place)

**R1 — `hgn_model_id` slurped the ENTIRE checkpoint file into memory.**
The port implemented the `dd bs=1 skip=40 count=64` window sniff as
`fs::read(path)` + slice. The reference touches at most 68 bytes; the port
loaded whole published checkpoints (tens of GiB — the flash table alone is
quoted at 47.7 GiB in the entrypoint's own ledger text) on *every* selection
call — and selection runs two-to-three times per launch (top-level soft probe,
`need_ckpt` hard select, `verify_engine_file` pre-check). On a provisioned
GPU host this is an OOM/thrash-at-startup regression; on this weights-less dev
host it is latent. Fixed with `File::open` → `read_exact` magic →
`seek(Start(40))` → looped bounded read of ≤64 bytes; every edge semantics
preserved (absent/unreadable → `""`; <4 bytes → `""`; window past EOF → `""`;
partial window → short id; NUL-stripping of *every* NUL; >64-byte ids
truncated). New unit cases pin the partial-window (41-byte file → `"Z"`) and
oversized-id (100-byte id → 64 `x`s) behaviours.

### 🟡 Important (fixed in place)

**Y1 — panic on degenerate `--ctx-info` output in the YaRN ladder.**
`let ratio = info.cap / info.native;` panics (divide-by-zero) when a probe
reports `CTX_NATIVE=0`, and `info.native * 2` can overflow-panic at extreme
values. The fields pass the digits predicate, so 0 is reachable from any
misbehaving/hostile engine binary on the resolution chain. Bash would die on
its own `$((/0))` (an arithmetic error, not a message) — the port must not
panic either. Fixed: `native > 0` guard (ratio 0 otherwise) and
`saturating_mul(2)`, with an in-place comment stating the reference's
behaviour there is undefined and no wording is claimed. Regression test:
`derive_survives_degenerate_probe_output_and_non_numeric_max_tok`.

**Y2 — `split_file` mishandled an empty first argument vs bash.**
Bash (installed lines 2498–2501): `FILE=""; if [ $# -gt 0 ] && [ "${1#-}" = "$1" ];
then FILE="$1"; shift; fi; [ -n "$FILE" ] || FILE="$HALOGEN_CHECKPOINT"` —
an empty `$1` still SHIFTS but never satisfies `-n`, so FILE falls back to the
checkpoint and the tail starts *after* it. The port returned `("", rest[1..])`,
producing the degenerate `halogen inspect:  is not there` message (empty file
name) where the reference names the checkpoint. Fixed to mirror bash exactly;
new `split_file_consumes_arguments_like_bash` test covers all four shapes
(non-flag lead, flag lead — tail untouched, empty lead, no args).

**Y3 — non-numeric `HALOGEN_MAX_TOK` was silently rewritten.**
Bash's `[ "$ENG_MAX_TOK" -gt N ]` on garbage raises a test error that
evaluates FALSE: neither the 16384 cap note nor the `min(MAX_TOK, CTX)` clamp
fires and the RAW value is forwarded to `--max-tok`. The port parsed with
`unwrap_or(32768)`, so garbage became a capped `"16384"` — an observable
divergence (different stderr note, different forwarded flag). Fixed with an
`Option<i64>` mirroring the false-comparison semantics, plus the `${VAR:-…}`
empty-takes-default nuance (empty → `"32768"`, matching bash and the wrapper
layer). Pinned in the same new test (`max_tok == "huge"` forwarded raw;
empty → `"32768"`).

**Y4 — matrix case `empty-mode-defaults-to-all` could launch a real stack.**
It ran live while asserting the `all` path — the exact surface the sibling
`all-mode` case defers as `side-effecting-launch`. On a GPU host with weights
mounted at `/models`, both the reference wrapper and the subject would spawn
the real engine (47+ GiB, port 8730) inside a test run. Deferred with an
honest reason; the `${1:-all}` banner rule stays documented in the spec's
Ground-truth table (row `(no args)`). Matrix remains 41 cases; deferred count
7 → 8.

**Y5 (FOREIGN — reported, not fixed) — `halogen_healthcheck_matrix` red is a
real re-base gap, not merely "env-caused".**
Observed with the mandated gate command: `api-closed-port` FAIL, reference
exit 1 vs subject exit 127. Root cause established from the vendored package:
the 0.22.3 `halogen-healthcheck` wrapper's `api` mode is **pure bash
`/dev/tcp`** (`api_ok()` at wrapper line 16; zero `python3` references in the
whole script) — a closed port exits 1 deterministically on ANY host. The
subject (cc-halogen-healthcheck, unmodified in this changeset) still models
the older python3-spawn semantics → 127 where bare `python3` is absent from
PATH (true on this host outside the dev shell). The matrix case's spec note
("(127 on this host, 1 where python3 exists)") is therefore stale for 0.22.3:
the reference no longer consults python3 at all. The brief's "env-caused"
label is half-right — the red only *manifests* on python3-less PATHs, but the
underlying parity divergence is deterministic and belongs to the
cc-halogen-healthcheck lane's 0.22.3 re-base (`evidence/…/healthcheck.diff`
already captures the wrapper change). Not touched: outside scope.

### 💡 Suggestions / documented surfaces (no code change needed)

- **C1 — non-UTF-8 ids:** bash `tr -d '\000'` keeps raw bytes; the port's
  `from_utf8_lossy` substitutes U+FFFD. Immaterial for the ASCII pattern
  comparisons that drive dispatch; now documented in-place at the sniff.
- **C2 — delta output merge order:** bash captures `2>&1` interleaved; the
  port concatenates stdout-then-stderr. Immaterial for the `delta` line scan
  and the ≤3-line `why` excerpt; documented in-place.
- **C3 — `head4` short-read hardening (applied anyway):** the single
  `read()` could legally return short; looped to buffer-full-or-EOF so the
  magic check can never false-negative (mirrors `head -c 4`).
- **C4 — `delta_check` signal deaths (applied anyway):** bash's
  `|| DC_RC=$?` records 128+signo; the port now maps via `ExitStatusExt`
  instead of flattening every abnormal termination to 1.
- **C5 — awk numeric-coercion edges** (`"12abc"` → 12 in awk, 0 in the port's
  `awk_num`) and **f64 YaRN-factor edges** (`a+0` prefix parsing): both
  already documented in code; no live case presents either. Left as-is.
- **C6 — residual host exposure of the live inspect/api/head/profile cases:**
  on a host WITH `/models` weights or a `/tokenizer` mount these cross from
  the selection/refusal boundary into the tools/python exec surface (sibling
  parity domains). The harness runs both sides on the same host under a
  cleared env, so divergence cancels except where the sibling crates' own
  parity is incomplete; the matrix header already states the boundary. Noted
  for the orchestrator; no change made (the author's posture notes are
  honest about it).
- **C7 — spec/matrix census accuracy (fixed):** the spec claimed "43 labelled
  invocations each against the 0.22.3 and 0.20.5 wrappers"; the archive
  actually holds **42 paired labels + 12 v0.22.3-only labels (54 new-side) +
  the 29-case `smoke.sh` suite** (verified by directory census: 42 `-old`,
  54 `-new`, 29 `smoke-*-ref.norm`). Both spec passages corrected. The matrix
  header's "29/29 parity" claim is archive-consistent and stands.
- **C8 — `need_tokenizer` geometry variable (fixed in spec):** the spec cited
  the *exported* `${HALOGEN_IMAGE_GEOM:-flash_next}`; the installed source
  reads the *internal* `${ENGINE_GEOM:-flash_next}`. Observationally
  equivalent on every wrapper-reachable path (the membership branch exports
  both or refuses/exits first; the single-engine branch seeds the internal
  from the same env var and never exports) — the spec now says so precisely.
  The port's exported-variable read is correct as-is.
- **C9 — the reference's own typos are faithfully preserved:** e.g.
  `cannot be combined with${bad}.` (missing space) in `conc_mode_check` —
  both sides glue identically. Verified; do NOT "fix" in a later pass.
- **C10 — single-engine `HALOGEN_IMAGE_GEOM` branch:** unreachable through the
  package wrapper (`${HALOGEN_IMAGE_ENGINES:-…}` refills), unit-tested at the
  function level, matrix-deferred with the refill case (`engines-empty-refill`)
  live-proving the wrapper behaviour. Honest and correctly tiered.

### Priority-1 walkthrough result (dispatch-table correctness)

Function-by-function against the installed entrypoint: `default_checkpoint`
chain (v2 → w4b → ht43 → 27b-file → 27b-DOWNLOAD → qwen4-file →
qwen4-DOWNLOAD → v2, with the `*27b*/*27B*` and `*qwen4*/*Qwen4*` case
patterns) ✓; `hgn_model_id` ✓ (see R1 for the I/O shape); the full id case
table in exact arm order (gguf → no-header refuse → qwen3.8 companions →
flash-next → 27b → qwen4 companions → qwen4 → 0.1.x refuse → basename
fallback → unknown-id refuse) ✓; membership gate with space-padded substring
semantics and the fourth refusal line conditioned on `qwen4a3` ∈ engines ✓;
accept-side family rename + `HALOGEN_IMAGE_GEOM`/`HALOGEN_TOOLS_BIN`/
`HALOGEN_MODEL_ID`/`NGRAM_TABLE_NAME` side effects ✓ (`HALOGEN_TOOLS_BIN`
carries the *resolved* path instead of the literal `$out/bin/...` name — a
deliberate, spec-documented port adaptation, §Family binary resolution);
`verify_engine_file` last-wins `--base` and the exact-`qwen3.8-27b` swap ✓;
guard-before-inspection ordering everywhere (`host_preflight` →
`conc_mode_check` → hard select → `delta_setup` → dense27 guard →
`tuning_plan_copy` → existence; verb routing before `text_only_mode` in both
head and profile; `--measure` refusal AFTER selection, matching the
`set -- --served` prepend position) ✓; the ctx probe's awk predicate
(`NF==6`, digit/dotted field regexes, first-match-wins) and the three-way
gate with all four wordings and exit 2 ✓; `BIG_WHY` probe-dependence ✓;
`min(262144, served)` ctx default ✓; pool `ctx*2` clamp ✓; conc-mode
autopilot (auto decision order, `CONC_AUTO` global semantics incl. the
subshell-peek distinction in `head_trunk_defaults`, all five wordings, exit
codes 1/2) ✓; adapters refusals ✓; delta verdicts 0/2/3/* ✓; `kv_rates`
all nine figures + KV8 halving ✓; head/profile/front-door/halogen routers
(including the double `unset HALOGEN_DOWNLOAD` in pick, the pick branch's
companion-knob-less selection, profile's exit-3 dense refusal and the
`cat`-emitted front-door diagnostic) ✓; banner rule (stderr list incl. the
unreachable `halogen` arm, `${1:-all}`) ✓; usage strings verbatim ✓;
`HALOGEN_RECORD_IDS` as the sole FE_ONLY delta (45 entries; the objectives'
`HALOGEN_THINK_PRESENCE_PENALTY` correctly identified as image-only O47 and
NOT ported) ✓; `HALOGEN_API_BIND` override preserved ✓. No invented scope
found; no missed branch in theported surface. The deferral list is honest
(deep validators, drafter fetch, kv/gtt assembly, NPU tenancy, bench
/health poll, adapters scan leg — all documented as unreachable
side-effect-free on this host).

### Priority-3 result (env-mutation discipline)

Every env-mutating test holds `ENV_LOCK` (enumerated: socket-timeout test,
agent-guard, both cache_gib tests, engine_select table, verify_engine_file,
ctx probe, derive gates incl. the new degenerate test, conc gate,
default_checkpoint, cache_gib_for geometry, tuning_plan_copy, tokenizer
cross-check). Nextest's process-per-test model makes cross-test env races
structurally impossible; within-binary races are locked. `CONC_AUTO_FLAG` is
only mutated inside locked single-flow tests. `EnvScope` restores
panic-safely via `Drop` (shadowed scopes restore in reverse declaration
order — final state verified correct). Production env mutations are exactly
the reference's own export set (wrapper defaults, `HALOGEN_CHECKPOINT`,
`HALOGEN_IMAGE_GEOM`/`HALOGEN_TOOLS_BIN`/`HALOGEN_MODEL_ID`,
`HALOGEN_NATIVE_CTX`, conc-mode exports, cache-file snapshot move, tuning
plan unset/copy, `HALOGEN_TOKENIZER` beside-fallback) — all intentional
parity, none leaked beyond the single-shot process model.

### Priority-4 result (panic audit)

No `unwrap`/`expect`/panicking indexing remains on attacker-influenced paths
in non-test code (audited the whole file): slicing is guarded by
`first()`/length checks or ASCII-boundary `find`; `case_glob` recurses only
over `*` with char-boundary checks; `wd_stat_state` slices at a located
`") "`; probe parsing indexes only after `len()==6`; the two arithmetic panic
sites were R1/Y1 (both fixed). `parse_npu_kill_s`'s `unwrap_or(0)` sits
behind an all-digits precheck (pre-existing, bounded).

---

## 2. Fixes applied (all in scoped files; nothing committed)

| # | File | Fix | Tier |
|---|------|-----|------|
| 1 | `crates/cc-launcher/src/lib.rs` | `hgn_model_id`: whole-file `fs::read` → open+magic+`seek(40)`+looped ≤64-byte bounded read; edge semantics + non-UTF-8 note documented | 🔴 R1 |
| 2 | `crates/cc-launcher/src/lib.rs` | YaRN ladder: `native > 0` guard on `cap/native`, `saturating_mul(2)`; divergence-from-bash comment | 🟡 Y1 |
| 3 | `crates/cc-launcher/src/lib.rs` | `split_file`: empty first arg now shifts and falls back to the checkpoint (bash-faithful); line cites corrected to installed 2498–2501 | 🟡 Y2 |
| 4 | `crates/cc-launcher/src/lib.rs` | `Engine::derive`: non-numeric `HALOGEN_MAX_TOK` forwarded raw with comparisons false (bash `test`-error semantics); empty takes `:-32768` | 🟡 Y3 |
| 5 | `tests/contract/matrix/cold-cathode.toml` | `empty-mode-defaults-to-all` deferred (`side-effecting-launch`, routes to the `all` surface) | 🟡 Y4 |
| 6 | `crates/cc-launcher/src/lib.rs` | `head4`: looped read to buffer-full-or-EOF (short-read hardening) | 💡 C3 |
| 7 | `crates/cc-launcher/src/lib.rs` | `delta_check`: signal-death rc 128+signo via `ExitStatusExt`; merge-order comment | 💡 C4 |
| 8 | `crates/cc-launcher/src/lib.rs` | Tests: partial-window + oversized-id sniff cases; `split_file_consumes_arguments_like_bash`; `derive_survives_degenerate_probe_output_and_non_numeric_max_tok` (41 unit tests total, all green) | supporting |
| 9 | `docs/analysis/specs/launcher.md` | Capture-suite census corrected (42 paired + 12 new-only + 29-case smoke; two passages) | 💡 C7 |
| 10 | `docs/analysis/specs/launcher.md` | `need_tokenizer` geometry-variable precision (internal `ENGINE_GEOM` + wrapper-reachability equivalence argument; cites 1248–1267) | 💡 C8 |
| 11 | `docs/analysis/specs/launcher.md` | `hgn_model_id` snippet: restored `head -c 4 "$1" 2>/dev/null` fidelity | 💡 |

Deliberately NOT changed: the reference's glued-word typo (C9), the
sibling-owned healthcheck red (Y5), the residual host-exposure posture (C6),
the deferred deep-validator bodies (all honestly documented).

---

## 3. Verification tallies (all runs 2026-12-14 UTC, post-fix)

| Gate | Command | Result | ~Time (UTC) |
|---|---|---|---|
| fmt | `cargo fmt -p cc-launcher --check` | CLEAN | 11:12 |
| clippy | `cargo clippy -p cc-launcher --all-targets -- -D warnings` | CLEAN (0 warnings) | 11:12 |
| unit | `cargo test -p cc-launcher` | **41 passed / 0 failed** (+0 doc) | 11:13 |
| workspace (mandated overrides) | `PATH="<pkg>/bin:$PATH" HALOGEN_COLD_CATHODE=<pkg>/bin/halogen-flash-server cargo nextest run --workspace` | **336 run: 335 passed, 1 failed (foreign `halogen_healthcheck_matrix` · `api-closed-port`), 0 skipped** — `cold_cathode_matrix` PASS | FINISHED 11:18:44 (log: `.tmp/review-0.22.3-gates/nextest-workspace-rerun.log`) |
| SKIP reproduction (no override) | same PATH, **without** `HALOGEN_COLD_CATHODE`: `cargo nextest run -p cc-contract-tests cold_cathode_matrix --no-capture` | test PASSES with **33 skip / 8 deferred / 0 fail** — every non-deferred case: "SKIP …: reference or subject binary unavailable" (log: `.tmp/review-0.22.3-gates/nextest-nook-override.log`) | 11:17 |
| parity smoke (regenerated against the FIXED binary, originals untouched) | copy of `smoke.sh` under `.tmp/review-0.22.3-gates/smoke-verify/` | **29/29 PASS, fails=0** | 11:19 |
| stability repeats | `cargo test -p cc-launcher` × 8 (3 + 5 back-to-back) | **8/8 runs 41 passed / 0 failed** | 11:21–11:24 |

**One-off flake observation (disclosed):** a final confirmation pass at
~11:20 UTC reported `40 passed; 1 failed` once; the failing test name was not
captured (summary-only tail). It did not reproduce across the eight subsequent
full-suite runs nor in the workspace nextest re-run above. The suite's known
timing-sensitive surfaces are `wait_for_engine_times_out_while_the_engine_
stays_alive` (2 s poll, `HALOGEN_ENGINE_WAIT_S=1`) and the `closed_port`
bind-then-drop window — both already serialised by `SOCKET_TEST_LOCK` (the
lock's own doc comment calls the window "the flake"). Recommended follow-up
for the owning lane (not actioned here — would exceed conservative scope):
capture failure detail on red (`--fail-fast` off + full output kept) or widen
the expiry threshold to absorb a slowed scheduler.

Transparency note: the FIRST workspace nextest run (finished 11:15:16Z, also
335/336) may have exercised a `target/debug/cold-cathode` artifact older than
the final lib.rs edit (mtime forensics: bin 21:12:59 +1100 vs edit 22:14:49
+1100). Everything was rebuilt (`cargo build --workspace`, 11:18:33 +1100)
and BOTH the workspace gate and the smoke suite were re-run clean against the
fresh artifact — the tallies above are the post-rebuild ones. Scope
hygiene: `git status` shows modifications only in the three scoped files plus
the pre-existing sibling-lane churn (cc-halogen-npu, cc-halogen-tools,
halogen-npu spec/matrix/evidence — reported, untouched).

---

## 4. The cold-cathode SKIP nuance — definitive explanation

**Observation:** with the package bin on `PATH` but WITHOUT
`HALOGEN_COLD_CATHODE`, `cold_cathode_matrix` reports 0 pass / 33 skip /
8 deferred and still exits green.

**Mechanism (read from source, not guessed):**

1. `crates/cc-contract-tests/tests/contract.rs::collect` resolves the
   reference side via `gating::reference_binary(stem)` with
   `stem = "cold-cathode"`.
2. `gating.rs::reference_binary` tries (a) the env var
   `reference_env_var("cold-cathode")` = **`HALOGEN_COLD_CATHODE`** (upper-
   case, `-`→`_`), requiring `path.is_file()`; then (b) a **`PATH` lookup for
   a file literally named `cold-cathode`**.
3. The vendored 0.22.3 package ships its launcher as
   **`bin/halogen-flash-server`** (gcroot listing: `flash_serve`,
   `flash_serve-qwen4a3`, `halogen-flash-server`, `halogen-healthcheck`,
   `halogen-npu`, `halogen-tools`, `halogen-tools-qwen4a3` — there is no
   `cold-cathode` binary anywhere in the package). So with only `PATH`
   prepended, lookup (b) finds nothing and (a) is unset → `None`.
4. `contract.rs` then takes the `(Some(reference), Some(subject)) else` arm:
   every non-deferred case increments `skip` with the (slightly misleading —
   the *subject* resolves fine via `CARGO_BIN_EXE_cold-cathode`) note
   "reference or subject binary unavailable". Skips are notes, not failures,
   hence the green test.

**Why the mandate says "claimed gate with override":** setting
`HALOGEN_COLD_CATHODE=<pkg>/bin/halogen-flash-server` satisfies (a) directly,
which is exactly how the workspace gate run above reaches 335 pass.

**Minimal fix site (SPECULATION — outside this review's scope, not edited):**
`crates/cc-contract-tests/src/gating.rs`. Two clean options:

- a per-stem alias table in `reference_binary`/`reference_env_var` mapping
  the workspace stem `cold-cathode` to the package name
  `halogen-flash-server` (keeps the "name resolves both sides" invariant the
  module doc promises, at the cost of one special case); or
- let each matrix declare an optional `reference_binary`/`reference_env`
  override key consumed by `collect` (more general, touches the harness schema
  and every matrix loader).

Cheapest honest alternative with no code change: keep the invocation contract
(document it in the matrix header — it already hints at the override) that the
gate MUST export `HALOGEN_COLD_CATHODE`. Whichever lane owns `gating.rs`
decides; the launcher lane's own files need nothing.

Related foreign observation for the orchestrator: the same `PATH`-named-
resolution asymmetry does NOT bite `halogen-healthcheck`/`halogen-tools`/
`flash_serve` matrices (those names exist in the package `bin/`), which is
why only cold-cathode all-skips — and the healthcheck matrix's red (Y5) is a
behavioural re-base gap in the sibling crate, not a resolution problem.

---

## 5. Verdict

**APPROVE-WITH-CHANGES.**

- The port is a faithful, well-evidenced transcription of the v0.22.3 dispatch
  layer: every refusal wording, exit code, export set and branch ordering
  checked against the installed entrypoint matches; the O47 image-only drift
  is correctly NOT ported; the deferral ledger is honest; the spec and matrix
  citations resolve to real sections.
- Changes required and applied in this review: R1 (critical I/O regression),
  Y1–Y4 (panic guard, bash-semantics fidelity ×2, matrix launch hazard), plus
  hardening C3/C4 and spec-accuracy fixes C7–C9. All gates re-run clean
  against fresh artifacts: 41/41 unit, clippy/fmt clean, workspace 335/336
  with the sole red foreign (Y5, cc-halogen-healthcheck re-base gap — handed
  to the orchestrator), 29/29 differential parity regenerated, SKIP nuance
  reproduced and explained.
- No commit made; no file outside the three scoped paths touched; scratch
  confined to `.tmp/review-0.22.3-gates/` (792 KB, kept as gate evidence).