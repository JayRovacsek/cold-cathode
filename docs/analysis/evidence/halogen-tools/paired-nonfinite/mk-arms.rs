//! Crafted f32 score-arm generator for the halogen-tools paired non-finite
//! parity workstream. Scratch twin of the drift corpus's gen_fixtures.rs,
//! specialised to IEEE-754 corner words (±inf, ±quiet-NaN) and bucket-fill
//! mixtures. Writes <dir>/<name>.bin files (flat little-endian f32).
use std::io::Write;

const POS_INF: u32 = 0x7F80_0000;
const NEG_INF: u32 = 0xFF80_0000;
const POS_NAN: u32 = 0x7FC0_0000;
const NEG_NAN: u32 = 0xFFC0_0000;
// A large finite filler word for the bucket tiers: 2^48 exactly representable
// as f32 (biased exponent 48+127 = 175 = 0xAF).
const POW2_48: u32 = 0x5780_0000;

fn words(xs: &[u32]) -> Vec<u8> {
    xs.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn write(dir: &str, name: &str, xs: &[u32]) {
    let mut f = std::fs::File::create(format!("{dir}/{name}.bin")).expect("create");
    f.write_all(&words(xs)).expect("write");
}

fn main() {
    let dir = std::env::args().nth(1).expect("usage: mk-arms <dir>");
    std::fs::create_dir_all(&dir).expect("mkdir");

    // Sanity: confirm the bit patterns decode as intended.
    assert_eq!(f32::from_bits(POS_INF).to_bits(), POS_INF);
    assert_eq!(f32::from_bits(POW2_48), 281_474_976_710_656.0f32);
    assert!(f32::from_bits(POS_NAN).is_nan() && !f32::from_bits(POS_NAN).is_sign_negative());
    assert!(f32::from_bits(NEG_NAN).is_nan() && f32::from_bits(NEG_NAN).is_sign_negative());

    // Pure equal-arm infinity cascade (isolates inf-inf NaN sign law).
    write(&dir, "nz-inf-inf", &[POS_INF, POS_INF, POS_INF, POS_INF]);
    write(&dir, "nz-inf-inf-b", &[POS_INF, POS_INF, POS_INF, POS_INF]);

    // Infinity against zero: mean_diff -inf; variance mixes inf-inf NaN.
    write(&dir, "pz-inf-zero-a", &[POS_INF, 1.0f32.to_bits(), 0, 0]);
    write(&dir, "pz-inf-zero-b", &[0, 0, 0, 0]);
    write(&dir, "pz-neginf-zero-a", &[NEG_INF, 1.0f32.to_bits(), 0, 0]);

    // NaN sign carriers: A leads with +NaN vs -NaN against zero B arms.
    write(&dir, "pn-posnan-zero-a", &[POS_NAN, 1.0f32.to_bits(), 0, 0]);
    write(&dir, "pn-nanneg-zero-a", &[NEG_NAN, 1.0f32.to_bits(), 0, 0]);
    write(&dir, "pn-zero-b", &[0, 0, 0, 0]);

    // Bucket-fill mixture (mirrors the review's Q3 junk bucket): one finite
    // large word, one infinity, zeros fill the low buckets.
    write(&dir, "mix-inf-a", &[0, 0, POW2_48, POS_INF]);
    write(&dir, "mix-inf-b", &[0, 0, 0, 0]);

    // Two-token arms: the quartile bucket maths yields EMPTY buckets
    // (lo == hi) — the JSON-side suppression question (do empty buckets
    // vanish from nll_quartiles too, or keep n:0 entries?).
    write(&dir, "n2-inf-a", &[POS_INF, POS_INF]);
    write(&dir, "n2-zero-b", &[0, 0]);

    println!("arms written to {dir}");
}