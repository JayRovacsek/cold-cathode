//! `cold-cathode` implementation library (plan §3: `cc-launcher` →
//! `cold-cathode`): Rust port of the halogen-flash-server launcher. The
//! binary target (`src/main.rs`) is a thin wrapper over this crate so the
//! contract-test harness can depend on it and receive
//! `CARGO_BIN_EXE_cold-cathode`.
//!
//! Frozen contract: `docs/analysis/specs/launcher.md` — the transcription of
//! the v0.18.21 makeWrapper (`$out/bin/halogen-flash-server`) and the
//! `$out/libexec/halogen-entrypoint.sh` it execs. The spec's recommendations
//! are followed verbatim: the usage strings keep the literal program name
//! `entrypoint.sh`, and `HALOGEN_IMAGE_VERSION` is a hard assignment
//! (`0.18.21`, not overridable from the environment).
//!
//! Layer 1 (the makeWrapper env contract) is applied first: every variable
//! from the spec's verbatim wrapper is exported with `${VAR:-default}`
//! semantics (a set-but-empty variable also takes the default). The three
//! path defaults where the plan's Appendix A and the live wrapper differ
//! (`HALOGEN_MATMUL_TUNING_FILE`, `HALOGEN_DRAFT_VOCAB_FILE`, `_hg_hf`) use
//! the live wrapper values: the spec declares the live wrapper the contract
//! ("Variance vs the plan's Appendix A").
//!
//! # v0.20.5 launcher additions (objectives O1–O8)
//!
//! The vendored package is bumped to v0.20.5; the entrypoint additions of
//! that release are ported here: the `HALOGEN_AGENT_GUARD` mode parsing and
//! model injection (O1), the v0.20.5 `cache_gib` reply-end accounting (O2,
//! exposed as `cache_gib` while the rest of `kv_budget_note` stays
//! deferred), the new `FE_ONLY_FLAGS` entries (O3), the `--host ::` API bind
//! (O4), the NPU `vis`/`aud` part handling (O5), the bundled-XRT helpers
//! (O6), the NPU stall watchdog (O7) and the rc-76 host-floor backoff (O8).
//! The rest of the NPU orchestration (`start_npu_engine`, `npu_launch`,
//! `npu_preflight`) remains deferred; these helpers are its ported pieces.
//!
//! # v0.22.3 launcher additions (objectives O39–O50) — multi-engine dispatch
//!
//! The vendored package is bumped to v0.22.3
//! (`/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3`;
//! the 0.20.5 output `lyvyw7njybryws0gizlvxpx337p33xnh` stays readable for
//! drift diffs). The upstream entrypoint grew from a single-engine launcher
//! into a multi-engine dispatcher; per the orchestrator's 2026-12-14 decision
//! the engine families are private-source prebuilts consumed as **vendored
//! data** under R4: this crate ports only the DISPATCH LAYER and execs the
//! family binaries (`flash_serve`, `flash_serve-qwen4a3`,
//! `flash_serve-dense27`, `halogen-tools[-<geom>]`) from the package — no
//! engine is reimplemented or renamed. Ported:
//!
//! * `engine_for_checkpoint` (O39/O40/O41): the `HGN1` header sniff
//!   (`hgn_model_id`), the model-id → geometry case table, companion rules
//!   (`ENGINE_COMPANION_OK`), the halogen-0.1.x-format refusal, the
//!   filename-pattern fallback, the `HALOGEN_IMAGE_ENGINES` membership check
//!   and the single-engine `HALOGEN_IMAGE_GEOM` branch, the verbatim
//!   `engine_refuse` UX (four-line guidance, the Qwen4 line conditional on
//!   membership), the per-geometry `NGRAM_TABLE_NAME` / `HALOGEN_MODEL_ID`
//!   defaults and the `HALOGEN_IMAGE_GEOM` / `HALOGEN_TOOLS_BIN` exports.
//! * The `--ctx-info` probe (O48): `ctx_info` runs the selected engine family
//!   binary and re-derives the context regime (`HALOGEN_NATIVE_CTX` export,
//!   the `min(262144, served)` default ctx, the `BIG_WHY` cap-note wording,
//!   the three-way YaRN gate and the served-cap refusal). The sibling Rust
//!   `flash_serve` port does not answer `--ctx-info`, so the probe falls back
//!   to the bash defaults there; on the current host the reference engine
//!   reports exactly those defaults (`ctx 262144 262144 1048576 0 4`), so
//!   both sides derive the same regime (pinned in the unit tests).
//! * The concurrency-mode autopilot (O42): `conc_mode_check`/`_auto`/
//!   `_file_refuse`/`_note`/`_defaults` with the exact wordings and exit
//!   codes (1 for a bad setting, 2 for a refused combination).
//! * The adapter subsystem's launcher-side refusals (O44): the Qwen3.8-27B-only
//!   notice and the mutual-exclusion refusal. The `lora_to_hgn.py --scan`
//!   execution itself stays deferred (documented below).
//! * The geometry-aware ledger pieces (O43/O46): `kv_rates` (per-geometry
//!   `KV_PP`/`KV_ROWS`/`SLOT_B`, `HALOGEN_KV8` halving) feeding a
//!   geometry-aware `cache_gib`, and the per-geometry baked tune-plan
//!   selection in `tuning_plan_copy` (including the qwen4a3 plan-missing
//!   `unset`). The full `kv_budget_note` host-memory assembly stays deferred.
//! * The delta probe (O48): `delta_setup` runs `--delta-check` and reproduces
//!   its verdict wordings and exit codes; the `hf download` fetch leg stays
//!   deferred.
//! * The `head` / `profile` / `front-door` / `halogen` modes (O62-adjacent):
//!   the verb refusals, the missing-checkpoint and GGUF refusals, the
//!   `--measure` verify refusal and the `cat` front-door exec. The
//!   `halogen <cmd>` top-level intercept execs the image-only kit binary
//!   (`opt/halogen/bin/halogen`, absent from the nix package): the port
//!   emulates the exec (127 when missing) but does not fabricate bash's
//!   `<entrypoint>: line 5: …` diagnostic — the matrix marks that case
//!   deferred.
//! * The extended `default_checkpoint` chain (ht43 / qwen38-27b-ht4 /
//!   qwen4-35b-a3b-ht4 by file presence or `HALOGEN_DOWNLOAD` pattern) and
//!   the new `FE_ONLY_FLAGS` entry `HALOGEN_RECORD_IDS` (the only addition;
//!   the objectives text also names `HALOGEN_THINK_PRESENCE_PENALTY`, which
//!   the shipped 0.22.3 entrypoint does not carry — verified against the
//!   installed file).
//!
//! Deferred under v0.22.3 (all unreachable side-effect-free on this host):
//! the `drafter_head` download/fetch orchestration, `check_gguf`/
//! `check_sidecar`/`legacy_note`/`check_ngram_table`/`check_vision` bodies,
//! the `maybe_download` planning growth (O45), the full `kv_budget_note`/
//! `gtt_note` host arithmetic, the adapters' Python scan leg, the delta
//! fetch leg, the bench `/health` poll (now driven by `halogen-healthcheck`,
//! a sibling crate's contract) and the NPU tenancy/launch additions.
//!
//! # Sibling binary resolution
//!
//! The reference launcher reaches its siblings through store paths and the
//! entrypoint's `_hg_*` override variables. This port resolves every sibling
//! binary in this order:
//!
//! 1. a per-binary `COLD_CATHODE_<NAME>` override — the name uppercased with
//!    `-` mapped to `_` (`COLD_CATHODE_FLASH_SERVE`,
//!    `COLD_CATHODE_HALOGEN_TOOLS`, `COLD_CATHODE_HALOGEN_NPU`,
//!    `COLD_CATHODE_HALOGEN_HEALTHCHECK`);
//! 2. the reference-compatible `_hg_*` override where one exists
//!    (`_hg_flash_serve`, `_hg_npu_bin`, `_hg_python`);
//! 3. a sibling of the running executable — `dirname(current_exe)/<name>`,
//!    which works in `target/debug/` (where cargo places all five workspace
//!    bins) and in `$out/bin` of the nix package;
//! 4. a `PATH` lookup.
//!
//! # Documented simplifications vs the entrypoint
//!
//! * `ulimit -c 0` (entrypoint line 6) is not applied: setting RLIMIT_CORE
//!   needs `setrlimit`, and this crate is std-only. It is invisible on
//!   stdout/stderr/exit codes.
//! * The deep pre-dispatch helpers (`maybe_download`, `check_gguf`,
//!   `check_sidecar`, `legacy_note`, `check_ngram_table`, `check_vision`,
//!   `kv_budget_note`, `gtt_note`, `engine_watchdog`, `stop_engine`,
//!   `wd_gtt_after_exit`, the NPU helpers) are ported structurally: the
//!   host preflight, checkpoint/tokenizer/draft-head checks and their exact
//!   messages are reproduced; the GPU-dependent orchestration (watchdog,
//!   NPU restart, signal traps) and the `memlock_note` weights-lock probe
//!   (whose reference body needs `ckpt_facts`, which execs `flash_serve
//!   --resident-gib`) are not. Those modes are `deferred` in the contract
//!   matrix (`side-effecting-launch`).
//! * `wait_for_engine` (entrypoint lines 749–776, invoked by the spec's
//!   `all` row at lines 1674–1720) is ported in full: a 2s TCP-connect poll
//!   to `127.0.0.1:$ENG_PORT`, the `HALOGEN_ENGINE_WAIT_S` timeout (0 or
//!   unset waits forever), the exact success / engine-exit / timeout
//!   wordings and the 60s heartbeat with its `wd_state` / `wd_gtt_gib`
//!   probes. The reference's optional log tail (`tail -30 "$log"`, line
//!   760) applies only when the caller redirects the engine's output
//!   (bench/sweep pass `/tmp/halogen-engine.log`); `all` has no log, so
//!   the port omits the argument.
//! * `exec` is emulated with `Command::status` (std has no `execve`): the
//!   child's exit code is returned through `main`; a missing program yields
//!   exit 127 and a non-executable one 126, matching bash.

#![warn(unsafe_op_in_unsafe_fn)]

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;

/// Pinned by the wrapper as a hard assignment (spec: "pinned, not
/// overridable"; verified live: `HALOGEN_IMAGE_VERSION=9.9` is ignored).
const IMAGE_VERSION: &str = "0.22.3";

/// General usage, verbatim (spec: "Exact usage strings"; the literal
/// `entrypoint.sh` name is kept per the spec's recommendation). The v0.22.3
/// text adds the `halogen`, `head` and `profile` modes and `front-door`.
const GENERAL_USAGE: &str =
    "usage: entrypoint.sh [all|engine|api|halogen COMMAND ...|bench|sweep|convert IN.gguf OUT.hgn|inspect|verify|ppl|niah [FILE] ...|head SUBCOMMAND ...|profile count ...|front-door]";

/// `convert` usage, verbatim (spec: "Exact usage strings", three lines).
const CONVERT_USAGE: &str = "usage: entrypoint.sh convert IN.gguf OUT.hgn\n  IN: any shard of a llama.cpp GGUF of Qwen3.8-Flash-Next (unsloth's, bartowski's, your own llama-quantize).\n  OUT: the .hgn to write (about 105 GiB for an IQ4_XS build; the table and the draft head are folded in).";

/// The retirement line for the `npu` mode (entrypoint line 1822, verbatim).
const NPU_RETIRED: &str = "halogen: there is no npu mode any more: the NPU's models run in the default mode beside the Flash model; set HALOGEN_NPU_MODELS (and drop the npu argument).";

/// Layer 1 of the spec: every `${VAR:-default}` export of the v0.18.21
/// makeWrapper, in wrapper order. `HALOGEN_IMAGE_VERSION` is handled
/// separately (hard assignment, not a `${VAR:-default}`).
const WRAPPER_DEFAULTS: &[(&str, &str)] = &[
    ("HALOGEN_ARCH", "gfx1151"),
    ("HIP_FORCE_DEV_KERNARG", "1"),
    ("HALOGEN_ATTN_FA", "64"),
    ("HALOGEN_PROMPT_CACHE", "2"),
    ("HALOGEN_PREFILL_CHUNK", "32768"),
    ("HALOGEN_KV_SLOTS", "4"),
    ("HALOGEN_CTX", "262144"),
    ("HALOGEN_MAX_TOK", "32768"),
    ("HALOGEN_MATMUL_ALGOS", "1"),
    ("HALOGEN_MATMUL_BUCKET", "1"),
    (
        "HALOGEN_MATMUL_TUNING_FILE",
        "/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/opt/halogen/flash-tune.plan",
    ),
    (
        "HALOGEN_DRAFT_VOCAB_FILE",
        "/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/opt/halogen/draft-vocab.lists",
    ),
    (
        "_hg_hf",
        "/nix/store/q4wf934v83ab6z79828l7wcgm8a8p7wg-python3-3.14.8-env/bin/hf",
    ),
    ("HALOGEN_TOKENIZER", "/tokenizer"),
    ("HALOGEN_PORT", "8730"),
    ("HALOGEN_BIND", "127.0.0.1"),
    ("HALOGEN_API_PORT", "8731"),
    ("HALOGEN_MAX_TOKENS_CAP", "65536"),
    ("HALOGEN_QUEUE_TIMEOUT", "3600"),
    // v0.22.3 (O40/O49): the engine-family membership list the wrapper
    // defaults; the empty value here takes this default (`:-` semantics), so
    // the single-engine `HALOGEN_IMAGE_GEOM` branch is unreachable through
    // the package wrapper (only a direct entrypoint invocation reaches it).
    ("HALOGEN_IMAGE_ENGINES", "flash_next qwen4a3"),
    (
        "HALOGEN_IMAGE_MODES",
        "all engine api bench sweep convert inspect verify ppl niah",
    ),
    ("PYTHONUNBUFFERED", "1"),
    ("HF_HUB_OFFLINE", "1"),
    ("TRANSFORMERS_VERBOSITY", "error"),
];

/// The front-end-only variables (v0.22.3 installed entrypoint lines
/// 1524–1536) that every `flash_serve` spawn strips via `env -u` (spec:
/// "the port must reproduce the `-u` list exactly"). The v0.22.3 delta over
/// the v0.20.5 list is the single `HALOGEN_RECORD_IDS` entry.
const FE_ONLY_FLAGS: &[&str] = &[
    "HALOGEN_API_KEY",
    "HALOGEN_API_KEY_FILE",
    "HALOGEN_CLIENT_MARKERS",
    "HALOGEN_ENABLE_THINKING",
    "HALOGEN_ENGINE_PING_S",
    "HALOGEN_ENGINE_PROBE_S",
    "HALOGEN_FREQUENCY_PENALTY",
    "HALOGEN_KEEPALIVE_TIMEOUT",
    "HALOGEN_MAX_THINKING_TOKENS",
    "HALOGEN_MAX_TOKENS_DEFAULT",
    "HALOGEN_MIN_P",
    "HALOGEN_MODEL_ID",
    "HALOGEN_NEXT_TOKEN_S",
    "HALOGEN_PRESENCE_PENALTY",
    "HALOGEN_REASONING_EFFORT",
    "HALOGEN_RECORD_DAYS",
    "HALOGEN_RECORD_DIR",
    "HALOGEN_RECORD_GIB",
    // v0.22.3 (installed entrypoint line 1528): the only new FE_ONLY entry.
    "HALOGEN_RECORD_IDS",
    "HALOGEN_RECORD_TEXT",
    "HALOGEN_REPETITION_PENALTY",
    "HALOGEN_RETRY_GRACE_S",
    "HALOGEN_SSE_KEEPALIVE_S",
    "HALOGEN_TEMPERATURE",
    "HALOGEN_TEMPLATE_CHECK",
    "HALOGEN_TEMPLATE_UNCHECKED",
    "HALOGEN_THINKING_ANSWER_ROOM",
    "HALOGEN_CHAT_TEMPLATE",
    "HALOGEN_STRICT_TOOLS",
    "HALOGEN_TOKENIZE_REUSE",
    "HALOGEN_TOP_K",
    "HALOGEN_TOP_P",
    "HALOGEN_CACHE_LEAD",
    "HALOGEN_TOOL_DEFER",
    // v0.20.5 (entrypoint lines 1031–1036):
    "HALOGEN_RENDER_ONCE",
    "HALOGEN_TOKENIZE_SPLIT",
    "HALOGEN_TOOL_NONE_MASK",
    "HALOGEN_TOKENIZER_NATIVE",
    "HALOGEN_FORK_AUTO_END_ONLY",
    "HALOGEN_FORK_AUTO_KEEPS",
    "HALOGEN_FORK_HANDLES",
    "HALOGEN_FORK_MAP",
    "HALOGEN_FORK_UNMATCHED_RELEASE",
    "HALOGEN_AGENT_GUARD",
    "HALOGEN_MODEL_NAME_CHECK",
];

/// The reference package root, used as the fallback for the Python
/// front-end's tool scripts until Phase 5 ships them under cold-cathode's
/// own `$out/share/halogen/tools` (spec: "Source → store path rewrites"),
/// and as the base for the v0.22.3 dispatch-side paths (the family engine
/// binaries default to this package's `bin/`; the kit binaries the
/// `halogen`/`front-door` modes exec live under `opt/halogen/bin`, which the
/// nix package does not ship — see the module docs' deferral notes).
const REF_ROOT: &str = "/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3";

/// The reference default for `_hg_python` (v0.22.3 entrypoint, unchanged
/// from 0.20.5: python3-3.14.8-env).
const REF_PYTHON: &str =
    "/nix/store/q4wf934v83ab6z79828l7wcgm8a8p7wg-python3-3.14.8-env/bin/python3";

/// Entry point: `argv` includes `argv[0]`; returns the process exit code.
/// The binary target (`src/main.rs`) forwards its own argv here.
pub fn run(argv: &[String]) -> i32 {
    // Layer 1 — the makeWrapper env contract (spec §Layer 1).
    apply_wrapper_env();

    // v0.22.3 entrypoint line 5 — the `halogen` front-door intercept, ahead
    // of everything else (no banner, no oom line): `shift; exec
    // /opt/halogen/bin/halogen "$@"`. The kit binary is image-only (absent
    // from the nix package): the emulated exec yields 127 and this port does
    // not fabricate bash's `<entrypoint>: line 5: …` diagnostic (module
    // docs; the matrix defers the case).
    if argv.get(1).map(String::as_str) == Some("halogen") {
        let kit = Path::new(REF_ROOT).join("opt/halogen/bin/halogen");
        let rest: Vec<&str> = argv[2..].iter().map(String::as_str).collect();
        return exec_program(&kit, &rest, &[]);
    }

    // Layer 2 pre-dispatch (spec §Layer 2), in entrypoint order.
    set_default("HSA_DISABLE_COREDUMP_ON_EXCEPTION", "1"); // line 5
                                                           // line 6 `ulimit -c 0`: not reproducible in std-only Rust (see module docs).
    if let Err(code) = agent_guard() {
        // v0.20.5 lines 8–27 (right after the coredump export).
        return code;
    }
    oom_adj_raise(); // lines 8–24
    set_default("HALOGEN_VERBOSE", "0"); // line 30
    let checkpoint = resolve_checkpoint("/models"); // lines 32–47

    // v0.22.3 O39/O40 — the top-level SOFT engine selection: sniffs the
    // resolved checkpoint and prepares the engine state (and, on a successful
    // membership selection, the `HALOGEN_IMAGE_GEOM`/`HALOGEN_TOOLS_BIN`/
    // `HALOGEN_MODEL_ID` exports) that the `--ctx-info` probe below and the
    // launching modes consume. A soft refusal is silent and leaves the
    // flash_next defaults standing (entrypoint line 175).
    let mut sel = EngineSel::default();
    // Soft (`ENGINE_SOFT=1`, entrypoint line 175): a refusal is silent and
    // leaves the defaults standing — the result is always Ok on this path.
    let _ = engine_select(&checkpoint, &mut sel, true, false);

    // v0.22.3 O48 — the `--ctx-info` probe (entrypoint lines 177–190): the
    // selected family binary reports the context regime; on any failure the
    // bash defaults stand. `HALOGEN_NATIVE_CTX` is exported either way.
    let ctx = CtxInfo::probe(sel.bin_path().as_deref());
    env::set_var("HALOGEN_NATIVE_CTX", ctx.native.to_string());

    let eng = match Engine::derive(&ctx) {
        Ok(eng) => eng,
        Err(Exit) => return 2, // the reworked YaRN/served-cap gate exits 2 before the banner
    };
    // line 1000: `[ -n "${HALOGEN_FORK+x}" ] || export HALOGEN_FORK=1` — a
    // set-only check (not `:-` semantics): even an empty value is kept.
    if env::var("HALOGEN_FORK").is_err() {
        env::set_var("HALOGEN_FORK", "1");
    }

    // Banner rule (entrypoint lines 2359–2362). `${1:-all}` semantics: an
    // empty mode argument also selects `all`. The v0.22.3 stderr list adds
    // `head|profile|front-door|halogen` (the last is unreachable: the
    // intercept above catches it first).
    let mode = argv
        .get(1)
        .filter(|mode| !mode.is_empty())
        .map(String::as_str)
        .unwrap_or("all");
    if matches!(
        mode,
        "inspect" | "verify" | "ppl" | "niah" | "head" | "profile" | "front-door" | "halogen"
    ) {
        eprintln!("halogen: halogen-flash-server {IMAGE_VERSION}, mode {mode}");
    } else {
        println!("halogen: halogen-flash-server {IMAGE_VERSION}, mode {mode}");
    }
    let _ = std::io::stdout().flush();

    match mode {
        "all" => start_all(&eng, &checkpoint, &mut sel),
        "engine" => start_engine(&eng, &checkpoint, &mut sel),
        "api" => start_api(&eng, &checkpoint),
        "bench" | "sweep" => start_bench_sweep(mode, &eng, &checkpoint, &mut sel, rest(argv)),
        "convert" => convert(argv),
        "inspect" | "verify" => inspect_verify(mode, argv, &checkpoint),
        "ppl" | "niah" => ppl_niah(mode, argv, &checkpoint),
        "head" => head_mode(rest(argv), &checkpoint, &sel),
        "profile" => profile_mode(rest(argv), &checkpoint, &sel),
        "front-door" => front_door_mode(),
        _ => {
            if mode == "npu" {
                eprintln!("{NPU_RETIRED}");
            }
            eprintln!("{GENERAL_USAGE}");
            2
        }
    }
}

// ---------------------------------------------------------------------------
// Layer 1 — the makeWrapper env contract
// ---------------------------------------------------------------------------

/// Export every wrapper default with `${VAR:-default}` semantics: the
/// default applies when the variable is unset **or empty**; any non-empty
/// value wins verbatim (spec: "`${VAR:-default}` semantics (locked)").
fn apply_wrapper_env() {
    for (key, default) in WRAPPER_DEFAULTS {
        set_default(key, default);
    }
    // The pinned version is a hard assignment, not `${VAR:-default}`.
    env::set_var("HALOGEN_IMAGE_VERSION", IMAGE_VERSION);
}

/// `export KEY="${KEY:-default}"` — a set-but-empty variable also takes the
/// default.
fn set_default(key: &str, default: &str) {
    if env::var(key).map(|value| value.is_empty()).unwrap_or(true) {
        env::set_var(key, default);
    }
}

/// `oom_adj_raise` (entrypoint lines 8–24), verbatim messages.
fn oom_adj_raise() {
    let want = env::var("HALOGEN_OOM_SCORE_ADJ")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "500".to_string());
    if want == "0" {
        return;
    }
    let invalid =
        || format!("halogen: HALOGEN_OOM_SCORE_ADJ={want} is not 0..1000; left as inherited");
    let Ok(want_num) = want.parse::<u32>() else {
        eprintln!("{}", invalid());
        return;
    };
    if want_num > 1000 {
        eprintln!("{}", invalid());
        return;
    }
    let proc = env::var("_hg_proc")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/proc".to_string());
    let path = format!("{proc}/{}/oom_score_adj", process::id());
    let Ok(raw) = fs::read_to_string(&path) else {
        return; // `cat ... || return 0`
    };
    let cur = raw.trim();
    if cur.is_empty() || !cur.chars().all(|c| c.is_ascii_digit() || c == '-') {
        return;
    }
    let Ok(cur_num) = cur.parse::<i32>() else {
        return;
    };
    if cur_num >= want_num as i32 {
        return;
    }
    if fs::write(&path, format!("{want}\n")).is_ok() {
        eprintln!("halogen: oom_score_adj {cur} -> {want}: if the host runs out of memory, the kernel ends this server before the desktop session or the container runtime (HALOGEN_OOM_SCORE_ADJ=0 leaves it)");
    } else {
        eprintln!("halogen: NOTE could not raise oom_score_adj from {cur} (read-only /proc?); a host out of memory may end other processes first");
    }
}

// ---------------------------------------------------------------------------
// Checkpoint resolution and engine settings (entrypoint lines 26–80)
// ---------------------------------------------------------------------------

