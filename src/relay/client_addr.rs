//! Who a request comes from: the one place the relay decides a client's address (2026-10-22).
//!
//! THE PROBLEM. The relay normally sits behind nginx, so every connection it sees comes from
//! nginx on the same machine (127.0.0.1). The visitor's own address arrives in a header nginx
//! writes: `X-Real-IP` (`proxy_set_header X-Real-IP $remote_addr;`, the address nginx saw) or
//! `X-Forwarded-For`. But a header is only text. A visitor who reaches the relay DIRECTLY (a
//! relay listening on every address with its port open, a dev node, a home node on a LAN) can
//! write any `X-Real-IP` it likes, and nginx itself passes a client's own `X-Forwarded-For`
//! through unless a location replaces it, and `$proxy_add_x_forwarded_for` only APPENDS to what
//! the client sent. Before this file the WebSocket's per-address limits (identify attempts, new
//! accounts an hour) read the FIRST `X-Forwarded-For` entry, the one the client writes, so a
//! script could give itself a new address on every connection.
//!
//! THE RULE. A header naming the client is believed only when the connection itself comes from
//! a TRUSTED PROXY ([`TrustedProxies`], loopback by default, `TRUSTED_PROXIES` to change). From
//! a trusted proxy: `X-Real-IP` when it holds an address that is not itself a proxy; otherwise
//! the right-most `X-Forwarded-For` entry that is not a proxy (each proxy appends the address it
//! saw, so everything to the left of the last one is the client's own writing); otherwise the
//! proxy's address itself. From anyone else: the connection's own address, and every header is
//! ignored.
//!
//! ONE CHOKE POINT. [`crate::relay::ip_limit::edge`] runs this for every request before any
//! route sees it, then REWRITES the headers: `X-Forwarded-For` is removed and `X-Real-IP` set to
//! the address decided here (or removed when there is none). So every reader downstream (the
//! WebSocket's limits in mod.rs `ws_handler`, the Files page's counts in files_counts.rs
//! `address_of`, the copyright form's daily limit) reads one header that can be believed, the
//! way nginx's own realip module rewrites `$remote_addr`.
//!
//! TOR'S CIRCUITS (2026-11-29, onion.rs). A request that came in by the onion door is counted by
//! the address Tor's PROXY line gave its circuit, one in [`TOR_CIRCUITS`], and by nothing else: no
//! header, no trusted proxy, never "this computer" for reach ([`decide`]). [`bucket`] counts that
//! range by the WHOLE address, where any other IPv6 address counts as its /64 (the /64 would merge
//! every circuit back into one). And only the onion door can produce such an address: at the
//! relay's own port an address in the range, whether a connection's own or a trusted proxy's
//! header, counts as no address at all (the shared "unknown"), so per-circuit counting is never
//! given to anyone the onion listener did not let in.

use std::net::{IpAddr, Ipv6Addr};

use axum::http::HeaderMap;

/// The environment variable that names the trusted proxies: addresses or networks separated by
/// commas (`127.0.0.1, ::1, 10.0.0.0/8`), or `none` to trust no proxy at all. Unset: loopback.
pub const TRUSTED_PROXIES_ENV: &str = "TRUSTED_PROXIES";

/// The header nginx sets from the connection itself (`proxy_set_header X-Real-IP $remote_addr;`).
pub const REAL_IP: &str = "x-real-ip";
/// The header each proxy appends to (`$proxy_add_x_forwarded_for`); the client may write its start.
pub const FORWARDED_FOR: &str = "x-forwarded-for";

/// One address or network a proxy may connect from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Net {
    addr: IpAddr,
    /// How many leading bits must match (32 or 128 for one address).
    prefix: u8,
}

impl Net {
    fn parse(text: &str) -> Option<Net> {
        let text = text.trim();
        let (addr, prefix) = match text.split_once('/') {
            Some((a, p)) => (a.trim().parse::<IpAddr>().ok()?, Some(p.trim().parse::<u8>().ok()?)),
            None => (text.parse::<IpAddr>().ok()?, None),
        };
        let max = if addr.is_ipv4() { 32 } else { 128 };
        let prefix = prefix.unwrap_or(max);
        (prefix <= max).then_some(Net { addr, prefix })
    }

