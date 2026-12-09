// Child of turn_stream.rs (#[path]): the stream route read from the server's addresses, the
// framing, and a StreamLink against a loopback server over plain TCP and over TLS, every listener
// on 127.0.0.1 (never 0.0.0.0: a test that listens on every interface raises a Windows Firewall
// prompt, CLAUDE.md). The TLS server stands in for nginx: it ends the TLS and handles TURN frames.

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Instant;

/// A STUN Binding request (its header only: type, length 0, the magic cookie, a transaction id).
fn stun_message() -> Vec<u8> {
    let mut m = vec![0x00, 0x01, 0x00, 0x00];
    m.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    m.extend_from_slice(&[7u8; 12]);
    m
}

/// ChannelData on channel 0x4001 carrying `data`, unpadded (as over UDP).
fn channel_data(data: &[u8]) -> Vec<u8> {
    let mut m = vec![0x40, 0x01];
    m.extend_from_slice(&(data.len() as u16).to_be_bytes());
    m.extend_from_slice(data);
    m
}

/// The server's addresses read into the stream route: `turns:` is TLS (5349 when no port is named,
/// RFC 7065), `turn:?transport=tcp` plain TCP; a UDP address, or `turns:` for UDP, is none.
///
/// Seen red 2026-12-08 with `from_url` taking a `turn:` address with no transport (which means UDP)
/// as a TCP route: "a UDP address is no stream route: left: Some(StreamRoute { host: \"relay.example\",
/// port: 3478, tls: false }), right: None".
#[test]
fn the_stream_route_is_read_from_the_servers_addresses() {
    let route = |h: &str, p, tls| Some(StreamRoute { host: h.into(), port: p, tls });
    assert_eq!(StreamRoute::from_url("turns:turn.example.org:443?transport=tcp"), route("turn.example.org", 443, true));
    assert_eq!(StreamRoute::from_url("turns:turn.example.org"), route("turn.example.org", 5349, true));
    assert_eq!(StreamRoute::from_url("turn:127.0.0.1:40000?transport=tcp"), route("127.0.0.1", 40000, false));
    assert_eq!(StreamRoute::from_url("turn:[::1]:40000?transport=TCP"), route("::1", 40000, false));
    assert_eq!(StreamRoute::from_url("turn:relay.example:3478"), None, "a UDP address is no stream route");
    assert_eq!(StreamRoute::from_url("turn:relay.example:3478?transport=udp"), None);
    assert_eq!(StreamRoute::from_url("turns:relay.example:443?transport=udp"), None, "TURN over DTLS is not spoken here");
    assert_eq!(StreamRoute::from_url("stun:relay.example:3478"), None);
    assert_eq!(StreamRoute::from_url("turns::443"), None, "no host");
    assert_eq!(StreamRoute::from_url("turns:relay.example:port"), None);
}

/// RFC 8656 section 12.5 on a stream: ChannelData padded to four bytes when sent, cut at its padded
/// length when read; a STUN message is its header plus its length; anything else is not TURN.
///
/// Seen red 2026-12-08 with `framed` leaving ChannelData unpadded: "padded to a multiple of four:
/// left: 9, right: 12".
#[test]
fn messages_are_framed_and_cut_as_turn_over_tcp_says() {
    let cd = framed(&channel_data(b"abcde"));
    assert_eq!(cd.len(), 12, "padded to a multiple of four");
    assert_eq!(frame_len(&cd), Ok(Some(12)));
    assert_eq!(frame_len(&cd[..10]), Ok(None), "its padding is waited for");
    let stun = stun_message();
    assert_eq!(framed(&stun), stun, "a STUN message is never padded");
    assert_eq!(frame_len(&stun), Ok(Some(20)));
    assert_eq!(frame_len(b"HTTP/1.1 400 Bad Request\r\n"), Err(()), "a web answer is not TURN");
    assert_eq!(frame_len(&[0x40, 0x01, 0xFF, 0xFF]), Err(()), "past the largest message");
    let mut no_cookie = stun.clone();
    no_cookie[5] ^= 0xFF;
    assert_eq!(frame_len(&no_cookie), Err(()));
}

