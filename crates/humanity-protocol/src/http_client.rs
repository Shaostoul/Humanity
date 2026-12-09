//! The one way this code builds an async HTTP client (reqwest), and the TLS every Rust connection of
//! this project speaks (2026-12-06: reqwest 0.12 to 0.13, then the provider moved from ring to
//! aws-lc-rs for the hybrid post-quantum key exchange, docs/reference/research/2026-12-06-pq-tls/).
//!
//! **The provider.** rustls here has ONE provider in every build (desktop, relay, phone):
//! aws-lc-rs, which offers X25519MLKEM768 (X25519 with ML-KEM-768) first and sends an X25519 share
//! beside it, so a server without ML-KEM still answers in the same round trip
//! (docs/reference/cryptography.md, the Transport row). Being the only one compiled is what makes
//! `rustls::ClientConfig::builder()` in tungstenite and tokio-tungstenite (the desktop's and the
//! phone's chat socket, the relay's federation socket) take it too: with two providers compiled in,
//! that call panics. ring, the provider until 2026-12-06, has no ML-KEM; rustls 0.23.48 deprecates it
//! for that reason. Both are C underneath (ring compiles BoringSSL-derived C sources too); AWS-LC was
//! already linked into the desktop and the phone app through str0m's DTLS certificate, so moving to
//! it removed a C library there and added one only to the server build.
//!
//! **The roots.** The Mozilla list compiled in (webpki-roots), the same on a Debian server, a Windows
//! desktop and a phone, never the operating system's certificate checker (reqwest 0.13's own choice,
//! rustls-platform-verifier), which needs Java classes the app's APK does not carry. So reqwest is
//! built with `rustls-no-provider` and handed this finished configuration: aws-lc-rs, TLS 1.2 and
//! 1.3, the webpki roots, HTTP/1.1 offered by ALPN.
//!
//! A client built any other way (`reqwest::Client::new()`, `reqwest::get`) panics in 0.13 with
//! `rustls-no-provider`, because no process-wide provider is installed: every client, tests
//! included, starts from [`client_builder`] or [`client`].

use std::sync::{Arc, OnceLock};

/// rustls itself, for the one connection here that is not HTTP: the desktop's TURN over TLS
/// (src/net/turn_stream.rs, calls from networks that let only web traffic out), which drives a
/// `rustls::ClientConnection` on its own call loop's socket. The same rustls 0.23 every client here
/// is built on, so the app names no second copy of it.
pub use rustls;

/// The cryptography every TLS connection of this project uses: rustls's aws-lc-rs provider, the
/// hybrid X25519MLKEM768 first among its key exchanges. The desktop's ureq agents take it too
/// (src/net/http.rs), so the app and the server speak TLS the same way.
pub fn crypto_provider() -> Arc<rustls::crypto::CryptoProvider> {
    static PROVIDER: OnceLock<Arc<rustls::crypto::CryptoProvider>> = OnceLock::new();
    PROVIDER.get_or_init(|| Arc::new(rustls::crypto::aws_lc_rs::default_provider())).clone()
}

/// The TLS configuration every reqwest client here speaks: aws-lc-rs, TLS 1.2 and 1.3, the Mozilla
/// roots compiled in, HTTP/1.1 by ALPN. Each client gets its own copy (rustls keeps a client's
/// session cache inside its config); the roots are built once.
pub fn tls_config() -> rustls::ClientConfig {
    static ROOTS: OnceLock<Arc<rustls::RootCertStore>> = OnceLock::new();
    let roots = ROOTS.get_or_init(|| Arc::new(rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() }));
    config_trusting(roots.clone())
}

/// The TLS configuration of the desktop's TURN-over-TLS client (src/net/turn_stream.rs): exactly
/// [`tls_config`] (the provider, TLS 1.2 and 1.3, the Mozilla roots), offering the ALPN name RFC 7443
/// gives TURN, "stun.turn", in place of HTTP/1.1. nginx's stream module, which ends that TLS on the
/// server, chooses no ALPN, and a client that offers one still connects.
pub fn turn_tls_config() -> rustls::ClientConfig {
    turn_alpn(tls_config())
}

