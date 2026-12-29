# XRT-vendor lane — adversarial review report

Reviewer: spawned review subagent (OpenCode session, 2026-12-29 UTC morning)
Lane reviewed: uncommitted XRT-vendoring work — `packages/halogen-flash-server/default.nix`
(+64/-23), new `packages/halogen-flash-server-0.26.0/`, new
`docs/analysis/evidence/xrt-vendor/**`, new `.gcroot/**` roots.
Method: independent re-derivation, byte-level provenance extraction from the protected
image tars, exhaustive ELF/loader sweeps, full workspace gates, 96-invocation sample
re-run suite, and adjudication of the round-2 diff-lane relay. Australian English prose.
No commits made; no paths outside the lane's fix authority were modified.

## Verdict

**APPROVE-WITH-CHANGES.** Counts: 🔴 0 · 🟡 3 · 💡 5. The two documentary changes
required by the review (adjudicated cross-version table + open follow-ups) were applied
in-lane during this pass (table below). The package work itself withstands every
adversarial probe thrown at it: reproducibility is exact, the claimed byte-fidelity holds
for everything the lane actually claims to preserve untouched, patch-elf coverage is
exhaustive, loader resolution is clean under the wrapper-declared paths, and the
wrapper scripts are deterministic. The three yellows are documentation/contract-reality
mismatches introduced or exposed by the lane — all now disclosed in the lane's own
evidence docs, with the residual fixes queued because applying them in the derivation
text would re-hash the outputs and orphan the protected gcroots.

Workspace gate status at review time: **360/361** (one red, fully characterised below —
a contract-expectation realignment item, not a package defect). Phase-8 baseline was
350/350 against the PRE-vendoring reference and an older matrix population; the counts
are not directly comparable (350 → 361 tests grew organically between phases).

---

## Claim-by-claim verification

### 1. Reproducibility — VERIFIED ✅

- Pinned client `/nix/store/pk7xa9f9jdjlhivyx6pldkczyxvrd8sw-nix-2.35.6/bin` exported
  for every nix invocation; builds serialised through the store lock without contention
  (sibling agents run nix concurrently; no lock failures observed).
- `nix build .#halogen-flash-server` (fresh evaluation, 04:56:04–04:56:06Z) resolved to
  **`/nix/store/36y1vwsqv1vsys4svx0dmc2y4ka3mnlp-halogen-flash-server-0.22.3`** — exact
  match to `.gcroot/halogen-flash-server-0.22.3-xrt-vendored`.
- 0.26.0 (not flake-wired) evaluated the documented way —
  `pkgs.callPackage packages/halogen-flash-server-0.26.0/default.nix { }` against
  `builtins.getFlake … .inputs.nixpkgs` (impure, 04:58:10–04:58:17Z) — resolved to
  **`/nix/store/y68wxk0358ivvxn34mi71g52jdl70bi7-halogen-flash-server-0.26.0`** — exact
  match to `.gcroot/halogen-flash-server-0.26.0-xrt-vendored`.
- Because store paths are content-addressed by derivation text, path equality from a
  fresh evaluation is proof that today's tree evaluates to the identical derivation that
  produced the protected outputs. Every fetch in both expressions is fixed-output
  (`dockerTools.pullImage` with `imageDigest` + `outputHash`; `fetchFromGitHub` with
  pinned `rev` + `hash`); nixpkgs comes from `flake.lock`. No floating inputs found.
- Wrapper text determinism was additionally stress-tested: a renamed-pname rebuild of the
  entire 0.22.3 expression (probe, 05:36Z) and two instrumented rebuilds (trace,
  05:43–05:47Z) reproduced the pipeline deterministically, including the (pre-existing,
  see 💡 C3) tuning-default rendering. The realised probe outputs differ from the
  protected ones only by their own store-path prefixes, as expected.
- Provenance anchors re-verified independently: realised image tar SHA-256s match
  PROVENANCE.md exactly (`3ba0d30b…` for 0.22.3, `09425c1b…` for 0.26.0); the restored
  `.gcroot/docker-image-halogen-flash-server-0.22.3` is genuine.

### 2. Byte fidelity — VERIFIED for all claimed-untouched payloads; one wording defect found (🟡 F1)

