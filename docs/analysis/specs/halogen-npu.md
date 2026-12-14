# halogen-npu — per-binary contract spec

> **Status:** frozen contract for `cc-halogen-npu` (Phase 3/4).
> **Baseline:** halogen-flash-server **v0.22.3** — re-based 2026-12-14 (see
> "Baseline change" below).
> **Source binary:** `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu`
> (SHA-256 `98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f`).
> **Provenance:** halogen-flash-server v0.22.3; prior baselines v0.20.5
> (`lyvyw7njybryws0gizlvxpx337p33xnh-…`, Phase 4 re-probe) and v0.18.21
> (`fn6y2w20kbgjd8da8pwxbbc3gvmiycpy-…`, original freeze; see `full-plan.md` Appendix B).
> **Evidence:** [`docs/analysis/evidence/halogen-npu/`](../evidence/halogen-npu/) (REA MCP session export + REA CLI/Ghidra 12.1.4 decompilation + binutils + runtime probes via a stub `libxrt_coreutil.so.2`; the v0.22.3 re-probe of 2026-12-14 captured every matrix argument shape under the rebuilt stub — working transcripts under `.tmp/drift-0.22.3/npu-{old,new}/`, regenerable by re-running the two store binaries).

Fact markers used throughout: **[RV]** = runtime-verified (probe transcript),
**[D]** = decompile-derived (Ghidra 12.1.4), **[S]** = string-table observed.

## Baseline change (v0.20.5 → v0.22.3, 2026-12-14)

The reference package was bumped to v0.22.3. Every argument shape the
contract matrix asserts was re-captured from both store binaries under the
rebuilt xrt-stub library and diffed; the findings:

1. **The `probe`/`convert` sub-grammar.** The sub-usage gains `[--form qad]`
   (after `[--if-stale]`), `probe` grows a strict tail rule (MODEL_DIR
   verbatim + optional `--form FORM` only), and `convert` grows inline
   `--form` validation plus the LFM3 guard. Full tables and the port's
   deliberate simplifications: "Flag tables — subcommands →
   `probe MODEL_DIR [--form FORM]` / `convert …` (v0.22.3 sub-grammar)".
2. **The XRT import surface** — a caught-up gap rather than a
   v0.20.5 → v0.22.3 change. v0.22.3 imports six `xrt::` symbols more than
   the frozen 0.18.21-era evidence lists — five `xrt::runlist` methods
   (`runlist(hw_context)`, `add(run)`, `execute()`, `~runlist()`,
   `wait(duration) const`) and the `xrt::bo` pointer constructor
   (`bo(device, void*, size, flags, bank)`) — but the v0.20.5 import
   surface is *identical* to v0.22.3's (readelf cross-check, 2026-12-14),
   so the six landed somewhere in (0.18.21, 0.20.5]. Lazy binding masked
   them on the CLI paths, but any case reaching them died at the call. The
   stub was rebuilt (2026-12-14, host gcc 16.2.0) exporting all **28**
   symbols (26 `xrt::` + 2 `_ITM_*`), deficit-free against the reference's
   `UND` list — and byte-identical to a fresh `gcc -shared -fPIC -nostdlib`
   rebuild of the committed `.c` on the same host toolchain (sha256
   `c97e871d…`, re-verified 2026-12-14). The port's catalogue grew to
   entries 1–26 and the typed lifecycle exposes `RunList` /
   `Device::wrap_bo` (call semantics remain unverifiable on this host —
   no XRT — recorded as a deferral, "Method and limitations").

Everything else is byte-identical between v0.20.5 and v0.22.3: the main
usage, all subcommand usages (`flux`/`gemma`/`tts`/`asr`/`vis`/`cache`/
`selftest`/`replay`/`serve`/`listen`), the checkpoint-inspection errors and
their tail, the exit codes, and the `selftest bf16` artefact (both versions
write the same 6 136 bytes, SHA-256
`db062859ff41d9ff3750c794dcc7ed728f1bc6b4c9244c20c975279bdab45797`, with
the stub) **[RV]**.

## Artifact identity

(v0.22.3 baseline; the v0.18.21 figures are kept where the lineage matters.)

