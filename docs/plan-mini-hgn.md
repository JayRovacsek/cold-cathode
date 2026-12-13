# Plan: a mini HGN checkpoint (1–2B params) for dual-host validation

## Goal

Produce a small `.hgn` checkpoint that **both** the reference halogen-flash-server
binary and the cold-cathode port can load and generate from, so both servers can
run on one host on differing ports (e.g. reference on 8731, port on 11435) without
the 66 GiB weight set eating the machine. Target resident size: ~1–3 GiB.

## Constraints (why a foreign architecture fails)

1. **Converter boundary.** `Quat3rnion/bf16-to-hgn` accepts only complete
   Qwen3.8 Flash-Next weights: `Qwen4ExpForConditionalGeneration`,
   `model_type=qwen4_exp`, the fixed Flash-Next configuration, canonical tensor
   inventory and shapes. Any other architecture (Gemma, plain Qwen3, etc.) is
   rejected before output publication.
2. **Engine boundary.** The engine's forward pass is the `qwen4exp` architecture:
   48 layers alternating `self_attn`/`linear_attn` blocks, per-layer MoE
   (router + routed experts + shared expert), hyper-connection mixers,
   `embed_tokens`/`lm_head`. A foreign tensor set has no matching families, so
   there is nothing to run.
3. **The lever that remains:** the port's `model::load` derives every shape
   constant (hidden width, stream count, head counts, expert count, layer count)
   from the *entry dims* — "the same derivation the spec's §2 head-configuration
   resolution uses" (model.rs module docs). The mini fixtures
   (`model::mini_checkpoint`: 48 layers, hidden 4, vocab 6, 4 experts) prove the
   port runs a shrunk-dimension qwen4exp set. So the viable small model is a
   **mini qwen4exp**: the canonical tensor-name family with shrunk dimensions,
   not a different architecture.

## Approach

Synthesise a mini qwen4exp checkpoint. Seed values from a small Qwen checkpoint
where the families have a direct counterpart; fabricate the rest. Everything
BF16 first (every family already has a BF16 variant in the reference's dtype
set), quantisation deferred as an optional follow-up.

### Value sourcing map

| qwen4exp family | Source | Notes |
| --- | --- | --- |
| `embed_tokens.weight`, `lm_head.weight` | Qwen3-1.7B (or Qwen2.5-1.5B) safetensors | keep the 248 320 vocab so the stock tokenizer assets stay valid; slice/pad hidden to the chosen width |
| `layers.N.self_attn.*` (q/k/v/o, q_norm, k_norm) | source attention tensors, every 4th layer (3, 7, …, 47) | head counts derive from `q_proj.rows / 2 / head_dim` |
| `layers.N.linear_attn.*` (qkv, conv1d, z, a, b, out, norm) | derived from the source attention tensors of the same layer (reshape/split) or deterministic PRNG | no upstream counterpart; must satisfy each codec's k-group rules |
| `layers.N.mlp.experts.*` | replicate the source dense MLP into N small experts (e.g. 8 instead of 512) | router stays BF16; expert count from entry dims |
| `layers.N.mlp.shared_expert*`, mixers | near-identity / small PRNG init | hyper-connection mixers have no counterpart |
| MTP head, n-gram table | **omit** | engine detects the n-gram by scanning tensor names for `ngram_embedding` (spec §2 [D]), so absence is a supported flag state; MTP is disabled per request |

### Steps

1. **Inventory pin.** From `docs/analysis/evidence/` (and `model::load`'s
   required-name walk) pin the exact canonical tensor-name set for the mini
   file, including the per-layer alternation and the top-level entries.
2. **Dimension pick.** Start with 48 layers (mini-fixture precedent), hidden
   2048, 8 experts of width 768, head_dim 128, vocab 248 320. Estimated
   ~2.5B params → ~5 GiB BF16. Fallback rung: 12 layers → ~1.3B → ~2.6 GiB.
   A third rung (48 layers, hidden 1024) if the reference rejects 2048.
3. **Packer tool.** Add a small `cc-hgn-pack` step (or a `--pack` mode in
   cc-flash-serve): read the source safetensors, build the entry table +
   payloads in memory (reuse `model::mini_checkpoint`'s entry construction and
   `hgn.rs`'s 160-byte entry layout), write header + table + payloads to disk.
   The existing `write_hgn` is header-only (32 B, resident-gib fixture) and is
   not reusable as-is.
4. **Assets.** Copy `config.json` + flat `tokenizer/` from
   `peonist-ai/halogen-qwen3.8-flash-next` (already on the models volume) so
   serve_api's chat-template probe passes unchanged; no
   `HALOGEN_TEMPLATE_UNCHECKED` needed.
5. **Validation ladder** (each step gates the next):
   a. `cargo test` in the workspace (packer round-trip: pack → `hgn::load` →
      entries match).
   b. cold-cathode `all` mode on port 11435 with the mini file: prefill +
      streamed `T` lines + `D` line observed.
   c. reference binary on port 8731 with the same file: confirm it loads and
      generates. **This is the key unknown** (see risks).
   d. both servers concurrently; run the contract matrix
      (`tests/contract/matrix/`) against both, diffing responses.
6. **Memory budget check.** Two servers × ~2–5 GiB + runtime headroom fits
   well inside the host; confirm with `--resident-gib` on the packed file.

## Risks / open questions

- **Reference dimension tolerance.** The port derives dims from entries, but
  the reference's GPU kernels may bake in constants (head_dim 128, hidden
  2560, expert count 512). Step 5c probes this; if the reference rejects the
  mini file, the fallback is to keep the real dimensions for kernel-touched
  tensors and shrink only the expert count (66 GB → ~10 GB), or accept
  port-only validation.
- **Header identity.** The real file carries identity `qwen3.8-flash-next-v2`
  and version 2; the packer must match the reference's expected header exactly
  (hgn.rs pins the confirmed layout).
- **`generation_config.json`** ships with the assets; its end-of-turn ids must
  match the tokenizer (they do, being stock assets).
- **Quantisation** (q4c/ht/i4r for the shrunk families) is explicitly out of
  scope for v1 — BF16 everywhere keeps the packer simple and still lands in
  the size budget.

## Deliverables

- `cc-hgn-pack` (mode or crate) + unit tests (round-trip, entry validation).
- `mini-qwen4exp.hgn` + assets directory on the models volume.
- Contract-matrix run diffing reference vs port on the mini checkpoint.
