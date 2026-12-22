// Child of call_forwarder.rs (#[path], so `use super::*` reaches everything it has): the STUN
// responder and the room-scoped forwarder driven datagram by datagram, with no socket, so every
// lifetime and budget runs on a clock the test sets (docs/design/blocking-and-safe-mode.md 10f,
// its Proof list). The same things over real loopback sockets are in call_forwarder_net_tests.rs.

use super::*;
use crate::relay::stun_wire::*;

/// The Unix time these tests start at.
pub(crate) const UNIX: u64 = 1_760_000_000;
/// The relayed IP: a documentation address (RFC 5737), so no virtual address can be mistaken for
/// a real socket of the test's.
pub(crate) const RELAYED_IP: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 1);

/// A client of the forwarder: where it sends from, and the credential it was given.
pub(crate) struct Client {
    pub(crate) addr: SocketAddr,
    pub(crate) username: String,
    pub(crate) key: [u8; 16],
}

/// A client at `addr` with a credential `keys` issued for `scope`.
pub(crate) fn client(keys: &CallKeys, addr: SocketAddr, scope: &str) -> Client {
    let (username, credential) = keys.issue(scope, UNIX);
    let key = long_term_key(&username, REALM, &credential);
    Client { addr, username, key }
}

pub(crate) fn txid() -> [u8; 12] {
    super::random_txid()
}

/// A request from `c` of `method` with its credentials and a nonce `keys` gave its address.
pub(crate) fn authed(keys: &CallKeys, c: &Client, method: u16, unix: u64, fill: impl FnOnce(&mut MessageBuilder)) -> Vec<u8> {
    let mut b = MessageBuilder::new(method, Class::Request, txid());
    fill(&mut b);
    let nonce = keys.nonce_for(c.addr, unix);
    b.attr(ATTR_USERNAME, c.username.as_bytes())
        .attr(ATTR_REALM, REALM.as_bytes())
        .attr(ATTR_NONCE, nonce.as_bytes())
        .integrity(&c.key)
        .fingerprint();
    b.build()
}

pub(crate) fn allocate_request(keys: &CallKeys, c: &Client, unix: u64) -> Vec<u8> {
    authed(keys, c, METHOD_ALLOCATE, unix, |b| {
        b.u32_attr(ATTR_REQUESTED_TRANSPORT, (PROTOCOL_UDP as u32) << 24);
    })
}

pub(crate) fn permission_request(keys: &CallKeys, c: &Client, peer: SocketAddr, unix: u64) -> Vec<u8> {
    authed(keys, c, METHOD_CREATE_PERMISSION, unix, |b| {
        b.xor_address(ATTR_XOR_PEER_ADDRESS, peer);
    })
}

pub(crate) fn bind_request(keys: &CallKeys, c: &Client, channel: u16, peer: SocketAddr, unix: u64) -> Vec<u8> {
    authed(keys, c, METHOD_CHANNEL_BIND, unix, |b| {
        b.attr(ATTR_CHANNEL_NUMBER, &[(channel >> 8) as u8, channel as u8, 0, 0]).xor_address(ATTR_XOR_PEER_ADDRESS, peer);
    })
}

/// A Send indication (never authenticated, RFC 5766 section 10) of `data` toward `peer`.
pub(crate) fn send_indication(peer: SocketAddr, data: &[u8]) -> Vec<u8> {
    MessageBuilder::new(METHOD_SEND, Class::Indication, txid()).xor_address(ATTR_XOR_PEER_ADDRESS, peer).attr(ATTR_DATA, data).build()
}

pub(crate) fn binding_request() -> Vec<u8> {
    MessageBuilder::new(METHOD_BINDING, Class::Request, txid()).fingerprint().build()
}

/// The error code of a response, or None for a success.
pub(crate) fn code(bytes: &[u8]) -> Option<u16> {
    let m = Message::parse(bytes).expect("a STUN response");
    match m.class {
        Class::Error => m.get(ATTR_ERROR_CODE).and_then(decode_error_code),
        _ => None,
    }
}

/// The one reply to `c`, after checking nothing else was sent.
fn only_reply(outs: Vec<Out>, to: SocketAddr) -> Vec<u8> {
    assert_eq!(outs.len(), 1, "exactly one datagram, to {to}: {outs:?}");
    assert_eq!(outs[0].to, to);
    outs.into_iter().next().unwrap().bytes
}

fn forwarder(keys: &CallKeys, t: Instant) -> Forwarder {
    Forwarder::new(keys.clone(), Some(RELAYED_IP), DEFAULT_PORT, t)
}

/// Allocate for `c`; the relayed address it was given (checking the success is signed with its
/// key, as browsers check).
fn allocate(fw: &mut Forwarder, keys: &CallKeys, c: &Client, t: Instant) -> SocketAddr {
    let reply = only_reply(fw.handle(c.addr, &allocate_request(keys, c, UNIX), t, UNIX), c.addr);
    let m = Message::parse(&reply).unwrap();
    assert_eq!(code(&reply), None, "Allocate must succeed");
    assert!(m.integrity_ok(&c.key), "the success carries MESSAGE-INTEGRITY under the client's key");
    assert_eq!(m.fingerprint_ok(), Some(true));
    assert_eq!(decode_xor_address(m.get(ATTR_XOR_MAPPED_ADDRESS).unwrap(), &m.txid), Some(c.addr));
    let relayed = decode_xor_address(m.get(ATTR_XOR_RELAYED_ADDRESS).unwrap(), &m.txid).unwrap();
    assert_eq!(relayed.ip(), IpAddr::V4(RELAYED_IP), "relayed addresses are the public IP with a virtual port");
    relayed
}

fn addr(s: &str) -> SocketAddr {
    s.parse().unwrap()
}

/// What `to` was sent, as (channel or None for a Data indication, from, data).
fn relayed_to(outs: &[Out], to: SocketAddr) -> Vec<(Option<u16>, Option<SocketAddr>, Vec<u8>)> {
    outs.iter()
        .filter(|o| o.to == to)
        .map(|o| match parse_channel_data(&o.bytes) {
            Some((ch, data)) => (Some(ch), None, data.to_vec()),
            None => {
                let m = Message::parse(&o.bytes).expect("a Data indication");
                assert_eq!((m.method, m.class), (METHOD_DATA, Class::Indication));
                let from = decode_xor_address(m.get(ATTR_XOR_PEER_ADDRESS).unwrap(), &m.txid);
                (None, from, m.get(ATTR_DATA).unwrap().to_vec())
            }
        })
        .collect()
}