| Fact | Value |
|---|---|
| Format | ELF64, little-endian, `ET_DYN` (PIE), x86-64 |
| Size | 4 074 889 bytes |
| SHA-256 | `98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f` |
| Entry point | `0x50a40` (ELF vaddr) |
| ELF ABI tag | GNU/Linux (`.note.ABI-tag`, `.note.gnu.property`, `.note.gnu.build-id` present; v0.18.21 had no build-id) |
| Compiler remark | `.comment`: `GCC: (Debian 14.2.0-19) 14.2.0` (upstream builds on Debian; the nix closure only repackages) |
| `DT_NEEDED` | `libxrt_coreutil.so.2`, `libstdc++.so.6`, `libm.so.6`, `libgcc_s.so.1`, `libc.so.6` |
| `DT_RUNPATH` | `…/gcc-16.2.0-lib/lib`, `…/gcc-16.2.0-libgcc/lib` |
| Symbol table | fully stripped (no `.symtab`; `.dynsym` carries 259 `UND` imports, of which 26 are `xrt::` + 2 `_ITM_*`) |
| Runtime dependency | AMD XRT (`libxrt_coreutil.so.2` — `xrt::device`, `xrt::bo`, `xrt::kernel`, `xrt::elf`, `xrt::hw_context`, `xrt::run`, and since v0.22.3 `xrt::runlist`); the upstream derivation ignores it (`autoPatchelfIgnoreMissingDeps`) and it is **not** present on this host |

**Loadability caveat [RV]:** invoked directly on this host the binary exits
**127** with `error while loading shared libraries: libxrt_coreutil.so.2`.
All runtime probes below were executed with a purpose-built stub
`libxrt_coreutil.so.2` (no-op definitions for the **28** imported
XRT/`_ITM` symbols — 26 `xrt::` + 2 `_ITM_*`; rebuilt 2026-12-14 from the
v0.22.3 import list, deficit-free against `readelf --dyn-syms UND`)
supplied via `LD_LIBRARY_PATH`, so the ELF loads and the real CLI paths
execute. XRT-dependent behaviour beyond argument parsing (actual NPU
execution, engine I/O) is therefore **not** runtime-verified (see Method
and limitations). The v0.18.21-era stub (22 symbols) is superseded; its
six-symbol deficit (`xrt::runlist` ×5 + the `xrt::bo` pointer constructor)
was masked by lazy binding on the CLI paths and is resolved.

## Entry points and modes

One entry point: `$out/bin/halogen-npu`. The launcher
(`libexec/halogen-entrypoint.sh`) invokes it as the NPU engine
(`_hg_npu_dir`/`NPU_PINS` contract, `share/halogen/tools/npu_api.py`).

There is no flag-style CLI: **`argv[1]` selects a subcommand** (verified by
decompilation of `main`/`FUN_00170740` and runtime probes). The program name
in every usage/error string is the **hard-coded literal `halogen-npu`**, not
`argv[0]` — verified by running a copy renamed `renamed-bin`, which still
prints `usage: halogen-npu …` **[RV]** (contract tests need no argv[0]
normalisation for this binary, unlike `flash_serve`).

| Subcommand | In main usage? | Selected when `argv[1]` is |
|---|---|---|
| `selftest` | yes | `selftest` (requires ≥1 further arg) |
| `replay` | yes | `replay` (requires ≥1 further arg) |
| `serve` | yes | `serve` (requires ≥2 further args) |
| `listen` | yes | `listen` (requires ≥3 further args, i.e. `argc >= 5`) **[D]** |
| `probe` | yes | `probe` (requires ≥1 further arg) |
| `convert` | yes | `convert` (requires ≥3 further args, i.e. `argc >= 5`) **[D]** |
| `flux` | **hidden** | `flux` (requires ≥1 further arg) |
| `gemma` | **hidden** | `gemma` (requires ≥1 further arg) |
| `tts` | **hidden** | `tts` (requires ≥4 further args, i.e. `argc >= 6`) **[D]** |
| `asr` | **hidden** | `asr` (any further arg; `bogus` defaults to the `feat` grammar) |
| `vis` | **hidden** | `vis encode` only (`vis` alone or `vis decode` → main usage) |
| `cache` | **hidden** | `cache ecopy` only (`cache` alone or `cache bogus` → cache usage) |

Any other `argv[1]` (including `--help`, `--version`, `-h`, `-v`,
`--bogus-flag`, `--model`, `--repack`, `edit`, `enc`) prints the
**main usage** to stderr and exits **1** **[RV]**. There is **no `--help` or
`--version` handler** (no comparison against those strings exists in the
decompiled dispatcher **[D]**).

## Flag table — top level

| Invocation | stdout | stderr | exit |
|---|---|---|---|
| (no args) | — | main usage (316-byte embedded string, `fwrite` in `main` **[D]**) | 1 **[RV]** |
| `--help` / `--version` / `-h` / `-v` / `--bogus-flag` / `help` / `--model x` / `--repack` / `edit` / `enc` | — | main usage | 1 **[RV]** |

