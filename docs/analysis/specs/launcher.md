# launcher — contract spec (`halogen-flash-server` entrypoint)

> **Status:** contract re-based to **v0.22.3** (2026-12-14). Historical
> lineage: frozen at v0.18.21 (commit `47dafa6`); the v0.20.5 increment
> (objectives O1–O8) lived in `crates/cc-launcher/src/lib.rs` module docs only
> until this re-base folds it in. Implemented per `full-plan.md` §4 Phase 4.
>
> **Source artifacts (v0.22.3, gcroot-protected store output):**
>
> | Artifact | Path | Size | SHA-256 |
> |---|---|---|---|
> | makeWrapper script (`$out/bin/halogen-flash-server`) | `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-flash-server` | 3 032 B | `edf4e3222766eab6c51922ca872ba558caca3a004e3f460f83126b8824870091` |
> | installed entrypoint (`$out/libexec/halogen-entrypoint.sh`, 2 599 lines) | `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/libexec/halogen-entrypoint.sh` | 130 229 B | `319d40fe5b8d0eb834b1a7d296aaee5fe8ca3e4d218f5d826637e606bd6024cc` |
>
> The upstream git-tag source (`deploy/entrypoint.sh` @ `v0.22.3`, `e0e3eb03`)
> differs from the installed entrypoint only by the Nix path substitutions of
> §Architecture; line citations below are to the **installed** file unless a
> `repo.diff`/`image` qualifier says otherwise. The superseding 0.20.5 output
> (`/nix/store/lyvyw7njybryws0gizlvxpx337p33xnh-…`) stayed readable for the
> drift diffs of this re-base.

## Baseline change (v0.20.5 → v0.22.3, 2026-12-14)

- **Date / actor.** 2026-12-14, the `cc-launcher` lane of the v0.22.3 bump
  (objectives O39–O50, `docs/analysis/objectives-v0.22.3.md` §1). Sibling
  lanes (`cc-halogen-tools`, `cc-halogen-healthcheck`, `cc-halogen-npu`)
  re-base their own specs/matrices concurrently.
- **Rationale.** The vendored reference package was bumped to v0.22.3
  (flake commit `5959262`): the upstream entrypoint grew from a single-engine
  launcher into a **multi-engine dispatcher** (`engine_for_checkpoint`,
  installed lines 108–174), the context derivation became probe-driven
  (`--ctx-info`, lines 177–190), and the mode surface gained `head`,
  `profile`, `front-door` and the `halogen` intercept. Scope corrections in
  the objectives are honoured: everything that pre-dates the jump (WEIGHTS_LOCK,
  vision plumbing, NGRAM_TABLE, GGUF cache keying, `HALOGEN_API_KEY_FILE`,
  `HALOGEN_MODEL_NAME_CHECK`, the `FE_ONLY_FLAGS` block's older entries, the
  O9–O31 route/shim set) is **not** re-implemented, and the FE_ONLY
  (Python front-end) behaviours are deliver-via-bump — the package's
  `share/halogen/tools` carries them.
- **Drift confinement.** This re-base touched exactly three paths:
  `crates/cc-launcher/**`, `tests/contract/matrix/cold-cathode.toml` and this
  file. Runtime evidence: the capture suite in
  `.tmp/drift-0.22.3/launcher-new/` (42 labelled invocations captured against
  **both** the 0.22.3 and the 0.20.5 wrapper and diffed pairwise, plus 12
  labels captured against 0.22.3 only — the new dispatch surfaces have no
  0.20.5 counterpart — plus the 29-case `smoke.sh` parity suite, all under
  the contract harness's env discipline: cleared environment plus `PATH`,
  `HALOGEN_OOM_SCORE_ADJ=0`; engine-probe captures under `probes/`), static
  evidence:
  `docs/analysis/evidence/version-diff-0.20.5-0.22.3/` (`entrypoint-repo.diff`
  tag view, `entrypoint.diff` shipped-package view, `wrapper.diff`
  substitute pair, `wrapper-image-env-0.22.3.txt`, `bins-info.txt`,
  `PROVENANCE.md`).
- **Dispatch-parity decision (orchestrator, logged 2026-12-14).** The engine
  families are private-source prebuilts consumed as **vendored data under
  R4**: `cc-launcher` ports the DISPATCH LAYER only and execs the family
  binaries (`flash_serve`, `flash_serve-qwen4a3`, `halogen-tools`,
  `halogen-tools-qwen4a3`; `flash_serve-dense27`/`halogen-tools-dense27`
  where present) from the package — it does not reimplement, re-wrap or
  rename any engine. Naming policy recorded as a decision, not an accident:
  the **upstream family-suffixed names are the port's sibling-resolution
  keys** (resolved through the documented chain
  `COLD_CATHODE_<NAME>` → `_hg_flash_serve`/`_hg_tools` → running-executable
  sibling → `PATH`), and the reference's `${_hg_flash_serve:-$ENGINE_BIN}`
  override precedence is preserved.
