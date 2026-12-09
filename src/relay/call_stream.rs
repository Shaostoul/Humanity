//! TURN over TCP for the call forwarder: how a call gets through a network that lets only web
//! traffic out (2026-12-08; docs/design/mobile-pilot.md C3; the comparison of the ways to do it,
//! with its sources, in docs/reference/research/2026-12-08-calls-over-443/).
//!
//! # Why
//!
//! Some networks block UDP, or let nothing out but web traffic (TCP to port 443): some phone plans,
//! captive portals, office and school Wi-Fi. The forwarder (call_forwarder.rs) speaks UDP on port
//! 3478, so a call from such a network could not connect at all. Every browser, and the desktop
//! app's own TURN client (src/net/turn_stream.rs), can also speak TURN over TLS: RFC 8656 section
//! 3.1 lets the client reach the server over UDP, TCP or TLS-over-TCP, while the relayed side stays
//! UDP (here only the forwarder's own virtual addresses, so nothing about it changes).
//!
//! # How a caller reaches this listener
//!
//! nginx owns port 443. Its stream module reads the name a TLS connection asks for (SNI) without
//! ending the TLS (`ssl_preread`) and sends the forwarder's own name (`TURN_TLS_HOST`, such as
//! turn.united-humanity.us) to a second stream server, which ends the TLS with the site's
//! certificate and passes plain TURN over TCP here, on 127.0.0.1, with the caller's real address in a
//! PROXY protocol header first (version 1, the text one nginx 1.26 sends; version 2 is read too).
//! Every other name goes on to the web pages as before (scripts/nginx/humanity-stream.conf).
//!
//! # What is the same, and what a stream adds
//!
//! Every message goes through the one [`Forwarder`](crate::relay::call_forwarder::Forwarder), so
//! the rules are its rules: credentials for one room or call, data only between allocations of the
//! same one, the budgets. A stream adds three things: framing (RFC 8656 section 12.5: a STUN message
//! is 20 bytes plus its length; ChannelData is 4 bytes plus its length, padded to a multiple of four
//! over a stream; [`frame_len`]), the caller's address from the PROXY header, believed only from a
//! connection made on this computer, which is nginx ([`trusts_proxy_from`]), and an allocation that
//! ends when its connection closes.
//!
//! # Limits
//!
//! [`MAX_CONNECTIONS`] at once and [`MAX_PER_IP`] from one caller's address; closed after [`IDLE`]
//! with nothing from the caller (a call sends audio and ICE checks every few seconds, a muted one
//! still its checks); a message larger than [`MAX_FRAME`] or bytes that are not TURN close the
//! connection; at most [`OUT_QUEUE`] messages wait for a caller who reads slowly, and past that they
//! are dropped as lost datagrams would be.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::OwnedReadHalf;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

use crate::relay::call_forwarder::{StreamEvent, MAX_DATA};
use crate::relay::stun_wire::{canonical, MAGIC_COOKIE};

/// Stream connections at once, in total. Past it a new connection is closed at once.
pub const MAX_CONNECTIONS: usize = 4000;
/// Stream connections from one caller's address at once (the same as the forwarder's allocations
/// per address: a household behind one router shares one).
pub const MAX_PER_IP: usize = 64;
/// A connection that brings nothing for this long is closed. A call brings audio every 20 ms and ICE
/// checks every few seconds even while muted; TURN refreshes come every few minutes on top.
pub const IDLE: Duration = Duration::from_secs(120);
/// How long nginx's PROXY header may take to arrive (it is the first thing nginx writes).
pub const PROXY_WAIT: Duration = Duration::from_secs(5);
/// The largest message a stream may carry: the most data the forwarder passes in one message, and
/// room for the STUN header and attributes around it. Anything larger closes the connection.
pub const MAX_FRAME: usize = MAX_DATA + 512;
/// Messages waiting to go down one connection. Past it they are dropped, as datagrams are lost.
pub const OUT_QUEUE: usize = 256;
/// Messages from every connection waiting for the forwarder's loop. A connection waits its turn
/// (it stops reading) when this is full, so a flood slows the flooder's own connection.
pub const EVENTS_QUEUE: usize = 4096;
/// The longest PROXY version 1 line (the protocol's own bound, "PROXY UNKNOWN" with both IPv6
/// addresses and ports, CR LF included).
const PROXY_V1_MAX: usize = 107;
/// The PROXY version 2 signature.
const PROXY_V2_SIG: [u8; 12] = [0x0D, 0x0A, 0x0D, 0x0A, 0x00, 0x0D, 0x0A, 0x51, 0x55, 0x49, 0x54, 0x0A];
/// The most a version 2 header may carry after its first 16 bytes (addresses and TLVs).
const PROXY_V2_MAX_REST: usize = 512;

