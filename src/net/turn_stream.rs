//! TURN over TCP and TLS for the desktop's call relay client (`mod turn` in src/net/webrtc.rs):
//! how a call gets through a network that blocks UDP or lets only web traffic out (2026-12-08;
//! docs/design/mobile-pilot.md C3; the comparison of the ways to do it, with its sources, in
//! docs/reference/research/2026-12-08-calls-over-443/).
//!
//! The server offers its call relay at two addresses: `turn:<host>:3478?transport=udp`, the usual
//! one, and, when its owner set it up, `turns:<name>:443?transport=tcp`, the same relay reached
//! over TLS on the port web pages use (nginx ends the TLS and passes plain TURN to the relay,
//! src/relay/call_stream.rs). The client starts on UDP; when the relay has not answered over UDP
//! for [`STREAM_AFTER`](crate::net::webrtc::turn::STREAM_AFTER), it opens this stream and carries
//! every TURN message down it instead. Only the leg between this device and the server changes:
//! the voice inside is the same DTLS-SRTP, sealed end to end, and the server relays it exactly as
//! before.
//!
//! A [`StreamLink`] is opened on a helper thread ([`StreamLink::connect`] blocks: name lookup,
//! TCP, the TLS handshake), then lives on the call loop's thread, NONBLOCKING like the loop's UDP
//! socket (the loop never waits on a receive with a timeout, webrtc.rs step C). Messages are framed
//! as RFC 8656 section 12.5 says: a STUN message is 20 bytes plus its length; ChannelData is 4 bytes
//! plus its length, padded to a multiple of four on a stream.

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use humanity_protocol::http_client::rustls;

/// How long opening the stream may take: the name lookup aside, the TCP connection and the TLS
/// handshake, each.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
/// Bytes waiting to go out before a new message is dropped whole, as a lost datagram would be (a
/// network that stalls must not grow the queue without end; audio that late is no use).
pub const OUT_LIMIT: usize = 256 * 1024;
/// The largest message the server may send down the stream (its own limit is about 8.7 KB).
const MAX_FRAME: usize = 16 * 1024;
/// The STUN magic cookie (RFC 5389 section 6).
const MAGIC_COOKIE: u32 = 0x2112_A442;

/// Where the stream route goes: the host (its name, which the TLS certificate must carry), the port,
/// and whether it is TLS (`turns:`) or plain TCP (`turn:...?transport=tcp`, used by tests on
/// 127.0.0.1, where there is no nginx).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamRoute {
    pub host: String,
    pub port: u16,
    pub tls: bool,
}

impl StreamRoute {
    /// A `turns:host[:port][?transport=tcp]` (TLS, port 5349 when none is named, RFC 7065) or
    /// `turn:host[:port]?transport=tcp` (plain TCP, port 3478) address; None for a UDP one or
    /// anything else.
    pub fn from_url(url: &str) -> Option<StreamRoute> {
        let (rest, tls, default_port) = if let Some(r) = url.strip_prefix("turns:") {
            (r, true, 5349)
        } else if let Some(r) = url.strip_prefix("turn:") {
            (r, false, 3478)
        } else {
            return None;
        };
        let (addr, query) = match rest.split_once('?') {
            Some((a, q)) => (a, Some(q)),
            None => (rest, None),
        };
        let transport = query.and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("transport=")));
        match (tls, transport) {
            // TURN over TLS runs over TCP; a `turns:` address for UDP would be DTLS, which no client
            // here speaks.
            (true, None) => {}
            (_, Some(t)) if t.eq_ignore_ascii_case("tcp") => {}
            _ => return None,
        }
        let (host, port) = match addr.rfind(']') {
            Some(end) => {
                let host = addr.get(1..end)?;
                let port = match addr[end + 1..].strip_prefix(':') {
                    Some(p) => p.parse().ok()?,
                    None => default_port,
                };
                (host.to_string(), port)
            }
            None => match addr.rsplit_once(':') {
                Some((h, p)) => (h.to_string(), p.parse().ok()?),
                None => (addr.to_string(), default_port),
            },
        };
        (!host.is_empty()).then_some(StreamRoute { host, port, tls })
    }
}

