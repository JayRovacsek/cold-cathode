//! `halogen-healthcheck` implementation library (plan §3:
//! `cc-halogen-healthcheck` → `halogen-healthcheck`). The binary target
//! (`src/main.rs`) is a thin wrapper over this crate so the contract-test
//! harness can depend on it and receive `CARGO_BIN_EXE_halogen-healthcheck`.
//!
//! Rust port of the 1023-byte bash script shipped by halogen-flash-server
//! v0.22.3 (sha256 `3c6f02a2…555ecc`; frozen contract:
//! `docs/analysis/specs/halogen-healthcheck.md`). The v0.22.3 re-base
//! replaced the v0.20.5-era `python3 -c "urllib.request.urlopen(…)"` API
//! probe with a pure-bash `/dev/tcp` probe; the 127 command-not-found exit
//! that path produced when `python3` was absent is retired — the v0.22.3
//! script contains no subprocess spawns at all, and neither does this port.
//!
//! Modes `auto|engine|api`; the tool is silent on success and on failure
//! (the script suppresses every diagnostic via `2>/dev/null` in both probe
//! subshells). Exit codes: 0 healthy, 1 unhealthy, 2 usage error.

#![warn(unsafe_op_in_unsafe_fn)]

use std::env;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// Hard-coded in the script (not `$0`), so the port must not use argv[0].
const USAGE: &str = "usage: halogen-healthcheck [auto|engine|api]";
const DEFAULT_ENGINE_PORT: &str = "8730";
const DEFAULT_API_PORT: &str = "8731";
const DEFAULT_WAIT: &str = "30";

/// The exact request bytes the v0.22.3 `printf` emits (captured off the
/// wire with a synthetic responder — see the spec's §Ground truth): no
/// `User-Agent`/`Accept-Encoding` headers, unlike the retired urllib probe.
const HEALTH_REQUEST: &[u8] =
    b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n";

/// Entry point: `argv` includes `argv[0]` (the program path as invoked,
/// unused — the usage line is hard-coded); returns the process exit code.
pub fn run(argv: &[String]) -> i32 {
    // `${1:-auto}`: an absent or empty argv[1] means `auto`.
    let mode = argv
        .get(1)
        .filter(|arg| !arg.is_empty())
        .cloned()
        .unwrap_or_else(|| "auto".to_string());
    let engine_port = env_or("HALOGEN_PORT", DEFAULT_ENGINE_PORT);
    let api_port = env_or("HALOGEN_API_PORT", DEFAULT_API_PORT);
    let wait = env_or("HALOGEN_ENGINE_PING_S", DEFAULT_WAIT);

    match mode.as_str() {
        "engine" => engine_ok(&engine_port, &wait),
        "api" => api_ok(&api_port, &wait),
        "auto" => {
            // The script probes the API port first and only falls back to
            // the engine check when that connect fails.
            if tcp_probe(&api_port) {
                api_ok(&api_port, &wait)
            } else {
                engine_ok(&engine_port, &wait)
            }
        }
        _ => {
            eprintln!("{USAGE}");
            2
        }
    }
}

/// `${VAR:-default}` semantics: unset or empty values fall back to default.
fn env_or(key: &str, default: &str) -> String {
    match env::var(key) {
        Ok(value) if !value.is_empty() => value,
        _ => default.to_string(),
    }
}

/// Resolve `127.0.0.1:<port>`. An unparseable port fails the way bash's
/// `/dev/tcp` redirection does (exit 1); service-name ports are not
/// resolved, a documented divergence from bash's `getservbyname` lookup.
fn socket_addr(port: &str) -> Option<SocketAddr> {
    Some(SocketAddr::from((
        [127, 0, 0, 1],
        port.parse::<u16>().ok()?,
    )))
}

/// Bare TCP connect (no I/O) used by `auto` to pick its path.
fn tcp_probe(port: &str) -> bool {
    socket_addr(port).is_some_and(|addr| TcpStream::connect(addr).is_ok())
}

