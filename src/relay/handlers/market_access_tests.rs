// Child of market_access.rs: the market as a visitor and a member get it, through the routes and the
// socket's handler, while someone selling in it is banned or muted. Each test was seen failing first,
// with the rule asked nowhere; what it saw red is at the test.

use crate::relay::handlers::handle_listing_browse;
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::Storage;
use axum::http::{Request, StatusCode};
use ciborium::Value;
use humanity_protocol::object::{Object, ObjectBuilder, object_to_json};
use humanity_protocol::pq_crypto::DilithiumKeypair;
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

const TOLD_BANNED: &str = "You are banned from this server, so its market leaves out what you offer and takes nothing new from you.";
const TOLD_MUTED: &str = "You are muted on this server, so its market leaves out what you offer and takes nothing new from you. Write to one of its admins or moderators to ask about it.";

struct Seller {
    pair: DilithiumKeypair,
    key: String,
}

fn seller(b: u8) -> Seller {
    let pair = DilithiumKeypair::from_seed(&[b; 32]);
    let key = hex::encode(pair.public_key());
    Seller { pair, key }
}

fn server(tag: &str) -> Arc<RelayState> {
    Arc::new(RelayState::new(Storage::open_temp(&format!("market_access_{tag}"))))
}

/// The ways someone is kept out of the market here, each with how it is lifted and what they are told.
type Way = (&'static str, fn(&Storage, &str), fn(&Storage, &str), &'static str);
const WAYS: [Way; 3] = [
    ("banned", |db, k| db.ban_user(k, "Loud").unwrap(), |db, k| db.unban_user(k).unwrap(), TOLD_BANNED),
    ("muted", |db, k| db.mute_user(k, "Loud").unwrap(), |db, k| db.unmute_user(k).unwrap(), TOLD_MUTED),
    ("muted before v0.246", |db, k| db.set_role(k, "muted").unwrap(), |db, k| db.unmute_user(k).unwrap(), TOLD_MUTED),
];

fn t(s: &str) -> Value {
    Value::Text(s.into())
}

fn map(rows: Vec<(&str, Value)>) -> Value {
    Value::Map(rows.into_iter().map(|(k, v)| (t(k), v)).collect())
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64
}

fn signed(who: &Seller, kind: &str, payload: &Value, refs: &[&str]) -> Object {
    let mut b = ObjectBuilder::new(kind).created_at(now()).payload_cbor(payload).unwrap();
    for r in refs {
        b = b.reference(r);
    }
    b.sign(&who.pair).unwrap()
}

/// A seller's profile.
fn shop(who: &Seller, name: &str, status: &str) -> Object {
    let place = map(vec![("mode", t("fixed_location")), ("label", t("12 Main St, Rivertown"))]);
    let payload = map(vec![
        ("display_name", t(name)),
        ("kind", t("business")),
        ("description", t("Bicycle sales and repair.")),
        ("backed_by", t("identity")),
        ("status", t(status)),
        ("updated_at", Value::Integer(now().into())),
        ("contact", map(vec![("preferred", t("in_person"))])),
        ("service_areas", Value::Array(vec![place])),
    ]);
    signed(who, "provider_v1", &payload, &[])
}

/// An offer in the shop `root`.
fn offer(who: &Seller, root: &str, key: &str, status: &str) -> Object {
    let payload = map(vec![
        ("provider_ref", t(root)),
        ("offering_key", t(key)),
        ("kind", t("good")),
        ("reality", t("real")),
        ("title", t("LED Flashlight 800L")),
        ("description", t("Aluminium body, 800 lumen.")),
        ("category", t("tools")),
        ("status", t(status)),
        ("updated_at", Value::Integer(now().into())),
        ("fulfillment", Value::Array(vec![t("pickup_at_provider")])),
        ("price", map(vec![("mode", t("fixed")), ("amount", t("24.99")), ("currency", t("USD"))])),
        ("settlement", map(vec![("mode", t("directory")), ("contact_via", t("in_person"))])),
        ("good", map(vec![("condition", t("new")), ("availability_mode", t("in_stock")), ("quantity_available", Value::Integer(12.into()))])),
    ]);
    signed(who, "offering_v1", &payload, &[root])
}

