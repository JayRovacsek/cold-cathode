# Objectives: features added between halogen v0.22.3 and v0.26.0

Provenance: pinned source-level analysis between upstream git tags **v0.22.3** (`e0e3eb03`) and
**v0.26.0** (`7eb2e888`, annotated tag `f58e6b22`, stamped 2026-12-29T02:35:04Z, UNSIGNED;
release date of record 2026-12-28). Method mirrors `objectives-v0.22.3.md` but runs one tier
BACK in the toolchain: fresh shallow clones of both tags, plain diffs, grep/md5 censuses — no
binaries exist at tag level to interrogate. Raw evidence lives in
[`evidence/version-diff-0.22.3-0.26.0/`](evidence/version-diff-0.22.3-0.26.0/); file names cited
below refer to that directory. Objective numbering continues the series: this document starts at
**O68** (the 0.20.5→0.22.3 document ends at O67). The upstream `CHANGELOG.md` (whole file vendored
locally; window slice as `changelog-0.22.4-to-0.26.0.md`, +181 lines) was used for corroboration
only; every objective cites a tag-tree artefact. Binary-level checks (strings/env/CLI/routes byte
diffs) are **PENDING-ROUND-2** with reserved filenames (`ROUND2-SLOTS.md`); objectives needing
decompiler depth are marked `deferred-to-rea` now that Ghidra provisioning is under way with the
REA MCP. Environment constraints honoured: no GPU, no checkpoints, shipped ELFs unrunnable here
(rc 127 wall), tag-tree reading is the sanctioned round-1 method.

Scope corrections (verified against the tags — NOT new in this window; do not re-implement):

- **SR-1 — Qwen4-35B-A3B card-settings sampling (0.22.3 feature) is real, but its LAUNCHER home
  is new.** Tag v0.22.3's `deploy/entrypoint.sh` contains NO `model_sampling_defaults` (grep
  zero); the feature shipped via the Python front-end only, and the previous round's
  `entrypoint.diff` L572 evidence came from the SHIPPED IMAGE entrypoint, whose packager revision
  `e1a9453a7f11` ≠ tag commit `e0e3eb03` (last-round PROVENANCE). At 0.26.0 the tag itself
  hoists it launcher-side (see O74), so the port's reading ("tag canonical for launcher logic")
  becomes TRUE by convergence rather than luck. Evidence: this round's tree-compare audit;
  `fe-source-status.txt` cross-reference.
- **SR-2 — `HALOGEN_THINK_PRESENCE_PENALTY` pre-dates the window as a FE flag but joins
  `FE_ONLY_FLAGS` THIS window**: the v0.22.3 tag's FE list lacks it (last round's set-difference
  called its arrival imminent; it lands now, alongside three genuine newcomers
  `HALOGEN_REPLY_IDS`, `HALOGEN_CORS_ALLOW_{ORIGINS,HEADERS}` and `HALOGEN_NGRAM_PREWARM`).
  Beware reading its 0.26.0 announcement line as novel FEATURE work — the drop-on-non-qwen4a3
  NOTICE (refusal B, L936) is the only launcher-side behaviour.
- **SR-3 — Vision-tower plumbing is old; enabling it for qwen4a3 is new.** `HALOGEN_VISION_TOWER`
  and the tower file pre-date the baseline (0.22.2); what CHANGED is the DELETION of the
  "text-only, tower not converted yet" refusal inside `check_vision`. Same for most of the
  `conc_mode_*`, `kv_rates` (constants untouched — the function merely MOVED above
  `arena_fits_q4`), download machinery, `_hg_*` override seams, GGUF disk-cache keying and the
  `HALOGEN_KV8` maths. Evidence: `entrypoint.diff` hunks; `docs-qwen4-35b-a3b.diff` (vision row
  unchanged in the file table).
- **SR-4 — The docs footprint collapses to version strings.** Of 25 changed files, TEN are
  tag-swaps/navigation only (`minor-docs-diffs.patch`), including all deploy/host and workflow
  files; semantic doc deltas concentrate in FLAGS/configuration/qwen4/gguf/api/token-budgets
  (stored as individual diffs). In-repo bench assets are byte-identical across the whole jump
  (`tools/bench-serving.py`, `halogen-bench.py`, `eval-prompts.json` — md5 match against BOTH
  last round's image-extracted copies AND this round's two tags). One genuinely new doc:
  `docs/loom.md` (+183, snapshotted verbatim).
