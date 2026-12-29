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
const DV_VOCAB_DEFAULT: u64 = 248320;
/// Required row categories, in the reference's reporting order (the parenthetical
/// of the refusal names exactly these three [RV] capture case 123; the
/// multilingual list arithmetic beyond presence stays deferred).
const DV_REQUIRED_CATEGORIES: [&str; 3] = ["chat-en", "code", "agent"];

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
        // `se == 0` yields NaN — the captured `t = +nan` / JSON `null`
        // behaviour for identical arms.
        let t = if se > 0.0 { mean_diff / se } else { f64::NAN };
        let (mut better, mut worse, mut tied) = (0usize, 0usize, 0usize);
        for d in &diffs {
            match d.total_cmp(&0.0) {
                std::cmp::Ordering::Less => better += 1,
                std::cmp::Ordering::Greater => worse += 1,
                std::cmp::Ordering::Equal => tied += 1,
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
        // Quartile buckets: sort positions by A's own NLL ascending, split by
        // integer division lo = i*n/4 (n=11 → 2/3/3/3; n=10 → 2/3/2/3
        // [RV] cases 143/150).
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&i, &j| xs[i].total_cmp(&xs[j]));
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
            "{:<9}mean NLL {:.5}  PPL {}   ({} tokens)\n",
            self.label_a,
            self.mean_a,
            finite_word(self.mean_a.exp()),
            self.n
        ));
        out.push_str(&format!(
            "{:<9}mean NLL {:.5}  PPL {}\n",
            self.label_b,
            self.mean_b,
            finite_word(self.mean_b.exp())
        ));
        out.push_str(&format!(
            "paired {}-{}: mean {:+.5} nats  t = {}  95% CI [{:+.5}, {:+.5}]  PPL ratio {:.5}  {} better on {} / worse on {} / tied {}\n",
            self.better_label,
            self.worse_label,
            self.mean_diff,
            t_inline(self.t),
            self.ci_lo,
            self.ci_hi,
            self.ppl_ratio,
            self.better_label,
            self.better,
            self.worse,
            self.tied
        ));
        // Band table: the 0.22.3 capture shows a single full-range band; the
        // multi-band segmentation rule is deferred depth. Band t matches the
        // global paired t on every witness (local-vs-global indistinguishable
        // at one band — noted in the spec). Every numeric cell is separated
        // by a literal triple space; widths only pad narrow values.
        out.push_str("  band             n   A NLL   B NLL   paired diff      t\n");
        out.push_str(&format!(
            "  [{lo:>6},{hi:>6}) {n:>6}   {a:.4}   {b:.4}   {d:+.5}   {t}\n",
            lo = 0usize,
            hi = self.n,
            n = self.n,
            a = self.mean_a,
            b = self.mean_b,
            d = self.mean_diff,
            t = t_inline(self.t),
        ));
        out.push_str("  NLL quartile (by A's own NLL; regression to the mean puts a small spurious\n   gain in the high quartiles, measured at 0.002 nats t 6 on arms that are identical)\n");
        out.push_str("  NLL quartile      n   A NLL   B NLL     diff        t\n");
        for (q, (count, a_mean, b_mean, diff, tq)) in self.quartiles.iter().enumerate() {
            out.push_str(&format!(
                "  {label:<21}{count}   {a:.4}   {b:.4}   {d:+.5}   {t}\n",
                label = format!("Q{}", q + 1),
                count = count,
                a = a_mean,
                b = b_mean,
                d = diff,
                t = t_inline(*tq),
            ));
        }
        out
    }

    fn render_json(&self) -> String {
        let arm_json = |label: &str, mean: f64| {
            let ppl = mean.exp();
            let ppl_field = if ppl.is_finite() {
                fmt_g(ppl)
            } else {
                "null".to_string()
            };
            format!(
                "{{\"label\":\"{label}\",\"n\":{},\"mean_nll\":{},\"ppl\":{}}}",
                self.n,
                fmt_g(mean),
                ppl_field
            )
        };
        let null_num = |v: f64| {
            if v.is_finite() {
                fmt_g(v)
            } else {
                "null".to_string()
            }
        };
        let bands = format!(
            "{{\"n\":{},\"a_nll\":{},\"b_nll\":{},\"diff\":{},\"t\":{},\"lo\":0,\"hi\":{}}}",
            self.n,
            fmt_g(self.mean_a),
            fmt_g(self.mean_b),
            fmt_g(self.mean_diff),
            null_num(self.t),
            self.n,
        );
        let quartiles: Vec<String> = self
            .quartiles
            .iter()
            .enumerate()
            .map(|(q, (count, a_mean, b_mean, diff, tq))| {
                format!(
                    "{{\"n\":{count},\"a_nll\":{},\"b_nll\":{},\"diff\":{},\"t\":{},\"q\":{}}}",
                    fmt_g(*a_mean),
                    fmt_g(*b_mean),
                    fmt_g(*diff),
                    null_num(*tq),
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
            fmt_g(self.mean_diff),
            fmt_g(self.se),
            null_num(self.t),
            fmt_g(self.ci_lo),
            fmt_g(self.ci_hi),
            fmt_g(self.ppl_ratio),
            self.better,
            self.worse,
            self.tied,
            bands,
            quartiles.join(","),
        )
    }
}

/// `%.4f`-style rendering that prints C words for non-finite values.
fn finite_word(v: f64) -> String {
    if v.is_nan() {
        "nan".to_string()
    } else if v.is_infinite() {
        if v.is_sign_negative() {
            "-inf".to_string()
        } else {
            "inf".to_string()
        }
    } else {
        format!("{v:.4}")
    }
}

/// A signed `%+.2f`-style inline field for table/summary tails: finite
/// values print plainly; non-finite values print `+nan`/`-nan`/`+inf`/`-inf`
/// (glibc keeps the sign on NaN — captured as `t = +nan`).
fn t_inline(t: f64) -> String {
    if t.is_finite() {
        format!("{t:+.2}")
    } else {
        signed_word(t, 2)
    }
}

/// C `printf`-style signed word for non-finite values (`%+` flag keeps the
/// sign on NaN in glibc — captured as `t = +nan`).
fn signed_word(v: f64, _places: usize) -> String {
    let sign = if v.is_sign_negative() { '-' } else { '+' };
    if v.is_nan() {
        format!("{sign}nan")
    } else {
        format!("{sign}inf")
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
/// [--vocab V]` — the gate order ([RV] cases 105–109, 123–128): presence of
/// OUT + ≥1 rows file; `--added` syntax (`FIRST:END`, both integers — junk
/// refuses to the usage block); the effective added range vs the effective
/// vocabulary (defaults 248044:248077 / 248320 — the refusal message prints
/// the *substituted* pair); then each rows file in order: open failure →
/// `draft-vocab: cannot open <path>` (exit **1**), line-wise structural
/// parse (`expected a string` / `a row needs "cat" and "ids"`, 1-based line
/// numbers), then required-category presence (`chat-en` first). The
/// multilingual list/vocab arithmetic below that point is deferred depth
/// (the port stops silently at exit 1, matching the observed refusal class).
fn draft_vocab(argv: &[String]) -> i32 {
    let scanned = scan_flags(argv, 2);
    let rows_files: Vec<String> = scanned.positionals.iter().skip(1).cloned().collect();
    if scanned.positionals.is_empty() || rows_files.is_empty() {
        return usage(USAGE_DRAFT_VOCAB);
    }
    // `--added FIRST:END` syntax gate.
    let added_pair: Option<(u64, u64)> = match &scanned.added {
        None => None,
        Some(raw) => {
            let Some((lo, hi)) = raw.split_once(':') else {
                return usage(USAGE_DRAFT_VOCAB);
            };
            let lo_parsed = parse_uint(lo);
            let hi_parsed = parse_uint(hi);
            if lo_parsed.is_none() || hi_parsed.is_none() {
                return usage(USAGE_DRAFT_VOCAB);
            }
            Some((lo_parsed.expect("parsed"), hi_parsed.expect("parsed")))
        }
    };
    let vocab: u64 = scanned
        .vocab
        .as_deref()
        .and_then(parse_uint)
        .unwrap_or(DV_VOCAB_DEFAULT);
    let (added_lo, added_hi) = added_pair.unwrap_or(DV_ADDED_DEFAULT);
    if added_hi > vocab {
        eprintln!("draft-vocab: --added {added_lo}:{added_hi} is outside the vocabulary");
        return 2;
    }
    // Rows parse + category presence.
    let mut categories: Vec<String> = Vec::new();
    for path in &rows_files {
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("draft-vocab: cannot open {path}");
            return 1;
        };
        for (number, line) in split_manifest_lines(&bytes).into_iter().enumerate() {
            match scan_json_row(&line) {
                RowScan::BadKind => {
                    eprintln!("draft-vocab: {path} line {}: expected a string", number + 1);
                    return 1;
                }
                RowScan::IncompleteKeys => {
                    eprintln!(
                        "draft-vocab: {path} line {}: a row needs \"cat\" and \"ids\"",
                        number + 1
                    );
                    return 1;
                }
                RowScan::Cat(cat) => categories.push(cat),
            }
        }
    }
    for required in DV_REQUIRED_CATEGORIES {
        if !categories.iter().any(|c| c == required) {
            eprintln!(
                "draft-vocab: no rows of category {required} (the base needs chat-en, code and agent)"
            );
            return 1;
        }
    }
    // Deep stage (multilingual list building / vocab arithmetic) — deferred.
    1
}

enum RowScan {
    BadKind,
    IncompleteKeys,
    Cat(String),
}

/// Minimal JSON-object scanner for the rows lines, calibrated to the three
/// observed 0.22.3 refusal classes ([RV] cases 107/124/125): a line that
/// does not open with `{` followed by a quoted key, or whose value stream
/// runs out before the closing brace, reports `expected a string`; an object
/// missing the `cat`/`ids` keys reports `a row needs "cat" and "ids"`;
/// otherwise the `cat` string value is returned. Nested/deep-escaping
/// semantics beyond the captured class are deferred.
fn scan_json_row(line: &str) -> RowScan {
    let bytes = line.as_bytes();
    let mut pos = 0;
    let skip_space = |pos: &mut usize| {
        while bytes.get(*pos).is_some_and(|b| b.is_ascii_whitespace()) {
            *pos += 1;
        }
    };
    skip_space(&mut pos);
    if bytes.get(pos) != Some(&b'{') {
        return RowScan::BadKind;
    }
    pos += 1;
    let mut keys: Vec<String> = Vec::new();
    let mut cat: Option<String> = None;
    loop {
        skip_space(&mut pos);
        match bytes.get(pos) {
            Some(b'}') => break,
            Some(b'"') => {}
            _ => return RowScan::BadKind,
        }
        // Key string.
        pos += 1;
        let key_start = pos;
        while !matches!(bytes.get(pos), Some(b'"') | None) {
            pos += 1;
        }
        let key = String::from_utf8_lossy(&bytes[key_start..pos]).to_string();
        pos += 1; // closing quote
        skip_space(&mut pos);
        if bytes.get(pos) != Some(&b':') {
            return RowScan::BadKind;
        }
        pos += 1;
        skip_space(&mut pos);
        // Value: any token up to the next top-level `,` or `}`. String values
        // keep their inner text (comma-containing strings would need depth
        // tracking — deferred).
        let value_start = pos;
        let mut depth = 0usize;
        while let Some(b) = bytes.get(pos) {
            match b {
                b',' | b'}' if depth == 0 => break,
                b'[' | b'{' => depth += 1,
                b']' | b'}' => depth = depth.saturating_sub(1),
                _ => {}
            }
            pos += 1;
        }
        let value = &line[value_start..pos];
        if key == "cat" {
            let trimmed = value.trim();
            if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
                cat = Some(trimmed[1..trimmed.len() - 1].to_string());
            }
        }
        keys.push(key);
        skip_space(&mut pos);
        match bytes.get(pos) {
            Some(b',') => pos += 1,
            Some(b'}') => {}
            _ => return RowScan::BadKind,
        }
    }
    if !keys.iter().any(|k| k == "cat") || !keys.iter().any(|k| k == "ids") {
        return RowScan::IncompleteKeys;
    }
    match cat {
        Some(c) => RowScan::Cat(c),
        None => RowScan::IncompleteKeys,
    }
}

fn parse_uint(text: &str) -> Option<u64> {
    let body = text.trim_start();
    let body = body.strip_prefix('+').unwrap_or(body);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    body.parse().ok()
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
        assert_eq!(signed_word(f64::NAN, 2), "+nan");
        assert_eq!(signed_word(-f64::NAN, 2), "-nan");
        assert_eq!(signed_word(f64::INFINITY, 2), "+inf");
        assert_eq!(finite_word(f64::INFINITY), "inf");
        assert_eq!(finite_word(403.42879349273511_f64), "403.4288");
        assert_eq!(finite_word(244.69193226422038), "244.6919");
        // Inline signed cells (captures 143/150/71).
        assert_eq!(t_inline(0.0), "+0.00");
        assert_eq!(t_inline(f64::NAN), "+nan");
        assert_eq!(t_inline(-1.3093073414159542), "-1.31");
        assert_eq!(format!("{:+.5}", 0.0_f64), "+0.00000");
        assert_eq!(format!("{:+.5}", -2.9548111768620839_f64), "-2.95481");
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
    fn scan_json_row_classes() {
        assert!(
            matches!(scan_json_row(r#"{"cat":"alpha","ids":[5,6,7]}"#), RowScan::Cat(c) if c == "alpha")
        );
        assert!(matches!(
            scan_json_row(r#"{"stream":"alpha","reply":"one"}"#),
            RowScan::IncompleteKeys
        ));
        assert!(matches!(scan_json_row("{oops"), RowScan::BadKind));
        // Line 2 of the dv-second fixture behaved identically in the capture.
        assert!(matches!(
            scan_json_row(r#"{"cat":"beta","reply":"no ids here"}"#),
            RowScan::IncompleteKeys
        ));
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