Main usage (verbatim, single line):

```
usage: halogen-npu selftest bf16|norm|head|resid ... | replay DIR [REPS] | serve DEVICES_DIR WEIGHTS [ORDER] [--model DEVICES_DIR WEIGHTS]... | listen DEVICES_DIR WEIGHTS HOST:PORT [ORDER] [--model DEVICES_DIR WEIGHTS]... | probe MODEL_DIR | convert MODEL_DIR DEVICES_DIR OUT [--name ID] [--source SRC] [--if-stale]
```

## Flag tables — subcommands

### `selftest KIND …`

Usage grammar (embedded string): `selftest bf16|norm|head|resid ...` (the
`...` hides further kinds). Decompile confirms the accepted kinds
`bf16`, `head`, `resid`, `hostx`, `gx` **[D]**; `norm` appears in the usage
string but its comparison was not located in `main`'s inline strings
(escalated as an ambiguity).

| Form | Behaviour | exit |
|---|---|---|
| `selftest` (no kind) | main usage | 1 **[RV]** |
| `selftest bogus` | main usage | 1 **[RV]** |
| `selftest bf16 OUTFILE` (`argc == 4`) | opens `OUTFILE` with `fopen(..., "w")` and writes the bf16 test artefact; with the stub XRT the file is created (6 136 bytes) and nothing prints | 0 **[S]+[D]** |
| `selftest bf16 UNWRITABLE` | `halogen-npu: cannot write <path>` **[D]** | (not probed) |

### `replay DIR [REPS]`

| Form | stderr | exit |
|---|---|---|
| `replay` (no DIR) | main usage | 1 **[RV]** |
| `replay /nonexistent` | `halogen-npu: cannot open /nonexistent/replay.hnpm` | 1 **[RV]** |

### `serve DEVICES_DIR WEIGHTS [ORDER] [--model DEVICES_DIR WEIGHTS]...`

| Form | stderr | exit |
|---|---|---|
| `serve` (no args) | main usage | 1 **[RV]** |
| `serve /nonexistent /nonexistent` | `halogen-npu: cannot open /nonexistent/devices.hnpm` | 1 **[RV]** |

(`--model` pairs are parsed by the serve handler **[D]**; the
`devices.hnpm` manifest check precedes any XRT work, so the error is
observable even with the stub library.)

### `listen DEVICES_DIR WEIGHTS HOST:PORT [ORDER] [--model DEVICES_DIR WEIGHTS]...`

Requires `argc >= 5` **[D]**.

| Form | stderr | exit |
|---|---|---|
| `listen` (no args) | main usage | 1 **[RV]** |
| `listen /nonexistent /nonexistent 127.0.0.1:9999` | `halogen-npu: cannot open /nonexistent/devices.hnpm` | 1 **[RV]** |

### `probe MODEL_DIR [--form FORM]` / `convert MODEL_DIR DEVICES_DIR OUT […]` (v0.22.3 sub-grammar)

Shared handler `FUN_0022f180` **[D]**. Sub-usage (verbatim, 254 bytes +
newline, **[RV]** 2026-12-14 re-probe; the v0.20.5 form lacked
`[--form qad]`, the 0.18.21 form the `--vis`/`--aud` groups):

```
usage: halogen-npu probe MODEL_DIR | convert MODEL_DIR DEVICES_DIR OUT [--name ID] [--source SRC] [--if-stale] [--form qad] [--vis DIR (a vision tower's set)] [--aud DIR (a speech encoder's set)] [--fold FILE --enc FILE --tokenizer FILE (a speech model)]
```

#### `probe` tail rule [RV]

`MODEL_DIR` is `argv[2]` **verbatim** — even a `--`-prefixed word is
accepted as a directory name. The remainder must be empty or exactly
`--form FORM`; any other tail falls back to the sub-usage, exit 1. The form
semantics run **before** any checkpoint inspection.

| Form | stderr | exit |
|---|---|---|
| `probe` (no DIR) | sub-usage above | 1 **[RV]** |
| `probe /nonexistent` | `halogen-npu: /nonexistent holds no config.json (a Hugging Face checkpoint directory); the NPU serves fine-tunes of Qwen3.5-0.8B and 4B (decision; the 4B size also as an embedding model), Qwen3-Embedding-0.6B and 4B (embedding), Qwen3-Reranker-0.6B and 4B (rerank) and Qwen3Guard-Gen-0.6B (moderation)` | 2 **[RV]** |
| `probe --bogus` | `halogen-npu: --bogus holds no config.json (…same tail…)` — the flag-shaped word is accepted as DIR | 2 **[RV]** |
| `probe DIR EXTRA` · `probe DIR --vis V` · `probe DIR --name N` · `probe DIR --if-stale` · `probe DIR --fold f --enc e --tok k` · `probe DIR --form` (valueless) · `probe --form qad DIR` | sub-usage above | 1 **[RV]** |
| `probe DIR --form zz` | `halogen-npu: probe: unknown form zz` — value echoed verbatim, case preserved (`QAD` equally unknown) | 2 **[RV]** |
| `probe DIR --form qad` | `halogen-npu: DIR: the :qad form is LFM3-1.7B's only` — the LFM3 guard names DIR (no subcommand infix) | 2 **[RV]** |

