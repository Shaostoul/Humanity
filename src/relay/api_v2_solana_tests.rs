//! The Wallet page's two doors to Solana (api_v2_solana.rs, BUG-636), over the real router, with a
//! stand-in for Solana that answers in Solana's own shapes (read from its public server on
//! 2026-12-22). Nothing here reaches the real one. Seen red on
//! GitHub (2026-12-22) with each of 41 parts of the server's code taken out in turn, among
//! them the answers' order, the network picked, the owner's switch, each limit on what a payment may
//! hold, each thing that makes "it can never go through" certain, and each bound on a stranger's
//! questions.

use std::sync::{Arc, Mutex};

use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use base64::Engine;
use serde_json::{json, Value};

use super::api_v2_solana::Nodes;
use super::features::{Feature, Features};
use super::relay::RelayState;
use super::storage::Storage;

const ME: &str = "4vJ9JU1bJJE96FWSJKvHsmmFADCg4gpZQff4P3bkLKi";
const YOU: &str = "8qbHbw2BbbTHBW1sbeqakYXVKRQM8Ne7pLK7m6CVfeR";
/// A wallet whose one transaction Solana lists, and whose contents never come.
const SLOW: &str = "5tzFkiKscXHK5ZXCGbXZxdw7gTjjD1mBwuoFbhUvuAi9";
/// A wallet with more transactions than a history holds.
const BUSY: &str = "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM";
const USDC: &str = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";

/// What the stand-in was asked, in order: the method and its parameters.
type Heard = Arc<Mutex<Vec<(String, Value)>>>;