- **SR-5 — No route-level change is provable FROM THE TAGS at all**: neither tree ships
  `serve_api.py`. Six window routes (audio/images/3D family) plus `/slots`,`/metrics`,`/health`
  field changes are established from CHANGELOG+docs (`fe-source-status.txt`) and stay
  PENDING-ROUND-2 byte confirmation. The previous round's discipline applies doubly: the flashy
  FE surface must not be assumed from marketing prose.
- **SR-6 — `HALOGEN_DRAFTER`/`HALOGEN_DF2_FILE` are launcher-ONLY controls** (never appear as
  opaque pass-through engine knobs in flags docs), unlike their 0.20-era namesakes' internals;
  conversely ~30 of the 45 new `HALOGEN_*` identifiers are numeric/tuning internals
  (`DF2_*`, `ATTN_*`, `HC_*`, `WP_*`, `WD_*`, `HT_*`, `DN_*`, `IX_*`, `LAST_LAYER_PRUNE`,
  `THIN_*_PAD`, `FORCED_SPEC`, `SAMPLED_GUMBEL`, `PLD_SAMPLED`) — see out-of-scope below.

Out of port scope: the engine-internal numeric and tuning clusters named in SR-6 remain excluded
(the 0.20.5→0.22.3 exclusion ruling stands; only their API/CLI-visible plumbing is listed). The
Python front-end internals (handler bodies for the six new routes, sampler-overlay logic, Loom
card parsing beyond the launcher edge) stay DELIVER-VIA-BUMP per the R4 vendored-data doctrine —
plan-side reuses upstream artefacts as data; no Rust reimplementation of FE internals is
objectived. Public numbers/figures (docs/performance.md, +76 lines of measurements) are context,
not contract. Packaging/runtime differences remain packaging concerns. **Golden-output caution:**
the coupled-Gumbel resample default flip (0.23.6+, `HALOGEN_SAMPLED_GUMBEL=1` default; seeded
sampled replies intentionally diverge from 0.23.5-era text while greedy stays identical —
changelog §0.23.6/0.23.2) means any golden-file expectations recorded under the 0.22.3 baseline
for SAMPLED generations must be refreshed at bump certification, with the divergence documented as
upstream-by-design rather than treated as regression.

## 1. Launcher dispatch (`deploy/entrypoint.sh` → `cc-launcher`)

> The 0.26.0 entrypoint grows 2599→2953 lines (+406/−52; `entrypoint.diff`, snapshots alongside).
> This jump widens the DISPATCH MATRIX rather than reinventing it: three checkpoint-shaped
> branches gain a fourth (Loom package folders), two new Qwen4 sidecar species enter companion
> management, and six refusal gates tighten around malformed operator input. The KEY-UNKNOWN
> doctrine from last round (below) holds: engine families = vendored data, launcher dispatch =
> Rust port.

- [ ] **O68 — Loom package dispatch branch (FOURTH engine family).** Predicate
      `loom_package()` (L1115: `[ -d "$HALOGEN_CHECKPOINT" ] && [ -f .../model.json ]`) short-
      circuits `need_ckpt` BEFORE host-preflight/downloads/drafter/vision/adapters machinery:
      `loom_need` runs its own `host_preflight`, derives `HALOGEN_MODEL_ID` from the card's
      `model.id` via an inline `python3 -I -c` JSON read (reject when unusable AND
      `HALOGEN_MODEL_ID` unset — refusal A L1182), echoes the served id (C L1187). Exec selection
      inverts to `${_hg_flash_serve:-/usr/local/bin/flash_serve-loom}` through `engine_bin()`,
      and argv-building moves into `engine_argv()` emitting: `--package=<dir>/model.json`,
      `--max-sessions=$HALOGEN_KV_SLOTS` when set (validated positive-whole, refusal A L1150),
      `--ctx=` only when explicitly set and ≠262144, `--preset=$HALOGEN_LOOM_PRESET` when set,
      plus fixed `--device=amdgpu://?completion_spin_ns=4294967295 --pool_backing=elastic
      --memory_bytes=<≤85%-MemTotal or 110 GB fallback> --sampler=${HALOGEN_LOOM_SAMPLER:-1}`,
      optional `--logprobs=1` (`HALOGEN_LOOM_LOGPROBS=1`), then `--host/--port`. Card-kind probing
      (`loom_package_service_kind`, L1116-1138: services/presets JSON walk, singleton-kind or
      text-preference rules) feeds the tokenizer substitution (O77 neighbourhood). Three launch
      sites converted (standalone engine L2724-region, API-in-one L2737-region, bench L2773-region
      per `entrypoint.diff`). Evidence: `refusal-wordings-0.26.0.txt` A/C entries; snapshot
      appendix bodies. Verify: unit (predicate/argv builders incl. env-matrix combinations);
      matrix case set "folder-with-model.json"; binary existence `flash_serve-loom` →
      PENDING-ROUND-2 (`bins-info.txt`).
