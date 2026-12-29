# Review report — cc-halogen-npu v0.22.3 port (uncommitted)

**Reviewer:** senior code review subagent · **Date:** 2026-12-14 · **Scope:** `crates/cc-halogen-npu/**`, `tests/contract/matrix/halogen-npu.toml`, `docs/analysis/specs/halogen-npu.md`, `docs/analysis/evidence/halogen-npu/xrt-stub/**`

## Verdict: ✅ APPROVE

Zero 🔴 and zero outstanding 🟡 — every should-fix finding was repaired in-place
during this review (7 edits, all in scope; nothing committed). All mandated
verification gates pass on the post-fix tree. The port is faithful to the
0.22.3 reference on every probed shape, the FFI surface is import-exact, and
the stub blob is proven source-reproducible.

Counts: 🔴 0 · 🟡 5 (all applied) · 💡 6 raised (3 applied as hardening, 3 noted-and-left with rationale).

---

## 1. What was verified independently (evidence, not trust)

### Reference binary & import surface (priority 2–3)
| Check | Result |
|---|---|
| `sha256sum` of `…gncmmh53…-halogen-flash-server-0.22.3/bin/halogen-npu` | `98bbef78…caf9d23d5d93f` — **matches** spec + stub-header claims |
| Size | 4 074 889 B — matches spec "Artifact identity" |
| Total `UND` imports | 259 — matches spec claim (`.dynsym carries 259 UND`) |
| `xrt::` / `_ITM` among UND | 26 + 2 = 28 — matches; broader `grep -E 'xrt\|_ITM'` filter finds nothing beyond these 28 |
| All 26 catalogue mangled names present in reference UND | ✔ (scripted membership check, zero misses) |
| Six new mangles (runlist ×5 + bo ptr-ctor) demangle via `c++filt` | exactly the catalogue's demangled signatures |
| **Cross-version surface archaeology** | 0.18.21 = 22 UND; **0.20.5 = 28, byte-identical set to 0.22.3**; delta = exactly the six. The six therefore landed in (0.18.21, 0.20.5], *not* at the 0.22.3 bump — this falsified two provenance claims (fixed below). |