Checkpoint inspection itself is unchanged from the v0.20.5 table (all rows
re-verified byte-identical on 2026-12-14 **[RV]**): `config.json` = `{}` →
`halogen-npu: DIR is a unknown checkpoint (model_type unknown); …` (same
tail); `model_type` `qwen3_dense` / `qwen35_hybrid` → recognised-family
error, exit 2.

Note: even a recognised `model_type` exits 2 when the checkpoint lacks the
weight artefacts the engine expects; the success output format requires a
real checkpoint and is not observable with the stub library (escalated).
Other checkpoint error strings **[S]**: `holds no tokenizer.json (the
model's own tokenizer)`, `is not valid JSON`, `: a guard's chat template on a
checkpoint without its LM head; …`, `: score.weight is not a [2 to 4096,
hidden] matrix of bf16 / f16 / f32; …`, `: a moderation model of the 4B size
is not served; …`, `: a sequence classifier of the 4B size is not served
yet; …`.

#### `convert` walker rule [RV]

Needs `MODEL_DIR DEVICES_DIR OUT` (`argc >= 5`) else sub-usage, exit 1.
The words after OUT are walked left to right:

| Element | Treatment |
|---|---|
| `--if-stale` | boolean; consumed |
| `--name` / `--source` / `--vis` / `--aud` / `--fold` / `--enc` / `--tokenizer` | take one value; a missing value errors naming the flag itself |
| `--form FORM` | takes one value, validated **inline**: `qad` accepted (the LFM3 guard then fires before the inspection); anything else errors immediately — the leftmost invalid value wins (`--form zz --bogus` reports the form, not the flag). Valueless `--form` errors naming `--form` |
| any other word (unknown flag **or** bare positional) | `halogen-npu: convert: unknown argument <word>` — names the offending word itself |

Every error above exits 2. After a clean walk: a valid `--form qad` trips
the LFM3 guard (`halogen-npu: MODEL_DIR: the :qad form is LFM3-1.7B's
only`); otherwise the checkpoint inspection runs (same errors as `probe`)
and, on success, the weights stamp is written (O37).

| Form | stderr | exit |
|---|---|---|
| `convert` · `convert A` · `convert A B` | sub-usage above | 1 **[RV]** |
| `convert /nonexistent /nonexistent /nonexistent` | `holds no config.json` error as `probe /nonexistent` | 2 **[RV]** |
| `convert M D O` + `--name id --source src` / `--if-stale` / `--vis D` / `--aud D` / `--fold f --enc e --tokenizer k` (any order, repeated) | inspection proceeds | 2 (bad DIR) **[RV]** |
| `convert M D O --form zz` · `--form Qq` | `halogen-npu: convert: unknown form zz` (verbatim, case preserved) | 2 **[RV]** |
| `convert M D O --form qad` | `halogen-npu: M: the :qad form is LFM3-1.7B's only` | 2 **[RV]** |
| `convert M D O --form` / `--vis` / `--name` (valueless) · `--bogus` · `extra` | `halogen-npu: convert: unknown argument <word>` | 2 **[RV]** |

#### Divergent shapes (deliberately unsimplified in the port)

The reference fills the first three positional slots with `--`-prefixed
words **without** value-pairing them, and its slot/quota arithmetic for
interleaved shapes is not fully characterisable from black-box probes
alone: `convert --form qad M D O` names `D` unknown-argument, and
`convert AAAA --form BBBB CCCC DDDD …` names `CCCC`. Relatedly, a
value-taking flag whose operand word itself looks like a flag (e.g.
`convert M D O --name --form …`) is consumed blindly by the port as the
operand — an unevidenced shape the matrix does not assert either. The port
reproduces
only the clean three-positionals-then-flags grammar above and diverges on
those interleavings; the contract matrix does not assert them. Full
bug-for-bug parity there is a follow-up needing upstream-source (or
deep-decompile) access — recorded under "Method and limitations".

