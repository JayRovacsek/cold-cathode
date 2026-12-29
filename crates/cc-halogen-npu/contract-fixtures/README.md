# cc-halogen-npu contract fixtures

Checkpoint-directory fixtures for the `halogen-npu` contract matrix
(`tests/contract/matrix/halogen-npu.toml`), referenced through the harness's
`@repo/<path>` token. Unlike the `@tmp/<name>` tokens (which the harness does
not create), everything here is committed and present at test time, so the
cases are **live** — the reference and the subject are byte-compared on the
same expanded path.

Every fixture's class was captured from the v0.22.3 reference under the xrt-stub
on 2026-12-29; the transcripts live in
`docs/analysis/evidence/halogen-npu/convert-argv/live-probes/transcripts.txt`
(the `s*`/`fam-*`/`b-*` probes) and the governing derivation in
`docs/analysis/evidence/halogen-npu/convert-argv/derivation.md`.

| Fixture | `config.json` | Contract class it pins |
|---|---|---|
| `lfm3-minimal/` | `{"model_type": "lfm3"}` | LFM3-marker predicate passes (`FUN_00252210`); stage-1 refusal `…/config.json: not an LFM3 text config` on the plain, `--form qad` and convert-qad roads alike (probes `s5`/`s6`/`s6b`) |
| `qwen3-dense/` | `{"model_type": "qwen3_dense"}` | family echo `is a qwen3_dense checkpoint (model_type qwen3_dense); …tail…` (probe `fam-qwen3-dense`) |
| `qwen35-hybrid/` | `{"model_type": "qwen35_hybrid"}` | same family class, second token (probe `fam-qwen35-hybrid`) |
| `empty-obj/` | `{}` | `is a unknown checkpoint (model_type unknown); …tail…` (probe `fam-empty-obj`) |
| `junk-config/` | `not json at all` | `…/config.json is not valid JSON` — **no tail** (probes `fam-junk`, `b-convert-junk`) |
| `empty-config/` | *(empty file)* | same not-valid-JSON class (probe `b-empty-file`) |
| `bool-model-type/` | `{"model_type": true}` | non-string scalar renders as the **empty** token: `is a  checkpoint (model_type )` (probes `b-bool-true`, `b-null`, `b-mt-array`, `b-mt-obj`) |
| `number-model-type/` | `{"model_type": 5}` | number echoes its source text: `is a 5 checkpoint (model_type 5)` (probe `fam-wrong-type`) |
| `flux2-class-name/` | *(no `config.json`)* `model_index.json` = `{"_class_name": "Flux2KleinPipeline"}` | Flux2-Klein dispatch: bare probe prints the family banner (stdout, exit 0); a clean convert walk runs the transformer ladder → `cannot open …/transformer/config.json` (review-attested probes `f2-probe-banner`, `f2-transformer-ladder`) |
| `flux2-tf-empty-obj/` | marker + `transformer/config.json` = `{}` | the ladder's shape gate refuses ANY parsable transformer config on this host: `… is not FLUX.2-klein-4B's transformer shape (…)` exit 2 (documented approximation — witness `{}` ≡ `5`; attested `f2-transformer-ladder`) |
| `flux2-tf-junk/` | marker + `transformer/config.json` = `not json` | the ladder reuses the inspection taxonomy against the transformer path: `…/transformer/config.json is not valid JSON` exit 2 (attested `f2-transformer-ladder`) |
| `flux2-near-miss/` | `model_index.json` with a LOWER-CASE class name | the sniffer string is exact/case-sensitive — the near-miss falls through to the plain inspection (`holds no config.json …`, exit 2), pinning that the banner road needs the exact token (attested `f2-probe-nearmiss`) |

The fixtures are inert text; no weights, no XRT involvement. Deeper LFM3
gates (shape signatures, GGUF census) sit past these classes and remain
deferred — see the spec's residual list.

## Bytes manifest (F1 doctrine — the manifest must match the bytes)

Captured 2026-12-29 (`sha256sum` over every fixture file; re-verify after any
edit — a drifted hash means the matrix stopped proving what this table says):

```
6fc43f35fbafaad78cb0b5c28b405645355c782f0f7453474387a188c93d7ca9  bool-model-type/config.json
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  empty-config/config.json
ca3d163bab055381827226140568f3bef7eaac187cebd76878e0b63e9e442356  empty-obj/config.json
d76db232675d1ba24e9626517a8b1460ccc79987f2db52188e2c0545a90706cf  flux2-class-name/model_index.json
b17d024954e6ffc68a6573dbcb5c57293f54a82d3dd73848acc360460c87de65  flux2-near-miss/model_index.json
d76db232675d1ba24e9626517a8b1460ccc79987f2db52188e2c0545a90706cf  flux2-tf-empty-obj/model_index.json
44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a  flux2-tf-empty-obj/transformer/config.json
d76db232675d1ba24e9626517a8b1460ccc79987f2db52188e2c0545a90706cf  flux2-tf-junk/model_index.json
7ccfa1fbf3940e6f0c0375d87c0f9235a50514e14cb427bdfaf5077987b26ccf  flux2-tf-junk/transformer/config.json
3ab6125109202d26ac7aa4704fd0380032a1c42c112bfd135a5f07bb578856b2  junk-config/config.json
f927324a7aee5452c4ecafdf4b2d7ac6be4e38ded5c83da61352c62760dc2682  lfm3-minimal/config.json
b9eabedfdc59e7a4a916c22e2e1b2f8ffcd0e1e31abf12eb823c7b9b5e95117c  number-model-type/config.json
9a6af8dbe95e414e973b7c09bc1d3730306b4c4c6d6e861da3143075294e73ae  qwen3-dense/config.json
5e598bf4d8339a05441ca7204a198c77d3fb59e3fed0f92517ac423b796db891  qwen35-hybrid/config.json
```