/// Poll `link` until `want` messages came or five seconds passed.
fn read_messages(link: &mut StreamLink, want: usize) -> Vec<Vec<u8>> {
    let mut got = Vec::new();
    let until = Instant::now() + Duration::from_secs(5);
    while got.len() < want && Instant::now() < until && !link.is_closed() {
        got.extend(link.poll());
        thread::sleep(Duration::from_millis(5));
    }
    got
}

/// What a loopback echo server read: the raw bytes, for the padding check.
type Seen = std::sync::Arc<std::sync::Mutex<Vec<u8>>>;

/// Echo every whole TURN message read from `io` back down it, keeping the raw bytes in `seen`.
fn echo_frames(io: &mut dyn ReadWrite, seen: Seen) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        match io.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(n) => {
                seen.lock().unwrap().extend_from_slice(&chunk[..n]);
                buf.extend_from_slice(&chunk[..n]);
            }
        }
        while let Ok(Some(n)) = frame_len(&buf) {
            let msg: Vec<u8> = buf.drain(..n).collect();
            if io.write_all(&msg).and_then(|()| io.flush()).is_err() {
                return;
            }
        }
    }
}

trait ReadWrite: Read + Write {}
impl<T: Read + Write> ReadWrite for T {}

/// Over plain TCP (the tests' route to the relay, with no nginx): a STUN message and a ChannelData
/// of odd length go to the server padded and come back whole, and the server closing is seen.
///
/// Seen red 2026-12-08 with `poll` returning before cutting `inbuf` into messages (the bytes read
/// but never handed on): "both messages come back: left: 0, right: 2".
#[test]
fn messages_go_both_ways_over_plain_tcp() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen: Seen = Default::default();
    let seen2 = seen.clone();
    let server = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        echo_frames(&mut s, seen2);
    });
    let route = StreamRoute { host: "127.0.0.1".into(), port, tls: false };
    let mut link = StreamLink::connect(&route, tls_config()).expect("connect over loopback");
    assert!(link.send(&stun_message()));
    assert!(link.send(&channel_data(b"abcde")));
    let got = read_messages(&mut link, 2);
    assert_eq!(got.len(), 2, "both messages come back");
    assert_eq!(got[0], stun_message());
    assert_eq!(got[1], framed(&channel_data(b"abcde")));
    let mut want = stun_message();
    want.extend_from_slice(&framed(&channel_data(b"abcde")));
    assert_eq!(*seen.lock().unwrap(), want, "what went down the wire, padding included");
    drop(link);
    server.join().unwrap();
}

/// A loopback TLS server presenting a certificate for `names`, echoing TURN frames: its port and the
/// root store a client must trust to accept it.
fn tls_echo_server(names: &[&str], seen: Seen) -> (u16, Arc<rustls::RootCertStore>, thread::JoinHandle<Option<Vec<u8>>>) {
    let cert = rcgen::generate_simple_self_signed(names.iter().map(|n| n.to_string()).collect::<Vec<_>>()).expect("a test certificate");
    let der = rustls::pki_types::CertificateDer::from(cert.cert.der().to_vec());
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(cert.signing_key.serialize_der().into());
    let mut config = rustls::ServerConfig::builder_with_provider(humanity_protocol::http_client::crypto_provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![der.clone()], key)
        .unwrap();
    // A TURN server's ALPN name (RFC 7443): agreed only when the client offers it, so the server
    // seeing it proves the client did. (A server listing none agrees nothing, whatever is offered.)
    config.alpn_protocols = vec![b"stun.turn".to_vec()];
    let config = Arc::new(config);
    let mut roots = rustls::RootCertStore::empty();
    roots.add(der).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = thread::spawn(move || {
        let (mut sock, _) = listener.accept().ok()?;
        sock.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        let mut conn = rustls::ServerConnection::new(config).ok()?;
        while conn.is_handshaking() {
            conn.complete_io(&mut sock).ok()?;
        }
        let alpn = conn.alpn_protocol().map(|p| p.to_vec());
        let mut tls = rustls::Stream::new(&mut conn, &mut sock);
        echo_frames(&mut tls, seen);
        alpn.or(Some(Vec::new()))
    });
    (port, Arc::new(roots), handle)
}

