# Impact on the halogen-npu and version matrices

Measured on 2026-12-29 from two gcroot-protected reference outputs on `x86_64-linux`.

## Matrix population

`tests/contract/matrix/halogen-npu.toml` contains 66 case blocks. Three are explicitly deferred because they need fixture directories owned by another component. The remaining 63 cases were executed in each of four suites:

> Review-lane note (2026-12-29): the figures above do not reconcile with the committed
> TOML as of this review's census (~06:05 UTC: 84 blocks, no `deferred` flags, file last
> committed at 1d67075 2026-12-14; the file is being concurrently modified in the sibling
> parity lane, so re-derive populations from the live file). See
> "Matrix-population correction" below; the 63-case suite runs themselves are real
> (per-suite `summary.tsv` row counts verified) but their selection criterion is
> undocumented in the lane evidence.

1. 0.22.3 with the committed inert XRT stub;
2. 0.22.3 with the image-vendored real XRT;
3. 0.26.0 with the same inert stub;
4. 0.26.0 with the image-vendored real XRT.

Every invocation used a 15-second guard. There were 252 case executions and zero timeouts. Return codes, stdout, stderr and the generated bf16 artefact are retained under `.tmp/xrt-vendor/matrix-parity/`; the compact comparison is `.tmp/xrt-vendor/matrix-parity/comparison.tsv`.

## Stub-to-real result

Across all 63 non-deferred cases:

- 0.22.3: **0 cases differed** in return code, stdout or stderr.
- 0.26.0: **0 cases differed** in return code, stdout or stderr.

The `selftest bf16 OUTFILE` case wrote a 6,136-byte artefact in all four suites. All four copies have SHA-256:

```text
db062859ff41d9ff3750c794dcc7ed728f1bc6b4c9244c20c975279bdab45797
```

This result is narrow: the exercised CLI paths validate arguments, open supplied paths and produce their documented usage/errors before requiring a functioning XRT device session. Replacing the stub nevertheless demonstrates that the real `libxrt_coreutil.so.2` loads, resolves `libuuid.so.1`, and preserves the observable contract for those paths.

## Real-runtime cross-version comparison — ADJUDICATED 2026-12-29 (review lane)

The original edition of this section reported two stderr-only differences between the
0.22.3-real and 0.26.0-real suites (`serve-nonexistent` / `listen-nonexistent`: 0.22.3
"No such device with index '0'" vs 0.26.0 "cannot open /nonexistent/devices.hnpm"). An
independent review (this file's amendment pass, 2026-12-29, transcripts under
`.tmp/xrt-review/sample-rerun*` and the round-2 reproduction at
`docs/analysis/evidence/version-diff-0.22.3-0.26.0/npu-repro.txt`) establishes that this
delta is a **measurement artefact of asymmetric instrumentation**, not a behavioural change:

- The builder's own suite manifest (`.tmp/xrt-vendor/matrix-parity/manifest.json`) ran the
  0.22.3 suites through `bin/halogen-npu` (the WRAPPER) and the 0.26.0 suites through
  `libexec/halogen-npu.real` (the RAW binary). The "real vs real" comparison therefore
  paired a wrapper run against a raw run.
- The wrapper force-prepends its package's `opt/xilinx/xrt/lib` to `LD_LIBRARY_PATH`
  before exec'ing `.real`, so a caller-supplied stub directory can never downgrade
  resolution through the public entry point; the raw binary's RUNPATH carries only the
  GCC lib output and honours the caller's `LD_LIBRARY_PATH`.
- Symmetric re-runs (12 cases × 4 entries × 2 generations, 2026-12-29): wrapper entries
  (ambient and stub-injected) are byte-identical across generations for every case; raw
  entries differ between stub and real libraries ONLY on `serve-nonexistent` and
  `listen-nonexistent`, identically in BOTH generations. Under symmetric conditions the
  shipped public contract is generation-invariant: both generations emit
  `halogen-npu:  No such device with index '0'` (rc 1) through `bin/halogen-npu` on this
  device-less host.