- [ ] **O69 — ht5 checkpoint arm in `default_checkpoint` + membership UX.** Priority-inserted
      AFTER the ht4-file arm, BEFORE the generic `*qwen4*|*Qwen4*` DOWNLOAD-pattern arm:
      `[ -f qwen4-35b-a3b-ht5.hgn ]` or `HALOGEN_DOWNLOAD~=*qwen4*ht5*` selects it; BOTH checkpoints
      present ⇒ ht4 still wins (docs table). Companion refusal rewritten to name both
      (A L127) and the image-engines usage hint likewise (A L102). Verify: unit on selector
      precedence with fixture dirs; matrix refusal-UX strings byte-equal to snapshot lines.
- [ ] **O70 — Drafter mode state machine (`HALOGEN_DRAFTER`).** `q4_drafter_check` (appendix):
      lowercase-normalise; empty→mtp when `HALOGEN_DF2_FILE` unset/`none`/`0` else block;
      `mtp` passthrough; `block|df*`→block; ANYTHING ELSE refuses start (A L835, exact remedial
      wording "use mtp (the default on the 4-bit checkpoint) or block (the default on the 5-bit
      one)"). Sets global `Q4_DRAFTER`; block ⇒ `export HALOGEN_MTP=0`. Autopilot interactions:
      the `HALOGEN_MTP=0 turns drafting off` reasons SUPPRESS themselves when mode=block (both
      `conc_mode_auto` detection and the `HALOGEN_CONC_MODE=1 cannot be combined…` refusal
      guard become conditional on `!= block` — diff L225-257 region). Default-mode flip history
      inside the window (context, not port work): 0.22.3=v1 head only → 0.22.4 v2 head →
      0.23.6 both-drafters era → **0.23.13+: ht4 default = draft head ALONE**, 0.24.0+ **ht5
      default = block** when the named sidecar is present (O71). Verify: unit over the mode×DF2FILE
      matrix incl. case-normalisation; matrix refusal-L835.
- [ ] **O71 — Block-drafter sidecar management (`qwen4-35b-a3b-dflash2-*.hgn`).** Constants
      `Q4_DF2_NAME=qwen4-35b-a3b-dflash2-ht5-mixed.hgn` (304,629,120 B), `Q4_DF2_PREV=qwen4-35b-a3b-dflash2-mixed.hgn`
      legacy-name fallback; `q4_df2_find` attempts an `hf download $HALOGEN_DOWNLOAD $Q4_DF2_NAME`
      into the checkpoint dir when writable+room (`download_room_check`, announcement C L1429;
      soft-failure notice L1431 — NEVER fatal), validates `HGN1` magic. `q4_drafter_default`
      switches ht5+found-v2→auto-block (announcing per-option active lines C L1469/L1478 variants),
      else prints the draft-head-fallback notice (B L1446). `df2_drafter` owns explicit-file
      resolution: `HALOGEN_DF2_FILE` path must exist (A-L1467 region); `none|0` + block refuses
      (A L1464); non-qwen4 + block refuses (A L1472); absent sidecar under request refuses naming
      file+repo+env remedy (A L1480). Also retires `HALOGEN_DF2_FILE` under mtp with notice
      (B L1457). Drafter-identity bookkeeping fix: `DRAFTER_PREV`/`Q4_DRAFTER_PREV=qwen4-35b-a3b-drafter-v1.hgn`
      feeds the drafter-head companion scan (diff L184-193/L483-484 regions); Q4 draft head itself
      re-versioned v1(55,716,032 B)→v2(510,166,272 B) with the SAME repo (`halogen-qwen4-35b-a3b-ht4`).
      Verify: unit (finder/validator/announcements with fixture sidecars incl. corrupt-magic case);
      matrix byte-check of A/B/C wordings vs snapshot.