/// `default_checkpoint /models` (v0.22.3 entrypoint lines 55–73): the
/// published default chain — v2, else the legacy w4b, else the ht43 flash,
/// else `qwen38-27b-ht4.hgn` (by file, or by a `HALOGEN_DOWNLOAD` name
/// matching `*27b*`/`*27B*`), else `qwen4-35b-a3b-ht4.hgn` (by file, or by a
/// `HALOGEN_DOWNLOAD` name matching `*qwen4*`/`*Qwen4*`), else v2.
fn default_checkpoint(dir: &str) -> String {
    let v2 = format!("{dir}/qwen38-flash-next-v2.hgn");
    if is_file(&v2) {
        return v2;
    }
    for candidate in [
        "qwen38-flash-next-w4b.hgn",
        "qwen38-flash-next-ht43.hgn",
        "qwen38-27b-ht4.hgn",
    ] {
        if is_file(&format!("{dir}/{candidate}")) {
            return format!("{dir}/{candidate}");
        }
    }
    let download = env::var("HALOGEN_DOWNLOAD").unwrap_or_default();
    if download.contains("27b") || download.contains("27B") {
        return format!("{dir}/qwen38-27b-ht4.hgn");
    }
    if is_file(&format!("{dir}/qwen4-35b-a3b-ht4.hgn")) {
        return format!("{dir}/qwen4-35b-a3b-ht4.hgn");
    }
    if download.contains("qwen4") || download.contains("Qwen4") {
        return format!("{dir}/qwen4-35b-a3b-ht4.hgn");
    }
    v2
}

/// `resolve_checkpoint /models` (lines 74–82): honour `HALOGEN_CHECKPOINT`
/// (`:-` semantics) and export the result. The reference's internal
/// `LEGACY_W4B` flag feeds `legacy_note` only, which stays deferred — the
/// port does not track it (as before the re-base).
fn resolve_checkpoint(dir: &str) -> String {
    let checkpoint = env::var("HALOGEN_CHECKPOINT")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default_checkpoint(dir));
    env::set_var("HALOGEN_CHECKPOINT", &checkpoint);
    checkpoint
}

// ---------------------------------------------------------------------------
// v0.22.3 engine dispatch (objectives O39–O41)
// ---------------------------------------------------------------------------

/// bash `case` glob matching over the patterns the entrypoint uses (only
/// `*` wildcards and literal characters appear there — no `?`, `[…]` or
/// `{…}` alternation inside a single pattern). Returns true when `text`
/// matches `pattern`.
fn case_glob(pattern: &str, text: &str) -> bool {
    match pattern.find('*') {
        None => pattern == text,
        Some(index) => {
            let (head, tail) = pattern.split_at(index);
            if !text.starts_with(head) {
                return false;
            }
            let rest = &text[head.len()..];
            let star_rest = &tail[1..];
            // Try every split point the leading star can consume.
            (0..=rest.len())
                .any(|cut| rest.is_char_boundary(cut) && case_glob(star_rest, &rest[cut..]))
        }
    }
}

/// Any of the patterns matching (bash `case a|b|c)` alternation).
fn case_any(patterns: &[&str], text: &str) -> bool {
    patterns.iter().any(|pattern| case_glob(pattern, text))
}

/// `hgn_model_id` (v0.22.3 entrypoint lines 84–88): the model id a
/// checkpoint declares. `[ -r f ]` and an `HGN1` magic gate the read; then
/// `dd bs=1 skip=40 count=64 | tr -d '\000'` — up to 64 bytes at offset 40
/// with every NUL removed (a short file yields a short read). `""` whenever
/// the id is unavailable or the window is all NULs.
///
/// Minimal local duplication of the layout modelled in
/// `crates/cc-flash-serve/src/hgn.rs` (magic @0, 64-byte NUL-padded
/// `model_id` @40 — that module's `Header` doc); the launcher must not depend
/// on a sibling crate, so the few consts are repeated here (noted per the
/// task brief).
fn hgn_model_id(path: &str) -> String {
    use std::io::{Read, Seek, SeekFrom};
    // `[ -r f ] || return 0`: an absent or unreadable file yields "".
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(_) => return String::new(),
    };
    // `head -c 4 … 2>/dev/null` magic gate: a short or unreadable first
    // four bytes compare unequal to `HGN1` (read_exact errs on short).
    let mut magic = [0u8; 4];
    if file.read_exact(&mut magic).is_err() || magic != *b"HGN1" {
        return String::new();
    }
    // `dd bs=1 skip=40 count=64`: read ONLY the id window — never the whole
    // file. Published checkpoints run to tens of GiB, and a bulk read here
    // (on every selection, several times per launch) would exhaust host
    // memory; the reference touches at most 68 bytes.
    if file.seek(SeekFrom::Start(40)).is_err() {
        return String::new();
    }
    let mut window: Vec<u8> = Vec::with_capacity(64);
    let mut chunk = [0u8; 64];
    while window.len() < 64 {
        let want = 64 - window.len();
        match file.read(&mut chunk[..want]) {
            Ok(0) | Err(_) => break, // EOF or I/O error: dd delivers what it got
            Ok(read) => window.extend_from_slice(&chunk[..read]),
        }
    }
    // `tr -d '\000'` removes EVERY NUL, not just trailing padding; a file
    // shorter than the window yields a short (or empty) id. Non-UTF-8 bytes:
    // bash keeps them raw, the port substitutes U+FFFD — the id is only ever
    // compared against ASCII patterns, and the refusals echo it lossily
    // (documented, untestable surface).
    let id: Vec<u8> = window.iter().copied().filter(|byte| *byte != 0).collect();
    String::from_utf8_lossy(&id).into_owned()
}

/// The selected engine state: the port's counterpart of the entrypoint's
/// internal `ENGINE_GEOM`/`ENGINE_BIN`/`ENGINE_TOOLS`/`NGRAM_TABLE_NAME`
/// variables (only `HALOGEN_IMAGE_GEOM`/`HALOGEN_TOOLS_BIN` reach the
/// environment — see `engine_select`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct EngineSel {
    /// Internal `ENGINE_GEOM` (`flash_next` | `dense27` | `qwen4a3`).
    geom: String,
    /// Internal `ENGINE_BIN` family name (`flash_serve[-<geom>]`).
    bin: String,
    /// Internal `ENGINE_TOOLS` family name (`halogen-tools[-<geom>]`).
    tools: String,
    /// Internal `NGRAM_TABLE_NAME` (per geometry, O40).
    ngram_table_name: String,
}

impl Default for EngineSel {
    fn default() -> Self {
        Self {
            geom: "flash_next".to_string(),
            bin: "flash_serve".to_string(),
            tools: "halogen-tools".to_string(),
            ngram_table_name: "qwen38-flash-next-ngram.hgn".to_string(),
        }
    }
}

impl EngineSel {
    /// The engine binary the selection resolves to, honoured through
    /// `COLD_CATHODE_FLASH_SERVE*` and the reference's `_hg_flash_serve`
    /// override (which beats the family choice, as `${_hg_flash_serve:-…}`
    /// does in the entrypoint). `None` when no candidate exists.
    fn bin_path(&self) -> Option<PathBuf> {
        resolve_sibling(&self.bin, Some("_hg_flash_serve"))
    }

    /// The tools binary the selection resolves to. `with_hg_tools` mirrors
    /// the two entrypoint call styles: the `inspect`/`verify` exec uses the
    /// bare `$ENGINE_TOOLS`, while the `head`/`profile` helpers and
    /// `gguf_file_type` use `${_hg_tools:-$ENGINE_TOOLS}`.
    fn tools_path(&self, with_hg_tools: bool) -> Option<PathBuf> {
        let hg = with_hg_tools.then_some("_hg_tools");
        resolve_sibling(&self.tools, hg)
    }
}

/// The `HALOGEN_TOOLS_BIN` export value: the resolved tools path when one is
/// found, else the family name under the running executable's directory (the
/// `$out/bin` layout the reference's store path stands for).
fn tools_export_path(tools_family: &str) -> String {
    if let Some(path) = resolve_sibling(tools_family, None) {
        return path.display().to_string();
    }
    match env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        Some(dir) => dir.join(tools_family).display().to_string(),
        None => tools_family.to_string(),
    }
}

/// `case " ${list} " in *" $item "*)` membership (bash substring semantics
/// with the space padding).
fn list_has(list: &str, item: &str) -> bool {
    format!(" {list} ").contains(&format!(" {item} "))
}

/// The `engine_refuse` UX (v0.22.3 entrypoint lines 90–98): the four-line
/// guidance on stderr — the Qwen4 line conditional on `qwen4a3` membership.
/// A hard refusal returns `Err(1)` (the wordings are already on stderr, and
/// every entrypoint call site `return`s right after); a soft refusal
/// (`ENGINE_SOFT=1`) is silent and returns `Ok(())`, leaving the selection at
/// its reset defaults.
fn engine_refuse(file: &str, reason: &str, soft: bool) -> Result<(), i32> {
    if soft {
        return Ok(());
    }
    eprintln!("halogen: {} {reason}", base_name(file));
    eprintln!("  this image serves Qwen3.8-Flash-Next (qwen38-flash-next-v2.hgn and its other published files) and Qwen3.8-27B");
    eprintln!("  (qwen38-27b-ht4.hgn, from peonist-ai/halogen-qwen3.8-27b-ht4); name one with -e HALOGEN_CHECKPOINT=/models/<file>");
    if list_has(
        &env::var("HALOGEN_IMAGE_ENGINES").unwrap_or_default(),
        "qwen4a3",
    ) {
        eprintln!("  It serves Qwen4-35B-A3B too (qwen4-35b-a3b-ht4.hgn, with its lookup table qwen4-35b-a3b-ht4-ngram.hgn beside it).");
    }
    Err(1)
}

/// `engine_for_checkpoint` (v0.22.3 entrypoint lines 108–174): the dispatch
/// decision itself. Resets `sel` to the flash_next defaults (as the function
/// head does on every call), then either accepts a geometry — applying the
/// family binary/tools rename and the `HALOGEN_IMAGE_GEOM`/`HALOGEN_TOOLS_BIN`/
/// `HALOGEN_MODEL_ID`/`NGRAM_TABLE_NAME` side effects — or refuses.
///
/// Returns `Ok(())` when the launch may continue (accepted, or softly
/// refused with the defaults standing) and `Err(1)` when a hard refusal
/// fired (the wordings are already on stderr). `companion_ok` is the
/// `ENGINE_COMPANION_OK=1` knob the `inspect`/`verify`/`head`/`profile` arms
/// set; `soft` the top-level `ENGINE_SOFT=1` probe call.
fn engine_select(
    file: &str,
    sel: &mut EngineSel,
    soft: bool,
    companion_ok: bool,
) -> Result<(), i32> {
    // Function head: reset to the flash_next defaults.
    *sel = EngineSel::default();
    let engines = env::var("HALOGEN_IMAGE_ENGINES").unwrap_or_default();

    if engines.is_empty() {
        // Single-engine build (O40): honour HALOGEN_IMAGE_GEOM, no membership
        // check. Unreachable through the package wrapper (its `:-` default
        // refills the list); covered by the unit tests.
        let geom = env::var("HALOGEN_IMAGE_GEOM")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "flash_next".to_string());
        sel.geom = geom.clone();
        if geom == "qwen4a3" {
            sel.ngram_table_name = "qwen4-35b-a3b-ht4-ngram.hgn".to_string();
            if env::var("HALOGEN_MODEL_ID").unwrap_or_default().is_empty() {
                env::set_var("HALOGEN_MODEL_ID", "halogen-qwen4-35b-a3b");
            }
            let id = if case_glob("*.gguf", file) {
                "a GGUF".to_string()
            } else if is_file(file) {
                hgn_model_id(file)
            } else {
                String::new()
            };
            if !id.is_empty() && !case_glob("qwen4-35b-a3b*", &id) && !soft {
                eprintln!("halogen: {} is not a Qwen4-35B-A3B checkpoint (it is {id}); this build serves qwen4-35b-a3b-ht4.hgn only.", base_name(file));
                return Err(1);
            }
        }
        return Ok(());
    }

    // Membership branch: map the checkpoint to a geometry.
    let geom;
    if case_glob("*.gguf", file) {
        geom = "flash_next";
    } else {
        let id = if is_file(file) {
            let id = hgn_model_id(file);
            if id.is_empty() {
                return engine_refuse(
                    file,
                    "is not a halogen checkpoint (no HGN1 header) nor a GGUF.",
                    soft,
                );
            }
            id
        } else {
            String::new()
        };
        // The id case table, in the entrypoint's arm order (first match
        // wins). Companion ids fold to their family only under
        // ENGINE_COMPANION_OK=1.
        let companions_qwen38 = [
            "qwen3.8-flash-next-mtp*",
            "qwen3.8-flash-next-ngram*",
            "qwen3.8-flash-next-vision*",
            "qwen3.8-flash-next-drafter*",
            "qwen3.8-27b-vision*",
        ];
        let companions_qwen4 = [
            "qwen4-35b-a3b*ngram*",
            "qwen4-35b-a3b*mtp*",
            "qwen4-35b-a3b*vision*",
            "qwen4-35b-a3b*drafter*",
        ];
        if case_any(&companions_qwen38, &id) {
            if companion_ok {
                geom = if case_glob("qwen3.8-27b-*", &id) {
                    "dense27"
                } else {
                    "flash_next"
                };
            } else {
                return engine_refuse(
                    file,
                    &format!("is a companion file ({id}), not a model checkpoint."),
                    soft,
                );
            }
        } else if case_glob("qwen3.8-flash-next*", &id) {
            geom = "flash_next";
        } else if case_glob("qwen3.8-27b-*", &id) {
            geom = "dense27";
        } else if case_any(&companions_qwen4, &id) {
            if companion_ok {
                geom = "qwen4a3";
            } else {
                return engine_refuse(
                    file,
                    &format!("is a companion file ({id}), not a model checkpoint."),
                    soft,
                );
            }
        } else if case_glob("qwen4-35b-a3b*", &id) {
            geom = "qwen4a3";
        } else if case_any(&["Qwen/Qwen3.8-27B*", "Qwen3.8-27B*"], &id) {
            return engine_refuse(
                file,
                &format!("is a Qwen3.8-27B file in halogen 0.1.x's format ({id}); the halogen:0.1.4 image serves it, this one serves the 27B from qwen38-27b-ht4.hgn."),
                soft,
            );
        } else if id.is_empty() {
            // Filename-pattern fallback (no header id / absent file).
            let base = base_name(file);
            geom = if case_glob("qwen38-27b-*.hgn", &base) {
                "dense27"
            } else if case_glob("qwen4-35b-a3b-*.hgn", &base) {
                "qwen4a3"
            } else {
                "flash_next"
            };
        } else {
            return engine_refuse(
                file,
                &format!("declares the model \"{id}\", which no engine in this image serves."),
                soft,
            );
        }
    }

    if !list_has(&engines, geom) {
        return engine_refuse(
            file,
            &format!("needs the {geom} engine, which this image does not carry."),
            soft,
        );
    }

    sel.geom = geom.to_string();
    if geom != "flash_next" {
        sel.bin = format!("flash_serve-{geom}");
        sel.tools = format!("halogen-tools-{geom}");
    }
    env::set_var("HALOGEN_IMAGE_GEOM", geom);
    env::set_var("HALOGEN_TOOLS_BIN", tools_export_path(&sel.tools));
    if geom == "dense27" && env::var("HALOGEN_MODEL_ID").unwrap_or_default().is_empty() {
        env::set_var("HALOGEN_MODEL_ID", "halogen-qwen3.8-27b");
    }
    if geom == "qwen4a3" {
        sel.ngram_table_name = "qwen4-35b-a3b-ht4-ngram.hgn".to_string();
        if env::var("HALOGEN_MODEL_ID").unwrap_or_default().is_empty() {
            env::set_var("HALOGEN_MODEL_ID", "halogen-qwen4-35b-a3b");
        }
    }
    Ok(())
}

/// bash `basename "$1"` (the entrypoint's refusals and notices all reduce
/// paths this way).
fn base_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// `verify_engine_file` (v0.22.3 entrypoint lines 100–107): the file a
/// `verify` run dispatches on — the argument following any `--base` (last
/// wins), swapped for `$HALOGEN_CHECKPOINT` when the inspected file's header
/// declares exactly `qwen3.8-27b` and no `--base` was given.
fn verify_engine_file(file: &str, extra: &[String], checkpoint: &str) -> String {
    let mut selected = file.to_string();
    let mut prev = String::new();
    for arg in extra {
        if prev == "--base" {
            selected = arg.clone();
        }
        prev = arg.clone();
    }
    if selected == file && !checkpoint.is_empty() && hgn_model_id(file) == "qwen3.8-27b" {
        return checkpoint.to_string();
    }
    selected
}

/// The context regime the engine family reports via `--ctx-info` (v0.22.3
/// entrypoint lines 177–190, O48): native/served/capacity positions, the
/// config's own static-YaRN factor (`0` = none) and the YaRN optimum. The
/// bash defaults stand whenever the probe cannot run or answers nothing
/// parseable — on the current host the reference engine reports exactly
/// these defaults (`ctx 262144 262144 1048576 0 4`), while the sibling Rust
/// `flash_serve` port does not answer the flag at all (probe fails →
/// defaults): both sides derive the same regime (see the unit tests).
#[derive(Debug, Clone, PartialEq, Eq)]
struct CtxInfo {
    native: i64,
    served: i64,
    cap: i64,
    /// Kept as the reported string: the gate compares `[ != 0 ]` textually.
    yarn_cfg: String,
    /// Reserved by the reference (reported, never consumed in the shipped
    /// entrypoint regions); carried for faithfulness.
    yarn_opt: String,
}

impl Default for CtxInfo {
    fn default() -> Self {
        Self {
            native: 262144,
            served: 262144,
            cap: 1048576,
            yarn_cfg: "0".to_string(),
            yarn_opt: "4".to_string(),
        }
    }
}

impl CtxInfo {
    /// `ctx_info` (lines 177–186): run `<engine> --ctx-info`, take the first
    /// line whose six fields satisfy the awk predicate (`$1 == "ctx"`,
    /// `NF == 6`, `$2..$4`/`$6` digits, `$5` digits-and-dots), and read the
    /// five values. Any failure — no binary, non-zero exit, no matching line
    /// — leaves the defaults.
    fn probe(engine: Option<&Path>) -> Self {
        let Some(engine) = engine else {
            return Self::default();
        };
        let Ok(output) = Command::new(engine).arg("--ctx-info").output() else {
            return Self::default();
        };
        if !output.status.success() {
            return Self::default();
        }
        let Ok(text) = String::from_utf8(output.stdout) else {
            return Self::default();
        };
        for line in text.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() != 6 || fields[0] != "ctx" {
                continue;
            }
            let digits =
                |value: &str| !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
            let dotted = |value: &str| {
                !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit() || b == b'.')
            };
            if !digits(fields[1]) || !digits(fields[2]) || !digits(fields[3]) {
                continue;
            }
            if !dotted(fields[4]) || !digits(fields[5]) {
                continue;
            }
            let parse = |value: &str| value.parse::<i64>().ok();
            if let (Some(native), Some(served), Some(cap), Some(yarn_cfg)) = (
                parse(fields[1]),
                parse(fields[2]),
                parse(fields[3]),
                parse(fields[4]),
            ) {
                return Self {
                    native,
                    served,
                    cap,
                    yarn_cfg: yarn_cfg.to_string(),
                    yarn_opt: fields[5].to_string(),
                };
            }
        }
        Self::default()
    }
}

/// The derived engine settings the dispatch passes to `flash_serve` and
/// `serve_api.py` (entrypoint lines 26–71, reworked in v0.22.3 around the
/// probed context regime).
struct Engine {
    port: String,
    api_port: String,
    bind: String,
    slots: String,
    ctx_raw: String,
    pool: String,
    max_tok: String,
    max_tokens_cap: String,
    queue_timeout: String,
}

/// Signal that the context/YaRN gate aborted the launch with exit 2.
#[derive(Debug)]
struct Exit;

impl Engine {
    /// Re-derive the settings exactly as the entrypoint does, including the
    /// max-token cap note (whose `past …` wording is probe-driven: `BIG_WHY`
    /// is "the native 262144" when the engine reports 262144, else "262144
    /// positions") and the three-way gate, which exits 2 before the banner.
    fn derive(info: &CtxInfo) -> Result<Engine, Exit> {
        let port = env::var("HALOGEN_PORT").unwrap_or_else(|_| "8730".to_string());
        let api_port = env::var("HALOGEN_API_PORT").unwrap_or_else(|_| "8731".to_string());
        let bind = env::var("HALOGEN_BIND").unwrap_or_else(|_| "127.0.0.1".to_string());
        let slots = env::var("HALOGEN_KV_SLOTS").unwrap_or_else(|_| "4".to_string());
        // The default ctx shrinks to what the engine serves (line 196–198).
        let mut ctx_def = 262144;
        if info.served < ctx_def {
            ctx_def = info.served;
        }
        // Non-numeric HALOGEN_CTX aborts bash via `[ -gt ]`; the port falls
        // back to the default (untested surface, documented).
        let ctx_raw = env::var("HALOGEN_CTX")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| ctx_def.to_string());
        let ctx = ctx_raw.parse::<i64>().unwrap_or(ctx_def);

        // KV pool derivation (lines 200–205): ctx*2 clamped to [ctx, 1048576].
        let pool = match env::var("HALOGEN_KV_POOL_POSITIONS")
            .ok()
            .filter(|value| !value.is_empty())
        {
            Some(pool) => pool,
            None => {
                let doubled = ctx.saturating_mul(2);
                let pool = if doubled < ctx {
                    ctx
                } else if doubled > 1_048_576 {
                    1_048_576
                } else {
                    doubled
                };
                pool.to_string()
            }
        };

        // Max-token capping (lines 207–224): past BIG_CTX the arena shrinks
        // to 16384 and the prompt-cache snapshot may move to file.
        let big_why = if info.native == 262_144 {
            "the native 262144"
        } else {
            "262144 positions"
        };
        let max_tok_raw = match env::var("HALOGEN_MAX_TOK") {
            Ok(value) if !value.is_empty() => value,
            _ => "32768".to_string(),
        };
        // bash `[ "$ENG_MAX_TOK" -gt N ]` on a non-numeric value raises a
        // test error that evaluates FALSE (the `if` is skipped, the raw value
        // is forwarded), so the cap and the final clamp simply never fire;
        // mirror that with an Option instead of a silent default.
        let max_tok = max_tok_raw.parse::<i64>().ok();
        let mut max_tok_out = max_tok_raw.clone();
        if ctx > 262_144 {
            if max_tok.is_some_and(|value| value > 16384) {
                eprintln!("halogen: context {ctx_raw} is past {big_why}: HALOGEN_MAX_TOK {max_tok_raw} is capped at 16384 here (a larger prefill arena leaves a 1M KV cache no room to stay resident).");
                max_tok_out = "16384".to_string();
            }
            let prompt_cache = env::var("HALOGEN_PROMPT_CACHE").unwrap_or_else(|_| "2".to_string());
            let cache_inplace =
                env::var("HALOGEN_CACHE_INPLACE").unwrap_or_else(|_| "1".to_string());
            let cache_file = env::var("HALOGEN_CACHE_FILE").unwrap_or_default();
            if prompt_cache != "0" && cache_inplace == "0" && cache_file.is_empty() {
                env::set_var("HALOGEN_CACHE_FILE", "/var/tmp/halogen-cache.snapshot");
                eprintln!("halogen: context {ctx_raw} is past {big_why} with HALOGEN_CACHE_INPLACE=0: the prompt cache snapshot goes to HALOGEN_CACHE_FILE=/var/tmp/halogen-cache.snapshot (up to 26.6 GiB at 1M; mount fast storage there, or set the path).");
            }
        }
        if max_tok.is_some_and(|value| value > ctx) {
            max_tok_out = ctx.to_string();
        }

