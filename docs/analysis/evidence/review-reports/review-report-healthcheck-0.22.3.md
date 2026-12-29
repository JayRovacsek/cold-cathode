# Review report — `cc-halogen-healthcheck` re-base onto reference v0.22.3

- **Reviewer lane:** review-and-fix of the sibling's uncommitted re-base (scope:
  `crates/cc-halogen-healthcheck/**`, `tests/contract/matrix/halogen-healthcheck.toml`,
  `docs/analysis/specs/halogen-healthcheck.md`; read-only evidence corpora).
- **Date:** 2026-12-14, gates swept 12:14:07–12:14:14 UTC; certified battery rounds
  12:18:14 / 12:18:48 / 12:19:15 UTC.
- **Subject binary at certification:** `target/debug/halogen-healthcheck`
  sha256 `d346c54d925ca6f00efb0948c5d5e318768c35f7130041416aad0bb6889c14bb`
  (rebuilt from current source before the battery; stale-bin trap respected).
- **References:** v0.22.3 `3c6f02a2…555ecc` (1023 B, 32 lines, mode 0555);
  v0.20.5 ≡ v0.18.21 `e9d2f67c…3db9` (937 B). Both independently re-hashed.

## Verdict: **APPROVE**

Zero 🔴, zero outstanding 🟡. The re-based port survived adversarial
re-derivation on every observable dimension; the two substantive findings
(spec infidelity; one real WAIT-grammar divergence) were fixed in-lane and
re-verified. Details below.

---

## 1. Independent re-derivations (not trusting the sibling's numbers)

### 1.1 Reference diff — exactly one hunk ✅
`diff -u` of the two store scripts yields a single `api_ok` hunk
(`@@ -15,13 +15,10 @@`); the spec's old-style notation `18,24c18,21` matches
my line numbering exactly. `engine_ok`, dispatch, usage, defaults, `set -u`
untouched. Archived copy: `.tmp/review-hc/ref-0.22.3.sh`; evidence-lane diff
`.tmp/drift-0.22.3/healthcheck-0.20.5-to-0.22.3.diff` is consistent with mine.

### 1.2 The 60-byte request — recounted from the script, not the report ✅
`printf 'GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n' | wc -c`
→ **60**; `od -c` dump matches `HEALTH_REQUEST` byte-for-byte (CRLF framing,
blank line terminator, no extra headers). End-to-end: responder captures on
**both** sides md5 `d6eff5a58ab1c9fef1fb7e6f3cc5aeba` = md5 of the literal
constant; captures `cmp`-identical across ref and port in every api scenario.
Engine capture md5 `b310d14c…` = `PING\n` on both sides. Golden captures kept
at `.tmp/review-hc/cap_api-h200_ref.bin`, `cap_engine-pong_ref.bin`.

### 1.3 Usage line ✅
Hard-coded (not `$0`) in both script and port; 45 bytes incl. trailing LF on
stderr; exit 2; md5 `6027fa61…` identical ref-vs-port for `bogus`, `--help`,
`AUTO` (case-sensitive mode matching confirmed).

### 1.4 `read -r -t` semantics vs bash 5.3p20 (shebang-pinned) ✅
Full quirk battery (`.tmp/review-hc/probe_reads.sh`, results TSV kept):

| W value class | bash verdict | port verdict | outcome-aligned? |
|---|---|---|---|
| `30`, `0.5`, `+1`, `.5`, `1.`, `00`, `99999999999` | accepted | accepted | ✅ (zero parses-but-fails-at-use on **both**) |
| `` (empty), `-1`, `-0.5`, `-0`, `abc`, `2x`, `0x10`, `" 1"`, `"1 "`, `1e0`, `inf`, `nan` | rejected (`read: W: invalid timeout specification` or immediate fail, rc=1) | rejected → 1 | ✅ **after fix** (pre-fix port honoured `1e0` — see 🟡-2) |
| timeout with no data | rc=**142** | `None` → 1 | ✅ terminal-equal |
| EOF with partial bytes (`PAR`, no LF) | **stored AND rc=1** → `|| exit 1` | `None` → 1 | ✅ — the critical fidelity point: partial-then-EOF *fails* even though bash keeps the bytes; end-to-end witnessed via `engine-pongbare-eofpartial` and `api-h200crnonl-eofpartial` (both sides 1, fast) |
| fractional wait honoured (300 ms reply, W=0.6 → ~525 ms both; 250 ms reply, W=.5 → ~485 ms both) | ✅ symmetric elapsed, no early clip, no 30 s default bleed |

