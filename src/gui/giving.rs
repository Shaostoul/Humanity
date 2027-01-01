//! What giving goes to on the connected server (2027-01-01, docs/design/funding.md): the Donate page's
//! monthly steps and wishlist. Its owner may have changed either list; the server then sends that one
//! (`GET /api/giving`, src/relay/giving.rs), and a list it does not send is the one this app ships with
//! (gui/donate_data.rs). The page: pages/giving.rs. The owner's editor: pages/server_settings/giving.rs.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use humanity_protocol::giving::{check_steps, check_wishes, Giving, Step, Wish};

use crate::gui::GuiState;
use crate::net::http::{self, RequestExt};

/// How long an answer is shown before the server is asked again, and how soon after no answer.
const AGAIN: Duration = Duration::from_secs(300);
const AGAIN_UNANSWERED: Duration = Duration::from_secs(30);
/// More than the largest lists come to; a longer answer is not read.
const ANSWER_MAX: u64 = 512 * 1024;

/// On `GuiState::governance.giving`.
#[derive(Default)]
pub struct ServerGiving {
    /// The server `changed` came from (its address without a slash at the end).
    pub(crate) server: String,
    /// What that server's owner changed.
    pub changed: Giving,
    rx: Option<Receiver<Result<Giving, ()>>>,
    asked: Option<Instant>,
    unanswered: bool,
}

/// The lists in `v`, each only if it may be shown: a list that is not right is left out, as if its owner
/// had changed nothing.
pub fn parse(v: &serde_json::Value) -> Giving {
    let steps = serde_json::from_value::<Vec<Step>>(v["steps"].clone()).ok().filter(|s| check_steps(s).is_ok());
    let wishes = serde_json::from_value::<Vec<Wish>>(v["wishes"].clone()).ok().filter(|w| check_wishes(w).is_ok());
    Giving { steps, wishes }
}

impl ServerGiving {
    /// Show what a save answered with, without asking again.
    pub fn take(&mut self, answer: &serde_json::Value) {
        self.changed = parse(answer);
        self.rx = None;
        self.asked = Some(Instant::now());
    }
}

/// The steps to show: the server's, or the shipped ones.
pub fn steps(state: &GuiState) -> Vec<Step> {
    let g = &state.governance;
    g.giving.changed.steps.clone().unwrap_or_else(|| g.donate_giving.steps.clone())
}

/// The wishes to show: the server's, or the shipped ones.
pub fn wishes(state: &GuiState) -> Vec<Wish> {
    let g = &state.governance;
    g.giving.changed.wishes.clone().unwrap_or_else(|| g.donate_giving.wishes.clone())
}

fn ask(base: &str) -> Result<Giving, ()> {
    let mut answer = match http::get(&format!("{base}/api/giving")).within(Duration::from_secs(15)).call() {
        Ok(r) => r,
        // A server from before the steps: nothing changed there.
        Err(ureq::Error::StatusCode(404)) => return Ok(Giving::default()),
        Err(_) => return Err(()),
    };
    let text = answer.body_mut().with_config().limit(ANSWER_MAX).read_to_string().map_err(|_| ())?;
    serde_json::from_str(&text).map(|v| parse(&v)).map_err(|_| ())
}

/// Take in what has arrived and ask when it is time: called by the pages that show the lists.
pub fn poll(state: &mut GuiState, ctx: &egui::Context) {
    let url = state.servers.server_url.trim_end_matches('/').to_string();
    let base = crate::gui::pages::server_settings::admin_api::server_base(state);
    let g = &mut state.governance.giving;
    if g.server != url {
        // What another server's owner asks for is never shown as this one's.
        *g = ServerGiving { server: url, ..Default::default() };
    }
    if let Some(rx) = &g.rx {
        match rx.try_recv() {
            Ok(Ok(changed)) => {
                g.changed = changed;
                g.unanswered = false;
                g.rx = None;
            }
            Ok(Err(())) | Err(TryRecvError::Disconnected) => {
                g.unanswered = true;
                g.rx = None;
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(250)),
        }
        return;
    }
    let wait = if g.unanswered { AGAIN_UNANSWERED } else { AGAIN };
    let Some(base) = base.filter(|_| g.asked.is_none_or(|at| at.elapsed() >= wait)) else { return };
    g.asked = Some(Instant::now());
    let (tx, rx) = std::sync::mpsc::channel();
    g.rx = Some(rx);
    std::thread::spawn(move || {
        let _ = tx.send(ask(&base));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list the server sends is shown, one it does not send is the shipped one, and a list that is not
    /// right is as good as not sent. Another server's lists go when the server changes.
    #[test]
    fn a_servers_own_list_stands_in_for_the_shipped_one() {
        let mut state = GuiState::default();
        state.governance.donate_giving = crate::gui::load_donate_giving(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        let shipped = state.governance.donate_giving.steps.clone();
        assert!(!shipped.is_empty() && !state.governance.donate_giving.wishes.is_empty() && !state.governance.donate_giving.servers.is_empty());
        state.governance.giving.take(&serde_json::json!({ "steps": null, "wishes": [{ "id": "bikes", "name": "Ten bicycles", "kind": "need" }] }));
        assert_eq!(wishes(&state).iter().map(|w| w.name.as_str()).collect::<Vec<_>>(), ["Ten bicycles"]);
        assert_eq!(steps(&state), shipped);
        state.governance.giving.take(&serde_json::json!({ "steps": null, "wishes": [{ "id": "x", "name": "X", "kind": "need", "link": "javascript:alert(1)" }] }));
        assert_eq!(wishes(&state), state.governance.donate_giving.wishes, "a link that is no web address is not shown");
        state.governance.giving.take(&serde_json::json!({ "wishes": [] }));
        assert!(wishes(&state).is_empty(), "an owner may want nothing");
        state.servers.server_url = "https://elsewhere.example".into();
        poll(&mut state, &egui::Context::default());
        assert_eq!(wishes(&state), state.governance.donate_giving.wishes);
    }
}