fn stand_in_answer(method: &str, params: &Value) -> Value {
    let context = json!({ "slot": 1 });
    match method {
        "getBalance" => json!({ "context": context, "value": 2_500_000_000u64 }),
        "getTokenAccountsByOwner" => json!({ "context": context, "value": [{ "pubkey": YOU, "account": { "data": { "parsed": { "info": {
            "mint": USDC, "owner": ME, "tokenAmount": { "amount": "1500000", "decimals": 6, "uiAmount": 1.5 } } } } } }] }),
        // A token paid into an account that is already there is listed under that account alone.
        "getSignaturesForAddress" => {
            let paid = json!({ "signature": "paid", "slot": 30, "blockTime": 1_797_955_718, "err": null });
            let got = json!({ "signature": "got", "slot": 20, "blockTime": 1_797_955_700, "err": null });
            let gone = json!({ "signature": "gone", "slot": 10, "blockTime": 1_797_955_600, "err": { "InstructionError": [0, "Custom"] } });
            let slow = json!({ "signature": "slow", "slot": 5, "blockTime": 1_797_955_500, "err": null });
            if params[0] == BUSY {
                (0..params[1]["limit"].as_u64().unwrap()).map(|n| json!({ "signature": format!("busy {n}"), "slot": 100 - n, "blockTime": 1_797_955_000, "err": null })).collect()
            } else if params[0] == SLOW { json!([slow]) } else if params[0] == ME { json!([paid, gone]) } else { json!([paid, got]) }
        }
        // ME pays YOU half a SOL and the fee; YOU pay ME 1.5 USDC, in accounts ME and YOU own.
        "getTransaction" if params[0] == "paid" => json!({
            "transaction": { "message": { "accountKeys": [{ "pubkey": ME }, { "pubkey": YOU }, { "pubkey": "11111111111111111111111111111111" }] } },
            "meta": { "fee": 5000, "preBalances": [3_000_005_000u64, 0, 1], "postBalances": [2_500_000_000u64, 500_000_000, 1],
                      "preTokenBalances": [], "postTokenBalances": [] },
        }),
        "getTransaction" if params[0] == "got" => json!({
            "transaction": { "message": { "accountKeys": [{ "pubkey": YOU }, { "pubkey": "theirs" }, { "pubkey": "mine" }] } },
            "meta": { "fee": 5000, "preBalances": [9000, 5, 5], "postBalances": [4000, 5, 5],
                      "preTokenBalances": [{ "accountIndex": 1, "mint": USDC, "owner": YOU, "uiTokenAmount": { "amount": "1500000", "decimals": 6 } }],
                      "postTokenBalances": [{ "accountIndex": 1, "mint": USDC, "owner": YOU, "uiTokenAmount": { "amount": "0", "decimals": 6 } },
                                            { "accountIndex": 2, "mint": USDC, "owner": ME, "uiTokenAmount": { "amount": "1500000", "decimals": 6 } }] },
        }),
        "getTransaction" if params[0].as_str().is_some_and(|s| s.starts_with("busy")) => json!({ "transaction": {}, "meta": {} }),
        "getMultipleAccounts" => json!({ "context": context, "value": [null, { "owner": USDC, "data": ["AQID", "base64"], "lamports": 5 }] }),
        // What each payment has come to, by the number its signature is made of (`sig`). The last
        // block of each is 150, and block 160 is final, in slot 800.
        "getSignatureStatuses" => {
            let asked: Vec<&Value> = params[0].as_array().unwrap().iter().collect();
            let known = |reached: &str, err: Value| json!({ "confirmationStatus": reached, "err": err, "slot": 1 });
            let error = json!({ "InstructionError": [0, "Custom"] });
            let one = |s: &Value| match (1..=8).find(|n| *s == sig(*n)) {
                Some(1) => known("confirmed", Value::Null),
                Some(2) => known("processed", Value::Null),
                Some(3) => known("finalized", error.clone()),
                Some(4) => known("processed", error.clone()), // one server's word: it may yet go through
                Some(7) if params[1]["searchTransactionHistory"] == true => known("finalized", Value::Null), // only in its records
                _ => Value::Null,
            };
            let slot = if asked.iter().any(|s| **s == sig(6)) { 799 } else { 900 }; // a server that is behind
            // Asked about payment 13, a server that leaves one out.
            let out = usize::from(asked.iter().any(|s| **s == sig(13)));
            json!({ "context": { "slot": slot }, "value": asked.iter().skip(out).map(|s| one(s)).collect::<Vec<_>>() })
        }
        "getEpochInfo" if params[0]["commitment"] == "finalized" => json!({ "absoluteSlot": 800, "blockHeight": 160 }),
        "getEpochInfo" => json!({ "absoluteSlot": 832, "blockHeight": 192 }),
        "getProgramAccounts" => json!([{ "pubkey": YOU, "account": { "lamports": 7, "data": { "parsed": { "type": "delegated", "info": { "stake": { "delegation": { "voter": USDC } } } } } } }]),
        "getVoteAccounts" => json!({ "current": [{ "votePubkey": YOU, "commission": 5, "activatedStake": 9, "epochCredits": [[1, 2, 3]] }], "delinquent": [] }),
        "minimumLedgerSlot" => json!(500),
        "getLatestBlockhash" => json!({ "context": context, "value": { "blockhash": YOU, "lastValidBlockHeight": 150 } }),
        "simulateTransaction" => json!({ "context": context, "value": { "err": null, "logs": ["Program 11111111111111111111111111111111 success"] } }),
        "sendTransaction" => json!("sent"),
        _ => Value::Null,
    }
}

/// The wait between two questions about payments, here.
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_millis(50);

/// The `n`th payment's signature, for the stand-in.
fn sig(n: u8) -> String {
    bs58::encode([n; 64]).into_string()
}

/// Solana's stand-in: it refuses a browser, as the real one does, and answers one question or many.
async fn stand_in(heard: Heard) -> String {
    stand_in_held(heard, tokio::sync::watch::channel(true).1).await
}