`IFS=`-no-trim confirmed: trailing `\r` survives into the globbed line and is
absorbed by `*`; `read` never trims. NUL bytes are silently **dropped** by
bash `read` (measured: `HTTP/1.1 20\0 0 OK\r` → `HTTP/1.1 200 OK\r`, len 16→15
collapse) — an inherent C-string limitation, not reproducible without
emulating data loss; now documented in spec §Method and limitations (💡-2).

### 1.5 Stage order / silent-failure paths / `set -u` / `${1:-auto}` ✅
- Script subshell `( exec 3<>… || exit 1; printf … || exit 1; read … || exit 1; case … esac ) 2>/dev/null`
  maps 1:1 onto `socket_addr → connect → write_all → parse_wait → read_line_within → glob`;
  every bash diagnostic route lands inside `2>/dev/null`, and the port prints
  nothing on any non-usage path (md5 of empty string on stdout/stderr for all
  40+ failure/success scenarios).
- Bad WAIT bites only **after** connect+write succeed (stage-order witness:
  `engine-wait-abc-live`/`api-wait-abc` with a *live healthy responder* → both
  sides 1 in ~5 ms, never reaching a verdict); unparseable/closed ports fail
  before WAIT is examined (`engine-wait-zero-live` fast-1).
- `${1:-auto}` empty-or-absent defaulting: `auto-empty-arg` (argv `""`) →
  0/0 via the auto path; `HALOGEN_PORT=`/`HALOGEN_API_PORT=`/
  `HALOGEN_ENGINE_PING_S=` empty-string env → `:-` defaults on both sides
  (`engine-port-emptyenv` 0/0 against live 8730; `api-wait-emptyenv` 0/0).
- Extra argv words ignored (`api-extra-args-ignored`: `api ""` → 0/0, golden
  capture intact). `set -u` inert (all vars defaulted).

### 1.6 Glob emulation — property-checked at scale ✅
39,192-candidate corpus (hand-curated adversials + exhaustive len≤3 over the
status-line alphabet + skeleton sweeps of positions 7–11 × tails +
mutational fuzz over near-match seeds, incl. CR/TAB/Unicode/full-width).
Bash `case` oracle under **LC_ALL=C and C.utf8** vs the **verbatim-extracted**
Rust `is_http_2xx` (extraction mechanically diffed against `lib.rs`):
**zero divergences**; 359 positives, all真 `HTTP/1.[01] 2XX` shapes.
Class confirmation: leading whitespace ✗, case-sensitivity ✗ (`httP`), literal
dot anchoring (`HTTP/1x` ✗, `HTTP/2.0` ✗, `HTTP/1.1x200` ✗), truncation
(`HTTP/1.1 20` ✗ — two digits mandatory after the leading `2`), pathological
accept (`HTTP/1.1 2000 extra` → **0 on both sides**, witnessed live),
`\r`-anywhere irrelevant (wildcard), bare-CR first line ✗, HTTP/2 preamble ✗.
Artifacts: `corpus` builder `gen_corpus.sh`, `oracle.sh`, `build_matcher.sh`,
`matcher_main_template.rs` (all kept in `.tmp/review-hc/`).