/// A Binding request is answered with the source's own address, and the answer is never much
/// larger than the request. The RFC 5769 sample request (it has a FINGERPRINT) is answered with
/// a FINGERPRINT that checks.
///
/// Seen red 2026-10-09 with `on_binding` answering with the source port off by one: "XOR-MAPPED-
/// ADDRESS is the source: left: Some(203.0.113.9:40001), right: Some(203.0.113.9:40000)".
#[test]
fn a_binding_request_is_answered_with_the_source_address() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let src = addr("203.0.113.9:40000");
    for req in [binding_request(), crate::relay::stun_wire::tests::rfc5769_sample_request()] {
        let reply = only_reply(fw.handle(src, &req, t, UNIX), src);
        let m = Message::parse(&reply).unwrap();
        let q = Message::parse(&req).unwrap();
        assert_eq!((m.method, m.class, m.txid), (METHOD_BINDING, Class::Success, q.txid));
        assert_eq!(decode_xor_address(m.get(ATTR_XOR_MAPPED_ADDRESS).unwrap(), &m.txid), Some(src), "XOR-MAPPED-ADDRESS is the source");
        assert_eq!(m.fingerprint_ok(), Some(true));
        assert!(reply.len() <= req.len() + 64, "a reply ({}) is never much larger than the request ({})", reply.len(), req.len());
    }
}

/// The per-source budget: a burst of 20 answers, then 20 a second; another source is answered
/// meanwhile; and all sources together are held to the total budget.
///
/// Seen red 2026-10-09 with `budgeted` pushing every reply: "100 requests at once from one source
/// get the burst of 20: left: 100, right: 20".
#[test]
fn the_stun_responder_is_rate_limited_per_source_and_in_total() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let src = addr("198.51.100.1:5000");
    let answered = |fw: &mut Forwarder, src, n, at| (0..n).map(|_| fw.handle(src, &binding_request(), at, UNIX).len()).sum::<usize>();
    assert_eq!(answered(&mut fw, src, 100, t), 20, "100 requests at once from one source get the burst of 20");
    assert_eq!(answered(&mut fw, addr("198.51.100.2:5000"), 1, t), 1, "another source is answered");
    assert_eq!(answered(&mut fw, src, 100, t + Duration::from_millis(500)), 10, "half a second refills 10");

    // A flood from forged addresses: each is new, so each would get its own burst, but the total
    // budget stops it (2,000 at once, then 1,000 a second).
    let mut fw = forwarder(&keys, t);
    let flood: usize = (0..5000u32)
        .map(|i| fw.handle(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(0x0A00_0000 + i)), 9), &binding_request(), t, UNIX).len())
        .sum();
    assert_eq!(flood, UNANSWERED_TOTAL_BURST as usize, "the total budget caps a forged-source flood");
}

/// Allocate without credentials gets a 401 with realm `humanityos` and a nonce; a browser then
/// retries with them and is given an allocation. Bad credentials of every kind are refused:
/// a wrong password, an expired credential, a username with another room's tag (the HMAC covers
/// it), another realm, a credential minted by another run of the relay, a nonce given to another
/// address, a stale nonce.
///
/// Seen red 2026-10-09 with `authenticate` returning Ok without checking the integrity: "a wrong
/// password: left: None, right: Some(401)".
#[test]
fn allocate_is_refused_without_valid_credentials() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let c = client(&keys, addr("203.0.113.5:6000"), &room);

    // The challenge, as a browser meets it.
    let mut b = MessageBuilder::new(METHOD_ALLOCATE, Class::Request, txid());
    b.u32_attr(ATTR_REQUESTED_TRANSPORT, 17 << 24);
    let bare = b.build();
    let reply = only_reply(fw.handle(c.addr, &bare, t, UNIX), c.addr);
    assert_eq!(code(&reply), Some(401));
    let m = Message::parse(&reply).unwrap();
    assert_eq!(m.get(ATTR_REALM), Some(REALM.as_bytes()));
    let nonce = m.get(ATTR_NONCE).expect("a nonce").to_vec();
    assert!(reply.len() <= bare.len() + 64, "the challenge is never much larger than the request");

    // The retry with that nonce and the credential is given an allocation.
    let mut b = MessageBuilder::new(METHOD_ALLOCATE, Class::Request, txid());
    b.u32_attr(ATTR_REQUESTED_TRANSPORT, 17 << 24)
        .attr(ATTR_USERNAME, c.username.as_bytes())
        .attr(ATTR_REALM, REALM.as_bytes())
        .attr(ATTR_NONCE, &nonce)
        .integrity(&c.key);
    let ok = only_reply(fw.handle(c.addr, &b.build(), t, UNIX), c.addr);
    assert_eq!(code(&ok), None, "the retry with the challenge's nonce succeeds");
    assert_eq!(fw.allocation_count(), 1);

    let try_allocate = |fw: &mut Forwarder, c: &Client, unix: u64, req: Vec<u8>| code(&only_reply(fw.handle(c.addr, &req, t, unix), c.addr));
    let fresh = |port: u16| addr(&format!("203.0.113.6:{port}"));

    let mut wrong = client(&keys, fresh(1), &room);
    wrong.key = long_term_key(&wrong.username, REALM, "not the credential");
    assert_eq!(try_allocate(&mut fw, &wrong, UNIX, allocate_request(&keys, &wrong, UNIX)), Some(401), "a wrong password");

    let late = client(&keys, fresh(2), &room);
    let after = UNIX + crate::relay::call_credentials::CREDENTIAL_TTL_SECS;
    assert_eq!(try_allocate(&mut fw, &late, after, allocate_request(&keys, &late, after)), Some(401), "an expired credential");

    // Another room's tag in the username, keeping this room's credential: the HMAC no longer
    // matches, so the room cannot be swapped.
    let mut swapped = client(&keys, fresh(3), &room);
    swapped.username = swapped.username.replace(&room, &keys.room_scope("another room"));
    assert_eq!(try_allocate(&mut fw, &swapped, UNIX, allocate_request(&keys, &swapped, UNIX)), Some(401), "another room's tag");

    let elsewhere = client(&CallKeys::generate(), fresh(4), &room);
    assert_eq!(try_allocate(&mut fw, &elsewhere, UNIX, allocate_request(&keys, &elsewhere, UNIX)), Some(401), "a credential of another run");

    let realm = client(&keys, fresh(5), &room);
    let mut b = MessageBuilder::new(METHOD_ALLOCATE, Class::Request, txid());
    b.u32_attr(ATTR_REQUESTED_TRANSPORT, 17 << 24)
        .attr(ATTR_USERNAME, realm.username.as_bytes())
        .attr(ATTR_REALM, b"example.org")
        .attr(ATTR_NONCE, keys.nonce_for(realm.addr, UNIX).as_bytes())
        .integrity(&realm.key);
    assert_eq!(try_allocate(&mut fw, &realm, UNIX, b.build()), Some(401), "another realm");

    // A nonce made for another address, and one past its lifetime: 438, with a fresh one.
    let moved = client(&keys, fresh(6), &room);
    let other = Client { addr: fresh(7), username: moved.username.clone(), key: moved.key };
    let req = allocate_request(&keys, &other, UNIX);
    assert_eq!(try_allocate(&mut fw, &moved, UNIX, req), Some(438), "a nonce given to another address");
    let stale = UNIX + crate::relay::call_credentials::NONCE_LIFETIME_SECS;
    assert_eq!(try_allocate(&mut fw, &moved, stale, allocate_request(&keys, &moved, UNIX)), Some(438), "a stale nonce");

    assert_eq!(fw.allocation_count(), 1, "none of those made an allocation");
}

