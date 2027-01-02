//! Humanity Network relay server.
//!
//! A WebSocket relay that routes signed objects between connected clients.
//! This is the mandatory fallback transport defined in the hybrid network
//! architecture (design/architecture_decisions/hybrid_network.md).

pub mod relay;
pub mod released_ship;
pub mod api;
/// The bug reporter's severities and categories from data/bugs/taxonomy.json, built in (2026-10-24).
pub mod bug_taxonomy;
/// The admin action registry (data/admin/actions.json) and its two endpoints, list and run
/// (2026-10-22, docs/design/in-app-ops.md); the alert-channel and federation actions live under it.
pub mod admin;
/// `GET /api/server-operator`: who runs this server, said by its owner, for the privacy page
/// (2026-11-30, storage/server_operator.rs).
pub mod server_operator;
/// `GET /api/giving`: the Donate page's monthly steps and wishlist as its owner changed them (2027-01-01).
pub mod giving;
/// `GET /api/server-books`: what this server costs and what comes in, signed by its owner
/// (2026-12-22, storage/server_books.rs).
pub mod server_books;
#[cfg(test)]
mod server_operator_tests;
/// Who a request comes from: client headers are believed only from a trusted proxy (2026-10-22).
pub mod client_addr;
/// Per-address limits on every HTTP route, applied by one edge layer (2026-10-22).
pub mod ip_limit;
// Doors by role, the reserved room and the sign-in puzzle (docs/design/flood-defense.md).
pub mod flood;
/// Who may be in the shared world, and the line for the rest (docs/design/flood-defense.md section 15).
pub mod world_line;
pub mod visitors;
/// What this server sends in a month, and how that lasts (docs/design/flood-defense.md section 17).
pub mod post;
pub mod queue_watch;
pub mod traffic;
/// The shared world's lock, and who holds it for how long (docs/design/flood-defense.md section 21).
pub mod cores;
/// How many connections this server has room for (docs/design/flood-defense.md section 24).
pub mod connections;
pub mod crowd;
pub mod by_key;
pub mod world_lock;
pub mod world_room;
/// Numbers an owner sets in a data file and in Server Settings.
pub mod owner_rules;
/// Asking to be let into a shared world for verified people only.
pub mod world_asks;
pub mod world_line_api;
/// The onion door: Tor's onion service on a listener of its own, each circuit counted as its own
/// address from the PROXY line Tor writes (2026-11-29, docs/admin/tor-onion-service.md).
pub mod onion;
pub mod upload_limits;
/// The rules every upload is held to (type lists, sharing switches, the picture strip, the
/// stored name), shared by the single request and the resumable upload (2026-10-11).
pub mod upload_rules;
/// A video's poster picture, sent with the video and kept beside it (2026-11-06,
/// docs/design/media-player.md, "Rung 2: the poster picture").
pub mod poster;
/// Resumable uploads: a big Media file sent in pieces (2026-10-11, docs/design/files-showcase.md
/// "Resumable uploads, exact"); storage in storage/upload_sessions.rs.
pub mod resumable;
/// The Media page's routes (2026-10-11, docs/design/files-showcase.md); storage in storage/files.rs.
pub mod files;
/// Ten-minute tickets that open one members-only Media file without the session's token in the
/// address (R3-8, 2026-10-11).
pub mod files_ticket;
/// Media round 5 (2026-10-12, docs/design/media-round-5-plan.md): the licences an item can carry
/// (data/files/licences.json), views and downloads counted once a person a day, editing an item
/// and its other files, and an item's own page for social sites.
pub mod files_licences;
pub mod files_counts;
pub mod files_edit;
pub mod files_page;
// "Report a copyright problem" and the public takedown log (2026-10-13).
pub mod files_takedown;
pub mod api_v2_agents;
pub mod api_v2_ai;
pub mod api_v2_announce;
pub mod api_v2_credentials;
pub mod api_v2_did;
pub mod api_v2_governance;
/// Scheduled re-votes: the timer that opens a successor proposal when a
/// decision's review date arrives, signed by the server, carrying the
/// predecessor's question copied verbatim. See `docs/design/scheduled-revotes.md`.
pub mod governance_revotes;
pub mod api_v2_liveness;
pub mod api_v2_objects;
pub mod api_v2_recovery;
/// Check a coin (2026-12-22, docs/design/coin-check.md): what Solana says about who can change a coin.
pub mod coin_check;
#[cfg(test)]
mod coin_check_tests;
/// The trades of the coins people look at, read from Solana once a minute (2027-01-01, docs/design/price-chart.md).
pub mod coin_past;
pub mod coin_trades;
/// Recalled products by the numbers on their labels, for the Stuff page (2027-01-01, docs/design/real-products.md).
pub mod recalls;
pub mod api_v2_trust;
pub mod api_v2_zk;
pub mod storage;
/// Chat access levels (2026-11-02, docs/design/chat-access.md): who a key is here, which sockets
/// a channel's lines go to, the check every line meets, and the signed history routes.
pub mod chat_access;
/// The channels every server makes for itself, from data/server/default_channels.json (2026-11-02,
/// docs/design/chat-channels.md): #announcements, #local, #global, #feedback.
/// The server's `/help`, from the one list of commands (2026-12-21).
pub mod chat_commands;
pub mod default_channels;
/// Continuous backup of the database: WAL shipping to a folder, a bucket or another server (2026-10-22).
pub mod backup_stream;
pub mod handlers;
/// The server capability manifest (v0.1113): which features this owner offers,
/// and the maps the two enforcement points read. See the module docs.
pub mod features;
/// The website's front door (2026-11-02, docs/design/front-door.md): the update cards from
/// #announcements, the release list the Devlog reads, and the release signatures the server
/// checked itself before a card says Signed.
pub mod front_door;
pub mod transport;
/// Live video fanout (v0.853.0). A separate BINARY WebSocket path — video never
/// touches the chat relay. See `docs/design/streaming.md`.
pub mod live;
/// `/api/turn-credentials`: since step E (2026-10-09) only our own STUN entry.
pub mod turn;
/// Our own STUN responder and the room-scoped call forwarder on one UDP port, the
/// credentials for it over the signed-in socket, and the STUN/TURN wire codec they
/// share (docs/design/blocking-and-safe-mode.md 10f).
pub mod call_forwarder;
pub mod call_credentials;
pub mod stun_wire;
/// TURN over TCP for the call forwarder, behind nginx's TLS on port 443: calls from networks that
/// block UDP or let only web traffic out (docs/reference/research/2026-12-08-calls-over-443/).
pub mod call_stream;
/// Which websites may call this relay when `ALLOWED_ORIGINS` is not set: only this server's own,
/// never another's (BUG-329).
pub mod origins;
/// Web Push, our own: RFC 8291 payload encryption and the RFC 8292 VAPID token on p256
/// (2026-11-06; `relay.rs`'s `push_send` sends what it builds, through `outbound`'s client).
pub mod web_push;
/// Requests to addresses someone else handed the server (Web Push endpoints, link previews, the
/// planned link check): only to public names, checked by the guarded client's own resolver as it
/// connects, redirects followed hop by hop (2026-11-06, BUG-255: server-side request forgery).
pub mod outbound;
/// POST /api/push/subscribe and /api/push/unsubscribe, signed over the endpoint (BUG-255).
pub mod push_routes;
/// The one check every signed REQUEST passes (2026-11-20, round 2 2026-11-21): fresh, signed over
/// `hum/request/v2\n{audience}\n{purpose}\n{timestamp}` for THIS relay (never a chat message's
/// shape, never another server's), and used once.
pub mod signed_request;
pub mod still_there;
/// The addresses this relay answers to, which every signature made for it names (2026-11-21).
pub mod audience;
/// Signed requests already accepted: bounded, fixed-size entries, oldest forgotten first.
pub mod replay_memory;
#[cfg(test)]
mod audience_tests;
/// The relay's log lines, heard by a test (features.rs's socket tests, BUG-517's stored-row test).
#[cfg(test)]
pub(crate) mod test_log;
#[cfg(test)]
mod signed_request_tests;
/// The database, its log, the keys and the private copies readable by the relay's account
/// alone, set at every start (BUG-285, 2026-11-07).
pub mod owner_only;
/// A file posted in a members-only room, served to that room's readers alone; room tickets for
/// the website (BUG-282, 2026-11-07).
pub mod upload_rooms;
/// The real rooms of a home that is open to everybody, kept while it is.
pub mod home_copies;
/// The website, when this server serves it itself.
mod website;
/// Server→Services privilege bridge (v0.262.16). Tightly-allowlisted
/// daemon start/stop for operator feature control. SECURITY-SENSITIVE —
/// see the module docs; the allowlist is the trust boundary.
pub mod services;

use axum::{
    Router,
    routing::{get, post, delete, patch},
    extract::ws::{WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    middleware,
};
use axum::http::{self, HeaderMap, HeaderValue, StatusCode};
use tower_http::cors::CorsLayer;
use std::sync::Arc;

use relay::RelayState;
use serde_json;
use rusqlite;

/// Refuse anything belonging to a feature the server owner switched off.
///
/// ONE layer over the WHOLE router, deliberately: a per-handler `if enabled`
/// check is how one endpoint gets missed, and a missed endpoint here is not a
/// cosmetic bug — for `vault_backup` it means strangers keep filling a disk the
/// owner said no to. Hiding a tab in the client is not enforcement; the API
/// itself has to say no.
///
/// 403 rather than 404: the route genuinely exists in this build, the owner
/// declined to offer it, and a client deserves to know which is which so it can
/// show "this server does not host X" instead of "something broke".
///
/// The path -> feature map lives in `features::route_feature`.
async fn feature_gate(
    axum::extract::State(state): axum::extract::State<Arc<RelayState>>,
    req: axum::extract::Request,
    next: middleware::Next,
) -> axum::response::Response {
    if let Some(feature) = features::route_feature(req.uri().path()) {
        if !state.features.enabled(feature) {
            return (
                StatusCode::FORBIDDEN,
                axum::Json(serde_json::json!({
                    "error": "feature_disabled",
                    "feature": feature.key(),
                    "message": format!(
                        "This server does not offer {}: '{}' is off in its settings.",
                        feature.summary(),
                        feature.key()
                    ),
                })),
            )
                .into_response();
        }
    }
    next.run(req).await
}

/// ── Browser-origin allowlist: THE white-label seam (v0.1139) ──
///
/// ONE source builds all three browser-origin gates: the WebSocket Origin
/// check (ws_handler), the CORS allow_origin list, and the CSP connect-src.
/// Before this, all three baked the united-humanity hostnames, so browser
/// chat on ANY other domain (public.guide included, and a self-hosted
/// node's own served web client) was refused with 403.
///
/// Configuration: set `ALLOWED_ORIGINS` (comma-separated https origins,
/// e.g. "https://example.org,https://chat.example.org") to run this relay
/// on any domain. Unset, it names only this server: `own_site` (its
/// TURN_PUBLIC_HOST, origins.rs), plus, for the WebSocket, pages it served
/// itself over https; never another server's (BUG-329: until 2026-11-20 an
/// unset list meant united-humanity.us's addresses). The Tauri
/// desktop origins and this relay's own loopback origins (PORT env) are
/// ALWAYS included: the desktop app and the node's own web client must
/// work everywhere without configuration.
fn parse_allowed_origins(env_val: Option<&str>, port: u16, own_site: Option<&str>) -> Vec<String> {
    let mut v: Vec<String> = match env_val {
        Some(s) if !s.trim().is_empty() => s
            .split(',')
            .map(|x| x.trim().trim_end_matches('/').to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        _ => own_site.map(str::to_string).into_iter().collect(),
    };
    v.push("http://tauri.localhost".to_string());
    v.push("https://tauri.localhost".to_string());
    v.push("tauri://localhost".to_string());
    v.push(format!("http://localhost:{port}"));
    v.push(format!("http://127.0.0.1:{port}"));
    v.dedup();
    v
}

pub(crate) fn allowed_origins() -> &'static Vec<String> {
    static ORIGINS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    ORIGINS.get_or_init(|| {
        let env_val = std::env::var("ALLOWED_ORIGINS").ok();
        let port = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(3210);
        let own = origins::own_site(|k| std::env::var(k).ok());
        if !origins::configured(env_val.as_deref()) {
            tracing::warn!("{}", origins::not_configured_line(own.as_deref()));
        }
        let v = parse_allowed_origins(env_val.as_deref(), port, own.as_deref());
        tracing::info!("Browser origin allowlist: {}", v.join(", "));
        v
    })
}

/// The Content-Security-Policy string, with connect-src derived from the
/// SAME origin allowlist (https origin -> wss host, http -> ws host).
///
/// script-src is 'self' alone (2026-11-20, docs/PRIORITIES.md item 6b), as nginx sends for the
/// website (scripts/nginx/humanity.conf): the web pages a self-hosted relay serves from `client/`
/// keep no inline script (their handlers are data-on-*, run by web/shared/safe-markup.js;
/// scripts/tests/inline-script-web.test.js), so an injected <script> or onclick never runs, and
/// safe-markup.js runs only the handlers a page wrote itself (BUG-331: an injected data-on-*
/// attribute ran as script until 2026-11-20). Injected markup can still draw a fake button or
/// link, so every value written into markup is escaped too.
fn csp_value() -> &'static str {
    static CSP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CSP.get_or_init(|| {
        let mut connect = String::from("'self'");
        for o in allowed_origins() {
            if let Some(host) = o.strip_prefix("https://") {
                connect.push_str(" wss://");
                connect.push_str(host);
            } else if let Some(host) = o.strip_prefix("http://") {
                connect.push_str(" ws://");
                connect.push_str(host);
            }
        }
        format!(
            "default-src 'self'; \
             script-src 'self'; \
             style-src 'self' 'unsafe-inline'; \
             img-src 'self' data: https:; \
             connect-src {connect}; \
             font-src 'self'; \
             frame-src 'self'; \
             object-src 'none'; \
             base-uri 'self'; \
             form-action 'self';"
        )
    })
}

