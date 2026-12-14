# halogen-healthcheck — per-binary contract spec

> **Status:** frozen contract for `cc-halogen-healthcheck` (Phase 3/4;
> **baseline v0.22.3**, re-based 2026-12-14 — see §Baseline change).
> **Source artifact:** `/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-healthcheck`
> **Provenance:** halogen-flash-server v0.22.3 (previous baseline: v0.18.21,
> carried unchanged through v0.20.5 — the two are byte-identical).
> **Evidence:** none required — this is a **plain-source contract** (Phase 2
> transcription, like the launcher). The script itself is the evidence; this
> spec embeds it verbatim below. No `docs/analysis/evidence/halogen-healthcheck/`
> directory is produced (no REA was run; see §Method).

## Artifact identity

| Fact | Value |
|---|---|
| Format | **shell script** — **not an ELF binary** (shebang `#!/nix/store/nnm9gdr70ihc6zc9298mzz8jpcgaciql-bash-5.3p20/bin/bash`, nixpkgs bash 5.3p20) |
| Size | 1023 bytes (32 lines) |
| SHA-256 | `3c6f02a24da895653e9e35ee316f212747f49e5bbfc8a7e419dc336849555ecc` |
| File mode | `0555` (`-r-xr-xr-x`, nix-store default) |
| Second header line | `# halogen-flash-server: source shipped as-is, comments stripped. The README is the documentation.` |

Previous baselines for the record:

| Package | Size | SHA-256 |
|---|---|---|
| v0.18.21 (`fn6y2w20kbgjd8da8pwxbbc3gvmiycpy-…`) | 937 B | `e9d2f67c73823b90eea705608388f64df6d2fb4536db4c0de8801b22d4ac3db9` |
| v0.20.5 (`lyvyw7njybryws0gizlvxpx337p33xnh-…`) | 937 B | `e9d2f67c73823b90eea705608388f64df6d2fb4536db4c0de8801b22d4ac3db9` (identical to v0.18.21) |