        // The gate (lines 226–251): a config's own static YaRN reshapes the
        // checks; otherwise the served cap and the native/YaRN ladder apply.
        let rope_yarn = env::var("HALOGEN_ROPE_YARN").unwrap_or_default();
        if info.yarn_cfg != "0" {
            // Transcribed from the entrypoint source: this branch needs an
            // engine reporting a non-zero `yarn_cfg` field, which no engine
            // on this host does — the sentence spacing follows the captured
            // neighbours (echo joins its adjacent-string arguments with a
            // single space). Unit-tested against the transcription.
            if !rope_yarn.is_empty() {
                let given = rope_yarn.parse::<f64>().unwrap_or(0.0);
                let cfg = info.yarn_cfg.parse::<f64>().unwrap_or(0.0);
                if given > 1.0 && given != cfg {
                    eprintln!("halogen: HALOGEN_ROPE_YARN={rope_yarn}, but this model's own config applies static YaRN (factor {}) at every position. Unset HALOGEN_ROPE_YARN.", info.yarn_cfg);
                    return Err(Exit);
                }
            }
            if ctx > info.served {
                eprintln!("halogen: HALOGEN_CTX={ctx_raw} is past {}, the longest context this model supports (its config's own static YaRN). Lower HALOGEN_CTX.", info.served);
                return Err(Exit);
            }
        } else if info.cap <= info.served {
            if ctx > info.served {
                eprintln!("halogen: HALOGEN_CTX={ctx_raw} is past {}, the longest context this model supports in this engine (native {}). Lower HALOGEN_CTX.", info.served, info.native);
                return Err(Exit);
            }
        } else if ctx > info.native && rope_yarn.is_empty() {
            let cap_str = info.cap.to_string();
            let cap_name = if info.cap == 1_048_576 {
                "1M".to_string()
            } else {
                cap_str
            };
            // bash's `$((CTX_CAP / CTX_NATIVE))` dies on a zero divisor; the
            // port must not panic on degenerate probe output either (the
            // fields pass the digits predicate, so only 0 is reachable).
            // A non-positive native yields the bare cap figure — the
            // reference's own behaviour there is an arithmetic error that
            // kills the script, not a message, so no wording is claimed.
            let ratio = if info.native > 0 {
                info.cap / info.native
            } else {
                0
            };
            let mut factors = format!("{ratio} for {cap_name}");
            if ratio > 2 {
                factors.push_str(&format!(", 2 for {}", info.native.saturating_mul(2)));
            }
            eprintln!("halogen: HALOGEN_CTX={ctx_raw} is past the native {}. Contexts up to {} need HALOGEN_ROPE_YARN=<factor> ({factors}), the model's documented static YaRN, which changes its numerics at every position. Set it deliberately, or lower HALOGEN_CTX.", info.native, info.cap);
            return Err(Exit);
        }
        if info.yarn_cfg == "0" && !rope_yarn.is_empty() && ctx <= info.served {
            eprintln!("halogen: WARNING: HALOGEN_ROPE_YARN={rope_yarn} with HALOGEN_CTX={ctx_raw} at or under the native {}. Static YaRN rescales every position; the model card advises it only when the context needs it.", info.served);
        }

        Ok(Engine {
            port,
            api_port,
            bind,
            slots,
            ctx_raw,
            pool,
            max_tok: max_tok_out,
            max_tokens_cap: env::var("HALOGEN_MAX_TOKENS_CAP")
                .unwrap_or_else(|_| "65536".to_string()),
            queue_timeout: env::var("HALOGEN_QUEUE_TIMEOUT").unwrap_or_else(|_| "3600".to_string()),
        })
    }

    /// The exact `flash_serve` flag set the entrypoint passes in every
    /// launching mode (spec: "Env-var → binary mapping").
    fn serve_args(&self, bind: &str, checkpoint: &str) -> Vec<String> {
        vec![
            "--ck".to_string(),
            checkpoint.to_string(),
            "--port".to_string(),
            self.port.clone(),
            "--bind".to_string(),
            bind.to_string(),
            "--slots".to_string(),
            self.slots.clone(),
            "--ctx".to_string(),
            self.ctx_raw.clone(),
            "--max-tok".to_string(),
            self.max_tok.clone(),
            "--kv-pool".to_string(),
            self.pool.clone(),
        ]
    }

    /// The `serve_api.py` flag set (entrypoint lines 1073–1079, minus the
    /// mode-dependent `--host`/`--engine` differences).
    fn api_args(&self, tokenizer: &str, host: &str, engine: &str) -> Vec<String> {
        vec![
            "--tokenizer".to_string(),
            tokenizer.to_string(),
            "--engine".to_string(),
            engine.to_string(),
            "--host".to_string(),
            host.to_string(),
            "--port".to_string(),
            self.api_port.clone(),
            "--max-tokens-cap".to_string(),
            self.max_tokens_cap.clone(),
            "--context".to_string(),
            self.ctx_raw.clone(),
            "--queue-timeout".to_string(),
            self.queue_timeout.clone(),
        ]
    }
}

/// The API bind host for the `all`/`api` modes. The reference v0.20.5
/// entrypoint hard-codes `::` (entrypoint lines 1100/1862); `HALOGEN_API_BIND`
/// is a port-original override so an IPv4-only client (e.g. a local proxy or
/// tool that dials `127.0.0.1`) can reach the front end. Unset keeps the
/// reference `::`; set it to `0.0.0.0` (or `127.0.0.1`) for IPv4.
fn api_host() -> String {
    env::var("HALOGEN_API_BIND").unwrap_or_else(|_| "::".to_string())
}

// ---------------------------------------------------------------------------
// Sibling binary resolution (see module docs)
// ---------------------------------------------------------------------------

/// Resolve a workspace sibling binary (`flash_serve`, `halogen-tools`,
/// `halogen-npu`, `halogen-healthcheck`) by the documented order:
/// `COLD_CATHODE_<NAME>` → the reference `_hg_*` override → a sibling of the
/// running executable → `PATH`.
fn resolve_sibling(name: &str, hg_var: Option<&str>) -> Option<PathBuf> {
    let override_var = format!("COLD_CATHODE_{}", name.to_uppercase().replace('-', "_"));
    if let Some(path) = env::var(&override_var).ok().filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(path));
    }
    if let Some(var) = hg_var {
        if let Some(path) = env::var(var).ok().filter(|p| !p.is_empty()) {
            return Some(PathBuf::from(path));
        }
    }
    if let Ok(exe) = env::current_exe() {
        let sibling = exe.parent()?.join(name);
        if sibling.is_file() {
            return Some(sibling);
        }
    }
    env::var("PATH")
        .ok()?
        .split(':')
        .map(|dir| Path::new(dir).join(name))
        .find(|candidate| candidate.is_file())
}

/// Resolve the Python front-end interpreter (`_hg_python`, then the
/// reference store path, then `PATH`).
fn resolve_python() -> Option<PathBuf> {
    if let Some(path) = env::var("_hg_python").ok().filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(path));
    }
    let reference = PathBuf::from(REF_PYTHON);
    if reference.is_file() {
        return Some(reference);
    }
    env::var("PATH")
        .ok()?
        .split(':')
        .map(|dir| Path::new(dir).join("python3"))
        .find(|candidate| candidate.is_file())
}

/// Resolve a Python front-end tool script: the cold-cathode package's own
/// `share/halogen/tools/<name>` when present (the spec's rewrite table maps
/// `/halogen/tools/*` to `$out/share/halogen/tools/*`), else the reference
/// package's copy.
fn share_file(name: &str) -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        if let Some(root) = exe.parent().and_then(|bin| bin.parent()) {
            let candidate = root.join("share/halogen/tools").join(name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    Path::new(REF_ROOT).join("share/halogen/tools").join(name)
}

// ---------------------------------------------------------------------------
// Process helpers (emulated exec, file probes)
// ---------------------------------------------------------------------------

/// Spawn `program` with `args`, removing `strip` from the child environment
/// (the entrypoint's `env "${ENGINE_ENV_U[@]}"` pattern), and return its
/// exit code. Emulates `exec` via wait + exit (module docs).
fn exec_program(program: &Path, args: &[&str], strip: &[&str]) -> i32 {
    let mut command = Command::new(program);
    command.args(args);
    for var in strip {
        command.env_remove(var);
    }
    match command.status() {
        Ok(status) => exit_code_of(status),
        // bash: a program that cannot be found exits 127, one that exists
        // but is not executable 126 (matches the healthcheck port).
        Err(err) if err.kind() == io::ErrorKind::NotFound => 127,
        Err(_) => 126,
    }
}

/// Spawn a background child with the same environment-stripping semantics.
fn spawn(program: &Path, args: &[&str], strip: &[&str]) -> Option<Child> {
    let mut command = Command::new(program);
    command.args(args);
    for var in strip {
        command.env_remove(var);
    }
    command.spawn().ok()
}

/// Spawn a background child with stdout and stderr redirected to `log`.
fn spawn_logged(program: &Path, args: &[&str], strip: &[&str], log: &str) -> Option<Child> {
    let Ok(file) = fs::File::create(log) else {
        return None;
    };
    let mut command = Command::new(program);
    command.args(args);
    for var in strip {
        command.env_remove(var);
    }
    let stderr = file.try_clone().ok()?;
    command
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(stderr));
    command.spawn().ok()
}

fn exit_code_of(status: process::ExitStatus) -> i32 {
    #[cfg(unix)]
    let signal = status.signal().map(|sig| 128 + sig);
    #[cfg(not(unix))]
    let signal: Option<i32> = None;
    status.code().or(signal).unwrap_or(1)
}

fn is_file(path: &str) -> bool {
    Path::new(path).is_file()
}

/// bash `[ -r f ] && [ -w f ]` for a file — probed by opening read-write.
fn path_writable(path: &Path) -> bool {
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .is_ok()
}

/// bash `dirname`: strip the last component; a bare name maps to `.`.
fn parent_dir(path: &str) -> String {
    match Path::new(path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.display().to_string(),
        Some(_) | None => ".".to_string(),
    }
}

/// bash `[ -d dir ] && [ -w dir ]` — std has no `access(2)`, so probe by
/// creating (and removing) a marker file.
fn dir_writable(dir: &str) -> bool {
    if !Path::new(dir).is_dir() {
        return false;
    }
    let marker = Path::new(dir).join(".hgntest");
    let existed = marker.exists();
    if fs::File::create(&marker).is_err() {
        return false;
    }
    if !existed {
        let _ = fs::remove_file(&marker);
    }
    true
}

/// bash `head -c 4 "$file"` — the first four bytes, if readable. Looped to
/// exhaustion: a single `read` may legitimately return short even with more
/// buffered, which `head -c 4` would never do.
fn head4(path: &str) -> Option<[u8; 4]> {
    use std::io::Read;
    let mut file = fs::File::open(path).ok()?;
    let mut buf = [0u8; 4];
    let mut filled = 0;
    while filled < 4 {
        match file.read(&mut buf[filled..]) {
            Ok(0) | Err(_) => return None,
            Ok(read) => filled += read,
        }
    }
    Some(buf)
}

/// `du -h "$file" | cut -f1` — the 1 KiB-block human size (used by
/// `need_head`'s success line). Approximation (review L6): derived from the
/// file's apparent size with `{:.1}` formatting, which can differ from GNU
/// du's block-based rounding by 0.1 at some sizes; no live matrix case
/// exercises the feed line — re-derive against GNU du if one is added.
fn du_h(path: &str) -> String {
    let bytes = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let kib = (bytes.div_ceil(1024)).max(1);
    let (value, unit) = if kib < 1024 {
        (kib as f64, "K")
    } else if kib < 1024 * 1024 {
        (kib as f64 / 1024.0, "M")
    } else {
        (kib as f64 / (1024.0 * 1024.0), "G")
    };
    format!("{value:.1}{unit}")
}

// ---------------------------------------------------------------------------
// Preflight helpers (structural ports — see module docs)
// ---------------------------------------------------------------------------

/// `host_preflight` (lines 261–289): the `/dev/kfd` + `/dev/dri` +
/// `/sys` kfd topology checks. Returns false when the host cannot run the
/// server (the caller prints the wrapper line and exits 1).
fn host_preflight() -> bool {
    let sys = env::var("_hg_sys")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/sys".to_string());
    let dev = env::var("_hg_dev")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/dev".to_string());
    let mut bad = false;
    let kfd = Path::new(&dev).join("kfd");
    if !kfd.exists() {
        if Path::new(&dev).join("dxg").exists() {
            eprintln!("halogen: this looks like WSL2: /dev/dxg is here and /dev/kfd is not. WSL2 is not a supported host for this server; run it on Linux on the machine itself.");
        } else {
            eprintln!(
                "halogen: there is no /dev/kfd in this container, so the GPU was not passed in."
            );
            eprintln!("  Add  --device /dev/kfd --device /dev/dri  and, with podman, --group-add keep-groups (with docker: --group-add video --group-add render).");
        }
        bad = true;
    } else if !path_writable(&kfd) {
        // `[ -r ] && [ -w ]` — the warning goes to stdout (line 272).
        println!("halogen: WARNING /dev/kfd is here but this user may not be able to open it. If the engine cannot find the GPU, check the group mapping: --group-add keep-groups with podman, --group-add video --group-add render with docker.");
    }
    if !bad {
        let has_render = fs::read_dir(Path::new(&dev).join("dri"))
            .map(|entries| {
                entries
                    .flatten()
                    .any(|entry| entry.file_name().to_string_lossy().starts_with("renderD"))
            })
            .unwrap_or(false);
        if !has_render {
            eprintln!("halogen: WARNING there is no render node under /dev/dri in this container; pass --device /dev/dri as well as /dev/kfd.");
        }
    }
    let mut gpus = String::new();
    let mut found = false;
    let nodes = Path::new(&sys).join("class/kfd/kfd/topology/nodes");
    if let Ok(entries) = fs::read_dir(&nodes) {
        for entry in entries.flatten() {
            let properties = entry.path().join("properties");
            if !properties.is_file() {
                continue;
            }
            // awk '$1 == "gfx_target_version" {print $2; exit}'
            let version = fs::read_to_string(&properties)
                .unwrap_or_default()
                .lines()
                .find(|line| line.split_whitespace().next() == Some("gfx_target_version"))
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("")
                .to_string();
            if version.is_empty() || version == "0" {
                continue;
            }
            gpus.push(' ');
            gpus.push_str(&version);
            if version == "110501" {
                found = true;
            }
        }
    }
    if !gpus.is_empty() && !found {
        eprintln!("halogen: the GPU here is not a Strix Halo (gfx1151): the kernel reports gfx_target_version{gpus}, and this server is built for gfx1151 (110501) only.");
        bad = true;
    }
    !bad
}

/// `need_ckpt` (v0.22.3 entrypoint lines 969–1000), structurally ported:
/// host preflight, the concurrency-mode gate, the HARD engine selection, the
/// delta probe, the dense27 composable refusal, the tuning-plan copy and the
/// checkpoint existence check with the exact messages. The download
/// planning (`maybe_download`, O45), `drafter_head`, the GGUF/sidecar/legacy/
/// ngram/vision checks, the concurrency note's checkpoint-facts leg, the
/// adapters' Python scan, the dense stack defaults' adapters leg and the
/// KV/GTT budget notes are deferred (module docs).
fn need_ckpt(checkpoint: &str, sel: &mut EngineSel) -> Result<(), i32> {
    if !host_preflight() {
        eprintln!("halogen: this container cannot run the server as started; nothing was downloaded or loaded.");
        return Err(1);
    }
    conc_mode_check(checkpoint)?;
    // `maybe_download` deferred: fetch orchestration (network + hf binary).
    engine_select(checkpoint, sel, false, false)?;
    delta_setup(checkpoint, sel, false)?;
    if sel.geom == "dense27" {
        set_default("HALOGEN_FORK_GIB", "3");
        if env::var("HALOGEN_COMPOSABLE_CONTEXT").unwrap_or_default() == "1" {
            eprintln!("halogen: HALOGEN_COMPOSABLE_CONTEXT=1 is not available on Qwen3.8-27B in this release; unset it (the prompt cache works as usual).");
            return Err(1);
        }
    }
    tuning_plan_copy(&sel.geom);
    if !is_file(checkpoint) {
        eprintln!("halogen: no checkpoint at {checkpoint}");
        eprintln!("  mount it:  -v /path/to/models:/models:ro");
        eprintln!("  or point:  -e HALOGEN_CHECKPOINT=/models/<file>.hgn (or any shard of a GGUF)");
        return Err(1);
    }
    // `is_gguf || drafter_head`, `check_gguf`/`check_sidecar`, `legacy_note`,
    // `check_ngram_table` and `check_vision` deferred (module docs): all
    // need a real checkpoint plus the engine/tools probes or network fetches.
    conc_mode_note(checkpoint, &sel.geom)?;
    adapters_setup(checkpoint)?;
    dense_stack_defaults(&sel.geom);
    // `kv_budget_note`/`gtt_note` deferred: host-memory assembly (the rate
    // table they consume is ported as `kv_rates`/`cache_gib_for`).
    Ok(())
}

// ---------------------------------------------------------------------------
// v0.22.3 concurrency-mode autopilot (O42), adapters (O44), ledger rates
// (O43) and the delta probe (O48)
// ---------------------------------------------------------------------------

/// A non-empty environment value (bash `-n "${VAR:-}"` guards).
fn nonempty_env(key: &str) -> Option<String> {
    env::var(key).ok().filter(|value| !value.is_empty())
}

/// The `${HALOGEN_IMAGE_GEOM:-flash_next}` reading (the EXPORTED geometry).
fn geom_exported() -> String {
    nonempty_env("HALOGEN_IMAGE_GEOM").unwrap_or_else(|| "flash_next".to_string())
}

/// `is_gguf` (line 1002): the checkpoint file exists and starts with `GGUF`.
fn is_gguf_path(checkpoint: &str) -> bool {
    is_file(checkpoint) && head4(checkpoint) == Some(*b"GGUF")
}

/// The checkpoint shapes the concurrency mode refuses or auto-offs
/// (`case ... in *.gguf|*/qwen38-flash-next-w4b.hgn)`).
fn conc_bad_format(checkpoint: &str) -> bool {
    case_glob("*.gguf", checkpoint) || case_glob("*/qwen38-flash-next-w4b.hgn", checkpoint)
}

/// `conc_mode_auto`'s decision (lines 762–780) as a pure function: the
/// first applicable reason (drafting overrides, drafting off, a
/// non-current-format checkpoint, an unmeasured geometry) and the mode it
/// implies. An empty reason means the mode is on silently.
fn conc_auto_decision(checkpoint: &str, geom: &str) -> (String, &'static str) {
    if let Some(value) = nonempty_env("HALOGEN_HT_TG_DEC") {
        if value != "1" {
            return (format!("HALOGEN_HT_TG_DEC={value} is set"), "0");
        }
    }
    if let Some(value) = nonempty_env("HALOGEN_TICK_TG") {
        if value != "1" {
            return (format!("HALOGEN_TICK_TG={value} is set"), "0");
        }
    }
    let mtp = nonempty_env("HALOGEN_MTP").unwrap_or_else(|| "1".to_string());
    if mtp.starts_with('0') {
        return (format!("HALOGEN_MTP={mtp} turns drafting off"), "0");
    }
    if conc_bad_format(checkpoint) {
        return (
            format!(
                "{} is not in this server's current format",
                base_name(checkpoint)
            ),
            "0",
        );
    }
    if geom != "flash_next" && geom != "qwen4a3" {
        return (
            format!("the mode has not been measured on this model (the {geom} engine)"),
            "0",
        );
    }
    (String::new(), "1")
}

/// `conc_mode_auto` (lines 762–780) with its side effects: the decision
/// becomes the exported `HALOGEN_CONC_MODE`, and a reasoned shut-off prints
/// the off line (stderr). Sets the process-global `CONC_AUTO` flag (the
/// entrypoint's internal variable) that `conc_mode_note` reads.
fn conc_mode_auto(checkpoint: &str) {
    let (why, mode) = conc_auto_decision(checkpoint, &geom_exported());
    CONC_AUTO_FLAG.store(true, std::sync::atomic::Ordering::Relaxed);
    if why.is_empty() {
        env::set_var("HALOGEN_CONC_MODE", mode);
        return;
    }
    env::set_var("HALOGEN_CONC_MODE", "0");
    eprintln!("halogen: the concurrency mode is off for this start: {why} (HALOGEN_CONC_MODE=0 says so explicitly).");
}

/// `conc_mode_file_refuse` (lines 755–761): the three-line refusal and its
/// exit code 2.
fn conc_mode_file_refuse(checkpoint: &str) -> i32 {
    eprintln!("halogen: HALOGEN_CONC_MODE=1 needs a checkpoint in this server's current format (the default, qwen38-flash-next-v2.hgn, is one), and this start serves {checkpoint}.");
    eprintln!("  With that file the concurrency mode would serve no more requests together than the default mode does.");
    eprintln!(
        "  Unset HALOGEN_CONC_MODE, or point HALOGEN_CHECKPOINT at a current file. Not starting."
    );
    2
}

/// `conc_mode_check` (lines 781–809): unset/empty auto-decides; `0` passes;
/// `1` faces the combination refusals (bad value → 1, drafting overrides or
/// `HALOGEN_MTP=0*` or a non-current-format checkpoint → 2).
fn conc_mode_check(checkpoint: &str) -> Result<(), i32> {
    // `${HALOGEN_CONC_MODE:-}`: unset AND set-but-empty both auto-decide.
    match env::var("HALOGEN_CONC_MODE")
        .ok()
        .filter(|v| !v.is_empty())
        .as_deref()
    {
        None => {
            conc_mode_auto(checkpoint);
            return Ok(());
        }
        Some("0") => return Ok(()),
        Some("1") => {}
        Some(value) => {
            eprintln!("halogen: HALOGEN_CONC_MODE={value} is not a setting: use 1 for the concurrency mode, or leave it unset");
            return Err(1);
        }
    }
    let mut bad = String::new();
    if let Some(value) = nonempty_env("HALOGEN_HT_TG_DEC") {
        if value != "1" {
            push_bad(&mut bad, &format!("HALOGEN_HT_TG_DEC={value}"));
        }
    }
    if let Some(value) = nonempty_env("HALOGEN_TICK_TG") {
        if value != "1" {
            push_bad(&mut bad, &format!("HALOGEN_TICK_TG={value}"));
        }
    }
    if !bad.is_empty() {
        eprintln!("halogen: HALOGEN_CONC_MODE=1 cannot be combined with{bad}.");
        eprintln!("  The concurrency mode decides that itself and the engine would ignore the value given.");
        eprintln!("  Unset it, or unset HALOGEN_CONC_MODE to keep it. Not starting.");
        return Err(2);
    }
    let mtp = nonempty_env("HALOGEN_MTP").unwrap_or_else(|| "1".to_string());
    if mtp.starts_with('0') {
        eprintln!("halogen: HALOGEN_CONC_MODE=1 cannot be combined with HALOGEN_MTP={mtp}.");
        eprintln!("  The concurrency mode is requests drafting together, and HALOGEN_MTP={mtp} turns drafting off: the server would");
        eprintln!("  draft nothing, run one request alone slower than the default mode does, and gain only from 9 requests at once.");
        eprintln!("  Unset HALOGEN_MTP, or unset HALOGEN_CONC_MODE. Not starting.");
        return Err(2);
    }
    if conc_bad_format(checkpoint) {
        return Err(conc_mode_file_refuse(checkpoint));
    }
    Ok(())
}

/// bash `bad="${bad:+$bad and }ITEM"` accumulation.
fn push_bad(bad: &mut String, item: &str) {
    if bad.is_empty() {
        bad.push_str(item);
    } else {
        bad.push_str(" and ");
        bad.push_str(item);
    }
}

/// `conc_mode_note` (lines 810–829): the mode-ON announcement (stdout) or,
/// for an auto-decided start whose checkpoint turns out non-current, the
/// auto shut-off line; an explicitly-set `1` on such a checkpoint is refused
/// (exit 2). The `ckpt_facts` precision leg is deferred (needs the engine's
/// `--resident-gib` probe): only the GGUF shape is detected here.
fn conc_mode_note(checkpoint: &str, geom: &str) -> Result<(), i32> {
    let mode = env::var("HALOGEN_CONC_MODE").unwrap_or_default();
    if mode != "1" {
        conc_mode_defaults(checkpoint, geom);
        return Ok(());
    }
    let off = is_gguf_path(checkpoint);
    if off {
        // The auto flag is process-global (set by `conc_mode_auto` in the
        // check step far above in the same single-threaded flow).
        if conc_auto_was_set() {
            env::set_var("HALOGEN_CONC_MODE", "0");
            eprintln!("halogen: the concurrency mode is off for this start: {} is not in this server's current format (HALOGEN_CONC_MODE=0 says so explicitly).", base_name(checkpoint));
            conc_mode_defaults(checkpoint, geom);
            return Ok(());
        }
        return Err(conc_mode_file_refuse(checkpoint));
    }
    let slots = env::var("HALOGEN_KV_SLOTS").unwrap_or_else(|_| "4".to_string());
    let source = if conc_auto_was_set() {
        "the default; HALOGEN_CONC_MODE=0 turns it off"
    } else {
        "HALOGEN_CONC_MODE=1"
    };
    println!("halogen: concurrency mode ON ({source}): up to 8 requests at a time are served with drafting, 9 to 16 together without it; this start has {slots} slots (HALOGEN_KV_SLOTS: how many requests are served at once). A reply can differ from the reply of a start with HALOGEN_CONC_MODE=0.");
    conc_mode_defaults(checkpoint, geom);
    Ok(())
}

/// The `CONC_AUTO` flag lives in a process-global because the note runs far
/// from the check in the call graph (single-threaded launcher flow).
static CONC_AUTO_FLAG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn conc_auto_was_set() -> bool {
    CONC_AUTO_FLAG.load(std::sync::atomic::Ordering::Relaxed)
}

