# Developer environment

Operating notes for the Nix-flake-driven cold-cathode dev shell. Four habits
keep the differential test rig trustworthy; each one paid for itself during the
v0.20.5 → v0.22.3 port. Written down so the lessons survive the people.

## direnv: re-approval after an allow-store wipe

`.envrc` is a single line, `use flake`; direnv approves it per directory and
remembers that decision under `~/.config/direnv/`. That memory lives in the
user's home, **not** in this repository — a host outage, reinstall or profile
wipe silently de-approves it. Symptoms are deceptive: entering the directory
stops populating the dev shell, and anything the shell should have shadowed
(an old halogen install on the ambient `PATH`) starts answering instead. The
2026-12-29 outage did exactly this and quietly reverted the stack to a stale
reference until someone noticed and re-approved.

Re-approval procedure (the `nix` client may itself be missing from a wiped
`PATH`, so lead with the store-path export — adjust the store hash to this
host's nix):

```console
$ export PATH=/nix/store/pk7xa9f9jdjlhivyx6pldkczyxvrd8sw-nix-2.35.6/bin:$PATH
$ direnv allow          # or: direnv reload && cd .. && cd -
```

Verify you are in the dev shell (`command -v cargo-nextest nixfmt` must both
resolve under `/nix/store/…` paths, and `command -v nix` before the export
above will fail on a wiped host). After approving, confirm which halogen
reference the harness will see: `command -v halogen-healthcheck` should point
into the reference store path you intend (see the gcroot section — a root you
control beats whatever the ambient `PATH` happens to offer).

## gcroot doctrine: why `.gcroot/` exists

The store GC reclaims aggressively: any path not reachable from a garbage
collection root gets pruned on the next `nix-collect-garbage` (scheduled or
manual). The halogen reference packages are consumed *indirectly* — the
contract harness resolves them through a prepended `PATH` entry and the
launcher through sibling-resolution rules — so nothing about normal use pins
them. `.gcroot/` holds symlinks into those outputs so they survive pruning;
it is git-ignored and machine-local (recreate it on a fresh host).

Create a root when taking possession of a reference output:

```console
$ nix-store --realise "$(nix build .#halogen-flash-server --no-link --print-build-logs 2>&1 >/dev/null; echo)" # awkward!
```

Prefer the two honest forms instead — the modern shorthand and the primitive
the mission glossary assumes:

```console
$ nix build .#halogen-flash-server -o .gcroot/halogen-flash-server-0.22.3
```

or, going straight at the derivation:

```console
$ nix-store --realise <derivation-path-or-.drv> --add-root .gcroot/<name> --indirect
```

Both leave a symlink under `.gcroot/` that keeps the output (and its closure)
rooted. Beware the facade: the multipurpose `nix store` subcommand does **not**
accept `--add-root` on this client (2.35.6 advertises no such knob) — roots
come from `nix build -o` (modern shorthand) or from the hyphenated legacy
`nix-store --realise … --add-root … --indirect` primitive. Current occupants
on this host (checked 2026-12-29, full listing):

```console
$ ls -l .gcroot/
docker-image-halogen-flash-server-0.26.0 -> /nix/store/s59dcnhcqs55s937wdv9lz65v9s5pcj4-docker-image-halogen-flash-server-0.26.0.tar
ghidra -> /nix/store/zrm6pf6yyl1il5mp0bjkgp9i8c47b907-ghidra-12.1.4
halogen-flash-server-0.20.5 -> /nix/store/lyvyw7njybryws0gizlvxpx337p33xnh-halogen-flash-server-0.20.5
halogen-flash-server-0.22.3 -> /nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3
```

Remove a root (`rm .gcroot/<name>`) when an output is genuinely superseded —
until then, treat every entry as load-bearing.

## PATH discipline: prepend, never append

Gate runs must *prepend* the reference `bin` directory to `PATH`:

```console
$ PATH="/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin:$PATH" \
    cargo nextest run --workspace
```

Appending is the trap: the first matching name on `PATH` wins outright, so an
older same-named binary earlier in the search order (a leftover
`halogen-healthcheck`, an ancient `flash_serve` shim in `~/bin`) shadows the
reference you *think* you are testing — and because the contract harness only
looks at exit codes, stdout and stderr, a shadowed stale binary produces
pass-looking runs against the wrong implementation. The same logic applies in
reverse for the subject side: `cc-contract-tests` resolves the cold-cathode
binary via `CARGO_BIN_EXE_<name>` with a `target/{debug,release}` walk-up,
and the launcher stem `cold-cathode` additionally aliases the shipped name
`halogen-flash-server` (see `crates/cc-contract-tests/src/gating.rs`) because
the vendored package installs the reference launcher under that name. Know
which binary you are about to run: `command -v` answers for `PATH` lookups,
and `readlink -f result/bin/cold-cathode` for the flake-built artifact.

## The stale-bin trap: rebuild before every matrix run

`cargo build --workspace --bins` **before** any nextest matrix run. Mtimes in
`target/` are not a freshness oracle: files keep their old timestamps across
intervening commits, renames and checkouts, and a stale
`target/debug/<binary>` silently contract-tests obsolete code while reporting
a respectable green wall. The doctrinal sequence is:

```console
$ cargo build --workspace --bins
$ PATH="<reference-bin-dir>:$PATH" cargo nextest run --workspace
```

If the gate result looks inexplicable, suspect the binaries before the test
logic — rebuild cold (`cargo clean -p cc-contract-tests` at minimum) and
re-run before drawing conclusions about the port.

## Related surfaces

- [`scripts/run-test.sh`](../scripts/run-test.sh) — one-shot smoke test with
  the boot/request/teardown oracle (scratch lands in `.tmp/`, never system
  temp dirs).
- [`tests/contract/matrix/`](../tests/contract/matrix/) — the invocation
  matrices the harness consumes.
- [`crates/cc-contract-tests/`](../crates/cc-contract-tests/) — the
  differential harness (resolution order in `src/gating.rs`).