fn id(o: &Object) -> String {
    o.object_id().unwrap().to_hex()
}

async fn ask(state: &Arc<RelayState>, method: &str, path: &str, body: Option<serde_json::Value>) -> (StatusCode, serde_json::Value) {
    let req = Request::builder().method(method).uri(path).header("content-type", "application/json");
    let req = req.body(body.map_or_else(axum::body::Body::empty, |b| axum::body::Body::from(b.to_string()))).unwrap();
    let res = crate::relay::build_router(state.clone()).oneshot(req).await.unwrap();
    let code = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), 1 << 22).await.unwrap();
    let words = String::from_utf8_lossy(&bytes).to_string();
    (code, serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::String(words)))
}

async fn send(state: &Arc<RelayState>, o: &Object) -> (StatusCode, serde_json::Value) {
    ask(state, "POST", "/api/v2/objects", Some(object_to_json(o))).await
}

/// The ids the server lists of one kind, sorted.
async fn listed(state: &Arc<RelayState>, kind: &str) -> Vec<String> {
    let (code, rows) = ask(state, "GET", &format!("/api/v2/objects?object_type={kind}&limit=500"), None).await;
    assert_eq!(code, StatusCode::OK, "{rows}");
    let mut ids: Vec<String> = rows.as_array().unwrap().iter().map(|r| r["object_id"].as_str().unwrap().to_string()).collect();
    ids.sort();
    ids
}

fn sorted(objects: &[&Object]) -> Vec<String> {
    let mut ids: Vec<String> = objects.iter().map(|o| id(o)).collect();
    ids.sort();
    ids
}

/// A banned or muted person's shop and offers are left out of the list, the count and the read of one,
/// those that come through a linked server meanwhile too (which are stored all the same); everyone
/// else's stay; and all of it is back once the ban or the mute is lifted.
///
/// Seen red 2026-12-23 with the rule asked nowhere: "banned: the shops".
#[tokio::test]
async fn a_barred_persons_shop_and_offers_are_left_out_until_it_is_lifted() {
    for (way, bar, lift, _) in WAYS {
        let state = server("hidden");
        let (loud, quiet) = (seller(1), seller(2));
        let (his, hers) = (shop(&loud, "Loud's", "active"), shop(&quiet, "Quiet's", "active"));
        let (his_offer, her_offer) = (offer(&loud, &id(&his), "lamp", "active"), offer(&quiet, &id(&hers), "lamp", "active"));
        for o in [&his, &hers, &his_offer, &her_offer] {
            let (code, said) = send(&state, o).await;
            assert_eq!(code, StatusCode::OK, "{said}");
        }
        bar(&state.db, &loud.key);
        let later = offer(&loud, &id(&his), "stove", "active");
        assert!(state.db.put_signed_object(&later, Some("peer")).unwrap(), "{way}: from a linked server it is stored, to pass on");
        assert_eq!(listed(&state, "provider_v1").await, sorted(&[&hers]), "{way}: the shops");
        assert_eq!(listed(&state, "offering_v1").await, sorted(&[&her_offer]), "{way}: the offers");
        let (_, counted) = ask(&state, "GET", "/api/v2/objects/count?object_type=offering_v1", None).await;
        assert_eq!(counted["count"], 1, "{way}: the count");
        for (o, shown) in [(&his, false), (&his_offer, false), (&later, false), (&hers, true), (&her_offer, true)] {
            let (code, _) = ask(&state, "GET", &format!("/api/v2/objects/{}", id(o)), None).await;
            assert_eq!(code == StatusCode::OK, shown, "{way}: one read by its id");
        }
        // The newest rows are the barred person's; they take no place on a short page.
        let (_, page) = ask(&state, "GET", "/api/v2/objects?object_type=offering_v1&limit=1", None).await;
        assert_eq!(page.as_array().unwrap().len(), 1, "{way}: a page of one still holds one offer");
        lift(&state.db, &loud.key);
        assert_eq!(listed(&state, "provider_v1").await, sorted(&[&his, &hers]), "{way}, lifted: the shops are back");
        assert_eq!(listed(&state, "offering_v1").await, sorted(&[&his_offer, &her_offer, &later]), "{way}, lifted: the offers are back");
    }
}

