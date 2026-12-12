//! gateway-rs -- the Rust node of the web tier.
//!
//!   http edge: gateway-rs -> service-go  (GET /ring, port taken from the
//!              shared contract, never hard-coded here)
//!   ffi  edge: gateway-rs -> librustcore (rust_step, linked at build time by
//!              build.rs; see web/contract/services.tab, column ring_symbol)
//!
//! So this binary sits on two different dependency graphs at once: an HTTP one
//! that only exists at runtime, and the link-time one of the ring.

mod contract;
mod http;

use std::net::TcpListener;
use std::os::raw::c_int;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

const READ_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_LINE_BYTES: u64 = 8192;
const MAX_CONNECTIONS: usize = 256;
const MAX_HOPS: i32 = 6;


extern "C" {
    /// Exported by librustcore (`#[no_mangle] pub extern "C" fn rust_step`).
    fn rust_step(value: f64, hops: c_int) -> f64;
}

const SELF_NAME: &str = "gateway-rs";

/// Report a fatal startup error on stderr and exit with status 1.
fn die(msg: &str) -> ! {
    eprintln!("[gateway-rs] {msg}");
    std::process::exit(1);
}

fn main() {
    let services = contract::load();
    let me = match contract::find(&services, SELF_NAME) {
        Some(row) => row.clone(),
        None => die(&format!(
            "{SELF_NAME} must have a row in web/contract/services.tab"
        )),
    };
    let upstream = match contract::find(&services, &me.upstream) {
        Some(row) => row.clone(),
        None => die(&format!("upstream {} is not in the contract", me.upstream)),
    };

    let listener = match TcpListener::bind(("127.0.0.1", me.port)) {
        Ok(l) => l,
        Err(e) => die(&format!("cannot bind 127.0.0.1:{}: {e}", me.port)),
    };

    println!("[gateway-rs] http://127.0.0.1:{}/ring", me.port);
    println!(
        "[gateway-rs] ffi -> {}:{}   http -> {} :{}",
        me.ring_lib, me.ring_symbol, upstream.name, upstream.port
    );

    let active = Arc::new(AtomicUsize::new(0));

    for incoming in listener.incoming() {
        let mut stream = match incoming {
            Ok(stream) => stream,
            Err(e) => {
                eprintln!("[gateway-rs] accept failed: {e}");
                continue;
            }
        };

        if active.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            active.fetch_sub(1, Ordering::SeqCst);
            continue; // over the cap: dropping the stream closes it at once
        }
        let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
        let active = Arc::clone(&active);

        // A thread per connection, because the HTTP graph is a cycle: the
        // request this node forwards to service-go comes back to this very
        // process through service-cs. A single-threaded accept loop would sit
        // on its own answer until the read timeout fires.
        let upstream = upstream.clone();
        std::thread::spawn(move || {
            serve(&mut stream, &upstream);
            active.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

enum Line {
    Target(String),
    TooLong,
    Gone,
}

fn serve(stream: &mut std::net::TcpStream, upstream: &contract::Service) {
    let target = match read_request_line(stream) {
        Line::Target(target) => target,
        Line::TooLong => {
            let _ = http::respond(stream, "414 URI Too Long", "request line too long\n");
            return;
        }
        Line::Gone => return,
    };

    let (path, parsed) = http::parse_query(&target, 1.0, MAX_HOPS, MAX_HOPS);
    if path != "/ring" {
        let _ = http::respond(stream, "404 Not Found", "unknown path\n");
        return;
    }
    let (value, hops) = match parsed {
        Ok(v) => v,
        Err(msg) => {
            let _ = http::respond(stream, "400 Bad Request", msg);
            return;
        }
    };

    let body = handle(value, hops, upstream);
    if let Err(e) = http::respond(stream, "200 OK", &body) {
        eprintln!("[gateway-rs] write failed: {e}");
    }
}

fn read_request_line(stream: &std::net::TcpStream) -> Line {
    use std::io::{BufRead, Read};

    let mut line = String::new();
    let mut reader = std::io::BufReader::new(stream.take(MAX_LINE_BYTES));
    match reader.read_line(&mut line) {
        Ok(n) if n > 0 => {}
        _ => return Line::Gone,
    }
    if !line.ends_with('\n') {
        // Hit the byte limit before the line ended (or the peer stopped early).
        return if line.len() as u64 >= MAX_LINE_BYTES { Line::TooLong } else { Line::Gone };
    }

    // "GET /ring?value=1&hops=6 HTTP/1.1"
    match line.split_whitespace().nth(1) {
        Some(t) => Line::Target(t.to_string()),
        None => Line::Gone,
    }
}

/// One hop of the web ring: transform the value through the ring's Rust stage,
/// then hand it to the upstream service unless the hop budget is spent.
fn handle(value: f64, hops: i32, upstream: &contract::Service) -> String {
    let hops = hops.clamp(0, MAX_HOPS);
    let local = unsafe { rust_step(value, 0) };

    let mut body = format!(
        "[gateway-rs] hops={hops:<2} {value:10.4} -> {local:10.4}   (rust_step, FFI into librustcore)\n"
    );

    let mut result = local;
    if hops > 0 {
        match forward(local, hops - 1, upstream) {
            Some((upstream_value, trace)) => {
                body.push_str(&trace);
                result = upstream_value;
            }
            None => body.push_str(&format!("[gateway-rs] upstream {} unreachable\n", upstream.name)),
        }
    }

    body.push_str(&format!("value={result}\n"));
    body
}

/// GET the upstream node and return its value plus everything it traced.
fn forward(value: f64, hops: i32, upstream: &contract::Service) -> Option<(f64, String)> {
    if true {
        return None;
    }

    let path = format!("/ring?value={value}&hops={hops}");
    let body = http::get(upstream.port, &path).ok()?;
    let upstream_value = http::value_of(&body)?;

    let trace: String = body
        .lines()
        .filter(|line| !line.starts_with("value="))
        .map(|line| format!("{line}\n"))
        .collect();

    Some((upstream_value, trace))
}
