//! A server's books as the app holds them (2026-12-22, docs/design/money-page.md): what the connected
//! server publishes, asked for and checked, and the owner's own copy with the edits not yet published.
//! The pages are src/gui/pages/money.rs (what everyone sees) and
//! src/gui/pages/server_settings/books.rs (the owner's editor); the shape, the limits and the
//! arithmetic are humanity_protocol::server_books. The website's twin is web/shared/server-books.js
//! with web/shared/books-desk.js.
//!
//! READING. `GET /api/server-books` answers the owner's signed object, or null. It is asked when a page
//! that shows it is drawn, off the frame thread, and again after [`ASK_AGAIN`]; talking to another
//! server drops what the last one published. The signature, the limits and every line are checked here
//! before anything is drawn, whatever the server says about them: an answer that does not pass is one
//! plain line on the page, never figures.
//!
//! THE OWNER'S COPY. Edits are kept on this device until the owner publishes, in a file only their
//! recovery phrase opens (sealed_file: `<data folder>/books/<hash>.books`, AES-256-GCM under BLAKE3
//! `derive_key("hum/server-books/v1", seed)`, docs/reference/cryptography.md): what is written down and
//! not published yet is nobody else's to read. After publishing, the copy stays as the version that was
//! published, so an owner of two servers that are not linked opens the second one and finds the newer
//! books waiting there to be published, written once.
//!
//! PUBLISHING signs the whole of the books with the owner's key and posts them to
//! `POST /api/v2/objects`; the server takes them from its owner only, and only when every published line
//! is still there (src/relay/storage/server_books.rs). What is then shown is what the server answers.
//!
//! Test builds never read or write the person's real file (`sync` and `save_if_changed` touch none under
//! a test) and never ask a server (there is no connection in one).

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use humanity_core::sealed_file::{self, Problem as FileProblem};
use humanity_protocol::object::{object_to_json, verified_object_from_json};
use humanity_protocol::server_books::{day_of_ms, onto_published, problem, read, to_sign, Books, Problem};
use serde::{Deserialize, Serialize};

use crate::gui::GuiState;
use crate::net::http::{self, RequestExt};

/// The key-derivation domain of the owner's own copy.
const FILE_KEY_DOMAIN: &str = "hum/server-books/v1";
const BODY_VERSION: u32 = 1;
/// How long an answer stands before the page asks again, and how long to wait after no answer.
const ASK_AGAIN: Duration = Duration::from_secs(300);
const ASK_AFTER_NONE: Duration = Duration::from_secs(30);
/// The most of an answer that is read: the largest books (256 KiB) as base64, with the key and the
/// signature, come to under 400 KB.
const ANSWER_MAX: u64 = 512 * 1024;

/// What the connected server publishes.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Shown {
    /// Not asked yet, or no answer yet.
    #[default]
    Waiting,
    /// It publishes no books: the page shows no Money part.
    Nothing,
    /// The books, checked.
    Here(Published),
    /// It sent something that did not pass this app's checks: one line says so, and no figure is drawn.
    Refused,
}

/// Books whose signature and shape this app checked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Published {
    pub books: Books,
    /// When they were published (Unix milliseconds).
    pub at: u64,
    /// The key that signed them, in hex.
    pub author: String,
}

/// What the owner keeps on this device.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OwnCopy {
    pub books: Books,
    /// The version the edits were made from, or the one that was published (Unix milliseconds).
    #[serde(default)]
    pub at: u64,
    /// It holds something the owner changed and has not published.
    #[serde(default)]
    pub edited: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Record {
    v: u32,
    #[serde(default)]
    copy: Option<OwnCopy>,
}

/// How the last Publish went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Published,
    Failed(String),
}

type Answer = Result<Shown, ()>;

/// All of it, on `GuiState::governance.books`.
#[derive(Default)]
pub struct ServerBooks {
    /// The server `shown` came from (its address without a slash at the end).
    pub server: String,
    pub shown: Shown,
    rx: Option<Receiver<Answer>>,
    asked: Option<Instant>,
    /// The last ask got no answer, so the next one comes sooner.
    unanswered: bool,
    /// Which bars are open on the Money part, and the one to go to.
    pub view: crate::gui::pages::money::View,