### Stub integrity (priority 3)
| Check | Result |
|---|---|
| Deficit `comm -23 <ref-UND> <stub-defs>` | ∅ (zero missing) |
| Surplus `comm -13` | ∅ (exact match, not just superset) |
| Own rebuild: `gcc -shared -fPIC -nostdlib -Wl,-soname,libxrt_coreutil.so.2` (host gcc 16.2.0, matching the header's recorded toolchain) | **byte-identical** to committed `libxrt_coreutil.so.2` — sha256 `c97e871d05b09b05922db717be68d6689ec8d856fc69ae3217c7ef78b184a3ec` both sides; re-verified after my comment-only header edit (comments emit no code) |
| Blob⇄source drift risk | none *on this toolchain* (`-nostdlib`, no build-id → deterministic). Different gcc versions could legally produce different bytes from the same source; the header's rebuild recipe + sha note make any future drift detectable. Noted as residual, acceptable. |
| Old stub symbol count (HEAD) | 22 defs (`20 xrt:: + 2 _ITM`) — header's "previous build … 22 symbols" figure correct; its *attribution* was not (fixed) |

### Contract fidelity (priority 1, 4)
| Check | Result |
|---|---|
| `PROBE_USAGE` byte-drift claim ("254 bytes + newline") | reference capture `npu-new/probe.err` = 255 B; port literal byte-identical to it; unit test pins content + `len()==255` ✔ |
| Four `--form` transcripts (`form-probe/*.err`: probe/convert × unknown/QQ/qad-guard) | exactly the strings `probe_form`/`convert_tail`/`LFM3_QAD_GUARD` emit; guard names MODEL_DIR with no subcommand infix, unknown-form carries the infix — all match spec table rows |
| `selftest bf16` artefact cross-version claim | 6 136 B, sha `db062859…45797` identical in `npu-old` and `npu-new` captures ✔ |
| Argument-parser fuzz (mental + executed) | empty tails (`convert M D O` → inspect; `probe` alone → sub-usage 1); repeated flags (`probe X --form zz --form yy` → sub-usage 1 — strict tail rule, now test-pinned; `convert … --form qad --form zz` → leftmost-invalid inline error — now test-pinned); value-vs-flag confusion (`--name qad` consumes the pair, `qad` never mistaken for a form value ✔); valueless flags name themselves; bare positionals after OUT error by name; DIR taken verbatim even when `--`-prefixed (`probe --bogus`, and even `probe --form` inspects the literal dir name `--form` — consistent with the verbatim rule); guard ordering (`qad` fires before any `config.json` touch, `zz` beats `qad` since validation is inline) — all consistent with spec [RV] rows. One genuine undocumented family found and now disclosed (see fix F3). |
| Unit-test boundary quality | pre-fix tests pinned most edges but missed the two repeated-flag boundaries above; both added (fix F5). Existing assertions on `Err` payloads (not just exit codes) are good — they catch message drift, which is the actual contract here. |
| Matrix `spec` citations | every new/changed case cites the re-based spec unambiguously: `## Flag tables — subcommands` › `### probe…/convert… (v0.22.3 sub-grammar)` › `#### probe tail rule` / `#### convert walker rule` / checkpoint-inspection paragraph (line ~195). Prefix style `"Flag tables — probe/convert (v0.22.3 sub-grammar):"` is inherited house shorthand (pre-existing cases used the same), and the harness only enforces non-empty citations — deemed adequate, left as-is. Deferred fixture cases unchanged, reasons honest (`fixtures/` ownership) ✔ |

### FFI soundness deep-check (priority 2)
- **link_name ↔ mangling**: all 26 exact against the live binary's imports (above); `declared_link_names` scanner test enforces 1:1 catalogue↔declaration with a non-vacuous count assert; stub-leg of `catalogue_matches_the_evidence` additionally enforces catalogue ⊆ stub C source.
- **`catalogue_matches_the_evidence` inversion: legitimate.** The JSON is the frozen 0.18.21 subset (verified: flat `xrt_symbols` array of exactly 20 demangled strings, byte-matching catalogue entries 1–20; ITMs live in a sibling `itm_symbols` array). Direction flip to *evidence ⊆ catalogue* preserves the "symbol disappeared/renamed ⇒ fail" property while allowing legal growth; the rescan scoped to the array (not whole-file `contains`) is strictly stronger than the old check — prose fields that merely mention `xrt::` names can no longer satisfy it, and the `checked >= 20` floor guards vacuity. Nit (left): the `ITM_SYMBOLS.contains` skip branch inside the loop is now unreachable dead weight (harmless belt-and-braces); `xrt::runlist::wait`'s `c++filt` rendering (`ratio<1l, 1000l> >`) differs cosmetically from the catalogue's `>>` — same style as the pre-existing `run::wait` entry, non-issue.
- **RunList Drop safety**: every `alloc_slot` handle has a single owner (typed wrappers, no `Clone`), `Drop` → `runlist_close` → dtor + `free_slot` exactly once; `free_slot` carries a real `# Safety` contract consumed by its sole callers; failed ops never free half-owned slots (constructors allocate-then-call, return the handle only on `Ok`); lifetimes tie `RunList`/`Bo` to their parent borrows, so parents cannot die first. Use-after-free *ordering* hazard is the pre-existing untied-raw-handle caveat (run handles stored in `RunList::runs`), shared deliberately with `Run::args` and disclosed in both doc comments; the test declares the list last so the schedule dies first — I hardened this into the type's docs (fix F7). The `Run`-guard vs modelled-invariant distinction for runlists is honestly labelled (reference semantics unverifiable without XRT; spec deferral) — correct epistemics, not decoration.
- **SAFETY annotations**: every new `unsafe` block/item carries a note referencing the module's FFI safety contract; the contract's three clauses (handle provenance, `bind!` transmute ABI model, caller-pointer lifetime) genuinely cover each site, including `bo_wrap`'s raw `ptr` (clause 3 + its own note). `bind!`'s close-once-on-missing-symbol path is annotated and sound. Not decorative.
- **Module-doc truthfulness**: symbol counts corrected/qualified where the old text implied the JSON froze all 26 (fix F6); `xrt.rs`/`ffi.rs` "26 + 2" claims match the code exactly; `bo_ctor_*` void-return ABI modelling is the disclosed `hip.rs` precedent.

---

## 2. Fixes applied (all in scoped files; nothing committed)

| # | File | What | Why |
|---|---|---|---|
| F1 | `docs/analysis/evidence/halogen-npu/xrt-stub/libxrt_coreutil-stub.c` | Provenance header: replaced "previous build: 2026-11-03 against **0.20.5-era** catalogue … `/nix/store/lyvyw7njy…-0.20.5` lineage" with the evidence-backed attribution (frozen 0.18.21 binary `fn6y2w20…`, sha `2bdd4ffe…`, per `xrt-imported-symbols.json`) and the corrected delta history (six symbols land by ≤v0.20.5; 0.20.5 ≡ 0.22.3 surfaces, readelf 2026-12-14). Comment-only — blob hash re-verified unchanged. | Header must be truthful (priority 3); the old claim contradicted both the frozen evidence JSON it sits beside and my independent readelf of the 0.20.5 store binary (whose UND set is 28, not 22). |
| F2 | `docs/analysis/specs/halogen-npu.md` | "Baseline change": fixed the garbled intro ("under the (xrt-stub-rebuilt) reference library … the drift is confined to:" → "under the rebuilt xrt-stub library and diffed; the findings:") and rewrote item 2 as a *caught-up gap*: the six symbols are absent from the frozen 0.18.21 evidence but the v0.20.5 surface is identical to v0.22.3's, so they are not attributable to this bump; added the blob reproducibility fact (sha `c97e871d…`). | Same provenance error as F1 in the normative spec text; "confined to the drift" became positively misleading once item 2 itself stopped being 0.20.5→0.22.3 drift. |
| F3 | `docs/analysis/specs/halogen-npu.md` | "Divergent shapes": added disclosure that a value-taking flag whose operand looks like a flag (`convert M D O --name --form …`) is consumed blindly by the port, unevidenced and unasserted by the matrix. | Priority-1 fuzz found a real divergent family beyond the two enumerated examples; silence here would overstate parity. |
| F4 | `crates/cc-halogen-npu/src/lib.rs` | Single-sourced the unknown-form message: new `unknown_form_message(infix, form)` used by both `form_error_body` (probe) and the `convert_tail` walker. | The `"convert"` arm of `form_error_body` was production-dead — only tests exercised it — while the walker duplicated the format inline: two copies of one contract string is a drift hazard. Behaviour byte-identical (tests + matrix green). |
| F5 | `crates/cc-halogen-npu/src/lib.rs` | Two test tightenings: `probe X --form zz --form yy` → sub-usage 1 pinned in the reject loop; `convert … --form qad --form zz` → `Err("convert: unknown form zz")` pinned (replacing a comment-only acknowledgement). | These are the interesting repeated-flag/value-validation boundaries; they were unpinned. |
| F6 | `crates/cc-halogen-npu/src/xrt.rs` | Added `RunList` to the `pub use session::{…}` re-exports; tightened module-doc attribution of catalogue entries 21–26 (recovered from the v0.22.3 `UND` imports; JSON freezes only the 0.18.21 subset; surface identical to v0.20.5). | Every sibling session type was re-exported — `RunList` alone was reachable only via the `session::` submodule path (API-parity gap); doc precision per F1/F2 findings. |
| F7 | `crates/cc-halogen-npu/src/xrt/session.rs` | `RunList` doc: instruct declaring the list **after** the runs it schedules so reverse-declaration drop order disposes the schedule before the run objects die. | Makes the documented untied-handle caveat actionable for future callers (priority-2 UAF-ordering concern); doc-only. |

Considered-and-left (with rationale): matrix citation prefix shorthand (§1 above); unreachable ITM skip branch in the evidence scanner (harmless); `c++filt` `> >` spacing nit (cosmetic, matches pre-existing style); ctor void-return ABI modelling (established, disclosed `hip.rs` precedent); stub-blob toolchain determinism caveat (documented in header + here).

---

## 3. Out-of-scope churn (reported, not touched)

Sibling-agent modifications present in the tree: `crates/cc-halogen-tools/{src/hgn.rs,src/lib.rs,+contract-fixtures/}`, `crates/cc-launcher/src/lib.rs`, `docs/analysis/specs/launcher.md`, `tests/contract/matrix/cold-cathode.toml`. `cargo check --workspace` passes with these — no compile-level breakage bleeding into cc-halogen-npu, and no npu-side interaction observed. Content review belongs to their owners.

---

## 4. Final verification tallies (post-fix tree)

| Gate | Command | Result |
|---|---|---|
| Unit tests | `PATH=<0.22.3 store bin>:$PATH cargo nextest run -p cc-halogen-npu` | **40/40 passed**, 0 skipped (incl. `catalogue_matches_the_evidence` + `ffi_surface_matches_the_import_catalogue` run explicitly by name) |
| Contract matrix | `… cargo nextest run -p cc-contract-tests -E 'test(halogen_npu_matrix)'` | **PASS** (live cases byte-compared reference-vs-subject under the rebuilt stub; 26 unrelated skipped) |
| Differential sweep (oracle) | `bash .tmp/drift-0.22.3/sweep-npu.sh` (74 shapes, ref-under-stub vs fresh `target/debug/halogen-npu`) | **TOTAL=74 FAILS=0** — even the spec-flagged interleaved shapes agreed on this sample |
| Lints | `cargo clippy -p cc-halogen-npu --all-targets -- -D warnings` | clean |
| Formatting | `cargo fmt -p cc-halogen-npu --check` | clean |
| Workspace health | `cargo check --workspace` | clean |
| Stub reproducibility | `gcc -shared -fPIC -nostdlib -Wl,-soname,… stub.c` ×2 (pre/post header edit) | sha256 `c97e871d…` ≡ committed blob, both times |

Scratch hygiene: review intermediates under `.tmp/` cleaned up; the sibling agent's `.tmp/drift-0.22.3/` transcript corpus (cited by the spec's Evidence section) left intact. Nothing committed.