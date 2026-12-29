# REA decompiler provisioning (Ghidra) — operational record

**Date:** 2026-12-29 · **Author:** Nix-Wizard subagent session · **Status:** ACTIVE, verified end-to-end

This document records how the REA reverse-engineering MCP environment was repaired so that
deep decompilation works for cold-cathode targets, ending the period in which the project ran
binutils-only (`readelf`/`objdump`/`strings`/`nm`).

---

## 1. Problem

REA (`rea-agents` 6.8.0, Node.js distribution, registered as the `rea` MCP server in
`~/.config/opencode/opencode.json`) found **no decompiler provider** on this host. Its doctor
reported every analysis engine missing:

| Engine  | Doctor classification      | Contract discovered from REA source |
|---------|----------------------------|-------------------------------------|
| Ghidra  | `missing_analysis_engine`  | `GHIDRA_INSTALL_DIR` (absolute) must point at an extracted **12.1.x** release root; optional `JAVA_HOME`; a **64-bit full JDK ≥ 21**; a procps-compatible `ps` on `PATH` |
| Hopper  | `missing_analysis_engine`  | Commercial, macOS-oriented; `HOPPER_LAUNCHER_PATH` or `rea setup --install-hopper` |
| IDA     | `missing_analysis_engine`  | Proprietary; `REA_IDA_MCP_CONFIG` registration JSON |
| jadx    | `missing_analysis_engine`  | Caller-supplied `jadx-headless-mcp` 0.7.1 JAR via `REA_JADX_MCP_JAR` |
| Kuna    | `missing_analysis_engine`  | Caller-supiled `kuna` 1.833 executable via `REA_KUNA_COMMAND` |

REA's own docs state it *"never installs, downloads or updates"* any of these engines — the
host environment is contractually responsible for supplying them (BYO model).

Baseline evidence: `.tmp/rea/doctor-before-regenerated.json` (audit-wide and `--provider
ghidra` scope, pre-provisioning). Headline row: `ghidra: false — "GHIDRA_INSTALL_DIR is not
set"`, `healthy: false`.

## 2. Why not a Nix/home-manager config edit

The sanctioned declarative surfaces were investigated and found unusable **from inside this
sandbox**:

- `~/.config/opencode/opencode.json` (and the REA registration itself) is a **symlink into the
  immutable Nix store** (`/nix/store/zn31ly…-home-manager-files/…`), owned by root,
  read-only. The `mcp.rea` entry therefore cannot carry an `environment` block without
  rebuilding home-manager — and editing it on disk violates the extension-vetting policy
  (HM-managed files are overwritten on activation).
- The **generating source repository is absent from this host**: no flake/checkout exists under
  `~/dev` (only `cold-cathode`), `/etc/nixos/configuration.nix` is unmodified installer
  boilerplate for a different hostname (`nixos`, not the running `missingno`), and the
  home-manager generation `.drv`s have been garbage-collected (consistent with the known host
  outage that also wiped the direnv allowance store). There is literally nothing to edit.
- OpenCode runs as `opencode --standalone --auto` **inside a bubblewrap sandbox** with a fixed
  nine-variable environment, so no shell rc file feeds the MCP server's environment either.

