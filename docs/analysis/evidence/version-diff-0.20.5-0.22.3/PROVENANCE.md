# PROVENANCE — version-diff-0.20.5-0.22.3

Generated 2026-12-14 (UTC ~07:30–09:00) by a cold-cathode analysis subagent.
Method mirrors `version-diff-0.18.21-0.20.5/`: binutils only (`strings`,
`readelf`, `nm`, `file`, `md5sum`/`sha256sum`), plain `diff -u` for scripts and
the Python tree, and guarded `--help` invocations. No decompiler (Ghidra) and no
REA deep analysis were used, per task instruction; every binary here is stripped
(`nm` yields 0 symbols), so string-level evidence is the ceiling, exactly as in
the 0.18→0.20 run.

## Corpora

| tag  | what | path |
|------|------|------|
| OLD  | nix store output, halogen-flash-server **0.20.5** | `/nix/store/lyvyw7njybryws0gizlvxpx337p33xnh-halogen-flash-server-0.20.5` (stable all run; read-only) |
| MID  | nix store output, halogen-flash-server **0.22.2** | `/nix/store/lc3h0bpl89mwc7jnrjxvmwwih4dirny0-halogen-flash-server-0.22.2` (stable; triangulation only — adjacent version) |
| NEWI | shipped **docker image 0.22.3** (`docker.io/library/halogen-flash-server:0.22.3`, built 2026-12-07T16:10:20Z, OCI revision label `e1a9453a7f11`) | `/nix/store/5rk1kpzh7v8mlhxhykd51kpzvrxy2v2p-docker-image-halogen-flash-server-0.22.3.tar` (stable), layer-by-layer extracted to scratch, latest-layer winner per path (no whiteouts affected the halogen paths) |
| SRC205 / SRC223 | upstream git tags **v0.20.5** (`1548d421`) and **v0.22.3** (`e0e3eb03`) of `https://github.com/peonist-ai/halogen-flash-server` | shallow clones in scratch; used for `deploy/entrypoint.sh`, `CHANGELOG.md`, and provenance anchors |

## The missing canonical NEW store output (important caveat)

The task designated `/nix/store/9xgndj9a1z3q036jvf9diamqy7wdp1g1-halogen-flash-server-0.22.3`
as the NEW side. During this run that path was **intermittently reachable**:

- ~07:29 UTC: `ls` succeeded; `bin/` listed exactly: `flash_serve`,
  `flash_serve-qwen4a3`, `halogen-flash-server`, `halogen-healthcheck`,
  `halogen-npu`, `halogen-tools`, `halogen-tools-qwen4a3`; `opt/halogen/`:
  `draft-vocab.lists`, `flash-tune.plan`, `npu`; `share/halogen/tools/`: the
  thirteen Python modules incl. `request_records.py` and `ht_hgn_ref.py`.
  (Observation consistent with MID's layout; notably **no** `*-dense27` pair.)
- Every later attempt (40×2 s, 30×1 s, 5×3 s polls, `cp -a` races) failed with
  ENOENT, while a `.lock` file for the same output existed in the store and the
  sibling 0.21.0/0.22.2 outputs stayed readable. A concurrent
  `update-halogen-flash-server` machinery on another node appears to have been
  realising/evicting the path.

Consequently the NEW side of this evidence set is the **shipped docker image
0.22.3** (NEWI above), which is the same release artefact family:

- Anchor check: every Python module the image ships under `halogen/tools/` that
  also exists in the git tag v0.22.3 tree is **byte-identical**
  (`bench-serving.py` a1239328…, `halogen-bench.py` 819b7bd4…,
  `eval-prompts.json` bab74363…), so NEWI ≈ the tagged release content.
- MID (stable nix 0.22.2 package) structurally matches the early NEWI-observation
  of the 0.22.3 nix package (same `bin/` naming, `qwen4a3` pair present, no
  `dense27` pair) — the `dense27` engine binaries and the `opt/halogen/{bin,kit,quant}`
  tree are **image-layout extras**; whether the 0.22.3 nix package also carried
  them could not be re-verified after the path vanished. Flagged UNVERIFIED.
- `wrapper.diff` therefore diffs the **0.20.5 vs 0.22.2 nix wrappers** (the only
  two nix wrapper scripts reachable). The image's equivalent exports are captured
  verbatim in `wrapper-image-env-0.22.3.txt` / `wrapper-image-labels-0.22.3.txt`
  (docker config `Env`/`Labels`), including
  `HALOGEN_IMAGE_ENGINES=flash_next dense27 qwen4a3` and `HALOGEN_IMAGE_GEOM=`.
  Inference (marked as such where used): the 0.22.3 nix wrapper differs from the
  0.22.2 one only by version/string substitutions, since the generator is the
  same and IMAGE_VERSION/ENGINES semantics are corroborated by the image Env.

## Invocation results (guarded, per task instruction)

- `halogen-tools --help` OLD: ran (rc 0) → `help-halogen-tools-old.txt`.
- `flash_serve --help` OLD: ran (rc 2, usage printed) → `help-flash_serve-old.txt`.
- ALL new-image dynamically-linked binaries (`flash_serve*`, `halogen-tools*`,
  `halogen-npu`, `halogen-encode`): rc 127, "NixOS cannot run dynamically linked
  executables intended for generic linux environments" (stub-ld) — recorded in
  each `help-*-new.txt`; **no retries**. Capability sketches for these come from
  `strings`/`readelf` only.
- `opt/halogen/bin/halogen` and `halogen-kit` (statically linked): ran (rc 0) →
  `help-halogen-new.txt`, `help-halogen-kit-new.txt`.
- No binary was observed hanging; nothing needed killing beyond the timeout guards.

## Changelog corroboration

`changelog-v0.22.3.md` is the git-tag copy (SRC223 `CHANGELOG.md`). An
independent `raw.githubusercontent.com/peonist-ai/halogen-flash-server/v0.22.3/CHANGELOG.md`
fetch returned HTTP 200 with matching content (sections 0.22.3 → 0.22.0 → 0.21.0 →
0.20.7/0.20.6/0.20.5…), so the tag is intact and the file was not a 404.

## File-name conventions

Old/new prefixes and per-category names follow the 0.18.21→0.20.5 directory:
`strings-{old,new,old-only,new-only}-<bin>.txt`, `envs-*.txt`, `newenvs-*.txt`,
`rstr-*.txt`, `dyn-*.txt`, `py-diff-*.txt`, `routes-*.txt`, `defs-*.txt`,
`models.diff`, `wrapper.diff`, `entrypoint.diff`. New categories added here:
`bins-info.txt`, `tree-compare.txt`, `py-diffstat.txt`, `cli-tokens-*.txt`,
`envs-added.txt`/`envs-removed.txt`, `help-*.txt/.diff`,
`entrypoint-repo.diff`, `healthcheck.diff`, `wrapper-image-env-0.22.3.txt`,
`wrapper-image-labels-0.22.3.txt`, `wrapper-mid-0.22.2.txt`,
`data-assets-new.txt`.

Known deviation from the old run: `rstr-*.txt` there were scraped from the Python
front-end (the engine binaries contain no plaintext HTTP route literals —
verified: `grep -cF '/halogen/handles'` = 0 in both `flash_serve` builds), and
are reproduced the same way here.
