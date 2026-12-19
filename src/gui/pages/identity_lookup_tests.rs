//! The Identity page's Look up (BUG-435), asked of a real relay on loopback: the answers the page
//! reads are the ones the relay's own routes serve, not shapes written down here.

use super::*;
use crate::relay::storage::Storage;
use humanity_protocol::pq_crypto::{DilithiumKeypair, DILITHIUM_SEED_LEN};

/// A relay on loopback with a fresh database, and its address.
async fn relay(tag: &str) -> (std::sync::Arc<crate::relay::relay::RelayState>, String) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    (crate::relay::serve_relay(Storage::open_temp(tag), listener).await, format!("http://127.0.0.1:{port}"))
}

/// The four questions, asked off the runtime's thread as the page asks them off the frame.
async fn asked(base: &str, did: &str) -> Found {
    let (base, did) = (base.to_string(), did.to_string());
    tokio::task::spawn_blocking(move || ask(&base, &did)).await.unwrap()
}

/// Seen red 2026-12-17 with `ask` answering Nothing for every part without asking (the page as it
/// was: the button asked nothing): "a member's DID resolves through the server".
#[tokio::test]
async fn a_members_did_is_looked_up_through_the_server() {
    use base64::Engine as _;
    let (state, base) = relay("identity_lookup_member").await;
    let kp = DilithiumKeypair::from_seed(&[9u8; DILITHIUM_SEED_LEN]);
    let pk = kp.public_key();
    state.db.join_server(&hex::encode(&pk), "Mia").unwrap();
    let did = humanity_protocol::did::did_for_pubkey(&pk);

    let found = asked(&base, &did).await;
    assert_eq!(found.did, did);
    let Part::Found(res) = &found.resolution else { panic!("a member's DID resolves through the server: {:?}", found.resolution) };
    let b64 = base64::engine::general_purpose::STANDARD.encode(&pk);
    assert_eq!(res.key_head, b64.chars().take(32).collect::<String>(), "the start of the member's own key");
    assert_eq!(res.source, "membership", "found on the roster");
    assert!(!res.crypto_suite.is_empty(), "the suite the server names");
    assert_eq!((res.first_seen, res.last_seen, res.object_count), (None, None, None), "a membership hit has no history, not zeros");
    let Part::Found(trust) = &found.trust else { panic!("the trust score comes back: {:?}", found.trust) };
    assert!((0.0..=1.0).contains(&trust.total) && !trust.parts.is_empty(), "a score and its parts: {trust:?}");
    assert!(matches!(&found.ai, Part::Found(_)), "the AI status comes back: {:?}", found.ai);
    assert_eq!(found.credentials, Part::Found(vec![]), "no credentials issued yet");
}

#[tokio::test]
async fn a_did_nobody_has_is_nothing_and_a_server_that_does_not_answer_says_why() {
    let (_state, base) = relay("identity_lookup_unknown").await;
    let stranger = humanity_protocol::did::did_for_pubkey(&DilithiumKeypair::from_seed(&[4u8; DILITHIUM_SEED_LEN]).public_key());
    let found = asked(&base, &stranger).await;
    assert_eq!(found.resolution, Part::Nothing, "the server knows nothing of it, which is not a failure");
    assert_eq!(found.credentials, Part::Found(vec![]));

    // A port nothing listens on.
    let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let dead = format!("http://127.0.0.1:{}", gone.local_addr().unwrap().port());
    drop(gone);
    let found = asked(&dead, &stranger).await;
    let why = t("identity.lookup_unreachable").to_string();
    assert_eq!(found.resolution, Part::Failed(why.clone()), "each part says the server did not answer");
    assert_eq!(found.trust, Part::Failed(why.clone()));
    assert_eq!(found.ai, Part::Failed(why.clone()));
    assert_eq!(found.credentials, Part::Failed(why));
}

#[test]
fn only_a_did_hum_is_ever_sent_and_each_answer_says_what_went_wrong() {
    for typed in ["", "hello", "../api/admin", "did:hum:", "did:key:z6Mk", "did:hum:0OIl0OIl0OIl0OIl0OIl00"] {
        assert!(matches!(start("http://127.0.0.1:9", typed), Lookup::Refused(_)), "{typed:?} is refused before anything is sent");
    }
    let did = humanity_protocol::did::did_for_pubkey(&DilithiumKeypair::from_seed(&[1u8; DILITHIUM_SEED_LEN]).public_key());
    assert!(matches!(start("  ", &did), Lookup::Refused(_)), "no server, nothing sent");

    assert_eq!(part(Got::Status(404), resolution_of), Part::Nothing);
    assert_eq!(part(Got::Status(500), resolution_of), Part::Failed(tf("identity.lookup_server_said", &[("code", &"500")])));
    assert_eq!(part(Got::Body("<html>".into()), resolution_of), Part::Failed(t("identity.lookup_unreadable").to_string()));
    assert_eq!(part(Got::Body("{}".into()), resolution_of), Part::Failed(t("identity.lookup_unreadable").to_string()), "an answer with no key is not a resolution");
    let ended = r#"[{"schema_id":"a","issuer_did":"did:hum:x","revoked":true,"withdrawn":false},{"schema_id":"b","issuer_did":"did:hum:y","revoked":false,"withdrawn":false}]"#;
    assert_eq!(
        part(Got::Body(ended.into()), credentials_of),
        Part::Found(vec![
            Credential { schema_id: "a".into(), issuer_did: "did:hum:x".into(), ended: true },
            Credential { schema_id: "b".into(), issuer_did: "did:hum:y".into(), ended: false },
        ])
    );
}