/// The app's TLS configuration for the stream: rustls with the project's one provider and the
/// Mozilla roots, offering ALPN "stun.turn" (humanity_protocol::http_client::turn_tls_config).
/// Built once; nothing in it changes while the app runs, so it cannot go stale.
pub fn tls_config() -> Arc<rustls::ClientConfig> {
    static CONFIG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    CONFIG.get_or_init(|| Arc::new(humanity_protocol::http_client::turn_tls_config())).clone()
}

/// The size of the first whole message at the start of `buf`: `Ok(Some(n))` once its `n` bytes
/// (padding included) are there, `Ok(None)` while more are needed, `Err` for bytes that are not TURN
/// or a message larger than [`MAX_FRAME`]. The same rules as the relay's (src/relay/call_stream.rs;
/// the desktop does not reach into the relay's code, docs/crates layering).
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
    if kind == 0 && (len % 4 != 0 || (buf.len() >= 8 && u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) != MAGIC_COOKIE)) {
        return Err(());
    }
    let whole = if kind == 0 { 20 + len } else { (4 + len + 3) & !3 };
    if whole > MAX_FRAME {
        return Err(());
    }
    Ok((buf.len() >= whole).then_some(whole))
}

/// One TURN message as it goes down a stream: ChannelData padded with zeros to a multiple of four
/// bytes ("MUST be padded", RFC 8656 section 12.5); a STUN message already is one.
fn framed(msg: &[u8]) -> Vec<u8> {
    let mut v = msg.to_vec();
    if v.first().is_some_and(|b| (0x40..=0x7F).contains(b)) {
        while v.len() % 4 != 0 {
            v.push(0);
        }
    }
    v
}

/// An open TURN stream to the server: the TCP connection, the TLS on it (None for plain TCP), the
/// bytes read but not yet cut into messages, and the bytes waiting to be written.
pub struct StreamLink {
    sock: TcpStream,
    tls: Option<rustls::ClientConnection>,
    inbuf: Vec<u8>,
    outbuf: Vec<u8>,
    closed: bool,
}

impl StreamLink {
    /// Open the stream to `route`: look its host up, connect over TCP (each address in turn), and for
    /// a TLS route complete the handshake with `config` (the certificate must be valid for the
    /// host). BLOCKS for up to [`CONNECT_TIMEOUT`] a step, so it runs on a helper thread; the link
    /// it returns is nonblocking.
    pub fn connect(route: &StreamRoute, config: Arc<rustls::ClientConfig>) -> io::Result<StreamLink> {
        let addrs: Vec<SocketAddr> = (route.host.as_str(), route.port).to_socket_addrs()?.collect();
        let mut last = io::Error::new(io::ErrorKind::NotFound, format!("{} has no address", route.host));
        let mut sock = None;
        for a in addrs {
            match TcpStream::connect_timeout(&a, CONNECT_TIMEOUT) {
                Ok(s) => {
                    sock = Some(s);
                    break;
                }
                Err(e) => last = e,
            }
        }
        let mut sock = sock.ok_or(last)?;
        // Audio: never hold a small message back to fill a segment.
        sock.set_nodelay(true)?;
        let tls = if route.tls {
            let name = rustls::pki_types::ServerName::try_from(route.host.clone())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
            let mut conn = rustls::ClientConnection::new(config, name).map_err(io::Error::other)?;
            sock.set_read_timeout(Some(CONNECT_TIMEOUT))?;
            sock.set_write_timeout(Some(CONNECT_TIMEOUT))?;
            while conn.is_handshaking() {
                conn.complete_io(&mut sock)?;
            }
            sock.set_read_timeout(None)?;
            sock.set_write_timeout(None)?;
            // Every message is drained into `outbuf` as it is written, so rustls's own buffer stays
            // empty and its limit can never cut a message in two.
            conn.set_buffer_limit(None);
            Some(conn)
        } else {
            None
        };
        sock.set_nonblocking(true)?;
        Ok(StreamLink { sock, tls, inbuf: Vec::new(), outbuf: Vec::new(), closed: false })
    }