    fn contains(&self, ip: IpAddr) -> bool {
        match (self.addr, plain(ip)) {
            (IpAddr::V4(net), IpAddr::V4(ip)) => {
                let mask = if self.prefix == 0 { 0 } else { u32::MAX << (32 - self.prefix as u32) };
                u32::from(net) & mask == u32::from(ip) & mask
            }
            (IpAddr::V6(net), IpAddr::V6(ip)) => {
                let mask = if self.prefix == 0 { 0 } else { u128::MAX << (128 - self.prefix as u32) };
                u128::from(net) & mask == u128::from(ip) & mask
            }
            _ => false,
        }
    }
}

/// An IPv4 address written as IPv6 (`::ffff:203.0.113.7`) as the IPv4 address it is; any other
/// address as it is. A dual-stack listener reports IPv4 peers in the IPv6 form.
pub fn plain(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(ip),
        v4 => v4,
    }
}

/// The proxies whose headers about a client are believed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedProxies {
    nets: Vec<Net>,
}

impl Default for TrustedProxies {
    /// From `TRUSTED_PROXIES`, or loopback when it is unset.
    fn default() -> Self {
        TrustedProxies::from_setting(std::env::var(TRUSTED_PROXIES_ENV).ok().as_deref())
    }
}

impl TrustedProxies {
    /// Loopback only: nginx on the same machine, the setup every guide describes.
    pub fn loopback() -> TrustedProxies {
        TrustedProxies { nets: vec![Net::parse("127.0.0.0/8").unwrap(), Net::parse("::1").unwrap()] }
    }

    /// No proxy at all: every connection's own address is the client's, and every header is
    /// ignored. For a relay that faces the internet directly.
    pub fn none() -> TrustedProxies {
        TrustedProxies { nets: Vec::new() }
    }

    /// The setting's text (see [`TRUSTED_PROXIES_ENV`]): None or blank is loopback, `none` is no
    /// proxy, anything else a list. An entry that is not an address or a network is left out and
    /// said in the log, so a typo never trusts more than was written.
    pub fn from_setting(text: Option<&str>) -> TrustedProxies {
        let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
            return TrustedProxies::loopback();
        };
        if text.eq_ignore_ascii_case("none") {
            return TrustedProxies::none();
        }
        let mut nets = Vec::new();
        for entry in text.split(',').map(str::trim).filter(|e| !e.is_empty()) {
            match Net::parse(entry) {
                Some(net) => nets.push(net),
                None => tracing::warn!("{TRUSTED_PROXIES_ENV}: '{entry}' is not an address or a network, so it is not trusted"),
            }
        }
        TrustedProxies { nets }
    }

    /// Whether `ip` is one of the trusted proxies.
    pub fn trusts(&self, ip: IpAddr) -> bool {
        self.nets.iter().any(|n| n.contains(ip))
    }
}

/// The address a request comes from, by the rule at the top of this file. `peer` is the
/// connection's own address (None when the server was not started with it, which only tests
/// do: then no header is believed and the answer is None, the shared "unknown").
pub fn client_ip(peer: Option<IpAddr>, headers: &HeaderMap, trusted: &TrustedProxies) -> Option<IpAddr> {
    let peer = plain(peer?);
    if !trusted.trusts(peer) {
        return Some(peer);
    }
    let real = headers
        .get(REAL_IP)
        .and_then(|v| v.to_str().ok())
        .and_then(|t| t.trim().parse::<IpAddr>().ok())
        .map(plain);
    if let Some(ip) = real.filter(|ip| !trusted.trusts(*ip)) {
        return Some(ip);
    }
    // Right to left: the last entry was written by the proxy that connected to us, and each
    // proxy before it wrote the one to its left. The first one that is not a proxy is the client;
    // everything further left is the client's own writing and is never read.
    let forwarded: Vec<IpAddr> = headers
        .get_all(FORWARDED_FOR)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .filter_map(|t| t.trim().parse::<IpAddr>().ok())
        .map(plain)
        .collect();
    if let Some(ip) = forwarded.iter().rev().find(|ip| !trusted.trusts(**ip)) {
        return Some(*ip);
    }
    // Every hop a proxy, or no header at all: the request is the proxy's own (or a local
    // process's). Its address is the honest answer.
    Some(real.or(forwarded.first().copied()).unwrap_or(peer))
}

