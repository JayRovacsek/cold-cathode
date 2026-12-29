# halogen-npu — per-binary contract spec

> **Status:** frozen contract for `cc-halogen-npu` (Phase 3/4).
> **Baseline:** halogen-flash-server **v0.22.3** — re-based 2026-12-14 (see
> "Baseline change" below).
> **Source binary:** `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu`
> (SHA-256 `98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f`).
> **Provenance:** halogen-flash-server v0.22.3; prior baselines v0.20.5
> (`lyvyw7njybryws0gizlvxpx337p33xnh-…`, Phase 4 re-probe) and v0.18.21
> (`fn6y2w20kbgjd8da8pwxbbc3gvmiycpy-…`, original freeze; see `full-plan.md` Appendix B).
> **Evidence:** [`docs/analysis/evidence/halogen-npu/`](../evidence/halogen-npu/) (REA MCP session export + REA CLI/Ghidra 12.1.4 decompilation + binutils + runtime probes via a stub `libxrt_coreutil.so.2`; the v0.22.3 re-probe of 2026-12-14 captured every matrix argument shape under the rebuilt stub — working transcripts under `.tmp/drift-0.22.3/npu-{old,new}/`, regenerable by re-running the two store binaries; the 2026-12-29 `convert-argv/` archive decompiles the v0.22.3 walker region (`FUN_00299ba0` + helpers) and carries 33 live probes — the contract derivation for the interleaved shapes).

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

