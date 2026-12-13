# Objectives: features added between halogen v0.20.5 and v0.22.3

Provenance: reverse-engineering diff between the v0.20.5 nix store output and
the v0.22.3 release artefacts. Method: binutils only (`strings`/`readelf`/
`nm`/`file`; the decompiler providers are unconfigured in this environment,
and REA deep analysis was ruled out by the task) plus plain diffs for the
wrapper, entrypoint, healthcheck and the Python tool tree — the same fallback
method `objectives-v0.20.5.md` documents. **Important substitution:** the
canonical v0.22.3 nix store output
(`/nix/store/9xgndj9a1z3q036jvf9diamqy7wdp1g1-…`) was reachable only twice
early in the run and then vanished (a `.lock` for it persisted; sibling outputs
stayed readable — see `PROVENANCE.md`). The NEW side is therefore the shipped
docker image 0.22.3 (stable store tar), anchored to the upstream git tag
v0.22.3 (`e0e3eb03`): every Python module the image ships that also exists in
the tag is byte-identical, and the stable v0.22.2 nix package (MID) matches the
early observation of the 0.22.3 package layout. `wrapper.diff` consequently
diffs the 0.20.5 vs **0.22.2** nix wrappers (substitute pair, labelled in the
file); the image's equivalent exports are captured verbatim in
`wrapper-image-env-0.22.3.txt`. Raw evidence lives in
[`evidence/version-diff-0.20.5-0.22.3/`](evidence/version-diff-0.20.5-0.22.3/);
file names cited below refer to that directory. Objective numbering continues
the 0.18.21→0.20.5 series (that document ends at O38). The upstream
`CHANGELOG.md` (vendored as `changelog-v0.22.3.md`, fetch-verified at
raw.githubusercontent.com) was used only for corroboration; every objective
below has store/image evidence.

Scope corrections (verified, NOT new in 0.22.3 — do not re-implement):

- Most of what looks new in the launcher's `FE_ONLY_FLAGS` block already
  existed at 0.20.5: a set-difference of the two blocks shows only
  `HALOGEN_RECORD_IDS` and `HALOGEN_THINK_PRESENCE_PENALTY` were added
  (`RECORD_DAYS/DIR/GIB/TEXT`, `TEMPLATE_CHECK/UNCHECKED`,
  `THINKING_ANSWER_ROOM`, `TOOL_DEFER`, `STRICT_TOOLS`, `TOKENIZE_REUSE`,
  `TOP_K/TOP_P`, `CHAT_TEMPLATE`, `CACHE_LEAD`, `RENDER_ONCE`, … are all
  old). Evidence: `entrypoint.diff` (FE_ONLY blocks), old copy at
  `libexec/halogen-entrypoint.sh` L1024–1036.
- The WEIGHTS_LOCK/memlock advisory, the vision-tower plumbing
  (`HALOGEN_VISION_TOWER`, 14 occurrences on both sides), `--resident-gib`
  probing, the `_hg_flash_serve` override, NGRAM_TABLE handling, the
  `xrt.sha256` check hook, GGUF disk-cache keying, `HALOGEN_KV8`,
  `HALOGEN_API_KEY_FILE` and `HALOGEN_MODEL_NAME_CHECK` all pre-date 0.22.3.
  Evidence: `entrypoint.diff` (counts identical or additive-only).
- The NPU shim routes (`add_api_route` trio for messages/count_tokens/
  responses), the agent-guard module, render-once, native tokenisation,
  `ignore_eos`, `tool_choice:none` masking and the whole O9–O31 set were
  delivered by the 0.20.5 bump; `routes-old.txt` already contains the shim
  routes and the only route-level addition through 0.22.3 is
  `@app.post("/apply-template")`. Evidence: `routes-old.txt` vs
  `routes-new.txt`; `objectives-v0.20.5.md` §2–3.
- `opt/halogen/draft-vocab.lists` is byte-identical between the two packages.
  Evidence: `tree-compare.txt` ("CONTENT IDENTICAL").