/// Two allocations of one room exchange data both ways: by Send indications (delivered as Data
/// indications from the sender's relayed address), then over channels (ChannelData both ways).
///
/// Seen red 2026-10-09 with `deliver` addressing the datagram to the peer's relayed address
/// instead of its client: "B is sent A's data as a Data indication" found nothing sent to B.
#[test]
fn two_allocations_of_one_room_exchange_data_both_ways() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let a = client(&keys, addr("203.0.113.10:1000"), &room);
    let b = client(&keys, addr("198.51.100.20:2000"), &room);
    let ra = allocate(&mut fw, &keys, &a, t);
    let rb = allocate(&mut fw, &keys, &b, t);
    assert_ne!(ra, rb);

    for (c, peer) in [(&a, rb), (&b, ra)] {
        let reply = only_reply(fw.handle(c.addr, &permission_request(&keys, c, peer, UNIX), t, UNIX), c.addr);
        assert_eq!(code(&reply), None, "a permission toward an allocation of the same room");
        assert!(Message::parse(&reply).unwrap().integrity_ok(&c.key));
    }

    let outs = fw.handle(a.addr, &send_indication(rb, b"hello b"), t, UNIX);
    assert_eq!(relayed_to(&outs, b.addr), vec![(None, Some(ra), b"hello b".to_vec())], "B is sent A's data as a Data indication");
    assert_eq!(outs.len(), 1, "and nothing else is sent");
    let outs = fw.handle(b.addr, &send_indication(ra, b"hello a"), t, UNIX);
    assert_eq!(relayed_to(&outs, a.addr), vec![(None, Some(rb), b"hello a".to_vec())]);

    // Channels: each binds one to the other; then ChannelData flows both ways, each side
    // receiving on the channel number it chose.
    assert_eq!(code(&only_reply(fw.handle(a.addr, &bind_request(&keys, &a, 0x4001, rb, UNIX), t, UNIX), a.addr)), None);
    assert_eq!(code(&only_reply(fw.handle(b.addr, &bind_request(&keys, &b, 0x4abc, ra, UNIX), t, UNIX), b.addr)), None);
    let outs = fw.handle(a.addr, &channel_data(0x4001, b"over a channel"), t, UNIX);
    assert_eq!(relayed_to(&outs, b.addr), vec![(Some(0x4abc), None, b"over a channel".to_vec())]);
    let outs = fw.handle(b.addr, &channel_data(0x4abc, b"and back"), t, UNIX);
    assert_eq!(relayed_to(&outs, a.addr), vec![(Some(0x4001), None, b"and back".to_vec())]);
    // A Send indication still works after the channel is bound, and arrives on the channel.
    let outs = fw.handle(a.addr, &send_indication(rb, b"send again"), t, UNIX);
    assert_eq!(relayed_to(&outs, b.addr), vec![(Some(0x4abc), None, b"send again".to_vec())]);
    // Past the permissions' five minutes, within the channels' ten: the channels still carry it
    // (a channel implies a permission; the desktop app refreshes only its channels).
    let later = t + PERMISSION_LIFETIME + Duration::from_secs(60);
    let outs = fw.handle(a.addr, &channel_data(0x4001, b"six minutes in"), later, UNIX);
    assert_eq!(relayed_to(&outs, b.addr), vec![(Some(0x4abc), None, b"six minutes in".to_vec())], "a channel outlives the permission");
}

/// Toward anything that is not a live allocation of the same room, a permission and a channel
/// are refused with 403 and a Send goes nowhere: another room's allocation, that allocation's
/// real client address, an outside address, the relayed IP at a port no allocation has, the
/// forwarder's own port, the asker's own relayed address. Nothing is sent at all, to anyone,
/// except the 403 back to the asker.
///
/// Seen red 2026-10-09 with the scope comparison dropped from `same_room_peer`: "a permission
/// toward another room's allocation: left: None, right: Some(403)"; and with `deliver` first
/// sending the data to whatever address it was named (an open relay): "a Send toward another
/// room's allocation sends nothing".
#[test]
fn nothing_outside_the_room_can_be_reached() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let a = client(&keys, addr("203.0.113.10:1000"), &keys.room_scope("lounge"));
    let c = client(&keys, addr("203.0.113.30:3000"), &keys.room_scope("another room"));
    let ra = allocate(&mut fw, &keys, &a, t);
    let rc = allocate(&mut fw, &keys, &c, t);
    // C opens its side to A, so only A's own refusal stands between them.
    let _ = fw.handle(c.addr, &permission_request(&keys, &c, ra, UNIX), t, UNIX);

    let unallocated = (49152u16..).find(|p| *p != ra.port() && *p != rc.port()).unwrap();
    for (what, target) in [
        ("another room's allocation", rc),
        ("another room's client address", c.addr),
        ("an outside address", addr("8.8.8.8:53")),
        ("the relayed IP at a port no allocation has", SocketAddr::new(IpAddr::V4(RELAYED_IP), unallocated)),
        ("the forwarder's own port", SocketAddr::new(IpAddr::V4(RELAYED_IP), DEFAULT_PORT)),
        ("the asker's own relayed address", ra),
    ] {
        let reply = only_reply(fw.handle(a.addr, &permission_request(&keys, &a, target, UNIX), t, UNIX), a.addr);
        assert_eq!(code(&reply), Some(403), "a permission toward {what}");
        let reply = only_reply(fw.handle(a.addr, &bind_request(&keys, &a, 0x4100, target, UNIX), t, UNIX), a.addr);
        assert_eq!(code(&reply), Some(403), "a channel toward {what}");
        assert!(fw.handle(a.addr, &send_indication(target, b"x"), t, UNIX).is_empty(), "a Send toward {what} sends nothing");
    }
    // The same Send from an address that holds no allocation at all is silent too.
    assert!(fw.handle(addr("192.0.2.200:1"), &send_indication(c.addr, b"x"), t, UNIX).is_empty());
    // And ChannelData on a channel nobody bound.
    assert!(fw.handle(a.addr, &channel_data(0x4100, b"x"), t, UNIX).is_empty());
}