/// The address callers are given for this route: `turns:<host>:<port>?transport=tcp` (RFC 7065).
pub fn tls_url(host: &str, port: u16) -> String {
    format!("turns:{host}:{port}?transport=tcp")
}

/// The size of the first whole message at the start of `buf`: `Ok(Some(n))` when its `n` bytes are
/// all there, `Ok(None)` while more are needed, `Err` for bytes that are not TURN (a first byte
/// whose top two bits are neither 00, a STUN message, nor 01, ChannelData; a STUN length that is not
/// a multiple of four, or no magic cookie) or a message larger than [`MAX_FRAME`]. RFC 8656 section
/// 12.5: "Over TCP and TLS-over-TCP, the ChannelData message MUST be padded to a multiple of four
/// bytes", and the padding "is not reflected in the length field".
pub fn frame_len(buf: &[u8]) -> Result<Option<usize>, ()> {
    let Some(&first) = buf.first() else { return Ok(None) };
    let kind = first >> 6;
    if kind > 1 {
        return Err(());
    }
    if buf.len() < 4 {
        return Ok(None);
    }
    let len = u16::from_be_bytes([buf[2], buf[3]]) as usize;
    if kind == 0 {
        if len % 4 != 0 {
            return Err(());
        }
        if buf.len() >= 8 && u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) != MAGIC_COOKIE {
            return Err(());
        }
    }
    let whole = if kind == 0 { 20 + len } else { (4 + len + 3) & !3 };
    if whole > MAX_FRAME {
        return Err(());
    }
    Ok((buf.len() >= whole).then_some(whole))
}

/// A ChannelData message for a stream: padded with zeros to a multiple of four bytes (STUN messages
/// already are one). The forwarder builds every message as for UDP, unpadded.
pub fn pad_for_stream(msg: &mut Vec<u8>) {
    if msg.first().is_some_and(|b| (0x40..=0x7F).contains(b)) {
        while msg.len() % 4 != 0 {
            msg.push(0);
        }
    }
}

/// A PROXY protocol header (version 1 or 2) at the start of `buf`: `Ok(Some((caller, n)))` once its
/// `n` bytes are all there, where `caller` is the address it names, or None when it names none (a
/// version 1 `UNKNOWN`, a version 2 `LOCAL` such as a health check: the socket's own address is
/// kept); `Ok(None)` while more bytes are needed; `Err` for anything malformed.
pub fn proxy_header(buf: &[u8]) -> Result<Option<(Option<SocketAddr>, usize)>, ()> {
    if buf.first() == Some(&b'P') {
        return proxy_v1(buf);
    }
    let sig = buf.len().min(PROXY_V2_SIG.len());
    if buf[..sig] != PROXY_V2_SIG[..sig] {
        return Err(());
    }
    if buf.len() < 16 {
        return Ok(None);
    }
    let rest = u16::from_be_bytes([buf[14], buf[15]]) as usize;
    if buf[12] >> 4 != 2 || rest > PROXY_V2_MAX_REST {
        return Err(());
    }
    let whole = 16 + rest;
    if buf.len() < whole {
        return Ok(None);
    }
    let body = &buf[16..whole];
    let caller = match (buf[12] & 0x0F, buf[13]) {
        // LOCAL: the proxy speaking for itself.
        (0x0, _) => None,
        // PROXY over TCP on IPv4: source address, destination address, source port, destination port.
        (0x1, 0x11) if body.len() >= 12 => {
            let ip = Ipv4Addr::new(body[0], body[1], body[2], body[3]);
            Some(SocketAddr::new(IpAddr::V4(ip), u16::from_be_bytes([body[8], body[9]])))
        }
        (0x1, 0x21) if body.len() >= 36 => {
            let mut a = [0u8; 16];
            a.copy_from_slice(&body[..16]);
            Some(SocketAddr::new(IpAddr::V6(Ipv6Addr::from(a)), u16::from_be_bytes([body[32], body[33]])))
        }
        // Another family (UNIX sockets, UDP): nothing this listener can use as a caller's address.
        (0x1, _) => None,
        _ => return Err(()),
    };
    Ok(Some((caller, whole)))
}