- [ ] **O72 — GGUF hard gate (`gguf_flash_only`).** New choke point applied at BOTH `check_gguf`
      and the `convert` front-door path (diff L142,L715 sites): read arch via
      `$(_hg_tools…) gguf-arch`; `≠ qwen4exp` refuses start with the two-line naming-the-arch
      message (A L389, continuation L390, then `exit 1`); then `gguf-geom` key=value comparison
      against expected refuses with the A-L396 wording + the `halogen quant` remedy line
      (A L397, then `exit 1`). Uses the split-shard
      header locator (`-[0-9]{5}-of-` sed fold to `-00001-of-`) and honours the tools-binary
      geometry override (`_hg_tools_geom`→`halogen-tools-qwen4a3`). Docs side-claims (RAM sizing
      68–72 GiB IQ4_XS, IQ1/IQ2 refused, CTX-vs-RAM infeasibility, FLASH_PIN_TRUNK n/a) recorded
      in `docs-gguf.diff`. Verify: unit with stubbed tools-emitters (arch/geom/shard-fold cases);
      PENDING-ROUND-2 strings check that engine binaries carry matching refusals internally.
- [ ] **O73 — Slot-default geometry ternary + empty-value hygiene.** New FIRST STATEMENT of the
      script unsets set-but-empty `HALOGEN_KV_SLOTS` (C L5); `ENG_SLOTS_DEF=8` iff `ENGINE_GEOM=qwen4a3`
      (else 4) feeding `ENG_SLOTS="${HALOGEN_KV_SLOTS:-$ENG_SLOTS_DEF}"`; concurrency-announce bounds
      reworked via `HALOGEN_WD_SERVE` clamp (invalid/non-numeric/empty→8; floor 8 cap 64; three
      wording variants C L913/919/920 incl. the "more together without it" tail when wd≤8). Aligns
      with docs/FLAGS KV_SLOTS-default edit (`8` on Qwen4 since 0.23.3, images 0.23.0–0.23.2 served 4
      — `docs-flags.diff`). Verify: unit (clamp ladder), matrix (announce-phrase equality per wd band).
- [ ] **O74 — Sampling-defaults hoist + THINK_PRESENCE discard notice.** `model_sampling_defaults()`
      (appendix; wired late in `need_ckpt`, diff L453 site): qwen4a3 ⇒ export `HALOGEN_TEMPERATURE=1.0`
      WHEN UNSET only (announcement C L934 suppressed otherwise — note asymmetry: TOP_P/TOP_K exports
      happen unconditionally-when-unset WITHOUT re-announcing); non-qwen4a3 with
      `HALOGEN_THINK_PRESENCE_PENALTY` set ⇒ stderr notice + `unset` (B L936). Realises O47 of the
      previous document against a TAG-canonical launcher. Verify: unit (export/no-export × geometry
      matrix); SR-1/SR-2 context recorded here.
- [ ] **O75 — Arena-fit negotiation rewrite (`arena_fits_q4`).** Replaces the blanket
      ">1M context ⇒ MAX_TOK capped 16384" rule FOR qwen4a3 ONLY: computes GTT total from
      `"${_hg_sys:-/sys}"/class/drm/card*/device/mem_info_gtt_total` (unreadable/zero ⇒ conservative
      legacy behaviour `ENG_POOL<=1048576 ⇒ keep cap path`); otherwise evaluates awk inequality
      `kv=(pool=="0" ? s*c*r : p*pp + s*sb)/GiB + 3.1 + 8.8 + 0.115*s + 1.5 <= total_GiB`; fits ⇒
      arena kept, else capped with the pool-preserving explanation (C L244). Non-qwen4a3 branch keeps
      the old wording verbatim (diff L87-95 shows both sides). `kv_rates` moved earlier (pure relocation;
      constants byte-equal — SR-3). Verify: unit with synthetic sysfs trees across the pool/slot boundary
      arithmetic (floating tolerances asserted at ±0.1 GiB granularity); matrix: announce text on cap path.
