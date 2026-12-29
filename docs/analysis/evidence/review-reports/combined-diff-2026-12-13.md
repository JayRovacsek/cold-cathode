# Code review — uncommitted `main` diff (three work streams)

**Date:** 2026-12-13 · **Reviewer:** code-review subagent · **Scope:** entire uncommitted diff + untracked files listed in the brief.

## Verdict

**Approve with changes.** No 🔴 critical findings. The frozen CLI contract is intact (matrices and harness untouched, environment-proof diff runner, TRACE gated to stderr, defaults byte-identical when `HALOGEN_TRACE`/`HALOGEN_API_BIND` are unset), the packer refactor is behaviour-preserving, and the unsafe inventory now matches the docs' counts exactly. Three 🟡 items should be fixed before this lands — notably one factually false statement inside a new `// SAFETY:` comment (the very thing Stream 3 existed to eliminate), one stale zero-unsafe claim in `cc-flash-serve/src/lib.rs`, and unconditional trace-string formatting on the generation hot path.

### Verification run (this review)

| Gate | Result |
|---|---|
| `cargo fmt --check` | exit 0 — clean |
| `cargo clippy --workspace -- -D warnings` | exit 0 — clean |
| `cargo nextest run --workspace` | **303 run, 303 passed, 0 skipped** (logs: `.tmp/review-{fmt,clippy,nextest}.log`) |

---

## 1. Contract safety (brief item 1) — PASS

- **Matrices and harness untouched.** `git status --porcelain tests/` and `crates/cc-contract-tests/` are clean; every removal line in the diff is a comment replacement or a mechanical substitution (`::` → `api_host()`, `mini_specs` → `mini_specs_full`, sampling-argument hoist). Nothing weakened.
- **Diff-runner is immune to ambient env.** `cc-contract-tests/src/runner.rs:19-27` does `env_clear()` + `PATH` + explicitly listed keys only, so a developer shell exporting `HALOGEN_TRACE=1` or `HALOGEN_API_BIND` cannot perturb the differential comparisons. This is the strongest structural guarantee for "unset ⇒ byte-identical".
- **TRACE channel is stderr-only.** `lib.rs:150-154` `log_trace` → `eprintln!` only; no `print!`/stdout writers were added anywhere in the diff (grep confirms zero `print!` in `protocol.rs`). `ReplySink` (`Vec<String>`/`SocketSink` impls, protocol.rs:509-560) is never touched by trace code — all trace calls are sibling `log_trace` emissions beside, never inside, `sink.emit` payloads.
- **Default paths preserved.** `parse_trace_flag` requires exactly `"1"` (unit-tested `lib.rs:1273-1281`); `api_host()` (`cc-launcher/src/lib.rs:507-509`) falls back to `"::"` on unset, and both call-sites (lines 1620, 1671) previously hard-coded `"::"`. With both vars unset the runtime behaviour and outputs are unchanged.
- **CLI surface unchanged.** No argv/usage/exit-code hunk in the diff.

## 2. Packer refactor & mini spike (brief item 2) — PASS

- **Behaviour-preserving:** `mini_specs(hidden)` (`model.rs:1019-1021`) is now a thin delegation to `mini_specs_full(MINI_LAYERS, hidden, MINI_VOCAB)`; the only substitutions inside are `MINI_VOCAB → vocab`, `MINI_LAYERS → layers` in the two loops, which are identity at the fixture constants. `build_fixture` (`model.rs:1133-1137`) delegates to the extracted `fixture_bytes` + the same `hgn::load_prefix(...).expect(...)`. Existing consumers (`mini_checkpoint`, `mini_checkpoint_quantised`, all fixture/layout tests) unchanged and green.
- **Alignment claims self-consistent:** `fixture_bytes` (`model.rs:1086-1128`) pads the table/data gap via `codecs::pad16` (header end `104 + n·160 ≡ 8 (mod 16)` → padded up), then right-pads every payload to 16 B with `nbytes` staying the exact payload length — so every stored `data_offset` is 16 B-aligned, matching the doc comment and the hand-built table goldens at `model.rs:1246-1271`. `debug_assert_eq!(bytes.len(), declared)` guards the seam.
- **Round-trip genuinely exercises production code:** `mini_packer_round_trips_through_the_real_loader` (`model.rs:1446-1486`) writes the bytes to disk, loads via **`hgn::load`** (the full mmap parser, not `load_prefix`), checks inventory count (`12·24 + 9 + 5 = 302`) and name spot-checks (attention at layer 11, linear at 10, PLE at 1), then runs `model::load` + a real `Forward::logits` step asserting finite vocab-length logits. Plus a determinism assertion (same geometry ⇒ identical bytes).
- Inventory arithmetic verified by hand: top-level 5, per-layer 8 mixer + 9 block + 7 MoE = 24, layer-1 PLE 9. ✓