Independent extraction: a whiteout/emulation-aware streaming reader
(`.tmp/xrt-review/imgdiff.py`, run 06:08:13–06:08:18Z over both protected image tars;
23,445 and 15,814 member events; 831 and 4 whiteout events; zero unresolved hardlinks)
hashed every claimed artefact on the IMAGE side, which was then three-way compared
against the documented manifests, the package outputs, and the images' own
`opt/halogen/npu/xrt.sha256`:

| Artefact | Image side | Package side | Verdict |
|---|---|---|---|
| `libxrt_core.so.2` | `56fad67c…` (1,389,376 B) | identical | ✅ image↔manifest↔package |
| `libxrt_coreutil.so.2` | `7267014b…` (7,645,112 B) | identical | ✅ |
| `libxrt_driver_xdna.so.2` | `4adc19ac…` (637,584 B) | identical | ✅ |
| `xrt.sha256` manifest | lists exactly the trio above | copied byte-identically into BOTH packages (`bb81dcb9…`) | ✅ self-check chain closed |
| `xrt.version` | `2.27.0` | copied | ✅ the "XRT 2.27.0" claim is directly confirmed |
| `r4_qwen4.hsaco` (0.26.0) | `8025ae91…` | identical | ✅ kernel bytecode preserved unpatched (correctly excluded from the patch list) |
| licences `npu/` corpus | present (8 licence files per image event-count) | 4 files per package output | ✅ copied wholesale; cross-generation identical per diff-lane census |
| `libexec/halogen-npu.real` | image original `1cec502d…` (4,055,504 B) | `3d0b6f3b…` (4,074,889 B) | ⚠️ **NOT** byte-identical to the image — see F1 |
| engines (`flash_serve*`, `halogen-tools*`) | pre-patch bytes | post-`autoPatchelf` bytes (RPATH/runpath rewrites) | ✅ expected; parity doctrine per diff-lane lesson rests on contract, not cross-build ELF hashes |
| `bin/halogen-healthcheck` | 968 B script `2798ed21…` | 1,023 B `3c6f02a2…` | ✅ differs only by the `patchShebangs` rewrite (expected Nix fixup) |

Cross-package identity of `libexec/halogen-npu.real` (`3d0b6f3b…` in both) is TRUE and
explained: both generations apply the same deterministic loader-metadata rewrite to the
same identical image original. Bonus cross-validation: the 0.26.0 image's pristine
`flash_serve-loom` hash `066be276…` matches the fork build hash recorded in
`opt/halogen/loom-build.txt` (diff-lane notes §1).

**BINARIES.txt audit: 34/34 rows re-hashed against the realised outputs — every row
matches, zero missing, zero mismatches** (full coverage, not spot-check; ~05:09Z).

