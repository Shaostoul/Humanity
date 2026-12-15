//! The one writer of config.json (docs/design/base-service.md, rung 1 piece 1b, 2026-12-15).
//!
//! WHY. Two programs that each write the whole settings file undo each other's changes: the game
//! saving its field of view would put back the mute a tool window had just set. So while the base
//! service runs, it alone writes config.json. Every program hands it only what it changed, as a merge
//! patch (RFC 7396; config.rs, the settings store): the game over the pipe (`ToBase::Settings`), the
//! base service's own tool windows in this process (`InProcess`, routed by
//! `config::route_settings_saves`).
//!
//! HOW. One thread takes the changes in the order they come and, for each, reads config.json as it is
//! on disk, applies the patch and writes the file whole (`config::write_settings_patch`): a change
//! made since by anyone, a person's Notepad edit included, stays. Then it passes the change on to every
//! program and window that did not make it (`pass_on`: the game's line, and the event loop for the tool
//! windows), which take it (`config::take_settings`). A program waiting for its change (`wait`, the
//! store's `save_settings`) is answered once the file holds it.
//!
//! No reuse to switch off (CLAUDE.md's reuse rule): nothing is kept between changes, and the file is
//! read fresh for each.

use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use crate::config::{SettingsPatch, SettingsWriter};

/// How long a program waiting for its change to be written waits before it gives up and writes the
/// file itself (a hung disk; the writer has never been that slow).
const WRITE_WAIT: Duration = Duration::from_secs(10);

/// Who a change came from, so it is passed on to everyone else and not back to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MadeBy {
    /// One of this base service's tool windows (its `SettingsKnown::origin`).
    Window(u64),
    /// A program over the pipe (the game): its process (0 where the system does not say).
    Program(u32),
}

enum Msg {
    /// A change, and where to say it was written (None: nobody waits).
    Change { patch: serde_json::Value, from: MadeBy, done: Option<mpsc::Sender<Result<(), String>>> },
    /// Answer once every change before this one is written.
    Flush(mpsc::Sender<()>),
}

/// The writer's handle: hands changes to its thread, in order.
pub struct Writer {
    tx: Mutex<mpsc::Sender<Msg>>,
}

impl Writer {
    /// Start the writer's thread. `write` applies a change to config.json (`config::write_settings_patch`);
    /// `pass_on` gives a written change to every program and window but the one it came from.
    pub fn start(write: impl Fn(&serde_json::Value) -> Result<(), String> + Send + 'static, pass_on: impl Fn(MadeBy, &serde_json::Value) + Send + 'static) -> std::io::Result<Arc<Writer>> {
        let (tx, rx) = mpsc::channel::<Msg>();
        std::thread::Builder::new().name("base-settings".into()).spawn(move || {
            // Sleeps in recv until a change comes; ends when the last handle is gone.
            for msg in rx {
                match msg {
                    Msg::Change { patch, from, done } => {
                        let result = write(&patch);
                        let keys = keys_of(&patch);
                        match &result {
                            Ok(()) => log::info!("[Base] settings: wrote a change from {} ({keys})", who(from)),
                            Err(e) => log::warn!("[Base] settings: a change from {} ({keys}) was not written: {e}", who(from)),
                        }
                        if let Some(done) = done {
                            let _ = done.send(result.clone());
                        }
                        if result.is_ok() {
                            pass_on(from, &patch);
                        }
                    }
                    Msg::Flush(done) => {
                        let _ = done.send(());
                    }
                }
            }
        })?;
        Ok(Arc::new(Writer { tx: Mutex::new(tx) }))
    }

    /// Hand over a change from `from`; with `wait`, return once config.json holds it.
    pub fn submit(&self, patch: serde_json::Value, from: MadeBy, wait: bool) -> Result<(), String> {
        let (done, answer) = if wait {
            let (tx, rx) = mpsc::channel();
            (Some(tx), Some(rx))
        } else {
            (None, None)
        };
        self.tx.lock().unwrap_or_else(|e| e.into_inner()).send(Msg::Change { patch, from, done }).map_err(|_| "the settings writer has stopped".to_string())?;
        match answer {
            None => Ok(()),
            Some(rx) => rx.recv_timeout(WRITE_WAIT).map_err(|_| format!("the settings were not written within {} s", WRITE_WAIT.as_secs()))?,
        }
    }

