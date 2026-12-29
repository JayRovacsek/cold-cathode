# Provenance and integrity record

Captured: 2026-12-29 (UTC). Platform: `x86_64-linux`. This host has neither `/dev/accel/accel0` nor `/dev/dri`, so all runtime evidence below is loader-, CLI- and artefact-level evidence rather than NPU inference evidence.

## Pinned inputs

### 0.22.3 reference

| Component | Pin or digest |
|---|---|
| Source tag | `v0.22.3` |
| Source commit | `e0e3eb03c8792c65ae02dd144028d1345bd40ab3` |
| GitHub source archive output hash | `sha256-WwjgBcaZA4A8C70u2boFDQa2eyHTYPE1rcJ7ieoS0xU=` |
| GHCR image | `ghcr.io/peonist-ai/halogen-flash-server:0.22.3` |
| OCI manifest digest | `sha256:ef5f63e9622be3e2a2c710173af2d6915ee7d8e6a466f5ded8e73fbaffcb430f` |
| Fixed-image output hash | `sha256-O6DTCwUOpRJZUAVU3IZzo1iNlofWDAq2EAqFa15khXE=` |
| Realised image tar SHA-256 | `3ba0d30b050ea51259500554dc8673a3588d9687d60c0ab6100a856b5e648571` |
| Image creation annotation | `2026-12-07T16:10:20.369132286Z` |
| Layer count | 60 |

### 0.26.0 reference

| Component | Pin or digest |
|---|---|
| Source tag | `v0.26.0` |
| Source commit | `7eb2e888e2b37d4794cbee1e634999dd3ddca185` |
| Annotated tag object | `f58e6b2287d7493fcb1e4ddc439a93128b5c51e6`, stamped `2026-12-29T02:35:04Z` |
| Website release date | `2026-12-28` |
| GitHub source archive output hash | `sha256-r5S0dRjiH5RRUKSMSIMh7O0i16vKWG6IegJyDAAzYZI=` |
| GHCR image | `ghcr.io/peonist-ai/halogen-flash-server:0.26.0` (unprefixed tag) |
| OCI manifest digest | `sha256:4f6363f2200d61eaf1dec68b557bcce3bd35e650fc071bbdb953a92efd03a530` |
| Fixed-image output hash | `sha256-CUJcG4EPY4ClRGmNA1gWzxGUzYNGESscji6GNDoarKo=` |
| Realised image tar SHA-256 | `09425c1b810f6380a544698d035816cf1194cd8346112b1c8e2e86343a1aacaa` |
| Image creation annotation | `2026-12-29T00:37:40.798328324Z` (local config timestamp); tag stamp is recorded separately above |
| Layer count | 28 |

Requesting the GHCR tag as `v0.26.0` returns `MANIFEST_UNKNOWN`; the registry tag is the unprefixed `0.26.0`. The source revision remains the tagged `v0.26.0`.

## Source versus image sidecar

Both packages use the matching GitHub tag for `deploy/entrypoint.sh` and the licence corpus. Neither public source tree contains the closed engine binaries needed for an executable reference. Those binaries are taken only from the matching fixed GHCR image and are labelled as an image-artefact sidecar, not as reproducible source builds. The public 0.26.0 tree also omits dense27-specific closed components, so the source-only interpretation cannot stand on its own for that reference.

The 0.26.0 package additionally carries the image's static front doors (`halogen`, `halogen-encode`, `halogen-kit`), complete `/opt/halogen` data assets, fourteen Python modules plus an evaluation-prompt dataset, tuning and stock maps, and the qwen4a3 HIP kernel. The 0.22.3 package retains its narrower two-engine payload.

## AMD XRT runtime

Both images ship XRT 2.27.0 with the same three libraries and the same content hashes:

| Library | Size | SHA-256 |
|---|---:|---|
| `libxrt_core.so.2` | 1,389,376 bytes | `56fad67c5cd6464177fcd913b1b65fdfa0d66afa99fc0c6842634fffb3402527` |
| `libxrt_coreutil.so.2` | 7,645,112 bytes | `7267014bf1f954a7f8ce9d3b4c1261b5c340ec050925ce6f1eada699dc701d8e` |
| `libxrt_driver_xdna.so.2` | 637,584 bytes | `4adc19ace3f8bcad2fbd5eb1964760d747c804111788f4c17e547d5ce961ec26` |

The package copies these files without rewriting them and compares them against each image's `opt/halogen/npu/xrt.sha256` during validation. The matching result is recorded in `BINARIES.txt` and the validation transcript notes.

`libxrt_coreutil.so.2` and `libxrt_core.so.2 require libuuid.so.1`. The package obtains it from Nix's `util-linux` `lib` output rather than the default `bin` output. Nix's GCC library output is also placed on the wrapper loader path for `libstdc++.so.6` and `libgcc_s.so.1`.

## Protected outputs

The following gcroot names are stable; resolve them at use time rather than copying a store path into configuration:

- `.gcroot/docker-image-halogen-flash-server-0.22.3`
- `.gcroot/halogen-flash-server-0.22.3`
- `.gcroot/halogen-flash-server-0.22.3-xrt-vendored`
- `.gcroot/docker-image-halogen-flash-server-0.26.0`
- `.gcroot/halogen-flash-server-0.26.0-xrt-vendored`

The two `-xrt-vendored` roots were created immediately after their respective successful builds with `nix-store --realise --add-root`.

## Build and verification commands

From the repository root:

```sh
nix build .#halogen-flash-server
```

The separate 0.26.0 expression is evaluated with the flake's locked nixpkgs through `pkgs.callPackage packages/halogen-flash-server-0.26.0/default.nix { }`. It is not registered in `flake.nix` because this task forbade edits outside the permitted package, gcroot and evidence paths.

The validation captured:

- exact agreement between every packaged XRT library and its image-supplied SHA-256 manifest;
- no `not found` entries in the dynamic dependency maps reported by `ldd` when it used the loader directories declared by `bin/halogen-npu`; statically linked components were exercised separately;
- `bash -n` on both rewritten entrypoints;
- guarded usage, context-information, healthcheck, engine, tool, front-door and Python-import smoke tests without Cargo;
- all 63 non-deferred `halogen-npu` matrix cases in four suites: 0.22.3 stub, 0.22.3 real, 0.26.0 stub and 0.26.0 real; every invocation completed within the 15-second guard.

Detailed durable binary hashes are in `BINARIES.txt`. The raw per-case stdout, stderr, return codes and comparison table are retained under `.tmp/xrt-vendor/matrix-parity/` as directed; their aggregate interpretation is in `IMPACT-MATRICES.md`.
