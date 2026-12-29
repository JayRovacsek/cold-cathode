# ROUND2-SLOTS.md -- binary-level checks deferred to round 2 (built references)

Round 1 method sanction: source-level analysis only; no GPU, no runnable reference binaries on
this host (generic-linux dynamic ELFs rc 127 on NixOS -- same wall the last round hit). A
sibling nix-wizard is concurrently building BOTH sides:
  * the XRT-vendored 0.22.3 package (reproducing the certified baseline from a tag-consistent
    build rather than the historic shipped image), and
  * the package built from the pinned tag v0.26.0 (commit 7eb2e888).
Store paths will be relayed; the checks below then slot into THIS directory under the preserved
0.20.5->0.22.3 file taxonomy (names deliberately unchanged so tooling/report links keep working).

## Slot table

  planned file                              check                                        consumes
  ---------------------------------------  ------------------------------------------  -------------------------
  bins-info.txt                             per-binary size/sha256/note survey, BOTH sides engine family
                                                                                       inventory; esp. presence+shape of
                                                                                       flash_serve-loom, and whether the nix
                                                                                       package vendors dense27 now (O41 closure)
  strings-new-flash_serve[-*].txt,           CLI/env/route string deltas per engine; refusal strings
    strings-new-only-*.txt                    parity spot-checks against refusal-wordings-0.26.0.txt CATEGORY A
                                                                                       (esp. the GGUF arch/geom gate and drafter
                                                                                       gates surfacing inside engine binaries)
  newenvs-*.txt, envs-added.txt,             engine-side env growth beyond launcher-visible set;
    envs-removed.txt                          classifier: numeric/tuning internals stay OUT of port scope
  cli-tokens-added-*.txt,                    front-door/tool surface growth (verify --measure ht5 fix,
    cli-tokens-removed-*.txt                  quant/calibrate verbs, any loom-awareness in halogen CLI)
  help-*.txt/.diff                           guarded --help invocations where they run (static/linkable
                                                                                       ones only; rc recorded, no retries --
                                                                                       last-round discipline)
  py-diffstat.txt + py-diff-<module>.txt     BYTE diff of the shipped thirteen-module tools set;
                                              routes-*.txt / defs-*.txt regeneration from serve_api.py;
                                              confirm the six window routes + /slots,/metrics,/health
                                              field changes hypothesised in fe-source-status.txt
  healthcheck.diff                           bin/halogen-healthcheck 0.22.3-built vs 0.26.0-built byte/text
                                              diff; expect shebang/portability-only churn given zero
                                              in-window semantic claims FOUND at source level
                                              (healthcheck-status.txt items 1-7 are the assertions to re-test)
  wrapper.diff                               nix wrapper 0.22.3 vs 0.26.0 (exports, IMAGE_ENGINES list,
                                              PATH lines, python env version)
  wrapper-image-env-0.26.0.txt,              IF a ghcr pull succeeds with credentials: image Env/Labels
    wrapper-image-labels-0.26.0.txt            capture + manifest DIGEST (fills the wrapper-status gap);
                                              skip gracefully with "AUTH-REQUIRED" note otherwise
  models.diff                                halogen-npu models.txt record deltas (expect none: window
                                              changelog silent on NPU model list)
  data-assets-new.txt                        opt/halogen tree walk diff: tune-plan hashes, verify_tasks.json
                                              regeneration check (data-assets-manifest-delta items 4-5),
                                              xrt record freshness (item 6)
  tree-compare.txt (append)                  built-package layout compare appended BELOW the tag-level
                                              compare; mark clearly as SECONDARY SIDE

## Standing disciplines inherited from the last round

  * Strip-nm expectation: engine ELFs stripped, no GNU build-id note -- sha256+size is the
    identity record (do not hunt symbols beyond binutils).
  * Guarded invocations: timeouts, no hang-retries, rc recorded per binary.
  * Decompile tier: Ghidra/REA provisioning lands SOON (sibling task); objectives needing
    symbol-level depth are marked deferred-to-rea in the objectives doc rather than squeezed
    through strings here.
  * Anchoring rule (NEW, learned this round): both sides come from BUILDS OF THE TWO TAGS;
    do NOT resurrect the shipped-image asymmetry (historic 0.22.3 image entrypoint != tag).
    If image-vs-package divergences matter, compare image content as a THIRD side, labelled.
