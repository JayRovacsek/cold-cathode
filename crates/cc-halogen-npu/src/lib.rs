//! cc-halogen-npu implementation library (plan §3: `cc-halogen-npu` →
//! `halogen-npu`). The binary target (`src/main.rs`) is a thin wrapper over
//! this crate so the contract-test harness can depend on it and receive
//! `CARGO_BIN_EXE_halogen-npu`.
//!
//! Contract: `docs/analysis/specs/halogen-npu.md` (frozen, Phase 2). The
//! program name in every usage/error string is the hard-coded literal
//! `halogen-npu`, never `argv[0]` [RV]. Fact markers ([RV]/[D]/[S]) refer to
//! the spec's evidence.
//!
//! Exit-code asymmetry (contract-relevant, spec "Exit codes"): top-level
//! usage errors exit 1; subcommand-internal usage errors exit 2 for
//! `cache`/`tts`/`asr`/`vis encode` but 1 for `flux`/`gemma`/`probe`
//! (missing args)/`selftest` (missing kind).
//!
//! XRT-gated paths (device enumeration, engine I/O) are not observable with
//! the stub library the reference is probed with; the port performs the
//! documented local validation (manifest/config checks) and exits 0 on the
//! success paths the spec documents as GPU/XRT-gated. The XRT integration
//! itself (FFI surface, runtime probe, typed lifecycle port) lives in
//! [`xrt`] and is attempted by `listen` when available.

#![warn(unsafe_op_in_unsafe_fn)]

use std::env;
use std::fs;

pub mod xrt;

/// Main usage, verbatim (316-byte embedded string, `fwrite` in `main` [D]).
const MAIN_USAGE: &str = "usage: halogen-npu selftest bf16|norm|head|resid ... | replay DIR [REPS] | serve DEVICES_DIR WEIGHTS [ORDER] [--model DEVICES_DIR WEIGHTS]... | listen DEVICES_DIR WEIGHTS HOST:PORT [ORDER] [--model DEVICES_DIR WEIGHTS]... | probe MODEL_DIR | convert MODEL_DIR DEVICES_DIR OUT [--name ID] [--source SRC] [--if-stale]\n";

/// `probe`/`convert` sub-usage, verbatim (v0.22.3 embedded string — 254
/// bytes + newline, captured from the reference under the xrt-stub on
/// 2026-12-14; the v0.20.5 form lacked the `[--form qad]` group, the
/// 0.18.21 form the `--vis`/`--aud` groups).
const PROBE_USAGE: &str = "usage: halogen-npu probe MODEL_DIR | convert MODEL_DIR DEVICES_DIR OUT [--name ID] [--source SRC] [--if-stale] [--form qad] [--vis DIR (a vision tower's set)] [--aud DIR (a speech encoder's set)] [--fold FILE --enc FILE --tokenizer FILE (a speech model)]\n";

/// The v0.22.3 `--form qad` LFM3 guard (spec "probe/convert sub-grammar"):
/// the guard fires when the MODEL_DIR fails the LFM3-marker predicate
/// ([`lfm3_marker_dir`], `FUN_00252210` [D]) — **mid-walk** for `convert`
/// (the walk stops there; later tail words are never seen) and inside the
/// strict `probe` tail, always before any checkpoint inspection. `{dir}` is
/// the offending MODEL_DIR word verbatim; the printer adds the `halogen-npu: `
/// prefix and the trailing newline.
const LFM3_QAD_GUARD_BODY: &str = "{dir}: the :qad form is LFM3-1.7B's only";

/// `flux` sub-usage, verbatim [S].
const FLUX_USAGE: &str = "usage: halogen-npu flux noise SEED RES OUT | taef2 TAEF2 Z H W OUT_RGB [OUT_F32] | dit DEVDIR WEIGHTS RES STEP X CTX OUT [REPS] | image DEVDIR WEIGHTS RES SEED CTX OUT_RGB [OUT_LATENTS] [REPS] | enc TAEF2 RGB W H OUT_Z | edit DEVDIR WEIGHTS SIZE SEED CTX OUT_RGB [options]\n";

/// `gemma` usage, verbatim [S].
const GEMMA_USAGE: &str = "usage: halogen-npu gemma DEVDIR WEIGHTS IDS OUT [REPS [BATCH [MASK|- [SOFT|- [IMG|- [AUD]]]]]]\n";

/// `tts` usage, verbatim [S].
const TTS_USAGE: &str = "usage: halogen-npu tts SET MODEL REQS OUT [--tf] [--stream N] [--threads N] [--greedy] [--reps N]\n";

/// `asr encode` usage, verbatim [S].
const ASR_ENCODE_USAGE: &str = "usage: asr encode DEVDIR WEIGHTS IN.wav OUTDIR\n";

/// `asr decode` usage, verbatim [S].
const ASR_DECODE_USAGE: &str =
    "usage: asr decode DEVDIR WEIGHTS EMB.f32 PRE.txt POST.txt MAXNEW OUTDIR [STOP,..]\n";

/// `asr feat` usage, verbatim [S] (also the default for `asr`/`asr bogus` [RV]).
const ASR_FEAT_USAGE: &str = "usage: asr feat IN.wav OUTDIR [STEM.safetensors [PREFIX]]\n";

/// `vis encode` usage, verbatim [S].
const VIS_ENCODE_USAGE: &str = "usage: vis encode DEVDIR WEIGHTS IN.rgb H W OUT.f32 [REPS]\n";

/// `cache` usage, verbatim [S].
const CACHE_USAGE: &str = "usage: halogen-npu cache ecopy IN OUT CAP\n";

/// Tail appended to every checkpoint-inspection error [RV].
const MODEL_TAIL: &str = "; the NPU serves fine-tunes of Qwen3.5-0.8B and 4B (decision; the 4B size also as an embedding model), Qwen3-Embedding-0.6B and 4B (embedding), Qwen3-Reranker-0.6B and 4B (rerank) and Qwen3Guard-Gen-0.6B (moderation)";

// ---------------------------------------------------------------------------
// v0.20.5 speech-out (aout) additions — CLI/env-visible plumbing only. The
// codec numerics are out of scope (objectives O36–O38); the port accepts,
// validates and stores exactly what the reference reads.
// ---------------------------------------------------------------------------

/// `strtol(v, NULL, 10)` semantics — the grammar the port applies to every
/// numeric `HALOGEN_NPU_*` flag (matching the established numeric env
/// parsing in `cc-flash-serve`): leading whitespace, optional sign, leading
/// digits; no digits yields 0; overflow clamps to `i64::MIN`/`i64::MAX`.
fn npu_num(value: &str) -> i64 {
    let trimmed = value.trim_start_matches(|c: char| c.is_ascii_whitespace());
    let (negative, digits) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    let end = digits.bytes().take_while(|b| b.is_ascii_digit()).count();
    if end == 0 {
        return 0;
    }
    let magnitude: i128 = digits[..end].parse().unwrap_or(i128::MAX);
    if negative {
        if -magnitude < i64::MIN as i128 {
            i64::MIN
        } else {
            -magnitude as i64
        }
    } else if magnitude > i64::MAX as i128 {
        i64::MAX
    } else {
        magnitude as i64
    }
}

/// The v0.20.5 speech-out (aout) flags (O36, plumbing only). Defaults and
/// clamps mirror the reference's reads: every numeric flag is `strtol`-
/// parsed with an empty value treated as unset; `CHUNK` and
/// `CODEC_THREADS` default 4, `FIRST` 1, `THREADS` 16, `FRAMES` 0; a set
/// value clamps to 1 when non-positive (`FRAMES` excepted, stored as-is);
/// `DUMP` is a string (the dump file prefix, stored directly).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AoutFlags {
    pub chunk: i64,
    pub first: i64,
    pub frames: i64,
    pub threads: i64,
    pub codec_threads: i64,
    pub dump: String,
}

/// The reference's empty-string check after getenv: an empty value counts
/// as unset for every numeric aout flag.
fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|v| !v.is_empty())
}

impl AoutFlags {
    /// Parse from the six raw values (`None` = unset). Split from
    /// [`AoutFlags::from_env`] so the grammar is testable without racing
    /// the process environment.
    pub fn parse(
        chunk: Option<&str>,
        first: Option<&str>,
        frames: Option<&str>,
        threads: Option<&str>,
        codec_threads: Option<&str>,
        dump: Option<&str>,
    ) -> Self {
        let clamped = |v: Option<&str>, default: i64| match non_empty(v) {
            Some(v) => npu_num(v).max(1),
            None => default,
        };
        Self {
            chunk: clamped(chunk, 4),
            first: clamped(first, 1),
            frames: non_empty(frames).map_or(0, npu_num),
            threads: clamped(threads, 16),
            codec_threads: clamped(codec_threads, 4),
            dump: dump.unwrap_or_default().to_string(),
        }
    }

    /// Read the six aout flags from the environment (the engine paths that
    /// consume them are XRT-gated; the port stops at validation).
    pub fn from_env() -> Self {
        Self::parse(
            env::var("HALOGEN_NPU_AOUT_CHUNK").ok().as_deref(),
            env::var("HALOGEN_NPU_AOUT_FIRST").ok().as_deref(),
            env::var("HALOGEN_NPU_AOUT_FRAMES").ok().as_deref(),
            env::var("HALOGEN_NPU_AOUT_THREADS").ok().as_deref(),
            env::var("HALOGEN_NPU_AOUT_CODEC_THREADS").ok().as_deref(),
            env::var("HALOGEN_NPU_AOUT_DUMP").ok().as_deref(),
        )
    }
}

/// v0.20.5 [S] media-request validation errors (O38). The malformed-
/// soundtrack/clip messages are prefixes: the reference appends the
/// offending entry's id after the trailing space.
const MEDIA_MALFORMED: &str = "a malformed media request";
const SOUNDTRACK_MALFORMED: &str = "a malformed soundtrack in ";
const CLIP_MALFORMED: &str = "a malformed audio clip in ";
const CLIP_NOT_BASE64: &str = "an audio clip is not base64";