/// A request about an allocation from an address that holds none is 437; a retransmitted
/// Allocate is answered with the same relayed address; another Allocate from an address that has
/// one is 437; UDP only.
#[test]
fn allocate_retransmissions_and_mismatches() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let a = client(&keys, addr("203.0.113.10:1000"), &room);
    let req = allocate_request(&keys, &a, UNIX);
    let first = only_reply(fw.handle(a.addr, &req, t, UNIX), a.addr);
    let again = only_reply(fw.handle(a.addr, &req, t, UNIX), a.addr);
    assert_eq!(first, again, "a retransmission is answered the same");
    assert_eq!(code(&only_reply(fw.handle(a.addr, &allocate_request(&keys, &a, UNIX), t, UNIX), a.addr)), Some(437));

    let nobody = client(&keys, addr("203.0.113.11:1000"), &room);
    let req = authed(&keys, &nobody, METHOD_REFRESH, UNIX, |_| {});
    assert_eq!(code(&only_reply(fw.handle(nobody.addr, &req, t, UNIX), nobody.addr)), Some(437));

    let tcp = authed(&keys, &nobody, METHOD_ALLOCATE, UNIX, |b| {
        b.u32_attr(ATTR_REQUESTED_TRANSPORT, 6 << 24);
    });
    assert_eq!(code(&only_reply(fw.handle(nobody.addr, &tcp, t, UNIX), nobody.addr)), Some(442));
}

/// Allocations are capped per credential, per source IP and in total, so the table cannot grow
/// without bound.
///
/// Seen red 2026-10-09 with the per-credential check removed: "the 17th allocation on one
/// credential: left: None, right: Some(486)".
#[test]
fn allocations_are_limited_per_credential_per_source_and_in_total() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let one = client(&keys, addr("203.0.113.1:1"), &room);
    for i in 0..MAX_PER_CREDENTIAL as u16 {
        let c = Client { addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 1, 0, i as u8)), 1000), username: one.username.clone(), key: one.key };
        allocate(&mut fw, &keys, &c, t);
    }
    let c = Client { addr: addr("10.1.1.0:1000"), username: one.username.clone(), key: one.key };
    assert_eq!(code(&only_reply(fw.handle(c.addr, &allocate_request(&keys, &c, UNIX), t, UNIX), c.addr)), Some(486), "one allocation past MAX_PER_CREDENTIAL on one credential");

    let mut fw = forwarder(&keys, t);
    for port in 0..MAX_PER_SOURCE_IP as u16 {
        allocate(&mut fw, &keys, &client(&keys, SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 2, 0, 1)), 1000 + port), &room), t);
    }
    let c = client(&keys, addr("10.2.0.1:999"), &room);
    assert_eq!(code(&only_reply(fw.handle(c.addr, &allocate_request(&keys, &c, UNIX), t, UNIX), c.addr)), Some(486), "one address past its share");

    let mut fw = forwarder(&keys, t);
    for i in 0..MAX_ALLOCATIONS as u32 {
        allocate(&mut fw, &keys, &client(&keys, SocketAddr::new(IpAddr::V4(Ipv4Addr::from(0x0B00_0000 + i)), 1000), &room), t);
    }
    let c = client(&keys, addr("12.0.0.1:1000"), &room);
    assert_eq!(code(&only_reply(fw.handle(c.addr, &allocate_request(&keys, &c, UNIX), t, UNIX), c.addr)), Some(508), "past the total");
    assert_eq!(fw.allocation_count(), MAX_ALLOCATIONS);
}

/// Lifetimes: an allocation not refreshed is gone after its lifetime (and its data stops); a
/// Refresh extends it, and keeps working past its credential's expiry (a call longer than an
/// hour); a Refresh with lifetime 0 ends it at once; a permission lapses after five minutes.
///
/// Seen red 2026-10-09 with `sweep` keeping expired allocations: "unrefreshed, it is gone: left:
/// 2, right: 1".
#[test]
fn allocations_permissions_and_channels_expire() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let a = client(&keys, addr("203.0.113.10:1000"), &room);
    let b = client(&keys, addr("203.0.113.20:2000"), &room);
    let ra = allocate(&mut fw, &keys, &a, t);
    let rb = allocate(&mut fw, &keys, &b, t);
    let _ = fw.handle(a.addr, &permission_request(&keys, &a, rb, UNIX), t, UNIX);
    let _ = fw.handle(b.addr, &permission_request(&keys, &b, ra, UNIX), t, UNIX);

    // A permission lapses after five minutes without being refreshed.
    let t1 = t + PERMISSION_LIFETIME + Duration::from_secs(1);
    assert!(fw.handle(a.addr, &send_indication(rb, b"late"), t1, UNIX).is_empty(), "a lapsed permission passes nothing");

    // B refreshes past its credential's expiry (an hour and more into a call); A does not.
    let mut tb = t;
    let mut unix = UNIX;
    for _ in 0..8 {
        tb += Duration::from_secs(500);
        unix += 500;
        let req = authed(&keys, &b, METHOD_REFRESH, unix, |m| { m.u32_attr(ATTR_LIFETIME, 600); });
        assert_eq!(code(&only_reply(fw.handle(b.addr, &req, tb, unix), b.addr)), None, "a Refresh {}s in", unix - UNIX);
    }
    fw.sweep(tb);
    assert_eq!(fw.allocation_count(), 1, "unrefreshed, it is gone");
    let req = authed(&keys, &a, METHOD_REFRESH, unix, |_| {});
    assert_eq!(code(&only_reply(fw.handle(a.addr, &req, tb, unix), a.addr)), Some(437), "A's allocation no longer exists");

    let req = authed(&keys, &b, METHOD_REFRESH, unix, |m| { m.u32_attr(ATTR_LIFETIME, 0); });
    assert_eq!(code(&only_reply(fw.handle(b.addr, &req, tb, unix), b.addr)), None);
    assert_eq!(fw.allocation_count(), 0, "lifetime 0 ends it");
}

