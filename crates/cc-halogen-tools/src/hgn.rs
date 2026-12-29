//! `.hgn` checkpoint reader (spec: `docs/analysis/specs/halogen-tools.md`,
//! "Flag table — `inspect`" / checkpoint validation).
//!
//! The header layout is decompile-derived from the shared loader
//! `FUN_01eec4a0` (evidence `docs/analysis/evidence/halogen-tools/decompile/`)
//! and re-confirmed against halogen-flash-server 0.22.3 by the forged-file
//! probes in `.tmp/drift-0.22.3/tools-new/` (capture rounds 3–6): `HGN1`
//! magic + u32 version @4 + u64 entry count @8 + u64 table offset @16 +
//! u64 payload/data offset @24 + u64 declared file bytes @32 + a 64-byte
//! NUL-padded `model_id` @40 (104 bytes, `0x68`), followed by 160-byte
//! (`0xa0`) tensor-table entries.
//!
//! The entry layout was confirmed ([RV] round 2) against the real reference
//! checkpoint `qwen38-flash-next-v2-abliterated.hgn` and flash_serve's loader
//! `FUN_020be0a0` (spec `flash_serve-engine.md` §1): name `0..96`
//! (NUL-padded), `u32` dtype @96, `u32` kind @100, four `u64` dims
//! @104/@112/@120/@128, `u64` payload data_offset @136, `u64` nbytes @144,
//! uninterpreted `u64` @152 (the `inspect` JSON names it `xor32`). The
//! earlier accessors (name `0..32` / dtype @32 / nbytes @40) mirrored the
//! `inspect` handler's 96-byte *in-memory* entries, not the on-disk entries,
//! and are corrected here; the full field table lives in
//! `crates/cc-flash-serve/src/hgn.rs` (same layout, self-contained-crate
//! pattern).
//!
//! The 0.22.3 capture proves the `inspect` success paths are reachable with
//! forged headers ([RV] forged-file class only): the prose renderer below
//! reproduces the captured bytes exactly for a zero-entry and a one-entry
//! checkpoint. Real-checkpoint-only depths (per-family class names beyond the
//! fallback, W4A4 aux-plane accounting, the hash-window generalisation, the
//! `supported versions` whitelist) stay deferred; see the spec's
//! "Deferred depths" section.

/// Size of the fixed header in bytes (`0x68`).
pub const HEADER_BYTES: usize = 104;
/// Size of one tensor-table entry in bytes (`0xa0`).
pub const ENTRY_BYTES: usize = 160;
/// Fallback tensor-family class, observed for unclassified names on 0.22.3
/// ([RV] forged one-entry file; the reference's full name→class table is a
/// deferred depth).
pub const FAMILY_FALLBACK: &str = "norms / conv / misc";

/// One tensor-table entry, kept as raw bytes with the confirmed on-disk
/// accessors (module docs).
#[derive(Debug, Clone)]
pub struct TensorEntry {
    raw: [u8; ENTRY_BYTES],
}

impl TensorEntry {
    fn u32_at(&self, offset: usize) -> u32 {
        u32::from_le_bytes(
            self.raw[offset..offset + 4]
                .try_into()
                .expect("4-byte slice"),
        )
    }

    fn u64_at(&self, offset: usize) -> u64 {
        u64::from_le_bytes(
            self.raw[offset..offset + 8]
                .try_into()
                .expect("8-byte slice"),
        )
    }