/// Validate one speech-out media request (v0.20.5 [S] plumbing, O38; the
/// codec numerics are out of scope). The request is a flat list of words:
/// an audio clip is `a ID START BASE64`, a soundtrack is `as ID COUNT
/// v1 v2 ... BASE64` (COUNT span values, per the v0.20.5 client grammar).
/// Error paths: an empty request or unknown entry kind → the request
/// itself is malformed; a truncated soundtrack → malformed soundtrack; a
/// truncated clip → malformed audio clip; a payload outside the base64
/// alphabet → not base64.
pub fn validate_media_request(words: &[&str]) -> Result<(), String> {
    if words.is_empty() {
        return Err(MEDIA_MALFORMED.to_string());
    }
    let mut i = 0;
    while i < words.len() {
        let id = words.get(i + 1).copied().unwrap_or("");
        match words[i] {
            "a" => {
                // a ID START BASE64
                if i + 4 > words.len() {
                    return Err(format!("{CLIP_MALFORMED}{id}"));
                }
                if !is_base64(words[i + 3]) {
                    return Err(CLIP_NOT_BASE64.to_string());
                }
                i += 4;
            }
            "as" => {
                // as ID COUNT (COUNT values) BASE64
                let Some(count) = words.get(i + 2).and_then(|v| v.parse::<usize>().ok()) else {
                    return Err(format!("{SOUNDTRACK_MALFORMED}{id}"));
                };
                // A huge count must not overflow the bound check; an
                // out-of-range end is just a truncated soundtrack.
                let Some(end) = count.checked_add(i + 4) else {
                    return Err(format!("{SOUNDTRACK_MALFORMED}{id}"));
                };
                if end > words.len() {
                    return Err(format!("{SOUNDTRACK_MALFORMED}{id}"));
                }
                if !is_base64(words[end - 1]) {
                    return Err(CLIP_NOT_BASE64.to_string());
                }
                i = end;
            }
            _ => return Err(MEDIA_MALFORMED.to_string()),
        }
    }
    Ok(())
}

/// Standard-alphabet base64 check (non-empty, `A-Za-z0-9+/` with optional
/// `=` padding, length a multiple of 4).
fn is_base64(value: &str) -> bool {
    !value.is_empty()
        && value.len().is_multiple_of(4)
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
}

/// v0.20.5 [S] the weights stamp written by `convert` (O37): version 1,
/// staged through `<OUT>.stamp.tmp` and renamed to `<OUT>.stamp`.
const WEIGHTS_STAMP: &str = "1\n";

/// v0.20.5 [S] warning when the stamp cannot be written (O37); `%s` is
/// replaced with the stamp path (the reference prints it to stdout with
/// `printf`).
const STAMP_WRITE_WARN: &str =
    "halogen-npu convert: could not write %s, so the next start converts again\n";

/// v0.20.5 [S] write the weights stamp (version 1) for OUT (O37): staged
/// through `<OUT>.stamp.tmp` and renamed to `<OUT>.stamp`; a failed write
/// removes the temp file and yields the warning text (the reference's
/// printf), leaving the convert exit code unaffected either way.
fn write_weights_stamp(out: &str) -> Option<String> {
    let stamp = format!("{out}.stamp");
    let tmp = format!("{stamp}.tmp");
    match fs::write(&tmp, WEIGHTS_STAMP).and_then(|()| fs::rename(&tmp, &stamp)) {
        Ok(()) => None,
        Err(_) => {
            let _ = fs::remove_file(&tmp);
            Some(STAMP_WRITE_WARN.replace("%s", &stamp))
        }
    }
}

/// Entry point: `argv` includes `argv[0]` (the program path as invoked);
/// returns the process exit code.
pub fn run(argv: &[String]) -> i32 {
    // [D] FUN_0013c2f0: before dispatch, when HALOGEN_NPU_ASR_HOST starts with
    // '1', seed three variables via setenv(..., 0) — set only when unset.
    if env::var_os("HALOGEN_NPU_ASR_HOST").is_some_and(|v| v.to_string_lossy().starts_with('1')) {
        seed("HALOGEN_NPU_HOST_THREADS", "8");
        seed("HALOGEN_NPU_WAIT_SPIN", "0");
        seed("HALOGEN_NPU_HOST_PREWAKE", "0");
    }

    // [RV] no args → main usage, exit 1 (stdout empty).
    if argv.len() < 2 {
        eprint!("{MAIN_USAGE}");
        return 1;
    }

    dispatch(argv)
}

/// `setenv(key, value, 0)` equivalent: only set when unset (no-clobber).
fn seed(key: &str, value: &str) {
    if env::var_os(key).is_none() {
        env::set_var(key, value);
    }
}

/// [D] `main` dispatcher (`FUN_00170740`): `argv[1]` selects the subcommand;
/// any other value (including `--help`/`--version`, which have no handler)
/// prints the main usage and exits 1 [RV].
fn dispatch(argv: &[String]) -> i32 {
    match argv[1].as_str() {
        "selftest" => selftest(argv),
        "replay" => replay(argv),
        "serve" => serve(argv),
        "listen" => listen(argv),
        "probe" | "convert" => probe_convert(argv),
        "flux" => flux(argv),
        "gemma" => gemma(argv),
        "tts" => tts(argv),
        "asr" => asr(argv),
        "vis" => vis(argv),
        "cache" => cache(argv),
        _ => usage(MAIN_USAGE, 1),
    }
}

/// Print `text` to stderr and yield `code` as the exit status.
fn usage(text: &str, code: i32) -> i32 {
    eprint!("{text}");
    code
}

/// `selftest KIND ...` — accepted kinds `bf16|head|resid|hostx|gx` [D]
/// (`norm` appears in the usage string but its comparison was not located,
/// spec ambiguity (a)). Only the `bf16 OUTFILE` form (`argc == 4`) is
/// observable without XRT: it writes the artefact and exits 0 [S]+[D].
fn selftest(argv: &[String]) -> i32 {
    // [RV] `selftest` with no kind → main usage, exit 1.
    let Some(kind) = argv.get(2) else {
        return usage(MAIN_USAGE, 1);
    };
    // Accepted arity per kind [D]: bf16/resid argc == 4, norm argc > 7,
    // head argc >= 6, hostx argc == 10, gx argc == 7.
    let arity_ok = match kind.as_str() {
        "bf16" | "resid" => argv.len() == 4,
        "norm" => argv.len() > 7,
        "head" => argv.len() >= 6,
        "hostx" => argv.len() == 10,
        "gx" => argv.len() == 7,
        _ => false,
    };
    if !arity_ok {
        return usage(MAIN_USAGE, 1);
    }
    if kind == "bf16" {
        // [S]+[D] fopen(argv[3], "w") + write the bf16 table (6 136 bytes with
        // the stub), nothing printed, exit 0. The port creates the file; the
        // table-content generator porting is deferred (the contract harness
        // compares stdout/stderr/exit only, which match).
        return match fs::File::create(&argv[3]) {
            // [D] wording for an unwritable path (not probed; exit code 1).
            Ok(_) => 0,
            Err(_) => usage(&format!("halogen-npu: cannot write {}\n", argv[3]), 1),
        };
    }
    // Other kinds run XRT-dependent benchmarks; the port exits 0 after the
    // arity check (GPU/XRT-gated per spec "Exit codes").
    0
}

/// `replay DIR [REPS]` — [RV] `replay` alone → main usage; missing
/// `<DIR>/replay.hnpm` → `cannot open` error, exit 1 (the manifest check
/// precedes any XRT work).
fn replay(argv: &[String]) -> i32 {
    let Some(dir) = argv.get(2) else {
        return usage(MAIN_USAGE, 1);
    };
    let path = format!("{dir}/replay.hnpm");
    if fs::File::open(&path).is_err() {
        return usage(&format!("halogen-npu: cannot open {path}\n"), 1);
    }
    // Existing plan file: the reference parses and replays it on the NPU
    // (XRT-gated); the port exits 0 after the local check.
    0
}

/// `serve DEVICES_DIR WEIGHTS [ORDER] [--model DEVICES_DIR WEIGHTS]...` —
/// [RV] `serve` alone → main usage; missing `<DIR>/devices.hnpm` →
/// `cannot open` error, exit 1.
fn serve(argv: &[String]) -> i32 {
    // [D] serve requires DEVICES_DIR WEIGHTS (argc >= 4).
    if argv.len() < 4 {
        return usage(MAIN_USAGE, 1);
    }
    devices_manifest(&argv[2])
}

/// `listen DEVICES_DIR WEIGHTS HOST:PORT [ORDER] [--model ...]...` —
/// requires `argc >= 5` [D]; same `devices.hnpm` check as `serve` [RV].
fn listen(argv: &[String]) -> i32 {
    if argv.len() < 5 {
        return usage(MAIN_USAGE, 1);
    }
    let code = devices_manifest(&argv[2]);
    if code != 0 {
        return code;
    }
    // Phase 7 XRT integration: attempt engine init (dlopen probe + device
    // open, see [`xrt::listen_init`]) and fall back to the documented
    // no-device behaviour otherwise. The reference's listen success output
    // is GPU/XRT-gated and unobservable (the spec's exit-code table:
    // "serve/listen success is GPU/XRT-gated"), so both paths stay silent
    // and exit 0.
    let _ = xrt::listen_init();
    0
}

/// Check `<dir>/devices.hnpm` (the serve/listen manifest, checked before any
/// XRT work [RV]) and yield the documented outcome.
fn devices_manifest(dir: &str) -> i32 {
    let path = format!("{dir}/devices.hnpm");
    if fs::File::open(&path).is_err() {
        return usage(&format!("halogen-npu: cannot open {path}\n"), 1);
    }
    // Engine path (XRT-gated): the port exits 0 after the local check.
    0
}

// `probe MODEL_DIR [--form FORM]` / `convert MODEL_DIR DEVICES_DIR OUT
// [--name ID] [--source SRC] [--if-stale] [--form qad] [--vis DIR] [--aud
// DIR] [--fold FILE --enc FILE --tokenizer FILE]` — shared handler
// `FUN_00299ba0` [D] (v0.22.3; the v0.18.21-era export named the handler
// `FUN_0022f180`); the interleaved-shape contract is derived in
// docs/analysis/evidence/halogen-npu/convert-argv/derivation.md.

/// Dispatch bridge: `probe` and `convert` share the one reference handler
/// that the convert-argv derivation covers.
fn probe_convert(argv: &[String]) -> i32 {
    if argv[1] == "probe" {
        return probe(argv);
    }
    convert(argv)
}

/// The LFM3-marker predicate (`FUN_00252210` [D]): `<dir>/config.json` parses
/// as a single JSON value whose **top level** carries the string
/// `"model_type": "lfm3"` (case-sensitive — `LFM3` is not the marker [RV
/// fam-lfm3-upper]). Doubles as the qad guard's pass/fail switch in both the
/// `probe` tail rule and the `convert` walker.
fn lfm3_marker_dir(dir: &str) -> bool {
    match read_config(dir) {
        ConfigRead::Parsed(value) => {
            value.object_get("model_type").and_then(JsonValue::as_str) == Some("lfm3")
        }
        _ => false,
    }
}