/// A call longer than its credential's hour does not drop: an allocation made with a credential
/// is refreshed, and makes permissions and channels, with that same credential after it expired,
/// and data still flows; but a NEW Allocate with the expired credential is refused (401). And
/// nothing lives past twelve hours: the Refresh that would cross the limit is granted only what
/// is left, and the next finds the allocation gone (437).
///
/// Seen red 2026-10-09 with `authenticate` checking the credential's expiry for an existing
/// allocation as well as a new one: "a Refresh past the credential's expiry (3660s in): left:
/// Some(401), right: None".
#[test]
fn an_allocation_outlives_its_credential_but_not_twelve_hours() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let a = client(&keys, addr("203.0.113.10:1000"), &room);
    let b = client(&keys, addr("203.0.113.20:2000"), &room);
    let ra = allocate(&mut fw, &keys, &a, t);
    let rb = allocate(&mut fw, &keys, &b, t);
    let refresh = |fw: &mut Forwarder, c: &Client, step: u64| {
        let (at, unix) = (t + Duration::from_secs(step), UNIX + step);
        let req = authed(&keys, c, METHOD_REFRESH, unix, |m| { m.u32_attr(ATTR_LIFETIME, 600); });
        let reply = only_reply(fw.handle(c.addr, &req, at, unix), c.addr);
        let m = Message::parse(&reply).unwrap();
        (code(&reply), m.get(ATTR_LIFETIME).map(|v| u32::from_be_bytes([v[0], v[1], v[2], v[3]])))
    };

    // Both refresh every 500 s until an hour and a minute in: past the credential's expiry.
    let past = crate::relay::call_credentials::CREDENTIAL_TTL_SECS + 60;
    let mut step = 0;
    while step < past {
        step = (step + 500).min(past);
        assert_eq!(refresh(&mut fw, &a, step).0, None, "a Refresh past the credential's expiry ({step}s in)");
        assert_eq!(refresh(&mut fw, &b, step).0, None);
    }
    let (at, unix) = (t + Duration::from_secs(past), UNIX + past);
    for (c, peer) in [(&a, rb), (&b, ra)] {
        assert_eq!(code(&only_reply(fw.handle(c.addr, &permission_request(&keys, c, peer, unix), at, unix), c.addr)), None, "a permission");
    }
    assert_eq!(code(&only_reply(fw.handle(a.addr, &bind_request(&keys, &a, 0x4000, rb, unix), at, unix), a.addr)), None, "a channel");
    assert_eq!(fw.handle(a.addr, &channel_data(0x4000, b"still talking"), at, unix).len(), 1, "data still flows");

    let again = Client { addr: addr("203.0.113.10:1001"), username: a.username.clone(), key: a.key };
    let reply = only_reply(fw.handle(again.addr, &allocate_request(&keys, &again, unix), at, unix), again.addr);
    assert_eq!(code(&reply), Some(401), "a NEW Allocate with the expired credential");

    // A keeps refreshing to the twelve-hour limit.
    let limit = MAX_ALLOCATION_AGE.as_secs();
    let mut last = None;
    loop {
        step += 500;
        let (c, lifetime) = refresh(&mut fw, &a, step);
        if step >= limit {
            assert_eq!(c, Some(437), "past twelve hours the allocation is gone");
            break;
        }
        assert_eq!(c, None, "a Refresh {step}s in");
        last = Some((step, lifetime));
    }
    let (last_step, lifetime) = last.unwrap();
    assert!(limit - last_step < 600, "the last Refresh came within a lifetime of the limit");
    assert_eq!(lifetime, Some((limit - last_step) as u32), "the last Refresh is granted only what is left");
    assert_eq!(fw.allocation_count(), 0);
}

/// Data is at most MAX_DATA bytes a packet and RELAY_BYTES_PER_SEC a second per allocation.
#[test]
fn relayed_data_is_limited_in_size_and_rate() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let a = client(&keys, addr("203.0.113.10:1000"), &room);
    let b = client(&keys, addr("203.0.113.20:2000"), &room);
    let ra = allocate(&mut fw, &keys, &a, t);
    let rb = allocate(&mut fw, &keys, &b, t);
    let _ = fw.handle(a.addr, &permission_request(&keys, &a, rb, UNIX), t, UNIX);
    let _ = fw.handle(b.addr, &permission_request(&keys, &b, ra, UNIX), t, UNIX);
    assert!(fw.handle(a.addr, &send_indication(rb, &vec![0u8; MAX_DATA + 1]), t, UNIX).is_empty(), "too big a packet");
    let packet = vec![0u8; MAX_DATA];
    let passed = (0..400).filter(|_| !fw.handle(a.addr, &send_indication(rb, &packet), t, UNIX).is_empty()).count();
    assert_eq!(passed, (RELAY_BYTES_BURST as usize) / MAX_DATA, "the burst, then nothing until it refills");
}

/// A client at `addr` with a FILE credential `keys` issued for `scope` to the person `key`, whose
/// role may send `limit_mb` a day through the forwarder.
fn file_client(keys: &CallKeys, addr: SocketAddr, scope: &str, key: &str, limit_mb: u64) -> Client {
    let (username, credential) = keys.issue_metered(scope, key, limit_mb, UNIX);
    let key = long_term_key(&username, REALM, &credential);
    Client { addr, username, key }
}

/// Allocate for `a` and `b` and give each a permission toward the other: (a's relayed address,
/// b's).
fn pair(fw: &mut Forwarder, keys: &CallKeys, a: &Client, b: &Client, t: Instant) -> (SocketAddr, SocketAddr) {
    let (ra, rb) = (allocate(fw, keys, a, t), allocate(fw, keys, b, t));
    for (c, peer) in [(a, rb), (b, ra)] {
        assert_eq!(code(&only_reply(fw.handle(c.addr, &permission_request(keys, c, peer, UNIX), t, UNIX), c.addr)), None);
    }
    (ra, rb)
}

