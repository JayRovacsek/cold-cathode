//! `halogen-tools` implementation library (plan §3: `cc-halogen-tools` →
//! `halogen-tools`). The binary target (`src/main.rs`) is a thin wrapper over
//! this crate so the contract-test harness can depend on it and receive
//! `CARGO_BIN_EXE_halogen-tools`.
//!
//! Contract baseline: halogen-flash-server **v0.22.3** (previous baseline
//! v0.20.5; the 2026-12-14 bump re-derived every observable string from live
//! captures — spec `docs/analysis/specs/halogen-tools.md`, "Baseline change").
//! Facts are marked [RV] (runtime-verified on this host against the reference
//! binary) or [D] (decompile-derived, execution not observed). Depth that
//! needs a real `.hgn`/GGUF/GPU is deferred and listed in the spec.
//!
//! Verb dispatch is an exact, case-sensitive match on `argv[1]`; the help
//! aliases (`--help`, `-h`, `help`) are checked only after the verbs, and
//! `--version` is *not* a version flag (it is an unknown verb). Every
//! program-name string in this binary is a literal — even the
//! `usage: halogen-tools …` lines do **not** interpolate `argv[0]` ([RV]
//! alien-symlink probe, `.tmp/drift-0.22.3/tools-new/runs/alt-alien-argv0`).

#![warn(unsafe_op_in_unsafe_fn)]

pub mod hgn;

/// Verbatim help block, printed to stderr on every help path (spec:
/// "Verbatim help text"; byte-identical for no-args, the help aliases and
/// the unknown-verb path [RV] 0.22.3). 2394 bytes including the trailing
/// newline.
const HELP: &str = "halogen-tools: the checkpoint tools\n  inspect FILE.hgn [--json] [--no-hash] [--threads N]\n  verify  FILE.hgn [--base BASE.hgn] [--card CARD.json] [--kind head|checkpoint|adapter] [--json]\n          [--file-hash] [--hash-base] [--threads N]\n  ppl     FILE --ids IDS.bin [--chunk 1024|8] [--out NLL.bin] [--vs OTHER [--vs-out NLL.bin]] [--pin-trunk 0|1]\n          [--ref-out REF.bin [--topk 128]]   write the distribution at every position (top-K, tail, argmax)\n          [--ref REF.bin [--per-pos P.bin]]  score against it: KL(ref || this), top-1 agreement, delta p(target)\n          [--rows-out ROWS.bin --rows LO-HI] the full fp32 logits of positions [LO, HI)\n          [--worst N]                         with --ref: the N positions the two files disagree on most, as ids\n          [--json]                            one object on stdout (the prose goes to stderr)\n          [--seq N]                           a longer corpus is scored as consecutive sequences of this length\n                                              (default: the model's native context)\n  niah    FILE --manifest CASES.tsv [--out DIR] [--max-tok N] [--pin-trunk 0|1]\n  paired  A.bin B.bin [--label-a X] [--label-b Y] [--json]\n  head-dump   FILE --rows ROWS.hkr --out DIR [--max-tok N]      a draft head's training data\n  head-rounds FILE --prompts P.hkp --out LOG [--gen N] [--depth D] [--head H.hgn]  a draft head's calibration rounds\n  head-file   FILE [--with-table] [--base CK]   exit 0 when every entry is a draft-head tensor (and the five calibration tables are there;\n                                    and the engine takes every entry over the checkpoint CK)\n  route-count FILE --rows ROWS.hkr --buckets B.hpb --out OUT.hpc [--max-tok N]   routing counts (halogen profile)\n  gguf-type   FILE                     a GGUF's general.file_type (the entrypoint's memory estimate)\n  calibrate FILE --corpus C.st[,C.st] --hessians OUT.st [--moe-dump DIR [--moe-layers all|LIST]] [--docs N]\n            [--max-tok N]   the trunk Hessians and the experts' dump from the engine's own forward\n  draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N]   the draft head's per-stream lists from a model's own replies\n  head-calibrate HEAD --rounds G.log [--rounds-sampled S.log] --out OUT   the head's cost-rule table from its rounds\n  head-extract CHECKPOINT --out HEAD.hgn   the draft head inside a checkpoint, as a head file\n";

const USAGE_INSPECT: &str = "usage: inspect FILE.hgn [--json] [--no-hash] [--threads N]";
const USAGE_VERIFY: &str = "usage: verify FILE.hgn [--base BASE.hgn] [--card CARD.json] [--kind head|checkpoint|adapter] [--json] [--file-hash] [--hash-base] [--served CK.hgn] [--threads N]";
const USAGE_PPL: &str = "usage: ppl FILE --ids IDS.bin [--chunk 1024|8] [--out NLL.bin] [--vs OTHER [--vs-out NLL.bin]] [--pin-trunk 0|1] [--ref-out REF.bin [--topk K]] [--ref REF.bin [--per-pos P.bin]] [--rows-out ROWS.bin --rows LO-HI]";
const USAGE_NIAH: &str =
    "usage: niah FILE --manifest CASES.tsv [--out DIR] [--max-tok N] [--pin-trunk 0|1]";
const USAGE_PAIRED: &str = "usage: paired A.bin B.bin [--label-a X] [--label-b Y] [--json]";

/// 0.22.3 new-verb surfaces. The four bare grammar lines carry **no**
/// `usage:` prefix ([RV] captures); `gguf-type`, `draft-vocab`,
/// `head-calibrate` and `head-extract` do, the latter three with embedded
/// explanatory lines.
const USAGE_HEAD_DUMP: &str = "head-dump FILE --rows ROWS.hkr --out DIR [--max-tok N]";
const USAGE_HEAD_ROUNDS: &str = "head-rounds FILE --prompts PROMPTS.hkp --out LOG [--gen 384] [--depth 7] [--head HEAD.hgn] [--temperature T [--top-k K] [--top-p P] [--seed S]]";
const USAGE_HEAD_FILE: &str = "head-file FILE [--with-table] [--base CHECKPOINT]";
const USAGE_ROUTE_COUNT: &str =
    "route-count FILE --rows ROWS.hkr --buckets B.hpb --out OUT.hpc [--max-tok N]";
const USAGE_GGUF_TYPE: &str = "usage: gguf-type FILE   (a GGUF's general.file_type)";
const USAGE_CALIBRATE: &str = "calibrate FILE.hgn --corpus C.st[,C.st] --hessians OUT.st [--moe-dump DIR [--moe-layers all|LIST]] [--docs N] [--max-tok N]";
const USAGE_DRAFT_VOCAB: &str = "usage: halogen-tools draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N] [--added FIRST:END] [--vocab V]\n  ROWS: JSON lines with \"cat\" and \"ids\" (a model's own replies; plain text, gunzip first)\n  --vocab-id N  write version 2 naming vocabulary N (1 = the 248,320-id Qwen3.8 / Qwen4 vocabulary);\n                default version 1 (no tag), what every engine before it reads\n  --added A:B   the added tokens [A, B) that lead every list (default 248044:248077)\n  --vocab V     the vocabulary size (default 248320)\n";
const USAGE_HEAD_CALIBRATE: &str = "usage: halogen-tools head-calibrate HEAD.hgn [--rounds G.log] [--rounds-sampled S.log] --out OUT.hgn\n  the head's cost-rule calibration fitted on its own rounds logs (`head-rounds`); OUT = the head with it\n";
const USAGE_HEAD_EXTRACT: &str = "usage: halogen-tools head-extract CHECKPOINT --out HEAD.hgn";

/// The engine-construction refusal every GPU-less host prints before any
/// checkpoint is opened: `ppl` and `niah` both reach it once argument
/// validation passes ([RV] capture cases 47/48/51 and 173; the string is a
/// literal in the binary's `.rodata`).
const ROCM_GATE: &str = "halogen: ROCm reports no GPU in this container, so there is nothing to run on. Pass the GPU in (--device /dev/kfd --device /dev/dri), and if HIP_VISIBLE_DEVICES or ROCR_VISIBLE_DEVICES is set in the environment, unset it.";

/// The shared ids-word vocabulary bound for `ppl` and `niah`: the ids file
/// is read as raw little-endian u32 words and the FIRST word AT OR ABOVE
/// 248320 refuses ([RV] re-derived in BOTH directions on 2026-12-29: 248319
/// — the largest legal word — passes and 248320 is the first outlaw word on
/// both verbs; the bound is the nominal vocabulary SIZE, so the legal range
/// is [0, 248319]). The earlier "strictly above" reading (2026-12-15) came
/// from a bisection that never probed its own lower edge, and from two
/// mis-encoded single-word probes masked by the count floor — see the spec's
/// "Baseline change" item 4. Refusals render the word signed, exactly
/// as C `%d` reinterprets it (`0x80000000` printed `-2147483648`). The
/// message constant names 248320 cosmetically on both verbs.
const NIAH_VOCABULARY: u32 = 248320;

/// `draft-vocab` defaults ([RV] usage text + the substituted message of
/// capture case 127).
const DV_ADDED_DEFAULT: (u64, u64) = (248044, 248077);
const DV_VOCAB_DEFAULT: i64 = 248_320;
/// Required row categories, in the reference's reporting order (the parenthetical
/// of the refusal names exactly these three [RV] capture case 123; the
/// multilingual list arithmetic beyond presence stays deferred).
const DV_REQUIRED_CATEGORIES: [&str; 3] = ["chat-en", "code", "agent"];

/// The seventeen output streams in write order, each with its canonical
/// per-list requirement (the base-count threshold behind the informational
/// shortfalls; decoded from the static table at `FUN_0702bc30` + the wave-5
/// probe ladder, 2026-12-29). The plain `code` category feeds the shared
/// pool but the `code` stream itself reads `chat-code`.
const DV_STREAMS: [(&str, u64); 17] = [
    ("en", 48_049),
    ("ar", 32_000),
    ("de", 48_000),
    ("es", 48_000),
    ("fr", 48_000),
    ("hi", 32_000),
    ("id", 48_000),
    ("it", 48_000),
    ("ja", 32_000),
    ("ko", 48_000),
    ("pt", 48_000),
    ("ru", 48_000),
    ("th", 40_000),
    ("tr", 48_000),
    ("vi", 32_000),
    ("zh", 24_000),
    ("code", 48_049),
];

/// Insertion order of the trio groups into the shared pool, ahead of the
/// chat-en feed — witnessed by the wave-1/5 payload heads (`[10, 8, 9,
/// 1000, …]` for agent/code/chat-en rows, file order irrelevant: capture
/// case w2 reverses the file and the payload is byte-identical).
const DV_GROUP_ORDER: [&str; 3] = ["agent", "code", "chat-en"];

/// Dispatch on `argv[1]` and return the process exit code. `argv` includes
/// `argv[0]` (the program path as invoked), matching the reference's `argc`/
/// `argv` layout.
pub fn run(argv: &[String]) -> i32 {
    // argc < 2 → help to stderr, exit 2 (spec: "Dispatch rules" [RV]).
    let Some(verb) = argv.get(1) else {
        eprint!("{HELP}");
        return 2;
    };
    match verb.as_str() {
        // Verbs are matched first (exact, case-sensitive), then the help
        // aliases, then everything else is an unknown verb [D order, RV set].
        "inspect" => inspect(argv),
        "verify" => verify(argv),
        "ppl" => ppl(argv),
        "niah" => niah(argv),
        "paired" => paired(argv),
        "head-dump" => head_dump(argv),
        "head-rounds" => head_rounds(argv),
        "head-file" => head_file(argv),
        "route-count" => route_count(argv),
        "gguf-type" => gguf_type(argv),
        "calibrate" => calibrate(argv),
        "draft-vocab" => draft_vocab(argv),
        "head-calibrate" => head_calibrate(argv),
        "head-extract" => head_extract(argv),
        "--help" | "-h" | "help" => {
            eprint!("{HELP}");
            0
        }
        other => {
            eprintln!("halogen-tools: unknown verb '{other}'");
            eprint!("{HELP}");
            2
        }
    }
}

/// Print a per-verb usage block to stderr (usage strings embed the verb name,
/// never `argv[0]`, so no normalisation is needed).
fn usage(text: &str) -> i32 {
    eprint!("{text}");
    if !text.ends_with('\n') {
        eprintln!();
    }
    2
}

// ===========================================================================
// inspect
// ===========================================================================

/// `inspect FILE.hgn [--json] [--no-hash] [--threads N]`.
fn inspect(argv: &[String]) -> i32 {
    // FILE is the next argv word verbatim, even if it starts with `-`
    // (`inspect --json` → `cannot open --json`) [RV].
    let Some(file) = argv.get(2) else {
        return usage(USAGE_INSPECT);
    };
    let json = has_flag(argv, 2, "--json");
    let _no_hash = has_flag(argv, 2, "--no-hash");
    let _threads = parse_threads(argv);
    match hgn::load(file) {
        Err(err) => {
            eprintln!("{err}");
            2
        }
        Ok(ck) => {
            // Inspect-layer payload containment guard ([RV] capture cases
            // 137/152/153/160 reject, 161/165 accept): an entry whose payload
            // runs past the header-declared file size (@32) refuses with
            // `<name>: overlaps the next entry`, stderr, exit 1 — in both
            // prose and JSON mode. Equality is fine (the fc witness's
            // `data_offset + nbytes == declared` renders cleanly); multi-
            // violator ordering and the @24 interaction are deferred depth.
            // `head-file` demonstrably lacks this guard (case 156), so it
            // lives here, not in the shared loader.
            for entry in &ck.entries {
                if entry.data_offset() + entry.nbytes() > ck.declared_file_bytes {
                    eprintln!("{}: overlaps the next entry", entry.name());
                    return 1;
                }
            }
            let body = if json {
                hgn::inspect_json(file, &ck)
            } else {
                hgn::inspect_prose(file, &ck)
            };
            print!("{body}");
            if !json {
                // The pads verdict goes to stderr in prose mode only
                // ([RV]: the JSON captures carry an empty stderr).
                eprintln!("pads OK");
            }
            0
        }
    }
}

// ===========================================================================
// verify
// ===========================================================================

/// `verify FILE.hgn [--base …] [--card …] [--kind …] [--json] [--file-hash]
/// [--hash-base] [--served …] [--threads N]` — the 0.22.3 grammar.
///
/// Failure plumbing ([RV] capture round 2):
/// * flag pre-validation (`--kind` enum/value, `--card`/`--base`/`--served`
///   dangling) refuses with `verify: …` on stderr, exit 2, no stdout;
/// * loader failure → `FAIL <msg>` (or the JSON envelope) on stdout **plus**
///   `verify: REFUSED: <msg>` on stderr, exit 1;
/// * post-load prose mode enumerates structural problems (no stderr);
/// * post-load JSON mode reports the geometry-classification refusal on both
///   channels, exit 1. The prose/JSON asymmetry is captured verbatim and
///   mirrored mechanically; its design rationale is unknown.
fn verify(argv: &[String]) -> i32 {
    let Some(file) = argv.get(2) else {
        return usage(USAGE_VERIFY);
    };
    let _threads = parse_threads(argv);

    // Flag scan from argv[3]. Unknown `--` words are noise; `--threads`
    // consumes its value here so the value word is never mistaken for a
    // positional (the parser itself lives in `parse_threads`).
    let mut json = false;
    let mut index = 3;
    while index < argv.len() {
        match argv[index].as_str() {
            "--json" => {
                json = true;
                index += 1;
            }
            "--file-hash" | "--hash-base" => index += 1,
            "--kind" | "--card" | "--base" | "--served" => {
                let name = &argv[index][2..];
                let Some(value) = argv.get(index + 1) else {
                    eprintln!("verify: --{name} needs a value");
                    return 2;
                };
                if name == "kind" && !matches!(value.as_str(), "head" | "checkpoint" | "adapter") {
                    eprintln!("verify: --kind is head, checkpoint or adapter");
                    return 2;
                }
                index += 2;
            }
            "--threads" => index += 2,
            other if other.starts_with("--") => index += 1,
            _ => index += 1,
        }
    }

    match hgn::load(file) {
        Err(err) => {
            // REFUSED accompanies every loader-tier failure [RV].
            eprintln!("verify: REFUSED: {err}");
            if json {
                print!("{}", verify_json(&err));
            } else {
                println!("FAIL {err}");
            }
            1
        }
        Ok(ck) => {
            if json {
                // JSON mode refuses at the geometry classification before any
                // structural check ([RV] capture cases 155/166).
                let reason = format!("{file}: {}", hgn::VERIFY_CLASSIFICATION_REFUSAL);
                eprintln!("verify: REFUSED: {reason}");
                print!("{}", verify_json(&reason));
                1
            } else {
                let problems = hgn::structural_problems(&ck);
                if problems.is_empty() {
                    // Unreachable on this host (deferred depth): kept for the
                    // eventual real-.hgn day.
                    println!("{}", hgn::verify_pass(file, &ck));
                    0
                } else {
                    let plural = if problems.len() == 1 { "" } else { "s" };
                    println!(
                        "FAIL {file}: {} problem{plural}; the first: {}",
                        problems.len(),
                        problems[0]
                    );
                    for problem in &problems {
                        println!("  {problem}");
                    }
                    1
                }
            }
        }
    }
}

