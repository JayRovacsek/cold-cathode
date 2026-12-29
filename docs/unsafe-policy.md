# Unsafe Rust policy

This document mirrors the unsafe Rust policy from the project plan (`full-plan.md` §7,
requirement R6) and records the current status across the workspace.

## Policy

1. Default is safe Rust; `unsafe` requires justification in the **spec**
   ("the C++ original does X via pointer arithmetic; the port mirrors it").
2. All `unsafe` lives in dedicated modules (e.g. `cc-flash-serve::raw`),
   never inline in business logic; safe wrappers expose safe APIs only.
3. Every block carries a `// SAFETY:` comment explaining the invariant.
4. Every unsafe module ships tests exercising its invariants and its failure
   modes (mirrors the contract-test suite's "thoroughly tested" requirement).
5. `#![warn(unsafe_op_in_unsafe_fn)]` crate-wide; clippy `unsafe` lints at
   pedantic level.
6. The README's "Unsafe Rust" section lists every unsafe module with its
   rationale ("clearly described" requirement).

## Current status

*(updated 2026-12-13; table recounts against the v0.22.3 sources dated
2026-12-29 — supersedes the earlier "zero unsafe" status, which went
stale when the HIP backend and XRT integration landed; see the `full-plan.md`
decision-log entry for that date.)*

| Crate | Module(s) | `unsafe` blocks | What it does | Tests |
|---|---|---|---|---|
| `cc-launcher` | — | 0 | pure std process/env orchestration | — |
| `cc-flash-serve` | `hip.rs` | 7 | dlopen/dlsym loader for `libamdhip64.so.7`: the `bind!` macro (dlsym, dlclose-on-failure, transmute to the declared `extern "C"` fn types), `open_library`, `dmalloc`'s `hipMalloc`, and `error_string`'s `hipGetErrorString` + `CStr::from_ptr` | `hip.rs` tests: import-catalogue surface checks, ABI/signature guards, CPU-fallback behaviour |
| `cc-flash-serve` | `fatbin.rs` | 2 (+2 `unsafe impl Send/Sync`) | `hipModuleLoadData` / `hipModuleGetFunction` calls loading the reference's `.hip_fatbin` code objects; the `KernelRegistry` trait impls carry their own `// SAFETY:` notes (immutable handles, mutex-guarded cache) | fatbin inventory + parse tests |
| `cc-flash-serve` | `hgn.rs` | 1 | read-only `memmap2` mapping of the checkpoint file | pack/load round-trip and layout tests |
| `cc-halogen-npu` | `xrt/ffi.rs` | 4 | dlopen/dlsym loader for `libxrt_coreutil.so.2` (`bind!` macro + `open`) | symbol-catalogue tests against the committed import evidence |
| `cc-halogen-npu` | `xrt/session.rs` | 27 | calls into the dlsym-bound XRT C++ ABI (device/elf/context/kernel/run/bo lifecycle) over `alloc_slot` handles | stub-backed lifecycle tests (`session.rs` tests module) |
| `cc-halogen-tools` | — | 0 | pure std checkpoint tooling | — |
| `cc-halogen-healthcheck` | — | 0 | transcribed shell-script contract | — |

**43 `// SAFETY:`-annotated unsafe items across two crates**, all in dedicated FFI/loader modules
behind safe APIs — never inline in business logic (rule 2). Every block
carries a `// SAFETY:` comment stating its invariant (rule 3, remediated
2026-12-13). The `#![warn(unsafe_op_in_unsafe_fn)]` attribute is set
crate-wide in every crate root, and clippy's `unsafe` lints are held to
pedantic level per rule 5.

Dependency note: the ports are *near*-zero-dependency — the only external
crate in the workspace is `memmap2 0.9` (read-only checkpoint mapping in
`cc-flash-serve`); everything else, including all FFI, is hand-declared
`extern "C"` with no bindgen/cgio-style crates (keeps `cargoHash` stable and
the audit surface small).

Justification for each module (rule 1): the C++ originals resolve the HIP
runtime and XRT through dynamic linking and pass raw object pointers across
the C ABI (`HANDLES` as `void*`, mangled C++ signatures); a faithful port
must mirror that boundary, and Rust's safe equivalents (the `hip-sys`-style
crates) were deliberately avoided to keep the import catalogue exact and the
dependency footprint at zero-plus-one. Any future unsafe module must follow
rules 1–4 (spec justification, dedicated module, `// SAFETY:` annotation,
tests in the same commit) and be added to the table above and to the
README's summary.