/// OVER TLS, as through nginx on port 443: the handshake checks the server's certificate for the
/// route's name, and the same two messages go to the server padded and come back whole through the
/// encryption.
///
/// Seen red 2026-12-08 with `take` feeding the TLS records to rustls without reading the plaintext
/// back out: "both messages come back over TLS: left: 0, right: 2".
#[test]
fn messages_go_both_ways_over_tls() {
    let seen: Seen = Default::default();
    let (port, roots, server) = tls_echo_server(&["localhost"], seen.clone());
    let route = StreamRoute { host: "localhost".into(), port, tls: true };
    let config = Arc::new(humanity_protocol::http_client::turn_tls_config_trusting(roots));
    let mut link = StreamLink::connect(&route, config).expect("a TLS connection to the loopback server");
    assert!(link.send(&stun_message()));
    assert!(link.send(&channel_data(b"abcde")));
    let got = read_messages(&mut link, 2);
    assert_eq!(got.len(), 2, "both messages come back over TLS");
    assert_eq!(got[0], stun_message());
    assert_eq!(got[1], framed(&channel_data(b"abcde")));
    let mut want = stun_message();
    want.extend_from_slice(&framed(&channel_data(b"abcde")));
    assert_eq!(*seen.lock().unwrap(), want, "the server read them padded, inside the TLS");
    drop(link);
    let _ = server.join();
}

/// The TLS route offers ALPN "stun.turn", the name RFC 7443 gives TURN over TLS, so a server that
/// shares port 443 by ALPN, or checks it, knows the connection is TURN.
///
/// Seen red 2026-12-08 twice: with the test server listing no ALPN name (so none could be agreed,
/// whatever the client offered; the server now lists "stun.turn" as a TURN server would): "the ALPN
/// name RFC 7443 gives TURN: left: Some([]), right: Some([115, 116, 117, 110, 46, 116, 117, 114,
/// 110])"; and with the client offering no ALPN name (`turn_alpn` setting none): the same "left:
/// Some([])".
#[test]
fn the_tls_route_offers_the_turn_alpn_name() {
    let (port, roots, server) = tls_echo_server(&["localhost"], Default::default());
    let route = StreamRoute { host: "localhost".into(), port, tls: true };
    let config = Arc::new(humanity_protocol::http_client::turn_tls_config_trusting(roots));
    let link = StreamLink::connect(&route, config).expect("a TLS connection to the loopback server");
    drop(link);
    assert_eq!(server.join().unwrap(), Some(b"stun.turn".to_vec()), "the ALPN name RFC 7443 gives TURN");
}

/// The server's certificate must be for the route's name: one for another name is refused and no
/// link is made (the stream carries the call's TURN credentials and its voice to the server).
///
/// Seen red 2026-12-08 with `connect` skipping the TLS handshake, where rustls checks the
/// certificate: "a certificate for another name" (the link was made).
#[test]
fn a_certificate_for_another_name_is_refused() {
    let (port, roots, _server) = tls_echo_server(&["other.example"], Default::default());
    let route = StreamRoute { host: "localhost".into(), port, tls: true };
    let config = Arc::new(humanity_protocol::http_client::turn_tls_config_trusting(roots));
    assert!(StreamLink::connect(&route, config).is_err(), "a certificate for another name");
}