/// Pretty-printed `halogen.verify-static` failure envelope (2-space indent,
/// trailing newline; [RV] capture cases 25/38/39/155/166). `reason` is
/// inserted raw — no escaping was observable in the captured class — and
/// already carries the file path from the caller.
fn verify_json(reason: &str) -> String {
    format!(
        "{{\n  \"schema\": \"halogen.verify-static\",\n  \"schema_version\": 1,\n  \"tool\": {{\n    \"name\": \"halogen-tools verify\",\n    \"geometry\": \"flash_next\"\n  }},\n  \"checks\": [],\n  \"result\": \"FAIL\",\n  \"reason\": \"{reason}\"\n}}\n"
    )
}

// ===========================================================================
// ppl
// ===========================================================================

/// `ppl FILE --ids IDS.bin …` — argument validation; the engine construction
/// that follows is GPU-gated and refuses with `ROCM_GATE` on this host.
///
/// Ordering ([RV] capture round 2 cases 41–57 + the 2026-12-15 probe sweep
/// `.tmp/drift-0.22.3/tools-new/vocabprobe/`): scan-phase checks first — the
/// `--seq` range, the `--topk` range, the `--ref`/`--ref-out` exclusion and
/// the `--rows-out`/`--rows` and `--worst`/`--ref` pairings — each fires
/// BEFORE the ids file is opened; then the open; then the `need >= 2 ids and
/// chunk >= 1` floor (which is also where a junk `--chunk` lands, parsing to
/// 0); then the `--chunk` vs `--seq` comparison; then the ids-vocabulary
/// scan; and only last the engine gate. The checkpoint FILE itself is never
/// opened before the gate (case 47: an unreadable FILE still reaches the
/// ROCm refusal).
fn ppl(argv: &[String]) -> i32 {
    let Some(file) = argv.get(2) else {
        return usage(USAGE_PPL);
    };
    // `main` rejects a dash-leading FILE with the one-line usage [D].
    if file.starts_with('-') {
        return usage(USAGE_PPL);
    }
    // `--ids` is required (no text front end) [RV]; its value is the word
    // after the flag, scanned from argv[3] on [D].
    let Some(ids) = find_value(argv, 3, "--ids") else {
        eprintln!("ppl: --ids IDS.bin is required (a text front end is not built yet)");
        return 2;
    };
    // Scan-phase validation, ahead of any file access [RV]:
    // The 0.22.3 help text advertises "default: the model's native context",
    // but the numeric default is unchanged at 262144 ([RV] case 53).
    let seq = value(argv, "--seq").map_or(262144, |s| parse_int(s));
    if !(2..=1048576).contains(&seq) {
        eprintln!("ppl: --seq in [2, 1048576]");
        return 2;
    }
    if let Some(topk_raw) = value(argv, "--topk") {
        let topk = parse_int(topk_raw);
        if !(1..=4096).contains(&topk) {
            eprintln!("ppl: --topk in [1, 4096]");
            return 2;
        }
    }
    if value(argv, "--ref-out").is_some() && value(argv, "--ref").is_some() {
        eprintln!("ppl: --ref-out and --ref are one or the other");
        return 2;
    }
    if value(argv, "--rows-out").is_some() && value(argv, "--rows").is_none() {
        eprintln!("ppl: --rows-out needs --rows LO-HI");
        return 2;
    }
    if value(argv, "--worst").is_some() && value(argv, "--ref").is_none() {
        eprintln!("ppl: --worst needs --ref");
        return 2;
    }
    // Only now does the ids file open [RV].
    let Ok(ids_bytes) = std::fs::read(ids) else {
        eprintln!("cannot open {ids}");
        return 2;
    };
    let chunk = value(argv, "--chunk").map_or(1024, |s| parse_int(s));
    if ids_bytes.len() / 4 < 2 || chunk < 1 {
        eprintln!("need >= 2 ids and chunk >= 1");
        return 2;
    }
    if chunk > seq {
        eprintln!("ppl: --chunk {chunk} is larger than the sequence (--seq {seq})");
        return 2;
    }
    // The vocabulary scan closes the validation chain: first word at or
    // above the bound, prefixed `ppl: `, signed-rendered [RV].
    if let Some(violator) = first_vocab_violation(&ids_bytes) {
        eprintln!(
            "ppl: {ids} carries the id {}, outside the vocabulary of {NIAH_VOCABULARY}",
            violator as i32
        );
        return 2;
    }
    // Engine construction — GPU-gated. On a GPU-less host the reference
    // prints the ROCm refusal and exits 1 before touching the checkpoint
    // ([RV] case 47). Deeper (engine-present hosts) is deferred.
    eprintln!("{ROCM_GATE}");
    1
}

// ===========================================================================
// niah
// ===========================================================================

/// `niah FILE --manifest CASES.tsv …` — argument validation, then the
/// manifest parse ([RV] 0.22.3: a row needs at least three tab-separated
/// fields; field 2 is a binary ids file read as little-endian u32 words,
/// each checked AT OR ABOVE the 248320 bound — see `NIAH_VOCABULARY`),
/// then the GPU-gated engine. Unlike `ppl` there is no ids-count floor: a
/// single-word ids file reaches the gate ([RV] probe 2026-12-15).
fn niah(argv: &[String]) -> i32 {
    let Some(file) = argv.get(2) else {
        return usage(USAGE_NIAH);
    };
    // `main` rejects a dash-leading FILE with the one-line usage [D].
    if file.starts_with('-') {
        return usage(USAGE_NIAH);
    }
    let Some(manifest) = find_value(argv, 3, "--manifest") else {
        eprintln!(
            "niah: --manifest CASES.tsv is required (the battery builder is not in the image yet)"
        );
        return 2;
    };
    let Ok(manifest_bytes) = std::fs::read(manifest) else {
        eprintln!("cannot open {manifest}");
        return 2;
    };
    // The manifest opens before the FILE is touched, and its lines are parsed
    // before any `--max-tok` validation ([RV] cases 61/64/65).
    for line in split_manifest_lines(&manifest_bytes) {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 3 {
            eprintln!("bad manifest line: {line}");
            return 2;
        }
        let ids_path = fields[1];
        let Ok(ids_bytes) = std::fs::read(ids_path) else {
            eprintln!("cannot open {ids_path}");
            return 2;
        };
        if let Some(violator) = first_vocab_violation(&ids_bytes) {
            eprintln!(
                "{ids_path} carries the id {}, outside the vocabulary of {NIAH_VOCABULARY}",
                violator as i32
            );
            return 2;
        }
        // Field 3+ and the deeper manifest semantics stay deferred.
    }
    // Engine construction — the same GPU-gated refusal as `ppl`
    // ([RV] case 173).
    eprintln!("{ROCM_GATE}");
    1
}

/// Split manifest bytes into lines. Rust's `lines()` already absorbs the
/// conventional trailing newline; interior blank lines are kept (they fail
/// the <3-fields rule the same way the reference does on its first bad
/// line — blank-line parity beyond the witnessed class is unprobed).
fn split_manifest_lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::to_string)
        .collect()
}

/// The first little-endian u32 word AT OR ABOVE `NIAH_VOCABULARY` (the
/// nominal vocabulary size — largest legal word 248319), shared by the `ppl`
/// and `niah` scans ([RV] bidirectional re-derivation 2026-12-29).
/// Trailing bytes that do not fill a whole word are dropped, mirroring the
/// reference's floor-divided word count (partial-tail equivalence witnessed
/// for `ppl` on 2026-12-29 — an 11-byte file reaches the engine gate on both
/// binaries; the `niah` tail corner rides the same shared scan).
fn first_vocab_violation(bytes: &[u8]) -> Option<u32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|word| u32::from_le_bytes(*word))
        .find(|id| *id >= NIAH_VOCABULARY)
}

// ===========================================================================
// paired
// ===========================================================================

/// `paired A.bin B.bin [--label-a X] [--label-b Y] [--json]`.
fn paired(argv: &[String]) -> i32 {
    // Non-flag argv words are collected in order; `--label-a`/`--label-b`
    // consume the following word as their value (defaults `A`/`B` [D]),
    // `--json` is a flag and unknown `--` words are ignored [D].
    let mut positionals: Vec<&String> = Vec::new();
    let mut json = false;
    let mut label_a = "A".to_string();
    let mut label_b = "B".to_string();
    let mut index = 2;
    while index < argv.len() {
        let word = &argv[index];
        if word == "--json" {
            json = true;
            index += 1;
        } else if word == "--label-a" || word == "--label-b" {
            let label = if word == "--label-a" {
                &mut label_a
            } else {
                &mut label_b
            };
            if let Some(next) = argv.get(index + 1) {
                *label = next.clone();
            }
            index += 2;
        } else if word.starts_with("--") {
            index += 1;
        } else {
            positionals.push(word);
            index += 1;
        }
    }
    let (Some(a), Some(b)) = (positionals.first(), positionals.get(1)) else {
        return usage(USAGE_PAIRED);
    };
    // Unreadable inputs → `cannot open <path>` (stderr, exit 2) [RV]; A is
    // checked before B (case 172). Differs from `verify`, which prints
    // `FAIL …` on stdout and exits 1.
    let Ok(a_bytes) = std::fs::read(a) else {
        eprintln!("cannot open {a}");
        return 2;
    };
    let Ok(b_bytes) = std::fs::read(b) else {
        eprintln!("cannot open {b}");
        return 2;
    };
    let count = |bytes: &[u8]| bytes.len() / 4;
    let (na, nb) = (count(&a_bytes), count(&b_bytes));
    let n = na.min(nb);
    if n == 0 {
        eprintln!("paired: no positions");
        return 2;
    }
    let warn = (na != nb).then(|| format!("lengths differ ({na} / {nb}); using {n}"));
    let xs = scores(&a_bytes, n);
    let ys = scores(&b_bytes, n);
    let report = PairedReport::new(label_a, label_b, warn, xs, ys);
    if json {
        print!("{}", report.render_json());
    } else {
        print!("{}", report.render_prose());
    }
    0
}

/// First `n` f32 positions widened to f64.
fn scores(bytes: &[u8], n: usize) -> Vec<f64> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .take(n)
        .map(|chunk| f32::from_le_bytes(*chunk) as f64)
        .collect()
}

/// The paired comparison statistic set + both renderers. Every formatting
/// rule below was pinned against 0.22.3 captures (cases 71/72/143/144/
/// 150/151): C `printf` semantics, including `%+.2f`-style signed words for
/// non-finite values (`+nan`, `inf`), the `%.17g`-style JSON number
/// serialiser with trailing-zero stripping and explicit exponent signs, and
/// the fixed `%.4f`-free integer/plain mixing per field.
struct PairedReport {
    label_a: String,
    label_b: String,
    warning: Option<String>,
    n: usize,
    mean_a: f64,
    mean_b: f64,
    mean_diff: f64,
    se: f64,
    t: f64,
    ci_lo: f64,
    ci_hi: f64,
    ppl_ratio: f64,
    better: usize,
    worse: usize,
    tied: usize,
    better_label: String,
    worse_label: String,
    quartiles: Vec<(usize, f64, f64, f64, f64)>, // (count, a_mean, b_mean, diff, t)
}

