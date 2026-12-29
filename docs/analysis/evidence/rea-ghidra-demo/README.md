# REA Ghidra demo evidence — NPU import-glue validation layer

Archived 2026-12-29 from `.tmp/rea/evidence/` (purge-exempt zone) so the
demonstration survives `.tmp` cleanup; see `docs/analysis/rea-provisioning.md`
for the full operational record.

- Target: `halogen-flash-server-0.22.3/bin/halogen-npu`
  (ELF x86-64 PIE, stripped; sha256 `98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f`)
- Engine: Ghidra 12.1.4 (REA verified release), analysed via
  `rea analyze` + `rea function --evidence_output`; analysis census 4,733
  procedures / 2,367 strings.
- `fun-00170720.canonical.json` — the canonical attestation record for
  `FUN_00170720`, the NPU import-glue validation layer (two row-descriptor
  reads, stride/divisibility dimensionality checks, radix-16 `strtoul`
  dispatch; 22 basic blocks; ~3.5 k chars of pseudocode with string↔code
  cross-links). Traced from the `"halogen-npu: %s\n"` logger (75 xrefs).
- `doctor-after.json` — `rea doctor --provider ghidra` post-provisioning:
  `healthy: true`, 9/9 checks green (version 12.1.4, headless
  `analyzeHeadless`, native `decompile`, JDK 21.0.12.1).

Regeneration: `source .tmp/rea/env.sh` (exports `GHIDRA_INSTALL_DIR` via the
`.gcroot/ghidra` symlink, `JAVA_HOME`, and procps `ps`), then re-run the
analyze/function verbs against the target; do NOT run bare `rea setup` (it
would rewrite the home-manager-managed config symlink).