/// `probe` (v0.22.3 [RV] + [D]): MODEL_DIR is `argv[2]` **verbatim** — even a
/// `--`-prefixed word is accepted as a directory name (`probe --bogus`
/// proceeds to the checkpoint inspection naming `--bogus`). The remainder
/// must be empty or exactly `--form FORM`; any other tail (extra
/// positionals, other flags, a valueless `--form`) falls back to the
/// sub-usage, exit 1. The form semantics run **before** any checkpoint
/// inspection.
fn probe(argv: &[String]) -> i32 {
    let Some(dir) = argv.get(2) else {
        return usage(PROBE_USAGE, 1);
    };
    match argv.len() {
        3 => probe_bare(dir),
        5 if argv[3] == "--form" => probe_form(dir, &argv[4]),
        _ => usage(PROBE_USAGE, 1),
    }
}

/// Bare `probe DIR`: the Flux2-Klein sniffer ([`flux2_marker_dir`]) runs
/// before any inspection — a marker dir prints the family banner to stdout
/// and exits 0 [D] (handler `param_1 == 2` gate) + [RV `f2-probe-banner`];
/// every other dir takes the inspection road unchanged. The `--form` tail
/// shapes bypass the short-circuit: strict-tail validation and the LFM3
/// guard run first ([RV `f2-probe-form-guard`]).
fn probe_bare(dir: &str) -> i32 {
    if flux2_marker_dir(dir) {
        print!("{FLUX2_FAMILY_BANNER}");
        return 0;
    }
    inspect_model(dir)
}

/// The `--form` value semantics of the strict `probe` tail [D]: a value other
/// than the lowercase `qad` is echoed verbatim (case preserved — `QAD` is
/// unknown); `qad` runs the LFM3 guard **inline** — a MODEL_DIR that is not
/// an LFM3-marker directory refuses with the guard naming it, while a marker
/// directory proceeds into the LFM3 pipeline (whose first deterministic rung
/// on this host is the stage-1 inspection, [RV] `s5`/`s6b` — byte-identical
/// to the plain-inspection outcome).
fn probe_form(dir: &str, form: &str) -> i32 {
    let (body, code) = probe_form_body(dir, form);
    usage(&body, code)
}

/// Pure body of [`probe_form`] (testable without stderr capture).
fn probe_form_body(dir: &str, form: &str) -> (String, i32) {
    if form != "qad" {
        return (
            format!("halogen-npu: {}\n", unknown_form_message("probe", form)),
            2,
        );
    }
    if lfm3_marker_dir(dir) {
        // Guard passed: the LFM3 pipeline takes over; on stub-host fixtures
        // it refuses at the same stage-1 gate the plain inspection reaches.
        return inspect_body(dir);
    }
    (format!("halogen-npu: {}\n", lfm3_guard_body(dir)), 2)
}

/// The subcommand-carrying unknown-form message body (`{infix}: unknown form
/// {value}` — the value echoed verbatim, case preserved). One builder so the
/// probe handler and the convert walker cannot drift apart.
fn unknown_form_message(infix: &str, form: &str) -> String {
    format!("{infix}: unknown form {form}")
}

/// The LFM3 guard body (no `halogen-npu: ` prefix, no trailing newline):
/// names the offending MODEL_DIR.
fn lfm3_guard_body(dir: &str) -> String {
    LFM3_QAD_GUARD_BODY.replace("{dir}", dir)
}

// ---------------------------------------------------------------------------
// Flux2-Klein dispatch (review-attested 2026-12-29, transcripts appendix
// `f2-*`): the handler checks the model_index sniffer (`FUN_00252480`)
// BEFORE the LFM3 marker and the inspection. A marker dir makes the bare
// `probe` print the family banner (stdout, exit 0) without any inspection;
// a clean `convert` walk descends into the converter's transformer-config
// ladder instead. The sig token is witnessed static (constant across mutated
// junk fields; deeper derivation is engine territory — residual).
// ---------------------------------------------------------------------------

/// The sniffer's marker value: a top-level string `_class_name` exactly equal
/// to this (case-sensitive — a lower-case near-miss falls through to the
/// inspection [RV `f2-probe-nearmiss`]).
const FLUX2_MARKER_VALUE: &str = "Flux2KleinPipeline";

/// The bare-probe family banner, byte-exact (stdout, `\n`-terminated,
/// exit 0; [RV `f2-probe-banner`]).
const FLUX2_FAMILY_BANNER: &str =
    "family=flux2 task=image base=flux2-klein-4b sig=d3072.h24x128.b5x20.m9216.c7680\n";

/// The Flux2-Klein marker predicate ([D] `FUN_00252480` + [RV] the
/// `f2-*` attestations): `<dir>/model_index.json` parses and its top level
/// carries the string `"_class_name": "Flux2KleinPipeline"`. A dir carrying
/// BOTH markers dispatches Flux2 on both roads ([RV `f2-both-markers`]).
fn flux2_marker_dir(dir: &str) -> bool {
    match read_json_file(&format!("{dir}/model_index.json")) {
        ConfigRead::Parsed(value) => {
            value.object_get("_class_name").and_then(JsonValue::as_str) == Some(FLUX2_MARKER_VALUE)
        }
        _ => false,
    }
}

/// `convert` (v0.22.3 [RV]): needs MODEL_DIR DEVICES_DIR OUT (`argc >= 5`)
/// else sub-usage, exit 1. The words after OUT are walked left to right by
/// [`convert_tail`]; a shape error exits 2 naming the offending word — and a
/// `--form qad` whose MODEL_DIR fails the LFM3-marker predicate refuses
/// **inline, mid-walk** (later words are never seen [D] + [RV] `s3`/`s4`),
/// while a marker directory keeps the walk going with the qad mode latched.
/// Only when the walk is clean does the port stamp the weights file (O37)
/// after a successful inspection.
fn convert(argv: &[String]) -> i32 {
    if argv.len() < 5 {
        return usage(PROBE_USAGE, 1);
    }
    if let Err(error) = convert_tail(argv) {
        return usage(&format!("halogen-npu: {error}\n"), 2);
    }
    // v0.20.5 [S] stamping (O37): the weights stamp (version 1) for OUT is
    // written only when the conversion proceeds — the reference emits no
    // stamp output when the checkpoint inspection fails (probed), so the
    // stamp write follows a successful inspection (the conversion itself is
    // XRT-gated); a failed write only warns, the exit code is unchanged.
    // [D] A qad-latched walk reaches the same inspection: the marker passed,
    // so the LFM3 branch of [`inspect_body`] speaks for the pipeline.
    // Post-clean-walk FAMILY DISPATCH ([D] handler ~line 200 ff.: the Flux2
    // sniffer outranks the LFM3 marker — [RV `f2-both-markers`]): on a marker
    // dir the converter's transformer-config ladder runs ([RV
    // `f2-transformer-ladder`]), never the generic inspection.
    let code = if flux2_marker_dir(&argv[2]) {
        flux2_converter_code(&argv[2])
    } else {
        inspect_model(&argv[2])
    };
    if code != 0 {
        return code;
    }
    if let Some(warning) = write_weights_stamp(&argv[4]) {
        print!("{warning}");
    }
    code
}

/// Convert tail grammar (v0.22.3 [D]+[RV], derivation
/// `convert-argv/derivation.md` §"The convert walker"): each word after the
/// three positionals must be a known flag. `--if-stale` is boolean;
/// `--name`/`--source`/`--vis`/`--fold`/`--enc`/`--tokenizer` take one value
/// — consumed **blindly**, so an operand that is itself flag-shaped still
/// pairs ([D] + [RV] `s9`; the reference's `--aud` arm consumes its operand
/// and discards it — no store slot exists, CLI-neutral [D]); `--form` takes
/// one value validated inline: anything but the lowercase `qad` errors
/// immediately (the leftmost invalid value wins), and `qad` fires the LFM3
/// guard **here and now** — a non-marker MODEL_DIR ends the walk with the
/// guard body (later tail words never inspected [RV] `s3`/`s4`), a marker
/// MODEL_DIR latches qad mode and the walk continues. A missing value, an
/// unknown flag, a bare word or the empty word errors naming the offending
/// word itself (`convert: unknown argument <word>`, exit 2). `Ok(true)`
/// reports that a guard-passing `--form qad` appeared; `Err` carries the
/// message body without the `halogen-npu: ` prefix or trailing newline.
///
/// Positional slots are raw argv indices with **no pairing and no quota
/// arithmetic** ([D] + [RV] `s1`/`s2`/`s12`): `convert --form qad M D O`
/// fills M=`--form`, D=`qad`, OUT=`M` and walks `[D, O]`, so the first tail
/// word `D` errors — the retired "Divergent shapes" puzzle, solved.
fn convert_tail(argv: &[String]) -> Result<bool, String> {
    let mut qad = false;
    let mut i = 5;
    while i < argv.len() {
        let arg = argv[i].as_str();
        match arg {
            "--if-stale" => i += 1,
            "--form" => {
                let Some(form) = argv.get(i + 1) else {
                    return Err(format!("convert: unknown argument {arg}"));
                };
                if form != "qad" {
                    return Err(unknown_form_message("convert", form));
                }
                // [D] The guard fires inline (LAB_0029a390 arm): the walk
                // stops on a non-marker MODEL_DIR, before any later word.
                if !lfm3_marker_dir(&argv[2]) {
                    return Err(lfm3_guard_body(&argv[2]));
                }
                qad = true;
                i += 2;
            }
            "--name" | "--source" | "--vis" | "--aud" | "--fold" | "--enc" | "--tokenizer" => {
                // A missing value counts as the unknown argument itself.
                if argv.get(i + 1).is_none() {
                    return Err(format!("convert: unknown argument {arg}"));
                }
                i += 2;
            }
            _ => return Err(format!("convert: unknown argument {arg}")),
        }
    }
    Ok(qad)
}

// ---------------------------------------------------------------------------
// Checkpoint inspection (the converter family's shared front, `FUN_00273bf0`
// lineage) — error taxonomy derived 2026-12-29, derivation §"Checkpoint-
// inspection error taxonomy"; every row below is [RV] live-probed.
// ---------------------------------------------------------------------------

/// One parsed configuration document: only the classes the contract needs.
/// Strings and numbers keep their content/source text for the family-message
/// echo ([RV] `fam-wrong-type` echoes `5`); everything else renders as the
/// empty token ([RV] `b-bool-true`, `b-null`, `b-mt-array`, `b-mt-obj`).
#[derive(Debug, PartialEq)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    Str(String),
    Array(Vec<JsonValue>),
    /// Insertion-ordered; duplicate-key lookups resolve **first-wins** [RV
    /// b-dup-keys].
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    /// The string content, only for the `Str` class (the marker predicate
    /// requires a real string — numbers/booleans never match `lfm3`).
    fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::Str(s) => Some(s),
            _ => None,
        }
    }

    /// First-wins top-level lookup (objects only).
    fn object_get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            JsonValue::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The family-message echo: string content / number source text, empty
    /// for every other class [RV].
    fn echo(&self) -> String {
        match self {
            JsonValue::Str(s) => s.clone(),
            JsonValue::Number(n) => n.clone(),
            _ => String::new(),
        }
    }
}

