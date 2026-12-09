// Child of call_stream.rs (#[path]): TURN over TCP, the framing and the PROXY header on their own,
// then the forwarder serving a UDP socket and the TCP listener together, every listener on
// 127.0.0.1 (never 0.0.0.0: a test that listens on every interface raises a Windows Firewall
// prompt, CLAUDE.md). nginx is not in these tests: a connection from 127.0.0.1 that starts with
// TURN itself is taken as it comes, and one that starts with a PROXY header is read as nginx's.

use super::*;
use crate::relay::call_credentials::CallKeys;
use crate::relay::call_forwarder::tests::{allocate_request, bind_request, binding_request, code, permission_request, send_indication, Client};
use crate::relay::call_forwarder::{serve_with_streams, Forwarder, StreamEvent, REALM};
use crate::relay::stun_wire::*;
use std::time::Instant;
use tokio::net::UdpSocket;

const WAIT: Duration = Duration::from_millis(1500);
const QUIET: Duration = Duration::from_millis(600);

fn addr(s: &str) -> SocketAddr {
    s.parse().unwrap()
}

/// RFC 8656 section 12.5: a STUN message is its 20-byte header plus its length; ChannelData is 4
/// bytes plus its length, rounded up to a multiple of four; a part of either waits for the rest.
///
/// Seen red 2026-12-08 with ChannelData's padding left out of `frame_len` (`4 + len`): "a padded
/// ChannelData of 5 bytes: left: Ok(Some(9)), right: Ok(Some(12))".
#[test]
fn frames_are_cut_where_turn_over_tcp_says() {
    let stun = binding_request();
    assert_eq!(frame_len(&stun), Ok(Some(stun.len())), "a whole STUN message");
    assert_eq!(frame_len(&stun[..stun.len() - 1]), Ok(None), "a STUN message missing its last byte waits");
    let mut two = stun.clone();
    two.extend_from_slice(&stun);
    assert_eq!(frame_len(&two), Ok(Some(stun.len())), "two in a row: the first");
    let mut cd = channel_data(0x4001, b"abcde");
    pad_for_stream(&mut cd);
    assert_eq!(cd.len(), 12, "padded to a multiple of four");
    assert_eq!(frame_len(&cd), Ok(Some(12)), "a padded ChannelData of 5 bytes");
    assert_eq!(frame_len(&cd[..9]), Ok(None), "its padding is waited for");
    assert_eq!(frame_len(&[0x40]), Ok(None), "one byte waits");
    assert_eq!(frame_len(&[]), Ok(None));
    assert_eq!(frame_len(b"GET / HTTP/1.1\r\n"), Err(()), "a web request is not TURN");
    assert_eq!(
        frame_len(&[0x16, 0x03, 0x01, 0x02, 0x00, 0x01, 0x00, 0x01, 0xFC, 0x03, 0x03]),
        Err(()),
        "nor is a TLS hello (nginx ends the TLS before this listener)"
    );
    let mut no_cookie = binding_request();
    no_cookie[4] ^= 0xFF;
    assert_eq!(frame_len(&no_cookie), Err(()), "a STUN header without the magic cookie");
    assert_eq!(frame_len(&[0x40, 0x00, 0xFF, 0xFF]), Err(()), "a message past MAX_FRAME closes the connection");
    let mut stun_hdr = vec![0x00, 0x01, 0, 0];
    stun_hdr[2..4].copy_from_slice(&((MAX_FRAME - 20 + 4) as u16).to_be_bytes());
    assert_eq!(frame_len(&stun_hdr), Err(()), "a STUN message past MAX_FRAME too");
    // STUN messages are already a multiple of four; padding never touches them.
    let mut s = stun.clone();
    pad_for_stream(&mut s);
    assert_eq!(s, stun);
}