/// THE DAY'S FORWARDED AMOUNT, PER PERSON (device-to-device big files, the shapes part 2). Ann
/// may send 1 MB a day through the forwarder: her file credential carries her tag and that limit.
/// Her packets to Bo pass until the next would take her past 1 MB (128 packets of 8 KiB), then
/// nothing more of hers passes; her count is exactly 1 MB. Her second transfer, another scope with
/// the same tag, is stopped too (the limit is the person's, not the transfer's). Bo (no limit)
/// still answers her; Cy, with her own 1 MB in another transfer, still sends; and a call between
/// two others is never counted (no tag), however much it carries. The next UTC day Ann sends
/// again.
///
/// Seen red 2026-10-11 with `on_allocate` leaving every allocation's meter empty: "Ann is stopped
/// past her day's limit" (left: 129, right: 128).
#[test]
fn the_day_count_stops_one_person_past_their_limit_and_never_counts_a_call() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let id = "00112233445566778899aabbccddeeff";
    let transfer = keys.file_scope(id, "ann", "bo");
    let ann = file_client(&keys, addr("203.0.113.10:1000"), &transfer, "ann", 1);
    let bo = file_client(&keys, addr("198.51.100.20:2000"), &transfer, "bo", 0);
    let (ra, rb) = pair(&mut fw, &keys, &ann, &bo, t);

    let packet = vec![7u8; MAX_DATA];
    let sent = |fw: &mut Forwarder, c: &Client, peer: SocketAddr, n: usize, unix: u64| {
        (0..n).filter(|_| !fw.handle(c.addr, &send_indication(peer, &packet), t, unix).is_empty()).count()
    };
    let mib = 1024 * 1024;
    assert_eq!(sent(&mut fw, &ann, rb, 129, UNIX), mib / MAX_DATA, "Ann is stopped past her day's limit");
    assert_eq!(fw.forwarded_today(&keys.person_tag("ann"), UNIX), mib as u64, "her count is exactly her limit");
    assert_eq!(sent(&mut fw, &ann, rb, 1, UNIX), 0, "and stays stopped");
    assert_eq!(sent(&mut fw, &bo, ra, 3, UNIX), 3, "Bo, with no limit, still answers her");
    assert_eq!(fw.forwarded_today(&keys.person_tag("bo"), UNIX), 3 * MAX_DATA as u64, "Bo's own count, apart from Ann's");

    // Ann's second transfer, to Dee: the same tag, so it is stopped too.
    let second = keys.file_scope("ffeeddccbbaa99887766554433221100", "ann", "dee");
    let ann2 = file_client(&keys, addr("203.0.113.10:1001"), &second, "ann", 1);
    let dee = file_client(&keys, addr("198.51.100.40:4000"), &second, "dee", 0);
    let (_, rd) = pair(&mut fw, &keys, &ann2, &dee, t);
    assert_eq!(sent(&mut fw, &ann2, rd, 1, UNIX), 0, "Ann's limit is hers, across her transfers");

    // Cy, with a limit of her own in another transfer, is not held to Ann's count.
    let third = keys.file_scope("0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f", "cy", "eve");
    let cy = file_client(&keys, addr("203.0.113.30:3000"), &third, "cy", 1);
    let eve = file_client(&keys, addr("198.51.100.50:5000"), &third, "eve", 0);
    let (_, re) = pair(&mut fw, &keys, &cy, &eve, t);
    assert_eq!(sent(&mut fw, &cy, re, 4, UNIX), 4, "another person still sends");

    // A call between two others: no tag, never counted, however much passes.
    let call = keys.call_scope("fay", "gus");
    let fay = client(&keys, addr("203.0.113.60:6000"), &call);
    let gus = client(&keys, addr("198.51.100.70:7000"), &call);
    let (_, rg) = pair(&mut fw, &keys, &fay, &gus, t);
    let tags_before = fw.forwarded.len();
    assert_eq!(sent(&mut fw, &fay, rg, 200, UNIX), 200, "a call passes 1.6 MB, more than any file limit here");
    assert_eq!(fw.forwarded.len(), tags_before, "and nothing of it is counted");

    // The next UTC day, Ann's count starts again.
    let tomorrow = UNIX + 86_400;
    assert_eq!(fw.forwarded_today(&keys.person_tag("ann"), tomorrow), 0);
    let later = t + Duration::from_secs(2);
    let n = (0..1).filter(|_| !fw.handle(ann.addr, &send_indication(rb, &packet), later, tomorrow).is_empty()).count();
    assert_eq!(n, 1, "the next day Ann sends again");
}

/// The settings: TURN_BIND follows the relay's own BIND_ADDRESS unless set; a bad value is an
/// error, never every interface; TURN_PUBLIC_HOST falls back to TURN_SERVER_HOST, then the bind
/// address when it is one address, and otherwise to nothing, never another server's name.
///
/// Seen red 2026-10-09 with the TURN_BIND default fixed at 0.0.0.0: "a development relay on
/// 127.0.0.1 keeps the forwarder on 127.0.0.1: left: 0.0.0.0, right: 127.0.0.1". Seen red
/// 2026-11-20 with the old fallback put back (`unwrap_or("united-humanity.us")` for every
/// interface): "a server on every interface with no name is given none, never another server's:
/// left: Some(\"united-humanity.us\"), right: None" (BUG-322).
#[test]
fn settings_follow_the_relay_and_refuse_bad_values() {
    let vars = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string());
    let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let every = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
    let host = |s: &Settings| s.public_host.clone();

    let s = Settings::from_vars(vars(&[]), loopback).unwrap();
    assert_eq!(s.bind, loopback, "a development relay on 127.0.0.1 keeps the forwarder on 127.0.0.1");
    assert_eq!((s.port, host(&s).as_deref()), (DEFAULT_PORT, Some("127.0.0.1")));
    let one = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 9));
    assert_eq!(host(&Settings::from_vars(vars(&[]), one).unwrap()).as_deref(), Some("198.51.100.9"), "a server bound to its one address is named by it");

    let s = Settings::from_vars(vars(&[]), every).unwrap();
    assert_eq!(s.bind, every);
    assert_eq!(host(&s), None, "a server on every interface with no name is given none, never another server's");
    assert_eq!(host(&Settings::from_vars(vars(&[("TURN_PUBLIC_HOST", "  ")]), every).unwrap()), None, "a blank name is no name");

    let s = Settings::from_vars(vars(&[("TURN_SERVER_HOST", "relay.example")]), every).unwrap();
    assert_eq!(host(&s).as_deref(), Some("relay.example"));
    let s = Settings::from_vars(vars(&[("TURN_PUBLIC_HOST", "calls.example"), ("TURN_SERVER_HOST", "relay.example"), ("TURN_PORT", "0"), ("TURN_BIND", "127.0.0.1")]), every).unwrap();
    assert_eq!((s.bind, s.port, host(&s).as_deref()), (loopback, 0, Some("calls.example")));

    assert!(Settings::from_vars(vars(&[("TURN_BIND", "lan")]), loopback).is_err(), "a typo is an error, not every interface");
    assert!(Settings::from_vars(vars(&[("TURN_PORT", "34780")]), loopback).is_ok());
    assert!(Settings::from_vars(vars(&[("TURN_PORT", "99999")]), loopback).is_err());
}