#[cfg(test)]
mod allowed_origins_tests {
    use super::parse_allowed_origins;

    /// Unset, the list names only this server (BUG-329): its own site when it has a name, never
    /// united-humanity.us's addresses; a custom list replaces it.
    ///
    /// Seen red 2026-11-20 with the old default put back (united-humanity.us's two addresses for
    /// an unset list): "an unset list names no other server: [\"https://chat.united-humanity.us\",
    /// \"https://united-humanity.us\", ...]".
    #[test]
    fn unset_names_only_this_server_and_custom_domain_replaces_it() {
        for own in [None, Some("https://public.guide")] {
            let d = parse_allowed_origins(None, 3210, own);
            assert!(!d.iter().any(|o| o.contains("united-humanity")), "an unset list names no other server: {d:?}");
            assert!(d.contains(&"tauri://localhost".to_string()), "desktop app always allowed");
            assert!(d.contains(&"http://127.0.0.1:3210".to_string()), "own web client always allowed");
            let public: Vec<&String> = d.iter().filter(|o| o.starts_with("https://") && !o.contains("localhost")).collect();
            assert_eq!(public, own.map(|o| o.to_string()).iter().collect::<Vec<_>>(), "only its own site, when it has a name");
        }

        let c = parse_allowed_origins(Some("https://example.org, https://chat.example.org/"), 4000, Some("https://public.guide"));
        assert!(c.contains(&"https://example.org".to_string()));
        assert!(
            c.contains(&"https://chat.example.org".to_string()),
            "trailing slash trimmed"
        );
        assert!(
            !c.iter().any(|o| o.contains("united-humanity") || o.contains("public.guide")),
            "custom list REPLACES the fallback, its own name included"
        );
        assert!(c.contains(&"http://localhost:4000".to_string()), "port follows PORT");
    }

    #[test]
    fn empty_env_falls_back_to_this_server_alone() {
        let v = parse_allowed_origins(Some("  "), 3210, Some("https://public.guide"));
        assert!(v.contains(&"https://public.guide".to_string()));
        assert!(!v.iter().any(|o| o.contains("united-humanity")), "{v:?}");
    }
}

/// X-Frame-Options + CSP frame-ancestors together prevent clickjacking.
async fn security_headers(
    req: axum::extract::Request,
    next: middleware::Next,
) -> axum::response::Response {
    // Capture whether this is an /uploads response before `req` is consumed —
    // user-uploaded files are served from our own origin, so force them to
    // DOWNLOAD (never render in-origin). Combined with the global nosniff
    // below, this neutralizes the stored-XSS class for ANY uploaded content
    // type (e.g. an SVG/HTML that slipped past the extension filter can no
    // longer execute in our origin and steal the localStorage seed).
    // Defense-in-depth with the upload-side extension blocklist. (Audit
    // 2026-06-12.)
    let is_upload = req.uri().path().starts_with("/uploads");
    let noindex = keep_out_of_search(req.uri().path());
    // A name that starts with a dot under /uploads is never served (R5, 2026-10-11): an upload
    // being copied into place has one (storage/files.rs `STAGED_PREFIX`) until it is whole and
    // counted. Matched before the path is decoded too (`%2e` is a dot).
    if is_upload && hidden_upload_path(req.uri().path()) {
        return (axum::http::StatusCode::NOT_FOUND, "Not found").into_response();
    }
    let mut res = next.run(req).await;
    set_security_headers(res.headers_mut(), is_upload);
    if noindex {
        res.headers_mut().insert("x-robots-tag", HeaderValue::from_static("noindex"));
    }
    res
}

/// Whether an answer at `path` carries `X-Robots-Tag: noindex` (2026-11-02, the site's robots.txt,
/// web/robots.txt). robots.txt asks a crawler not to FETCH a path, but a URL someone linked can
/// still be listed by a search engine without being fetched; this header, on the answer itself,
/// is what keeps it out of the index. Every /api/ answer (people's posts, keys and names, the app's
/// internals), the files people uploaded (/uploads/), and one Files item's own page (/files/<id>):
/// that page is for link previews, which still work (a preview reads the page, it does not list
/// it), while a search engine does not list a person's file unless they ask for it.
pub fn keep_out_of_search(path: &str) -> bool {
    path.starts_with("/api/") || path == "/api" || path.starts_with("/uploads") || path.starts_with("/files/")
}

/// The headers [`security_headers`] puts on every answer. A route that set its own
/// Content-Security-Policy keeps it (Media round 5, 2026-10-12): an item's own page (media_page.rs)
/// carries the static pages' policy, which shows members-only pictures through `blob:` addresses,
/// and its preview picture `default-src 'none'`. Every other answer gets [`csp_value`].
fn set_security_headers(h: &mut axum::http::HeaderMap, is_upload: bool) {
    if is_upload {
        h.insert("content-disposition", HeaderValue::from_static("attachment"));
    }
    h.insert("x-content-type-options",   HeaderValue::from_static("nosniff"));
    h.insert("x-frame-options",          HeaderValue::from_static("SAMEORIGIN"));
    h.insert("referrer-policy",          HeaderValue::from_static("strict-origin-when-cross-origin"));
    // The camera and the microphone for this server's own pages, which call, talk and scan codes with
    // them when it serves the website itself (docs/admin/SELF-HOSTING.md, the `client/` folder), and for
    // no page of anybody else's shown inside one.
    h.insert("permissions-policy",       HeaderValue::from_static("camera=(self), microphone=(self), geolocation=(), payment=()"));
    if h.contains_key("content-security-policy") {
        return;
    }
    // connect-src derives from the SAME allowlist as the WS Origin check
    // and CORS (white-label seam) -- a static fallback only if the built
    // string were somehow not header-safe (it is plain ASCII).
    h.insert(
        "content-security-policy",
        HeaderValue::from_str(csp_value()).unwrap_or_else(|_| {
            HeaderValue::from_static("default-src 'self'; object-src 'none'; base-uri 'self';")
        }),
    );
}

#[cfg(test)]
mod security_header_tests {
    use super::*;

    /// A ROUTE THAT SETS ITS OWN CONTENT-SECURITY-POLICY KEEPS IT (Media round 5): an answer whose
    /// route set one (an item's page, its preview picture) keeps that one; an answer without one
    /// gets the relay's own policy; the other headers land on both.
    ///
    /// Seen red 2026-10-12 with `set_security_headers` inserting the relay's policy over every
    /// answer (the `contains_key` return taken out): "the route's own policy is kept / left:
    /// Some(\"default-src 'self'; script-src 'self' 'unsafe-inline'; ...\") / right:
    /// Some(\"default-src 'none'\")".
    #[test]
    fn a_route_that_sets_its_own_csp_keeps_it() {
        let mut own = axum::http::HeaderMap::new();
        own.insert("content-security-policy", HeaderValue::from_static("default-src 'none'"));
        set_security_headers(&mut own, false);
        assert_eq!(own.get("content-security-policy").and_then(|v| v.to_str().ok()), Some("default-src 'none'"), "the route's own policy is kept");
        assert_eq!(own.get_all("content-security-policy").iter().count(), 1, "and it is the only one");
        assert_eq!(own.get("x-content-type-options").and_then(|v| v.to_str().ok()), Some("nosniff"));

        let mut plain = axum::http::HeaderMap::new();
        set_security_headers(&mut plain, true);
        assert_eq!(plain.get("content-security-policy").and_then(|v| v.to_str().ok()), Some(csp_value()), "an answer without one gets the relay's");
        assert_eq!(plain.get("content-disposition").and_then(|v| v.to_str().ok()), Some("attachment"), "an upload is still an attachment");
    }

    /// A server that serves the website itself lets its pages ask for the microphone and the camera
    /// (BUG-682): with `()` a browser refuses them to every page, so no call, voice room, voice message,
    /// video or scanned code worked there. Nothing the site uses asks where a person is, or for a payment.
    #[test]
    fn the_servers_own_pages_may_ask_for_the_microphone_and_the_camera() {
        let mut h = axum::http::HeaderMap::new();
        set_security_headers(&mut h, false);
        let policy = h.get("permissions-policy").and_then(|v| v.to_str().ok()).unwrap_or_default();
        assert_eq!(policy, "camera=(self), microphone=(self), geolocation=(), payment=()");
    }

    /// THE RELAY'S POLICY RUNS ONLY ITS OWN SCRIPT FILES (2026-11-20), as the website's does: no
    /// 'unsafe-inline', no 'unsafe-eval', no other host in script-src.
    ///
    /// Seen red 2026-11-20 with 'unsafe-inline' put back in csp_value's script-src: "assertion
    /// `left == right` failed: script-src is 'self' alone: script-src 'self' 'unsafe-inline'".
    #[test]
    fn the_relays_policy_allows_no_inline_script() {
        let csp = csp_value();
        let script = csp
            .split(';')
            .map(str::trim)
            .find(|d| d.starts_with("script-src"))
            .expect("the policy has a script-src");
        assert_eq!(script, "script-src 'self'", "script-src is 'self' alone: {script}");
        assert!(csp.contains("object-src 'none'"), "no plug-ins either");
    }
}

/// Whether a path names something whose name starts with a dot, written as a dot or as `%2e`:
/// never served from /uploads (R5).
pub fn hidden_upload_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.contains("/.") || lower.contains("/%2e")
}

// Epoch days to a calendar date (`epoch_days_to_ymd`) is the core's, `humanity_core::civil_date`, since
// the crate split's rung 0: the app's household page writes dates with it too.

/// The environment variable that says which address the relay listens on.
/// Read next to `PORT`, like every other relay setting.
pub const BIND_ADDRESS_ENV: &str = "BIND_ADDRESS";

/// What the relay listens on when `BIND_ADDRESS` is not set: every network
/// interface. It is the default because the documented self-hosting setups
/// need it: a node other people on the same Wi-Fi connect to, and a home
/// server behind a router port forward (docs/admin/SELF-HOSTING.md). The VPS
/// does not need it (nginx reaches the relay over loopback and the firewall
/// drops 3210 anyway), but it is not the only setup.
pub const DEFAULT_BIND_ADDRESS: std::net::IpAddr =
    std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED);

