# halogen-tools contract fixtures — provenance and identities

Purpose
=======

Durable, content-addressed inputs for `tests/contract/matrix/halogen-tools.toml`.
The matrix addresses these with the harness `@repo/` token
(`@repo/crates/cc-halogen-tools/contract-fixtures/<name>`); the shared central
fixtures (`junk.bin`, `tensor-past-shard.gguf`, `llama.gguf`) remain in
`crates/cc-contract-tests/fixtures/` and keep the `@fixture/` token.

These files exist because the contract surface reaches past mere
`cannot open`/magic refusals into real parse and render paths (the forged
`.hgn` inspector successes, the paired-score statistics, the niah manifest
grammar, the draft-vocab JSONL row classes). Everything here was captured
against — and re-verified byte-for-byte with — the v0.22.3 reference binary
(`/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-tools`)
during the 2026-12-14 re-base; each fixture's expected verdicts are pinned in
`docs/analysis/specs/halogen-tools.md` and exercised by the named matrix
cases.

Construction
============

Originals were minted by `gen_fixtures.rs` (scratch:
`.tmp/drift-0.22.3/tools-new/`, the shared corpus root purged at phase
close) — a byte-exact generator for: flat little-endian f32 score bins,
minimal `HGN1` checkpoints (104-byte header: magic, version, entry count,
table offset, payload start, declared file size, 64-byte model id; then
160-byte entries: name[96], dtype/kind u32, dims u64×4, data_offset, nbytes,
xor32), wrong-magic stand-ins, JSONL rows variants and niah manifest
candidates. `hgn-fit.bin` is `hgn-empty.bin` with the u64 entry count at
offset 8 patched to 1 (exercising the do-not-fit guard);
`ids-tiny.bin` is the four bytes `07 00 00 00` (a single u32 below the
two-id minimum); the original `ids-clean.bin` carried a mis-encoded pair
(`[7, 246272]`, from a 0x3C200-for-0x3CA00 slip) and was re-minted on
2026-12-29 as `[7, 248319]` — the largest LEGAL word — with
`ids-bound-refuse.bin` (`[7, 248320]`) added as the first-outlaw-word
witness (the reference refuses AT 248320, not above it; see the spec's
"Baseline change" item 4); `dv-badkeys.jsonl` / `dv-cat3.jsonl` are
hand-authored JSONL rows. The 2026-12-29 wave-5 batch adds three families:
`dv-tinybase.jsonl` is verbatim the ladder probe `w1-base.jsonl` from
`.tmp/tools-parity/mk-dv-probes5.mjs` (the 19-row writer golden); the
single-line class witnesses (`dv-notjson`, `dv-toparray`,
`dv-trailingcomma`, `dv-boolid`, `dv-nullids`, `dv-floatid`, `dv-sciid`,
`dv-negid`, `dv-wrapid`, `dv-sentinel`, `dv-dupkey`, `dv-bound260`,
`dv-emptyroster`) are hand-authored minima reproducing the captured message
classes exactly; and the `nf-*`/`nf2-*` binaries are crafted
little-endian f32 score rosters (±inf, NaN flavours, zeros, mixes) minted by
`.tmp/tools-parity/mk-arms.rs` for the paired non-finite re-base. Every
fixture in this ledger — old and new — was re-hashed and re-screened against
the v0.22.3 reference on 2026-12-29 via
`.tmp/tools-parity/screen-matrix.sh` (byte-equality of rc/stdout/stderr for
all 47 live invocations). Nothing here embeds an absolute or machine-specific
path: error strings that quote these paths quote them identically for
reference and subject alike.

Inventory
=========

