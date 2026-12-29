# halogen-tools — per-binary contract spec

> **Status:** frozen contract for `cc-halogen-tools`, re-based on halogen-flash-server **v0.22.3**.
> **Source binary:** `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-tools`
> **Provenance:** halogen-flash-server v0.22.3 (see `full-plan.md` Appendix B); prior baselines v0.18.21 (frozen contract, commit `71bf903`) and v0.20.5 (contrast reference).
> **Evidence:** live differential capture corpus `.tmp/drift-0.22.3/tools-new/` (188 reference invocations, transcript + per-case stdout/stderr/exit records; see "Evidence" below for the purge caveat) plus the historical REA/Ghidra analysis in [`docs/analysis/evidence/halogen-tools/`](../evidence/halogen-tools/).

Fact provenance markers used throughout: **[RV]** runtime-verified (observed
by executing the reference binary on this host) · **[D]** decompile-derived
(Ghidra 12.1.4 pseudocode or carry-over from the v0.18.21/v0.20.5 analyses,
execution not observed for that path).

## Baseline change (v0.20.5 → v0.22.3)

Re-based **2026-12-14** after the reference package bump; the ppl/niah
ids-vocabulary chain was corrected by a probe sweep on **2026-12-15**, and
its boundary DIRECTION re-derived in both directions by review on
**2026-12-29** — the first word AT OR ABOVE 248320 refuses (see
Baseline change item 4). Rationale: the
0.22.3 `halogen-tools` adds nine verbs, rewrites `verify`, changes the help
block and the `--seq` help wording, and — proven by capture — the engine
construction of `ppl`/`niah` refuses visibly on GPU-less hosts, a surface the
v0.20.5-era contract never pinned. Every observable string below was
re-derived from the 174-invocation differential capture; facts that did not
change are marked as carried over. Summary of the drift:

1. **Nine new verbs** — `head-dump`, `head-rounds`, `head-file`,
   `route-count`, `gguf-type`, `calibrate`, `draft-vocab`,
   `head-calibrate`, `head-extract` (help block lines 15–25; per-verb usage
   strings below). Verb names are case-sensitive like the rest
   (`HEAD-DUMP` → unknown verb [RV]).
2. **`verify` rework** — new grammar (`--base`, `--card`, `--kind
   head|checkpoint|adapter`, `--json`, `--file-hash`, `--hash-base`,
   `--served`, `--threads`); `--json` is now a real mode emitting the
   `halogen.verify-static` pretty envelope; loader-tier failures gain a
   `verify: REFUSED: <msg>` companion on stderr; flag pre-validation
   (`--kind` enum/value, `--card`/`--base` dangling) refuses before the
   file is opened; post-load prose failures enumerate structural problems
   while JSON mode instead reports a geometry-classification refusal (the
   asymmetry is captured verbatim and mirrored mechanically — its design
   rationale is unknown).
3. **`ppl`/`niah` engine gate observable** — once argument validation
   passes, both verbs construct the engine, which on this GPU-less host
   prints the ROCm refusal (below) to stderr and exits 1 **without ever
   opening the checkpoint FILE** [RV]. The v0.20.5-era port's fabricated
   `ppl: engine <file>` line never matched either baseline.
4. **`niah` manifest grammar decoded, and the ids-vocabulary law traced
   across both engine verbs** — a CASES.tsv line needs ≥3 tab-separated
   fields; field 2 is opened as a binary ids file read as little-endian u32
   words. The FIRST word **at or above** 248320 refuses with `carries the
   id …, outside the vocabulary of 248320`; the same scan guards `ppl`'s
   `--ids` (with a `ppl: ` message prefix), after ALL scalar/pairing flag
   checks and the ids open. (History: the original [RV] note claimed
   "≥248320"; the 2026-12-15 "correction" to strictly-above was itself
   faulty — its bisection never probed its own lower edge, and its two
   boundary probes were mis-encoded single words masked by the count floor.
   The 2026-12-29 review re-derived both directions live: 248319 passes and
   248320 refuses on both verbs, signed rendering intact.) Malformed
   manifest lines refuse with `bad manifest line: <line>` — new in 0.22.3,
   v0.20.5 accepted any readable manifest.)
5. **`paired` success surfaces live** — score comparison now asserts end to
   end on forged `.bin` fixtures (prose + JSON), with the C-`printf`
   formatting laws captured in "Number formatting and serialisation". The
   zero-position case moved channels: `paired: no positions` is **stderr,
   exit 2** (the v0.20.5-era port had it on stdout with exit 0 — wrong
   against both baselines).
6. **`inspect` success lifted for the forged class** — minimal HGN1 files
   the reference accepts now render the full prose/JSON bodies live
   (`.hgn checkpoint loader` below documents the header-field discovery,
   including the two previously-unnamed u64 slots @24/@32). Real-checkpoint
   depths (family classes beyond the fallback, W4A4 accounting, hash-window
   generalisation) remain deferred.
7. **Help block text** — `verify` row expanded, `--seq` row reworded
   (`[--seq N] … (default: the model's native context)` — the numeric
   default is nonetheless still 262144 [RV]), nine verb rows appended.
8. **Program-name strings are literals** — an alien-symlink `argv[0]`
   probe proves neither the help title, the unknown-verb line, nor any
   `usage: halogen-tools …` block interpolates `argv[0]` [RV]; the
   v0.18.21-era rule ("usage strings embed the verb name") survives, now
   hardened.

## Artifact identity

| Fact | Value |
|---|---|
| Format | ELF64, little-endian, `ET_DYN` (PIE), x86-64 |
| Size | 120 680 681 bytes |
| SHA-256 | `7dc2e6016599101b1ad26a9ec999070ae49769758cf90a8e6fc5f1ffe4bb4822` |
| Entry point | `0x6ea7ec0` |
| `DT_NEEDED` | `libhipblaslt.so.1`, `libamdhip64.so.7`, `libstdc++.so.6`, `libm.so.6`, `libgcc_s.so.1`, `libc.so.6` (same set as v0.18.21 [RV readelf]) |
| `DT_RUNPATH` | hipblaslt-7.2.4/lib, clr-7.2.4/lib, gcc-16.2.0-lib/lib, gcc-16.2.0-libgcc/lib (same four entries as v0.18.21 [RV readelf]) |
| Symbol table | stripped (carry-over from the v0.18.21 analysis; not re-derived) |

Prior-baseline identities, retained for contrast: v0.20.5
(`c5733e5e3884e28ca322bba016d50229c9a28d8bacdb81c3495d39bd5d19c249`,
35 564 129 bytes); v0.18.21 (frozen contract, `docs/analysis/evidence/halogen-tools/elf-notes.json`).

The binary shares its engine (same `DT_NEEDED` set, same `HGN1` checkpoint
format) with `flash_serve`; `inspect`/`verify`/`head-file` read the engine's
own `.hgn` files without a GPU, while `ppl`/`niah` construct the engine
(GPU-gated — and on GPU-less hosts the construction itself refuses, see
"Engine gate and GPU dependence").

## Entry points and verbs

One entry point: `$out/bin/halogen-tools`. The launcher's `inspect`/`verify`
modes dispatch to this binary; its `ppl`/`niah` modes exec
`halogen_tools.py`, which is separate from this binary's `ppl`/`niah` verbs
(see `docs/analysis/specs/launcher.md`). `paired` and the nine 0.22.3 verbs
have no launcher mode.

Verb selection is an exact, case-sensitive match on `argv[1]` (v0.18.21
decompiled `main` = `FUN_01ecabf0`; the 0.22.3 verb set is [RV]-enumerated
from the help block and probed live):