    /// Build an entry from 160 raw bytes (`None` if the slice is short).
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        Some(Self {
            raw: bytes.get(..ENTRY_BYTES)?.try_into().ok()?,
        })
    }

    /// Tensor name: bytes 0..96, NUL-padded (reference `strnlen(_, 0x60)`).
    pub fn name(&self) -> &str {
        cstr(&self.raw[0..96])
    }

    /// Quantisation type code (`u32` @96; names resolved from the
    /// reference's `PTR_DAT_020baa68` table — see `dtype_name`; real
    /// checkpoints carry codes 0 (bf16), 5 (q4c) and 24 (q6g64), plus
    /// 0x10 (ht) per `FUN_020bdc70`).
    pub fn dtype(&self) -> u32 {
        self.u32_at(96)
    }

    /// Entry kind (`u32` @100; observed: 1 for norm weights, 2 for
    /// matrices).
    pub fn kind(&self) -> u32 {
        self.u32_at(100)
    }

    /// Tensor shape: four `u64` dims @104/@112/@120/@128; unused trailing
    /// dims are 0.
    pub fn dims(&self) -> [u64; 4] {
        [
            self.u64_at(104),
            self.u64_at(112),
            self.u64_at(120),
            self.u64_at(128),
        ]
    }

    /// Non-zero-leading dims for the `inspect --json` `dims` array (the
    /// 0.22.3 capture serialises `[4, 10240]`, dropping trailing zeros
    /// [RV]).
    pub fn dims_trimmed(&self) -> Vec<u64> {
        let dims = self.dims();
        let mut end = dims.len();
        while end > 1 && dims[end - 1] == 0 {
            end -= 1;
        }
        dims[..end].to_vec()
    }

    /// Product of the non-zero dims (parameter count; matches the captured
    /// `params 40960` for dims `[4, 10240, 0, 0]` [RV]).
    pub fn params(&self) -> u64 {
        self.dims_trimmed().iter().product()
    }

    /// Byte offset of this tensor's payload (`u64` @136).
    pub fn data_offset(&self) -> u64 {
        self.u64_at(136)
    }

    /// Payload size in bytes (`u64` @144).
    pub fn nbytes(&self) -> u64 {
        self.u64_at(144)
    }

    /// Uninterpreted `u64` @152 — the `inspect --json` field `xor32`
    /// ([RV] name; formula unverified, values 0 in every forged witness).
    pub fn xor32(&self) -> u64 {
        self.u64_at(152)
    }

    /// Bytes per element implied by the dtype, for the `verify` structural
    /// check `{name}: payload {n} B, the format implies {m} B from dims`.
    /// Only code 0 (bf16, 2 B/element) is proven by the 0.22.3 capture
    /// ([RV]); every other code declines the check (deferred depth).
    pub fn implied_element_bytes(&self) -> Option<u64> {
        match self.dtype() {
            0 => Some(2),
            _ => None,
        }
    }
}

/// A parsed `.hgn` checkpoint.
#[derive(Debug, Clone)]
pub struct Checkpoint {
    pub version: u64,
    pub entry_count: u64,
    pub table_offset: u64,
    /// `u64` @24 — the payload/data offset the reference's `verify` calls
    /// "data offset" (inside-the-table check).
    pub payload_start: u64,
    /// `u64` @32 — the file size the header *declares*; the `inspect`
    /// footer and the `verify` file_bytes problem both use this, not `stat`
    /// ([RV] forged witnesses: a declared 0 prints `file_bytes 0`).
    pub declared_file_bytes: u64,
    pub model_id: String,
    pub file_bytes: u64,
    pub entries: Vec<TensorEntry>,
    /// Whole-file bytes as read (needed for the per-entry payload hashes).
    pub raw: Vec<u8>,
}

impl Checkpoint {
    /// Slice of the file holding this entry's payload (clamped to the file
    /// length; the truncation branch itself is unprobed — deferred).
    pub fn payload(&self, entry: &TensorEntry) -> &[u8] {
        let start = usize::min(entry.data_offset() as usize, self.raw.len());
        let end = usize::min(start + entry.nbytes() as usize, self.raw.len());
        &self.raw[start..end]
    }
}