/// The connection's own address for deciding REACH (audience.rs: whether a client is on this
/// computer or on this local network), when the request came straight from the client; None when
/// it came through a proxy (H1, the review of the signed requests' rounds 3 and 4, 2026-11-21).
///
/// [`client_ip`] is right for COUNTING (limits, the Files page's counts): a trusted proxy's header
/// names the visitor. It is wrong for REACH: through any proxy on this computer the client is the
/// proxy's own 127.0.0.1 or whatever the visitor wrote, so a Tor visitor counted as this computer
/// and a written `X-Real-IP` put a stranger on the local network. So for reach:
/// - any forwarding header present (`X-Real-IP`, `X-Forwarded-For`, `Forwarded`, `Via`): None, a
///   header never makes a client local;
/// - a connection from a trusted proxy that is not this computer (a `TRUSTED_PROXIES` network): None;
/// - otherwise the connection's own address. A loopback connection with no header is "this
///   computer", which a Tor-style forwarder (it passes no header) also is: audience.rs takes it for
///   this computer's names only, never a LAN name, and a node with a forwarded name lists no
///   loopback name at all (host_node.rs `node_public_hosts`).
pub fn direct_peer(peer: Option<IpAddr>, headers: &HeaderMap, trusted: &TrustedProxies) -> Option<IpAddr> {
    let peer = plain(peer?);
    let forwarded = [REAL_IP, FORWARDED_FOR, "forwarded", "via"].iter().any(|h| headers.contains_key(*h));
    if forwarded || (trusted.trusts(peer) && !peer.is_loopback()) {
        return None;
    }
    Some(peer)
}

/// The edge's [`direct_peer`] decision (ip_limit.rs `edge`, made before it rewrites the headers),
/// carried to the handlers as a request extension for audience.rs `Arrival::from_parts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectPeer(pub Option<IpAddr>);

/// Test builds only: the header a test sends to stand in for a client connecting from another
/// address (every test connection comes from 127.0.0.1). The edge takes it as the connection's own
/// address and removes it. No product build has it.
#[cfg(test)]
pub const TEST_RAW_PEER: &str = "x-hum-test-raw-peer";

/// Test builds only: the address a test's [`TEST_RAW_PEER`] header names, removed from `headers`.
#[cfg(test)]
pub fn take_test_raw_peer(headers: &mut HeaderMap) -> Option<IpAddr> {
    headers.remove(TEST_RAW_PEER).and_then(|v| v.to_str().ok().and_then(|t| t.trim().parse().ok()))
}

/// What a request with no address counts as: one shared bucket, which can only be stricter.
pub const UNKNOWN: &str = "unknown";

/// The first 96 bits of every address Tor gives a circuit (tor(1), `HiddenServiceExportCircuitID`:
/// "We encode the "global circuit identifier" as the last 32-bits of the first IPv6 address", its
/// example being `fc00:dead:beef:4dad::ffff:ffff`): `fc00:dead:beef:4dad::/96`.
pub const TOR_CIRCUITS: [u16; 6] = [0xfc00, 0xdead, 0xbeef, 0x4dad, 0, 0];

/// [`TOR_CIRCUITS`] as text, for the log and the admin view.
pub const TOR_CIRCUITS_TEXT: &str = "fc00:dead:beef:4dad::/96";

/// Whether `ip` is in Tor's circuit range ([`TOR_CIRCUITS`]).
pub fn is_tor_circuit(ip: IpAddr) -> bool {
    matches!(plain(ip), IpAddr::V6(v6) if v6.segments()[..6] == TOR_CIRCUITS)
}

/// The bucket an address counts in: an IPv4 address as itself, an IPv6 address as its /64 (one
/// home or one phone is usually given a whole /64, and can pick any address in it), no address as
/// [`UNKNOWN`]. An address in Tor's circuit range ([`TOR_CIRCUITS`]) counts by the WHOLE address:
/// each is one circuit to the onion door (onion.rs), and its /64 would put every onion visitor in
/// one bucket again. Only the onion door produces one ([`decide`]). files_counts.rs `address_of`
/// reads through this.
pub fn bucket(ip: Option<IpAddr>) -> String {
    match ip.map(plain) {
        Some(IpAddr::V4(v4)) => v4.to_string(),
        Some(IpAddr::V6(v6)) if is_tor_circuit(IpAddr::V6(v6)) => v6.to_string(),
        Some(IpAddr::V6(v6)) => {
            let s = v6.segments();
            format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
        }
        None => UNKNOWN.to_string(),
    }
}

