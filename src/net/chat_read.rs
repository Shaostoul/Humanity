//! Reading a channel's history from a server (2026-11-02, docs/design/chat-access.md): a channel
//! that is not open to Anyone is read only through a member's signed request, so the app signs
//! every history read it makes. The relay's side is `src/relay/chat_access.rs`.
//!
//! The request is `POST <server>/api/messages` with `{key, timestamp, sig, channel, limit}` (and
//! `before`, a row id, for the page before one already read: scrolling back, BUG-552): `sig`
//! is a signed request for that server (`net::identity::pq_sign_request`: `hum/request/v2`, the
//! server's address (2026-11-21: a read signed for one server is no good at another), then
//! `humanity_protocol::chat_access::read_purpose("messages", channel)`, then the time in milliseconds),
//! each at its own millisecond (`next_request_timestamp`), since the relay takes a signature once. It goes in the body, never the address: a
//! Dilithium key and signature are about 10 KB, past what nginx accepts in an address (HTTP 414,
//! the admin-stats lesson in gui/pages/relay_control.rs). Without a seed (no identity loaded) the
//! app asks as a visitor would, with `GET`, and is answered only for an Anyone channel.

/// The body of a signed history read of `channel` on the server at `base`, at most `limit`
/// messages (the newest, or the newest before row id `before`), at `ts` (ms). The signature
/// covers the purpose and the time, not the page: which page a member reads is theirs to choose.
pub fn signed_body(base: &str, keys: &crate::net::keys::IdentityKeys, key: &str, channel: &str, limit: usize, before: Option<u64>, ts: u64) -> String {
    let purpose = humanity_protocol::chat_access::read_purpose("messages", channel);
    let sig = keys.sign_request(base, &purpose, ts);
    let mut body = serde_json::json!({ "key": key, "timestamp": ts, "sig": sig, "channel": channel, "limit": limit });
    if let Some(row) = before {
        body["before"] = row.into();
    }
    body.to_string()
}

/// Read `channel`'s latest `limit` messages from the server at `base` (no trailing `/`), or the
/// latest before row id `before` (an earlier answer's `older`, BUG-552): signed when a seed is
/// given, as a visitor otherwise. The answer's body, or why there is none. Blocking: call it on a
/// background thread. While the server has asked this app to wait (net/read_wait.rs), nothing is sent.
pub fn fetch_history(agent: &ureq::Agent, base: &str, keys: Option<&crate::net::keys::IdentityKeys>, key: &str, channel: &str, limit: usize, before: Option<u64>) -> Result<String, String> {
    use crate::net::http::RequestExt;
    let url = format!("{base}/api/messages");
    if crate::net::read_wait::held(base).is_some() {
        return Err("the server asked this app to wait before it reads again".to_string());
    }
    let answer = match keys {
        Some(keys) if !key.is_empty() => {
            let ts = crate::net::identity::next_request_timestamp();
            agent.post(&url).keep_refusals().header("Content-Type", "application/json").send(&signed_body(base, keys, key, channel, limit, before, ts))
        }
        _ => {
            let mut get = agent.get(&url).keep_refusals().query("limit", limit.to_string()).query("channel", channel);
            if let Some(row) = before {
                get = get.query("before", row.to_string());
            }
            get.call()
        }
    };
    match crate::net::http::refusal(answer) {
        Ok(resp) => crate::net::http::text(resp).map_err(|e| e.to_string()),
        Err(crate::net::http::Failed::Refused(code, resp)) => {
            crate::net::read_wait::note(&url, &resp);
            let why = crate::net::http::text(resp).ok().and_then(|b| serde_json::from_str::<serde_json::Value>(&b).ok()).and_then(|v| v["error"].as_str().map(str::to_string));
            Err(match why {
                Some(words) => format!("HTTP {code}: {words}"),
                None => format!("HTTP {code}"),
            })
        }
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The body names the reader and the channel and carries a signature the relay checks: the
    /// same purpose words and time, verified with the reader's own key.
    #[test]
    fn the_signed_body_is_what_the_relay_checks() {
        let seed = [7u8; 32];
        let pq = crate::net::identity::derive_pq_identity(&seed).unwrap();
        let body: serde_json::Value = serde_json::from_str(&signed_body("https://united-humanity.us", &crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), &pq.dilithium_hex, "lounge", 50, None, 1_000)).unwrap();
        assert_eq!(body["channel"], "lounge");
        assert_eq!(body["limit"], 50);
        assert!(body.get("before").is_none(), "the newest page names no row");
        let back: serde_json::Value = serde_json::from_str(&signed_body("https://united-humanity.us", &crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), &pq.dilithium_hex, "lounge", 100, Some(4_321), 1_001)).unwrap();
        assert_eq!(back["before"], 4_321, "an older page names the row it reads before");
        let sig = hex::decode(body["sig"].as_str().unwrap()).unwrap();
        let pk = hex::decode(&pq.dilithium_hex).unwrap();
        let signed = humanity_protocol::signed_request::request_preimage("united-humanity.us", &humanity_protocol::chat_access::read_purpose("messages", "lounge"), 1000);
        assert!(humanity_protocol::pq_crypto::verify_dilithium(&pk, signed.as_bytes(), &sig).is_ok());
    }
}