/// A PROXY version 1 line: `PROXY TCP4 <src> <dst> <sport> <dport>\r\n` (or `TCP6`, or `UNKNOWN`).
fn proxy_v1(buf: &[u8]) -> Result<Option<(Option<SocketAddr>, usize)>, ()> {
    let prefix = b"PROXY ";
    let head = buf.len().min(prefix.len());
    if buf[..head] != prefix[..head] {
        return Err(());
    }
    let Some(end) = buf.windows(2).take(PROXY_V1_MAX - 1).position(|w| w == b"\r\n") else {
        return if buf.len() >= PROXY_V1_MAX { Err(()) } else { Ok(None) };
    };
    let line = std::str::from_utf8(&buf[prefix.len()..end]).map_err(|_| ())?;
    let parts: Vec<&str> = line.split(' ').collect();
    let caller = match parts.as_slice() {
        ["UNKNOWN", ..] => None,
        [family @ ("TCP4" | "TCP6"), src, _dst, sport, _dport] => {
            let ip: IpAddr = src.parse().map_err(|_| ())?;
            if (*family == "TCP4") != ip.is_ipv4() {
                return Err(());
            }
            Some(SocketAddr::new(ip, sport.parse().map_err(|_| ())?))
        }
        _ => return Err(()),
    };
    Ok(Some((caller, end + 2)))
}

/// Whether a PROXY header from a connection made by `peer` is believed. Only from this computer:
/// nginx, which writes the caller's address there. From anywhere else it would let a caller claim
/// any address and slip past the limits per address, so it is never read (its bytes are not TURN
/// and close the connection).
pub fn trusts_proxy_from(peer: SocketAddr) -> bool {
    canonical(peer).ip().is_loopback()
}

/// The TURN-over-TCP listener, on 127.0.0.1 only (nginx is the one that reaches it; a development
/// relay never raises a firewall prompt). Port 0 asks the system for one (tests).
pub async fn listen(port: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await
}

/// How many connections are open, in total and per caller's address.
#[derive(Default)]
struct Slots {
    held: Mutex<(usize, HashMap<IpAddr, usize>)>,
}

/// One connection's place in [`Slots`], given back when it is dropped.
struct Slot {
    slots: Arc<Slots>,
    ip: Option<IpAddr>,
}

impl Slots {
    /// A place among all connections, if one is free.
    fn take_total(self: &Arc<Self>) -> Option<Slot> {
        let mut held = self.held.lock().unwrap_or_else(|p| p.into_inner());
        if held.0 >= MAX_CONNECTIONS {
            return None;
        }
        held.0 += 1;
        Some(Slot { slots: self.clone(), ip: None })
    }

    /// A place among the connections from `ip`, if one is free.
    fn take_ip(self: &Arc<Self>, ip: IpAddr) -> Option<Slot> {
        let mut held = self.held.lock().unwrap_or_else(|p| p.into_inner());
        let n = held.1.entry(ip).or_insert(0);
        if *n >= MAX_PER_IP {
            return None;
        }
        *n += 1;
        Some(Slot { slots: self.clone(), ip: Some(ip) })
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut held = self.slots.held.lock().unwrap_or_else(|p| p.into_inner());
        match self.ip {
            None => held.0 = held.0.saturating_sub(1),
            Some(ip) => {
                if let Some(n) = held.1.get_mut(&ip) {
                    *n -= 1;
                    if *n == 0 {
                        held.1.remove(&ip);
                    }
                }
            }
        }
    }
}

