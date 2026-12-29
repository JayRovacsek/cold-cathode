# Review reports archive — audit trail for the Phase 8 / parity-mandate waves

Copied out of the gitignored `.tmp/` scratch on 2026-12-29 when the consolidated
`.tmp` disposition (parity-mandate item 6) purged bulky per-lane intermediates.
These nine files are the complete review record for the v0.22.3 bump port and
the deep-parity waves; every finding, fix table and gate tally referenced by
the committed specs and ledger traces back to one of them.

| File | Lane | Verdict |
|---|---|---|
| `combined-diff-2026-12-13.md` | pre-bump combined diff | approve-with-changes (3 🟡 fixed) |
| `review-report-npu-0.22.3.md` | npu phase-8 re-base | approve (🔴0/🟡5 fixed) |
| `review-report-launcher-0.22.3.md` | launcher dispatch port | approve-with-changes (🔴1/🟡4 fixed) |
| `review-report-healthcheck-0.22.3.md` | healthcheck /dev/tcp re-base | approve (🔴0/🟡2 fixed) |
| `review-report-tools-0.22.3.md` | tools phase-8 re-base | approve-with-changes (🔴F1 fixed) |
| `npu-deep-parity.md` | npu convert-argv depth | approve-with-changes (🔴Flux2 gap fixed) |
| `tools-deep-parity.md` | tools vocab + paired depth | approve (🔴×3 fixed) |
| `xrt-vendoring.md` | XRT vendoring + 0.26.0 build | approve-with-changes (🔴0/🟡3; defect relay adjudicated) |
| `f2-attest.sh` | npu regeneration script cited by the convert-argv derivation recipe | — |

Preservation exceptions in `.tmp/` (documented so future purges respect them):
`.tmp/rea/` is the REA bootstrap zone (`env.sh` + the ghidra wiring — see
`docs/analysis/rea-provisioning.md`; the round-3 loom analysis snapshot was
relocated here on 2026-12-29 as `.tmp/rea/snapshots/loom3`, 59,821 bytes, for
phase-9 body-level escalation), and `.tmp/rea-snapshot/` is retained with
unverified provenance. Every other `.tmp/` tree is expendable: their
load-bearing condensations are committed under `docs/analysis/evidence/`.

**Purge status (2026-12-29):** all salvage, archiving and relocation is
complete; the recursive deletion itself is denied by the agent sandbox policy
(`rm -rf` and `find -delete` both refused, single-directory probes included),
so the sweep is operator-executed. The exact command list is recorded in the
phase-9 close-out decision-log entry in `full-plan.md` §12.