| File | Bytes | SHA-256 | Role / matrix cases |
|---|---|---|---|
| `corpus-st-short.bin` | 14 | `90d83b09e3401c2206bba90516ec99dfa2b503fcd5e7d390018116ab8601c73d` | short `.st` stand-in → `calibrate-corpus-bad-header` |
| `dv-alpha.jsonl` | 29 | `c1aa9e833779f69c2ddf8068c63df6725a34f9701e3527bed282d3329e297a07` | structurally valid rows, chat-en missing → `draft-vocab-missing-category`; also reused as `--added` vehicle → `draft-vocab-added-junk` |
| `dv-badjson.jsonl` | 6 | `d730b617f5a6d8df2956e77aa15d034ff6d226d6c3226bd05990c5e7b59973ca` | row whose first token is not a quoted string → `draft-vocab-bad-json` |
| `dv-badkeys.jsonl` | 33 | `4a99a0bc9c87aa92f2312db572be71635dffcfe84b5ca9c26ab8bffcf19a2b2b` | row without `cat`/`ids` keys → `draft-vocab-bad-keys` |
| `dv-boolid.jsonl` | 29 | `92d8b76657b6802fbd533d39ce30243e35bd0b3679543a92a5d42bce8ccc789d` | bare `true` element → `"ids" holds a non-integer` → `draft-vocab-bool-id` |
| `dv-bound260.jsonl` | 33 | `8e188b9fca7cfa94a40d5593232c1f00dce35ca5c175b3e795b97ae435fdf56d` | chat-en id 260000 — above the default bound, inside `--vocab 300000` → `draft-vocab-bound-effective(-widened)` |
| `dv-cat3.jsonl` | 85 | `7b646798e2d3a9efa7f5d3dd708c735ef165f8c6d6959eb6df6d79b1f3dc101a` | three-category roster: en/ar shortfall warnings then the chat-ar fatality → `draft-vocab-taxonomy` (promoted 2026-12-29) and the gate-family vehicles |
| `dv-dupkey.jsonl` | 68 | `4955c444679144e8eb542dc1d9d5929baba7f722147a997144c63c276a3a9426` | duplicate `cat` keys, last-wins erases `agent` → `draft-vocab-dupkey-lastwins` |
| `dv-emptyroster.jsonl` | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | zero-byte roster → trio refusal naming chat-en → `draft-vocab-empty-roster` |
| `dv-floatid.jsonl` | 31 | `10f4feae68d9735e1a484c19713821b11a2beb09bc8922f1aab03d82edf6c977` | float-shaped `1000.5` element → `bad "ids" array` → `draft-vocab-float-id` |
| `dv-gzip.jsonl.gz` | 75 | `1799138bdfa89cc7b15b664d94e0261672b9f930eb51c0ac7d4cb46dc244874b` | `1f 8b`-headed rows file → `is gzip: gunzip it first` → `draft-vocab-gzip-rows` |
| `dv-negid.jsonl` | 30 | `d13d4fa519b88823a640a12010c1a29968b5c483267a996aa99cb97a42f0b2b7` | negative literal `-1000` → signed 32-bit render → `draft-vocab-negative-id` |
| `dv-nested.jsonl` | 63 | `98215a9cc14a5f626cccff92085a936b67e0d6426bab1625d43765c387a74e6b` | object element beside a comma-bearing string (string-aware scan) → `draft-vocab-nested-object-id` |
| `dv-notjson.jsonl` | 16 | `3ab6125109202d26ac7aa4704fd0380032a1c42c112bfd135a5f07bb578856b2` | non-object first line → `a line is not a JSON object` → `draft-vocab-not-json-object` |
| `dv-nullids.jsonl` | 27 | `aec6373c71b57f800cba33a772b4c96373bfa71649b59feac2715e497c3168b2` | `ids: null` → `"ids" is not an array` → `draft-vocab-null-ids` |
| `dv-numcat.jsonl` | 21 | `af84acd9e2c22e3a81a9fc564fa9671f275a01489302ceb7c67ba76f8586491a` | numeric `cat` → `expected a string` → `draft-vocab-numcat` |
| `dv-oob-id.jsonl` | 87 | `09d2f92c24d561817a36841f442f0693419ac596446c079c155b7eca94f77eb3` | id AT the bound (248320, first outlaw word) → `draft-vocab-oob-topword` |
| `dv-sciid.jsonl` | 28 | `d3076ff78ca5bb57fd01ca8779da167acd03876bf37d4c3efe181a74e5a00bc7` | scientific-notation `1e3` → bad-array class → `draft-vocab-sci-id` |
| `dv-sentinel.jsonl` | 44 | `41e12317409a6e96f9eb43bbc15ef869d791c9c311fe28a2a71d0be7cb720814` | literal above `i64::MAX` → u64::MAX ERANGE sentinel (`id -1`) → `draft-vocab-sentinel-id` |
| `dv-tinybase.jsonl` | 604 | `06b0d950bbbf92551d4ccf8dfd2392c296cf8dcde35774e59137b50a6dbead4e` | 19-row writer golden (trio + every stream) → `draft-vocab-writer-golden`, `-version-stamp`, `-vocab-prefix-bound`, `-cannot-write` |
| `dv-toparray.jsonl` | 3 | `37517e5f3dc66819f61f5a7bb8ace1921282415f10551d2defa5c3eb0985b570` | top-level `[]` → not-an-object class → `draft-vocab-top-array` |
| `dv-trailingcomma.jsonl` | 28 | `cdb879bb7d03ae3eaa96e815288cc35e580a8b309708ce3425740e66c75ace9c` | trailing comma → `expected a string` → `draft-vocab-trailing-comma` |
| `dv-wrapid.jsonl` | 35 | `d748b4894399db96519542e454fb5142a9c044deb55eb7dca844b8f734a8dc00` | 2³²−1 through the low-32 funnel (`id -1`) → `draft-vocab-wrap-id` |
| `empty.bin` | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | zero positions → `paired-empty` |
| `hgn-empty.bin` | 104 | `2b404d230752b1d4638a8201f9bd6e617313a075f6eac31daed7984f2d03b005` | forged HGN1, zero entries → `inspect-forge-empty(-json)`, `verify-forge-empty-problems/json`, `head-file-forge-empty` |
| `hgn-fc.bin` | 83200 | `afd2bbd2a6badfc0f7fa57bcf9e54384c973d751928ee8b5c4466fa7dbf6a16b` | forged HGN1 with one internally consistent entry — rendered: `blk.0.forge.tensor`, bf16 fallback class, 40960 params, 81 920-byte all-zero payload, declared size 83 200 → `inspect-forge-fc(-json)` full success, the residual two-problem `verify-forge-fc-problems/json`, `head-file-forge-full` |
| `hgn-fit.bin` | 104 | `e505ec67fc6079576b6228ebf57bfb0970d8520266c38892eb45fbf87aee316d` | entry count 1 with no table bytes → `inspect-table-does-not-fit`, `verify-table-does-not-fit` |
| `hgn-ovl.bin` | 83200 | `99b1e988f1b58d9495f283d7ffd10fe1615da1523de343b8acf7e039f712fa66` | payload past the declared size → `inspect-forge-overlap(-json)` |
| `ids-bound-refuse.bin` | 8 | `fa4636a7b8e1b2159023a3515c70f9a46ad1947acbd57fb67d8957bb08ee0e51` | ids [7, 248320] — the second word AT the nominal bound (the first outlaw word; largest legal is 248319) → `ppl-ids-boundary-refusal` vocabulary refusal [RV re-derived in both directions 2026-12-29 review] |
| `ids-clean.bin` | 8 | `ce93fe9e511dda09a91603a826477490601c006ed93ab317d122dbe400564b35` | two legal ids (7 and 248319 — the largest legal word, a hair under the bound) → `ppl-engine-gate-unreadable-file` reaches the engine gate |
| `ids-tiny.bin` | 4 | `e8613f5a5bc9f9feeda32a8e7c80b69dd4878e47b6a91723fb15eb84236b6a2b` | one u32 id (< 2 minimum) → `ppl-ids-tiny` |
| `mbad.bin` | 120 | `f2a8a5b6ab83910ad3b097e77a210e9d053ab69f13e6f4d5f949728074099280` | wrong-magic stand-in → the `*-body`-adjacent magic/error gates across head-dump/rounds/file, route-count, calibrate, head-calibrate/extract |
| `nf-inf.bin` | 16 | `c9f0c78bc4c861589e022d37d8cffbbdc88d92826e40a9c2ba1c17bd96af8297` | 4×LE-f32 arm carrying +inf → `paired-nonfinite-inf-vs-zeros(-json)` |
| `nf-mix.bin` | 16 | `9e60541bb74b1504ba28a75c755727766bd1060c946668805bc826fb174995bc` | mixed finite/infinite roster → `paired-nonfinite-mix-vs-zeros(-json)` |
| `nf-nnan.bin` | 16 | `201f2243ebdf768179819f5fb4d024ccd0379848e03415f16e0e11f38067c4dc` | quiet-NaN arm → `paired-nonfinite-pnan-vs-nnan(-json)` |
| `nf-pnan.bin` | 16 | `bbf5be3029113eae243a725e38d4d76ee18a8ed9e1b9c020dc8529bec709af28` | signalling-NaN arm → same cases as `nf-nnan` |
| `nf-zeros.bin` | 16 | `374708fff7719dd5979ec875d56cd2286f6d3cf7ec317a3b25632aab28ec37bb` | all-zero f32 arm (the tied baseline) → the non-finite paired family |
| `nf2-inf.bin` | 8 | `1c863010bd1070d8b7746fb0af44aad2924b6e9a5b957db3df0ac837a8ac2c2f` | 2×LE-f32 short non-finite arm → `paired-nonfinite-short-arm(-json)` truncation composition |
| `nf2-zeros.bin` | 8 | `af5570f5a1810b7af78caf4bc70a660f0df51e42baf91d4de5b2328de0e83dfc` | 2×LE-f32 short zeros counterpart |
| `nm-badline.tsv` | 11 | `1778ba8613711587f5da4d0db683e4d5b32e2cfe45f520ac755e5fc0866edb22` | manifest line with <3 tab fields → `niah-manifest-badline` |
| `nm-idsmissing.tsv` | 30 | `f1bffbc4f5b050f861918ebbff2131564543ced5c83332ab8a9f2b4d33546f4c` | manifest whose field 2 is unreadable → `niah-ids-file-missing` |
| `pa.bin` | 44 | `73896aada9607f28b0355cce890b5ec37bf627cdcb80f81a8ad150415632a90a` | 11-score arm A (crafted) → `paired-crafted-prose/json`, `paired-unequal-lengths`; reused as buckets stand-in in route-count gate cases |
| `pb-short.bin` | 40 | `6a47cf3bb2709559f67918785f42e335410988470facf5b66012fba10beaf380` | 10-score arm → `paired-unequal-lengths` truncation WARNING |
| `pb.bin` | 44 | `2ace7bc565bf30702843abe0d6248d170e0622557358733b6f185ac92cb45ab3` | permuted 11-score arm B → same paired cases |
| `prompts-hkp-junk.bin` | 16 | `047dd4c777685a17234dcf4ca02651db6ebc03cb152730c5d7d5075f380dcac1` | non-`HKP1` prompts → `head-rounds-prompts-not-hkp1`, `head-rounds-gen-junk` |
| `rows-hkr-junk.bin` | 9 | `84d8c5a46ef9f8361042e9b8162dbe382f548f3240359526d34d562f3dda057d` | non-`HKR1` rows → `head-dump-rows-not-hkr1`, `head-dump-maxtok-junk`, `route-count-rows-not-hkr1`, `route-count-maxtok-junk` |