/// `read -t` accepts a plain decimal: an optional leading `+`, digits and at
/// most one `.` — empirically on the shebang-pinned bash 5.3p20, anything
/// else (exponents like `1e0`, `-1`/`-0`, spaces, `0x10`, `nan`, `inf`) is
/// rejected with `read: <value>: invalid timeout specification` and the
/// script's `|| exit 1` arms. Mirror that grammar so the port cannot honour
/// a spelling the script refuses; `0` parses but fails at use-time exactly
/// like bash's immediate expiry. Values beyond `Duration`'s capacity
/// (≈ `u64::MAX` seconds) stay `Err` — no realistic configuration reaches
/// them, and no observable script behaviour depends on them.
fn parse_wait(wait: &str) -> Option<Duration> {
    let body = wait.strip_prefix('+').unwrap_or(wait);
    if body.is_empty() {
        return None;
    }
    let mut dots = 0usize;
    let mut digits = 0usize;
    for &c in body.as_bytes() {
        match c {
            b'0'..=b'9' => digits += 1,
            b'.' if dots == 0 => dots += 1,
            _ => return None,
        }
    }
    if digits == 0 {
        return None;
    }
    let secs: f64 = body.parse().ok()?;
    if !secs.is_finite() || secs < 0.0 {
        return None;
    }
    Duration::try_from_secs_f64(secs).ok()
}

/// Read one `\n`-delimited line from `stream` within `timeout`, mirroring
/// bash's `read -r -t "$WAIT" var <&3` inside the probe subshells. Returns
/// the line with the terminating `\n` stripped — every other byte is kept
/// (the script's api read prefixes `IFS=`, which disables word splitting and
/// trimming, so nothing else is removed). `None` means no complete line
/// arrived: read timeout, I/O error, or EOF before a newline (even when
/// partial bytes were buffered — bash's `read` fails on unterminated EOF).
fn read_line_within(stream: &mut TcpStream, timeout: Duration) -> Option<Vec<u8>> {
    if stream.set_read_timeout(Some(timeout)).is_err() {
        return None;
    }
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => return None,
            Ok(_) => {
                line.push(byte[0]);
                if byte[0] == b'\n' {
                    line.pop();
                    return Some(line);
                }
            }
            // Read timeout or I/O error: the script's `|| exit 1` arms.
            Err(_) => return None,
        }
    }
}

/// Engine probe: connect, write `PING\n`, read one line within `wait`, and
/// require it to equal exactly `PONG`. Silent on every path. Mirrors
/// `engine_ok`'s step order (connect → write → timeout-checked read) so a
/// bad `HALOGEN_ENGINE_PING_S` only bites after a successful handshake,
/// exactly as in the script.
fn engine_ok(port: &str, wait: &str) -> i32 {
    let Some(addr) = socket_addr(port) else {
        return 1;
    };
    let Ok(mut stream) = TcpStream::connect(addr) else {
        return 1;
    };
    if stream.write_all(b"PING\n").is_err() {
        return 1;
    }
    let Some(timeout) = parse_wait(wait) else {
        return 1;
    };
    match read_line_within(&mut stream, timeout) {
        Some(line) => i32::from(line != b"PONG"),
        None => 1,
    }
}

/// Verdict of the script's `case "$status" in "HTTP/1."[01]" 2"[0-9][0-9]*)`
/// glob over the single status line. Verified empirically against the
/// shebang-pinned bash 5.3 (see the spec): the line must start with
/// `HTTP/1.`, have `0`/`1` next, a space, a literal `2`, then TWO more ASCII
/// digits; whatever follows (extra tokens, a trailing CR, or nothing at all)
/// is irrelevant — `HTTP/1.1 200 OK` and `HTTP/1.1 2000 extra` match, while
/// `HTTP/1.1 20` (third digit missing) and every non-2xx major code do not.
/// Every real 2xx status therefore decides identically to the script.
fn is_http_2xx(status: &[u8]) -> bool {
    status.starts_with(b"HTTP/1.")
        && matches!(status.get(7), Some(b'0') | Some(b'1'))
        && status.get(8) == Some(&b' ')
        && status.get(9) == Some(&b'2')
        && status.get(10).is_some_and(u8::is_ascii_digit)
        && status.get(11).is_some_and(u8::is_ascii_digit)
}

