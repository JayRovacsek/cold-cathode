# PROVENANCE -- version-diff-0.22.3-0.26.0

Generated 2026-12-29 (UTC ~06:00-07:00) by a cold-cathode analysis subagent.
Template: `version-diff-0.20.5-0.22.3/`. Method this round is SOURCE-LEVEL ONLY, sanctioned by
the task: raw GitHub API/tag enumeration + shallow git clones of the two tags in scratch
(`./.tmp/vdiff23/`, cleaned after assembly); plain `diff -u`; `grep`/`md5sum`/`wc`. NO binary
execution occurred (none exists at tag level anyway; and this host cannot run the shipped
generic-linux ELFs -- rc 127, same wall as the last round). Binutils/decompiler-tier checks are
reserved for ROUND 2 per `ROUND2-SLOTS.md`.

## Corpus provenance

| side | what | identity |
|------|------|----------|
| OLD repo | upstream git tag **v0.22.3** of `https://github.com/peonist-ai/halogen-flash-server` | commit `e0e3eb03c8792c65ae02dd144028d1345bd40ab3`; shallow clone |
| NEW repo | upstream git tag **v0.26.0** | commit `7eb2e888e2b37d4794cbee1e634999dd3ddca185`; ANNOTATED tag object `f58e6b2287d7493fcb1e4ddc439a93128b5c51e6`, tagger `wenis <wenis@users.noreply.github.com>`, stamped **2026-12-29T02:35:04Z**, UNSIGNED ("0.26.0") |

Key file identities (full md5):

  file                       v0.22.3                           v0.26.0
  -------------------------  ---------------------------------  ---------------------------------
  deploy/entrypoint.sh       40e388db8ea5ee469afc45500a00cdeb  9e4ad66e71c35476e573bc74be7a8583
  CHANGELOG.md               63e7517ad0fe1b49659e9dcd92f46566  a8e4a8a3631b75a43ab8f8b1fa756fdb
  website/release.json       6067bb96…(8-char in file-stats)    582409e953709b238a6b588ed52b14c6
  tools/bench-serving.py     a1239328ec5cf12afcd79eb7b34a4278  IDENTICAL
  tools/halogen-bench.py     819b7bd4c6b2d05cc422c6c52cd03a60  IDENTICAL
  tools/eval-prompts.json    bab74363251b3ce1658967326bac5f58  IDENTICAL

(The three IDENTICAL md5s also match the copies extracted from the 0.22.3 SHIPPED IMAGE in the
last round -- cross-release stability of the bench assets.)

## Tag resolution and the pin

Resolution path (all via api.github.com, anonymous):
  * `GET /repos/peonist-ai/halogen-flash-server/tags?per_page=30` -> newest-first listing topped
    by v0.26.0; `GET .../releases` -> EMPTY ([]): this project publishes tags only, no GitHub
    Releases objects, hence no published release notes/downloads beyond CHANGELOG.md + website/
    release.json. Digests/OCI labels therefore have no first-party publication channel here.
  * `GET .../git/ref/tags/v0.26.0` + `/git/tags/<obj>` for the stamp above; `git ls-remote`
    confirmed the same SHAs over the git wire before cloning.

PIN DECISION: target = v0.26.0 @ 7eb2e888. Movement watch: the tag was pushed HOURS before this
run began (02:35 UTC vs ~06:00 UTC run start, same calendar day). If upstream cuts v0.26.1+ while
phase 2 proceeds, DO NOT chase: this analysis stays pinned to 7eb2e888; re-pin only via a new
FULL round, recording the skip-range in that round's PROVENANCE. Intermediate tags v0.22.4 …
v0.23.13, v0.24.0-2, v0.25.0 exist and their narrative is preserved wholesale inside
changelog-0.22.4-to-0.26.0.md (the jump supersedes them individually -- single-bump doctrine).

Release date of record: release.json `release_date: "2026-12-28"` (one day ahead of the tag
stamp; treated as author-time vs push-time skew, not a conflict).

