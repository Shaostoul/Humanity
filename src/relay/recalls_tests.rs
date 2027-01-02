//! The list of recalls over the real router, with a stand-in for the agency. Nothing here reaches the real one.

use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axum::routing::get;
use serde_json::Value;

use super::*;
use crate::relay::storage::Storage;

const SAVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/recalls-v1.json"));

#[derive(Default)]
struct Agency {
    asked: AtomicUsize,
    busy: AtomicBool,
}

async fn serve(app: axum::Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bound = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap() });
    format!("http://{bound}")
}

/// The stand-in and a server that reads from it.
async fn agency_and_server(tag: &str, agency: Arc<Agency>) -> (String, Arc<RelayState>) {
    let at = serve(axum::Router::new().route("/", get(move || {
        let agency = agency.clone();
        async move {
            agency.asked.fetch_add(1, Ordering::SeqCst);
            if agency.busy.load(Ordering::SeqCst) {
                return StatusCode::SERVICE_UNAVAILABLE.into_response();
            }
            axum::Json(serde_json::from_str::<Value>(SAVED).unwrap()["agency"].clone()).into_response()
        }
    }))).await;
    let mut state = RelayState::new(Storage::open_temp(tag));
    state.recalls = Kept::from(at.as_str());
    let state = Arc::new(state);
    (serve(crate::relay::build_router(state.clone())).await, state)
}

async fn ask(server: &str, mark: Option<&str>) -> reqwest::Response {
    let mut question = humanity_protocol::http_client::client().get(format!("{server}/api/recalls"));
    if let Some(mark) = mark {
        question = question.header("If-None-Match", mark);
    }
    question.send().await.unwrap()
}

async fn told(answer: reqwest::Response) -> Value {
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.headers()["content-encoding"], "gzip");
    let mut text = String::new();
    flate2::read::GzDecoder::new(&answer.bytes().await.unwrap()[..]).read_to_string(&mut text).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// Red with the list read at every question, and with the mark not looked at.
#[tokio::test]
async fn the_list_is_read_once_and_handed_to_everybody() {
    let agency = Arc::new(Agency::default());
    let (server, _) = agency_and_server("recalls_once", agency.clone()).await;
    let (first, second) = tokio::join!(ask(&server, None), ask(&server, None));
    let mark = first.headers()["etag"].to_str().unwrap().to_string();
    let list = told(first).await;
    assert_eq!(list["recalls"], serde_json::from_str::<Value>(SAVED).unwrap()["handed_on"]["recalls"]);
    assert_eq!(list["read"], today());
    assert_eq!(told(second).await, list);
    assert_eq!(ask(&server, Some(&mark)).await.status(), 304);
    assert_eq!(agency.asked.load(Ordering::SeqCst), 1);
}

/// Red with a failure forgotten at once (the agency was asked by every question), and with the older list dropped.
#[tokio::test]
async fn a_silent_agency_is_left_alone_and_yesterdays_list_still_stands() {
    let agency = Arc::new(Agency::default());
    agency.busy.store(true, Ordering::SeqCst);
    let (server, state) = agency_and_server("recalls_silent", agency.clone()).await;
    for _ in 0..3 {
        assert_eq!(ask(&server, None).await.status(), 502);
    }
    assert_eq!(agency.asked.load(Ordering::SeqCst), 1);

    agency.busy.store(false, Ordering::SeqCst);
    state.recalls.held.lock().await.1 = Some(Instant::now());
    let list = told(ask(&server, None).await).await;
    agency.busy.store(true, Ordering::SeqCst);
    state.recalls.held.lock().await.1 = Some(Instant::now());
    assert_eq!(told(ask(&server, None).await).await, list);
    assert_eq!(agency.asked.load(Ordering::SeqCst), 3);
}