/// nginx's PROXY header, version 1 (what nginx 1.26 sends) and version 2: the caller's address it
/// names, how long it is, and a refusal of anything malformed.
///
/// Seen red 2026-12-08 with `proxy_v1` reading the destination fields as the caller: "TCP4: left:
/// Ok(Some((Some(127.0.0.1:443), 44))), right: Ok(Some((Some(203.0.113.7:51234), 44)))".
#[test]
fn the_proxy_header_names_the_caller() {
    let v1 = b"PROXY TCP4 203.0.113.7 127.0.0.1 51234 443\r\n";
    assert_eq!(proxy_header(v1), Ok(Some((Some(addr("203.0.113.7:51234")), v1.len()))), "TCP4");
    let mut more = v1.to_vec();
    more.extend_from_slice(&binding_request());
    assert_eq!(proxy_header(&more), Ok(Some((Some(addr("203.0.113.7:51234")), v1.len()))), "TURN after it stays");
    let v6 = b"PROXY TCP6 2001:db8::7 ::1 51234 443\r\n";
    assert_eq!(proxy_header(v6), Ok(Some((Some(addr("[2001:db8::7]:51234")), v6.len()))), "TCP6");
    assert_eq!(proxy_header(b"PROXY UNKNOWN\r\n"), Ok(Some((None, 15))), "UNKNOWN keeps the socket's address");
    assert_eq!(proxy_header(b"PROXY TCP4 203.0.113.7 127.0.0.1 5"), Ok(None), "a part waits");
    assert_eq!(proxy_header(b"PRO"), Ok(None));
    assert_eq!(proxy_header(b"PROXY TCP4 2001:db8::7 ::1 1 2\r\n"), Err(()), "an IPv6 address called TCP4");
    assert_eq!(proxy_header(b"PROXY TCP4 nonsense 127.0.0.1 1 2\r\n"), Err(()));
    assert_eq!(proxy_header(b"PROXY TCP4 203.0.113.7 127.0.0.1 99999 443\r\n"), Err(()), "a port past 65535");
    let mut endless = b"PROXY ".to_vec();
    endless.extend_from_slice(&[b'x'; 200]);
    assert_eq!(proxy_header(&endless), Err(()), "a line that never ends");
    assert_eq!(proxy_header(b"PUT / HTTP/1.1\r\n"), Err(()));

    // Version 2: signature, version 2 command PROXY, TCP over IPv4, 12 bytes of addresses and ports.
    let mut v2 = PROXY_V2_SIG.to_vec();
    v2.extend_from_slice(&[0x21, 0x11, 0x00, 12, 198, 51, 100, 9, 127, 0, 0, 1, 0xC8, 0x7B, 0x01, 0xBB]);
    assert_eq!(proxy_header(&v2), Ok(Some((Some(addr("198.51.100.9:51323")), 28))), "version 2 over IPv4");
    assert_eq!(proxy_header(&v2[..20]), Ok(None), "a part of version 2 waits");
    let mut local = PROXY_V2_SIG.to_vec();
    local.extend_from_slice(&[0x20, 0x00, 0x00, 0x00]);
    assert_eq!(proxy_header(&local), Ok(Some((None, 16))), "LOCAL names nobody");
    let mut v1_in_v2 = PROXY_V2_SIG.to_vec();
    v1_in_v2.extend_from_slice(&[0x11, 0x11, 0x00, 0x00]);
    assert_eq!(proxy_header(&v1_in_v2), Err(()), "a version that is not 2");
}

/// A PROXY header is believed only from this computer (nginx); from anywhere else it would let a
/// caller name any address and slip past the limits per address.
///
/// Seen red 2026-12-08 with `trusts_proxy_from` answering true for every peer: "a caller on the
/// internet" failed.
#[test]
fn a_proxy_header_is_believed_only_from_this_computer() {
    assert!(trusts_proxy_from(addr("127.0.0.1:40000")));
    assert!(trusts_proxy_from(addr("[::1]:40000")));
    assert!(trusts_proxy_from(addr("[::ffff:127.0.0.1]:40000")), "loopback written as IPv6");
    assert!(!trusts_proxy_from(addr("203.0.113.7:40000")), "a caller on the internet");
    assert!(!trusts_proxy_from(addr("[::ffff:203.0.113.7]:40000")));
    assert!(!trusts_proxy_from(addr("10.0.0.2:40000")), "nor one on the local network");
}