    /// Whether the connection ended (the server closed it, an error, or bytes that are not TURN).
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Send one TURN message (padded as a stream needs). Written at once as far as the socket takes
    /// it; the rest waits for the next [`poll`](Self::poll). Returns false when it was dropped: the
    /// link is closed, or [`OUT_LIMIT`] bytes are already waiting.
    pub fn send(&mut self, msg: &[u8]) -> bool {
        if self.closed || self.outbuf.len() >= OUT_LIMIT {
            return false;
        }
        let frame = framed(msg);
        match &mut self.tls {
            None => self.outbuf.extend_from_slice(&frame),
            Some(conn) => {
                if conn.writer().write_all(&frame).is_err() {
                    self.closed = true;
                    return false;
                }
                self.drain_tls();
            }
        }
        self.flush();
        true
    }

    /// Write what waits, read what has come, and return every whole message read (ChannelData with
    /// its padding, which the TURN client ignores). Never blocks.
    pub fn poll(&mut self) -> Vec<Vec<u8>> {
        self.flush();
        let mut chunk = [0u8; 8192];
        while !self.closed {
            match self.sock.read(&mut chunk) {
                Ok(0) => self.closed = true,
                Ok(n) => self.take(&chunk[..n]),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => self.closed = true,
            }
        }
        // A TLS record read may need an answer (a key update).
        self.drain_tls();
        self.flush();
        let mut out = Vec::new();
        loop {
            match frame_len(&self.inbuf) {
                Ok(Some(n)) => out.push(self.inbuf.drain(..n).collect()),
                Ok(None) => break,
                Err(()) => {
                    log::debug!("WebRTC TURN stream: the server sent bytes that are not TURN; closing");
                    self.closed = true;
                    break;
                }
            }
        }
        out
    }

    /// Bytes read off the socket: through TLS when there is TLS, into `inbuf` as plain TURN.
    fn take(&mut self, mut bytes: &[u8]) {
        let Some(conn) = &mut self.tls else {
            self.inbuf.extend_from_slice(bytes);
            return;
        };
        while !bytes.is_empty() {
            match conn.read_tls(&mut bytes) {
                Ok(0) => break,
                Ok(_) => {}
                Err(_) => {
                    self.closed = true;
                    return;
                }
            }
            if let Err(e) = conn.process_new_packets() {
                log::debug!("WebRTC TURN stream: TLS error {e}; closing");
                self.closed = true;
                return;
            }
            let mut plain = [0u8; 8192];
            loop {
                match conn.reader().read(&mut plain) {
                    // The server said it is closing (close_notify).
                    Ok(0) => {
                        self.closed = true;
                        break;
                    }
                    Ok(n) => self.inbuf.extend_from_slice(&plain[..n]),
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(_) => {
                        self.closed = true;
                        break;
                    }
                }
            }
        }
    }

    /// Move the TLS records rustls has ready into `outbuf` (a Vec never blocks).
    fn drain_tls(&mut self) {
        if let Some(conn) = &mut self.tls {
            while conn.wants_write() {
                if conn.write_tls(&mut self.outbuf).is_err() {
                    self.closed = true;
                    return;
                }
            }
        }
    }

    /// Write as much of `outbuf` as the socket takes now.
    fn flush(&mut self) {
        while !self.closed && !self.outbuf.is_empty() {
            match self.sock.write(&self.outbuf) {
                Ok(0) => self.closed = true,
                Ok(n) => {
                    self.outbuf.drain(..n);
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => self.closed = true,
            }
        }
    }
}

#[cfg(test)]
#[path = "turn_stream_tests.rs"]
mod tests;