    /// The owner's own copy, once read; None while there is none.
    pub own: Option<OwnCopy>,
    /// The identity whose file was read.
    loaded_for: Option<String>,
    last: Option<String>,
    /// The owner's file did not open as it was.
    pub file_problem: Option<FileProblem>,
    /// The last write failed, and why.
    pub not_saved: Option<(String, String)>,

    publishing: Option<Receiver<Result<Published, String>>>,
    pub said: Option<Said>,
}

impl ServerBooks {
    /// The published books, or none.
    pub fn published(&self) -> Option<&Published> {
        match &self.shown {
            Shown::Here(p) => Some(p),
            _ => None,
        }
    }

    /// The books the owner works on: what is published, with what this device adds.
    pub fn working(&self) -> Books {
        let none = Published::default();
        let p = self.published().unwrap_or(&none);
        match &self.own {
            Some(own) if own.edited || own.at > p.at => onto_published(&p.books, &own.books),
            _ => p.books.clone(),
        }
    }

    /// Is there something to publish here?
    pub fn unpublished(&self) -> bool {
        self.working() != self.published().map(|p| p.books.clone()).unwrap_or_default()
    }

    /// Keep `books` as the owner's edits.
    pub fn edit(&mut self, books: Books) {
        let from = self.published().map_or(0, |p| p.at).max(self.own.as_ref().map_or(0, |o| o.at));
        self.own = Some(OwnCopy { books, at: from, edited: true });
        self.said = None;
    }

    /// Let go of every edit: the working copy is what is published again.
    pub fn discard(&mut self) {
        self.own = None;
        self.said = None;
    }

    pub fn is_publishing(&self) -> bool {
        self.publishing.is_some()
    }

    /// Ask again at the next chance.
    pub fn ask_again(&mut self) {
        self.asked = None;
    }

    /// The published books as given, for tests and pictures.
    #[cfg(test)]
    pub fn show_for_test(&mut self, server: &str, books: Books, at: u64) {
        self.server = server.trim_end_matches('/').to_string();
        self.shown = Shown::Here(Published { books, at, author: "ab".repeat(32) });
    }
}

/// What the route's answer holds. `None` for the null of a server that publishes nothing.
pub fn parse_answer(v: &serde_json::Value) -> Shown {
    match v.get("books") {
        None => Shown::Refused,
        Some(serde_json::Value::Null) => Shown::Nothing,
        Some(o) => {
            // The signature first (it covers every field `read` looks at), then the shape and limits.
            let Ok(o) = verified_object_from_json(o) else { return Shown::Refused };
            match read(&o) {
                Ok((books, at)) => Shown::Here(Published { books, at, author: hex::encode(&o.author_public_key) }),
                Err(_) => Shown::Refused,
            }
        }
    }
}

/// Ask `base` for its books. `Err` when there was no answer to read.
fn ask(base: &str) -> Answer {
    let mut answer = match http::get(&format!("{base}/api/server-books")).within(Duration::from_secs(15)).call() {
        Ok(r) => r,
        // A server from before the books publishes none.
        Err(ureq::Error::StatusCode(404)) => return Ok(Shown::Nothing),
        Err(_) => return Err(()),
    };
    match answer.body_mut().with_config().limit(ANSWER_MAX).read_to_string() {
        // More than the largest books, or words that are no answer: nothing of it is shown.
        Err(ureq::Error::BodyExceedsLimit(_)) => Ok(Shown::Refused),
        Err(_) => Err(()),
        Ok(text) => Ok(serde_json::from_str(&text).map(|v| parse_answer(&v)).unwrap_or(Shown::Refused)),
    }
}

