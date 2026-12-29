# cold-cathode

> [!WARNING]
> **Work in progress.** The CLI contracts for all five entry points are
> implemented and verified by differential testing, and on ROCm hosts the
> engine now loads the reference's shipped AMDGPU code objects — but the
> GPU compute path (running generation through those kernels) is still
> under construction, so generation latency does not yet match upstream
> halogen. Treat this repository as an in-progress proof of concept, not a
> drop-in replacement.

## What this is

**cold-cathode** is a Rust reimplementation of the `halogen-flash-server`
binary blobs published by
[peonist-ai/halogen-flash-server](https://github.com/peonist-ai/halogen-flash-server)
(v0.22.3; the private-source `qwen4a3` engine family ships alongside as
vendored data, consumed rather than reimplemented). The ported surfaces —
`flash_serve`, `halogen-tools`, `halogen-npu`, the `halogen-healthcheck`
shell script and the `halogen-flash-server` launcher — were reverse-engineered with
[REA](https://github.com/morluto/rea) and rebuilt
in Rust, validated by differential testing against the original binaries: for
every way you can invoke a halogen binary, invoking the cold-cathode equivalent
produces the same stdout, stderr and exit codes. The upstream Python front-end
and data assets (`flash-tune.plan`, `draft-vocab.lists`, `npu/models.txt`) are
reused as data, not rewritten.

## Credit

All the credit for halogen goes to its authors —
[peonist-ai/halogen-flash-server](https://github.com/peonist-ai/halogen-flash-server)
is excellent work, and this repository exists only because it does.

This package is **simply a validation of local model capability, Rust
implementation and agentic flows and skills** — it is not a replacement for
halogen and not a competing product. Upstream halogen remains the canonical
implementation; cold-cathode is a proof-of-concept exercise in what AI agents,
armed with reverse-engineering tooling and structured skills, can faithfully
rebuild from a shipped binary.

## Provenance & licensing

| Item | Detail |
|---|---|
| Upstream source | [`github.com/peonist-ai/halogen-flash-server`](https://github.com/peonist-ai/halogen-flash-server) v0.22.3 |
| Upstream licence | Peonist EULA (`lib.licenses.unfreeRedistributable`) |
| cold-cathode licence | GPL-3.0 (see [`LICENSE`](../LICENSE)) |
| Rust code | Original work, derived from reverse-engineered contracts — not derived from upstream source code |
| Reference derivation | `packages/halogen-flash-server/default.nix`, reconstructed from the upstream Nix derivation; `nix build .#halogen-flash-server` reproduces the v0.22.3 package |
| OCI image digest | `sha256:ef5f63e9622be3e2a2c710173af2d6915ee7d8e6a466f5ded8e73fbaffcb430f` |
| Vendoring note | The 0.22.x image references XRT (`npu/xrt.sha256` pins); this package does not vendor it yet — vendoring is an active work-stream — so NPU mode relies on the host providing XRT on the loader path, or on the contract-test stub |

The Rust sources are original implementations written against contracts
(specs) derived from REA evidence — strings, symbols, decompiled control flow
and observed CLI behaviour — so the copyleft licence on the Rust code does not
conflict with the upstream EULA on the vendored binaries. The REA evidence
itself is committed under [`docs/analysis/`](../docs/analysis/) so the
evidence-before-implementation trail is reviewable.

## Quick start

The repository is driven entirely by a Nix flake (single pinned `nixpkgs`
input). It offers two packages:

```console
$ nix build .#cold-cathode          # the Rust reimplementation
$ nix build .#halogen-flash-server  # the upstream v0.22.3 package (reference)
```

Run the reimplementation:

```console
$ result/bin/cold-cathode
```

(or `nix run .#cold-cathode`). For a development shell with the full Rust
toolchain — `cargo`, `rustc`, `clippy`, `rustfmt`, `cargo-nextest`,
`nixfmt` — plus the halogen reference package on `PATH` (needed by the
differential test harness):

```console
$ nix develop
```

For environment hygiene — direnv re-approval after an allow-store wipe, the
`.gcroot/` policy for reference outputs, PATH discipline (prepend, never
append) and the stale-bin rebuild-before-matrix rule — see
[`docs/dev-environment.md`](../docs/dev-environment.md).

The Rust binaries keep the upstream names (`flash_serve`, `halogen-tools`,
`halogen-npu`, `halogen-healthcheck`) so the launcher's dispatch logic ports
1:1; only the launcher itself is renamed (`cold-cathode`). Installing both
packages into one Nix profile therefore collides on the shared bin names —
each package stands alone.

## How it was built

1. **REA reverse engineering.** Each vendored binary was opened with
   [REA](https://github.com/morluto/rea): strings, symbols and imports
   extracted, `main` and CLI argument parsing decompiled, and the raw evidence
   exported to `docs/analysis/evidence/<binary>/`. (`halogen-healthcheck`
   turned out to be a shell script, not an ELF — its contract was derived by
   transcription instead.)
2. **Spec-driven development.** Per-binary contract specs
   (`docs/analysis/specs/<binary>.md`) were written from the evidence —
   complete flag tables, exact error wording, env-var tables, exit codes and
   verbatim help text — reviewed, and then frozen as the source of truth. The
   specs, not the decompiled source, define correctness.
3. **Differential test harness.** `crates/cc-contract-tests` reads per-binary
   invocation matrices (`tests/contract/matrix/*.toml`), executes both the
   halogen binary and the cold-cathode binary for every entry, normalises
   volatile output (argv[0], timestamps, PIDs, ports, store paths), and asserts
   byte equality. Written test-first: the harness ran red against stub binaries
   before any real implementation existed.
4. **Agentic workflow.** The whole project — planning, REA runs, implementation,
   review, docs — was executed by AI agents following codified skills
   (reverse-engineering, TDD, verification-before-completion) with an
   orchestrator/subagent execution model: independent work streams dispatched
   in parallel, every code change reviewed by a separate code-reviewer agent
   before it was considered done.
5. **Version-bump porting.** When upstream moved from v0.18.21 to v0.20.5, the
   vendored package was bumped manually and the added features were identified
   with a REA-driven binary diff (`docs/analysis/evidence/
   version-diff-0.18.21-0.20.5/`), distilled into an objectives list
   (`docs/analysis/objectives-v0.20.5.md`), and ported in parallel per crate —
   launcher, engine and NPU — each stream reviewed before landing. The v0.20.5
   Python front-end and data-asset features (objectives O9–O31) needed no Rust
   work: the bump delivered them directly under the reuse-as-data rule. The
   same workflow ran again for v0.20.5 → v0.22.3 (phase 8: objectives O39–O67,
   evidence `version-diff-0.20.5-0.22.3/`, four parallel per-crate lanes behind
   review gates, certified green at 350/350 differential tests), and is
   underway for the current latest tag v0.26.0 (objectives O68–O86, tag-commit
   anchored per the round-2 rule).

## Unsafe Rust

The full policy lives in [`docs/unsafe-policy.md`](../docs/unsafe-policy.md).
Summary (updated 2026-12-29 — the v0.22.3 NPU rebase added the typed
`RunList`/`wrap_bo` FFI bindings; counts below are SAFETY-annotation-derived,
one annotation per unsafe item by policy):

| Crate | `unsafe` items | Notes |
|---|---|---|
| `cc-launcher` | 0 | `#![warn(unsafe_op_in_unsafe_fn)]` crate-wide |
| `cc-flash-serve` | 12 | `hip.rs` (7: dlopen/dlsym HIP runtime loader + `dmalloc`/`error_string` FFI), `fatbin.rs` (4: `hipModule*` code-object loading + the `KernelRegistry` Send/Sync impls), `hgn.rs` (1: read-only `memmap2` checkpoint mapping) |
| `cc-halogen-tools` | 0 | `#![warn(unsafe_op_in_unsafe_fn)]` crate-wide |
| `cc-halogen-npu` | 31 | `xrt/ffi.rs` (4: dlopen/dlsym XRT loader), `xrt/session.rs` (27: XRT C++ ABI lifecycle calls over owned heap slots, incl. the v0.22.3 `runlist` family and `Device::wrap_bo`) |
| `cc-halogen-healthcheck` | 0 | `#![warn(unsafe_op_in_unsafe_fn)]` crate-wide |

**43 annotated unsafe items across two crates**, every one confined to a dedicated
FFI/loader module behind a safe API, every block carrying a `// SAFETY:`
annotation, and every module shipping tests for its invariants and failure
modes. The only external dependency in the entire workspace is `memmap2 0.9`
(read-only checkpoint mapping); all FFI signatures are hand-declared
`extern "C"` against the reference binaries' import catalogues. The policy
permits `unsafe` only where porting C++ patterns demands it (minimised,
isolated in dedicated modules, `// SAFETY:`-annotated, tested) — see
[`docs/unsafe-policy.md`](../docs/unsafe-policy.md) for the per-module
rationale.

## Project status

This is a **validation project** — upstream
[halogen-flash-server](https://github.com/peonist-ai/halogen-flash-server) is
the canonical implementation, and cold-cathode exists to demonstrate the
reverse-engineering and rebuild process, not to supersede it.

Current state of the work:

- All five entry points (`cold-cathode`, `flash_serve`, `halogen-tools`,
  `halogen-npu`, `halogen-healthcheck`) are implemented in Rust and their CLI
  contract matrices are in place.
- The vendored reference is at v0.22.3 and its CLI-visible additions are ported
  and verified against the reference binaries (350/350 differential tests,
  fmt/clippy clean, `nix flake check` green — certified 2026-12-29): the
  multi-engine dispatch layer (HGN1 checkpoint sniffing, family selection
  across `flash_next`/`qwen4a3`/`dense27`, `HALOGEN_IMAGE_ENGINES`/`_GEOM`/
  `HALOGEN_TOOLS_BIN` membership gates with exact refusal wordings), the
  16-verb `halogen-tools` contract (`paired`, `head-*`, `calibrate`,
  `draft-vocab`, `%.17g` formatting emulation, a std-only SHA-256 HGN1
  reader), the `halogen-npu` `[--form qad]` probe/convert grammar with the
  rebuilt 28-symbol XRT stub, and the pure-bash `/dev/tcp` healthcheck probe
  (python3 dependency retired — exit 127 structurally unreachable).
- GPU-gated paths (ROCm-dependent inference behaviour, NPU/XRT probes) are
  deferred on non-GPU hosts; GPU-dependent outputs are compared structurally,
  not token-for-token.
- The HTTP API contract tests are deferred to the API spec
  (`docs/analysis/specs/api.md`); the flash_serve CLI surface is covered.
- Known caveat: the `.hgn` writer format (HGN1 checkpoint layout) was
  decompiled but the writer remains unverified against the original — noted in
  the `halogen-tools` spec.
- The GPU compute path is under active construction: the engine loads the
  reference's shipped AMDGPU code objects on ROCm hosts (module registry
  in place), but routing the forward pass through those kernels — and the
  resulting generation-latency parity with upstream — is still in progress.
- Changes land directly on `main` through reviewed commits (the branch model
  settled 2026-12-13; the `init` worktree is spent).