    /// Wait until every change handed over before this is written.
    pub fn flush(&self) {
        let (tx, rx) = mpsc::channel();
        if self.tx.lock().unwrap_or_else(|e| e.into_inner()).send(Msg::Flush(tx)).is_ok() {
            let _ = rx.recv_timeout(WRITE_WAIT);
        }
    }
}

/// The base service's own tool windows' settings saves, routed to the writer in this process.
pub struct InProcess(pub Arc<Writer>);

impl SettingsWriter for InProcess {
    fn write(&self, change: SettingsPatch, wait: bool) -> Result<(), String> {
        self.0.submit(change.patch, MadeBy::Window(change.origin), wait)
    }

    fn flush(&self) {
        self.0.flush();
    }
}

/// The top-level settings a patch names, for the log ("fov, notifications").
fn keys_of(patch: &serde_json::Value) -> String {
    match patch.as_object() {
        Some(o) => o.keys().map(String::as_str).collect::<Vec<_>>().join(", "),
        None => "the whole file".to_string(),
    }
}

fn who(from: MadeBy) -> String {
    match from {
        MadeBy::Window(_) => "a tool window".to_string(),
        MadeBy::Program(pid) => format!("process {pid}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// IN ORDER, ON THE FILE AS IT IS, PASSED ON TO THE OTHERS: two programs' changes land one after
    /// the other on a file a third party changed meanwhile, none undoing another, and each change is
    /// passed on naming who made it (so it is not sent back to them). A waiting change is answered
    /// once written; a flush waits for every change before it.
    #[test]
    fn changes_land_in_order_on_the_file_as_it_is_and_are_passed_on() {
        let dir = humanity_core::test_temp::dir("base-settings-writer");
        let path = dir.join("config.json");
        std::fs::write(&path, r#"{"fov": 90, "theme": "dark", "volume": 0.5}"#).unwrap();
        let passed: Arc<Mutex<Vec<(MadeBy, serde_json::Value)>>> = Arc::default();
        let p = path.clone();
        let seen = passed.clone();
        let writer = Writer::start(move |patch| crate::config::write_settings_patch_at(&p, patch), move |from, patch| seen.lock().unwrap().push((from, patch.clone()))).unwrap();

        // The game changes the field of view and waits; a person edits the file meanwhile; a tool
        // window changes the volume without waiting.
        writer.submit(json!({"fov": 75}), MadeBy::Program(42), true).unwrap();
        let mut file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        file["theme"] = json!("light");
        std::fs::write(&path, file.to_string()).unwrap();
        writer.submit(json!({"volume": 0.8}), MadeBy::Window(7), false).unwrap();
        writer.flush();

        let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(file, json!({"fov": 75, "theme": "light", "volume": 0.8}), "a change was lost or undone");
        let passed = passed.lock().unwrap();
        assert_eq!(passed.as_slice(), [(MadeBy::Program(42), json!({"fov": 75})), (MadeBy::Window(7), json!({"volume": 0.8}))], "each change passed on once, naming its maker");
    }

    /// A CHANGE THAT COULD NOT BE WRITTEN is said to the program waiting for it, and passed on to
    /// nobody (the others would take a setting the file does not hold).
    #[test]
    fn a_change_not_written_is_said_and_not_passed_on() {
        let passed: Arc<Mutex<Vec<MadeBy>>> = Arc::default();
        let seen = passed.clone();
        let writer = Writer::start(|_| Err("the disk is full".into()), move |from, _| seen.lock().unwrap().push(from)).unwrap();
        let answer = writer.submit(json!({"fov": 75}), MadeBy::Program(42), true);
        assert_eq!(answer, Err("the disk is full".to_string()));
        writer.flush();
        assert!(passed.lock().unwrap().is_empty(), "a change not written was passed on");
    }
}
