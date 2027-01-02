//! The coin checker over the real router (coin_check.rs), with a stand-in for Solana that serves the saved
//! accounts of tests/fixtures/coins/. Nothing here reaches the real one. What the bytes say is tested where
//! they are read (crates/humanity-protocol/src/coin_facts/tests.rs). Every test here seen red 2026-12-22 with
//! what it is about switched off; the price and the ticker 2026-12-23.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Json;
use serde_json::{json, Value};
use tokio::time::Instant;

use super::coin_check::{self, still_told};
use super::features::{Feature, Features};
use super::relay::RelayState;
use super::storage::Storage;

pub(super) const COIN: &str = "AzcCv3gSfkBag43jLMsfXEv3UiHy9BDFnVDPMFVGpump";
const SAVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/coins/pump-fee-to-github.json"));

/// Solana's stand-in: what it was asked, and how it is to go wrong.
#[derive(Default)]
pub(super) struct Solana {
    pub heard: Mutex<Vec<(String, Value)>>,
    /// Transactions, the oldest first (coin_trades_tests.rs): when, the accounts it touches, and what is told of it. Null is
    /// one that is listed and not there yet.
    pub trades: Mutex<Vec<(i64, [String; 3], Value)>>,
    /// When its newest block was written down (coin_past_tests.rs). None keeps no blocks.
    pub newest_block: Mutex<Option<i64>>,
    /// Answers about accounts until it was asked this often, then no more.
    accounts_answered: Mutex<Option<usize>>,
    /// Refuses the largest accounts, as Solana's public servers do.
    refuses_largest: AtomicBool,
    /// Leaves one account out of every answer.
    leaves_one_out: AtomicBool,
    /// How many questions about accounts are with it now, and the most there ever were.
    now: Mutex<(usize, usize)>,
}

/// The place of a transaction by its signature: "t5" is the sixth there is.
fn numbered(signature: &str) -> usize {
    signature.trim_start_matches('t').parse().unwrap()
}

/// The number of the newest block.
const NEWEST: i64 = 50_000_000;

impl Solana {
    /// When a block was written down: one every 0.21 seconds since about a day, and every 0.4 before. Every seventh number has
    /// none.
    fn written(&self, number: i64) -> Option<i64> {
        let newest = (*self.newest_block.lock().unwrap())?;
        let back = (NEWEST - number) as f64;
        let fast = back.min(400_000.0);
        (number % 7 != 0 && number <= NEWEST).then(|| newest - (fast * 0.21 + (back - fast) * 0.4) as i64)
    }

    pub fn asked(&self, method: &str) -> usize {
        self.heard.lock().unwrap().iter().filter(|(m, _)| m == method).count()
    }

    fn answer(&self, method: &str, params: &Value) -> Option<Value> {
        self.heard.lock().unwrap().push((method.into(), params.clone()));
        let saved: Value = serde_json::from_str(SAVED).unwrap();
        match method {
            "getMultipleAccounts" => {
                if self.accounts_answered.lock().unwrap().is_some_and(|most| self.asked(method) > most) {
                    return None;
                }
                let one = |address: &Value| match &saved["accounts"][address.as_str().unwrap()] {
                    Value::Null => Value::Null,
                    a => json!({ "owner": a["owner"], "space": a["space"], "data": [a["data"], "base64"], "lamports": 1, "executable": false }),
                };
                let left_out = usize::from(self.leaves_one_out.load(Ordering::Relaxed));
                Some(json!({ "value": params[0].as_array().unwrap().iter().skip(left_out).map(one).collect::<Vec<_>>() }))
            }
            "getTokenLargestAccounts" if !self.refuses_largest.load(Ordering::Relaxed) => {
                // The coin's own pool, whose saved account it is, and one nothing is known of.
                let pool = saved["accounts"].as_object().unwrap().iter().find(|(_, a)| a["space"] == 170).unwrap().0.clone();
                Some(json!({ "value": [{ "address": pool, "amount": "191680145271956", "decimals": 6 }, { "address": COIN, "amount": "5", "decimals": 6 }] }))
            }
            "getSignaturesForAddress" => {
                // After a transaction, or after the first one of a block ("b5").
                let number = |name: &str| {
                    params[1][name].as_str().map(|signature| match signature.strip_prefix('b') {
                        Some(block) => {
                            let at = self.written(block.parse().unwrap()).unwrap();
                            self.trades.lock().unwrap().iter().filter(|t| t.0 < at).count()
                        }
                        None => numbered(signature),
                    })
                };
                let (before, until) = (number("before").unwrap_or(usize::MAX), number("until"));
                let trades = self.trades.lock().unwrap();
                let listed = trades.iter().enumerate().rev()
                    .filter(|(n, t)| t.1.iter().any(|account| params[0] == *account) && *n < before && until.is_none_or(|until| *n > until))
                    .take(params[1]["limit"].as_u64().unwrap() as usize)
                    .map(|(n, t)| json!({ "signature": format!("t{n}"), "blockTime": t.0, "err": null }));
                Some(listed.collect())
            }
            "getSlot" => self.newest_block.lock().unwrap().map(|_| json!(NEWEST)),
            "getBlockTime" => self.written(params[0].as_i64().unwrap()).map(Value::from),
            "getBlock" => self.written(params[0].as_i64().unwrap()).map(|at| json!({ "blockTime": at, "signatures": [format!("b{}", params[0]), "another"] })),
            "getTransaction" => Some(self.trades.lock().unwrap()[numbered(params[0].as_str().unwrap())].2.clone()),
            _ => None,
        }
    }
}

