//! The desktop's HTTP client: ureq 3 with this project's TLS, and the one way a request is begun
//! (2026-12-06, the dependency pass that moved ureq from 2.12 to 3, now 3.6).
//!
//! ureq 3 picks its own rustls provider and certificate roots unless told otherwise, reads a proxy
//! from the environment (`HTTP_PROXY` and the like), sets no limit on opening a connection and
//! follows ten redirects. None of that is what this app did: its TLS is rustls with one provider,
//! aws-lc-rs, which offers the hybrid post-quantum key exchange X25519MLKEM768 first, and the
//! Mozilla roots compiled in (the same choice every reqwest client of the server makes,
//! `humanity_protocol::http_client`, docs/reference/cryptography.md, the Transport row), and ureq 2
//! as built here read no proxy from the environment,
//! gave a connection 30 s to open and followed five redirects. So ureq is built with
//! `rustls-no-provider` and every agent starts from [`config`], which says all of that. A request on
//! ureq's own default agent (`ureq::get`) would find no provider and fail on its first https address,
//! so the app begins its requests with [`get`], [`post`], [`put`] and [`head`] here, or on an agent
//! built from [`config`] (`tests/http_client_lint.rs` holds it to that).
//!
//! What else changed with ureq 3, for whoever reads a call site:
//! - An answer is `http::Response<ureq::Body>` ([`Response`]): `status()` is an
//!   `http::StatusCode` (`.as_u16()`), a header is read through `headers()` ([`header`]), and the
//!   body is read with [`text`] (10 MB at most, as ureq 2's `into_string` was) or streamed with
//!   `into_body().into_reader()` (no limit, as `into_reader` was).
//! - A 4xx or 5xx answer is still an error by default, `Error::StatusCode(code)`, but it no longer
//!   carries the answer. A call whose words come from the server's body asks for every answer with
//!   [`RequestExt::keep_refusals`] and splits it with [`refusal`].
//! - ureq 2's `timeout` (the whole request) is `timeout_global` ([`RequestExt::within`] for one
//!   request), `timeout_connect` keeps its name, and `timeout_read` / `timeout_write` (how long one
//!   read or write may wait, the idle limit the updater and the file transfers depend on) are
//!   `timeout_per_read` / `timeout_per_write` ([`idle_agent`]).
//! - A header is `.header(name, value)` (ureq 2's `.set`), a body is `.send(..)` (`send_string`,
//!   `send_bytes`, and a reader through `ureq::SendBody`), and a POST or PUT with no body is
//!   `.send_empty()`.
//! - ureq 3 never retries a request by itself; ureq 2 retried a GET once when a pooled connection
//!   turned out closed. The callers that matter retry on their own (the updater, the resumable
//!   upload, the file fetches).
//! - An error's words no longer name the address (ureq 2's did), and a refusal reads
//!   `http status: 404` where ureq 2 wrote `<url>: status code 404`.
//! - ureq 3 asks for gzip on every request, a ranged one too (ureq 2 asked for none with a
//!   `Range`): a gzipped range is a slice of the compressed file, so a download that continues a
//!   file asks for the rest with [`RequestExt::from_byte`], which asks for the file's own bytes.
//! - An answer ureq unpacks from gzip no longer carries its `Content-Length` (the length of the
//!   packed body): a total read from it is unknown there, as for a chunked answer.
//! - The address is read by `http::Uri` where ureq 2 used the WHATWG parser (the `url` crate, which
//!   the signed requests, the updater's mirror check and the web reader judge a host by). Where the
//!   two would name different servers, `http::Uri` refuses the address; the tests below hold that.

use std::time::Duration;

/// An answer from a server: its status, headers and body.
pub type Response = ureq::http::Response<ureq::Body>;

/// The TLS every desktop request speaks: rustls with aws-lc-rs (the hybrid X25519MLKEM768 first), the
/// Mozilla roots compiled in.
fn tls() -> ureq::tls::TlsConfig {
    ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .unversioned_rustls_crypto_provider(humanity_protocol::http_client::crypto_provider())
        .build()
}

/// An agent's settings with this app's choices in them (the TLS above, no proxy from the
/// environment, 30 s to open a connection, five redirects at most); add timeouts, a redirect limit
/// or a user agent, then `.build().new_agent()`.
pub fn config() -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    let builder = ureq::Agent::config_builder().tls_config(tls()).proxy(None).timeout_connect(Some(Duration::from_secs(30))).max_redirects(5);
    // In a lib test every agent reaches this machine only (`loopback_only`, below).
    #[cfg(test)]
    let builder = builder.middleware(loopback_only);
    builder
}