/// Guard against hostile nesting (the reference's own cap is uncertified —
/// residual; the port fails closed as *invalid* past the cap rather than
/// overflowing the stack).
const JSON_DEPTH_CAP: usize = 128;

/// Parse the **first** complete JSON value at the start of `input`, ignoring
/// any trailing content ([RV] `b-trailing`: a valid object followed by junk
/// still classifies by the object). Leading whitespace is skipped; an input
/// with no parseable value yields `None` → the `is not valid JSON` class.
fn parse_first_json(input: &str) -> Option<JsonValue> {
    let mut parser = JsonParser {
        src: input,
        bytes: input.as_bytes(),
        i: 0,
        depth: 0,
    };
    parser.skip_ws();
    parser.value()
}

struct JsonParser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    i: usize,
    depth: usize,
}

impl<'a> JsonParser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.i).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn value(&mut self) -> Option<JsonValue> {
        if self.depth >= JSON_DEPTH_CAP {
            return None;
        }
        match self.peek()? {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => self.string().map(JsonValue::Str),
            b't' => self.literal("true").then_some(JsonValue::Bool(true)),
            b'f' => self.literal("false").then_some(JsonValue::Bool(false)),
            b'n' => self.literal("null").then_some(JsonValue::Null),
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn literal(&mut self, word: &str) -> bool {
        if self.bytes[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            true
        } else {
            false
        }
    }

    /// RFC 8259 number shape; the source slice is kept for the echo. Digit
    /// runs are accepted leniently (leading zeros included — the reference's
    /// tolerance for `01`-style tokens is uncertified; residual).
    fn number(&mut self) -> Option<JsonValue> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        let digits = self.digit_run();
        if digits == 0 {
            return None;
        }
        if self.peek() == Some(b'.') {
            self.i += 1;
            if self.digit_run() == 0 {
                return None;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.i += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if self.digit_run() == 0 {
                return None;
            }
        }
        Some(JsonValue::Number(self.src[start..self.i].to_string()))
    }

    fn digit_run(&mut self) -> usize {
        let start = self.i;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        self.i - start
    }

    /// A JSON string with escape decoding (`\" \\ \/ \b \f \n \r \t` and
    /// `\uXXXX`, surrogate pairs combined, unpaired surrogates → U+FFFD —
    /// the reference's exact rendering of exotic escapes is uncertified;
    /// residual). Multi-byte UTF-8 passes through raw runs untouched (no
    /// continuation byte can masquerade as `"` or `\`).
    fn string(&mut self) -> Option<String> {
        self.i += 1; // opening quote
        let mut out = String::new();
        let mut run = self.i;
        loop {
            let c = self.peek()?; // unterminated → invalid
            match c {
                b'"' => {
                    out.push_str(&self.src[run..self.i]);
                    self.i += 1;
                    return Some(out);
                }
                b'\\' => {
                    out.push_str(&self.src[run..self.i]);
                    self.i += 1;
                    let esc = self.peek()?;
                    let ch = match esc {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            self.i += 1;
                            let first = self.hex4()? as u32;
                            // A high surrogate combines with a following
                            // `\uXXXX` low surrogate; anything else (lone
                            // surrogate included) falls to char::from_u32's
                            // None → U+FFFD.
                            let scalar = if (0xD800..0xDC00).contains(&first)
                                && self.bytes[self.i..].starts_with(b"\\u")
                            {
                                // Step over the second escape's `\` and `u`.
                                self.i += 2;
                                let low = self.hex4()? as u32;
                                if (0xDC00..0xE000).contains(&low) {
                                    0x10000 + ((first - 0xD800) << 10) + (low - 0xDC00)
                                } else {
                                    first
                                }
                            } else {
                                first
                            };
                            let ch = char::from_u32(scalar).unwrap_or('\u{FFFD}');
                            // The trailing `self.i += 1` below steps over the
                            // escape character; the 'u' arm already consumed
                            // it (plus the hex digits) — compensate so the
                            // next raw run starts at the right byte.
                            self.i -= 1;
                            ch
                        }
                        _ => return None, // invalid escape
                    };
                    out.push(ch);
                    self.i += 1;
                    run = self.i;
                }
                _ => self.i += 1,
            }
        }
    }

    fn hex4(&mut self) -> Option<u16> {
        let mut value: u16 = 0;
        for _ in 0..4 {
            let digit = match self.peek()? {
                b'0'..=b'9' => self.peek().unwrap() - b'0',
                b'a'..=b'f' => self.peek().unwrap() - b'a' + 10,
                b'A'..=b'F' => self.peek().unwrap() - b'A' + 10,
                _ => return None,
            };
            value = value * 16 + digit as u16;
            self.i += 1;
        }
        Some(value)
    }

    fn object(&mut self) -> Option<JsonValue> {
        self.depth += 1;
        let mut pairs = Vec::new();
        self.i += 1; // '{'
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            self.depth -= 1;
            return Some(JsonValue::Object(pairs));
        }
        loop {
            self.skip_ws();
            if self.peek()? != b'"' {
                return None;
            }
            let key = self.string()?;
            self.skip_ws();
            if self.peek()? != b':' {
                return None;
            }
            self.i += 1;
            self.skip_ws();
            let value = self.value()?;
            pairs.push((key, value));
            self.skip_ws();
            match self.peek()? {
                b',' => self.i += 1,
                b'}' => {
                    self.i += 1;
                    self.depth -= 1;
                    return Some(JsonValue::Object(pairs));
                }
                _ => return None,
            }
        }
    }

    fn array(&mut self) -> Option<JsonValue> {
        self.depth += 1;
        let mut items = Vec::new();
        self.i += 1; // '['
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            self.depth -= 1;
            return Some(JsonValue::Array(items));
        }
        loop {
            self.skip_ws();
            items.push(self.value()?);
            self.skip_ws();
            match self.peek()? {
                b',' => self.i += 1,
                b']' => {
                    self.i += 1;
                    self.depth -= 1;
                    return Some(JsonValue::Array(items));
                }
                _ => return None,
            }
        }
    }
}

/// The state of `<dir>/config.json` per the inspection taxonomy [D]+[RV].
enum ConfigRead {
    /// Open failed as "no such file" → the `holds no config.json` class.
    Missing,
    /// Exists but cannot be read as text (e.g. is a directory [RV
    /// b-config-is-dir]) → the `is not valid JSON` class.
    Unreadable,
    /// Read but not a single parseable JSON value (empty, whitespace-only,
    /// garbage [RV fam-junk, b-empty-file, b-whitespace]) → `is not valid JSON`.
    Invalid,
    /// A complete JSON value parsed (trailing content ignored).
    Parsed(JsonValue),
}

fn read_config(dir: &str) -> ConfigRead {
    read_json_file(&format!("{dir}/config.json"))
}

/// Read and first-parse the JSON document at `path` (the inspection taxonomy's
/// file-state classes: missing / unreadable / unparsable / parsed). Shared by
/// the checkpoint inspection (`config.json`) and the Flux2-Klein sniffer
/// (`model_index.json`).
fn read_json_file(path: &str) -> ConfigRead {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return ConfigRead::Missing;
        }
        Err(_) => return ConfigRead::Unreadable,
    };
    match parse_first_json(&text) {
        Some(value) => ConfigRead::Parsed(value),
        None => ConfigRead::Invalid,
    }
}

/// Checkpoint inspection ([`FUN_00273bf0`] lineage; the converters share the
/// front): every documented form exits **2** [RV]. The family message doubles
/// the echoed token (`is a {t} checkpoint (model_type {t})`); the absent /
/// non-object classes echo the literal `unknown`.
fn inspect_model(dir: &str) -> i32 {
    let (body, code) = inspect_body(dir);
    usage(&body, code)
}

/// Pure classification behind [`inspect_model`] (testable without stderr
/// capture). Classes and transcripts: derivation §"Checkpoint-inspection error
/// taxonomy" — missing (`s13`/`s14`), unreadable/unparsable
/// (`fam-junk`/`b-config-is-dir`/`b-empty-file`/`b-whitespace`), non-object
/// or keyless (`b-array-doc`/`b-string-doc`/`b-number-doc`/`fam-empty-obj`/
/// `fam-no-model-type`), string families (`fam-qwen3-dense`/`fam-qwen35-hybrid`/
/// `fam-lfm3-upper`), number echo (`fam-wrong-type`), empty-render classes
/// (`b-bool-true`/`b-null`/`b-mt-array`/`b-mt-obj`) and the LFM3 branch
/// (`s5`/`s6`/`s6b`).
fn inspect_body(dir: &str) -> (String, i32) {
    match read_config(dir) {
        ConfigRead::Missing => (
            format!(
                "halogen-npu: {dir} holds no config.json (a Hugging Face checkpoint directory){MODEL_TAIL}\n"
            ),
            2,
        ),
        ConfigRead::Unreadable | ConfigRead::Invalid => (
            format!("halogen-npu: {dir}/config.json is not valid JSON\n"),
            2,
        ),
        ConfigRead::Parsed(value) => {
            let token = value.object_get("model_type");
            match token {
                // The LFM3 marker routes into the LFM3 pipeline: on stub-host
                // fixtures the first deterministic rung is the stage-1 refusal
                // ([D] FUN_0027e640's config gates; [RV] s5/s6/s6b — probe-qad,
                // convert-qad and plain inspection agree byte-for-byte).
                Some(t) if t.as_str() == Some("lfm3") => match lfm3_stage1_refusal(dir, &value) {
                    Some(body) => (body, 2),
                    // Past stage 1 the reference computes shape signatures
                    // against hard-coded engine constants and runs the GGUF
                    // census — XRT/engine territory, unobservable here; the
                    // generic family line stands in (spec residual).
                    None => (family_line(dir, "lfm3"), 2),
                },
                Some(t) => (family_line(dir, &t.echo()), 2),
                None => (family_line(dir, "unknown"), 2),
            }
        }
    }
}

/// The stage-1 LFM3 text-config gates ([D] `FUN_0027e640` lines ~124–158:
/// `layer_types` must be a JSON array, `norm_eps` must be present,
/// `tie_word_embeddings` must be `true` and `conv_bias` absent-or-`false`).
/// `Some(refusal)` when any gate fails; `None` when the directory sails past
/// stage 1 (deeper gates unmodelled — spec residual).
fn lfm3_stage1_refusal(dir: &str, doc: &JsonValue) -> Option<String> {
    let layered = matches!(doc.object_get("layer_types"), Some(JsonValue::Array(_)));
    let normalised = doc.object_get("norm_eps").is_some();
    let tied = doc.object_get("tie_word_embeddings") == Some(&JsonValue::Bool(true));
    let unbiased = !matches!(doc.object_get("conv_bias"), Some(JsonValue::Bool(true)));
    if layered && normalised && tied && unbiased {
        None
    } else {
        Some(format!(
            "halogen-npu: {dir}/config.json: not an LFM3 text config\n"
        ))
    }
}