### `flux noise|taef2|dit|image|enc|edit …` (hidden)

Sub-usage (verbatim):

```
usage: halogen-npu flux noise SEED RES OUT | taef2 TAEF2 Z H W OUT_RGB [OUT_F32] | dit DEVDIR WEIGHTS RES STEP X CTX OUT [REPS] | image DEVDIR WEIGHTS RES SEED CTX OUT_RGB [OUT_LATENTS] [REPS] | enc TAEF2 RGB W H OUT_Z | edit DEVDIR WEIGHTS SIZE SEED CTX OUT_RGB [options]
```

| Form | stderr | exit |
|---|---|---|
| `flux` / `flux bogus` / `flux noise` | sub-usage above | 1 **[RV]** |

### `gemma DEVDIR WEIGHTS IDS OUT [REPS [BATCH [MASK|- [SOFT|- [IMG|- [AUD]]]]]]` (hidden)

| Form | stderr | exit |
|---|---|---|
| `gemma` / `gemma a` | its own usage (above, verbatim) | 1 **[RV]** |

### `tts SET MODEL REQS OUT [--tf] [--stream N] [--threads N] [--greedy] [--reps N]` (hidden)

| Form | stderr | exit |
|---|---|---|
| `tts` / `tts a b` / `tts a b c` | its own usage (above, verbatim) | 2 **[RV]** |

### `asr encode|decode|feat …` (hidden)

Sub-usages (verbatim, three separate strings):

```
usage: asr encode DEVDIR WEIGHTS IN.wav OUTDIR
usage: asr decode DEVDIR WEIGHTS EMB.f32 PRE.txt POST.txt MAXNEW OUTDIR [STOP,..]
usage: asr feat IN.wav OUTDIR [STEM.safetensors [PREFIX]]
```

| Form | stderr | exit |
|---|---|---|
| `asr` / `asr bogus` | the `feat` usage | 2 **[RV]** |
| `asr encode` | the `encode` usage | 2 **[RV]** |
| `asr decode` | the `decode` usage | 2 **[RV]** |
| `asr feat` | the `feat` usage | 2 **[RV]** |

### `vis encode DEVDIR WEIGHTS IN.rgb H W OUT.f32 [REPS]` (hidden)

| Form | stderr | exit |
|---|---|---|
| `vis` / `vis bogus` / `vis decode` | **main** usage | 1 **[RV]** |
| `vis encode` / `vis encode x` | `usage: vis encode DEVDIR WEIGHTS IN.rgb H W OUT.f32 [REPS]` | 2 **[RV]** |

### `cache ecopy IN OUT CAP` (hidden)

| Form | stderr | exit |
|---|---|---|
| `cache` / `cache bogus` / `cache ecopy` | `usage: halogen-npu cache ecopy IN OUT CAP` | 2 **[RV]** |

## Environment variables

Read on the `main` path **[D]** (`FUN_0013c2f0`):

| Variable | Default | Behaviour |
|---|---|---|
| `HALOGEN_NPU_ASR_HOST` | unset | if value starts with `1`, `main` sets (no-clobber, `setenv(...,0)`) `HALOGEN_NPU_HOST_THREADS=8`, `HALOGEN_NPU_WAIT_SPIN=0`, `HALOGEN_NPU_HOST_PREWAKE=0` before dispatch |

The binary's `.rodata` contains **85 unique `HALOGEN_NPU_[A-Z0-9_]*`
variable names — 92 total string occurrences** (counting method:
`grep -o 'HALOGEN_[A-Z0-9_]*' | sort -u`
over [`evidence/halogen-npu/binutils-strings.txt`](../evidence/halogen-npu/binutils-strings.txt)).
The full inventory **[S]** (per-subcommand readers not individually located;
`cc-halogen-npu` must reproduce the four `main`-path variables above and the
names below as its env surface):