Out of port scope: the engine-internal numeric and tuning clusters — the
`HALOGEN_DN_*`, `HALOGEN_ATTN_*`, `HALOGEN_HC_*`, `HALOGEN_CONC_*` internals,
`HALOGEN_ENCODE_*` pipeline knobs, `HALOGEN_DENSE_LQ4R/VQ4` quant formats,
GEMM retuning inside the tune plans, and the qwen4a3/dense27 kernel geometries
— are engine-internal and excluded; only their API/CLI-visible plumbing is
listed. The base-image/runtime differences (image: Ubuntu + python3.12 + ROCm SDK in
`/usr/local/lib/python3.12/site-packages`; nix package: python3.14 env) are
packaging, not feature work.

## 1. Launcher (`libexec/halogen-entrypoint.sh` → `cc-launcher`)

> The 0.20.5 launcher was single-engine: it hard-coded one `flash_serve` path
> and knew no engine selection (`engine_for_checkpoint` absent, grep count 0).
> 0.22.x turns it into a multi-engine dispatcher. This is the bulk of the Rust
> work in this jump. *(inference from `entrypoint.diff`; the old file's
> hard-coded execs are at its L1046, 1844, 1893, 1984)*

- [ ] **O39 — Checkpoint-header engine dispatch (`engine_for_checkpoint`).**
      Sniff the `HGN1` magic and read the model id from the checkpoint header
      (`dd bs=1 skip=40 count=64`); map id/basename/GGUF to a geometry in
      `{flash_next, dense27, qwen4a3}`; refuse companion files
      (`…-ngram/-mtp/-vision/-drafter`) unless `ENGINE_COMPANION_OK=1`; refuse
      halogen 0.1.x-format 27B files by name; refuse ids no engine serves;
      fall back to filename patterns (`qwen38-27b-*.hgn`,
      `qwen4-35b-a3b-*.hgn`) when the header carries no id. Evidence:
      `entrypoint.diff`; NEW file L85–174.