/// [`turn_tls_config`] trusting `roots` instead of the Mozilla list: a test's own local server.
#[cfg(any(test, feature = "test-support"))]
pub fn turn_tls_config_trusting(roots: Arc<rustls::RootCertStore>) -> rustls::ClientConfig {
    turn_alpn(config_trusting(roots))
}

fn turn_alpn(mut config: rustls::ClientConfig) -> rustls::ClientConfig {
    config.alpn_protocols = vec![b"stun.turn".to_vec()];
    config
}

/// [`tls_config`] with the given roots in place of the Mozilla list: the one builder, so a test that
/// trusts its own local server's certificate speaks exactly what every client speaks.
fn config_trusting(roots: Arc<rustls::RootCertStore>) -> rustls::ClientConfig {
    let mut config = rustls::ClientConfig::builder_with_provider(crypto_provider())
        .with_safe_default_protocol_versions()
        .expect("aws-lc-rs supports TLS 1.2 and 1.3")
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    config
}

/// A reqwest client builder with this project's TLS already in it. Add timeouts, a resolver, a
/// redirect policy and the rest as before, then `build()`.
pub fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder().tls_backend_preconfigured(tls_config())
}

/// A reqwest client with this project's TLS and reqwest's defaults otherwise, what
/// `reqwest::Client::new()` was. Panics only if the client cannot be built at all, as `new()` did.
pub fn client() -> reqwest::Client {
    client_builder().build().expect("the HTTP client could not be built")
}

/// A TLS 1.3 server on 127.0.0.1 that accepts ONE key-exchange group, for the tests that prove which
/// group a client offers (here, the desktop's chat socket in src/net/ws_client.rs and its requests in
/// src/net/http.rs, the relay's federation socket). Loopback only: no firewall prompt, nothing leaves
/// the machine. Behind the `test-support` feature, since a crate's #[cfg(test)] items never reach
/// another crate's tests.
///
/// The caller makes the server's certificate (`rcgen::generate_simple_self_signed`, rcgen on
/// aws-lc-rs as a DEV-dependency of each crate whose tests use this): an optional dependency behind
/// `test-support` would be listed in THIRD-PARTY-NOTICES.txt as built into the server, because
/// `cargo metadata` unifies the features a dev-dependency turns on into the graph the generator
/// walks; a dev-dependency's own edges are never walked.
#[cfg(any(test, feature = "test-support"))]
pub mod test_server {
    use std::io::Read;
    use std::net::{SocketAddr, TcpListener};
    use std::sync::Arc;
    use std::thread::JoinHandle;
    use std::time::Duration;

    pub use rustls::NamedGroup;

    /// One connection's worth of server: started by [`OneGroupServer::hybrid_only`] or
    /// [`OneGroupServer::accepting`], ended by [`OneGroupServer::agreed`].
    pub struct OneGroupServer {
        /// Where it listens (127.0.0.1, a port the system chose).
        pub addr: SocketAddr,
        /// A root store holding the server's self-signed certificate, for a client that should
        /// complete the handshake. A client left on the Mozilla roots refuses it, which is fine for
        /// a test of the group: the server chooses the group from the client's first message, before
        /// the client sees the certificate, so it still reports the group.
        pub roots: Arc<rustls::RootCertStore>,
        handle: JoinHandle<Option<NamedGroup>>,
    }

    impl OneGroupServer {
        /// A server that accepts only the hybrid X25519MLKEM768: a client that does not offer it is
        /// refused (handshake_failure, no group in common). `cert_der` is a self-signed certificate
        /// (DER) and `pkcs8_key_der` its key (PKCS#8 DER).
        pub fn hybrid_only(cert_der: Vec<u8>, pkcs8_key_der: Vec<u8>) -> Self {
            Self::accepting(rustls::crypto::aws_lc_rs::kx_group::X25519MLKEM768, cert_der, pkcs8_key_der)
        }