- **The dense27 discrepancy (O41) is resolved:** the 0.22.3 **nix package
  ships no dense27 pair** (live `ls` of `$out/bin`, 2026-12-14: `flash_serve`,
  `flash_serve-qwen4a3`, `halogen-tools`, `halogen-tools-qwen4a3`,
  `halogen-npu`, `halogen-healthcheck`, `halogen-flash-server`; corroborated
  by `bins-info.txt` — the dense27 pair is image-only, as for stable 0.22.2).
  Consequence: with the package's default membership (`flash_next qwen4a3`) a
  dense27-classified checkpoint is always refused ("needs the dense27 engine,
  which this image does not carry."); an operator who widens
  `HALOGEN_IMAGE_ENGINES` to include `dense27` passes the membership check but
  then execs a family binary that is absent (127). Both halves are ported
  faithfully; neither is matrix-assertable beyond the refusal (see
  §Engine dispatch contract).
- **Front-door decision (O62): consume-as-data / defer.** The `halogen`,
  `halogen-encode`, `halogen-kit` and `tiny-agents` binaries live under the
  image's `opt/halogen/bin` — the nix package installs only
  `opt/halogen/{flash-tune.plan, draft-vocab.lists, npu/models.txt}` (live
  `ls`, 2026-12-14; the installed entrypoint's `halogen` intercept and
  `front-door` arm were path-rewritten to `$out/opt/halogen/bin/halogen`,
  which the package does not ship). The objectives do not mandate the launcher
  to re-expose the kit, so: the launcher ports the **router arms and their
  side-effect-free refusals** (`head`/`profile` verb routing, the `front-door`
  `cat` exec, the `halogen` intercept), consumes the kit binaries as data
  where they exist, and the matrix **defers** the `halogen`-intercept case —
  on a kit-less host bash emits its own exec diagnostic
  (`<entrypoint script>: line 5: <kit>: No such file or directory`, captured
  at `.tmp/drift-0.22.3/launcher-new/halogen-front-new/`), which the Rust port
  deliberately does not fabricate (its exec emulation yields the same exit
  127 with an empty stderr). The `front-door` arm is live-assertable because
  its message comes from `cat` itself (spawned identically on both sides).
- **Image-vs-tag drift found while re-deriving O47 (escalation record).** The
  shipped-image entrypoint carries a `model_sampling_defaults()` function
  (`entrypoint.diff` L568–580): the Qwen4-35B-A3B card-settings injection
  (`HALOGEN_TEMPERATURE=1.0`, `HALOGEN_TOP_P=0.95`, `HALOGEN_TOP_K=20` plus
  the one-line announcement) and the
  `HALOGEN_THINK_PRESENCE_PENALTY`-only-for-Qwen4 notice. **Neither the git
  tag source nor the installed 0.22.3 nix entrypoint contains it** (grep of
  the installed file: 0 hits for the announcement, 1 for `HALOGEN_TEMPERATURE`
  — the FE_ONLY list only; `entrypoint-repo.diff` likewise lacks the
  function). This also explains the objectives' O40 mention of
  `HALOGEN_THINK_PRESENCE_PENALTY`: it belongs to the image-only function.
  **Port stance:** the vendored nix package is the contract, so O47 is NOT
  ported; recorded here for the orchestrator to decide whether image parity
  ever becomes the target.
- **Deferrals (consolidated).** Recorded, not implemented, with reasons:
  1. *Deep-decompile interleaved shapes*: `drafter_head` (draft-head fitting +
     fetch orchestration, installed lines 1128–1196), `check_gguf`/
     `check_sidecar`/`legacy_note`/`check_ngram_table`/`check_vision` bodies,
     `maybe_download` planning growth (O45: resumable lookup-table fetch,
     `companions_missing`, download-count 37→49), the full `kv_budget_note`/
     `gtt_note` host-memory assembly (O43 — only the rate table and the
     `cache_gib` term are ported), `memlock_note`, the engine watchdog/
     `wait -n` NPU-restart loops, and the adapters' `lora_to_hgn.py --scan`
     leg (O44 — the launcher-side refusals ARE ported). All are unreachable
     side-effect-free on a GPU-less, weights-less host; the port reproduces
     their call positions and the messages that fire before the deferred legs.
  2. *Front-door kit binaries*: see the decision above.
  3. *Bench `/health` poll*: v0.22.3 drives it through
     `halogen-healthcheck api` (O50 consumer side) — the healthcheck binary's
     own contract belongs to `cc-halogen-healthcheck`; the launcher matrix
     keeps `bench`/`sweep` deferred as before.
  4. *Single-engine `HALOGEN_IMAGE_GEOM` branch*: unreachable through the
     package wrapper (its `${HALOGEN_IMAGE_ENGINES:-flash_next qwen4a3}`
     default refills the empty value — captured: `engines-empty-new/` behaves
     as the default membership); ported and unit-tested at the function level.

## Architecture: two layers

The upstream `halogen-flash-server` command is **two files**:

1. **The makeWrapper script** (`$out/bin/halogen-flash-server`, 71 lines):
   prepends five tool directories to `PATH` (python3-env, gnused, gnugrep,
   gawk, coreutils — the O49 packaging deltas), exports the environment
   defaults (Layer 1 below), then `exec`s the entrypoint with `"$@"`.
2. **The entrypoint** (`$out/libexec/halogen-entrypoint.sh`, 2 599 lines):
   all validation, derivation, engine dispatch and mode dispatch.

The Rust `cold-cathode` launcher reproduces **both layers** in one process
(the spec's binary-naming decision: the dispatch logic ports from
`entrypoint.sh`; the binary installs as `cold-cathode` and its `$out/libexec`
layout must match what the wrapper points at).

### Source → store path rewrites

The installed entrypoint differs from the git-tag `deploy/entrypoint.sh`
**only** by Nix path substitutions (the flake's `sed` in
`packages/halogen-flash-server/default.nix`; verified by diff). The port
applies the equivalent rewrites against its own roots:

| In `deploy/entrypoint.sh` | In `$out/libexec/halogen-entrypoint.sh` |
|---|---|
| `#!/bin/bash` | `#!/nix/store/nnm9gdr70ihc6zc9298mzz8jpcgaciql-bash-5.3p20/bin/bash` |
| `python3` (bare) | `/nix/store/q4wf934v83ab6z79828l7wcgm8a8p7wg-python3-3.14.8-env/bin/python3` |
| `/usr/local/bin/flash_serve`, `halogen-tools`, `halogen-npu`, `halogen-healthcheck` | `$out/bin/<same>` — the `-qwen4a3` suffixes survive the rewrite (`flash_serve-qwen4a3`, `halogen-tools-qwen4a3`) |
| `/opt/halogen` (tune plans, draft vocab, NPU pins, **kit bin**) | `$out/opt/halogen` (the kit `bin/` is rewritten but **not shipped** — see the front-door decision) |
| `/halogen/tools/*.py` | `$out/share/halogen/tools/*.py` |

## Layer 1 — the makeWrapper env contract

Verbatim v0.22.3 wrapper (71 lines; the five `PATH=…`/`export PATH` blocks
abbreviated as `[PATH-PREPEND ×5: python3-env, gnused, gnugrep, gawk,
coreutils]`):

```bash
#! /nix/store/nnm9gdr70ihc6zc9298mzz8jpcgaciql-bash-5.3p20/bin/bash -e
[PATH-PREPEND ×5]
export HALOGEN_ARCH="${HALOGEN_ARCH:-gfx1151}"
export HIP_FORCE_DEV_KERNARG="${HIP_FORCE_DEV_KERNARG:-1}"
export HALOGEN_ATTN_FA="${HALOGEN_ATTN_FA:-64}"
export HALOGEN_PROMPT_CACHE="${HALOGEN_PROMPT_CACHE:-2}"
export HALOGEN_PREFILL_CHUNK="${HALOGEN_PREFILL_CHUNK:-32768}"
export HALOGEN_KV_SLOTS="${HALOGEN_KV_SLOTS:-4}"
export HALOGEN_CTX="${HALOGEN_CTX:-262144}"
export HALOGEN_MAX_TOK="${HALOGEN_MAX_TOK:-32768}"
export HALOGEN_MATMUL_ALGOS="${HALOGEN_MATMUL_ALGOS:-1}"
export HALOGEN_MATMUL_BUCKET="${HALOGEN_MATMUL_BUCKET:-1}"
export HALOGEN_MATMUL_TUNING_FILE="${HALOGEN_MATMUL_TUNING_FILE:-<out>/opt/halogen/flash-tune.plan}"
export HALOGEN_DRAFT_VOCAB_FILE="${HALOGEN_DRAFT_VOCAB_FILE:-<out>/opt/halogen/draft-vocab.lists}"
export _hg_hf="${_hg_hf:-/nix/store/q4wf934v83ab6z79828l7wcgm8a8p7wg-python3-3.14.8-env/bin/hf}"
export HALOGEN_TOKENIZER="${HALOGEN_TOKENIZER:-/tokenizer}"
export HALOGEN_PORT="${HALOGEN_PORT:-8730}"
export HALOGEN_BIND="${HALOGEN_BIND:-127.0.0.1}"
export HALOGEN_API_PORT="${HALOGEN_API_PORT:-8731}"
export HALOGEN_MAX_TOKENS_CAP="${HALOGEN_MAX_TOKENS_CAP:-65536}"
export HALOGEN_QUEUE_TIMEOUT="${HALOGEN_QUEUE_TIMEOUT:-3600}"
export HALOGEN_IMAGE_VERSION="0.22.3"
export HALOGEN_IMAGE_ENGINES="${HALOGEN_IMAGE_ENGINES:-flash_next qwen4a3}"
export HALOGEN_IMAGE_MODES="${HALOGEN_IMAGE_MODES:-all engine api bench sweep convert inspect verify ppl niah}"
export PYTHONUNBUFFERED="${PYTHONUNBUFFERED:-1}"
export HF_HUB_OFFLINE="${HF_HUB_OFFLINE:-1}"
export TRANSFORMERS_VERBOSITY="${TRANSFORMERS_VERBOSITY:-error}"
exec "<out>/libexec/halogen-entrypoint.sh"  "$@"
```

(`<out>` = the gncmmh… 0.22.3 store path above; the exec line carries two
spaces before `"$@"`.)

### `${VAR:-default}` semantics (locked)

- Every default uses `${VAR:-default}`: the default applies only when the
  variable is **unset or empty**; a set-but-empty `VAR=""` also takes the
  default, and any non-empty value wins verbatim (no validation at this
  layer).
- **Exception:** `HALOGEN_IMAGE_VERSION="0.22.3"` is a hard assignment —
  **not overridable** (re-verified live: `HALOGEN_IMAGE_VERSION=9.9 … bogus`
  still prints `0.22.3`; capture `ver-pin-new/`).
- **New in v0.22.3 (O40/O49):** `HALOGEN_IMAGE_ENGINES` defaults to
  `flash_next qwen4a3`. The image's Env additionally sets
  `HALOGEN_IMAGE_GEOM=` (empty) — the **nix wrapper does not** — so through
  this package the single-engine branch of §Engine dispatch contract is only
  reachable by unsetting the variable *inside* the entrypoint (unit-tested).
- `HALOGEN_IMAGE_MODES` is unchanged (`all engine api bench sweep convert
  inspect verify ppl niah`) and stays informational: the v0.22.3 dispatch
  accepts `head`, `profile`, `front-door` and the `halogen` intercept **in
  addition** to the advertised list.
- The wrapper runs bash with `-e`; the exports reach every child process (how
  `flash_serve` receives the tuning/algorithms environment without flags).

## Layer 2 — entrypoint pre-dispatch behaviour

Everything below runs **before** the mode dispatch, for every mode (installed
lines 3–190 and 1524–1536), and is observable on stdout/stderr:

1. `set -euo pipefail` (line 3).
2. **The `halogen` intercept** (line 5): `[ "${1:-}" = halogen ]` → `shift;
   exec $out/opt/halogen/bin/halogen "$@"` — ahead of every export, banner and
   oom line. See the front-door decision (deferral of the bash diagnostic).
3. `export HSA_DISABLE_COREDUMP_ON_EXCEPTION="${…:-1}"`; `ulimit -c 0` (the
   port skips `ulimit`: std-only, invisible on the compared channels).
4. `HALOGEN_AGENT_GUARD` mode parsing/injection (v0.20.5, lines 10–29;
   unchanged — the port's `agent_guard`).
5. **`oom_adj_raise`** (lines 31–45): unchanged from the frozen spec — the
   `0..1000` validation line, the `oom_score_adj <cur> -> <want>: …` line and
   the read-only-`/proc` NOTE. Contract tests set `HALOGEN_OOM_SCORE_ADJ=0`.
6. `ENG_PORT`/`API_PORT`/`BIND` re-derivations (lines 47–49) and
   `export HALOGEN_VERBOSE="${…:-0}"` (line 51).
7. **Checkpoint resolution** (lines 55–82): `HALOGEN_CHECKPOINT` honoured
   (`:-`), else `default_checkpoint /models` — **extended in v0.22.3**: v2,
   else w4b, else `qwen38-flash-next-ht43.hgn`, else `qwen38-27b-ht4.hgn`
   (by file, or by `HALOGEN_DOWNLOAD` matching `*27b*`/`*27B*`), else
   `qwen4-35b-a3b-ht4.hgn` (by file, or by `HALOGEN_DOWNLOAD` matching
   `*qwen4*`/`*Qwen4*`), else v2. The result is exported; the internal
   `LEGACY_W4B` flag feeds only the deferred `legacy_note`.
8. **SOFT engine selection** (line 175): `ENGINE_SOFT=1
   engine_for_checkpoint "$HALOGEN_CHECKPOINT"` — prepares the engine state
   (and, on a successful membership selection, the `HALOGEN_IMAGE_GEOM` /
   `HALOGEN_TOOLS_BIN` / `HALOGEN_MODEL_ID` exports) that step 9 and the
   launching modes consume. A soft refusal is silent; the flash_next defaults
   stand. Full contract in §Engine dispatch contract.
9. **`ctx_info` probe** (lines 177–190, O48): runs
   `${_hg_flash_serve:-$ENGINE_BIN} --ctx-info` (2>/dev/null) and takes the
   first line matching the awk predicate `$1 == "ctx" && NF == 6 && $2..$4, $6
   ~ /^[0-9]+$/ && $5 ~ /^[0-9.]+$/`; `read`s `CTX_NATIVE CTX_SERVED CTX_CAP
   CTX_YARN_CFG CTX_YARN_OPT` (defaults `262144 262144 1048576 0 4`) and
   `export HALOGEN_NATIVE_CTX="$CTX_NATIVE"`. Measured on this host
   (captures `probes/`): `flash_serve` → `ctx 262144 262144 1048576 0 4`
   (exit 0, **no GPU needed**); `flash_serve-qwen4a3` → `ctx 1048576 1048576
   1048576 0 4`. The port's sibling Rust engine does not answer the flag, so
   its probe falls back to the defaults — which equal the reference's reported
   values on this host, so both sides derive the same regime (unit-pinned).
10. `ENG_SLOTS="${HALOGEN_KV_SLOTS:-4}"` (line 192).
11. **Context default** (lines 194–198): `ENG_CTX_DEF=262144`, lowered to
    `CTX_SERVED` when smaller; `ENG_CTX="${HALOGEN_CTX:-$ENG_CTX_DEF}"`.
12. **KV pool** (lines 200–205): `HALOGEN_KV_POOL_POSITIONS` or `ctx*2`
    clamped to `[ctx, 1048576]`.
13. **Max-token capping** (lines 207–224): `BIG_CTX=262144`;
    `BIG_WHY="262144 positions"`, or `"the native 262144"` when
    `CTX_NATIVE == 262144`. Past `BIG_CTX`: the cap note
    `halogen: context $ENG_CTX is past $BIG_WHY: HALOGEN_MAX_TOK $ENG_MAX_TOK
    is capped at 16384 here (a larger prefill arena leaves a 1M KV cache no
    room to stay resident).` (stderr) and, with `HALOGEN_PROMPT_CACHE≠0`,
    `HALOGEN_CACHE_INPLACE=0` and no `HALOGEN_CACHE_FILE`, the snapshot
    export `HALOGEN_CACHE_FILE=/var/tmp/halogen-cache.snapshot` with its own
    note (same `$BIG_WHY` substitution). Then
    `ENG_MAX_TOK = min(ENG_MAX_TOK, ENG_CTX)`.
14. **The context/YaRN gate** (lines 226–251) — three-way in v0.22.3:
    - `CTX_YARN_CFG != 0` (the model's config carries its own static YaRN):
      a `HALOGEN_ROPE_YARN` greater than 1 and different from the config
      factor → refusal (`halogen: HALOGEN_ROPE_YARN=…, but this model's own
      config applies static YaRN (factor …) at every position. Unset
      HALOGEN_ROPE_YARN.`) **exit 2**; `HALOGEN_CTX > CTX_SERVED` → refusal
      (`… is past $CTX_SERVED, the longest context this model supports (its
      config's own static YaRN). Lower HALOGEN_CTX.`) **exit 2**.
    - `CTX_CAP <= CTX_SERVED`: `HALOGEN_CTX > CTX_SERVED` → refusal
      (`halogen: HALOGEN_CTX=$ENG_CTX is past $CTX_SERVED, the longest context
      this model supports in this engine (native $CTX_NATIVE). Lower
      HALOGEN_CTX.`) **exit 2** — the regime the qwen4a3 family puts the
      default engine in (capture `q4-ctx-big-new/`).
    - else `HALOGEN_CTX > CTX_NATIVE` without `HALOGEN_ROPE_YARN` → the
      ladder refusal (`halogen: HALOGEN_CTX=$ENG_CTX is past the native
      $CTX_NATIVE. Contexts up to $CTX_CAP need HALOGEN_ROPE_YARN=<factor>
      ($factors), the model's documented static YaRN, which changes its
      numerics at every position. Set it deliberately, or lower HALOGEN_CTX.`)
      **exit 2**, where `$factors = $((CAP/NATIVE)) for $cap_name`
      (`cap_name` = `1M` for 1048576) plus `, 2 for $((NATIVE*2))` when the
      ratio exceeds 2. For the default regime this is byte-identical to the
      frozen spec's gate (capture `yarn-gate-new/`).
    - Warning (lines 249–251): `CTX_YARN_CFG = 0`, `HALOGEN_ROPE_YARN` set,
      `HALOGEN_CTX <= CTX_SERVED` → `halogen: WARNING: HALOGEN_ROPE_YARN=…
      with HALOGEN_CTX=… at or under the native $CTX_SERVED. Static YaRN
      rescales every position; the model card advises it only when the context
      needs it.` (stderr, continues; capture `yarn-warn-new/`).
15. **`kv_rates`** (lines 244–256, O43): per-geometry KV rate table —
    dense27 `74816/69632/160781653`, qwen4a3 `25280/22528/67108864`,
    else flash_next `29500/26624/120586240`; `HALOGEN_KV8=1` halves
    `KV_PP`/`KV_ROWS` (`41360/36176`, `14456/11704`, `16712/13832`). Ported
    as `kv_rates`/`cache_gib_for`; the `kv_budget_note` assembly that
    consumes it stays deferred (Baseline change §deferrals 1).
16. **Front-end-only flag stripping** (lines 1524–1536): `FE_ONLY_FLAGS`
    grows by exactly **`HALOGEN_RECORD_IDS`** (installed line 1528, between
    `HALOGEN_RECORD_GIB` and `HALOGEN_RECORD_TEXT`) over the v0.20.5 list —
    every `flash_serve` spawn strips the list via `env -u` (the port's
    `FE_ONLY_FLAGS`, 45 entries). The image-only
    `HALOGEN_THINK_PRESENCE_PENALTY` is **not** in the vendored entrypoint
    (see the O47 escalation record).

Mode-dependent helpers invoked per dispatch (not pre-dispatch): `need_ckpt`
(host preflight → `conc_mode_check` → `maybe_download` → HARD `engine_for_
checkpoint` → `delta_setup` → dense27 `HALOGEN_FORK_GIB`/composable guard →
`tuning_plan_copy` → checkpoint existence → `drafter_head`/GGUF/sidecar/
legacy/ngram/vision → `conc_mode_note` → `adapters_setup` →
`dense_stack_defaults` → `kv_budget_note` → `gtt_note`; installed lines
969–1000), `need_tokenizer` (lines 1233–1266, now with the chat-template
family cross-check), `check_defaults`, `wait_for_engine` (lines 1268–1295,
**unchanged** wordings), `engine_watchdog`, `stop_engine`, `wd_gtt_after_exit`
and the NPU helpers. Their ported/deferred split is per-object in
§Concurrency-mode autopilot, §Adapter subsystem, §Delta probe and the module
docs of `crates/cc-launcher/src/lib.rs`.

`need_tokenizer`'s v0.22.3 addition (lines 1248–1267): with
`HALOGEN_CHAT_TEMPLATE` unset, a `chat_template.jinja` present and the
checkpoint file present, `grep -q '<|im_start|>tool'` classifies the template
as Qwen4, `'<tool_response>'` as Qwen3; against the selection's geometry —
the entrypoint reads the internal `${ENGINE_GEOM:-flash_next}`, set by the
most recent `engine_for_checkpoint` call — every wrapper-reachable path leaves
the internal and the exported (`${HALOGEN_IMAGE_GEOM:-flash_next}`) variables
equal (the membership branch exports both or refuses/exits before this
point; the single-engine branch seeds the internal from the same env var and
never exports), so the port's exported-variable read is observationally
equivalent: `qwen4a3:qwen3` → two-line refusal exit 1; `qwen4a3:*` → the
`generation_config.json` NOTE (stderr, continues); `*:qwen4` → two-line
refusal exit 1. Unreachable without a tokenizer mount — unit-tested.

## Engine dispatch contract (O39–O41)

Installed lines 84–174. Four pieces: the header sniff, the decision table,
the membership gate and the refusal UX.

### `hgn_model_id` (lines 84–88)

```
[ -r "$1" ] || return 0
[ "$(head -c 4 "$1" 2>/dev/null)" = "HGN1" ] || return 0
dd if="$1" bs=1 skip=40 count=64 2>/dev/null | tr -d '\000'
```

The model id is the 64-byte NUL-padded window at offset 40 with **every** NUL
removed (not just trailing padding); an unreadable file, a missing magic or an
all-NUL window all yield `""`. The layout (magic `HGN1` @0, id @40 width 64)
is modelled in `crates/cc-flash-serve/src/hgn.rs` (`Header` doc, confirmed
against the real reference checkpoint); the launcher **duplicates the minimal
consts locally** (task-brief sanctioned) rather than depend on a sibling
crate.

### The decision table (`engine_for_checkpoint`, lines 108–174)

Every call first resets the state to the defaults (`ENGINE_GEOM=flash_next`,
`ENGINE_BIN=…/bin/flash_serve`, `ENGINE_TOOLS=…/bin/halogen-tools`,
`NGRAM_TABLE_NAME=qwen38-flash-next-ngram.hgn`). Then:

**A. Single-engine branch** — `HALOGEN_IMAGE_ENGINES` unset/empty:
`ENGINE_GEOM="${HALOGEN_IMAGE_GEOM:-flash_next}"`; for `qwen4a3` only:
`NGRAM_TABLE_NAME=qwen4-35b-a3b-ht4-ngram.hgn`, `HALOGEN_MODEL_ID` defaulted
to `halogen-qwen4-35b-a3b` when unset; the file is classified — `*.gguf`
names take the pseudo-id `a GGUF`, an existing file is sniffed — and any id
that is neither empty nor `qwen4-35b-a3b*` refuses (hard):
`halogen: <basename> is not a Qwen4-35B-A3B checkpoint (it is <id>); this
build serves qwen4-35b-a3b-ht4.hgn only.` exit 1. **No membership check, no
family rename, no `HALOGEN_IMAGE_GEOM` export** on this branch. (Unreachable
through the package wrapper — Baseline change §deferrals 4.)

**B. Membership branch** — classification of `$f` (first matching arm wins):

| Arm (bash `case` on the id, or the path) | Geometry | Notes |
|---|---|---|
| `*.gguf` (path) | `flash_next` | no sniff, GGUF trunks are the base engine's |
| existing file, `hgn_model_id` = `""` | — | refuse: `is not a halogen checkpoint (no HGN1 header) nor a GGUF.` |
| `qwen3.8-flash-next-mtp*` / `-ngram*` / `-vision*` / `-drafter*` / `qwen3.8-27b-vision*` | companion | `ENGINE_COMPANION_OK=1` → `dense27` when the id starts `qwen3.8-27b-`, else `flash_next`; otherwise refuse `is a companion file (<id>), not a model checkpoint.` |
| `qwen3.8-flash-next*` | `flash_next` | |
| `qwen3.8-27b-*` | `dense27` | |
| `qwen4-35b-a3b*ngram*` / `*mtp*` / `*vision*` / `*drafter*` | companion | `ENGINE_COMPANION_OK=1` → `qwen4a3`; otherwise the same companion refusal |
| `qwen4-35b-a3b*` | `qwen4a3` | |
| `Qwen/Qwen3.8-27B*` / `Qwen3.8-27B*` | — | refuse: `is a Qwen3.8-27B file in halogen 0.1.x's format (<id>); the halogen:0.1.4 image serves it, this one serves the 27B from qwen38-27b-ht4.hgn.` |
| `""` (absent file, or all-NUL window) | filename fallback | basename `qwen38-27b-*.hgn` → `dense27`; `qwen4-35b-a3b-*.hgn` → `qwen4a3`; else `flash_next` |
| anything else | — | refuse: `declares the model "<id>", which no engine in this image serves.` |

**Membership gate:** `case " ${HALOGEN_IMAGE_ENGINES} " in *" $geom "*)` —
space-padded substring containment. A miss refuses:
`needs the $geom engine, which this image does not carry.`

**Accept side effects** (membership branch only, on a pass):
`ENGINE_GEOM=$geom`; for `geom != flash_next` the family rename
`ENGINE_BIN=$out/bin/flash_serve-$geom`, `ENGINE_TOOLS=$out/bin/halogen-tools-
$geom`; **export** `HALOGEN_IMAGE_GEOM=$geom` and `HALOGEN_TOOLS_BIN=
$ENGINE_TOOLS`; `dense27` defaults `HALOGEN_MODEL_ID=halogen-qwen3.8-27b`
(when unset); `qwen4a3` sets `NGRAM_TABLE_NAME=qwen4-35b-a3b-ht4-ngram.hgn`
and defaults `HALOGEN_MODEL_ID=halogen-qwen4-35b-a3b`.

### The refusal UX (`engine_refuse`, lines 90–98)

Hard refusals print to **stderr** and **exit 1**:

```
halogen: <basename of the file> <reason>
  this image serves Qwen3.8-Flash-Next (qwen38-flash-next-v2.hgn and its other published files) and Qwen3.8-27B
  (qwen38-27b-ht4.hgn, from peonist-ai/halogen-qwen3.8-27b-ht4); name one with -e HALOGEN_CHECKPOINT=/models/<file>
```

plus a fourth line **iff** `qwen4a3` is in `HALOGEN_IMAGE_ENGINES`:

```
  It serves Qwen4-35B-A3B too (qwen4-35b-a3b-ht4.hgn, with its lookup table qwen4-35b-a3b-ht4-ngram.hgn beside it).
```

Under `ENGINE_SOFT=1` the refusal is silent and the caller's `return 0` leaves
the reset defaults standing (both captured: `inspect-junk-new/` shows the
four-line form with the default membership; `memb-fnonly-new/` shows the
three-line form with `HALOGEN_IMAGE_ENGINES=flash_next`).

### Call sites (hard vs soft, companion policy)

| Site | Invocation | Effect on refusal |
|---|---|---|
| top level, every mode (line 175) | `ENGINE_SOFT=1 engine_for_checkpoint "$HALOGEN_CHECKPOINT"` | silent; defaults stand |
| `need_ckpt` (all/engine/bench/sweep, line 975) | `engine_for_checkpoint "$HALOGEN_CHECKPOINT"` | print + exit 1 (masked by host preflight on a GPU-less host) |
| `inspect`/`verify`/`ppl`/`niah` arm (line 2503) | `ENGINE_COMPANION_OK=1 engine_for_checkpoint "$_hg_eng"` | print + exit 1 — **before** the tools/python exec |
| `head` dump/rounds, `profile` (lines 2560, 2589) | `ENGINE_COMPANION_OK=1 engine_for_checkpoint "$FILE"` | print + exit 1 |
| `head pick` (line 2546) | `engine_for_checkpoint "$FILE"` (**no** companion knob) | print + exit 1 |

### `verify` quirks (lines 100–107, 2505–2517)

- `verify_engine_file`: the dispatch target is the argument following any
  `--base` (last wins); absent that, it is the inspected file — **unless** the
  file's header id is exactly `qwen3.8-27b` and `HALOGEN_CHECKPOINT` is set,
  in which case the checkpoint stands in.
- `--measure` in the forwarded tail → refusal (stderr, **exit 2**):
  ``halogen verify: --measure runs from the host: `halogen verify <basename>
  --measure` (this image checks the file; the measurement is the toolkit's)``
  — checked **after** the dispatch selection.
- The tools argv becomes `verify FILE --served "$HALOGEN_CHECKPOINT" <tail>`.
- `ppl`/`niah` run the same selection on `FILE` before their Python tail
  (their `check_ngram_table` leg consumes `HALOGEN_CHECKPOINT="$FILE"`).

### Family binary resolution (port side)

The selection stores **family names** (`flash_serve`,
`halogen-tools-qwen4a3`, …); exec sites resolve them through the port's
documented chain — `COLD_CATHODE_<FAMILY>` override → `_hg_flash_serve`
(engine only; the reference's `${_hg_flash_serve:-$ENGINE_BIN}` precedence)
/ `_hg_tools` (the `head`/`profile` helper sites and `gguf_file_type`) →
sibling of the running executable → `PATH`. `HALOGEN_TOOLS_BIN` exports the
resolved tools path (else the family name under the executable's directory —
the `$out/bin` layout the store path stands for). The `convert` mode keeps
executing the **base** `flash_serve` (installed line 2487: no family switch —
verified), as does the pre-v0.22.3 port.

## Concurrency-mode autopilot (O42)

Installed lines 755–856; gated inside `need_ckpt` **after** host preflight —
on a GPU-less host the preflight masks the whole surface (captures
`conc-bogus-new/`, `conc-one-noenv-new/`: banner + preflight refusal only),
so the port reproduces the wordings and exit codes and the unit tests pin
them; no live matrix case is honest here.

- `conc_mode_check` (781–809): unset/empty → `conc_mode_auto`; `0` → pass;
  `1` → the combination gauntlet; anything else →
  `halogen: HALOGEN_CONC_MODE=<v> is not a setting: use 1 for the concurrency mode, or leave it unset`
  **exit 1**.
- `conc_mode_auto` (762–780): the first applicable reason —
  `HALOGEN_HT_TG_DEC=<v> is set` / `HALOGEN_TICK_TG=<v> is set` (each
  set-and-≠1), `HALOGEN_MTP=<v> turns drafting off` (matching `0*`),
  `<basename> is not in this server's current format` (checkpoint
  `*.gguf` or `*/qwen38-flash-next-w4b.hgn`), or `the mode has not been
  measured on this model (the <geom> engine)` (exported geometry outside
  `{flash_next, qwen4a3}`) — sets the internal `CONC_AUTO=1`, exports
  `HALOGEN_CONC_MODE=0` and prints
  `halogen: the concurrency mode is off for this start: <reason> (HALOGEN_CONC_MODE=0 says so explicitly).`
  (stderr), or exports `HALOGEN_CONC_MODE=1` silently.
- `conc_mode_check`'s `1` gauntlet: drafting overrides accumulate →
  `halogen: HALOGEN_CONC_MODE=1 cannot be combined with<bad>.` +
  `  The concurrency mode decides that itself and the engine would ignore the value given.` +
  `  Unset it, or unset HALOGEN_CONC_MODE to keep it. Not starting.`
  **exit 2**; `HALOGEN_MTP=0*` → the four-line drafting-off refusal
  **exit 2**; a GGUF/w4b checkpoint → `conc_mode_file_refuse` **exit 2**:
  `halogen: HALOGEN_CONC_MODE=1 needs a checkpoint in this server's current format (the default, qwen38-flash-next-v2.hgn, is one), and this start serves <ckpt>.` +
  `  With that file the concurrency mode would serve no more requests together than the default mode does.` +
  `  Unset HALOGEN_CONC_MODE, or point HALOGEN_CHECKPOINT at a current file. Not starting.`
- `conc_mode_note` (810–829): with the mode on and a current-format
  checkpoint, the stdout announcement
  `halogen: concurrency mode ON (<source>): up to 8 requests at a time are served with drafting, 9 to 16 together without it; this start has <slots> slots (HALOGEN_KV_SLOTS: how many requests are served at once). A reply can differ from the reply of a start with HALOGEN_CONC_MODE=0.`
  (`<source>` = `the default; HALOGEN_CONC_MODE=0 turns it off` when auto,
  else `HALOGEN_CONC_MODE=1`); an auto-decided start over a GGUF flips to 0
  with the off line; an explicit `1` over one is refused (exit 2). The
  `ckpt_facts`/`CK_OWN_PREC` leg is deferred (engine probe).
- `conc_mode_defaults` (830–856): the export set — `HALOGEN_NGRAM_DEC_EARLY`
  (current-format only), and for mode 1: `HALOGEN_CONC_HEADS=1`,
  `HALOGEN_TICK_ONE` (7 on qwen4a3, else 3), `HALOGEN_HT_TG_RING=1`,
  `HALOGEN_CONC_SHAPE=mode`, `HALOGEN_JHEAD_LAST_ROW=1`, `HALOGEN_HT_INT`
  (0 when the **exported** geometry is outside `{flash_next, qwen4a3}`, else
  3); qwen4a3 adds `HALOGEN_WIDE_PASS=1307967`, `HALOGEN_HT_WIDE_TILE=2`,
  `HALOGEN_HT_DN889=1`; `{flash_next, qwen4a3}` add `HALOGEN_PLD_SAMPLED=1`
  (all `:-` defaults). `qwen4a3` forces `cur=0` (the mode is off for the
  MoE family).

## Adapter subsystem, launcher side (O44)

Installed lines 857–900, invoked at the tail of `need_ckpt`. Ported: the
`<checkpoint-dir>/adapters` existence guard, the GGUF skip, the non-27B
notice (`halogen: adapters are served on Qwen3.8-27B only; <dir> is not read
on this model`, stderr, continues) and the mutual-exclusion refusal —
`HALOGEN_CONC_MODE=1`, a non-zero `HALOGEN_HT_INT`,
`HALOGEN_COMPOSABLE_CONTEXT=1` or `HALOGEN_LORA` accumulate into
`halogen: <dir> holds adapters, and they cannot be served together with <bad>.` +
`  Unset <bad> (HALOGEN_CONC_MODE=0 keeps the default mode), or move the adapters/ folder away. Not starting.`
**exit 1**. Deferred: the `lora_to_hgn.py --scan … --cache … --max 8 --json`
execution, the `/tmp/halogen-adapters` fallback, the
`HALOGEN_ADAPTERS`/`HALOGEN_ADAPTERS_INFO` exports and the loaded/refused
summary line (all need a real dense27 checkpoint plus the Python scan; the
front-end consumes them — deliver-via-bump territory). The dense27-only
`HALOGEN_FORK_GIB=3` default and the composable-context refusal
(`need_ckpt`, lines 979–984) ARE ported. `head_trunk_defaults` (912–926) is
ported with its notice line (`halogen head: the server's trunk for <basename>:
HALOGEN_HT_INT=<v or 0>`, stderr); its `ckpt_facts`-guarded `HALOGEN_HT_INT=3`
leg is deferred.

## Delta probe (O48)

Installed lines 927–967. `delta_check_line` runs
`${_hg_flash_serve:-$ENGINE_BIN} --delta-check "$HALOGEN_CHECKPOINT"`
capturing merged output and rc; `delta_setup` (skipped for a missing file or
a GGUF) interprets it: rc 1 → silent pass; a `delta <name> <bytes>` line
selects the base; rc 0 → the stdout notice
`halogen: <basename> is a fine-tune's changed tensors over <name> (beside it, its identity verified)`;
rc 2 → the two-line `…changes over <name>, which is not in <dir>.` /
`  Put the published <name> beside it, or start once with HALOGEN_DOWNLOAD set and the volume read-write.`
refusal **exit 1**; rc 3 → the made-over-a-different-base refusal
**exit 1**; anything else → `halogen: <basename> cannot be read as a delta:
<why>` **exit 1** (`<why>` = the first three non-`delta` lines). The rc-2
`hf download` fetch leg is **deferred** (network + a models-volume write);
the port announces nothing and falls to the same refusal. The `head`/
`profile` arms invoke `delta_setup >&2` (every line routed to stderr);
`need_ckpt` leaves it on stdout. Unreachable without real checkpoints —
unit-tested at the string level.

## Head / profile / front-door routers (O62-adjacent)

Installed lines 2528–2597. Both `head` and `profile` banner on **stderr**
(they joined the stderr mode list at line 2360).

| Mode | Input | Behaviour | Exit |
|---|---|---|---|
| `head` | verb ∉ {dump, rounds, pick} (incl. no verb) | `halogen head[ <verb>]: this step runs in the halogen-studio image (the kit); this image runs only the engine's steps: head dump, head rounds, head pick` (stderr) | 2 |
| `head …` | checkpoint missing | `halogen head: <ckpt> is not there (mount the models volume and set HALOGEN_CHECKPOINT)` — note: **this** form, not the inspect form | 1 |
| `head pick` | checkpoint present | `unset HALOGEN_DOWNLOAD`; delta probe (stderr); HARD selection **without** the companion knob; drafter leg deferred; then the overlay verdict on stdout (`none`, or `$HALOGEN_CK_OVERLAY`) | 0 |
| `head dump/rounds` | GGUF checkpoint | `halogen head: <basename> is a GGUF; the head kit reads an HGN checkpoint: convert it first (\`convert IN.gguf OUT.hgn\`) and name the .hgn` | 1 |
| `head dump/rounds` | otherwise | companion-OK selection → refusals per §Engine dispatch; tuning copy; ngram leg deferred; trunk notice; exec `${_hg_tools:-$ENGINE_TOOLS} head-dump|head-rounds <ckpt> [--depth 7 --gen 512] <tail>` | tools' rc |
| `profile` | verb ∉ {count, check} | `halogen profile[ <verb>]: this image runs only the engine's steps, profile check and profile count; the rest is the kit's (run \`halogen profile\`)` | 2 |
| `profile …` | checkpoint missing | `halogen profile: <ckpt> is not there (mount the models volume and set HALOGEN_CHECKPOINT)` | 1 |
| `profile …` | GGUF checkpoint | `halogen profile: <basename> is a GGUF; profile an HGN checkpoint: convert it first (\`convert IN.gguf OUT.hgn\`) and name the .hgn` | 1 |
| `profile …` | dense27 geometry | `halogen profile: <basename> is a dense model: it has no routed experts to profile` | **3** |
| `profile check` | selected | `halogen profile: <basename>: routed experts to count` (stdout) | 0 |
| `profile count` | selected | tuning copy; ngram/trunk legs; exec `${_hg_tools:-$ENGINE_TOOLS} route-count <ckpt> <tail>` | tools' rc |
| `front-door` | — | `exec cat "${_hg_front_door:-$out/opt/halogen/bin/halogen}"` — on the nix package the target is absent, so `cat` emits `<kit path>: No such file or directory` and the port's identical spawn reproduces it byte-for-byte (store paths normalise) | cat's rc (1 here) |
| `halogen …` | argv[1] intercept (line 5) | `shift; exec $out/opt/halogen/bin/halogen "$@"` — kit absent: bash prints `<entrypoint>: line 5: <kit>: No such file or directory`; the port emulates the exec (127) without fabricating the shell diagnostic; matrix-deferred | 127 here |

The `text_only_mode` notice (`halogen <mode>: HALOGEN_VISION_TOWER is ignored
in this mode (text only)`, stderr + unset) fires for `head`/`profile`/
`bench`/`sweep`/`inspect`/`verify`/`ppl`/`niah` as before.

## The dispatch table (re-based)

`argv[1]` selects the mode (default `all`; an empty argument also selects
`all`). **Banner rule** (lines 2359–2362): modes
`inspect|verify|ppl|niah|head|profile|front-door|halogen` print
`halogen: halogen-flash-server ${HALOGEN_IMAGE_VERSION:-unknown}, mode <mode>`
to **stderr**; every other mode prints the same line with `${1:-all}` to
**stdout**. (`halogen` never reaches the banner — the line-5 intercept takes
it first; the arm is kept for faithfulness.)

| Mode | Serves via | Behaviour (installed lines) | Exit codes |
|---|---|---|---|
| `all` (default) | `$ENGINE_BIN` family + `serve_api.py` (+ optional NPU) | (2367–2410) NPU-alone branch, then `need_ckpt; need_tokenizer; check_defaults`, optional NPU engine, spawn `env "${ENGINE_ENV_U[@]}" ${_hg_flash_serve:-$ENGINE_BIN} --ck … --port … --bind 127.0.0.1 --slots … --ctx … --max-tok … --kv-pool … &`, `halogen: waiting for engine on $ENG_PORT (cold load can take minutes)`, `wait_for_engine`, spawn serve_api (`--host ::` in the reference; the port keeps its `HALOGEN_API_BIND` override, default `::`), watchdog, `wait -n` loop | 0 clean stop; engine rc; 1 engine never up; preflight/conc/dispatch refusals per §Layer 2 |
| `engine` | `$ENGINE_BIN` family | (1541–1560) `start_engine`: `need_ckpt`, memlock note (deferred), spawn with `--bind "$BIND"`, wait, report | engine's rc |
| `api` | `serve_api.py` | (1593–1605) `need_tokenizer` (now with the family cross-check), `check_defaults`, `exec python3 serve_api.py --tokenizer … --engine "${HALOGEN_ENGINE:-127.0.0.1:$ENG_PORT}" --host :: --port … --max-tokens-cap … --context … --queue-timeout …` | python's rc; 1 tokenizer refusal |
| `bench` | engine + api + `bench-serving.py` | (2411–2470) as before, except the `/health` poll now runs `${_hg_healthcheck:-$out/bin/halogen-healthcheck} api` (O50 consumer side; deferred here) and the refusal line `halogen bench: the front-end never answered /health on $API_PORT after 300s.` | tool's rc; 1 never answered |
| `sweep` | engine + api + `halogen-bench.py` | same preamble; forwards remaining args | tool's rc |
| `convert IN.gguf OUT.hgn` | base `flash_serve --repack` | (2471–2492) unchanged mechanics: two-arg requirement → 3-line usage **exit 2**; `IN` exists (`is not there (mount the models volume and name a file inside it)`, exit 1); `GGUF` magic (`is not a GGUF (its first bytes are not GGUF)`, exit 1); `OUT` dir writable (`cannot write into $OUTDIR (is the volume mounted read-write?)`, exit 1); `need_head`; the repack line; done/failed lines. **Not family-switched** (line 2487 execs the base binary) | 2 / 1 / repack rc |
| `inspect [FILE] …` | `$ENGINE_TOOLS` family | (2493–2530) `text_only_mode`; FILE = first non-flag arg else `$HALOGEN_CHECKPOINT`; existence (`halogen inspect: <FILE> is not there (mount the models volume and name a file inside it, or set HALOGEN_CHECKPOINT)`, exit 1); **HARD companion-OK selection** (refusals per §Engine dispatch); exec `$ENGINE_TOOLS inspect FILE <tail>` | selection 1; tools' rc |
| `verify [FILE] …` | `$ENGINE_TOOLS` family | as `inspect` plus the §verify quirks (`--base` target, `--measure` refusal exit 2, `--served` prepend) | selection 1/2; tools' rc |
| `ppl` / `niah [FILE] …` | `halogen_tools.py` | (2493–2530 + Python tail) selection on FILE, tuning copy, GGUF → `need_head` else the ngram leg, the environment line (`halogen <mode>: <FILE> under this image's engine environment (tuning plan: …; quality sidecar: …; trunk pinned: …)`, stderr), `need_tokenizer`, `exec python3 halogen_tools.py <mode> FILE --tokenizer … <tail>` | selection 1; tool's rc |
| `head …` / `profile …` / `front-door` / `halogen …` | kit / tools | §Head / profile / front-door routers | per table |
| `npu` | — (retired) | (2597) the retirement line (unchanged wording) then the general usage | 2 |
| anything else | — | general usage (below) | 2 |

### Exact usage strings

General (stdout modes print the banner first; usage goes to **stderr**),
v0.22.3 verbatim (line 2598 — adds `halogen COMMAND …`, `head SUBCOMMAND …`,
`profile count …`, `front-door`):

```
usage: entrypoint.sh [all|engine|api|halogen COMMAND ...|bench|sweep|convert IN.gguf OUT.hgn|inspect|verify|ppl|niah [FILE] ...|head SUBCOMMAND ...|profile count ...|front-door]
```

The literal `entrypoint.sh` name is kept verbatim in `cold-cathode` (the
frozen spec's recommendation, reaffirmed at the re-base). The `convert`
usage (3 lines, stderr, exit 2) is unchanged from the frozen spec.

## Env-var → binary mapping (re-based additions)

| Env var | Consumed as |
|---|---|
| `HALOGEN_CHECKPOINT` | as before, plus the dispatch input (`engine_for_checkpoint`, `hgn_model_id`, the conc-format gate, `delta_setup`, the adapters dir anchor) |
| `HALOGEN_IMAGE_ENGINES` | the membership list (wrapper default `flash_next qwen4a3`); empty selects the single-engine branch; also conditions the refusal UX's fourth line |
| `HALOGEN_IMAGE_GEOM` | the single-engine geometry selector; **exported** by a successful membership selection and read back by `conc_mode_auto`/`_defaults`, `adapters_setup`, `head_trunk_defaults` and `need_tokenizer`'s family check |
| `HALOGEN_TOOLS_BIN` | **exported** by a successful membership selection (the resolved family tools path) for the convert/ppl-side consumers (O41/O63) |
| `HALOGEN_NATIVE_CTX` | **exported** by the `--ctx-info` probe (the regime's native value) |
| `HALOGEN_CONC_MODE` | the concurrency gate (`need_ckpt`); auto-decided when unset/empty |
| `HALOGEN_HT_TG_DEC` / `HALOGEN_TICK_TG` / `HALOGEN_MTP` | drafting overrides consulted by `conc_mode_auto`/`_check` |
| `HALOGEN_IMAGE_MODES` | informational, unchanged |
| `HALOGEN_RECORD_IDS` | FE_ONLY (stripped from engine spawns) |
| `_hg_front_door` | the `front-door` cat target override |
| `_hg_tools` | the tools-helper override (`head dump/rounds`, `profile route-count`, `gguf_file_type`) |
| `_hg_healthcheck` | the bench `/health` poll override (deferred consumer) |
| the pre-existing table | unchanged (`HALOGEN_PORT/BIND/API_PORT/KV_SLOTS/KV_POOL_POSITIONS/CTX/MAX_TOK/MAX_TOKENS_CAP/QUEUE_TIMEOUT/TOKENIZER/MTP_HEAD/ENGINE/IMAGE_VERSION`, the FE_ONLY list, the `_hg_*` indirection set) |

## Ground truth (this host, 2026-12-14)

Host facts: **no `/dev/kfd`, no `/dev/dri`** (the sysfs topology reports
`gfx_target_version 110501` at node 1, but the device-node check fires
first), `/models` absent, `/tokenizer` absent; every capture ran under
`env -i PATH=… HALOGEN_OOM_SCORE_ADJ=0` (+ the case's own variables), so no
oom line appears. Consequence: the launching modes (`all`/`engine`/`bench`/
`sweep`) die at host preflight — deterministic, side-effect-free, but kept
**deferred** in the matrix because on a GPU host they would really launch.
Store paths below normalise to `<out>`/`<nix-store>`; full transcripts in
`.tmp/drift-0.22.3/launcher-new/`.

| Invocation | stdout | stderr | exit |
|---|---|---|---|
| `(no args)` / `all` / `engine` / `bench` / `sweep` | `halogen: halogen-flash-server 0.22.3, mode <mode>` | the two `/dev/kfd` preflight lines + `halogen: this container cannot run the server as started; nothing was downloaded or loaded.` | 1 |
| `bogus` / `--help` / `--version` | banner `mode bogus` | general usage (v0.22.3 text) | 2 |
| `npu` | banner `mode npu` | retirement line + general usage | 2 |
| `""` (empty mode) | banner `mode all` | (as `all`) | 1 |
| `api` | banner `mode api` | the four `no tokenizer.json in /tokenizer` lines | 1 |
| `convert` | banner `mode convert` | convert usage (3 lines) | 2 |
| `convert <junk>` | banner | `halogen convert: <junk> is not a GGUF (its first bytes are not GGUF)` | 1 |
| `convert <gguf fixture> <out>` | banner | `halogen: no draft head at <fixtures>/qwen38-flash-next-mtp.hgn` + 3 guidance lines | 1 |
| `inspect` | *(empty — stderr modes)* | banner `mode inspect` + `halogen inspect: /models/qwen38-flash-next-v2.hgn is not there (…)` | 1 |
| `inspect <junk.bin>` | *(empty)* | banner + the four-line no-HGN1 refusal (`halogen: junk.bin is not a halogen checkpoint (no HGN1 header) nor a GGUF.` + guidance + the Qwen4 line) | 1 |
| `inspect <stub.gguf>` with `HALOGEN_IMAGE_ENGINES=qwen4a3` | *(empty)* | banner + `halogen: stub.gguf needs the flash_next engine, which this image does not carry.` + the guidance lines **including** the Qwen4 line (its condition is membership of `qwen4a3`, which holds here — capture `memb-qwenonly-new/`) | 1 |
| `verify <junk.bin> --base <absent>` | *(empty)* | banner + the tools' `FAIL …: shorter than a header` / `verify: REFUSED: …` (tools-exec surface — deferred in the matrix; the tools side owns parity) | 1 |
| `verify <stub.gguf> --measure` | *(empty)* | banner + ``halogen verify: --measure runs from the host: `halogen verify stub.gguf --measure` (this image checks the file; the measurement is the toolkit's)`` | 2 |
| `ppl <junk.bin>` | *(empty)* | banner + the four-line no-HGN1 refusal | 1 |
| `head` / `head frobnicate` | *(empty)* | banner `mode head` + the kit-verbs refusal (exit 2 wording per §routers) | 2 |
| `head dump/rounds/pick` (no checkpoint) | *(empty)* | banner + `halogen head: /models/qwen38-flash-next-v2.hgn is not there (mount the models volume and set HALOGEN_CHECKPOINT)` | 1 |
| `head dump` with `HALOGEN_CHECKPOINT=<stub.gguf>` | *(empty)* | banner + the GGUF head-kit refusal | 1 |
| `profile` / `profile frobnicate` | *(empty)* | banner + the kit refusal | 2 |
| `profile count` (no checkpoint / GGUF ckpt) | *(empty)* | banner + the missing / GGUF refusals | 1 |
| `front-door` | *(empty)* | banner `mode front-door` + `cat: <out>/opt/halogen/bin/halogen: No such file or directory` | 1 |
| `halogen version` | *(empty)* | `<out>/libexec/halogen-entrypoint.sh: line 5: <out>/opt/halogen/bin/halogen: No such file or directory` (bash diagnostic — matrix-deferred) | 127 |
| `bogus` + `HALOGEN_CTX=524288` | *(empty)* | the cap note (`past the native 262144`) + the ladder refusal | 2 |
| `bogus` + `HALOGEN_CTX=524288 HALOGEN_ROPE_YARN=2` | banner `mode bogus` | the cap note + general usage | 2 |
| `bogus` + `HALOGEN_ROPE_YARN=4` | banner | the WARNING line + general usage | 2 |
| `bogus` + `HALOGEN_IMAGE_VERSION=9.9` | banner `0.22.3` | general usage (pin held) | 2 |
| `bogus` + `HALOGEN_CHECKPOINT=/nope/qwen4-35b-a3b-t.hgn` + `HALOGEN_CTX=2097152` | *(empty)* | the cap note with `past 262144 positions` (the qwen4a3 regime's `BIG_WHY`) + `halogen: HALOGEN_CTX=2097152 is past 1048576, the longest context this model supports in this engine (native 1048576). Lower HALOGEN_CTX.` | 2 |
| `bogus` + `HALOGEN_CHECKPOINT=/nope/qwen38-27b-t.hgn` | banner `mode bogus` | general usage (the soft dense27 refusal is silent) | 2 |
| `bogus` + `HALOGEN_IMAGE_ENGINES=` | banner | general usage (the wrapper's `:-` default refills the list) | 2 |
| `flash_serve --ctx-info` (probe, no GPU) | `ctx 262144 262144 1048576 0 4` | *(empty)* | 0 |
| `flash_serve-qwen4a3 --ctx-info` | `ctx 1048576 1048576 1048576 0 4` | *(empty)* | 0 |

## Exit-code summary (re-based)

| Code | Context |
|---|---|
| 0 | clean shutdown; tool success in exec modes; `head pick` overlay verdict; `profile check` |
| 1 | preflight refusal; missing checkpoint/tokenizer/head; **every engine-dispatch refusal**; conc file-refusal's callers… (see 2); adapters mutual exclusion; delta verdicts 2/3/*; GGUF head/profile refusals; `front-door`'s missing kit (cat's rc) |
| 2 | unknown mode; retired `npu`; `convert` usage; the context/YaRN gate; conc bad-combination and file refusals; `head`/`profile` verb refusals; `verify --measure` |
| 3 | `profile` on a dense27 geometry (no routed experts) |
| 127 | the `halogen` intercept with the kit absent (emulated exec) |
| child's rc | `api`/`convert`/`inspect`/`verify`/`ppl`/`niah`/`head dump|rounds`/`profile count` propagate the exec'd program's status |

## Open questions (escalate to the orchestrator)

1. ~~Appendix A path variance~~ — closed by the re-base (the live wrapper is
   the contract; `HALOGEN_IMAGE_ENGINES` recorded in Layer 1).
2. ~~Usage string~~ — closed: `entrypoint.sh` kept verbatim, v0.22.3 text.
3. ~~oom_score_adj in contract tests~~ — closed: the matrix sets
   `HALOGEN_OOM_SCORE_ADJ=0` in every case.
4. **O47 image-vs-tag drift** — the vendored nix entrypoint lacks
   `model_sampling_defaults`; ported-or-not is an orchestrator call (this
   spec ports the vendored package; see the Baseline change record).
5. **`halogen`-intercept diagnostic** — whether to fabricate bash's
   `<entrypoint>: line 5: …` exec diagnostic for byte-parity (this spec: no;
   the case stays deferred).
6. The sibling specs (`halogen-tools.md`, `halogen-npu.md`,
   `halogen-healthcheck.md`) are owned by the concurrent lanes; this spec
   cross-references them only for the exec-target contracts.

## Method and limitations

- **This re-base**: plain-source transcription of the installed 0.22.3
  artifacts (hashed above) + the runtime capture suite
  (`.tmp/drift-0.22.3/launcher-new/`: 42 labels × {0.22.3, 0.20.5} wrappers,
  12 further v0.22.3-only labels, the 29-case `smoke.sh` suite and the
  engine probes, under the harness's env discipline) + the committed evidence
  directory. Where the reference needs a real checkpoint/GPU to proceed
  further, the refusal surface is mirrored and the deeper shape is recorded
  as deferred (§Baseline change).
- The entrypoint's deep validation logic (download planning, GGUF/sidecar
  checks, NPU pin verification, watchdog internals, the adapters' Python
  scan) is summarised here; the installed file itself is the normative text,
  and matrices cite the sections above.
- Synthetic `HGN1` fixtures for the dispatch decision table live in the
  crate's unit tests (`crates/cc-launcher` `.tmp/` scratch, per repo
  convention) — the committed `@fixture` corpus carries no `.hgn` files, so
  the live matrix exercises the sniff refusals through `junk.bin`/`stub.gguf`
  and the membership gate through `HALOGEN_IMAGE_ENGINES`; the positive
  selection paths are unit-pinned.