/// A RELAY THAT WAS NEVER TOLD ITS PUBLIC NAME OFFERS NO FORWARDER (BUG-322). Bound to every
/// interface with neither TURN_PUBLIC_HOST nor TURN_SERVER_HOST, a relay used to tell its callers
/// to use united-humanity.us, another server's forwarder, which refuses this server's credentials.
/// Now nothing is started: what the apps are sent is a refused credential reply (the "not set up"
/// notice they already show) and `/api/turn-credentials` lists no STUN entry, exactly as with voice
/// off. The control: the same start given a name (bound to loopback, so no firewall is asked)
/// offers its own forwarder under that name, so the refusal is the missing name and nothing else.
///
/// Seen red 2026-11-20 with the nameless branch of `start_from` advertising the old fallback
/// (`state.calls.set_listening("united-humanity.us", settings.port)` before returning, no socket
/// opened): "no name, no forwarder offered: CallCredentials { room: Some(\"lounge\"), call: None,
/// file: None, urls: [\"turn:united-humanity.us:3478?transport=udp\",
/// \"stun:united-humanity.us:3478\"], username: ..., ttl: 3600, refused: false }".
#[test]
fn a_relay_never_told_its_public_name_offers_no_forwarder() {
    use crate::relay::call_credentials::{handle, CallCredentials};
    use crate::relay::relay::{RelayMessage, VoiceRoom};
    use crate::relay::storage::Storage;
    let rt = tokio::runtime::Runtime::new().expect("tokio rt");
    let every = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
    // What alice, seated in voice room "lounge", is sent when her app asks for credentials.
    let ask = |state: &Arc<RelayState>| -> CallCredentials {
        use humanity_protocol::chat_access::{PostLevel, ReadLevel};
        state.db.create_channel("lounge", "Lounge", None, "test", PostLevel::Members).unwrap();
        state.db.set_channel_access("lounge", ReadLevel::Anyone, PostLevel::Members).unwrap();
        rt.block_on(async {
            let seat = ("alice_key".to_string(), "alice_key".to_string());
            state.voice_rooms.write().await.insert("lounge".into(), VoiceRoom { name: "lounge".into(), participants: vec![seat] });
        });
        let mut rx = state.broadcast_tx.subscribe();
        rt.block_on(handle(state, "alice_key", &serde_json::json!({ "type": "call_credentials", "room": "lounge" })));
        std::iter::from_fn(|| rx.try_recv().ok())
            .find_map(|m| match m {
                RelayMessage::CallCredentials { to, creds } if to == "alice_key" => Some(creds),
                _ => None,
            })
            .expect("every request gets a call_credentials reply, granted or refused")
    };

    let nameless = Arc::new(RelayState::new(Storage::open_temp("callfw_nameless")));
    rt.block_on(start_from(&nameless, |_| None, every));
    let creds = ask(&nameless);
    assert!(creds.refused && creds.urls.is_empty(), "no name, no forwarder offered: {creds:?}");
    assert_eq!(nameless.calls.stun_url(), None, "and /api/turn-credentials lists no STUN entry of ours");

    let named = Arc::new(RelayState::new(Storage::open_temp("callfw_named")));
    let vars = |k: &str| match k {
        "TURN_PUBLIC_HOST" => Some("192.0.2.7".to_string()),
        "TURN_BIND" => Some("127.0.0.1".to_string()),
        "TURN_PORT" => Some("0".to_string()),
        _ => None,
    };
    rt.block_on(start_from(&named, vars, every));
    let creds = ask(&named);
    assert!(!creds.refused && !creds.urls.is_empty(), "the control: a named relay offers its forwarder: {creds:?}");
    assert!(creds.urls.iter().all(|u| u.contains(":192.0.2.7:")), "under its own name: {:?}", creds.urls);
}

/// ONE PERSON HOLDS AT MOST 8 LIVE FILE ALLOCATIONS (the relay review of 2026-10-12, rule 5),
/// across all their credentials and addresses, so a person cannot fill the forwarder's slots with
/// file credentials; another person is not held to it, and a call never is.
///
/// Seen red 2026-10-12 with the per-person check taken out of Allocate: "the 9th file allocation
/// of one person" failed (the allocation was made).
#[test]
fn one_person_holds_at_most_eight_live_file_allocations() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    for i in 0..MAX_FILE_PER_PERSON as u8 {
        let scope = keys.file_scope(&format!("{:032x}", i), "ann", "bo");
        let c = file_client(&keys, SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 3, i, 1)), 1000), &scope, "ann", 0);
        allocate(&mut fw, &keys, &c, t);
    }
    let ninth = keys.file_scope(&format!("{:032x}", 99), "ann", "cy");
    let c = file_client(&keys, addr("10.3.99.1:1000"), &ninth, "ann", 0);
    assert_eq!(code(&only_reply(fw.handle(c.addr, &allocate_request(&keys, &c, UNIX), t, UNIX), c.addr)), Some(486), "one file allocation past MAX_FILE_PER_PERSON for one person");
    let bo = file_client(&keys, addr("10.4.0.1:1000"), &ninth, "bo", 0);
    allocate(&mut fw, &keys, &bo, t);
    let call = keys.call_scope("ann", "dee");
    allocate(&mut fw, &keys, &client(&keys, addr("10.5.0.1:1000"), &call), t);
}

/// Allocate for `c` over stream connection `id` (TURN over TCP, call_stream.rs); its relayed
/// address. The answer goes down that connection, never out of the UDP port.
fn allocate_on_stream(fw: &mut Forwarder, keys: &CallKeys, c: &Client, id: u64, t: Instant) -> SocketAddr {
    let ep = Endpoint::stream(c.addr, id);
    let outs = fw.handle(ep, &allocate_request(keys, c, UNIX), t, UNIX);
    assert_eq!(outs.len(), 1, "one answer: {outs:?}");
    assert_eq!(outs[0].to, ep, "down the stream it came on");
    assert_ne!(outs[0].to, c.addr, "and never as a datagram to the same address");
    let m = Message::parse(&outs[0].bytes).unwrap();
    assert_eq!(code(&outs[0].bytes), None, "Allocate over a stream must succeed");
    assert_eq!(decode_xor_address(m.get(ATTR_XOR_MAPPED_ADDRESS).unwrap(), &m.txid), Some(c.addr), "the caller's address, as nginx passed it");
    decode_xor_address(m.get(ATTR_XOR_RELAYED_ADDRESS).unwrap(), &m.txid).unwrap()
}