        /// A server that accepts only `group`, presenting `cert_der` (its key `pkcs8_key_der`).
        pub fn accepting(group: &'static dyn rustls::crypto::SupportedKxGroup, cert_der: Vec<u8>, pkcs8_key_der: Vec<u8>) -> Self {
            let cert = rustls::pki_types::CertificateDer::from(cert_der);
            let key = rustls::pki_types::PrivateKeyDer::Pkcs8(pkcs8_key_der.into());
            let mut provider = rustls::crypto::aws_lc_rs::default_provider();
            provider.kx_groups = vec![group];
            let config = Arc::new(
                rustls::ServerConfig::builder_with_provider(Arc::new(provider))
                    .with_protocol_versions(&[&rustls::version::TLS13])
                    .expect("aws-lc-rs supports TLS 1.3")
                    .with_no_client_auth()
                    .with_single_cert(vec![cert.clone()], key)
                    .expect("the test certificate and key match"),
            );
            let mut roots = rustls::RootCertStore::empty();
            roots.add(cert).expect("the test certificate parses");

            let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
            let addr = listener.local_addr().expect("the bound address");
            let handle = std::thread::spawn(move || {
                let (mut sock, _) = listener.accept().ok()?;
                let _ = sock.set_read_timeout(Some(Duration::from_secs(10)));
                let _ = sock.set_write_timeout(Some(Duration::from_secs(10)));
                let mut conn = rustls::ServerConnection::new(config).ok()?;
                while conn.is_handshaking() {
                    if conn.complete_io(&mut sock).is_err() {
                        break;
                    }
                }
                if !conn.is_handshaking() {
                    // A finished handshake: answer nothing, and wait for the client to hang up, so
                    // it is never cut off mid-read. (A WebSocket client's upgrade request is read
                    // and dropped: the test is over by then.)
                    let mut buf = [0u8; 4096];
                    let mut tls = rustls::Stream::new(&mut conn, &mut sock);
                    while matches!(tls.read(&mut buf), Ok(n) if n > 0) {}
                }
                conn.negotiated_key_exchange_group().map(|g| g.name())
            });
            OneGroupServer { addr, roots: Arc::new(roots), handle }
        }

        /// Wait for the one connection to end; the group the server agreed with the client, or
        /// `None` when they had none in common (or the client never sent its first message).
        pub fn agreed(self) -> Option<NamedGroup> {
            self.handle.join().expect("the test server's thread")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_server::OneGroupServer;
    use super::*;
    use std::net::TcpStream;
    use std::time::Duration;

    /// A loopback server that accepts only the hybrid, with a fresh self-signed certificate for
    /// `localhost`.
    fn hybrid_only_server() -> OneGroupServer {
        let c = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).expect("a test certificate");
        OneGroupServer::hybrid_only(c.cert.der().to_vec(), c.signing_key.serialize_der())
    }

    /// The TLS a client speaks is ours: aws-lc-rs is the provider (its cipher suites are aws-lc-rs's)
    /// and it offers the hybrid X25519MLKEM768 FIRST (ring's first group is X25519: this test was
    /// run red on ring before the move, 2026-12-06), the Mozilla roots are all there, HTTP/1.1 is
    /// offered by ALPN. (The versions, 1.2 and 1.3, are `with_safe_default_protocol_versions`; rustls
    /// 0.23 keeps the check of them to itself.)
    #[test]
    fn the_tls_is_aws_lc_rs_offering_the_hybrid_first() {
        let c = tls_config();
        let aws = rustls::crypto::aws_lc_rs::default_provider();
        assert_eq!(
            c.crypto_provider().cipher_suites.iter().map(|s| s.suite()).collect::<Vec<_>>(),
            aws.cipher_suites.iter().map(|s| s.suite()).collect::<Vec<_>>(),
        );
        assert_eq!(c.crypto_provider().kx_groups.first().map(|g| g.name()), Some(rustls::NamedGroup::X25519MLKEM768));
        assert_eq!(c.alpn_protocols, vec![b"http/1.1".to_vec()]);
        assert!(webpki_roots::TLS_SERVER_ROOTS.len() > 100, "the compiled-in root list is the full Mozilla list");
    }