- [ ] **O40 — `HALOGEN_IMAGE_ENGINES` membership and refusal UX.** When the
      var is set, a chosen geometry outside it is refused ("needs the $geom
      engine, which this image does not carry"); when unset, the launcher is a
      single-engine build honouring `HALOGEN_IMAGE_GEOM` (nix default
      `flash_next qwen4a3` in the wrapper; image default adds `dense27`).
      Per-geometry `NGRAM_TABLE_NAME` and injected `HALOGEN_MODEL_ID`
      defaults (`halogen-qwen3.8-27b`, `halogen-qwen4-35b-a3b`). Evidence:
      `entrypoint.diff` L95–174; `wrapper.diff` (+`HALOGEN_IMAGE_ENGINES`
      export); `wrapper-image-env-0.22.3.txt`.
- [ ] **O41 — Per-engine binary/tools selection.** `ENGINE_BIN` /
      `ENGINE_TOOLS` become `/usr/local/bin/flash_serve[-<geom>]` and
      `halogen-tools[-<geom>]`; exec sites use
      `${_hg_flash_serve:-$ENGINE_BIN}`; `HALOGEN_TOOLS_BIN` is exported for
      the convert/ppl paths (old code hard-coded one `halogen-tools` at its
      L1984). New binaries confirmed on the NEW side:
      `flash_serve-qwen4a3`, `halogen-tools-qwen4a3`,
      `flash_serve-dense27`, `halogen-tools-dense27` (image layout; whether
      the 0.22.3 *nix* package carries the dense27 pair is UNVERIFIED — the
      stable 0.22.2 nix package does not). Evidence: `entrypoint.diff`;
      `bins-info.txt`; `tree-compare.txt`; `PROVENANCE.md`.
- [ ] **O42 — Concurrency-mode autopilot.** `conc_mode_auto` decides
      `HALOGEN_CONC_MODE=1|0` with a named reason: drafting overrides
      (`HALOGEN_HT_TG_DEC`/`HALOGEN_TICK_TG` ≠ 1), `HALOGEN_MTP=0`, a
      non-current-format checkpoint (GGUF, `qwen38-flash-next-w4b.hgn`), or a
      geometry the mode "has not been measured on" (dense27); `conc_mode_check`
      refuses `CONC_MODE=1` with a two-line explanation. (Changelog: mode
      default-on in 0.20.7.) Evidence: `entrypoint.diff` L775–800;
      `changelog-v0.22.3.md` §0.20.6–0.20.7.
- [ ] **O43 — Geometry-aware memory ledger.** Lookup-table reserve announced
      per geometry (19.1 GiB qwen4a3 vs 47.7 GiB flash_next; ~19 vs ~48 GiB in
      the download notice), dense27 vision tower 0.86 vs 0.84 GiB adjustment,
      qwen4a3 weights floor line at 19 GiB. Evidence: `entrypoint.diff`
      L289–338, L733–760.
- [ ] **O44 — Adapter subsystem (launcher side).** Scan
      `$(dirname $HALOGEN_CHECKPOINT)/adapters`; serve on Qwen3.8-27B only
      (named refusal otherwise); adapters + `HALOGEN_CONC_MODE=1` are mutual
      exclusions with an explicit remedy; convert via the tools binary
      (`--cache … --max 8 --json`) into `HALOGEN_ADAPTERS`/`HALOGEN_ADAPTERS_INFO`
      with a `/tmp/halogen-adapters` fallback and a one-line loaded/refused
      summary; scan failure degrades to "starting without adapters". Evidence:
      `entrypoint.diff` L893–939; `py-diff-serve_api.txt` (`adapters_json`).
- [ ] **O45 — Download-planning growth.** Resumable lookup-table fetch with a
      GiB-size announcement, per-geometry table names, companion fetching
      (`companions_missing`, vision-tower files beside the checkpoint), and
      `HALOGEN_DOWNLOAD` count growth 37→49. Evidence: `entrypoint.diff`
      L499, L733–760.
- [ ] **O46 — Per-geometry baked tune plans.** `dense27-tune.plan` and
      `qwen4a3-tune.plan` selected by geometry (flash keeps
      `flash-tune.plan`, itself retuned); env override preserved. Evidence:
      `entrypoint.diff` L675–680; `data-assets-new.txt`; `tree-compare.txt`.
- [ ] **O47 — Qwen4-35B-A3B default sampling.** When the geometry is qwen4a3
      and the request sends no `temperature`, the launcher injects
      `HALOGEN_TEMPERATURE=1.0` (card settings: top_p 0.95, top_k 20) and
      prints the one-line announcement; `HALOGEN_TEMPERATURE=0` restores
      greedy as the server default. (Changelog 0.22.3.) Evidence:
      `entrypoint.diff` L850–880; `changelog-v0.22.3.md` §0.22.3.
- [ ] **O48 — New engine probe flags.** `--ctx-info` and `--delta-check`
      invocations added to the launcher's engine prober (both grep-count 0 at
      0.20.5); `--resident-gib` pre-exists. These are CLI-visible engine
      contracts cc-launcher must reproduce or consume. Evidence:
      `entrypoint.diff` L179, L968; old-copy greps recorded in analysis log.
- [ ] **O49 — Wrapper export deltas.** `HALOGEN_IMAGE_ENGINES` (new),
      `HALOGEN_IMAGE_GEOM` (image Env, empty default), four added `export PATH`
      lines, python env 3.14.8→3.14.10, `HALOGEN_IMAGE_VERSION` bump; the
      substitute-pair caveat applies. Evidence: `wrapper.diff`;
      `wrapper-mid-0.22.2.txt`; `wrapper-image-env-0.22.3.txt`.
- [ ] **O50 — healthcheck goes python-free.** `bin/halogen-healthcheck` (which
      the 0.18→0.20 run recorded as byte-identical) now differs: the
      `/health` probe is a pure-bash `/dev/tcp` read with a 2xx status check,
      replacing the `python3 -c urllib` snippet; shebang generalised to
      `/bin/bash`. Evidence: `healthcheck.diff`.

