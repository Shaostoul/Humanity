//! The onion door: an address of its own for every Tor circuit (2026-11-29, docs/design/
//! flood-defense.md sections 5 and 11; the operator's side is docs/admin/tor-onion-service.md).
//!
//! THE PROBLEM. Tor hands the relay every visitor to the server's onion service over loopback and,
//! by default, says nothing of who they are, so every per-address limit (the edge's allowances,
//! ip_limit.rs; the flood defense's sign-in allowance and sockets opening at once, flood.rs; new
//! accounts an hour, handlers/sign_ups.rs) counted every onion visitor as ONE address. None of them
//! refuses a member for it any more, but someone opening sockets through the onion fast enough
//! closed each onion member's socket before its sign-in finished (eight newer sockets from "the
//! same address" close its oldest still signing in), and the edge gave that one address a trusted
//! proxy's tenfold allowance to do it with.
//!
//! THE ANSWER. Tor can say which circuit each connection came by. With `HiddenServiceExportCircuitID
//! haproxy` in its torrc (tor(1), Debian trixie's 0.4.9.15 package, read 2026-11-28 and again
//! 2026-11-29 at https://manpages.debian.org/trixie/tor/tor.1.en.html), Tor writes one PROXY
//! protocol version 1 line before each connection's own bytes, whose source address is
//! `fc00:dead:beef:4dad::/96` plus the circuit's 32-bit number. This listener (`ONION_PORT`, on
//! 127.0.0.1 and nowhere else) reads that line, and every request and socket that comes in by it is
//! counted by its circuit's address (client_addr.rs `decide`, `bucket`). A socket can then close
//! only sockets of its own circuit, and each circuit has an ordinary address's allowances.
//!
//! THE RULES, the PROXY protocol's own (haproxy.org's proxy-protocol.txt, dated 2020/03/05, the
//! version tor(1) points to, read 2026-11-29) made strict:
//! - ONLY HERE. A receiver "MUST not try to guess whether the protocol header is present or not"
//!   (section 2). This listener takes nothing but connections that begin with a valid line, and the
//!   relay's own port never reads one: a PROXY line there is a broken HTTP request, answered 400 by
//!   the HTTP layer before any route or count sees it (onion_tests.rs proves both).
//! - STRICT. The line is US-ASCII, at most [`HEADER_MAX`] bytes with its CRLF, read one byte at a
//!   time so nothing past it is ever taken from the stream, and it must arrive within
//!   [`HEADER_WITHIN`]. It is exactly `PROXY TCP6 <source> <destination> <port> <port>\r\n`: single
//!   spaces, addresses of hex digits and colons only, ports in decimal with no leading zero, no lone
//!   CR or LF. Anything else closes the connection without a word ([`parse_line`]), and so do
//!   `TCP4` and `UNKNOWN` (the spec asks a receiver to take UNKNOWN with "the real connection's
//!   parameters", which here would be 127.0.0.1, every onion visitor as one again) and a source
//!   outside Tor's circuit range. Tor's manual says of the line's other fields that "All other values
//!   in the header can safely be ignored", so they are checked for their form only.
//! - OUR OWN READER, no PROXY protocol crate: one line format, a few dozen lines, and its strictness
//!   is the point (a general reader takes version 2, UNKNOWN and TCP4, which this door refuses).
//! - NOTHING ELSE BELIEVED. What comes in by this door is counted by its circuit alone: no header
//!   (X-Real-IP, X-Forwarded-For) is read, the edge's tenfold allowance for a trusted proxy never
//!   applies, and the connection is never "this computer" or "this local network" for a name's
//!   reach (audience.rs): Tor stands between.
//!
//! THE THREAT MODEL, as checked (each held by a test in onion_tests.rs or client_addr.rs):
//! 1. A visitor to the relay's own port writes a PROXY line: a 400, never parsed (no reader there).
//! 2. A visitor to the relay's own port names an address in Tor's range (a header, a network that
//!    routes the range): counted as no address, the shared unknown, never by circuit.
//! 3. An onion visitor writes a PROXY line of its own: Tor's line comes first, and the door reads
//!    exactly one; the visitor's bytes go to the HTTP layer, which answers 400.
//! 4. An onion visitor writes X-Real-IP or X-Forwarded-For: never read by this door.
//! 5. A program on this computer connects to the door and names any circuit: it can, as it already
//!    could at the relay's own port, where loopback is a trusted proxy whose X-Real-IP is believed.
//!    The door trusts this computer and no more.
//! 6. Slow or silent connections to the door: closed after [`HEADER_WITHIN`], and at most
//!    [`PENDING_MAX`] wait at once (past that a new one is closed at once).
//! 7. A circuit is cheap to make, so one Tor client can look like many addresses: each table that
//!    counts by address is capped (the edge's and the flood defense's at 50,000, new accounts an
//!    hour at handlers/sign_ups.rs `NEW_ID_TABLE_CAP`, which drops its least recently active
//!    address when full rather than lock newcomers out), the room kept for known members and the
//!    allowances by key never look at an address, and views and downloads on the Files page and
//!    the copyright form's daily limit count every circuit as one person (files_counts.rs
//!    `counted_address_of`), so a new circuit is not a new view or a fresh three reports.
//! 8. Misconfigured Tor fails closed: the export line with the old port target makes every onion
//!    request a 400; the new port without the export line makes the door close every connection.
//!
//! The listener binds 127.0.0.1 only ([`listen`]), never configurable, never 0.0.0.0: nothing from
//! the network reaches it, and binding it raises no firewall prompt (CLAUDE.md).