fn conc_mode_defaults(checkpoint: &str, geom: &str) {
    let mut cur = 1;
    if is_gguf_path(checkpoint) || conc_bad_format(checkpoint) {
        cur = 0;
    }
    // The `ckpt_facts`/CK_OWN_PREC leg is deferred (engine probe).
    if geom == "qwen4a3" {
        cur = 0;
    }
    if cur == 1 {
        set_default("HALOGEN_NGRAM_DEC_EARLY", "1");
    }
    if env::var("HALOGEN_CONC_MODE").unwrap_or_default() != "1" {
        return;
    }
    let exported = geom_exported();
    let mut int = 3;
    if exported != "flash_next" && exported != "qwen4a3" {
        int = 0;
    }
    let mut tick_one = 3;
    if geom == "qwen4a3" {
        tick_one = 7;
    }
    set_default("HALOGEN_CONC_HEADS", "1");
    set_default("HALOGEN_TICK_ONE", &tick_one.to_string());
    set_default("HALOGEN_HT_TG_RING", "1");
    set_default("HALOGEN_CONC_SHAPE", "mode");
    set_default("HALOGEN_JHEAD_LAST_ROW", "1");
    set_default("HALOGEN_HT_INT", &int.to_string());
    if geom == "qwen4a3" {
        set_default("HALOGEN_WIDE_PASS", "1307967");
        set_default("HALOGEN_HT_WIDE_TILE", "2");
        set_default("HALOGEN_HT_DN889", "1");
    }
    if geom == "flash_next" || geom == "qwen4a3" {
        set_default("HALOGEN_PLD_SAMPLED", "1");
    }
}

/// `adapters_setup` (lines 857–900), launcher side: the directory scan
/// guard, the Qwen3.8-27B-only notice and the mutual-exclusion refusal. The
/// `lora_to_hgn.py --scan` execution and its summary lines are deferred
/// (module docs): they need a real dense27 checkpoint plus the Python scan.
fn adapters_setup(checkpoint: &str) -> Result<(), i32> {
    let dir = format!("{}/adapters", parent_dir(checkpoint));
    if !Path::new(&dir).is_dir() {
        return Ok(());
    }
    if is_gguf_path(checkpoint) {
        return Ok(());
    }
    let geom = geom_exported();
    if geom == "flash_next" || geom == "qwen4a3" {
        eprintln!(
            "halogen: adapters are served on Qwen3.8-27B only; {dir} is not read on this model"
        );
        return Ok(());
    }
    let mut bad = String::new();
    if env::var("HALOGEN_CONC_MODE").unwrap_or_default() == "1" {
        push_bad(&mut bad, "HALOGEN_CONC_MODE=1");
    }
    match nonempty_env("HALOGEN_HT_INT") {
        Some(value) if value != "0" => push_bad(&mut bad, &format!("HALOGEN_HT_INT={value}")),
        _ => {}
    }
    if env::var("HALOGEN_COMPOSABLE_CONTEXT").unwrap_or_default() == "1" {
        push_bad(&mut bad, "HALOGEN_COMPOSABLE_CONTEXT=1");
    }
    if nonempty_env("HALOGEN_LORA").is_some() {
        push_bad(&mut bad, "HALOGEN_LORA");
    }
    if !bad.is_empty() {
        eprintln!("halogen: {dir} holds adapters, and they cannot be served together with {bad}.");
        eprintln!("  Unset {bad} (HALOGEN_CONC_MODE=0 keeps the default mode), or move the adapters/ folder away. Not starting.");
        return Err(1);
    }
    Ok(())
}

/// `dense_stack_defaults` (lines 901–911): the dense27-only export block
/// (adapters force `HALOGEN_HT_INT=0`; the notice line lives in
/// `head_trunk_defaults`).
fn dense_stack_defaults(geom: &str) {
    if geom != "dense27" {
        return;
    }
    let mut int = 3;
    if nonempty_env("HALOGEN_ADAPTERS").is_some() {
        int = 0;
    }
    set_default("HALOGEN_HT_INT", &int.to_string());
    set_default("HALOGEN_MATMUL_NEAR", "1");
    set_default("HALOGEN_HT_TRUNK_GEMM", "3072");
    set_default("HALOGEN_HT_DOWN_DIRECT", "1");
    set_default("HALOGEN_ATTN_FA", "32");
}

/// `head_trunk_defaults` (lines 912–926): the trunk notice (stderr). The
/// `ckpt_facts`/precision leg of the `HALOGEN_HT_INT=3` default is deferred
/// (engine probe); the subshell mode peek reproduces `conc_mode_auto`'s
/// decision without touching the parent's `CONC_AUTO` flag.
fn head_trunk_defaults(checkpoint: &str, geom: &str) {
    if geom == "dense27" {
        dense_stack_defaults(geom);
    } else {
        let mode = match env::var("HALOGEN_CONC_MODE").ok() {
            Some(value) if !value.is_empty() => value,
            _ => conc_auto_decision(checkpoint, &geom_exported())
                .1
                .to_string(),
        };
        if mode == "1" && !is_gguf_path(checkpoint) {
            // The `ckpt_facts && CK_OWN_PREC == 1` guard is deferred.
            set_default("HALOGEN_HT_INT", "3");
        }
    }
    let ht_int = env::var("HALOGEN_HT_INT").unwrap_or_default();
    let ht_int = if ht_int.is_empty() { "0" } else { &ht_int };
    eprintln!(
        "halogen head: the server's trunk for {}: HALOGEN_HT_INT={ht_int}",
        base_name(checkpoint)
    );
}

/// Route a `delta_setup` line to stdout or stderr (the `head`/`profile` arms
/// invoke the function with `>&2`; `need_ckpt` leaves it on stdout).
fn emit_routed(msg: &str, to_stderr: bool) {
    if to_stderr {
        eprintln!("{msg}");
    } else {
        println!("{msg}");
    }
}

/// `delta_check_line` (v0.22.3 entrypoint lines 931–934): run the engine
/// family binary with `--delta-check <ckpt>`, capturing the merged
/// stdout+stderr and the exit code. A missing binary records 127 (bash's
/// `|| DC_RC=$?` around a failed command).
fn delta_check(engine: Option<&Path>, checkpoint: &str) -> (i32, String) {
    let Some(engine) = engine else {
        return (127, String::new());
    };
    match Command::new(engine)
        .arg("--delta-check")
        .arg(checkpoint)
        .output()
    {
        Ok(output) => {
            // bash `|| DC_RC=$?` records a signal death as 128+signo.
            #[cfg(unix)]
            let rc = output
                .status
                .code()
                .or_else(|| output.status.signal().map(|signal| 128 + signal))
                .unwrap_or(1);
            #[cfg(not(unix))]
            let rc = output.status.code().unwrap_or(1);
            // bash captures the two streams interleaved (`2>&1`); the port
            // concatenates stdout-then-stderr. Immaterial for the `delta`
            // line scan and the ≤3-line `why` excerpt (the engine writes its
            // verdict lines to one stream), noted as a documented surface.
            (
                rc,
                String::from_utf8_lossy(&output.stdout).into_owned()
                    + &String::from_utf8_lossy(&output.stderr),
            )
        }
        Err(_) => (127, String::new()),
    }
}

/// `delta_setup` (lines 936–967), structural port: the fine-tune delta
/// probe and its verdict wordings (0 recognised-over / 2 base-not-beside /
/// 3 made-over-a-different-base / * unreadable). The rc-2 `hf download`
/// fetch leg is DEFERRED (network + a models-volume write; the matrix never
/// sets `HALOGEN_DOWNLOAD`): with the fetch skipped, the rc-2 refusal below
/// is what a fetch-less host converges to anyway. The `DELTA_BASE` side
/// effect feeds the deferred `drafter_head` only.
fn delta_setup(checkpoint: &str, sel: &EngineSel, to_stderr: bool) -> Result<(), i32> {
    if !is_file(checkpoint) || head4(checkpoint) == Some(*b"GGUF") {
        return Ok(());
    }
    let (rc, out) = delta_check(sel.bin_path().as_deref(), checkpoint);
    if rc == 1 {
        return Ok(());
    }
    // `awk '$1 == "delta" {print $2; exit}'` over the merged output.
    let mut name = String::new();
    for line in out.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 2 && fields[0] == "delta" {
            name = fields[1].to_string();
            break;
        }
    }
    if name.is_empty() {
        return Ok(());
    }
    let dir = parent_dir(checkpoint);
    // `grep -v '^delta ' | head -3` — the engine's explanation lines.
    let why: String = out
        .lines()
        .filter(|line| !line.starts_with("delta "))
        .take(3)
        .collect::<Vec<_>>()
        .join("\n");
    let base = base_name(checkpoint);
    match rc {
        0 => {
            emit_routed(
                &format!("halogen: {base} is a fine-tune's changed tensors over {name} (beside it, its identity verified)"),
                to_stderr,
            );
            Ok(())
        }
        2 => {
            emit_routed(
                &format!(
                    "halogen: {base} is a fine-tune's changes over {name}, which is not in {dir}."
                ),
                to_stderr,
            );
            emit_routed(
                &format!("  Put the published {name} beside it, or start once with HALOGEN_DOWNLOAD set and the volume read-write."),
                to_stderr,
            );
            Err(1)
        }
        3 => {
            emit_routed(
                &format!(
                    "halogen: {base} was made over a different {name} than the one in {dir}: {why}"
                ),
                to_stderr,
            );
            emit_routed(
                &format!(
                    "  Use the {name} it was made against, or make the delta again over this one."
                ),
                to_stderr,
            );
            Err(1)
        }
        _ => {
            emit_routed(
                &format!("halogen: {base} cannot be read as a delta: {why}"),
                to_stderr,
            );
            Err(1)
        }
    }
}

/// The per-geometry KV rate table `kv_rates` (lines 244–256): positions
/// per page (`pp`), cache rows (`rows`) and per-slot bytes (`slot_bytes`),
/// halved under `HALOGEN_KV8=1`. Consumed by [`cache_gib_for`] and the
/// (deferred) `kv_budget_note`/`gtt_note` assemblies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KvRates {
    pub pp: u64,
    pub rows: u64,
    pub slot_bytes: u64,
}

pub fn kv_rates(geom: &str, kv8: bool) -> KvRates {
    match geom {
        "dense27" => KvRates {
            pp: if kv8 { 41360 } else { 74816 },
            rows: if kv8 { 36176 } else { 69632 },
            slot_bytes: 160781653,
        },
        "qwen4a3" => KvRates {
            pp: if kv8 { 14456 } else { 25280 },
            rows: if kv8 { 11704 } else { 22528 },
            slot_bytes: 67108864,
        },
        _ => KvRates {
            pp: if kv8 { 16712 } else { 29500 },
            rows: if kv8 { 13832 } else { 26624 },
            slot_bytes: 120586240,
        },
    }
}

/// `need_tokenizer` (lines 733–747), verbatim messages.
fn need_tokenizer(checkpoint: &str) -> Result<(), i32> {
    let mut tokenizer = env::var("HALOGEN_TOKENIZER").unwrap_or_else(|_| "/tokenizer".to_string());
    if !is_file(&format!("{tokenizer}/tokenizer.json")) && tokenizer == "/tokenizer" {
        let beside = format!("{}/tokenizer", parent_dir(checkpoint));
        if is_file(&format!("{beside}/tokenizer.json")) {
            println!("halogen: no /tokenizer mount, using {beside} from the models volume");
            tokenizer = beside;
            env::set_var("HALOGEN_TOKENIZER", &tokenizer);
        }
    }
    if !is_file(&format!("{tokenizer}/tokenizer.json")) {
        eprintln!("halogen: no tokenizer.json in {tokenizer}");
        eprintln!("  mount the weights directory at /models (it contains tokenizer/),");
        eprintln!("  or point HALOGEN_TOKENIZER at a FLAT tokenizer dir");
        eprintln!("  (cp -L out of an HF snapshot; symlinks dangle in a container)");
        return Err(1);
    }

    // v0.22.3 (entrypoint lines 1250–1266): the chat-template family
    // cross-check. `grep -q` over the template decides the family; the
    // pair (selected geometry, family) refuses on a mismatch. The port
    // reads the template as UTF-8 (a Jinja template is text; bash's grep
    // would still match byte content — noted, untested surface).
    let chat_template = env::var("HALOGEN_CHAT_TEMPLATE").unwrap_or_default();
    let tj = format!("{tokenizer}/chat_template.jinja");
    if chat_template.is_empty() && is_file(&tj) && is_file(checkpoint) {
        let family = match fs::read_to_string(&tj) {
            Ok(template) if template.contains("<|im_start|>tool") => "qwen4",
            Ok(template) if template.contains("<tool_response>") => "qwen3",
            _ => "",
        };
        let geom = env::var("HALOGEN_IMAGE_GEOM")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "flash_next".to_string());
        match (geom.as_str(), family) {
            ("qwen4a3", "qwen3") => {
                eprintln!("halogen: the tokenizer in {tokenizer} is Qwen 3.x's, and {} is Qwen4-35B-A3B: its chat format differs.", base_name(checkpoint));
                eprintln!("  Point HALOGEN_TOKENIZER at Qwen4-35B-A3B's tokenizer folder (the one its weights repo ships). Not starting.");
                return Err(1);
            }
            ("qwen4a3", _) => {
                if !is_file(&format!("{tokenizer}/generation_config.json")) {
                    eprintln!("halogen: NOTE no generation_config.json in {tokenizer}: put the model's own there (it declares the model's second end-of-turn id).");
                }
            }
            (_, "qwen4") => {
                eprintln!("halogen: the tokenizer in {tokenizer} is Qwen4's, and {} is not a Qwen4 model: its chat format differs.", base_name(checkpoint));
                eprintln!(
                    "  Point HALOGEN_TOKENIZER at this model's own tokenizer folder. Not starting."
                );
                return Err(1);
            }
            _ => {}
        }
    }
    Ok(())
}

/// `check_defaults` (lines 1061–1067): run `serve_api.py --check-defaults`.
fn check_defaults(eng: &Engine) -> Result<(), i32> {
    const INVALID_DEFAULTS: &str =
        "halogen: a HALOGEN_* request default is invalid (see above); not starting";
    let tokenizer = env::var("HALOGEN_TOKENIZER").unwrap_or_else(|_| "/tokenizer".to_string());
    let Some(python) = resolve_python() else {
        eprintln!("{INVALID_DEFAULTS}");
        return Err(1);
    };
    let args = [
        share_file("serve_api.py").display().to_string(),
        "--tokenizer".to_string(),
        tokenizer,
        "--max-tokens-cap".to_string(),
        eng.max_tokens_cap.clone(),
        "--check-defaults".to_string(),
    ];
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match exec_program(&python, &args, &[]) {
        0 => Ok(()),
        _ => {
            eprintln!("{INVALID_DEFAULTS}");
            Err(1)
        }
    }
}

/// `need_head` (lines 588–613): resolve and validate the MTP draft head.
fn need_head(dir: &str) -> Result<String, i32> {
    let head = env::var("HALOGEN_MTP_HEAD")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| format!("{dir}/qwen38-flash-next-mtp.hgn"));
    if !is_file(&head) {
        let download = env::var("HALOGEN_DOWNLOAD").ok().filter(|v| !v.is_empty());
        if let Some(download) = download.filter(|_| dir_writable(dir)) {
            let name = head.rsplit('/').next().unwrap_or(&head).to_string();
            if let Some(hf) = env::var("_hg_hf").ok().filter(|p| !p.is_empty()) {
                println!("halogen: fetching the draft head {name} from {download} (1.4 GiB)");
                exec_program(
                    Path::new(&hf),
                    &["download", &download, &name, "--local-dir", dir],
                    &[],
                );
            }
        }
        if !is_file(&head) {
            eprintln!("halogen: no draft head at {head}");
            eprintln!("  A GGUF trunk needs the engine's MTP head file, qwen38-flash-next-mtp.hgn (1.4 GiB),");
            eprintln!("  from the weights repo. Put it beside the GGUF, point HALOGEN_MTP_HEAD at it, or start");
            eprintln!("  once with HALOGEN_DOWNLOAD set and the models volume mounted read-write.");
            return Err(1);
        }
    }
    if head4(&head) != Some(*b"HGN1") {
        eprintln!("halogen: HALOGEN_MTP_HEAD={head} is not the engine's draft head file (its first bytes are not HGN1).");
        eprintln!("  A GGUF draft head (…-MTP-draft.gguf, llama.cpp's) is not read by this engine. The head it runs is");
        eprintln!("  its own qwen38-flash-next-mtp.hgn (1.4 GiB) from the weights repo: put it beside the GGUF, point");
        eprintln!("  HALOGEN_MTP_HEAD at it, or start once with HALOGEN_DOWNLOAD set and the models volume mounted read-write.");
        return Err(1);
    }
    env::set_var("HALOGEN_MTP_HEAD", &head);
    println!("halogen: draft head {head} ({})", du_h(&head));
    Ok(head)
}

/// `tuning_plan_copy` (v0.22.3 entrypoint lines 652–668, O46): copy the
/// baked tuning plan to /tmp when the environment still points at it. The
/// baked name is geometry-selected: `flash-tune.plan` for flash_next
/// (itself retuned per release), `dense27-tune.plan` for dense27 when the
/// package carries it, and for qwen4a3 the plan is REQUIRED — a missing
/// `qwen4a3-tune.plan` unsets `HALOGEN_MATMUL_TUNING_FILE` altogether (the
/// nix package ships only the flash plan; the image carries all three).
fn tuning_plan_copy(geom: &str) {
    let plan = |name: &str| Path::new(REF_ROOT).join("opt/halogen").join(name);
    let current = env::var("HALOGEN_MATMUL_TUNING_FILE").unwrap_or_default();
    if current != plan("flash-tune.plan").display().to_string() {
        return;
    }
    let mut baked = plan("flash-tune.plan");
    if geom == "dense27" && is_file(&plan("dense27-tune.plan").display().to_string()) {
        baked = plan("dense27-tune.plan");
    }
    if geom == "qwen4a3" {
        let qwen4 = plan("qwen4a3-tune.plan");
        if !is_file(&qwen4.display().to_string()) {
            env::remove_var("HALOGEN_MATMUL_TUNING_FILE");
            return;
        }
        baked = qwen4;
    }
    if !is_file(&baked.display().to_string()) {
        return;
    }
    if fs::copy(&baked, "/tmp/halogen-tune.plan").is_ok() {
        env::set_var("HALOGEN_MATMUL_TUNING_FILE", "/tmp/halogen-tune.plan");
    } else {
        eprintln!("halogen: could not copy the tuning plan to /tmp; the engine reads the baked file and may rewrite it at exit");
    }
}

/// `text_only_mode` (lines 636–641), verbatim message.
fn text_only_mode(mode: &str) {
    let tower = env::var("HALOGEN_VISION_TOWER").unwrap_or_default();
    if !tower.is_empty() {
        eprintln!("halogen {mode}: HALOGEN_VISION_TOWER is ignored in this mode (text only)");
        env::remove_var("HALOGEN_VISION_TOWER");
    }
}

// ---------------------------------------------------------------------------
// Engine wait (entrypoint `wait_for_engine`, lines 749–776)
// ---------------------------------------------------------------------------

/// The entrypoint's connect probe (line 754,
/// `(exec 3<>"/dev/tcp/127.0.0.1/$port")`): a TCP connection to `addr`
/// succeeds exactly when the engine socket accepts.
fn socket_accepts(addr: &str) -> bool {
    TcpStream::connect(addr).is_ok()
}

/// `${HALOGEN_ENGINE_WAIT_S:-0}` (line 751): unset or set-but-empty takes
/// the default 0 (wait forever); a non-numeric value makes bash's
/// `[ -gt 0 ]` fail, so the `if` branch is not taken and bash also waits
/// forever — the port maps any unparseable value to 0 likewise.
fn parse_wait_limit(raw: Option<String>) -> u64 {
    raw.and_then(|value| value.parse::<u64>().ok()).unwrap_or(0)
}

/// `wait_for_engine` (entrypoint lines 749–776; the spec's dispatch table
/// `all` row, lines 1674–1720, documents the exit code "1 if the engine
/// never comes up"): poll `127.0.0.1:port` every 2s (the entrypoint's
/// `sleep 2`, line 770), honouring `HALOGEN_ENGINE_WAIT_S` (0/unset waits
/// forever), and print the exact success (line 755), engine-exit (line 759)
/// and timeout (lines 764–766) wordings plus the 60s heartbeat (lines
/// 771–773). The caller exits 1 when this returns false (lines 1688–1693).
fn wait_for_engine(port: &str, engine: &mut Child) -> bool {
    let limit = parse_wait_limit(env::var("HALOGEN_ENGINE_WAIT_S").ok());
    let mut elapsed: u64 = 0;
    let mut beat: u64 = 0;
    loop {
        if socket_accepts(&format!("127.0.0.1:{port}")) {
            println!("halogen: engine listening after {elapsed}s");
            return true;
        }
        // bash `kill -0 "$pid"` (line 758) succeeds while the child is
        // alive; `try_wait` reaps and reports the same fact.
        if engine.try_wait().ok().flatten().is_some() {
            eprintln!("halogen: the engine exited after {elapsed}s without listening.");
            return false;
        }
        if limit > 0 && elapsed >= limit {
            eprintln!(
                "halogen: HALOGEN_ENGINE_WAIT_S={limit} expired after {elapsed}s and the engine is STILL LOADING (pid {} is alive).",
                engine.id()
            );
            eprintln!("  Nothing is wrong with it yet. Raise or unset HALOGEN_ENGINE_WAIT_S to keep waiting;");
            eprintln!("  0 or unset means wait as long as the load takes.");
            return false;
        }
        sleep(Duration::from_secs(2));
        elapsed += 2;
        beat += 2;
        if beat >= 60 {
            beat = 0;
            println!(
                "halogen: still loading, {elapsed}s elapsed (the engine is alive, state {}; GTT in use {} GiB; the startup lines above name the step)",
                wd_state(engine.id()),
                wd_gtt_gib()
            );
        }
    }
}

/// `wd_stat_state` (entrypoint lines 778–783): the state character of a
/// `/proc/<pid>/task/<tid>/stat` content — bash reads the first line,
/// strips the longest prefix up to the last `") "` (the comm field may
/// contain spaces and parentheses) and prints the next field.
fn wd_stat_state(content: &str) -> String {
    let line = content.lines().next().unwrap_or_default();
    let rest = match line.rfind(") ") {
        Some(index) => &line[index + 2..],
        None => line,
    };
    rest.split(' ').next().unwrap_or(rest).to_string()
}

/// `wd_state` (entrypoint lines 791–800): `D` if any thread of `pid` is
/// uninterruptible, else the main thread's state; `?` when nothing is
/// readable (bash's default when the glob matches no readable file).
fn wd_state(pid: u32) -> String {
    let proc = env::var("_hg_proc")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/proc".to_string());
    let tasks = Path::new(&proc).join(pid.to_string()).join("task");
    let mut main = "?".to_string();
    if let Ok(entries) = fs::read_dir(&tasks) {
        for entry in entries.flatten() {
            // bash `[ -r "$f" ] || continue` — probed by reading.
            let Ok(content) = fs::read_to_string(entry.path().join("stat")) else {
                continue;
            };
            let state = wd_stat_state(&content);
            if state == "D" {
                return "D".to_string();
            }
            if entry.file_name().to_string_lossy() == pid.to_string() {
                main = state;
            }
        }
    }
    main
}

/// `wd_gtt_tenths` (entrypoint lines 809–823) as a pure function of the
/// bytes a readable `mem_info_gtt_used` holds: GiB×10 with bash's
/// round-half-to-even (`r` over half, or exactly half with `q` odd, bumps
/// `q`).
fn gtt_tenths_from_bytes(bytes: u64) -> u64 {
    let scaled = bytes.saturating_mul(10);
    let mut q = scaled / 1_073_741_824;
    let r = scaled % 1_073_741_824;
    if r > 536_870_912 || (r == 536_870_912 && q % 2 == 1) {
        q += 1;
    }
    q
}

/// `wd_gtt_gib` (entrypoint lines 824–827): the first readable
/// `$sys/class/drm/card*/device/mem_info_gtt_used` (bash's sorted glob)
/// formatted as `X.Y` GiB; `?` when the sysfs has none (the reference's own
/// fallback, also covered by the `_hg_sys` override).
fn wd_gtt_gib() -> String {
    let sys = env::var("_hg_sys")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/sys".to_string());
    gtt_gib_under(Path::new(&sys))
}

/// The `wd_gtt_gib` body rooted at `sys` (split out for unit testing).
fn gtt_gib_under(sys: &Path) -> String {
    let drm = sys.join("class/drm");
    let mut cards: Vec<_> = fs::read_dir(&drm)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name())
                .filter(|name| name.to_string_lossy().starts_with("card"))
                .collect()
        })
        .unwrap_or_default();
    cards.sort(); // bash expands the glob in sorted order
    for card in cards {
        let Ok(raw) = fs::read_to_string(drm.join(card).join("device/mem_info_gtt_used")) else {
            continue; // bash `[ -r "$f" ] || continue`
        };
        // bash `read -r u < "$f"` then `case "$u" in ''|*[!0-9]*) u=0`:
        // any non-numeric content becomes 0.
        let first_line = raw.lines().next().unwrap_or_default().trim();
        let bytes = first_line.parse::<u64>().unwrap_or(0);
        let tenths = gtt_tenths_from_bytes(bytes);
        return format!("{}.{}", tenths / 10, tenths % 10);
    }
    "?".to_string()
}

// ---------------------------------------------------------------------------
// v0.20.5 additions (objectives O1, O2, O5–O8)
// ---------------------------------------------------------------------------