/// What a banned or muted person sends to the market here is turned away in words that say why, and is
/// not stored. They may still take an offer down or close their shop, and everything else signed (a vote,
/// a recovery) goes on as before. Someone who only knows their key is not told they are barred.
///
/// Seen red 2026-12-23 with the rule asked nowhere: "banned: a new offer: {"message":"object stored"...".
#[tokio::test]
async fn a_barred_person_sends_nothing_new_to_the_market() {
    for (way, bar, lift, words) in WAYS {
        let state = server("refused");
        let loud = seller(3);
        let his = shop(&loud, "Loud's", "active");
        assert_eq!(send(&state, &his).await.0, StatusCode::OK);
        bar(&state.db, &loud.key);
        let new_offer = offer(&loud, &id(&his), "stove", "active");
        for (what, o) in [("a new offer", &new_offer), ("a new shop", &shop(&loud, "Loud's second", "active"))] {
            let (code, said) = send(&state, o).await;
            assert_eq!((code, said["error"].as_str()), (StatusCode::FORBIDDEN, Some(words)), "{way}: {what}: {said}");
            assert!(state.db.get_signed_object(&id(o)).unwrap().is_none(), "{way}: {what} is not stored");
        }
        let mut forged = offer(&loud, &id(&his), "kettle", "active");
        forged.signature[0] ^= 1;
        let (code, said) = send(&state, &forged).await;
        assert_eq!(code, StatusCode::UNAUTHORIZED, "{way}: not signed by them, so not told about them: {said}");
        for (what, o) in [
            ("an offer taken down", offer(&loud, &id(&his), "lamp", "withdrawn")),
            ("the shop closed", shop(&loud, "Loud's", "closed")),
            ("something that is no offer", signed(&loud, "post", &map(vec![("text", t("hello"))]), &[])),
        ] {
            let (code, said) = send(&state, &o).await;
            assert_eq!(code, StatusCode::OK, "{way}: {what}: {said}");
        }
        lift(&state.db, &loud.key);
        let (code, said) = send(&state, &new_offer).await;
        assert_eq!(code, StatusCode::OK, "{way}, lifted: {said}");
    }
}

/// A banned or muted person's listings and sell orders are left out too, for everyone but themselves:
/// a muted person still finds their own listing, to take it down.
///
/// Seen red 2026-12-23 with the rule asked nowhere: "banned: listings at /api/listings".
#[tokio::test]
async fn a_barred_persons_listings_and_sell_orders_are_left_out() {
    for (way, bar, lift, _) in WAYS {
        let state = server("listings");
        let (loud, quiet) = (seller(4), seller(5));
        for (who, name) in [(&loud, "loud"), (&quiet, "quiet")] {
            state.db.create_listing(&format!("{name}_lamp"), &who.key, name, "Lamp", "A lamp", "Tools", "new", "5", "", "").unwrap();
            state.db.create_trade_order(&who.key, "iron", "", 3, 2.0, "credits").unwrap();
        }
        let titles = |v: &serde_json::Value, list: &str, field: &str| -> Vec<String> {
            let mut out: Vec<String> = v[list].as_array().unwrap().iter().map(|l| l[field].as_str().unwrap().to_string()).collect();
            out.sort();
            out
        };
        let browse = async |key: &str| -> Vec<String> {
            let mut rx = state.broadcast_tx.subscribe();
            handle_listing_browse(&state, key).await;
            match rx.try_recv() {
                Ok(RelayMessage::ListingList { listings, .. }) => {
                    let mut ids: Vec<String> = listings.into_iter().map(|l| l.id).collect();
                    ids.sort();
                    ids
                }
                other => panic!("no list came: {other:?}"),
            }
        };
        let both = vec!["loud_lamp".to_string(), "quiet_lamp".to_string()];
        bar(&state.db, &loud.key);
        for path in ["/api/listings", "/api/listings?category=Tools", "/api/listings?q=lamp"] {
            let (_, v) = ask(&state, "GET", path, None).await;
            assert_eq!(titles(&v, "listings", "id"), ["quiet_lamp"], "{way}: listings at {path}");
        }
        assert_eq!(browse(&quiet.key).await, ["quiet_lamp"], "{way}: what a member's app is sent");
        assert_eq!(browse(&loud.key).await, both, "{way}: their own they still see, to take it down");
        let (_, v) = ask(&state, "GET", "/api/trade/orders?item_type=iron", None).await;
        assert_eq!(titles(&v, "orders", "seller_key"), [quiet.key.clone()], "{way}: sell orders");
        lift(&state.db, &loud.key);
        assert_eq!(browse(&quiet.key).await, both, "{way}, lifted: the listing is back");
        let (_, v) = ask(&state, "GET", "/api/trade/orders?item_type=iron", None).await;
        assert_eq!(v["orders"].as_array().unwrap().len(), 2, "{way}, lifted: the sell order is back");
    }
}