/// A CALLER OVER TLS AND A CALLER OVER UDP IN ONE CALL (2026-12-08, calls over port 443): the stream
/// caller's allocation is in the same room as the datagram caller's, so data passes both ways, the
/// stream caller's share going down its connection and the other's out of the UDP port.
///
/// Seen red 2026-12-08 with `deliver` addressing every relayed message as a datagram to the peer's
/// address (`Endpoint::udp(peer.addr)`): "the stream caller gets B's data down its connection: left:
/// Endpoint { addr: 203.0.113.10:1000, stream: None }, right: Endpoint { addr: 203.0.113.10:1000,
/// stream: Some(7) }".
#[test]
fn a_caller_over_a_stream_and_a_caller_over_udp_share_one_room() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let a = client(&keys, addr("203.0.113.10:1000"), &room);
    let b = client(&keys, addr("198.51.100.20:2000"), &room);
    let ea = Endpoint::stream(a.addr, 7);
    let ra = allocate_on_stream(&mut fw, &keys, &a, 7, t);
    let rb = allocate(&mut fw, &keys, &b, t);

    let outs = fw.handle(ea, &permission_request(&keys, &a, rb, UNIX), t, UNIX);
    assert_eq!((outs.len(), outs[0].to), (1, ea));
    assert_eq!(code(&outs[0].bytes), None, "a stream caller may open toward an allocation of its room");
    assert_eq!(code(&only_reply(fw.handle(b.addr, &permission_request(&keys, &b, ra, UNIX), t, UNIX), b.addr)), None);

    let outs = fw.handle(ea, &send_indication(rb, b"over tls"), t, UNIX);
    assert_eq!(relayed_to(&outs, b.addr), vec![(None, Some(ra), b"over tls".to_vec())], "B gets the stream caller's data by datagram");
    let outs = fw.handle(b.addr, &send_indication(ra, b"over udp"), t, UNIX);
    assert_eq!(outs.len(), 1);
    assert_eq!(outs[0].to, ea, "the stream caller gets B's data down its connection");

    assert_eq!(code(&fw.handle(ea, &bind_request(&keys, &a, 0x4001, rb, UNIX), t, UNIX)[0].bytes), None);
    assert_eq!(code(&only_reply(fw.handle(b.addr, &bind_request(&keys, &b, 0x4002, ra, UNIX), t, UNIX), b.addr)), None);
    // ChannelData off a stream arrives padded to four bytes (RFC 8656 section 12.5); the padding is
    // not data.
    let mut padded = channel_data(0x4001, b"abcde");
    padded.extend_from_slice(&[0, 0, 0]);
    let outs = fw.handle(ea, &padded, t, UNIX);
    assert_eq!(relayed_to(&outs, b.addr), vec![(Some(0x4002), None, b"abcde".to_vec())], "the padding stays behind");
    let outs = fw.handle(b.addr, &channel_data(0x4002, b"back"), t, UNIX);
    assert_eq!(outs, vec![Out { to: ea, bytes: channel_data(0x4001, b"back") }]);
}

/// A stream caller and a datagram caller at the same address are two callers: a datagram can never
/// act on the stream's allocation (437), nor a second connection from the same address on the
/// first's.
///
/// Seen red 2026-12-08 with `on_allocation_request` finding the allocation by the address alone (the
/// connection number left out): the datagram's Refresh acted on the stream's allocation and its
/// answer went down the stream, "left: Endpoint { addr: 203.0.113.10:1000, stream: Some(1) }, right:
/// 203.0.113.10:1000".
#[test]
fn a_stream_caller_and_a_datagram_caller_at_one_address_are_two_callers() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let a = client(&keys, addr("203.0.113.10:1000"), &room);
    allocate_on_stream(&mut fw, &keys, &a, 1, t);
    let refresh = authed(&keys, &a, METHOD_REFRESH, UNIX, |_| {});
    assert_eq!(code(&only_reply(fw.handle(a.addr, &refresh, t, UNIX), a.addr)), Some(437), "a datagram from the same address");
    let other = Endpoint::stream(a.addr, 2);
    let outs = fw.handle(other, &refresh, t, UNIX);
    assert_eq!((outs.len(), outs[0].to, code(&outs[0].bytes)), (1, other, Some(437)), "another connection from the same address");
    let outs = fw.handle(Endpoint::stream(a.addr, 1), &refresh, t, UNIX);
    assert_eq!(code(&outs[0].bytes), None, "the control: its own connection refreshes it");
}

/// A CLOSED STREAM ENDS ITS ALLOCATION AT ONCE (RFC 8656: over TCP or TLS an allocation belongs to
/// its connection): the room's other caller can no longer open toward its relayed address, and the
/// address is free again, without waiting out the allocation's lifetime.
///
/// Seen red 2026-12-08 with `stream_closed` doing nothing: the allocation count after the close,
/// "left: 2, right: 1".
#[test]
fn a_closed_stream_ends_its_allocation_at_once() {
    let keys = CallKeys::generate();
    let t = Instant::now();
    let mut fw = forwarder(&keys, t);
    let room = keys.room_scope("lounge");
    let a = client(&keys, addr("203.0.113.10:1000"), &room);
    let b = client(&keys, addr("198.51.100.20:2000"), &room);
    let ra = allocate_on_stream(&mut fw, &keys, &a, 3, t);
    allocate(&mut fw, &keys, &b, t);
    assert_eq!(code(&only_reply(fw.handle(b.addr, &permission_request(&keys, &b, ra, UNIX), t, UNIX), b.addr)), None, "the control");
    assert_eq!(fw.allocation_count(), 2);
    fw.stream_closed(Endpoint::stream(a.addr, 3));
    assert_eq!(fw.allocation_count(), 1);
    assert_eq!(
        code(&only_reply(fw.handle(b.addr, &permission_request(&keys, &b, ra, UNIX), t, UNIX), b.addr)),
        Some(403),
        "after the close, a permission toward the closed caller's address"
    );
    let outs = fw.handle(b.addr, &send_indication(ra, b"anyone there"), t, UNIX);
    assert!(outs.is_empty(), "and nothing is sent anywhere: {outs:?}");
}
