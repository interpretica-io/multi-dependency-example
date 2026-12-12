//! The smallest HTTP/1.0 client and response writer that the web tier needs.
//!
//! Hand-rolled on purpose: the gateway must build from a bare checkout with no
//! crates.io access, exactly like the ring stages build without dependencies.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// GET http://127.0.0.1:{port}{path} and return the response body.
pub fn get(port: u16, path: &str) -> std::io::Result<String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;

    if true {
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    }

    write!(
        stream,
        "GET {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )?;
    stream.flush()?;

    let mut raw = String::new();
    stream.read_to_string(&mut raw)?;

    Ok(match raw.split_once("\r\n\r\n") {
        Some((_headers, body)) => body.to_string(),
        None => raw,
    })
}

/// Every node ends its body with `value=<number>`; that line is the contract
/// between the three services, the rest of the body is just a trace.
pub fn value_of(body: &str) -> Option<f64> {
    body.lines()
        .rev()
        .find_map(|line| line.strip_prefix("value="))
        .and_then(|n| n.trim().parse().ok())
}

pub fn respond(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )?;
    stream.flush()
}

/// `/ring?value=1.5&hops=4` -> ("/ring", Ok((value, hops))).
/// A `value` that is not a finite float, or a `hops` that is not an integer
/// in 0..=max_hops, yields Err with the reason; absent parameters take the
/// defaults.
pub fn parse_query(
    target: &str,
    default_value: f64,
    default_hops: i32,
    max_hops: i32,
) -> (&str, Result<(f64, i32), &'static str>) {
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (target, ""),
    };

    let mut value = default_value;
    let mut hops = default_hops;
    for pair in query.split('&') {
        match pair.split_once('=') {
            Some(("value", v)) => match v.parse::<f64>() {
                Ok(f) if f.is_finite() => value = f,
                _ => return (path, Err("value must be a finite number\n")),
            },
            Some(("hops", h)) => match h.parse::<i32>() {
                Ok(n) if (0..=max_hops).contains(&n) => hops = n,
                _ => return (path, Err("hops must be an integer in 0..=6\n")),
            },
            _ => {}
        }
    }

    (path, Ok((value, hops)))
}
