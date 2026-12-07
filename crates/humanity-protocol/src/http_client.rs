//! The one way this code builds an async HTTP client (reqwest), and the TLS every one of them speaks
//! (2026-12-06, the dependency pass that moved reqwest from 0.12 to 0.13).
//!
//! reqwest 0.13's own TLS choice is aws-lc-rs as rustls's cryptography and the operating system's
//! certificate checker (rustls-platform-verifier). Neither is what this project runs on: rustls here
//! has one provider, ring (so `rustls::ClientConfig::builder()` in tokio-tungstenite and tungstenite
//! never has two to choose from and never panics), the server build compiles no C cryptography
//! library, and the trusted roots are the Mozilla list compiled in (webpki-roots), the same on a
//! Debian server, a Windows desktop and a phone, where the platform checker needs Java classes the
//! app's APK does not carry. So reqwest is built with `rustls-no-provider` and handed this finished
//! configuration: ring, TLS 1.2 and 1.3, the webpki roots, HTTP/1.1 offered by ALPN: the choices reqwest
//! 0.12's `rustls-tls` feature made for every client before the move.
//!
//! A client built any other way (`reqwest::Client::new()`, `reqwest::get`) panics in 0.13 with
//! `rustls-no-provider`, because no process-wide provider is installed: every client, tests
//! included, starts from [`client_builder`] or [`client`].

use std::sync::{Arc, OnceLock};

/// The cryptography every TLS connection of this project uses: rustls's ring provider. The desktop's
/// ureq agents take it too (src/net/http.rs), so the app and the server speak TLS the same way.
pub fn crypto_provider() -> Arc<rustls::crypto::CryptoProvider> {
    static PROVIDER: OnceLock<Arc<rustls::crypto::CryptoProvider>> = OnceLock::new();
    PROVIDER.get_or_init(|| Arc::new(rustls::crypto::ring::default_provider())).clone()
}

/// The TLS configuration every reqwest client here speaks: ring, TLS 1.2 and 1.3, the Mozilla roots
/// compiled in, HTTP/1.1 by ALPN. Each client gets its own copy (rustls keeps a client's session
/// cache inside its config); the roots are built once.
pub fn tls_config() -> rustls::ClientConfig {
    static ROOTS: OnceLock<Arc<rustls::RootCertStore>> = OnceLock::new();
    let roots = ROOTS.get_or_init(|| Arc::new(rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() }));
    let mut config = rustls::ClientConfig::builder_with_provider(crypto_provider())
        .with_safe_default_protocol_versions()
        .expect("ring supports TLS 1.2 and 1.3")
        .with_root_certificates(roots.clone())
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The TLS a client speaks is ours: ring is the provider (its cipher suites are ring's), the
    /// Mozilla roots are all there, HTTP/1.1 is offered by ALPN. (The versions, 1.2 and 1.3, are
    /// `with_safe_default_protocol_versions`; rustls 0.23 keeps the check of them to itself.)
    #[test]
    fn the_tls_is_ring_with_the_mozilla_roots() {
        let c = tls_config();
        let ring = rustls::crypto::ring::default_provider();
        assert_eq!(
            c.crypto_provider().cipher_suites.iter().map(|s| s.suite()).collect::<Vec<_>>(),
            ring.cipher_suites.iter().map(|s| s.suite()).collect::<Vec<_>>(),
        );
        assert_eq!(c.alpn_protocols, vec![b"http/1.1".to_vec()]);
        assert!(webpki_roots::TLS_SERVER_ROOTS.len() > 100, "the compiled-in root list is the full Mozilla list");
    }

    /// A client builds without a process-wide provider installed (reqwest 0.13 panics on that path
    /// when it is left to choose one itself), so plain-HTTP tests and the server start alike work.
    #[test]
    fn a_client_builds_with_no_provider_installed() {
        let _ = client();
        let _ = client_builder().timeout(std::time::Duration::from_secs(1)).build().unwrap();
    }
}