| Verb | Grammar (usage line) | Purpose |
|---|---|---|
| `inspect` | `inspect FILE.hgn [--json] [--no-hash] [--threads N]` | print the checkpoint's header, tensor table and derived stats |
| `verify` | `verify FILE.hgn [--base BASE.hgn] [--card CARD.json] [--kind head\|checkpoint\|adapter] [--json] [--file-hash] [--hash-base] [--served CK.hgn] [--threads N]` | static checkpoint verification; `PASS`/`FAIL` or the JSON envelope |
| `ppl` | `ppl FILE --ids IDS.bin …` (see flag table) | corpus perplexity / NLL scoring against the engine |
| `niah` | `niah FILE --manifest CASES.tsv [--out DIR] [--max-tok N] [--pin-trunk 0\|1]` | needle-in-a-haystack battery runner |
| `paired` | `paired A.bin B.bin [--label-a X] [--label-b Y] [--json]` | paired NLL comparison of two `.bin` score files |
| `head-dump` | `head-dump FILE --rows ROWS.hkr --out DIR [--max-tok N]` | a draft head's training data |
| `head-rounds` | `head-rounds FILE --prompts PROMPTS.hkp --out LOG [--gen 384] [--depth 7] [--head HEAD.hgn] [--temperature T [--top-k K] [--top-p P] [--seed S]]` | a draft head's calibration rounds |
| `head-file` | `head-file FILE [--with-table] [--base CHECKPOINT]` | exit 0 when every entry is a draft-head tensor |
| `route-count` | `route-count FILE --rows ROWS.hkr --buckets B.hpb --out OUT.hpc [--max-tok N]` | routing counts (halogen profile) |
| `gguf-type` | `usage: gguf-type FILE   (a GGUF's general.file_type)` | a GGUF's `general.file_type` |
| `calibrate` | `calibrate FILE.hgn --corpus C.st[,C.st] --hessians OUT.st [--moe-dump DIR [--moe-layers all\|LIST]] [--docs N] [--max-tok N]` | trunk Hessians + experts' dump from the engine's own forward |
| `draft-vocab` | `usage: halogen-tools draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N] [--added FIRST:END] [--vocab V]` (+ four explanation lines) | the draft head's per-stream lists from a model's own replies |
| `head-calibrate` | `usage: halogen-tools head-calibrate HEAD.hgn [--rounds G.log] [--rounds-sampled S.log] --out OUT.hgn` (+ one explanation line) | the head's cost-rule table from its rounds |
| `head-extract` | `usage: halogen-tools head-extract CHECKPOINT --out HEAD.hgn` | the draft head inside a checkpoint, as a head file |
| `--help` / `-h` / `help` | — | print help, exit **0** |

Note the deliberate inconsistency inside the reference itself: the help
block's `head-rounds` row (`--prompts P.hkp … [--gen N] [--depth D] [--head
H.hgn]`) is **narrower** than the verb's usage line (which adds the sampling
knobs and spells `PROMPTS.hkp`/`LOG`); the help `head-calibrate` row shows
`--rounds G.log [--rounds-sampled S.log] --out OUT` while the usage block
shows `HEAD.hgn … OUT.hgn`. Both spellings are copied verbatim where they
appear [RV].

## Dispatch rules

All **[RV]** on 0.22.3 unless noted:

- `argc < 2` (no args) → help to **stderr**, exit **2**.
- `--help`, `-h`, `help` → help to **stderr**, exit **0**. Check order in
  `main` **[D, carried over]**: verbs are matched first; unmatched words are
  then compared against the help aliases; anything else is an unknown verb.
- Any other unknown verb → `halogen-tools: unknown verb '<argv[1]>'` line
  followed by the help block, both to **stderr**, exit **2** (probed with
  `--version`, `--bogus`, `--Help`, `HELP`, `HEAD-DUMP`; `-V` and `INSPECT`
  remain **[D]** carry-overs). The verb match is case-sensitive and
  `--version` is **not** a version flag.
- Program-name strings are literals, never `argv[0]`-interpolated: an alien
  symlink invocation (`.tmp/drift-0.22.3/tools-new/runs/alt-alien-argv0/`)
  still prints `halogen-tools: …` everywhere, including the
  `usage: halogen-tools draft-vocab/head-calibrate/head-extract …` blocks
  [RV]. Consequently no argv[0] normalisation is ever needed for this
  binary's output.
- Per-verb usage strings embed the verb name (see "Per-verb usage
  strings"); the four 0.22.3 verbs with plain grammar lines print them
  **without** a `usage:` prefix, `gguf-type` and the three head-side verbs
  print `usage:`-prefixed forms, and `draft-vocab`/`head-calibrate` print
  multi-line blocks [RV].

## Verbatim help text

Printed to **stderr** on no-args (exit 2), on `--help`/`-h`/`help` (exit 0),
and after the unknown-verb line (exit 2). Byte-identical in all three paths
**[RV]**; 2 394 bytes including the trailing newline, 25 lines:

```
halogen-tools: the checkpoint tools
  inspect FILE.hgn [--json] [--no-hash] [--threads N]
  verify  FILE.hgn [--base BASE.hgn] [--card CARD.json] [--kind head|checkpoint|adapter] [--json]
          [--file-hash] [--hash-base] [--threads N]
  ppl     FILE --ids IDS.bin [--chunk 1024|8] [--out NLL.bin] [--vs OTHER [--vs-out NLL.bin]] [--pin-trunk 0|1]
          [--ref-out REF.bin [--topk 128]]   write the distribution at every position (top-K, tail, argmax)
          [--ref REF.bin [--per-pos P.bin]]  score against it: KL(ref || this), top-1 agreement, delta p(target)
          [--rows-out ROWS.bin --rows LO-HI] the full fp32 logits of positions [LO, HI)
          [--worst N]                         with --ref: the N positions the two files disagree on most, as ids
          [--json]                            one object on stdout (the prose goes to stderr)
          [--seq N]                           a longer corpus is scored as consecutive sequences of this length
                                              (default: the model's native context)
  niah    FILE --manifest CASES.tsv [--out DIR] [--max-tok N] [--pin-trunk 0|1]
  paired  A.bin B.bin [--label-a X] [--label-b Y] [--json]
  head-dump   FILE --rows ROWS.hkr --out DIR [--max-tok N]      a draft head's training data
  head-rounds FILE --prompts P.hkp --out LOG [--gen N] [--depth D] [--head H.hgn]  a draft head's calibration rounds
  head-file   FILE [--with-table] [--base CK]   exit 0 when every entry is a draft-head tensor (and the five calibration tables are there;
                                    and the engine takes every entry over the checkpoint CK)
  route-count FILE --rows ROWS.hkr --buckets B.hpb --out OUT.hpc [--max-tok N]   routing counts (halogen profile)
  gguf-type   FILE                     a GGUF's general.file_type (the entrypoint's memory estimate)
  calibrate FILE --corpus C.st[,C.st] --hessians OUT.st [--moe-dump DIR [--moe-layers all|LIST]] [--docs N]
            [--max-tok N]   the trunk Hessians and the experts' dump from the engine's own forward
  draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N]   the draft head's per-stream lists from a model's own replies
  head-calibrate HEAD --rounds G.log [--rounds-sampled S.log] --out OUT   the head's cost-rule table from its rounds
  head-extract CHECKPOINT --out HEAD.hgn   the draft head inside a checkpoint, as a head file