impl PairedReport {
    fn new(
        label_a: String,
        label_b: String,
        warning: Option<String>,
        xs: Vec<f64>,
        ys: Vec<f64>,
    ) -> Self {
        let n = xs.len();
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let (mean_a, mean_b) = (mean(&xs), mean(&ys));
        let diffs: Vec<f64> = (0..n).map(|i| ys[i] - xs[i]).collect();
        let mean_diff = mean(&diffs);
        let var = if n > 1 {
            diffs
                .iter()
                .map(|d| (d - mean_diff) * (d - mean_diff))
                .sum::<f64>()
                / (n - 1) as f64
        } else {
            0.0
        };
        let se = (var / n as f64).sqrt();
        // `se` non-positive (zero or any NaN — the IEEE comparisons are false
        // for both) yields the positive-NaN word constant: the captured
        // `t = +nan` for identical arms, and every crafted ±inf/NaN arm's
        // `+nan` t-cell regardless of the mean's own sign ([RV]
        // `.tmp/tools-parity/ref-captures/ref`, 2026-12-29 parity lane;
        // decompile confirmation pending — the guard shape is indistinguishable
        // from plain division on the finite class only).
        let t = if se > 0.0 { mean_diff / se } else { f64::NAN };
        // The counter law is PLAIN IEEE C comparisons, not a total order:
        // `d < 0` counts B-better, `else d > 0` counts B-worse, EVERYTHING
        // ELSE (including both NaN orientations and ±0) is tied [RV nn/pn
        // captures — the port's former `total_cmp` counted NaN diffs as
        // better/worse and flipped the direction label].
        let (mut better, mut worse, mut tied) = (0usize, 0usize, 0usize);
        for d in &diffs {
            if *d < 0.0 {
                better += 1;
            } else if *d > 0.0 {
                worse += 1;
            } else {
                tied += 1;
            }
        }
        let (better_label, worse_label) = if better >= worse {
            (label_b.clone(), label_a.clone())
        } else {
            (label_a.clone(), label_b.clone())
        };
        // The PPL ratio is exp(mean_b − mean_a) — not a raw sums ratio: the
        // identical-junk witness prints 1.00000 where sums-of-garbage would
        // be inf/inf ([RV] case 71).
        let ppl_ratio = (mean_b - mean_a).exp();
        // Quartile buckets: sort positions by A's own NLL ASCENDING with a C
        // `(a>b)-(a<b)`-shaped comparator — NaN participates as EQUAL to
        // everything (partial_cmp's None → Ordering::Equal) and the stable
        // sort keeps comparator-equal elements in input order [RV: the crafted
        // ±NaN arms settle their NaN element into bucket Q1 exactly when it
        // leads the file, mirroring glibc qsort's merge behaviour on this
        // host]. Split by integer division lo = i*n/4 (n=11 → 2/3/3/3; n=10
        // → 2/3/2/3 [RV] cases 143/150); EMPTY buckets (k == 0) are
        // suppressed at RENDER time in both modes, JSON keeping the original
        // Q numbering ([RV] n2-inf pair: only Q2/Q4 rows/entries appear).
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&i, &j| {
            xs[i]
                .partial_cmp(&xs[j])
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let quartiles = (0..4)
            .map(|q| {
                let lo = q * n / 4;
                let hi = (q + 1) * n / 4;
                let members = &order[lo..hi];
                let k = members.len();
                let a_mean = if k == 0 {
                    0.0
                } else {
                    members.iter().map(|&i| xs[i]).sum::<f64>() / k as f64
                };
                let b_mean = if k == 0 {
                    0.0
                } else {
                    members.iter().map(|&i| ys[i]).sum::<f64>() / k as f64
                };
                let bucket_diffs: Vec<f64> = members.iter().map(|&i| ys[i] - xs[i]).collect();
                let bdiff_mean = if k == 0 {
                    0.0
                } else {
                    bucket_diffs.iter().sum::<f64>() / k as f64
                };
                let bvar = if k > 1 {
                    bucket_diffs
                        .iter()
                        .map(|d| (d - bdiff_mean) * (d - bdiff_mean))
                        .sum::<f64>()
                        / (k - 1) as f64
                } else {
                    0.0
                };
                let bse = (bvar / k.max(1) as f64).sqrt();
                let bt = if bse > 0.0 {
                    bdiff_mean / bse
                } else {
                    f64::NAN
                };
                (k, a_mean, b_mean, bdiff_mean, bt)
            })
            .collect();
        Self {
            label_a,
            label_b,
            warning,
            n,
            mean_a,
            mean_b,
            mean_diff,
            se,
            t,
            ci_lo: mean_diff - 1.96 * se,
            ci_hi: mean_diff + 1.96 * se,
            ppl_ratio,
            better,
            worse,
            tied,
            better_label,
            worse_label,
            quartiles,
        }
    }

    fn render_prose(&self) -> String {
        let mut out = String::new();
        if let Some(w) = &self.warning {
            out.push_str(&format!("WARNING: {w}\n"));
        }
        out.push_str(&format!(
            "{:<9}mean NLL {}  PPL {}   ({} tokens)\n",
            self.label_a,
            c_cell(self.mean_a, 5, false),
            c_cell(self.mean_a.exp(), 4, false),
            self.n
        ));
        out.push_str(&format!(
            "{:<9}mean NLL {}  PPL {}\n",
            self.label_b,
            c_cell(self.mean_b, 5, false),
            c_cell(self.mean_b.exp(), 4, false)
        ));
        out.push_str(&format!(
            "paired {}-{}: mean {} nats  t = {}  95% CI [{}, {}]  PPL ratio {}  {} better on {} / worse on {} / tied {}\n",
            self.better_label,
            self.worse_label,
            c_cell(self.mean_diff, 5, true),
            c_cell(self.t, 2, true),
            c_cell(self.ci_lo, 5, true),
            c_cell(self.ci_hi, 5, true),
            c_cell(self.ppl_ratio, 5, false),
            self.better_label,
            self.better,
            self.worse,
            self.tied
        ));
        // Band table: the 0.22.3 capture shows a single full-range band; the
        // multi-band segmentation rule is deferred depth. Band t matches the
        // global paired t on every witness (local-vs-global indistinguishable
        // at one band — noted in the spec). Every numeric cell is separated
        // by a literal triple space; widths only pad narrow values. The
        // header's NLL columns interpolate the LABELS, not hard-coded A/B
        // ([RV] labels-custom probe: `  band             n   ALPHA NLL   BETA
        // NLL   paired diff      t`).
        out.push_str(&format!(
            "  band             n   {} NLL   {} NLL   paired diff      t\n",
            self.label_a, self.label_b
        ));
        out.push_str(&format!(
            "  [{lo:>6},{hi:>6}) {n:>6}   {}   {}   {}   {}\n",
            c_cell(self.mean_a, 4, false),
            c_cell(self.mean_b, 4, false),
            c_cell(self.mean_diff, 5, true),
            c_cell(self.t, 2, true),
            lo = 0usize,
            hi = self.n,
            n = self.n,
        ));
        // The quartile paragraph is a fixed two-line literal whose first line
        // interpolates A's label ([RV] labels-custom: `by ALPHA's own NLL`).
        out.push_str(&format!(
            "  NLL quartile (by {}'s own NLL; regression to the mean puts a small spurious\n   gain in the high quartiles, measured at 0.002 nats t 6 on arms that are identical)\n",
            self.label_a
        ));
        out.push_str(&format!(
            "  NLL quartile      n   {} NLL   {} NLL     diff        t\n",
            self.label_a, self.label_b
        ));
        for (q, (count, a_mean, b_mean, diff, tq)) in self.quartiles.iter().enumerate() {
            // Zero-count buckets are suppressed entirely (reference law [RV] —
            // both modes; the JSON branch below keeps the original Q index).
            if *count == 0 {
                continue;
            }
            out.push_str(&format!(
                "  {label:<21}{count}   {}   {}   {}   {}\n",
                c_cell(*a_mean, 4, false),
                c_cell(*b_mean, 4, false),
                c_cell(*diff, 5, true),
                c_cell(*tq, 2, true),
                label = format!("Q{}", q + 1),
                count = count,
            ));
        }
        out
    }

    fn render_json(&self) -> String {
        // The JSON serialisation law ([RV] captures 71/72/144/151 + the
        // crafted-arm probes): EVERY numeric field serialises through the
        // %.17g-style formatter when finite and as the bare word `null`
        // otherwise — means, PPLs, diffs, se/t, both CI ends, the ratio and
        // every band/quartile cell alike. The quartile ARRAY drops
        // zero-count buckets exactly like the prose (original Q numbering
        // preserved on the survivors).
        let jnum = |v: f64| {
            if v.is_finite() {
                fmt_g(v)
            } else {
                "null".to_string()
            }
        };
        let arm_json = |label: &str, mean: f64| {
            format!(
                "{{\"label\":\"{label}\",\"n\":{},\"mean_nll\":{},\"ppl\":{}}}",
                self.n,
                jnum(mean),
                jnum(mean.exp())
            )
        };
        let bands = format!(
            "{{\"n\":{},\"a_nll\":{},\"b_nll\":{},\"diff\":{},\"t\":{},\"lo\":0,\"hi\":{}}}",
            self.n,
            jnum(self.mean_a),
            jnum(self.mean_b),
            jnum(self.mean_diff),
            jnum(self.t),
            self.n,
        );
        let quartiles: Vec<String> = self
            .quartiles
            .iter()
            .enumerate()
            .filter(|(_, (count, ..))| *count != 0)
            .map(|(q, (count, a_mean, b_mean, diff, tq))| {
                format!(
                    "{{\"n\":{count},\"a_nll\":{},\"b_nll\":{},\"diff\":{},\"t\":{},\"q\":{}}}",
                    jnum(*a_mean),
                    jnum(*b_mean),
                    jnum(*diff),
                    jnum(*tq),
                    q + 1
                )
            })
            .collect();
        let warning = match &self.warning {
            Some(w) => format!("\"{w}\""),
            None => "null".to_string(),
        };
        format!(
            "{{\"tool\":\"halogen-tools paired\",\"warning\":{},\"a\":{},\"b\":{},\
             \"paired\":{{\"n\":{},\"mean_diff\":{},\"se\":{},\"t\":{},\"ci95\":[{},{}],\
             \"ppl_ratio\":{},\"better\":{},\"worse\":{},\"tied\":{}}},\
             \"bands\":[{}],\"nll_quartiles\":[{}]}}\n",
            warning,
            arm_json(&self.label_a, self.mean_a),
            arm_json(&self.label_b, self.mean_b),
            self.n,
            jnum(self.mean_diff),
            jnum(self.se),
            jnum(self.t),
            jnum(self.ci_lo),
            jnum(self.ci_hi),
            jnum(self.ppl_ratio),
            self.better,
            self.worse,
            self.tied,
            bands,
            quartiles.join(","),
        )
    }
}

/// The C `printf` cell emulation every paired numeric field renders through
/// ([RV] captures + the 2026-12-29 parity lane's crafted ±inf/NaN arms,
/// `.tmp/tools-parity/ref-captures/ref/`): finite values print plainly with
/// the field's precision and optional `+` sign; non-finite values print the
/// glibc WORDS — `nan`/`inf` unsigned, `-nan`/`-inf` whenever the value's
/// SIGN BIT is set (a negative NaN really prints `-nan`), and a `+`-flagged
/// field prepends `+` to a sign-bit-clear non-finite (`+nan`, `+inf`).
/// Width/alignment are the caller's business (column overflow eats no
/// separator — the wide `-281474976710656.00000` diff cell proves it).
fn c_cell(v: f64, places: usize, plus: bool) -> String {
    if v.is_nan() || v.is_infinite() {
        let word = if v.is_nan() { "nan" } else { "inf" };
        if v.is_sign_negative() {
            format!("-{word}")
        } else if plus {
            format!("+{word}")
        } else {
            word.to_string()
        }
    } else if plus {
        format!("{v:+.places$}")
    } else {
        format!("{v:.places$}")
    }
}

/// Emulates C `printf("%.17g", x)` for the JSON number fields: 17 significant
/// digits, fixed notation when the decimal exponent lies in `[-4, 17)`,
/// scientific otherwise, trailing zeros stripped, exponent always signed and
/// at least two digits ([RV] against every numeric literal in captures
/// 71/72/144/151: `6`, `1.5`, `0.5`, `403.42879349273511`,
/// `6.6710924824164298e+33`, `2.446067243357927e+34`, `2.0660470772691366e-19`).
fn fmt_g(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    debug_assert!(x.is_finite());
    let negative = x.is_sign_negative();
    let ax = x.abs();
    let sci = format!("{ax:.16e}"); // 17 significant digits
    let (mantissa, exponent) = sci.split_once('e').expect("e in exponent form");
    let exponent: i32 = exponent.parse().expect("integer exponent");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let out = if !(-4..17).contains(&exponent) {
        // Scientific: d.ddd…e±NN.
        let mut frac = digits[1..].to_string();
        while frac.ends_with('0') {
            frac.pop();
        }
        let head = if frac.is_empty() {
            digits[..1].to_string()
        } else {
            format!("{}.{}", &digits[..1], frac)
        };
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{head}e{sign}{:02}", exponent.abs())
    } else {
        // Fixed notation.
        let int_part: String = if exponent >= 0 {
            let take = usize::try_from(exponent + 1).expect("small exponent");
            if digits.len() >= take {
                digits[..take].to_string()
            } else {
                format!("{digits}{}", "0".repeat(take - digits.len()))
            }
        } else {
            "0".to_string()
        };
        let frac_full: String = if exponent >= 0 {
            let take = usize::try_from(exponent + 1).expect("small exponent");
            digits.get(take..).unwrap_or("").to_string()
        } else {
            // Negative exponent (< -0 i.e. ≤ -1… within [-4,-1]): leading zeros.
            format!("{}{}", "0".repeat((-exponent - 1) as usize), digits)
        };
        let mut frac = frac_full;
        while frac.ends_with('0') {
            frac.pop();
        }
        if frac.is_empty() {
            int_part
        } else {
            format!("{int_part}.{frac}")
        }
    };
    if negative {
        format!("-{out}")
    } else {
        out
    }
}

// ===========================================================================
// head-dump / head-rounds / head-file / route-count / gguf-type / calibrate
// ===========================================================================

/// Shared scan for the new verbs: positional words (in order) plus exact
/// flag→value extractions. Unknown `--` words are noise ([D] scanner habit
/// shared with `paired`).
struct ScannedArgs {
    positionals: Vec<String>,
    rows: Option<String>,
    out: Option<String>,
    prompts: Option<String>,
    buckets: Option<String>,
    corpus: Option<String>,
    hessians: Option<String>,
    max_tok: Option<String>,
    gen: Option<String>,
    depth: Option<String>,
    head: Option<String>,
    rounds: Option<String>,
    rounds_sampled: Option<String>,
    vocab_id: Option<String>,
    added: Option<String>,
    vocab: Option<String>,
    label_a: Option<String>,
    label_b: Option<String>,
}

fn scan_flags(argv: &[String], from: usize) -> ScannedArgs {
    let mut acc = ScannedArgs {
        positionals: Vec::new(),
        rows: None,
        out: None,
        prompts: None,
        buckets: None,
        corpus: None,
        hessians: None,
        max_tok: None,
        gen: None,
        depth: None,
        head: None,
        rounds: None,
        rounds_sampled: None,
        vocab_id: None,
        added: None,
        vocab: None,
        label_a: None,
        label_b: None,
    };
    let mut index = from;
    while index < argv.len() {
        let word = argv[index].as_str();
        let next = || argv.get(index + 1).cloned();
        match word {
            "--rows" => acc.rows = next(),
            "--out" => acc.out = next(),
            "--prompts" => acc.prompts = next(),
            "--buckets" => acc.buckets = next(),
            "--corpus" => acc.corpus = next(),
            "--hessians" => acc.hessians = next(),
            "--max-tok" => acc.max_tok = next(),
            "--gen" => acc.gen = next(),
            "--depth" => acc.depth = next(),
            "--head" => acc.head = next(),
            "--rounds" => acc.rounds = next(),
            "--rounds-sampled" => acc.rounds_sampled = next(),
            "--vocab-id" => acc.vocab_id = next(),
            "--added" => acc.added = next(),
            "--vocab" => acc.vocab = next(),
            "--label-a" => acc.label_a = next(),
            "--label-b" => acc.label_b = next(),
            other if other.starts_with("--") => {}
            _ => acc.positionals.push(word.to_string()),
        }
        index += if argv.get(index + 1).is_some_and(|v| v != "--") && is_value_flag(word) {
            2
        } else {
            1
        };
    }
    acc
}

fn is_value_flag(word: &str) -> bool {
    matches!(
        word,
        "--rows"
            | "--out"
            | "--prompts"
            | "--buckets"
            | "--corpus"
            | "--hessians"
            | "--max-tok"
            | "--gen"
            | "--depth"
            | "--head"
            | "--rounds"
            | "--rounds-sampled"
            | "--vocab-id"
            | "--added"
            | "--vocab"
            | "--label-a"
            | "--label-b"
    )
}

/// Check the four-byte magic of a side-car file, returning the reference's
/// error wording ([RV]: `not a HKR1 file` / `not a HKP1 file`).
fn check_magic(path: &str, bytes: &[u8], magic: &[u8; 4], label: &str) -> Result<(), String> {
    if bytes.len() < 4 || &bytes[0..4] != magic {
        return Err(format!("{path}: not a {label} file"));
    }
    Ok(())
}

/// `head-dump FILE --rows ROWS.hkr --out DIR [--max-tok N]` — the required
/// trio (plus a parsable `--max-tok` when present) gates to the bare usage
/// line; then the rows file is opened and HKR1-magic-checked **before** the
/// checkpoint is touched ([RV] cases 74–79, 132, 167). The training-data
/// dump itself needs a real HKR1/HGN stack — deferred.
fn head_dump(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    let Some(file) = scanned.positionals.first() else {
        return usage(USAGE_HEAD_DUMP);
    };
    let (Some(rows), Some(out_dir)) = (scanned.rows.as_deref(), scanned.out.as_deref()) else {
        return usage(USAGE_HEAD_DUMP);
    };
    if let Some(max_tok) = &scanned.max_tok {
        if parse_int(max_tok) < 1 {
            return usage(USAGE_HEAD_DUMP);
        }
    }
    let _ = (file, out_dir);
    let Ok(rows_bytes) = std::fs::read(rows) else {
        eprintln!("cannot open {rows}");
        return 2;
    };
    if let Err(err) = check_magic(rows, &rows_bytes, b"HKR1", "HKR1") {
        eprintln!("{err}");
        return 2;
    }
    // Deep stage (HKR1 parse → training-data dump) — deferred.
    2
}

/// `head-rounds FILE --prompts PROMPTS.hkp --out LOG […]` — same gate
/// shape; `--gen`/`--depth` junk values refuse to the usage line ([RV]
/// case 149); the prompts file is HKP1-magic-checked first ([RV] cases
/// 80–84, 168). Deeper calibration rounds — deferred.
fn head_rounds(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    let Some(file) = scanned.positionals.first() else {
        return usage(USAGE_HEAD_ROUNDS);
    };
    let (Some(prompts), Some(out_log)) = (scanned.prompts.as_deref(), scanned.out.as_deref())
    else {
        return usage(USAGE_HEAD_ROUNDS);
    };
    for numeric in [scanned.gen.as_deref(), scanned.depth.as_deref()]
        .into_iter()
        .flatten()
    {
        if parse_int(numeric) < 1 {
            return usage(USAGE_HEAD_ROUNDS);
        }
    }
    let _ = (file, out_log);
    let Ok(prompts_bytes) = std::fs::read(prompts) else {
        eprintln!("cannot open {prompts}");
        return 2;
    };
    if let Err(err) = check_magic(prompts, &prompts_bytes, b"HKP1", "HKP1") {
        eprintln!("{err}");
        return 2;
    }
    // Deep stage (HKP1 parse → calibration rounds) — deferred.
    2
}

/// `head-file FILE [--with-table] [--base CK]` — the shared loader's error
/// wording passes through verbatim on **stderr** with exit 1 ([RV] cases
/// 85–90, 131, 141/142/156); zero-tensor files say `holds no tensor`, and
/// every forged tensor is refused as `is not a draft-head tensor` (the
/// qualification predicate itself is deferred depth).
fn head_file(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    let Some(file) = scanned.positionals.first().cloned() else {
        return usage(USAGE_HEAD_FILE);
    };
    match hgn::load(&file) {
        Err(err) => {
            eprintln!("{err}");
            1
        }
        Ok(ck) => {
            if ck.entries.is_empty() {
                eprintln!("{file} holds no tensor");
                return 1;
            }
            let name = ck.entries[0].name();
            eprintln!("{file}: {name} is not a draft-head tensor");
            1
        }
    }
}

/// `route-count FILE --rows ROWS.hkr --buckets B.hpb --out OUT.hpc
/// [--max-tok N]` — required quad + parsable `--max-tok` gate to the usage
/// line; the rows file is HKR1-checked first ([RV] cases 91–94, 148). The
/// buckets magic wording was never observable — not invented.
fn route_count(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    let Some(file) = scanned.positionals.first() else {
        return usage(USAGE_ROUTE_COUNT);
    };
    let (Some(rows), Some(buckets), Some(out_hpc)) = (
        scanned.rows.as_deref(),
        scanned.buckets.as_deref(),
        scanned.out.as_deref(),
    ) else {
        return usage(USAGE_ROUTE_COUNT);
    };
    if let Some(max_tok) = &scanned.max_tok {
        if parse_int(max_tok) < 1 {
            return usage(USAGE_ROUTE_COUNT);
        }
    }
    let _ = (file, buckets, out_hpc);
    let Ok(rows_bytes) = std::fs::read(rows) else {
        eprintln!("cannot open {rows}");
        return 2;
    };
    if let Err(err) = check_magic(rows, &rows_bytes, b"HKR1", "HKR1") {
        eprintln!("{err}");
        return 2;
    }
    // Deep stage (buckets/HPC stack) — deferred.
    2
}

/// `gguf-type FILE` — the usage line for no positional; with any FILE the
/// 0.22.3 reference on this host is silent and exits 1 for every input class
/// probed (nonexistent, junk, minimal GGUF, 69-byte stub — [RV] cases
/// 95–99). Printing the actual `general.file_type` needs a full model GGUF
/// with the metadata KV section — deferred depth.
fn gguf_type(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    if scanned.positionals.is_empty() {
        return usage(USAGE_GGUF_TYPE);
    }
    1
}

/// Corpus minimum-length gate for `calibrate`: the 14-byte witness refuses
/// with `bad header length`; the true threshold is unobservable (no valid
/// `.st` exists on this host), so the port mirrors the witnessed refusal
/// class with a `< 16`-byte rule (noted in the spec).
const CALIBRATE_CORPUS_MIN_BYTES: usize = 16;

/// `calibrate FILE.hgn --corpus C.st[,C.st] --hessians OUT.st […]` — the
/// FILE+corpus+hessians presence gate; then the corpus is opened and
/// length-checked **before** the checkpoint ([RV] cases 100–104, 174: the
/// unreadable-corpus wording carries the `calibrate:` prefix). Hessians,
/// MoE dump and the engine forward pass — deferred.
fn calibrate(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    let Some(file) = scanned.positionals.first() else {
        return usage(USAGE_CALIBRATE);
    };
    let (Some(corpus), Some(hessians)) = (scanned.corpus.as_deref(), scanned.hessians.as_deref())
    else {
        return usage(USAGE_CALIBRATE);
    };
    let _ = (file, hessians);
    let Ok(corpus_bytes) = std::fs::read(corpus) else {
        eprintln!("calibrate: {corpus}: cannot open");
        return 2;
    };
    if corpus_bytes.len() < CALIBRATE_CORPUS_MIN_BYTES {
        eprintln!("calibrate: {corpus}: bad header length");
        return 2;
    }
    // Deep stage (.st parse → Hessians/experts dump) — deferred.
    2
}

// ===========================================================================
// draft-vocab
// ===========================================================================

/// `draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N] [--added FIRST:END]
/// [--vocab V]` — full behavioural port of the 0.22.3 handler
/// (`FUN_0702bc30`, Ghidra snapshot `ht-analysis.snapshot`; evidence
/// `docs/analysis/evidence/halogen-tools/draft-vocab/`). Pipeline order, all
/// [RV]-proved by the wave-5 ladder (`.tmp/tools-parity/dv5-manifest.tsv`,
/// 46 cases; reference captures in `.tmp/tools-parity/ref-captures/dv5ref/`):
///
/// 1. Argument scan — `-h`/`--help`/no positionals → usage, rc 2; an unknown
///    `--word` **or a value flag starved of its value word** (e.g. a dangling
///    `--added`) → `draft-vocab: unknown option X` + usage, rc 2
///    (captured cases w29/w30). The first positional is OUT, the rest are
///    rows files.
/// 2. Numeric options parse with C-`strto LL` prefix semantics (junk suffix
///    discarded: `--vocab 12x34` → 12; `--vocab-id x` → 0; w40/w41). The
///    `--added` pair defaults to 248044:248077 and is admitted **iff
///    `(u64)lo < (u64)hi && (u64)hi <= (u64)vocab`** — so zero-width ranges
///    (w8), reversed ranges (w34) and negatives (w42/w43) all refuse, while
///    a substituted pair echoes the *parsed* integers (`abc:def` prints
///    `0:0`, w10). Refusal → `draft-vocab: --added A:B is outside the
///    vocabulary`, rc 2.
/// 3. Per rows file, in argument order: unreadable → `cannot open P`, rc 1;
///    first two bytes `1f 8b` → `P is gzip: gunzip it first`, rc 1 (w27 —
///    file-level, before any line of that file is parsed). Lines are physical
///    `\n`-split; interior blank lines are skipped without consuming a line
///    number slot of consequence (w35 — their sha equals the no-blank twin).
///    Per line the scanner emits, on the first defect: `a line is not a JSON
///    object` (top level not `{`; w16/w37), `expected a string` (structural
///    break — missing colon, trailing comma, non-string `cat`; w21/numcat),
///    `a row needs "cat" and "ids"` (w18), `"ids" is not an array` (scalar/
///    null/object `ids`; w17/t5/w20), `"ids" holds a non-integer` (string/
///    object/bool/null elements; t2/w36/w45) or `bad "ids" array` (float-
///    shaped elements — `1000.5`, `1e3`; t1/w19 — plus interior whitespace
///    or a trailing sign: `[10 11]`, `[10+]`; review battery). Comma GAPS
///    inside `ids` (`[10,]`, `[,10]`, `[,,10]`) are `"ids" holds a non-
///    integer`; space/TAB/CR around a segment trims inertly. All messages carry
///    `draft-vocab: P line N: ` and exit 1. Duplicate `cat` keys within one
///    object are **last-wins** (w22: `{"cat":"agent","cat":"code",…}`
///    registers `code`).
/// 4. Row-id range walk *after* the whole array is structurally validated
///    (w44 — a line with both an out-of-range int and a string element
///    reports the string class): each element must satisfy
///    `value < effective --vocab` (w39a/w39b prove the bound is the
///    substituted vocab, not a fixed 248320; 248319 passes, 260000 refuses
///    under the default). Violations print the value through a signed 32-bit
///    reinterpretation — `4294967295` renders `-1` (w24), i64-max also
///    `-1` (w25), `0x80000000` renders `-2147483648` — and abort with
///    `id N outside the vocabulary`, rc 1, before any warning or the trio
///    check.
/// 5. Trio presence (declaration order chat-en, code, agent; *key presence
///    only* — empty id lists still pass, t4): first miss →
///    `no rows of category C (the base needs chat-en, code and agent)`,
///    rc 1 (w14/w15/w22).
/// 6. Stream loop in `DV_STREAMS` order. For each stream, first an
///    informational shortfall when the shared pool is thin —
///    `list L: the base holds N ids, fewer than its R` — then, only if the
///    stream's own `chat-L` category never appeared, the fatal
///    `no rows of category chat-L (list L)`, rc 1 (w13: the fr warning
///    prints *before* the fr fatality; p8-era captures agree). The shared
///    pool is a TWO-PHASE structure ([RV] 2026-12-29 review battery):
///    phase one seeds an insertion-ordered set from the added run, then the
///    trio groups in `DV_GROUP_ORDER` (agent, code, chat-en) with global
///    first-wins dedup, so added ids colliding with trio members *delete*
///    the trio copies from the base count (w9: base drops 5→3, summary
///    `base_rows` follows). That membership then FREEZES: each stream block
///    appends every member absent from the frozen base WITHOUT cross-stream
///    dedup — ids shared between language streams keep their multiplicity
///    in the payload (the shipped 795 612 B production asset is repeat-heavy
///    for exactly this reason; a twelve-language shared-id probe appends
///    twelve words and lifts the matching `extra_rows` counters).
/// 7. Writer, once the loop survives: `HGDVOC1\0` header — version 2 iff
///    `--vocab-id != 0` (w4–w6: 0→v1/vid0, 1→v2/vid1, 7→v2/vid7), vocab as
///    u32, `npool` = total payload words (added + pool + deltas), 17 streams,
///    vocab_id, reserved 0 — then the payload words, then a 17×32-byte
///    trailing index (name NUL-padded to 16, `a`, `b`, `c`, `d`=0). Per
///    entry: `a` = the stream's declared capacity — `R + added_n` when its
///    shortfall never fired, else `added_n + base_seen` (w1/w31/w33/t4 all
///    obey); `b`,`c` = the payload-word offset and length of *that stream's
///    newly inserted* members, collapsing to `0,0` whenever the stream added
///    nothing (p15-full: every non-trio stream reports 0/0). Summary JSON on
///    stdout (exact key order, trailing newline): `file` echoed verbatim as
///    given, sha256/bytes of the written file, the header scalars, `npool`,
///    `base_seen`, `rows_in` = Σ id tokens seen (w1: 19 lines → 21 tokens),
///    `dump_rows` = lines parsed (w35: blanks excluded), and per-list
///    `{rows: a+c, base_rows: a, extra_rows: c}` (w33: de 48033/48033+1
///    delta inside the *satisfied* regime). Unwritable OUT → after all
///    warnings, `cannot write OUT` with the path as given, rc 1, no stdout
///    (w38). Deep corners left unprobed and therefore undocumented rather
///    than guessed: CRLF line tails, `--added` without a colon, absurdly
///    wide added ranges (the reference materialises them too), values
///    beyond 2^64 in `ids`, truncated structural ends (an unterminated
///    `ids` array — the reference's own class was seen once and is not
///    generalised), and extreme vocabulary magnitudes: once list-building
///    is actually reached the reference dies of `std::bad_alloc` for vocab
///    ≥ 2³¹ (observed 2026-12-29 under a 3 GB cap — the earlier fast probes
///    never cleared the trio gate), where the port completes promptly.
///    Documented, not mirrored.
fn draft_vocab(argv: &[String]) -> i32 {
    match draft_vocab_plan(argv) {
        Ok((notes, built)) => {
            for note in &notes {
                dv_emit_line(note);
            }
            let blob = dv_encode(&built);
            match std::fs::write(&built.out, &blob) {
                Ok(()) => {
                    println!(
                        "{}",
                        dv_summary(&built, &hgn::sha256_hex(&blob), blob.len())
                    );
                    0
                }
                Err(_) => {
                    eprintln!("draft-vocab: cannot write {}", built.out);
                    1
                }
            }
        }
        Err(fail) => {
            for line in &fail.lines {
                dv_emit_line(line);
            }
            fail.rc
        }
    }
}

/// The usage constant already carries its trailing newline; blanket `eprintln!`
/// would double it (the reference's `fwrite` does not — w29/w30 byte capture).
fn dv_emit_line(line: &str) {
    if line.ends_with('\n') {
        eprint!("{line}");
    } else {
        eprintln!("{line}");
    }
}

/// Terminal refusal of the draft-vocab pipeline: stderr lines (usage block
/// included when `usage` demands it) plus the exit code.
#[derive(Debug)]
struct DvFail {
    lines: Vec<String>,
    rc: i32,
}

fn dv_usage(rc: i32) -> DvFail {
    DvFail {
        lines: vec![USAGE_DRAFT_VOCAB.to_string()],
        rc,
    }
}

fn dv_msg(text: impl Into<String>, rc: i32) -> DvFail {
    DvFail {
        lines: vec![text.into()],
        rc,
    }
}

/// C `strtoll` prefix emulation: optional whitespace, optional sign, digits;
/// stops at the first non-digit (junk suffix discarded — w40/w41); no digits
/// at all → 0. Clamped at the i64 extremes on overflow.
fn c_parse_ll(text: &str) -> i64 {
    let bytes = text.as_bytes();
    let mut pos = 0;
    while matches!(
        bytes.get(pos),
        Some(b' ') | Some(b'\t') | Some(b'\n') | Some(b'\r')
    ) {
        pos += 1;
    }
    let mut negative = false;
    if matches!(bytes.get(pos), Some(b'-') | Some(b'+')) {
        negative = bytes[pos] == b'-';
        pos += 1;
    }
    let mut acc: i64 = 0;
    while let Some(b) = bytes.get(pos) {
        if !b.is_ascii_digit() {
            break;
        }
        let digit = i64::from(b - b'0');
        acc = match acc.checked_mul(10).and_then(|v| v.checked_add(digit)) {
            Some(v) => v,
            None => return if negative { i64::MIN } else { i64::MAX },
        };
        pos += 1;
    }
    if negative {
        -acc
    } else {
        acc
    }
}

/// A physical-line rows parse: either a defect class or a validated row
/// (`cat` + range-checked member values, wrapped two's-complement for the
/// signed-render corner).
enum DvLine {
    Err(DvRowErr),
    Ok { cat: String, elems: Vec<u64> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DvRowErr {
    NotObject,
    ExpectedString,
    NeedsKeys,
    IdsNotArray,
    NonInteger,
    BadNumbers,
}

/// Shape of a JSON value as seen by the rows scanner.
enum DvValueKind {
    Str,
    Arr,
    Obj,
    Scalar,
}

/// Tokenise one JSONL rows line. Deliberately hand-rolled (string-, nesting-
/// and escape-aware) rather than the previous prefix-scan: the reference
/// classifies `{"cat":"a,b"}`-style embedded punctuation as data, and the
/// wave-5 ladder exercises objects/arrays inside `ids`.
fn scan_dv_line(bytes: &[u8]) -> DvLine {
    let ws = |p: &mut usize| {
        while matches!(
            bytes.get(*p),
            Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n')
        ) {
            *p += 1;
        }
    };
    // Skip a JSON string literal at `p` (assumes the opening quote); returns
    // the inner span or None on an unterminated literal.
    let string_span = |p: &mut usize| -> Option<(usize, usize)> {
        debug_assert_eq!(bytes.get(*p), Some(&b'"'));
        *p += 1;
        let start = *p;
        loop {
            match bytes.get(*p) {
                None => return None,
                Some(b'"') => {
                    let inner = (start, *p);
                    *p += 1;
                    return Some(inner);
                }
                Some(b'\\') => *p += 2,
                _ => *p += 1,
            }
        }
    };
    // Skip any JSON value at `p`; returns the shape plus the meaningful span
    // (strings/arrays: inner, between delimiters; objects/scalars: whole).
    let value_span = |p: &mut usize| -> Option<(DvValueKind, (usize, usize))> {
        match bytes.get(*p) {
            Some(b'"') => string_span(p).map(|inner| (DvValueKind::Str, inner)),
            Some(b'[') => {
                *p += 1;
                let start = *p;
                let mut depth = 1usize;
                while let Some(b) = bytes.get(*p) {
                    match b {
                        b'"' => {
                            string_span(p)?;
                            continue;
                        }
                        b'[' | b'{' => depth += 1,
                        b']' | b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                let inner = (start, *p);
                                *p += 1;
                                return Some((DvValueKind::Arr, inner));
                            }
                        }
                        _ => {}
                    }
                    *p += 1;
                }
                None
            }
            Some(b'{') => {
                let start = *p;
                let mut depth = 0usize;
                while let Some(b) = bytes.get(*p) {
                    match b {
                        b'"' => {
                            string_span(p)?;
                            continue;
                        }
                        b'{' => depth += 1,
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                let inner = (start, *p + 1);
                                *p += 1;
                                return Some((DvValueKind::Obj, inner));
                            }
                        }
                        _ => {}
                    }
                    *p += 1;
                }
                None
            }
            _ => {
                // Bare scalar (number/true/false/null): consume until a
                // structural terminator.
                let start = *p;
                while !matches!(
                    bytes.get(*p),
                    None | Some(b',')
                        | Some(b'}')
                        | Some(b']')
                        | Some(b' ')
                        | Some(b'\t')
                        | Some(b'\r')
                        | Some(b'\n')
                ) {
                    *p += 1;
                }
                if *p == start {
                    None
                } else {
                    Some((DvValueKind::Scalar, (start, *p)))
                }
            }
        }
    };

    let mut pos = 0usize;
    ws(&mut pos);
    if bytes.get(pos) != Some(&b'{') {
        return DvLine::Err(DvRowErr::NotObject);
    }
    pos += 1;
    let mut cat: Option<Option<String>> = None; // outer: key seen; inner: string value
    let mut ids: Option<Option<(usize, usize)>> = None; // outer: key seen; inner: array span
                                                        // `pending_comma` marks a delimiter just eaten: a `}` right after a comma
                                                        // is a trailing comma, which the reference rejects (w21).
    let mut pending_comma = false;
    loop {
        ws(&mut pos);
        match bytes.get(pos) {
            // A `}` here is only legal when no comma was just eaten
            // (trailing comma → structural break, w21); the flag is
            // overwritten by the next delimiter or irrelevant.
            Some(b'}') if !pending_comma => break,
            Some(b'"') => {}
            _ => return DvLine::Err(DvRowErr::ExpectedString),
        }
        let key = match string_span(&mut pos) {
            Some((s, e)) => String::from_utf8_lossy(&bytes[s..e]).into_owned(),
            None => return DvLine::Err(DvRowErr::ExpectedString),
        };
        ws(&mut pos);
        if bytes.get(pos) != Some(&b':') {
            return DvLine::Err(DvRowErr::ExpectedString);
        }
        pos += 1;
        ws(&mut pos);
        let (kind, span) = match value_span(&mut pos) {
            Some(v) => v,
            None => return DvLine::Err(DvRowErr::ExpectedString),
        };
        match key.as_str() {
            // Last-wins on duplicate keys (w22); a non-string `cat` marks the
            // key seen-but-unusable (numcat class).
            "cat" => {
                cat = Some(match kind {
                    DvValueKind::Str => {
                        Some(String::from_utf8_lossy(&bytes[span.0..span.1]).into_owned())
                    }
                    _ => None,
                })
            }
            "ids" => ids = Some(matches!(kind, DvValueKind::Arr).then_some(span)),
            _ => {}
        }
        ws(&mut pos);
        match bytes.get(pos) {
            Some(b',') => {
                pos += 1;
                pending_comma = true;
            }
            Some(b'}') => break,
            _ => return DvLine::Err(DvRowErr::ExpectedString),
        }
    }
    let (Some(cat), Some(ids)) = (cat, ids) else {
        return DvLine::Err(DvRowErr::NeedsKeys);
    };
    let Some(cat_value) = cat else {
        return DvLine::Err(DvRowErr::ExpectedString);
    };
    let Some(ids_span) = ids else {
        return DvLine::Err(DvRowErr::IdsNotArray);
    };
    // Split the array contents on TOP-LEVEL commas (string-aware), STRICTLY:
    // the reference rejects comma gaps rather than collapsing them —
    // `[10,]`, `[,10]` and `[,,10]` all report `"ids" holds a non-integer`
    // ([RV] 2026-12-29 review battery, ref-exact). Whitespace inside a
    // segment is junk too (`[10 11]`, `[1\t0]`, `[10+]` → `bad "ids"
    // array`), while space/CR around a segment trims inertly
    // (`[ 10 ,\r20 ]` admits both members [RV]). A span carrying NO top-
    // level comma collapses to the zero-member form when it trims empty
    // (`[]` / `[ ]` → the t4 law); every other single-segment shape
    // classifies as one element.
    let mut elems = Vec::new();
    let (s0, e0) = ids_span;
    if !dv_array_has_top_comma(bytes, s0, e0) {
        let (ts, te) = dv_trim_ws(bytes, s0, e0);
        if ts < te {
            match classify_elem(&bytes[ts..te]) {
                ElemClass::Number(v) => elems.push(v),
                ElemClass::BadNumbers => return DvLine::Err(DvRowErr::BadNumbers),
                ElemClass::NonInteger => return DvLine::Err(DvRowErr::NonInteger),
            }
        }
        return DvLine::Ok {
            cat: cat_value,
            elems,
        };
    }
    // Strict comma-separated walk: segment bounds are the raw spans between
    // top-level commas; an empty (whitespace-only) segment is a gap.
    let mut seg_start = s0;
    let mut i = s0;
    let mut depth = 0i32;
    loop {
        if i >= e0 {
            match dv_classify_segment(bytes, seg_start, e0) {
                DvSeg::Num(v) => elems.push(v),
                DvSeg::Bad => return DvLine::Err(DvRowErr::BadNumbers),
                DvSeg::NonInt => return DvLine::Err(DvRowErr::NonInteger),
                DvSeg::Gap => return DvLine::Err(DvRowErr::NonInteger),
            }
            break;
        }
        match bytes[i] {
            b'"' => match find_string_end(bytes, i) {
                Some(close) => i = close + 1,
                None => return DvLine::Err(DvRowErr::ExpectedString),
            },
            b'[' | b'{' => {
                depth += 1;
                i += 1;
            }
            b']' | b'}' => {
                if depth == 0 {
                    match dv_classify_segment(bytes, seg_start, i) {
                        DvSeg::Num(v) => elems.push(v),
                        DvSeg::Bad => return DvLine::Err(DvRowErr::BadNumbers),
                        DvSeg::NonInt => return DvLine::Err(DvRowErr::NonInteger),
                        DvSeg::Gap => return DvLine::Err(DvRowErr::NonInteger),
                    }
                    break;
                }
                depth -= 1;
                i += 1;
            }
            b',' if depth == 0 => {
                match dv_classify_segment(bytes, seg_start, i) {
                    DvSeg::Num(v) => elems.push(v),
                    DvSeg::Bad => return DvLine::Err(DvRowErr::BadNumbers),
                    DvSeg::NonInt => return DvLine::Err(DvRowErr::NonInteger),
                    DvSeg::Gap => return DvLine::Err(DvRowErr::NonInteger),
                }
                seg_start = i + 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    DvLine::Ok {
        cat: cat_value,
        elems,
    }
}

/// Outcome of classifying one strict `ids` segment (already comma-delimited).
enum DvSeg {
    Num(u64),
    Bad,
    NonInt,
    /// Whitespace-only segment — a comma gap the reference refuses.
    Gap,
}

fn dv_classify_segment(bytes: &[u8], s: usize, e: usize) -> DvSeg {
    let (ts, te) = dv_trim_ws(bytes, s, e);
    if ts == te {
        return DvSeg::Gap;
    }
    match classify_elem(&bytes[ts..te]) {
        ElemClass::Number(v) => DvSeg::Num(v),
        ElemClass::BadNumbers => DvSeg::Bad,
        ElemClass::NonInteger => DvSeg::NonInt,
    }
}

/// True when the span holds at least one top-level (depth-zero) comma.
fn dv_array_has_top_comma(bytes: &[u8], s: usize, e: usize) -> bool {
    let mut i = s;
    let mut depth = 0i32;
    while i < e {
        match bytes[i] {
            b'"' => match find_string_end(bytes, i) {
                Some(close) => i = close + 1,
                None => return false,
            },
            b'[' | b'{' => {
                depth += 1;
                i += 1;
            }
            b']' | b'}' => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
                i += 1;
            }
            b',' if depth == 0 => return true,
            _ => i += 1,
        }
    }
    false
}

/// Trim inert surrounders (space, TAB, CR — never NL: physical line splitting
/// keeps newlines out of spans, and a stray NL is junk to the reference).
fn dv_trim_ws(bytes: &[u8], s: usize, e: usize) -> (usize, usize) {
    let inert = |b: u8| matches!(b, b' ' | b'\t' | b'\r');
    let mut a = s;
    while a < e && inert(bytes[a]) {
        a += 1;
    }
    let mut z = e;
    while z > a && inert(bytes[z - 1]) {
        z -= 1;
    }
    (a, z)
}

fn find_string_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut p = start + 1;
    while let Some(b) = bytes.get(p) {
        match b {
            b'"' => return Some(p),
            b'\\' => p += 2,
            _ => p += 1,
        }
    }
    None
}

