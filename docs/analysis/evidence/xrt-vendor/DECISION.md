# XRT vendoring decision

Date: 2026-12-29 (UTC)

## Decision

Vendor the AMD XRT runtime that accompanies each pinned GHCR reference image into the corresponding Nix package. Keep the three shared objects byte-identical to the image, record their upstream SHA-256 manifest alongside them, and make the public `halogen-npu` wrapper place both the vendored XRT directory and Nix's `libuuid` library output on `LD_LIBRARY_PATH`.

This applies to both reference generations:

- `packages/halogen-flash-server/default.nix` remains the flake-visible 0.22.3 reference.
- `packages/halogen-flash-server-0.26.0/default.nix` is a separate pinned 0.26.0 reference. It is evaluated with `pkgs.callPackage` against the flake's existing nixpkgs input. This task's permitted paths exclude editing `flake.nix`, so the new derivation is intentionally not added as another flake output.

## Options considered

1. **Extract `/opt/xilinx/xrt` from the already pinned GHCR image tar — selected.**
   - Supplies the exact closed-runtime bytes used by the published image.
   - Keeps the existing nixpkgs pin untouched.
   - Permits the package's `xrt.sha256` self-check to remain meaningful.
   - Costs a large fixed-output image artefact at build time, although only a curated runtime subset enters the package output.

2. **Add or bump a nixpkgs pin containing `xrt-amdxdna`.**
   - Rejected for this task. The flake's current pin has no suitable attribute, and changing or adding an input would broaden the dependency and reproducibility surface beyond the agreed scope.

3. **Build XRT userland from source.**
   - Rejected as disproportionate. The exact runtime is already shipped by the referenced image, while the public source tree does not carry the corresponding closed engine components or a straightforward source recipe for this runtime pairing.

## Implementation choices

### Byte fidelity

The recursive `autoPatchelfHook` walk was disabled with `dontAutoPatchelf = true`. A single explicit invocation patches only the named engine, tool, front-door and NPU executables. This retains Nix-store RPATH repair where required without rewriting the image-owned XRT shared objects.

The narrow `autoPatchelfIgnoreMissingDeps = [ "libxrt_coreutil.so.2" ]` exception remains necessary because XRT is not supplied as a nixpkgs build input; it is copied into `$out` during `installPhase`. It does not indicate that the dependency is still missing at runtime.

### Loader visibility

Two wrappers export the same deterministic library path:

- `bin/halogen-flash-server` for the upstream entrypoint and its child processes;
- `bin/halogen-npu` for standalone NPU CLI use.

The path contains:

1. `$out/opt/xilinx/xrt/lib`;
2. Nix `gcc-unwrapped.lib`;
3. the `lib` output of Nix `util-linux`, which supplies `libuuid.so.1`.

The image NPU ELF is retained as `libexec/halogen-npu.real`. The public wrapper therefore provides deterministic loader behaviour without exposing a mutable, ELF-patched copy as the provenance-bearing artefact.

### Path rewriting

The entrypoint translation covers both `/opt/halogen` and `/opt/xilinx/xrt`. Leaving `_hg_root` unset preserves the script's intended behaviour: its root-relative probes resolve against the absolute Nix store output after rewriting. Injecting `_hg_root=$out` was considered and rejected because it would double the already absolute paths.

For 0.26.0, the qwen4a3 HIP kernel is retained at `$out/share/halogen/r4_qwen4.hsaco`; the launcher exports `HALOGEN_R4_HSACO` to it. This avoids reliance on the image's unavailable `/usr/local/share/halogen` location.

## Protection and verification

Successful outputs are protected immediately with `nix-store --realise --add-root`:

- `.gcroot/halogen-flash-server-0.22.3-xrt-vendored`
- `.gcroot/halogen-flash-server-0.26.0-xrt-vendored`

The original roots remain intact:

- `.gcroot/halogen-flash-server-0.22.3`
- `.gcroot/docker-image-halogen-flash-server-0.22.3`
- `.gcroot/docker-image-halogen-flash-server-0.26.0`

Verification covers exact XRT metadata-versus-byte agreement, dependency resolution under the wrapper's loader path, guarded CLI invocations, the enlarged 0.26.0 tool and front-door surfaces, and all 63 non-deferred `halogen-npu` matrix cases against both the inert stub and real XRT for each reference generation. No NPU device node is present, so these checks do not claim hardware inference success. See `IMPACT-MATRICES.md` for the measured results and `PROVENANCE.md` for pins and digests.

## Open follow-ups (review lane, 2026-12-29)

Recorded during the adversarial review of this lane; none blocks the vendoring itself.

1. **`libexec/halogen-npu.real` fidelity wording.** The install-phase comments in both
   derivations ("Keep the image-owned NPU ELF byte-identical under libexec") and the
   "retained … without exposing a mutable, ELF-patched copy" phrasing in this document
   overstate fidelity: the explicit `autoPatchelf` invocation rewrites the ELF's loader
   metadata in place (image original `1cec502d…`, 4,055,504 bytes; packaged
   `3d0b6f3b…`, 4,074,889 bytes). The packaged copy is nonetheless deterministic and
   byte-identical BETWEEN generations because both patch the same image original. The
   comment text should be corrected at the next derivation-text commit — editing it now
   would re-hash both outputs and orphan the protected gcroots. The XRT trio and
   `r4_qwen4.hsaco`, by contrast, ARE byte-identical image↔package (verified).
2. **Front-door `exec cat` wart (cosmetic).** The 0.26.0 entrypoint's `front-door` mode
   (libexec/halogen-entrypoint.sh line ~2886) execs
   `cat "${_hg_front_door:-<out>/opt/halogen/bin/halogen}"`, and in the Nix layout that
   path is a statically linked ELF (verified by magic scan), so the mode would cat binary
   garbage. Packaging-level wart, not a contract break (the image's own mode semantics
   were never portable to Nix); consider a text sidecar or dropping the mode when the
   derivation is next touched.
3. **Orphan tuning-default literals (pre-existing).** `packages/halogen-flash-server/default.nix`
   carries `/1rz4g4zn…/opt/halogen/{flash-tune.plan,draft-vocab.lists}` as the
   `HALOGEN_MATMUL_TUNING_FILE`/`HALOGEN_DRAFT_VOCAB_FILE` wrapper defaults (since
   b21da73; reconciled-as-spec at full-plan.md 2026-11-04 and observed-as-rewritten at
   full-plan.md 2026-12-14). Review confirmation: every realised generation's wrapper
   renders its OWN `$out` path there instead (deterministic, output-keyed rewrite whose
   mechanism remains unidentified; fresh rebuilds reproduce it; micro-probes show
   `makeWrapper` itself echoes `--run` verbatim, so the rewrite happens between derivation
   serialisation and script execution). Functionally benign — the default resolves to the
   shipped tuning plan — but the 0.26.0 derivation's explicit `'"$out"'` style is the
   clearer contract; adopt it when Phase 9 swaps the main derivation.
4. **Contract-matrix realignment.** The wrapper's forced XRT prepend changes the
   reference-side observable under the harness's stub-injected env (see
   IMPACT-MATRICES.md "Contract-matrix consequence"); Phase 9 should re-ground the npu
   matrix on the wrapper-visible contract and reconcile the 84-vs-63 case population.
5. **Governance: the 0.26.0 derivation stays unwired** (recommended disposition, see the
   review report): Phase 9 will swap the main derivation to 0.26.0; wiring a second
   flake output now would enshrine a divergent twin (the two derivations already differ
   in tuning-default style and KV_SLOTS defaults) and both install programs under the
   same names, inviting PATH ambiguity in the dev shell.