/// `HALOGEN_AGENT_GUARD` mode parsing (v0.20.5 entrypoint lines 8–27, right
/// after the coredump export). `off`/`0`/`false`/`no`/`none` (any case) are
/// a no-op; `watch`/`hold` inject the guard models into
/// `HALOGEN_NPU_MODELS`; anything else exits 1 with the exact notice.
fn agent_guard() -> Result<(), i32> {
    let raw = env::var("HALOGEN_AGENT_GUARD").unwrap_or_default();
    // bash `tr 'A-Z' 'a-z'`: ASCII-only lowercasing.
    let mode = raw.to_ascii_lowercase();
    match mode.as_str() {
        "" | "0" | "off" | "false" | "no" | "none" => return Ok(()),
        "watch" | "hold" => {}
        _ => {
            eprintln!("halogen: HALOGEN_AGENT_GUARD={raw} is not a mode: use off, watch or hold");
            return Err(1);
        }
    }
    let existing = env::var("HALOGEN_NPU_MODELS").unwrap_or_default();
    env::set_var("HALOGEN_NPU_MODELS", agent_guard_inject(&mode, &existing));
    if mode == "hold" {
        eprintln!("halogen: HALOGEN_AGENT_GUARD={raw}: halogen-spotter-0.6b (reads tool results) and decider-4b (whether a tool acts outside the conversation) are served on the NPU");
    } else {
        eprintln!("halogen: HALOGEN_AGENT_GUARD={raw}: halogen-spotter-0.6b (reads tool results) is served on the NPU");
    }
    Ok(())
}

/// The injection loop (lines 13–20): each guard model is appended to the
/// comma list only when `,models,` does not already contain `,model,`; an
/// empty list takes the model without a leading comma. Existing entries are
/// extended, never duplicated.
fn agent_guard_inject(mode: &str, existing: &str) -> String {
    let set = if mode == "hold" {
        "halogen-spotter-0.6b decider-4b"
    } else {
        "halogen-spotter-0.6b"
    };
    let mut models = existing.to_string();
    for ag in set.split_whitespace() {
        let wrapped = format!(",{models},");
        if wrapped.contains(&format!(",{ag},")) {
            continue;
        }
        if models.is_empty() {
            models = ag.to_string();
        } else {
            models = format!("{models},{ag}");
        }
    }
    models
}

/// `cache_gib` from `kv_budget_note` as a function of the derived engine's
/// `ENG_SLOTS`/`ENG_CTX` plus the environment: the awk's `${VAR:-default}`
/// inputs are resolved, then its expression applied. The reply-end term
/// (`rp`, HALOGEN_CACHE_REPLY, suppressed when HALOGEN_PROMPT_CACHE=1) is
/// the 0.20.5 addition; v0.22.3 makes the row and per-slot figures
/// geometry-driven (O43 — `kv_rates`), which for flash_next reproduces the
/// 0.20.5 constants exactly (26624/13832 rows, 115 MiB per slot). The string
/// comparisons (`ip`, `s3`, `fu`, `rp`, `pm`) follow awk's string semantics;
/// `s`, `br`, `rr`, `n` take awk's numeric semantics (a non-numeric value
/// counts as 0).
pub fn cache_gib(slots: &str, ctx: &str) -> String {
    cache_gib_for("flash_next", slots, ctx)
}

/// The geometry-aware form (v0.22.3): `geom` selects the `kv_rates` row and
/// slot-byte figures; the `HALOGEN_KV8=1` halving applies within the
/// geometry.
pub fn cache_gib_for(geom: &str, slots: &str, ctx: &str) -> String {
    let get = |key: &str, default: &str| {
        env::var(key)
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| default.to_string())
    };
    let prompt_cache = get("HALOGEN_PROMPT_CACHE", "2");
    let cache_inplace = get("HALOGEN_CACHE_INPLACE", "1");
    let cache_file = env::var("HALOGEN_CACHE_FILE").unwrap_or_default();
    let entries = env::var("HALOGEN_CACHE_ENTRIES").unwrap_or_default();
    let branches = get("HALOGEN_CACHE_BRANCHES", "2");
    let snap3 = get("HALOGEN_CACHE_SNAP3", "1");
    let full = get("HALOGEN_CACHE_FULL", "1");
    let reply = get("HALOGEN_CACHE_REPLY", "1");
    let kv8 = env::var("HALOGEN_KV8").unwrap_or_default() == "1";
    let rates = kv_rates(geom, kv8);
    let kv_rows = rates.rows as f64;
    let n = if entries.is_empty() {
        let per_slot = 1.0
            + awk_num(&branches) * (if snap3 == "0" { 1.0 } else { 2.0 })
            + (if full == "0" { 0.0 } else { 1.0 })
            + (if reply == "0" || prompt_cache == "1" {
                0.0
            } else {
                1.0
            });
        awk_num(slots) * per_slot
    } else {
        awk_num(&entries)
    };
    let gib = if prompt_cache == "0" || !cache_file.is_empty() {
        0.0
    } else if cache_inplace != "0" {
        n * rates.slot_bytes as f64 / 1073741824.0
    } else {
        awk_num(ctx) * kv_rows / 1073741824.0
    };
    format!("{gib:.1}")
}

/// awk's numeric coercion of a value used arithmetically: a non-numeric
/// string counts as 0 (the port does not emulate awk's leading-number
/// prefix, e.g. `12abc`; no live case presents one).
fn awk_num(value: &str) -> f64 {
    value.parse::<f64>().unwrap_or(0.0)
}

/// One `file` line of the image's NPU record (`npu_pin_files`, entrypoint
/// line 1116): the path under `/models/npu/<id>/`, the size in bytes and
/// the sha256.
pub struct NpuPin {
    pub path: String,
    pub size: u64,
    pub sha: String,
}

/// `npu_pin_files` (entrypoint line 1116): the file records of one model id
/// parsed out of the models.txt text.
pub fn npu_pin_files(record: &str, id: &str) -> Vec<NpuPin> {
    let mut pins = Vec::new();
    for line in record.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 5 && fields[0] == "file" && fields[1] == id {
            if let Ok(size) = fields[3].parse() {
                pins.push(NpuPin {
                    path: fields[2].to_string(),
                    size,
                    sha: fields[4].to_string(),
                });
            }
        }
    }
    pins
}

/// `npu_model_ready`'s pin filter (v0.20.5 entrypoint lines 1307–1311):
/// `devices` now also takes the vis/ and aud/ pins; `vis` and `aud` are the
/// new part types; any other part keeps every pin.
pub fn npu_part_pins<'a>(part: &str, pins: &'a [NpuPin]) -> Vec<&'a NpuPin> {
    pins.iter()
        .filter(|pin| match part {
            "devices" => {
                pin.path.starts_with("devices/")
                    || pin.path.starts_with("vis/")
                    || pin.path.starts_with("aud/")
            }
            "vis" => pin.path.starts_with("vis/"),
            "aud" => pin.path.starts_with("aud/"),
            _ => true,
        })
        .collect()
}

/// `npu_model_ready`'s path list (v0.20.5 entrypoint lines 1326–1332) for a
/// part: the recorded pins when present (and verifiable or downloadable),
/// else the part's fallback set — `vis/devices.hnpm` and
/// `aud/devices.hnpm` are the 0.20.5 additions.
pub fn npu_part_paths(
    part: &str,
    id: &str,
    pins: &[&NpuPin],
    verify: bool,
    download: bool,
    own: &str,
) -> Vec<String> {
    if !pins.is_empty() && (verify || download) {
        return pins.iter().map(|pin| pin.path.clone()).collect();
    }
    match part {
        "vis" => vec!["vis/devices.hnpm".to_string()],
        "aud" => vec!["aud/devices.hnpm".to_string()],
        "devices" => vec!["devices/devices.hnpm".to_string()],
        _ if own != id => vec![format!("{id}.hnpw"), "tokenizer/tokenizer.json".to_string()],
        _ => vec![
            "devices/devices.hnpm".to_string(),
            format!("{id}.hnpw"),
            "tokenizer/tokenizer.json".to_string(),
        ],
    }
}

/// `npu_model_ready`'s .elf check (v0.20.5 entrypoint lines 1347–1360): the
/// exact error when the part's directory under `d` holds no .elf file;
/// `None` when the check passes or the part needs none.
pub fn npu_elf_error(part: &str, id: &str, d: &str, own_is_id: bool) -> Option<String> {
    let (dir, message) = match part {
        "vis" => (
            format!("{d}/vis"),
            format!("halogen npu: {id}: {d}/vis/ holds no .elf file (the NPU's program for the model's vision tower)"),
        ),
        "aud" => (
            format!("{d}/aud"),
            format!("halogen npu: {id}: {d}/aud/ holds no .elf file (the NPU's program for the model's audio encoder)"),
        ),
        _ if part == "devices" || own_is_id => (
            format!("{d}/devices"),
            format!("halogen npu: {id}: {d}/devices/ holds no .elf file (the NPU's program for the model)"),
        ),
        _ => return None,
    };
    if dir_has_elf(&dir) {
        None
    } else {
        Some(message)
    }
}

/// bash `ls "$dir/"*.elf` succeeding: any entry ending in `.elf`.
fn dir_has_elf(dir: &str) -> bool {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().ends_with(".elf"))
        })
        .unwrap_or(false)
}

/// The vis part's `NPU_NEED_K` accounting (v0.20.5 entrypoint lines
/// 1396–1399): the `du -sk` of the model's vis directory, then the early
/// return.
pub fn npu_vis_need_k(d: &str) -> u64 {
    du_k(&format!("{d}/vis"))
}

/// `du -sk` as a 1 KiB-block count: every file's size rounded up to a KiB,
/// summed recursively (the port's approximation, cf. `du_h`'s note).
fn du_k(dir: &str) -> u64 {
    let mut total = 0;
    let mut stack = vec![PathBuf::from(dir)];
    while let Some(path) = stack.pop() {
        let Ok(entries) = fs::read_dir(&path) else {
            continue;
        };
        for entry in entries.flatten() {
            let child = entry.path();
            if child.is_dir() {
                stack.push(child);
            } else {
                let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
                total += len.div_ceil(1024).max(1);
            }
        }
    }
    total
}

/// `npu_finetune_ready`'s convert flags (v0.20.5 entrypoint line 1463):
/// `--vis`/`--aud` with their directories when the fine-tune's base carries
/// them.
pub fn npu_convert_flags(vis: Option<&str>, aud: Option<&str>) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(tower) = vis {
        args.push("--vis".to_string());
        args.push(tower.to_string());
    }
    if let Some(encoder) = aud {
        args.push("--aud".to_string());
        args.push(encoder.to_string());
    }
    args
}

/// The v0.20.5 image's NPU record directory (the `npu/xrt.sha256` and
/// `npu/xrt.version` files). The vendored package ships no /opt/xilinx/xrt,
/// so the host-mount fallback is the live path and the image-XRT branch
/// stays data-driven: it only fires when these files exist.
const NPU_RECORD_DIR: &str =
    "/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/opt/halogen/npu";

/// The three XRT libraries `npu_xrt_own` checks (entrypoint line 1472).
const XRT_LIBS: [&str; 3] = [
    "libxrt_coreutil.so.2",
    "libxrt_core.so.2",
    "libxrt_driver_xdna.so.2",
];

/// `npu_xrt_own` (v0.20.5 entrypoint lines 1469–1478): how many of the
/// three XRT libraries under `lib_dir` hash-match the image's record. The
/// record's absence answers 0 (the vendored package ships none).
pub fn npu_xrt_own(record: &str, lib_dir: &str, sha256_prog: &str) -> u32 {
    let Ok(contents) = fs::read_to_string(record) else {
        return 0;
    };
    XRT_LIBS
        .iter()
        .filter(|lib| {
            let want = record_line_hash(&contents, lib);
            let got = sha256_of(sha256_prog, &format!("{lib_dir}/{lib}"));
            !want.is_empty() && Some(want) == got
        })
        .count() as u32
}

/// `npu_xrt_own` at the entrypoint's baked paths (v0.20.5 lines 1470–1471
/// with `_hg_root` empty): the image's record against `/opt/xilinx/xrt/lib`.
pub fn npu_xrt_own_default(sha256_prog: &str) -> u32 {
    npu_xrt_own(
        &format!("{NPU_RECORD_DIR}/xrt.sha256"),
        "/opt/xilinx/xrt/lib",
        sha256_prog,
    )
}

/// The sha256 recorded for a library name (awk `$2 == f {print $1}`).
fn record_line_hash(contents: &str, name: &str) -> String {
    for line in contents.lines() {
        let mut fields = line.split_whitespace();
        let (Some(hash), Some(file)) = (fields.next(), fields.next()) else {
            continue;
        };
        if file == name {
            return hash.to_string();
        }
    }
    String::new()
}

/// `${_hg_sha256:-sha256sum}`: the file's hash via the helper program;
/// `None` when the file or the program is missing.
fn sha256_of(prog: &str, path: &str) -> Option<String> {
    let out = Command::new(prog).arg(path).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let first = String::from_utf8(out.stdout)
        .ok()?
        .split_whitespace()
        .next()?
        .to_string();
    Some(first)
}

/// The mixed-mount refusal (v0.20.5 entrypoint lines 1504–1507): a partial
/// match means a host's libraries were mounted over some of the image's.
pub fn npu_xrt_mixed_error(own: u32, ownv: &str) -> Option<String> {
    (own == 1 || own == 2).then(|| format!("halogen npu: /opt/xilinx/xrt/lib mixes a host's XRT libraries with this image's XRT {ownv}. Mount all three of them, or none: with no mount the image uses its own."))
}

/// The startup naming (v0.20.5 entrypoint lines 1534–1538): "XRT <ver>
/// (this image's)" when all three libraries match the record, else the
/// host's naming derived from the mounted file's name.
pub fn npu_xrt_name(ownv: &str, own: u32, mounted: &str) -> String {
    if own == 3 {
        return format!("XRT {ownv} (this image's)");
    }
    let version = mounted
        .strip_prefix("libxrt_coreutil.so.")
        .unwrap_or(mounted);
    if version.contains('.') {
        format!("XRT {version} (the host's)")
    } else {
        "the host's XRT (its version is not in the mounted file's name)".to_string()
    }
}

/// The fallback hint on an engine that exited before ready (v0.20.5
/// entrypoint lines 1671–1673), printed when it ran on the image's own XRT.
pub fn npu_engine_exit_hint(xrt_v: &str, kernel: &str, drv: &str) -> String {
    format!("  It ran on {xrt_v} against the host's kernel {kernel}, driver amdxdna {drv}. If that driver is what refused it, use the host's XRT: -v /opt/xilinx/xrt:/opt/xilinx/xrt:ro, or for a distribution's packages the mounts in the NPU page's host section.")
}

/// The `HALOGEN_NPU_KILL_S` gate of `start_npu_engine` (v0.20.5 entrypoint
/// lines 1661–1663): `${HALOGEN_NPU_KILL_S:-1800}` substitutes the default
/// for a set-but-empty value too (bash's `''` case is unreachable), so only
/// a non-numeric value yields the exact error (the caller exits 1).
pub fn parse_npu_kill_s(raw: Option<String>) -> Result<u64, String> {
    let value = raw
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "1800".to_string());
    if !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "halogen npu: HALOGEN_NPU_KILL_S={value} is not a number of seconds (0 = off)"
        ));
    }
    Ok(value.parse().unwrap_or(0))
}

/// `npu_running_ms` (v0.20.5 entrypoint lines 1710–1717) as a pure parse of
/// the INFO reply: the digits after `"running_ms":`, `None` when the field
/// is absent or empty.
pub fn parse_running_ms(line: &str) -> Option<u64> {
    let rest = line.split_once("\"running_ms\":")?.1;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// `npu_running_ms` (v0.20.5 entrypoint lines 1710–1717): the INFO 0 probe
/// of the NPU engine's port (bash's `/dev/tcp` with a 5s read timeout).
pub fn npu_running_ms(port: &str) -> Option<u64> {
    let stream = TcpStream::connect(format!("127.0.0.1:{port}")).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    (&stream).write_all(b"INFO 0\n").ok()?;
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    parse_running_ms(&line)
}

/// `npu_stall_watchdog` (v0.20.5 entrypoint lines 1718–1758): the background
/// poller. A job holding the NPU past `limit` seconds gets TERM then KILL
/// (the restart itself lives in the `all` mode's loop); D-state threads
/// defer the kill; `parent` bounds the loop (bash's `$$`).
pub fn npu_stall_watchdog(port: &str, limit: u64, step: u64, pidfile: &str, parent: u32) {
    if limit == 0 {
        println!("halogen npu: stall watchdog OFF (HALOGEN_NPU_KILL_S=0)");
        return;
    }
    println!("halogen npu: stall watchdog on: one job holding the NPU for {limit} s takes the NPU engine down and starts it again (HALOGEN_NPU_KILL_S)");
    let start = Instant::now();
    let mut killed = String::new();
    let mut dlast = Duration::ZERO;
    while wd_alive(parent) {
        sleep(Duration::from_secs(step));
        let pid = fs::read_to_string(pidfile)
            .ok()
            .and_then(|raw| raw.lines().next().map(str::to_string))
            .unwrap_or_default();
        let Ok(pid_num) = pid.trim().parse::<u32>() else {
            continue; // bash `case "$pid" in ''|*[!0-9]*) continue`
        };
        let pid = pid_num.to_string();
        if !wd_alive(pid_num) || pid == killed {
            continue;
        }
        let Some(ms) = npu_running_ms(port) else {
            continue;
        };
        let s = ms / 1000;
        if s < limit {
            continue;
        }
        if wd_state(pid_num) == "D" {
            let now = start.elapsed();
            if dlast.is_zero() || now - dlast >= Duration::from_secs(60) {
                dlast = now;
                eprintln!("halogen npu: one job has held the NPU for {s} s (HALOGEN_NPU_KILL_S={limit}) and a thread of the NPU engine is in uninterruptible sleep (state D, inside the kernel). Not taken down: SIGKILL does not reach it and killing the engine there is what leaves the driver holding its memory (issue #79). Deferred; checked again in {step} s.");
            }
            continue;
        }
        eprintln!("halogen npu: one job has held the NPU for {s} s (HALOGEN_NPU_KILL_S={limit}); the device is not coming back. Stopping the NPU engine; it is started again (HALOGEN_NPU_RESTARTS) and the Flash engine serves on. Requests waiting for the NPU are answered 503.");
        kill_pid(&pid, "TERM");
        let mut t = 0;
        while wd_alive(pid_num) && t < 10 {
            // bash `${_hg_npu_term_s:-10}`
            sleep(Duration::from_secs(1));
            t += 1;
        }
        if wd_alive(pid_num) {
            if wd_state(pid_num) == "D" {
                eprintln!("halogen npu: the NPU engine did not exit on SIGTERM and a thread of it is now in uninterruptible sleep (state D); SIGKILL deferred (issue #79).");
            } else {
                eprintln!("halogen npu: the NPU engine did not exit on SIGTERM within {t} s; sending SIGKILL");
                kill_pid(&pid, "KILL");
            }
        }
        killed = pid;
    }
}

/// bash `wd_alive` (entrypoint line 856): the /proc directory exists and the
/// main thread is not a zombie.
fn wd_alive(pid: u32) -> bool {
    let proc = env::var("_hg_proc")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/proc".to_string());
    Path::new(&proc).join(pid.to_string()).is_dir() && wd_state(pid) != "Z"
}

/// bash `kill -SIG "$pid"` for a pid that is not our child: the `kill`
/// binary (std has no kill for foreign pids without libc).
fn kill_pid(pid: &str, sig: &str) {
    let _ = Command::new("kill").arg(format!("-{sig}")).arg(pid).spawn();
}

/// The rc-76 memory-floor exit of `npu_again` (v0.20.5 entrypoint line
/// 1783): a floor exit costs no restart count.
pub fn npu_floor_exit(rc: i32) -> bool {
    rc == 76
}

/// The floor retry backoff (v0.20.5 entrypoint lines 1785–1786): the delay
/// doubles from the 30 s default (or `_hg_npu_room_s`) up to the 300 s cap.
pub fn npu_room_s(current: u64, room_default: u64) -> u64 {
    (if current > 0 {
        current.saturating_mul(2)
    } else {
        room_default
    })
    .min(300)
}

/// The floor notice (v0.20.5 entrypoint line 1787), verbatim.
pub fn npu_floor_notice(room_s: u64) -> String {
    format!("halogen npu: the host is under the NPU engine's memory floor (HALOGEN_NPU_HOST_FLOOR_GIB; its line is above): trying again in {room_s} s, until there is room. Its routes answer 503 until then and the Flash engine serves on")
}

// ---------------------------------------------------------------------------
// Mode implementations (spec: "The dispatch table")
// ---------------------------------------------------------------------------

/// `all` (v0.22.3 lines 2367–2410): engine + front end. The NPU-alone
/// branch, the watchdog and the wait -n restart loop are deferred (module
/// docs). The engine spawn uses the SELECTED family binary
/// (`${_hg_flash_serve:-$ENGINE_BIN}`, O41).
fn start_all(eng: &Engine, checkpoint: &str, sel: &mut EngineSel) -> i32 {
    if let Err(code) = need_ckpt(checkpoint, sel) {
        return code;
    }
    if let Err(code) = need_tokenizer(checkpoint) {
        return code;
    }
    if let Err(code) = check_defaults(eng) {
        return code;
    }
    let Some(serve) = sel.bin_path() else {
        return 127;
    };
    // `all` hard-codes the bind address (spec: "all/bench hard-code 127.0.0.1").
    let args = eng.serve_args("127.0.0.1", checkpoint);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(mut engine) = spawn(&serve, &args, FE_ONLY_FLAGS) else {
        return 127;
    };
    println!(
        "halogen: waiting for engine on {} (cold load can take minutes)",
        eng.port
    );
    let _ = std::io::stdout().flush();
    // `wait_for_engine` (entrypoint lines 1688–1693): spawn the API only
    // once the engine socket accepts; if the engine never comes up, kill
    // and reap it and exit 1 (the dispatch table's "1 if the engine never
    // comes up").
    if !wait_for_engine(&eng.port, &mut engine) {
        let _ = engine.kill();
        let _ = engine.wait();
        return 1;
    }
    let api = resolve_python().map(|python| {
        let tokenizer = env::var("HALOGEN_TOKENIZER").unwrap_or_else(|_| "/tokenizer".to_string());
        // The script path comes first (entrypoint: `python3 "$_hg_serve_api"
        // "${API_ARGS[@]}" &`), matching the `api` and `bench` modes.
        let mut api_args = vec![share_file("serve_api.py").display().to_string()];
        // v0.20.5 (entrypoint line 1862): the `all` mode binds the API to `::`
        // (overridable via HALOGEN_API_BIND).
        api_args.extend(eng.api_args(&tokenizer, &api_host(), &format!("127.0.0.1:{}", eng.port)));
        let api_args: Vec<&str> = api_args.iter().map(String::as_str).collect();
        spawn(&python, &api_args, &[])
    });
    let rc = engine.wait().map(exit_code_of).unwrap_or(127);
    if let Some(Some(mut api)) = api {
        let _ = api.kill();
        let _ = api.wait();
    }
    eprintln!("halogen: a component exited (rc={rc}); shutting down");
    rc
}

/// `engine` (v0.22.3 lines 1042–1059): spawn the selected family
/// `flash_serve` with the derived flag set, wait, report, exit with the
/// engine's code (`stop_clean` without a signal trap reduces to the engine's
/// rc; module docs).
fn start_engine(eng: &Engine, checkpoint: &str, sel: &mut EngineSel) -> i32 {
    if let Err(code) = need_ckpt(checkpoint, sel) {
        return code;
    }
    let Some(serve) = sel.bin_path() else {
        return 127;
    };
    let args = eng.serve_args(&eng.bind, checkpoint);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let rc = exec_program(&serve, &args, FE_ONLY_FLAGS);
    eprintln!(
        "halogen: engine exited (rc={rc}, the component that ended this: {rc}); shutting down"
    );
    rc
}

/// `api` (lines 1069–1080): `exec serve_api.py` with the exact flag set.
fn start_api(eng: &Engine, checkpoint: &str) -> i32 {
    if let Err(code) = need_tokenizer(checkpoint) {
        return code;
    }
    if let Err(code) = check_defaults(eng) {
        return code;
    }
    let Some(python) = resolve_python() else {
        return 127;
    };
    let tokenizer = env::var("HALOGEN_TOKENIZER").unwrap_or_else(|_| "/tokenizer".to_string());
    let engine = env::var("HALOGEN_ENGINE")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| format!("127.0.0.1:{}", eng.port));
    let mut args = vec![share_file("serve_api.py").display().to_string()];
    // v0.20.5 (entrypoint line 1100): the `api` mode binds to `::`
    // (overridable via HALOGEN_API_BIND).
    args.extend(eng.api_args(&tokenizer, &api_host(), &engine));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    exec_program(&python, &args, &[])
}