/// API probe (v0.22.3+): the pure-bash `/dev/tcp` probe — TCP connect to
/// `127.0.0.1:<API_PORT>`, send the exact [`HEALTH_REQUEST`] bytes, read one
/// line within `wait`, and require it to satisfy [`is_http_2xx`]. Silent on
/// every path (the script wraps the whole probe in `2>/dev/null`); unlike
/// the retired python3-era probe there is no 127 outcome — the first stage
/// (`exec 3<>…`) failing on a closed port exits 1, and a non-2xx reply
/// fails the glob and exits 1. Step order mirrors the subshell body exactly
/// (connect → write → timeout-checked read), so a bad
/// `HALOGEN_ENGINE_PING_S` only bites after connect+write succeed.
fn api_ok(port: &str, wait: &str) -> i32 {
    let Some(addr) = socket_addr(port) else {
        return 1;
    };
    let Ok(mut stream) = TcpStream::connect(addr) else {
        return 1;
    };
    if stream.write_all(HEALTH_REQUEST).is_err() {
        return 1;
    }
    let Some(timeout) = parse_wait(wait) else {
        return 1;
    };
    match read_line_within(&mut stream, timeout) {
        Some(status) => i32::from(!is_http_2xx(&status)),
        None => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::mpsc;

    /// Spawn a one-shot responder on an ephemeral port: accept one
    /// connection, require it to receive exactly `request`, reply with
    /// `reply`, close. Returns the port number as the script would see it.
    fn responder(request: &'static [u8], reply: &'static [u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("responder binds");
        let port = listener.local_addr().expect("responder address").port();
        std::thread::spawn(move || {
            let (mut client, _) = listener.accept().expect("responder accepts");
            client
                .set_read_timeout(Some(Duration::from_secs(5)))
                .expect("responder read timeout");
            let mut buf = Vec::new();
            let mut byte = [0u8; 1];
            while client.read(&mut byte).is_ok() {
                buf.push(byte[0]);
                if buf.ends_with(request) {
                    break;
                }
            }
            assert_eq!(buf, request, "responder request bytes");
            let _ = client.write_all(reply);
        });
        port.to_string()
    }

    /// Legacy alias kept for the engine tests (the engine protocol request).
    fn fake_engine(reply: &'static [u8]) -> String {
        responder(b"PING\n", reply)
    }

    #[test]
    fn usage_line_matches_the_script() {
        assert_eq!(USAGE, "usage: halogen-healthcheck [auto|engine|api]");
    }

    #[test]
    fn health_request_is_the_verbatim_printf_payload() {
        assert_eq!(
            HEALTH_REQUEST,
            b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
        );
        assert_eq!(HEALTH_REQUEST.len(), 60);
    }

    #[test]
    fn env_or_falls_back_on_unset_and_empty() {
        assert_eq!(env_or("CC_NOT_SET_AT_ALL", "8730"), "8730");
        // Unique key: parallel tests must not race on it.
        env::set_var("CC_TEST_EMPTY_PORT", "");
        assert_eq!(env_or("CC_TEST_EMPTY_PORT", "8731"), "8731");
        env::remove_var("CC_TEST_EMPTY_PORT");
    }

    #[test]
    fn parse_wait_accepts_integers_and_rejects_junk() {
        assert_eq!(parse_wait("30"), Some(Duration::from_secs(30)));
        assert_eq!(parse_wait("0.5"), Some(Duration::from_millis(500)));
        assert_eq!(parse_wait("abc"), None);
        assert_eq!(parse_wait("-1"), None);
    }

    #[test]
    fn parse_wait_mirrors_the_bash_read_t_grammar() {
        // Empirical oracle (bash 5.3p20; vectors recorded in the spec's
        // §Environment variables): plain decimals with an optional leading
        // '+' are accepted; exponents, minus signs, spaces and radix
        // prefixes are rejected with `read: <value>: invalid timeout
        // specification`. The port must reject exactly what bash rejects.
        for accepted in ["30", "0.5", "+1", ".5", "1.", "00", "99999999999"] {
            assert!(parse_wait(accepted).is_some(), "bash accepts {accepted:?}");
        }
        for rejected in [
            "", "-", "+", "+x", "1e0", "1E0", "-0", "-1", " 1", "1 ", "0x10", "nan", "inf",
            "Infinity", ".", "..", "1.2.3",
        ] {
            assert!(parse_wait(rejected).is_none(), "bash rejects {rejected:?}");
        }
        assert_eq!(parse_wait("00"), Some(Duration::ZERO));
        assert_eq!(parse_wait("+1"), Some(Duration::from_secs(1)));
        assert_eq!(parse_wait(".5"), Some(Duration::from_millis(500)));
        assert_eq!(
            parse_wait("99999999999").map(|d| d.as_secs()),
            Some(99_999_999_999)
        );
    }

    #[test]
    fn socket_addr_rejects_non_numeric_ports() {
        assert_eq!(
            socket_addr("8730"),
            Some(SocketAddr::from(([127, 0, 0, 1], 8730)))
        );
        assert_eq!(socket_addr("http"), None);
    }

    #[test]
    fn engine_accepts_exact_pong() {
        assert_eq!(engine_ok(&fake_engine(b"PONG\n"), "5"), 0);
    }

    #[test]
    fn engine_rejects_wrong_reply() {
        assert_eq!(engine_ok(&fake_engine(b"PING\n"), "5"), 1);
    }

    #[test]
    fn engine_rejects_crlf_reply() {
        assert_eq!(engine_ok(&fake_engine(b"PONG\r\n"), "5"), 1);
    }

    #[test]
    fn engine_rejects_closed_port() {
        assert_eq!(engine_ok("1", "1"), 1);
    }

    #[test]
    fn engine_rejects_invalid_wait() {
        assert_eq!(engine_ok(&fake_engine(b"PONG\n"), "abc"), 1);
    }

    #[test]
    fn read_line_within_times_out_without_a_complete_line() {
        // Peer accepts, buffers our bytes, never sends a newline: bash's
        // `read -r -t` fails on timeout with partial data; so must ours.
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut peer, _) = listener.accept().expect("accept");
            let tx = mpsc::Sender::clone(&tx);
            std::thread::spawn(move || {
                let mut byte = [0u8; 1];
                while peer.read(&mut byte).is_ok() {
                    if byte[0] == b'\n' {
                        break;
                    }
                }
                drop(peer);
                let _ = tx.send(());
            });
        });
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        stream.write_all(b"partial ").expect("write");
        let started = std::time::Instant::now();
        assert_eq!(
            read_line_within(&mut stream, Duration::from_millis(200)),
            None
        );
        assert!(
            started.elapsed() >= Duration::from_millis(150),
            "waited ~timeout"
        );
        let _ = rx.recv_timeout(Duration::from_secs(5));
    }

    #[test]
    fn api_accepts_http_200() {
        assert_eq!(
            api_ok(
                &responder(
                    HEALTH_REQUEST,
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                ),
                "5"
            ),
            0
        );
    }

    #[test]
    fn api_accepts_http_204_and_1_0() {
        assert_eq!(
            api_ok(
                &responder(HEALTH_REQUEST, b"HTTP/1.0 204 No Content\r\n\r\n"),
                "5"
            ),
            0
        );
    }

    #[test]
    fn api_rejects_404() {
        assert_eq!(
            api_ok(
                &responder(
                    HEALTH_REQUEST,
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                ),
                "5"
            ),
            1
        );
    }

    #[test]
    fn api_rejects_redirect() {
        // Divergence from the retired urllib probe (which followed redirects
        // and accepted the eventual 2xx); the 0.22.3 glob rejects 3xx outright.
        assert_eq!(
            api_ok(
                &responder(
                    HEALTH_REQUEST,
                    b"HTTP/1.1 301 Moved Permanently\r\nLocation: /\r\nConnection: close\r\n\r\n",
                ),
                "5"
            ),
            1
        );
    }

    #[test]
    fn api_rejects_non_http_payload() {
        assert_eq!(api_ok(&responder(HEALTH_REQUEST, b"gibberish\r\n"), "5"), 1);
    }

    #[test]
    fn api_rejects_unterminated_status_line() {
        // EOF before any `\n`: bash `read` fails, `|| exit 1` arms.
        assert_eq!(
            api_ok(&responder(HEALTH_REQUEST, b"HTTP/1.1 200 OK"), "5"),
            1
        );
    }

    #[test]
    fn api_rejects_closed_port() {
        assert_eq!(api_ok("1", "1"), 1);
    }

    #[test]
    fn api_rejects_invalid_wait() {
        assert_eq!(
            api_ok(
                &responder(HEALTH_REQUEST, b"HTTP/1.1 200 OK\r\n\r\n"),
                "abc"
            ),
            1
        );
    }

    #[test]
    fn is_http_2xx_matches_empirical_glob_vectors() {
        // Vectors transcribed from the live `case` probe against the
        // shebang-pinned bash 5.3 (see .tmp/drift-0.22.3 evidence).
        let match_true = [
            "HTTP/1.1 200 OK",
            "HTTP/1.1 204 No Content",
            "HTTP/1.0 200",
            "HTTP/1.1 2000 extra",
            "HTTP/1.0 299",
        ];
        let match_false = [
            "HTTP/1.1 20",
            "HTTP/1.1 2",
            "HTTP/1.1 2x0",
            "HTTP/1.1 20x",
            "HTTP/1.1 301 Moved",
            "HTTP/1.1 404 NF",
            "HTTP/1.1 500",
            "HTTP/2.0 200",
            "httP/1.1 200",
            "HTTP/1.1  200",
            "",
            "HT",
        ];
        for status in match_true {
            assert!(is_http_2xx(status.as_bytes()), "should match: {status:?}");
        }
        for status in match_false {
            assert!(
                !is_http_2xx(status.as_bytes()),
                "should not match: {status:?}"
            );
        }
    }

    #[test]
    fn tcp_probe_mirrors_connectability() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port().to_string();
        assert!(tcp_probe(&port));
        assert!(!tcp_probe("1"));
        assert!(!tcp_probe("not-a-port"));
    }
}