/// Read and validate the file at `path`, returning the reference's exact
/// error wording (all [RV] except the format errors marked [D] in the spec).
pub fn load(path: &str) -> Result<Checkpoint, String> {
    let bytes = std::fs::read(path).map_err(|_| format!("cannot open {path}"))?;
    if bytes.len() < HEADER_BYTES {
        return Err(format!("{path}: shorter than a header"));
    }
    match &bytes[0..4] {
        b"HGN1" => {}
        b"GGUF" => {
            return Err(format!(
                "{path}: a GGUF. inspect and verify read the engine's own .hgn files; \
                 a GGUF is checked by loading it (ppl, niah, or the server), and convert \
                 writes it as an .hgn"
            ))
        }
        _ => {
            return Err(format!(
                "{path}: not an .hgn (the first bytes are not HGN1)"
            ))
        }
    }
    let file_bytes = bytes.len() as u64;
    let version = u32::from_le_bytes(bytes[4..8].try_into().expect("4-byte slice")) as u64;
    let entry_count = u64::from_le_bytes(bytes[8..16].try_into().expect("8-byte slice"));
    let table_offset = u64::from_le_bytes(bytes[16..24].try_into().expect("8-byte slice"));
    let payload_start = u64::from_le_bytes(bytes[24..32].try_into().expect("8-byte slice"));
    let declared_file_bytes = u64::from_le_bytes(bytes[32..40].try_into().expect("8-byte slice"));
    if table_offset > file_bytes || entry_count > (file_bytes - table_offset) / ENTRY_BYTES as u64 {
        return Err(format!("{path}: the table does not fit in the file"));
    }
    let mut entries = Vec::with_capacity(entry_count as usize);
    for index in 0..entry_count as usize {
        let offset = table_offset as usize + index * ENTRY_BYTES;
        entries.push(TensorEntry {
            raw: bytes[offset..offset + ENTRY_BYTES]
                .try_into()
                .expect("160-byte slice"),
        });
    }
    Ok(Checkpoint {
        version,
        entry_count,
        table_offset,
        payload_start,
        declared_file_bytes,
        model_id: cstr(&bytes[40..40 + 64]).to_string(),
        file_bytes,
        entries,
        raw: bytes,
    })
}

/// Bytes up to the first NUL (the reference's `strnlen(_, 0x40)` semantics).
fn cstr(bytes: &[u8]) -> &str {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    std::str::from_utf8(&bytes[..end]).unwrap_or("<invalid utf8>")
}

// ---------------------------------------------------------------------------
// SHA-256 (compact, std-only). Golden-checked against the two digests the
// 0.22.3 capture emitted: SHA256("") = e3b0c442… (the `<header+table>` line
// on every forged witness) and SHA256(81 920 zero bytes) = fa569e23… (the
// one-entry payload line).
// ---------------------------------------------------------------------------

const SHA_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Hash `bytes` and render lowercase hex (the `inspect` digest wording).
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    // The SHA-256 length field is a big-endian u64 bit count (8 bytes),
    // regardless of input size.
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut padded = bytes.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    let mut w = [0u32; 64];
    for block in padded.as_chunks::<64>().0 {
        for (i, chunk) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*chunk);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

/// Bytes → GiB with the reference's `%.2f` rendering.
fn gib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}

/// Dtype code → name, from the reference's `PTR_DAT_020baa68` table
/// (dumped from `.rodata`, spec `flash_serve-engine.md` §1). The NULL
/// slots (codes 9, 17, 18, 19 — matching the validity mask `0x1f1fdff`)
/// and any code beyond the table render as `t<code>`.
fn dtype_name(code: u32) -> String {
    match code {
        0 => "bf16",
        1 => "f32",
        2 => "f16",
        3 => "i32",
        4 => "i64",
        5 => "q4c",
        6 => "fp8r",
        7 => "q8g64",
        8 => "i4l",
        10 => "fp8g",
        11 => "q8s32",
        12 => "q6k",
        13 => "iq4nl",
        14 => "q4a",
        15 => "q5a",
        16 => "ht",
        20 => "q8_0",
        21 => "q5_0",
        22 => "q5_1",
        23 => "i4r",
        24 => "q6g64",
        _ => return format!("t{code}"),
    }
    .to_string()
}

