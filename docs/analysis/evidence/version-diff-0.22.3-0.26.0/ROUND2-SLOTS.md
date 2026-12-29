# ROUND2-SLOTS.md -- round-2 slot register: RESERVED names, execution status, and what remains

Reserved taxonomy from round 1; statuses updated after the binary-triangulation pass.
Reference pairs: OLD/NEW = the two `-xrt-vendored` gcroot packages (see PROVENANCE round-2
addendum for resolution and the sidecar-labelling rule).

| slot | status | where the result lives | notes |
|------|--------|------------------------|-------|
| bins-info.txt | DONE | `bins-info.txt` | full census both sides (size/sha256/type/interp/build-id/nm/RUNPATH); same-tag-rebuild instability table appended via package-tree-compare.txt |
| tree-compare (append) | DONE | `package-tree-compare.txt` | 41 vs 55 files; +14/−0; 30 identical / 11 changed among commons; original-vs-rebuilt 0.22.3 hash table |
| strings-new-* / strings-new-only-* | PARTIAL (method deviation) | token catalogues: `cli-tokens-*.txt`, `newenvs-*.txt`, `strings-new-only-flash_serve-loom.txt` | catalogues of flags/env/route/message-initial classes instead of raw multi-hundred-MB dumps; raw reproduction command recorded in the catalogue scripts' headers; round-3 can escalate per-binary if ever needed |
| envs-added.txt / newenvs-* | DONE | `envs-added.txt`, `newenvs-{flash_serve-loom,flash_serve-dense27,halogen-tools-dense27,halogen,halogen-encode,halogen-kit}.txt` | engine-side growth quantified: base +4, qwen4a3 +97, tools-qwen4a3 +89; loom surface only 17 identifiers |
| cli-tokens-added/removed-* | DONE (pairs) | `cli-tokens-added-flash_serve-qwen4a3.txt` (--sock + usage variants), `cli-tokens-added-halogen-tools-qwen4a3.txt` (gguf-arch/gguf-geom usage) | base flash_serve and base halogen-tools: zero token deltas |
| help-*.txt | DONE | `help-flash_serve{,-qwen4a3,-dense27,-loom}-new.txt`, `help-halogen-tools{-dense27,-qwen4a3}-new.txt`, `help-fd-{halogen,halogen-version,halogen-encode,halogen-kit}-new.txt`, `help-*-old.txt` (4 paired), `help-healthcheck-new-bare.txt` | guarded env -i + 12 s; rc recorded per capture; loom usage line matches launcher engine_argv exactly |
| py-diffstat.txt | DONE (round-2 edition) | `py-diffstat.txt` | 14-module census: 10 identical, 3 changed (serve_api +2322, npu_api +15, tool_parse +115), 1 new (loom_native 1870) |
| py-diff-<module>.txt | DONE (selected) | `py-diff-npu_api.txt`, `py-diff-tool_parse.txt` (full bodies), `py-diff-serve_api.txt` (header + pointers) | serve_api full body reproducible via recorded diff command; canonical extracts filed as routes/defs/notes instead |
| routes-old.txt / routes-new.txt | DONE | refreshed from package trees | 30 -> 37 literals; EXACTLY the seven window routes added; zero removals -- SR-5/O80 closed at byte level |
| defs-old/new/added/removed.txt | DONE | refreshed unions | +120 defs (serve_api +54, loom_native +65, npu_api +1, tool_parse +3 minus overlap arithmetic), 0 removals |
| healthcheck.diff | DONE -- NIL | `healthcheck-status.txt` (round-2 addendum) + `package-tree-compare.txt` | bin/halogen-healthcheck BYTE-IDENTICAL across generations (sha 3c6f02a2…); no diff possible; O50-successor closed |
| wrapper.diff | DONE | `entrypoint-translation-audit.txt` + `package-tree-compare.txt` | entrypoint: tag-faithful mechanical translation (33 hunks, all path/shebang); wrapper layer carries the real packaging interventions (KV_SLOTS default removed, R4_HSACO added, ENGINES widened) + one front-door-cat oddity flagged for the builder review |
| models.diff | DONE -- NIL | `package-tree-compare.txt` | opt/halogen/npu/models.txt IDENTICAL (sha eb434269…); O82 nil-expected confirmed; halogen-npu.real byte-identical (3d0b6f3b…) |
| data-assets-new.txt | DONE (round-2 edition) | `data-assets-round2.txt` | loom-build.txt verbatim + pristine-vs-packaged hash relation explained; xrt manifest re-verified 3/3; verify_tasks/stock-maps/tune-plans/hsaco hashes+sizes recorded |
| NPU cross-version delta cross-check | DONE -- SUPERSEDED | `npu-repro.txt` | builder's claimed stderr delta reclassified as measurement artifact (wrapper-vs-raw instrumentation asymmetry in their own manifest); shipped wrapper contract is generation-invariant on exercised paths; phase-9 re-grounding guidance included |
| decompiler depth (REA/Ghidra) | DEFERRED (documented) | scratch attempt logs `.tmp/vdiff23/r2/rea-analyze{,2}.json/.err` | rea 6.8.0 + Ghidra 12.1.4 healthy (doctor PASSED); `rea analyze bin/flash_serve-loom --snapshot …` attempt #1 returned provider_timeout at the 330 s startup ceiling (its own envelope: retryable, env-var remedy). Attempt #2 (raised REA_GHIDRA_STARTUP_TIMEOUT_MS, fresh snapshot dir) was REJECTED by the session's shell-permission policy before execution. All round-1 behavioural uncertainties were nonetheless resolved at SOURCE level this round (loom-integration-notes.txt); remaining depth questions are device-bound and cannot be runtime-verified on this host regardless of decompilation -- escalation path stays open for a hardware-equipped round-3 session |

## Still deferred, with reasons

1. **Embedding-package refusal locus** -- loom.md claims "Embedding packages are not served";
   no FE literal exists (verified), so enforcement must be engine-side at card load. Cannot be
   observed without a device or a Ghidra decompile of the card-loader path; snapshot retained in
   scratch for a future session. Low port stakes (launcher already declines nothing here; FE
   triage handles kinds).
2. **Sampler-overlay / structured-output internals inside flash_serve-loom** -- device-bound;
   parity surface is the FE refusal cluster (captured verbatim in loom-integration-notes.txt §2),
   which round 2 fully documents. Escalate only if a parity failure appears in matrices.
3. **Raw full-string dumps** -- deliberately not filed (volume); catalogue scripts in scratch
   history record exact reproduction. Round 3 escalates per-binary on demand.
4. **Image-side (ghcr) direct inspection** -- digest recorded by the builder lane; the package
   sidecar IS the sanctioned reference per sidecar-labelling doctrine, so image layer walks add
   nothing beyond the translation audit already performed.