enum ElemClass {
    Number(u64),
    BadNumbers,
    NonInteger,
}

/// Classify one `ids` element: digits (optional sign) → number folded through
/// the reference's 32-bit funnel — literals above `i64::MAX` become the
/// `u64::MAX` sentinel (ERANGE; w25's 19-digit witness and the 2^63/
/// ULLONG_MAX−1 probes all render `-1`), everything else keeps exact value —
/// then the low 32 bits drive membership, the range gate and the signed
/// render (2^32 and 2^40 are *admitted* as id 0; 5×10⁹ refuses as its
/// low32 705032704). Numeric-looking punctuation (`.`/`e`/`E`), interior
/// whitespace (space/TAB/CR/NL) and trailing signs → `bad "ids" array`;
/// anything else non-numeric (quoted, braced, bracketed, true/false/null,
/// empty after trimming) → non-integer.
fn classify_elem(tok: &[u8]) -> ElemClass {
    // Shape guard FIRST: a leading letter/quote/brace/bracket is never
    // number-shaped (true/false/null, quoted text, nested structures) —
    // checked before the widening below so 'e' inside `false` cannot trip
    // the float rule.
    if let Some(first) = tok.first() {
        if first.is_ascii_alphabetic() || matches!(first, b'"' | b'{' | b'[' | b'\'') {
            return ElemClass::NonInteger;
        }
    }
    let mut p = 0;
    let mut negative = false;
    if matches!(tok.first(), Some(b'-') | Some(b'+')) {
        negative = tok[0] == b'-';
        p = 1;
    }
    if p == tok.len() {
        return ElemClass::NonInteger;
    }
    let mut acc: u128 = 0;
    let mut digits = 0;
    let mut suspicious = false;
    while p < tok.len() {
        let b = tok[p];
        if b.is_ascii_digit() {
            digits += 1;
            acc = acc.saturating_mul(10).saturating_add(u128::from(b - b'0'));
        } else if matches!(b, b'.' | b'e' | b'E') {
            suspicious = true;
        } else if matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b'+' | b'-') {
            // Whitespace or a trailing sign INSIDE a number-shaped segment is
            // the reference's `bad "ids" array` junk class ([RV] `[10 11]`,
            // `[1\t0]`, `[10+]`, 2026-12-29 review battery).
            return ElemClass::BadNumbers;
        } else {
            return ElemClass::NonInteger;
        }
        p += 1;
    }
    if digits == 0 {
        return if suspicious {
            ElemClass::BadNumbers
        } else {
            ElemClass::NonInteger
        };
    }
    if suspicious {
        return ElemClass::BadNumbers;
    }
    let mag = if acc > i64::MAX as u128 {
        u64::MAX
    } else {
        acc as u64
    };
    let value = if negative { mag.wrapping_neg() } else { mag };
    ElemClass::Number(value)
}