### KEY UNKNOWN — does the qwen4a3 engine family need a Rust port at all?

Upstream ships each engine family as a **separate prebuilt binary**
(`flash_serve-qwen4a3`, 130 MB; plus `flash_serve-dense27`, 133 MB, image-only)
and the public repo contains **no engine source** (only docs, deploy scripts and
bench tools — the tag tree has no `flash_serve.cpp`; the binary's embedded
build paths `/src/halogen/src/…` point at a private build). Under the reuse-
as-data rule (R4), the launcher's `engine_for_checkpoint` dispatch plus the
vendored per-family binaries would suffice: cc-launcher would grow O39–O50
(dispatch, membership, ledger, probing) and keep consuming upstream engines as
data. But cold-cathode's port currently keeps upstream bin names for a
**single** engine; a second/third family forces a naming/dispatch-parity
decision (vendor `flash_serve-<geom>` verbatim vs re-map names), and the
dense27-in-image-but-not-obviously-in-package discrepancy (O41) is unresolved
until the 0.22.3 nix output is observable again. **Recommendation (inference):**
treat engine families as R4 data, port only the dispatch layer, and record the
naming policy as an explicit decision rather than an accident. Evidence:
`bins-info.txt`; `tree-compare.txt`; `PROVENANCE.md`; repo tree survey in
analysis log.

## 2. API front-end (`serve_api.py` → `cc-flash-serve` / contract surface)

> **Status:** satisfied by the vendored 0.22.3 package — plan R4 reuses the
> Python front-end as data, so these need no Rust port work; the bump already
> delivered them. (+884/−88 lines in `serve_api.py` alone.)

- [ ] **O51 — `/apply-template` endpoint.** The only new HTTP route in the
      jump (chat-template application/inspection; pairs with the
      `template_format*`/`view_markers` defs and `HALOGEN_TEMPLATE_CHECK`
      plumbing that pre-dates this jump). Evidence: `routes-new.txt`;
      `py-diff-serve_api.txt` L8479.