/// Lib tests reach this machine only (BUG-526, 2026-12-15): a request for any other host fails at
/// once, before a name is looked up or a connection opened, with an error naming the address and
/// this rule. Every agent starts from [`config`], the shared one included, so this one middleware
/// covers every request the app's code can begin; a per-request setting
/// ([`RequestExt::within`]) keeps the agent's middleware. WHY: the phone sweep draws every page as
/// a tester connected to united-humanity.us sees it, and a page that asked that server for
/// something on open was measured by whether the live answer came back inside the frames (the
/// Files page counted 2 or 0 faults by the runner's speed, BUG-520), while every test run, on CI
/// and on every developer's PC, loaded the production server. A test that needs an answer runs a
/// server on 127.0.0.1 or seeds the state the answer would have filled. A redirect is followed
/// inside ureq, past the middleware: a loopback test server that redirects elsewhere is not
/// caught here (none does).
#[cfg(test)]
fn loopback_only(request: ureq::http::Request<ureq::SendBody>, next: ureq::middleware::MiddlewareNext) -> Result<Response, ureq::Error> {
    let host = request.uri().host().unwrap_or_default();
    if is_loopback_host(host) {
        return next.handle(request);
    }
    let refused = format!(
        "{} {} refused: a lib test reaches 127.0.0.1, ::1 and localhost only (src/net/http.rs, loopback_only; BUG-526). Run a server on loopback, or seed the state the answer would fill.",
        request.method(),
        request.uri()
    );
    eprintln!("{refused}");
    Err(ureq::Error::Other(refused.into()))
}

/// Whether `host` (as `http::Uri` reads it, an IPv6 address in brackets) names this machine:
/// `localhost`, or a loopback address (127.0.0.0/8, ::1) spelled in full.
#[cfg(test)]
fn is_loopback_host(host: &str) -> bool {
    let bare = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
    bare.eq_ignore_ascii_case("localhost") || bare.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// An agent with this app's choices and the given idle limits: a connection that does not open in
/// `connect`, or a read or a write that waits longer than `idle`, ends the request (ureq 2's
/// `timeout_connect`, `timeout_read` and `timeout_write`). No limit on the whole request.
pub fn idle_agent(connect: Duration, idle: Duration) -> ureq::Agent {
    config().timeout_connect(Some(connect)).timeout_per_read(Some(idle)).timeout_per_write(Some(idle)).build().new_agent()
}

/// An agent with this app's choices and a limit on each whole request (ureq 2's agent `timeout`).
pub fn agent_within(limit: Duration) -> ureq::Agent {
    config().timeout_global(Some(limit)).build().new_agent()
}

/// The agent the requests with no agent of their own share (what `ureq::get` used): this app's
/// choices and no limit on a whole request, as ureq 2's default had none. Its connections are kept
/// for reuse.
pub fn agent() -> &'static ureq::Agent {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT.get_or_init(|| config().build().new_agent())
}

/// A GET on the shared [`agent`].
pub fn get(url: &str) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
    agent().get(url)
}

/// A HEAD on the shared [`agent`].
pub fn head(url: &str) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
    agent().head(url)
}

/// A POST on the shared [`agent`].
pub fn post(url: &str) -> ureq::RequestBuilder<ureq::typestate::WithBody> {
    agent().post(url)
}

/// A PUT on the shared [`agent`].
pub fn put(url: &str) -> ureq::RequestBuilder<ureq::typestate::WithBody> {
    agent().put(url)
}

/// A DELETE on the shared [`agent`], with a body: a signed delete carries its signature there, never
/// in the address (BUG-518), as the relay's market reads it (`DELETE /api/listings/{id}/reviews/{review}`).
pub fn delete(url: &str) -> ureq::RequestBuilder<ureq::typestate::WithBody> {
    agent().delete(url).force_send_body()
}

/// A file of any kind from `url`, with `header` or else the token its members' room wants: at most `max` bytes, with the words for a larger
/// one (told its size) and for a fetch that did not work (told why). It takes as long as it needs while bytes keep coming: only a connection
/// that will not open, or a minute of silence, ends it.
pub fn fetch_at_most(url: &str, header: Option<(&str, &str)>, max: usize, too_large: impl Fn(i64) -> String, failed: impl Fn(String) -> String) -> Result<Vec<u8>, String> {
    let mut req = idle_agent(Duration::from_secs(30), Duration::from_secs(60)).get(url);
    if let Some((name, value)) = header {
        req = req.header(name, value);
    } else if let Some(token) = crate::net::upload_auth::token_for(url) {
        // A members-only room's file answers its readers alone (BUG-282).
        req = req.header(crate::net::upload_auth::HEADER, &token);
    }
    let resp = req.call().map_err(|e| failed(e.to_string()))?;
    if let Some(declared) = self::header(&resp, "Content-Length").and_then(|v| v.trim().parse::<usize>().ok()) {
        if declared > max {
            return Err(too_large(declared as i64));
        }
    }
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(resp.into_body().into_reader(), max as u64 + 1), &mut bytes).map_err(|e| failed(e.to_string()))?;
    if bytes.len() > max {
        return Err(too_large(bytes.len() as i64));
    }
    Ok(bytes)
}