/// The `turns:` address callers are given (RFC 7065).
///
/// Seen red 2026-12-08 with `tls_url` leaving out the transport: "left: \"turns:turn.example.org:443\",
/// right: \"turns:turn.example.org:443?transport=tcp\"".
#[test]
fn the_tls_route_is_offered_as_a_turns_address() {
    assert_eq!(tls_url("turn.example.org", 443), "turns:turn.example.org:443?transport=tcp");
}

fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
}

/// A forwarder serving a UDP socket and the TURN-over-TCP listener on 127.0.0.1, as `start` runs
/// it: (the UDP address, the TCP address).
async fn serving(keys: &CallKeys) -> (SocketAddr, SocketAddr) {
    let socket = UdpSocket::bind("127.0.0.1:0").await.expect("bind the forwarder on loopback");
    let udp = socket.local_addr().unwrap();
    let listener = listen(0).await.expect("the TCP listener on loopback");
    let tcp = listener.local_addr().unwrap();
    assert!(udp.ip().is_loopback() && tcp.ip().is_loopback());
    let (tx, rx) = mpsc::channel::<StreamEvent>(EVENTS_QUEUE);
    tokio::spawn(accept_loop(listener, tx));
    let fw = Forwarder::new(keys.clone(), Some(Ipv4Addr::new(192, 0, 2, 1)), udp.port(), Instant::now());
    tokio::spawn(serve_with_streams(socket, fw, Some(rx)));
    (udp, tcp)
}

/// A TURN-over-TCP client: its connection and what it has read but not yet cut into messages.
struct Tcp {
    s: TcpStream,
    buf: Vec<u8>,
}

impl Tcp {
    async fn connect(at: SocketAddr) -> Tcp {
        Tcp { s: TcpStream::connect(at).await.expect("connect on loopback"), buf: Vec::new() }
    }

    /// Send one message, ChannelData padded as the RFC asks.
    async fn send(&mut self, msg: &[u8]) {
        let mut m = msg.to_vec();
        pad_for_stream(&mut m);
        self.s.write_all(&m).await.unwrap();
    }

    /// The next whole message (ChannelData with its padding), or None within `wait`.
    async fn recv(&mut self, wait: Duration) -> Option<Vec<u8>> {
        let mut chunk = [0u8; 4096];
        loop {
            if let Ok(Some(n)) = frame_len(&self.buf) {
                return Some(self.buf.drain(..n).collect());
            }
            match tokio::time::timeout(wait, self.s.read(&mut chunk)).await {
                Ok(Ok(n)) if n > 0 => self.buf.extend_from_slice(&chunk[..n]),
                _ => return None,
            }
        }
    }

    async fn ask(&mut self, msg: &[u8]) -> Vec<u8> {
        self.send(msg).await;
        self.recv(WAIT).await.expect("the forwarder answers down the connection")
    }

    /// Whether the forwarder closed the connection within `wait`.
    async fn closed(&mut self, wait: Duration) -> bool {
        let mut chunk = [0u8; 256];
        loop {
            match tokio::time::timeout(wait, self.s.read(&mut chunk)).await {
                Ok(Ok(0)) | Ok(Err(_)) => return true,
                Ok(Ok(_)) => continue,
                Err(_) => return false,
            }
        }
    }
}

fn client_at(keys: &CallKeys, at: SocketAddr, scope: &str) -> Client {
    let (username, credential) = keys.issue(scope, unix_now());
    let key = long_term_key(&username, REALM, &credential);
    Client { addr: at, username, key }
}