/// `bench`/`sweep` (v0.22.3 lines 2411–2470): engine + front end + the
/// bench tool. The `/health` poll (now driven by the `halogen-healthcheck`
/// binary, O50 — a sibling crate's contract) and the log `tee` are deferred
/// (module docs).
fn start_bench_sweep(
    mode: &str,
    eng: &Engine,
    checkpoint: &str,
    sel: &mut EngineSel,
    rest_args: &[String],
) -> i32 {
    text_only_mode(mode);
    if let Err(code) = need_ckpt(checkpoint, sel) {
        return code;
    }
    if let Err(code) = need_tokenizer(checkpoint) {
        return code;
    }
    if let Err(code) = check_defaults(eng) {
        return code;
    }
    let Some(serve) = sel.bin_path() else {
        return 127;
    };
    let args = eng.serve_args("127.0.0.1", checkpoint);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(mut engine) = spawn_logged(&serve, &args, FE_ONLY_FLAGS, "/tmp/halogen-engine.log")
    else {
        return 127;
    };
    println!("halogen bench: loading model (cold load can take minutes)");
    let _ = std::io::stdout().flush();

    let api = resolve_python().and_then(|python| {
        let tokenizer = env::var("HALOGEN_TOKENIZER").unwrap_or_else(|_| "/tokenizer".to_string());
        let mut args = vec![share_file("serve_api.py").display().to_string()];
        args.extend(eng.api_args(&tokenizer, "127.0.0.1", &format!("127.0.0.1:{}", eng.port)));
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        spawn_logged(
            &python,
            &args,
            &["HALOGEN_API_KEY", "HALOGEN_API_KEY_FILE"],
            "/tmp/halogen-api.log",
        )
    });

    let rc = run_bench_tool(mode, eng, rest_args);
    let _ = engine.kill();
    let _ = engine.wait();
    if let Some(mut api) = api {
        let _ = api.kill();
        let _ = api.wait();
    }
    rc
}

/// The tool the bench/sweep modes run after the stack is up
/// (lines 1764–1772).
fn run_bench_tool(mode: &str, eng: &Engine, rest: &[String]) -> i32 {
    let Some(python) = resolve_python() else {
        return 127;
    };
    if mode == "sweep" {
        let mut args = vec![
            share_file("halogen-bench.py").display().to_string(),
            "--api".to_string(),
            format!("http://127.0.0.1:{}", eng.api_port),
        ];
        args.extend(rest.iter().cloned());
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        exec_program(&python, &args, &[])
    } else {
        let positional = |index: usize, default: &str| {
            rest.get(index)
                .filter(|value| !value.is_empty())
                .cloned()
                .unwrap_or_else(|| default.to_string())
        };
        let mut args = vec![share_file("bench-serving.py").display().to_string()];
        args.push(positional(0, "serial,mtp"));
        args.push(positional(1, "256"));
        args.push(positional(2, "low"));
        args.push(positional(3, "1"));
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        Command::new(&python)
            .args(&args)
            .env("HALOGEN_API", format!("http://127.0.0.1:{}", eng.api_port))
            .env("HALOGEN_API_LOG", "/tmp/halogen-api.log")
            .status()
            .map(exit_code_of)
            .unwrap_or(127)
    }
}

/// `convert IN.gguf OUT.hgn` (lines 1776–1800), fully ported: usage, input
/// checks, draft head, `flash_serve --repack`, result lines.
fn convert(argv: &[String]) -> i32 {
    let input = argv.get(2).cloned().unwrap_or_default();
    let output = argv.get(3).cloned().unwrap_or_default();
    if input.is_empty() || output.is_empty() {
        eprintln!("{CONVERT_USAGE}");
        return 2;
    }
    if !is_file(&input) {
        eprintln!("halogen convert: {input} is not there (mount the models volume and name a file inside it)");
        return 1;
    }
    if head4(&input) != Some(*b"GGUF") {
        eprintln!("halogen convert: {input} is not a GGUF (its first bytes are not GGUF)");
        return 1;
    }
    let outdir = parent_dir(&output);
    if !dir_writable(&outdir) {
        eprintln!(
            "halogen convert: cannot write into {outdir} (is the volume mounted read-write?)"
        );
        return 1;
    }
    let Ok(head) = need_head(&parent_dir(&input)) else {
        return 1;
    };
    println!("halogen convert: {input} -> {output} (the table and the draft head folded in; a few minutes to ten on an NVMe disk)");
    let Some(serve) = resolve_sibling("flash_serve", Some("_hg_flash_serve")) else {
        return 127;
    };
    let rc = exec_program(
        &serve,
        &[
            "--repack",
            &input,
            "--out",
            &output,
            "--with-table",
            "--head",
            &head,
        ],
        &[],
    );
    if rc == 0 {
        println!("halogen convert: done. Start the image with HALOGEN_CHECKPOINT={output} (no GGUF is needed beside it;");
        println!(
            "  the quality sidecar does not apply to a converted trunk, and none is looked for)."
        );
    } else {
        eprintln!("halogen convert: the repack failed (rc={rc}); {output} is not usable and can be removed");
    }
    rc
}

/// `inspect`/`verify`/`ppl`/`niah` (v0.22.3 entrypoint lines 2493–2530):
/// resolve FILE (first non-flag argument, else the checkpoint), require it,
/// then — the v0.22.3 addition — run the HARD engine selection on the file
/// the mode dispatches on (`verify` consults `--base`, O39's
/// `verify_engine_file`), with `ENGINE_COMPANION_OK=1` so companion files
/// resolve instead of refusing. `verify` then refuses `--measure` (exit 2,
/// the measurement is the toolkit's) and prepends `--served
/// "$HALOGEN_CHECKPOINT"` to the tools arguments. `ppl`/`niah` keep their
/// Python tail. The tools exec target is the SELECTED family binary.
fn inspect_verify(mode: &str, argv: &[String], checkpoint: &str) -> i32 {
    text_only_mode(mode);
    let argv_rest = rest(argv);
    let (file, extra) = split_file(argv_rest, checkpoint);
    if !is_file(&file) {
        eprintln!("halogen {mode}: {file} is not there (mount the models volume and name a file inside it, or set HALOGEN_CHECKPOINT)");
        return 1;
    }
    let target = if mode == "verify" {
        verify_engine_file(&file, extra, checkpoint)
    } else {
        file.clone()
    };
    let mut sel = EngineSel::default();
    if let Err(code) = engine_select(&target, &mut sel, false, true) {
        return code;
    }
    let mut tail: Vec<String> = Vec::new();
    if mode == "verify" {
        let padded = format!(" {} ", extra.join(" "));
        if padded.contains(" --measure ") {
            eprintln!("halogen verify: --measure runs from the host: `halogen verify {} --measure` (this image checks the file; the measurement is the toolkit's)", base_name(&file));
            return 2;
        }
        tail.push("--served".to_string());
        tail.push(checkpoint.to_string());
        tail.extend(extra.iter().cloned());
    } else {
        tail.extend(extra.iter().cloned());
    }
    let Some(tools) = sel.tools_path(false) else {
        return 127;
    };
    let mut args = vec![mode.to_string(), file];
    args.extend(tail);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    exec_program(&tools, &args, &[])
}

/// `ppl`/`niah` (lines 2493–2530 + the Python tail): as `inspect`, with the
/// v0.22.3 hard selection on FILE, then the tuning-plan copy, the head/ngram
/// checks and the environment line, the tokenizer, and `exec
/// halogen_tools.py <mode> FILE --tokenizer …`.
fn ppl_niah(mode: &str, argv: &[String], checkpoint: &str) -> i32 {
    text_only_mode(mode);
    let argv_rest = rest(argv);
    let (file, extra) = split_file(argv_rest, checkpoint);
    if !is_file(&file) {
        eprintln!("halogen {mode}: {file} is not there (mount the models volume and name a file inside it, or set HALOGEN_CHECKPOINT)");
        return 1;
    }
    let mut sel = EngineSel::default();
    if let Err(code) = engine_select(&file, &mut sel, false, true) {
        return code;
    }
    tuning_plan_copy(&sel.geom);
    if head4(&file) == Some(*b"GGUF") && need_head(&parent_dir(&file)).is_err() {
        return 1;
    }
    // check_ngram_table (non-GGUF leg) stays skipped: it parses the .hgn
    // header via the engine's --resident-gib probe and is silent whenever
    // the probe cannot run, which is the only case this host can present.
    let tuning = env::var("HALOGEN_MATMUL_TUNING_FILE").unwrap_or_else(|_| "none".to_string());
    let overlay = env::var("HALOGEN_CK_OVERLAY")
        .unwrap_or_else(|_| "beside the checkpoint, if any".to_string());
    let pin = env::var("HALOGEN_FLASH_PIN_TRUNK").unwrap_or_else(|_| "1".to_string());
    eprintln!("halogen {mode}: {file} under this image's engine environment (tuning plan: {tuning}; quality sidecar: {overlay}; trunk pinned: {pin})");
    if need_tokenizer(checkpoint).is_err() {
        return 1;
    }
    let Some(python) = resolve_python() else {
        return 127;
    };
    let tokenizer = env::var("HALOGEN_TOKENIZER").unwrap_or_else(|_| "/tokenizer".to_string());
    let mut args = vec![
        share_file("halogen_tools.py").display().to_string(),
        mode.to_string(),
        file,
        "--tokenizer".to_string(),
        tokenizer,
    ];
    args.extend(extra.iter().cloned());
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    exec_program(&python, &args, &[])
}

/// The arguments after the mode word.
fn rest(argv: &[String]) -> &[String] {
    if argv.len() > 1 {
        &argv[2..]
    } else {
        &[]
    }
}

/// bash `${verb:+ $verb}` interpolation for the `head`/`profile` refusals.
fn verb_suffix(verb: &str) -> String {
    if verb.is_empty() {
        String::new()
    } else {
        format!(" {verb}")
    }
}

/// `head` (v0.22.3 entrypoint lines 2531–2570, O62-adjacent): the head-kit
/// step router. The verb refusals (exit 2), the missing-checkpoint refusal
/// (exit 1) and the GGUF refusals are the CLI-observable surface; the
/// `pick` branch's tail and the `drafter_head` call behind `dump`/`rounds`
/// stay deferred (module docs). `soft_sel` is the top-level selection whose
/// engine binary the delta probe rides (bash's global `ENGINE_BIN` at that
/// point); the hard selections below re-derive their own.
fn head_mode(argv_rest: &[String], checkpoint: &str, soft_sel: &EngineSel) -> i32 {
    let verb = argv_rest.first().map(String::as_str).unwrap_or("");
    let tail: &[String] = match verb {
        "dump" | "rounds" | "pick" => &argv_rest[1..],
        _ => {
            eprintln!("halogen head{}: this step runs in the halogen-studio image (the kit); this image runs only the engine's steps: head dump, head rounds, head pick", verb_suffix(verb));
            return 2;
        }
    };
    text_only_mode("head");
    if !is_file(checkpoint) {
        eprintln!("halogen head: {checkpoint} is not there (mount the models volume and set HALOGEN_CHECKPOINT)");
        return 1;
    }
    if verb == "pick" {
        env::remove_var("HALOGEN_DOWNLOAD");
    }
    // `delta_setup >&2` — routed to stderr for this whole arm.
    if let Err(code) = delta_setup(checkpoint, soft_sel, true) {
        return code;
    }
    if verb == "pick" {
        let mut sel = EngineSel::default();
        // The pick branch selects WITHOUT ENGINE_COMPANION_OK.
        if let Err(code) = engine_select(checkpoint, &mut sel, false, false) {
            return code;
        }
        env::remove_var("HALOGEN_DOWNLOAD");
        // `is_gguf || drafter_head >&2` deferred (drafter_head needs a real
        // checkpoint plus the tools' head-file probe).
        let overlay = env::var("HALOGEN_CK_OVERLAY").unwrap_or_default();
        let shown = if overlay.is_empty() || overlay == "none" || overlay == "0" {
            "none".to_string()
        } else {
            overlay
        };
        println!("{shown}");
        return 0;
    }
    if head4(checkpoint) == Some(*b"GGUF") {
        eprintln!("halogen head: {} is a GGUF; the head kit reads an HGN checkpoint: convert it first (`convert IN.gguf OUT.hgn`) and name the .hgn", base_name(checkpoint));
        return 1;
    }
    let mut sel = EngineSel::default();
    if let Err(code) = engine_select(checkpoint, &mut sel, false, true) {
        return code;
    }
    tuning_plan_copy(&sel.geom);
    // `check_ngram_table >&2` deferred (engine --resident-gib probe).
    head_trunk_defaults(checkpoint, &sel.geom);
    let with_hg_tools = true;
    let Some(tools) = sel.tools_path(with_hg_tools) else {
        return 127;
    };
    let mut args = if verb == "dump" {
        vec!["head-dump".to_string(), checkpoint.to_string()]
    } else {
        vec![
            "head-rounds".to_string(),
            checkpoint.to_string(),
            "--depth".to_string(),
            "7".to_string(),
            "--gen".to_string(),
            "512".to_string(),
        ]
    };
    args.extend(tail.iter().cloned());
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    exec_program(&tools, &args, &[])
}

/// `profile` (v0.22.3 entrypoint lines 2571–2597): the profiler step router.
/// Verb refusals (2), missing-checkpoint (1), GGUF (1), the dense-model
/// refusal (3 — the geometry is unreachable without a dense27-class file, so
/// the unit tests carry it) and the `count` verdict line are the
/// CLI-observable surface; the `route-count` tools exec tail needs a real
/// checkpoint (deferred shape, structurally ported).
fn profile_mode(argv_rest: &[String], checkpoint: &str, soft_sel: &EngineSel) -> i32 {
    let verb = argv_rest.first().map(String::as_str).unwrap_or("");
    let tail: &[String] = match verb {
        "count" | "check" => &argv_rest[1..],
        _ => {
            eprintln!("halogen profile{}: this image runs only the engine's steps, profile check and profile count; the rest is the kit's (run `halogen profile`)", verb_suffix(verb));
            return 2;
        }
    };
    text_only_mode("profile");
    if !is_file(checkpoint) {
        eprintln!("halogen profile: {checkpoint} is not there (mount the models volume and set HALOGEN_CHECKPOINT)");
        return 1;
    }
    if let Err(code) = delta_setup(checkpoint, soft_sel, true) {
        return code;
    }
    if head4(checkpoint) == Some(*b"GGUF") {
        eprintln!("halogen profile: {} is a GGUF; profile an HGN checkpoint: convert it first (`convert IN.gguf OUT.hgn`) and name the .hgn", base_name(checkpoint));
        return 1;
    }
    let mut sel = EngineSel::default();
    if let Err(code) = engine_select(checkpoint, &mut sel, false, true) {
        return code;
    }
    if sel.geom == "dense27" {
        eprintln!(
            "halogen profile: {} is a dense model: it has no routed experts to profile",
            base_name(checkpoint)
        );
        return 3;
    }
    if verb == "check" {
        println!(
            "halogen profile: {}: routed experts to count",
            base_name(checkpoint)
        );
        return 0;
    }
    tuning_plan_copy(&sel.geom);
    // `check_ngram_table >&2` deferred (engine --resident-gib probe).
    head_trunk_defaults(checkpoint, &sel.geom);
    let Some(tools) = sel.tools_path(true) else {
        return 127;
    };
    let mut args = vec!["route-count".to_string(), checkpoint.to_string()];
    args.extend(tail.iter().cloned());
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    exec_program(&tools, &args, &[])
}

/// `front-door` (v0.22.3 entrypoint line 2529): `exec cat
/// "${_hg_front_door:-/opt/halogen/bin/halogen}"` — the kit binary's bytes
/// for inspection. The nix package ships no `opt/halogen/bin`, so on this
/// host `cat` itself emits the missing-file message: spawning the same
/// program reproduces the reference's stderr byte-for-byte (the store paths
/// normalise identically), unlike a hand-rolled diagnostic.
fn front_door_mode() -> i32 {
    let target = nonempty_env("_hg_front_door").unwrap_or_else(|| {
        Path::new(REF_ROOT)
            .join("opt/halogen/bin/halogen")
            .display()
            .to_string()
    });
    exec_program(Path::new("cat"), &[target.as_str()], &[])
}