> **Plan correction (for the decision log):** `full-plan.md` R4 groups
> `halogen-healthcheck` with the three native binaries ("the four upstream
> binaries (`flash_serve`, `halogen-tools`, `halogen-npu`,
> `halogen-healthcheck`)"), which reads as four ELF targets. In every shipped
> version it is a plain bash script in `$out/bin/`. Phase 2 therefore treats
> it as a plain-source transcription (per §4 Phase 2's launcher rule extended
> to this artifact), not an REA target.

## Baseline change (v0.18.21/v0.20.5 → v0.22.3)

- **Date:** 2026-12-14. **Trigger:** the reference package was bumped to
  v0.22.3 (companion version-diff evidence is maintained by the orchestrator's
  `docs/analysis/evidence/version-diff-0.20.5-0.22.3/` lane).
- **History check:** the v0.18.21 and v0.20.5 scripts are byte-identical
  (same SHA-256, 937 bytes), so the frozen v0.18.21-era contract above held
  unchanged through v0.20.5. The entire behavioural delta lands in the single
  `api_ok` hunk (`diff -u` lines `18,24c18,21`); `engine_ok`, `auto`
  dispatch, the usage line, the environment-variable defaults and `set -u`
  are untouched.
- **The change:** upstream replaced the `python3 -c "…urllib.request.urlopen…"`,
  API probe with a pure-bash `/dev/tcp` probe:

  ```bash
  # v0.20.5 (retired)                                # v0.22.3 (current)
  python3 -c "                                       ( exec 3<>"/dev/tcp/127.0.0.1/$API_PORT" || exit 1
  import sys, urllib.request                           printf 'GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n' >&3 || exit 1
  try:                                                 IFS= read -r -t "$WAIT" status <&3 || exit 1
      urllib.request.urlopen('http://127.0.0.1:$API_PORT/health', timeout=$WAIT)
  except Exception as e:                              case "$status" in "HTTP/1."[01]" 2"[0-9][0-9]*) exit 0 ;; *) exit 1 ;; esac ) 2>/dev/null
      print(e, file=sys.stderr); sys.exit(1)
  " 2>/dev/null
  ```

- **Behavioural consequences (complete list):**
  1. **No `python3` dependency anywhere in the script.** The retired
     probe's exit **127** (bash command-not-found when `python3` is absent
     from `PATH` — the 2026-11-03 ground-truth anchor) is **unreachable in
     v0.22.3**: the script spawns no subprocesses at all. Those ground-truth
     rows are obsolete (§Ground truth supersedes them).
  2. **Wire format slimmed.** The probe now sends exactly
     `GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n`
     (60 bytes — captured off the wire, §Ground truth) with **no**
     `User-Agent`/`Accept-Encoding`/`Host`-duplication defaults that urllib
     adds. Visible only to a remote peer; locally unobservable.
  3. **Success criterion tightened from "HTTP < 400 (post-redirect)" to a
     strict status-line glob.** `urlopen` raised on ≥ 400 and followed 3xx
     redirects; the new probe reads one line and requires it to match
     `"HTTP/1."[01]" 2"[0-9][0-9]*` — empirically: `HTTP/1.{0,1}`, space,
     literal `2`, then **two more digits**, anything thereafter irrelevant
     (verified against the pinned bash 5.3: `HTTP/1.1 200 OK`,
     `HTTP/1.0 200`, `HTTP/1.1 2000 extra` match; `HTTP/1.1 20`,
     `HTTP/1.1 2x0`, `HTTP/1.1 301 …`, `HTTP/1.1 404 …`, `HTTP/2.0 200` do
     not). Net effects: 3xx answers that once ended in a followed 2xx now
     exit **1**; truncated/garbled status lines fail the glob → **1**;
     header/body content is never inspected.
  4. **Timeout semantics mechanically swapped, observationally equal.**
     `$WAIT` was urllib's per-operation socket timeout; it is now bash
     `read -t`'s cap on the **status-line read only** (connect and write are
     unbounded-but-fast localhost ops). A non-numeric `HALOGEN_ENGINE_PING_S`
     fails `read -t` → exit **1** (previously: the inline program's
     `timeout=abc` was a Python syntax error → interpreter exit 1 with the
     traceback suppressed by `2>/dev/null` → also 1). Same observable exit
     code either way.
  5. **Silence preserved.** The whole probe subshell is wrapped in
     `2>/dev/null` (as before, where Python's error printout went to the
     suppressed stderr), so every failure path emits **nothing** on both
     streams; the usage error remains the only stderr producer.
  6. **No new arguments, env vars, messages or exit codes.** `{auto|engine|api}`
     plus `*_` fallbacks and codes `{0,1,2}` are unchanged; 127 only ever
     disappeared (§1 above).

## Entry points and modes

One entry point: `$out/bin/halogen-healthcheck`. It takes a single optional
positional argument (`argv[1]`, default `auto`); there are no flags — any
non-empty `argv[1]` is matched as a mode word:

| Mode (`argv[1]`) | Behaviour |
|---|---|
| `engine` | TCP-connect to `127.0.0.1:$HALOGEN_PORT`, send `PING\n`, require the reply line to equal `PONG` |
| `api` | TCP-connect to `127.0.0.1:$HALOGEN_API_PORT`, send the exact 60-byte `GET /health HTTP/1.1` request, read one status line within `$WAIT`, require it to match the 2xx glob (§api mode) — pure bash, no `python3` |
| `auto` (default) | Bare TCP-connect probe to the **API** port first; if connectable → run `api`, else → run `engine` |
| anything else | `usage: halogen-healthcheck [auto|engine|api]` → **stderr**, exit **2** |

The usage string is the literal text `halogen-healthcheck` (hard-coded, not
`$0`), so contract tests need no argv[0] normalisation for this binary
(unlike `flash_serve`, whose usage embeds `argv[0]`).