Intentionally absent assets (matrix discipline)
===============================================

Fourteen matrix cases are `deferred` because asserting them would require
assets no host can offer: a real `.hgn` checkpoint (or head/GGUF/HKR/HKP/HPB
or `.st` corpus), a GPU, or a manifest embedding a portable ids path. Their
arguments name deliberately-absent paths (`…/absent-real-checkpoint.hgn`,
`nm-vocab-overflow.tsv`, …) purely as readable placeholders — the harness
skips token resolution for deferred cases, so those names never need to
exist. Each deferral carries the spec's "Deferred depths" reason; the
audience for this ledger is the close-wave code review (Phase 8).

Verification
============

Regenerate-and-diff recipe lives with the capture corpus (ephemeral):
`.tmp/drift-0.22.3/tools-new/{capture.sh,compare.sh,gen_fixtures.rs}`. The
durable companions of the wave-5 re-base live under
`docs/analysis/evidence/halogen-tools/{draft-vocab,paired-nonfinite}/`
(probe manifests, discriminators and the container decode notes). Hashes
above are stable; treat any mismatch as tampering, not staleness — these are
contract witnesses, not samples. The matrix-honesty rule applies on top: a
token that fails to resolve SKIPS GREEN, so every `@repo/`/`@fixture/` token
in `tests/contract/matrix/halogen-tools.toml` is audited to exist (the audit
script rides with the evidence bundle).