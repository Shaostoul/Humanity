//! A small web server on 127.0.0.1 for the updater's tests (no firewall prompt: loopback only),
//! answering byte ranges the way GitHub's release-asset host does (measured 2026-11-28: `bytes=N-`
//! answers 206 with a Content-Range), and able to misbehave on purpose: drop the connection part-way
//! through the first answer, or ignore ranges altogether. Every request's path and Range header is
//! kept, so a test can say what was asked.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

/// How the server answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Ranges answered (206), whole files otherwise (200).
    Ranges,
    /// Ranges answered, but the FIRST answer of each file stops after half its bytes, its full length
    /// promised: a connection dropped part-way.
    DropFirst,
    /// Every Range ignored: always the whole file, 200.
    IgnoreRanges,
    /// The request read and never answered, the connection held open: a server gone silent.
    Silent,
    /// Ranges answered, each answer only after [`SLOW_ANSWER`]: a server thread a busy machine left
    /// waiting, as one was on 2026-12-18 (BUG-561).
    Slow,
}

/// How late a [`Mode::Slow`] server answers: longer than a starved thread has been seen to wait.
pub const SLOW_ANSWER: std::time::Duration = std::time::Duration::from_millis(1500);

/// A running server: its address, and the requests it has seen as (path, Range header).
pub struct Server {
    pub base: String,
    pub seen: Arc<Mutex<Vec<(String, Option<String>)>>>,
}

impl Server {
    /// The requests seen so far for `path`, as their Range headers (`None`: the whole file asked).
    pub fn ranges_for(&self, path: &str) -> Vec<Option<String>> {
        self.seen.lock().unwrap().iter().filter(|(p, _)| p == path).map(|(_, r)| r.clone()).collect()
    }
}

/// Start a server answering each path with its bytes and anything else with 404, until the test
/// process ends.
pub fn serve(files: Vec<(&'static str, Vec<u8>)>, mode: Mode) -> Server {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let addr = listener.local_addr().expect("its address");
    let seen: Arc<Mutex<Vec<(String, Option<String>)>>> = Arc::default();
    let log = seen.clone();
    std::thread::spawn(move || {
        let mut dropped: Vec<String> = Vec::new();
        let mut held_open = Vec::new();
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let mut buf = vec![0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = request.split_whitespace().nth(1).unwrap_or("").to_string();
            let range = request
                .lines()
                .find_map(|l| l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case("range")).map(|(_, v)| v.trim().to_string()));
            log.lock().unwrap().push((path.clone(), range.clone()));
            if mode == Mode::Silent {
                held_open.push(s);
                continue;
            }
            if mode == Mode::Slow {
                std::thread::sleep(SLOW_ANSWER);
            }
            let Some((_, body)) = files.iter().find(|(p, _)| *p == path) else {
                let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                continue;
            };
            let start = range
                .as_deref()
                .filter(|_| mode != Mode::IgnoreRanges)
                .and_then(|r| r.strip_prefix("bytes="))
                .and_then(|r| r.split_once('-'))
                // "N-" to the end, or "N-M", both included.
                .and_then(|(from, to)| Some((from.parse::<usize>().ok()?, if to.is_empty() { body.len() } else { body.len().min(to.parse::<usize>().ok()? + 1) })));
            match start {
                Some((start, _)) if start >= body.len() => {
                    let _ = write!(s, "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", body.len());
                }
                Some((start, end)) => {
                    let rest = &body[start..end];
                    let _ = write!(
                        s,
                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        end - 1,
                        body.len(),
                        rest.len()
                    );
                    let _ = s.write_all(rest);
                }
                None => {
                    let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                    if mode == Mode::DropFirst && !dropped.contains(&path) {
                        dropped.push(path.clone());
                        let _ = s.write_all(&body[..body.len() / 2]);
                        let _ = s.flush();
                        // Closed part-way, the full length promised: a dropped connection.
                        continue;
                    }
                    let _ = s.write_all(body);
                }
            }
        }
    });
    Server { base: format!("http://{addr}"), seen }
}

/// Lowercase hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(bytes))
}

/// Bytes that are not all alike, so a part continued at the wrong place hashes differently.
pub fn sample(len: usize) -> Vec<u8> {
    (0..len as u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect()
}