pub(super) async fn stand_in(solana: Arc<Solana>) -> String {
    let app = axum::Router::new().route("/", axum::routing::post(move |Json(body): Json<Value>| {
        let solana = solana.clone();
        async move {
            {
                let mut now = solana.now.lock().unwrap();
                now.0 += 1;
                now.1 = now.1.max(now.0);
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
            solana.now.lock().unwrap().0 -= 1;
            Json(match solana.answer(body["method"].as_str().unwrap(), &body["params"]) {
                Some(result) => json!({ "jsonrpc": "2.0", "id": body["id"], "result": result }),
                None => json!({ "jsonrpc": "2.0", "id": body["id"], "error": { "code": 429, "message": "Too many requests for a specific RPC call" } }),
            })
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

pub(super) async fn relay(tag: &str, solana: &Arc<Solana>, owners: bool) -> String {
    let asks = coin_check::Solana::at(&stand_in(solana.clone()).await, owners);
    relay_with(tag, asks, Features::default()).await
}

pub(super) async fn relay_with(tag: &str, solana: coin_check::Solana, features: Features) -> String {
    let mut state = RelayState::new(Storage::open_temp(tag));
    (state.features, state.solana) = (features, solana);
    let state = Arc::new(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bound = listener.local_addr().unwrap();
    let _ = state.own_names.set(super::audience::OwnNames::loopback(bound));
    let app = super::build_router(state);
    tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap() });
    format!("http://{bound}")
}

/// Ask about a coin as a browser does, with an `Origin`; the status and the answer.
async fn ask(base: &str, address: &str) -> (u16, Value) {
    let got = humanity_protocol::http_client::client()
        .post(format!("{base}/api/v2/coin/check"))
        .header("Origin", base)
        .json(&json!({ "address": address }))
        .send().await.unwrap();
    let status = got.status().as_u16();
    let text = got.text().await.unwrap();
    (status, serde_json::from_str(&text).unwrap_or(Value::String(text)))
}

/// One question of the report: how much is known, and the keys of its sentences.
fn told(answer: &Value, asks: &str) -> (String, Vec<String>) {
    let all = answer["result"]["answers"].as_array().unwrap_or_else(|| panic!("no answers: {answer}"));
    let one = all.iter().find(|a| a["ask"]["say"] == format!("coin_facts.{asks}_ask")).unwrap();
    let says = [&one["answer"], &one["rows"], &one["after"]].into_iter().filter_map(Value::as_array).flatten().map(|s| s["say"].as_str().unwrap().replace("coin_facts.", "")).collect();
    (one["known"].as_str().unwrap().into(), says)
}

#[tokio::test]
async fn a_coin_is_read_in_few_questions_and_the_public_servers_are_not_asked_for_what_they_refuse() {
    let solana = Arc::new(Solana::default());
    let base = relay("coinpublic", &solana, false).await;
    let (status, answer) = ask(&base, COIN).await;
    assert_eq!((status, &answer["result"]["address"]), (200, &json!(COIN)));
    assert_eq!(told(&answer, "name"), ("all".into(), vec!["name_is".into()]));
    assert_eq!(told(&answer, "more"), ("all".into(), vec!["more_no".into()]));
    assert_eq!(told(&answer, "fee"), ("all".into(), ["fee_goes_to", "fee_to_social", "fee_maker_cannot", "fee_site_can"].map(String::from).into()));
    assert_eq!(told(&answer, "largest"), ("part".into(), ["largest_not_offered", "largest_some", "held_pool"].map(String::from).into()));
    assert_eq!(told(&answer, "price"), ("all".into(), ["price_is_dollars", "price_money_dollars", "price_pretend", "price_from_pool", "price_look_up", "price_hos"].map(String::from).into()));
    assert_eq!((&answer["result"]["notice"]["say"], &answer["result"]["ticker"]), (&json!("coin_facts.notice_hos"), &json!("$HOS")));
    let ago = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64 - answer["result"]["read_at"].as_u64().unwrap();
    assert!(ago < 60_000, "read {ago} ms ago");
    assert_eq!((solana.asked("getMultipleAccounts"), solana.asked("getTokenLargestAccounts")), (2, 0));
    let heard = solana.heard.lock().unwrap().clone();
    assert!(heard.iter().all(|(_, params)| params[1]["dataSlice"]["length"] == 16 * 1024), "only the start of an account is asked for");
}

#[tokio::test]
async fn a_solana_server_of_the_owners_is_asked_for_the_largest_accounts() {
    let solana = Arc::new(Solana::default());
    let base = relay("coinowners", &solana, true).await;
    let (_, answer) = ask(&base, COIN).await;
    // The second is no account that holds this coin, whatever Solana's list says.
    assert_eq!(told(&answer, "largest"), ("part".into(), ["largest_are", "held_pool", "held_unread"].map(String::from).into()));
    let refusing = Arc::new(Solana { refuses_largest: true.into(), ..Default::default() });
    let base = relay("coinrefused", &refusing, true).await;
    let (_, answer) = ask(&base, COIN).await;
    assert_eq!(told(&answer, "largest"), ("part".into(), ["largest_unread", "largest_some", "held_pool"].map(String::from).into()));
    assert_eq!(told(&answer, "fee").0, "all", "the rest is told all the same");
}

/// A whole answer is told again for a minute, with the time it was read; one with a gap is not.
#[tokio::test]
async fn a_coin_many_people_look_up_is_asked_about_once_a_minute() {
    let solana = Arc::new(Solana::default());
    let base = relay("coinkept", &solana, false).await;
    let (_, first) = ask(&base, COIN).await;
    let (_, second) = ask(&base, COIN).await;
    assert_eq!((first, solana.asked("getMultipleAccounts")), (second, 2));

    let refusing = Arc::new(Solana { refuses_largest: true.into(), ..Default::default() });
    let base = relay("coingap", &refusing, true).await;
    ask(&base, COIN).await;
    ask(&base, COIN).await;
    assert_eq!(refusing.asked("getTokenLargestAccounts"), 2, "a gap is asked about again");

    let then = Instant::now();
    let later = |seconds| then + Duration::from_secs(seconds);
    assert!(still_told(then, later(59), true));
    assert!(!still_told(then, later(60), true), "over a minute old");
    assert!(!still_told(then, later(0), false), "all reuse turned off");
}

#[tokio::test]
async fn what_solana_does_not_answer_is_not_made_up() {
    // Its second question fails: who gets the fee was not read, the coin itself was.
    let solana = Arc::new(Solana { accounts_answered: Mutex::new(Some(1)), ..Default::default() });
    let base = relay("coinhalf", &solana, false).await;
    let (status, answer) = ask(&base, COIN).await;
    assert_eq!((status, told(&answer, "more").1), (200, vec!["more_no".to_string()]));
    assert_eq!(told(&answer, "fee"), ("part".into(), ["fee_goes_to", "fee_to_unread", "fee_maker_cannot", "fee_site_can"].map(String::from).into()));
    assert_eq!(told(&answer, "price"), ("no".into(), vec!["price_unread".to_string()]));
    // Its first fails, or cannot be matched to what was asked: nothing is known, and it says so.
    let silent = Arc::new(Solana { accounts_answered: Mutex::new(Some(0)), ..Default::default() });
    let base = relay("coinsilent", &silent, false).await;
    assert_eq!(ask(&base, COIN).await.0, 422);
    let short = Arc::new(Solana { leaves_one_out: true.into(), ..Default::default() });
    let base = relay("coinshort", &short, false).await;
    let (status, answer) = ask(&base, COIN).await;
    assert_eq!((status, &answer["error"]), (502, &json!("solana_unreachable")));
}

#[tokio::test]
async fn a_strangers_check_is_bounded() {
    let solana = Arc::new(Solana::default());
    let base = relay("coinbounds", &solana, false).await;
    for wrong in ["", "HOS", "https://pump.fun/coin/x", &"z".repeat(900)] {
        let (status, answer) = ask(&base, wrong).await;
        assert_eq!((status, &answer["error"]), (400, &json!("bad_question")), "{wrong:.40}");
    }
    assert_eq!(ask(&base, &"z".repeat(5000)).await.0, 413, "a question this long is not read to its end");
    assert_eq!(solana.asked("getMultipleAccounts"), 0, "Solana is not asked about what is no address");
    // Five coins at once, two of them with Solana at a time.
    let others: Vec<String> = (1..=5u8).map(|n| bs58::encode([n; 32]).into_string()).collect();
    let answers = futures::future::join_all(others.iter().map(|address| ask(&base, address))).await;
    assert!(answers.iter().all(|(status, answer)| *status == 200 && told(answer, "what").1 == ["what_nothing"]), "{answers:?}");
    assert_eq!(solana.now.lock().unwrap().1, 2);
}

/// The owner turns it off: nobody's question reaches Solana, and the answer says why.
#[tokio::test]
async fn a_server_that_does_not_offer_it_says_so_and_asks_nothing() {
    let solana = Arc::new(Solana::default());
    let mut features = Features::default();
    features.set(Feature::CoinCheck, false);
    let base = relay_with("coinoff", coin_check::Solana::at(&stand_in(solana.clone()).await, false), features).await;
    let (status, answer) = ask(&base, COIN).await;
    assert_eq!((status, &answer["error"], &answer["feature"]), (403, &json!("feature_disabled"), &json!("coin_check")));
    assert_eq!(solana.asked("getMultipleAccounts"), 0);
}