## The tag-vs-shipped-artifact asymmetry (carried forward, actively exploited)

The LAST round's NEW side was the SHIPPED IMAGE 0.22.3 (OCI revision label `e1a9453a7f11`),
whose entrypoint.sh differed from tag v0.22.3 by a packager env prelude AND by an entire
`model_sampling_defaults` hoist ABSENT from the tag (last-round evidence:
version-diff-0.20.5-0.22.3/entrypoint.diff line ~572). Verified this round against fresh clones:
grep for "card's settings" hits docs/CHANGELOG only at v0.22.3 tag; hits entrypoint only at
v0.26.0 tag. Our certified cc-launcher implemented NEITHER (no injection anywhere in crates/) --
consistent with the TAG reading, i.e. the port already treated tag-tree content as canonical for
launcher logic while treating shipped-python-as-data separately. CONSEQUENCE adopted here:
ROUND 2 must build BOTH sides FROM TAGS (sibling nix-wizard), eliminating the historic mixture;
any further image-content comparison becomes a labelled THIRD side. See
fe-source-status.txt cross-reference and the objectives doc KEY-UNKNOWN note 2.

## Coverage audit (mechanical, recorded)

diff -rq excluding .git yields 25 changed files + 1 addition; every one maps to a stored artefact
(tree-compare.txt placement map; audit pass found zero unbucketed paths beyond .git noise).
Entry point grew 2599 -> 2953 lines; unified diff 718 lines / +406 / -52 (file-stats.tsv).
Entrypoint HALOGEN_* identifier census: 130 -> 175 unique identifiers; the comm-delta lists
EXACTLY 45 NEW + 0 REMOVED (130+45=175, arithmetically closed -- the earlier draft note of
"+43" was a miscount; the authoritative list is env-delta-entrypoint.txt, recounted mechanically
by the generating script).

---

## ROUND 2 ADDENDUM (binary triangulation; appended 2026-12-29, later same day)

References (resolved at run time via readlink on the gcroot symlinks; paths never hardcoded in
committed configs):

| side | gcroot name | store output (observation-time) |
|------|-------------|----------------------------------|
| NEW pkg  | `.gcroot/halogen-flash-server-0.26.0-xrt-vendored` | /nix/store/y68wxk0358ivvxn34mi71g52jdl70bi7-halogen-flash-server-0.26.0 |
| OLD pkg  | `.gcroot/halogen-flash-server-0.22.3-xrt-vendored` | /nix/store/36y1vwsqv1vsys4svx0dmc2y4ka3mnlp-halogen-flash-server-0.22.3 |
| OLD hist | `.gcroot/halogen-flash-server-0.22.3` (pre-XRT original) | /nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3 |
| NEW image| `.gcroot/docker-image-halogen-flash-server-0.26.0` | OCI digest sha256:4f6363f2200d61eaf1dec68b557bcce3bd35e650fc071bbdb953a92efd03a530 (registry tag UNPREFIXED 0.26.0; v0.26.0 -> MANIFEST_UNKNOWN) |

Sidecar labelling adopted verbatim from the builder lane (xrt-vendor/PROVENANCE.md): engine ELFs
are IMAGE-ARTEFACT SIDEARS carried into the packages, not reproducible source builds. Independently
confirmed this round: even two nix builds OF THE SAME TAG differ in every patched ELF's bytes
(original-vs-rebuilt 0.22.3 table in package-tree-compare.txt) because autoPatchelf rewrites
interpreters/RPATHs -- therefore all parity claims in round 2 rest on CONTRACT evidence (tokens,
wordings, rc, sha of UNPATCHED data files), never on cross-build ELF hashes.

