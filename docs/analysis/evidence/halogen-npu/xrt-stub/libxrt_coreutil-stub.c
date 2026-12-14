/*
 * libxrt_coreutil.so.2 stub — rebuilt 2026-12-14 for cold-cathode contract testing.
 *
 * halogen-npu links against AMD XRT's libxrt_coreutil.so.2 (DT_NEEDED), which
 * is absent on this host (the upstream derivation sets autoPatchelfIgnoreMissingDeps).
 * Direct invocation exits 127 with "error while loading shared libraries".
 * This stub provides no-op definitions for the XRT/`_ITM` symbols imported via
 * .dynsym (the 26 `xrt::` symbols plus the 2 `_ITM_*` clone-table symbols —
 * 28 in total) so the ELF loads and the real argument-parsing/validation
 * paths execute.
 *
 * Provenance:
 *   rebuilt 2026-12-14 against halogen-flash-server 0.22.3
 *   source binary : /nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-npu
 *   source sha256 : 98bbef78a8d37b1af64b26ad13c1df2a2dc03b51ecb8f170508caf9d23d5d93f
 *   previous build: 2026-11-03 against the frozen 0.18.21-era catalogue
 *                   (22 symbols = 20 xrt:: + 2 _ITM_*, extracted from
 *                   /nix/store/fn6y2w20kbgjd8da8pwxbbc3gvmiycpy-halogen-flash-server-0.18.21/bin/halogen-npu,
 *                   sha256 2bdd4ffeb9c6cd23a5c37a3e656d192bda83a565f598b5ff015a75bc3b132786 —
 *                   see docs/analysis/evidence/flash_serve/npu/xrt-imported-symbols.json).
 *                   The six-symbol delta (five xrt::runlist methods + the xrt::bo
 *                   pointer ctor) lands at or before v0.20.5 — the 0.20.5 and
 *                   0.22.3 import surfaces are identical (readelf cross-check,
 *                   2026-12-14) — and lazy binding masked them on the CLI paths
 *                   until now; all six are added below.
 *
 * The symbol set was extracted from the reference binary with:
 *   readelf -W --dyn-syms <store>/bin/halogen-npu | awk '$7 == "UND"' | grep -E 'xrt|_ITM'
 * cross-checked with:
 *   comm -23 <reference UND list> <`nm -D --defined-only` stub list>   (deficit)
 * matching the stub described in docs/analysis/specs/halogen-npu.md
 * ("no-op definitions for the imported XRT/_ITM symbols").
 *
 * XRT-dependent behaviour beyond argument parsing (device enumeration, engine
 * I/O, inference) is NOT exercised — see the spec's "Method and limitations".
 *
 * Rebuild (host gcc 16.2.0):
 *   gcc -shared -fPIC -nostdlib -Wl,-soname,libxrt_coreutil.so.2 \
 *      -o libxrt_coreutil.so.2 libxrt_coreutil-stub.c
 */

/* xrt::hw_context */
void _ZN3xrt10hw_contextC1ERKNS_6deviceERKNS_3elfE(void) {}
void _ZN3xrt10hw_contextD1Ev(void) {}

/* xrt::bo */
void _ZN3xrt2bo3mapEv(void) {}
void _ZN3xrt2bo4syncE18xclBOSyncDirectionmm(void) {}
void _ZN3xrt2boC1ERKNS_6deviceEmNS0_5flagsEj(void) {}
/* added 2026-12-14: bo(device const&, void*, size_t, flags, uint32_t) */
void _ZN3xrt2boC1ERKNS_6deviceEPvmNS0_5flagsEj(void) {}
void _ZN3xrt2boC1ERKS0_mm(void) {}
void _ZN3xrt2boD1Ev(void) {}
unsigned long _ZNK3xrt2bo4sizeEv(void) { return 0; }

/* xrt::elf */
void _ZN3xrt3elfC1ERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE(void) {}

/* xrt::ext::kernel */
void _ZN3xrt3ext6kernelC1ERKNS_10hw_contextERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE(void) {}
void _ZN3xrt6kernelD2Ev(void) {}

/* xrt::run */
void _ZN3xrt3run16set_arg_at_indexEiRKNS_2boE(void) {}
void _ZN3xrt3run5startEv(void) {}
void _ZN3xrt3runC1ERKNS_6kernelE(void) {}
void _ZN3xrt3runD1Ev(void) {}
void _ZNK3xrt3run4waitERKNSt6chrono8durationIlSt5ratioILl1ELl1000EEEE(void) {}
void _ZNK3xrt3run5stateEv(void) {}

/* xrt::runlist — added 2026-12-14 (missing from the 0.18.21-era catalogue) */
void _ZN3xrt7runlistC1ERKNS_10hw_contextE(void) {}
void _ZN3xrt7runlist3addERKNS_3runE(void) {}
void _ZN3xrt7runlist7executeEv(void) {}
void _ZN3xrt7runlistD1Ev(void) {}
void _ZNK3xrt7runlist4waitERKNSt6chrono8durationIlSt5ratioILl1ELl1000EEEE(void) {}

/* xrt::device */
void _ZN3xrt6deviceC1Ej(void) {}
void _ZN3xrt6deviceD1Ev(void) {}
void _ZNK3xrt6device12get_info_stdENS_4info6deviceERKNS_6detail3abiE(void) {}

/* GCC transactional-memory clone table hooks (normally libgcc_s weak symbols) */
void _ITM_deregisterTMCloneTable(void) {}
void _ITM_registerTMCloneTable(void) {}