/// The relayed address of an Allocate success.
fn relayed_of(reply: &[u8]) -> SocketAddr {
    assert_eq!(code(reply), None, "Allocate succeeds");
    let m = Message::parse(reply).unwrap();
    decode_xor_address(m.get(ATTR_XOR_RELAYED_ADDRESS).unwrap(), &m.txid).unwrap()
}

async fn udp_ask(sock: &UdpSocket, to: SocketAddr, msg: &[u8]) -> Vec<u8> {
    sock.send_to(msg, to).await.unwrap();
    udp_recv(sock, WAIT).await.expect("the forwarder answers")
}

async fn udp_recv(sock: &UdpSocket, wait: Duration) -> Option<Vec<u8>> {
    let mut buf = vec![0u8; 70_000];
    match tokio::time::timeout(wait, sock.recv_from(&mut buf)).await {
        Ok(Ok((n, _))) => Some(buf[..n].to_vec()),
        _ => None,
    }
}

/// A CALL THROUGH THE TCP LISTENER, over loopback: A over TCP and B over UDP, in one room, allocate,
/// open to each other, bind channels, and pass data both ways; what A is sent down its connection
/// is ChannelData padded to four bytes (a browser's TURN over TLS drops the connection otherwise).
///
/// Seen red 2026-12-08 with the writer leaving out `pad_for_stream`: the 9 unpadded bytes never made
/// a whole message for a client that cuts at the padded length, "A gets B's ChannelData, padded: left:
/// None, right: Some([64, 1, 0, 5, 104, 101, 108, 108, 111, 0, 0, 0])".
#[tokio::test]
async fn a_caller_over_tcp_and_a_caller_over_udp_talk_through_one_forwarder() {
    let keys = CallKeys::generate();
    let (udp, tcp) = serving(&keys).await;
    let room = keys.room_scope("lounge");
    let mut ta = Tcp::connect(tcp).await;
    let sb = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let a = client_at(&keys, ta.s.local_addr().unwrap(), &room);
    let b = client_at(&keys, sb.local_addr().unwrap(), &room);
    let now = unix_now();

    let ra = relayed_of(&ta.ask(&allocate_request(&keys, &a, now)).await);
    let rb = relayed_of(&udp_ask(&sb, udp, &allocate_request(&keys, &b, now)).await);
    assert_eq!(code(&ta.ask(&permission_request(&keys, &a, rb, now)).await), None);
    assert_eq!(code(&udp_ask(&sb, udp, &permission_request(&keys, &b, ra, now)).await), None);

    ta.send(&send_indication(rb, b"over tcp")).await;
    let got = udp_recv(&sb, WAIT).await.expect("B receives A's Send");
    assert_eq!(Message::parse(&got).unwrap().get(ATTR_DATA), Some(&b"over tcp"[..]));

    assert_eq!(code(&ta.ask(&bind_request(&keys, &a, 0x4001, rb, now)).await), None);
    assert_eq!(code(&udp_ask(&sb, udp, &bind_request(&keys, &b, 0x4002, ra, now)).await), None);
    ta.send(&channel_data(0x4001, b"abc")).await;
    assert_eq!(udp_recv(&sb, WAIT).await, Some(channel_data(0x4002, b"abc")), "B gets A's ChannelData, unpadded over UDP");
    sb.send_to(&channel_data(0x4002, b"hello"), udp).await.unwrap();
    let mut padded = channel_data(0x4001, b"hello");
    padded.extend_from_slice(&[0, 0, 0]);
    assert_eq!(ta.recv(WAIT).await, Some(padded), "A gets B's ChannelData, padded");
}