- [ ] **O76 — Lookup-table prewarm worker (`HALOGEN_NGRAM_PREWARM`).** Post-engine-start background
      read (`ngram_prewarm`, called at both launch sites, diff L675/L695 sites): requires
      `HALOGEN_NGRAM_TABLE` file (skip-messages: no-table C L1860, not-a-file L1864, read-failure
      L1871), budget = MemAvailable−CmaPeak floor −4 GiB capped by table size (skip L1878 when <1 GiB),
      escalation `nice -n 19`+`ionice -c3` chained conditionally, done-once via `NGRAM_PREWARM_DONE`
      shell-global, warm-announce C L1884 with completion-time echo. Docs row in FLAGS (`docs-flags.diff`).
      Verify: unit (budget math + skip ladder with fixture /proc/meminfo); matrix (announce strings).
- [ ] **O77 — FE-unset list growth.** `FE_ONLY_FLAGS` gains EXACTLY: `HALOGEN_THINK_PRESENCE_PENALTY`
      (row-append to the temperature group), `HALOGEN_REPLY_IDS`, `HALOGEN_CORS_ALLOW_ORIGINS`,
      `HALOGEN_CORS_ALLOW_HEADERS`, `HALOGEN_NGRAM_PREWARM` (diff L599-613 region; SR-2). These five
      are `-u`-stripped before engine exec alongside the existing set. Verify: unit asserting the unset
      set equals the union list byte-for-byte; PENDING-ROUND-2 collision scan against engine `newenvs-*`.
      (Adjacent launcher behaviour riding the same window: Loom tokenizer substitution in
      `need_tokenizer` — self-tokenising kinds image/recognition/speech/mesh redirect
      `HALOGEN_TOKENIZER` to the package dir with notices C L1535/L1542; fold into O68 tests.)

## 2. Engine surfaces (vendored families; naming & packaging)

- [ ] **O78 — Fourth engine binary expectation: `flash_serve-loom`.** Consumed strictly through the
      pre-existing `${_hg_flash_serve:-…}` override seam (same policy lever as the geometric pairs,
      O41/O63 precedent) and BYPASSES `HALOGEN_IMAGE_ENGINES` membership entirely (loom dispatch never
      touches geometry selection). Third-party runtime inside a first-party wrapper: loom.md pins
      compatibility to the image's baked Loom version (0.3.0; ABI 1/2 text packages; embeddings never
      served) — version-skew refusal is documented UPSTREAM, not ours to enforce. PENDING-ROUND-2:
      `bins-info.txt` presence/size/shape in BOTH built packages; decide vendor-vs-map naming with the
      O62 ruling pattern. deferred-to-rea ONLY IF we ever need internal contracts beyond CLI (not
      anticipated — R4 data stance).
- [ ] **O79 — Window kernel-wave acknowledgement (exclusion record).** 0.23.x-0.24.x perf waves
      (wide-draft caps 64, coupled Gumbel sampling, radix index pruning, dflash2 sweeps, mixed-pad
      tuning) live exclusively inside engine binaries + the numeric env cluster (SR-6/out-of-scope).
      Actionable residue is captured in the golden-output caution above and the
      `HALOGEN_SAMPLED_GUMBEL=0` restoration valve (documented escape hatch parity: launcher passes it
      through; verify inclusion in matrix env-spawn fuzz).

## 3. API front-door / contract surfaces (deliver-via-bump; tracked for matrices)

- [ ] **O80 — Six new route shapes in the window.** `POST /v1/audio/speech`,
      `POST /v1/audio/transcriptions`, `POST /v1/images/generations`, `POST /v1/images/edits`,
      `POST /v1/3d/generations`, conditionally `/v1/audio/voices[/remove]` (voice_upload packages);
      multi-picture mesh input (`camera_rig=orbit4|6|8` | explicit `cameras[].transform_matrix`+`fov_deg`,
      `X-Loom-Mesh-Views` response header, `--shm-size=4g` for raw meshes); render limits 600 s/3600 s
      (+10 s/step) breaching ⇒ unhealthy AND container-stop. Source basis: changelog §0.25.0/§0.26.0 +
      `loom-program-doc-v0.26.0.md` verbatim. Handler internals: R4 bump-delivered. Verify: matrix
      contract cases planned at route-shape level now; byte-proof PENDING-ROUND-2 (`py-diff-*`,
      `routes-new.txt` slots).