Methods added this round: binutils census (bins-info.txt: size/sha256/ELF class/interp/build-id/
nm-symtab/RUNPATH per file, both sides), guarded usage captures (help-*.txt with rc meta; engines
rc 2, tools/front-doors rc 0, healthcheck rc 1 silent on this host), strings token catalogues
(deviation: catalogues of four parity-relevant token classes instead of round-1 full string dumps;
reproduction command recorded in token-catalogs header), package-vs-tag entrypoint translation
audit (FAITHFUL -- entrypoint-translation-audit.txt), python module diffs narrowed to the three
CHANGED modules + new loom_native.py, and a 16-cell controlled reproduction retiring the builder
lane's claimed npu cross-version stderr delta as a measurement artifact (npu-repro.txt).

Decompilation tier: Ghidra 12.1.4 via REA 6.8.0 confirmed healthy (rea doctor); a bounded
`rea analyze` pass against bin/flash_serve-loom (the UNSTRIPPED engine, 51,713 symbols) was
attempted with snapshot output under .tmp/vdiff23/r2/; outcome recorded in ROUND2-SLOTS.md.
Engine-internal behaviour that requires a GPU/XRT device remains deferred (no such device on this
host -- the builder lane's own limit statement applies equally here).

Builder-lane integrity checks performed (all PASSED except the one harness asymmetry reported,
not fixed, per mission constraint): XRT trio sha256sum -c from the lib directory (3/3 OK,
xrt.version 2.27.0); halogen-npu.real byte-identity across generations; loom-build.txt hash
relation explained (patchelf rewrite; pristine hash 066be276… remains canonical for the
unpatched artefact); entrypoint translation faithfulness. The IMPACT-MATRICES cross-version
stderr-delta claim is superseded by npu-repro.txt.

---

## ROUND 3 ADDENDUM (loom-engine depth pass; appended 2026-12-29, later same day)

Ceiling solve: the round-2 REA provider_timeout (330 s Ghidra startup deadline) was addressed with
the provisioning doc's documented env alias REA_GHIDRA_STARTUP_TIMEOUT_MS=900000 and a CLEAN
retry (round 2's rejection was the session shell harness denying the command's `rm -rf` prefix —
a policy block, not a REA failure). The retry COMPLETED (rc=0): canonical envelope archived as
`loom-decompile/rea-analyze-envelope.json` (evidence_id ev_d6a3fece…bc1; Ghidra 12.1.4 binary
inventory — 39 segments, 76,771 defined strings, 39,519 procedures; persistent snapshot 59,821 B
under `.tmp/vdiff23/r3/rea-snapshot/loom3`, ephemeral-DB limitation noted by the provider: future
body-level queries re-import the artefact). The agenda did NOT depend on it — the mission's
symbols-first allowance carried everything: on the UNSTRIPPED target (51,713 nm symbols) the
nm/strings/objdump-xref method localised every round-3 question to a NAMED FUNCTION or VERBATIM
STRING (loom-decompile/method.txt holds the reproduction recipes; .rodata is identity-mapped in
this binary, so string file-offsets double as vaddrs).

Round-3 corpus (all under `loom-decompile/`): method.txt (ceiling mechanism + recipes),
symbol-map.txt (namespace histogram + port-relevant function groups + decompilation-necessity
verdict), string-xrefs.txt (four string->function localisations: HALOGEN_ENGINE_SOCK read in
`main`; logprobs refusal in `Engine::on_gen`; card-logits diagnostic in `lp_sink`;
preset-vs-card validation in `loom_serve_model_configuration_load`), diagnostics-corpus.txt
(engine-side operator messages, three tiers), endpoint-binding-table.txt (engine-embedded
kind->route fragments + per-package info-JSON field set), o90-predicate-truth-table.txt
(divergence domain enumeration + MIRROR recommendation).

Method deviation recorded: no Ghidra DECOMPILE body was required or archived this round (agenda
fully answered at symbol/string level; the snapshot path stays available for a future body-level
question). No cargo builds were run (evidence-only round, per constraint). Target-lock/store-lock
patience: all reads went through the gcroot symlinks with no nix invocations needed.