/// Read the `BIND_ADDRESS` setting: the IP address the relay listens on.
///
/// - unset or blank: `0.0.0.0`, every interface (see `DEFAULT_BIND_ADDRESS`).
/// - `127.0.0.1`, `::1` or `localhost`: only programs on this same computer
///   can connect. Every development launcher sets this (2026-10-03): on
///   Windows, a program that listens on 0.0.0.0 makes Windows Defender
///   Firewall stop the person at the keyboard with an "allow this app?"
///   prompt, once for every new exe path, and the rigs run the relay from a
///   new temp folder each time, so the operator was being interrupted many
///   times a day. A loopback-only listener never prompts.
/// - any other IP address (v4 or v6): that interface only.
///
/// Anything else is an ERROR, not a quiet fall back to the default: a typo
/// in a setting meant to keep the relay private must never open it to the
/// whole network instead. The port is NOT part of this value; it is `PORT`.
pub fn parse_bind_address(value: Option<&str>) -> Result<std::net::IpAddr, String> {
    let v = match value.map(str::trim) {
        None | Some("") => return Ok(DEFAULT_BIND_ADDRESS),
        Some(v) => v,
    };
    if v.eq_ignore_ascii_case("localhost") {
        return Ok(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
    }
    // "[::1]" is how an IPv6 address is written in a URL; accept it too.
    let bare = v.strip_prefix('[').and_then(|s| s.strip_suffix(']')).unwrap_or(v);
    bare.parse::<std::net::IpAddr>().map_err(|_| {
        format!(
            "{BIND_ADDRESS_ENV}={v:?} is not an IP address. Use 127.0.0.1 for this computer \
             only, 0.0.0.0 for every network interface, or one of this computer's own \
             addresses. The port goes in PORT, not here."
        )
    })
}

/// The socket address the relay listens on: the `BIND_ADDRESS` setting (see
/// `parse_bind_address`) and the port. `validate_environment` builds the
/// address `run_relay` binds with this, so a test of this function is a test
/// of what the real server binds.
pub fn relay_listen_addr(
    bind_address: Option<&str>,
    port: u16,
) -> Result<std::net::SocketAddr, String> {
    Ok(std::net::SocketAddr::new(parse_bind_address(bind_address)?, port))
}

#[cfg(test)]
mod bind_address_tests {
    use super::{parse_bind_address, relay_listen_addr, DEFAULT_BIND_ADDRESS};
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    // Red first, 2026-10-03: with relay_listen_addr made to ignore its
    // setting the way run_relay always had (it bound "0.0.0.0:{port}"
    // whatever the environment said), this test failed with
    //   "BIND_ADDRESS=127.0.0.1 must give a loopback listener, got 0.0.0.0:0"
    // and it fails BEFORE binding, so the red run itself never listened on
    // the wildcard address (which would have raised the very firewall prompt
    // this setting exists to stop).
    #[test]
    fn the_listen_address_honours_a_loopback_setting() {
        let addr = relay_listen_addr(Some("127.0.0.1"), 0).expect("a valid setting");
        assert!(
            addr.ip().is_loopback(),
            "BIND_ADDRESS=127.0.0.1 must give a loopback listener, got {addr}"
        );
        // And the address really is bindable as given: the listener the OS
        // hands back is on loopback, not widened to every interface.
        let l = std::net::TcpListener::bind(addr).expect("bind the loopback address");
        assert_eq!(l.local_addr().unwrap().ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
    }

    // Red first, 2026-10-03, against a stub that returned the default for
    // every value: "assertion `left == right` failed: 127.0.0.1 / left:
    // 0.0.0.0 / right: 127.0.0.1". Pure parsing, nothing is bound.
    #[test]
    fn loopback_spellings_all_mean_this_computer_only() {
        for (v, want) in [
            ("127.0.0.1", IpAddr::V4(Ipv4Addr::LOCALHOST)),
            (" 127.0.0.1 ", IpAddr::V4(Ipv4Addr::LOCALHOST)),
            ("localhost", IpAddr::V4(Ipv4Addr::LOCALHOST)),
            ("LocalHost", IpAddr::V4(Ipv4Addr::LOCALHOST)),
            ("::1", IpAddr::V6(Ipv6Addr::LOCALHOST)),
            ("[::1]", IpAddr::V6(Ipv6Addr::LOCALHOST)),
        ] {
            assert_eq!(parse_bind_address(Some(v)).unwrap(), want, "{v}");
        }
    }

    // Red first, 2026-10-03, with the default flipped to 127.0.0.1 (which
    // would quietly break every LAN node): "assertion `left == right` failed
    // / left: 127.0.0.1 / right: 0.0.0.0". With the setting ignored the way
    // run_relay used to, it failed on the last case instead: "left: 0.0.0.0
    // / right: 192.168.1.42". Pure parsing, nothing is bound.
    #[test]
    fn unset_or_blank_keeps_every_interface_so_self_hosting_still_works() {
        // The documented LAN node and port-forward setups depend on this.
        assert_eq!(DEFAULT_BIND_ADDRESS, IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        assert_eq!(parse_bind_address(None).unwrap(), DEFAULT_BIND_ADDRESS);
        assert_eq!(parse_bind_address(Some("   ")).unwrap(), DEFAULT_BIND_ADDRESS);
        assert_eq!(parse_bind_address(Some("0.0.0.0")).unwrap(), DEFAULT_BIND_ADDRESS);
        assert_eq!(
            parse_bind_address(Some("192.168.1.42")).unwrap(),
            "192.168.1.42".parse::<IpAddr>().unwrap()
        );
    }

    // Red first, 2026-10-03, against a stub that fell back to the default on
    // anything it could not parse: "a typo must be an error, not
    // Some(0.0.0.0): \"127.0.0.l\"". That fall back is exactly the failure
    // this prevents.
    // run_relay must LISTEN on the address validate_environment built from
    // BIND_ADDRESS. The tests above check that address; none of them reaches
    // the line that binds it, and booting run_relay in a unit test would open
    // a real database and install a Ctrl+C handler. So this reads run_relay's
    // own source: it listens in exactly one place, on `listen_addr`, which
    // comes from validate_environment(). A revert to the old "0.0.0.0:{port}"
    // fails here, before anything listens (the critic review of 2026-10-03
    // found the whole battery passed with that revert).
    //
    // Red first, 2026-10-03, with the bind reverted to
    // tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")): "run_relay
    // must listen on the BIND_ADDRESS address (listen_addr), got: let listener
    // = tokio::net::TcpListener::bind(format!(\"0.0.0.0:{port}\")).await.
    // unwrap_or_else(|e| {". Reads text, nothing is bound.
    #[test]
    fn run_relay_listens_on_the_bind_address_setting() {
        let src = include_str!("mod.rs").replace("\r\n", "\n");
        // The newline in front keeps this from matching the string below,
        // where the "\n" is two characters, not a line break.
        let start = src.find("\npub async fn run_relay() {\n").expect("run_relay is in mod.rs");
        let body = &src[start..];
        // The function ends at the first closing brace in column 0.
        let body = &body[..body.find("\n}\n").expect("the end of run_relay")];
        assert!(
            body.contains("let (db_path, listen_addr) = validate_environment();"),
            "run_relay must take its listen address from validate_environment()"
        );
        let binds: Vec<&str> =
            body.lines().map(str::trim).filter(|l| l.contains("TcpListener::bind(")).collect();
        assert_eq!(binds.len(), 1, "run_relay listens in exactly one place, got: {binds:?}");
        assert!(
            binds[0].starts_with("let listener = tokio::net::TcpListener::bind(listen_addr)"),
            "run_relay must listen on the BIND_ADDRESS address (listen_addr), got: {}",
            binds[0]
        );
    }

    #[test]
    fn a_value_that_is_not_an_ip_address_is_an_error_not_the_wildcard() {
        for bad in ["127.0.0.l", "lan", "127.0.0.1:3210", "http://127.0.0.1"] {
            let r = parse_bind_address(Some(bad));
            assert!(r.is_err(), "a typo must be an error, not {:?}: {bad:?}", r.ok());
            assert!(r.unwrap_err().contains("BIND_ADDRESS"), "the message names the setting");
        }
    }
}

/// Validate environment variables and configuration at startup.
/// Fails fast with helpful messages if critical config is invalid.
/// Returns the database path and the address to listen on.
pub fn validate_environment() -> (String, std::net::SocketAddr) {
    let db_path = std::env::var("DATABASE_PATH")
        .or_else(|_| std::env::var("DB_PATH"))
        .unwrap_or_else(|_| {
            tracing::info!("DATABASE_PATH not set, defaulting to data/relay.db");
            "data/relay.db".to_string()
        });

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| {
            tracing::info!("PORT not set, defaulting to 3210");
            3210
        });

    // Validate database directory exists or can be created.
    let db_dir = std::path::Path::new(&db_path)
        .parent()
        .unwrap_or(std::path::Path::new("."));
    if let Err(e) = std::fs::create_dir_all(db_dir) {
        panic!("Cannot create database directory '{}': {e}. Set DATABASE_PATH to a writable location.", db_dir.display());
    }

    // Warn about optional but recommended config.
    if std::env::var("SERVER_NAME").is_err() {
        tracing::warn!("SERVER_NAME not set -- using default server identity");
    }
    // No VAPID check here: the key is data/vapid_private.key, made on first start
    // (relay::web_push::load_or_create_key, which logs it). This warned on every start about a
    // VAPID_PRIVATE_KEY variable nothing reads, while Web Push worked (removed 2026-11-06).
    match std::env::var("API_SECRET") {
        Err(_) => {
            tracing::warn!("API_SECRET not set -- bot API endpoints will reject all requests");
        }
        Ok(s) if s.is_empty() => {
            tracing::warn!("API_SECRET is empty -- bot API endpoints will reject all requests");
        }
        Ok(s) if s.len() < 32 => {
            // v0.279.0 hardening: a weak shared bot secret defeats the whole
            // point of constant-time comparison + Inc3b's bot fastpath. 32
            // chars is the minimum we accept without screaming; below that
            // a determined attacker could brute-force the bot identity from
            // outside the network. We DON'T refuse to boot — that would
            // brick a live relay on a config glitch — but the warning is
            // loud so the operator sees it in journalctl.
            tracing::warn!(
                "API_SECRET is too short ({} chars) -- recommend >= 32 random chars. \
                 Rotate via /opt/Humanity/.env on the VPS, then restart humanity-relay.",
                s.len()
            );
        }
        Ok(_) => {} // OK
    }
    if std::env::var("WEBHOOK_SECRET").is_err() {
        tracing::warn!("WEBHOOK_SECRET not set -- GitHub webhook endpoint will reject requests");
    }

    // Which interface to listen on (BIND_ADDRESS; see parse_bind_address). A
    // bad value stops the start rather than widening to every interface.
    let listen_addr = relay_listen_addr(std::env::var(BIND_ADDRESS_ENV).ok().as_deref(), port)
        .unwrap_or_else(|e| panic!("{e}"));

    tracing::info!("Configuration validated: db={db_path}, listen={listen_addr}");
    (db_path, listen_addr)
}

/// Serve `state` on `listener`, and on the owner's door when its names have one (audience.rs, M2
/// of the review of the signed requests' round 5: the same server on 127.0.0.1 at OWNER_PORT, the
/// way the owner's own app reaches its node), until `shutdown` resolves. How `run_relay` serves,
/// and how the test seam `serve_relay_named` does (round 7, 2026-11-21: the door tests started
/// their own listener, so taking the door out of `run_relay` left every test green).
///
/// `door`: the owner's door already bound, for a test that holds its port from the start (a port
/// released and bound again can be taken meanwhile); `run_relay` passes None and it is bound here.
/// `onion`: the onion door, bound by `run_relay` when ONION_PORT is set (onion.rs), or by a test.
pub async fn serve_on(
    state: Arc<relay::RelayState>,
    listener: tokio::net::TcpListener,
    door: Option<tokio::net::TcpListener>,
    onion: Option<tokio::net::TcpListener>,
    shutdown: impl std::future::Future<Output = ()> + Send + 'static,
) {
    let app = build_router(state.clone());
    open_owner_door(&state, &app, door).await;
    if let Some(onion) = onion {
        onion::serve(onion, app.clone());
    }
    axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .with_graceful_shutdown(shutdown)
        .await
        .unwrap();
}

/// Listen on the owner's door when the relay has one (audience.rs `OwnNames::door_port`): always on
/// 127.0.0.1, never another address, so nothing from the network reaches it.
async fn open_owner_door(state: &Arc<relay::RelayState>, app: &Router, bound: Option<tokio::net::TcpListener>) {
    let Some(door_port) = state.own_names.get().and_then(|n| n.door_port()) else { return };
    let door_addr = std::net::SocketAddr::from(([127, 0, 0, 1], door_port));
    if let Some(door) = bound.filter(|l| l.local_addr().is_ok_and(|a| a == door_addr)) {
        serve_owner_door(door, app.clone());
        return;
    }
    let door = tokio::net::TcpListener::bind(door_addr).await.unwrap_or_else(|e| {
        panic!(
            "Cannot listen on {door_addr}, the owner's door ({}): {e}. Another program may already be using port {door_port}.",
            audience::OWNER_PORT_ENV
        )
    });
    tracing::info!("Owner's door: http://127.0.0.1:{door_port} (this computer's own app, the owner's key alone)");
    serve_owner_door(door, app.clone());
}

/// Serve `router` on the owner's door `door` (audience.rs `Door::Owner`, M2): every request and
/// socket through it carries the door as an extension, set by the outermost layer, before the edge
/// and every handler, so no client can write it. The task runs until the runtime drops.
pub fn serve_owner_door(door: tokio::net::TcpListener, router: Router) {
    let router = router.layer(axum::Extension(audience::Door::Owner));
    tokio::spawn(async move {
        let _ = axum::serve(door, router.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
    });
}

/// [`serve_relay`] answering to `names`, served the way `run_relay` serves ([`serve_on`]: the owner's
/// door opened from the names' OWNER_PORT), the seam the door tests stand on (audience_tests.rs,
/// gui/pages/host_node_owner_tests.rs).
#[cfg(feature = "relay")]
pub async fn serve_relay_named(
    db: storage::Storage,
    listener: tokio::net::TcpListener,
    door: Option<tokio::net::TcpListener>,
    names: audience::OwnNames,
) -> std::sync::Arc<relay::RelayState> {
    let state = std::sync::Arc::new(relay::RelayState::new(db));
    let _ = state.own_names.set(names);
    let serving = state.clone();
    tokio::spawn(serve_on(serving, listener, door, None, std::future::pending()));
    state
}

/// Run the relay server. Contains all startup logic from main().
/// Call after initializing logging and validating the environment.
/// Boot a relay on an explicit database + an already-bound listener, with
/// no environment-variable coupling. `run_relay()` stays the env-driven
/// production entry; this is the parameterized seam that lets one PROCESS
/// host several relays: the two-relay federation integration test lives on
/// it, and future embedded multi-node tooling can too. Returns the shared
/// state; the axum serve task runs detached until the runtime drops.
#[cfg(feature = "relay")]
pub async fn serve_relay(
    db: storage::Storage,
    listener: tokio::net::TcpListener,
) -> std::sync::Arc<relay::RelayState> {
    serve_relay_state(relay::RelayState::new(db), listener).await
}

/// [`serve_relay`] with a state the caller set up first: a test's fixed answers for the names its
/// relay looks up (`OutboundGuard::with_names`), since a lib test looks up no name (BUG-526).
#[cfg(feature = "relay")]
pub async fn serve_relay_state(
    state: relay::RelayState,
    listener: tokio::net::TcpListener,
) -> std::sync::Arc<relay::RelayState> {
    let state = std::sync::Arc::new(state);
    // The names it answers to: its loopback names when it listens on loopback (a test's), no settings read.
    if let Ok(bound) = listener.local_addr() {
        let _ = state.own_names.set(audience::OwnNames::loopback(bound));
    }
    let router = build_router(state.clone());
    let state_for_return = state.clone();
    tokio::spawn(async move {
        // With each connection's own address (client_addr.rs): a header naming a client is
        // believed only from a trusted proxy, so the edge has to know who connected.
        let _ = axum::serve(listener, router.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
    });
    state_for_return
}

pub async fn run_relay() {
    // Wire up logging FIRST (2026-08-12): the headless relay initialized no
    // tracing subscriber at all, so every tracing::info!/warn!/error! in the
    // whole relay - 12 modules - was silently dropped. The 2026-08-07 incident
    // was investigated with ZERO relay logs because of this. Reads RUST_LOG
    // (set to info in the systemd unit's env), defaults to info, and writes to
    // stderr, which systemd/journald captures. try_init so the native build,
    // which already set up env_logger for `log`, cannot panic on a double init.
    #[cfg(feature = "relay")]
    {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
            )
            .try_init();
        tracing::info!("===== HumanityOS relay v{} starting =====", env!("CARGO_PKG_VERSION"));
    }

    // Validate environment and get config.
    let (db_path, listen_addr) = validate_environment();
    let port = listen_addr.port();

    // Initialize persistent storage.
    let db_dir = std::path::Path::new(&db_path).parent().unwrap_or(std::path::Path::new("."));
    std::fs::create_dir_all(db_dir).expect("Failed to create database directory");

    // Resilient open: checks the file before the upgrade touches it and, only when the FILE is
    // damaged, restores the newest healthy backup from <repo>/backups; refuses to start (rather
    // than silently wipe) if no good backup exists. An upgrade step that fails on a healthy file
    // stops the start with the step named and the file as it was (BUG-230). The backups dir is a
    // sibling of the data dir (db=<repo>/data/relay.db, backups=<repo>/backups). Falls back to
    // data-dir-local if the layout is unexpected. (TIER 1 #3, post-2026-05-21.)
    let backups_dir = db_dir
        .parent()
        .map(|repo| repo.join("backups"))
        .unwrap_or_else(|| db_dir.join("backups"));
    let db = storage::Storage::open_resilient(std::path::Path::new(&db_path), &backups_dir).unwrap_or_else(|failure| {
        // A line each in the journal, then the stop. A panic, not an exit: the desktop's Host a
        // node runs this on a thread of its own and shows the panic's words (host_node.rs).
        for line in failure.lines() {
            tracing::error!("{line}");
        }
        panic!("{failure}")
    });

    // Continuous backup (2026-10-22, backup_stream): start following the write-ahead log
    // BEFORE anything below writes, so no change made at start is missed. Off unless the
    // admin chose a destination (Server Settings > Backups).
    if let Err(e) = db.backup_stream_install() {
        tracing::error!("continuous backup could not start: {e}");
    }

    // The database (now open, so its log and shared memory exist), the keys beside it and the
    // folders of private copies, readable by this account alone (BUG-285, owner_only.rs).
    owner_only::tighten(std::path::Path::new(&db_path), Some(&backups_dir));

    let msg_count = db.message_count().unwrap_or(0);
    tracing::info!("Database has {msg_count} stored messages");

    // Fill in did_fp for members who joined before the column existed, so their
    // DID resolves immediately rather than only after they publish something.
    match db.backfill_member_did_fp() {
        Ok(0) => {}
        Ok(n) => tracing::info!("Backfilled DID fingerprints for {n} existing member(s)"),
        Err(e) => tracing::error!("DID fingerprint backfill failed: {e}"),
    }

    // Ensure the backup-encryption key exists from the first minute, so
    // the 30-minute VPS snapshot script can seal its very first run
    // instead of waiting for the 6-hour in-process backup to create it.
    {
        let key_dir = storage::backup_crypto::key_dir_for_db(std::path::Path::new(&db_path));
        let _ = storage::backup_crypto::load_or_create_key(&key_dir);
    }

    // Boot-time expiry (storage/expiry.rs: the DM mailbox, public messages past the
    // retention window, erased accounts past their window or over the cap, Media uploads
    // not published within a day, row and file), so a relay that was down for a while
    // doesn't wait 6 hours for the periodic pass.
    let _ = db.run_expiry_sweeps(); // no app is connected yet to be told

    // The Media page's content labels (data/files/labels.json), read now rather than at the
    // first publish, so a broken file is in the log from the start (media.rs `labels`).
    tracing::info!("Files content labels: {}", files::labels().iter().map(|l| l.id.as_str()).collect::<Vec<_>>().join(", "));

    // Owner-is-admin (v0.1134): a self-hosted node grants its OWNER the
    // admin role at startup. The Servers page's "Host a node on this PC" (host_node.rs) sets this env var to
    // the app identity's key before starting the node; without it, the
    // person hosting the server had no admin sections in Server Settings on
    // their own machine (operator field test 3). Never downgrades: an
    // existing admin/owner role is left alone.
    if let Ok(owner) = std::env::var("HUMANITY_OWNER_ADMIN_KEY") {
        let owner = owner.trim().to_string();
        if !owner.is_empty() {
            let current = db.get_role(&owner).unwrap_or_default();
            if !crate::relay::handlers::msg_handlers::is_admin_role(&current) {
                match db.set_role(&owner, "admin") {
                    Ok(()) => tracing::info!(
                        "Owner key {}... granted admin on this node",
                        humanity_core::text::prefix(&owner, 12)
                    ),
                    Err(e) => tracing::error!("Owner admin grant failed: {e}"),
                }
            }
        }
    }

    // One-shot cleanup of accumulated test-bot rows from earlier
    // `scripts/ai-sample-client.js` runs (the script generates random
    // hex keys + names like "AISampleBot1234", so they didn't hit the
    // bot_/viewer_ key-prefix exemption and got auto-joined into
    // server_members on every connect). Combined with the name-based
    // auto-join exemption added in relay.rs (v0.226), this gives the
    // operator a clean slate — kicked test bots stay kicked.
    match db.purge_test_bot_members() {
        Ok((m, n)) if m > 0 || n > 0 => tracing::info!(
            "Purged test-bot rows: {m} from server_members, {n} from registered_names (AISampleBot/TestBot/SampleBot)."
        ),
        Ok(_) => {}
        Err(e) => tracing::error!("Test-bot purge failed: {e}"),
    }

    // Admin bootstrap: promote every key in the ADMIN_KEYS env var (comma-
    // separated Dilithium3 hex) at startup. This is the ONLY automatic path
    // to the first admin — there is deliberately NO first-registered-user
    // rule (on a public relay the first stranger to connect would win the
    // server). Further admins/mods are granted in-app via /mod by an
    // existing admin. See docs/admin/SELF-HOSTING.md.
    if let Ok(admin_keys) = std::env::var("ADMIN_KEYS") {
        for key in admin_keys.split(',') {
            let key = key.trim();
            // The owner already counts as an admin, and the role guard refuses to change it.
            if !key.is_empty() && !db.is_owner(key) {
                if let Err(e) = db.set_role(key, "admin") {
                    tracing::error!("Failed to set admin for {key}: {e}");
                } else {
                    tracing::info!("Admin role set for key: {key}");
                }
            }
        }
    }

    // Part files left by uploads a restart or a crash cut off (upload_limits.rs): none can be in
    // progress yet, so all of them go.
    let parts = upload_limits::clear_part_files(std::path::Path::new(upload_limits::UPLOAD_PART_DIR));
    if parts > 0 {
        tracing::info!("Removed {parts} unfinished upload part file(s)");
    }
    // Resumable uploads (resumable.rs) live on across a restart, so their folder is not cleared;
    // in an order that loses nothing (storage/upload_sessions.rs `settle_uploads_at_start`): a
    // pieces file a finish had staged goes back with its session (R3-5: it is the only copy),
    // copies cut off part way into the uploads or the Media waiting folder are removed (R5), and
    // the resume folder's files and the sessions' rows are made to agree (a piece counted and
    // never stored gives its bytes back, R4-3; a file with no session goes, a session with no file
    // goes, a file longer than its stored offset is cut back).
    match db.settle_uploads_at_start(storage::files::Folders::live()) {
        Ok(s) if s == storage::upload_sessions::Settled::default() => {}
        Ok(storage::upload_sessions::Settled { restored, staged_cleared, reconciled: r }) => tracing::info!(
            "Uploads at start: put {restored} pieces file(s) back with their sessions, removed {staged_cleared} half-copied file(s); resumable uploads: removed {} stray file(s) and {} session(s) with no file, cut {} file(s) back to their offset, lowered {} offset(s), gave back the count of {} piece(s) never stored",
            r.files_removed, r.rows_removed, r.cut_back, r.offset_lowered, r.given_back
        ),
        Err(e) => tracing::error!("Uploads at start: the check failed: {e}"),
    }

    // Generate or load the server's Dilithium3 key (its identity in federation; Ed25519 until
    // 2026-09-06).
    match db.get_or_create_server_keypair() {
        Ok((pk, _)) => tracing::info!("Server public key: {pk}"),
        Err(e) => tracing::error!("Failed to initialize server keypair: {e}"),
    }

    // The default channels (2026-11-02, docs/design/chat-channels.md section 4): the rows of
    // data/server/default_channels.json, built into the program (relay/default_channels.rs). The
    // ones this server is missing are made: #global, which every server has, at every start; the
    // guaranteed local-only room, #local, at every start while Server Settings > Linked servers keeps
    // the guarantee on and no local-only channel is left (recreating it IS the guarantee, v0.1132;
    // with it off nothing is made and an existing #local is an ordinary channel); #announcements and
    // #feedback the first time a server starts with them in the set, so one an admin deleted stays
    // deleted (BUG-036). That is how the live servers get #feedback at their next start. A channel
    // already there keeps whatever its admin set.
    //
    // Welcome and Rules used to be channels; v0.126.0 retired them in favour of dedicated /welcome
    // and /rules pages backed by data files (operator-editable, layered on top of the Humanity
    // Accord). The legacy text is preserved at `data/server/legacy_channel_content.json`.
    let local_room_wanted = db.get_server_settings().map(|s| s.local_channel_enabled).unwrap_or(true);
    let made = default_channels::make_missing(&db, local_room_wanted);
    if !made.is_empty() {
        tracing::info!("Default channels made: #{}", made.join(", #"));
    }

    let mut relay_state = RelayState::new(db);
    relay_state.init_vapid_key();
    // The addresses signatures made for this relay must name (audience.rs).
    let _ = relay_state.own_names.set(audience::from_env(listen_addr));

    // A handover of the owner role a stop interrupted is finished or undone first (storage/
    // owner_handover.rs), then the owner claim code (2026-11-20, handlers/owner.rs): while no key
    // holds the owner role, a one-time code goes to this log and beside the DB, never to a client.
    // Whoever controls the host reads it and pastes it into Claim ownership (or types `/claim
    // <code>`) to become the owner. Deliberately NOT first-user-wins: on a public relay the first
    // stranger to connect would win the server.
    relay_state.db.owner_handover_recover_in(storage::files::Folders::live());
    // A hidden post whose sealed copy waited for an owner change a stop interrupted (no change
    // survives a restart) is sealed now (the owner branch's third review, S3).
    handlers::owner::seal_waiting(&relay_state, storage::files::Folders::live());
    handlers::owner::mint_claim_code(&mut relay_state);

    let state = Arc::new(relay_state);
    // A hide and keep a stop cut short (its copy sealed, its post out of view, its decision not
    // recorded) is completed, or said in words where it cannot be (the seventh review, L2).
    handlers::held::complete_unfinished_hides(&state).await;

    // An owner change past its window is rolled back, its re-wrapped copies removed and the owner
    // told (handlers/owner.rs `expire_pending`, the owner review's finding 5).
    {
        let owner_state = state.clone();
        // Each pass (handlers/owner.rs `minute`): a change past its window rolled back; a hide that
        // has waited past a change's whole life sealed, the change rolled back if it must be (the
        // fourth review's finding 5b: the wait has a bound); and, as a safety net, any hide still
        // waiting with no change in flight (S3). On a blocking thread, and a panic in one pass ends
        // only that pass (the fifth review's L1 and L4: `minute_pass`).
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(tokio::time::Duration::from_secs(60));
            loop {
                tick.tick().await;
                handlers::owner::minute_pass(owner_state.clone(), storage::files::OwnedFolders::of(storage::files::Folders::live())).await;
            }
        });
    }

    // The continuous backup's shipper: always running, idle while backup is off, so turning it
    // on in the app needs no restart.
    tokio::spawn(backup_stream::run(state.clone()));

    // Old prices of the coins people look at: asks nothing unless the owner named a Solana server.
    if state.features.enabled(features::Feature::CoinCheck) {
        tokio::spawn(coin_trades::run(state.clone()));
    }

    // Federation Phase 2: start outbound connections to verified federated servers.
    // Skipped entirely when the owner switched federation off — refusing the
    // /api/federation routes while still dialling out to peers would be a
    // half-honoured switch.
    if state.features.enabled(features::Feature::Federation) {
        let fed_state = state.clone();
        tokio::spawn(async move {
            // Small delay to let the server finish starting.
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
            let count = relay::start_federation_connections(&fed_state).await;
            if count > 0 {
                tracing::info!("Federation: initiated connections to {} servers", count);
            }
        });
    }

    // Our own STUN responder and the call forwarder (call_forwarder.rs): one UDP port, opened
    // only when the owner offers voice, before the HTTP side starts so /health answering means
    // it is already listening (scripts/provision-vps.sh checks that only the relay holds it).
    if state.features.enabled(features::Feature::Voice) {
        call_forwarder::start(&state, listen_addr.ip()).await;
    }

    // ── The game server. A chat-only host pays for the shared world whether or
    // not anyone plays it: a 20 Hz simulation tick, a 30 s save, ambient chatter
    // and a time-sync broadcast, forever. When the owner switches `game` off,
    // none of these loops start at all — that is the difference between "the
    // feature is refused" and "the feature is actually not running here". The
    // matching refusal for `game_*` messages lives in the WS guard in relay.rs.
    let game_enabled = state.features.enabled(features::Feature::Game);
    if !game_enabled {
        tracing::info!("Game world DISABLED by server config — simulation loops not started");
    }

    // Restore persisted GameWorld snapshot (player positions, world entities,
    // game_time) — survives across relay restarts. Static ship layout is reloaded
    // from RON on every boot so layout edits propagate.
    if game_enabled {
        let mut world = state.game_world.write().await;
        world.restore_from_db(&state.db);
        let unread = world.unread_at_start;
        drop(world);
        if let Some(unread) = unread {
            backup_stream::alert_channels(&unread.alert(), "warn");
        }
        handlers::gameplay_rules::close_holes(&state, &state.db.get_server_settings().unwrap_or_default().gameplay_rules).await;
    }

    // Game world simulation tick loop: 20 ticks/sec (50ms). Always ticks now
    // -- game_time advances and crew NPCs work through their data-driven chore
    // rotation (data/npc/chores.ron) even when no humans are connected, so AI
    // agents perceive a living world.
    //
    // Chore events (crew picked up / working on / finished a task, plus
    // throttled travel positions) broadcast as `game_npc_update` so clients
    // can render crew actually completing tasks -- but only while at least one
    // player entity is in the world (same gate as TimeSync; the simulation
    // itself never pauses, only the broadcast).
    if game_enabled {
        let game_state = state.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(50));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                interval.tick().await;
                // Collect players whose reconnect grace ran out. Before the
                // world lock, because it takes that lock itself.
                crate::relay::handlers::msg_handlers::sweep_link_dead(&game_state).await;
                let mut world = game_state.game_world.write().await;
                let npc_events = world.tick(0.05); // 50ms = 0.05 seconds
                // Each crew member's news to the players who have it in view, with the next beat (handlers/game_interest.rs).
                world.crew_news(npc_events);
                drop(world);
            }
        });
    }

    // Who walks there and what each of them is sent, on every core (crowd/mod.rs).
    if game_enabled {
        crate::relay::crowd::start(state.clone());
        crate::relay::world_lock::start(state.clone()); // who holds the world for how long, when asked for
        crate::relay::handlers::home_watch::start(state.clone()); // who may still be in whose home
    }

    // The attacks on the ship, for everybody in the shared world (2026-12-23): in a task and behind a
    // lock of their own, so the world's tick never waits for one.
    if game_enabled {
        tokio::spawn(crate::relay::handlers::attacks::run(state.clone()));
        // What people put down there and nobody picks up goes home (2026-12-23).
        tokio::spawn(crate::relay::handlers::lying::run(state.clone()));
        tokio::spawn(crate::relay::handlers::lending::run(state.clone()));
    }

    // Who may be in the shared world, and the line for the rest (world_line.rs).
    if game_enabled {
        tokio::spawn(crate::relay::world_line::run(state.clone()));
    }
    // How many people there is room for (connections.rs): looked at once before anybody can connect, then every second.
    crate::relay::connections::watch(state.clone());
    // How many lines there were beside those everybody saw, in a room too busy to read (handlers/room_pace.rs).
    tokio::spawn(crate::relay::handlers::room_pace::run(state.clone()));
    // The month's traffic (traffic.rs).
    tokio::spawn(crate::relay::traffic::run(state.clone()));
    // Who was here today, for the homes on the ship (handlers/homes_away.rs): the days this server was off first.
    crate::relay::handlers::homes_away::days_pass(&state).await;
    tokio::spawn(crate::relay::handlers::homes_away::run(state.clone()));

    // Periodic save: every 30 seconds, persist GameWorld to SQLite so
    // player movement / interactions / game_time survive a relay restart.
    if game_enabled {
        let game_state = state.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(30));
            loop {
                interval.tick().await;
                let world = game_state.game_world.read().await;
                if let Err(e) = world.save_to_db(&game_state.db) {
                    tracing::warn!("Game world periodic save failed: {e}");
                }
                drop(world);
            }
        });
    }

    // Ambient NPC chatter: every 45 seconds, pick a random NPC that has
    // a `dialog` array and broadcast one of their lines as a
    // `game_ambient_chatter` event. Makes the world feel alive even
    // when no humans are interacting — AI agents listening in see crew
    // organically reporting status. Skipped when no NPC has dialog.
    if game_enabled {
        let game_state = state.clone();
        tokio::spawn(async move {
            // Initial delay so chatter doesn't overlap with the post-boot
            // perception flood.
            tokio::time::sleep(tokio::time::Duration::from_secs(15)).await;
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(45));
            loop {
                interval.tick().await;

                // Snapshot candidate NPCs while holding the read lock.
                let world = game_state.game_world.read().await;
                let candidates: Vec<(u64, String, String, [f32; 3], Vec<String>)> = world
                    .entities
                    .iter()
                    .filter_map(|(id, e)| {
                        let dialog = e.components.get("dialog")?.as_array()?;
                        if dialog.is_empty() { return None; }
                        let lines: Vec<String> = dialog
                            .iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect();
                        if lines.is_empty() { return None; }
                        let name = e.components.get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Unknown")
                            .to_string();
                        let room = e.components.get("room_id")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown")
                            .to_string();
                        Some((*id, name, room, e.position, lines))
                    })
                    .collect();
                drop(world);

                if candidates.is_empty() { continue; }

                use rand::RngExt;
                // The random picks in a block of their own: the generator may not be held over
                // the await below.
                let (pick, line_at) = {
                    let mut rng = rand::rng();
                    let pick = rng.random_range(0..candidates.len());
                    (pick, rng.random_range(0..candidates[pick].4.len()))
                };
                let (entity_id, speaker, room_id, position, lines) = &candidates[pick];
                let line = &lines[line_at];

                let chatter = serde_json::json!({
                    "type": "game_ambient_chatter",
                    "entity_id": entity_id,
                    "speaker": speaker,
                    "room_id": room_id,
                    "position": position,
                    "line": line,
                });
                // To the players who have the speaker in view (increment 4).
                game_state.game_world.crowd.tell(*entity_id, &chatter);
                tracing::debug!("Ambient chatter from {speaker}: {line}");
            }
        });
    }

    // Game TimeSync broadcast: every 5 seconds, only when players connected.
    if game_enabled {
        let game_state = state.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(5));
            let mut round = 0;
            loop {
                interval.tick().await;
                let world = game_state.game_world.read().await;
                let player_count = world.player_count();
                // The clock and its speed (GameWorld::time_sync_json).
                let sync_msg = world.time_sync_json();
                drop(world);

                if player_count > 0 {
                    let _ = game_state.broadcast_tx.send(relay::RelayMessage::System {
                        message: format!("__game__:{}", sync_msg),
                    });
                    // And each player's check of the building pieces in their view and of their ranks (shared_build.rs `send_checks`).
                    round += 1;
                    crate::relay::handlers::shared_build::send_checks(&game_state, Some(round)).await;
                }
            }
        });
    }

    // The rooms that keep their messages a day or less, cleaned every minute (handlers/keep_time.rs).
    tokio::spawn(crate::relay::handlers::keep_time::watch(state.clone()));

    // Voice rooms: whoever may no longer be in one is taken out (handlers/voice_access.rs).
    tokio::spawn(crate::relay::handlers::voice_access::watch(state.clone()));

    // Scheduled re-votes (v0.1320): once an hour, look for decisions whose
    // review date has arrived and open the re-vote their own author asked for.
    // Same shape as the other periodic work below: spawned once at boot, sleeps
    // between passes. Cheap when nothing is due (one indexed query), and it does
    // nothing at all on a server whose proposals never named a review date.
    {
        let revote_state = state.clone();
        tokio::spawn(governance_revotes::scheduled_revote_loop(revote_state));
    }

    // Automated SQLite backup every 6 hours, keeping last 5 backups.
    {
        let backup_db_path = db_path.clone();
        let sweep_state = state.clone();
        tokio::spawn(async move {
            use std::path::PathBuf;

            let backup_dir = PathBuf::from(&backup_db_path)
                .parent()
                .unwrap_or(std::path::Path::new("."))
                .join("backups");

            // Due when the newest snapshot turns 6 h old, not 6 h after this
            // start (BUG-123, 2026-10-02): the wait used to restart with every
            // relay restart, so a server deployed more often than every 6 h
            // took no snapshot and never ran the expiry sweeps below.
            let every = tokio::time::Duration::from_secs(6 * 60 * 60);
            let mut wait = storage::backups::first_snapshot_wait(
                storage::backups::newest_snapshot_age(&backup_dir),
                every,
                tokio::time::Duration::from_secs(120),
            );
            loop {
                tokio::time::sleep(wait).await;
                wait = every;

                // The expiry pass (storage/expiry.rs: the DM mailbox, rooms'
                // messages past their time, erased accounts) BEFORE the
                // backup runs, so nothing expired rides into the backup.
                crate::relay::handlers::keep_time::sweep_all(&sweep_state).await;

                // Ensure backup directory exists.
                if let Err(e) = std::fs::create_dir_all(&backup_dir) {
                    tracing::error!("DB backup: failed to create backup directory: {e}");
                    continue;
                }

                // Generate timestamped backup filename.
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                // Convert epoch seconds to YYYYMMDD_HHMMSS.
                let secs_per_day = 86400;
                let days = now / secs_per_day;
                let time_of_day = now % secs_per_day;
                // Simple date calculation (accurate enough for filenames).
                let (year, month, day) = humanity_core::civil_date::epoch_days_to_ymd(days as i64);
                let hours = time_of_day / 3600;
                let minutes = (time_of_day % 3600) / 60;
                let seconds = time_of_day % 60;

                let backup_filename = format!(
                    "relay_{:04}{:02}{:02}_{:02}{:02}{:02}.db",
                    year, month, day, hours, minutes, seconds
                );
                let backup_path = backup_dir.join(&backup_filename);

                // Use SQLite VACUUM INTO for a consistent backup.
                match rusqlite::Connection::open(&backup_db_path) {
                    Ok(conn) => {
                        let vacuum_sql = format!("VACUUM INTO '{}'", backup_path.display());
                        match conn.execute_batch(&vacuum_sql) {
                            Ok(_) => tracing::info!("DB backup: created {backup_filename}"),
                            Err(e) => {
                                tracing::error!("DB backup: VACUUM INTO failed: {e}");
                                continue;
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("DB backup: failed to open database: {e}");
                        continue;
                    }
                }

                // Privacy hardening (2026-08-23): seal the backup at rest.
                // Backups travel (rotation dirs, rsync, the operator's
                // off-box pull); ciphertext copies are worthless without
                // the machine-local key (data/backup.key, NOT in the
                // backups dir). Falls back to keeping the plain backup if
                // the key or the seal fails — a readable backup beats
                // none.
                {
                    let key_dir = storage::backup_crypto::key_dir_for_db(
                        std::path::Path::new(&backup_db_path),
                    );
                    if let Some(key) = storage::backup_crypto::load_or_create_key(&key_dir) {
                        let enc_path = backup_dir.join(format!("{backup_filename}.enc"));
                        match storage::backup_crypto::encrypt_file(&key, &backup_path, &enc_path) {
                            Ok(()) => {
                                let _ = std::fs::remove_file(&backup_path);
                                tracing::info!("DB backup: sealed {backup_filename}.enc (plain copy removed)");
                            }
                            Err(e) => {
                                tracing::error!("DB backup: seal failed, keeping plain backup: {e}");
                            }
                        }
                    }
                }

                // Prune old backups, keeping the last 5 (plain .db from
                // the pre-encryption era and sealed .db.enc alike).
                if let Ok(entries) = std::fs::read_dir(&backup_dir) {
                    let mut backups: Vec<PathBuf> = entries
                        .filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .filter(|p| {
                            p.file_name()
                                .and_then(|n| n.to_str())
                                .map(|n| {
                                    n.starts_with("relay_")
                                        && (n.ends_with(".db") || n.ends_with(".db.enc"))
                                })
                                .unwrap_or(false)
                        })
                        .collect();
                    backups.sort();
                    while backups.len() > 5 {
                        let oldest = backups.remove(0);
                        if let Err(e) = std::fs::remove_file(&oldest) {
                            tracing::warn!("DB backup: failed to remove old backup {}: {e}", oldest.display());
                        } else {
                            tracing::info!("DB backup: pruned old backup {}", oldest.file_name().unwrap_or_default().to_string_lossy());
                        }
                    }
                }
            }
        });
    }

    // The address comes from BIND_ADDRESS (default 0.0.0.0, every interface).
    // It used to be "0.0.0.0:{port}" with no way to change it, so every dev
    // rig's throwaway relay raised a Windows Firewall prompt (2026-10-03).
    tracing::info!("Humanity relay listening on {listen_addr}");
    // A URL that reaches it from this computer: the wildcard is reachable as
    // localhost; a specific address only as itself.
    let here = match listen_addr.ip() {
        ip if ip.is_unspecified() => "localhost".to_string(),
        std::net::IpAddr::V6(v6) => format!("[{v6}]"),
        ip => ip.to_string(),
    };
    tracing::info!("Web client: http://{here}:{port}");
    tracing::info!("WebSocket:  ws://{here}:{port}/ws");
    tracing::info!("Bot API:    http://{here}:{port}/api/");

    let listener = tokio::net::TcpListener::bind(listen_addr).await.unwrap_or_else(|e| {
        panic!(
            "Cannot listen on {listen_addr}: {e}. Another program may already be using port \
             {port}, or {BIND_ADDRESS_ENV} names an address this computer does not have."
        )
    });
    // The onion door when ONION_PORT is set (onion.rs): 127.0.0.1 only, Tor's onion service, each
    // circuit counted as its own address. A bad value stops the start, naming the setting.
    let owner_port = state.own_names.get().and_then(|n| n.door_port());
    let onion_port = onion::port_setting(std::env::var(onion::ONION_PORT_ENV).ok().as_deref(), port, owner_port).unwrap_or_else(|e| panic!("{e}"));
    let onion = match onion_port {
        Some(p) => Some(onion::listen(p).await),
        None => None,
    };
    // Serve with graceful shutdown so we get one last chance to persist the
    // game world on Ctrl-C / SIGTERM (the deploy pipeline restarts the relay
    // with SIGTERM). Without this, anything since the last 30s periodic save
    // would be lost on a clean restart. The owner's door and the onion door open there too.
    let shutdown_state = state.clone();
    serve_on(state.clone(), listener, None, onion, shutdown_signal(shutdown_state)).await;
    // The last capture, the log emptied into the database, and the marker that lets the next
    // start carry on the same backup generation instead of sending a new full copy.
    state.db.backup_stream_close();
}

/// Build the HTTP/WS router the relay serves.
///
/// Split out of `run_relay` so the capability manifest can be tested against the
/// REAL routing stack over a real socket (`features::tests`), rather than against
/// a hand-assembled router that could drift from what actually ships — a test
/// whose evidence is its own setup code proves nothing.
pub fn build_router(state: Arc<RelayState>) -> Router {
    Router::new()
        .route("/ws", get(ws_handler))
        .route("/health", get(health))
        // Live video fanout (v0.853.0). A SEPARATE binary WebSocket from /ws: the
        // chat socket is text-only, capped at 128 KB, and rate-limited, so video
        // must never ride it.
        //
        // Mounted UNDER /ws/ on purpose. nginx's `location /ws` is a PREFIX match
        // that already carries the Upgrade/Connection headers and the 86400s
        // timeouts a long-lived stream needs, so these routes deploy with zero
        // nginx changes. A top-level /live/ would need a new proxy block (and would
        // silently fail to upgrade until someone wrote it).
        //
        // The publisher authenticates IN-BAND (first frame), not via query params:
        // a Dilithium key (3904 hex) plus signature (~6600 hex) is a ~10 KB URL,
        // which nginx rejects with HTTP 414 -- the exact bug that bit admin-stats.
        .route("/ws/live/pub", get(live::pub_handler))
        .route("/ws/live/sub/{stream}", get(live::sub_handler))
        // Status rides /api/, which nginx already proxies.
        .route("/api/live", get(live::list_handler))
        // Short-lived TURN credentials (v0.857). No secret ships to clients.
        .route("/api/turn-credentials", get(turn::turn_credentials))
        // Bot HTTP API
        .route("/api/send", post(api::send_message))
        // A channel's history, pins and reactions (chat_access.rs, 2026-11-02): GET for a channel
        // open to Anyone, a member's signed POST for any other; the Anyone channels' list.
        .route("/api/messages", get(chat_access::get_messages).post(chat_access::post_messages))
        .route("/api/channels", get(chat_access::get_channels))
        .route("/api/peers", get(api::get_peers))
        .route("/api/stats", get(api::get_stats))
        .route("/api/reactions", get(chat_access::get_reactions).post(chat_access::post_reactions))
        .route("/api/pins", get(chat_access::get_pins).post(chat_access::post_pins))
        // The website's front door (2026-11-02, front_door.rs): the update cards, the same release
        // list a page at a time for the Devlog, and a release's signed pair, kept only when both
        // signatures verify against the project's compiled-in release keys (no secret needed).
        .route("/api/front-door", get(front_door::get_front_door))
        .route("/api/releases", get(front_door::get_releases))
        .route("/api/release-signature", post(front_door::post_release_signature).layer(axum::extract::DefaultBodyLimit::max(front_door::SIGNATURE_BODY_LIMIT)))
        // The body limit is the hard ceiling here, not axum's 2 MB default (which turned a 3 MB
        // video into "Error parsing multipart/form-data request" whatever the role allowed); the
        // handler refuses anything over the uploader's own role limit as soon as it sees the size.
        .route("/api/upload", post(api::upload_file).layer(axum::extract::DefaultBodyLimit::max(api::UPLOAD_BODY_LIMIT)))
        // Resumable uploads (2026-10-11, resumable.rs): a big Media file in pieces. The piece
        // route's body limit is one piece plus a little, so nothing bigger is ever read.
        .route("/api/upload/resumable", post(resumable::start))
        .route("/api/upload/resumable/{id}", get(resumable::status).patch(resumable::piece).delete(resumable::cancel).layer(axum::extract::DefaultBodyLimit::max(resumable::PIECE_BODY_LIMIT)))
        // Shared-file library (v0.675): public listing of ?share=1 uploads.
        .route("/api/uploads", get(api::list_shared_uploads))
        // Remove a shared file (owner or admin), v0.709.
        .route("/api/uploads/delete", post(api::delete_shared_upload))
        // The Media page (2026-10-11, media.rs; docs/design/files-showcase.md "Increment 1,
        // exact"). A signed READ also has a POST form (`/list`, and POST on `/suggestions` and
        // `/usage`): a Dilithium key and signature make a URL of about 10 KB, which a proxy
        // refuses with 414 (the admin-stats lesson, v0.851).
        .route("/api/files", get(files::list).post(files::publish))
        .route("/api/files/list", post(files::list_post))
        .route("/api/files/categories", get(files::categories).post(files::set_categories))
        .route("/api/files/remove", post(files::remove))
        // A members-only item's file, to a member with the session's upload token (F3): it is
        // not in data/uploads, so the /uploads service below never has it. Or with a ticket for
        // that one file (R3-8), which the ticket route gives a member for ten minutes.
        .route("/api/files/file/{id}", get(files::file))
        .route("/api/files/ticket", post(files_ticket::ticket))
        .route("/api/files/visibility", post(files::visibility))
        .route("/api/files/pick", post(files::pick))
        .route("/api/files/unpick", post(files::unpick))
        .route("/api/files/picks/{key}", get(files::picks_of))
        // The increment 2 follow-ups (2026-10-11): one person's picks with the list's signed
        // body (A3), a member's own use of the Media space (A4), and keeping an item on the
        // server (A7).
        .route("/api/files/picks", post(files::picks_post))
        .route("/api/files/mine", get(files::mine).post(files::mine_post))
        .route("/api/files/keep", post(files::keep))
        .route("/api/files/feature", post(files::feature))
        .route("/api/files/suggest", post(files::suggest))
        .route("/api/files/suggestions", get(files::suggestions).post(files::suggestions_post))
        .route("/api/files/suggestions/decide", post(files::decide))
        .route("/api/files/usage", get(files::usage).post(files::usage_post))
        // Media round 5 (2026-10-12, docs/design/media-round-5-plan.md): an item edited where it
        // is, and its other files (media_edit.rs); views and counted downloads (media_counts.rs);
        // an item's own page and its picture for social sites (media_page.rs). nginx sends
        // ^/files/[0-9]+$ here; /files itself stays a static page. `/api/files/file/{id}` above
        // takes `?file=<n>` for an added file or the cover.
        .route("/api/files/edit", post(files_edit::edit))
        .route("/api/files/item-files/add", post(files_edit::files_add))
        .route("/api/files/item-files/remove", post(files_edit::files_remove))
        .route("/api/files/item-files/rename", post(files_edit::files_rename))
        .route("/api/files/item-files/cover", post(files_edit::files_cover))
        .route("/api/files/viewed", post(files_counts::viewed))
        .route("/api/files/download/{id}", get(files_counts::download))
        .route("/api/files/preview/{id}", get(files_page::preview))
        // "Report a copyright problem" (2026-10-13, media_takedown.rs): the form anyone may send,
        // signed in or not (a small body, limited per address a day); the public takedown log;
        // and the admins' open list and decision.
        .route("/api/files/takedown", post(files_takedown::takedown).layer(axum::extract::DefaultBodyLimit::max(files_takedown::TAKEDOWN_BODY_LIMIT)))
        .route("/api/files/takedown/decide", post(files_takedown::decide))
        .route("/api/files/takedowns", get(files_takedown::public_log))
        .route("/api/files/takedowns/open", get(files_takedown::open_list).post(files_takedown::open_list_post))
        .route("/files/{id}", get(files_page::page))
        .route("/api/github-webhook", post(api::github_webhook))
        .route("/api/tasks", get(api::get_tasks).post(api::create_task))
        .route("/api/tasks/{id}", patch(api::update_task).delete(api::delete_task))
        .route("/api/tasks/{id}/comments", get(api::get_task_comments).post(api::create_task_comment))
        .route("/api/members", get(api::get_members))
        .route("/api/members/count", get(api::get_member_count))
        .route("/api/members/{key}", get(api::get_member_by_key))
        .route("/api/names/{name}", get(handlers::names::api_may_take))
        .route("/api/server-info", get(api::get_server_info))
        .route("/api/recalls", get(recalls::get_recalls))
        .route("/api/world-line", get(world_line_api::ask_again).post(world_line_api::stand).delete(world_line_api::leave))
        .route("/api/world-line/ask-in", post(world_asks::ask_in))
        .route("/api/ship/homes", get(handlers::home_plots::get_ship_homes))
        // Who runs this server and how long it keeps things, for the privacy page (2026-11-30).
        .route("/api/server-operator", get(server_operator::get_server_operator))
        .route("/api/giving", get(giving::get_giving))
        // What it costs and what comes in, signed by its owner, for the Money part (2026-12-22).
        .route("/api/server-books", get(server_books::get_server_books))
        .route("/api/civilization", get(api::get_civilization_stats))
        .route("/api/profile/{key}", get(api::get_signed_profile))
        // A person's key card, exactly as they signed it (2026-10-22, handlers/key_cards.rs).
        .route("/api/key-card/{key}", get(crate::relay::handlers::key_cards::api_get_key_card))
        // Hide and keep (2026-11-20, handlers/held.rs): a sealed part to the owner's export or
        // restore grant, a restore's file sent back in pieces and its finish (held_restore.rs),
        // and the public counts with no details.
        .route("/api/held/{id}/restore", post(crate::relay::handlers::held::api_restore_finish))
        .route("/api/held/{id}/{part}", get(crate::relay::handlers::held::api_export_part).put(crate::relay::handlers::held::api_restore_piece))
        .route("/api/held/{id}/{part}/header", get(crate::relay::handlers::owner::api_current_header).put(crate::relay::handlers::owner::api_new_header))
        .route("/api/held/{id}/{part}/rewrapped", get(crate::relay::handlers::owner::accept::api_rewrapped_header))
        .route("/api/held-count", get(crate::relay::handlers::held::api_count))
        .route("/api/assets", get(api::get_assets).post(api::create_asset))
        .route("/api/assets/{id}", delete(api::delete_asset))
        .route("/api/projects", get(api::get_projects).post(api::create_project))
        .route("/api/projects/{id}", patch(api::update_project).delete(api::delete_project))
        .route("/api/listings", get(api::get_listings).post(api::create_listing))
        .route("/api/listings/{id}/images", get(api::get_listing_images).post(api::add_listing_image))
        .route("/api/listings/{listing_id}/images/{image_id}", delete(api::delete_listing_image))
        .route("/api/listings/{id}/reviews", get(api::get_listing_reviews).post(api::create_listing_review))
        .route("/api/listings/{id}/reviews/{review_id}", delete(api::delete_listing_review))
        .route("/api/sellers/{key}/rating", get(api::get_seller_rating))
        // No guild routes: guilds retired into organisations on 2026-11-15, and an organisation
        // lives on its members' devices, never on a server (docs/design/organisations.md).
        // Bug reports
        .route("/api/bugs", get(api::get_bugs).post(api::create_bug))
        .route("/api/bugs/details", post(api::bug_details))
        .route("/api/bugs/{id}", patch(api::update_bug_status))
        .route("/api/bugs/{id}/vote", post(api::vote_bug))
        // Reputation
        .route("/api/reputation/leaderboard", get(api::get_reputation_leaderboard))
        .route("/api/reputation/{key}", get(api::get_reputation))
        .route("/api/federation/servers", get(api::list_federation_servers))
        .route("/api/search", get(api::search_messages))
        .route("/api/skills/search", get(api::search_skills))
        .route("/api/skills/{user_key}", get(api::get_user_skills))
        // Every signed route takes its key and signature in a JSON body (BUG-518): the reads are POSTs.
        .route("/api/vault/sync",
            post(api::vault_sync_read)
            .put(api::vault_sync_put)
            .delete(api::vault_sync_delete)
        )
        .route("/api/push/subscribe", post(push_routes::push_subscribe))
        .route("/api/push/unsubscribe", post(push_routes::push_unsubscribe))
        .route("/api/vapid-public-key", get(api::get_vapid_public_key))
        // The server's data folder, for its admins only (BUG-205, BUG-206): every one a signed POST.
        .route("/api/data-files", post(api::list_files))
        .route("/api/data-files/read", post(api::read_file))
        .route("/api/data-files/write", post(api::write_file))
        .route("/api/docs/accord", get(api::list_accord_docs))
        .route("/api/docs/accord/{slug}", get(api::get_accord_doc))
        // A POST so the ~10 KB Dilithium key and signature ride in the body, never the address
        // (v0.851; the GET form went with BUG-518, 2026-12-11).
        .route("/api/admin/stats", post(api::post_admin_stats))
        // The admin action registry (2026-10-22, src/relay/admin/): the list to anyone (the
        // same data as the open-source file), and the one signed route that runs an action.
        .route("/api/admin/actions", get(admin::get_actions))
        .route("/api/admin/actions/run", post(admin::post_run))
        // The Backups panel on both apps (2026-10-22, backup_stream/api.rs): status, back up
        // now, the restore drill, where the copies go, whose backups this server keeps.
        .route("/api/admin/backups", post(backup_stream::api::post_admin_backups))
        // Another server's backups kept here (backup_stream/host.rs): signed by that server's
        // backup sending key, sealed with its own key, capped by the space given to it.
        .route("/api/backup-host/list", get(backup_stream::host::list_objects))
        .route(
            "/api/backup-host/o/{*name}",
            get(backup_stream::host::get_object)
                .put(backup_stream::host::put_object)
                .delete(backup_stream::host::delete_object)
                .layer(axum::extract::DefaultBodyLimit::max(backup_stream::host::BODY_LIMIT)),
        )
        // Account export. POST because the Dilithium key plus signature are
        // ~10 KB, which a GET would carry in the URL; and because it moved off
        // the WebSocket, where it was broadcast to every connected client task
        // before being filtered down to one, against a 128 KB message ceiling.
        .route("/api/account/export", post(api::post_account_export))
        .route("/api/asset-manifest", get(api::get_asset_manifest))
        .route("/api/web-manifest", get(api::get_web_manifest))
        // === API v2: signed objects substrate (Phase 0 PR 2) ===
        .route("/api/v2/objects", get(api_v2_objects::list_objects).post(api_v2_objects::post_object))
        .route("/api/v2/objects/count", get(api_v2_objects::count_objects))
        .route("/api/v2/objects/{object_id}", get(api_v2_objects::get_object_by_id).post(api_v2_objects::read_object_signed))
        // A P2P group's rows, for its members alone, each read signed (BUG-284).
        .route("/api/v2/groups", post(api_v2_objects::my_p2p_groups))
        .route("/api/v2/groups/{group_id}/members", post(api_v2_objects::group_member_keys))
        .route("/api/v2/groups/{group_id}/messages", post(api_v2_objects::group_messages))
        .route("/api/v2/groups/{group_id}/epoch", post(api_v2_objects::group_epoch_key))
        .route("/api/v2/groups/{group_id}/epochs", post(api_v2_objects::group_epoch_keys))
        // === API v2: DID resolver (Phase 1 PR 1) ===
        .route("/api/v2/did/{did}", get(api_v2_did::resolve_did))
        // === API v2: Verifiable Credentials (Phase 1 PR 2) ===
        .route("/api/v2/credentials", get(api_v2_credentials::list_credentials))
        .route("/api/v2/credentials/{vc_object_id}", get(api_v2_credentials::get_credential))
        // === API v2: Trust score (Phase 2 PR 1) ===
        .route("/api/v2/trust/{did}", get(api_v2_trust::get_trust_score))
        // === API v2: Governance (Phase 5 PR 1) ===
        .route("/api/v2/proposals", get(api_v2_governance::list_proposals))
        .route("/api/v2/proposals/{id}", get(api_v2_governance::get_proposal))
        .route("/api/v2/proposals/{id}/tally", get(api_v2_governance::tally_proposal))
        .route("/api/v2/proposal-types", get(api_v2_governance::list_proposal_types))
        .route("/api/v2/proposals/{id}/chain", get(api_v2_governance::proposal_chain))
        // === API v2: AI-as-citizen status (Phase 8 PR 1) ===
        .route("/api/v2/ai-status/{did}", get(api_v2_ai::get_ai_status))
        // === API v2: Recovery through trusted people (2026-10-21, api_v2_recovery.rs) ===
        .route("/api/v2/recovery/setup/{holder_did}", get(api_v2_recovery::get_recovery_setup))
        .route("/api/v2/recovery/withdraw", post(api_v2_recovery::withdraw))
        .route("/api/v2/recovery/ask", post(api_v2_recovery::open_ask))
        .route("/api/v2/recovery/ask/{code}", get(api_v2_recovery::get_ask))
        .route("/api/v2/recovery/asks", get(api_v2_recovery::list_asks))
        .route("/api/v2/recovery/answer", post(api_v2_recovery::answer))
        .route("/api/v2/recovery/close", post(api_v2_recovery::close))
        .route("/api/v2/recovery/not-me", post(api_v2_recovery::not_me))
        // === API v2: Check a coin, asked of Solana (BUG-636) ===
        .route("/api/v2/coin/check", post(coin_check::answer).layer(axum::extract::DefaultBodyLimit::max(coin_check::LARGEST_QUESTION)))
        .route("/api/v2/coin/prices", post(coin_trades::answer).layer(axum::extract::DefaultBodyLimit::max(coin_check::LARGEST_QUESTION)))
        // === API v2: Liveness / anti-deepfake schema docs (Phase 6c) ===
        .route("/api/v2/liveness/schema", get(api_v2_liveness::get_liveness_schema))
        // === API v2: zk-STARK selective disclosure (Phase 6b) ===
        .route("/api/v2/zk/schema", get(api_v2_zk::get_zk_schema))
        .route("/api/v2/zk/verify", post(api_v2_zk::verify_presentation))
        // === API v2: agent coordination dashboard (v0.118.0) ===
        .route("/api/v2/agents/status", get(api_v2_agents::get_agents_status))
        .route("/api/v2/agents/sessions", get(api_v2_agents::list_agent_sessions))
        .route("/api/v2/agents/override", post(api_v2_agents::set_agent_override))
        // === API v2: announcements (v0.119.0) — admin-auth, posts a server-signed message ===
        .route("/api/v2/announce", post(api_v2_announce::post_announce))
        .route("/api/me/system",
            post(api::system_profile_read)
            .put(api::system_profile_put)
            .delete(api::system_profile_delete)
        )
        // A file posted in a members-only room only to its readers (BUG-282, upload_rooms.rs).
        .nest(
            "/uploads",
            Router::new()
                .fallback_service(tower_http::services::ServeDir::new("data/uploads"))
                .layer(middleware::from_fn_with_state(state.clone(), upload_rooms::gate)),
        )
        .route("/api/uploads/room-ticket", post(upload_rooms::room_ticket))
        .route(humanity_protocol::home_seal::PATH, post(home_copies::keep).delete(home_copies::forget).layer(axum::extract::DefaultBodyLimit::max(humanity_protocol::home_seal::MOST_SENT)))
        .route(&format!("{}/{{plot}}", humanity_protocol::home_seal::PATH), get(home_copies::show))
        .fallback_service(website::website("client"))
        // The capability gate sits INSIDE security_headers on purpose: layers
        // added later wrap earlier ones, so security_headers is the outer one
        // and its headers land on the 403 refusal too.
        .layer(middleware::from_fn_with_state(state.clone(), feature_gate))
        // The request's Host, for the signed-request check's audience (audience.rs): innermost of
        // the whole-router layers, so it wraps every handler's own task.
        .layer(middleware::from_fn(audience::scope_host))
        // Per-address limits (ip_limit.rs), outside the capability gate so a flood is cut before
        // any other work, inside security_headers so the 429 carries every answer's headers.
        .layer(middleware::from_fn_with_state(state.clone(), ip_limit::edge))
        .layer(middleware::from_fn(security_headers))
        .layer(
            CorsLayer::new()
                // Same single-source allowlist as the WS Origin check + CSP.
                .allow_origin(
                    allowed_origins()
                        .iter()
                        .filter_map(|o| o.parse::<http::HeaderValue>().ok())
                        .collect::<Vec<_>>(),
                )
                .allow_methods([http::Method::GET, http::Method::POST, http::Method::PUT, http::Method::DELETE, http::Method::PATCH])
                .allow_headers([http::header::CONTENT_TYPE, http::header::AUTHORIZATION])
        )
        .with_state(state)
}

/// Resolves when the process receives a shutdown signal (Ctrl-C, or SIGTERM on
/// Unix). On resolve, it performs a final game-world save so player positions /
/// world entities / game_time aren't lost between the last periodic save and
/// the restart. Best-effort: a save error is logged, not fatal.
async fn shutdown_signal(state: Arc<RelayState>) {
    // Ctrl-C works on every platform tokio supports.
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    // SIGTERM is how systemd / the deploy script stops the relay on Linux.
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(e) => {
                tracing::warn!("Could not install SIGTERM handler: {e}");
                // Park forever so this branch never wins the select.
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    // Wait for whichever signal arrives first.
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    // A hide and keep in flight finishes first: its signed record, its decision, its broadcast and
    // its linked servers' delete (the owner branch's seventh review, L2).
    handlers::owner::wait_for_hides(&state, std::time::Duration::from_secs(120)).await;

    // Only when the game is actually running. With `game` disabled we never
    // restored the snapshot, so the in-memory world is an empty default — saving
    // it would OVERWRITE the persisted world (one fixed key, last write wins)
    // and destroy every player's progress the moment an owner switched the game
    // off and restarted. Turning a feature off must not delete its data.
    if !state.features.enabled(features::Feature::Game) {
        tracing::info!("Shutdown signal received — game disabled, skipping the world save (the stored world is left untouched).");
        return;
    }
    tracing::info!("Shutdown signal received — performing final game-world save…");
    let world = state.game_world.read().await;
    if let Err(e) = world.save_to_db(&state.db) {
        tracing::warn!("Final game-world save on shutdown failed: {e}");
    } else {
        tracing::info!("Final game-world save complete.");
    }
}

async fn health(
    state: axum::extract::State<Arc<RelayState>>,
) -> (StatusCode, axum::Json<serde_json::Value>) {
    let uptime = state.start_time.elapsed().as_secs();
    let peers = state.peers.read().await.len();
    health_report(state.db.message_count(), uptime, peers, state.db.erase_memory_kept())
}

/// What `/health` answers. It reads the database, and when that read fails it says so: HTTP 503
/// and `"status": "degraded"`. It used to answer `"status": "ok"` with `total_messages: 0`
/// (`unwrap_or(0)`), so during BUG-215 (2026-10-26) the relay failed every read for about twelve
/// hours while the off-box uptime check (`.github/workflows/uptime.yml`, which wants
/// `"status":"ok"`) and the watchdog (`scripts/humanity-relay-watchdog.sh`, which wants HTTP 200
/// and restarts the relay otherwise) both saw a healthy server. A restart is what cured it.
///
/// `connected_peers` is the people connected right now (WebSocket clients), not linked servers.
/// `erase_memory` is whether this relay keeps what it remembers about erased accounts across a
/// restart (storage/erased_accounts.rs): "this_run_only" when its secret file is damaged or cannot
/// be written, so every restart forgets every remembered erase. `just brief` reads it. Says
/// nothing about any account.
fn health_report(
    message_count: Result<i64, rusqlite::Error>,
    uptime: u64,
    peers: usize,
    erase_memory_kept: bool,
) -> (StatusCode, axum::Json<serde_json::Value>) {
    let erase_memory = if erase_memory_kept { "kept" } else { "this_run_only" };
    match message_count {
        Ok(n) => (
            StatusCode::OK,
            axum::Json(serde_json::json!({
                "status": "ok",
                "uptime_seconds": uptime,
                "total_messages": n,
                "connected_peers": peers,
                "erase_memory": erase_memory,
            })),
        ),
        Err(e) => {
            tracing::error!("health: the database could not be read: {e}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                axum::Json(serde_json::json!({
                    "status": "degraded",
                    "database": "unreadable",
                    "uptime_seconds": uptime,
                    "total_messages": null,
                    "connected_peers": peers,
                    "erase_memory": erase_memory,
                })),
            )
        }
    }
}

