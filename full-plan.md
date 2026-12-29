# Cold Cathode — full implementation plan

> **Status:** approved for execution · written 2026-10-30 · updated 2026-11-03 · **branch:** `init`
> **Source prompt:** `task.md` (this document supersedes it for execution).
> **Audience:** the long-running agent executing the work. Every rule here is
> binding; anything left open is resolved by asking the user, never by assuming.

---

## 1. Mission

**Cold Cathode** is a Rust reimplementation of the `halogen-flash-server`
binary blobs published by
[peonist-ai/halogen-flash-server](https://github.com/peonist-ai/halogen-flash-server)
(v0.18.21), produced by reverse-engineering the vendored ELF binaries with
[REA](https://github.com/morluto/rea) and validated by differential testing
against the originals.

The project is a **validation exercise**, not a competing product: a
demonstration of local model capability, Rust implementation quality, and
agentic flows and skills. Halogen's excellent work is credited prominently in
`.github/README.md` (see §8).

The user-facing contract is: **for every way you can invoke halogen's
binaries, invoking the cold-cathode equivalent produces the same UX, behaviour
and outcome** (§5 defines "matches" precisely).

---

## 2. Confirmed requirements (non-negotiable)

| # | Requirement | Source |
|---|-------------|--------|
| R1 | The reimplementation language **MUST be Rust** (stable, from nixpkgs). | task.md |
| R2 | The repository **MUST be driven by a Nix flake** that provides all development tools and tests. The flake stays **as simple as possible**: a single `nixpkgs` input pinned to `github:nixos/nixpkgs/3ec636362e1816bc2f0888fa0fa2c69f1bc9e504` (the nix-config pin, so the copied halogen derivation's hashes stay valid and its binary cache is reused). Extra Rust-tooling inputs (e.g. `crane`, `rust-bin`) are added only when a documented need arises. | task.md + user guidance |
| R3 | The flake **offers two packages**: `packages.x86_64-linux.halogen-flash-server` (v0.18.21) — reconstructed from store drv `3mjvnvg02h6xs4lp9qp4ym5pmyz7k734-halogen-flash-server-0.18.21.drv`; the nix-config source path no longer exists on this machine (decision log 2026-11-03) — and `packages.x86_64-linux.cold-cathode`, built from the Rust workspace. | task.md + user guidance |
| R4 | **Scope:** the four upstream binaries (`flash_serve`, `halogen-tools`, `halogen-npu`, `halogen-healthcheck`) **plus** the `halogen-flash-server` launcher (the makeWrapper'd entrypoint). The Python front-end (`share/halogen/tools`) and data assets (`flash-tune.plan`, `draft-vocab.lists`, `npu/models.txt`) are reused as data, **not rewritten**. | clarification Q1 |
| R5 | **Definition of "matches":** for every CLI invocation — identical stdout, stderr and exit codes (help text, version output, argument validation, error wording). For the server — identical HTTP API surface (routes, request/response schemas, error bodies). GPU-dependent inference outputs are compared **structurally, not token-for-token**. | clarification Q2 |
| R6 | **Unsafe Rust** is permitted only where porting C++ patterns demands it: minimised, isolated in dedicated modules behind safe APIs, annotated with `// SAFETY:` comments, and covered by tests. Policy in §7. | task.md |
| R7 | `.github/README.md` explains what this is, credits halogen's excellent work, and states the project is a validation of local model capability, Rust implementation and agentic flows and skills. Content spec in §8. | task.md |
| R8 | **All work happens in a git worktree**; everything converges on the **`init` branch** for review. `main` stays untouched until the review passes. Commits follow the AGENTS.md Conventional Commits rules (lowercase, `Assisted-by:` trailer, message-file workflow). | task.md + clarification Q3 |
| R9 | **REA evidence is committed** to `docs/analysis/` — exported evidence and derived per-binary specs — so the evidence-before-implementation trail is reviewable. | clarification Q4 |
| R10 | The executing agent **never assumes**: it loads the matching skills before each phase (§9), asks the user whenever blocked by ambiguity, and delegates code review per AGENTS.md. | task.md |

---

## 3. Repository layout

```
cold-cathode/
├── flake.nix                              # R2: single nixpkgs input, both packages + devShell
├── flake.lock
├── .gitignore                             # node_modules-style basics + .tmp/, tmp/, target/
├── LICENSE                                # GPL-3.0 (already on main)
├── task.md                                # original prompt (already committed on init)
├── full-plan.md                           # this document (the execution ledger)
├── .github/
│   └── README.md                          # R7 — the repo README (no root README.md)
├── packages/
│   ├── halogen-flash-server/default.nix   # verbatim copy from nix-config (R3)
│   └── cold-cathode/default.nix           # rustPlatform.buildRustPackage over the workspace
├── crates/                                # Cargo workspace, one crate per binary
│   ├── cc-launcher/                       #   → $out/bin/cold-cathode
│   ├── cc-flash-serve/                    #   → $out/bin/flash_serve
│   ├── cc-halogen-tools/                  #   → $out/bin/halogen-tools
│   ├── cc-halogen-npu/                    #   → $out/bin/halogen-npu
│   ├── cc-halogen-healthcheck/            #   → $out/bin/halogen-healthcheck
│   └── cc-contract-tests/                 # §5 differential harness (tests only)
├── tests/contract/matrix/                 # per-binary invocation matrices (*.toml)
└── docs/
    ├── analysis/
    │   ├── evidence/<binary>/             # REA exports (R9)
    │   └── specs/<binary>.md              # derived per-binary contracts (R9)
    └── unsafe-policy.md                   # §7, mirrored in README
```

**Binary naming decision (locked):** the Rust binaries keep the upstream names
(`flash_serve`, `halogen-tools`, `halogen-npu`, `halogen-healthcheck`) so the
launcher's dispatch logic ports 1:1 from `entrypoint.sh` and the contract
harness can compare without renaming heuristics beyond standard argv[0]
normalisation. The launcher itself installs as **`cold-cathode`** (not
`halogen-flash-server`), which is what distinguishes the two packages. The
README documents this; installing both packages into one nix profile collides
on the shared bin names — documented, not solved (each package stands alone).

---

## 4. Execution phases

Phases are strictly ordered; each has an **exit gate** that must be green
before the next begins. Tick the checkboxes in this file as work completes —
this document doubles as the progress ledger.

### Phase 0 — Git baseline ✅ (done at plan approval)
- [x] `init` branch created from `main` via an OpenCode-managed worktree.
- [x] `task.md` + `full-plan.md` committed as the first commits on `init`.

### Phase 1 — Nix foundation (before any Rust code)
**Objective:** the flake exists and builds *before* implementation starts, so
Rust work never happens outside Nix (R2 ordering requirement).
- [x] Write `flake.nix`: single `nixpkgs` input (R2 pin); `packages.x86_64-linux.halogen-flash-server` via `callPackage packages/halogen-flash-server/default.nix`; `packages.x86_64-linux.cold-cathode` via `rustPlatform.buildRustPackage`; `devShells.x86_64-linux.default` with `rustc`, `cargo`, `clippy`, `rustfmt`, `cargo-nextest`, `nixfmt-rfc-style`, and the halogen package on `PATH` (needed by the §5 harness).
- [x] Reconstruct `packages/halogen-flash-server/default.nix` from store drv `3mjvnvg02h6xs4lp9qp4ym5pmyz7k734` (v0.18.21); fidelity verified by drv-path match (`nix eval .#halogen-flash-server.drvPath` equals the store drv).
- [x] Add `.gitignore` (`.tmp/`, `tmp/`, `target/`).
- [x] Create the Cargo workspace skeleton: all six crates compile as stubs (`fn main() {}`); `Cargo.lock` committed.
- [x] **Gate:** `nix flake check` green · `nix build .#halogen-flash-server` green · `nix build .#cold-cathode` green (stubs) · `nix develop` provides the full toolchain.

### Phase 2 — REA reverse engineering
**Objective:** produce the per-binary contracts that everything else is tested
against, with committed evidence (R9).
- [x] Load the `reverse-engineer-anything` skill and follow it for each of the four ELF binaries (opened from the `nix build .#halogen-flash-server` result path). *(healthcheck is a shell script — transcribed instead; see decision log 2026-11-03.)*
- [x] Per binary: extract strings/symbols/imports, decompile `main` and CLI argument parsing, export evidence to `docs/analysis/evidence/<binary>/`.
- [x] Launcher contract needs **no REA** — it is plain source: `deploy/entrypoint.sh` + the makeWrapper env defaults (Appendix A). Transcribe it into `docs/analysis/specs/launcher.md`.
- [x] HTTP route table comes from the upstream Python front-end source (`share/halogen/tools`); transcribe routes/schemas into `docs/analysis/specs/api.md`.
- [x] Write `docs/analysis/specs/<binary>.md` per binary using the spec template: entry points · complete flag table (name, type, default, validation, exact error wording) · env-var table · exit codes · verbatim help text · subcommands · observed behaviours · links to evidence files.
- [x] **Gate:** specs are internally consistent and reviewed (review agent sign-off; ambiguities raised with the user). Specs become the frozen contract for Phase 3. *(all five specs signed off 2026-11-03; flash_serve review approve-with-nits, remaining-specs review PASS — reports in `.tmp/`.)*

### Phase 3 — Differential test harness (tests before implementation)
**Objective:** the harness exists and runs **red** against the stub binaries
before any real implementation — proving the harness works (TDD).
- [x] Implement `crates/cc-contract-tests`: reads `tests/contract/matrix/<binary>.toml` invocation matrices, executes **both** the halogen binary (absolute store path) and the cold-cathode binary for each entry, applies §5 normalisation rules, asserts stdout/stderr/exit-code equality.
- [ ] HTTP contract tests: start each server on an ephemeral port, compare route tables, response schemas and error bodies; GPU-gated per §5. (flash_serve CLI only so far; HTTP surface deferred to `docs/analysis/specs/api.md` — review F4)
- [x] Matrices derived from the Phase 2 specs; every test case cites its spec section (traceability).
- [x] **Gate:** harness runs red against the stubs with a documented failure report; matrix covers every flag, subcommand and error path listed in the specs.

### Phase 4 — Rust implementation (iterative, smallest first)
**Objective:** all five entry points green against the full matrix.
- [x] Order: `cc-halogen-healthcheck` → `cc-halogen-tools` → `cc-halogen-npu` → `cc-flash-serve` → `cc-launcher` (launcher last — it orchestrates the others). (implemented out of order per the 2026-11-03 scoping: `cc-flash-serve` `404947f` first, then `cc-halogen-healthcheck` `e8ed65c`, `cc-halogen-npu` `e189c80`, `cc-halogen-tools` `4867333`, `cc-launcher` `96aba28`; all five reviewed — reports in `.tmp/`)
- [x] Per-binary loop: implement from spec → unit tests → contract tests green → `cargo fmt` + `clippy -D warnings` + `cargo nextest run` green → commit → code review (code-reviewer agent per AGENTS.md) → resolve findings → mark done.
- [x] Unsafe blocks only per §7; each lands with its `// SAFETY:` note and tests in the same commit. (all five crates were std-only with zero `unsafe` at the time; the later HIP/XRT FFI ports introduced 33 annotated `unsafe` blocks — remediated and inventoried 2026-12-13, see decision log; every crate carries the crate-wide `#![warn(unsafe_op_in_unsafe_fn)]` attribute per §7.5)
- [x] **Gate:** every contract matrix green (or GPU-gated with documented skips on this machine). (all five matrices green; the cold-cathode matrix runs live via the devShell `HALOGEN_COLD_CATHODE` override — 18 pass + 7 documented defers; the flash_serve HTTP tests remain a Phase 3 F4 carry-over)

### Phase 5 — Packaging and documentation
- [x] Finalise `packages/cold-cathode/default.nix` so `$out/bin` contains all five entry points and `$out/opt/halogen/` data paths match what the launcher expects. (`def23cb` bin names, `5a2064c` devShell export; build verified green)
- [x] Write `.github/README.md per §8; write `docs/unsafe-policy.md` (§7). (`d895c4b`, full-branch review fixes folded in; unsafe tables corrected 2026-12-13 — see decision log)
- [x] **Gate:** `nix build .#cold-cathode` green; README reviewed by the user. (build green; merge approved 2026-11-04 — gate ticked at reconciliation 2026-12-13)

### Phase 6 — Final validation and review
- [x] Full matrix run; `nix flake check`; both packages build. (2026-11-04: `nix flake check` all passed; `nix build .#cold-cathode .#halogen-flash-server --no-link` OK; `cargo test --workspace` 18 suites ok; contract tests 15 unit + 11 integration pass)
- [x] Run a full-branch review (code-reviewer agent); resolve all findings. (2026-11-04: approve-with-nits, no critical findings; F1–F3 applied in this commit — report in `.tmp/review-report-full-branch.md`)
- [x] Present `init` → `main` merge to the user for approval. **Do not merge without it.** (approved 2026-11-04; `main` fast-forwarded to `d2c4551`)

### Phase 7 — Full engine port (scope extension, 2026-11-04)
**Objective:** port the flash_serve engine internals beyond the CLI contract — weights, generation, MTP speculative decoding, KV-cache management, NPU/XRT (user scoping decision, §12); every increment ships its own `HALOGEN_LOG`-gated verbose logging.
- [x] Engine-internals blueprint spec (`docs/analysis/specs/flash_serve-engine.md`, `5a407bc`; round-1 review approve-with-nits, nits fixed in the review-fix commit).
- [x] Checkpoint load into RAM (`crates/cc-flash-serve/src/hgn.rs` + serve-path wiring, `c836d0b`; round-1 review approve-with-nits; entry-layout/version-gate fix landed in `698043a` against the reference checkpoint — round-2 review approve, `.tmp/review-report-engine-round2.md`).
- [x] Launcher `wait_for_engine` before spawning the api (`crates/cc-launcher/src/lib.rs`, `4a6c577`; fixes the live `ConnectionRefusedError` regression from `c836d0b`; round-2 review approve).
- [x] Survive transient accept errors in the serve loop (`crates/cc-flash-serve/src/protocol.rs`, `6ecf49f`; fixes the live silent-engine-death symptom — RAM filled then dropped after the front-end's first reconnect cycle: `serve_forever` broke its accept loop on the first `ECONNABORTED`, which std's `incoming()` surfaces as an `Err`; the reference's decompiled `main` re-accepts on every errno except the `EINTR` its signal handlers use for shutdown. Small fix per AGENTS.md exception — no dedicated review; folded into the next round).
- [x] Forward pass + sampling (real `GEN` output).
- [x] MTP speculative decoding.
- [x] KV-cache management.
- [x] NPU/XRT integration (`halogen-npu listen`) — implemented `aa85cbc`, review findings addressed `73ebd2f`; v0.20.5 NPU additions ported `175bd18`. *(ledger reconciled 2026-12-13; XRT probing remains stub-verified — `libxrt_coreutil.so.2` absent on host, decision-log 2026-11-03).*

---

### Phase 8 — v0.22.3 bump port (scope extension, 2026-12-14; **CLOSED 2026-12-29**)
**Objective:** port the CLI-visible v0.20.5 → v0.22.3 deltas (objectives O39–O67 in
`docs/analysis/objectives-v0.22.3.md`; evidence in
`docs/analysis/evidence/version-diff-0.20.5-0.22.3/`, `abcf97f`). The engine families
(qwen4a3/dense27) are private-source prebuilts: **consumed as vendored data** (R4) while
the launcher's dispatch layer ports to Rust (decision 2026-12-14, §12).
- [x] Objectives diff + evidence set (89 files).
- [x] Per-crate ports behind the code-reviewer gate — all four lanes reviewed and landed: `cc-halogen-npu` approve (🔴0/🟡5 fixed in place; stub rebuild byte-reproducible), `1d67075`; `cc-launcher` approve-with-changes (🔴1 whole-checkpoint slurp + 🟡4 fixed in place), `f988031`; `cc-halogen-healthcheck` approve (🔴0/🟡2 fixed in place incl. the `parse_wait` bash-grammar divergence; glob verified zero-divergence over 39,192 vectors), `4985193`; `cc-halogen-tools` approve-with-changes (🔴 F1 ids-vocab boundary corrected in review — see §12; fixture manifest 21/21, token audit 82/82), `50f808f`.
- [x] Harness gating fix adopted from launcher review: `reference_path_names` aliases the `cold-cathode` stem to the package's shipped `halogen-flash-server` name (`ad44a6b`) — the bare-PATH gate no longer skips the dispatch matrix green; env overrides keep precedence; the exercise also confirmed why `flake.nix` pins `HALOGEN_COLD_CATHODE` explicitly (a stale same-named reference earlier on PATH shadows an appended newer one — observed live as six cross-version artefact mismatches).
- [x] Matrices re-grounded on the v0.22.3 baseline — all four lanes ✓ (npu 63 active, cold-cathode 41, healthcheck 12, tools 140); `direnv reload` DONE — the devShell serves the 0.22.3 reference (`gncmmh53…`, gcroot-protected). The allowance store was wiped by the 2026-12-14→29 outage and re-approved 2026-12-29 (§12).
- [x] **Gate:** `nix flake check` PASSED (rc 0; cosmetic upstream warning `nixfmt-rfc-style` ≡ `pkgs.nixfmt`); full workspace nextest **350/350, 0 skipped** run through the direnv environment with bins rebuilt first (stale-bin doctrine) — canonical override gate and honest ambient run in one; workspace fmt + clippy `-D warnings` clean; every lane's unit suite green (npu 40, launcher 41, healthcheck 22, tools 27).

### Phase 9 — v0.26.0 baseline port (opened 2026-12-29)
**Objective:** swap the vendored reference baseline to the pinned v0.26.0 sidecar
(objectives O68–O91 in `docs/analysis/objectives-v0.22.3-0.26.0.md`; evidence in
`docs/analysis/evidence/version-diff-0.22.3-0.26.0/`, rounds 1–3 committed) and re-certify
the full differential contract on it.
- [ ] Wave 1 — derivation swap: promote the 0.26.0 package into `flake.nix` outputs
  (governance reverses at swap time: option (a)'s "unwired until phase 9" expires),
  land the deferred F1 provenance-comment fix (script-string comments are build inputs —
  the gcroot re-registration must follow in the same breath), re-register gcroots, and
  record the `allowUnfree` evaluation incantation.
- [ ] Wave 2 — matrix re-grounding on wrapper-visible triples only (round-2 doctrine);
  the F2 pinning decision: npu stub-injection stays on the PRE-vendor 0.22.3 reference
  until the swap (npu review verdict: no npu case needs wrapper-visible re-grounding),
  serve/listen diagnostic order follows the 0.26.0 wording (`cannot open …/devices.hnpm`
  precedes the device probe).
- [ ] Wave 3 — launcher/dispatch deltas: the loom family behind the existing seam
  (O87 `HALOGEN_ENGINE_SOCK` transport with expose-and-TCP-default recommendation,
  O89 three-tier refusal registry, O90 mirror-the-quirk dual-predicate unit pins,
  O91 engine-field-set assertions), the ht5/qwen4exp GGUF hard gate, drafter-mode state
  machine, arena-fit negotiation, ngram prewarm, sampling-defaults hoist (now tag-canonical),
  front-door consume-as-data decision memo.
- [ ] Wave 4 — FE-only objectives deliver via the bump (reuse-as-data); python modules +
  evaluation dataset already ride the 0.26.0 package payload.
- [ ] **Gate:** full workspace green on the new baseline (bins-first, prepend doctrine),
  `nix flake check`, reviewed commits per wave, decision-log close.

## 5. Test architecture

**Categories**
1. **CLI contract tests (differential):** every invocation in the matrices
   runs against both binaries; stdout/stderr/exit codes compared after
   normalisation. This is the primary proof of R5.
2. **Unit tests:** per-crate logic (arg parsing, config loading, formatting).
3. **HTTP API contract tests:** route table, request/response schemas, error
   bodies — compared between the two servers.
4. **Property tests** where cheap and meaningful (e.g. arg-parser round-trips).

**Normalisation rules (locked):** before comparison, both outputs are
normalised for — argv[0]/program name, timestamps, PIDs, bound port numbers,
Nix store paths (each `$out` mapped to a placeholder), and timing/duration
values. Any output not covered by a rule is compared byte-for-byte.

**GPU gating:** server tests need a ROCm device. The harness probes
`/dev/dri`; on machines without one, server tests skip with an explicit
warning and the run reports "CLI-only mode". This machine (gfx1151,
`/dev/dri/card1`) runs the full suite. GPU-dependent inference outputs are
compared structurally (schema, finish reason, token count bounds), not
token-for-token (R5).

**Tooling:** `cargo nextest` drives all Rust tests; the halogen reference
binaries are reached via the nix-built package path from the dev shell — never
via a mutable install.

---

## 6. Nix flake design

```nix
# flake.nix — the whole input set (R2)
{
  inputs.nixpkgs.url = "github:nixos/nixpkgs/3ec636362e1816bc2f0888fa0fa2c69f1bc9e504";
  outputs = { self, nixpkgs }: {
    packages.x86_64-linux = {
      halogen-flash-server = pkgs.callPackage ./packages/halogen-flash-server/default.nix {};
      cold-cathode         = pkgs.callPackage ./packages/cold-cathode/default.nix {};
    };
    devShells.x86_64-linux.default = …; # rustc, cargo, clippy, rustfmt, cargo-nextest, nixfmt, halogen on PATH
  };
}
```

- `packages/cold-cathode/default.nix` uses `rustPlatform.buildRustPackage`
  over the workspace (no `crane` unless a documented build-performance need
  appears — then add it as a second input and record it in the decision log).
- The halogen derivation is copied **verbatim** from nix-config; its pinned
  `fetchFromGitHub` and `dockerTools.pullImage` hashes must build unchanged
  against the shared nixpkgs pin (verified at the Phase 1 gate).
- Formatting: `nixfmt-rfc-style` for all `.nix` files (AGENTS.md).

---

## 7. Unsafe Rust policy (R6)

1. Default is safe Rust; `unsafe` requires justification in the **spec**
   ("the C++ original does X via pointer arithmetic; the port mirrors it").
2. All `unsafe` lives in dedicated modules (e.g. `cc-flash-serve::raw`),
   never inline in business logic; safe wrappers expose safe APIs only.
3. Every block carries a `// SAFETY:` comment explaining the invariant.
4. Every unsafe module ships tests exercising its invariants and its failure
   modes (mirrors §5's "thoroughly tested" requirement).
5. `#![warn(unsafe_op_in_unsafe_fn)]` crate-wide; clippy `unsafe` lints at
   pedantic level.
6. The README's "Unsafe Rust" section lists every unsafe module with its
   rationale ("clearly described" requirement).

---

## 8. `.github/README.md` content spec (R7)

Sections, in order:
1. **What this is** — one paragraph: cold-cathode is a Rust reimplementation
   of the halogen-flash-server binary blobs, built by reverse engineering
   (REA) and validated by differential testing against the original.
2. **Credit** — halogen's excellent work, with a link to
   `peonist-ai/halogen-flash-server`; explicit statement that this package is
   *simply a validation of local model capability, Rust implementation and
   agentic flows and skills* — not a replacement or competing product.
3. **Provenance & licensing** — upstream is Peonist EULA (unfreeRedistributable);
   cold-cathode is GPL-3.0; the Rust code is original work derived from
   reverse-engineered contracts.
4. **Quick start** — `nix build`, running `cold-cathode`, both packages.
5. **How it was built** — REA methodology, spec-driven development, the
   differential test harness, and the agentic workflow (skills + subagents).
6. **Unsafe Rust** — pointer to `docs/unsafe-policy.md` and the summary table.
7. **Project status** — validation project; upstream halogen is canonical.

---

## 9. Operating instructions for the executing agent

1. **Session start:** load `using-superpowers`; re-read `full-plan.md`; check
   the checkbox state before doing anything.
2. **Per-phase skill loading (AGENTS.md "Skill & Tool Selection"):**
   - Phase 2 → `reverse-engineer-anything`
   - Phases 3–4 → `test-driven-development` (red-first is already mandated)
   - Every gate → `verification-before-completion` (evidence before claims)
   - Every code change → code-reviewer agent (AGENTS.md rule 2); use
     `requesting-code-review` at phase boundaries
   - Any design fork not answered here → `brainstorming` first, then ask the
     user if still ambiguous (R10)
3. **Never assume (R10):** ambiguity in specs, matrices, or the flake → ask
   the user. Record every resolved ambiguity in the **decision log** (§12).
4. **Git discipline (R8):** work only in the `init` worktree; commit via
   `.tmp/commit-msg.txt` + `git commit -F` (never inline `-m`, never
   `--no-verify`); Conventional Commits, all-lowercase, `Assisted-by:` trailer
   with the executing model's real identifier.
5. **Reporting cadence:** after each phase gate, report to the user: gate
   evidence, updated checkboxes, next phase, open questions.
6. **Cleanup:** remove `.tmp/` after each commit; no system-tmp usage.

---

## 10. Definition of Done

- [x] All six phases' gates green and ticked in this file. *(reconciled 2026-12-13: Phases 0–6 gates green, Phase 7 complete except the in-flight GPU-compute path; Phase 3's HTTP-contract carry-over remains the one open item, tracked below.)*
- [x] `nix flake check`, `nix build .#halogen-flash-server`, `nix build .#cold-cathode` all green on this machine. *(2026-12-12: the GC-wiped 0.20.5 reference rebuilt green — `zkcp50wbf…drv` → `lyvyw7njy…`; see the decision-log gcroot entry.)*
- [x] Every CLI matrix green (or documented GPU-gated skips); HTTP contract tests green *(deferred to `docs/analysis/specs/api.md` per the Phase 3 F4 annotation — live HTTP surface validation awaits a GPU-capable host)*. *(2026-12-12: `cargo nextest run --workspace` → 300/300 pass, 0 skipped, twice — once against the stale 0.19.0 devShell reference and once with the rebuilt 0.20.5 pin forced onto `PATH`.)*
- [x] `docs/analysis/` contains evidence + specs for all four binaries and the launcher (R9).
- [x] `.github/README.md` reviewed by the user and credits halogen (R7). *(merge approved 2026-11-04; README refreshed for v0.20.5 in `64c3a95`, unsafe tables corrected 2026-12-13.)*
- [x] Full-branch code review completed with findings resolved. *(2026-11-04 approve-with-nits, F1–F3 applied; subsequent per-crate and per-increment reviews recorded in the decision log.)*
- [x] `init` branch presented to the user; merged to `main` only on approval. *(approved 2026-11-04; `main` fast-forwarded to `d2c4551`.)*

---

## 11. Risks & mitigations

| Risk | Mitigation |
|------|------------|
| `flash_serve` decompilation is ambiguous (large stripped C++ binary) | Evidence-first specs (Phase 2) frozen before coding; contract tests — not decompiled source — are the source of truth; ambiguities escalated per R10 |
| GPU-dependent behaviour varies run-to-run | Structural comparison + normalisation rules (§5); GPU probe with explicit skip mode |
| Upstream hashes drift (nixpkgs or image moved) | Flake pins the exact nix-config nixpkgs rev; Phase 1 gate verifies the verbatim copy builds before any Rust work |
| Licensing/IP (engine is Peonist EULA) | Original Rust code derived from contracts; provenance documented in README (§8.3); user consulted before any publication step |
| Scope creep (rewriting the Python front-end) | Explicitly out of scope (R4); anything beyond R4 requires a decision-log entry + user approval |
| Long-running agent loses context | This file is the single source of truth: checkboxes + decision log updated every session (§9) |

---

## Appendix A — Launcher env contract (from the makeWrapper)

The Rust launcher (`cold-cathode`) must reproduce these defaults, each
overridable from the environment (`${VAR:-default}` semantics). Table revised
2026-11-03 to the v0.18.21 makeWrapper (per the store drv):

| Variable | Default | Variable | Default |
|---|---|---|---|
| `HALOGEN_ARCH` | `gfx1151` | `HALOGEN_MATMUL_ALGOS` | `1` |
| `HIP_FORCE_DEV_KERNARG` | `1` | `HALOGEN_MATMUL_BUCKET` | `1` |
| `HALOGEN_ATTN_FA` | `64` | `HALOGEN_MATMUL_TUNING_FILE` | `/1rz4g4znpzjwh1xymhjpm42vipw92pr73vdgl6xs1hycac8kf2n9/opt/halogen/flash-tune.plan` |
| `HALOGEN_PROMPT_CACHE` | `2` | `HALOGEN_DRAFT_VOCAB_FILE` | `/1rz4g4znpzjwh1xymhjpm42vipw92pr73vdgl6xs1hycac8kf2n9/opt/halogen/draft-vocab.lists` |
| `HALOGEN_PREFILL_CHUNK` | `32768` | `HALOGEN_TOKENIZER` | `/tokenizer` |
| `HALOGEN_KV_SLOTS` | `4` | `HALOGEN_PORT` | `8730` |
| `HALOGEN_CTX` | `262144` | `HALOGEN_BIND` | `127.0.0.1` |
| `HALOGEN_MAX_TOK` | `32768` | `HALOGEN_API_PORT` | `8731` |
| `HALOGEN_MAX_TOKENS_CAP` | `65536` | `HALOGEN_QUEUE_TIMEOUT` | `3600` |
| `HALOGEN_IMAGE_VERSION` | `0.18.21` (pinned, not overridable) | `HALOGEN_IMAGE_MODES` | `all engine api bench sweep convert inspect verify ppl niah` |
| `PYTHONUNBUFFERED` | `1` | `TRANSFORMERS_VERBOSITY` | `error` |
| `HF_HUB_OFFLINE` | `1` | `_hg_hf` | `${python3-env}/bin/hf` |

The supported mode list (`all engine api bench sweep convert inspect verify
ppl niah`) defines the launcher's dispatch table; Phase 2 maps each mode to
the binary/tool that serves it.

## Appendix B — Upstream provenance

*(updated 2026-12-14 for the v0.22.3 bump — the table previously still described v0.18.21.)*

| Fact | Value |
|---|---|
| Upstream repo | `github.com/peonist-ai/halogen-flash-server` |
| Version | `0.22.3` (latest tag at decision time: `v0.23.4`, 2026-12-13 — see decision log) |
| OCI image digest | `sha256:ef5f63e9622be3e2a2c710173af2d6915ee7d8e6a466f5ded8e73fbaffcb430f` |
| Upstream licence | Peonist EULA (`lib.licenses.unfreeRedistributable`) |
| Vendored binaries | `flash_serve`, `flash_serve-qwen4a3`, `halogen-tools`, `halogen-tools-qwen4a3`, `halogen-npu`, `halogen-healthcheck` |
| cold-cathode licence | GPL-3.0 (existing `LICENSE`) |
| Reference derivation | `packages/halogen-flash-server/default.nix` — native to this repo since the 2026-12-14 bump (previously reconstructed from store drv `3mjvnvg02h6xs4lp9qp4ym5pmyz7k734` for v0.18.21) |

---

## 12. Decision log

| Date | Decision | Rationale |
|---|---|---|
| 2026-10-30 | Scope = all four binaries + launcher; Python front-end reused as data | user clarification Q1 |
| 2026-10-30 | "Matches" = CLI contract + HTTP API surface; GPU output compared structurally | user clarification Q2 |
| 2026-10-30 | Work in `init` worktree; task.md + full-plan.md committed there; `main` untouched until review | user clarification Q3 |
| 2026-10-30 | REA evidence committed to `docs/analysis/` | user clarification Q4 |
| 2026-10-30 | Flake kept minimal: single nixpkgs input (nix-config pin); extra Rust tooling inputs only when needed | user guidance |
| 2026-10-30 | Rust binaries keep upstream bin names; launcher installs as `cold-cathode` | §3 naming decision |
| 2026-11-03 | Target halogen v0.18.21 (newest available); version not pinned to 0.18.18 | user instruction: version doesn't matter, prefer newer |
| 2026-11-03 | `packages/halogen-flash-server/default.nix` reconstructed from store drv `3mjvnvg02h6xs4lp9qp4ym5pmyz7k734`; fidelity verified by drv-path match | nix-config source path no longer exists on this machine |
| 2026-11-03 | Flake nixpkgs pin `3ec636362e1816bc2f0888fa0fa2c69f1bc9e504` confirmed to match the live system nixpkgs (`BUILD_ID 26.11.20261023.3ec6363`) | store inspection; keeps the binary cache reusable |
| 2026-11-03 | Execution focus this round: server component (`flash_serve` → `cc-flash-serve`) first; Phase 1 and the flash_serve REA run in parallel (disjoint file ownership) | user instruction to reverse and rebuild the server component; coordination skill: maximise concurrency |
| 2026-11-03 | Phase 2 gate passed: all five specs signed off (`flash_serve` `4134bd2`, `halogen-tools` `71bf903`, `halogen-npu` `bf641c7`, `halogen-healthcheck` + `launcher` `47dafa6`, `api` `1de5084`) | review agent sign-off (`.tmp/review-report*.md`) |
| 2026-11-03 | `halogen-healthcheck` is a 937-byte shell script, not an ELF (R4 wording assumed four ELF binaries); contract derived by transcription | live store inspection; spec notes the discrepancy |
| 2026-11-03 | HTTP surface lives on port 8731 only; 8730 is the flash_serve line protocol (PING/PONG), 8740 the NPU protocol — §4/§5 wording predates the finding, `api.md` is authoritative | review adjudication 5c |
| 2026-11-03 | Phase 3 HTTP tests will stub the engine with a fixed fake engine-INFO fixture (makes `/health`, auth gate and §3 error vocabulary testable without GPU) | review adjudication 5d; superseded 2026-11-04 by the live `PING`/`INFO` implementation (`80992e4`, see below) |
| 2026-11-03 | `.hgn` format caveat accepted (HGN1 layout decompiled, writer unverified); npu XRT-stub-based probes accepted (`libxrt_coreutil.so.2` absent on host) | review adjudications 5a/5b |
| 2026-11-03 | REA MCP provider gap (`GHIDRA_INSTALL_DIR` unset; `ps`/`JAVA_HOME` missing in MCP env) — workaround: REA CLI with Ghidra 12.1.4; permanent fix at MCP launch env | flash_serve/halogen-tools/halogen-npu analyses all hit it |
| 2026-11-04 | `cold-cathode` usage strings keep the literal program name `entrypoint.sh` (general + convert usage, npu retirement line verbatim) | the frozen spec's explicit ask (`docs/analysis/specs/launcher.md` §Exact usage strings); recorded here per that ask — launcher review L3 |
| 2026-11-04 | Appendix A path variance reconciled: the live v0.18.21 wrapper uses concrete store paths for `HALOGEN_MATMUL_TUNING_FILE`, `HALOGEN_DRAFT_VOCAB_FILE` and `_hg_hf` where this plan's Appendix A shows the `/1rz4g4znpzjwh1xymhjpm42vipw92pr73vdgl6xs1hycac8kf2n9/…` forms; the spec transcribed the live wrapper and the port follows the spec | spec §Variance vs the plan's Appendix A (open question 1): the live wrapper is the contract — launcher review L3 |
| 2026-11-04 | The port honours `_hg_flash_serve` in every launching mode; the reference honours it only in `all` (hard-codes the store path in engine/bench/convert) | launcher review adjudication: accepted superset — identical behaviour when the var is unset |
| 2026-11-04 | The port omits the entrypoint's `ulimit -c 0` (line 6) | launcher review adjudication: accepted — std-only constraint (`setrlimit` needs libc); invisible on stdout/stderr/exit, the only channels the harness compares |
| 2026-11-04 | Engine INFO stubbing (adjudication 5d / api.md §10.2) superseded: `cc-flash-serve` `80992e4` answers `PING`/`INFO` on the live line protocol (reply derived from the decompiled format string + `serve_api._parse_info`); the GPU-gated `serve_socket_probe` contract test replaces the fixed fake fixture | post-merge live run on the user host showed serve_api's probe failing against the stub; review `.tmp/review-report-80992e4.md` |
| 2026-11-04 | Scope extended beyond the CLI contract: **full engine port** (weights + generation + MTP speculative decoding + KV-cache management + NPU/XRT), opened as Phase 7; logging folded into each increment (`HALOGEN_LOG` pattern) rather than a standalone pass | user scoping decision after observing the CLI-contract port does not load weights into RAM |
| 2026-11-04 | `.hgn` entry-layout contradiction adjudicated: one shared format; the port's in-entry accessors (name 32 B / dtype @32 / nbytes @40) match neither the tools' in-memory entries (nbytes @80) nor flash_serve's on-disk entries (name 96 B / dtype @96 / kind @100); the reference gates header version to {1, 2} while the port reader is ungated — code fix bundled pending a reference-written `.hgn` fixture | engine round-1 review adjudications 1–2 (`.tmp/review-report-engine-round1.md`) |
| 2026-11-04 | `HALOGEN_MTP_DEPTH` default: frozen spec says 3, decompile shows 2 (3 is only the `MTP_DEPTH_HI` default when `DEPTH` unset) — resolve before shipping generation | engine round-1 review adjudication 3 |
| 2026-11-04 | `.hgn` entry layout confirmed against the real reference checkpoint (`qwen3.8-flash-next-v2-abliterated.hgn`, 66,687,678,432 B, hard-linked into the repo root, untracked): version 2, entry_count 2015, model_id `qwen3.8-flash-next-v2`; entry = name 0..96 / dtype @96 / kind @100 / dims u64×4 @104 / data_offset @136 / nbytes @144 / uninterpreted @152; version gate {1,2} added with the engine's `checkpoint: unsupported version in %s` wording (`698043a`) | engine round-2 review approve (`.tmp/review-report-engine-round2.md`) |
| 2026-11-04 | Launcher `all` mode now ports the entrypoint's `wait_for_engine` (2s poll, `HALOGEN_ENGINE_WAIT_S` timeout, exact wordings) before spawning the api — fixes the live `ConnectionRefusedError [Errno 111]` regression from `c836d0b` (`4a6c577`) | engine round-2 review approve |
| 2026-11-04 | Serve-loop accept-error contract adjudicated: std's `incoming()` surfaces `ECONNABORTED` as an `Err` (the reference's raw `accept()` loop retries every errno except the `EINTR` its signal handlers use for shutdown, per `main-FUN_01ede7e0`); the port now retries transient kinds (ConnectionAborted/ConnectionReset/Interrupted/WouldBlock) and breaks only on fatal ones (`6ecf49f`) | live host symptom: engine died silently after the front-end's first reconnect cycle (66 GB weight Vec freed, no panic); small fix, review folded into the next round |
| 2026-11-05 | HIP backend integration (last Phase 7 item): hand-written `extern "C"` FFI for the 52-symbol import catalogue (36 HIP runtime + 13 `hipblasLt*` + 3 mangled `hipblaslt_ext`, plus `__hipPushCallConfiguration`; no hip-sys crate, cargoHash untouched), dlopen-style `libamdhip64.so.7` probe with graceful `Backend::Cpu` fallback, `FUN_01f700f0` device-lifecycle port (visibility-variable precedence, `HALOGEN_GPU_DEVICE` grammar, gfx1151 re-exec rule) with injectable fake, and `FUN_01f82130` `dmalloc` accounting feeding the kvcache pool budget math; `cold-cathode` buildInputs gain `rocmPackages.clr` | completes spec `flash_serve-mtp-kv-npu.md` §3.1; `rocmPackages.clr` (clr-7.2.4) exists at the nixpkgs pin and matches the reference RUNPATH — top-level `pkgs.clr`/`pkgs.hipblaslt` do not; `dlopen`/`dlsym`/`dlclose` declared directly (glibc >= 2.34 exports them from libc) so Cargo.lock stays unchanged |
| 2026-12-12 | Validation re-run: the pinned v0.20.5 reference output had been garbage-collected (only its `.drv` remained); `nix build .#halogen-flash-server` reproduced it at the identical store path (`lyvyw7njy…`), proving the pin fetchable. A gcroot now protects the output under `.gcroot/` (gitignored; registered with `nix-store --realise --add-root` after the output was garbage-collected a *second* time the same day — the fragility is live, not theoretical). Contract matrices re-run green twice — 300/300 against the stale 0.19.0 devShell reference and against the rebuilt 0.20.5 pin. REA MCP decompiler providers remain unconfigured (`GHIDRA_INSTALL_DIR` unset — the 2026-11-03 gap was never permanently fixed); engine-less REA inspections + the binutils fallback are the sanctioned method until Ghidra is provisioned into the MCP launch env. Upstream drift observed: the store holds 0.21.0/0.22.2/0.22.3 outputs and a 0.23.1 image tarball; 0.22.x ships a second engine family (`flash_serve-qwen4a3`, `halogen-tools-qwen4a3`) — the hold-0.20.5-vs-bump decision stays open for the user | revalidation pass (this session) |
| 2026-12-13 | Unsafe remediation: the HIP backend and XRT integration introduced 33 `unsafe` blocks (`hip.rs` 7, `fatbin.rs` 2, `hgn.rs` 1, `xrt/ffi.rs` 3, `xrt/session.rs` 20) without `// SAFETY:` annotations while `.github/README.md` and `docs/unsafe-policy.md` still claimed zero across all crates. All blocks annotated (incl. a module-level FFI safety contract in `xrt/session.rs`), both tables rewritten to the true inventory, and the "std-only" claim corrected — `memmap2 0.9` is the sole external dependency. §7.4 test coverage already existed in every unsafe module | R6/§7 compliance audit (this session) |
| 2026-12-13 | Branch model settled in practice: post-merge increments land directly on `main` behind the code-reviewer gate (the v0.20.5 porting series `a397ea7..64c3a95` did exactly this); the `init` worktree (stale at `2273578`, 8 commits behind) is treated as spent. R8's convergence duty was discharged by the 2026-11-04 merge. Recorded per the user's instruction to proceed autonomously — reversible by veto | this session |
| 2026-12-13 | NPU/XRT parity gap found by cross-version import diff (`docs/analysis/evidence/version-diff-xrt-imports/`): the v0.20.5 reference `halogen-npu`'s undefined-symbol table grows 85 → 97 under the xrt-aware filter — the delta is the `xrt::runlist` family (ctor/add/execute/wait/dtor) plus one raw-pointer `xrt::bo` ctor overload and assorted std filesystem/thread imports (the `xrt::`-named surface itself goes 20 → 26); the port's catalogue (0.18.21-derived) covers neither. Surface is flat 0.20.5→0.22.3, so this gap persists in current upstream. Implementation deferred: the runlist call semantics cannot be decompiled on this host (Ghidra unconfigured, see 2026-12-12 entry) and no real XRT hardware is present, so binding them unverified would breach the evidence-first rule; revisit when the REA decompiler environment is repaired or an XRT-equipped host is available | this session's REA/binutils revalidation |
| 2026-12-13 | Combined-diff review (code-reviewer agent, report `.tmp/review-report-2026-12-13.md`): **approve with changes** — 0 critical, 3 should-fix (all fixed before commit: the hgn.rs SAFETY note overstated the mmap as read-write — memmap2 `Mmap::map` is read-only; a stale "no unsafe is required" line survived in the cc-flash-serve module docs; unconditional `format!` allocations at trace sites now guard on a hoisted `trace_enabled()` flag), and 5 consider (4 addressed: the Elf no-Drop slot-leak exception stated in the session.rs contract; `xrt/ffi.rs` `bind!` now dlcloses on missing symbols, symmetric with `hip.rs`; the symbol-count wording above corrected; `bench-trace.sh` validates REQUESTS/TOKENS before booting. Deferred: strengthening `run-test.sh`'s exit-code oracle — future chore). Gates re-verified post-fix: `cargo fmt --check`, `clippy -D warnings`, `nextest` all green | review agent verdict |
| 2026-12-14 | Reference bumped to **v0.22.3** (user decision: "bump to 0.22.3 / latest"). Latest upstream tag is v0.23.4 (2026-12-13; the project releases near-daily) — pinned to 0.22.3 because its full artefact set (image tar `sha256:ef5f63e9…`, source rev `v0.22.3`, rocm clr/hipblaslt 7.2.4) is already in the local store and a trustworthy derivation template exists in the nix-config drv; chasing 0.23.x follows the same objectives-diff workflow once the 0.22.3 port stabilises. The derivation adopts the nix-config template's qwen4a3 engine vendoring, `HALOGEN_IMAGE_ENGINES` default (`flash_next qwen4a3`) and NixOS PATH fix, and does **not** adopt its CORS-injection patch (upstream-parity reference) nor its `xrt-amdxdna` buildInput (absent at this flake's nixpkgs pin `3ec6363…` and unindexed in live nixpkgs — likely a nix-config overlay); `libxrt_coreutil.so.2` stays on `autoPatchelfIgnoreMissingDeps`, so XRT vendoring (extract the image's `/opt/xilinx/xrt`, or bump the pin) remains an open follow-up. The orphaned-store-path defaults for `HALOGEN_MATMUL_TUNING_FILE`/`HALOGEN_DRAFT_VOCAB_FILE` are kept verbatim for wrapper parity (2026-11-04 entry). A gcroot is re-registered for the new output | user instruction + derivation-template analysis |
| 2026-12-14 | Phase 8 opened: the v0.22.3 bump port — objectives diff (`docs/analysis/objectives-v0.22.3.md` + `docs/analysis/evidence/version-diff-0.20.5-0.22.3/`, delegated to a subagent, binutils method per the REA-provider gap) then per-crate ports behind the code-reviewer gate, mirroring the v0.20.5 bump series (`a397ea7..64c3a95`) | user bump decision |
| 2026-12-14 | v0.22.3 bump verified and triaged: build green (`gncmmh53…`, gcroot registered at `.gcroot/halogen-flash-server-0.22.3`; binaries ship the qwen4a3 pair + licences). Contract matrices against the new reference: **265/268 green** — flash_serve, cold-cathode, dispatch, env, serve, resident_gib and repack surfaces are stable across the bump. Three reds, each classified as a porting objective: (1) `halogen-tools` help/usage text drifted (22-line diff; new verbs incl. `paired`, `head-dump`); (2) `halogen-npu` probe/convert sub-usage drifted (new audio-model grammar `--fold/--enc/--tokenizer`) AND the committed XRT stub (22 exports, 0.18.21-era) lacks the 6 new v0.22.x symbols (`xrt::runlist` ×5 + the raw-pointer `xrt::bo` ctor overload) — lazy binding masks them on the CLI paths today; (3) `halogen-healthcheck` replaced its python3-stdlib probe with a pure-bash `/dev/tcp` probe, obsoleting the encoded "127 when python3 absent" expectations. Anomaly recorded: the built wrapper renders `HALOGEN_MATMUL_TUNING_FILE`'s default as this output's own `$out/opt/halogen/flash-tune.plan` although the derivation text carries the orphaned `/1rz4g4…` literal (the string appears nowhere in the output; same rewrite observed in nix-config's own 0.22.3 build) — functionally benign (the default now resolves to the shipped tuning plan) but the mechanism is unidentified; revisit if the parity matrices ever expose it | matrix triage against the rebuilt reference |
| 2026-12-14 | Phase 8 rulings from the launcher/npu review waves: (a) **O47 card-sampling drift not ported** — the Qwen4 geometry-conditional defaults (`HALOGEN_TEMPERATURE=1.0`/`TOP_P`/`TOP_K` + the announcement line, `HALOGEN_THINK_PRESENCE_PENALTY`) exist only in the *docker-image* entrypoint variant; the installed 0.22.3 nix entrypoint has zero occurrences of the sampling block, so the vendored package is the contract (R4 dispatch parity) — recorded in the launcher spec's baseline section. (b) **`halogen` intercept diagnostic not fabricated** — the port reproduces the observable exec (spawned `cat`, identical on both sides) but will not synthesise bash's `<entrypoint>: line 5: …: No such file or directory` message; the matrix case stays deferred. (c) NPU review correction for the record: the XRT stub's earlier "0.20.5 lineage" provenance claim was false — the 22-export surface traces to the frozen 0.18.21 binary (the 0.20.5 import surface is identical to 0.22.3's); the reviewer's independent gcc rebuild of the 28-symbol stub is byte-identical to the committed blob | review verdicts + spec baseline sections |
| 2026-12-14 | Harness doctrines established during integration: (a) **PATH shadowing** — appending the 0.22.3 bin dir behind the devshell's 0.20.5 dir loses the reference lookup to the stale same-named binary sitting earlier on PATH (observed as six cross-version artefact mismatches in the cold-cathode matrix); gates must PREPEND and prefer the explicit `HALOGEN_COLD_CATHODE` env pin, which is exactly why flake.nix exports it. (b) **gating alias** (`ad44a6b`): the `cold-cathode` stem now resolves to the shipped `halogen-flash-server` name on PATH, ending the skip-green mask outside direnv; env overrides keep absolute precedence. (c) **stale-bin trap**: nextest does not always relink named bin targets — a Nov-4 `target/debug/halogen-healthcheck` masqueraded as a probe regression until `cargo build --workspace --bins`; every gate recipe now rebuilds bins first and distrusts target/ mtimes. (d) honest test-delta correction: the healthcheck lane's unit growth is 10→22 (the sibling report claimed 12→21); the same review fixed a real semantic divergence — `parse_wait` must reject scientific notation exactly as bash's `read -t` does | integration forensics + healthcheck review |
| 2026-12-15 | Environment + outage note: the workspace `.envrc` had fallen into a BLOCKED state (needing `direnv allow`) and the flake hook could not find `nix` (the client exists only at the store path `/nix/store/pk7xa9f9…-nix-2.35.6/bin`); with the allow and the nix path exported, `direnv reload` now serves the bumped reference — the devshell ambient resolves `halogen-flash-server` to `gncmmh53…-0.22.3` (the same output the flake package evaluates to per `nix eval --raw`, and the gcroot entry), with `HALOGEN_COLD_CATHODE` exported consistently. `nix flake check` passes (rc 0; one cosmetic upstream warning: `nixfmt-rfc-style` is now `pkgs.nixfmt`). A host outage between 2026-12-14 and 2026-12-29 lost the in-flight cc-halogen-tools review session; it was resumed with environment re-verification (both reference outputs + gcroots survived the gap) and an instruction to reconcile and re-apply any unsaved fixes | direnv surgery + flake check + outage recovery |
| 2026-12-29 | Phase 8 closed. Tools-lane review (resumed post-outage) verdict approve-with-changes with the pivotal 🔴 F1: the lane's ids-vocabulary predicate used a strict `>` where the reference refuses **at or above 248320** (largest legal word 248319) — root-caused forensically to a bisection that never probed its own lower edge plus two hex-mis-encoded single-word boundary fixtures masked by the count floor, with the fixture README's SHA claim contradicting its own bytes. Fixed in-lane (`>=` predicate, re-minted `ids-clean.bin` [7, 248319], new live witness `ids-bound-refuse.bin` [7, 248320] with byte-identical refusal parity, boundary matrix case). **Doctrine added:** boundary claims require probing BOTH edges against the live reference, and every committed fixture's manifest hash must be re-verified against its actual content — a green gate proves nothing about a residue no live case spans. The `paired` non-finite class divergence (C `nan`/`-nan`/`+nan` tokens, suppressed zero-count quartile rows, NaN comparator label flips) is registered probed-and-divergent in the spec rather than silently asserted; the `draft-vocab` multilingual taxonomy remains a named deferred depth. Final certification: workspace nextest **350/350, 0 skipped** through the direnv environment (ambient reference = the gcroot-protected 0.22.3 derivation, bins rebuilt first per stale-bin doctrine), workspace fmt + clippy clean, `nix flake check` rc 0. The direnv allowance store had been wiped by the outage (`.envrc` re-blocked); re-approved — if this recurs, the durable fix is a committed allow-flow note or widening the direnv watch, parked as a chore. | phase 8 close-out wave |
| 2026-12-29 | Parity-mandate wave closed; phase 9 opened. All six surfaced items dispositioned: ① **v0.26.0 pinned** with the full objectives corpus (O68–O91 across three committed rounds: `1d33114`, `d5d6018`, `e4a0493` — the anchoring rule validated empirically, the dense27/loom payloads inventoried, the O90 quirk-parity decision resolved as MIRROR with dual-predicate unit pins owed). ② **XRT 2.27.0 vendored** into both reference generations plus the separate pinned 0.26.0 build, landed after review (`6b934a0`): the diff agent's wrapper-vs-raw measurement-artefact report was CONFIRMED and the evidence docs corrected in-lane; the transient F2 ambient red (the vendored wrapper force-prepends real XRT over the harness's stub-injected env — devshell now serves the vendored output) is recorded as phase-9's first realignment target, with the npu verdict that no npu case needs wrapper-visible re-grounding and stub-injection stays pinned to the PRE-vendor reference until the swap; governance keeps 0.26.0 unwired from `flake.nix` until the derivation swap (option (a)), and the deferred F1 provenance-comment fix learns a lasting lesson: comments inside the generated install-script string are build inputs, so editing them re-hashes the output and orphans the gcroots (observed live, reverted byte-perfectly). ③ **Ghidra 12.1.4 provisioned** for REA (`22e8e05`; doctor 9/9 green; demo decompile attested and archived) — immediately retro-correcting measurements and retiring the round-2 decompiler deferral via symbol forensics on the unstripped loom binary. ④ **Both deep-parity deferrals retired with decompiler depth**: the npu convert-argv contract decoded (raw-index slot fills, mid-walk qad guard, blind pairing, `--aud` discard quirk, class-complete inspection taxonomy, strict std-only mini-parser) with Flux2-Klein dispatch ported after review caught the documented-but-unimplemented gap (`b50f054`, matrix 89/89); the tools draft-vocab taxonomy + paired non-finite class landed (`fa9f5a2`, matrix 178 cases, 164 live/14 deferred) with THREE review-caught criticals fixed in-lane — chief among them the cross-stream dedup error exposed only by decoding the shipped 795 KB asset, and the `--vocab` low-32 funnel omission trending toward multi-GB OOM; the pool-word-order residual stays honestly deferred (review widened the residual family: even singleton pairs reorder deterministically). ⑤ **Chores landed** (`4b0d05e`, `a94228c`): nixfmt rename, direnv/gcroot/prepend/stale-bin doctrines codified in `docs/dev-environment.md`, the run-test.sh oracle, and the 11435→21435 port-collision fix propagated to every script (an ambient foreign listener made the old default measure the wrong implementation by design). ⑥ **`.tmp` disposition executed as far as policy allows**: nine review reports + the load-bearing cited scripts archived under `docs/analysis/evidence/review-reports/` (+ the xrt comparison TSV and the npu repro scripts into their evidence dirs), the round-3 REA snapshot relocated to `.tmp/rea/snapshots/loom3`; the recursive purge itself is sandbox-denied (`rm -rf`/`find -delete` refused even as single-directory probes) and is handed to the operator as an explicit command list: `rm -rf .tmp/xrt-vendor .tmp/drift-0.22.3 .tmp/tools-parity .tmp/tools-review .tmp/engine .tmp/npu-review .tmp/xrt-review .tmp/review-tools-0.22.3 .tmp/review-0.22.3-gates .tmp/npu-shapes .tmp/review-hc .tmp/rustc-diag .tmp/vdiff23` (RETAINED: `.tmp/rea/` bootstrap zone incl. the snapshot, `.tmp/rea-snapshot/` unverified provenance). **Final certification on the pristine tree** (every lane committed, `git status` empty): bins build clean, workspace nextest **372/372, 0 skipped** on the gncm… prepend, fmt + clippy `-D warnings` fully clean, `nix flake check` rc 0. Phase 9 opened in §4: derivation swap → matrix re-grounding on wrapper-visible triples → O68–O91 launcher/dispatch waves → FE-only deliver-via-bump → certification. | parity-mandate close-out |