/// A review, a sell order and a purchase sent as a signed web request ask the same, as the socket's own
/// messages have since BUG-676; taking down one's own review or order stays open.
///
/// Seen red 2026-12-23 with the rule asked nowhere: "banned: a review: {"id":2,"status":"created"}".
#[tokio::test]
async fn a_signed_web_request_is_no_way_round_a_ban_or_a_mute() {
    use crate::relay::api::{CreateTradeOrderRequest, review_purpose, trade_order_purpose};
    let sign = |who: &Seller, purpose: &str| {
        let ts = crate::relay::signed_request::next_test_timestamp();
        let words = crate::relay::signed_request::request_preimage(crate::relay::audience::TEST_AUDIENCE, &purpose, ts);
        (ts, hex::encode(who.pair.sign(words.as_bytes())))
    };
    for (way, bar, _, words) in WAYS {
        let state = server("requests");
        let (loud, quiet) = (seller(6), seller(7));
        state.db.create_listing("lamp", &quiet.key, "quiet", "Lamp", "A lamp", "Tools", "new", "5", "", "").unwrap();
        state.db.create_listing("pan", &quiet.key, "quiet", "Pan", "A pan", "Tools", "new", "5", "", "").unwrap();
        let old_review = state.db.create_review("pan", &loud.key, "loud", 1, "bad").unwrap();
        let hers = state.db.create_trade_order(&quiet.key, "iron", "", 3, 2.0, "credits").unwrap();
        let his = state.db.create_trade_order(&loud.key, "iron", "", 3, 2.0, "credits").unwrap();
        bar(&state.db, &loud.key);

        let (ts, sig) = sign(&loud, &review_purpose("lamp", 1, "awful"));
        let review = json!({ "rating": 1, "comment": "awful", "public_key": loud.key, "timestamp": ts, "signature": sig });
        let blank = |ts: u64, sig: String| json!({ "public_key": loud.key, "timestamp": ts, "signature": sig, "item_type": "iron", "item_id": null, "quantity": 1, "price_per_unit": 1.0, "currency": null });
        let purpose = trade_order_purpose(&serde_json::from_value::<CreateTradeOrderRequest>(blank(0, String::new())).unwrap());
        let (ts, sig) = sign(&loud, &purpose);
        let order = blank(ts, sig);
        let (ts, sig) = sign(&loud, &format!("fill_order\n{hers}\n1"));
        let fill = json!({ "public_key": loud.key, "timestamp": ts, "signature": sig, "quantity": 1 });
        for (what, path, body) in [
            ("a review", "/api/listings/lamp/reviews".to_string(), review),
            ("a sell order", "/api/trade/orders".to_string(), order),
            ("a purchase", format!("/api/trade/orders/{hers}/fill"), fill),
        ] {
            let (code, said) = ask(&state, "POST", &path, Some(body)).await;
            assert_eq!((code, said.as_str()), (StatusCode::FORBIDDEN, Some(words)), "{way}: {what}: {said}");
        }
        for (what, path, purpose) in [
            ("their own review", format!("/api/listings/pan/reviews/{old_review}"), format!("review_delete\n{old_review}")),
            ("their own order", format!("/api/trade/orders/{his}"), format!("cancel_order\n{his}")),
        ] {
            let (ts, sig) = sign(&loud, &purpose);
            let (code, said) = ask(&state, "DELETE", &path, Some(json!({ "key": loud.key, "timestamp": ts, "sig": sig }))).await;
            assert_eq!(code, StatusCode::OK, "{way}: {what} can be taken down: {said}");
        }
    }
}