/// `FILE=""` / `if [ $# -gt 0 ] && [ "${1#-}" = "$1" ]; then FILE="$1"; shift; fi`
/// followed by `[ -n "$FILE" ] || FILE="$HALOGEN_CHECKPOINT"` (lines
/// 2498–2501): the first non-flag argument is the file; flags stay in the
/// forwarded tail. Nuance mirrored from bash: an empty first argument still
/// SHIFTS (it satisfies `[ "${1#-}" = "$1" ]`) but never satisfies `-n`, so
/// FILE falls back to the checkpoint and the tail starts after it.
fn split_file<'a>(rest: &'a [String], checkpoint: &str) -> (String, &'a [String]) {
    if let Some(first) = rest.first() {
        if !first.starts_with('-') {
            let file = if first.is_empty() {
                checkpoint.to_string()
            } else {
                first.clone()
            };
            return (file, &rest[1..]);
        }
    }
    (checkpoint.to_string(), rest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::Mutex;

    /// Serialises the socket tests: `closed_port` frees an ephemeral port
    /// and immediately probes it, so a sibling test binding in that window
    /// can make the probe succeed (the flake). A shared lock keeps every
    /// bind/probe pair atomic across the suite. The poison recovery keeps a
    /// failing test from cascading into the others.
    static SOCKET_TEST_LOCK: Mutex<()> = Mutex::new(());

    /// A port nothing listens on: bind an ephemeral listener and drop it,
    /// so a connect to it is refused (the state `wait_for_engine` polls).
    /// Callers hold `SOCKET_TEST_LOCK` for the bind→drop→probe sequence.
    fn closed_port() -> u16 {
        TcpListener::bind("127.0.0.1:0")
            .expect("ephemeral bind")
            .local_addr()
            .expect("ephemeral address")
            .port()
    }

    #[test]
    fn socket_accepts_true_for_a_listening_port() {
        let _guard = SOCKET_TEST_LOCK
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        let listener = TcpListener::bind("127.0.0.1:0").expect("listener binds");
        let addr = listener.local_addr().expect("listener address");
        assert!(socket_accepts(&addr.to_string()));
    }

    #[test]
    fn socket_accepts_false_for_a_closed_port() {
        let _guard = SOCKET_TEST_LOCK
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        assert!(!socket_accepts(&format!("127.0.0.1:{}", closed_port())));
    }

    #[test]
    fn wait_for_engine_returns_true_once_the_socket_accepts() {
        // The engine child stays alive and the socket accepts on the first
        // probe, so the helper returns true at t=0 without sleeping.
        let _guard = SOCKET_TEST_LOCK
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        let listener = TcpListener::bind("127.0.0.1:0").expect("listener binds");
        let port = listener.local_addr().expect("listener address").port();
        let mut engine = Command::new("sh")
            .args(["-c", "sleep 5"])
            .spawn()
            .expect("spawn sh");
        assert!(wait_for_engine(&port.to_string(), &mut engine));
        let _ = engine.kill();
        let _ = engine.wait();
    }

    #[test]
    fn wait_for_engine_reports_an_exited_engine_on_a_closed_port() {
        // bash's `kill -0` fails once the engine child is gone (line 758);
        // `try_wait` reports the same fact and the helper returns false —
        // the dispatch table's "1 if the engine never comes up". The
        // pre-wait reaps the child so the test never depends on scheduling.
        let _guard = SOCKET_TEST_LOCK
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        let mut engine = Command::new("sh")
            .args(["-c", "exit 0"])
            .spawn()
            .expect("spawn sh");
        engine.wait().expect("sh exits");
        assert!(!wait_for_engine(&closed_port().to_string(), &mut engine));
    }

    #[test]
    fn wait_for_engine_times_out_while_the_engine_stays_alive() {
        let _env = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        // HALOGEN_ENGINE_WAIT_S=1 with the 2s poll: the first probe runs at
        // t=0 (below the limit), the second at t=2 — the expiry wording and
        // false (entrypoint lines 763–769). Takes ~2s (the poll interval).
        let _guard = SOCKET_TEST_LOCK
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        let previous = env::var("HALOGEN_ENGINE_WAIT_S").ok();
        env::set_var("HALOGEN_ENGINE_WAIT_S", "1");
        let mut engine = Command::new("sh")
            .args(["-c", "sleep 5"])
            .spawn()
            .expect("spawn sh");
        let result = wait_for_engine(&closed_port().to_string(), &mut engine);
        match previous {
            Some(value) => env::set_var("HALOGEN_ENGINE_WAIT_S", value),
            None => env::remove_var("HALOGEN_ENGINE_WAIT_S"),
        }
        let _ = engine.kill();
        let _ = engine.wait();
        assert!(!result);
    }

    #[test]
    fn wait_limit_follows_the_reference_default_semantics() {
        assert_eq!(parse_wait_limit(None), 0); // unset → 0 (wait forever)
        assert_eq!(parse_wait_limit(Some(String::new())), 0); // `:-` semantics
        assert_eq!(parse_wait_limit(Some("45".to_string())), 45);
        // bash's `[ abc -gt 0 ]` errors, so the branch is not taken → wait
        // forever; the port maps unparseable values to 0 likewise.
        assert_eq!(parse_wait_limit(Some("abc".to_string())), 0);
    }

    #[test]
    fn wd_stat_state_extracts_the_state_character() {
        assert_eq!(wd_stat_state("123 (sh) S 1 123 123 0 -1 65536"), "S");
        // the comm field may contain spaces and parentheses:
        assert_eq!(wd_stat_state("9 (my sh) D 1 9"), "D");
        assert_eq!(wd_stat_state(""), "");
    }

    #[test]
    fn gtt_tenths_matches_the_reference_arithmetic() {
        assert_eq!(gtt_tenths_from_bytes(0), 0);
        assert_eq!(gtt_tenths_from_bytes(1_073_741_824), 10); // exactly 1 GiB
                                                              // 0.8 GiB: r = 1073741822 > half → rounds up to 8 tenths.
        assert_eq!(gtt_tenths_from_bytes(858_993_459), 8);
        // 0.5 GiB + 1 byte: r = 10 → no rounding.
        assert_eq!(gtt_tenths_from_bytes(536_870_913), 5);
    }

    #[test]
    fn gtt_gib_under_formats_a_sysfs_fixture_and_falls_back_to_question() {
        // Fixture inside the crate's `.tmp/` (repo convention for scratch).
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".tmp")
            .join(format!("gtt-fixture-{}", process::id()));
        let device = root.join("class/drm/card0/device");
        fs::create_dir_all(&device).expect("fixture dirs");
        fs::write(device.join("mem_info_gtt_used"), "1073741824\n").expect("fixture file");
        assert_eq!(gtt_gib_under(&root), "1.0");
        fs::remove_dir_all(&root).expect("fixture cleanup");
        // No drm sysfs at all → the reference's `?` fallback.
        fs::create_dir_all(root.join("class")).expect("empty class dir");
        assert_eq!(gtt_gib_under(&root), "?");
        fs::remove_dir_all(&root).expect("fixture cleanup");
    }

    // -- v0.20.5 additions ---------------------------------------------------

    #[test]
    fn agent_guard_modes_update_the_environment_in_order() {
        // One test for all env-mutating branches: Rust runs tests in parallel
        // threads over a shared process environment, so these must not race.
        let _env = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let previous = env::var("HALOGEN_AGENT_GUARD").ok();
        let previous_models = env::var("HALOGEN_NPU_MODELS").ok();

        // Off modes leave HALOGEN_NPU_MODELS untouched.
        for raw in [
            "", "0", "off", "OFF", "false", "FALSE", "no", "none", "NoNe",
        ] {
            env::set_var("HALOGEN_AGENT_GUARD", raw);
            env::set_var("HALOGEN_NPU_MODELS", "decider-4b");
            assert_eq!(agent_guard(), Ok(()), "raw {raw:?} must be a no-op");
            assert_eq!(
                env::var("HALOGEN_NPU_MODELS").ok().as_deref(),
                Some("decider-4b")
            );
        }

        // An unknown mode exits 1 and leaves the list alone.
        env::set_var("HALOGEN_AGENT_GUARD", "watchme");
        env::set_var("HALOGEN_NPU_MODELS", "decider-4b");
        assert_eq!(agent_guard(), Err(1));
        assert_eq!(
            env::var("HALOGEN_NPU_MODELS").ok().as_deref(),
            Some("decider-4b")
        );

        // WATCH (case-insensitive) injects the spotter into an empty list.
        env::set_var("HALOGEN_AGENT_GUARD", "WATCH");
        env::remove_var("HALOGEN_NPU_MODELS");
        assert_eq!(agent_guard(), Ok(()));
        assert_eq!(
            env::var("HALOGEN_NPU_MODELS").ok().as_deref(),
            Some("halogen-spotter-0.6b")
        );

        // HOLD adds both beside an existing entry, without duplication.
        env::set_var("HALOGEN_AGENT_GUARD", "Hold");
        env::set_var("HALOGEN_NPU_MODELS", "x,halogen-spotter-0.6b");
        assert_eq!(agent_guard(), Ok(()));
        assert_eq!(
            env::var("HALOGEN_NPU_MODELS").ok().as_deref(),
            Some("x,halogen-spotter-0.6b,decider-4b")
        );

        match previous {
            Some(value) => env::set_var("HALOGEN_AGENT_GUARD", value),
            None => env::remove_var("HALOGEN_AGENT_GUARD"),
        }
        match previous_models {
            Some(value) => env::set_var("HALOGEN_NPU_MODELS", value),
            None => env::remove_var("HALOGEN_NPU_MODELS"),
        }
    }

    #[test]
    fn agent_guard_inject_watch_appends_spotter_once() {
        assert_eq!(agent_guard_inject("watch", ""), "halogen-spotter-0.6b");
        assert_eq!(
            agent_guard_inject("watch", "decider-4b"),
            "decider-4b,halogen-spotter-0.6b"
        );
        // Already present (inside the list or at either end) → unchanged.
        assert_eq!(
            agent_guard_inject("watch", "x,halogen-spotter-0.6b,y"),
            "x,halogen-spotter-0.6b,y"
        );
        assert_eq!(
            agent_guard_inject("watch", "halogen-spotter-0.6b"),
            "halogen-spotter-0.6b"
        );
    }

    #[test]
    fn agent_guard_inject_hold_appends_both_models() {
        assert_eq!(
            agent_guard_inject("hold", ""),
            "halogen-spotter-0.6b,decider-4b"
        );
        assert_eq!(
            agent_guard_inject("hold", "decider-4b"),
            "decider-4b,halogen-spotter-0.6b"
        );
        assert_eq!(
            agent_guard_inject("hold", "halogen-spotter-0.6b,decider-4b"),
            "halogen-spotter-0.6b,decider-4b"
        );
    }

    #[test]
    fn cache_gib_counts_the_reply_entry_with_the_0_20_5_terms() {
        // Shares ENV_LOCK with the v0.22.3 geometry test: both mutate the
        // same nine cache variables and must not interleave.
        let _env = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        // Defaults: n = s * (1 + 2*2 + 1 + 1) = 4 * 7 = 28 entries; in-place
        // → 28 * 115 MiB = 3220/1024 GiB = 3.144… → "3.1".
        let previous: Vec<(&str, Option<String>)> = [
            "HALOGEN_PROMPT_CACHE",
            "HALOGEN_CACHE_INPLACE",
            "HALOGEN_CACHE_FILE",
            "HALOGEN_CACHE_ENTRIES",
            "HALOGEN_CACHE_BRANCHES",
            "HALOGEN_CACHE_SNAP3",
            "HALOGEN_CACHE_FULL",
            "HALOGEN_CACHE_REPLY",
            "HALOGEN_KV8",
        ]
        .iter()
        .map(|key| (*key, env::var(key).ok()))
        .collect();
        for key in [
            "HALOGEN_PROMPT_CACHE",
            "HALOGEN_CACHE_INPLACE",
            "HALOGEN_CACHE_FILE",
            "HALOGEN_CACHE_ENTRIES",
            "HALOGEN_CACHE_BRANCHES",
            "HALOGEN_CACHE_SNAP3",
            "HALOGEN_CACHE_FULL",
            "HALOGEN_CACHE_REPLY",
            "HALOGEN_KV8",
        ] {
            env::remove_var(key);
        }
        assert_eq!(cache_gib("4", "262144"), "3.1");
        // HALOGEN_CACHE_REPLY=0 drops the reply-end entry: n = 4 * 6 = 24.
        env::set_var("HALOGEN_CACHE_REPLY", "0");
        assert_eq!(cache_gib("4", "262144"), "2.7");
        // HALOGEN_PROMPT_CACHE=1 also suppresses it (the `pm` guard), even
        // with the reply term unset: n = 4 * 6 = 24.
        env::remove_var("HALOGEN_CACHE_REPLY");
        env::set_var("HALOGEN_PROMPT_CACHE", "1");
        assert_eq!(cache_gib("4", "262144"), "2.7");
        // A cache file zeroes the whole figure.
        env::set_var("HALOGEN_CACHE_FILE", "/var/tmp/halogen-cache.snapshot");
        assert_eq!(cache_gib("4", "262144"), "0.0");
        // An explicit entry count bypasses the derivation.
        env::remove_var("HALOGEN_CACHE_FILE");
        env::remove_var("HALOGEN_PROMPT_CACHE");
        env::set_var("HALOGEN_CACHE_ENTRIES", "10");
        assert_eq!(cache_gib("4", "262144"), "1.1");
        for (key, value) in previous {
            match value {
                Some(value) => env::set_var(key, value),
                None => env::remove_var(key),
            }
        }
    }

    #[test]
    fn fe_only_flags_gained_the_0_20_5_entries() {
        for flag in [
            "HALOGEN_RENDER_ONCE",
            "HALOGEN_TOKENIZE_SPLIT",
            "HALOGEN_TOOL_NONE_MASK",
            "HALOGEN_TOKENIZER_NATIVE",
            "HALOGEN_FORK_UNMATCHED_RELEASE",
            "HALOGEN_AGENT_GUARD",
            "HALOGEN_MODEL_NAME_CHECK",
        ] {
            assert!(FE_ONLY_FLAGS.contains(&flag), "{flag} missing");
        }
    }

    #[test]
    fn npu_pin_files_parses_the_record_for_one_id() {
        let record = "model decider-4b repo=x task=decision\n\
                      file decider-4b devices/devices.hnpm 62341 c58e\n\
                      file decider-4b vis/devices.hnpm 100 abcd\n\
                      file other-id devices/devices.hnpm 1 2\n\
                      file decider-4b decider-4b.hnpw 5692927608 b4bb";
        let pins = npu_pin_files(record, "decider-4b");
        assert_eq!(pins.len(), 3);
        assert_eq!(pins[0].path, "devices/devices.hnpm");
        assert_eq!(pins[0].size, 62341);
        assert_eq!(pins[2].path, "decider-4b.hnpw");
    }

    #[test]
    fn npu_part_devices_now_includes_vis_and_aud_pins() {
        let pins = npu_pin_files(
            "file m devices/devices.hnpm 1 a\nfile m vis/devices.hnpm 2 b\n\
             file m aud/devices.hnpm 3 c\nfile m m.hnpw 4 d\n\
             file m tokenizer/tokenizer.json 5 e",
            "m",
        );
        let devices: Vec<&str> = npu_part_pins("devices", &pins)
            .iter()
            .map(|pin| pin.path.as_str())
            .collect();
        assert_eq!(
            devices,
            [
                "devices/devices.hnpm",
                "vis/devices.hnpm",
                "aud/devices.hnpm"
            ]
        );
        assert_eq!(npu_part_pins("vis", &pins).len(), 1);
        assert_eq!(npu_part_pins("aud", &pins).len(), 1);
    }

    #[test]
    fn npu_part_paths_covers_the_new_vis_and_aud_fallbacks() {
        let empty: Vec<&NpuPin> = Vec::new();
        assert_eq!(
            npu_part_paths("vis", "m", &empty, true, false, "m"),
            ["vis/devices.hnpm"]
        );
        assert_eq!(
            npu_part_paths("aud", "m", &empty, true, false, "m"),
            ["aud/devices.hnpm"]
        );
        assert_eq!(
            npu_part_paths("devices", "m", &empty, true, false, "m"),
            ["devices/devices.hnpm"]
        );
        assert_eq!(
            npu_part_paths("all", "m", &empty, true, false, "base"),
            ["m.hnpw", "tokenizer/tokenizer.json"]
        );
        assert_eq!(
            npu_part_paths("all", "m", &empty, true, false, "m"),
            ["devices/devices.hnpm", "m.hnpw", "tokenizer/tokenizer.json"]
        );
    }

    #[test]
    fn npu_elf_error_reports_the_exact_vis_and_aud_messages() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".tmp")
            .join(format!("elf-fixture-{}", process::id()));
        fs::create_dir_all(root.join("vis")).expect("vis dir");
        fs::create_dir_all(root.join("aud")).expect("aud dir");
        let d = root.display().to_string();
        // Empty directories → the exact 0.20.5 messages.
        assert_eq!(
            npu_elf_error("vis", "m", &d, false).expect("vis error"),
            format!("halogen npu: m: {d}/vis/ holds no .elf file (the NPU's program for the model's vision tower)")
        );
        assert_eq!(
            npu_elf_error("aud", "m", &d, false).expect("aud error"),
            format!("halogen npu: m: {d}/aud/ holds no .elf file (the NPU's program for the model's audio encoder)")
        );
        fs::write(root.join("vis").join("u0.elf"), "x").expect("elf file");
        assert_eq!(npu_elf_error("vis", "m", &d, false), None);
        // A part with no check needed → None.
        assert_eq!(npu_elf_error("all", "m", &d, false), None);
        fs::remove_dir_all(&root).expect("fixture cleanup");
    }

    #[test]
    fn npu_convert_flags_appends_vis_and_aud() {
        assert_eq!(npu_convert_flags(None, None), Vec::<String>::new());
        assert_eq!(
            npu_convert_flags(Some("/models/npu/b/vis"), None),
            ["--vis", "/models/npu/b/vis"]
        );
        assert_eq!(
            npu_convert_flags(Some("/models/npu/b/vis"), Some("/models/npu/a/aud")),
            ["--vis", "/models/npu/b/vis", "--aud", "/models/npu/a/aud"]
        );
    }

    #[test]
    fn npu_vis_need_k_sums_the_vis_directory() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".tmp")
            .join(format!("vis-needk-{}", process::id()));
        fs::create_dir_all(root.join("vis")).expect("vis dir");
        fs::write(root.join("vis").join("devices.hnpm"), vec![0u8; 2048]).expect("file");
        fs::write(root.join("vis").join("u0.elf"), vec![0u8; 1024]).expect("file");
        assert_eq!(npu_vis_need_k(&root.display().to_string()), 3);
        fs::remove_dir_all(&root).expect("fixture cleanup");
    }

    #[test]
    fn npu_xrt_own_is_data_driven_about_the_record() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".tmp")
            .join(format!("xrt-fixture-{}", process::id()));
        fs::create_dir_all(&root).expect("fixture dir");
        // Missing record → 0 (the vendored package's live path).
        assert_eq!(
            npu_xrt_own(
                &root.join("missing.sha256").display().to_string(),
                &root.display().to_string(),
                "sha256sum"
            ),
            0
        );
        // Record present but the library missing → still 0.
        fs::write(root.join("xrt.sha256"), "aa libxrt_coreutil.so.2\n").expect("record");
        assert_eq!(
            npu_xrt_own(
                &root.join("xrt.sha256").display().to_string(),
                &root.display().to_string(),
                "sha256sum"
            ),
            0
        );
        fs::remove_dir_all(&root).expect("fixture cleanup");
    }

    #[test]
    fn npu_xrt_own_counts_a_hash_match() {
        // Fixture inside the crate's `.tmp/`: hash a real file with the same
        // helper the entrypoint uses, then check the record against it.
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".tmp")
            .join(format!("xrt-match-{}", process::id()));
        fs::create_dir_all(&root).expect("fixture dir");
        fs::write(root.join("libxrt_coreutil.so.2"), "xrt contents").expect("lib file");
        let hash = Command::new("sha256sum")
            .arg(root.join("libxrt_coreutil.so.2"))
            .output()
            .expect("sha256sum")
            .stdout;
        let hash = String::from_utf8(hash).expect("utf8");
        let hash = hash.split_whitespace().next().expect("hash").to_string();
        fs::write(
            root.join("xrt.sha256"),
            format!("{hash} libxrt_coreutil.so.2\n"),
        )
        .expect("record");
        assert_eq!(
            npu_xrt_own(
                &root.join("xrt.sha256").display().to_string(),
                &root.display().to_string(),
                "sha256sum"
            ),
            1
        );
        fs::remove_dir_all(&root).expect("fixture cleanup");
    }

    #[test]
    fn npu_xrt_mixed_and_naming_follow_the_0_20_5_rules() {
        assert!(npu_xrt_mixed_error(0, "2.25").is_none());
        assert!(npu_xrt_mixed_error(3, "2.25").is_none());
        assert_eq!(
            npu_xrt_mixed_error(2, "2.25").expect("mixed"),
            "halogen npu: /opt/xilinx/xrt/lib mixes a host's XRT libraries with this image's XRT 2.25. Mount all three of them, or none: with no mount the image uses its own."
        );
        assert_eq!(
            npu_xrt_name("2.25", 3, "whatever"),
            "XRT 2.25 (this image's)"
        );
        // bash strips only the full `libxrt_coreutil.so.` prefix; a name
        // without a dot after that keeps the whole name as the "version".
        assert_eq!(
            npu_xrt_name("", 0, "libxrt_coreutil.so.2.25"),
            "XRT 2.25 (the host's)"
        );
        assert_eq!(
            npu_xrt_name("", 0, "libxrt_coreutil"),
            "the host's XRT (its version is not in the mounted file's name)"
        );
    }

    #[test]
    fn npu_kill_s_validation_follows_the_reference_case() {
        // `:-` semantics: a set-but-empty value also takes the default
        // (bash's `''` case is unreachable once the default substituted).
        assert_eq!(parse_npu_kill_s(None), Ok(1800)); // unset → `:-1800`
        assert_eq!(parse_npu_kill_s(Some(String::new())), Ok(1800));
        assert_eq!(parse_npu_kill_s(Some("60".to_string())), Ok(60));
        assert_eq!(parse_npu_kill_s(Some("0".to_string())), Ok(0));
        assert_eq!(
            parse_npu_kill_s(Some("abc".to_string())),
            Err(
                "halogen npu: HALOGEN_NPU_KILL_S=abc is not a number of seconds (0 = off)"
                    .to_string()
            )
        );
    }

    #[test]
    fn parse_running_ms_extracts_the_field() {
        assert_eq!(
            parse_running_ms(r#"{"running_ms":12345,"x":1}"#),
            Some(12345)
        );
        assert_eq!(parse_running_ms(r#"{"other":1}"#), None);
        assert_eq!(parse_running_ms(r#"{"running_ms":}"#), None);
        assert_eq!(parse_running_ms(r#"{"running_ms":9z}"#), Some(9));
    }

    #[test]
    fn npu_floor_backoff_doubles_to_the_cap() {
        assert!(npu_floor_exit(76));
        assert!(!npu_floor_exit(1));
        assert_eq!(npu_room_s(0, 30), 30);
        assert_eq!(npu_room_s(30, 30), 60);
        assert_eq!(npu_room_s(240, 30), 300);
        assert_eq!(npu_room_s(300, 30), 300);
        // The floor notice names the doubled delay.
        assert_eq!(
            npu_floor_notice(60),
            "halogen npu: the host is under the NPU engine's memory floor (HALOGEN_NPU_HOST_FLOOR_GIB; its line is above): trying again in 60 s, until there is room. Its routes answer 503 until then and the Flash engine serves on"
        );
    }

    // -- v0.22.3 dispatch additions (O39–O50) --------------------------------

    /// Serialises every test that mutates the process environment or the
    /// `CONC_AUTO_FLAG` global (Rust runs tests in parallel threads over a
    /// shared environment — the same discipline as `SOCKET_TEST_LOCK`).
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// Saves the named environment variables, applies the requested
    /// values/removals, and restores everything on drop (panic-safe).
    struct EnvScope {
        saved: Vec<(&'static str, Option<String>)>,
    }

    impl EnvScope {
        fn apply(values: &[(&'static str, Option<&str>)]) -> Self {
            let saved: Vec<(&'static str, Option<String>)> = values
                .iter()
                .map(|(key, _)| (*key, env::var(key).ok()))
                .collect();
            for (key, value) in values {
                match value {
                    Some(value) => env::set_var(key, value),
                    None => env::remove_var(key),
                }
            }
            Self { saved }
        }
    }

    impl Drop for EnvScope {
        fn drop(&mut self) {
            for (key, value) in self.saved.drain(..) {
                match value {
                    Some(value) => env::set_var(key, value),
                    None => env::remove_var(key),
                }
            }
        }
    }

    /// A scratch directory under the crate's `.tmp/` (repo convention).
    fn scratch_dir(tag: &str) -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".tmp")
            .join(format!("{tag}-{}", process::id()));
        fs::create_dir_all(&root).expect("scratch dir");
        root
    }

    /// Writes a minimal `HGN1`-headed file: magic, version 2, and the id in
    /// the 64-byte NUL-padded window at offset 40 (the layout
    /// `crates/cc-flash-serve/src/hgn.rs` models; duplicated here as the
    /// task brief allows for the launcher's minimal sniff consts).
    fn write_mini_hgn(path: &Path, id: &str) {
        let mut bytes = vec![0u8; 104];
        bytes[0..4].copy_from_slice(b"HGN1");
        bytes[4..8].copy_from_slice(&2u32.to_le_bytes());
        let clipped = &id.as_bytes()[..id.len().min(64)];
        bytes[40..40 + clipped.len()].copy_from_slice(clipped);
        fs::write(path, bytes).expect("write mini hgn");
    }

    #[test]
    fn case_glob_matches_the_entrypoints_patterns() {
        assert!(case_glob("*.gguf", "x.gguf"));
        assert!(!case_glob("*.gguf", "x.hgn"));
        assert!(case_glob(
            "qwen3.8-flash-next-mtp*",
            "qwen3.8-flash-next-mtp-v2"
        ));
        assert!(case_glob("qwen3.8-flash-next*", "qwen3.8-flash-next"));
        assert!(!case_glob("qwen3.8-flash-next*", "qwen3.8-flash"));
        // Mid-pattern stars nest.
        assert!(case_glob(
            "qwen4-35b-a3b*ngram*",
            "qwen4-35b-a3b-ht4-ngram-x"
        ));
        assert!(!case_glob("qwen4-35b-a3b*ngram*", "qwen4-35b-a3b-ht4"));
        // Case sensitivity and literal dots.
        assert!(case_glob("Qwen/Qwen3.8-27B*", "Qwen/Qwen3.8-27B-Instruct"));
        assert!(!case_glob("Qwen3.8-27B*", "qwen3.8-27b-x"));
        assert!(!case_glob("qwen3.8-flash-next*", "qwen3x8-flash-next-y"));
        // Basename fallback patterns.
        assert!(case_glob("qwen38-27b-*.hgn", "qwen38-27b-ht4.hgn"));
        assert!(!case_glob("qwen38-27b-*.hgn", "qwen38-27b-ht4.hgr"));
        assert!(case_glob(
            "*/qwen38-flash-next-w4b.hgn",
            "/m/qwen38-flash-next-w4b.hgn"
        ));
        // The MTP and download patterns.
        assert!(case_glob("0*", "0"));
        assert!(!case_glob("0*", "10x".get(..1).unwrap()));
        assert!(!case_glob("*27b*", "xo-27B-x"));
        assert!(case_glob("*27B*", "xo-27B-x"));
    }

    #[test]
    fn hgn_model_id_sniffs_and_strips_nuls() {
        let root = scratch_dir("hgn-sniff");
        // Junk: no magic.
        let junk = root.join("junk.bin");
        fs::write(&junk, b"not a halogen checkpoint at all ........").expect("junk");
        assert_eq!(hgn_model_id(&junk.display().to_string()), "");
        // A valid window id.
        let good = root.join("good.hgn");
        write_mini_hgn(&good, "qwen4-35b-a3b");
        assert_eq!(hgn_model_id(&good.display().to_string()), "qwen4-35b-a3b");
        // `tr -d '\000'` removes EVERY NUL, not just trailing padding.
        let embedded = root.join("embedded.hgn");
        let mut bytes = vec![0u8; 104];
        bytes[0..4].copy_from_slice(b"HGN1");
        bytes[40..43].copy_from_slice(b"qwe");
        bytes[46..48].copy_from_slice(b"n4");
        fs::write(&embedded, bytes).expect("embedded");
        assert_eq!(hgn_model_id(&embedded.display().to_string()), "qwen4");
        // Magic present but the window all NUL → the empty id (refusal
        // surface: the entrypoint treats it as "no HGN1 header").
        let nulled = root.join("nulled.hgn");
        let mut bytes = vec![0u8; 104];
        bytes[0..4].copy_from_slice(b"HGN1");
        fs::write(&nulled, bytes).expect("nulled");
        assert_eq!(hgn_model_id(&nulled.display().to_string()), "");
        // Magic present but the id window lies entirely past the end of a
        // short file: dd's `skip=40` finds no records, so the id is empty —
        // and the entrypoint treats an empty id as "no HGN1 header".
        let short = root.join("short.hgn");
        fs::write(&short, b"HGN1\x00\x00\x00\x00ab").expect("short");
        assert_eq!(hgn_model_id(&short.display().to_string()), "");
        // A window PARTIALLY present (one byte at offset 40): dd delivers the
        // one readable byte — the port's bounded read must not overshoot.
        let partial = root.join("partial.hgn");
        let mut bytes = vec![0u8; 41];
        bytes[0..4].copy_from_slice(b"HGN1");
        bytes[40] = b'Z';
        fs::write(&partial, bytes).expect("partial");
        assert_eq!(hgn_model_id(&partial.display().to_string()), "Z");
        // An id LONGER than the 64-byte window: dd's `count=64` truncates.
        let wide = root.join("wide.hgn");
        let mut bytes = vec![0u8; 40 + 100];
        bytes[0..4].copy_from_slice(b"HGN1");
        let filler = vec![b'x'; 100];
        bytes[40..140].copy_from_slice(&filler);
        fs::write(&wide, bytes).expect("wide");
        assert_eq!(hgn_model_id(&wide.display().to_string()), "x".repeat(64));
        // Unreadable/missing → "".
        assert_eq!(
            hgn_model_id(&root.join("missing.hgn").display().to_string()),
            ""
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn engine_select_decides_the_membership_table() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let root = scratch_dir("engine-select");
        let models = root.join("models");
        fs::create_dir_all(&models).expect("models dir");
        let path = |name: &str| models.join(name).display().to_string();

        // A synthetic HGN1 carrying each family's id shape.
        write_mini_hgn(&models.join("flash.hgn"), "qwen3.8-flash-next-v2");
        write_mini_hgn(&models.join("dense.hgn"), "qwen3.8-27b");
        write_mini_hgn(&models.join("q4.hgn"), "qwen4-35b-a3b");
        write_mini_hgn(&models.join("mtp.hgn"), "qwen3.8-flash-next-mtp-1");
        write_mini_hgn(&models.join("q4ng.hgn"), "qwen4-35b-a3b-ht4-ngram");
        write_mini_hgn(&models.join("vis27.hgn"), "qwen3.8-27b-vision");
        write_mini_hgn(&models.join("old27.hgn"), "Qwen3.8-27B");
        write_mini_hgn(&models.join("alien.hgn"), "llama-3-70b");
        let junk = root.join("junk.bin");
        fs::write(&junk, b"xxxxxxxx").expect("junk");
        let gguf = root.join("trunk.gguf");
        fs::write(&gguf, b"GGUFxxxx").expect("gguf");

        // Snapshot/restore the four dispatch-side variables per scenario.
        let scope_with = |engines: &str| {
            EnvScope::apply(&[
                ("HALOGEN_IMAGE_ENGINES", Some(engines)),
                ("HALOGEN_IMAGE_GEOM", None),
                ("HALOGEN_TOOLS_BIN", None),
                ("HALOGEN_MODEL_ID", None),
            ])
        };
        // The default membership (the wrapper's export).
        {
            let _scope = scope_with("flash_next qwen4a3");
            let mut sel = EngineSel::default();
            // GGUF trunk → flash_next, accepted with the export side effects.
            assert_eq!(
                engine_select(&gguf.display().to_string(), &mut sel, false, true),
                Ok(())
            );
            assert_eq!(sel.geom, "flash_next");
            assert_eq!(sel.bin, "flash_serve");
            assert_eq!(env::var("HALOGEN_IMAGE_GEOM").unwrap(), "flash_next");
            assert!(env::var("HALOGEN_TOOLS_BIN").is_ok());
            // qwen4 trunk → the qwen4a3 family + its ngram/MODEL_ID defaults.
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("q4.hgn"), &mut sel, false, true),
                Ok(())
            );
            assert_eq!(sel.geom, "qwen4a3");
            assert_eq!(sel.bin, "flash_serve-qwen4a3");
            assert_eq!(sel.tools, "halogen-tools-qwen4a3");
            assert_eq!(sel.ngram_table_name, "qwen4-35b-a3b-ht4-ngram.hgn");
            assert_eq!(
                env::var("HALOGEN_MODEL_ID").unwrap(),
                "halogen-qwen4-35b-a3b"
            );
            // An absent file falls back to the basename patterns: a dense27
            // name is refused by the default membership (exit 1).
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("qwen38-27b-x.hgn"), &mut sel, false, true),
                Err(1)
            );
            // …while a qwen4 name is accepted.
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("qwen4-35b-a3b-x.hgn"), &mut sel, false, true),
                Ok(())
            );
            assert_eq!(sel.geom, "qwen4a3");
            // The junk file refuses before any geometry: no HGN1, no GGUF.
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&junk.display().to_string(), &mut sel, false, true),
                Err(1)
            );
            // Companion ids refuse without ENGINE_COMPANION_OK and fold to
            // their family with it.
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("mtp.hgn"), &mut sel, false, false),
                Err(1)
            );
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("mtp.hgn"), &mut sel, false, true),
                Ok(())
            );
            assert_eq!(sel.geom, "flash_next");
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("q4ng.hgn"), &mut sel, false, true),
                Ok(())
            );
            assert_eq!(sel.geom, "qwen4a3");
            // The 27B vision companion folds to dense27 — which the DEFAULT
            // membership does not carry, so here it refuses by membership:
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("vis27.hgn"), &mut sel, false, true),
                Err(1)
            );
            // …while a widened membership accepts it as dense27 (and defaults
            // the 27B model id).
            {
                let _wide = scope_with("flash_next qwen4a3 dense27");
                let mut sel = EngineSel::default();
                assert_eq!(
                    engine_select(&path("vis27.hgn"), &mut sel, false, true),
                    Ok(())
                );
                assert_eq!(sel.geom, "dense27");
                assert_eq!(env::var("HALOGEN_MODEL_ID").unwrap(), "halogen-qwen3.8-27b");
            }
            // The halogen 0.1.x-format and unknown-id refusals.
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("old27.hgn"), &mut sel, false, true),
                Err(1)
            );
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("alien.hgn"), &mut sel, false, true),
                Err(1)
            );
            // A soft refusal is silent and leaves the defaults standing.
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&junk.display().to_string(), &mut sel, true, true),
                Ok(())
            );
            assert_eq!(sel, EngineSel::default());
        }
        // A membership that carries neither family refuses the GGUF trunk.
        {
            let _scope = scope_with("qwen4a3");
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&gguf.display().to_string(), &mut sel, false, true),
                Err(1)
            );
        }
        // The single-engine branch (HALOGEN_IMAGE_ENGINES empty): the
        // geometry comes from HALOGEN_IMAGE_GEOM, no membership check, and
        // only qwen4a3 sniffs the file. Unlike the membership branch this
        // arm never EXPORTS HALOGEN_IMAGE_GEOM: with the variable unset the
        // default flash_next stands and the env stays clean.
        {
            let _scope = EnvScope::apply(&[
                ("HALOGEN_IMAGE_ENGINES", Some("")),
                ("HALOGEN_IMAGE_GEOM", None),
                ("HALOGEN_TOOLS_BIN", None),
                ("HALOGEN_MODEL_ID", None),
            ]);
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&gguf.display().to_string(), &mut sel, false, true),
                Ok(())
            );
            assert_eq!(sel.geom, "flash_next");
            assert!(env::var("HALOGEN_IMAGE_GEOM").is_err());
            // With GEOM=qwen4a3 the qwen4 machinery engages (ngram name,
            // model-id default) without touching the GEOM variable.
            let _preset = EnvScope::apply(&[("HALOGEN_IMAGE_GEOM", Some("qwen4a3"))]);
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&path("q4.hgn"), &mut sel, false, true),
                Ok(())
            );
            assert_eq!(sel.geom, "qwen4a3");
            assert_eq!(sel.ngram_table_name, "qwen4-35b-a3b-ht4-ngram.hgn");
            assert_eq!(
                env::var("HALOGEN_MODEL_ID").unwrap(),
                "halogen-qwen4-35b-a3b"
            );
            assert_eq!(env::var("HALOGEN_IMAGE_GEOM").unwrap(), "qwen4a3");
            // A GGUF in a qwen4a3-only build is refused by name ("a GGUF").
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&gguf.display().to_string(), &mut sel, false, true),
                Err(1)
            );
            // A dense27 geometry is taken verbatim (no sniff, no membership).
            let _scope2 = EnvScope::apply(&[("HALOGEN_IMAGE_GEOM", Some("dense27"))]);
            let mut sel = EngineSel::default();
            assert_eq!(
                engine_select(&junk.display().to_string(), &mut sel, false, true),
                Ok(())
            );
            assert_eq!(sel.geom, "dense27");
        }
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn verify_engine_file_prefers_base_and_swaps_the_27b_format() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let root = scratch_dir("verify-engine");
        let file = root.join("trunk.hgn");
        write_mini_hgn(&file, "qwen3.8-27b");
        let file = file.display().to_string();
        let owned =
            |items: &[&str]| -> Vec<String> { items.iter().map(|s| s.to_string()).collect() };
        // `--base` wins over the inspected file.
        assert_eq!(
            verify_engine_file(&file, &owned(&["--base", "/m/v2.hgn"]), "/m/ck.hgn"),
            "/m/v2.hgn"
        );
        // No --base and the header declares exactly qwen3.8-27b → the
        // checkpoint stands in.
        let _scope = EnvScope::apply(&[("HALOGEN_CHECKPOINT", Some("/m/ck.hgn"))]);
        assert_eq!(
            verify_engine_file(&file, &owned(&[]), "/m/ck.hgn"),
            "/m/ck.hgn"
        );
        // No --base and a foreign header → the file itself.
        let other = root.join("other.hgn");
        write_mini_hgn(&other, "qwen4-35b-a3b");
        assert_eq!(
            verify_engine_file(&other.display().to_string(), &owned(&[]), "/m/ck.hgn"),
            other.display().to_string()
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn split_file_consumes_arguments_like_bash() {
        let owned =
            |items: &[&str]| -> Vec<String> { items.iter().map(|s| s.to_string()).collect() };
        // A non-flag first argument is the file; the rest is the tail.
        let args = owned(&["a.hgn", "--x", "b"]);
        let (file, tail) = split_file(&args, "/m/ck.hgn");
        assert_eq!(file, "a.hgn");
        assert_eq!(tail, owned(&["--x", "b"]).as_slice());
        // A flag-leading invocation consumes nothing: FILE falls back to the
        // checkpoint and every argument stays in the forwarded tail.
        let args = owned(&["--x", "b"]);
        let (file, tail) = split_file(&args, "/m/ck.hgn");
        assert_eq!(file, "/m/ck.hgn");
        assert_eq!(tail, owned(&["--x", "b"]).as_slice());
        // The bash nuance (lines 2498–2501): an EMPTY first argument still
        // shifts — it satisfies `[ "${1#-}" = "$1" ]` — but never `-n`, so
        // FILE is the checkpoint and the tail starts after the empty string.
        let args = owned(&["", "--measure"]);
        let (file, tail) = split_file(&args, "/m/ck.hgn");
        assert_eq!(file, "/m/ck.hgn");
        assert_eq!(tail, owned(&["--measure"]).as_slice());
        // No arguments at all: the checkpoint (possibly empty) and no tail.
        let (file, tail) = split_file(&[], "");
        assert_eq!(file, "");
        assert!(tail.is_empty());
    }

    #[test]
    fn ctx_probe_parses_the_reported_regime_and_falls_back() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let root = scratch_dir("ctx-probe");
        // A stub "engine" printing the qwen4a3 regime the reference reports.
        let engine = root.join("fake-engine.sh");
        fs::write(
            &engine,
            "#!/bin/sh\nif [ \"$1\" = --boom ]; then exit 3; fi\necho \"ctx 1048576 1048576 1048576 0 4\"\n",
        )
        .expect("script");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&engine, fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        let engine = engine.display().to_string();
        let info = CtxInfo::probe(Some(Path::new(&engine)));
        assert_eq!(
            info,
            CtxInfo {
                native: 1048576,
                served: 1048576,
                cap: 1048576,
                yarn_cfg: "0".to_string(),
                yarn_opt: "4".to_string(),
            }
        );
        // A failing probe and a missing binary both leave the defaults.
        assert_eq!(CtxInfo::probe(None), CtxInfo::default());
        let boom = root.join("boom.sh");
        fs::write(&boom, "#!/bin/sh\nexit 3\n").expect("boom");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&boom, fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        assert_eq!(
            CtxInfo::probe(Some(Path::new(&boom.display().to_string()))),
            CtxInfo::default()
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn derive_gate_branches_follow_the_probed_regime() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let ctx_keys = [
            "HALOGEN_CTX",
            "HALOGEN_MAX_TOK",
            "HALOGEN_ROPE_YARN",
            "HALOGEN_PROMPT_CACHE",
            "HALOGEN_CACHE_INPLACE",
            "HALOGEN_CACHE_FILE",
            "HALOGEN_KV_POOL_POSITIONS",
        ];
        let scenario = |info: &CtxInfo, ctx: Option<&str>| {
            let values: Vec<(&'static str, Option<&str>)> = ctx_keys
                .iter()
                .map(|key| (*key, None))
                .chain([("HALOGEN_CTX", ctx)])
                .collect();
            let _scope = EnvScope::apply(&values);
            Engine::derive(info).map(|engine| engine.ctx_raw)
        };
        // The default regime (what the host's engines report): 524288 needs
        // YaRN, 262144 passes.
        let default = CtxInfo::default();
        assert!(scenario(&default, Some("524288")).is_err());
        assert_eq!(scenario(&default, Some("262144")).unwrap(), "262144");
        // The unset default follows min(262144, served).
        let qwen4 = CtxInfo {
            native: 1048576,
            served: 1048576,
            cap: 1048576,
            yarn_cfg: "0".to_string(),
            yarn_opt: "4".to_string(),
        };
        assert_eq!(scenario(&qwen4, None).unwrap(), "262144");
        // served-cap regime: past the served cap refuses, at it passes.
        assert!(scenario(&qwen4, Some("2097152")).is_err());
        assert!(scenario(&qwen4, Some("1048576")).is_ok());
        // A config's own YaRN reshapes the gate. Each scenario clears the
        // full key set so a prior scope's HALOGEN_ROPE_YARN cannot leak in.
        let mut cfg = qwen4.clone();
        cfg.yarn_cfg = "4".to_string();
        let cfg_scenario = |ctx: &str, yarn: Option<&str>| {
            let mut values: Vec<(&'static str, Option<&str>)> =
                ctx_keys.iter().map(|key| (*key, None)).collect();
            values.push(("HALOGEN_CTX", Some(ctx)));
            values.push(("HALOGEN_ROPE_YARN", yarn));
            let _scope = EnvScope::apply(&values);
            Engine::derive(&cfg).is_ok()
        };
        assert!(!cfg_scenario("262144", Some("2"))); // factor != config's
        assert!(!cfg_scenario("2097152", Some("4"))); // past served under its own YaRN
        assert!(cfg_scenario("262144", None)); // within served: accepted
    }

    #[test]
    fn derive_survives_degenerate_probe_output_and_non_numeric_max_tok() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        // A probe reporting native 0 must not panic in the ladder's
        // `$((CAP / NATIVE))` analogue (bash would die on the division by
        // zero; the port refuses with the bare-cap factors instead).
        let degenerate = CtxInfo {
            native: 0,
            served: 262144,
            cap: 1048576,
            yarn_cfg: "0".to_string(),
            yarn_opt: "4".to_string(),
        };
        let _scope = EnvScope::apply(&[
            ("HALOGEN_CTX", Some("524288")),
            ("HALOGEN_ROPE_YARN", None),
            ("HALOGEN_MAX_TOK", None),
        ]);
        assert!(Engine::derive(&degenerate).is_err());
        // A non-numeric HALOGEN_MAX_TOK: bash's `[ -gt ]` errors evaluate
        // false, so neither the cap note nor the ctx clamp fires and the RAW
        // value is forwarded (no silent 16384 rewrite).
        let _scope = EnvScope::apply(&[
            ("HALOGEN_CTX", Some("524288")),
            ("HALOGEN_ROPE_YARN", Some("2")),
            ("HALOGEN_MAX_TOK", Some("huge")),
        ]);
        let engine = Engine::derive(&CtxInfo::default()).expect("gate passes with YaRN set");
        assert_eq!(engine.max_tok, "huge");
        // An EMPTY HALOGEN_MAX_TOK takes the `:-` default like every other
        // wrapper-backed variable (bash `${HALOGEN_MAX_TOK:-32768}`). The
        // ctx/YaRN keys are cleared so no cap branch interferes.
        let _scope = EnvScope::apply(&[
            ("HALOGEN_MAX_TOK", Some("")),
            ("HALOGEN_CTX", None),
            ("HALOGEN_ROPE_YARN", None),
        ]);
        let engine = Engine::derive(&CtxInfo::default()).expect("gate passes");
        assert_eq!(engine.max_tok, "32768");
    }

    #[test]
    fn conc_mode_gate_wordings_and_codes() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let conc_keys = [
            "HALOGEN_CONC_MODE",
            "HALOGEN_HT_TG_DEC",
            "HALOGEN_TICK_TG",
            "HALOGEN_MTP",
            "HALOGEN_IMAGE_GEOM",
        ];
        let run = |setting: Option<&str>, extra: &[(&'static str, Option<&str>)], ckpt: &str| {
            let mut values: Vec<(&'static str, Option<&str>)> =
                conc_keys.iter().map(|k| (*k, None)).collect();
            values.push(("HALOGEN_CONC_MODE", setting));
            values.extend_from_slice(extra);
            let _scope = EnvScope::apply(&values);
            conc_mode_check(ckpt).map(|()| env::var("HALOGEN_CONC_MODE").unwrap_or_default())
        };
        // A bad setting: exit 1, nothing exported.
        assert_eq!(run(Some("bogus"), &[], "/m/x.hgn"), Err(1));
        // The combination refusals: exit 2.
        assert_eq!(
            run(Some("1"), &[("HALOGEN_HT_TG_DEC", Some("2"))], "/m/x.hgn"),
            Err(2)
        );
        assert_eq!(
            run(Some("1"), &[("HALOGEN_TICK_TG", Some("0"))], "/m/x.hgn"),
            Err(2)
        );
        assert_eq!(
            run(Some("1"), &[("HALOGEN_MTP", Some("0"))], "/m/x.hgn"),
            Err(2)
        );
        // A GGUF checkpoint under an explicit 1: the file refusal, exit 2.
        assert_eq!(run(Some("1"), &[], "/m/x.gguf"), Err(2));
        assert_eq!(run(Some("1"), &[], "/m/qwen38-flash-next-w4b.hgn"), Err(2));
        // Explicit 0 passes through untouched.
        assert_eq!(run(Some("0"), &[], "/m/x.gguf"), Ok("0".to_string()));
        // Unset auto-decides: the clean flash shape turns the mode ON (1).
        assert_eq!(
            run(None, &[], "/m/qwen38-flash-next-v2.hgn"),
            Ok("1".to_string())
        );
        // …and each reason turns it off with the exported 0.
        assert_eq!(
            run(None, &[("HALOGEN_MTP", Some("0x"))], "/m/x.hgn"),
            Ok("0".to_string())
        );
        assert_eq!(run(None, &[], "/m/x.gguf"), Ok("0".to_string()));
        assert_eq!(
            run(None, &[("HALOGEN_IMAGE_GEOM", Some("dense27"))], "/m/x.hgn"),
            Ok("0".to_string())
        );
        // The decision function itself (pure, no export) — under a scope
        // clearing the drafting overrides so ambient values cannot leak in.
        let _scope = EnvScope::apply(&[
            ("HALOGEN_HT_TG_DEC", None),
            ("HALOGEN_TICK_TG", None),
            ("HALOGEN_MTP", None),
        ]);
        assert_eq!(
            conc_auto_decision("/m/x.gguf", "flash_next"),
            (
                "x.gguf is not in this server's current format".to_string(),
                "0"
            )
        );
        assert_eq!(
            conc_auto_decision("/m/x.hgn", "dense27"),
            (
                "the mode has not been measured on this model (the dense27 engine)".to_string(),
                "0"
            )
        );
        assert_eq!(
            conc_auto_decision("/m/x.hgn", "qwen4a3"),
            (String::new(), "1")
        );
    }

    #[test]
    fn default_checkpoint_follows_the_extended_chain() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let root = scratch_dir("default-ckpt");
        let dir = root.display().to_string();
        let touch = |name: &str| {
            fs::write(root.join(name), b"x").expect("touch");
        };
        let pick = |download: Option<&str>| {
            let _scope = EnvScope::apply(&[("HALOGEN_DOWNLOAD", download)]);
            default_checkpoint(&dir)
        };
        // Empty volume → v2.
        assert_eq!(pick(None), format!("{dir}/qwen38-flash-next-v2.hgn"));
        // The legacy w4b beats the newer candidates.
        touch("qwen38-flash-next-w4b.hgn");
        assert_eq!(pick(None), format!("{dir}/qwen38-flash-next-w4b.hgn"));
        fs::remove_file(root.join("qwen38-flash-next-w4b.hgn")).expect("rm");
        // ht43 next.
        touch("qwen38-flash-next-ht43.hgn");
        assert_eq!(pick(None), format!("{dir}/qwen38-flash-next-ht43.hgn"));
        fs::remove_file(root.join("qwen38-flash-next-ht43.hgn")).expect("rm");
        // The 27B file, then its DOWNLOAD pattern.
        touch("qwen38-27b-ht4.hgn");
        assert_eq!(pick(None), format!("{dir}/qwen38-27b-ht4.hgn"));
        fs::remove_file(root.join("qwen38-27b-ht4.hgn")).expect("rm");
        assert_eq!(
            pick(Some("peonist-ai/halogen-qwen3.8-27b-ht4")),
            format!("{dir}/qwen38-27b-ht4.hgn")
        );
        // The qwen4 file, then its DOWNLOAD pattern (qwen4 patterns lose to
        // the 27B ones above: the chain order is w4b, ht43, 27b, qwen4).
        fs::remove_file(root.join("qwen38-27b-ht4.hgn")).ok();
        touch("qwen4-35b-a3b-ht4.hgn");
        assert_eq!(pick(None), format!("{dir}/qwen4-35b-a3b-ht4.hgn"));
        fs::remove_file(root.join("qwen4-35b-a3b-ht4.hgn")).expect("rm");
        assert_eq!(
            pick(Some("peonist-ai/halogen-qwen4-35b-a3b-ht4")),
            format!("{dir}/qwen4-35b-a3b-ht4.hgn")
        );
        // v2 wins over everything when present.
        touch("qwen38-flash-next-v2.hgn");
        touch("qwen38-27b-ht4.hgn");
        assert_eq!(
            pick(Some("anything27b")),
            format!("{dir}/qwen38-flash-next-v2.hgn")
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn kv_rates_are_per_geometry_with_the_kv8_halving() {
        assert_eq!(
            kv_rates("dense27", false),
            KvRates {
                pp: 74816,
                rows: 69632,
                slot_bytes: 160781653
            }
        );
        assert_eq!(
            kv_rates("dense27", true),
            KvRates {
                pp: 41360,
                rows: 36176,
                slot_bytes: 160781653
            }
        );
        assert_eq!(
            kv_rates("qwen4a3", false),
            KvRates {
                pp: 25280,
                rows: 22528,
                slot_bytes: 67108864
            }
        );
        assert_eq!(
            kv_rates("qwen4a3", true),
            KvRates {
                pp: 14456,
                rows: 11704,
                slot_bytes: 67108864
            }
        );
        assert_eq!(
            kv_rates("flash_next", false),
            KvRates {
                pp: 29500,
                rows: 26624,
                slot_bytes: 120586240
            }
        );
        assert_eq!(
            kv_rates("flash_next", true),
            KvRates {
                pp: 16712,
                rows: 13832,
                slot_bytes: 120586240
            }
        );
        // The unknown geometry falls to the flash table (bash's else arm).
        assert_eq!(kv_rates("weird", false), kv_rates("flash_next", false));
    }

    #[test]
    fn cache_gib_tracks_the_selected_geometry() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let keys = [
            "HALOGEN_PROMPT_CACHE",
            "HALOGEN_CACHE_INPLACE",
            "HALOGEN_CACHE_FILE",
            "HALOGEN_CACHE_ENTRIES",
            "HALOGEN_CACHE_BRANCHES",
            "HALOGEN_CACHE_SNAP3",
            "HALOGEN_CACHE_FULL",
            "HALOGEN_CACHE_REPLY",
            "HALOGEN_KV8",
        ];
        let _scope = EnvScope::apply(&keys.iter().map(|k| (*k, None)).collect::<Vec<_>>());
        // flash_next reproduces the 0.20.5 figure: 28 entries × 115 MiB.
        assert_eq!(cache_gib_for("flash_next", "4", "262144"), "3.1");
        // qwen4a3: 28 × 64 MiB = 1.75 GiB.
        assert_eq!(cache_gib_for("qwen4a3", "4", "262144"), "1.8");
        // dense27: 28 × 160781653 B ≈ 4.19 GiB.
        assert_eq!(cache_gib_for("dense27", "4", "262144"), "4.2");
        // The non-inplace leg uses the geometry's row count: ctx × rows / GiB
        // (262144 × 22528 / 2³⁰ = 5.5 exactly for qwen4a3).
        let _scope2 = EnvScope::apply(&[("HALOGEN_CACHE_INPLACE", Some("0"))]);
        assert_eq!(cache_gib_for("qwen4a3", "4", "262144"), "5.5");
    }

    #[test]
    fn tuning_plan_copy_unsets_when_the_qwen4a3_plan_is_absent() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let baked = format!("{REF_ROOT}/opt/halogen/flash-tune.plan");
        // The environment pointing elsewhere is a no-op.
        let _scope = EnvScope::apply(&[("HALOGEN_MATMUL_TUNING_FILE", Some("/some/other.plan"))]);
        tuning_plan_copy("qwen4a3");
        assert_eq!(
            env::var("HALOGEN_MATMUL_TUNING_FILE").unwrap(),
            "/some/other.plan"
        );
        // The baked value under a qwen4a3 selection: the package ships no
        // qwen4a3-tune.plan, so the variable is unset outright (O46).
        let _scope = EnvScope::apply(&[("HALOGEN_MATMUL_TUNING_FILE", Some(&baked))]);
        tuning_plan_copy("qwen4a3");
        assert!(env::var("HALOGEN_MATMUL_TUNING_FILE").is_err());
    }

    #[test]
    fn tokenizer_family_cross_check_refuses_the_mismatches() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        let root = scratch_dir("tokenizer-family");
        let tok = root.join("tokenizer");
        fs::create_dir_all(&tok).expect("tok dir");
        fs::write(tok.join("tokenizer.json"), "{}").expect("tok json");
        let ckpt = root.join("ck.hgn");
        fs::write(&ckpt, b"x").expect("ckpt");
        let check = |template: Option<&str>, geom: &str| {
            if let Some(template) = template {
                fs::write(tok.join("chat_template.jinja"), template).expect("template");
            } else {
                fs::remove_file(tok.join("chat_template.jinja")).ok();
            }
            let _scope = EnvScope::apply(&[
                (
                    "HALOGEN_TOKENIZER",
                    Some(tok.display().to_string().as_str()),
                ),
                ("HALOGEN_CHAT_TEMPLATE", None),
                ("HALOGEN_IMAGE_GEOM", Some(geom)),
            ]);
            need_tokenizer(&ckpt.display().to_string()).is_ok()
        };
        // Qwen4 template + qwen4a3 geometry: the NOTE leg (no gen config)
        // passes with the note on stdout.
        assert!(check(Some("{{ <|im_start|>tool }}"), "qwen4a3"));
        // Qwen3 template + qwen4a3 geometry: refused.
        assert!(!check(Some("<tool_response>"), "qwen4a3"));
        // Qwen4 template + any other geometry: refused.
        assert!(!check(Some("{{ <|im_start|>tool }}"), "flash_next"));
        // Qwen3 (or no marker) template + flash_next: fine.
        assert!(check(Some("<tool_response>"), "flash_next"));
        assert!(check(None, "qwen4a3"));
        // An explicit HALOGEN_CHAT_TEMPLATE disables the check.
        let _scope = EnvScope::apply(&[
            (
                "HALOGEN_TOKENIZER",
                Some(tok.display().to_string().as_str()),
            ),
            ("HALOGEN_CHAT_TEMPLATE", Some("manual")),
            ("HALOGEN_IMAGE_GEOM", Some("flash_next")),
        ]);
        fs::write(tok.join("chat_template.jinja"), "{{ <|im_start|>tool }}").expect("template");
        assert!(need_tokenizer(&ckpt.display().to_string()).is_ok());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn the_0_22_3_constants_match_the_installed_artifacts() {
        // The usage line, verbatim from the installed entrypoint (line 2598).
        assert_eq!(
            GENERAL_USAGE,
            "usage: entrypoint.sh [all|engine|api|halogen COMMAND ...|bench|sweep|convert IN.gguf OUT.hgn|inspect|verify|ppl|niah [FILE] ...|head SUBCOMMAND ...|profile count ...|front-door]"
        );
        assert_eq!(IMAGE_VERSION, "0.22.3");
        // The retirements and the convert usage are unchanged from 0.20.5.
        assert!(NPU_RETIRED.starts_with("halogen: there is no npu mode any more:"));
        assert!(CONVERT_USAGE.starts_with("usage: entrypoint.sh convert IN.gguf OUT.hgn\n"));
        // The only v0.22.3 FE_ONLY addition.
        assert!(FE_ONLY_FLAGS.contains(&"HALOGEN_RECORD_IDS"));
        // The wrapper's new engine-membership default.
        assert!(WRAPPER_DEFAULTS
            .iter()
            .any(|(key, value)| *key == "HALOGEN_IMAGE_ENGINES" && *value == "flash_next qwen4a3"));
        // The kit binary the front door execs is indeed absent from the
        // vendored package (the deferral's premise).
        assert!(!Path::new(REF_ROOT).join("opt/halogen/bin/halogen").exists());
        // The verb interpolations.
        assert_eq!(verb_suffix(""), "");
        assert_eq!(verb_suffix("dump"), " dump");
    }
}