/// The settings a single request here changes on its own.
pub trait RequestExt: Sized {
    /// This request with a limit on the whole of it (ureq 2's per-request `timeout`).
    fn within(self, limit: Duration) -> Self;
    /// This request answering every status as `Ok`, so a refusal's body (the server's own words)
    /// can be read: split the result with [`refusal`].
    fn keep_refusals(self) -> Self;
    /// This request asking for a file from byte `start` on (`Range: bytes=<start>-`), as the file's
    /// own bytes (`Accept-Encoding: identity`): what arrives appends to the bytes already held.
    fn from_byte(self, start: u64) -> Self;
    /// The same for the bytes `first` to `last` alone, both included (`Range: bytes=<first>-<last>`).
    fn bytes(self, first: u64, last: u64) -> Self;
}

impl<B> RequestExt for ureq::RequestBuilder<B> {
    fn within(self, limit: Duration) -> Self {
        self.config().timeout_global(Some(limit)).build()
    }
    fn keep_refusals(self) -> Self {
        self.config().http_status_as_error(false).build()
    }
    fn from_byte(self, start: u64) -> Self {
        self.header("Range", format!("bytes={start}-")).header("Accept-Encoding", "identity")
    }
    fn bytes(self, first: u64, last: u64) -> Self {
        self.header("Range", format!("bytes={first}-{last}")).header("Accept-Encoding", "identity")
    }
}

/// A request made with [`RequestExt::keep_refusals`], split the way ureq 2 answered: `Ok` for an
/// answer below 400, [`Failed::Refused`] with the code and the answer for 4xx and 5xx,
/// [`Failed::Unreached`] for no answer at all.
pub fn refusal(result: Result<Response, ureq::Error>) -> Result<Response, Failed> {
    match result {
        Ok(r) if r.status().as_u16() >= 400 => Err(Failed::Refused(r.status().as_u16(), r)),
        Ok(r) => Ok(r),
        Err(e) => Err(Failed::Unreached(e)),
    }
}

/// Why a [`refusal`] request did not succeed.
#[derive(Debug)]
pub enum Failed {
    /// The server answered 4xx or 5xx: the code, and the answer (its body holds the server's words).
    Refused(u16, Response),
    /// No answer: the address could not be reached, the connection failed or timed out.
    Unreached(ureq::Error),
}

impl std::fmt::Display for Failed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failed::Refused(code, _) => write!(f, "http status: {code}"),
            Failed::Unreached(e) => write!(f, "{e}"),
        }
    }
}

/// A header of an answer, as text (`None` when absent or not text).
pub fn header<'a>(r: &'a Response, name: &str) -> Option<&'a str> {
    r.headers().get(name).and_then(|v| v.to_str().ok())
}

