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
**Round-2 status:** binary-triangulation amendments landed 2026-12-29 against the two xrt-vendored
package references; they are marked `R2:` inline and the new objectives they reveal continue at
**O87** in §8. Round-2 evidence anchors (all in the evidence directory): `bins-info.txt`,
`package-tree-compare.txt`, `entrypoint-translation-audit.txt`, `loom-integration-notes.txt`,
`npu-repro.txt`, `data-assets-round2.txt`, `py-diffstat.txt`, `routes-*.txt`, `defs-*.txt`,
`help-*.txt`, `cli-tokens-*.txt`, `newenvs-*.txt`, `envs-added.txt`, `ROUND2-SLOTS.md`,
`PROVENANCE.md` round-2 addendum.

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
  PENDING-ROUND-2 byte confirmation. **(R2: CLOSED — the built packages settle it: exactly seven
  route literals added, zero removed; see `routes-old.txt`/`routes-new.txt` and O80.)** The
  previous round's discipline applies doubly: the flashy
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
      **R2: SHARPENED.** Binary confirmed present and shape-documented (see O78); the engine's
      usage line matches `engine_argv()` token-for-token; its 17-identifier env catalogue and the
      FE-side card-parsing architecture (dual projection with the launcher's inline python) are
      mapped in `loom-integration-notes.txt` §§1-2 — the interop surface KEY-UNKNOWN #2 worried
      about is now fully enumerated at source level.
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
      **R2: CATALOGUES FILED.** `envs-added.txt` + `newenvs-*.txt` quantify engine-side growth
      (base flash_serve +4, qwen4a3 +97, tools-qwen4a3 +89 — numeric internals per SR-6; loom only
      17). Cross-check note: `HALOGEN_SCHEMA_LENIENT`/`HALOGEN_SCHEMA_INT_BOUNDS` appear in BOTH
      the FE flag docs and the loom engine env set — they are deliberately NOT in FE_ONLY_FLAGS
      (they must reach the engine), consistent with the unset-list design; no collisions spotted in
      the examined scope. Full enumeration remains a bump-phase formality.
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
      **R2: RESOLVED — binary present.** `bin/flash_serve-loom` ships in the 0.26.0 package
      (33,779,097 bytes; sha256 6825ceec…; UNSTRIPPED with 51,713 symbols and BUILD-ID af681199…
      — unique among engine ELFs; RUNPATH carries only the gcc lib output). Absent from the 0.22.3
      package. Identity anchors: `opt/halogen/loom-build.txt` records the pristine build
      (fork d872625f81, patch d09a912c228497e4, clang 20.1.2) and hash 066be276…; the packaged
      bytes differ solely by autoPatchelf rewriting (INTERP -> nix glibc). Guarded usage capture
      matches `engine_argv()` token-for-token (`--package DIR/model.json [--preset NAME] [--host
      H] [--port P] [--max-sessions N] --device=URI [Loom device flags]`, rc 2). Env surface is
      just 17 HALOGEN_* identifiers (vs 483/591 native) — catalogued in `newenvs-flash_serve-loom.txt`. Vendor-vs-map naming decision carries
      to the bump phase under the O62 pattern. Evidence: `bins-info.txt`,
      `data-assets-round2.txt`, `help-flash_serve-loom-new.txt`.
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
      **R2: RESOLVED at byte level.** Union catalogues across the built packages' modules: 30 → 37
      route literals; EXACTLY the seven window routes added (`/v1/audio/speech`,
      `/v1/audio/transcriptions`, `/v1/images/generations`, `/v1/images/edits`,
      `/v1/3d/generations`, `/v1/audio/voices`, `/v1/audio/voices/remove`), ZERO removals.
      SR-5's "not provable from tags" caveat is retired for the package references.
      Evidence: `routes-old.txt` / `routes-new.txt`.
- [ ] **O81 — Observability & readiness semantic shifts.** `/health`: busy-any-in-flight inversion
      (0.23.0); `queued`/`longest_wait_s`; Loom flavour fields (`kv_cache="loom"`, program pool,
      `version.match=false`, `server_defaults`). `/slots`: per-slot enrichment (`is_processing`,
      busy-only `n_decoded/n_remain/n_past`, progress counters — `docs-api.diff`). `/metrics`: live
      counters mid-request (#307 class), new `halogen:` families (#317 + enum-degradation counter).
      Uniform over-prompt refusal wording across ALL routes (#344, 0.25.0). Engine-reconnect on
      connection loss (#351, 0.26.0). `llamacpp:*_seconds` semantics documented-moved in codex.md
      (bundled in minor patch). Verify: contract-test updates keyed to these; PENDING-ROUND-2 json-schema
      spot checks against built serve_api.
      **R2: PARTIAL.** Built serve_api consulted directly: `loom_health()` mutates the /health body
      (not_implemented list, supported-pruning, `thinking_answer_room="not enforced by the Loom
      engine"`, sampling.implemented ∩ {temperature,top_p,top_k,seed}); `gpu_model_refusal()` in
      npu_api adds the #322 404-class wording (objectived as O88); reply_ids gating objectived as
      O91. Field-level JSON conformance still wants a live server — matrix phase.

## 4. NPU surface

- [ ] **O82 — Host-memory storytelling fix, no contract move.** #256: startup line reworded — part of
      pinned share taken AT START (speech model dominates then); FLAGS row updated identically
      (`docs-flags.diff`), entrypoint echo C L364 captures the exact new sentence. Floor behaviour
      (503 `host_memory` under `HALOGEN_NPU_HOST_FLOOR_GIB`; `HALOGEN_NPU_STALL_S`→`engine_stalled`)
      unchanged. `models.txt`/model-record surface: expected NIL delta (window changelog silent).
      Verify: matrix wording-equality on the startup line; PENDING-ROUND-2 `models.diff` +
      `halogen-npu` env/size compare (expect near-null; the 0.20.5→0.22.3 record noted ~2 KB shrink).
      **R2: RESOLVED — nil confirmed and the cross-version claim superseded.**
      `opt/halogen/npu/models.txt` BYTE-IDENTICAL across generations (sha eb434269…);
      `libexec/halogen-npu.real` BYTE-IDENTICAL (sha 3d0b6f3b…) — and the builder lane's claimed
      real-runtime stderr-order delta (serve/listen-nonexistent) is reclassified in `npu-repro.txt`
      as a MEASUREMENT ARTIFACT of asymmetric instrumentation (their 0.22.3 suite ran the
      wrapper, 0.26.0 the raw binary; the wrapper force-prepends its own XRT dir). Under the
      shipped wrapper contract both generations emit "No such device with index '0'", rc 1, on this
      device-less host: observable cross-version delta NIL. Phase-9 re-grounding guidance recorded
      there (ground on wrapper-visible triples; do not encode the internal devices.hnpm string as
      a public contract). The bin/halogen-npu WRAPPER differs generation-to-generation by
      store-path substitutions only (diff inspected).

## 5. Tools & in-image front door

- [ ] **O83 — `halogen verify --measure` ht5 correctness fix (#311, 0.23.0).** Old flow ran the
      Flash-Next tool on a Qwen4 file → tensor-shape KL error; new flow runs the Qwen4 tool and finds
      the Qwen4 lookup table beside the file (changelog §0.23.0 Fixed). Toolkit stance reinforced
      upstream-side: HGN toolbox/LoRA adapters N/A to Loom packages (loom.md Known limits). No verb-set
      growth provable at tag level (docs/checkpoint-tools.md delta = version strings only, SR-4).
      Verify: PENDING-ROUND-2 cli-token/help diff on `halogen`/`halogen-kit`; matrix case for the
      --measure routing assertion once references exist. deferred-to-rea not needed (behavior already
      narrated precisely).
      **R2: PARTIAL + one sharpening.** Front-door catalogues filed (`cli-tokens-halogen.txt` 66
      flags, `cli-tokens-halogen-kit.txt` 83, `cli-tokens-halogen-encode.txt` 55; guarded help
      captures incl. `halogen version` → "halogen 0.26.0"). Sharpening: the #311 fix's plumbing is
      now visible on the tools side — `halogen-tools-qwen4a3` gained the `gguf-arch`/`gguf-geom`
      usage lines this window (`cli-tokens-added-halogen-tools-qwen4a3.txt`), the exact verbs the
      O72 launcher gate drives. The --measure ROUTING assertion itself stays device/checkpoint-
      bound → matrix phase.
- [ ] **O84 — `verify_tasks.json` provenance + probable regeneration.** THIRD-PARTY-NOTICES now
      credits IFEval / Omni-MATH / BFCL / BigCodeBench-Hard as verbatim-copied sources (dataset
      licences Apache-2.0; `tp-notices.diff`); items carry a `sources` field naming origins. Across the
      window the file plausibly regrew (new Qwen4 cells) — content unverifiable at tag level.
      Verify: PENDING-ROUND-2 hash-compare vendored copy vs built 0.26.0 copy; if regenerated, record
      licence attributions in our notices obligations only if vendored (currently: engine-data R4).
      **R2: IDENTITY RECORDED; content question parked.** Built-copy hashes+sizes in
      `data-assets-round2.txt` (verify_tasks.json, both stock-maps, all three tune plans,
      draft-vocab.lists, r4_qwen4.hsaco). Cold-cathode vendors NONE of these (R4 bump-supplied),
      so there is no local copy to diff against; regeneration status is moot for the port and stays
      a notices-obligation note only IF vendoring ever begins.

## 6. Healthcheck & probe contracts

- [ ] **O85 — Probe-contract adaptations (assertion-level).** Zero healthcheck-script bytes exist at
      tag level (`healthcheck-status.txt`), so the work is contract-shape: (i) busy-inversion neutrality
      audit of cc-halogen-healthcheck expectations (status-code keyed ⇒ immune; assert it); (ii) tolerate
      NEW /health fields (`queued`, `longest_wait_s`, loom-shape keys) without failing strict-JSON parses;
      (iii) Loom flavour awareness — never assert `version.match=true` universally; (iv) render-limit
      container-stops rehearsed as restart-policy scenarios in deployment matrices; (v) reconnect-after-
      blip (#351) integration scenario added. Verify: unit on parser tolerance; matrix cases per item;
      PENDING-ROUND-2 byte-diff `healthcheck.diff` expected near-null (shebang/portability class).
      **R2: NIL PROVEN.** `bin/halogen-healthcheck` is BYTE-IDENTICAL across both built packages
      (sha 3c6f02a2…; the only unbuilt-molested file in bin/) — there is no diff to write. Items
      (i)-(v) above remain the operative work list; see `healthcheck-status.txt` round-2 addendum.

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
   **R2 UPDATE: the decision surface is now FULLY ENUMERATED** (`loom-integration-notes.txt` §§1-2):
   the launcher's inline projections have EXACT FE counterparts in `loom_native.py`
   (`loom_package_service_kinds`, `mode_of`, `is_package_folder`), the two kind-projections agree
   on well-formed cards (`_LOOM_NO_ROOT_TOK_KINDS` == launcher's self-tokenising set), and one
   REAL divergence exists between launcher and FE predicates (objectived as O90). No DECOMPILER
   depth is required to make the interop decision; what remains device-bound (engine-side card
   validation, e.g. the embedding-package refusal) is orthogonal to the launcher port and stays
   deferred. Recommendation stands, now with the equivalence-corpus targets named.
3. ANCHORING RULE (adopted this round): with the shipped-image/tag asymmetry demonstrated (SR-1),
   ALL future rounds certifying launcher logic must build BOTH sides from TAG COMMITS (round-2 plan
   already does); any image-derived comparison is a labelled third side. This retires the
   "intermittently reachable store path" hazard class recorded last round.
   **R2 UPDATE: rule VALIDATED empirically** — the builder's 0.26.0 entrypoint is a faithful
   mechanical translation of tag `deploy/entrypoint.sh` (33 hunks, every changed line a path/shebang
   substitution; zero semantic deltas: `entrypoint-translation-audit.txt`). Caveat adopted with it:
   same-tag NIX REBUILDS still rewrite patched-ELF bytes, so cross-build HASH equality is not a
   parity criterion anywhere (see `package-tree-compare.txt` instability table).

## 8. Round-2 amendments and new objectives (binary layer, O87+)

> Sources: the two gcroot-referenced xrt-vendored packages (round-2 addendum of PROVENANCE.md).
> Sidecar labelling per the builder lane: engine ELFs are image-artefact sidecars, not
> reproducible source builds; all contract claims below rest on tokens/wordings/rc/hashes-of-
> unpatched-data, never on cross-build ELF hashes.

Packaging-layer corrections observed (not objectives — builder-lane facts to respect):

- The 0.26.0 wrapper REMOVES the old `HALOGEN_KV_SLOTS:-4` default export (it would have frozen
  slots and defeated O73's geometry-aware default) and ADDS `HALOGEN_R4_HSACO` (replacing the
  image's unavailable `/usr/local/share/halogen` location) and widens `HALOGEN_IMAGE_ENGINES` to
  `flash_next dense27 qwen4a3` — which closes round-1 O41's open question at package level: the
  dense27 pair DOES ship in the 0.26.0 package (and demonstrably NOT in the original 0.22.3
  package). `entrypoint-translation-audit.txt` + `package-tree-compare.txt`.
- Flagged for the builder-lane adversarial review (reported, NOT fixed — outside my lane): the
  entrypoint's `front-door)` mode `cat`s `opt/halogen/bin/halogen`, which in the nix package is a
  STATIC ELF; the image-era artefact at that path was evidently a printable script. Cosmetic for
  the port (front doors are consume-as-data), potentially confusing for operators.
  **(R3: confirmed filed here — round-2 §8 is the annotation of record; no further action.)**

- [ ] **O87 — New IPC/transport surface: engine `--sock`, FE `unix:` channel, `HALOGEN_BIN_WIRE`.**
      The qwen4a3 engine binary gained `--sock PATH` (new usage variant;
      `cli-tokens-added-flash_serve-qwen4a3.txt`); serve_api accepts `--engine unix:PATH`
      (argparse help captured; `asyncio.open_unix_connection` at L2795); a binary generation-wire
      protocol toggles via `HALOGEN_BIN_WIRE` (default ON) gated per-engine by `bin_gen`
      capability. The packaged entrypoint never uses `unix:` (grep zero) — operator-reachable only.
      Verify: cc-flash-serve protocol parity tests should COVER socket transport + bin-wire framing
      as OPTIONAL surfaces (matrix); decision needed whether cold-cathode's FE re-exposes the
      channel at all (recommendation: expose, default TCP, parity-test both).
      **R3: CONTRACT DERIVED (function-level).** The loom engine reads `HALOGEN_ENGINE_SOCK`
      directly IN `main` (string-xrefs.txt row 1 — env-driven, NOT a CLI flag; contrast the
      qwen4a3 engine's `--sock` FLAG: transport selection is per-family inconsistent upstream).
      Engine imports socket/bind/listen/accept4 + exposes `loom_serve_finite_http_*` and
      `status_to_http(iree_status)` planes; the wider device-option refusal plane
      (`--device`/`--devices=path.json` mutual exclusion, HAL-device-URI requirement,
      `--list_devices`) is catalogued in diagnostics-corpus.txt [OPTION]. Observable contract for
      phase 9: engine LISTENS on the env-named path when set (operator chooses naming; stale-path
      unlink/fallback behaviour is device-bound remainder); FE connects outward via `unix:`.
- [ ] **O88 — Cross-model 404 refusal (`gpu_model_refusal`, #322).** npu_api gains a `GPU_MODELS`
      registry {(flash_next, dense27, qwen4a3) → (model id, checkpoint name)} and refuses requests
      naming ANOTHER halogen GPU model with the captured wording ("The model `<name>` is one of
      halogen's models but is not loaded here (loaded: …); serve it by starting the server with
      HALOGEN_CHECKPOINT set to its checkpoint (<ckpt>)"), gated by `HALOGEN_MODEL_NAME_CHECK`.
      Byte-confirmed in the built package (`py-diff-npu_api.txt`, +15 lines — the module's ONLY
      change). Verify: matrix case per geometry pair; refusal-wording equality test.
      **R3: NEGATIVE EVIDENCE FILED.** Direct string search of the loom engine binary: ZERO hits
      for the refusal wording or any mirror ("one of halogen's models" etc. — string-xrefs.txt
      obs. 4). Issuance is FE-exclusive (npu_api.py); the engine plays no part. Matrix scope
      unchanged; the registry entry is now provably single-source.
- [ ] **O89 — Loom FE refusal-wording registry.** The `loom_refusal()` template + its six captured
      instances (strict tools / THINK_PRESENCE_PENALTY / images / keep-fork / multi-key tenants /
      max_thinking_tokens) and the `LOOM_NOT_IMPLEMENTED` /health surface are new parity targets
      (`loom-integration-notes.txt` §2, verbatim). Deliver-via-bump (FE internals) BUT the
      wordings belong in the refusal-parity matrix alongside CATEGORY A/B/C of round 1.
      Verify: matrix string-equality cases; /health shape assertions on a Loom start.
      **R3: REGISTRY COMPLETE AT THREE TIERS.** FE request-time cluster (round-2, verbatim) +
      ENGINE load/runtime/OPTION planes (`loom-decompile/diagnostics-corpus.txt`, verbatim, with
      function localisation for the two xref-verified emitters: `Engine::on_gen` logprobs
      refusal, `lp_sink` card-logits diagnostic, `loom_serve_model_configuration_load`
      preset-vs-card). Engine mirrors NONE of the FE wordings (negative evidence,
      string-xrefs.txt obs. 4) — single-source-per-tier proven. Kind-gate corpus (BGEN/BRECOG/
      IMG/CALL-form) additionally sharpens O80's route↔kind correspondence against the engine's
      embedded service/endpoint table (endpoint-binding-table.txt).
- [ ] **O90 — Launcher↔FE Loom predicate divergence (QUIRK-PARITY decision).** Launcher
      `loom_package()` = (dir ∧ model.json); FE `is_package_folder()` = (model.json ∧
      ¬tokenizer_config.json ∧ (tokenizer.json ∨ non-text-kind)). A folder with model.json +
      tokenizer_config.json therefore dispatches to flash_serve-loom at launch yet is NOT a
      package folder for FE serving/tokenisation. Upstream ships this asymmetry. Decision needed:
      mirror verbatim (recommended default under R4 quirk-parity) or harmonise and file upstream.
      Verify: unit test pinning BOTH predicates' truth tables on the four-corner fixture set.
      **R3: DIVERGENCE DOMAIN ENUMERATED; RECOMMENDATION = MIRROR.** Full five-row truth table +
      intent analysis in `loom-decompile/o90-predicate-truth-table.txt`: the predicates govern
      DIFFERENT decisions (process dispatch vs tokenisation stack); DIVERGE-A/B corners yield a
      Loom-backed server without Loom serving affordances; the engine's card loader never inspects
      tokenizer siblings (symbol-localised), so the asymmetry is FE-tier-only and self-limiting.
      Mirroring preserves shipped observable behaviour (parity discipline); one low-priority
      observation-issue upstream; unit tests pin both tables so future normalisation is detected.
- [ ] **O91 — Reply-records gating semantics.** `reply_ids_active()` activates HALOGEN_REPLY_IDS
      recording only when engine `cache_mode >= 2` AND `checkpoint_format != "loom"` — a
      cross-feature gate invisible at tag level. Verify: matrix case triplet (cache mode × format
      × REPLY_IDS) against the built FE.
      **R3: KEY PROVENANCE SETTLED.** `cache_mode`/`checkpoint_format`/`bin_gen` have NO string
      counterpart in the engine binary (endpoint-binding-table.txt NOTE): they are FE-DERIVED
      info keys, not engine-reported fields. The engine's own per-package info surface is the
      captured field set {rows, context, image, mesh, logprobs, count, sampler, progress,
      checkpoints, max_sessions, llm_config} — matrices should assert against THAT contract, and
      treat the FE derivations as bump-delivered internals. Device-bound remainder: the actual
      info emission at load (values under a real package) — unverifiable on this host.

Round-2 deferrals (full reasons in `ROUND2-SLOTS.md`): embedding-package refusal LOCUS
(device-bound; no FE literal exists); sampler-overlay internals (device-bound; parity surface is
the captured FE cluster); raw full-string dumps (volume; reproduction commands recorded); ghcr
image layer walks (superseded by the sanctioned package sidecar); decompiler pass (REA healthy;
provider startup timeout at 330 s on the 33.8 MB unstripped engine, retry blocked by session
policy — escalation path open for a hardware-equipped session).
**(R3 UPDATE: the slot is LIFTED. The clean retry (`REA_GHIDRA_STARTUP_TIMEOUT_MS=900000`, no
`rm -rf` prefix to trip the harness) completed rc=0 and its canonical Ghidra inventory is
archived as `loom-decompile/rea-analyze-envelope.json`. Body-level decompilation was NOT needed
for any O87–O91 question regardless: on the UNSTRIPPED engine the symbols-first method closed
every agenda item at function/string level. Records: PROVENANCE round-3 addendum;
`loom-decompile/method.txt` (recipes), `symbol-map.txt`, `string-xrefs.txt`,
`diagnostics-corpus.txt`, `endpoint-binding-table.txt`, `o90-predicate-truth-table.txt`.)**


## Verification apparatus summary

  objective(s)                     method                                    tier
  -----------------------------  ----------------------------------------  ------------------
  O68,O69,O70,O71,O73,O74,        unit tests (fixture trees/stubs,          round 1 spec-complete
  O75,O76,O77, O82(wording),       announce-string equality), matrix        + round-2 byte checks
  O86(constants)                   contract cases                          (LANDED -- see below)
  O72(stub-level)                                                           R2 slots: DONE/PARTIAL
  O78, O80(byte), O81(byte),      strings/env/route/cli scrapes on built   per ROUND2-SLOTS.md
  O83(CLI), O84(hash),            references (bins-info, newenvs,          status column; all
  O85(bytes)                      py-diff-*, healthcheck/wrapper diffs)    reserved filenames filed
  O87,O88,O89,O90,O91            same apparatus + round-3                  matrix phase remains;
  (new)                          loom-decompile/ symbol                    R3 anchors landed;
                                 +nm/strings/objdump                       O90 decision = MIRROR;
                                 forensics on unstripped                   device-bound remainders
                                 engine (51,713 symbols)                   unchanged, honestly scoped
  — decompiler depth —           REA inventory rc=0 (startup               LANDED (round 3):
  (flash_serve-loom)             ceiling lifted via env var) +             provider ceiling solved:
                                 symbol-map/string-xrefs/                  all O87-O91 questions
                                 diagnostic corpus + truth                 answered at function/
                                 table (loom-decompile/)                   string level; body-level
                                                                           decompile NOT required

Excluded as out of scope (recorded for completeness): numeric/tuning env cluster (SR-6 list —
~30 of 45 new identifiers); Loom sampler-overlay internals & card-format specifics (third-party
runtime behaviour); performance FIGURES (+76 lines measured tables); docker/registry packaging
layer consolidation ("much smaller image" 0.25.0 — pull-shape, not content); GitHub-workflow &
site-navigation churn (mkdocs/llms +1 line each); base-runtime differences (python3.12 vs 3.14
environments remain packaging concerns). Golden-file/sampled-text divergence caution stated at the
top governs certification expectations for 0.23.6+.
