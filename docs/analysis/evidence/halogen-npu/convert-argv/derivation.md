# halogen-npu v0.22.3 — convert/probe argv contract derivation

**Date:** 2026-12-29 · **Lane:** cc-halogen-npu "interleaved flag shapes" deferred depth
**Target:** `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu`
(SHA-256 `98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f`)
**Method:** REA (rea-agents 6.8.0) + Ghidra 12.1.4 decompilation of the shipped, fully
stripped binary, anchored by string xrefs and corroborated by 33 live reference
probes under the committed inert xrt-stub (`live-probes/transcripts.txt`).

Fact markers: **[D]** decompile-derived (this document's pseudocode excerpts),
**[RV]** runtime-verified by the live probes cited, **[S]** string-table observed.

## Evidence inventory (this directory)

| Artefact | Content |
|---|---|
| `func-FUN_00299ba0` | Canonical REA evidence bundle — the whole probe/convert handler (Ghidra pseudocode, body ranges, referenced strings, callers/callees). Analysis-profile digest `ae80ece8…` (matches the frozen v0.18.21-era profile). |
| `func-FUN_00252210` | The LFM3-marker predicate (`<dir>/config.json` → `model_type == "lfm3"`). |
| `func-FUN_00252480` | The Flux2-Klein family sniffer (`<dir>/model_index.json` → `_class_name == "Flux2KleinPipeline"`). |
| `func-FUN_0027e640` | The qad/LFM3 pipeline prober (the `--form qad` executor; emits the deterministic stub-host error tree quoted below). |
| `excerpt/*.c` | Unpacked Ghidra pseudocode of the four functions (decompiler output, not original source). |
| `live-probes/transcripts.txt` | 33 lane-session reference executions (args, exit, stderr, fixture contents) **plus a review-time attestation appendix (2026-12-29, 15 blocks)** closing the `b-dup-keys`/`b-mt-array`/`b-mt-obj` citation gaps and witnessing the Flux2-Klein dispatch surface (`f2-*`) |

Key string addresses in the target's `.rodata` **[S]**:

| Address | String | Role |
|---|---|---|
| `0x465ea3` | `--form` | flag-name literal (walker equality probe) |
| `0x465eaa` | `qad` | the only recognised form value |
| `0x465eae` | `probe: unknown form ` | probe form-error prefix |
| `0x465ef4` | `convert: unknown argument ` | walker unknown-word prefix |
| `0x465f0f` | `convert: unknown form ` | walker form-error prefix |
| `0x46e5c0` | `: the :qad form is LFM3-1.7B's only` | LFM3-guard suffix |
| `0x46e620` | `family=%s task=%s base=%s sig=%s\n` | probe-success printf |
| `0x46e648` | sub-usage (255 B) | probe/convert fallback usage |
| `0x46cde8` | ` holds no config.json (a Hugging Face checkpoint directory); ` | inspection-error infix |
| `0x46da58` | `: no GGUF file here (…)` | qad-pipeline GGUF-missing error (inside `FUN_0027e640`) |

Xref anchors (REA `xrefs`, one per string): `0x465ea3→0x29a397`, `0x465eae→0x29a973`,
`0x465ef4→0x29a71b`, `0x465f0f→0x29add5`, `0x46e5c0→0x29a9d7,0x29ae33`,
`0x46cde8→0x273cd0` (inside the inspector `FUN_00273bf0`). All walker references
floor-map into the single function **`FUN_00299ba0`** (body ranges
`0x299ba0…0x29aec0`-ish, non-contiguous).

## Calling frame [D]

`FUN_00299ba0(argc_minus_one, argv_plus_one)` — the dispatcher hands the handler the
argument vector **past `argv[0]`**: `param_2[0]` is the subcommand word
(`probe`/`convert`), `param_1` counts it. Empirical confirmation: the probe branch
fires on `param_1 == 4` exactly for `[probe, D, --form, FORM]` (5 words including the
program name), and the convert walker starts at `param_2[4]` — the first word after
three positional slots.

Slot mapping (handler coordinates):

```
param_2[0] = subcommand word        param_2[1] = MODEL_DIR   (M)
param_2[2] = DEVICES_DIR            (D)   param_2[3] = OUT
param_2[4 … param_1-1] = convert tail words
```

## The convert walker — exact algorithm [D]

Pseudocode excerpt (`excerpt/handler-FUN_00299ba0.c`, walker at ~lines 370–506):

```c
/* convert branch: entered iff word0 == "convert" && param_1 > 3 (i.e. >= M D O) */
bStack_5b9 = 0;                       /* --if-stale accumulator, sticky */
iVar9 = 4;                            /* first tail word */
do {
  word = param_2[iVar9];               /* copied to an SSO std::string, len __n */
  switch (len-prefiltered equality cascade) {
    case 8  "--source":   needs_value(iVar9) ? store(source, next) : unknown_argument(word);
    case 11 "--tokenizer": needs_value(iVar9) ? store(tokenizer, next) : unknown_argument(word);
    case 10 "--if-stale":  accumulator := TRUE; consume 1 word;      /* boolean */
    case 5  "--enc":       needs_value(iVar9) ? store(enc, next) : unknown_argument(word);
    case 5  "--vis":       needs_value(iVar9) ? store(vis, next) : unknown_argument(word);
    case 5  "--aud":       /* QUIRK [D]: operand consumed, value DISCARDED —
                              no store slot exists for it */ needs_value? skip 2 : unknown_argument(word);
    case 6  "--name":      needs_value(iVar9) ? store(name, next) : unknown_argument(word);
    case 6  "--fold":      needs_value(iVar9) ? store(fold, next) : unknown_argument(word);
    default (--form equality probe at LAB_0029a390):
      word == "--form" ? form_arm() : unknown_argument(word);
  }
} while (++iVar9 < param_1);
/* needs_value(i): i+1 < param_1, i.e. the operand word exists in the array */
```

`form_arm()` [D] — **the qad guard fires inline, mid-walk**:

```c
if (!(i+1 < param_1))                       goto unknown_argument("--form"); /* valueless */
value = param_2[i+1];
if (value != "qad") {                                                     /* [S] 0x465eaa */
    print("halogen-npu: convert: unknown form " + value); exit 2;        /* immediate, leftmost */
}
/* value == "qad": guard-test MODEL_DIR (param_2[1]) via FUN_00252210 */
if (!lfm3_marker(param_2[1])) {
    print("halogen-npu: " + M + ": the :qad form is LFM3-1.7B's only"); exit 2;  /* STOPS —
                                                                                     later tail
                                                                                     words are
                                                                                     never seen */
}
DAT_004dedf8 = 1;                 /* global: qad-mode flag (sticky for the converters) */
/* fall through: the walk CONTINUES with the next tail word */
```

`unknown_argument(word)` [D]: `print("halogen-npu: convert: unknown argument " + word)`,
exit **2** (the offending word is echoed verbatim, including the empty word — [RV] `s11`).

### Positional slots: raw indices, no pairing, no quota arithmetic [D]+[RV]

The first three words after `convert` **are** M/D/O by index whatever they contain —
`--`-prefixed words fill slots silently, operands are never value-paired against them,
and there is no counter/quota anywhere in the handler. The tail grammar engages only at
`param_2[4]`. This retires the spec's "Divergent shapes" puzzle completely:

| Invocation | Slot fill [D] | Outcome [RV] |
|---|---|---|
| `convert --form qad M D O` | M=`--form`, D=`qad`, OUT=`M`; tail=`[D, O]` | `convert: unknown argument D`, exit 2 (`s1`) |
| `convert AAAA --form BBBB CCCC DDDD EEEE` | M=`AAAA`, D=`--form`, OUT=`BBBB`; tail=`[CCCC, DDDD, EEEE]` | `convert: unknown argument CCCC`, exit 2 (`s2`) |
| `convert M --vis D O` | M=`M`, D=`--vis`, OUT=`D`; tail=`[O]` | `convert: unknown argument O`, exit 2 (`s12`) |

Pair consumption in the tail is **blind**: a value-taking flag eats the immediately
following word as its operand even when that word is itself flag-shaped
([D] the store copies `param_2[i+1]` unconditionally; [RV] `s9`
`convert M D O --name --form x y` → `--name` swallows `--form`, then `x` surfaces as
`convert: unknown argument x`). The same holds for `--aud`'s discarded operand
([RV] `s10` `convert M D O --aud --if-stale` → clean walk, inspection names `M`).

### Ordering laws (leftmost violation wins) [D]+[RV]

Errors abort the walk at the first violating word; words after it are never inspected:

| Shape | Winner | Transcript |
|---|---|---|
| `… --form qad --bogus` (M not lfm3-marker) | **guard** (qad arm runs before `--bogus` is reached) — `M: the :qad form is LFM3-1.7B's only` | `s3` |
| `… --form qad --form zz` | **guard** again (the second `--form` is never reached) | `s4` |
| `… --bogus --form qad` | `--bogus` (reached first) | `s4b` |
| `… --form zz --bogus` | `convert: unknown form zz` (inline validation beats later words) | spec [RV] 2026-12-14, re-confirmed by the walker's immediate-exit structure |

**This mid-walk guard ordering is a genuine port divergence the old code had**: the
previous port deferred the LFM3 guard until after a clean walk, so shapes like `s3`
printed `convert: unknown argument --bogus` where the reference prints the guard.
Fixed in the 2026-12-29 port (walker returns the guard body as its terminal error).

### Post-clean-walk dispatch [D]+[RV]

After a clean walk the handler picks a converter from MODEL_DIR:

1. `FUN_00252480(M)` — Flux2-Klein sniffer: `<M>/model_index.json` parses and its
   top level carries `"_class_name": "Flux2KleinPipeline"` → `FUN_00279f50` converter
   (reads `HALOGEN_NPU_FLUX_NO_TE`; [RV] a matching probe dir prints
   `family=flux2 task=image base=flux2-klein-4b sig=…` — the handler's line 206).
2. else `FUN_00252210(M)` — LFM3 marker: `<M>/config.json` parses and carries
   `"model_type": "lfm3"` → speech-trio converter `FUN_00296770` (fed the stored
   `--fold/--enc/--tokenizer/--source/--name` values + the `--if-stale` accumulator).
3. else the generic converter `FUN_0027f970` (fed `--name/--source/--vis` + accumulator).

All three emit their diagnostics through the shared checkpoint inspection
(`FUN_00273bf0` family; the `holds no config.json` string at `0x46cde8` is xrefed
from `0x273cd0` inside it). **Observed consequence [RV] `s6b`**: even a *plain*
`probe`/`convert` of a `model_type: "lfm3"` directory takes the LFM3 pipeline, whose
first deterministic rung (on a minimal fixture lacking `layer_types`/`norm_eps`) is
`<M>/config.json: not an LFM3 text config`, exit 2 (`s5`, `s6`, `s6b` — probe-qad,
convert-qad and plain-probe all byte-identical on the fixture). Deeper LFM3 gates
(signature strings vs hard-coded shapes at `UNK_0046d8c8`/`DAT_00463782`, vision-tower
dimension exactness, speech-encoder checks, GGUF census via `FUN_00247400`) are
engine-side and remain deferred — see the spec's residual list.

### The Flux2-Klein ladder, mapped end-to-end (review attestation 2026-12-29, `f2-*`)

The dispatch-1 branch the earlier probes left implicit is now witnessed exhaustively
(transcripts appendix `f2-probe-banner` … `f2-both-markers-probe-form-qad-stage1`;
regenerable via `.tmp/npu-review/f2-attest.sh`; promoted fixtures under
`crates/cc-halogen-npu/contract-fixtures/flux2-*` + five live matrix cases):

- **Sniffer law [D]+[RV]**: `FUN_00252480` requires `model_index.json` to parse with a
  **top-level** string `"_class_name"` exactly `"Flux2KleinPipeline"` (case-sensitive —
  `f2-probe-nearmiss`; truncated/junk/non-object fail closed — same fall-through as the
  inspection). A dir carrying **both** markers dispatches Flux2 (`f2-both-markers-*`) —
  the sniffer outranks the LFM3 marker on the bare-probe and clean-walk roads.
- **Bare `probe` short-circuit [D handler `param_1 == 2` gate, excerpt line ~206]
  +[RV `f2-probe-banner`]**: on a marker dir the reference prints
  `family=flux2 task=image base=flux2-klein-4b sig=d3072.h24x128.b5x20.m9216.c7680`
  to **stdout** and exits **0** with no inspection at all — the sig token is witnessed
  **static** (identical with junked extra model_index fields, `f2-sig-static-junkfields`).
  The `--form` road ignores the sniffer entirely (`f2-probe-form-guard`,
  `f2-both-markers-probe-form-qad-stage1`): strict-tail validation and the LFM3 guard
  run first.
- **Convert ladder (post-walk, sniffer branch) [RV `f2-convert-*`]**:
  missing/unreadable `<M>/transformer/config.json` → `halogen-npu: cannot open
  <M>/transformer/config.json` exit 2 (an empty `transformer/` dir behaves identically,
  `f2-convert-tfe-dirpresent-configmissing`); readable-but-unparsable → the inspection's
  `is not valid JSON` class **against the transformer path**, no tail; **any parsable
  content is refused by the shape gate on this host** — `{}` and `5` yield the identical
  `{M} is not FLUX.2-klein-4B's transformer shape (24 x 128 heads, 5 + 20 blocks, 128
  in, 7,680 context)` line — so the port's all-content refusal is the documented
  approximation (deeper engine territory stays deferred; cf. the LFM3 stage-1 fallback).

## The probe tail rule (strict) [D]

`probe` accepts exactly two shapes: `[probe, DIR]` (DIR verbatim — even `--`-prefixed,
[RV] `s14`) and `[probe, DIR, --form, FORM]` with the `--form` word at index 2 exactly.
Everything else → sub-usage, exit 1. In the form shape: `FORM != "qad"` →
`probe: unknown form FORM`, exit 2; `FORM == "qad"` → the same inline `FUN_00252210`
guard as convert (fail → `DIR: the :qad form is LFM3-1.7B's only` exit 2; pass → the
LFM3 pipeline with the qad global set). The guard runs **before** any checkpoint
inspection [D lines 175–190].

## Checkpoint-inspection error taxonomy [D]+[RV]

`inspect(dir)` (used by plain probe/convert and, through the converters, by the
qad paths):

| Class | Condition | stderr (body, all prefixed `halogen-npu: `, all `\n`-terminated) | Exit | Transcript |
|---|---|---|---|---|
| missing | `<dir>/config.json` cannot be opened (ENOENT) | `{dir} holds no config.json (a Hugging Face checkpoint directory); the NPU serves fine-tunes of Qwen3.5-0.8B and 4B (decision; the 4B size also as an embedding model), Qwen3-Embedding-0.6B and 4B (embedding), Qwen3-Reranker-0.6B and 4B (rerank) and Qwen3Guard-Gen-0.6B (moderation)` | 2 | `s13`, `s14`, spec [RV] |
| unreadable/unparsable | exists but read fails (e.g. is a directory) **or** the document does not parse as a single JSON value (empty, whitespace-only, garbage) | `{dir}/config.json is not valid JSON` — **no tail** | 2 | `fam-junk`, `b-config-is-dir`, `b-empty-file`, `b-whitespace`, `b-convert-junk` |
| non-object document | parses to array/string/number/bool top level | `{dir} is a unknown checkpoint (model_type unknown); …tail…` | 2 | `b-array-doc`, `b-string-doc`, `b-number-doc` |
| string model_type = `lfm3` | (case-sensitive; `LFM3` is *not* it) | LFM3 pipeline: minimal fixture → `{dir}/config.json: not an LFM3 text config` (deeper gates deferred) | 2 | `s5`, `s6`, `s6b` vs `fam-lfm3-upper` |
| string model_type = other T | | `{dir} is a {T} checkpoint (model_type {T}); …tail…` | 2 | `fam-qwen3-dense`, `fam-qwen35-hybrid`, `fam-lfm3-upper` |
| number model_type | JSON number token | echoed as its source text: `… is a 5 checkpoint (model_type 5); …` | 2 | `fam-wrong-type` |
| `true`/`false`/`null`/array/object model_type | | rendered as the **empty** token: `… is a  checkpoint (model_type ); …` | 2 | `b-bool-true`, `b-null`, `b-mt-array`, `b-mt-obj` |
| model_type pair absent | `{}` etc. | `… is a unknown checkpoint (model_type unknown); …tail…` | 2 | `fam-empty-obj`, `fam-no-model-type` |

Parser tolerance [D]+[RV]: the reference parses the **first** complete JSON value and
ignores trailing content (`b-trailing`: `{"model_type": "qwen3_dense"} junk` → the
qwen3_dense row, not the invalid-JSON row). Duplicate top-level keys resolve
**first-wins** (`b-dup-keys`: `{"model_type": "qwen3_dense", "model_type": "lfm3"}` →
the qwen3_dense row). Escape-sequence decoding inside strings and hostile-nesting
behaviour are not independently certified — residual.

## Error taxonomy — exit codes and printers [D]

| Violation | Printer site [D] | Body | Exit |
|---|---|---|---|
| convert missing positionals (`param_1 ≤ 3`) | `LAB_00299c4b` fwrite of `0x46e648` | sub-usage (255 B) | 1 |
| probe shape mismatch | same | sub-usage | 1 |
| tail word unknown / valueless flag / valueless `--form` | `LAB_0029a70d` (`FUN_002390c0` concat + `fprintf("halogen-npu: %s\n")`) | `convert: unknown argument {word}` | 2 |
| `--form` value ≠ `qad` (convert) | `LAB_0029a390` arm | `convert: unknown form {value}` | 2 |
| `--form` value ≠ `qad` (probe, strict shape) | line ~169 | `probe: unknown form {value}` | 2 |
| qad + MODEL_DIR fails `FUN_00252210` | both arms (`0x29a9d7` probe / `0x29ae33` convert) | `{M}: the :qad form is LFM3-1.7B's only` | 2 |
| inspection classes | `FUN_00273bf0` / converters (table above) | see taxonomy | 2 |

All `halogen-npu: `-prefixed bodies go to **stderr**; stdout stays empty on every
error path probed; the program name is the hard-coded literal (not `argv[0]`) —
unchanged from the frozen spec.

## Quirks registered (bug-for-bug, CLI-neutral unless noted)

1. **`--aud` dead store [D]**: the operand word is consumed (bounds-checked like the
   other pairs) but no slot exists for it — the value never reaches any converter.
   CLI-visible effect: none beyond consumption ordering ([RV] `s10`). The usage text
   advertises `[--aud DIR (a speech encoder's set)]` regardless.
2. **`--if-stale` sticky accumulator [D]**: sets a boolean passed to every converter
   call; never cleared by later words. Not observable on this host (converters are
   XRT-gated); the port models it as inert.
3. **qad global `DAT_004dedf8` [D]**: set to 1 on a guard-**pass** (probe and convert
   alike) and steers `FUN_0027e640`'s GGUF census branch (`: no GGUF file here (…)`
   when zero GGUFs are found — [S] `0x46da58`). Unreachable on stub-host fixtures
   short of a full LFM3 config; deferred with the converter internals.
4. **Blind operand consumption [D]**: formalises the spec's formerly "unevidenced"
   F3 family (`--name --form …`) — now evidenced (above, `s9`).

## Reproduction

```sh
source .tmp/rea/env.sh                      # Ghidra/JDK/procps bootstrap (preserved zone, read-only)
export PATH=/nix/store/n7v8ykgw081y9xs9mi0bwmwnm6a6zinn-rea-agents-6.8.0/bin:$PATH
BIN=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
rea search   "$BIN" '<pattern>' --kind strings --mode regex --format json
rea xrefs    "$BIN" --address 0x465ef4 --format json     # → walker region
rea function "$BIN" FUN_00299ba0 --evidence_output <dir> --format json
bash .tmp/npu-shapes/live-probe.sh          # the s-series (derivation witnesses)
bash .tmp/npu-shapes/fam-probe.sh           # family-dispatch fixtures
bash .tmp/npu-shapes/fam-probe2.sh          # scalar/document-level corners
bash .tmp/npu-review/f2-attest.sh           # the 2026-12-29 review attestations
                                             # (b-dup-keys/b-mt-*/f2-* blocks)
```

(The `.tmp/npu-shapes/` scripts are scratch — regenerable, not archived; the
transcripts they produced are consolidated in `live-probes/transcripts.txt`
here. REA re-imports the binary per query — ~2 min each; the session used
six `xrefs`, one `search` and four `function` exports.)