/// An answer's body as text (at most 10 MB, ureq 2's `into_string` limit).
pub fn text(r: Response) -> Result<String, ureq::Error> {
    r.into_body().read_to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lib test reaches this machine only (BUG-526): a request for another host, on the shared
    /// agent or on one built from [`config`], with a per-request limit or without, is refused with
    /// the rule's words before any name is looked up (`.invalid` never resolves, so a guard that let
    /// it through would fail here with the lookup's error, not this one) or any connection opened
    /// (192.0.2.1 is TEST-NET-1, where nothing answers: a connection would end in a timeout error).
    /// The error itself is the proof, not a clock, which a loaded machine would make flaky.
    #[test]
    fn a_lib_test_reaches_this_machine_only() {
        let refused = |result: Result<Response, ureq::Error>, what: &str| match result {
            Err(ureq::Error::Other(e)) => assert!(e.to_string().contains("a lib test reaches 127.0.0.1, ::1 and localhost only"), "{what}: {e}"),
            other => panic!("{what}: expected the loopback rule's refusal, got {other:?}"),
        };
        refused(get("https://united-humanity.invalid/api/files").call(), "a GET on the shared agent");
        refused(post("https://united-humanity.invalid/api/x").within(Duration::from_secs(2)).send("x"), "a POST with a limit of its own");
        refused(agent_within(Duration::from_secs(2)).get("http://192.0.2.1/").call(), "an agent with a whole-request limit");
        refused(idle_agent(Duration::from_secs(2), Duration::from_secs(2)).head("http://192.0.2.1:8080/").call(), "an agent with idle limits");
        refused(config().build().new_agent().put("https://[2001:db8::1]/x").send_empty(), "an agent built from config()");

        for host in ["127.0.0.1", "127.8.9.10", "[::1]", "localhost", "LocalHost"] {
            assert!(is_loopback_host(host), "{host} is this machine");
        }
        // `http://127.1/` and the other shorthands the resolver would read as loopback are refused
        // too: a test spells its address in full.
        for host in ["united-humanity.us", "localhost.united-humanity.us", "127.1", "0x7f.0.0.1", "10.0.0.1", "[2001:db8::1]", "0.0.0.0", "[::]", ""] {
            assert!(!is_loopback_host(host), "{host} is not this machine");
        }
    }

    /// Every agent here speaks the project's TLS and nothing from the environment: ring with the
    /// Mozilla roots, no proxy, ureq 2's 30 s to open a connection and five redirects.
    #[test]
    fn an_agent_has_this_apps_choices() {
        let agent = config().build().new_agent();
        let c = agent.config();
        assert!(c.proxy().is_none(), "no proxy is read from the environment");
        assert_eq!(c.timeouts().connect, Some(Duration::from_secs(30)));
        assert_eq!(c.max_redirects(), 5);
        let tls = c.tls_config();
        assert_eq!(tls.provider(), ureq::tls::TlsProvider::Rustls);
        assert!(matches!(tls.root_certs(), ureq::tls::RootCerts::WebPki));
        let provider = tls.unversioned_rustls_crypto_provider().as_ref().expect("the provider is named, never left to ureq");
        // The very provider the server's clients use (humanity-protocol's tests pin it to ring).
        assert!(std::sync::Arc::ptr_eq(provider, &humanity_protocol::http_client::crypto_provider()));
    }

    /// ureq 3 sends a request where `http::Uri` reads its address; the signed requests name the
    /// server by `audience_of` (humanity_protocol::signed_request), which reads it by hand and by
    /// the WHATWG parser and answers only when both agree. Wherever it answers, the sender's reading
    /// must name the same host and port, or a signature could name one server while the request goes
    /// to another (the round 3 finding C3, again for the new sender).
    #[test]
    fn the_sender_goes_where_the_signature_says() {
        let urls = [
            "https://united-humanity.us/api/x",
            "https://United-Humanity.us:443/ws",
            "http://127.0.0.1:3210/api",
            "http://[::1]:8080/a",
            "https://user:pw@example.org/x",
            "https://victim.example@evil.example/",
            "https://evil.example\\@victim.example/",
            "https://example.org:8443?x=1",
            "https://example.org#frag",
            "http://127.1/",
            "http://0x7f.0.0.1/",
            "http://2130706433/",
            "http://[0:0:0:0:0:0:0:1]/",
            "https://example.org./",
            "https://exa\tmple.org/",
            "https://ex%61mple.org/",
            "https://example.org:0/",
            "https://example.org:65536/",
            "wss://example.org:443/x",
            "https://xn--bcher-kva.example/",
            "https://bücher.example/",
            "https://127.0.0.1\\@public.example/",
            "https://public.example\\@127.0.0.1/",
            "http://0177.0.0.1/",
            "http://10.1/",
            "https://public.example%2f@127.0.0.1/",
        ];
        let mut checked = 0;
        for url in urls {
            let Some(audience) = humanity_protocol::signed_request::audience_of(url) else { continue };
            let uri: ureq::http::Uri = url.parse().unwrap_or_else(|e| panic!("{url}: signed for {audience}, but the sender cannot read it ({e})"));
            let host = uri.host().unwrap_or_default().to_ascii_lowercase();
            let default = match uri.scheme_str() {
                Some("https" | "wss") => 443,
                _ => 80,
            };
            let sent = match uri.port_u16() {
                Some(p) if p != default => format!("{host}:{p}"),
                _ => host,
            };
            assert_eq!(sent, audience, "{url}: the signature names {audience}, the request goes to {sent}");
            checked += 1;
        }
        assert!(checked >= 6, "the plain addresses all give an audience ({checked} did)");

        // The updater's mirror check (`updater::choices::public_host`) and the web reader judge a
        // host by the WHATWG parser; the sender must not reach another one. Wherever both read an
        // address: a name is the same name (or holds a percent sign, which no resolver takes), and
        // an address is spelled the same, or as a shorthand of it (`127.1`, `0x7f.0.0.1`) that the
        // system's resolver reads as that same address, which the check has already judged.
        let mut both = 0;
        for url in urls {
            let (Ok(w), Ok(uri)) = (url::Url::parse(url), url.parse::<ureq::http::Uri>()) else { continue };
            let sent = uri.host().unwrap_or_default().trim_start_matches('[').trim_end_matches(']').to_ascii_lowercase();
            match w.host() {
                Some(url::Host::Domain(d)) => assert!(
                    sent.trim_end_matches('.') == d.trim_end_matches('.') || sent.contains('%'),
                    "{url}: judged as {d}, sent to {sent}"
                ),
                Some(url::Host::Ipv4(ip)) => assert!(
                    match sent.parse::<std::net::Ipv4Addr>() {
                        Ok(spelled) => spelled == ip,
                        Err(_) => sent.chars().all(|c| c.is_ascii_hexdigit() || c == '.' || c == 'x'),
                    },
                    "{url}: judged as {ip}, sent to {sent}"
                ),
                Some(url::Host::Ipv6(ip)) => assert_eq!(sent.parse::<std::net::Ipv6Addr>().ok(), Some(ip), "{url}"),
                None => {}
            }
            both += 1;
        }
        assert!(both >= 10, "most addresses read by both ({both} did)");
    }

    /// A download that continues a file asks for the rest as the file's own bytes: ureq 3 would
    /// otherwise ask for gzip, and a gzipped range is a slice of the packed file, not of the file.
    #[test]
    fn a_range_asks_for_the_files_own_bytes() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut head = Vec::new();
            let mut buf = [0u8; 1024];
            while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = s.read(&mut buf).unwrap();
                if n == 0 {
                    break;
                }
                head.extend_from_slice(&buf[..n]);
            }
            let _ = write!(s, "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 5-6/7\r\nContent-Length: 2\r\nConnection: close\r\n\r\nfg");
            String::from_utf8_lossy(&head).to_ascii_lowercase()
        });
        let r = get(&format!("http://127.0.0.1:{port}/f")).from_byte(5).within(Duration::from_secs(10)).call().unwrap();
        assert_eq!(text(r).unwrap(), "fg");
        let head = server.join().unwrap();
        assert!(head.contains("\r\nrange: bytes=5-\r\n"), "{head}");
        assert!(head.contains("\r\naccept-encoding: identity\r\n") && !head.contains("gzip"), "{head}");
    }

    /// A refusal keeps the server's answer when asked to, and a request with no answer says why.
    #[test]
    fn a_refusal_keeps_the_servers_words() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            let body = "{\"error\":\"not yours\"}";
            let _ = write!(s, "HTTP/1.1 403 Forbidden\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        });
        match refusal(get(&format!("http://127.0.0.1:{port}/x")).keep_refusals().within(Duration::from_secs(10)).call()) {
            Err(Failed::Refused(403, r)) => assert_eq!(text(r).unwrap(), "{\"error\":\"not yours\"}"),
            other => panic!("expected the 403 with its words, got {other:?}"),
        }
        server.join().unwrap();
        // Nothing listens on a port just closed: no answer at all.
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert!(matches!(refusal(get(&format!("http://127.0.0.1:{closed}/x")).keep_refusals().within(Duration::from_secs(10)).call()), Err(Failed::Unreached(_))));
    }

    /// Every desktop request offers the hybrid post-quantum key exchange (2026-12-06,
    /// docs/reference/research/2026-12-06-pq-tls/): a loopback server that accepts ONLY
    /// X25519MLKEM768 agrees that group with the shared agent. The request then fails, as it must, on
    /// the server's self-signed certificate (the group is chosen from the client's first message,
    /// before the certificate is checked). On ring, the provider until that day, this fails.
    #[test]
    fn a_request_offers_the_hybrid_post_quantum_key_exchange() {
        use humanity_protocol::http_client::test_server::{NamedGroup, OneGroupServer};
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).expect("a test certificate");
        let server = OneGroupServer::hybrid_only(cert.cert.der().to_vec(), cert.signing_key.serialize_der());
        let result = get(&format!("https://127.0.0.1:{}/x", server.addr.port())).within(Duration::from_secs(10)).call();
        assert!(result.is_err(), "the test server's self-signed certificate must be refused");
        assert_eq!(server.agreed(), Some(NamedGroup::X25519MLKEM768), "the group the server agreed with the desktop's agent");
    }
}