## Environment variables

| Variable | Default | Used by | Notes |
|---|---|---|---|
| `HALOGEN_PORT` | `8730` | `engine`; `auto` fallback | engine port |
| `HALOGEN_API_PORT` | `8731` | `api`; `auto` probe | API port |
| `HALOGEN_ENGINE_PING_S` | `30` | `engine`; `api` | `read -t` timeout on the PONG read and, since v0.22.3, on the api status-line read (§Baseline change consequence 4) |

The script runs `set -u` (no `set -e`): the three variables above are always
defined via `${VAR:-default}`, so an unset environment is fine, but a
*reference to any other unset variable* would abort the script (not
reachable in practice). `HALOGEN_ENGINE_PING_S` must be a plain decimal —
optional leading `+`, digits, at most one `.` — for bash's `read -t` to
accept it (empirically bash 5.3p20 accepts `30`, `0.5`, `+1`, `.5`, `1.`
and rejects exponents (`1e0`), minus signs (`-1`, `-0`), padded spaces,
radix prefixes (`0x10`) and `nan`/`inf` with
`read: <value>: invalid timeout specification`); a rejected value makes the
read fail → exit 1. A zero value parses but fails at use-time (immediate
expiry → exit 1).

## Behaviour contract (verbatim script, v0.22.3)

```bash
#!/nix/store/nnm9gdr70ihc6zc9298mzz8jpcgaciql-bash-5.3p20/bin/bash
# halogen-flash-server: source shipped as-is, comments stripped. The README is the documentation.
set -u
ENG_PORT="${HALOGEN_PORT:-8730}"
API_PORT="${HALOGEN_API_PORT:-8731}"
WAIT="${HALOGEN_ENGINE_PING_S:-30}"

engine_ok() {

  ( exec 3<>"/dev/tcp/127.0.0.1/$ENG_PORT" || exit 1
    printf 'PING\n' >&3 || exit 1
    read -r -t "$WAIT" reply <&3 || exit 1
    [ "$reply" = "PONG" ] ) 2>/dev/null
}

api_ok() {

  ( exec 3<>"/dev/tcp/127.0.0.1/$API_PORT" || exit 1
    printf 'GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n' >&3 || exit 1
    IFS= read -r -t "$WAIT" status <&3 || exit 1
    case "$status" in "HTTP/1."[01]" 2"[0-9][0-9]*) exit 0 ;; *) exit 1 ;; esac ) 2>/dev/null
}

case "${1:-auto}" in
  engine) engine_ok ;;
  api)    api_ok ;;
  auto)

    if (exec 3<>"/dev/tcp/127.0.0.1/$API_PORT") 2>/dev/null; then api_ok
    else engine_ok; fi ;;
  *) echo "usage: halogen-healthcheck [auto|engine|api]" >&2; exit 2 ;;
esac
```

### `engine` mode (`engine_ok`) — unchanged since v0.18.21

- Uses the bash `/dev/tcp/<host>/<port>` pseudo-device (requires bash built
  with network redirections; the nix bash 5.3p20 referenced by the shebang
  has them). A plain `exec 3<>` is a TCP **connect** — success means the
  port is listening.
- Protocol: write `PING\n` to the socket, read one line (`read -r`, ≤
  `WAIT` seconds), and require it to equal exactly `PONG` (byte-exact,
  trailing CR would fail the `[ "$reply" = "PONG" ]` test).