#[cfg(test)]
mod health_tests {
    use super::*;

    /// A RELAY THAT CANNOT READ ITS DATABASE IS NOT HEALTHY (BUG-215): with the messages table
    /// gone, a real database's count fails, and /health answers 503 "degraded" with no count,
    /// so the uptime check and the watchdog both see it. Seen red 2026-10-30 against the old
    /// answer ("ok" and 0): "an unreadable database was reported healthy".
    #[test]
    fn an_unreadable_database_is_degraded_not_ok() {
        let db = crate::relay::storage::Storage::open_temp("health_ok");
        let (code, body) = health_report(db.message_count(), 5, 0, true);
        assert_eq!(code, StatusCode::OK, "a readable database is healthy: {}", body.0);
        assert_eq!(body.0["status"], "ok");

        let broken = crate::relay::storage::Storage::open_temp("health_broken");
        broken.with_conn(|c| c.execute("DROP TABLE messages", [])).expect("the table drops");
        let (code, body) = health_report(broken.message_count(), 5, 0, true);
        assert_ne!(body.0["status"], "ok", "an unreadable database was reported healthy: {}", body.0);
        assert_eq!(code, StatusCode::SERVICE_UNAVAILABLE, "{}", body.0);
        assert_eq!(body.0["status"], "degraded");
        assert!(body.0["total_messages"].is_null(), "no made-up count: {}", body.0);
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    headers: HeaderMap,
    state: axum::extract::State<Arc<RelayState>>,
    connect: Option<axum::Extension<axum::extract::ConnectInfo<std::net::SocketAddr>>>,
    direct: Option<axum::Extension<crate::relay::client_addr::DirectPeer>>,
    door: Option<axum::Extension<audience::Door>>,
) -> impl IntoResponse {
    // Check Origin header for browser connections.
    // Non-browser clients (native apps, bots) typically don't send Origin,
    // so we only reject when Origin is present but not in the allow-list.
    if let Some(origin) = headers.get("origin").and_then(|v| v.to_str().ok()) {
        // Same single-source allowlist as CORS + CSP (white-label seam); with no list given, also
        // this server's own https pages (origins.rs, BUG-329).
        let host = headers.get(http::header::HOST).and_then(|v| v.to_str().ok());
        if !origins::accepts(allowed_origins(), origins::unconfigured(), origin, host) {
            tracing::warn!("WS refused: Origin {origin} not in the allowlist (set ALLOWED_ORIGINS to serve this domain)");
            return (StatusCode::FORBIDDEN, "Origin not allowed").into_response();
        }
    }
    // The client's address for the per-address limits at identify (attempts a minute, new accounts
    // an hour). The edge (ip_limit.rs) has already decided it and left it as the only X-Real-IP:
    // a header is believed only from a trusted proxy (client_addr.rs). Until 2026-10-22 this read
    // the FIRST X-Forwarded-For entry, the one a client writes, so a script could be a new address
    // on every connection. No address is the one shared "unknown" bucket, the strictest.
    // Through the owner's door, the door's own counts (audience.rs `door_key`, round 7: a visitor
    // through a forwarder on this computer is 127.0.0.1 too, and could spend the owner's).
    let door = door.map(|d| d.0);
    let client_ip = audience::door_key(files_counts::address_of(&headers), door.unwrap_or_default());
    // The address this socket was opened to (its upgrade's Host) and the client's address: a sign-in
    // must be signed for exactly that address, as an HTTP request must for its own Host, and a
    // loopback or LAN name is taken only from a client there (audience.rs, round 3, C1 and C2),
    // judged by the connection's own address as the edge decided it, never a header (H1).
    let arrival = audience::Arrival::from_parts(&headers, connect.map(|c| c.0 .0), direct.map(|d| d.0), door);

    // One frame may be as large as one message (2026-10-09): browsers send a message as a
    // single frame, and a report may carry 64 KB of evidence plus its keys and signature
    // (handlers/reports.rs), more than the old 64 KB frame. The memory bound is unchanged: a
    // message could already reach 128 KB in several frames.
    ws.max_frame_size(131_072)      // 128KB max frame
      .max_message_size(131_072)    // 128KB max message
      // The library keeps a buffer of this size for each connection and clears all of it before every read. At its own 128 KB
      // that was a third of what receiving cost, and 128 MB for a thousand people (2026-12-26). It grows for a longer message.
      .read_buffer_size(4_096)
      // What is sent at once is written in pieces of this size. The library keeps the largest piece's room for as long as the
      // connection lasts, which with its own 128 KB, and with one long message, was two thirds of a crowd's memory.
      .write_buffer_size(16_384)
      .on_upgrade(move |socket| handle_socket(socket, state.0, client_ip, arrival))
      .into_response()
}

async fn handle_socket(socket: WebSocket, state: Arc<RelayState>, client_ip: String, arrival: audience::Arrival) {
    relay::handle_connection(socket, state, client_ip, arrival).await;
}

// Tests of the crates below that reach the server to do it, moved up from beside their code (the crate
// split, 2026-10-31, docs/design/crate-split.md): src/relay/crossing_tests/mod.rs.
#[cfg(test)]
mod crossing_tests;

// BUG-332's sweep: the owner passes every role check an admin passes, across the relay.
#[cfg(test)]
mod owner_sweep_tests;