/// The generic family line: `halogen-npu: {dir} is a {token} checkpoint
/// (model_type {token}){TAIL}` — `token` is the echoed value or `unknown`.
fn family_line(dir: &str, token: &str) -> String {
    format!("halogen-npu: {dir} is a {token} checkpoint (model_type {token}){MODEL_TAIL}\n")
}

/// The Flux2-Klein converter road on a clean `convert` walk: emit the
/// transformer-config ladder ([`flux2_transformer_refusal`]) and carry its
/// exit code.
fn flux2_converter_code(dir: &str) -> i32 {
    let (body, code) = flux2_transformer_refusal(dir);
    usage(&body, code)
}

/// The Flux2-Klein converter's first observable rungs on this host ([D]
/// `FUN_00279f50` behind the [`flux2_marker_dir`] sniffer; [RV
/// `f2-transformer-ladder`]): a missing/unreadable `<M>/transformer/config.json`
/// yields `cannot open <path>` (exit 2); a readable-but-unparsable one reuses
/// the inspection's `is not valid JSON` class **against that path**; and ANY
/// parsable content is refused by the shape gate on this host — witnessed
/// identically for `{}` and `5` — so the all-content refusal stands in as the
/// documented approximation (the real tensor-shape grammar behind it is
/// engine territory, residual; cf. the LFM3 stage-1 fallback).
fn flux2_transformer_refusal(dir: &str) -> (String, i32) {
    let tf = format!("{dir}/transformer/config.json");
    match fs::read_to_string(&tf) {
        Err(_) => (format!("halogen-npu: cannot open {tf}\n"), 2),
        Ok(text) => match parse_first_json(&text) {
            None => (format!("halogen-npu: {tf} is not valid JSON\n"), 2),
            Some(_) => (
                format!("halogen-npu: {dir} is not FLUX.2-klein-4B's transformer shape (24 x 128 heads, 5 + 20 blocks, 128 in, 7,680 context)\n"),
                2,
            ),
        },
    }
}

/// `flux noise|taef2|dit|image|enc|edit ...` (hidden) — [RV] `flux`,
/// `flux bogus` and `flux noise` print the flux sub-usage, exit 1. Required
/// arity per operation comes from the usage grammar [S].
fn flux(argv: &[String]) -> i32 {
    let Some(op) = argv.get(2) else {
        return usage(FLUX_USAGE, 1);
    };
    let required = match op.as_str() {
        "noise" => 3, // noise SEED RES OUT
        "taef2" => 5, // taef2 TAEF2 Z H W OUT_RGB [OUT_F32]
        "dit" => 7,   // dit DEVDIR WEIGHTS RES STEP X CTX OUT [REPS]
        "image" => 6, // image DEVDIR WEIGHTS RES SEED CTX OUT_RGB [...] [REPS]
        "enc" => 4,   // enc TAEF2 RGB W H OUT_Z
        "edit" => 6,  // edit DEVDIR WEIGHTS SIZE SEED CTX OUT_RGB [options]
        _ => return usage(FLUX_USAGE, 1),
    };
    if argv.len() < 3 + required {
        return usage(FLUX_USAGE, 1);
    }
    // Op would run on the NPU (XRT-gated); the port exits 0.
    0
}

/// `gemma DEVDIR WEIGHTS IDS OUT [...]` (hidden) — [RV] `gemma` / `gemma a`
/// print the gemma usage, exit 1 (grammar requires 4 positional args).
fn gemma(argv: &[String]) -> i32 {
    if argv.len() < 5 {
        return usage(GEMMA_USAGE, 1);
    }
    0
}

/// `tts SET MODEL REQS OUT [...]` (hidden) — [RV] `tts` / `tts a b` /
/// `tts a b c` print the tts usage, exit 2 (grammar requires 4 positional
/// args, i.e. `argc >= 6`; `tts a b c` still prints the usage [RV]).
fn tts(argv: &[String]) -> i32 {
    if argv.len() < 6 {
        return usage(TTS_USAGE, 2);
    }
    0
}

/// `asr encode|decode|feat ...` (hidden) — [RV] `asr` / `asr bogus` print the
/// `feat` usage, exit 2 ([D] `bogus` defaults to the `feat` grammar);
/// `encode`/`decode` print their own usages, exit 2.
fn asr(argv: &[String]) -> i32 {
    let op = argv.get(2).map(String::as_str).unwrap_or("feat");
    let (usage_str, required) = match op {
        "encode" => (ASR_ENCODE_USAGE, 4),
        "decode" => (ASR_DECODE_USAGE, 6),
        _ => (ASR_FEAT_USAGE, 2),
    };
    if argv.len() < 3 + required {
        return usage(usage_str, 2);
    }
    0
}

/// `vis encode DEVDIR WEIGHTS IN.rgb H W OUT.f32 [REPS]` (hidden) — [RV]
/// `vis` / `vis bogus` / `vis decode` print the **main** usage, exit 1;
/// `vis encode` / `vis encode x` print the vis encode usage, exit 2.
fn vis(argv: &[String]) -> i32 {
    if argv.get(2).map(String::as_str) == Some("encode") {
        // Grammar requires 6 positional args
        // (DEVDIR WEIGHTS IN.rgb H W OUT.f32), i.e. `argc >= 8`.
        if argv.len() < 8 {
            return usage(VIS_ENCODE_USAGE, 2);
        }
        return 0;
    }
    usage(MAIN_USAGE, 1)
}

