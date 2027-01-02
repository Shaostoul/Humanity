//! The name box of the app's first run (2027-01-01, docs/design/first-hour-2027-01.md, point 2): what
//! the name itself, or somebody on the server who goes by it, has against it, said under the box while
//! the person is still there. Until then the app took any name, and somebody new whose name was taken
//! found themselves in the chat without one, told by one line there. The website's twin is the welcome
//! step (web/pages/start-app.js); both ask `GET /api/names/<name>` (relay/handlers/names.rs).

use std::sync::mpsc::{Receiver, TryRecvError};

use humanity_core::i18n::{t, tf};
use humanity_protocol::names;
use serde_json::Value;

use super::{answer, GuiState};
use crate::gui::pages::chat::norm_server_url;

/// How long the box rests before the server is asked, in seconds: not at every letter.
const REST_S: f64 = 0.6;

/// The question about the name in the box, and the server's answer.
#[derive(Default)]
pub struct Asking {
    name: String,
    typed_at: f64,
    rx: Option<Receiver<Option<Value>>>,
    /// The answer, None when there came none.
    said: Option<Option<Value>>,
    /// The account was brought here with its words: its servers know its name, whatever stands in the box.
    brought: bool,
}

/// What there is to say about the name in the box.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Word {
    /// Nothing against it, or nobody to ask.
    Fine,
    Asking,
    /// To be known, and no reason to wait: the server takes nobody new for now, or how the name will be written.
    Note(String),
    /// Choose another before going on.
    No(String),
}

/// The account on this device was brought here with its recovery phrase.
pub(crate) fn brought(gs: &mut GuiState) {
    gs.profile.own_profile.name.asking.brought = true;
}

/// What to say about the name in the box, at `now` seconds; asks the server the app will sign in to
/// once the box has rested.
pub(crate) fn word(gs: &mut GuiState, now: f64) -> Word {
    let name = names::tidy(&gs.profile.user_name);
    if name.is_empty() || gs.profile.own_profile.name.asking.brought {
        return Word::Fine;
    }
    if let Err(no) = names::check(&name) {
        return Word::No(answer(None, None, true, Some(no.word()), None).text().to_string());
    }
    let fine = if name == gs.profile.user_name.trim() { Word::Fine } else { Word::Note(tf("names.will_be", &[("name", &name)])) };
    let Some(server) = gs.dial_address().map(norm_server_url) else { return fine };
    let asking = &mut gs.profile.own_profile.name.asking;
    if asking.name != name {
        *asking = Asking { name: name.clone(), typed_at: now, ..Default::default() };
    }
    if asking.said.is_none() && asking.rx.is_none() {
        if now - asking.typed_at < REST_S {
            return Word::Asking;
        }
        asking.rx = Some(ask(&server, &name));
    }
    if let Some(rx) = &asking.rx {
        match rx.try_recv() {
            Ok(said) => asking.said = Some(said),
            Err(TryRecvError::Empty) => return Word::Asking,
            Err(TryRecvError::Disconnected) => asking.said = Some(None),
        }
        asking.rx = None;
    }
    let said = asking.said.clone().flatten().unwrap_or_default();
    let close_to = said["close_to"].as_str().unwrap_or_default();
    match said["refused"].as_str() {
        None => fine,
        Some("locked") => Word::Note(t("names.refused.locked").to_string()),
        Some("alike") => Word::No(tf("names.new_alike", &[("name", &name), ("other", &close_to)])),
        Some("taken") => Word::No(tf("names.new_taken", &[("name", &name)])),
        why => Word::No(answer(None, None, true, why, None).text().to_string()),
    }
}

/// Test-only, for a picture: the server has answered `said` about the name in the box.
#[cfg(test)]
pub(crate) fn answered(gs: &mut GuiState, said: Value) {
    let name = names::tidy(&gs.profile.user_name);
    gs.profile.own_profile.name.asking = Asking { name, said: Some(Some(said)), ..Default::default() };
}