- [ ] **O52 — `web_search` server tool.** A ~15-def suite (`ws_config`,
      `ws_search`, `ws_host_ok` allow/block lists, `ws_map_tools`,
      `ws_encode/decode`, result-block rendering,
      `messages_server_tool_refusal`): `HALOGEN_WEB_SEARCH_URL` points at the
      operator's SearXNG; queries go only there; a messages request whose only
      tool is `web_search` gets a 400 naming the limitation when the URL is
      unset. Purely Python-side — the launcher never sees the var
      (grep 0 in both entrypoints). Evidence: `defs-added.txt`;
      `py-diff-serve_api.txt`; `changelog-v0.22.3.md` §0.21.0 (#270).
- [ ] **O53 — Per-key tenancy.** `api_key_match`, `tenant_of/owns/conflicts/
      name`: with ≥2 API keys, prompt-cache entries, kept replies, disk cache
      records and `/halogen/handles` names are separated per key;
      `HALOGEN_COMPOSABLE_CONTEXT=1` is refused at start and the NPU's LFM3
      prefix store is disabled (both are cross-request shared state).
      Evidence: `defs-added.txt`; `entrypoint.diff` (`COMPOSABLE_CONTEXT` ×3,
      old ×0); `changelog-v0.22.3.md` §0.21.0.
- [ ] **O54 — Template/render rework.** `template_format`/`template_format_setup`,
      `_fmt_ws`, `view_markers`, `tokenizer_dir`, `model_echo`,
      `_closes_empty_block`, `_ws_block_events`; `_tc_decoded` gains a
      `fmt=QWEN3_FORMAT` parameter (template-aware tool-call decoding — the
      only removed def in the jump is its old signature). Evidence:
      `defs-added.txt`, `defs-removed.txt`; `py-diff-serve_api.txt`.
- [ ] **O55 — Turn-ending usage details.** `end_of_turn_in_answer` appears in
      the new front-end (old: 0 occurrences) alongside the pre-existing
      `end_of_turn_in_reasoning`; plus `thinking_off_kw` and the guard
      `ctl`-threading change in `agent_guard.py` (think-close counting so a
      closed think block is not re-opened). Evidence: grep counts recorded in
      analysis log; `py-diff-agent_guard.txt`;
      `changelog-v0.22.3.md` §0.21.0 (#275/#276).
- [ ] **O56 — Speech seed validation (#271).** `speech_seed`: a digit-string
      seed is read as its number, anything else refused with
      "seed: an integer from 0 to 9223372036854775807"; `SEED_MAX` bound.
      Evidence: `py-diff-npu_api.txt` (+12/−4).
- [ ] **O57 — Request-records growth.** `request_records.py` +186/−12 (record
      ids feed `halogen quant --records`; `HALOGEN_RECORD_IDS` is one of the
      two new FE_ONLY entries). Evidence: `py-diffstat.txt`;
      `py-diff-request_records.txt`; `entrypoint.diff` (FE_ONLY set-diff).

## 3. NPU surface (`npu_api.py` / `npu_sets.py` / `models.txt` / `halogen-npu`)

> **Status:** satisfied by the vendored 0.22.3 package — R4 reuse; the bump
> already delivered them. `halogen-npu` itself barely moved (4,074,889 →
> 4,072,928 bytes; identical env-count 115/115).

- [ ] **O58 — LFM3-1.7B `:qad` format.** New `lfm3-1.7b-qad` models.txt record
      with nine device files (Notice/consts/devices.hnpm/u0–u7.elf, hashed);
      `halogen-npu convert … --form qad` and the revised `probe`/`convert`
      usage lines ("the :qad form reads Liquid's QAD-Q4_0 GGUF …"); served as
      `LFM3-1.7B-qad` from `HALOGEN_NPU_MODELS=/models/LFM3-1.7B:qad`
      (changelog 0.20.6). Evidence: `models.diff`;
      `strings-new-only-halogen-npu.txt`; `newenvs-halogen-npu.txt`.
- [ ] **O59 — Reproducible revision pins.** `halogen-spotter-0.6b` and
      `ovisocr3` records gain concrete `revision=` hashes (both were empty at
      0.20.5), making NPU downloads verifiable. Evidence: `models.diff`
      (+14/−2 total).

## 4. Tools (`halogen-tools` → `cc-halogen-tools`, and the new in-image kit)

- [ ] **O60 — `halogen-tools` surface growth.** The binary tripled in size
      (35,564,129 → 120,653,640 bytes; *inference:* a fatter build — likely
      embedded GPU code/runtime — not verifiable from a stripped binary with no
      build-id note) and gained a calibration CLI family: `calibrate`,
      `head-calibrate`, `head-file`, `head-rounds` with `--corpus`,
      `--hessians`, `--moe-dump/--moe-layers`, `--rounds-sampled`,
      `--with-table`, `--base`, `--file-hash`, `--vocab-id`, `--kind` tokens
      (the new-side `--help` could not run: NixOS stub-ld rejection of
      generic-linux-linked binaries — recorded, not retried; the old side ran
      and is the baseline). Evidence: `bins-info.txt`;
      `cli-tokens-added-halogen-tools.txt`; `strings-new-only-halogen-tools.txt`
      (+921 KB); `help-halogen-tools-old.txt`; `help-halogen-tools-new.txt`.
- [ ] **O61 — New helper modules.** `ht_hgn_ref.py` (HGN reference
      structures) and `lora_to_hgn.py` (LoRA→HGN conversion) are new files in
      the tools tree; `npu_sets.py`, `tool_parse.py`, `guard_bridge.py`,
      `npu_guard_stream.py`, `halogen_tools.py` are byte-identical. Evidence:
      `tree-compare.txt`; `py-diffstat.txt`.
- [ ] **O62 — The in-image `halogen` front door (new binary family).**
      `opt/halogen/bin/halogen` (static, 1.4 MB) plus `halogen-encode` and
      `halogen-kit`, and a 240-byte `tiny-agents` shim: verb set
      `serve|quant|calibrate|tune|verify|card|profile|version|help` with a
      documented exit-code contract (0 done, 1 error, 2 usage, 3 refused,
      4 not measured); `halogen-kit` exposes `quant/calibrate/profile/verify/
      card/front-door` and states it runs no model itself. Decision needed:
      consume as R4 data or re-expose through cc-tools. (Changelog 0.22.1:
      "halogen runs inside the image".) Evidence: `help-halogen-new.txt`;
      `help-halogen-kit-new.txt`; `data-assets-new.txt`; `bins-info.txt`.
- [ ] **O63 — Per-family tools binaries.** `halogen-tools-qwen4a3` /
      `halogen-tools-dense27` ship alongside the base tools and are selected
      through `HALOGEN_TOOLS_BIN` by the launcher dispatch (O41); their
      strings mirror the base set with family-specific additions (75 CLI-token
      lines recorded for the qwen4a3 pair). Evidence: `bins-info.txt`;
      `entrypoint.diff`; `cli-tokens-halogen-tools-qwen4a3.txt`.

## 5. Python front-end / data assets (deliver-via-bump items)

- [ ] **O64 — Retuned and new GEMM tune plans.** `flash-tune.plan` changed
      (retuned per release), `dense27-tune.plan` and `qwen4a3-tune.plan` are
      new; `draft-vocab.lists` identical. Engine-internal numerics stay out of
      scope; the launcher just picks the file (O46). Evidence:
      `tree-compare.txt`; `data-assets-new.txt`.
- [ ] **O65 — Bundled XRT metadata.** `opt/halogen/npu/xrt.sha256` and
      `xrt.version` are new at these paths in the image (the 0.20.5-era note
      "the vendored package does not ship /opt/xilinx/xrt — implement the
      host-mount fallback" may now be partly obsolete; the stable 0.22.2 nix
      package listing did not show them either — UNVERIFIED for the 0.22.3
      nix package). Evidence: `tree-compare.txt`; `data-assets-new.txt`;
      `PROVENANCE.md`.
- [ ] **O66 — Quant stock maps.** `opt/halogen/quant/stock-map.json` and
      `qwen4a3-stock-map.json` are new (published-checkpoint tensor maps the
      `halogen quant` flow calibrates against). Evidence: `data-assets-new.txt`.
- [ ] **O67 — Kit verification tasks.** `opt/halogen/kit/verify_tasks.json`
      is new (the measured cells behind `halogen verify` / quality cards).
      Evidence: `data-assets-new.txt`.

## Excluded as out of scope (recorded for completeness)

- Engine-internal env growth: of 200 added env-var strings, the great majority
  are tuning/numeric internals (`HALOGEN_DN_*`, `HALOGEN_ATTN_*`,
  `HALOGEN_HC_*`, `HALOGEN_CONC_*` internals beyond the autopilot switch,
  `HALOGEN_ENCODE_*`, `HALOGEN_DENSE_LQ4R/VQ4`, `HALOGEN_DECODE_PREFETCH_NEXT`,
  `HALOGEN_DELTA_PIN_HOLES`, `HALOGEN_GPU_IDLE_TIMER*` …). Visible plumbing
  only is listed above. Evidence: `envs-added.txt` (0 removals),
  `newenvs-*.txt`.
- Runtime/layout differences between the docker image and the nix package
  (python3.12 vs 3.14 env, `/usr/local/bin` vs store `bin`, ROCm SDK paths,
  image `Env` defaults like `HALOGEN_ARCH=gfx1151`, `HALOGEN_PROMPT_CACHE=2`):
  packaging concerns. Evidence: `wrapper-image-env-0.22.3.txt`; `PROVENANCE.md`.
- Identification caveat: the big engine ELFs carry **no GNU build-id note**
  (only `.note.ABI-tag`) and are stripped (`nm` = 0 symbols), as in the
  0.18→0.20 run; sha256+size in `bins-info.txt` is the identity record.
- `halogen-npu` internals (LFM3 long-prompt speedups etc.) — unchanged enough
  to skip; the qad/usage deltas are captured in O58.