use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, Semaphore};

use crate::relay::audience::Door;
use crate::relay::client_addr;

/// The setting that opens the onion door: a port number. The relay then also listens on
/// `127.0.0.1` at that port for Tor's onion service, every connection there carrying a PROXY line
/// (`HiddenServicePort 80 127.0.0.1:<ONION_PORT>` and `HiddenServiceExportCircuitID haproxy` in the
/// torrc; scripts/tor-onion-setup.sh writes both). Unset: no onion door.
pub const ONION_PORT_ENV: &str = "ONION_PORT";

/// The longest PROXY version 1 line, CRLF included (proxy-protocol.txt section 2.1: "If the CRLF
/// sequence is not found in the first 107 characters, the receiver should declare the line
/// invalid").
pub const HEADER_MAX: usize = 107;

/// How long a connection to the door has to send its line. Tor writes it the moment it connects
/// (the spec asks a sender to send it "immediately and at once"), and the spec's lowest bound for a
/// receiver's limit is 3 seconds, to cover a TCP retransmit.
pub const HEADER_WITHIN: Duration = Duration::from_secs(5);

/// Connections waiting for their line at once; past it a new one is closed at once. Tor's lines
/// arrive at once, so this many waiting means something on this computer is holding them open.
pub const PENDING_MAX: usize = 256;

/// One circuit to the onion service: the address Tor's PROXY line gave it, in
/// `fc00:dead:beef:4dad::/96` (client_addr.rs `TOR_CIRCUITS`). The door's connection info, read by
/// the edge (ip_limit.rs) and nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnionCircuit(Ipv6Addr);

impl OnionCircuit {
    /// The circuit at `address`, when it is in Tor's circuit range.
    pub fn at(address: Ipv6Addr) -> Option<OnionCircuit> {
        client_addr::is_tor_circuit(IpAddr::V6(address)).then_some(OnionCircuit(address))
    }

    /// The address it is counted by.
    pub fn address(self) -> Ipv6Addr {
        self.0
    }

    /// Tor's global circuit identifier: the address's last 32 bits (tor(1)).
    pub fn number(self) -> u32 {
        (u128::from(self.0) & 0xffff_ffff) as u32
    }
}

/// Why a connection to the door was closed without a word (for the log; nothing is sent back).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// No line within [`HEADER_WITHIN`], or the connection ended before its line did.
    NoLine,
    /// [`HEADER_MAX`] bytes and no line end.
    TooLong,
    /// A byte that is not printable US-ASCII before the CRLF (a lone CR or LF included).
    BadByte,
    /// Not `PROXY TCP6 <source> <destination> <port> <port>\r\n` exactly.
    NotTheFormat,
    /// A `TCP4` or `UNKNOWN` line: Tor sends TCP6, and only a circuit is counted here.
    NotTcp6,
    /// A source address outside Tor's circuit range.
    NotACircuit,
}