### 1.7 Structural 127-impossibility ✅
`grep -rnE "Command|process_exit|exit_code|spawn|Stdio"` over the crate:
**no** `std::process` machinery in `lib.rs` at all (imports: `env`, `io`,
`net`, `time`); the only `thread::spawn`s are test-responder infrastructure;
`main.rs` uses `ExitCode` solely. `run()` returns literal `{0,1,2}` on every
path — the exit-code domain is total over the script's observable outcomes
(0 healthy / 1 unhealthy / 2 usage); 126/127 are unreachable by construction.
(The `u8::try_from(...).unwrap_or(1)` mask in `main.rs` is dead defence —
💡-4.) Ambient-no-override negative control reproduced the retired 127: the
dev-shell `halogen-healthcheck` resolves to the 0.20.5 script and the matrix
goes red on exactly the two api rows (ref `Some(127)` vs subject `Some(1)`).

### 1.8 Test hermeticity & flake risk ✅ (with one kit-side anecdote, transparently logged)
- Unit tests: ephemeral `bind(0)` listeners (collision-proof), unique
  `CC_TEST_*` env keys (no ambient racing), no `HALOGEN_*` mutation, no
  `run()`-level env coupling; the timeout test can only run *late*, never
  early/successfully-before-deadline (peer never sends `\n`; connection held
  open), asserted floor 150 ms vs nominal 200 ms is sound on a loaded host.
- Stress: 5 consecutive full-suite rounds under concurrent CPU spinners →
  22/22 every round (~5.2 s each). Matrix nextest ×3 under the 0.22.3
  override → PASS ×3 (12/12 cases: auto 3, engine 4, api 2, usage 3).