/// One index-entry of the emitted container.
#[derive(Debug, Clone)]
struct DvEntry {
    name: &'static str,
    a: u64,
    b: u32,
    c: u32,
}

#[derive(Debug)]
struct DvArtifact {
    out: String,
    version: u32,
    vocab: u64,
    vocab_id: i64,
    words: Vec<u32>,
    entries: Vec<DvEntry>,
    base_seen: usize,
    rows_in: usize,
    dump_rows: usize,
    /// (rows, base_rows, extra_rows) per stream, summary order.
    per_list: Vec<(usize, u64, usize)>,
}

fn dv_plan_core(
    rows_files: &[String],
    vocab_id_raw: Option<&str>,
    added_raw: Option<&str>,
    vocab_raw: Option<&str>,
) -> Result<(Vec<String>, DvArtifact), DvFail> {
    let vocab_id = vocab_id_raw.map(c_parse_ll).unwrap_or(0);
    let vocab = vocab_raw.map(c_parse_ll).unwrap_or(DV_VOCAB_DEFAULT);
    // The reference funnels the VOCABULARY through the same low-32-bit
    // reinterpretation as row ids: `--vocab 4294967296` behaves as 0 and
    // `--vocab 5000000000` as 705032704 ([RV] 2026-12-29 review battery —
    // both refuse `--added 0:800000000` against the folded value). Folding
    // here also keeps the writer's `as u32` cast an identity.
    let vocab_u = u64::from(vocab as u32);
    let (lo, hi): (i64, i64) = match added_raw {
        None => (DV_ADDED_DEFAULT.0 as i64, DV_ADDED_DEFAULT.1 as i64),
        Some(raw) => {
            // Colon-less values are a SYNTAX refusal (usage block, w-era
            // legacy case); with a colon the halves parse with C prefix
            // semantics and face the numeric gate below.
            let (lhs, rhs) = match raw.split_once(':') {
                Some(pair) => pair,
                None => return Err(dv_usage(2)),
            };
            (c_parse_ll(lhs), c_parse_ll(rhs))
        }
    };
    let (lo_u, hi_u) = (lo as u64, hi as u64);
    if lo_u >= hi_u || hi_u > vocab_u {
        return Err(dv_msg(
            format!("draft-vocab: --added {lo}:{hi} is outside the vocabulary"),
            2,
        ));
    }
    let mut notes: Vec<String> = Vec::new();
    let mut registry: std::collections::HashMap<String, Vec<Vec<u64>>> =
        std::collections::HashMap::new();
    let mut rows_in = 0usize;
    let mut dump_rows = 0usize;
    for path in rows_files {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(_) => return Err(dv_msg(format!("draft-vocab: cannot open {path}"), 1)),
        };
        if bytes.starts_with(&[0x1f, 0x8b]) {
            return Err(dv_msg(
                format!("draft-vocab: {path} is gzip: gunzip it first"),
                1,
            ));
        }
        let text = String::from_utf8_lossy(&bytes);
        for (number, line) in text.split('\n').enumerate() {
            if line.trim().is_empty() {
                continue; // blank lines are inert (w35)
            }
            match scan_dv_line(line.as_bytes()) {
                DvLine::Err(err) => {
                    let phrase = match err {
                        DvRowErr::NotObject => "a line is not a JSON object",
                        DvRowErr::ExpectedString => "expected a string",
                        DvRowErr::NeedsKeys => "a row needs \"cat\" and \"ids\"",
                        DvRowErr::IdsNotArray => "\"ids\" is not an array",
                        DvRowErr::NonInteger => "\"ids\" holds a non-integer",
                        DvRowErr::BadNumbers => "bad \"ids\" array",
                    };
                    return Err(dv_msg(
                        format!("draft-vocab: {path} line {}: {phrase}", number + 1),
                        1,
                    ));
                }
                DvLine::Ok { cat, elems } => {
                    dump_rows += 1;
                    rows_in += elems.len();
                    for value in &elems {
                        // The reference funnels every id through its low 32
                        // bits before the gate: 2^32/2^40 admit as id 0.
                        let word = *value as u32;
                        if (word as u64) >= vocab_u {
                            return Err(dv_msg(
                                format!(
                                    "draft-vocab: {path} line {}: id {} outside the vocabulary",
                                    number + 1,
                                    word as i32
                                ),
                                1,
                            ));
                        }
                    }
                    registry.entry(cat).or_default().push(elems);
                }
            }
        }
    }
    for required in DV_REQUIRED_CATEGORIES {
        if !registry.contains_key(required) {
            return Err(dv_msg(
                format!("draft-vocab: no rows of category {required} (the base needs chat-en, code and agent)"),
                1,
            ));
        }
    }
    // Two-phase membership model ([RV] 2026-12-29 review battery + the
    // shipped production asset's duplicate-heavy payload): the SEED phase
    // (added run, then the trio groups in DV_GROUP_ORDER) is an
    // insertion-ordered SET with global first-wins dedup (w9 collisions
    // prune the trio copies). Once the seed phase closes, its membership
    // FREEZES into `base_frozen`; every stream block then appends each of
    // its members that is NOT already in the frozen base, WITHOUT
    // cross-stream dedup — ids shared between language streams keep their
    // multiplicity in the payload (twelve languages sharing one id append
    // twelve words; the shipped 795 612 B asset shows thousands of such
    // repeats per stream). File order stays irrelevant inside a category.
    let mut words: Vec<u32> = Vec::new();
    let mut seen: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let insert = |value: u64, words: &mut Vec<u32>, seen: &mut std::collections::HashSet<u32>| {
        let word = value as u32;
        if seen.insert(word) {
            words.push(word);
        }
    };
    for id in lo_u..hi_u {
        insert(id, &mut words, &mut seen);
    }
    let extras_n = words.len();
    for group in DV_GROUP_ORDER {
        if let Some(rows) = registry.get(group) {
            for row in rows {
                for value in row {
                    insert(*value, &mut words, &mut seen);
                }
            }
        }
    }
    let base_seen = words.len() - extras_n;
    let base_frozen: std::collections::HashSet<u32> = seen.clone();
    // Stream loop: warnings buffer into `notes`; the first absent stream is
    // terminal *after* its own warning prints (w13).
    let mut entries: Vec<DvEntry> = Vec::new();
    let mut per_list: Vec<(usize, u64, usize)> = Vec::new();
    for (name, req) in DV_STREAMS {
        let warned = (base_seen as u64) < req;
        if warned {
            notes.push(format!(
                "draft-vocab: list {name}: the base holds {base_seen} ids, fewer than its {req}"
            ));
        }
        let key = format!("chat-{name}");
        let Some(stream_rows) = registry.get(&key) else {
            notes.push(format!(
                "draft-vocab: no rows of category {key} (list {name})"
            ));
            return Err(DvFail {
                lines: notes,
                rc: 1,
            });
        };
        let turn_start = words.len();
        let mut added_here = 0usize;
        for row in stream_rows {
            for value in row {
                let word = *value as u32;
                // Frozen-base pruning ONLY: no cross-stream dedup — a member
                // already appended by an earlier stream is appended again
                // ([RV] ov2 battery + the shipped asset's repeat-heavy
                // segments). Members of the seed phase never re-enter.
                if !base_frozen.contains(&word) {
                    words.push(word);
                    added_here += 1;
                }
            }
        }
        let a = if warned {
            extras_n as u64 + base_seen as u64
        } else {
            req + extras_n as u64
        };
        entries.push(DvEntry {
            name,
            a,
            b: if added_here > 0 { turn_start as u32 } else { 0 },
            c: added_here as u32,
        });
        per_list.push((a as usize + added_here, a, added_here));
    }
    let artifact = DvArtifact {
        out: String::new(),
        version: if vocab_id != 0 { 2 } else { 1 },
        vocab: vocab_u,
        vocab_id,
        words,
        entries,
        base_seen,
        rows_in,
        dump_rows,
        per_list,
    };
    Ok((notes, artifact))
}

fn dv_encode(artifact: &DvArtifact) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(32 + artifact.words.len() * 4 + 17 * 32);
    out.extend_from_slice(b"HGDVOC1\0");
    for word in [
        artifact.version,
        artifact.vocab as u32,
        artifact.words.len() as u32,
        17,
        artifact.vocab_id as u32,
        0,
    ] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for word in &artifact.words {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for entry in artifact.entries.iter() {
        let mut name_buf = [0u8; 16];
        name_buf[..entry.name.len()].copy_from_slice(entry.name.as_bytes());
        out.extend_from_slice(&name_buf);
        for word in [entry.a as u32, entry.b, entry.c, 0] {
            out.extend_from_slice(&word.to_le_bytes());
        }
    }
    out
}

fn dv_summary(built: &DvArtifact, sha: &str, byte_len: usize) -> String {
    let mut lists = String::new();
    for (index, (name, _)) in DV_STREAMS.iter().enumerate() {
        let (rows, base_rows, extra) = built.per_list[index];
        if index > 0 {
            lists.push_str(", ");
        }
        lists.push_str(&format!(
            "\"{name}\": {{\"rows\": {rows}, \"base_rows\": {base_rows}, \"extra_rows\": {extra}}}"
        ));
    }
    format!(
        "{{\"file\": \"{}\", \"sha256\": \"{sha}\", \"bytes\": {byte_len}, \"version\": {}, \"vocab_id\": {}, \"npool\": {}, \"base_seen\": {}, \"rows_in\": {}, \"dump_rows\": {}, \"lists\": {{{}}}}}",
        built.out,
        built.version,
        built.vocab_id,
        built.words.len(),
        built.base_seen,
        built.rows_in,
        built.dump_rows,
        lists,
    )
}

/// Entry point: argument scan first (its refusals outrank everything), then
/// the shared pipeline core with the OUT path attached.
fn draft_vocab_plan(argv: &[String]) -> Result<(Vec<String>, DvArtifact), DvFail> {
    let args = &argv[2..];
    let mut positionals: Vec<String> = Vec::new();
    let mut vocab_id: Option<String> = None;
    let mut added: Option<String> = None;
    let mut vocab: Option<String> = None;
    let mut index = 0usize;
    while index < args.len() {
        let word = args[index].as_str();
        if word == "-h" || word == "--help" {
            return Err(dv_usage(2));
        }
        match word {
            "--vocab-id" | "--added" | "--vocab" => {
                // A value flag with no partner word at all refuses as an
                // unknown option (w30: a dangling `--added`).
                let Some(next) = args.get(index + 1) else {
                    return Err(dv_unknown(word));
                };
                match word {
                    "--vocab-id" => vocab_id = Some(next.clone()),
                    "--added" => added = Some(next.clone()),
                    _ => vocab = Some(next.clone()),
                }
                index += 2;
            }
            other if other.starts_with("--") => return Err(dv_unknown(other)),
            _ => {
                positionals.push(word.to_string());
                index += 1;
            }
        }
    }
    if positionals.is_empty() {
        return Err(dv_usage(2));
    }
    let out = positionals[0].clone();
    let rows_files: Vec<String> = positionals[1..].to_vec();
    if rows_files.is_empty() {
        return Err(dv_usage(2));
    }
    let (notes, mut artifact) = dv_plan_core(
        &rows_files,
        vocab_id.as_deref(),
        added.as_deref(),
        vocab.as_deref(),
    )?;
    artifact.out = out;
    Ok((notes, artifact))
}