- Consequence for the stub-to-real result above: for 0.22.3 both "stub" and "real"
  suites executed through the wrapper, which forces the real XRT libraries, so that
  suite pair could not observe a stub/real difference at all (its zero-delta is partly
  tautological). The 0.26.0 pair ran raw and is the library-sensitive comparison; its
  zero-delta shows the exercised CLI paths validate arguments before any XRT session is
  required (lazy binding masks unresolvable symbols).

Related provenance note (same amendment pass): `libexec/halogen-npu.real` is
byte-identical BETWEEN the two packages (`3d0b6f3b…`, 4,074,889 bytes) because both
generations apply the same deterministic `autoPatchelf` loader-metadata rewrite to the
same image original. It is NOT byte-identical to the raw image object
(image `usr/local/bin/halogen-npu`: `1cec502d…`, 4,055,504 bytes); see DECISION.md open
follow-ups for the comment/wording corrections this implies.

## Contract-matrix consequence of the wrapper (review lane, 2026-12-29)

The differential contract harness (`crates/cc-contract-tests`) injects
`LD_LIBRARY_PATH=@repo/docs/analysis/evidence/halogen-npu/xrt-stub` into every
`halogen-npu` case and resolves the reference stem on `PATH`. Against the pre-vendoring
reference (raw ELF), stub injection produced the spec-era diagnostic
`halogen-npu: cannot open /nonexistent/devices.hnpm` (historical capture:
`.tmp/xrt-vendor/baseline-0.22.3-stub/serve.stderr`). The vendored wrapper overrides the
stub, so the reference now emits `No such device with index '0'` under identical harness
conditions, and `serve-nonexistent` fails the differential (workspace gate at the time of
this review: 361 tests, 360 pass, 1 fail — the fail being exactly this case; the subject
side lives in the sibling `cc-halogen-npu` lane and was not adjudicated here). Phase 9
should re-ground the npu matrix on the WRAPPER-visible contract (per the round-2
recommendation) or consciously retire the stub-injection env for this stem; until then
treat this red as a known, characterised contract-realignment item, not a package defect.

Matrix-population correction (same pass): the committed
`tests/contract/matrix/halogen-npu.toml` as of this review's census (~06:05 UTC; last
committed change 1d67075, 2026-12-14, with concurrent sibling-lane edits now in flight)
contains **84 case blocks and no `deferred = true` flags**. The four suites above each
executed 63 cases (`summary.tsv` row counts verified); the selection criterion that
reduces 84 to 63 is not documented in the lane evidence. The original "66 case blocks /
three explicitly deferred" figures could not be reconciled with the committed file and
are superseded by this note.


## Loader and payload parity

For both outputs, `ldd` was run against every packaged ELF executable and shared object after applying the loader directories declared by the NPU wrapper. None of the dynamic dependency maps it produced contained a `not found` entry; statically linked components were covered by the guarded smoke tests instead. In particular:

- `libxrt_coreutil.so.2` resolves to `$out/opt/xilinx/xrt/lib`;
- `libuuid.so.1` resolves to Nix's `util-linux` library output;
- `libstdc++.so.6` and `libgcc_s.so.1` resolve to the Nix GCC library inputs;
- all three XRT library digests match the image's `xrt.sha256` manifest.

The 0.26.0 package adds `flash_serve-dense27`, `halogen-tools-dense27`, `flash_serve-loom`, the three static front doors, fourteen Python modules plus an evaluation-prompt dataset, three tuning plans, quantisation maps, verification tasks and `r4_qwen4.hsaco`. Guarded smoke tests reached their expected usage/context/version paths for those components without invoking Cargo. The qwen4a3 engine help includes its model-specific option set, and `halogen --help`/`halogen version` identify version 0.26.0.

## Limits of the evidence

No `/dev/accel/accel0` or `/dev/dri` device was available. These results therefore establish loadability, dependency resolution, CLI contract stability and static/data artefact parity. They do not establish successful XRT device initialisation, model loading, inference, quantisation or tuning on real hardware.