- The whole probe runs in a subshell with `2>/dev/null`: **no output on
  either path** (bash's own connect/read errors are suppressed).
- Exit status: `0` when `PONG` is received; `1` on connect failure, write
  failure, read timeout, read EOF before a newline, or a reply that is not
  `PONG` (each failure path is `|| exit 1` / the failing `[` test).

### `api` mode (`api_ok`) — re-written in v0.22.3

Four guarded stages inside one `2>/dev/null` subshell; the first failing
stage decides the exit status, nothing is ever printed:

1. `exec 3<>"/dev/tcp/127.0.0.1/$API_PORT"` — TCP **connect**; failure
   (refused/unparseable port) → `exit 1`. Unbounded wait (localhost).
2. `printf 'GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection:
   close\r\n\r\n' >&3` — send the exact 60-byte request; write failure →
   `exit 1`.
3. `IFS= read -r -t "$WAIT" status <&3` — read **one line** (terminating
   `\n` stripped; the leading `IFS=` assignment disables word splitting and
   trimming, so a trailing `\r` survives into `$status`); read timeout, I/O
   error, or EOF before a newline (even with partial bytes) → `exit 1`. A
   non-numeric `$WAIT` fails here too (the port need not even serve HTTP —
   the failure precedes any verdict).
4. `case "$status" in "HTTP/1."[01]" 2"[0-9][0-9]*) exit 0 ;; *) exit 1`
   `;; esac` — the verdict glob. Empirical semantics on the pinned bash
   5.3 (§Baseline change consequence 3): the line must be
   `HTTP/1.<0|1>` + space + `2` + **two more ASCII digits**, and may carry
   anything afterwards (reason phrases, a trailing `\r`, nothing at all).
   Headers and body are never read. Only HTTP/1.x 2xx-shaped status lines
   succeed; 3xx (even redirect chains that once terminated in a followed
   2xx under the retired urllib probe), 4xx, 5xx, HTTP/2.0 frames and
   non-HTTP payloads all exit `1`.

Because stage 1 is a plain connect, a **closed port exits 1 immediately**
(the 2026-12-14 `api-default-port` observation); there is deliberately **no
python3 lookup and hence no 127 path** (§Baseline change consequence 1).

### `auto` mode — unchanged since v0.18.21

- Probes the **API** port with a bare TCP connect (`exec
  3<>"/dev/tcp/127.0.0.1/$API_PORT"`, no HTTP request, stderr suppressed).
- Connect succeeds → run `api_ok`; connect fails → run `engine_ok`. The
  probe target is the API port even when falling back to the engine check.

## Exit codes

| Code | Meaning | Observed via |
|---|---|---|
| 0 | healthy | `engine` PONG; `api` 2xx-shaped status line; `auto` via either path |
| 1 | unhealthy | `engine`: no TCP connect / write failure / PONG timeout or EOF / wrong reply; `api`: any probe-stage failure (connect refused, write failure, status-line timeout/EOF, non-2xx glob miss) |
| 2 | usage error | unrecognised mode word (e.g. `--help`, `bogus`, `AUTO`) |

**Retired: 127.** v0.20.5 and earlier exited 127 in `api` mode when
`python3` was absent from `PATH` (bash command-not-found; this host
qualifies — see the archival 2026-11-03 capture below). Since the v0.22.3
re-write the script spawns no subprocesses, so 127 is unreachable and must
never appear in fresh expectations; a Rust port that can synthesise 127 is
modeling the retired script.

## Exact output strings

| Context | Stream | Exact text |
|---|---|---|
| unknown mode | stderr | `usage: halogen-healthcheck [auto|engine|api]` |
| any success | — | *(no output)* |
| engine failure | — | *(no output — stderr suppressed)* |
| api failure | — | *(no output — every probe stage writes nothing; the `2>/dev/null` subshell swallows bash's own diagnostics)* |

## Ground truth (this host, 2026-12-14)

Captured `2026-12-14T11:32:41Z` against both reference store paths, running
each matrix case through a harness-equivalent environment (`env_clear` +
ambient `PATH` + the case's env table; the ambient shell has **no
`python3`**, and its `PATH` resolves `halogen-healthcheck` to the **v0.20.5**
script — the override run for canonical gating prepends the v0.22.3 bin
directory). Host state at capture: TCP `127.0.0.1:8730` **OPEN** and answering
`PING`→`PONG` (live probe; process identity not established — plausibly a
leftover test responder), `127.0.0.1:8731` **CLOSED** (connect refused),
`python3`/`nc`/`socat` **absent** from `PATH`. Transcript:
`.tmp/drift-0.22.3/observation-2026-12-14.txt` (session scratch; key rows
embedded below — the v0.18.21/v0.20.5-vs-v0.22.3 script diff is
`.tmp/drift-0.22.3/healthcheck-0.20.5-to-0.22.3.diff`, one hunk only).

| Invocation | env | v0.20.5 ref → exit/out/err | v0.22.3 ref → exit/out/err |
|---|---|---|---|
| `halogen-healthcheck` (auto) | — | `0` / — / — (8731 closed → engine → PONG) | `0` / — / — (same path) |
| `halogen-healthcheck auto` | — | `0` / — / — | `0` / — / — |
| `halogen-healthcheck ""` | — | `0` / — / — | `0` / — / — |
| `halogen-healthcheck engine` | — | `0` / — / — (8730 live) | `0` / — / — |
| `halogen-healthcheck engine` | `HALOGEN_PORT=1` | `1` / — / — | `1` / — / — |
| `halogen-healthcheck engine` | `HALOGEN_PORT=8730 HALOGEN_ENGINE_PING_S=5` | `0` / — / — | `0` / — / — |
| `halogen-healthcheck engine` | `HALOGEN_PORT=8730 HALOGEN_ENGINE_PING_S=abc` | `1` / — / — | `1` / — / — |
| `halogen-healthcheck api` | — | **`127`** / — / — (python3 absent — retired path) | **`1`** / — / — (8731 connect refused, stage 1) |
| `halogen-healthcheck api` | `HALOGEN_API_PORT=1` | **`127`** / — / — | **`1`** / — / — |
| `halogen-healthcheck bogus` | — | `2` / — / usage line | `2` / — / usage line |
| `halogen-healthcheck --help` | — | `2` / — / usage line | `2` / — / usage line |
| `halogen-healthcheck AUTO` | — | `2` / — / usage line | `2` / — / usage line |

Controlled-responder rows (ephemeral synthetic HTTP endpoints; the v0.20.5
row proves the retired lookup preceded any connect):

| Probe | Target | v0.20.5 ref | v0.22.3 ref | Wire evidence |
|---|---|---|---|---|
| `api` against `HTTP/1.1 200 OK` responder | ephemeral port | `127` | **`0`** / silent | responder captured exactly `GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n` (60 bytes, `od -c` archived in the transcript) |
| `api` against `HTTP/1.1 404` responder | ephemeral port | `127` | **`1`** / silent | same request bytes |

### Archival capture (v0.18.21/v0.20.5 era, 2026-11-03) — superseded

Recorded because the matrix history cites it: engine 8730 answered PONG
(exit 0 rows), api 8731 closed, `python3` absent outside a nix shell — the
`halogen-healthcheck api` row then read **`127`** (command-not-found, message
suppressed by `2>/dev/null`). Under v0.22.3 that row's ground truth is
obsolete (§Baseline change consequence 1); do not re-assert 127 anywhere.

## Implementation notes for `cc-halogen-healthcheck`

1. Implement **both** probes natively (no shelling out to bash or python3):
   the engine probe as TCP connect → write `PING\n` → bounded line-read →
   `PONG` compare; the api probe per §`api` mode with the **exact 60-byte
   request constant**.
2. Share one bounded line reader between the two probes mirroring
   `read -r [-t]`: bytes accumulate to the first `\n` (stripped, nothing else
   trimmed — matches the api `IFS=` read and the engine read alike); a read
   timeout, I/O error, or EOF before a newline (even with partial bytes
   buffered) is a failure — this is what makes an HTTP/1.1 server that omits
   the status-line terminator fail, as bash does.
3. Keep the script's stage order in both probes (connect → write →
   timeout-checked read): a malformed `HALOGEN_ENGINE_PING_S` therefore only
   bites after connect+write succeed, and an unparseable/closed port fails
   before the wait value is ever examined — identical observable outcomes to
   the script on every path.
4. Reproduce the api verdict glob exactly (`HTTP/1.[01] 2` + two more digits
   + anything); a unit-test table pinned to the empirical bash vectors keeps
   the transcription honest.
5. Reproduce the exact usage string and the `argv[1]` defaulting
   (`${1:-auto}` semantics: empty/absent → `auto`).
6. Reproduce the `auto` dispatch order (API-port connect probe first, then
   engine) — including that the probe uses the API port, not the engine port.
7. Silence all diagnostic output on failure paths (the shell script emits
   nothing on failure; the Rust port must likewise print nothing).
8. **No 127 path exists** — the port must contain no subprocess machinery at
   all, making synthesis of a command-not-found status structurally impossible.
9. **Accepted divergence — `/dev/tcp` service names** (Phase 4 batch-2
   review, S1, carried over): bash resolves a non-numeric port in
   `/dev/tcp/127.0.0.1/$PORT` via `getservbyname` (e.g. `HALOGEN_PORT=http`
   connects to port 80); the Rust port accepts numeric ports only and
   treats any non-numeric value as a connect failure (exit 1). The matrix
   cannot test the service-name case without pinning and the practical
   impact is negligible; documented in the port's `socket_addr` doc comment.

## Open questions — all resolved or retired

1. ~~**R4 wording**~~ — resolved historically: the artifact is a shell
   script, not an ELF; the orchestrator's decision log carries the
   correction (§Artifact identity).
2. ~~**`api` mode without `python3`**~~ — **retired by v0.22.3**: the
   question existed only because the frozen contract was the python3-era
   script. With the pure-bash probe there is no lookup, no 127, and the
   native-vs-shell-out debate is moot: the port implements the probe
   directly (notes 1–8).
3. ~~**Evidence directory**~~ — confirmed: no
   `docs/analysis/evidence/halogen-healthcheck/` is expected; plain-source
   transcription plus the §Ground truth capture suffices (no REA was ever
   run for this artifact).

## Method and limitations

- The contract is a direct transcription of the 1023-byte v0.22.3 script (no
  REA, no decompilation — the source *is* the artifact); the v0.22.3 script
  was diffed in full against the v0.20.5 (≡ v0.18.21) script on 2026-12-14,
  yielding the single-hunk §Baseline change.
- Live behaviour was observed on this host on 2026-12-14 with a live engine
  on port 8730 answering PING/PONG; port-state determinations were made with
  bash `/dev/tcp` probes (this environment offered no usable `ss` listener
  listing, and no process identity for the 8730 service was established —
  the observations record behaviour, not topology).
- The `api` **success** path was exercised against synthetic responders
  because no real API service listens on 8731 at capture; the responder wire
  capture (§Ground truth) is the authoritative record of the request bytes
  the v0.22.3 probe emits.
- The retired probe's wire behaviour (urllib default headers, redirect
  following, ≥400 HTTPError threshold) could **not** be re-observed on this
  host — `python3` is absent — and is recorded in §Baseline change from
  source reading alone. It matters only as history: nothing in the v0.22.3
  contract references it.
- The glob verdict semantics were additionally verified directly against the
  shebang-pinned bash 5.3 with a `case`-statement probe over the edge vectors
  quoted in §Baseline change consequence 3 (incl. the "two digits required
  after the leading `2`" corner, where a truncated `HTTP/1.1 20` does not
  match).
- bash `read` silently discards NUL bytes mid-line (shell variables are C
  strings), so a hypothetical NUL-bearing status line could still glob-match
  under the script while the port's byte-exact reader rejects it; RFC 9112
  forbids NUL in a status line and the probe is localhost-only. Accepted —
  reproducing it would mean emulating data loss on purpose.
- The script's behaviour on a host where `/dev/tcp` redirections are
  unavailable (non-bash shells) is out of scope: the shebang pins nix bash.