`HALOGEN_NPU_ASR_HOST`, `HALOGEN_NPU_ASR_LEDGER`,
`HALOGEN_NPU_ASR_PIECE_S`, `HALOGEN_NPU_ASR_STRETCH_S`,
`HALOGEN_NPU_ASR_THREADS`, `HALOGEN_NPU_ASR_TOKEN`, `HALOGEN_NPU_BATCH`,
`HALOGEN_NPU_CACHE_ENTRIES`, `HALOGEN_NPU_CONTEXTS`,
`HALOGEN_NPU_DEV_SERIAL`, `HALOGEN_NPU_ENGINE_REUSE`,
`HALOGEN_NPU_FAULT_AT`, `HALOGEN_NPU_FAULT_EXIT`,
`HALOGEN_NPU_FLOOR_PROBE`, `HALOGEN_NPU_FLUX_HOST`,
`HALOGEN_NPU_FLUX_LEDGER`, `HALOGEN_NPU_FLUX_NO_TE`,
`HALOGEN_NPU_FLUX_PSYNC`, `HALOGEN_NPU_FLUX_REUSE`,
`HALOGEN_NPU_FLUX_SETS`, `HALOGEN_NPU_FLUX_THREADS`,
`HALOGEN_NPU_FLUX_WAKE`, `HALOGEN_NPU_GEMMA_FUSEPACK`,
`HALOGEN_NPU_GEMMA_G512`, `HALOGEN_NPU_GEMMA_GELUTAB`,
`HALOGEN_NPU_GEMMA_PROBE`, `HALOGEN_NPU_GEMMA_REUSE`,
`HALOGEN_NPU_GEMMA_S2`, `HALOGEN_NPU_GEMMA_S2_ROWS`,
`HALOGEN_NPU_GEMMA_SMX`, `HALOGEN_NPU_GEMMA_THREADS`,
`HALOGEN_NPU_GEMMA_VNORM`, `HALOGEN_NPU_GEMMA_VPACK`,
`HALOGEN_NPU_GEMMA_VQ4`, `HALOGEN_NPU_GEMMA_WINPACK`,
`HALOGEN_NPU_GEN_DBG`, `HALOGEN_NPU_GEN_DIGEST`,
`HALOGEN_NPU_GEN_GUESTS`, `HALOGEN_NPU_GEN_SHARE`,
`HALOGEN_NPU_GS_SESSIONS`, `HALOGEN_NPU_GUARD_ROOM`,
`HALOGEN_NPU_HEAP_MIB`, `HALOGEN_NPU_HOST_AWAKE`,
`HALOGEN_NPU_HOST_FLOOR_GIB`, `HALOGEN_NPU_HOST_NT`,
`HALOGEN_NPU_HOST_PREWAKE`, `HALOGEN_NPU_HOST_PSYNC`,
`HALOGEN_NPU_HOST_SPIN`, `HALOGEN_NPU_HOST_THREADS`,
`HALOGEN_NPU_JOBLOG`, `HALOGEN_NPU_LFM3_HELPER`,
`HALOGEN_NPU_LFM3_PROF`, `HALOGEN_NPU_PFX`, `HALOGEN_NPU_QUEUE`,
`HALOGEN_NPU_REBIND`, `HALOGEN_NPU_SHORT_PATH`,
`HALOGEN_NPU_SPEAK_LEAD_MS`, `HALOGEN_NPU_SPEAK_RT`,
`HALOGEN_NPU_SPEAK_WAIT_MS`, `HALOGEN_NPU_SPLICE`,
`HALOGEN_NPU_SPLICE_MAX`, `HALOGEN_NPU_SPLICE_TOKENS`,
`HALOGEN_NPU_SYNC_NARROW`, `HALOGEN_NPU_SYNC_WHOLE`,
`HALOGEN_NPU_TTS_HEAD_THREADS`, `HALOGEN_NPU_TTS_PREFILL`,
`HALOGEN_NPU_TTS_ROOM`, `HALOGEN_NPU_TTS_THREADS`,
`HALOGEN_NPU_VIS_ATTN6`, `HALOGEN_NPU_VIS_CHECK`,
`HALOGEN_NPU_VIS_DUMP`, `HALOGEN_NPU_VIS_FUSE`,
`HALOGEN_NPU_VIS_GAP_US`, `HALOGEN_NPU_VIS_GELU`,
`HALOGEN_NPU_VIS_HASH`, `HALOGEN_NPU_VIS_HOST_ATTN`,
`HALOGEN_NPU_VIS_KEEP`, `HALOGEN_NPU_VIS_PACK`,
`HALOGEN_NPU_VIS_POOL`, `HALOGEN_NPU_VIS_REUSE`,
`HALOGEN_NPU_VIS_STAGE`, `HALOGEN_NPU_VIS_THREADS`,
`HALOGEN_NPU_WAIT_MS`, `HALOGEN_NPU_WAIT_PREDICT`,
`HALOGEN_NPU_WAIT_SPIN`.

## Exit codes