/// The same, which keeps balances and histories waiting until `open` is true.
async fn stand_in_held(heard: Heard, open: tokio::sync::watch::Receiver<bool>) -> String {
    let app = axum::Router::new().route("/", axum::routing::post(move |headers: HeaderMap, Json(body): Json<Value>| {
        let (heard, mut open) = (heard.clone(), open.clone());
        async move {
            if headers.contains_key("origin") {
                return StatusCode::FORBIDDEN.into_response();
            }
            if matches!(body["method"].as_str(), Some("getBalance" | "getSignaturesForAddress")) && !*open.borrow() {
                heard.lock().unwrap().push((format!("held {}", body["method"].as_str().unwrap()), Value::Null));
                open.wait_for(|open| *open).await.unwrap();
            }
            if body[0]["params"][0] == "slow" {
                std::future::pending::<()>().await;
            }
            // Payment 8's server does not say how far back its records go.
            let lost = body.to_string().contains(&sig(8));
            let one = |ask: &Value| {
                let method = ask["method"].as_str().unwrap_or_default().to_string();
                heard.lock().unwrap().push((method.clone(), ask["params"].clone()));
                // Solana's transactions are version 1 now, and one that asks for less is refused.
                let too_old = method == "getTransaction" && ask["params"][1]["maxSupportedTransactionVersion"].as_u64() < Some(1);
                // Asked on its own, another server than the one that knows how far back it goes could answer.
                let alone = ask["params"][1]["searchTransactionHistory"] == true && !body.is_array();
                if too_old || alone || lost && method == "minimumLedgerSlot" || ask["params"][0] == "gone" {
                    return json!({ "jsonrpc": "2.0", "id": ask["id"], "error": { "code": -32015, "message": "Transaction version (1) is not supported" } });
                }
                // The contents of eight transactions in one question, and no more (BUG-674).
                if method == "getTransaction" && ask["id"].as_u64() >= Some(8) {
                    return json!({ "jsonrpc": "2.0", "id": ask["id"], "error": { "code": 429, "message": "Too many requests for a specific RPC call" } });
                }
                // Refused for what the payment's first byte of signature says (Solana's own numbers).
                if method == "sendTransaction" {
                    let bytes = base64::engine::general_purpose::STANDARD.decode(ask["params"][0].as_str().unwrap()).unwrap();
                    let code = match bytes[1] { 2 => -32002, 3 => -32003, 5 => -32005, _ => 0 };
                    if code != 0 {
                        return json!({ "jsonrpc": "2.0", "id": ask["id"], "error": { "code": code, "message": "why" } });
                    }
                }
                json!({ "jsonrpc": "2.0", "id": ask["id"], "result": stand_in_answer(&method, &ask["params"]) })
            };
            Json(match &body {
                Value::Array(all) => all.iter().rev().map(one).collect::<Value>(), // in any order, as Solana does
                single => one(single),
            })
            .into_response()
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

/// A relay whose Solana is `solana`, with payments on or off; its address.
async fn relay(tag: &str, solana: &str, payments: bool) -> String {
    relay_on(tag, solana, "http://127.0.0.1:9/", payments).await
}

/// The same, with a practice network too.
async fn relay_on(tag: &str, solana: &str, devnet: &str, payments: bool) -> String {
    relay_with(tag, Nodes::new(solana, devnet, "http://127.0.0.1:9/", LOOK_EVERY), payments).await
}

pub(super) async fn relay_with(tag: &str, solana: Nodes, payments: bool) -> String {
    let mut state = RelayState::new(Storage::open_temp(tag));
    state.features = Features::default();
    if payments {
        state.features.set(Feature::WalletPayments, true);
    }
    state.solana = solana;
    let state = Arc::new(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bound = listener.local_addr().unwrap();
    let _ = state.own_names.set(super::audience::OwnNames::loopback(bound));
    let app = super::build_router(state);
    tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap() });
    format!("http://{bound}")
}

/// Ask as a browser does, with an `Origin`; the status and the answer.
pub(super) async fn ask(base: &str, door: &str, body: Value) -> (u16, Value) {
    let got = humanity_protocol::http_client::client()
        .post(format!("{base}/api/v2/solana/{door}"))
        .header("Origin", base)
        .json(&body)
        .send().await.unwrap();
    let status = got.status().as_u16();
    let text = got.text().await.unwrap();
    (status, serde_json::from_str(&text).unwrap_or(Value::String(text)))
}

#[tokio::test]
async fn bug_636_the_wallets_questions_reach_solana_and_come_back_small() {
    let heard = Heard::default();
    let base = relay("solread", &stand_in(heard.clone()).await, false).await;
    for (question, answer) in [
        (json!({ "balance": { "address": ME } }), json!(2_500_000_000u64)),
        (json!({ "tokens": { "address": ME, "mint": USDC } }), json!([{ "mint": USDC, "account": YOU, "units": "1500000", "decimals": 6 }])),
        (json!({ "accounts": { "addresses": [ME, YOU] } }), json!([null, { "owner": USDC, "data": "AQID" }])),
        (json!({ "stakes": { "address": ME } }), json!([{ "account": YOU, "lamports": 7, "state": "delegated", "validator": USDC }])),
        (json!("validators"), json!([{ "vote": YOU, "commission": 5, "lamports": 9 }])),
        // Sent, received, and one Solana has no more than the time of.
        (json!({ "history": { "address": ME, "token_account": YOU } }), json!([
            { "signature": "paid", "time": 1_797_955_718, "failed": false, "read": true, "moved": { "mint": null, "units": "-500000000", "decimals": 9, "other": YOU } },
            { "signature": "got", "time": 1_797_955_700, "failed": false, "read": true, "moved": { "mint": USDC, "units": "1500000", "decimals": 6, "other": YOU } },
            { "signature": "gone", "time": 1_797_955_600, "failed": true, "read": false, "moved": null },
        ])),
    ] {
        assert_eq!(ask(&base, "read", json!({ "ask": question })).await, (200, json!({ "result": answer })), "{question}");
    }
    // It asks Solana for the start of an account alone, and for the stakes this wallet can take back
    // (byte 44), not those it was merely named on. No transaction is asked for twice.
    {
        let heard = heard.lock().unwrap();
        let asked = |method: &str| heard.iter().filter(|h| h.0 == method).map(|h| h.1.clone()).collect::<Vec<_>>();
        assert_eq!(asked("getMultipleAccounts")[0][1]["dataSlice"], json!({ "offset": 0, "length": 128 }));
        assert_eq!(asked("getProgramAccounts")[0][1]["filters"][0]["memcmp"]["offset"], 44);
        assert_eq!(asked("getTransaction").len(), 3);
    }
    // A question that is not on the list, or not about an address, is never passed on.
    heard.lock().unwrap().clear();
    for wrong in [
        json!({ "ask": { "balance": { "address": "not an address" } } }),
        json!({ "ask": { "tokens": { "address": ME, "mint": "short" } } }),
        json!({ "ask": { "follow": { "signature": ME, "slot": 750, "last_block": 150 } } }),
        json!({ "ask": { "history": { "address": ME, "token_account": "short" } } }),
        json!({ "ask": { "accounts": { "addresses": vec![ME; 101] } } }),
        json!({ "ask": { "getProgramAccounts": { "address": ME } } }),
        json!({ "ask": { "balance": { "address": ME, "more": 1 } } }),
    ] {
        let (status, _) = ask(&base, "read", wrong.clone()).await;
        assert!(status == 400 || status == 422, "{status} for {wrong}");
    }
    assert!(heard.lock().unwrap().is_empty(), "Solana heard {:?}", heard.lock().unwrap());
    // A practice network is asked at its own address, never the real one (nothing listens there here).
    let (status, said) = ask(&base, "read", json!({ "network": "devnet", "ask": { "balance": { "address": ME } } })).await;
    assert_eq!((status, &said["error"]), (502, &json!("solana_unreachable")));
    assert!(heard.lock().unwrap().is_empty());
}

/// "It can never go through" makes a person pay again, so it is said only when it is certain.
#[tokio::test]
async fn bug_636_what_became_of_a_payment_is_said_only_when_it_is_certain() {
    let heard = Heard::default();
    let base = relay("solfollow", &stand_in(heard.clone()).await, false).await;
    let far = || heard.lock().unwrap().iter().filter(|(m, p)| m == "getSignatureStatuses" && p[1]["searchTransactionHistory"] == true).count();
    for (payment, slot, last_block, came_to) in [
        (1, 750, 150, "confirmed"),
        (2, 750, 150, "waiting"),
        (3, 750, 150, "failed"),
        (4, 750, 150, "waiting"),
        (5, 750, 150, "expired"),
        (5, 750, 160, "waiting"), // its last block is the newest final one
        (5, 750, 170, "waiting"), // past the newest block, not past the newest final one
        (6, 750, 150, "waiting"), // the server that has not seen it is behind the one that counts
        (5, 650, 150, "expired"), // from the oldest slot Solana's memory is trusted with
        // From before it, so its records are asked:
        (7, 649, 150, "confirmed"),
        (5, 649, 150, "expired"),
        (5, 500, 150, "expired"), // from where the records begin
        (5, 499, 150, "long_ago"), // from before them: whether it went through cannot be told
        (8, 499, 150, "over"), // that server does not say where they begin, so nobody waits for it for ever
    ] {
        let question = json!({ "ask": { "follow": { "signature": sig(payment), "slot": slot, "last_block": last_block } } });
        assert_eq!(ask(&base, "read", question).await, (200, json!({ "result": came_to })), "payment {payment}, from slot {slot}, up to block {last_block}");
        assert_eq!(far(), usize::from(slot < 650), "Solana's records are asked only about what its memory no longer holds");
        heard.lock().unwrap().clear();
    }
}

/// A stranger can neither hand this server work without end nor fill its memory with answers.
#[tokio::test]
async fn bug_636_what_a_stranger_can_ask_for_is_bounded() {
    let heard = Heard::default();
    let base = relay("solbound", &stand_in(heard.clone()).await, true).await;
    let long = "z".repeat(super::api_v2_solana::LARGEST_QUESTION);
    for (door, question) in [
        ("read", json!({ "follow": { "signature": long, "slot": 1, "last_block": 1 } })),
        ("pay", json!({ "send": { "transaction": long } })),
    ] {
        assert_eq!(ask(&base, door, json!({ "ask": question })).await.0, 413, "{door}");
    }
    assert!(heard.lock().unwrap().is_empty());

    // Eight balances and four histories while Solana is slow: four of the one and two of the other are
    // with it, and the rest wait here.
    let (opens, open) = tokio::sync::watch::channel(false);
    let busy = Heard::default();
    let base = relay_on("solturns", &stand_in_held(busy.clone(), open).await, &stand_in(heard.clone()).await, false).await;
    let asks: Vec<_> = (0..12).map(|i| {
        let (base, kind) = (base.clone(), if i < 8 { "balance" } else { "history" });
        tokio::spawn(async move { ask(&base, "read", json!({ "ask": { kind: { "address": ME } } })).await.0 })
    }).collect();
    let held = |method: &str| busy.lock().unwrap().iter().filter(|(m, _)| m == method).count();
    let wait = std::time::Duration::from_millis(50);
    for _ in 0..100 {
        if held("held getBalance") >= 4 && held("held getSignaturesForAddress") >= 2 {
            break;
        }
        tokio::time::sleep(wait).await;
    }
    tokio::time::sleep(wait * 6).await; // time for one too many to come through
    assert_eq!((held("held getBalance"), held("held getSignaturesForAddress")), (4, 2));

    // Meanwhile whoever paid learns what became of it, and the practice network is as quick as ever.
    let soon = std::time::Duration::from_secs(5);
    let paid = json!({ "ask": { "follow": { "signature": sig(1), "slot": 750, "last_block": 150 } } });
    let paid = tokio::time::timeout(soon, ask(&base, "read", paid)).await.expect("a look at a payment waits behind other questions");
    assert_eq!(paid, (200, json!({ "result": "confirmed" })));
    let practice = json!({ "network": "devnet", "ask": { "balance": { "address": ME } } });
    let practice = tokio::time::timeout(soon, ask(&base, "read", practice)).await.expect("one network waits behind another");
    assert_eq!(practice, (200, json!({ "result": 2_500_000_000u64 })));

    opens.send(true).unwrap();
    for one in asks {
        assert_eq!(one.await.unwrap(), 200, "each is answered in its turn");
    }
}

/// Solana lets one address ask about payments some five times in ten seconds, and everybody here asks
/// from the relay's: so all who ask within one wait go into one question, and a stranger cannot use it up.
#[tokio::test]
async fn bug_636_everybody_waiting_for_a_payment_goes_into_one_question() {
    let look = |base: &str, payment: u8, slot: u64| {
        let (base, question) = (base.to_string(), json!({ "ask": { "follow": { "signature": sig(payment), "slot": slot, "last_block": 150 } } }));
        tokio::spawn(async move { ask(&base, "read", question).await })
    };
    let asked = |heard: &Heard| heard.lock().unwrap().iter().filter(|(m, _)| m == "getSignatureStatuses").map(|(_, p)| p[0].as_array().unwrap().len()).collect::<Vec<_>>();
    let slowly = std::time::Duration::from_millis(1500);
    let slow_relay = |tag: &'static str, solana: String| async move {
        relay_with(tag, Nodes::new(&solana, "http://127.0.0.1:9/", "http://127.0.0.1:9/", slowly), false).await
    };

    let heard = Heard::default();
    let base = slow_relay("soltogether", stand_in(heard.clone()).await).await;
    let start = std::time::Instant::now();
    let first = look(&base, 1, 750).await.unwrap(); // the first goes at once
    assert!(start.elapsed() < slowly);
    let rest: Vec<_> = [(1, "confirmed"), (3, "failed"), (9, "expired"), (10, "expired"), (11, "expired"), (2, "waiting"), (1, "confirmed"), (12, "expired")]
        .into_iter().map(|(payment, end)| (look(&base, payment, 750), end)).collect();
    for (one, end) in rest {
        assert_eq!(one.await.unwrap(), (200, json!({ "result": end })), "each hears of their own");
    }
    assert_eq!((first, asked(&heard)), ((200, json!({ "result": "confirmed" })), vec![1, 8]));
    assert!(start.elapsed() >= slowly, "and not before the wait is over");

    // The one who came first hangs up: the others still hear.
    let first = look(&base, 1, 750);
    tokio::time::sleep(slowly / 6).await;
    let second = look(&base, 3, 750);
    tokio::time::sleep(slowly / 6).await;
    first.abort();
    let second = tokio::time::timeout(slowly * 4, second).await.expect("nobody asks for those who are left");
    assert_eq!(second.unwrap(), (200, json!({ "result": "failed" })));

    // Fewer answers than payments: whose is whose cannot be told, so nobody is given any.
    for one in [look(&base, 13, 750), look(&base, 1, 750)] {
        assert_eq!(one.await.unwrap().0, 502);
    }

    // A payment its records do not have takes Solana a second or two, so only four go into one question.
    // Whoever does not fit hears what is certain without them.
    let heard = Heard::default();
    let base = slow_relay("solrecords", stand_in(heard.clone()).await).await;
    look(&base, 5, 600).await.unwrap();
    heard.lock().unwrap().clear();
    let old: Vec<_> = (0..6).map(|_| look(&base, 5, 600)).collect();
    let mut answers = Vec::new();
    for one in old {
        answers.push(one.await.unwrap().1["result"].as_str().unwrap().to_string());
    }
    answers.sort_unstable();
    assert_eq!(answers, ["expired", "expired", "expired", "expired", "over", "over"]);
    assert_eq!(asked(&heard), [6, 4]);
}

/// The payments the website's own code makes (scripts/tests/wallet-payments-web.test.js writes and
/// checks this file), and what each says about them.
fn made_by_the_page() -> Value {
    let path = concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/wallet-payments.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[tokio::test]
async fn bug_636_a_payment_goes_on_only_when_the_owner_says_so_and_only_a_plain_one() {
    let made = made_by_the_page();
    let sol = made["sol"].as_str().unwrap().to_string();
    let heard = Heard::default();
    let solana = stand_in(heard.clone()).await;

    // Off, as a server starts: refused at the door, and Solana hears nothing.
    let base = relay("solpayoff", &solana, false).await;
    for step in [json!("start"), json!({ "try": { "transaction": sol } }), json!({ "send": { "transaction": sol } })] {
        let (status, said) = ask(&base, "pay", json!({ "ask": step })).await;
        assert_eq!((status, &said["feature"]), (403, &json!("wallet_payments")), "{said}");
    }
    assert!(heard.lock().unwrap().is_empty());

    // On: each step answers, and each payment the page can make goes on exactly as it was signed.
    let base = relay("solpayon", &solana, true).await;
    assert_eq!(ask(&base, "pay", json!({ "ask": "start" })).await, (200, json!({ "result": { "blockhash": YOU, "slot": 1, "last_block": 150 } })));
    for kind in ["sol", "token", "token_new_account"] {
        let transaction = made[kind].as_str().unwrap();
        heard.lock().unwrap().clear();
        assert_eq!(ask(&base, "pay", json!({ "ask": { "try": { "transaction": transaction } } })).await.0, 200, "{kind}");
        assert_eq!(ask(&base, "pay", json!({ "ask": { "send": { "transaction": transaction } } })).await, (200, json!({ "result": "sent" })), "{kind}");
        let heard = heard.lock().unwrap().clone();
        assert_eq!(heard.iter().map(|h| h.0.as_str()).collect::<Vec<_>>(), ["simulateTransaction", "sendTransaction"]);
        assert!(heard.iter().all(|h| h.1[0] == transaction), "unchanged on its way");
    }

    // Solana's no is a plain no only when it comes before the payment could be on its way.
    let plain = base64::engine::general_purpose::STANDARD.decode(&sol).unwrap();
    let changed = |at: usize, to: u8| {
        let mut b = plain.clone();
        b[at] = to;
        b
    };
    for (first_byte, status, error) in [(2, 422, "solana_refused"), (3, 422, "solana_refused"), (5, 502, "solana_unreachable")] {
        let transaction = base64::engine::general_purpose::STANDARD.encode(changed(1, first_byte));
        let (got, said) = ask(&base, "pay", json!({ "ask": { "send": { "transaction": transaction } } })).await;
        assert_eq!((got, &said["error"]), (status, &json!(error)), "{said}");
    }

    // Anything else is not a payment, and is not passed on. (A server of its own: one address may ask
    // twenty of these at once and no more.)
    let base = relay("solpayplain", &solana, true).await;
    heard.lock().unwrap().clear();
    let keys = 1 + 64 + 3 + 1; // the signature and its count, the header, the count of accounts
    let step = keys + 3 * 32 + 32 + 1; // the accounts, the blockhash, the count of steps
    let mut longer = plain.clone();
    longer.push(0);
    let mut third = changed(step + 1, 3); // an account more than a payment has
    third.insert(step + 4, 0);
    for (what, bytes) in [
        ("another program", changed(keys + 2 * 32, 9)),
        ("another order to the same program", changed(step + 5, 3)),
        ("a second signature", changed(0, 2)),
        ("a second signer", changed(65, 2)),
        ("a newer kind", changed(65, 0x80)),
        ("no steps", changed(step - 1, 0)),
        ("a count written in two bytes", changed(step - 1, 0x81)),
        ("an account that is not listed", changed(step + 2, 3)),
        ("a third account", third),
        ("something after the end", longer),
        ("cut short", plain[..plain.len() - 1].to_vec()),
        ("nothing", Vec::new()),
        ("too long", vec![1; 1233]),
    ] {
        let transaction = base64::engine::general_purpose::STANDARD.encode(bytes);
        let (status, said) = ask(&base, "pay", json!({ "ask": { "send": { "transaction": transaction } } })).await;
        assert_eq!((status, &said["error"]), (400, &json!("bad_question")), "{what}");
    }
    assert!(heard.lock().unwrap().is_empty());
}

/// A history holds no more rows than Solana's public servers tell the amounts of in one question
/// (BUG-674): with ten, the first look at a wallet always had a row or more "Not loaded".
///
/// Seen red 2026-12-22 with ten rows: "2 of 10 rows came without their amount".
#[tokio::test]
async fn bug_674_every_row_of_a_history_comes_with_its_amount() {
    let url = stand_in(Heard::default()).await;
    let by = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    let rows = super::api_v2_solana::history(&url, BUSY, None, by).await.ok().expect("a history");
    let rows = rows.as_array().unwrap();
    let unread = rows.iter().filter(|r| r["read"] != true).count();
    assert!(rows.len() >= 5, "a history worth looking at: {} rows", rows.len());
    assert_eq!(unread, 0, "{unread} of {} rows came without their amount", rows.len());
}

/// A history on a slow day (BUG-672). Solana takes seconds for each question: the wallet's list and
/// the one of its USDC are asked for at the same time, and amounts that do not come in time leave the
/// rows, which say when and that they were not read. Before, the live server gave an error instead.
#[tokio::test]
async fn bug_672_a_slow_solana_leaves_the_history_its_rows() {
    use super::api_v2_solana::history;
    let soon = std::time::Duration::from_secs(5);
    let at_once = tokio::time::Instant::now();
    let url = stand_in(Heard::default()).await;
    let rows = tokio::time::timeout(soon, history(&url, SLOW, None, at_once + soon / 10)).await.expect("the rows wait for their amounts");
    let want = json!([{ "signature": "slow", "time": 1_797_955_500, "failed": false, "read": false, "moved": null }]);
    assert_eq!(rows.ok(), Some(want));

    let (opens, open) = tokio::sync::watch::channel(false);
    let heard = Heard::default();
    let url = stand_in_held(heard.clone(), open).await;
    let asked = tokio::spawn(async move { history(&url, ME, Some(YOU), at_once + soon).await.is_ok() });
    for _ in 0..40 {
        if heard.lock().unwrap().len() == 2 {
            break;
        }
        tokio::time::sleep(soon / 100).await;
    }
    assert_eq!(heard.lock().unwrap().len(), 2, "one list waits for the other");
    opens.send(true).unwrap();
    assert!(asked.await.unwrap());
}