Shared handler `FUN_00299ba0` **[D]** (v0.22.3; the v0.18.21-era export named it
`FUN_0022f180` — same role, different build). The complete argv derivation —
interleaved slots, the inline qad guard, the walker's error law and the inspection
taxonomy — lives in
[`evidence/halogen-npu/convert-argv/derivation.md`](../evidence/halogen-npu/convert-argv/derivation.md)
(Ghidra 12.1.4 pseudocode + 33 live reference probes, 2026-12-29). Sub-usage
(verbatim, 254 bytes +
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
| `probe DIR --form qad` | when DIR is **not** an LFM3-marker directory (below): `halogen-npu: DIR: the :qad form is LFM3-1.7B's only` — the LFM3 guard names DIR (no subcommand infix). A marker DIR (config `model_type: "lfm3"`) passes the guard and proceeds into the LFM3 pipeline, refusing at its first deterministic rung on this host **[D]+[RV]** | 2 **[RV]** |

#### Checkpoint-inspection error taxonomy (derived 2026-12-29)

The inspection (`FUN_00273bf0` lineage, shared by `probe`, the convert walk's
clean tail and the converters) classifies `<MODEL_DIR>/config.json` as follows;
every class below is **[D]+[RV]** (decompile + the `s*`/`fam-*`/`b-*` probes of
2026-12-29, transcripts in
[`evidence/halogen-npu/convert-argv/live-probes/transcripts.txt`](../evidence/halogen-npu/convert-argv/live-probes/transcripts.txt)):

| Class | Condition | stderr body (prefix `halogen-npu: `, `\n`-terminated) | Exit | Probe |
|---|---|---|---|---|
| missing | `config.json` open fails (no such file) | `{dir} holds no config.json (a Hugging Face checkpoint directory); …tail…` | 2 | `s13`, `s14` |
| unreadable / unparsable | exists but not readable as text (e.g. a directory), or not a single parseable JSON value (empty, whitespace-only, garbage) | `{dir}/config.json is not valid JSON` — **no tail** | 2 | `fam-junk`, `b-config-is-dir`, `b-empty-file`, `b-whitespace`, `b-convert-junk` |
| non-object document / no `model_type` | parses to array/string/number/bool, or object without the key | `{dir} is a unknown checkpoint (model_type unknown); …tail…` | 2 | `b-array-doc`, `b-string-doc`, `b-number-doc`, `fam-empty-obj`, `fam-no-model-type` |
| string `model_type` = `lfm3` | case-sensitive marker (the qad guard's predicate, `FUN_00252210`) | LFM3 pipeline: minimal fixture → `{dir}/config.json: not an LFM3 text config` (stage-1 gates: `layer_types` array + `norm_eps` + `tie_word_embeddings: true` + no `conv_bias`; deeper gates deferred) | 2 | `s5`, `s6`, `s6b` |
| string `model_type` = other T | | `{dir} is a {T} checkpoint (model_type {T}); …tail…` | 2 | `fam-qwen3-dense`, `fam-qwen35-hybrid`, `fam-lfm3-upper` |
| number `model_type` | JSON number | echoed as source text: `… is a 5 checkpoint (model_type 5); …` | 2 | `fam-wrong-type` |
| `true`/`false`/`null`/array/object `model_type` | | rendered **empty**: `… is a  checkpoint (model_type ); …` | 2 | `b-bool-true`, `b-null`, `b-mt-array`, `b-mt-obj` |

#### Flux2-Klein dispatch rows (review attestation 2026-12-29, `f2-*`)

The converter dispatch consults the model_index sniffer (`FUN_00252480`) **before**
the LFM3 marker and the inspection: a top-level string `"_class_name"` exactly
equal to `"Flux2KleinPipeline"` (case-sensitive — a lower-case near-miss falls
through to the inspection, `f2-probe-nearmiss`; unparsable/truncated/nested fail
closed). A dir carrying **both** markers dispatches Flux2 on both roads
(`f2-both-markers-*`). The marker's two faces:

| Road | Body | Exit | Attestation |
|---|---|---|---|
| bare `probe MARKER` | **stdout** banner `family=flux2 task=image base=flux2-klein-4b sig=d3072.h24x128.b5x20.m9216.c7680` (no inspection; the sig token is witnessed static across mutated junk fields) | 0 | `f2-probe-banner`, `f2-sig-static-junkfields`, `f2-both-markers-probe-banner` |
| clean convert walk — `transformer/config.json` missing/unreadable | `halogen-npu: cannot open <M>/transformer/config.json` | 2 | `f2-convert-cannot-open`, `f2-convert-tfe-dirpresent-configmissing` |
| clean convert walk — readable but unparsable transformer config | `halogen-npu: <M>/transformer/config.json is not valid JSON` (no tail — the inspection class re-applied to the transformer path) | 2 | `f2-convert-tf-unparsable` |
| clean convert walk — any parsable transformer config | `halogen-npu: <M> is not FLUX.2-klein-4B's transformer shape (24 x 128 heads, 5 + 20 blocks, 128 in, 7,680 context)` — `{}` ≡ `5`, so the all-content refusal is the port's documented approximation | 2 | `f2-convert-tf-shape-empty-obj`, `f2-convert-tf-shape-number` |
| `probe MARKER --form FORM` | the sniffer is invisible on this road: strict-tail validation and the LFM3 guard run first (`qad` guards on the lfm3 marker — passing on both-markers, then the LFM3 pipeline refuses at stage 1) | per tail rule | `f2-probe-form-guard`, `f2-both-markers-probe-form-qad-stage1` |

Promoted fixtures: `crates/cc-halogen-npu/contract-fixtures/flux2-{class-name,near-miss,tf-empty-obj,tf-junk}/`
(+ five live matrix cases); byte manifest in that directory's README. The converter
interiors behind a PARSED transformer config remain deferred ("Method and
limitations").

Parser tolerance **[D]+[RV]**: the first complete JSON value wins and trailing
content is ignored (`b-trailing`); duplicate top-level keys resolve first-wins
(`b-dup-keys` — witnessed in the transcripts' review-time attestation appendix,
alongside the `b-mt-array`/`b-mt-obj` empty-render classes). The `…tail…`
above is the frozen `MODEL_TAIL` sentence (see the `holds no config.json` row
of the older tables — unchanged). The full-family success output (`family=…
task=… base=… sig=…` from a fully valid checkpoint) remains engine-gated; the
**Flux2-Klein short-circuit, however, IS observable with the stub library and
no weights** — a bare `probe` on a crafted marker prints the `family=flux2 …`
banner to stdout, exit 0 (rows above, `f2-*`; the earlier "not observable"
escalation is hereby retired). Other checkpoint error strings **[S]**
(inventory, not individually re-probed): `holds no tokenizer.json (the model's own tokenizer)`,
`: a guard's chat template on a checkpoint without its LM head; …`,
`: score.weight is not a [2 to 4096, hidden] matrix of bf16 / f16 / f32; …`,
`: a moderation model of the 4B size is not served; …`,
`: a sequence classifier of the 4B size is not served yet; …`.

#### `convert` walker rule [RV]+[D]

Needs `MODEL_DIR DEVICES_DIR OUT` (`argc >= 5`) else sub-usage, exit 1.
The words after OUT are walked left to right:

| Element | Treatment |
|---|---|
| `--if-stale` | boolean; consumed (sets a sticky accumulator handed to the converters — CLI-invisible on this host **[D]**) |
| `--name` / `--source` / `--vis` / `--fold` / `--enc` / `--tokenizer` | take one value, consumed **blindly** — an operand that is itself flag-shaped still pairs (`--name --form x y` → `--name` eats `--form`, then `x` surfaces as unknown **[D]+[RV s9]**); a missing value errors naming the flag itself |
| `--aud` | takes one value, consumed blindly — but the reference **discards** the value (no store slot exists; CLI-neutral quirk **[D]**, corroborated by `s10`) |
| `--form FORM` | takes one value, validated **inline**: anything but the lowercase `qad` errors immediately — the leftmost invalid value wins (`--form zz --bogus` reports the form, not the flag). `qad` fires the LFM3 guard **here and now**: a non-marker MODEL_DIR ends the walk with the guard body (later words are never seen — `s3`/`s4`), a marker directory latches qad mode and the walk **continues** **[D]**. Valueless `--form` errors naming `--form` |
| any other word (unknown flag, bare positional, the empty word) | `halogen-npu: convert: unknown argument <word>` — names the offending word itself (`s11` for the empty word) |

Every error above exits 2. After a clean walk the checkpoint inspection runs
(see the taxonomy above — the convert road inherits every class, `s13`/`b-convert-junk`),
and on success the weights stamp is written (O37). A walk that latched a
guard-passing `--form qad` reaches the same inspection: the LFM3 branch speaks
for the pipeline (`s6` ≡ `s5` ≡ `s6b` on a minimal marker fixture).

| Form | stderr | exit |
|---|---|---|
| `convert` · `convert A` · `convert A B` | sub-usage above | 1 **[RV]** |
| `convert /nonexistent /nonexistent /nonexistent` | `holds no config.json` error as `probe /nonexistent` | 2 **[RV]** |
| `convert M D O` + `--name id --source src` / `--if-stale` / `--vis D` / `--aud D` / `--fold f --enc e --tokenizer k` (any order, repeated) | inspection proceeds | 2 (bad DIR) **[RV]** |
| `convert M D O --form zz` · `--form Qq` | `halogen-npu: convert: unknown form zz` (verbatim, case preserved) | 2 **[RV]** |
| `convert M D O --form qad` (M not a marker dir) | `halogen-npu: M: the :qad form is LFM3-1.7B's only` — fires **mid-walk**, beating any later word | 2 **[RV s3/s4]** |
| `convert M D O --form qad` (M **is** a marker dir) | LFM3 pipeline; minimal fixture → `halogen-npu: M/config.json: not an LFM3 text config` | 2 **[RV s6]** |
| `convert M D O --form` / `--vis` / `--name` (valueless) · `--bogus` · `extra` · `""` | `halogen-npu: convert: unknown argument <word>` | 2 **[RV]** |

#### Interleaved positional slots (derived 2026-12-29 — retires the old "Divergent shapes" deferral)

The first three words after `convert` **are** MODEL_DIR/DEVICES_DIR/OUT by raw argv
index — whatever tokens they contain. `--`-prefixed words fill slots silently,
operands are never value-paired against them, and there is **no slot/quota
arithmetic anywhere in the handler**; the tail grammar engages only at the fourth
word **[D** walker entry at `param_2[4]`, `handler-FUN_00299ba0.c`**]**. The two
black-box puzzles that blocking this depth are thereby solved:

| Invocation | Slot fill | Outcome |
|---|---|---|
| `convert --form qad M D O` | M=`--form`, D=`qad`, OUT=`M`; tail=`[D, O]` | `convert: unknown argument D`, exit 2 **[RV s1]** |
| `convert AAAA --form BBBB CCCC DDDD EEEE` | M=`AAAA`, D=`--form`, OUT=`BBBB`; tail=`[CCCC, …]` | `convert: unknown argument CCCC`, exit 2 **[RV s2]** |
| `convert M --vis D O` | M=`M`, D=`--vis`, OUT=`D`; tail=`[O]` | `convert: unknown argument O`, exit 2 **[RV s12]** |

Ordering law: errors abort at the **first** violating word; words after it are never
inspected (`s3`/`s4` vs `s4b`). The formerly "unevidenced" blind-operand family
(`--name --form …`) is now evidenced (`s9`/`s10` above). The port reproduces all
of this bug-for-bug (walker + inline guard + raw slots, `crates/cc-halogen-npu/
src/lib.rs` `convert_tail`/`convert`/`probe_form`); what remains unverifiable on
this host is the converter interior **behind** a guard-passing directory (shape
signatures vs hard-coded engine constants, GGUF census, the Flux2-Klein
`model_index.json` short-circuit) — re-registered under "Method and limitations".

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
| 0 | success | `selftest bf16 OUTFILE` **[S]+[D]**; `probe` on a Flux2-Klein marker prints the family banner and exits 0 [RV review attestation `f2-probe-banner`]; serve/listen success is GPU/XRT-gated |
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
12. (2026-12-29 derivation) `convert`'s first three words fill the positional
    slots by raw argv index — `--`-prefixed words among them silently, no
    pairing, no quota arithmetic (`convert --form qad M D O` names `D`;
    `convert AAAA --form BBBB CCCC DDDD EEEE` names `CCCC`) **[D]+[RV
    s1/s2/s12]**; tail pair operands are consumed blindly even when
    flag-shaped (`--name --form x y` → `unknown argument x`; `--aud` even
    discards its operand) **[D]+[RV s9/s10]**.
13. (2026-12-29 derivation) The `--form qad` LFM3 guard fires **mid-walk**:
    on a non-marker MODEL_DIR it ends the conversion parse immediately —
    `convert … --form qad --bogus` prints the guard, never the `--bogus`
    error — while a marker directory (`config.json` `model_type: "lfm3"`,
    parsed, top-level, case-sensitive) latches qad mode and the walk
    continues into the LFM3 pipeline, whose first deterministic rung on this
    host is `<M>/config.json: not an LFM3 text config` **[D]+[RV
    s3/s4/s4b/s5/s6/s6b]**.
14. (2026-12-29 derivation) The checkpoint inspection's error taxonomy is
    class-complete for the crafted-fixture domain: missing config (with tail),
    unparsable/unreadable config (`is not valid JSON`, **no tail**),
    non-object/keyless documents and non-`lfm3` families (echo classes:
    string verbatim, number as source text, `true`/`null`/composites as the
    empty token), trailing JSON content tolerated, duplicate top-level keys
    first-wins **[D]+[RV fam-*/b-*]**.

## Evidence

- [`evidence/halogen-npu/convert-argv/`](../evidence/halogen-npu/convert-argv/) —
  **the v0.22.3 convert/probe argv derivation (2026-12-29):** `derivation.md`
  (reconstructed algorithm, anchors, taxonomy), four canonical REA/Ghidra 12.1.4
  evidence bundles (`FUN_00299ba0` handler, `FUN_00252210` marker predicate,
  `FUN_00252480` Flux2 sniffer, `FUN_0027e640` qad pipeline), unpacked pseudocode
  excerpts and 33 live reference-probe transcripts — plus a review-time attestation
  appendix (2026-12-29, 15 further probes closing the `b-dup-keys`/`b-mt-*`
  citation gaps and witnessing the Flux2-Klein dispatch surface, `f2-*`).
  Retires the "Divergent shapes" deferred depth.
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
  The decompilation artefacts under `decompile/` target v0.18.21; the
  v0.22.3 **walker region** was decompiled on 2026-12-29 into
  [`evidence/halogen-npu/convert-argv/`](../evidence/halogen-npu/convert-argv/)
  (handler `FUN_00299ba0` + three helpers), and every contract-relevant
  **[D]** fact there is corroborated by the **[RV]** probes in that archive's
  `live-probes/transcripts.txt`.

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
- **Deferred follow-ups (v0.22.3, re-based 2026-12-29):** (a) ~~bug-for-bug
  parity for the reference's interleaved `probe`/`convert` flag shapes~~
  **RETIRED** — derived from the Ghidra decompilation of `FUN_00299ba0` and
  implemented (raw positional slots, blind pair operands, mid-walk qad guard,
  leftmost-violation ordering); see
  [`evidence/halogen-npu/convert-argv/derivation.md`](../evidence/halogen-npu/convert-argv/derivation.md)
  and the spec's "Interleaved positional slots". (b) The genuine `--form qad`
  **success** path (real LFM3-1.7B weights + a valid QAD-Q4_0 GGUF) remains
  unobservable; what is now characterised is the guard's *predicate* and the
  pipeline's first deterministic refusals on crafted marker fixtures
  (`…/config.json: not an LFM3 text config` — [RV] `s5`/`s6`/`s6b`). The
  deeper LFM3 gates (shape signatures against the hard-coded engine constants
  at `UNK_0046d8c8`/`DAT_00463782`, vision-tower dimension exactness,
  speech-encoder checks, the GGUF census and its `: no GGUF file here (…)` /
  ` GGUF files (it takes exactly one)` errors) and the converter interiors
  behind the Flux2-Klein / marker / generic dispatch **past their observable
  first rungs** are **residual deferrals** — the 2026-12-29 review attested and
  the port implements the Flux2-Klein façade (banner; `cannot open`;
  transformer-path `is not valid JSON`; all-content shape refusal) and the LFM3
  stage-1 gates; the stand-ins past those rungs (stage-1-pass generic family
  line, all-content shape refusal) are documented approximations, not
  reference-evidenced behaviours. (c) ~~`config.json`
  fixture-driven inspection cases remain deferred pending `fixtures/`
  ownership~~ **RETIRED for the committed classes**: the lane now owns
  [`crates/cc-halogen-npu/contract-fixtures/`](../../../crates/cc-halogen-npu/contract-fixtures/)
  (inert text fixtures, `@repo`-referenced, live-compared); classes outside
  them (e.g. `holds no tokenizer.json`, guard-template, score.weight matrix
  errors — [S] inventory only) stay deferred as unevidenced beyond strings.
  New residuals from the derivation: JSON escape-sequence rendering and
  exotic-parser tolerance (trailing commas, `01`-style numbers, nesting caps)
  are not independently certified; the stage-1 gate's boolean truthiness for
  non-`true`/`false` tokens (e.g. numeric `1` for `tie_word_embeddings`) is
  modelled as strict-bool.
- Static analysis never observes execution: facts marked **[D]** are
  corroborated by runtime probes where possible.
- The binary is stripped; `FUN_*` names are Ghidra-derived.
- **Escalated ambiguities:** (a) the `selftest` usage advertises `norm` but
  no `norm` comparison was located in `main`'s inline strings (the decompile
  confirms `bf16|head|resid|hostx|gx`); (b) the `probe` success output
  format for a fully valid checkpoint is not observable without real weights;
  (c) per-subcommand readers of the 81 non-`main` `HALOGEN_NPU_*` variables
  are inventoried by name only, not individually located.