- [ ] **O81 — Observability & readiness semantic shifts.** `/health`: busy-any-in-flight inversion
      (0.23.0); `queued`/`longest_wait_s`; Loom flavour fields (`kv_cache="loom"`, program pool,
      `version.match=false`, `server_defaults`). `/slots`: per-slot enrichment (`is_processing`,
      busy-only `n_decoded/n_remain/n_past`, progress counters — `docs-api.diff`). `/metrics`: live
      counters mid-request (#307 class), new `halogen:` families (#317 + enum-degradation counter).
      Uniform over-prompt refusal wording across ALL routes (#344, 0.25.0). Engine-reconnect on
      connection loss (#351, 0.26.0). `llamacpp:*_seconds` semantics documented-moved in codex.md
      (bundled in minor patch). Verify: contract-test updates keyed to these; PENDING-ROUND-2 json-schema
      spot checks against built serve_api.

## 4. NPU surface

- [ ] **O82 — Host-memory storytelling fix, no contract move.** #256: startup line reworded — part of
      pinned share taken AT START (speech model dominates then); FLAGS row updated identically
      (`docs-flags.diff`), entrypoint echo C L364 captures the exact new sentence. Floor behaviour
      (503 `host_memory` under `HALOGEN_NPU_HOST_FLOOR_GIB`; `HALOGEN_NPU_STALL_S`→`engine_stalled`)
      unchanged. `models.txt`/model-record surface: expected NIL delta (window changelog silent).
      Verify: matrix wording-equality on the startup line; PENDING-ROUND-2 `models.diff` +
      `halogen-npu` env/size compare (expect near-null; the 0.20.5→0.22.3 record noted ~2 KB shrink).

## 5. Tools & in-image front door

- [ ] **O83 — `halogen verify --measure` ht5 correctness fix (#311, 0.23.0).** Old flow ran the
      Flash-Next tool on a Qwen4 file → tensor-shape KL error; new flow runs the Qwen4 tool and finds
      the Qwen4 lookup table beside the file (changelog §0.23.0 Fixed). Toolkit stance reinforced
      upstream-side: HGN toolbox/LoRA adapters N/A to Loom packages (loom.md Known limits). No verb-set
      growth provable at tag level (docs/checkpoint-tools.md delta = version strings only, SR-4).
      Verify: PENDING-ROUND-2 cli-token/help diff on `halogen`/`halogen-kit`; matrix case for the
      --measure routing assertion once references exist. deferred-to-rea not needed (behavior already
      narrated precisely).
- [ ] **O84 — `verify_tasks.json` provenance + probable regeneration.** THIRD-PARTY-NOTICES now
      credits IFEval / Omni-MATH / BFCL / BigCodeBench-Hard as verbatim-copied sources (dataset
      licences Apache-2.0; `tp-notices.diff`); items carry a `sources` field naming origins. Across the
      window the file plausibly regrew (new Qwen4 cells) — content unverifiable at tag level.
      Verify: PENDING-ROUND-2 hash-compare vendored copy vs built 0.26.0 copy; if regenerated, record
      licence attributions in our notices obligations only if vendored (currently: engine-data R4).

## 6. Healthcheck & probe contracts

- [ ] **O85 — Probe-contract adaptations (assertion-level).** Zero healthcheck-script bytes exist at
      tag level (`healthcheck-status.txt`), so the work is contract-shape: (i) busy-inversion neutrality
      audit of cc-halogen-healthcheck expectations (status-code keyed ⇒ immune; assert it); (ii) tolerate
      NEW /health fields (`queued`, `longest_wait_s`, loom-shape keys) without failing strict-JSON parses;
      (iii) Loom flavour awareness — never assert `version.match=true` universally; (iv) render-limit
      container-stops rehearsed as restart-policy scenarios in deployment matrices; (v) reconnect-after-
      blip (#351) integration scenario added. Verify: unit on parser tolerance; matrix cases per item;
      PENDING-ROUND-2 byte-diff `healthcheck.diff` expected near-null (shebang/portability class).

## 7. Data assets (bump-supplied; nothing to vendor by hand)

- [ ] **O86 — Consumer-data inventory under the new dispatch.** Assets entering the runtime corpus
      purely as downloadable/optional companions: `qwen4-35b-a3b-ht5.hgn` (23.4 GB; repo
      `peonist-ai/halogen-qwen4-35b-a3b-ht5`), `qwen4-35b-a3b-drafter-v2.hgn` (510,166,272 B; SAME
      ht4 repo; v1-name fallback retained), `qwen4-35b-a3b-dflash2-ht5-mixed.hgn` (304,629,120 B;
      earlier name `…-dflash2-mixed.hgn` fallback; RadixArk-derived, Apache-2.0 lineage), unchanged
      shared ngram table (`…-ht4-ngram.hgn` serves BOTH checkpoints). Vision tower unchanged (SR-3).
      Downloader parity burden is thus confined to O69/O71 announcement paths. Verify: asset-list unit
      fixtures (bytes/names/repo constants equal to `entrypoint-v0.26.0.sh` values); PENDING-ROUND-2
      `data-assets-new.txt` tree walk of the built package `opt/halogen/` layout.

## KEY-UNKNOWN — dispatch-parity decision status (UPDATED, third cycle)

Doctrine standing since `objectives-v0.22.3.md` §1: **engine families = vendored data (R4); launcher
dispatch = Rust port (cc-launcher).** Status after this window:

1. REAFFIRMED, unstrengthened. The fourth family arrives as yet another prebuilt binary name behind
   the SAME `_hg_flash_serve` seam, dispatched by a folder predicate rather than a checkpoint-header
   sniff — doctrine extends mechanically; no engine SOURCE exists in the tree at any tag (AGENTS.md
   restates: "The engine is closed source and is not in this repository"). Naming-policy decision
   (vendor verbatim vs re-map) remains OPEN exactly as framed in O41/O62/O78; nothing new challenges it.
2. NEW PRESSURE POINT — the launcher itself now embeds INTERPRETER CALLS: three distinct inline
   `python3 -I -c` payloads (model.id extraction L1177-region; service-kind card walk L1118-1137;
   the shared `_hg_python` override convention extends to `/proc` & `/sys` via `_hg_proc`/`_hg_sys`
   seams used by budget readers). Porting these as SHELL-OUT-TO-PYTHON reproduces quirks (silent
   `2>/dev/null || true`, default-argument fallbacks); replacing them with native Rust JSON/filesystem
   readers diverges observably on malformed cards/host states. DECISION NEEDED from the owner:
   quirk-parity shell-out vs hardened native readers (recommendation: native readers WITH a
   parity-matrix proving equivalence on a corpus of degenerate cards — feasible without REA depth).
3. ANCHORING RULE (adopted this round): with the shipped-image/tag asymmetry demonstrated (SR-1),
   ALL future rounds certifying launcher logic must build BOTH sides from TAG COMMITS (round-2 plan
   already does); any image-derived comparison is a labelled third side. This retires the
   "intermittently reachable store path" hazard class recorded last round.

## Verification apparatus summary

  objective(s)                     method                                    tier
  -----------------------------  ----------------------------------------  ------------------
  O68,O69,O70,O71,O73,O74,        unit tests (fixture trees/stubs,          round 1 spec-complete
  O75,O76,O77, O82(wording),       announce-string equality), matrix        + round-2 byte checks
  O86(constants)                   contract cases                          slot in alongside
  O72(stub-level)                                                           PENDING-ROUND-2
  O78, O80(byte), O81(byte),      strings/env/route/cli scrapes on built   pending sibling
  O83(CLI), O84(hash),            references (bins-info, newenvs,          nix-wizard relays
  O85(bytes)                      py-diff-*, healthcheck/wrapper diffs)    store paths
  — none demanded this window —   decompiler-depth interrogation           deferred-to-rea IF
                                  (REA/Ghidra, provisioning upcoming)      later rounds require it

Excluded as out of scope (recorded for completeness): numeric/tuning env cluster (SR-6 list —
~30 of 45 new identifiers); Loom sampler-overlay internals & card-format specifics (third-party
runtime behaviour); performance FIGURES (+76 lines measured tables); docker/registry packaging
layer consolidation ("much smaller image" 0.25.0 — pull-shape, not content); GitHub-workflow &
site-navigation churn (mkdocs/llms +1 line each); base-runtime differences (python3.12 vs 3.14
environments remain packaging concerns). Golden-file/sampled-text divergence caution stated at the
top governs certification expectations for 0.23.6+.
