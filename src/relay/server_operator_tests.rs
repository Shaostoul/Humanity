//! Who runs this server, through the relay's own endpoints the way axum calls them (2026-11-30;
//! storage/server_operator.rs, admin/operator.rs, server_operator.rs): the signed registry run that
//! changes it, and the public route that serves it. Run with the relay battery (`just verify-relay`)
//! and the lib tests.

use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

use crate::relay::admin::{post_run, run_purpose, RunRequest};
use crate::relay::relay::RelayState;
use crate::relay::storage::Storage;

struct Person {
    dil: DilithiumKeypair,
    key: String,
}

fn person(b: u8) -> Person {
    let dil = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[b; 32]));
    let key = hex::encode(dil.public_key());
    Person { dil, key }
}

/// Each run needs its own millisecond (the used-once check is per key, purpose and time).
fn tick() -> u64 {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let prev = LAST.fetch_max(now, std::sync::atomic::Ordering::SeqCst);
    if prev >= now { LAST.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1 } else { now }
}

/// `operator.set` with `inputs`, signed by `p` the way both apps sign a registry run, and the answer.
async fn say(st: &Arc<RelayState>, p: &Person, inputs: &Value) -> (u16, Value) {
    let text = inputs.to_string();
    let ts = tick();
    let sig = p.dil.sign(crate::relay::signed_request::request_preimage(crate::relay::audience::TEST_AUDIENCE, &run_purpose("operator.set", &text), ts).as_bytes());
    let req = RunRequest { key: p.key.clone(), timestamp: ts, sig: hex::encode(sig), action: "operator.set".into(), inputs: text, confirm: None };
    let res = post_run(State(st.clone()), Json(req)).await;
    let code = res.status().as_u16();
    let bytes = axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap();
    (code, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

/// What `GET /api/server-operator` answers.
async fn public(st: &Arc<RelayState>) -> Value {
    crate::relay::server_operator::get_server_operator(State(st.clone())).await.0
}

/// ONLY THE OWNER CHANGES IT, AND THE PUBLIC ROUTE SERVES EXACTLY WHAT IS STORED. A new server
/// serves an empty record (the page then says nothing has been said). A signed run by an admin and
/// by a member is refused 403 and changes nothing; the owner's is taken. The route then serves the
/// stored record field for field, with no field added or left out, the regulators named from the
/// data file, and this server's own numbers (a 14-day mailbox set by an admin shows as 14).
///
/// Seen red 2026-11-30 twice: with `needed_rank("owner")` answering 3 and the runner's own owner
/// check taken out, "an admin is refused: .. left: 200, right: 403" (the admin's words were
/// served); with `served` putting the owner's key into `operator`, "a new server says nothing"
/// listed the extra `owner_key` field.
#[tokio::test]
async fn only_the_owner_changes_it_and_the_route_serves_exactly_what_is_stored() {
    let st = Arc::new(RelayState::new(Storage::open_temp("server_operator_route")));
    let (owner, admin, member) = (person(0x61), person(0x62), person(0x63));
    st.db.claim_owner(&owner.key, 0).unwrap();
    st.db.set_role(&admin.key, "admin").unwrap();

    let fresh = public(&st).await;
    assert_eq!(fresh["operator"], json!({ "responsible": "", "contact": "", "country": "", "regulators": [], "updated": "" }), "a new server says nothing");
    assert_eq!(fresh["regulators"], json!([]));

    let said = json!({ "responsible": "Barangay Tech Volunteers", "contact": "privacy@example.org", "country": "Singapore", "regulators": "sg-pdpc, ph-npc" });
    for (who, p) in [("an admin", &admin), ("a member", &member)] {
        let (code, v) = say(&st, p, &said).await;
        assert_eq!(code, 403, "{who} is refused: {v}");
        assert!(v["error"].as_str().unwrap_or("").contains("owner"), "{who} is told only the owner can: {v}");
        assert_eq!(public(&st).await["operator"], fresh["operator"], "{who} changed nothing");
    }

    let (code, v) = say(&st, &owner, &said).await;
    assert_eq!(code, 200, "the owner's change is taken: {v}");

    let mut s = st.db.get_server_settings().unwrap();
    s.dm_mailbox_ttl_days = 14;
    st.db.set_server_settings(&s, "an_admin").unwrap();

    let served = public(&st).await;
    let stored = serde_json::to_value(st.db.get_server_operator().unwrap()).unwrap();
    assert_eq!(served["operator"], stored, "the route serves exactly the stored fields");
    let mut fields: Vec<&String> = served["operator"].as_object().unwrap().keys().collect();
    fields.sort();
    assert_eq!(fields, vec!["contact", "country", "regulators", "responsible", "updated"], "no field added or left out");
    assert_eq!(served["operator"]["regulators"], json!(["sg-pdpc", "ph-npc"]), "in the owner's order");
    let names: Vec<&str> = served["regulators"].as_array().unwrap().iter().map(|r| r["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["Personal Data Protection Commission", "National Privacy Commission"], "each regulator named from the data file");
    assert_eq!(served["keeps"]["private_message_days"], 14, "this server's own mailbox days");
    assert_eq!(served["keeps"]["room_message_minutes"], 525_600, "a new server keeps room messages for one year (BUG-469)");
    assert_eq!(served["keeps"]["report_days_after_decision"], 90);
    assert!(!served.to_string().contains(&owner.key), "the owner's key is not served");
}