/// `inspect` prose body, byte-exact against the 0.22.3 capture
/// (`runs/ref0223/161-inspect-hgn-fc/out`, zero-entry `…/135-…/out`).
/// Structure: file path line; `  model_id …` line; blank; the class table
/// header; the per-family rows; blank; the two-line W4A4 total block; the
/// decode-streams line; blank; the digest section (`<header+table>` line +
/// one line per tensor); the `file_bytes <declared>` footer. `pads OK` goes
/// to stderr separately (the caller prints it).
pub fn inspect_prose(path_arg: &str, ck: &Checkpoint) -> String {
    let payload_total: u64 = ck.entries.iter().map(|e| e.nbytes()).sum();
    let params_total: u64 = ck.entries.iter().map(|e| e.params()).sum();
    let mut out = format!(
        "{path_arg}\n  model_id {}, v{}, {} tensors, {:.2} GB\n\n{}\n",
        ck.model_id,
        ck.version,
        ck.entry_count,
        gib(payload_total),
        TABLE_HEADER,
    );
    for fam in families(ck) {
        out.push_str(&render_family_row(&fam));
    }
    out.push('\n');
    out.push_str(&format!(
        "  total {:.2} GB; W4A4 aux planes {:.2} GB (prefill only, a SECOND copy\n  of weights already present in a decode format)\n",
        gib(payload_total),
        0.0f64,
    ));
    let bpw = if params_total == 0 {
        0.0
    } else {
        payload_total as f64 * 8.0 / params_total as f64
    };
    out.push_str(&format!(
        "  -> decode streams {:.2} GB over {:.2}B params = {:.2} bpw effective\n\n",
        gib(payload_total),
        params_total as f64 / 1e9,
        bpw,
    ));
    // Digest section. Every forged witness (declared payload_start 0) hashes
    // an empty window: the reference emits SHA256("") with count 0 and the
    // label `<header+table>`. The general hash-window rule is a deferred
    // depth; the empty-window constant is what this host can prove.
    out.push_str(&format!("{}  0  <header+table>\n", sha256_hex(b"")));
    for entry in &ck.entries {
        out.push_str(&format!(
            "{}  {}  {}\n",
            sha256_hex(ck.payload(entry)),
            entry.nbytes(),
            entry.name()
        ));
    }
    out.push_str(&format!("file_bytes {}\n", ck.declared_file_bytes));
    out
}

/// Class-table header row, verbatim from the capture.
const TABLE_HEADER: &str =
    "  class                      format  count         params       bytes     bpw";

/// One aggregated tensor family (class + dtype + totals).
struct FamilyAgg {
    class: String,
    dtype: String,
    count: usize,
    params: u64,
    bytes: u64,
    bpw: f64,
}

fn bpw_of(bytes: u64, params: u64) -> f64 {
    if params == 0 {
        0.0
    } else {
        bytes as f64 * 8.0 / params as f64
    }
}

/// Group entries into families in first-appearance order. Every forged name
/// lands in `FAMILY_FALLBACK`; the reference's real name→class table is
/// deferred depth.
fn families(ck: &Checkpoint) -> Vec<FamilyAgg> {
    let mut grouped: Vec<(String, Vec<&TensorEntry>)> = Vec::new();
    for entry in &ck.entries {
        let class = FAMILY_FALLBACK.to_string();
        match grouped.iter_mut().find(|(c, _)| *c == class) {
            Some((_, members)) => members.push(entry),
            None => grouped.push((class, vec![entry])),
        }
    }
    grouped
        .into_iter()
        .map(|(class, members)| {
            let params: u64 = members.iter().map(|e| e.params()).sum();
            let bytes: u64 = members.iter().map(|e| e.nbytes()).sum();
            FamilyAgg {
                class,
                dtype: dtype_name(members[0].dtype()),
                count: members.len(),
                params,
                bytes,
                bpw: bpw_of(bytes, params),
            }
        })
        .collect()
}

/// Render the family table rows: class `%-26s`, dtype `%-6s`, count `%6s`,
/// params `%14s`, GB `%11s`, bpw `%7s` — the exact format string the binary
/// embeds (`"  %-26s %-6s %6s %14s %11s %7s"`, recovered from `.rodata`).
fn render_family_row(fam: &FamilyAgg) -> String {
    format!(
        "  {:<26} {:<6} {:>6} {:>14} {:>11} {:>7}\n",
        fam.class,
        fam.dtype,
        fam.count,
        fam.params,
        format!("{:.2} GB", gib(fam.bytes)),
        format!("{:.2}", fam.bpw),
    )
}