## 3. SAFETY annotation accuracy (brief item 3) — mostly accurate; one false statement

Verified each annotated block against the code beneath it:

- **`hip.rs` (7)** — `bind!` trio (dlsym null-checked; dlclose-on-failure genuinely once-only since each macro expansion `return None`s out of the enclosing `load` before any further `bind!` runs; transmute ABI claim rests on the pre-existing cross-checked catalogue), `open_library` dlopen, `dmalloc` hipMalloc, `error_string` + `CStr::from_ptr` (null-guarded before borrow). Accurate. 💡 micro-note: the dmalloc note says HIP writes the out-param "on success" — AMD's contract leaves it undefined on error, which is harmless here because `device_ptr` is only consumed on the `error == 0` arm.
- **`fatbin.rs` (2 + 2 impls)** — both call sites initialise the out-params (`null_mut()`), gate use on `error == 0 && !handle.is_null()`, and the `payload`/`c_name` borrows do outlive the synchronous call. The `unsafe impl Send/Sync for KernelRegistry` justifications check out: `modules`/`kernels` are constructed once in `with_loader` and never mutated (fields private, no setters), `cache` is `Mutex`-guarded, mutex poisoning is handled gracefully (`lock().ok()?` at :375, `if let Ok(mut cache)` at :392), and the HIP handles are opaque values only passed by value to FFI. Sound.
- **`hgn.rs` (1)** — **🟡-1 below: the refined comment contains a factual error.** Everything else in it (SIGBUS-on-truncation caveat mirroring memmap2's documented contract, reference `FUN_020bea30` comparison) is fair.
- **`xrt/ffi.rs` (3)** — accurate for what they cover. 💡-2: the missing-symbol path here returns `None` **without** `dlclose` (contrast `hip.rs`'s macro, whose docs promise "a failed load does not leak the dlopen reference") — asymmetric, harmless-in-practice, but worth a word.
- **`xrt/session.rs` (20 + module contract)** — the `#[repr(align(8))]` on `Slot` (:174) does make the contract's "8-aligned 64-byte heap slot" claim true by construction, not allocator luck; every per-site note faithfully cites the module contract; `free_slot`'s "destructor ran exactly once" precondition is honoured at every `*_close` (dtor-then-free pattern); `run_wait`'s `&timeout_ms` and the `CString`s outlive their calls (item 3 of the contract). Typed wrappers `Device`/`HwContext`/`Kernel`/`Run`/`Bo` all have matching `Drop`s; the lifetime-chained construction (`load_elf<'s>(&'s self)`) prevents borrowed-handle dangling. The stub-only verification limitation is honestly disclosed at :197-199. 💡-1: contract item 1 over-generalises (see below).

No annotation was found to overstate *memory-safety* guarantees; the defects are: one false mapping-mode claim (🟡-1), one over-generalised lifecycle claim (💡-1), and the dmalloc/handle-leak nuances above.

## 4. Docs consistency (brief item 4) — counts correct, two stale sentences

- **Counts match grep exactly:** `hip.rs` 7 `unsafe {}`, `fatbin.rs` 2, `hgn.rs` 1, `xrt/ffi.rs` 3, `xrt/session.rs` 20 → 33 blocks; plus 2 `unsafe impl` in `fatbin.rs`. README (`.github/README.md:133-147`) and `docs/unsafe-policy.md` (table + "**33 unsafe blocks across two crates**") agree with each other and with reality. The "sole external dependency is memmap2 0.9" claim matches `Cargo.toml`/`Cargo.lock` (verified: only `crates/cc-flash-serve/Cargo.toml:11` declares deps; lock has memmap2 0.9.12). Every unsafe module has a `#[cfg(test)]` block (verified all five), supporting the "§7.4 test coverage already existed" ledger claim.
- **Every commit hash cited in the new `full-plan.md` entries exists** (`aa85cbc`, `73ebd2f`, `175bd18`, `d895c4b`, `64c3a95`, `4a6c577`, `c836d0b`, `6ecf49f`, `def23cb`, `5a2064c`, `404947f`, `e8ed65c`, `e189c80`, `4867333`, `96aba28`, `2273578`, `d2c4551` — all resolve via `git log`).
- **Evidence files support the parity-gap entry:** `xrt-und-0.20.5.txt` and `xrt-und-0.22.3.txt` are byte-identical after sorting (confirms "surface is flat 0.20.5→0.22.3"); the 0.18.21→0.20.5 delta is exactly the `xrt::runlist` family (ctor/dtor/add/execute/wait = 5 symbols) plus one raw-pointer `xrt::bo` ctor overload — 20 → 26 `xrt::`-namespaced symbols — plus the std::filesystem/thread additions the entry names. 💡-3: the entry's headline phrasing ("imports 97 XRT-related symbols vs 85") counts *all* undefined symbols (most are libstdc++/`std::` machinery); only 26/97 are `xrt::`. The delta analysis is nonetheless accurate; suggest a one-word precision fix.
- 🟡-2: `cc-flash-serve/src/lib.rs:9` module docs still say "*(plan §7: no `unsafe` is required by this port)*" — false now that the crate ships 10 annotated `unsafe` blocks in `hip.rs`/`fatbin.rs`/`hgn.rs`. Stream 3 corrected the README and policy but missed this in-tree survivor of the old claim.
- DoD ticks are internally consistent (the "one open item" annotation on the matrix gate matches the Phase 3 F4 carry-over note), and the 2026-12-12 "300/300" stamp simply predates today's four new tests (303 now).

## 5. General quality (brief item 5)

- **Panics in library paths:** none new. The `expect`s on `append_step` (`forward.rs:204-206`) and pool access are pre-existing, bounded by the slot max-seq contract; new code introduces no `unwrap`/`expect` on influenceable input (`api_host` uses `unwrap_or_else`, `parse_trace_flag` is total, `tok_per_sec` returns `Option`).
- **Timing maths:** `tok_per_sec` (`protocol.rs:317-323`) guards `n_gen == 0` and `decode_ms <= 0.0` (negative impossible from a monotonic clock, but guarded anyway) — unit-tested including the exact-zero and negative cases. `ms / to_step as u128` (`forward.rs:219`) is unreachable at `to_step == 0` (equal-context returns earlier; a reset makes `slot.context` empty, so `to_step == context.len() == 0` skips the `> 1` log gate). All formatting uses lossless conversions (`as f64`, `as_millis()` u128). No overflow hazards found.
- 🟡-3: **trace strings are formatted even when tracing is off** at four sites (details below) — inconsistent with the `let trace = trace_enabled()` guard pattern already used in `mtp.rs:872` and `protocol.rs:725-733`.
- **Scripts:** `bench-trace.sh` is solid — `set -euo pipefail`, repo-root `cd`, quoted expansions throughout, `.tmp/`-only artefacts (matching AGENTS.md temp-dir policy), `setsid`+trap process-group teardown, memory-headroom and GPU-device preconditions with an honest dry-run mode, and its awk harvest arithmetic is correct (substring offsets `RSTART+6/RLENGTH-9`, `RSTART+1/RLENGTH-7`, `RLENGTH-7` all verified against the emitted line shapes). `run-test.sh`/`start-server.sh`/`send-request.sh`/`probe-opencode.sh` follow the same discipline. Nits in 💡-4.
- `.envrc` is a single `use flake` line (no trailing newline; ditto `.gitignore`) — harmless, hygiene only (💡-5).
- `pack_mini`/`MINI_FALLBACK_LAYERS` are exported with no in-tree consumer yet — deliberate per `docs/plan-mini-hgn.md` (steps 1-3 spike, dual-host ladder is the follow-up); `pub` in a lib crate keeps the dead-code lint quiet. Informational only.

---

## Findings

### 🟡-1 — `hgn.rs` SAFETY comment misstates the mapping mode as read-write
`crates/cc-flash-serve/src/hgn.rs:295-302` (new text): *"the mapping is shared read-write, but inside this crate the bytes are only ever exposed through `Data::as_slice`…"*
False on the first clause: `memmap2::Mmap::map` (0.9.12, verified in the vendored source — `Mmap::map` vs the separate `map_mut`) creates a **shared read-only** mapping (`PROT_READ`); there is no writable mapping and hence no mutable aliasing path at all. An inaccurate guarantee inside a compliance annotation undercuts the remediation Stream 3 exists for.
**Fix:** replace the clause with, e.g.: *"the freshly-opened regular file satisfies `Mmap::map`'s requirement; the mapping is shared **read-only** (`memmap2::Mmap::map` maps `PROT_READ` — mutating access would need the separate `MmapMut`/`map_mut` API, which this crate never calls), and the bytes are exposed only through `Data::as_slice` (`&self` → `&[u8]`)…"*. Keep the rest (SIGBUS caveat, reference comparison) as-is.

### 🟡-2 — stale "no unsafe required by this port" claim in cc-flash-serve module docs
`crates/cc-flash-serve/src/lib.rs:9`: *"The whole CLI surface … is implemented in safe Rust (plan §7: no `unsafe` is required by this port)."* The crate now carries 10 annotated `unsafe` blocks (`hip.rs` ×7, `fatbin.rs` ×2, `hgn.rs` ×1) — the README and unsafe-policy were corrected on 2026-12-13 but this in-tree sentence survived. It is arguably true only of the CLI/dispatch layer, but as written it repeats the exact false claim the remediation eliminated.
**Fix:** rephrase to something like: *"…implemented in safe Rust; the only `unsafe` in this crate is confined to the HIP/memmap FFI loaders (`hip.rs`, `fatbin.rs`, `hgn.rs`), per plan §7 — see `docs/unsafe-policy.md`."*

### 🟡-3 — trace lines are formatted unconditionally on hot paths (perf + inconsistency)
Four sites build the diagnostic string with `format!` before calling `log_trace`, so the work happens on every request / every 32nd prompt token even when `HALOGEN_TRACE` is unset — output-neutral but wasteful, and it diverges from the guarded pattern already used in the same diff (`mtp.rs:872` caches `trace_enabled()`; `protocol.rs:725-733` wraps the prefill-entry line in `if trace`):
- `crates/cc-flash-serve/src/protocol.rs:638-646` — "generation started" line (per request);
- `crates/cc-flash-serve/src/protocol.rs:669-677` — "request complete" line (per request);
- `crates/cc-flash-serve/src/forward.rs:183-185` — "slot reset" line (rare path);
- `crates/cc-flash-serve/src/forward.rs:207-213` — replay tick (every 32 steps of a prompt replay — up to ~1,000 allocations per 32k-token prompt with tracing off).

Related nuance while touching these: `forward.rs` emits the replay/reset lines **while holding the slot-pool `Mutex`** (`real_logits`, :151-221), so a stderr writer blocked on a full pipe would stall every other generation thread; consider snapshotting the format inputs and logging after the lock is released, or at least noting the hazard in the comment.
**Fix:** hoist `let trace = crate::trace_enabled();` where absent and gate each `log_trace(&format!(…))` behind `if trace` (mirroring `mtp.rs`), or introduce a thunk-taking helper (`fn log_trace_with(f: impl FnOnce() -> String)`).

### 💡-1 — session.rs FFI contract item 1 over-generalises slot reclamation
`crates/cc-halogen-npu/src/xrt/session.rs:178-184` says the typed wrappers *"run the matching destructor exactly once before `free_slot` reclaims the slot"* — but `Elf` (:435-443) deliberately has **no** `Drop` (the reference catalogue imports no `xrt::elf` destructor), so its slot is intentionally leaked for process lifetime. The invariant that matters (no UB, no reuse-after-free) still holds, but the contract should state the `Elf` exception explicitly so a future maintainer doesn't "fix" the leak into a double-free, or trust the claim universally.

### 💡-2 — `xrt/ffi.rs` bind! leaks the dlopen handle on the missing-symbol path
`crates/cc-halogen-npu/src/xrt/ffi.rs:236-241`: the `ptr.is_null()` branch returns `None` without `dlclose`, unlike `hip.rs:494-500` whose macro doc explicitly promises "a failed load does not leak the dlopen reference". Benign (the runtime lives for the process; the library stays mapped either way), but the asymmetry deserves either a matching close or a sentence in the SAFETY note explaining why the handle is intentionally kept open on this path.

### 💡-3 — ledger wording: "97 XRT-related symbols" conflates all undefined symbols with XRT surface
`full-plan.md:370` (2026-12-13 parity-gap entry): the evidence files count *every* undefined symbol in `halogen-npu` (85/97/97), of which only 20/26/26 are `xrt::`-namespaced. The delta analysis (runlist ×5 + bo overload + filesystem/thread) is exactly right; suggest rephrasing the headline to "97 undefined import symbols vs 85 in v0.18.21 — the xrt:: delta (20→26) is the runlist family plus …" so the evidence can't be misread later.

### 💡-4 — script hardening nits
- `scripts/bench-trace.sh:23-24,145-147`: `REQUESTS`/`TOKENS` are interpolated into `printf '%d'` unvalidated; a non-numeric override fails mid-loop under `set -e` *after* the expensive stack boot. Validate at the top (`[[ "${TOKENS}" =~ ^[0-9]+$ ]] || die …`).
- `scripts/run-test.sh`: a failed chat/stream request only prints "(chat request failed)" — the script still exits 0 via the trailing `cat`, weakening it as a smoke oracle. Consider tracking a failure counter and exiting non-zero.
- `scripts/bench-trace.sh:74-80`: `HALOGEN_MTP` is force-exported (1/0) from head-file presence, overriding an operator's explicit choice — deliberate guardrail, but a `HALOGEN_MTP_FORCE=0` escape hatch (or a log line saying it was overridden) would be kinder.

### 💡-5 — missing trailing newlines
`.gitignore` and `.envrc` end without a newline (`\ No newline at end of file` in the diff). Cosmetic; fix when next touched (POSIX text-file hygiene, and some editors/linters complain).

### 🎉 Praise
- The diff-runner's `env_clear()` discipline (`runner.rs:17-27`) is exactly the right defence for port-original env knobs like `HALOGEN_TRACE` — the contract cannot be perturbed by ambient state.
- `tok_per_sec`'s `Option`-based zero/negative guard with pure-function unit tests, and the goldens pinning both `done_trace_line` shapes, are model test design.
- The round-trip test going through the real `hgn::load` (disk write → mmap parse → `model::load` → one forward step with finiteness assertion) is a genuinely load-bearing test, not a mock circularity.
- Every unsafe-module test block claimed by the policy actually exists; the Send/Sync justifications are reasoned (poisoning handled, handles-by-value) rather than cargo-culted.

---

## Bottom line

Ship-worthy pending 🟡-1/🟡-2/🟡-3 (all small, surgical text/one-liner-class changes). No deviation from `full-plan.md` §5's frozen-contract requirement; the four new decision-log entries and DoD reconciliation match the tree as verified above.