/// An IPv6 address as a PROXY line writes it: hex digits and colons only (no dotted IPv4 tail, no
/// zone), at most 39 characters, and a valid address.
fn v6(text: &str) -> Option<Ipv6Addr> {
    let shaped = !text.is_empty() && text.len() <= 39 && text.bytes().all(|b| b.is_ascii_hexdigit() || b == b':');
    shaped.then(|| text.parse().ok()).flatten()
}

/// A port as a PROXY line writes it: decimal, no leading zero ("Heading zeroes are not
/// permitted"), at most 65535.
fn port(text: &str) -> Option<u16> {
    let shaped = !text.is_empty() && text.len() <= 5 && text.bytes().all(|b| b.is_ascii_digit()) && (text == "0" || !text.starts_with('0'));
    shaped.then(|| text.parse().ok()).flatten()
}

/// The circuit a whole PROXY line names (`line` ends with its CRLF), or why it was refused. Strict
/// on purpose: the spec says "Any sequence which does not exactly match the protocol must be
/// discarded and cause the receiver to abort the connection".
pub fn parse_line(line: &[u8]) -> Result<OnionCircuit, Refused> {
    if line.len() > HEADER_MAX {
        return Err(Refused::TooLong);
    }
    let Some(body) = line.strip_suffix(b"\r\n") else {
        return Err(Refused::NotTheFormat);
    };
    if !body.iter().all(|b| (0x20..=0x7e).contains(b)) {
        return Err(Refused::BadByte);
    }
    let text = std::str::from_utf8(body).map_err(|_| Refused::BadByte)?;
    let fields: Vec<&str> = text.split(' ').collect();
    match fields.as_slice() {
        ["PROXY", "TCP6", source, destination, from, to] => {
            let (Some(source), Some(_), Some(_), Some(_)) = (v6(source), v6(destination), port(from), port(to)) else {
                return Err(Refused::NotTheFormat);
            };
            OnionCircuit::at(source).ok_or(Refused::NotACircuit)
        }
        ["PROXY", "TCP4" | "UNKNOWN", ..] => Err(Refused::NotTcp6),
        _ => Err(Refused::NotTheFormat),
    }
}

/// Read one PROXY line from `stream`, one byte at a time (so nothing past it is taken), and the
/// circuit it names. The caller bounds the time ([`HEADER_WITHIN`]).
pub async fn read_line<R: tokio::io::AsyncRead + Unpin>(stream: &mut R) -> Result<OnionCircuit, Refused> {
    let mut line = Vec::with_capacity(HEADER_MAX);
    loop {
        let mut byte = [0u8; 1];
        if !matches!(stream.read(&mut byte).await, Ok(1)) {
            return Err(Refused::NoLine);
        }
        line.push(byte[0]);
        if byte[0] == b'\n' {
            return parse_line(&line);
        }
        if line.len() >= HEADER_MAX {
            return Err(Refused::TooLong);
        }
    }
}

/// The door's connections that sent a valid line, handed to the HTTP server one at a time with
/// their circuit (an `axum::serve::Listener`). Each line is read in a task of its own, so a slow
/// connection never holds up the next.
pub struct OnionListener {
    ready: mpsc::Receiver<(TcpStream, OnionCircuit)>,
}