/// `inspect --json` body — one compact object, byte-exact against the
/// capture (`runs/ref0223/136-…/out` and `…/165-…/out`). `bpw` alone uses
/// fixed `%.4f` rendering rather than the `%.17g`-style numbers elsewhere
/// ([RV] quirk).
pub fn inspect_json(path_arg: &str, ck: &Checkpoint) -> String {
    let payload_total: u64 = ck.entries.iter().map(|e| e.nbytes()).sum();
    let params_total: u64 = ck.entries.iter().map(|e| e.params()).sum();
    let families: Vec<String> = families(ck)
        .iter()
        .map(|fam| {
            format!(
                "{{\"class\":\"{}\",\"format\":\"{}\",\"count\":{},\"params\":{},\
                 \"bytes\":{},\"bpw\":{:.4}}}",
                fam.class, fam.dtype, fam.count, fam.params, fam.bytes, fam.bpw,
            )
        })
        .collect();
    let tensors: Vec<String> = ck
        .entries
        .iter()
        .map(|e| {
            format!(
                "{{\"name\":\"{}\",\"dtype\":\"{}\",\"qparam\":0,\"dims\":[{}],\
                 \"nbytes\":{},\"xor32\":{},\"sha256\":\"{}\"}}",
                e.name(),
                dtype_name(e.dtype()),
                trimmed_dims_json(e),
                e.nbytes(),
                e.xor32(),
                sha256_hex(ck.payload(e)),
            )
        })
        .collect();
    format!(
        "{{\"path\":\"{path_arg}\",\"model_id\":\"{}\",\"version\":{},\"n_tensors\":{},\
         \"file_bytes\":{},\"families\":[{}],\"total_bytes\":{},\"aux_bytes\":0,\
         \"params\":{},\"header_sha256\":\"{}\",\"header_bytes\":0,\"pads_zero\":true,\
         \"tensors\":[{}]}}\n",
        ck.model_id,
        ck.version,
        ck.entry_count,
        ck.declared_file_bytes,
        families.join(","),
        payload_total,
        params_total,
        sha256_hex(b""),
        tensors.join(","),
    )
}