/// What the edge decides about one request ([`decide`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decided {
    /// The address it is counted by: None is the shared [`UNKNOWN`].
    pub ip: Option<IpAddr>,
    /// The connection's own address for REACH ([`direct_peer`]): None through any proxy.
    pub direct: Option<IpAddr>,
    /// The address is a trusted proxy's own, so the edge's allowance is tenfold (ip_limit.rs).
    pub via_proxy: bool,
}

/// The edge's one decision about a request (ip_limit.rs `edge`).
///
/// By the onion door (`onion_door`, onion.rs): the address of the circuit Tor named in the PROXY
/// line the door read (`circuit`), and nothing else. No header is read, so an onion visitor's own
/// `X-Real-IP` is never believed, whatever `TRUSTED_PROXIES` says; it is never a trusted proxy's
/// own, so the tenfold allowance never applies; and it is never direct, so it is never "this
/// computer" or "this local network" for a name's reach (Tor stands between). A circuit outside
/// Tor's range, or none (the door lets no such connection in), is no address: the shared unknown.
///
/// By the relay's own port or the owner's door: [`client_ip`] and [`direct_peer`] as always, but an
/// address in Tor's circuit range counts as none (the shared unknown), so the whole-address counting
/// [`bucket`] gives that range belongs to connections the onion door let in, never to a client on a
/// network that routes the range or a proxy's header naming it.
pub fn decide(onion_door: bool, circuit: Option<Ipv6Addr>, peer: Option<IpAddr>, headers: &HeaderMap, trusted: &TrustedProxies) -> Decided {
    if onion_door {
        let ip = circuit.map(IpAddr::V6).filter(|ip| is_tor_circuit(*ip));
        return Decided { ip, direct: None, via_proxy: false };
    }
    let ip = client_ip(peer, headers, trusted).filter(|ip| !is_tor_circuit(*ip));
    let direct = direct_peer(peer, headers, trusted);
    Decided { ip, direct, via_proxy: ip.is_some_and(|ip| trusted.trusts(ip)) }
}

/// How long one key of [`tag_for_log`] lives before a new one, made at random, replaces it.
pub const LOG_TAG_KEY_LIFETIME: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// What an address (or any other identifier, such as a key) is called in the relay's log, when a
/// line must say that refusals keep coming from one place (2026-12-08, the privacy review): a
/// short tag (`a-` and 8 hex digits) from a keyed BLAKE3 of the text, under a key made at random
/// in memory and replaced every [`LOG_TAG_KEY_LIFETIME`] and at every start. Nobody can turn a
/// tag back into the address, not even with a list of every address or every member's public key
/// (the key is never written anywhere), and tags from different days or runs cannot be matched.
/// The log names no address and no person (tests/relay_log_privacy_lint.rs): the journal keeps
/// everything with no time limit of its own, and nginx's own log, which keeps addresses about 3
/// days for fail2ban, is where an address can be found while it still matters.
pub(crate) fn tag_for_log(text: &str) -> String {
    tag_for_log_at(text, std::time::Instant::now())
}

/// [`tag_for_log`] at `now` (the tests move the clock).
fn tag_for_log_at(text: &str, now: std::time::Instant) -> String {
    use std::sync::Mutex;
    // reuse: not a reuse. A secret that must change on a schedule, never data kept to save work;
    // turning reuse off could only make every tag a fresh guess.
    static KEY: Mutex<Option<(std::time::Instant, [u8; 32])>> = Mutex::new(None);
    let key = {
        let mut held = KEY.lock().unwrap_or_else(|e| e.into_inner());
        match *held {
            Some((made, key)) if now.saturating_duration_since(made) < LOG_TAG_KEY_LIFETIME => key,
            _ => {
                let fresh = rand::random::<[u8; 32]>();
                *held = Some((now, fresh));
                fresh
            }
        }
    };
    tag_under(&key, text)
}

/// The tag `text` gets under `key`.
fn tag_under(key: &[u8; 32], text: &str) -> String {
    let mut h = blake3::Hasher::new_keyed(key);
    h.update(b"hum/log-tag/v1\n");
    h.update(text.as_bytes());
    // text-cut-ok: a BLAKE3 hex string is ASCII, one byte per character
    format!("a-{}", &h.finalize().to_hex()[..8])
}