/// nginx's PROXY header names the caller: a Binding over a connection that starts with one is
/// answered with the address the header named, not nginx's own (so every limit per address, and
/// the nonce, are about the real caller).
///
/// Seen red 2026-12-08 with `proxy_v1` reading the destination fields as the caller: "the caller
/// nginx named: left: Some(127.0.0.1:443), right: Some(203.0.113.7:51234)".
#[tokio::test]
async fn the_proxy_header_from_nginx_names_the_caller() {
    let keys = CallKeys::generate();
    let (_, tcp) = serving(&keys).await;
    let mut t = Tcp::connect(tcp).await;
    t.s.write_all(b"PROXY TCP4 203.0.113.7 127.0.0.1 51234 443\r\n").await.unwrap();
    let reply = t.ask(&binding_request()).await;
    let m = Message::parse(&reply).unwrap();
    assert_eq!(decode_xor_address(m.get(ATTR_XOR_MAPPED_ADDRESS).unwrap(), &m.txid), Some(addr("203.0.113.7:51234")), "the caller nginx named");

    // Without a header, a connection from this computer is taken as itself.
    let mut plain = Tcp::connect(tcp).await;
    let me = plain.s.local_addr().unwrap();
    let reply = plain.ask(&binding_request()).await;
    let m = Message::parse(&reply).unwrap();
    assert_eq!(decode_xor_address(m.get(ATTR_XOR_MAPPED_ADDRESS).unwrap(), &m.txid), Some(me));
}

/// Bytes that are not TURN, a message past [`MAX_FRAME`], and a malformed PROXY header each close
/// the connection; a well-formed connection stays open.
///
/// Seen red 2026-12-08 with `read_frames` skipping a byte on a framing error instead of returning:
/// "a web request" stayed open.
#[tokio::test]
async fn bytes_that_are_not_turn_close_the_connection() {
    let keys = CallKeys::generate();
    let (_, tcp) = serving(&keys).await;
    let mut web = Tcp::connect(tcp).await;
    web.s.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n").await.unwrap();
    assert!(web.closed(WAIT).await, "a web request");
    let mut big = Tcp::connect(tcp).await;
    big.s.write_all(&[0x40, 0x01, 0xFF, 0xFF]).await.unwrap();
    assert!(big.closed(WAIT).await, "a message past MAX_FRAME");
    let mut bad = Tcp::connect(tcp).await;
    bad.s.write_all(b"PROXY TCP4 nonsense\r\n").await.unwrap();
    assert!(bad.closed(WAIT).await, "a malformed PROXY header");
    let mut good = Tcp::connect(tcp).await;
    let _ = good.ask(&binding_request()).await;
    assert!(!good.closed(QUIET).await, "the control: a TURN connection stays open");
}

/// A CLOSED CONNECTION ENDS ITS ALLOCATION AT ONCE, over the wire: A allocates over TCP and closes;
/// B, in the same room over UDP, can no longer open toward A's relayed address.
///
/// Seen red 2026-12-08 with `Forwarder::stream_closed` doing nothing: "after A hangs up, a
/// permission toward its address: left: None, right: Some(403)".
#[tokio::test]
async fn a_closed_connection_ends_its_allocation_over_the_wire() {
    let keys = CallKeys::generate();
    let (udp, tcp) = serving(&keys).await;
    let room = keys.room_scope("lounge");
    let mut ta = Tcp::connect(tcp).await;
    let sb = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let a = client_at(&keys, ta.s.local_addr().unwrap(), &room);
    let b = client_at(&keys, sb.local_addr().unwrap(), &room);
    let now = unix_now();
    let ra = relayed_of(&ta.ask(&allocate_request(&keys, &a, now)).await);
    relayed_of(&udp_ask(&sb, udp, &allocate_request(&keys, &b, now)).await);
    assert_eq!(code(&udp_ask(&sb, udp, &permission_request(&keys, &b, ra, now)).await), None, "the control");
    drop(ta);
    // The close travels from the connection's task to the forwarder's loop.
    let mut answer = None;
    for _ in 0..20 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        answer = code(&udp_ask(&sb, udp, &permission_request(&keys, &b, ra, now)).await);
        if answer == Some(403) {
            break;
        }
    }
    assert_eq!(answer, Some(403), "after A hangs up, a permission toward its address");
}