impl OnionListener {
    /// Take connections from `tcp` (bound by [`listen`]): each must send its line within
    /// [`HEADER_WITHIN`], at most [`PENDING_MAX`] waiting at once.
    pub fn from_tcp(tcp: TcpListener) -> OnionListener {
        let (tx, ready) = mpsc::channel(64);
        let waiting = Arc::new(Semaphore::new(PENDING_MAX));
        tokio::spawn(async move {
            loop {
                let (mut stream, peer) = match tcp.accept().await {
                    Ok(accepted) => accepted,
                    Err(e) => {
                        // As axum's own listener: a connection that failed as it opened is that
                        // connection's problem; anything else (out of file handles) waits a second.
                        if !matches!(e.kind(), std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::ConnectionAborted | std::io::ErrorKind::ConnectionReset) {
                            tracing::warn!("Onion door: could not take a connection ({e})");
                            tokio::time::sleep(Duration::from_secs(1)).await;
                        }
                        continue;
                    }
                };
                // Bound to 127.0.0.1, so only this computer reaches it; said again here.
                if !peer.ip().is_loopback() {
                    continue;
                }
                let Ok(slot) = waiting.clone().try_acquire_owned() else {
                    tracing::debug!("Onion door: {PENDING_MAX} connections already waiting for their line; closed a new one");
                    continue;
                };
                let tx = tx.clone();
                tokio::spawn(async move {
                    let read = tokio::time::timeout(HEADER_WITHIN, read_line(&mut stream)).await;
                    drop(slot);
                    match read {
                        Ok(Ok(circuit)) => {
                            let _ = tx.send((stream, circuit)).await;
                        }
                        Ok(Err(why)) => tracing::debug!("Onion door: closed a connection ({why:?})"),
                        Err(_) => tracing::debug!("Onion door: closed a connection ({:?})", Refused::NoLine),
                    }
                });
            }
        });
        OnionListener { ready }
    }
}

impl axum::serve::Listener for OnionListener {
    type Io = TcpStream;
    type Addr = OnionCircuit;

    async fn accept(&mut self) -> (TcpStream, OnionCircuit) {
        match self.ready.recv().await {
            Some(ready) => ready,
            // The accepting task is gone (it never ends while the runtime runs): nothing more comes.
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> std::io::Result<OnionCircuit> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "the onion door's connections are circuits, not a local address"))
    }
}

impl axum::extract::connect_info::Connected<axum::serve::IncomingStream<'_, OnionListener>> for OnionCircuit {
    fn connect_info(stream: axum::serve::IncomingStream<'_, OnionListener>) -> Self {
        *stream.remote_addr()
    }
}

/// The onion door's port from its setting `text` ([`ONION_PORT_ENV`]), on a relay listening at
/// `main` with the owner's door at `owner` (if any): None when unset or blank; an error, naming the
/// setting, for a value that is not a port or is one the relay already listens on (a bad value
/// stops the start, as BIND_ADDRESS's does, rather than leave Tor pointed at nothing).
pub fn port_setting(text: Option<&str>, main: u16, owner: Option<u16>) -> Result<Option<u16>, String> {
    let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
        return Ok(None);
    };
    let port = text.parse::<u16>().ok().filter(|p| *p != 0).ok_or_else(|| format!("{ONION_PORT_ENV}={text:?} is not a port number (1 to 65535)"))?;
    if port == main || Some(port) == owner {
        return Err(format!(
            "{ONION_PORT_ENV}={port} is a port the relay already listens on (PORT or OWNER_PORT); the onion door needs one of its own"
        ));
    }
    Ok(Some(port))
}

/// Listen for the onion door on `127.0.0.1:port`, never another address. A port that cannot be
/// had stops the start, naming the setting.
pub async fn listen(port: u16) -> TcpListener {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    TcpListener::bind(addr).await.unwrap_or_else(|e| {
        panic!("Cannot listen on {addr}, the onion door ({ONION_PORT_ENV}): {e}. Another program may already be using port {port}.")
    })
}

/// Serve `router` on the onion door `tcp`: every request and socket through it carries the door
/// (`Door::Onion`, set by the outermost layer, which no client can write) and its circuit (the
/// connection info), and the edge counts it by that circuit alone. The task runs until the runtime
/// drops.
pub fn serve(tcp: TcpListener, router: Router) {
    if let Ok(at) = tcp.local_addr() {
        tracing::info!("Onion door: {at} (Tor's onion service, each circuit its own address in {})", client_addr::TOR_CIRCUITS_TEXT);
    }
    let router = router.layer(axum::Extension(Door::Onion));
    let door = OnionListener::from_tcp(tcp);
    tokio::spawn(async move {
        let _ = axum::serve(door, router.into_make_service_with_connect_info::<OnionCircuit>()).await;
    });
}

#[cfg(test)]
#[path = "onion_tests.rs"]
mod tests;