/// Ask `server` about `name`, on a thread of its own. A test answers by itself.
fn ask(server: &str, name: &str) -> Receiver<Option<Value>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut url = format!("{}/api/names/", server.trim_end_matches('/'));
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-_".contains(&b) { url.push(b as char) } else { url.push_str(&format!("%{b:02X}")) }
    }
    #[cfg(test)]
    let _ = tx.send(tests::ANSWER.with(|a| (a.borrow().0)(&url)));
    #[cfg(not(test))]
    std::thread::spawn(move || {
        use crate::net::http::{get, RequestExt as _};
        // Without an answer in four seconds the setup goes on, and the sign-in says it later.
        let body = get(&url).within(std::time::Duration::from_secs(4)).call().ok().and_then(|r| r.into_body().read_to_string().ok());
        let _ = tx.send(body.and_then(|b| serde_json::from_str(&b).ok()));
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    pub(super) struct Answer(pub(super) Box<dyn Fn(&str) -> Option<Value>>);
    thread_local! {
        /// Test-only: what a server answers on this thread; nothing, as with nobody there.
        pub(super) static ANSWER: std::cell::RefCell<Answer> = std::cell::RefCell::new(Answer(Box::new(|_| None)));
    }

    fn typing(name: &str) -> GuiState {
        let mut gs = GuiState::default();
        gs.servers.server_url = "https://one.invalid".into();
        gs.profile.user_name = name.into();
        gs
    }

    /// The word once the box has rested.
    fn rested(gs: &mut GuiState) -> Word {
        word(gs, 10.0);
        word(gs, 11.0)
    }

    /// A NAME SOMEBODY ELSE HAS IS SAID UNDER THE BOX, before the setup is finished; a changed one is
    /// asked about anew; the server is asked once, and only after the box has rested. An account
    /// brought here with its words is never told its own name is taken, and no server, or one that
    /// gives no answer, holds nobody up.
    ///
    /// Seen red 2027-01-01 with the answer not looked at: `Fine` where "Somebody on this server is
    /// already called Maria-Lopez" is wanted.
    #[test]
    fn a_taken_name_is_said_under_the_box() {
        let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let seen = asked.clone();
        ANSWER.with(|a| {
            a.borrow_mut().0 = Box::new(move |url| {
                seen.borrow_mut().push(url.to_string());
                Some(match url.rsplit('/').next().unwrap() {
                    "Maria-Lopez" => json!({ "name": "Maria-Lopez", "refused": "taken", "close_to": null }),
                    "Mar%C3%ADa-Lopez" => json!({ "name": "María-Lopez", "refused": "alike", "close_to": "Maria-Lopez" }),
                    "Late" => json!({ "name": "Late", "refused": "locked", "close_to": null }),
                    _ => json!({ "name": "Maria-9", "refused": null, "close_to": null }),
                })
            })
        });
        let mut gs = typing("Maria Lopez");
        assert_eq!(word(&mut gs, 10.0), Word::Asking, "the box is still being typed in");
        assert!(asked.borrow().is_empty(), "not asked at every letter");
        let taken = Word::No(tf("names.new_taken", &[("name", &"Maria-Lopez")]));
        assert_eq!(word(&mut gs, 11.0), taken);
        assert_eq!(word(&mut gs, 20.0), taken, "it stays");
        assert_eq!(*asked.borrow(), ["https://one.invalid/api/names/Maria-Lopez"], "asked once");
        gs.profile.user_name = "Maria 9".into();
        assert_eq!(rested(&mut gs), Word::Note(tf("names.will_be", &[("name", &"Maria-9")])), "another name is asked about anew, and said as it will be written");
        gs.profile.user_name = "María Lopez".into();
        assert_eq!(rested(&mut gs), Word::No(tf("names.new_alike", &[("name", &"María-Lopez"), ("other", &"Maria-Lopez")])));
        gs.profile.user_name = "Late".into();
        assert!(matches!(rested(&mut gs), Word::Note(_)), "a closed server is said and holds nobody up");
        let before = asked.borrow().len();
        gs.profile.user_name = "What?".into();
        assert!(matches!(word(&mut gs, 30.0), Word::No(_)), "what the name itself can say is said at once");
        gs.profile.user_name = "Maria Lopez".into();
        brought(&mut gs);
        assert_eq!(rested(&mut gs), Word::Fine, "her own name, on her new device");
        assert_eq!(asked.borrow().len(), before, "neither was asked about");

        let mut nobody = typing("Ada");
        nobody.servers.server_url.clear();
        assert_eq!(word(&mut nobody, 0.0), Word::Fine, "no server to ask");
        ANSWER.with(|a| a.borrow_mut().0 = Box::new(|_| None));
        assert_eq!(rested(&mut typing("Maria-Lopez")), Word::Fine, "no answer");
    }
}