- **Kit anecdote (not a port finding):** one intermediate battery run showed
  4 false DIFFs where the *reference* side exited 1 in ~5 ms with no capture
  while the subject succeeded — diagnosis: my static port pool (43100+)
  collided with kernel ephemeral allocations, silently killing the ref-side
  one-shot responder (its stderr was dev-null'd). Standalone reproduction of
  the same scenario passed cleanly; the driver was hardened (rresp internal
  bind-retry, visible logs, liveness gate, pool-offset retries, INFRA-FAIL
  class distinct from code DIFF) and **three subsequent full rounds were
  48/48 PASS / 0 DIFF / 0 INFRA**. The port's own test design (bind-0) is
  immune to this class; noted only for future matrix-harness authors.

### 1.9 Matrix/spec truthfulness ✅
- All **28 distinct §-tokens** in `halogen-healthcheck.toml` resolve to real
  sections of the re-based spec (scripted check: `check_citations.sh`;
  backtick/space-insensitive heading match; zero unresolved).
- Dual-reference header caveat verified accurate: ambient → 0.20.5
  (`command -v` confirms the store path), canonical override → 0.22.3 bin dir
  prepend flips the differential to green; retired-127 narrative is
  consistent across spec (§Baseline change consequences 1/3, §Exit codes
  "Retired: 127", archival section marked superseded), matrix header/comment,
  and lib.rs doc header. Ground-truth rows re-validated against
  `.tmp/drift-0.22.3/observation-2026-12-14.txt` (8730 open/PONG, 8731
  closed, python3/nc/socat absent; wire capture octal `0000074` = 60 B ✓).
- Artifact-identity table (sizes, SHAs, 32 lines, 0555, shebang) all match
  my measurements.

---

## 2. Findings

### 🔴 Critical — none.

### 🟡 Important (both FIXED in-lane)
1. **Spec "verbatim" script block was not verbatim.** The `auto` branch lost
   the double quotes around the `/dev/tcp` device path
   (`exec 3<>/dev/tcp/…` vs the script's `exec 3<>"/dev/tcp/…"`), breaking
   the §Behaviour-contract embedding that the spec itself calls verbatim
   evidence (caught by mechanical `cmp` against the store file, char 864).
   Fixed; embedded block now byte-identical (1023 B) to `ref-0.22.3.sh`.
2. **WAIT-parser domain divergence (real, observed end-to-end).**
   `parse_wait` accepted any `f64`-parsable string, so
   `HALOGEN_ENGINE_PING_S=1e0` made the port **honour** an exponent spelling
   the script's `read -t` **rejects** (`read: 1e0: invalid timeout
   specification` → exit 1). Battery witnesses pre-fix:
   `engine-wait-1e0-live` REF 1 / SUB 0, `api-wait-1e0` REF 1 / SUB 0.
   Practical severity low (misconfiguration class), objective falsity high —
   priority-1 explicitly enumerates WAIT behaviour. Fixed by mirroring the
   empirical bash grammar (optional leading `+`, digits, at most one `.`,
   nothing else; negatives/exponents/spaces/radix/`nan`/`inf` rejected;
   `0` parses and fails at use-time exactly like bash; capacity tail
   documented). Post-fix both 1e0 rows PASS (both 1), and the new unit test
   pins 7 accepted + 17 rejected vectors.

### 💡 Suggestions (documented, not actioned beyond notes)
1. **Sibling-report test-count inaccuracy:** the change description claims
   "unit tests 12→21"; git evidence shows HEAD's crate had **10** `#[test]`s
   (`lib.rs` 10, `main.rs` 0, no `tests/` dir) → the honest delta was 10→21
   (now 22 with my mirror-grammar test). No code impact; flagging because
   the review charter asks for contradictions with the sibling's report.
2. **NUL-in-status-line latent divergence:** bash `read` drops NUL bytes
   (measured), the port keeps raw bytes, so a NUL-bearing status line could
   glob-match under the script but not under the port. RFC 9112 forbids NUL
   in status lines; localhost-only probe; reproducing it would mean
   emulating data loss. One-line limitation added to spec §Method and
   limitations.
3. **Ambient-8730 listener dependence:** `auto-*`/`engine-live-*` matrix rows
   cite host state (8730 open at capture). The differential harness makes
   them state-neutral (equality, not pinned values), so they degrade green —
   but the *cited* expectations ("exit 0") only hold while the listener
   lives. Informational; matches the spec's own "behaviour, not topology"
   caveat.
4. **`main.rs` dead defence:** `u8::try_from(run(&argv)).unwrap_or(1)` —
   `run()` is total over `{0,1,2}`, the fallback is unreachable. Harmless;
   left as-is (conservative; a future simplification could
   `ExitCode::try_from(...).expect(...)` or similar).
5. **Service-name ports (`getservbyname`):** disclosed accepted divergence
   (spec impl-note 9); on this host both sides exit 1 for `HALOGEN_PORT=http`
   (no `/etc/services`), so outcome-equivalent here. No action.

---

## 3. Fixes applied (table)

| # | File | Change | Driven by | Verified by |
|---|---|---|---|---|
| 1 | `docs/analysis/specs/halogen-healthcheck.md` | Restored the two `"` around `"/dev/tcp/127.0.0.1/$API_PORT"` in the auto branch of the embedded "verbatim" script | 🟡-1 | `awk`-extract + `cmp` vs store file → identical 1023 B |
| 2 | `crates/cc-halogen-healthcheck/src/lib.rs` | `parse_wait` rewritten to mirror bash `read -t` grammar (scanner + `f64` + `try_from_secs_f64`); doc comment grounded in the empirical probe | 🟡-2 | battery `*-wait-1e0*` rows flipped DIFF→PASS; rounds 2–3 48/48 |
| 3 | `crates/cc-halogen-healthcheck/src/lib.rs` | New `#[test] parse_wait_mirrors_the_bash_read_t_grammar` (7 accept / 17 reject vectors + value asserts); `cargo fmt` pass over the crate | 🟡-2 regression lock | `cargo test -p` 22/22; fmt/clippy clean |
| 4 | `docs/analysis/specs/halogen-healthcheck.md` | §Environment variables: precise WAIT grammar + empirical rejection message + zero-value semantics; §Method and limitations: NUL-drop bullet | 💡-2, spec truthfulness | manual review; no behavioural surface |

`tests/contract/matrix/halogen-healthcheck.toml`: **unchanged** — no
inaccuracy found (citations resolve; retired-127 narrative consistent;
differential semantics make host-state rows robust).

Out-of-scope files untouched (`git status` otherwise mirrors the sibling's
uncommitted state: `cc-halogen-tools/*`, `full-plan.md`,
`cc-halogen-tools/contract-fixtures/` — left alone as instructed).

---

## 4. Final tallies (UTC)

| Gate | Result | When |
|---|---|---|
| `cargo build -p cc-halogen-healthcheck --bins` | ok, sha256 `d346c54d…c14bb` | 12:14:07 |
| `cargo fmt -p cc-halogen-healthcheck -- --check` | CLEAN | 12:14:08 |
| `cargo clippy -p cc-halogen-healthcheck --all-targets -- -D warnings` | exit 0, zero diagnostics | 12:14:09 |
| `cargo test -p cc-halogen-healthcheck` | **22 passed / 0 failed** (5.21 s) + 0 doc-tests | 12:14:12 |
| nextest `halogen_healthcheck_matrix` (0.22.3 PATH override) | **PASS — 12/12 cases** (auto 3, engine 4, api 2, usage 3) | 12:14:14; ×3 total |
| ambient negative control (no override → 0.20.5) | FAIL on exactly `api-default-port`, `api-closed-port` (ref 127 vs sub 1) — as documented | ~12:11 |
| unit-test stress (5 rounds, CPU spinners) | 22/22 ×5 | ~12:12 |
| glob corpus (bash `case` oracle C + C.utf8 vs verbatim-extracted matcher) | **39,192/39,192 agree**, 359 T | ~12:05 |
| differential battery v3 (ref 0.22.3 vs port; 48 scenarios incl. wire-capture equality, EOF-partial, pathological glob, WAIT grammar, empty-env defaults, plus-sign ports, service names, usage bytes) | **48 PASS / 0 DIFF / 0 INFRA** ×3 consecutive rounds | 12:18:14, 12:18:48, 12:19:15 |
| workspace-wide fmt/clippy (informational only — sibling lane in flight) | fmt diffs + 13 clippy diagnostics, **all** in `crates/cc-halogen-tools/{lib,hgn}.rs` (11+2); healthcheck crate contributes none | 12:16 |

## 5. Anything contradicting the sibling's report

1. **Test-count baseline**: "12→21" — actual HEAD baseline was **10** `#[test]`s
   (see 💡-1). End-state 21 was accurate at the time of their run.
2. **"Spec fully re-based"** was 99 % true: the embedded script block had the
   quoting infidelity (🟡-1, now fixed) — the kind of drift a `cmp` against
   the store path catches instantly; recommend making that check a habit for
   any "verbatim" embedding.
3. **Their gate claims reproduce in-lane**: matrix green under the 0.22.3
   override, unit tests green, scoped fmt/clippy clean. Their
   "ambient no-override 344/348 with all four reds attributed to the stale
   0.20.5 devshell reference" — I can verify **two** of those four from this
   lane (the api rows); the other two would sit in other lanes and were not
   assessed here (not a contradiction, a scope boundary).
4. The stale-bin trap is real and was respected: every certification step ran
   against a freshly built binary with the sha recorded above.
5. One *new* semantic gap neither report nor tests had caught: the
   exponent-spelling WAIT divergence (🟡-2) — fixed and locked by test.

## 6. Evidence index (`.tmp/review-hc/`)

`ref-0.20.5.sh`, `ref-0.22.3.sh` (store copies) · `spec-embedded.sh`
(post-fix extraction) · `rresp.rs` + hardened `battery.sh` (v3) ·
`probe_reads.sh` + `probe_reads_results.tsv` (read-t quirk table) ·
`gen_corpus.sh`, `oracle.sh`, `build_matcher.sh`,
`matcher_main_template.rs` (glob equivalence kit) · `check_citations.sh` ·
`details-final-round3.tsv`, `battery-{certified-run,round2,round3}.txt` ·
`final-gates.txt` (timestamped gate sweep) · golden captures
`cap_api-h200_ref.bin` (60 B) / `cap_engine-pong_ref.bin` (`PING\n`).
Compiled kit binaries removed after certification (sources regenerate them);
everything else retained for audit.