/// Take connections for as long as the forwarder's loop listens: each one is read and written on a
/// task of its own, and its messages go to the loop as [`StreamEvent`]s.
pub async fn accept_loop(listener: TcpListener, events: mpsc::Sender<StreamEvent>) {
    let slots = Arc::new(Slots::default());
    let mut next_id: u64 = 0;
    loop {
        match listener.accept().await {
            Ok((stream, peer)) => {
                if events.is_closed() {
                    return;
                }
                next_id += 1;
                tokio::spawn(connection(stream, peer, next_id, events.clone(), slots.clone()));
            }
            // Out of file handles, or a connection reset before it was taken: about that one.
            Err(e) => {
                tracing::debug!("call forwarder: TCP accept error {e}");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }
}

/// One stream connection, from accept to close.
async fn connection(mut stream: TcpStream, peer: SocketAddr, id: u64, events: mpsc::Sender<StreamEvent>, slots: Arc<Slots>) {
    let Some(_total) = slots.take_total() else { return };
    // Audio: never hold a small message back to fill a segment.
    let _ = stream.set_nodelay(true);
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let Some(addr) = caller_address(&mut stream, peer, &mut buf).await else { return };
    let Some(_per_ip) = slots.take_ip(addr.ip()) else { return };
    let (mut rd, mut wr) = stream.into_split();
    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(OUT_QUEUE);
    if events.send(StreamEvent::Open { id, addr, tx }).await.is_err() {
        return;
    }
    let writer = tokio::spawn(async move {
        while let Some(mut msg) = rx.recv().await {
            pad_for_stream(&mut msg);
            if wr.write_all(&msg).await.is_err() {
                break;
            }
        }
        let _ = wr.shutdown().await;
    });
    read_frames(&mut rd, &mut buf, id, &events).await;
    let _ = events.send(StreamEvent::Closed { id }).await;
    // A caller who stopped reading could hold the writer in a write forever.
    writer.abort();
}

/// Who the caller is: the address in nginx's PROXY header when the connection came from this
/// computer and starts with one, else the connection's own address. None closes the connection (a
/// header that is malformed or never finishes). Bytes read past the header stay in `buf`.
async fn caller_address(stream: &mut TcpStream, peer: SocketAddr, buf: &mut Vec<u8>) -> Option<SocketAddr> {
    let peer = canonical(peer);
    if !trusts_proxy_from(peer) {
        return Some(peer);
    }
    let deadline = tokio::time::Instant::now() + PROXY_WAIT;
    let mut chunk = [0u8; 512];
    loop {
        if let Some(&first) = buf.first() {
            // A connection on this computer that starts with TURN itself (a test, a client on the
            // server) has no header. 'P' cannot start TURN here: ChannelData needs a channel first.
            if first != b'P' && first != PROXY_V2_SIG[0] {
                return Some(peer);
            }
            match proxy_header(buf) {
                Ok(Some((said, n))) => {
                    buf.drain(..n);
                    return Some(said.map(canonical).unwrap_or(peer));
                }
                Ok(None) => {}
                Err(()) => return None,
            }
        }
        match tokio::time::timeout_at(deadline, stream.read(&mut chunk)).await {
            Ok(Ok(n)) if n > 0 => buf.extend_from_slice(&chunk[..n]),
            _ => return None,
        }
    }
}

/// Read whole messages off the connection and hand each to the forwarder's loop, until the caller
/// closes it, goes quiet for [`IDLE`], or sends something that is not TURN.
async fn read_frames(rd: &mut OwnedReadHalf, buf: &mut Vec<u8>, id: u64, events: &mpsc::Sender<StreamEvent>) {
    let mut chunk = [0u8; 4096];
    loop {
        loop {
            match frame_len(buf) {
                Ok(Some(n)) => {
                    let bytes: Vec<u8> = buf.drain(..n).collect();
                    if events.send(StreamEvent::Frame { id, bytes }).await.is_err() {
                        return;
                    }
                }
                Ok(None) => break,
                Err(()) => return,
            }
        }
        match tokio::time::timeout(IDLE, rd.read(&mut chunk)).await {
            Ok(Ok(n)) if n > 0 => buf.extend_from_slice(&chunk[..n]),
            _ => return,
        }
    }
}

#[cfg(test)]
#[path = "call_stream_tests.rs"]
mod tests;