```

The numeric `--seq` default is unaffected by the new wording: with `--chunk
1048576` and no `--seq`, the reference still reports
`ppl: --chunk 1048576 is larger than the sequence (--seq 262144)` [RV].

## Per-verb usage strings

Printed when a verb's required arguments are missing (single line to stderr,
exit 2, except the two multi-line blocks noted). All **[RV]**; byte lengths
in parentheses include the trailing newline:

```
usage: inspect FILE.hgn [--json] [--no-hash] [--threads N]                                        (59)
usage: verify FILE.hgn [--base BASE.hgn] [--card CARD.json] [--kind head|checkpoint|adapter] [--json] [--file-hash] [--hash-base] [--served CK.hgn] [--threads N]   (162)
usage: ppl FILE --ids IDS.bin [--chunk 1024|8] [--out NLL.bin] [--vs OTHER [--vs-out NLL.bin]] [--pin-trunk 0|1] [--ref-out REF.bin [--topk K]] [--ref REF.bin [--per-pos P.bin]] [--rows-out ROWS.bin --rows LO-HI]   (213)
usage: niah FILE --manifest CASES.tsv [--out DIR] [--max-tok N] [--pin-trunk 0|1]               (82)
usage: paired A.bin B.bin [--label-a X] [--label-b Y] [--json]                                  (63)
head-dump FILE --rows ROWS.hkr --out DIR [--max-tok N]                                          (55)
head-rounds FILE --prompts PROMPTS.hkp --out LOG [--gen 384] [--depth 7] [--head HEAD.hgn] [--temperature T [--top-k K] [--top-p P] [--seed S]]   (144)
head-file FILE [--with-table] [--base CHECKPOINT]                                               (50)
route-count FILE --rows ROWS.hkr --buckets B.hpb --out OUT.hpc [--max-tok N]                    (77)
usage: gguf-type FILE   (a GGUF's general.file_type)                                            (53 — triple space before the parenthesis)
calibrate FILE.hgn --corpus C.st[,C.st] --hessians OUT.st [--moe-dump DIR [--moe-layers all|LIST]] [--docs N] [--max-tok N]   (124)
```

Multi-line blocks (verbatim, trailing newline included):

```
usage: halogen-tools draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N] [--added FIRST:END] [--vocab V]
  ROWS: JSON lines with "cat" and "ids" (a model's own replies; plain text, gunzip first)
  --vocab-id N  write version 2 naming vocabulary N (1 = the 248,320-id Qwen3.8 / Qwen4 vocabulary);
                default version 1 (no tag), what every engine before it reads
  --added A:B   the added tokens [A, B) that lead every list (default 248044:248077)
  --vocab V     the vocabulary size (default 248320)
```
(511 bytes)

```
usage: halogen-tools head-calibrate HEAD.hgn [--rounds G.log] [--rounds-sampled S.log] --out OUT.hgn
  the head's cost-rule calibration fitted on its own rounds logs (`head-rounds`); OUT = the head with it
```
(206 bytes)

```
usage: halogen-tools head-extract CHECKPOINT --out HEAD.hgn
```
(60 bytes)

## .hgn checkpoint loader

Header layout — the v0.18.21 decompilation (`FUN_01eec4a0`) plus the 0.22.3
slot forensics (capture rounds 5–6, permutation witnesses `hgn-fa/fb/fc`)
agree on a 104-byte (`0x68`) header **[RV for the field roles below]**:

| Offset | Type | Role | Proof |
|---|---|---|---|
| 0 | 4 bytes | magic `HGN1` | [RV] wrong-magic witnesses |
| 4 | u32 | format version | `header: unsupported version N` problems name it |
| 8 | u64 | entry count | table-capacity check; `table: no tensors` at 0 |
| 16 | u64 | table offset | `the table does not fit in the file` when `count*160 > size − offset` |
| 24 | u64 | payload/data offset ("data offset" in `verify` problems) | `header: data offset inside the table` when ≤ table end |
| 32 | u64 | **declared** file size | `header: file_bytes N but the file is M`; the `inspect` footer prints this field, not `stat` |
| 40 | 64 bytes | NUL-padded `model_id` (`strnlen(_, 0x40)`) | echoed in prose/JSON |

Followed by 160-byte (`0xa0`) tensor entries: name `0..96` NUL-padded, u32
dtype @96, u32 kind @100, four u64 dims @104/@112/@120/@128, u64 payload
`data_offset` @136, u64 `nbytes` @144, u64 @152 (serialised as `xor32` in
the JSON; formula unverified — values are 0 in every forged witness) [D/RV
mixed, as before].

Loader error wording (stderr; exit code depends on the calling verb):

- unreadable → `cannot open <file>` (inspect/verify/ppl/niah/head-file family;
  exit 2 for inspect, 1 for head-file — see each flag table)
- size < 104 → `<file>: shorter than a header`
- magic `GGUF` → `<file>: a GGUF. inspect and verify read the engine's own .hgn files; a GGUF is checked by loading it (ppl, niah, or the server), and convert writes it as an .hgn`
- other magic → `<file>: not an .hgn (the first bytes are not HGN1)`
- table beyond capacity → `<file>: the table does not fit in the file`

**Inspect-layer containment guard [RV]:** before rendering, `inspect`
rejects any entry whose payload runs past the declared size —
`data_offset + nbytes > declared_file_bytes(@32)` → `<name>: overlaps the
next entry` (stderr, exit 1, in both prose and JSON mode; equality is fine;
first violator wins — multi-violator ordering deferred). `head-file`
demonstrably does **not** apply this guard (its forgery witness reaches the
draft-head refusal instead), and `verify` reports the same geometry only as
a structural *problem*, never a hard refusal.

**Head-side loader dialect [RV]:** `head-calibrate` and `head-extract` use a
terser wrapper — unreadable → `halogen head: <path>: cannot read`; anything
whose first four bytes are not `HGN1` (including files shorter than the
header) → `halogen head: <path>: not an .hgn file`; stderr, exit 1. The
shared loader's finer wording (shorter-than-a-header, the GGUF sentence) is
never surfaced on this path.

Forged-checkpoint class: minimal `HGN1` files built to this layout are
accepted by the reference up to (and including) the `inspect` render — the
durable fixtures live in `crates/cc-halogen-tools/contract-fixtures/`
(`hgn-empty.bin`, `hgn-fc.bin`, `hgn-ovl.bin`, `hgn-fit.bin`; provenance and
hashes in that directory's README). Real-checkpoint-only depths are listed
in "Deferred depths".

## Number formatting and serialisation

All laws below are **[RV]** against the paired captures (cases
71/72/143/144/150/151) and the inspect captures (135/136/161/165).

**Prose floats** are C `printf` semantics: `%+.5f`/`%.5f`/`%.4f`/`%+.2f`
with width-preserving right alignment. Non-finite values print as words:
`inf`/`-inf`/`nan` unsigned, but a `%+`-flagged field keeps the sign —
captured as `t = +nan` and `95% CI [+0.00000, +0.00000]` for identical
arms. Table cells are separated by literal triple spaces; a value wider than
its column overflows without eating the separator.

**JSON numbers** emulate `printf("%.17g", x)`: 17 significant digits;
fixed notation when the decimal exponent lies in `[-4, 17)`, scientific
otherwise; trailing zeros stripped in both modes (`2.446067243357927e+34`
loses its final zero, `…81823` keeps its); the exponent is always signed and
at least two digits (`e+33`, `e-19`). Integral values collapse to plain
integers (`6`, `0`, `1.5`). Non-finite values serialise as `null`
(`"ppl":null` for the infinite PPL of garbage arms, `"t":null` when the
standard error is zero). The one quirk: `inspect --json`'s family `bpw`
field uses fixed `%.4f` rendering (`16.0000`), not the `%.17g` rule.

**Signed integer rendering on error paths**: ids-vocabulary refusals render
the offending u32 word as a C `%d` would — two's-complement reinterpretation
([RV] `0x80000000` prints `-2147483648`; positive values below 2³¹ print
unchanged). Every other decimal in observed output is unsigned.

**Paired statistics** (score files = flat little-endian f32 arrays):

- element count per side = `floor(bytes / 4)`; mismatched lengths truncate to
  the minimum and announce `WARNING: lengths differ (N / M); using K` on
  **stdout** (JSON: the same string in `"warning"`; equal lengths: `null`);
- per-position diff = `b − a`; `better` counts negative diffs (B lowers the
  loss), `worse` positive, `tied` zero; the subject label pair is
  `{winner}-{loser}` with winner = `label_b` when `better >= worse` (ties
  favour B — captured quirk);
- `mean`, sample variance (ddof 1; 0 when n ≤ 1), `se = sqrt(var / n)`,
  `t = mean_diff / se` (NaN when `se == 0`), `ci95 = mean_diff ± 1.96·se`;
- arm PPL = `exp(mean)`; **PPL ratio = `exp(mean_b − mean_a)`** — not a raw
  sums ratio (identical garbage arms print `1.00000` where sums-of-garbage
  would be inf/inf);
- one band row covering `[0, n)`; its t matches the global paired t on every
  witness (local-vs-global indistinguishable at one band — deferred);
- NLL quartiles: positions sorted by **A's** values ascending, bucket
  boundaries `lo = i·n/4`, `hi = (i+1)·n/4` by integer division (n=11 →
  2/3/3/3; n=10 → 2/3/2/3); per-bucket means, diff and t recomputed
  locally (ddof 1; NaN when the bucket error is zero);
- the quartile paragraph is a fixed two-line literal (second line indented
  with three spaces): `  NLL quartile (by A's own NLL; regression to the mean puts a small spurious` /
  `   gain in the high quartiles, measured at 0.002 nats t 6 on arms that are identical)`;
- arm lines: `{label:<9}mean NLL {mean:.5}  PPL {ppl-or-word}   ({n} tokens)`
  for A (the token count appears on the A line only) and the same without
  the parenthetical for B;
- zero positions (either file shorter than 4 bytes) → `paired: no positions`
  on **stderr**, exit **2**, before any output.

Column geometry (verbatim literals): band header
`  band             n   A NLL   B NLL   paired diff      t`; band row
`  [{lo:>6},{hi:>6}) {n:>6}` + triple-space-separated `{a:.4}`/`{b:.4}`/
`{d:+.5}`/t-cell; quartile header `  NLL quartile      n   A NLL   B NLL     diff        t`;
quartile row `{q-label:<21}{count}` bare + triple-space-separated cells.

## Engine gate and GPU dependence

On this GPU-less host, `ppl` and `niah` reach engine construction once
argument validation passes, and the engine refuses with this literal on
**stderr**, exit **1** (222 bytes) [RV]:

```
halogen: ROCm reports no GPU in this container, so there is nothing to run on. Pass the GPU in (--device /dev/kfd --device /dev/dri), and if HIP_VISIBLE_DEVICES or ROCR_VISIBLE_DEVICES is set in the environment, unset it.
```

Reachability facts pinned by capture: every value-check (`--ids` length,
`--chunk`/`--seq` bounds, `--topk`, flag pairings) fires **before** the gate;
the checkpoint FILE is never opened before the gate (an unreadable FILE still
reaches the refusal); `niah`'s manifest parse (bad line, ids-file open,
vocabulary check) likewise precedes it. Post-gate behaviour (engine
messages such as the decompile-derived `ppl: engine %s`, scoring output,
reference-dump lines) requires a GPU and a real `.hgn` — deferred.

Host-dependence warning for the matrix: the engine-gate cases pin the
refusal, which is the CLI-only-host truth. On a GPU-bearing host the
reference proceeds into real engine work while this port still cannot follow;
a red there is the intended alarm.

## Flag table — `inspect`

| Flag | Type | Default | Validation | Exact error wording | Provenance |
|---|---|---|---|---|---|
| `FILE` (positional) | string path | — | taken verbatim as the next argv word, even if it starts with `-` (`inspect --json` → `cannot open --json`) | `cannot open <file>` → exit 2 | [RV] |
| `--json` | flag | off | — | — | [RV]+[D] |
| `--no-hash` | flag | off | — | — | [RV]+[D] |
| `--threads N` | integer (`strtol`, base 10) | `8` | clamped to minimum 1; non-numeric → 1; never an error | — | [D] (`threads-parser-FUN_01ef06d0`) |
| missing `FILE` | — | — | `argc == 2` | usage line → exit 2 | [RV] |

Validation is shared-loader first (§".hgn checkpoint loader"), then the
inspect-layer containment guard (§above), then rendering. Prose success
shape (live for the forged class [RV]):

```
<path>
  model_id <id>, v<version>, <count> tensors, <gib:.2f> GB

  class                      format  count         params       bytes     bpw
  <family rows: "  %-26s %-6s %6s %14s %11s %7s">

  total <gib:.2f> GB; W4A4 aux planes <gib:.2f> GB (prefill only, a SECOND copy
  of weights already present in a decode format)
  -> decode streams <gib:.2f> GB over <params/1e9:.2f>B params = <bpw:.2f> bpw effective

<header-sha256>  0  <header+table>
<payload-sha256>  <nbytes>  <tensor-name>
file_bytes <declared-size(@32)>
```

with `pads OK` on **stderr** (prose mode only — the JSON captures show an
empty stderr [RV]). Per-entry digests are `SHA-256` of the payload slice
(`[data_offset, data_offset+nbytes)` clamped to the file); the
`<header+table>` digest hashes an empty window in every forged witness
(the general hash-window rule is deferred). `params` = product of the
non-zero dims; family `bpw` = `8·bytes/params` (`0.00` guard); every forged
name lands in the fallback class `norms / conv / misc`.

`--json` success shape (live [RV]): one compact line —
`{"path":…,"model_id":…,"version":…,"n_tensors":…,"file_bytes":<declared>,
"families":[{"class":…,"format":…,"count":…,"params":…,"bytes":…,"bpw":<%.4f>}],
"total_bytes":…,"aux_bytes":0,"params":…,"header_sha256":…,"header_bytes":0,
"pads_zero":true,"tensors":[{"name":…,"dtype":…,"qparam":0,"dims":[<trailing-zero-trimmed>],
"nbytes":…,"xor32":…,"sha256":…}]}`.

## Flag table — `verify`

| Flag | Type | Default | Validation (pre-load, [RV]) | Exact error wording | Provenance |
|---|---|---|---|---|---|
| `FILE` (positional) | string path | — | next argv word verbatim | — | [RV] |
| `--base BASE.hgn` | string path | — | dangling → error | `verify: --base needs a value` → exit 2 | [RV] |
| `--card CARD.json` | string path | — | dangling → error | `verify: --card needs a value` → exit 2 | [RV] |
| `--kind head\|checkpoint\|adapter` | enum | — | dangling → error; outside enum → error | `verify: --kind needs a value` / `verify: --kind is head, checkpoint or adapter` → exit 2 | [RV] |
| `--json` | flag | off | — (a real mode in 0.22.3) | — | [RV] |
| `--file-hash`, `--hash-base` | flags | off | unvalidated at the scan stage | — | [RV]+[D] |
| `--served CK.hgn` | string path | — | usage-line only; dangling-validation unprobed (assumed symmetric — deferred) | — | [D] |
| `--threads N` | integer (`strtol`) | `8` | scanner noise here; never errors | — | [D]+[RV] |
| missing `FILE` | — | — | `argc == 2` | usage line → **stderr**, exit 2 | [RV] |

Failure plumbing ([RV], the 0.22.3 rework):

- **Flag pre-validation** (above) refuses on stderr only, exit 2, no stdout.
  Order between `--kind`/`--card`/`--base` when several are malformed is
  left-to-right in argv (unprobed for cross-flag contention — deferred).
- **Loader-tier failure** → stdout `FAIL <msg>` (or the JSON envelope with
  `"reason": "<msg>"`) **and** stderr `verify: REFUSED: <msg>`, exit **1** —
  the only verb whose failure output goes to stdout, and the only one with a
  stderr companion.
- **Loaded file, prose mode** → structural problem list on stdout, **empty
  stderr**, exit 1: `FAIL <path>: <N> problem<s>; the first: <first>` then
  each problem indented two spaces. Observed problem kinds, in capture
  order: `header: unsupported version <v>` (the supported-version whitelist
  is unknown — every version observed, 3 and 7, refuses), `header: file_bytes
  <declared> but the file is <stat>`, `header: data offset inside the table`
  (@24 ≤ table end), `table: no tensors` (count 0), then per entry
  `<name>: offset <d> not 64 B aligned` and `<name>: payload <n> B, the
  format implies <m> B from dims` (only the bf16 = 2 B/element rule is
  proven; other dtypes decline the check — deferred). The singular
  `problem` form is unprobed.
- **Loaded file, JSON mode** → the classification refusal instead:
  `<path>: not a draft head, a checkpoint or an adapter (no lora.meta; not
  all mtp.*; no embed_tokens + lm_head)` as the envelope `"reason"`, with
  the `verify: REFUSED:` stderr companion, exit 1. The prose/JSON asymmetry
  is captured verbatim; the classification rules themselves are deferred.
- Envelope (pretty-printed, 2-space indent, trailing newline):
  `{"schema": "halogen.verify-static", "schema_version": 1, "tool": {"name":
  "halogen-tools verify", "geometry": "flash_next"}, "checks": [], "result":
  "FAIL", "reason": "<msg>"}`. `checks` is always empty on the failure
  paths observed; the PASS-mode shape (and `"result": "PASS"`) is deferred.
- Success (`PASS …` line, decompile-derived, carried over) is unreachable on
  this host — every loaded forged file refuses at one of the two gates above.

## Flag table — `ppl`

Grammar (one-line usage, unchanged from v0.20.5 [RV]):
`ppl FILE --ids IDS.bin [--chunk 1024|8] [--out NLL.bin] [--vs OTHER [--vs-out NLL.bin]] [--pin-trunk 0|1] [--ref-out REF.bin [--topk K]] [--ref REF.bin [--per-pos P.bin]] [--rows-out ROWS.bin --rows LO-HI]`

Validation is a **phased chain** ([RV] capture round 2 + the 2026-12-15
probe sweep — the probe set corrected an earlier mis-ordered port):

1. **Usage gates** — missing FILE, dash-leading FILE, missing `--ids` value
   (table rows below).
2. **Scan phase, ahead of ANY file open** [RV — each check provably beats
   `cannot open`]: the `--seq` range, the `--topk` range (junk values
   `strtol`-parse to 0 → range refusal), the `--ref-out`/`--ref` exclusion,
   the `--rows-out`↔`--rows` and `--worst`↔`--ref` pairings.
3. **ids open** — `cannot open <ids>` (stderr, exit 2). The checkpoint FILE
   is never touched on this verb's paths before the gate.
4. **Floor** — fewer than 2 whole words, or `--chunk` < 1 (this is also
   where a junk `--chunk` lands, parsing to 0):
   `need >= 2 ids and chunk >= 1`, exit 2.
5. **Chunk-vs-seq semantics** (only when the ids opened):
   `ppl: --chunk N is larger than the sequence (--seq M)`, exit 2 —
   provably ahead of the vocabulary scan (a refusing-ids file plus `--seq 2`
   prints the chunk error) [RV].
6. **Ids-vocabulary scan** [RV]: the first little-endian u32 word **at or
   above** 248320 refuses — `ppl: <ids-path> carries the id <id>, outside the
   vocabulary of 248320`, stderr, exit 2. The id renders **signed** (C `%d`
   two's-complement: `0x80000000` prints `-2147483648`); the boundary is
   inclusive of the bound (248319 passes, 248320 refuses — both directions
   re-derived 2026-12-29); trailing bytes that do not fill a word are dropped.
7. **Engine gate** (§"Engine gate and GPU dependence") — ROCm refusal,
   stderr, exit 1 [RV]. Reached with boundary-clean ids.

| Flag | Type | Default | Validation | Exact error wording | Provenance |
|---|---|---|---|---|---|
| `FILE` (positional) | string path | — | dash-leading → usage; **never opened before the engine gate** | one-line usage → exit 2 | [D]+[RV] |
| `--ids IDS.bin` | string path | — | **required**; scanned in steps 2–6 above | `ppl: --ids IDS.bin is required (a text front end is not built yet)` / `cannot open <ids>` | [RV] |
| (ids content) | u32 LE words | — | ≥ 2 whole words; first word ≥ 248320 refuses (step 6) | `need >= 2 ids and chunk >= 1` / `ppl: <path> carries the id <id>, outside the vocabulary of 248320` | [RV] |
| `--chunk N` | integer (`strtol`) | `1024` | `>= 1` at the floor (step 4); `<= --seq` at step 5; junk value lands at the floor, never the scan phase | `need >= 2 ids and chunk >= 1` / `ppl: --chunk N is larger than the sequence (--seq M)` | [D]+[RV] |
| `--seq N` | integer (`strtol`) | `262144` (numeric default unchanged despite the new help wording [RV]) | `2..1048576`, **scan phase (step 2)** | `ppl: --seq in [2, 1048576]` → exit 2 | [D]+[RV] |
| `--topk K` | integer (`strtol`) | `128` | `1..4096`, **scan phase (step 2)** | `ppl: --topk in [1, 4096]` → exit 2 | [D]+[RV] |
| `--ref-out` / `--ref` | string paths | — | mutually exclusive, **scan phase (step 2)** | `ppl: --ref-out and --ref are one or the other` | [D]+[RV] |
| `--rows-out` | string path | — | requires `--rows`, **scan phase (step 2)** | `ppl: --rows-out needs --rows LO-HI` | [D]+[RV] |
| `--worst N` | integer | `0` | requires `--ref`, **scan phase (step 2)** | `ppl: --worst needs --ref` | [D]+[RV] |
| `--out`, `--vs`, `--vs-out`, `--per-pos`, `--rows LO-HI`, `--pin-trunk`, `--json` | — | — | not validated at the observed stages | — | [D] |

Post-gate behaviour (engine-present hosts) is deferred: the
corpus-longer-than-one-sequence notice, `ppl: cannot make a temporary file`,
the reference-dump line, `ppl: engine %s`, and the final scoring line
recovered from `.rodata` (`PPL %.4f  (mean NLL %.5f over %ld tokens, %.1f s)`).

## Flag table — `niah`

| Flag | Type | Default | Validation (in order) | Exact error wording | Provenance |
|---|---|---|---|---|---|
| `FILE` (positional) | string path | — | dash-leading → usage; never opened before the gate | one-line usage → exit 2 | [D]+[RV] |
| `--manifest CASES.tsv` | string path | — | **required**; opened and parsed **before** any `--max-tok`/`--pin-trunk` validation | `niah: --manifest CASES.tsv is required (the battery builder is not in the image yet)` / `cannot open <manifest>` | [RV] |
| manifest line grammar | — | — | a line needs **≥3 tab-separated fields** | `bad manifest line: <line verbatim>` → exit 2 | [RV — new in 0.22.3] |
| line field 2 | string path | — | opened as a binary ids file (little-endian u32 words) | `cannot open <field 2>` → exit 2 | [RV — new in 0.22.3] |
| ids words | u32 | — | each **< 248320**; the first word at or above refuses — same scan law as `ppl` minus the message prefix, signed rendering, and **no ids-count floor** (a single-word ids file proceeds [RV]) | `<field 2> carries the id <id>, outside the vocabulary of 248320` → exit 2 | [RV — the 2026-12-15 bisection's "strictly above" claim was itself overturned by the 2026-12-29 review re-derivation: bound constant 248320 and the at-or-above inequality are both witnessed] |
| line field 3+ | — | — | not consumed at the observed stages | — | [RV-void, deferred] |
| `--max-tok N` | integer (`strtol`) | `0` | per-case cap semantics deferred (never validated before the manifest parse [RV]) | (deferred: `%s: %d tokens to generate; 0 to 65536` [D]) | [D] |
| `--pin-trunk 0\|1`, `--out DIR` | — | `-1`/empty | not pre-validated | — | [D] |

Beyond validation: the same engine gate as `ppl` [RV]. Manifest/case
wording carried over from the v0.18.21 decompilation and still deferred
(`%s: short read`, sequence-bound and the `NIAH …` per-case line,
`niah: engine %s`). Interior blank manifest lines fail the <3-fields rule in
the port; the reference's verdict on them is unprobed (deferred).

## Flag table — `paired`

| Flag | Type | Default | Validation | Exact error wording | Provenance |
|---|---|---|---|---|---|
| `A.bin`, `B.bin` (positionals) | string paths | — | both required; non-flag argv words collected in order; A checked before B | fewer than two files → usage → exit 2; unreadable → `cannot open <path>` stderr exit 2 | [RV] |
| `--label-a X` | string | `A` | dangling keeps the default, never errors | — | [D]+[RV] |
| `--label-b Y` | string | `B` | as above | — | [D]+[RV] |
| `--json` | flag | off | — | — | [RV]+[D] |

Zero positions → `paired: no positions` **stderr**, exit **2** [RV — channel
fix vs the v0.20.5-era port]. Output formats and the full statistic laws
live in "Number formatting and serialisation" [RV]. Label propagation into
the rendered prose (custom `--label-a/b` values) is unprobed — deferred.

## Flag table — `head-dump`

Gate ([RV]): FILE positional + `--rows` value + `--out` value all required;
a non-numeric `--max-tok` (< 1 after `strtol`) also refuses. Any breach →
the bare usage line (no `usage:` prefix), exit 2. Then the rows file is
opened **before** the checkpoint: unreadable → bare `cannot open <rows>`
(exit 2); magic ≠ `HKR1` → `<rows>: not a HKR1 file` (exit 2). The
training-data dump body needs a real HKR1 + `.hgn` — deferred (the port
stops silently at exit 2 past the magic check). `--max-tok 0` and the
rows-versus-FILE precedence beyond the magic check are unprobed.

## Flag table — `head-rounds`

Gate ([RV]): FILE + `--prompts` value + `--out` value required; junk
`--gen`/`--depth` (< 1 after `strtol`) refuses to the usage line even in
the full form. Sampling knobs (`--head`, `--temperature`, `--top-k`,
`--top-p`, `--seed`) are consumed without validation at the observed stage
(their semantics are deferred). Then the prompts file: unreadable → bare
`cannot open <prompts>` (exit 2); magic ≠ `HKP1` → `<prompts>: not a HKP1
file` (exit 2). Body deferred (port stops silently at exit 2).

## Flag table — `head-file`

Gate ([RV]): FILE positional only (`--with-table`, `--base` are optional
noise; a missing `--base` target is not pre-opened). Errors go to **stderr
with exit 1** — the shared loader's wording passes through verbatim
(`cannot open <file>` / `shorter than a header` / the GGUF sentence /
`not an .hgn (the first bytes are not HGN1)`; does-not-fit unprobed on this
path — assumed same routing, deferred). Loaded files: zero tensors →
`<file> holds no tensor`; otherwise the first tensor failing the
draft-head qualification → `<file>: <name> is not a draft-head tensor`.
Every forged witness is refused; the qualification predicate itself is
deferred (the port rejects every tensor). The success surface (exit 0 with
the five calibration tables present, and the engine taking every entry over
`--base CK`) needs a real head `.hgn` — deferred.

## Flag table — `route-count`

Gate ([RV]): FILE + `--rows` + `--buckets` + `--out` values required; junk
`--max-tok` refuses to the usage line. Then the rows file is HKR1-checked
first (`<rows>: not a HKR1 file`, exit 2; unreadable → bare `cannot open
<rows>` assumed symmetric — unprobed, deferred). The buckets HPB magic
wording was never observable (the rows check fires first in every witness)
and is **not invented**; the counting body needs real rows/buckets/
checkpoint — deferred (port stops silently at exit 2).

## Flag table — `gguf-type`

Gate ([RV]): FILE positional required; missing → the prefixed usage line
(triple space before the parenthesis), exit 2. With any FILE present, the
0.22.3 reference on this host is **silent on both streams and exits 1** for
every input class probed (nonexistent, junk bytes, minimal GGUF without the
metadata KV section, 69-byte stub) [RV]. Printing `general.file_type` needs
a real model GGUF carrying the metadata — deferred (the port mirrors the
observed silence; the `.rodata` string `general.file_type` and the
entrypoint memory-estimate wording document the intent).

## Flag table — `calibrate`

Gate ([RV]): FILE positional + `--corpus` value + `--hessians` value
required (`--moe-dump`, `--moe-layers`, `--docs`, `--max-tok` unvalidated at
the observed stage — deferred). Then the corpus is opened **before** the
checkpoint ([RV] — a junk FILE witness still reaches the corpus error):
unreadable → `calibrate: <path>: cannot open` (exit 2 — note the verb
prefix and the trailing `: cannot open` shape, unlike the bare form
elsewhere); a 14-byte corpus → `calibrate: <path>: bad header length`
(exit 2). The acceptance threshold above 14 bytes is unobservable (no valid
`.st` exists on this host); the port uses a `< 16`-byte rule as the closest
mirrored approximation and stops silently at exit 2 past it — deferred. The
Hessians/MoE dump body needs a real corpus + checkpoint — deferred.

## Flag table — `draft-vocab`

Full behavioural port as of the 2026-12-29 re-base (Ghidra handler
`FUN_0702bc30`; black-box confirmation via the wave-5 probe ladder —
46 discriminating cases, 44/46 byte-exact; see "Deferred depths" for the
two container-ordering outliers). Pipeline order:

1. **Argument scan.** `-h`/`--help`/no positionals → the six-line usage
   block, exit 2. An unrecognised `--word`, **or a value flag starved of
   its partner word** (a dangling `--added`), →
   `draft-vocab: unknown option <word>` + usage, exit 2. The first
   positional is OUT, the rest are rows files (≥1 required).
2. **Numeric options** parse with C-`strto LL` prefix semantics — the junk
   suffix is discarded (`--vocab 12x34` → 12; `--vocab-id x` → 0) and the
   `--added` halves echo as the **parsed** integers. A colon-less
   `--added` value is a syntax refusal (usage, exit 2). Admission needs
   `(u64)lo < (u64)hi && (u64)hi <= (u64)vocab`, so zero-width (w8),
   reversed (w34) and negative (w42/w43) ranges refuse with
   `draft-vocab: --added <lo>:<hi> is outside the vocabulary`, exit 2 —
   with `--vocab xyz` the message names the **default** pair against the
   vacated vocabulary.
    The vocabulary ITSELF funnels through the same low-32-bit
    reinterpretation as row ids (`--vocab 4294967296` acts as 0,
    `--vocab 5000000000` as 705032704 — [RV] 2026-12-29 review battery;
    the writer's `as u32` container field is thereby an identity).
3. **Rows files, in argv order**: unreadable → `cannot open <path>`, exit
   **1**; a `1f 8b` head → `<path> is gzip: gunzip it first`, exit 1
   (file-level, before any line). Interior blank lines are inert. Per line
   (1-based numbers, `draft-vocab: <path> line <N>: ` prefix), the first
   defect wins: non-`{` head → `a line is not a JSON object`; structural
   break (missing colon, trailing comma, non-string `cat`) →
   `expected a string`; absent `cat`/`ids` key → `a row needs "cat" and
   "ids"`; non-array `ids` (scalar/null/object) → `"ids" is not an array`;
   string/object/bool/null element → `"ids" holds a non-integer`;
   float-shaped element (`1000.5`, `1e3`) → `bad "ids" array` — all exit
   1. Comma GAPS inside `ids` are refused as `"ids" holds a non-integer`
   (`[10,]`, `[,10]`, `[,,10]`); interior whitespace or a trailing sign is
   `bad "ids" array` (`[10 11]`, `[1<TAB>0]`, `[10+]`); space/TAB/CR
   SURROUNDING a segment trims inertly (`[ 10 ,␍20 ]` admits both members);
   a wholly-empty (or whitespace-only) span is the zero-member form.
   [RV] 2026-12-29 review battery. Duplicate `cat` keys are **last-wins**.
   Structure is validated for the whole array before any range check runs
   on its elements.
4. **Row-id gate**: each element folds through the low-32-bit funnel
   (2³² and 2⁴⁰ admit as id 0); literals above `i64::MAX` become the
   `u64::MAX` ERANGE sentinel. Membership requires
   `low32 < effective --vocab` (the bound is the substituted vocabulary,
   not a fixed 248320: 260000 refuses by default, admits under
   `--vocab 300000`). Violations print the value through the signed 32-bit
   reinterpretation — `4294967295` → `-1`, 2⁶³-sentinel → `-1` — and abort
   with `id <n> outside the vocabulary`, exit 1, before any warning.
5. **Trio presence** (`chat-en`, `code`, `agent`, declaration order; key
   presence only — empty id lists still qualify): first miss →
   `no rows of category <cat> (the base needs chat-en, code and agent)`,
   exit 1.
6. **Stream loop** over the seventeen streams `en, ar, de, es, fr, hi, id,
   it, ja, ko, pt, ru, th, tr, vi, zh, code`. Each iteration first prints
   the informational shortfall `list <L>: the base holds <N> ids, fewer
   than its <R>` when the shared pool N is under the stream's requirement
   R — `en/code 48049`, `ar/hi/ja/vi 32000`, `de/es/fr/id/it/ko/pt/ru/tr
   48000`, `th 40000`, `zh 24000` — and only then, if the stream's own
   `chat-<L>` category never appeared, the fatal `no rows of category
   chat-<L> (list <L>)`, exit 1 (the warning prints **before** the
   fatality for the same stream). The plain `code` category feeds the
   shared pool but does **not** satisfy the `code` stream.
7. **Shared pool** — a TWO-PHASE membership model ([RV] 2026-12-29 review
   battery; the shipped 795 612 B production asset is repeat-heavy for
   exactly the second phase's reason): phase one is an insertion-ordered
   set — the added run `[A,B)` first, then the trio groups in **agent →
   code → chat-en** order (file order irrelevant — reversing the rows file
   yields byte-identical output) — with global first-wins dedup, so added
   ids colliding with trio members *delete* the trio copies from the base
   count (w9). That membership then FREEZES: each stream block appends
   every member absent from the frozen base **without cross-stream dedup**
   — ids shared between language streams keep their multiplicity in the
   payload (twelve languages sharing one id append twelve words and lift
   the matching `extra_rows` counters; a stream member colliding with a
   trio member is pruned). Unprobed within this law: duplicate tokens
   INSIDE one stream block, and stream-vs-added-run pruning direction.
8. **Writer**: `HGDVOC1\0` header — version 2 iff `--vocab-id != 0`,
   vocabulary, `npool` = total payload words, 17 streams, vocab_id,
   reserved 0 — then the payload words, then a 17×32-byte trailing index
   (name NUL-padded to 16, `a`, `b`, `c`, `d`=0). `a` = declared capacity:
   `R + added_n` when the stream's shortfall never fired, else
   `added_n + base_seen`; `b`/`c` = the payload-word offset/length of that
   stream's newly inserted members, collapsing to `0,0` when it added
   nothing. Stdout summary (exact key order, trailing newline): `file`
   echoed verbatim, sha256/bytes, header scalars, `npool`, `base_seen`,
   `rows_in` = Σ id **tokens**, `dump_rows` = lines parsed, and per-list
   `{rows: a+c, base_rows: a, extra_rows: c}`. Unwritable OUT → after all
   warnings, `cannot write <path-as-given>`, exit 1, nothing on stdout.

Unprobed corners documented rather than guessed: CRLF line tails, escapes
inside `cat` strings, values beyond 2⁶⁴ in `ids`, absurdly wide added
ranges (the reference materialises them too), and the reference's own
class for a truncated structural end (`[10` unterminated array — the
reference answered `bad "ids" array` once; not generalised, the port folds
it to `expected a string`), and the reference's resource behaviour at
extreme vocabulary magnitudes: once list-building is actually reached the
reference dies of `std::bad_alloc` for vocab ≥ 2³¹ (observed 2026-12-29
under a 3 GB cap; the earlier fast probes never cleared the trio gate),
where the port completes promptly — documented, not mirrored.

## Flag table — `head-calibrate`

Gate ([RV]): FILE positional (the HEAD) + `--out` value required; breach →
the two-line usage block, exit 2. `--rounds` and `--rounds-sampled` are
genuinely optional despite the bracketed usage (a witness with neither
proceeds to the head check; one with both and no `--out` refuses) — the
v0.20.5-era suspicion that the brackets lied does **not** hold here. The
HEAD then faces the head-side loader dialect (§".hgn checkpoint loader":
`halogen head: <path>: cannot read` / `…: not an .hgn file`, stderr, exit
1). The rounds files are never opened at the observed stage (the head check
fires first); cost-rule fitting needs a real head + rounds logs — deferred
(port stops silently at exit 1).

## Flag table — `head-extract`

Gate ([RV]): FILE positional (CHECKPOINT) + `--out` value required; breach
→ the single prefixed usage line, exit 2. The CHECKPOINT faces the same
head-side loader dialect (a 44-byte file gets `not an .hgn file` — there is
no shorter-than-a-header subclass on this path). Extraction body needs a
real checkpoint carrying a draft head — deferred (port stops silently at
exit 1).

## Environment variables

**No environment variables are read on the CLI argument-parsing paths**
**[D, carried over from the v0.18.21 analysis; not re-derived in this bump]**:
`main`, the `inspect`/`verify` handlers, the shared checkpoint loader and
the `--threads` parser contain no `getenv` calls. The binary imports
`getenv` and embeds hundreds of `HALOGEN_[A-Z0-9_]*` names used by the
engine internals (GPU paths, tuning tables). The capture environment note
matters for the engine gate: the ROCm refusal text itself references
`HIP_VISIBLE_DEVICES`/`ROCR_VISIBLE_DEVICES` — with either set in the
environment the gate's behaviour may differ (unprobed; the harness runs both
sides with an emptied environment plus PATH). The launcher's `HALOGEN_*`
variables are consumed by `halogen-entrypoint.sh`, not by `halogen-tools`
itself.

## Exit codes

| Code | Meaning | Observed via (0.22.3) |
|---|---|---|
| 0 | success | `--help`/`-h`/`help` **[RV]**; `inspect` (forged class, incl. `--json`) **[RV]**; `paired` (any non-degenerate comparison, incl. `--json`) **[RV]**; `verify`/`head-file` success **[D, unreachable on this host]** |
| 1 | runtime failure / refusal | `verify` failures (FAIL/JSON + REFUSED) **[RV]**; `head-file` loader + draft-head refusals **[RV]**; `head-calibrate`/`head-extract` head-loader refusals **[RV]**; `draft-vocab` rows/category refusals **[RV]**; `gguf-type` with any FILE **[RV]**; `ppl`/`niah` engine gate **[RV]**; post-load `inspect` containment guard **[RV]** |
| 2 | usage / validation | no args, unknown verb, per-verb missing/invalid arguments **[RV]**; unreadable `inspect` inputs **[RV]**; checkpoint format errors on the inspect path **[RV]**; `ppl`/`niah` validation chains **[RV]**; `head-dump`/`head-rounds`/`route-count`/`calibrate` gates and magic checks **[RV]** |

## Observed behaviours (ground truth, GPU-less host)

1. No args → help (stderr), exit 2; `--help`/`-h`/`help` → help, exit 0;
   unknown verbs (`--version`, `--bogus`, `--Help`, `HELP`, `HEAD-DUMP`,
   `-V`[D], `INSPECT`[D]) → `halogen-tools: unknown verb '<x>'` + help,
   exit 2. Program-name strings are literals regardless of `argv[0]`.
2. Every verb with no/missing required arguments → its usage string or block
   (per-verb tables), exit 2.
3. `inspect` on unreadable/short/GGUF/wrong-magic/do-not-fit files → the
   loader wording on stderr, exit 2; on the forged accepted class → the full
   prose (stdout) + `pads OK` (stderr) or the JSON envelope (stdout, silent
   stderr), exit 0; containment violations → `<name>: overlaps the next
   entry`, exit 1.
4. `verify` failures: loader-tier → `FAIL <msg>` stdout + `verify: REFUSED:
   <msg>` stderr, exit 1 (`--json` swaps the stdout shape); loaded files →
   prose structural problem lists (silent stderr) or the JSON
   classification refusal (+ REFUSED), exit 1; flag pre-validation → stderr
   only, exit 2.
5. `ppl`/`niah`: the phased validation chains fire in the documented order
   (`ppl`'s scalar/pairing checks precede the ids open; the ids-vocabulary
   scan closes the chain, at or above 248320, signed-rendered); past
   them both verbs hit the ROCm engine gate (stderr, exit 1) without opening
   the checkpoint.
6. `paired`: usage on <2 files; `cannot open` (A then B) exit 2; zero
   positions → `paired: no positions` stderr exit 2; otherwise deterministic
   prose/JSON renderings per "Number formatting and serialisation".
7. Open-vs-flag precedence is per-verb, not global [RV]: `niah` opens its
   manifest before `--max-tok` validation; `calibrate` opens the corpus
   before the checkpoint; `draft-vocab` opens rows before category logic;
   but `ppl`'s scan-phase checks (`--seq`/`--topk` ranges, the ref
   exclusion, both pairings) all precede the ids **open**, while the
   chunk-vs-seq comparison follows it (see "Flag table — `ppl`").
8. New-verb magic checks: rows `HKR1`, prompts `HKP1`, calibrate corpus
   length, head-side `HGN1` (terse dialect) — all before any deeper body
   work [RV].

## Deferred depths

Every behaviour this port cannot assert on this host, with its named reason
(the matrix marks the corresponding cases `deferred`):

| Depth | Reason | Evidence anchor |
|---|---|---|
| Real-.hgn family classes beyond `norms / conv / misc`, W4A4 aux-plane accounting, the `<header+table>` hash-window generalisation, per-family row multiplicity | no reference `.hgn` on this host; forged class proves the fallback rendering only | capture 161/165; spec ".hgn checkpoint loader" |
| `verify` PASS line, `checks[]` population, the supported-version whitelist | classification gate refuses every loaded forged file in JSON mode; prose problems never reach a PASS | capture 138/140/154/163 vs 155/166 |
| Geometry-classification rules (`lora.meta`, all-`mtp.*`, `embed_tokens` + `lm_head`) and the `head-file` draft-head qualification predicate | undeciphered from black-box probes; the parenthetical refusal names the ingredients only | captures 142/155/156 |
| `--served` dangling-value validation; `verify` flag cross-contention order | unprobed; assumed symmetric with `--card`/`--base` | captures 29–39 |
| HKR1 / HKP1 / HPB container formats and the `head-dump`/`head-rounds`/`route-count` bodies; route-count buckets-magic wording (deliberately not invented); calibrate `.st` acceptance threshold above 14 bytes | no writer/reader for these containers exists on this host | captures 78–79/83/94/103 |
| `gguf-type` `general.file_type` printing | needs a real model GGUF with the metadata KV section; the reference is silent for every minimal/wrong input | captures 96–99 |
| `head-calibrate` cost-rule fitting; `head-extract` checkpoint extraction; `head-rounds` sampling-knob semantics | need real heads/logs/checkpoints + GPU | captures 113/116/129 |
| `draft-vocab` pool-**word ordering** under adversarial trio topologies — multi-row categories (wave-5 w3/d3/d4), six-figure group magnitudes (w39b), and — surfaced by the 2026-12-29 review battery — even SINGLETON trios (`agent {10}`/`code {8}` emit `8, 10` in the reference container against the port's insertion order; deterministic across repeats) — permute beyond the agent→code→chat-en insertion model; the outlier containers differ in payload words only (summaries, counters, index geometry and all 44 other ladder cases are byte-exact, including the dense 48 049-id full-satisfaction regime) | container-internal table layout (libstdc++-family hash ordering resisted exact simulation — six permutations checked, none fits both w1 and w39b); documented rather than guessed | `docs/analysis/evidence/halogen-tools/draft-vocab/` (`sim-hashtable.mjs`, captures `w3-multirow`/`w39b-eff-bound-vocab`) |
| `niah` live vocabulary-overflow case (the scan law is now proven LIVE twice over — `ppl`'s junction with central `junk.bin` and the niah probe files; the matrix's *niah-side* fixture would still need an ids path embedded inside the manifest — not expressible portably under the matrix schema); field-3+ semantics; interior-blank-line verdict; `--max-tok`/sequence-bound messages | fixture-schema limitation + unprobed semantics | captures 164/171/173; probe sweep `vocab_probe*.sh` |
| Ids-scan corners: multi-violator ordering beyond the first offender, and the exact scan/message interplay on GPU-bearing hosts (trailing-partial-word equivalence is now WITNESSED for `ppl`: an 11-byte ids file `[7, 7] + 3 loose bytes` reaches the engine gate identically on both binaries — review probe 2026-12-29; the `niah` tail rides the same shared scan function) | remaining corners unprobed on already-asserted surfaces | probe sweep 2026-12-15; review probe 2026-12-29 (`.tmp/review-tools-0.22.3/probes`, case Q_tail11) |
| `ppl`/`niah` post-gate engine behaviour (`ppl: engine %s`, scoring lines, reference dumps, `PPL %.4f (mean NLL …)` prose) | needs a GPU and a real `.hgn` | "Engine gate and GPU dependence" |
| `paired` label propagation into rendered prose, multi-band segmentation, singular `problem` wording, JSON string escaping — the **non-finite score classes are retired** as of 2026-12-29: the port now implements the reference's plain-IEEE comparator (`d<0` better / `d>0` worse / else tied, NaN ties to input order), the unified printf-word cell formatter (C-style `inf`/`-inf`/`nan` renderings, signed rendering laws pinned by capture), JSON `null` for every non-finite field, informational-band interpolation and zero-count quartile suppression in both prose and JSON — 16/16 crafted divergence cases byte-identical across all three output channels | remaining corners are label/band machinery beyond the non-finite re-base | `docs/analysis/evidence/halogen-tools/paired-nonfinite/`; captures 70/143/150 |
| Environment-variable claims (`HALOGEN_*` engine internals) and the stripped-symbol/ABI table | carried over from the v0.18.21 REA analysis; not re-derived in this bump | "Environment variables", "Artifact identity" |

## Evidence

- **0.22.3 differential capture (primary, this bump):**
  `.tmp/drift-0.22.3/tools-new/` — `capture.sh` (harness-faithful runner:
  emptied environment plus PATH, per-case exit/stdout/stderr records),
  `cases.tsv`-equivalent case table inline, `runs/ref0223/` (188 reference
  invocations), `runs/port-new/` (the port under the same harness),
  `runs/ref0205/` + `drift-ref.diff` (baseline contrast), the parity check
  (`compare.sh ref0223 port-new`: 187/188 identical — its sole holdout, the
  deferred draft-vocab taxonomy case, was **retired** by the 2026-12-29
  re-base below), `vocab_probe.sh`/`vocab_probe2.sh` +
  `vocabprobe/` (the 2026-12-15 ids-vocabulary/ordering forensics that
  corrected both the port and this spec), `TRANSCRIPT-ref0223.md` (byte-level
  transcript of the ORIGINAL 174 cases; the 14 appended probe-parity cases
  are enumerated by the probe scripts), `runs/alt-alien-argv0/` (the
  literal-program-name probe), `gen_fixtures.rs` (forged-checkpoint +
  crafted-score generator), `strings-0.22.3.txt` (binary string inventory).
  **Caveat:** `.tmp/` is scratch and the orchestrator purges it at phase
  close; the durable replacements are (a) the verbatim constants embedded
  in this spec and in `crates/cc-halogen-tools/src/{lib,hgn}.rs` with
  byte-length/ golden-value unit tests, and (b) the committed fixtures in
  `crates/cc-halogen-tools/contract-fixtures/` (README.md: provenance,
  sizes, SHA-256s).
- **2026-12-29 wave-5 re-base (durable bundle):**
  [`evidence/halogen-tools/draft-vocab/`](../evidence/halogen-tools/draft-vocab/)
  — the probe-ladder manifest and generators (`dv5-manifest.tsv`,
  `mk-dv-probes5.mjs`, `probe-dv5.sh`, `diff-dv5.sh`, `screen-matrix.sh`,
  `audit-tokens.mjs`, `sim-hashtable.mjs`), the reference/subject capture
  summaries for all 46 ladder cases, the HGDVOC1 container decode notes
  against the shipped production asset (`draft-vocab.lists.shipped`,
  795 612 B) and the Ghidra anchor (REA analyse
  `ev_48d31313ce61288b949d02ad787b9ea0efa472bd356b8cfd78ebebe0ccb3e578`,
  handler decompile excerpt `dv-hot.c`).
  [`evidence/halogen-tools/paired-nonfinite/`](../evidence/halogen-tools/paired-nonfinite/)
  — the crafted ±inf/NaN arm generator (`mk-arms.rs`), the 16-case
  subject-vs-reference parity transcripts and the rendering-law notes
  (comparator semantics, cell formatter, JSON null policy, quartile
  suppression).
- `crates/cc-halogen-tools/contract-fixtures/README.md` — forged-HGN1,
  crafted-score and side-car fixture inventory.
- Historical (v0.18.21/v0.20.5 eras):
  [`evidence/halogen-tools/decompile/`](../evidence/halogen-tools/decompile/)
  (REA CLI + Ghidra 12.1.4: `main-FUN_01ecabf0.json`,
  `inspect-FUN_01eed5d0.json`, `verify-FUN_01ef0b40.json`,
  `checkpoint-loader-FUN_01eec4a0.json`,
  `threads-parser-FUN_01ef06d0.json`), `native-exports.json`,
  `elf-notes.json`, `overview-analyze.json`, `cli-probes.txt`,
  `binutils-elf-info.txt`, `binutils-strings.txt`.

### Method and limitations

- The 0.22.3 re-base is **black-box differential**, upgraded on
  2026-12-29 for `draft-vocab` only: the handler `FUN_0702bc30` was
  decompiled via REA/Ghidra 12.1.4 (snapshot-backed; see the wave-5
  evidence bundle) and every claimed law is nonetheless re-proved by the
  46-case probe ladder against the live reference. `[D]` marks elsewhere
  carry their v0.18.21/v0.20.5 provenance; everything re-probed on 0.22.3
  is `[RV]`.
- The capture harness mirrors `crates/cc-contract-tests` exactly (emptied
  child environment plus PATH, identical argv both sides), and the port's
  parity check uses the harness's own normalisation rules
  (`crates/cc-contract-tests/src/normalise.rs`) implicitly via
  `compare.sh` byte comparison (this binary's output needs no
  argv[0]/timestamp/path normalisation — literals only).
- Forged-checkpoint claims are bounded by the forged class: they prove the
  reference's accept/reject edges and renderings for the witnesses built,
  not the general format.
- GPU-dependent behaviour (`ppl`/`niah` engine execution) is out of scope
  and gated per plan §5; the gate refusal itself is in scope and pinned.
- The binary is stripped; function names (`FUN_*`) are Ghidra-derived from
  the historical analyses.