fn dv_unknown(word: &str) -> DvFail {
    DvFail {
        lines: vec![
            format!("draft-vocab: unknown option {word}"),
            USAGE_DRAFT_VOCAB.to_string(),
        ],
        rc: 2,
    }
}

// ===========================================================================
// head-calibrate / head-extract
// ===========================================================================

/// The head-side loader dialect ([RV] cases 113/116/129/146/169/170):
/// unreadable → `halogen head: <path>: cannot read`; anything whose first
/// four bytes are not `HGN1` (including files shorter than the header) →
/// `halogen head: <path>: not an .hgn file`; both on stderr, exit 1. Unlike
/// `head-file`, this wrapper never surfaces the shared loader's finer
/// wording.
fn load_head_gate(path: &str) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|_| format!("halogen head: {path}: cannot read"))?;
    if bytes.len() < 4 || &bytes[0..4] != b"HGN1" {
        return Err(format!("halogen head: {path}: not an .hgn file"));
    }
    Ok(())
}

/// `head-calibrate HEAD.hgn [--rounds G.log] [--rounds-sampled S.log]
/// --out OUT.hgn` — the FILE positional and `--out` are the only hard
/// requirements ([RV] cases 110–113/129/130/146: `--rounds` and
/// `--rounds-sampled` are genuinely optional despite the bracketed usage);
/// the HEAD file then faces the head loader dialect. Cost-rule fitting —
/// deferred.
fn head_calibrate(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    let Some(file) = scanned.positionals.first().cloned() else {
        return usage(USAGE_HEAD_CALIBRATE);
    };
    let Some(out) = scanned.out.as_deref() else {
        return usage(USAGE_HEAD_CALIBRATE);
    };
    let _ = out;
    if let Err(err) = load_head_gate(&file) {
        eprintln!("{err}");
        return 1;
    }
    // Deep stage (rounds logs → cost-rule table) — deferred.
    1
}

/// `head-extract CHECKPOINT --out HEAD.hgn` — FILE + `--out` required
/// ([RV] cases 114/115/117/147); the CHECKPOINT faces the same head loader
/// dialect (case 116: a 21-byte fake checkpoint reports `not an .hgn file`,
/// never a short-header variant). Extraction — deferred.
fn head_extract(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    let Some(checkpoint) = scanned.positionals.first().cloned() else {
        return usage(USAGE_HEAD_EXTRACT);
    };
    let Some(out) = scanned.out.as_deref() else {
        return usage(USAGE_HEAD_EXTRACT);
    };
    let _ = out;
    if let Err(err) = load_head_gate(&checkpoint) {
        eprintln!("{err}");
        return 1;
    }
    // Deep stage (checkpoint → head file) — deferred.
    1
}

// ===========================================================================
// shared scanners
// ===========================================================================

/// Exact-match flag scan from `from` on: does any argv word equal `flag`?
/// `--flag=value` is a different word and never matches [D].
fn has_flag(argv: &[String], from: usize, flag: &str) -> bool {
    argv.iter().skip(from).any(|word| word == flag)
}

/// Exact-match flag scan from `from`: the value of `flag` is the word
/// directly after it; a flag without a following word has no value.
fn find_value<'a>(argv: &'a [String], from: usize, flag: &str) -> Option<&'a String> {
    (from..argv.len().saturating_sub(1))
        .find(|i| argv[*i] == flag)
        .map(|i| &argv[i + 1])
}

/// Any-word lookup (used for the ppl/niah flags whose value position is
/// fixed by the grammar).
fn value<'a>(argv: &'a [String], flag: &str) -> Option<&'a String> {
    find_value(argv, 2, flag)
}

/// `--threads N` parser (`FUN_01ef06d0` [D]): scan the words after FILE for
/// an exact `--threads`; the value is the following word, parsed with
/// `strtol` base 10 and clamped to a minimum of 1. The default is 8 and the
/// parser never errors.
fn parse_threads(argv: &[String]) -> i64 {
    if argv.len() < 3 {
        return 8;
    }
    for index in 2..argv.len() - 1 {
        if argv[index] == "--threads" {
            let parsed = parse_int(&argv[index + 1]);
            return if parsed > 1 { parsed } else { 1 };
        }
    }
    8
}

/// `strtol` base-10 semantics for the observable inputs: optional sign plus
/// decimal digits; a non-numeric word yields 0, overflow saturates.
fn parse_int(text: &str) -> i64 {
    let body = text.trim_start();
    let (negative, digits) = match body.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, body.strip_prefix('+').unwrap_or(body)),
    };
    let number: String = digits.chars().take_while(char::is_ascii_digit).collect();
    if number.is_empty() {
        return 0;
    }
    let value = number.parse::<i64>().unwrap_or(i64::MAX);
    if negative {
        -value
    } else {
        value
    }
}

// The golden-number tests embed the 17-significant-digit literals the
// reference actually prints; the precision IS the contract under test.
#[allow(clippy::excessive_precision)]
#[cfg(test)]
mod tests {
    use super::*;

    fn argv(args: &[&str]) -> Vec<String> {
        std::iter::once("halogen-tools".to_string())
            .chain(args.iter().map(|a| a.to_string()))
            .collect()
    }

    #[test]
    fn help_block_matches_the_reference_bytes() {
        // 0.22.3 capture: the help block is 2394 bytes including the trailing
        // newline (`.tmp/drift-0.22.3/tools-new/runs/ref0223/01-noargs/err`).
        assert_eq!(HELP.len(), 2394);
        assert_eq!(HELP.lines().count(), 25);
        assert!(HELP.starts_with("halogen-tools: the checkpoint tools\n"));
        assert!(HELP.ends_with("as a head file\n"));
        // Per-verb usage byte lengths from the captures (stderr sizes).
        assert_eq!(USAGE_INSPECT.len() + 1, 59);
        assert_eq!(USAGE_VERIFY.len() + 1, 162);
        assert_eq!(USAGE_PPL.len() + 1, 213);
        assert_eq!(USAGE_NIAH.len() + 1, 82);
        assert_eq!(USAGE_PAIRED.len() + 1, 63);
        assert_eq!(USAGE_HEAD_DUMP.len() + 1, 55);
        assert_eq!(USAGE_HEAD_ROUNDS.len() + 1, 144);
        assert_eq!(USAGE_HEAD_FILE.len() + 1, 50);
        assert_eq!(USAGE_ROUTE_COUNT.len() + 1, 77);
        assert_eq!(USAGE_GGUF_TYPE.len() + 1, 53);
        assert_eq!(USAGE_CALIBRATE.len() + 1, 124);
        assert_eq!(USAGE_DRAFT_VOCAB.len(), 511);
        assert_eq!(USAGE_HEAD_CALIBRATE.len(), 206);
        assert_eq!(USAGE_HEAD_EXTRACT.len() + 1, 60);
        assert_eq!(ROCM_GATE.len() + 1, 222);
    }

    #[test]
    fn no_args_prints_help_with_exit_2() {
        assert_eq!(run(&argv(&[])), 2);
    }

    #[test]
    fn help_aliases_exit_0() {
        for alias in ["--help", "-h", "help"] {
            assert_eq!(run(&argv(&[alias])), 0, "{alias}");
        }
    }

    #[test]
    fn unknown_verbs_exit_2_including_version() {
        // `--version` is not a version flag; casing is strict (0.22.3 adds
        // `HEAD-DUMP` to the probed set [RV]).
        for verb in [
            "--version",
            "--bogus",
            "--Help",
            "HELP",
            "-V",
            "INSPECT",
            "HEAD-DUMP",
        ] {
            assert_eq!(run(&argv(&[verb])), 2, "{verb}");
        }
    }

    #[test]
    fn missing_file_usage_exits_2_for_every_verb() {
        for verb in [
            "inspect",
            "verify",
            "ppl",
            "niah",
            "paired",
            "head-dump",
            "head-rounds",
            "head-file",
            "route-count",
            "gguf-type",
            "calibrate",
            "draft-vocab",
            "head-calibrate",
            "head-extract",
        ] {
            assert_eq!(run(&argv(&[verb])), 2, "{verb}");
        }
    }

    #[test]
    fn threads_parser_clamps_and_defaults() {
        assert_eq!(parse_threads(&argv(&["inspect", "x.hgn"])), 8);
        assert_eq!(
            parse_threads(&argv(&["inspect", "x.hgn", "--threads", "4"])),
            4
        );
        assert_eq!(
            parse_threads(&argv(&["inspect", "x.hgn", "--threads", "0"])),
            1
        );
        assert_eq!(
            parse_threads(&argv(&["inspect", "x.hgn", "--threads", "-3"])),
            1
        );
        assert_eq!(
            parse_threads(&argv(&["inspect", "x.hgn", "--threads", "x"])),
            1
        );
        // `--threads=4` is not the `--threads` flag (exact word match).
        assert_eq!(
            parse_threads(&argv(&["inspect", "x.hgn", "--threads=4"])),
            8
        );
        // A dangling `--threads` (no value word) falls back to the default.
        assert_eq!(parse_threads(&argv(&["inspect", "x.hgn", "--threads"])), 8);
    }

    #[test]
    fn parse_int_follows_strtol_prefix_semantics() {
        assert_eq!(parse_int("42"), 42);
        assert_eq!(parse_int("4x"), 4);
        assert_eq!(parse_int("x"), 0);
        assert_eq!(parse_int("-7"), -7);
        assert_eq!(parse_int("+9"), 9);
        assert_eq!(parse_int("99999999999999999999"), i64::MAX);
    }

    #[test]
    fn the_ids_vocabulary_bound_is_inclusive_and_signed_rendered() {
        // Bidirectional re-derivation against the 0.22.3 reference
        // (2026-12-29 review probes): the bound is the NOMINAL vocabulary
        // size — 248319 (the largest legal word) passes on BOTH verbs and
        // 248320 is the first outlaw word. A signed re-render mirrors C
        // `%d` for the high-bit values ("carries the id -2147483648" for
        // 0x8000_0000). The earlier "strictly above" reading (2026-12-15)
        // came from a bisection that never probed its own lower edge.
        let le = |v: u32| v.to_le_bytes().to_vec();
        assert_eq!(first_vocab_violation(&le(248319)), None);
        assert_eq!(first_vocab_violation(&le(NIAH_VOCABULARY - 1)), None);
        assert_eq!(
            first_vocab_violation(&le(NIAH_VOCABULARY)),
            Some(NIAH_VOCABULARY)
        );
        assert_eq!(first_vocab_violation(&le(248321)), Some(248321));
        let mut two = le(7);
        two.extend_from_slice(&le(0x8000_0000));
        assert_eq!(first_vocab_violation(&two), Some(0x8000_0000));
        assert_eq!(format!("{}", 0x8000_0000u32 as i32), "-2147483648");
        // Trailing partial words are dropped (floor word count).
        let mut partial = le(7);
        partial.extend_from_slice(&[9u8]);
        assert_eq!(first_vocab_violation(&partial), None);
    }

    #[test]
    fn inspect_reports_cannot_open_for_unreadable_files() {
        // `inspect --json` takes `--json` verbatim as FILE [RV]; the loader
        // error wording is asserted directly (stderr is not capturable
        // in-process without a redirect crate).
        assert_eq!(
            hgn::load("--json").unwrap_err(),
            "cannot open --json".to_string()
        );
        assert_eq!(
            hgn::load("/nonexistent.hgn").unwrap_err(),
            "cannot open /nonexistent.hgn".to_string()
        );
    }

    #[test]
    fn fmt_g_mirrors_the_captured_json_numbers() {
        // Every literal below appears verbatim in the 0.22.3 paired captures
        // (cases 71/72/144/151).
        assert_eq!(fmt_g(0.0), "0");
        assert_eq!(fmt_g(6.0), "6");
        assert_eq!(fmt_g(1.5), "1.5");
        assert_eq!(fmt_g(0.5), "0.5");
        assert_eq!(fmt_g(5.5), "5.5");
        assert_eq!(fmt_g(4.5), "4.5");
        assert_eq!(fmt_g(3.0), "3");
        assert_eq!(fmt_g(-1.0), "-1");
        assert_eq!(fmt_g(-2.0), "-2");
        assert_eq!(fmt_g(-4.0), "-4");
        assert_eq!(fmt_g(403.42879349273511_f64), "403.42879349273511");
        assert_eq!(fmt_g(244.69193226422038), "244.69193226422038");
        assert_eq!(fmt_g(1.6487212707001282), "1.6487212707001282");
        assert_eq!(fmt_g(1.5723301886761007), "1.5723301886761007");
        assert_eq!(fmt_g(0.31799936400190798), "0.31799936400190798");
        assert_eq!(fmt_g(-2.5817671698051572), "-2.5817671698051572");
        assert_eq!(fmt_g(3.5817671698051572), "3.5817671698051572");
        assert_eq!(fmt_g(0.8181818181818182), "0.81818181818181823");
        assert_eq!(fmt_g(1.1338934190276817), "1.1338934190276817");
        assert_eq!(fmt_g(-1.3093073414159542), "-1.3093073414159542");
        assert_eq!(fmt_g(-4.1576092031015), "-4.1576092031015");
        assert_eq!(fmt_g(5.333333333333333), "5.333333333333333");
        assert_eq!(fmt_g(-3.6666666666666665), "-3.6666666666666665");
        // Trailing-zero stripping in scientific mode (capture 72).
        assert_eq!(fmt_g(2.446067243357927e34), "2.446067243357927e+34");
        assert_eq!(fmt_g(6.6710924824164298e33), "6.6710924824164298e+33");
        assert_eq!(fmt_g(2.0660470772691366e-19), "2.0660470772691366e-19");
        assert_eq!(fmt_g(2.2830472075893583e22), "2.2830472075893583e+22");
        assert_eq!(fmt_g(1.9248101260748961e24), "1.9248101260748961e+24");
    }

    #[test]
    fn non_finite_words_match_the_capture() {
        // The c_cell law, pinned token-by-token against the crafted-arm
        // probes (.tmp/tools-parity/ref-captures/ref/, 2026-12-29) and the
        // original captures 71/143/150: glibc prints the SIGN BIT's word
        // (`-nan` is real), the `+` flag prepends `+` only to sign-bit-clear
        // non-finite, and finite values render through plain formatting.
        assert_eq!(c_cell(f64::NAN, 2, true), "+nan");
        assert_eq!(c_cell(-f64::NAN, 2, true), "-nan");
        assert_eq!(c_cell(f64::NAN, 4, false), "nan");
        assert_eq!(c_cell(-f64::NAN, 4, false), "-nan");
        assert_eq!(c_cell(f64::INFINITY, 5, true), "+inf");
        assert_eq!(c_cell(-f64::INFINITY, 4, false), "-inf");
        assert_eq!(c_cell(f64::INFINITY, 4, false), "inf");
        assert_eq!(c_cell(0.0, 2, true), "+0.00");
        assert_eq!(c_cell(-1.3093073414159542, 2, true), "-1.31");
        assert_eq!(c_cell(403.42879349273511_f64, 4, false), "403.4288");
        assert_eq!(c_cell(244.69193226422038, 4, false), "244.6919");
        // Signed zero keeps its sign through the finite path (C printf law).
        assert_eq!(c_cell(-0.0_f64, 5, false), "-0.00000");
        assert_eq!(format!("{:+.5}", 0.0_f64), "+0.00000");
        assert_eq!(format!("{:+.5}", -2.9548111768620839_f64), "-2.95481");
    }

    /// Shared arm helper: bytes → widened scores exactly as `paired` does.
    fn arm_scores(words: &[u32]) -> Vec<f64> {
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        scores(&bytes, words.len())
    }

    const POS_INF_W: u32 = 0x7F80_0000;
    const POS_NAN_W: u32 = 0x7FC0_0000;
    const NEG_NAN_W: u32 = 0xFFC0_0000;