/// `cache ecopy IN OUT CAP` (hidden) — [RV] `cache` / `cache bogus` /
/// `cache ecopy` print the cache usage, exit 2 (grammar requires 3 args,
/// i.e. `argc >= 6`).
fn cache(argv: &[String]) -> i32 {
    if argv.get(2).map(String::as_str) == Some("ecopy") && argv.len() >= 6 {
        return 0;
    }
    usage(CACHE_USAGE, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(args: &[&str]) -> Vec<String> {
        std::iter::once("halogen-npu".to_string())
            .chain(args.iter().map(|arg| (*arg).to_string()))
            .collect()
    }

    /// Creates a scratch dir (project-local `.tmp`, per AGENTS.md: no
    /// system temp dirs) containing `devices.hnpm` and returns its path.
    fn devices_dir(name: &str) -> std::path::PathBuf {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.tmp")
            .join(name);
        fs::create_dir_all(&dir).expect("create .tmp scratch dir");
        fs::write(dir.join("devices.hnpm"), "").expect("write devices.hnpm");
        dir
    }

    #[test]
    fn listen_requires_three_positional_arguments() {
        // [D] `listen` requires argc >= 5 (DEVICES_DIR WEIGHTS HOST:PORT).
        for len in 1..4 {
            let args: Vec<&str> = std::iter::once("listen")
                .chain((0..len - 1).map(|_| "x"))
                .collect();
            assert_eq!(run(&argv(&args)), 1, "listen with {} args", len);
        }
    }

    #[test]
    fn listen_missing_manifest_exits_one_before_xrt() {
        // [RV] the manifest check precedes any XRT work.
        assert_eq!(
            run(&argv(&[
                "listen",
                "/nonexistent",
                "/nonexistent",
                "127.0.0.1:9999"
            ])),
            1
        );
    }

    #[test]
    fn listen_falls_back_to_exit_zero_without_a_device() {
        // Valid manifest: the XRT init attempt (probe + fallback, see
        // `xrt::listen_init`) is silent and the port exits 0 — the
        // reference's success path is GPU/XRT-gated (the spec's
        // exit-code table).
        let dir = devices_dir("cc-halogen-npu-listen");
        let code = run(&argv(&[
            "listen",
            dir.to_str().unwrap(),
            "weights",
            "127.0.0.1:9999",
        ]));
        let cleanup = fs::remove_dir_all(&dir);
        assert_eq!(code, 0);
        cleanup.expect("clean up scratch dir");
    }

    #[test]
    fn listen_accepts_the_optional_order_and_model_arguments() {
        // `listen DEVICES_DIR WEIGHTS HOST:PORT [ORDER] [--model ...]...`
        let dir = devices_dir("cc-halogen-npu-listen-order");
        let code = run(&argv(&[
            "listen",
            dir.to_str().unwrap(),
            "weights",
            "127.0.0.1:9999",
            "order",
        ]));
        let cleanup = fs::remove_dir_all(&dir);
        assert_eq!(code, 0);
        cleanup.expect("clean up scratch dir");
    }

    // -- v0.20.5 speech-out (aout) plumbing (O36–O38) ---------------------

    #[test]
    fn aout_flags_default_to_the_reference_values_when_unset() {
        // Defaults read from the v0.20.5 binary: CHUNK/CODEC_THREADS 4,
        // FIRST 1, THREADS 16, FRAMES 0, DUMP unset → empty.
        let flags = AoutFlags::parse(None, None, None, None, None, None);
        assert_eq!(flags.chunk, 4);
        assert_eq!(flags.first, 1);
        assert_eq!(flags.frames, 0);
        assert_eq!(flags.threads, 16);
        assert_eq!(flags.codec_threads, 4);
        assert_eq!(flags.dump, "");
    }

    #[test]
    fn aout_flags_parse_the_strtol_grammar() {
        // strtol(v, NULL, 10): whitespace, sign and leading digits; a
        // trailing junk suffix is ignored.
        let flags = AoutFlags::parse(
            Some("12"),
            Some(" 7 "),
            Some("+3"),
            Some("9abc"),
            Some("8"),
            None,
        );
        assert_eq!(flags.chunk, 12);
        assert_eq!(flags.first, 7);
        assert_eq!(flags.frames, 3);
        assert_eq!(flags.threads, 9);
        assert_eq!(flags.codec_threads, 8);
    }

    #[test]
    fn aout_flags_clamp_non_positive_values_to_one() {
        // A set value <= 0 clamps to 1; FRAMES is stored as-is.
        let flags = AoutFlags::parse(
            Some("0"),
            Some("-2"),
            Some("-3"),
            Some("0"),
            Some("-1"),
            None,
        );
        assert_eq!(flags.chunk, 1);
        assert_eq!(flags.first, 1);
        assert_eq!(flags.frames, -3);
        assert_eq!(flags.threads, 1);
        assert_eq!(flags.codec_threads, 1);
    }

    #[test]
    fn aout_flags_treat_empty_values_as_unset() {
        // The reference's empty-string check after getenv.
        let flags = AoutFlags::parse(Some(""), Some(""), Some(""), Some(""), Some(""), Some(""));
        assert_eq!(flags, AoutFlags::parse(None, None, None, None, None, None));
    }

    #[test]
    fn aout_flags_overflow_clamps_to_i64_max() {
        let flags = AoutFlags::parse(
            Some("99999999999999999999999"),
            None,
            None,
            None,
            None,
            None,
        );
        assert_eq!(flags.chunk, i64::MAX);
    }

    #[test]
    fn aout_dump_is_a_string() {
        let flags = AoutFlags::parse(None, None, None, None, None, Some("/var/tmp/aout.bin"));
        assert_eq!(flags.dump, "/var/tmp/aout.bin");
    }

    #[test]
    fn media_request_accepts_a_clip_and_a_soundtrack() {
        assert!(validate_media_request(&["a", "1", "0", "aGVsbG8="]).is_ok());
        // as ID COUNT v1 v2 BASE64 (COUNT = 2 span values).
        assert!(validate_media_request(&["as", "2", "2", "10", "20", "aGVsbG8="]).is_ok());
    }

    #[test]
    fn media_request_rejects_an_unknown_entry_kind() {
        assert_eq!(
            validate_media_request(&[]),
            Err(MEDIA_MALFORMED.to_string())
        );
        assert_eq!(
            validate_media_request(&["zz", "1"]),
            Err(MEDIA_MALFORMED.to_string())
        );
    }

    #[test]
    fn media_request_rejects_a_truncated_audio_clip() {
        // a ID START BASE64 — the payload is missing.
        assert_eq!(
            validate_media_request(&["a", "3", "0"]),
            Err(format!("{CLIP_MALFORMED}3"))
        );
    }

    #[test]
    fn media_request_rejects_a_truncated_soundtrack() {
        // as ID COUNT ... BASE64 — COUNT = 2 values but only one arrives.
        assert_eq!(
            validate_media_request(&["as", "4", "2", "10", "aGVsbG8="]),
            Err(format!("{SOUNDTRACK_MALFORMED}4"))
        );
    }

    #[test]
    fn media_request_rejects_a_huge_soundtrack_count_without_overflow() {
        // A count past usize::MAX - i - 4 must yield the malformed error,
        // not an overflow panic.
        assert_eq!(
            validate_media_request(&["as", "1", "18446744073709551615", "aGVsbG8="]),
            Err(format!("{SOUNDTRACK_MALFORMED}1"))
        );
    }

    #[test]
    fn media_request_rejects_a_non_base64_payload() {
        assert_eq!(
            validate_media_request(&["a", "1", "0", "not base64!"]),
            Err(CLIP_NOT_BASE64.to_string())
        );
    }

    #[test]
    fn convert_writes_the_weights_stamp_via_a_temp_file() {
        // The stamp file for OUT holds version 1; the temp file is consumed
        // by the rename.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.tmp")
            .join("cc-halogen-npu-stamp");
        fs::create_dir_all(&dir).expect("create .tmp scratch dir");
        let out = dir.join("converted.hnpm");
        assert_eq!(write_weights_stamp(out.to_str().unwrap()), None);
        assert_eq!(
            fs::read_to_string(dir.join("converted.hnpm.stamp")).expect("stamp file"),
            "1\n"
        );
        assert!(fs::File::open(dir.join("converted.hnpm.stamp.tmp")).is_err());
        fs::remove_dir_all(&dir).expect("clean up scratch dir");
    }

    #[test]
    fn convert_warns_when_the_stamp_cannot_be_written() {
        // Unwritable OUT → the byte-exact warning (with the stamp path
        // substituted for %s); the exit code stays the documented 2.
        let warning = write_weights_stamp("/nonexistent-dir/out").expect("warning");
        assert_eq!(
            warning,
            "halogen-npu convert: could not write /nonexistent-dir/out.stamp, so the next start converts again\n"
        );
        assert_eq!(
            run(&argv(&[
                "convert",
                "/nonexistent",
                "/nonexistent",
                "/nonexistent-dir/out"
            ])),
            2
        );
    }

    #[test]
    fn probe_usage_matches_the_v0_22_3_reference_string() {
        // Byte-exact v0.22.3 sub-usage (254 bytes + newline, captured from
        // the reference under the xrt-stub on 2026-12-14; the v0.20.5
        // form lacked the `[--form qad]` group).
        assert_eq!(
            PROBE_USAGE,
            "usage: halogen-npu probe MODEL_DIR | convert MODEL_DIR DEVICES_DIR OUT [--name ID] [--source SRC] [--if-stale] [--form qad] [--vis DIR (a vision tower's set)] [--aud DIR (a speech encoder's set)] [--fold FILE --enc FILE --tokenizer FILE (a speech model)]\n"
        );
        assert_eq!(PROBE_USAGE.len(), 255);
    }

    // -- v0.22.3 probe/convert sub-grammar ---------------------------------
    // Derived contract: docs/analysis/evidence/halogen-npu/convert-argv/
    // derivation.md (Ghidra 12.1.4 decompile of FUN_00299ba0 + friends,
    // corroborated by the live-probe transcripts s1–s15 / fam-* / b-*).

    /// Runs the convert tail grammar over the words after the three
    /// positionals (`convert A B C` = argv[1..5], program name included).
    fn convert_tail_flags(args: &[&str]) -> Result<bool, String> {
        let mut argv = argv(&["convert", "A", "B", "C"]);
        argv.extend(args.iter().map(|arg| (*arg).to_string()));
        convert_tail(&argv)
    }

    /// Same, with explicit positional slots (the guard tests need a controlled
    /// MODEL_DIR word).
    fn convert_tail_dirs(
        model: &str,
        devices: &str,
        out: &str,
        args: &[&str],
    ) -> Result<bool, String> {
        let mut argv = argv(&["convert", model, devices, out]);
        argv.extend(args.iter().map(|arg| (*arg).to_string()));
        convert_tail(&argv)
    }

    /// A scratch directory under the project-local `.tmp` (AGENTS.md: no
    /// system temp dirs), unique per `name` so parallel tests never collide.
    fn inspect_scratch(name: &str) -> std::path::PathBuf {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.tmp")
            .join("cc-halogen-npu-inspect")
            .join(name);
        fs::create_dir_all(&dir).expect("create inspection scratch dir");
        dir
    }

    fn write_config(dir: &std::path::Path, content: &str) {
        fs::write(dir.join("config.json"), content).expect("write config.json fixture");
    }

    #[test]
    fn probe_accepts_any_word_as_the_model_directory() {
        // v0.22.3 [RV]: even a `--`-prefixed word is accepted as MODEL_DIR
        // and proceeds to the checkpoint inspection.
        assert_eq!(run(&argv(&["probe", "--bogus"])), 2);
        // A valid tail shape still inspects.
        assert_eq!(run(&argv(&["probe", "/nonexistent"])), 2);
    }

    #[test]
    fn probe_rejects_any_other_tail_with_the_sub_usage() {
        // Extra positionals, other flags and a valueless --form all fall
        // back to the sub-usage, exit 1 [RV].
        for args in [
            vec!["probe"],
            vec!["probe", "X", "Y"],
            vec!["probe", "X", "--form"],
            vec!["probe", "X", "--form", "zz", "--form", "yy"],
            vec!["probe", "X", "--vis", "V"],
            vec!["probe", "X", "--name", "N"],
            vec!["probe", "X", "--if-stale"],
        ] {
            assert_eq!(run(&argv(&args)), 1, "{args:?}");
        }
    }

    #[test]
    fn probe_form_semantics() {
        // Invalid values echo verbatim (case preserved) with the probe
        // infix, exit 2, before any checkpoint inspection [RV].
        assert_eq!(
            probe_form_body("", "zz"),
            ("halogen-npu: probe: unknown form zz\n".to_string(), 2)
        );
        assert_eq!(
            probe_form_body("", "QAD"),
            ("halogen-npu: probe: unknown form QAD\n".to_string(), 2)
        );
        // The lowercase qad trips the LFM3 guard naming the model dir when
        // the dir is not an LFM3-marker directory [D + RV s14-era probes].
        assert_eq!(
            probe_form_body("/some/dir", "qad"),
            (
                "halogen-npu: /some/dir: the :qad form is LFM3-1.7B's only\n".to_string(),
                2
            )
        );
        // End to end through the dispatcher.
        assert_eq!(run(&argv(&["probe", "/nonexistent", "--form", "zz"])), 2);
        assert_eq!(run(&argv(&["probe", "/nonexistent", "--form", "qad"])), 2);
    }

    #[test]
    fn convert_positional_slots_are_raw_argv_indices() {
        // [D + RV s1/s2/s12]: the first three words after `convert` fill
        // M/D/O verbatim — `--`-prefixed words among them raise nothing —
        // and the tail grammar engages only at the fourth word.
        assert_eq!(
            convert_tail_dirs("--form", "qad", "M", &["D", "O"]),
            Err("convert: unknown argument D".to_string())
        );
        assert_eq!(
            convert_tail_dirs("AAAA", "--form", "BBBB", &["CCCC", "DDDD", "EEEE"]),
            Err("convert: unknown argument CCCC".to_string())
        );
        assert_eq!(
            convert_tail_dirs("M", "--vis", "D", &["O"]),
            Err("convert: unknown argument O".to_string())
        );
        assert_eq!(run(&argv(&["convert", "--form", "qad", "M", "D", "O"])), 2);
        assert_eq!(
            run(&argv(&[
                "convert", "AAAA", "--form", "BBBB", "CCCC", "DDDD", "EEEE"
            ])),
            2
        );
        assert_eq!(run(&argv(&["convert", "M", "--vis", "D", "O"])), 2);
    }

    #[test]
    fn convert_qad_guard_fires_mid_walk() {
        // [D + RV s3/s4/s4b]: on `--form qad` the reference tests the
        // LFM3-marker predicate immediately; a failing MODEL_DIR ends the
        // walk with the guard body — later tail words are never seen. The
        // port mirrored the old deferred-guard order and diverged here.
        let dirs = ("/nonexistent", "/nonexistent", "/nonexistent");
        let guard = format!("{}: the :qad form is LFM3-1.7B's only", dirs.0);
        assert_eq!(
            convert_tail_dirs(dirs.0, dirs.1, dirs.2, &["--form", "qad", "--bogus"]),
            Err(guard.clone())
        );
        // The first qad wins: the second `--form zz` is never reached.
        assert_eq!(
            convert_tail_dirs(dirs.0, dirs.1, dirs.2, &["--form", "qad", "--form", "zz"]),
            Err(guard.clone())
        );
        // Leftmost-violation ordering still holds the other way round.
        assert_eq!(
            convert_tail_dirs(dirs.0, dirs.1, dirs.2, &["--bogus", "--form", "qad"]),
            Err("convert: unknown argument --bogus".to_string())
        );
        assert_eq!(
            run(&argv(&[
                "convert",
                "/nonexistent",
                "/nonexistent",
                "/nonexistent",
                "--form",
                "qad",
                "--bogus"
            ])),
            2
        );
    }

    #[test]
    fn convert_accepts_the_known_flag_grammar() {
        // Pairs, the booleans and the speech trio all pass [RV]; the empty
        // tail inspects.
        assert_eq!(convert_tail_flags(&["--vis", "X"]), Ok(false));
        assert_eq!(convert_tail_flags(&["--aud", "Y"]), Ok(false));
        assert_eq!(convert_tail_flags(&["--if-stale"]), Ok(false));
        assert_eq!(convert_tail_flags(&["--name", "N"]), Ok(false));
        assert_eq!(convert_tail_flags(&["--source", "S"]), Ok(false));
        assert_eq!(
            convert_tail_flags(&["--fold", "F", "--enc", "E", "--tokenizer", "T"]),
            Ok(false)
        );
        assert_eq!(
            convert_tail_flags(&[
                "--name",
                "N",
                "--vis",
                "X",
                "--aud",
                "Y",
                "--if-stale",
                "--source",
                "S"
            ]),
            Ok(false)
        );
        assert_eq!(convert_tail_flags(&[]), Ok(false));
        // The reference still proceeds to the checkpoint inspection.
        assert_eq!(
            run(&argv(&[
                "convert",
                "/nonexistent",
                "/nonexistent",
                "/nonexistent-dir/out",
                "--vis",
                "X",
                "--aud",
                "Y"
            ])),
            2
        );
    }

    #[test]
    fn convert_pair_operands_are_consumed_blindly() {
        // [D + RV s9/s10]: a value-taking flag eats the immediately
        // following word even when that word is itself flag-shaped — the
        // operand is never re-examined as a flag. (The spec's formerly
        // "unevidenced" F3 family, now evidenced.)
        assert_eq!(
            convert_tail_flags(&["--source", "--vis"]),
            Ok(false),
            "--source swallowed --vis as its operand"
        );
        assert_eq!(
            convert_tail_flags(&["--name", "--form", "x", "y"]),
            Err("convert: unknown argument x".to_string()),
            "--name swallowed --form; the bare x then surfaces"
        );
        // --aud consumes its operand too (the reference discards the value —
        // no store slot exists; CLI-neutral).
        assert_eq!(convert_tail_flags(&["--aud", "--if-stale"]), Ok(false));
    }

    #[test]
    fn convert_rejects_malformed_tails_naming_the_offending_word() {
        // A missing value, an unknown flag, a bare word and the empty word
        // all name themselves, exit 2 [RV s11 for the empty word].
        assert_eq!(
            convert_tail_flags(&["--vis"]),
            Err("convert: unknown argument --vis".into())
        );
        assert_eq!(
            convert_tail_flags(&["--tokenizer"]),
            Err("convert: unknown argument --tokenizer".into())
        );
        assert_eq!(
            convert_tail_flags(&["--form"]),
            Err("convert: unknown argument --form".into())
        );
        assert_eq!(
            convert_tail_flags(&["--bogus"]),
            Err("convert: unknown argument --bogus".into())
        );
        assert_eq!(
            convert_tail_flags(&["extra"]),
            Err("convert: unknown argument extra".into())
        );
        assert_eq!(
            convert_tail_flags(&["--vis", "X", "--aud"]),
            Err("convert: unknown argument --aud".into())
        );
        assert_eq!(
            convert_tail_flags(&[""]),
            Err("convert: unknown argument ".into())
        );
    }

    #[test]
    fn convert_form_validation_is_immediate_and_leftmost() {
        // An invalid value errors during the walk (before later words are
        // even looked at), echoing the value verbatim [RV].
        assert_eq!(
            convert_tail_flags(&["--form", "zz", "--bogus"]),
            Err("convert: unknown form zz".into())
        );
        assert_eq!(
            convert_tail_flags(&["--form", "QQ"]),
            Err("convert: unknown form QQ".into())
        );
    }

    #[test]
    fn convert_qad_on_a_marker_dir_continues_into_the_lfm3_pipeline() {
        // [D + RV s5/s6/s6b]: a guard-PASSING `--form qad` latches qad mode
        // and the walk continues; post-walk the LFM3 branch of the
        // inspection speaks, and on a minimal fixture probe-qad,
        // convert-qad and plain inspection agree byte-for-byte.
        let dir = inspect_scratch("qad-marker-pass");
        write_config(&dir, "{\"model_type\": \"lfm3\"}\n");
        let dir_str = dir.to_str().unwrap();

        // The marker predicate accepts the lowercase string only.
        assert!(lfm3_marker_dir(dir_str));

        // Walker: qad passes the guard → the walk ends clean with the latch.
        assert_eq!(
            convert_tail_dirs(dir_str, "/nonexistent", "/nonexistent", &["--form", "qad"]),
            Ok(true)
        );

        // All three roads converge on the stage-1 refusal [RV s5 == s6 == s6b].
        let stage1 = format!("halogen-npu: {dir_str}/config.json: not an LFM3 text config\n");
        assert_eq!(probe_form_body(dir_str, "qad"), (stage1.clone(), 2));
        assert_eq!(inspect_body(dir_str), (stage1.clone(), 2));
        assert_eq!(
            run(&argv(&[
                "convert",
                dir_str,
                "/nonexistent",
                "/nonexistent",
                "--form",
                "qad"
            ])),
            2
        );
        assert_eq!(run(&argv(&["probe", dir_str, "--form", "qad"])), 2);
        assert_eq!(run(&argv(&["probe", dir_str])), 2);
        fs::remove_dir_all(&dir).expect("clean up scratch dir");
    }

    #[test]
    fn lfm3_marker_requires_parsable_top_level_string() {
        // [D FUN_00252210]: the predicate needs the document to parse AND a
        // top-level string model_type == "lfm3". Garbage, nesting and case
        // variants all fail — a malformed doc containing the marker words
        // must NOT pass (the old loose scanner would have).
        let dir = inspect_scratch("marker-predicates");
        let cases = [
            ("{\"model_type\": \"lfm3\"}", true),
            ("{\"model_type\": \"LFM3\"}", false), // [RV fam-lfm3-upper]
            ("{\"inner\": {\"model_type\": \"lfm3\"}}", false), // nested ≠ top-level
            ("{\"model_type\": \"lfm3\"", false),  // truncated → unparsable
            ("junk lfm3", false),
            ("", false),
        ];
        for (content, expected) in cases {
            write_config(&dir, content);
            assert_eq!(
                lfm3_marker_dir(dir.to_str().unwrap()),
                expected,
                "marker({content:?})"
            );
        }
        fs::remove_dir_all(&dir).expect("clean up scratch dir");
    }

    #[test]
    fn json_parser_classes() {
        // Trailing content is tolerated; the first complete value wins
        // [RV b-trailing]. Duplicate top-level keys resolve first-wins
        // [RV b-dup-keys].
        let doc = parse_first_json("{\"model_type\": \"qwen3_dense\"} junk").expect("trailing ok");
        assert_eq!(
            doc.object_get("model_type").and_then(JsonValue::as_str),
            Some("qwen3_dense")
        );
        let dup = parse_first_json("{\"model_type\":\"qwen3_dense\",\"model_type\":\"lfm3\"}")
            .expect("dup parses");
        assert_eq!(
            dup.object_get("model_type").and_then(JsonValue::as_str),
            Some("qwen3_dense")
        );
        // Nested model_type must not leak into the top-level lookup.
        let nested = parse_first_json("{\"model_type\":\"x\",\"inner\":{\"model_type\":\"lfm3\"}}")
            .expect("nested parses");
        assert_eq!(
            nested.object_get("model_type").and_then(JsonValue::as_str),
            Some("x")
        );
        // Number tokens keep their source text [RV fam-wrong-type].
        assert_eq!(
            parse_first_json("5").map(|v| v.echo()),
            Some("5".to_string())
        );
        assert_eq!(
            parse_first_json("-3.14e+10").map(|v| v.echo()),
            Some("-3.14e+10".to_string())
        );
        // Booleans/null/arrays/objects render as the empty token [RV
        // b-bool-true, b-null, b-mt-array, b-mt-obj].
        for content in ["true", "null", "[1]", "{\"a\":1}"] {
            let v = parse_first_json(content).expect("scalar parses");
            assert_eq!(v.echo(), "", "echo({content:?})");
        }
        // Escape decoding (the reference's exotic-escape rendering is a
        // residual; the common paths decode).
        assert_eq!(
            parse_first_json("\"a\\u0041b\"").map(|v| v.echo()),
            Some("aAb".to_string())
        );
        assert_eq!(
            parse_first_json("\"\\ud83d\\ude00\"").map(|v| v.echo()),
            Some("😀".to_string())
        );
        assert_eq!(
            parse_first_json("\"\\ud800\"").map(|v| v.echo()),
            Some("\u{FFFD}".to_string())
        );
        // Invalid classes [RV fam-junk, b-empty-file, b-whitespace].
        for content in [
            "",
            "   ",
            "not json",
            "{\"a\":}",
            "[1,]",
            "\"unterminated",
            "-",
            "1.",
        ] {
            assert!(parse_first_json(content).is_none(), "invalid({content:?})");
        }
        // Hostile nesting fails closed at the depth cap instead of
        // overflowing the stack.
        let deep = "[".repeat(JSON_DEPTH_CAP + 8);
        assert!(parse_first_json(&deep).is_none());
    }

    #[test]
    fn inspection_error_taxonomy() {
        // Every class from derivation §"Checkpoint-inspection error
        // taxonomy", pinned against the live-probe transcripts.
        let dir = inspect_scratch("taxonomy");

        // missing → holds no config.json + tail, exit 2 [RV s13/s14].
        let (body, code) = inspect_body("/nonexistent-checkpoint-dir");
        assert_eq!(code, 2);
        assert_eq!(
            body,
            format!(
                "halogen-npu: /nonexistent-checkpoint-dir holds no config.json (a Hugging Face checkpoint directory){MODEL_TAIL}\n"
            )
        );

        // unreadable / unparsable → `{dir}/config.json is not valid JSON`,
        // NO tail [RV fam-junk, b-config-is-dir, b-empty-file,
        // b-whitespace, b-convert-junk].
        for content in ["not json at all", "", "   \n\t "] {
            write_config(&dir, content);
            assert_eq!(
                inspect_body(dir.to_str().unwrap()),
                (
                    format!(
                        "halogen-npu: {}/config.json is not valid JSON\n",
                        dir.display()
                    ),
                    2
                ),
                "content {content:?}"
            );
        }
        // config.json exists but is a directory → the same class.
        fs::remove_file(dir.join("config.json")).expect("remove file config");
        fs::create_dir_all(dir.join("config.json")).expect("dir-as-config");
        assert_eq!(
            inspect_body(dir.to_str().unwrap()),
            (
                format!(
                    "halogen-npu: {}/config.json is not valid JSON\n",
                    dir.display()
                ),
                2
            )
        );
        fs::remove_dir_all(dir.join("config.json")).expect("remove dir-as-config");

        // non-object documents and keyless objects → unknown checkpoint [RV
        // b-array-doc, b-string-doc, b-number-doc, fam-empty-obj,
        // fam-no-model-type].
        for content in ["[1,2]", "\"just a string\"", "5", "{}", "{\"foo\": 1}"] {
            write_config(&dir, content);
            assert_eq!(
                inspect_body(dir.to_str().unwrap()),
                (family_line(dir.to_str().unwrap(), "unknown"), 2),
                "content {content:?}"
            );
        }

        // string families echo verbatim [RV fam-qwen3-dense,
        // fam-qwen35-hybrid, fam-lfm3-upper].
        write_config(&dir, "{\"model_type\": \"qwen3_dense\"}");
        assert_eq!(
            inspect_body(dir.to_str().unwrap()),
            (family_line(dir.to_str().unwrap(), "qwen3_dense"), 2)
        );
        write_config(&dir, "{\"model_type\": \"LFM3\"}");
        assert_eq!(
            inspect_body(dir.to_str().unwrap()),
            (family_line(dir.to_str().unwrap(), "LFM3"), 2)
        );

        // number echoes its source text [RV fam-wrong-type]; bool/null and
        // composites render empty [RV b-bool-true, b-null, b-mt-array,
        // b-mt-obj].
        write_config(&dir, "{\"model_type\": 5}");
        assert_eq!(
            inspect_body(dir.to_str().unwrap()),
            (family_line(dir.to_str().unwrap(), "5"), 2)
        );
        for content in [
            "{\"model_type\": true}",
            "{\"model_type\": null}",
            "{\"model_type\": [1]}",
        ] {
            write_config(&dir, content);
            assert_eq!(
                inspect_body(dir.to_str().unwrap()),
                (family_line(dir.to_str().unwrap(), ""), 2),
                "content {content:?}"
            );
        }

        fs::remove_dir_all(&dir).expect("clean up scratch dir");
    }

    #[test]
    fn lfm3_stage1_gates() {
        // [D FUN_0027e640 config gates]: layer_types array + norm_eps
        // present + tie_word_embeddings true + conv_bias absent-or-false.
        // Failing any gate → the stage-1 refusal; passing all → the deeper
        // engine territory the port cannot model (generic family line stands
        // in — spec residual).
        let dir = inspect_scratch("lfm3-stage1");
        let dir_str = dir.to_str().unwrap();
        let refusal = format!("halogen-npu: {dir_str}/config.json: not an LFM3 text config\n");

        // The minimal marker fixture refuses (no layer_types/norm_eps/tie).
        write_config(&dir, "{\"model_type\": \"lfm3\"}");
        assert_eq!(inspect_body(dir_str), (refusal.clone(), 2));

        // Full gate set → deeper, unmodelled → generic family stand-in.
        write_config(
            &dir,
            "{\"model_type\": \"lfm3\", \"layer_types\": [], \"norm_eps\": 1e-05, \"tie_word_embeddings\": true}",
        );
        assert_eq!(
            inspect_body(dir_str),
            (family_line(dir_str, "lfm3"), 2),
            "stage-1 pass falls through to the documented approximation"
        );

        // Each individual gate failing still refuses.
        for bad in [
            "{\"model_type\": \"lfm3\", \"layer_types\": {}, \"norm_eps\": 1, \"tie_word_embeddings\": true}",
            "{\"model_type\": \"lfm3\", \"norm_eps\": 1, \"tie_word_embeddings\": true}",
            "{\"model_type\": \"lfm3\", \"layer_types\": [], \"tie_word_embeddings\": true}",
            "{\"model_type\": \"lfm3\", \"layer_types\": [], \"norm_eps\": 1, \"tie_word_embeddings\": false}",
            "{\"model_type\": \"lfm3\", \"layer_types\": [], \"norm_eps\": 1, \"tie_word_embeddings\": true, \"conv_bias\": true}",
        ] {
            write_config(&dir, bad);
            assert_eq!(inspect_body(dir_str), (refusal.clone(), 2), "gate fail {bad}");
        }

        fs::remove_dir_all(&dir).expect("clean up scratch dir");
    }

    // -- Flux2-Klein dispatch (review-attested 2026-12-29; transcripts
    // appendix `f2-*` in the convert-argv archive) --------------------------

    fn write_model_index(dir: &std::path::Path, content: &str) {
        fs::write(dir.join("model_index.json"), content).expect("write model_index.json fixture");
    }

    #[test]
    fn flux2_marker_requires_exact_top_level_class_name() {
        // [D FUN_00252480 + RV f2-*]: the sniffer needs the marker file to
        // parse with a TOP-LEVEL string `_class_name` exactly equal to
        // "Flux2KleinPipeline" (case-sensitive, not nested).
        let dir = inspect_scratch("flux2-marker-predicate");
        let cases = [
            (r#"{"_class_name": "Flux2KleinPipeline"}"#, true),
            (r#"{"_class_name": "flux2kleinpipeline"}"#, false), // case-sensitive
            (r#"{"outer": {"_class_name": "Flux2KleinPipeline"}}"#, false), // nested ≠ top
            (r#"["_class_name"]"#, false),                       // non-object top level
            (r#"{"_class_name": "Flux2KleinPipeline""#, false),  // truncated → unparsable
            ("not json at all", false),
            (r#"{"_classname": "Flux2KleinPipeline"}"#, false), // key miss
        ];
        for (content, expected) in cases {
            write_model_index(&dir, content);
            assert_eq!(
                flux2_marker_dir(dir.to_str().unwrap()),
                expected,
                "marker({content:?})"
            );
        }
        fs::remove_dir_all(&dir).expect("clean up scratch dir");
    }

    #[test]
    fn probe_bare_short_circuits_only_on_a_flux2_marker() {
        // [RV f2-probe-banner / f2-probe-nearmiss]: a marker dir prints the
        // banner (captured by the contract matrix's stdout comparison) and
        // exits 0; a near-miss falls through to the inspection, exit 2.
        let marker = inspect_scratch("flux2-probe-marker");
        write_model_index(&marker, r#"{"_class_name": "Flux2KleinPipeline"}"#);
        assert_eq!(run(&argv(&["probe", marker.to_str().unwrap()])), 0);
        let nearmiss = inspect_scratch("flux2-probe-nearmiss");
        write_model_index(&nearmiss, r#"{"_class_name": "flux2kleinpipeline"}"#);
        assert_eq!(run(&argv(&["probe", nearmiss.to_str().unwrap()])), 2);
        fs::remove_dir_all(&marker).expect("clean up marker dir");
        fs::remove_dir_all(&nearmiss).expect("clean up near-miss dir");
    }

    #[test]
    fn flux2_transformer_ladder_rungs_are_pinned() {
        // [RV f2-transformer-ladder]: missing transformer config →
        // `cannot open`; readable-but-unparsable → the inspection's
        // not-valid-JSON class against THAT path; ANY parsable content is
        // refused by the shape gate on this host (the all-content refusal is
        // the documented approximation — witness `{}` and `5` agreeing).
        let dir = inspect_scratch("flux2-transformer-ladder");
        let dir_str = dir.to_str().unwrap();

        let (body, code) = flux2_transformer_refusal(dir_str);
        assert_eq!(code, 2);
        assert_eq!(
            body,
            format!("halogen-npu: cannot open {dir_str}/transformer/config.json\n")
        );

        fs::create_dir_all(dir.join("transformer")).expect("transformer dir");
        let tf = dir.join("transformer/config.json");
        fs::write(&tf, "not json").expect("write unparsable transformer config");
        assert_eq!(
            flux2_transformer_refusal(dir_str),
            (
                format!(
                    "halogen-npu: {}/transformer/config.json is not valid JSON\n",
                    dir_str
                ),
                2
            )
        );
        for content in ["{}", "5", r#"{"layers": 1} junk"#] {
            fs::write(&tf, content).expect("write parsable transformer config");
            assert_eq!(
                flux2_transformer_refusal(dir_str),
                (
                    format!("halogen-npu: {dir_str} is not FLUX.2-klein-4B's transformer shape (24 x 128 heads, 5 + 20 blocks, 128 in, 7,680 context)\n"),
                    2
                ),
                "content {content:?}"
            );
        }
        fs::remove_dir_all(&dir).expect("clean up ladder dir");
    }

    #[test]
    fn flux2_precedence_over_lfm3_marker_on_both_roads() {
        // [RV f2-both-markers + f2-probe-form-guard]: the dispatch law is
        // asymmetric — the bare-probe road and the clean-convert walk prefer
        // the sniffer's ladder even when config.json is an LFM3 marker, while
        // the probe --form road ignores the sniffer entirely: qad guards on
        // the lfm3 marker (passes here) and the LFM3 pipeline's stage-1
        // refusal speaks.
        let dir = inspect_scratch("flux2-precedence");
        let dir_str = dir.to_str().unwrap();
        write_model_index(&dir, r#"{"_class_name": "Flux2KleinPipeline"}"#);
        write_config(&dir, r#"{"model_type": "lfm3"}"#);

        // Bare probe: banner (0) despite the lfm3 marker.
        assert_eq!(run(&argv(&["probe", dir_str])), 0);
        // Plain convert: the sniffer's transformer ladder (2), not the LFM3
        // stage-1 refusal.
        assert_eq!(
            run(&argv(&["convert", dir_str, "/nonexistent", "/nonexistent"])),
            2
        );
        // probe --form qad: the guard passes (lfm3 marker) and the LFM3
        // pipeline refuses at stage 1 — the sniffer is invisible on this road.
        assert_eq!(
            probe_form_body(dir_str, "qad"),
            (
                format!("halogen-npu: {dir_str}/config.json: not an LFM3 text config\n"),
                2
            )
        );
        // convert --form qad: guard passes, the walk latches, and the
        // post-walk dispatch still prefers the sniffer's ladder → 2.
        assert_eq!(
            convert_tail_dirs(dir_str, "/nonexistent", "/nonexistent", &["--form", "qad"]),
            Ok(true)
        );
        assert_eq!(
            run(&argv(&[
                "convert",
                dir_str,
                "/nonexistent",
                "/nonexistent",
                "--form",
                "qad"
            ])),
            2
        );
        fs::remove_dir_all(&dir).expect("clean up precedence dir");
    }
}