| Code | Meaning | Observed via |
|---|---|---|
| 0 | success | `selftest bf16 OUTFILE` **[S]+[D]**; serve/listen success is GPU/XRT-gated |
| 1 | usage error (main usage), missing `devices.hnpm` / `replay.hnpm`, sub-usage for `flux`/`gemma`/`probe`/`selftest`-missing-kind, `probe`/`convert` missing positionals or a malformed `probe` tail | runtime probes **[RV]** |
| 2 | sub-usage for `cache`/`tts`/`asr`/`vis encode`, invalid/unusable checkpoint in `probe`/`convert`, `convert` unknown-argument errors, invalid `--form` values and the LFM3 `qad` guard (v0.22.3) | runtime probes **[RV]** |
| 127 | dynamic-loader failure (missing `libxrt_coreutil.so.2`) — the state of this host without the stub | runtime probe **[RV]** |

Note the asymmetry (contract-relevant): the **top-level** usage error exits
**1**, while **subcommand-internal** usage errors exit **2** for
`cache`/`tts`/`asr`/`vis encode` but **1** for `flux`/`gemma`/`probe`
(missing args)/`selftest` (missing kind) **[RV]**.

## Verbatim help text

`halogen-npu` has **no `--help` handler**: any unrecognised `argv[1]`
(including `--help` and `--version`) prints the main usage to **stderr** and
exits **1**. The program name is the hard-coded literal `halogen-npu`
(not `argv[0]`) **[RV]**. All usage strings (main + per-subcommand) are
listed verbatim in the flag tables above and captured in
[`evidence/halogen-npu/binutils-strings.txt`](../evidence/halogen-npu/binutils-strings.txt)
(lines 4419, 4519, 4733, 4772, 4812, 4863, 4897, 4912, 4914, 4916; the
inventory is v0.18.21-era — the v0.22.3 strings were re-captured by the
2026-12-14 re-probe, see Evidence).

## Observed behaviours (ground truth, stub-XRT host)

1. Direct invocation (no stub) → `error while loading shared libraries:
   libxrt_coreutil.so.2`, exit 127 **[RV]**.
2. No args → main usage, exit 1; stdout empty **[RV]**.
3. `--help` / `--version` / `-h` / `-v` / `--bogus-flag` / `help` → main
   usage, exit 1 (no help/version output exists) **[RV]**.
4. Renamed binary (`renamed-bin`) still prints `halogen-npu` as the program
   name → the name is embedded, not derived from `argv[0]` **[RV]**.
5. `serve /nonexistent /nonexistent` and `listen …` → `cannot open
   <dir>/devices.hnpm`, exit 1 (manifest check precedes XRT) **[RV]**.
6. `replay /nonexistent` → `cannot open <dir>/replay.hnpm`, exit 1 **[RV]**.
7. `probe /nonexistent` → `holds no config.json …` error, exit 2; a
   `config.json` with `{}` → `is a unknown checkpoint (model_type unknown)`;
   `model_type` `qwen3_dense` / `qwen35_hybrid` → recognised-family error,
   exit 2 **[RV]**.
8. `selftest bf16 FILE` → writes the test artefact to FILE (6 136 bytes with
   the stub), exit 0, no stdout/stderr **[S]+[D]** (not in the probe
   transcript; string- and decompile-derived). The artefact is
   byte-identical between v0.20.5 and v0.22.3 (SHA-256 `db062859…45797`,
   re-verified 2026-12-14) **[RV]**.
9. `main` reads `HALOGEN_NPU_ASR_HOST` and, when `1`, seeds
   `HALOGEN_NPU_HOST_THREADS=8`, `HALOGEN_NPU_WAIT_SPIN=0`,
   `HALOGEN_NPU_HOST_PREWAKE=0` (no-clobber) **[D]**.
10. (v0.22.3) `probe` accepts any word as MODEL_DIR (`probe --bogus`
    proceeds to the inspection naming `--bogus`) and only an empty or
    exactly `--form FORM` tail; `--form` values are echoed verbatim
    (`unknown form`), and lowercase `qad` trips the LFM3 guard naming the
    MODEL_DIR before any inspection **[RV]**.
11. (v0.22.3) `convert` walks the words after its three positionals
    left to right: unknown words and valueless flags error naming
    themselves (`convert: unknown argument <word>`), `--form` validates
    inline (leftmost invalid value wins), and every shape error exits 2
    **[RV]**.

## Evidence