/// Replace the client headers with the one address decided here, so every reader after the edge
/// reads what can be believed: `X-Forwarded-For` goes, `X-Real-IP` is the address (or goes).
pub fn rewrite(headers: &mut HeaderMap, ip: Option<IpAddr>) {
    headers.remove(FORWARDED_FOR);
    headers.remove(REAL_IP);
    if let Some(ip) = ip {
        if let Ok(v) = axum::http::HeaderValue::from_str(&ip.to_string()) {
            headers.insert(REAL_IP, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE LOG'S STAND-IN FOR AN ADDRESS (2026-12-08): the same address gives the same tag while
    /// one key lives, two addresses give two tags, the tag holds nothing of the address, and once
    /// the key's day is over the same address gets a different tag (so tags cannot be matched
    /// across days). The key itself changes the tag: nobody without it can work one out.
    #[test]
    fn a_log_tag_hides_the_address_and_lasts_a_day() {
        let t0 = std::time::Instant::now();
        let a = tag_for_log_at("203.0.113.7", t0);
        assert_eq!(a.len(), 10, "a- and 8 hex digits: {a}");
        // text-cut-ok: the tag is "a-" and hex digits, all ASCII
        assert!(a.starts_with("a-") && a[2..].chars().all(|c| c.is_ascii_hexdigit()), "{a}");
        // The address itself never appears. (Not "no 203 or 113 anywhere": the tag's 8 hex digits come
        // from a random key, so such digits turn up by chance about 0.3% of the time; that check
        // failed once on 2026-12-09 with the code correct.)
        assert!(!a.contains("203.0.113.7") && !a.contains('.'), "the tag holds none of the address: {a}");
        assert_eq!(tag_for_log_at("203.0.113.7", t0 + std::time::Duration::from_secs(3600)), a, "the same address an hour later");
        assert_ne!(tag_for_log_at("203.0.113.8", t0), a, "a different address, a different tag");
        let later = t0 + LOG_TAG_KEY_LIFETIME + std::time::Duration::from_secs(1);
        assert_ne!(tag_for_log_at("203.0.113.7", later), a, "a tag a day later still matched");
        assert_ne!(tag_under(&[1; 32], "203.0.113.7"), tag_under(&[2; 32], "203.0.113.7"), "the key changes the tag");
    }

    fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.append(axum::http::HeaderName::from_bytes(k.as_bytes()).unwrap(), v.parse().unwrap());
        }
        h
    }

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    /// A HEADER FROM A CONNECTION THAT IS NOT A PROXY IS NEVER BELIEVED: someone reaching the
    /// relay directly from 198.51.100.9 who writes `X-Real-IP: 203.0.113.7` (or any
    /// `X-Forwarded-For`) is 198.51.100.9. From nginx on loopback the same headers are believed.
    ///
    /// Seen red 2026-10-22 with the `trusts(peer)` check taken out of `client_ip` (headers read
    /// from anyone): "a direct client's X-Real-IP was believed / left: 203.0.113.7".
    #[test]
    fn a_header_from_a_connection_that_is_not_a_proxy_is_never_believed() {
        let t = TrustedProxies::loopback();
        let spoof = headers(&[("x-real-ip", "203.0.113.7"), ("x-forwarded-for", "192.0.2.1")]);
        assert_eq!(client_ip(Some(ip("198.51.100.9")), &spoof, &t), Some(ip("198.51.100.9")), "a direct client's X-Real-IP was believed");
        assert_eq!(client_ip(Some(ip("127.0.0.1")), &spoof, &t), Some(ip("203.0.113.7")), "nginx on loopback is believed");
        assert_eq!(client_ip(Some(ip("::ffff:127.0.0.1")), &spoof, &t), Some(ip("203.0.113.7")), "loopback written as IPv6");
        assert_eq!(client_ip(Some(ip("127.0.0.1")), &spoof, &TrustedProxies::none()), Some(ip("127.0.0.1")), "no trusted proxy: nothing is believed");
        assert_eq!(client_ip(None, &spoof, &t), None, "no connection address: no header is believed");
    }

    /// X-FORWARDED-FOR IS READ FROM THE RIGHT: the client writes the left of it, each proxy
    /// appends what it saw, so the right-most entry that is not a proxy is the client. X-Real-IP
    /// wins when it names a client; one naming a proxy falls through to the walk.
    ///
    /// Seen red 2026-10-22 with the walk taking the FIRST entry (the old ws_handler reading):
    /// "the client's own first entry was believed / left: 6.6.6.6".
    #[test]
    fn x_forwarded_for_is_read_from_the_right() {
        let t = TrustedProxies::from_setting(Some("127.0.0.1, 10.0.0.0/8"));
        let chain = headers(&[("x-forwarded-for", "6.6.6.6, 203.0.113.7, 10.1.2.3")]);
        assert_eq!(client_ip(Some(ip("127.0.0.1")), &chain, &t), Some(ip("203.0.113.7")), "the client's own first entry was believed");
        let both = headers(&[("x-real-ip", "198.51.100.4"), ("x-forwarded-for", "6.6.6.6")]);
        assert_eq!(client_ip(Some(ip("127.0.0.1")), &both, &t), Some(ip("198.51.100.4")), "X-Real-IP first");
        let real_is_proxy = headers(&[("x-real-ip", "10.0.0.2"), ("x-forwarded-for", "203.0.113.7, 10.0.0.2")]);
        assert_eq!(client_ip(Some(ip("127.0.0.1")), &real_is_proxy, &t), Some(ip("203.0.113.7")));
        assert_eq!(client_ip(Some(ip("127.0.0.1")), &headers(&[]), &t), Some(ip("127.0.0.1")), "no header: the proxy's own request");
        let two = headers(&[("x-forwarded-for", "6.6.6.6"), ("x-forwarded-for", "203.0.113.8")]);
        assert_eq!(client_ip(Some(ip("127.0.0.1")), &two, &t), Some(ip("203.0.113.8")), "two header lines read as one list");
    }

    #[test]
    fn the_setting_reads_addresses_networks_and_none() {
        assert_eq!(TrustedProxies::from_setting(None), TrustedProxies::loopback());
        assert_eq!(TrustedProxies::from_setting(Some("  ")), TrustedProxies::loopback());
        assert_eq!(TrustedProxies::from_setting(Some("NONE")), TrustedProxies::none());
        let t = TrustedProxies::from_setting(Some("10.0.0.0/8, 2001:db8::/32, bogus, 192.0.2.5"));
        assert!(t.trusts(ip("10.200.1.1")) && t.trusts(ip("2001:db8:5::1")) && t.trusts(ip("192.0.2.5")));
        assert!(!t.trusts(ip("192.0.2.6")) && !t.trusts(ip("127.0.0.1")), "only what was written");
        assert!(Net::parse("10.0.0.0/33").is_none() && Net::parse("::1/129").is_none());
    }

    #[test]
    fn a_bucket_is_an_ipv4_address_or_an_ipv6_slash_64() {
        assert_eq!(bucket(Some(ip("203.0.113.7"))), "203.0.113.7");
        assert_eq!(bucket(Some(ip("::ffff:203.0.113.7"))), "203.0.113.7");
        assert_eq!(bucket(Some(ip("2001:db8:1:2:ffff::9"))), "2001:db8:1:2::/64");
        assert_eq!(bucket(None), UNKNOWN);
    }

    /// THE /64 MERGE DOES NOT APPLY TO TOR'S CIRCUIT RANGE: two circuits to the onion door are two
    /// buckets, where two addresses of any other /64 (a neighbouring range included) are one.
    ///
    /// Seen red 2026-11-29 with `bucket` as it was (every IPv6 address as its /64): "two circuits
    /// are two buckets / left: \"fc00:dead:beef:4dad::/64\" / right: \"fc00:dead:beef:4dad::/64\"".
    #[test]
    fn a_tor_circuit_counts_by_its_whole_address() {
        let one = bucket(Some(ip("fc00:dead:beef:4dad::1")));
        let two = bucket(Some(ip("fc00:dead:beef:4dad::ffff:ffff")));
        assert_ne!(one, two, "two circuits are two buckets");
        assert_eq!(two, "fc00:dead:beef:4dad::ffff:ffff", "the whole address, as Rust writes it");
        assert_eq!(bucket(Some(ip("2001:db8:1:2::1"))), bucket(Some(ip("2001:db8:1:2::2"))), "any other /64 is still one bucket");
        // Outside the /96 Tor uses (a bit set in the 32 bits before the circuit's number): its /64.
        assert_eq!(bucket(Some(ip("fc00:dead:beef:4dad:1::5"))), "fc00:dead:beef:4dad::/64");
        assert_eq!(bucket(Some(ip("fc00:dead:beef:4dae::5"))), "fc00:dead:beef:4dae::/64", "the next /64 is not Tor's");
        assert!(is_tor_circuit(ip("fc00:dead:beef:4dad::")) && !is_tor_circuit(ip("fc00:dead:beef:4dad:0:1::")));
    }

    /// ONLY THE ONION DOOR COUNTS BY CIRCUIT. At the relay's own port an address in Tor's circuit
    /// range, a connection's own or a trusted proxy's header, is no address (the shared unknown),
    /// never a bucket of its own.
    ///
    /// Seen red 2026-11-29 with the range filter taken out of the port's branch of `decide`: "a
    /// trusted proxy's header naming a circuit is no address / left: Some(fc00:dead:beef:4dad::5) /
    /// right: None".
    #[test]
    fn only_the_onion_door_counts_by_circuit() {
        let t = TrustedProxies::loopback();
        let names_circuit = headers(&[("x-real-ip", "fc00:dead:beef:4dad::5")]);
        let port = decide(false, None, Some(ip("127.0.0.1")), &names_circuit, &t);
        assert_eq!(port.ip, None, "a trusted proxy's header naming a circuit is no address");
        let lan = decide(false, None, Some(ip("fc00:dead:beef:4dad::6")), &headers(&[]), &t);
        assert_eq!(lan.ip, None, "a connection from the range at the port is no address");
        assert_eq!(decide(false, None, Some(ip("2001:db8::9")), &headers(&[]), &t).ip, Some(ip("2001:db8::9")), "anyone else as always");
    }

    /// BY THE ONION DOOR NOTHING BUT THE CIRCUIT IS BELIEVED: the circuit Tor named is the address,
    /// every header is ignored even when TRUSTED_PROXIES would trust the range, the tenfold
    /// allowance never applies, and the connection is never direct (reach).
    ///
    /// Seen red 2026-11-29 with the onion branch reading the headers through `client_ip` as the
    /// port does: "an onion visitor's own X-Real-IP is never believed / left: Some(203.0.113.7) /
    /// right: Some(fc00:dead:beef:4dad::5)"; and with the tenfold allowance given there: "never
    /// the trusted proxy's tenfold allowance".
    #[test]
    fn by_the_onion_door_nothing_but_the_circuit_is_believed() {
        let t = TrustedProxies::loopback();
        let circuit: Ipv6Addr = "fc00:dead:beef:4dad::5".parse().unwrap();
        let lenient = TrustedProxies::from_setting(Some("127.0.0.0/8, fc00::/7"));
        let spoof = headers(&[("x-real-ip", "203.0.113.7"), ("x-forwarded-for", "198.51.100.1")]);
        let onion = decide(true, Some(circuit), Some(ip("127.0.0.1")), &spoof, &lenient);
        assert_eq!(onion.ip, Some(IpAddr::V6(circuit)), "an onion visitor's own X-Real-IP is never believed");
        assert_eq!(onion.direct, None, "Tor stands between: never this computer");
        assert!(!onion.via_proxy, "never the trusted proxy's tenfold allowance");
        let stray = decide(true, Some("2001:db8::1".parse().unwrap()), None, &spoof, &lenient);
        assert_eq!(stray.ip, None, "a circuit outside Tor's range is no address");
        assert_eq!(decide(true, None, Some(ip("127.0.0.1")), &spoof, &t).ip, None, "no circuit: no address");
    }

    #[test]
    fn the_rewrite_leaves_one_header_that_can_be_believed() {
        let mut h = headers(&[("x-real-ip", "6.6.6.6"), ("x-forwarded-for", "6.6.6.6"), ("x-forwarded-for", "7.7.7.7")]);
        rewrite(&mut h, Some(ip("198.51.100.9")));
        assert_eq!(h.get(REAL_IP).unwrap(), "198.51.100.9");
        assert!(h.get(FORWARDED_FOR).is_none());
        rewrite(&mut h, None);
        assert!(h.get(REAL_IP).is_none());
    }
}