F1 detail: the derivation comments ("Keep the image-owned NPU ELF byte-identical under
libexec") and DECISION.md's "without exposing a mutable, ELF-patched copy" phrasing
overstate fidelity — the explicit `autoPatchelf` invocation rewrites `.real` in place.
The builder's own `check-0.22.3-byteexact.txt` never claimed image-byte equality for
`.real` (it covers only the XRT trio + RPATH listings), so this is a wording defect in
the lane docs/code-comments, not a false measurement. Amendment applied to DECISION.md
(open follow-up 1); the derivation comment text is queued for the next text-changing
commit because editing it now would re-hash both outputs.

### 3. Patch-elf completeness — VERIFIED ✅

Full ELF inventory by magic scan of both outputs (23 ELFs total; `.tmp/xrt-review/audit_results.txt`):

- 0.22.3 (8 ELFs): XRT trio (deliberately unpatched), `flash_serve`, `flash_serve-qwen4a3`,
  `halogen-tools`, `halogen-tools-qwen4a3`, `libexec/halogen-npu.real` — all six
  patchable ELFs appear in the explicit `autoPatchelf --` list. `bin/halogen-healthcheck`
  is a shell script, not an ELF (see 💡 C2 for the harmless-but-inaccurate list entry).
- 0.26.0 (15 ELFs): adds `flash_serve-dense27`, `flash_serve-loom`,
  `halogen-tools-dense27`, front doors `opt/halogen/bin/{halogen,halogen-encode,halogen-kit}`
  — all named in the explicit list. Magic-scan classification: `halogen` and `halogen-kit`
  are genuinely **static** (`EXEC`), `halogen-encode` dynamic; the statics need no loader
  repair, and `r4_qwen4.hsaco` (GPU bytecode, not a loadable program) is correctly absent
  from the list — its image↔package hash equality proves the exclusion preserved it.
- **No ELF the explicit invocation should have covered was missed.**
- Loader sweep (`ldd` from the store's glibc-bin output, under each package's own
  wrapper-declared `LD_LIBRARY_PATH`, ~06:10Z): **zero `not found` entries across every
  dynamic ELF in both outputs** (21 DYN checked; 2 statics reported n/a). The wrapper
  loader dirs parse cleanly out of `bin/halogen-npu` and are the source of truth used.

### 4. Wrapper determinism — VERIFIED ✅

- Both `bin/halogen-npu` wrappers: fixed makeWrapper preamble, three absolute store-path
  loader dirs in a deterministic order (xrt lib → gcc lib → util-linux lib, matching
  DECISION.md's documented order), inherited `LD_LIBRARY_PATH` appended last with
  de-duplication, `exec "<own>$out/libexec/halogen-npu.real" "$@"`. No mutable paths,
  no `/build` or `$HOME` references, no unpinned anything.
- Both `bin/halogen-flash-server` launchers: same discipline plus the full ENV-default
  export block; 0.26.0 correctly omits `HALOGEN_KV_SLOTS` (documented rationale: the
  entrypoint computes geometry-specific slots) and exports
  `HALOGEN_R4_HSACO="${HALOGEN_R4_HSACO:-<y68wxk0358…>/share/halogen/r4_qwen4.hsaco}"`
  — the target exists and is hash-verified (8025ae91…, image-identical).
- `_hg_root`: left unset by design; the entrypoint's root-relative probes resolve against
  the absolute rewritten store paths (the sed rewrites `/opt/halogen` and
  `/opt/xilinx/xrt` to `$out/…`; the entrypoint's `tuning_plan_copy()` `baked=` line
  demonstrably carries the rendered store path). DECISION.md's rejection rationale
  (double-prefixing) is sound and matches the observed scripts.
- `bash -n` passed on all six scripts (both wrappers + both entrypoints per generation).
- Noted anomaly (pre-existing, 💡 C3): the 0.22.3 launcher's tuning/vocab defaults are
  rendered as the build's own `$out` paths although the derivation text carries the
  orphaned `/1rz4g4zn…` literals. Established by controlled experiment: `makeWrapper`
  itself echoes `--run` verbatim (micro-probes, both hook-less and production-hook
  configurations), the conversion happens before the function call, is deterministic and
  output-keyed, reproduces across three generations and two fresh rebuilds, and was
  already recorded as an unidentified-mechanism anomaly at full-plan.md 2026-12-14
  (also observed in nix-config's own build). Functionally benign — the defaults resolve
  to the shipped tuning plan/vocab, which is strictly better than dangling literals.
  Root cause remains unidentified (bounded, not solved); the 0.26.0 derivation's explicit
  `'"$out"'` style is the clearer contract to adopt at Phase 9.

### 5. Full gate on the vendored 0.22.3 — RUN; 360/361, one red fully characterised (🟡 F2)

Environment: `nix develop` (flake toolchain: cargo/rustc/cargo-nextest from the pinned
nixpkgs); the dev shell places the vendored reference on `PATH` natively — verified
in-log: `PATH-check` resolved `halogen-npu`, `flash_serve`, `halogen-tools`,
`halogen-healthcheck` all to `/nix/store/36y1vwsq…/bin/…`. Crate-source manifests taken
before and after the gate window: **zero churn during the runs** (the sibling lanes were
active around, but not inside, the window).

- `cargo build --workspace --bins`: **CARGO_EXIT=0**, "Finished dev profile in 0.01s"
  (05:48:43–05:48:47Z) — fingerprint-fresh cache from the siblings' most recent builds;
  no compile errors from their mid-edit crates at gate time.
- `cargo nextest run --workspace`: **361 tests run: 360 passed, 1 failed, 0 skipped**
  (05:52:41–05:52:49Z, NEXTEST_EXIT=100). Passes include `halogen_tools_matrix`,
  `serve_matrix`, `cold_cathode_matrix`, `repack_matrix`, launcher/healthcheck unit
  suites. The single red:
  `cc-contract-tests::contract halogen_npu_matrix`, mode serve (1 pass, 1 fail), case
  `serve-nonexistent`: reference stderr `halogen-npu:  No such device with index '0'`
  vs subject stderr `halogen-npu: cannot open /nonexistent/devices.hnpm` (both rc 1,
  stdout empty). Note the harness's panic-on-fail masks the matrix's later modes within
  that single #[test]; the visible mode tallies are usage 12/0, selftest 3/0, replay 2/0,
  serve 1/1.
- Attribution (controls run 06:11–06:13Z): the PRE-lane reference (`.gcroot/halogen-
  flash-server-0.22.3`, raw ELF) under the matrix's stub-injected env emits exactly the
  subject's string (`cannot open /nonexistent/devices.hnpm`) — and the Phase-8-era
  baseline capture `.tmp/xrt-vendor/baseline-0.22.3-stub/serve.stderr` records the same.
  The vendored wrapper force-prepends the real XRT libs, so the REFERENCE side's
  observable flipped; the differential red is lane-induced on the reference side. The
  subject side (Rust port, `cc-halogen-npu`) is sibling-lane territory and was observed
  black-box only, not adjudicated or touched.
- Vs the 350/350 baseline: not directly comparable (test population grew 350→361 between
  phases; baseline ran against the pre-vendoring ambient reference). Nothing else in the
  tools/healthcheck/launcher/flash_serve/cold-cathode/repack matrices shifted under the
  vendored output — those suites are green.
- Caveat recorded: `tests/contract/matrix/halogen-npu.toml` began changing under the
  sibling parity lane DURING this review (git status at 06:15Z shows it modified plus new
  `contract-fixtures/` trees); the census below reflects the file as committed at
  1d67075 and as observed at ~06:05Z. Foreign churn: reported, not fixed.

### 6. Sample re-run of the four-suite claim — VERIFIED, plus relay adjudication

Own suite (`.tmp/xrt-review/sample-rerun.sh`, executed to completion 06:13:36Z): 12
representative cases (no-args, help-flag, selftest, replay-nonexistent, serve,
serve-nonexistent, listen, listen-nonexistent, probe, convert, convert-unknown-flag,
selftest-bf16-outfile) × 4 entries (wrapper+ambient, wrapper+stub-injected, raw+stub,
raw+wrapper-declared-real) × 2 generations = 96 invocations, plus 8 bf16 artefact
productions. Results (`.tmp/xrt-review/sample-rerun-summary.txt`):

- Wrapper dominance: E1 ≡ E2 for every case in every generation (stub injection can
  never downgrade resolution through `bin/halogen-npu`) ✅ — confirms the mechanic
  documented by the diff lane.
- Cross-generation symmetry: wrapper-entry fingerprints identical across generations for
  all 12 cases ✅ — the shipped public contract is generation-invariant on the exercised
  CLI paths.
- Stub-vs-real isolation: raw entries differ between stub and real libraries ONLY on
  `serve-nonexistent`/`listen-nonexistent` (the device-probe family); all usage/grammar
  paths are library-indifferent (lazy binding masks unresolvable XRT symbols) ✅.
- bf16 artefact: all 8 productions hash to
  **`db062859ff41d9ff3750c794dcc7ed728f1bc6b4c9244c20c975279bdab45797`**, 6,136 bytes —
  matches the claim and the builder's four retained artefacts ✅.
- Required-case coverage: selftest bf16 ✅, probe ✅, convert-usage (`convert`,
  `convert-unknown-flag` rc=2 naming the offending word) ✅, serve-nonexistent ✅,
  listen-nonexistent ✅ — exceeds the ≥8 requirement.

**Relay adjudication (diff-lane round 2): ARTIFACT ALLEGATION CONFIRMED.** The builder's
suite manifest (`.tmp/xrt-vendor/matrix-parity/manifest.json`, read directly) proves the
asymmetry: 0.22.3 suites ran `bin/halogen-npu` (wrapper), 0.26.0 suites ran
`libexec/halogen-npu.real` (raw). The IMPACT cross-version "diagnostic-order change"
therefore compared wrapper-run vs raw-run. Under symmetric conditions — my wrapper
entries and the diff lane's 16-cell reproduction agree — both generations emit
`No such device with index '0'` (rc 1) for both cases; `cannot open …/devices.hnpm` is
reachable only via raw-binary + stub-library combinations. Secondary nuance established
from the same manifest: the builder's 0.22.3 "stub" suite was wrapper-executed, hence
effectively real-library throughout — its stub-vs-real zero-delta is partly tautological;
the genuinely library-sensitive comparison is the 0.26.0 raw pair (zero delta there is
meaningful). IMPACT-MATRICES.md has been amended in-lane with the corrected table, the
mechanic, the tautology nuance, and the contract consequence; the original claim trail is
preserved in the amendment text.

### 7. Governance call — recommendation: OPTION (A), leave unwired

Rationale (weighed, not implemented — no `flake.nix` edit made):

1. Phase 9 will swap the main derivation to 0.26.0 anyway; a second flake output is
   transitional surface that must later be removed or reconciled.
2. Both derivations install programs under the SAME names (`halogen-flash-server`,
   `flash_serve`, `halogen-npu`, …). Wiring both into the flake invites PATH ambiguity
   in the dev shell and in the contract harness's stem resolution — a real footgun given
   the harness already documents stale-shadow traps (dev-environment.md §PATH
   discipline).
3. Observable drift already exists between the twins (tuning-default style `'"$out"'` vs
   orphan literal; KV_SLOTS default present/absent; engine sets). Wiring now enshrines
   the divergence; the Phase-9 swap collapses it.
4. The derivation remains fully reachable today via the documented `pkgs.callPackage`
   incantation (PROVENANCE.md §Build and verification commands), which this review
   re-verified reproduces the protected output exactly.
5. Coordination economy: sibling/chore lanes are actively editing the tree; a one-line
   flake edit is permitted but unnecessary risk without a consumer that needs it now.

Revisit (B) only if Phase 9 slips materially or a consumer genuinely needs both
references wired simultaneously; at that point prefer swapping the main output over
adding a parallel one.

### 8. GC-root hygiene — VERIFIED ✅ (one doc-refresh flag outside lane authority)

- All seven roots resolve to live store paths (checked 06:15Z): both docker-image tars,
  ghidra, 0.20.5, 0.22.3 (pre-lane), and both `-xrt-vendored` roots. No stray roots
  added by this review (all probe/trace links live under `.tmp/xrt-review/`).
- Naming conventions consistent with the existing scheme
  (`<pname>-<version>[-descriptor]`, `docker-image-<pname>-<version>`).
- The restored `docker-image-halogen-flash-server-0.22.3` is genuine: realised tar
  SHA-256 matches PROVENANCE.md's pinned digest lineage.
- PROVENANCE.md's "resolve at use time rather than copying a store path into
  configuration" is coherent with docs/dev-environment.md's doctrine (gcroots as stable
  handles; PATH-prepend discipline; "a root you control beats whatever the ambient PATH
  happens to offer"; recreate-on-fresh-host). No contradiction found.
- 💡 C4 (outside this lane's fix authority, flagged for the chore lane):
  dev-environment.md's "Current occupants … full listing" (checked 2026-12-29) lists
  only four roots and is now stale — the two `-xrt-vendored` roots and the 0.22.3 image
  root postdate it.

---

## Findings ledger

| # | Sev | Finding | Disposition |
|---|-----|---------|-------------|
| F1 | 🟡 | `libexec/halogen-npu.real` is NOT byte-identical to the image original (autoPatchelf rewrites it: image `1cec502d…`/4,055,504 B vs package `3d0b6f3b…`/4,074,889 B); derivation comments and DECISION.md wording overstate fidelity. Cross-generation identity is real and explained. | DECISION.md amended (open follow-up 1). Derivation-comment correction QUEUED to the next text-changing commit (editing now re-hashes outputs and orphans the gcroots). |
| F2 | 🟡 | Undisclosed contract-matrix consequence: the wrapper's forced XRT prepend flips the reference-side observable under the harness's stub-injected env; workspace gate now 360/361 with `halogen_npu_matrix serve-nonexistent` red (lane-induced reference side; subject side belongs to the sibling lane). Pre-lane behaviour and the Phase-8 baseline capture the old string. | Disclosed + analysed in IMPACT-MATRICES.md amendment ("Contract-matrix consequence"); Phase-9 realignment recommended (re-ground on wrapper-visible contract or retire stub injection for this stem). Not fixable in-lane without touching tests///crates owned elsewhere. |
| F3 | 🟡 | Matrix-population figures in IMPACT-MATRICES.md (66 blocks / 3 deferred / 63 run) do not reconcile with the committed TOML as of census (~06:05Z: 84 blocks, zero `deferred` flags); the 63-case selection criterion is undocumented in the lane evidence (suite `summary.tsv` row counts of 63 verified genuine). | Correction note added in-lane with concurrent-churn caveat; Phase 9 to re-derive populations from the live file. |
| C1 | 💡 | Front-door `exec cat` wart: 0.26.0 entrypoint `front-door` mode cats `$out/opt/halogen/bin/halogen`, a static ELF in the Nix layout (diff-lane cosmetic finding — confirmed by magic scan). | Recorded in DECISION.md open follow-up 2; text sidecar or mode removal at next derivation touch. |
| C2 | 💡 | `bin/halogen-healthcheck` (a shell script, not an ELF) is passed to `autoPatchelf --` in both derivations — harmless no-op, but the "named executables" list is imprecise. | Queued with F1's comment fix (same re-hash hazard). |
| C3 | 💡 | Orphan `/1rz4g4zn…` tuning-default literals in the 0.22.3 derivation (pre-existing since b21da73; full-plan.md 2026-11-04 spec-fidelity decision); realised wrappers render their own `$out` instead via a deterministic, output-keyed rewrite whose mechanism remains unidentified (bounded experimentally: not makeWrapper, not any of the three setup hooks, not fixups; reproduces across generations and fresh rebuilds). Benign in effect. | Recorded in DECISION.md open follow-up 3; adopt the 0.26.0 `'"$out"'` style at Phase 9. |
| C4 | 💡 | dev-environment.md gcroot "full listing" stale (four roots listed; seven exist). | Outside lane authority — flagged for the chore lane. |
| C5 | 💡 | Package-side `opt/halogen/npu/xrt.sha256` (byte-identical to both image manifests, `bb81dcb9…`) is absent from BINARIES.txt's inventory. | Optional one-line addition at next evidence commit. |

## Fixes applied (this review)

| File | Change | Authority |
|---|---|---|
| `docs/analysis/evidence/xrt-vendor/IMPACT-MATRICES.md` | Replaced the false "diagnostic-order change" cross-version section with the adjudicated account (artefact + mechanic + symmetric-run transcripts reference); added wrapper-dominance/tautology nuance to the stub-to-real result; added "Contract-matrix consequence" section (F2); added matrix-population correction with churn caveat (F3); added `.real` provenance note (F1); annotated the original population paragraph. | Lane ownership (`xrt-vendor/**`) |
| `docs/analysis/evidence/xrt-vendor/DECISION.md` | Added "Open follow-ups" §1–5 (F1 wording, C1 front-door wart, C3 orphan literals, F2/F3 realignment pointers, governance disposition). | Lane ownership (`xrt-vendor/**`) |

No code, derivation, flake, test, matrix, or sibling-lane file was modified. No commits.

## Gate tallies (timestamps UTC, with reference paths used)

| Gate | Window | Result | Reference used |
|---|---|---|---|
| `nix build .#halogen-flash-server` (fresh eval) | 04:56:04–04:56:06Z | `/nix/store/36y1vwsq…` == gcroot target ✅ | flake attr → vendored 0.22.3 derivation |
| 0.26.0 callPackage rebuild (impure getFlake inputs) | 04:58:10–04:58:17Z | `/nix/store/y68wxk03…` == gcroot target ✅ | `packages/halogen-flash-server-0.26.0/default.nix` + locked nixpkgs |
| BINARIES.txt mechanical audit | ~05:09Z | 34/34 match ✅ | both vendored gcroot outputs |
| ELF inventory + static/dynamic census | ~05:09Z | 23 ELFs, coverage complete ✅ | both vendored gcroot outputs |
| Image-tar extraction + 3-way hash comparison | 06:08:13–06:08:18Z | trio/manifest/hsaco/licences ✅; `.real` mismatch vs image original (F1) | both protected docker-image gcroot tars |
| `bash -n` × 6 scripts | ~05:25Z | all pass ✅ | both vendored outputs |
| Wrapper determinism read-through | ~05:25Z | deterministic ✅ (C3 anomaly noted) | both vendored outputs |
| ldd sweep (wrapper-declared loader dirs) | ~06:10Z | 0 `not found` across 21 DYN ELFs ✅ | both vendored outputs |
| `cargo build --workspace --bins` | 05:48:43–05:48:47Z | exit 0, 0.01s cached-fresh ✅ (no churn in window) | live tree (siblings' current state) |
| `cargo nextest run --workspace` | 05:52:41–05:52:49Z | **361 run / 360 pass / 1 fail / 0 skip**; red = `halogen_npu_matrix serve-nonexistent` (F2) | devshell PATH → vendored `36y1vwsq…/bin` (PATH-check verified) |
| Sample re-run suite (12 cases × 4 entries × 2 gens) | → 06:13:36Z | 96 invocations; parity + symmetry + isolation confirmed; bf16 `db062859…` ×8 ✅ | both vendored outputs + committed stub |
| Micro-probes / trace rebuilds (C3 bounding) | 05:36–05:47Z | makeWrapper verbatim; rewrite pre-call; deterministic ✅ | pinned nixpkgs via flake inputs |

## Could NOT verify (stated explicitly)

1. **Hardware inference behaviour** — no `/dev/accel/accel0`, no `/dev/dri` on this host;
   all evidence is loader/CLI/artefact-level, exactly as the lane documents. Not attempted.
2. **Root cause of the `/1rz4…`→`$out` wrapper rewrite (C3)** — bounded experimentally
   (not makeWrapper; not the three setup hooks; not fixup phases; deterministic and
   output-keyed across four builds) but the transforming component was not identified.
   A local-only build (`--option builders ''`) against the ssh-ng remote builder
   (`dragonite.local`) is the natural next probe; left queued as optional.
3. **The 84→63 case-selection criterion** — the runner that produced each suite's
   `summary.tsv` was not retained in the lane evidence (only the comparer
   `analyze-matrix-parity.py` and the manifests); the criterion is unrecoverable from
   what exists.
4. **Subject-side (`cc-halogen-npu` port) behaviour behind the F2 red** — sibling-lane
   territory; observed black-box (current binary emits the pre-vendor string) but not
   root-caused, per the no-touch constraint. The reference-side flip alone accounts for
   the differential failing.
5. **Image-side final-state file counts for licences/tools** — my extractor's counters
   are event-based (pre-whiteout-collapse); package-side counts were verified directly
   instead (0.26.0: 14 `.py` modules — matching the docs' "fourteen Python modules"
   claim; 4 licence files per package, cross-generation identical per the diff-lane
   census).
6. **clippy / rustfmt / `nix flake check`** — outside this review's gate brief (Phase-8
   certification covered them pre-lane; the lane's files are Nix, and `nix build`
   evaluation of both packages succeeded).

## Evidence inventory (scratch, `.tmp/xrt-review/`)

`review-report.md` (this file) · `rebuild-0223.log`, `rebuild-0260.log` ·
`diff-0223.patch` · `audit_outputs.py`, `audit_results.txt` · `imgdiff.py`,
`imagediff-run.log`, `imgout-0223/`, `imgout-0260/` (incl. dumped image-side
`xrt.sha256`/`xrt.version` texts) · `ldd-sweep.sh`, `ldd-sweep-results.txt` ·
`sample-rerun.sh`, `sample-rerun/` (96 invocation logs + 8 bf16 artefacts),
`sample-rerun-summary.txt` · `micro-wrap.nix`, `probe-default.nix`, `trace-default.nix`,
`probes-ab.log`, `probe-build.log`, `trace-build.log`, `trace2-build.log` ·
`hook-sweep.txt` · `manifest-before.txt`, `manifest-after.txt` (churn proof) ·
`nix.conf` · probe out-links `link-0223-rebuild`, `link-0260-rebuild`,
`link-probe-plain`, `link-probe-hooked`, `link-probe-wrap`, `link-trace`,
`link-fresh-0223` (store registrations under `.tmp/`; harmless, removable with
`rm <link>` + GC if ever wanted).

Cleanup note: nothing was written outside `.tmp/xrt-review/` and the two amended
evidence documents; the seven `.gcroot` roots are untouched; no store path was
deleted or altered.