- [`evidence/halogen-npu/mcp-session.evidence.json`](../evidence/halogen-npu/mcp-session.evidence.json) — REA MCP session export (`open_binary`, `inspect_native_exports` + its `inspect_analysis_view`, `inspect_elf_notes`).
- [`evidence/halogen-npu/decompile/`](../evidence/halogen-npu/decompile/) — REA CLI + Ghidra 12.1.4 decompilation: `entry-0x13cc30.c`, `main-FUN_0013c2f0.c`, `cli-dispatch-FUN_00170740.c`, `probe-convert-FUN_0022f180.c`, plus `manifest.json` (full export: 3 720 functions, analysis-profile digest `ae80ece8…`).
- [`evidence/halogen-npu/cli-probes.txt`](../evidence/halogen-npu/cli-probes.txt) — full runtime probe transcript (46 invocations via the stub library, with stdout/stderr/exit codes).
- [`evidence/halogen-npu/binutils-elf-info.txt`](../evidence/halogen-npu/binutils-elf-info.txt), [`binutils-strings.txt`](../evidence/halogen-npu/binutils-strings.txt) — binutils ELF info and full string inventory.
- **v0.22.3 re-probe (2026-12-14):** every matrix argument shape captured
  from both store binaries (v0.20.5 and v0.22.3) under the rebuilt stub —
  working transcripts under `.tmp/drift-0.22.3/npu-old/` and
  `.tmp/drift-0.22.3/npu-new/` (`.out`/`.err`/`.status` per case, plus the
  `form-probe/` captures for the `--form` grammar), regenerable by
  re-running the two binaries with `LD_LIBRARY_PATH` pointed at
  [`evidence/halogen-npu/xrt-stub/`](../evidence/halogen-npu/xrt-stub/).
  The decompilation artefacts above target v0.18.21 and were not re-run
  for v0.22.3 (out of scope); every contract-relevant **[D]** fact was
  re-confirmed by these **[RV]** probes.

### Method and limitations

- The REA MCP server (rea-agents 6.8.0) has **no deep-analysis provider
  configured** (`GHIDRA_INSTALL_DIR` unset in its environment):
  `open_binary` and provider-free tools work, but `analyze_function` returns
  `provider_unavailable`. Deep analysis ran through the **REA CLI** with
  `GHIDRA_INSTALL_DIR` → nixpkgs **Ghidra 12.1.4**. Two further environment
  gaps were worked around and should be escalated: the CLI requires a
  **procps-compatible `ps` on PATH** (linked from the nix store), and
  Ghidra requires a **JDK 21+** (`JAVA_HOME` set to the nix-store
  `openjdk-21.0.12.1+1`).
- **The binary cannot execute on this host without AMD XRT**: the upstream
  derivation ignores the missing `libxrt_coreutil.so.2`, so all runtime
  probes used a stub shared object providing its imported symbols. The
  stub was rebuilt 2026-12-14 for the v0.22.3 import surface (**28**
  symbols: 26 `xrt::` + 2 `_ITM_*`; the v0.18.21-era stub's 22 left a
  six-symbol deficit — `xrt::runlist` ×5 + the `xrt::bo` pointer
  constructor — masked by lazy binding on the CLI paths). The stub
  exercises the real argument-parsing/validation paths (which precede XRT
  use), but XRT-dependent behaviour (device enumeration, engine I/O,
  inference output, `serve`/`listen` success paths) remains unverified —
  GPU/XRT-gated per plan §5.
- **The port's `xrt` catalogue now covers all 26 `xrt::` symbols**
  (entries 21–26 added for v0.22.3: `xrt::runlist` lifecycle + the `xrt::bo`
  pointer constructor), and the typed lifecycle exposes them
  (`HwContext::runlist` → `RunList::{add,execute,wait}`,
  `Device::wrap_bo`). Their **call semantics remain unverifiable on this
  host** (no XRT): the `RunList` state guards are the port's modelled
  invariants, not reference-evidenced facts, and the slot/ABI modelling
  would need re-validation against a real XRT — recorded as a deferral.
- **Deferred follow-ups (v0.22.3):** (a) bug-for-bug parity for the
  reference's interleaved `probe`/`convert` flag shapes (see "Divergent
  shapes") — needs upstream-source or deep-decompile access; (b) the
  genuine `--form qad` success path (LFM3-1.7B weights) is unobservable
  without real weights, so the port mirrors only the guard refusal;
  (c) the `config.json` fixture-driven inspection cases remain deferred
  pending `fixtures/` ownership (matrix `deferred` reasons).
- Static analysis never observes execution: facts marked **[D]** are
  corroborated by runtime probes where possible.
- The binary is stripped; `FUN_*` names are Ghidra-derived.
- **Escalated ambiguities:** (a) the `selftest` usage advertises `norm` but
  no `norm` comparison was located in `main`'s inline strings (the decompile
  confirms `bf16|head|resid|hostx|gx`); (b) the `probe` success output
  format for a fully valid checkpoint is not observable without real weights;
  (c) per-subcommand readers of the 81 non-`main` `HALOGEN_NPU_*` variables
  are inventoried by name only, not individually located.