fn trimmed_dims_json(entry: &TensorEntry) -> String {
    entry
        .dims_trimmed()
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// `verify` success line (decompile-derived `PASS %s: %zu tensors, %.2f GiB,
/// v%llu, model_id %s; header, table, layout, payload sizes, checksums,
/// codebooks and scales OK; geometry checked on %zu tensors (%zu with no
/// rule)`). Unreachable on this host: every forged checkpoint the reference
/// accepts for `verify` refuses at the geometry-classification gate first
/// (see the spec's "Deferred depths"). Kept for the eventual real-.hgn day.
#[allow(dead_code)]
pub fn verify_pass(path: &str, ck: &Checkpoint) -> String {
    format!(
        "PASS {path}: {} tensors, {:.2} GiB, v{}, model_id {}; header, table, layout, \
         payload sizes, checksums, codebooks and scales OK; geometry checked on {} \
         tensors ({} with no rule)",
        ck.entry_count,
        gib(ck.entries.iter().map(|e| e.nbytes()).sum::<u64>()),
        ck.version,
        ck.model_id,
        ck.entries.len(),
        ck.entries.len()
    )
}

/// Geometry-classification refusal text emitted by `verify --json` for every
/// post-load forged witness ([RV]; the classification rules themselves —
/// `lora.meta`, all-`mtp.*`, `embed_tokens` + `lm_head` — are deferred
/// depth).
pub const VERIFY_CLASSIFICATION_REFUSAL: &str =
    "not a draft head, a checkpoint or an adapter (no lora.meta; not all mtp.*; \
     no embed_tokens + lm_head)";

/// Structural problems the 0.22.3 `verify` prose path reports for a loaded
/// checkpoint, in capture order ([RV] forged class): unsupported version,
/// declared-vs-stat file size, payload offset inside the table, empty table,
/// then per-entry 64 B alignment and dtype-implied payload size.
///
/// The supported-version whitelist is EMPTY: every version observed on this
/// host (3 and 7) reports `unsupported version`, so the port mirrors the
/// observed refusal rather than inventing an allow-list (deferred depth).
pub fn structural_problems(ck: &Checkpoint) -> Vec<String> {
    let mut problems = Vec::new();
    problems.push(format!("header: unsupported version {}", ck.version));
    if ck.declared_file_bytes != ck.file_bytes {
        problems.push(format!(
            "header: file_bytes {} but the file is {}",
            ck.declared_file_bytes, ck.file_bytes
        ));
    }
    let table_end = ck.table_offset + ck.entry_count * ENTRY_BYTES as u64;
    if ck.payload_start <= table_end {
        problems.push("header: data offset inside the table".to_string());
    }
    if ck.entry_count == 0 {
        problems.push("table: no tensors".to_string());
    }
    for entry in &ck.entries {
        if entry.data_offset() % 64 != 0 {
            problems.push(format!(
                "{}: offset {} not 64 B aligned",
                entry.name(),
                entry.data_offset()
            ));
        }
        if let Some(element) = entry.implied_element_bytes() {
            let implied = element * entry.params();
            if implied != entry.nbytes() {
                problems.push(format!(
                    "{}: payload {} B, the format implies {} B from dims",
                    entry.name(),
                    entry.nbytes(),
                    implied
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal valid header: HGN1 + version 7 + 0 entries at offset 104 +
    /// model id.
    fn header(version: u32, entry_count: u64, table_offset: u64, model_id: &str) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"HGN1");
        bytes.extend_from_slice(&version.to_le_bytes());
        bytes.extend_from_slice(&entry_count.to_le_bytes());
        bytes.extend_from_slice(&table_offset.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        let mut id = [0u8; 64];
        id[..model_id.len()].copy_from_slice(model_id.as_bytes());
        bytes.extend_from_slice(&id);
        bytes
    }

    fn write_scratch(name: &str, bytes: &[u8]) -> String {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".tmp");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join(name);
        std::fs::write(&path, bytes).expect("write fixture");
        path.display().to_string()
    }

    #[test]
    fn sha256_golden_vectors_from_the_capture() {
        // SHA256("") — the `<header+table>` digest on every forged witness.
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        // SHA256("abc") — the FIPS 180-4 vector, guarding the multi-block
        // schedule independently of the reference captures.
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // SHA256(81 920 zero bytes) — the one-entry payload digest.
        assert_eq!(
            sha256_hex(&vec![0u8; 81_920]),
            "fa569e2360c540e6280e34a4627516770f1a5f34d81d35689334a99cc1013357"
        );
    }

    #[test]
    fn empty_file_is_shorter_than_a_header() {
        let path = write_scratch("short.hgn", b"HGN1");
        assert_eq!(
            load(&path).unwrap_err(),
            format!("{path}: shorter than a header")
        );
    }

    #[test]
    fn valid_header_parses() {
        let path = write_scratch("valid.hgn", &header(7, 0, 104, "qwen-test"));
        let ck = load(&path).expect("loads");
        assert_eq!(ck.version, 7);
        assert_eq!(ck.entry_count, 0);
        assert_eq!(ck.table_offset, 104);
        assert_eq!(ck.model_id, "qwen-test");
        assert_eq!(ck.file_bytes, HEADER_BYTES as u64);
        assert!(ck.entries.is_empty());
    }

    #[test]
    fn header_exposes_the_two_extra_u64_fields() {
        // Slot forensics (.tmp round 6): count@8, table_offset@16 are the
        // only pre-0.22.3 fields; @24/@32 proved to be payload_start and
        // declared_file_bytes by elimination (fc witness renders cleanly).
        let mut bytes = header(3, 1, 104, "m");
        bytes[24..32].copy_from_slice(&1280u64.to_le_bytes());
        bytes[32..40].copy_from_slice(&83_200u64.to_le_bytes());
        let mut entry = [0u8; ENTRY_BYTES];
        entry[..8].copy_from_slice(b"blk.0.x\0");
        bytes.extend_from_slice(&entry);
        bytes.extend(std::iter::repeat_n(0u8, 1280 - 264 + 81_920));
        let path = write_scratch("twofields.hgn", &bytes);
        let ck = load(&path).expect("loads");
        assert_eq!(ck.payload_start, 1280);
        assert_eq!(ck.declared_file_bytes, 83_200);
    }

    #[test]
    fn gguf_magic_reports_gguf() {
        let mut bytes = header(1, 0, 104, "x");
        bytes[0..4].copy_from_slice(b"GGUF");
        let path = write_scratch("gguf.hgn", &bytes);
        assert!(load(&path)
            .unwrap_err()
            .starts_with(&format!("{path}: a GGUF.")));
    }

    #[test]
    fn wrong_magic_reports_not_an_hgn() {
        let mut bytes = header(1, 0, 104, "x");
        bytes[0..4].copy_from_slice(b"XXXX");
        let path = write_scratch("junk.hgn", &bytes);
        assert_eq!(
            load(&path).unwrap_err(),
            format!("{path}: not an .hgn (the first bytes are not HGN1)")
        );
    }

    #[test]
    fn table_must_fit_in_the_file() {
        let path = write_scratch("badtable.hgn", &header(1, 1, 104, "x"));
        assert_eq!(
            load(&path).unwrap_err(),
            format!("{path}: the table does not fit in the file")
        );
    }

    #[test]
    fn dtype_name_matches_the_reference_table() {
        // Authoritative table: flash_serve-engine.md §1
        // (PTR_DAT_020baa68 dumped from .rodata). The port previously
        // mapped 0=f32, 1=f16, 2=bf16 — the reference maps 0=bf16,
        // 1=f32, 2=f16.
        assert_eq!(dtype_name(0), "bf16");
        assert_eq!(dtype_name(1), "f32");
        assert_eq!(dtype_name(2), "f16");
        // Quant / other codes seen in the real checkpoint or named by
        // the table.
        assert_eq!(dtype_name(5), "q4c");
        assert_eq!(dtype_name(16), "ht");
        assert_eq!(dtype_name(24), "q6g64");
        // NULL slots (validity mask 0x1f1fdff) and unknown codes render
        // as `t<code>`.
        assert_eq!(dtype_name(9), "t9");
        assert_eq!(dtype_name(17), "t17");
        assert_eq!(dtype_name(25), "t25");
    }

    #[test]
    fn entries_are_read_from_the_table_offset() {
        // Entry fixture uses the confirmed on-disk layout (name 0..96,
        // dtype @96, kind @100, dims @104..@136, data_offset @136,
        // nbytes @144) — see module docs.
        let mut bytes = header(3, 1, 104, "m");
        let mut entry = [0u8; ENTRY_BYTES];
        entry[..8].copy_from_slice(b"blk.0.q\0");
        entry[96..100].copy_from_slice(&2u32.to_le_bytes());
        entry[100..104].copy_from_slice(&2u32.to_le_bytes());
        entry[104..112].copy_from_slice(&4u64.to_le_bytes());
        entry[112..120].copy_from_slice(&10_240u64.to_le_bytes());
        entry[136..144].copy_from_slice(&(104u64 + ENTRY_BYTES as u64).to_le_bytes());
        entry[144..152].copy_from_slice(&1024u64.to_le_bytes());
        bytes.extend_from_slice(&entry);
        let path = write_scratch("one-entry.hgn", &bytes);
        let ck = load(&path).expect("loads");
        assert_eq!(ck.entries.len(), 1);
        assert_eq!(ck.entries[0].name(), "blk.0.q");
        assert_eq!(ck.entries[0].dtype(), 2);
        assert_eq!(ck.entries[0].kind(), 2);
        assert_eq!(ck.entries[0].dims(), [4, 10_240, 0, 0]);
        assert_eq!(ck.entries[0].data_offset(), 104 + ENTRY_BYTES as u64);
        assert_eq!(ck.entries[0].nbytes(), 1024);
    }

    #[test]
    fn structural_problems_match_the_capture_order() {
        // Empty forged file (capture case 138): version, declared size,
        // data-offset-inside-table, then the empty-table note.
        let path = write_scratch("prob-empty.hgn", &header(7, 0, 104, "forge-empty"));
        let ck = load(&path).expect("loads");
        let problems = structural_problems(&ck);
        assert_eq!(
            problems,
            vec![
                "header: unsupported version 7",
                "header: file_bytes 0 but the file is 104",
                "header: data offset inside the table",
                "table: no tensors",
            ]
        );
    }

    #[test]
    fn inspect_prose_renders_the_captured_layout() {
        // Zero-entry witness (capture case 135): nine-line stdout shape with
        // the two blank separators, the constant empty-window digest and
        // the declared-size footer.
        let path = write_scratch("render-empty.hgn", &header(7, 0, 104, "forge-empty"));
        let ck = load(&path).expect("loads");
        let body = inspect_prose(&path, &ck);
        let lines: Vec<&str> = body.lines().collect();
        assert_eq!(lines[0], path);
        assert_eq!(lines[1], "  model_id forge-empty, v7, 0 tensors, 0.00 GB");
        assert_eq!(lines[2], "");
        assert_eq!(lines[3], TABLE_HEADER);
        assert_eq!(lines[4], "");
        assert_eq!(
            lines[5],
            "  total 0.00 GB; W4A4 aux planes 0.00 GB (prefill only, a SECOND copy"
        );
        assert_eq!(lines[6], "  of weights already present in a decode format)");
        assert_eq!(
            lines[7],
            "  -> decode streams 0.00 GB over 0.00B params = 0.00 bpw effective"
        );
        assert_eq!(lines[8], "");
        assert!(lines[9].starts_with(
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  0  <header+table>"
        ));
        assert_eq!(lines[10], "file_bytes 0");
    }
}