    /// Opens `config` to `server` the way every client here does (a TCP connection, then rustls), and
    /// gives the group the client agreed, or the handshake's error.
    fn handshake(server: &OneGroupServer, config: rustls::ClientConfig) -> Result<Option<rustls::NamedGroup>, String> {
        let mut sock = TcpStream::connect(server.addr).map_err(|e| e.to_string())?;
        let _ = sock.set_read_timeout(Some(Duration::from_secs(10)));
        let name = rustls::pki_types::ServerName::try_from("localhost").unwrap();
        let mut conn = rustls::ClientConnection::new(Arc::new(config), name).map_err(|e| e.to_string())?;
        while conn.is_handshaking() {
            conn.complete_io(&mut sock).map_err(|e| e.to_string())?;
        }
        Ok(conn.negotiated_key_exchange_group().map(|g| g.name()))
    }

    /// The hybrid end to end: a server on 127.0.0.1 that accepts ONLY X25519MLKEM768 completes a
    /// TLS 1.3 handshake with this project's client configuration, and both sides report that group.
    /// A client offering only the classical X25519 (what ring offered first, and what a client
    /// without ML-KEM sends) is refused by the same server, so the success above can only be the
    /// hybrid.
    #[test]
    fn a_hybrid_only_server_is_reached_and_a_classical_only_client_is_refused() {
        let server = hybrid_only_server();
        let ours = handshake(&server, config_trusting(server.roots.clone()));
        assert_eq!(ours, Ok(Some(rustls::NamedGroup::X25519MLKEM768)), "our client and a hybrid-only server");
        assert_eq!(server.agreed(), Some(rustls::NamedGroup::X25519MLKEM768), "the server's side of the same handshake");

        let server = hybrid_only_server();
        let mut classical = rustls::crypto::aws_lc_rs::default_provider();
        classical.kx_groups = vec![rustls::crypto::aws_lc_rs::kx_group::X25519];
        let config = rustls::ClientConfig::builder_with_provider(Arc::new(classical))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(server.roots.clone())
            .with_no_client_auth();
        let refused = handshake(&server, config);
        assert!(refused.is_err(), "a classical-only client must not reach a hybrid-only server: {refused:?}");
        assert_eq!(server.agreed(), None, "no group in common");
    }

    /// The same through reqwest itself, the relay's outbound requests (federation, backups, link
    /// previews, Web Push, alert webhooks): a request from [`client`] reaches a hybrid-only server's
    /// handshake with X25519MLKEM768, then fails, as it must, on the server's self-signed
    /// certificate (the group is chosen from the client's first message, before the certificate is
    /// checked), so this also proves reqwest speaks the configuration it was handed.
    #[test]
    fn a_reqwest_client_offers_the_hybrid_post_quantum_key_exchange() {
        let server = hybrid_only_server();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let url = format!("https://127.0.0.1:{}/x", server.addr.port());
        // Inside the runtime: reqwest arms the timeout's timer when the request is made.
        let result = runtime.block_on(async { client().get(url).timeout(Duration::from_secs(10)).send().await });
        assert!(result.is_err(), "the test server's self-signed certificate must be refused");
        assert_eq!(server.agreed(), Some(rustls::NamedGroup::X25519MLKEM768), "the group the server agreed with reqwest");
    }

    /// A client builds without a process-wide provider installed (reqwest 0.13 panics on that path
    /// when it is left to choose one itself), so plain-HTTP tests and the server start alike work.
    #[test]
    fn a_client_builds_with_no_provider_installed() {
        let _ = client();
        let _ = client_builder().timeout(std::time::Duration::from_secs(1)).build().unwrap();
    }
}