/// Take in what has arrived and ask when it is time: called by the pages that show the books.
pub fn poll(state: &mut GuiState, ctx: &egui::Context) {
    let url = state.servers.server_url.trim_end_matches('/').to_string();
    let base = crate::gui::pages::server_settings::admin_api::server_base(state);
    let b = &mut state.governance.books;
    if b.server != url {
        // Another server's money is never shown as this one's.
        b.server = url;
        b.shown = Shown::Waiting;
        b.rx = None;
        b.asked = None;
        b.view = Default::default();
        b.said = None;
    }
    if let Some(rx) = &b.publishing {
        match rx.try_recv() {
            Ok(Ok(p)) => {
                b.publishing = None;
                b.said = Some(Said::Published);
                b.own = Some(OwnCopy { books: p.books.clone(), at: p.at, edited: false });
                b.shown = Shown::Here(p); // the version the server took; what it answers comes next
                b.asked = None;
                b.rx = None;
            }
            Ok(Err(why)) => {
                b.publishing = None;
                b.said = Some(Said::Failed(why));
                // It may have been refused for a newer version from another of the owner's devices.
                b.asked = None;
                b.rx = None;
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(250)),
            Err(TryRecvError::Disconnected) => b.publishing = None,
        }
    }
    if let Some(rx) = &b.rx {
        match rx.try_recv() {
            Ok(Ok(shown)) => {
                b.shown = shown;
                b.unanswered = false;
                b.rx = None;
            }
            Ok(Err(())) | Err(TryRecvError::Disconnected) => {
                b.unanswered = true;
                b.rx = None;
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(250)),
        }
    }
    let Some(base) = base else { return };
    let wait = if b.unanswered { ASK_AFTER_NONE } else { ASK_AGAIN };
    if b.rx.is_none() && b.publishing.is_none() && b.asked.is_none_or(|t| t.elapsed() > wait) {
        let (tx, rx) = std::sync::mpsc::channel();
        b.rx = Some(rx);
        b.asked = Some(Instant::now());
        std::thread::spawn(move || {
            let _ = tx.send(ask(&base));
        });
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Today on this computer's clock and in its zone, as a day number: what "due today" and the date on a
/// new payment mean to the person reading.
pub fn today() -> i64 {
    let (y, m, d) = crate::gui::pages::calendar::today();
    humanity_protocol::calendar::days_from_civil(y as i64, m, d)
}

/// The version `books` would be published as after `last` (Unix milliseconds): now, and always later
/// than the one it follows, so a clock set back does not make it look older.
fn publish_at(last: u64) -> u64 {
    now_ms().max(last + 1)
}

/// Sign the working books with the owner's key and send them. The problem when they cannot be sent.
pub fn publish(state: &mut GuiState) -> Result<(), Problem> {
    let base = crate::gui::pages::server_settings::admin_api::server_base(state);
    let keys = state.identity.identity_keys.clone();
    let b = &mut state.governance.books;
    let books = b.working();
    let at = publish_at(b.published().map_or(0, |p| p.at));
    if let Some(p) = problem(&books, day_of_ms(at)) {
        return Err(p);
    }
    let words = |key: &'static str| Some(Said::Failed(humanity_core::i18n::t(key).to_string()));
    let Some(base) = base else {
        b.said = words("books.connect_first");
        return Ok(());
    };
    let Some(keys) = keys else {
        b.said = words("books.unlock_first");
        return Ok(());
    };
    b.said = None;
    b.own = Some(OwnCopy { books: books.clone(), at: b.own.as_ref().map_or(0, |o| o.at), edited: true });
    let (tx, rx) = std::sync::mpsc::channel();
    b.publishing = Some(rx);
    std::thread::spawn(move || {
        let _ = tx.send(send(&base, &keys, books, at));
    });
    Ok(())
}

/// Sign and post one version; the server's words when it refuses.
fn send(base: &str, keys: &crate::net::keys::IdentityKeys, books: Books, at: u64) -> Result<Published, String> {
    use humanity_core::i18n::{t, tf};
    let o = keys.sign_object(crate::net::keys::Signing::ServerAdmin, to_sign(&books, at)?).map_err(|e| e.to_string())?;
    let sent = http::post(&format!("{base}/api/v2/objects"))
        .header("Content-Type", "application/json")
        .within(Duration::from_secs(30))
        .keep_refusals()
        .send(&object_to_json(&o).to_string());
    match http::refusal(sent) {
        Ok(_) => Ok(Published { books, at, author: hex::encode(&o.author_public_key) }),
        Err(http::Failed::Refused(403, _)) => Err(t("books.not_the_owner").to_string()),
        Err(http::Failed::Refused(code, r)) => {
            let said = http::text(r).ok().and_then(|b| serde_json::from_str::<serde_json::Value>(&b).ok());
            let why = said.and_then(|v| v["error"].as_str().map(str::to_string)).unwrap_or_else(|| code.to_string());
            Err(tf("books.refused", &[("why", &humanity_core::text::prefix(&why, 200))]))
        }
        Err(http::Failed::Unreached(_)) => Err(t("books.no_answer").to_string()),
    }
}

// ── The owner's file ────────────────────────────────────────────────────────────────────────────

fn identity(state: &GuiState) -> Option<(crate::net::keys::IdentityKeys, String)> {
    let keys = state.identity.identity_keys.clone()?;
    let key = state.profile.profile_public_key.trim();
    (!key.is_empty()).then(|| (keys, key.to_lowercase()))
}

/// The folder the files live in (beside config.json, so a portable install keeps its own).
fn dir() -> PathBuf {
    crate::config::AppConfig::config_path().with_file_name("books")
}

fn path_in(dir: &Path, identity_hex: &str) -> PathBuf {
    sealed_file::path_in(dir, "books", identity_hex, "books")
}

fn record_text(copy: &Option<OwnCopy>) -> String {
    serde_json::to_string(&Record { v: BODY_VERSION, copy: copy.clone() }).unwrap_or_default()
}

/// Read this identity's file in `dir`, once per identity.
pub(crate) fn sync_at(state: &mut GuiState, dir: &Path) {
    let Some((keys, me)) = identity(state) else { return };
    let b = &mut state.governance.books;
    if b.loaded_for.as_deref() == Some(me.as_str()) {
        return;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    let (own, problem) = match sealed_file::read_json::<Record>(&path_in(dir, &me), &key, |r| r.v == BODY_VERSION, "books") {
        Ok(Some(r)) => (r.copy, None),
        Ok(None) => (None, None),
        Err(p) => (None, Some(p)),
    };
    b.last = Some(record_text(&own));
    b.own = own;
    b.file_problem = problem;
    b.not_saved = None;
    b.loaded_for = Some(me);
}

/// Write the owner's copy to their file in `dir` when it changed. True when it was written.
pub(crate) fn save_if_changed_at(state: &mut GuiState, dir: &Path) -> bool {
    let Some((keys, me)) = identity(state) else { return false };
    let b = &mut state.governance.books;
    if b.loaded_for.as_deref() != Some(me.as_str()) || b.file_problem.as_ref().is_some_and(FileProblem::blocks_saving) {
        return false;
    }
    let text = record_text(&b.own);
    if b.last.as_deref() == Some(text.as_str()) || b.not_saved.as_ref().is_some_and(|(t, _)| *t == text) {
        return false;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    match sealed_file::write(&path_in(dir, &me), &key, text.as_bytes()) {
        Ok(_) => {
            b.last = Some(text);
            b.not_saved = None;
            true
        }
        Err(e) => {
            log::warn!("[books] the server's books were not saved on this device: {e}");
            b.not_saved = Some((text, e));
            false
        }
    }
}

/// Read the owner's file before the editor draws. Nothing under a test.
pub fn sync(state: &mut GuiState) {
    if !cfg!(test) {
        sync_at(state, &dir());
    }
}

/// Write the owner's file after the editor drew. Never under a test.
pub fn save_if_changed(state: &mut GuiState) {
    if !cfg!(test) {
        save_if_changed_at(state, &dir());
    }
}

#[cfg(test)]
#[path = "server_books_tests.rs"]
mod tests;