**Conclusion:** the correct, reversible, in-scope provisioning is a *user-environment* supply of
Ghidra (exactly REA's BYO contract), pinned through the repository's own locked nixpkgs input,
plus a bootstrap script that re-derives everything at runtime. No tracked file in any repository
is modified; nothing touches `packages/`, `crates/`, `scripts/`, `tests/`, `flake.nix`, or
sibling-owned docs.

## 3. What was provisioned (vetted)

Per the `extension-vetting` skill:

- **Source:** official NSA Ghidra release `12.1.4` (build `20260921`), fetched by nixpkgs via
  fixed-output `fetchzip` from
  `https://github.com/NationalSecurityAgency/ghidra/releases/download/Ghidra_12.1.4_build/ghidra_12.1.4_PUBLIC_20260921.zip`
  with content hash `sha256-ZD4Vs1i7BMvrneAbAiOc7F9iBj64Rbom+PaVO//TzK8=`. Public,
  well-maintained upstream, Apache-2.0 as declared by nixpkgs (`lib.licenses.asl20`).
- **Pin:** resolved through `cold-cathode/flake.lock` → `inputs.nixpkgs`
  (`pkgs/tools/security/ghidra/default.nix`, `version = "12.1.4"`). No new input, no overlay,
  no floating reference. This is *also* the exact release REA 6.8.0 marks **verified**
  (`SUPPORTED_GHIDRA_VERSION = "12.1.4"` in `dist/ghidra/GhidraReleasePolicy.js`; other 12.1.x
  builds are accepted with a limitation notice).
- **Runtime dependencies travelling in the same pinned closure:** `openjdk` **21.0.12.1+1**
  (satisfies REA's "64-bit full JDK 21 or newer" probe) and `pam`/`gcc-16.2.0-lib` natives for
  the bundled `decompile` tool.

### Build / protect commands (reproducible)

```sh
export PATH=/nix/store/pk7xa9f9jdjlhivyx6pldkczyxvrd8sw-nix-2.35.6/bin:$PATH
cd /home/jay/dev/personal/cold-cathode

# Build from the LOCKED nixpkgs of this very flake (evaluation-time fetch; no new inputs):
nix build --impure --out-link .tmp/rea/ghidra-result \
  --expr '(builtins.getFlake "/home/jay/dev/personal/cold-cathode").inputs.nixpkgs.legacyPackages.x86_64-linux.ghidra'

# GC-protect (both .tmp/ and .gcroot/ are gitignored, lines 1 and 7 of .gitignore):
nix-store --realise --add-root .gcroot/ghidra \
  "$(readlink -f .tmp/rea/ghidra-result)"
```

The whole build arrived from `cache.nixos.org` (no compile), producing
`/nix/store/zrm6pf6yyl1il5mp0bjkgp9i8c47b907-ghidra-12.1.4` plus the JDK
`/nix/store/56mv72maqaj8j241d98fjcvwswaipfay-openjdk-21.0.12.1+1` (both survive GC via the
gcroot closure). **Nothing was mutated globally**; only these two new gcroot/script artefacts
were created (see §7 for the full change list).

### Install-layout fact (needed by any future repair)

REA joins its probes onto the install root:

- `<GHIDRA_INSTALL_DIR>/Ghidra/application.properties` → must contain `application.version=12.1.4`
- `<GHIDRA_INSTALL_DIR>/support/analyzeHeadless` → must be executable
- `<GHIDRA_INSTALL_DIR>/Ghidra/Features/Decompiler/os/linux_x86_64/decompile` → native, arch-checked
- Java: plain `java` on `PATH`, or absolute `JAVA_HOME` whose `bin/java` is a 64-bit full JDK ≥ 21
  (REA's own `registrationEnvironment` normalises `JAVA_HOME` to `<jdk>/lib/openjdk` — replicate that)

For the nixpkgs package the correct root is **`$out/lib/ghidra`** (the derivation copies the
unpacked release there; `$out/bin/ghidra{,-analyzeHeadless}` are symlinks into it).

## 4. Doctor — before / after

**Before** (`.tmp/rea/doctor-before-regenerated.json`, provider scope):

```json
{"ghidra": {"ok": false, "classification": "missing_analysis_engine",
            "detail": "GHIDRA_INSTALL_DIR is not set", ...}}, "healthy": false
```

**After** (`.tmp/rea/doctor-after.json`, `rea doctor --provider ghidra`, with
`GHIDRA_INSTALL_DIR=<ghidra>/lib/ghidra` and `JAVA_HOME=<jdk>/lib/openjdk`):

```text
healthy: true — 9/9 scope checks green
  ghidra                 OK  /nix/store/zrm6pf6yyl1il5mp0bjkgp9i8c47b907-ghidra-12.1.4/lib/ghidra
  ghidra-platform        OK  linux
  ghidra-architecture    OK  x64
  ghidra-installation    OK  …/lib/ghidra/Ghidra/application.properties
  ghidra-version         OK  12.1.4            ← REA's verified release
  ghidra-headless        OK  …/support/analyzeHeadless
  ghidra-native_decompiler OK  decompile reports elf x86_64, matches linux/x64
  ghidra-java            OK  21.0.12.1; 64-bit; JDK; accepted
```

Audit-wide afterwards (`.tmp/rea/doctor-final.json`): `availableProviders: ["ghidra"]`; remaining
red items are the four absent-by-design engines (§1) plus two **advisory** drift notes —
`skill:identity` (installed REA skill identity missing) and `registration:opencode` (points at
the HM-managed `opencode.json`). Do **not** fix those by running bare `rea setup`: it would try
to rewrite the home-manager-owned symlink (§2). They do not affect decompilation.

### Self-contained bootstrap (final verified state)

`.tmp/rea/env.sh` re-derives everything at runtime (no hardcoded store hashes — per the
offline-first policy): it resolves the gcroot symlink, recovers the JDK path from Ghidra's own
wrapped `support/launch.sh`, and adds a procps `ps` directory when the shell lacks one. A single
`source .tmp/rea/env.sh` now yields **`healthy: true`, all 9 checks green** (tested in a clean
shell). This directory is exempt from sibling `.tmp` purges, so the bootstrap survives.

## 5. Demo decompilation — real target, real pseudocode

Pipeline exercised on a production artefact from this project
(`halogen-flash-server-0.22.3`, gcroot-protected by a sibling agent):

```text
Target:  /nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
Subject:  ELF 64-bit PIE x86-64, stripped, sha256 98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f
```

1. `rea analyze … --provider ghidra` → imported and auto-analysed by **Ghidra 12.1.4**:
   4,733 procedures, 2,367 strings, 36 segments, evidence `ev_8328244e…`
   (`.tmp/rea/analyze-halogen-npu.json`).
2. `rea search --kind strings --pattern 'halogen|checkpoint|…'` → the `HALOGEN_NPU_*`
   configuration/glue surface (`.tmp/rea/search-strings.json`, 420 hits).
3. `rea xrefs` on `"halogen-npu: %s\n"` (the central logger, 75 references) → call-site
   clustering identified `FUN_00170720` as the hottest apparent owner.
4. `rea function … FUN_00170720 --evidence_output …` → **real decompilation**, evidence
   `ev_7fe7cb6a5fa9b96de1019961bd4304044d5037587da331dea42ff1950959a0ec`, canonically
   attested by `rea evidence-export` to `.tmp/rea/evidence/fun-00170720.canonical.json`
   (326,518 bytes, 1 record, provider `ghidra 12.1.4`; raw bundle beside it).

**Findings for `FUN_00170720` (0x170720)** — the NPU *import glue* validation layer, exactly
the "small and informative" slice requested:

- Signature recovered: `undefined8 FUN_00170720(undefined8, undefined8, undefined8*, undefined8*, undefined8*, int)`;
  22 basic blocks, 3,462 chars of pseudocode, 6,961 chars of assembly.
- Reads **two row descriptors** via a helper (`FUN_0015e8d0`), error-string
  `"cannot read the rows or fnorm"`, then enforces dimensional consistency —
  `"sizes do not match H…"` — with a divisibility/stride check
  (`lVar4 * 4 - __n_00 == 0`, `__n % __n_00 == 0`) before any copy.
- Parses a radix-16 count with `__isoc23_strtoul`, computes element counts, and dispatches
  through resolved `<EXTERNAL>::memcpy` thunks (callee list carries thunk targets and byte
  ranges per body).
- Referenced strings (with exact source offsets) are cross-linked in the Evidence record —
  string → code binding that binutils-only analysis could never produce.

Larger targets (`flash_serve`, 116 MiB; `halogen-tools`, 116 MiB; the two `-qwen4a3`
variants) import through the same provider; expect minutes-scale first analysis, then cached
snapshots.

**Session closing note:** REA's CLI has no `close-binary` verb — each invocation owns its
bridge lifecycle and REA requests session closure on cancellation/timeouts internally. The MCP
parity verbs (`open_binary` … `close_binary`) belong to the *live MCP server process*, whose
environment predates this repair; see §6 for making them work in-session.

## 6. Operating manual (for future sessions)

### Using the decompiler

```sh
source /home/jay/dev/personal/cold-cathode/.tmp/rea/env.sh   # exports GHIDRA_INSTALL_DIR, JAVA_HOME, PATH bits
rea doctor --provider ghidra          # expect healthy: true, 9/9
rea analyze <elf> --provider ghidra --format json
rea search <elf> --kind procedures --pattern 'FUN_' --mode regex
rea xrefs <elf> --address 0x…
rea function <elf> FUN_XXXXXXXX --evidence_output <pre-existing-dir>   # dir must exist; never overwrites
```

Notes learned the hard way (recorded so nobody repeats them):

- `rea function` wants a **procedure start address or observed name** — a mid-body xref address
  is rejected (`No procedure exists at the requested address`). Names are Ghidra-auto `FUN_%08x`
  for stripped internals; get them from `rea search --kind procedures`.
- `--evidence_output` requires the **directory to already exist**.
- The sandbox's bare shell lacks `ps`; REA's child-ownership inspector needs procps on `PATH`
  *before it will launch any check* (`spawn ps ENOENT`). `env.sh` handles this.
- The `nix` client is likewise not on the default sandbox `PATH`; use
  `/nix/store/pk7xa9f9jdjlhivyx6pldkczyxvrd8sw-nix-2.35.6/bin` (re-derive if it rotates).
- Nix builds serialise on store locks — a sibling busy-building will make ours wait; just retry.
- If decompilation of a giant target ever hits a wall, tune at runtime via MCP
  `update_analysis_settings`: `ghidra.startup_timeout_ms` (default 330 000, max 2 147 483 647)
  and `ghidra.decompile_timeout_seconds` (default unset = unbounded). Env aliases exist
  (`REA_GHIDRA_STARTUP_TIMEOUT_MS`, …), plus optional `REA_GHIDRA_LANGUAGE_ID`,
  `REA_GHIDRA_COMPILER_SPEC_ID`, `REA_GHIDRA_SEED_FILE`, `REA_GHIDRA_DISABLED_ANALYZERS`.

### Making the *live MCP server* (in-session `tools.rea.*`) see Ghidra

The registered MCP command is the absolute store path
`/nix/store/n7v8ykgw081y9xs9mi0bwmwnm6a6zinn-rea-agents-6.8.0/bin/rea mcp` and OpenCode passes
its own (bubblewrap-fixed) environment to it. To light up MCP-side decompilation, relaunch
OpenCode from a shell that has sourced `env.sh`:

```sh
source /home/jay/dev/personal/cold-cathode/.tmp/rea/env.sh
exec opencode …            # whatever launcher starts the --standalone/--auto instance
```

Until then, every `rea` capability remains fully available through the CLI above — identical
`dist/` code paths, verified working today.

### Direnv / host-outage recovery

The project `.envrc` is deliberately minimal (`use flake`) and was **left untouched**. If a host
outage wipes the direnv allowance store again: `direnv allow` inside the repo (or reload the
devShell activation the user normally runs). The REA bootstrap is independent of direnv —
`env.sh` reads only the gcroot symlink, which lives in gitignored `.gcroot/` and is preserved.

If the ghidra gcroot is ever lost: re-run the two commands in §3 (cached, seconds), then
re-`source env.sh`.

## 7. Change list (complete, surgical)

| Path | Kind | Notes |
|------|------|-------|
| `docs/analysis/rea-provisioning.md` | **created** (this file) | Sole tracked-file addition; owned exclusively by this task |
| `.gcroot/ghidra` | created (symlink → store path, gitignored) | GC protection for ghidra + its JDK closure |
| `.tmp/rea/env.sh` | created (gitignored, purge-exempt) | Self-contained bootstrap |
| `.tmp/rea/{doctor-*,analyze-*,search-*,x-*,function-demo.json, evidence/…}` | created (gitignored) | Diagnostic + decompilation Evidence artefacts cited above |
| `.tmp/rea/{step1.sh,scan.sh,scan2.sh,build.log,ghidra-result}` | created (gitignored) | Build/analysis scratch |
| **nothing else** | — | No home-manager, opencode.json, flake, packages/, crates/, scripts/, tests/, full-plan.md or sibling-doc edits |

## 8. Still missing (explicitly)

- **Hopper, IDA Pro, jadx, Kuna** remain absent. They are commercial/proprietary or
  caller-supplied-JAR engines REA refuses to self-install; nothing in cold-cathode needs them —
  every target analysed so far is x86-64 ELF, which Ghidra covers completely (decompilation,
  xrefs, string binding, native API reconstruction).
- The two advisory doctor items (`skill:identity`, `registration:opencode`) are HM-registration
  cosmetics; resolving them properly belongs to whoever owns the (currently absent) home-manager
  source repository — flagged, not hacked around.