    #[test]
    fn the_non_finite_chain_renders_the_captured_bytes() {
        // Whole-render goldens transcribed verbatim from the live reference
        // (halogen-tools 0.22.3, 2026-12-29 parity lane).
        // A = [+inf ×4], B = [+inf ×4]: the inf−inf → -nan cascade through
        // mean/CI/ratio/bands/quartiles, t +nan, all-tied counters.
        let inf_arm = arm_scores(&[POS_INF_W; 4]);
        let nz = PairedReport::new(
            "A".into(),
            "B".into(),
            None,
            inf_arm.clone(),
            inf_arm.clone(),
        );
        let nz_prose = nz.render_prose();
        assert_eq!(
            nz_prose,
            concat!(
                "A        mean NLL inf  PPL inf   (4 tokens)\n",
                "B        mean NLL inf  PPL inf\n",
                "paired B-A: mean -nan nats  t = +nan  95% CI [-nan, -nan]  PPL ratio -nan  B better on 0 / worse on 0 / tied 4\n",
                "  band             n   A NLL   B NLL   paired diff      t\n",
                "  [     0,     4)      4   inf   inf   -nan   +nan\n",
                "  NLL quartile (by A's own NLL; regression to the mean puts a small spurious\n",
                "   gain in the high quartiles, measured at 0.002 nats t 6 on arms that are identical)\n",
                "  NLL quartile      n   A NLL   B NLL     diff        t\n",
                "  Q1                   1   inf   inf   -nan   +nan\n",
                "  Q2                   1   inf   inf   -nan   +nan\n",
                "  Q3                   1   inf   inf   -nan   +nan\n",
                "  Q4                   1   inf   inf   -nan   +nan\n"
            )
        );
        let nz_json = nz.render_json();
        assert_eq!(
            nz_json,
            "{\"tool\":\"halogen-tools paired\",\"warning\":null,\
             \"a\":{\"label\":\"A\",\"n\":4,\"mean_nll\":null,\"ppl\":null},\
             \"b\":{\"label\":\"B\",\"n\":4,\"mean_nll\":null,\"ppl\":null},\
             \"paired\":{\"n\":4,\"mean_diff\":null,\"se\":null,\"t\":null,\"ci95\":[null,null],\
             \"ppl_ratio\":null,\"better\":0,\"worse\":0,\"tied\":4},\
             \"bands\":[{\"n\":4,\"a_nll\":null,\"b_nll\":null,\"diff\":null,\"t\":null,\"lo\":0,\"hi\":4}],\
             \"nll_quartiles\":[{\"n\":1,\"a_nll\":null,\"b_nll\":null,\"diff\":null,\"t\":null,\"q\":1},\
             {\"n\":1,\"a_nll\":null,\"b_nll\":null,\"diff\":null,\"t\":null,\"q\":2},\
             {\"n\":1,\"a_nll\":null,\"b_nll\":null,\"diff\":null,\"t\":null,\"q\":3},\
             {\"n\":1,\"a_nll\":null,\"b_nll\":null,\"diff\":null,\"t\":null,\"q\":4}]}\n"
        );

        // A = [+NaN, 1, 0, 0], B = [0 ×4]: the +NaN carrier keeps its sign
        // (`nan`, `+nan`, bare ratio), the NaN comparator diffs count as
        // tied (better 1 / worse 0 / tied 3) and the winner stays B.
        let posnan = PairedReport::new(
            "A".into(),
            "B".into(),
            None,
            arm_scores(&[POS_NAN_W, 1.0f32.to_bits(), 0, 0]),
            arm_scores(&[0u32; 4]),
        );
        assert_eq!(
            posnan.render_prose(),
            concat!(
                "A        mean NLL nan  PPL nan   (4 tokens)\n",
                "B        mean NLL 0.00000  PPL 1.0000\n",
                "paired B-A: mean +nan nats  t = +nan  95% CI [+nan, +nan]  PPL ratio nan  B better on 1 / worse on 0 / tied 3\n",
                "  band             n   A NLL   B NLL   paired diff      t\n",
                "  [     0,     4)      4   nan   0.0000   +nan   +nan\n",
                "  NLL quartile (by A's own NLL; regression to the mean puts a small spurious\n",
                "   gain in the high quartiles, measured at 0.002 nats t 6 on arms that are identical)\n",
                "  NLL quartile      n   A NLL   B NLL     diff        t\n",
                "  Q1                   1   nan   0.0000   +nan   +nan\n",
                "  Q2                   1   0.0000   0.0000   +0.00000   +nan\n",
                "  Q3                   1   0.0000   0.0000   +0.00000   +nan\n",
                "  Q4                   1   1.0000   0.0000   -1.00000   +nan\n"
            )
        );
        // The -NaN carrier flips every word to its signed form.
        let negnan = PairedReport::new(
            "A".into(),
            "B".into(),
            None,
            arm_scores(&[NEG_NAN_W, 1.0f32.to_bits(), 0, 0]),
            arm_scores(&[0u32; 4]),
        );
        let negnan_prose = negnan.render_prose();
        let negnan_lines: Vec<&str> = negnan_prose.lines().collect();
        assert_eq!(
            negnan_lines[0],
            "A        mean NLL -nan  PPL -nan   (4 tokens)"
        );
        assert_eq!(
            negnan_lines[2],
            "paired B-A: mean -nan nats  t = +nan  95% CI [-nan, -nan]  PPL ratio -nan  B better on 1 / worse on 0 / tied 3"
        );
        assert_eq!(
            negnan_lines[8],
            "  Q1                   1   -nan   0.0000   -nan   +nan"
        );

        // Infinite mean against zeros: mean_diff -inf, se NaN → +nan t,
        // CI [-nan, -nan] from the inf−inf variance chain, ratio 0.00000
        // (exp(-inf)), counters IEEE-clean (better 2 / tied 2).
        let infzero = PairedReport::new(
            "A".into(),
            "B".into(),
            None,
            arm_scores(&[POS_INF_W, 1.0f32.to_bits(), 0, 0]),
            arm_scores(&[0u32; 4]),
        );
        let infzero_prose = infzero.render_prose();
        let infzero_lines: Vec<&str> = infzero_prose.lines().collect();
        assert_eq!(
            infzero_lines[0],
            "A        mean NLL inf  PPL inf   (4 tokens)"
        );
        assert_eq!(
            infzero_lines[2],
            "paired B-A: mean -inf nats  t = +nan  95% CI [-nan, -nan]  PPL ratio 0.00000  B better on 2 / worse on 0 / tied 2"
        );
        assert_eq!(
            infzero_lines[11],
            "  Q4                   1   inf   0.0000   -inf   +nan"
        );
        // Its JSON half: every non-finite numeric null, finite survivors plain.
        assert_eq!(
            infzero.render_json(),
            "{\"tool\":\"halogen-tools paired\",\"warning\":null,\
             \"a\":{\"label\":\"A\",\"n\":4,\"mean_nll\":null,\"ppl\":null},\
             \"b\":{\"label\":\"B\",\"n\":4,\"mean_nll\":0,\"ppl\":1},\
             \"paired\":{\"n\":4,\"mean_diff\":null,\"se\":null,\"t\":null,\"ci95\":[null,null],\
             \"ppl_ratio\":0,\"better\":2,\"worse\":0,\"tied\":2},\
             \"bands\":[{\"n\":4,\"a_nll\":null,\"b_nll\":0,\"diff\":null,\"t\":null,\"lo\":0,\"hi\":4}],\
             \"nll_quartiles\":[{\"n\":1,\"a_nll\":0,\"b_nll\":0,\"diff\":0,\"t\":null,\"q\":1},\
             {\"n\":1,\"a_nll\":0,\"b_nll\":0,\"diff\":0,\"t\":null,\"q\":2},\
             {\"n\":1,\"a_nll\":1,\"b_nll\":0,\"diff\":-1,\"t\":null,\"q\":3},\
             {\"n\":1,\"a_nll\":null,\"b_nll\":0,\"diff\":null,\"t\":null,\"q\":4}]}\n"
        );
    }

    #[test]
    fn empty_quartile_buckets_are_suppressed_and_keep_their_q_numbering() {
        // n = 2: the integer-division bucket boundaries leave Q1/Q3 EMPTY;
        // the reference drops those rows from the prose AND the JSON array,
        // while the surviving entries keep q 2 and 4 [RV n2-inf pair].
        let two = PairedReport::new(
            "A".into(),
            "B".into(),
            None,
            arm_scores(&[POS_INF_W, POS_INF_W]),
            arm_scores(&[0u32, 0]),
        );
        let prose = two.render_prose();
        assert!(prose.contains("  Q2                   1   inf   0.0000   -inf   +nan\n"));
        assert!(prose.contains("  Q4                   1   inf   0.0000   -inf   +nan\n"));
        assert!(!prose.contains("Q1"));
        assert!(!prose.contains("Q3"));
        let json = two.render_json();
        assert!(
            json.contains("{\"n\":1,\"a_nll\":null,\"b_nll\":0,\"diff\":null,\"t\":null,\"q\":2}")
        );
        assert!(
            json.contains("{\"n\":1,\"a_nll\":null,\"b_nll\":0,\"diff\":null,\"t\":null,\"q\":4}")
        );
        assert!(!json.contains("\"q\":1"));
        assert!(!json.contains("\"q\":3"));
    }

    #[test]
    fn custom_labels_wire_into_every_prose_column() {
        // [RV] labels-custom probe: the band and quartile headers and the
        // paragraph interpolate the ACTUAL labels; the arm lines and the
        // winner/loser summary pair follow suit; the JSON label fields too.
        let report = PairedReport::new(
            "ALPHA".into(),
            "BETA".into(),
            None,
            arm_scores(&[POS_NAN_W, 1.0f32.to_bits(), 0, 0]),
            arm_scores(&[0u32; 4]),
        );
        let prose = report.render_prose();
        let lines: Vec<&str> = prose.lines().collect();
        assert_eq!(lines[0], "ALPHA    mean NLL nan  PPL nan   (4 tokens)");
        assert_eq!(
            lines[3],
            "  band             n   ALPHA NLL   BETA NLL   paired diff      t"
        );
        assert_eq!(
            lines[5],
            "  NLL quartile (by ALPHA's own NLL; regression to the mean puts a small spurious"
        );
        assert_eq!(
            lines[7],
            "  NLL quartile      n   ALPHA NLL   BETA NLL     diff        t"
        );
        assert!(lines[2].starts_with("paired BETA-ALPHA:"));
        assert!(lines[2].contains("BETA better on 1"));
        let json = report.render_json();
        assert!(json.contains("{\"label\":\"ALPHA\""));
        assert!(json.contains("{\"label\":\"BETA\""));
    }

    #[test]
    fn the_nano_comparator_counts_ties_like_c_comparisons() {
        // The counter law in isolation: NaN diffs are NEITHER < 0 NOR > 0,
        // so they tie; signed-zero diffs tie too; only strict inequalities
        // move the counters (the old total_cmp folded NaN into better/worse
        // and flipped the direction label — the F2 defect).
        let mixed = PairedReport::new(
            "A".into(),
            "B".into(),
            None,
            arm_scores(&[POS_NAN_W, NEG_NAN_W, 2.0f32.to_bits(), 0]),
            arm_scores(&[0u32, 0, 1, 0]),
        );
        // diffs: [nan, nan, -1, 0] → better 1 (the -1), tied 3.
        assert_eq!(mixed.better, 1);
        assert_eq!(mixed.worse, 0);
        assert_eq!(mixed.tied, 3);
        // better >= worse keeps B the winner label (the captured tie quirk).
        assert_eq!(mixed.better_label, "B");
        assert_eq!(mixed.worse_label, "A");
    }

    #[test]
    fn paired_prose_rows_match_the_captures_byte_for_byte() {
        // The crafted-score witnesses (captures 143/150): a=[1..11], b is a
        // reversal-permutation. Rebuild the exact rendered rows.
        let a: Vec<f32> = (1..=11).map(|i| i as f32).collect();
        let b = [11f32, 1.0, 10.0, 2.0, 9.0, 3.0, 8.0, 4.0, 7.0, 5.0, 6.0];
        let bytes = |v: &[f32]| -> Vec<u8> { v.iter().flat_map(|f| f.to_le_bytes()).collect() };
        let report = PairedReport::new(
            "A".into(),
            "B".into(),
            None,
            scores(&bytes(&a), 11),
            scores(&bytes(&b), 11),
        );
        let prose = report.render_prose();
        let lines: Vec<&str> = prose.lines().collect();
        assert_eq!(
            lines[0],
            "A        mean NLL 6.00000  PPL 403.4288   (11 tokens)"
        );
        assert_eq!(lines[1], "B        mean NLL 6.00000  PPL 403.4288");
        assert_eq!(
            lines[2],
            "paired B-A: mean +0.00000 nats  t = +0.00  95% CI [-2.95481, +2.95481]  PPL ratio 1.00000  B better on 7 / worse on 4 / tied 0"
        );
        assert_eq!(
            lines[3],
            "  band             n   A NLL   B NLL   paired diff      t"
        );
        assert_eq!(
            lines[4],
            "  [     0,    11)     11   6.0000   6.0000   +0.00000   +0.00"
        );
        assert_eq!(
            lines[5],
            "  NLL quartile (by A's own NLL; regression to the mean puts a small spurious"
        );
        assert_eq!(
            lines[6],
            "   gain in the high quartiles, measured at 0.002 nats t 6 on arms that are identical)"
        );
        assert_eq!(
            lines[7],
            "  NLL quartile      n   A NLL   B NLL     diff        t"
        );
        assert_eq!(
            lines[8],
            "  Q1                   2   1.5000   6.0000   +4.50000   +0.82"
        );
        assert_eq!(
            lines[9],
            "  Q2                   3   4.0000   7.0000   +3.00000   +1.13"
        );
        assert_eq!(
            lines[10],
            "  Q3                   3   7.0000   5.0000   -2.00000   -1.31"
        );
        assert_eq!(
            lines[11],
            "  Q4                   3   10.0000   6.0000   -4.00000   -4.00"
        );
        // Identical arms: se = 0 → the captured NaN words and zero CI.
        let same = PairedReport::new(
            "A".into(),
            "B".into(),
            None,
            scores(&bytes(&[1.0_f32, 2.0, 3.0]), 3),
            scores(&bytes(&[1.0_f32, 2.0, 3.0]), 3),
        );
        let same_prose = same.render_prose();
        let same_lines: Vec<&str> = same_prose.lines().collect();
        assert_eq!(
            same_lines[2],
            "paired B-A: mean +0.00000 nats  t = +nan  95% CI [+0.00000, +0.00000]  PPL ratio 1.00000  B better on 0 / worse on 0 / tied 3"
        );
    }

    #[test]
    fn scan_flags_extracts_positionals_and_values() {
        let scanned = scan_flags(
            &argv(&[
                "head-dump",
                "f.hgn",
                "--rows",
                "r.hkr",
                "--out",
                "dir",
                "--max-tok",
                "x",
            ]),
            2,
        );
        assert_eq!(scanned.positionals, vec!["f.hgn".to_string()]);
        assert_eq!(scanned.rows.as_deref(), Some("r.hkr"));
        assert_eq!(scanned.out.as_deref(), Some("dir"));
        assert_eq!(scanned.max_tok.as_deref(), Some("x"));
        // Unknown flags are noise; their words are never positionals.
        let scanned = scan_flags(&argv(&["gguf-type", "x.gguf", "--bogus"]), 2);
        assert_eq!(scanned.positionals, vec!["x.gguf".to_string()]);
    }

