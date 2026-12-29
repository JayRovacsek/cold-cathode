# Evidence — halogen-npu convert/probe argv contract (v0.22.3)

Derived 2026-12-29 with REA + Ghidra 12.1.4 against the frozen v0.22.3 reference
(SHA-256 `98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f`).
Retires the spec's "Divergent shapes" deferred depth (interleaved `--`-words among
the convert positional slots) and re-bases the checkpoint-inspection error taxonomy
on decompile + live-probe forensics.

**Read `derivation.md` first** — the reconstructed algorithm, evidence anchors, error
taxonomy and reproduction steps.

| Path | Nature |
|---|---|
| `derivation.md` | the contract write-up (load-bearing conclusions + anchors) |
| `func-FUN_00299ba0` | REA canonical evidence bundle (JSON), probe/convert handler — the walker |
| `func-FUN_00252210` | REA bundle — LFM3-marker predicate (`config.json` → `model_type == "lfm3"`) |
| `func-FUN_00252480` | REA bundle — Flux2-Klein sniffer (`model_index.json` → `_class_name`) |
| `func-FUN_0027e640` | REA bundle — qad/LFM3 pipeline prober (deterministic stub-host error tree) |
| `excerpt/*.c` | unpacked Ghidra pseudocode of the four (decompiler output ≠ original source) |
| `live-probes/transcripts.txt` | 33 lane-session reference executions under the xrt-stub (args/exit/stderr/fixtures), plus a review-time attestation appendix (2026-12-29, 15 blocks) closing the `b-dup-keys`/`b-mt-array`/`b-mt-obj` citation gaps and witnessing the Flux2-Klein dispatch surface (`f2-*`) |

The `func-*` files are byte-complete REA envelopes as written by
`rea function … --evidence_output` (no extension — the tool's native naming).
Analysis-profile digest on every bundle: `ae80ece8c83379eddabbdf379bbffca5da84c7df7fa7c159f45fa810468f85d9`.

Related (outside this directory, untouched by this lane):
[`../../specs/halogen-npu.md`](../../../analysis/specs/halogen-npu.md) — the frozen
contract this derivation feeds; [`../decompile/`](../decompile/) — the v0.18.21-era
export (superseded for the walker by the bundles here, kept for lineage).