    #[test]
    fn scan_dv_line_classes() {
        let ok = scan_dv_line(br#"{"cat":"alpha","ids":[5,6,7]}"#);
        assert!(matches!(&ok, DvLine::Ok { cat, elems } if cat == "alpha" && elems.len() == 3));
        assert!(matches!(
            scan_dv_line(br#"{"stream":"alpha","reply":"one"}"#),
            DvLine::Err(DvRowErr::NeedsKeys)
        ));
        // Top level must be an object (w16/w37).
        assert!(matches!(
            scan_dv_line(b"not json at all"),
            DvLine::Err(DvRowErr::NotObject)
        ));
        assert!(matches!(
            scan_dv_line(b"[]"),
            DvLine::Err(DvRowErr::NotObject)
        ));
        // Structural break — including the trailing-comma flavour (w21).
        assert!(matches!(
            scan_dv_line(br#"{"cat":"agent","ids":[10],}"#),
            DvLine::Err(DvRowErr::ExpectedString)
        ));
        // Non-string cat (numcat fixture class).
        assert!(matches!(
            scan_dv_line(br#"{"cat":5,"ids":[1]}"#),
            DvLine::Err(DvRowErr::ExpectedString)
        ));
        // ids shapes: scalar/null/object → not an array (w17/t5/w20).
        let shapes: Vec<&[u8]> = vec![
            br#"{"cat":"a","ids":7}"#,
            br#"{"cat":"a","ids":null}"#,
            br#"{"cat":"a","ids":{"x":1}}"#,
        ];
        for bad in shapes {
            assert!(matches!(
                scan_dv_line(bad),
                DvLine::Err(DvRowErr::IdsNotArray)
            ));
        }
        // Element classes: float shapes vs literals (t1/t2/w36/w45).
        assert!(matches!(
            scan_dv_line(br#"{"cat":"a","ids":[1000.5]}"#),
            DvLine::Err(DvRowErr::BadNumbers)
        ));
        assert!(matches!(
            scan_dv_line(br#"{"cat":"a","ids":[1e3]}"#),
            DvLine::Err(DvRowErr::BadNumbers)
        ));
        let lits: Vec<&[u8]> = vec![
            br#"{"cat":"a","ids":["1000"]}"#,
            br#"{"cat":"a","ids":[{"a":1}]}"#,
            br#"{"cat":"a","ids":[true]}"#,
            br#"{"cat":"a","ids":[null]}"#,
        ];
        for bad in lits {
            assert!(matches!(
                scan_dv_line(bad),
                DvLine::Err(DvRowErr::NonInteger)
            ));
        }
        // Duplicate keys are last-wins (w22).
        let dup = scan_dv_line(br#"{"cat":"agent","cat":"code","ids":[10]}"#);
        assert!(matches!(&dup, DvLine::Ok { cat, .. } if cat == "code"));
        // Empty array registers with zero members (t4).
        let empty = scan_dv_line(br#"{"cat":"chat-en","ids":[]}"#);
        assert!(matches!(&empty, DvLine::Ok { elems, .. } if elems.is_empty()));
        // Strings with embedded punctuation survive intact (scanner rewrite).
        let punct = scan_dv_line(br#"{"cat":"a,b","ids":[1,2]}"#);
        assert!(matches!(&punct, DvLine::Ok { cat, .. } if cat == "a,b"));
    }

    #[test]
    fn ids_comma_gaps_and_interior_whitespace_refuse_like_the_reference() {
        // [RV] 2026-12-29 review battery: comma gaps are NON-INTEGER,
        // interior whitespace/trailing signs are the BAD "ids" array class,
        // surrounding space/CR trims inertly, and a wholly-empty span (with
        // or without padding) stays the zero-member form.
        let gaps: [&[u8]; 5] = [
            br#"{"cat":"agent","ids":[10,]}"#,
            br#"{"cat":"agent","ids":[,10]}"#,
            br#"{"cat":"agent","ids":[,,10]}"#,
            br#"{"cat":"agent","ids":[,]}"#,
            br#"{"cat":"agent","ids":[10,,11]}"#,
        ];
        for gap in gaps {
            assert!(
                matches!(scan_dv_line(gap), DvLine::Err(DvRowErr::NonInteger)),
                "gap must classify non-integer"
            );
        }
        let junk: [&[u8]; 4] = [
            br#"{"cat":"agent","ids":[10 11]}"#,
            "{\"cat\":\"agent\",\"ids\":[10\t11]}".as_bytes(),
            "{\"cat\":\"agent\",\"ids\":[10+\t]}".as_bytes(),
            br#"{"cat":"agent","ids":[.]}"#,
        ];
        for j in junk {
            assert!(
                matches!(scan_dv_line(j), DvLine::Err(DvRowErr::BadNumbers)),
                "junk must classify bad-array"
            );
        }
        let mut padded = br#"{"cat":"agent","ids":["#.to_vec();
        padded.extend_from_slice(b" 10 ,\r20 ");
        padded.extend_from_slice(b"]}");
        assert!(matches!(
            scan_dv_line(&padded),
            DvLine::Ok { elems, .. } if elems == [10, 20]
        ));
        let hollow: [&[u8]; 2] = [
            br#"{"cat":"agent","ids":[]}"#,
            "{\"cat\":\"agent\",\"ids\":[  \t ]}".as_bytes(),
        ];
        for h in hollow {
            assert!(matches!(
                scan_dv_line(h),
                DvLine::Ok { elems, .. } if elems.is_empty()
            ));
        }
    }

    #[test]
    fn c_parse_ll_discards_junk_suffixes() {
        assert_eq!(c_parse_ll("12x34"), 12);
        assert_eq!(c_parse_ll("x"), 0);
        assert_eq!(c_parse_ll("-1"), -1);
        assert_eq!(c_parse_ll(" 42"), 42);
        assert_eq!(c_parse_ll(""), 0);
    }

    #[test]
    fn classify_elem_wraps_two_complement_corners() {
        assert!(matches!(classify_elem(b"-1000"), ElemClass::Number(v) if v == u64::MAX - 999));
        assert!(matches!(
            classify_elem(b"18446744073709551615"),
            ElemClass::Number(u64::MAX)
        ));
        // Above i64::MAX the sentinel engages; at the boundary the exact value
        // survives (the w25/probe-lit pair pins both sides).
        assert!(
            matches!(classify_elem(b"9223372036854775807"), ElemClass::Number(v) if v == i64::MAX as u64)
        );
        assert!(
            matches!(classify_elem(b"9223372036854775808"), ElemClass::Number(v) if v == u64::MAX)
        );
        // Low-32 funnel admissions: exact values, folded at the gate.
        assert!(matches!(classify_elem(b"4294967296"), ElemClass::Number(v) if v == 1 << 32));
        assert!(matches!(classify_elem(b"."), ElemClass::BadNumbers));
        assert!(matches!(classify_elem(b""), ElemClass::NonInteger));
        assert!(matches!(classify_elem(b"+"), ElemClass::NonInteger));
    }

    /// Scratch rows trees for the pipeline tests, rooted inside the crate's
    /// own `.tmp` (never the system temp directory).
    fn dv_scratch(name: &str) -> std::path::PathBuf {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(".tmp")
            .join(name);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    fn dv_write(dir: &std::path::Path, name: &str, body: &str) -> String {
        let path = dir.join(name);
        std::fs::write(&path, body).expect("write rows");
        path.display().to_string()
    }

    const DV_LANGS: [&str; 15] = [
        "ar", "de", "es", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "th", "tr", "vi", "zh",
    ];

    /// The tinyBase roster from the wave-5 generator: trio + every stream.
    fn dv_tiny_rows(en_ids: &[u64]) -> String {
        let mut body = format!(
            "{{\"cat\":\"chat-en\",\"ids\":[{}]}}\n",
            en_ids
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",")
        );
        for (i, lang) in DV_LANGS.iter().enumerate() {
            body += &format!(
                "{{\"cat\":\"chat-{lang}\",\"ids\":[{}]}}\n",
                20000 + i as u64
            );
        }
        body += "{\"cat\":\"chat-code\",\"ids\":[30000]}\n{\"cat\":\"code\",\"ids\":[8,9]}\n{\"cat\":\"agent\",\"ids\":[10]}\n";
        body
    }

    #[test]
    fn dv_pipeline_mirrors_the_wave5_goldens() {
        let dir = dv_scratch("dv-pipeline");
        let rows = dv_write(&dir, "tiny.jsonl", &dv_tiny_rows(&[1000, 1001]));
        // w1-shape: added(33) + pool[10,8,9,1000,1001] + 16 stream deltas.
        let av = argv(&["draft-vocab", "unused.lists", &rows]);
        let (notes, artifact) = draft_vocab_plan(&av).expect("plan");
        assert_eq!(notes.len(), 17, "every stream shortfalls at base 5");
        assert_eq!(artifact.base_seen, 5);
        assert_eq!(artifact.rows_in, 21);
        assert_eq!(artifact.dump_rows, 19);
        assert_eq!(artifact.words.len(), 54);
        assert_eq!(&artifact.words[..3], &[248044, 248045, 248046]);
        assert_eq!(&artifact.words[33..38], &[10, 8, 9, 1000, 1001]);
        assert_eq!(&artifact.words[38..40], &[20000, 20001]);
        assert_eq!(artifact.words[53], 30000);
        // Warned regime: every entry declares extras+base; deltas carry b/c.
        for entry in &artifact.entries {
            assert_eq!(entry.a, 38, "{}", entry.name);
        }
        let ar = &artifact.entries[1];
        assert_eq!((ar.b, ar.c), (38, 1));
        assert_eq!(artifact.entries[0].b, 0, "en shares the pool prefix");
        let summary = dv_summary(&artifact, "deadbeef", artifact.words.len() * 4 + 32 + 544);
        assert!(summary.contains("\"base_seen\": 5"));
        assert!(summary.contains("\"rows_in\": 21"));
        assert!(summary.contains("\"en\": {\"rows\": 38, \"base_rows\": 38, \"extra_rows\": 0}"));
        assert!(summary.contains("\"ar\": {\"rows\": 39, \"base_rows\": 38, \"extra_rows\": 1}"));

        // w9-shape: added ids colliding with chat-en prune the trio copies.
        let rows2 = dv_write(&dir, "collide.jsonl", &dv_tiny_rows(&[1000, 1001]));
        let av2 = argv(&[
            "draft-vocab",
            "unused.lists",
            &rows2,
            "--added",
            "1000:1002",
        ]);
        let (_notes2, artifact2) = draft_vocab_plan(&av2).expect("collide plan");
        assert_eq!(artifact2.base_seen, 3);
        assert_eq!(artifact2.words.len(), 21);
        assert_eq!(&artifact2.words[..5], &[1000, 1001, 10, 8, 9]);
        assert_eq!(artifact2.entries[0].a, 5, "warned a = extras(2)+base(3)");
    }

    #[test]
    fn shared_language_ids_keep_their_multiplicity_under_a_frozen_base() {
        // [RV] 2026-12-29 review battery (ov2 probe + shipped-asset census):
        // the seed phase (added run + trio groups) dedups globally, but the
        // frozen base then prunes stream blocks WITHOUT cross-stream dedup —
        // twelve languages sharing one id contribute twelve payload words,
        // and a stream member colliding with a TRIO member is pruned.
        let dir = dv_scratch("dv-mult");
        let mut body = String::from("{\"cat\":\"chat-en\",\"ids\":[1000,8]}\n");
        body.push_str("{\"cat\":\"chat-ar\",\"ids\":[20001]}\n");
        body.push_str("{\"cat\":\"chat-de\",\"ids\":[20002,10]}\n");
        body.push_str("{\"cat\":\"chat-es\",\"ids\":[20002,20003]}\n");
        for l in [
            "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "th", "tr", "vi", "zh",
        ] {
            body.push_str(&format!("{{\"cat\":\"chat-{l}\",\"ids\":[21000]}}\n"));
        }
        body.push_str("{\"cat\":\"chat-code\",\"ids\":[30000]}\n{\"cat\":\"code\",\"ids\":[8,9]}\n{\"cat\":\"agent\",\"ids\":[10]}\n");
        let rows = dv_write(&dir, "ov2.jsonl", &body);
        let av = argv(&["draft-vocab", "unused.lists", &rows]);
        let (_notes, artifact) = draft_vocab_plan(&av).expect("ov2 plan");
        // Reference-observed totals (ref binary, same argv): npool 54,
        // base_seen 4, rows_in 23, dump_rows 19.
        assert_eq!(artifact.words.len(), 54);
        assert_eq!(artifact.base_seen, 4);
        assert_eq!(artifact.rows_in, 23);
        assert_eq!(artifact.dump_rows, 19);
        let count = |w: u32| artifact.words.iter().filter(|&&x| x == w).count();
        assert_eq!(
            count(21000),
            12,
            "cross-language sharing keeps multiplicity"
        );
        assert_eq!(count(20002), 2, "es re-appends what de already appended");
        assert_eq!(count(10), 1, "the agent member is pruned from de's block");
        assert_eq!(count(8), 1, "chat-en/code share the seed-phase dedup");
        // Index-entry law: the en stream adds nothing (its category WAS a
        // seed-phase group); the code stream's chat-code member is new.
        assert_eq!((artifact.entries[0].b, artifact.entries[0].c), (0, 0));
        assert_eq!(artifact.entries[16].c, 1, "chat-code[30000] joins late");
        assert!(artifact.entries[16].b > 0);
        // Summary counters follow the multiplicity: es 37+2, de 37+1.
        // (DV_STREAMS order: en, ar, de, es, … → de=2, es=3.)
        let es = artifact.per_list[3];
        let de = artifact.per_list[2];
        assert_eq!((es.0, es.1, es.2), (39, 37, 2));
        assert_eq!((de.0, de.1, de.2), (38, 37, 1));
    }

    #[test]
    fn dv_pipeline_version_and_gate_laws() {
        let dir = dv_scratch("dv-gates");
        let rows = dv_write(&dir, "tiny.jsonl", &dv_tiny_rows(&[1000, 1001]));
        let mk = |extra: &[&str]| {
            let mut words = vec!["draft-vocab", "unused.lists", rows.as_str()];
            words.extend_from_slice(extra);
            argv(&words)
        };
        // Version stamping: non-zero vocab-id → version 2.
        let (_, a0) = draft_vocab_plan(&mk(&["--vocab-id", "0"])).expect("vid0");
        let (_, a7) = draft_vocab_plan(&mk(&["--vocab-id", "7"])).expect("vid7");
        assert_eq!((a0.version, a0.vocab_id), (1, 0));
        assert_eq!((a7.version, a7.vocab_id), (2, 7));
        // Junk option values parse with C prefix semantics (w41 → 0).
        let (_, ax) = draft_vocab_plan(&mk(&["--vocab-id", "x"])).expect("junk vid");
        assert_eq!((ax.version, ax.vocab_id), (1, 0));
        // Gate refusals (w8/w10/w34/w42): zero width, junk, reversed, negative.
        for (flag, expected) in [
            (
                "248050:248050",
                "draft-vocab: --added 248050:248050 is outside the vocabulary",
            ),
            (
                "abc:def",
                "draft-vocab: --added 0:0 is outside the vocabulary",
            ),
            (
                "248077:248044",
                "draft-vocab: --added 248077:248044 is outside the vocabulary",
            ),
            (
                "-1:5",
                "draft-vocab: --added -1:5 is outside the vocabulary",
            ),
        ] {
            let fail = draft_vocab_plan(&mk(&["--added", flag])).expect_err("gate refuses");
            assert_eq!(fail.rc, 2);
            assert_eq!(fail.lines[0], expected);
        }
        // Low-32 funnel applies to the VOCABULARY ITSELF ([RV] review
        // battery): `--vocab 4294967296` folds to 0 (any width refuses) and
        // `--vocab 5000000000` folds to 705032704 (8×10⁸ refuses).
        let fold_zero = draft_vocab_plan(&mk(&["--vocab", "4294967296", "--added", "0:100"]))
            .expect_err("folded vocab 0");
        assert_eq!(fold_zero.rc, 2);
        assert_eq!(
            fold_zero.lines[0],
            "draft-vocab: --added 0:100 is outside the vocabulary"
        );
        let fold_big = draft_vocab_plan(&mk(&["--vocab", "5000000000", "--added", "0:800000000"]))
            .expect_err("folded vocab 705032704");
        assert_eq!(fold_big.rc, 2);
        // Unknown option prints the message plus the usage block (w29).
        let fail = draft_vocab_plan(&argv(&["draft-vocab", "unused.lists", &rows, "--bogus"]))
            .expect_err("unknown option");
        assert_eq!(fail.rc, 2);
        assert_eq!(fail.lines[0], "draft-vocab: unknown option --bogus");
        assert_eq!(fail.lines[1], USAGE_DRAFT_VOCAB);
    }

    #[test]
    fn dv_pipeline_presence_and_range_fatals() {
        let dir = dv_scratch("dv-fatals");
        // Range refusal renders through the signed 32-bit reinterpretation
        // and beats later structural defects in the same file? No — w44:
        // structure precedes range within one line; across lines the first
        // defective line wins.
        let rows_oob = dv_write(&dir, "oob.jsonl", &dv_tiny_rows(&[260000]));
        let fail = draft_vocab_plan(&argv(&["draft-vocab", "unused.lists", &rows_oob]))
            .expect_err("range refusal");
        assert_eq!(fail.rc, 1);
        assert!(fail.lines[0].contains("id 260000 outside the vocabulary"));
        // The bound is the effective vocab (w39a/w39b).
        let ok = draft_vocab_plan(&argv(&[
            "draft-vocab",
            "unused.lists",
            &rows_oob,
            "--vocab",
            "300000",
        ]))
        .expect("effective bound admits 260000");
        assert!(ok.1.base_seen >= 4);
        // Trio presence: a duplicate-cat last-wins row erases `agent` (w22).
        let rows_dup = dv_write(
            &dir,
            "dup.jsonl",
            &format!(
                "{{\"cat\":\"agent\",\"cat\":\"code\",\"ids\":[10]}}\n{}",
                dv_tiny_rows(&[1000, 1001])
                    .lines()
                    .filter(|l| !l.contains("\"cat\":\"code\"") && !l.contains("\"cat\":\"agent\""))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        );
        let fail = draft_vocab_plan(&argv(&["draft-vocab", "unused.lists", &rows_dup]))
            .expect_err("dup key erases agent");
        assert_eq!(fail.rc, 1);
        assert!(fail.lines[0].contains("no rows of category agent"));
        // Absent stream warns first, then kills (w13).
        let rows_fr = dv_write(
            &dir,
            "nofrench.jsonl",
            &dv_tiny_rows(&[1000, 1001])
                .lines()
                .filter(|l| !l.contains("\"cat\":\"chat-fr\""))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        let fail = draft_vocab_plan(&argv(&["draft-vocab", "unused.lists", &rows_fr]))
            .expect_err("absent stream");
        assert_eq!(fail.rc, 1);
        assert!(fail
            .lines
            .iter()
            .any(|l| l == "draft-vocab: list fr: the base holds 5 ids, fewer than its 48000"));
        assert_eq!(
            fail.lines.last().unwrap(),
            "draft-vocab: no rows of category chat-fr (list fr)"
        );
    }

    #[test]
    fn manifest_split_keeps_blank_lines() {
        assert_eq!(split_manifest_lines(b"a\tb\n"), vec!["a\tb".to_string()]);
        assert_eq!(
            split_manifest_lines(b"a\n\n"),
            vec!["a".to_string(), "".to_string()]
        );
        assert_eq!(split_manifest_lines(b""), Vec::<String>::new());
    }

    #[test]
    fn head_loader_dialect_messages() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".tmp");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let missing = dir.join("no-such-head-file.bin");
        assert_eq!(
            load_head_gate(missing.display().to_string().as_str()).unwrap_err(),
            format!("halogen head: {}: cannot read", missing.display())
        );
        let junk = dir.join("head-junk.bin");
        std::fs::write(&junk, b"not-a-real-checkpoint\n").expect("write");
        assert_eq!(
            load_head_gate(junk.display().to_string().as_str()).unwrap_err(),
            format!("halogen head: {}: not an .hgn file", junk.display())
        );
    }
}
