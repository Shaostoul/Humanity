//! Why the game stopped unexpectedly, read from its own log: for the crash window (gui/pages/crash.rs), and for the text a person may
//! send or copy from it (docs/design/crash-window.md; the operator, 2026-12-30: "Can we do like a warning popup for when things crash and why
//! including a submit feedback button and copy for pasting button").
//!
//! THE LOG IS THE RECORD. A panic writes what it said there (log_files.rs), a graphics card that stopped answering is named there
//! (renderer/surface.rs), and so are the driver's errors, which are all there is when neither had the chance. Nothing else is written for this, so
//! nothing can disagree with the log. The words for each reason are data/crash_reasons.ron; what fits none of them is said to be unknown.
//!
//! WHAT LEAVES IN THE TEXT holds no names, addresses or keys: warnings and errors go through the log's own cleaner (send_log/scrub.rs),
//! servers and the person's own names are taken out as well, and of every other line only when and where it was written stays, for an
//! ordinary line may hold anything (the game's messages from a server among them).

use crate::gui::pages::send_log::scrub::scrub;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const REL: &str = "crash_reasons.ron";
/// The exit code of a game that saved and closed because the graphics card stopped answering (lib.rs).
pub const CARD_LOST: i32 = 103;
/// The last line of a game that ended as it should (lib.rs `run_on`).
pub(crate) const CLEAN: &str = "===== HumanityOS clean shutdown =====";
const PANIC: &str = "========== PANIC (";
/// So many of the log's last lines are looked at, and go along.
const LINES: usize = 40;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    why: String,
    todo: String,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reason {
    #[serde(default)]
    any: Vec<String>,
    #[serde(default)]
    codes: Vec<i32>,
    #[serde(default)]
    names_a_file: bool,
    why: String,
    todo: String,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reasons {
    quiet_codes: Vec<i32>,
    reasons: Vec<Reason>,
    ours: Words,
    unknown: Words,
}

impl Reasons {
    pub(crate) fn read(data_dir: &Path) -> Result<Reasons, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, REL, |text| ron::from_str(text).map_err(|e| e.to_string()))
    }
}

/// How a run that is over ended, as far as is known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    /// With this exit code; None: ended by the system, which gives none.
    Code(Option<i32>),
    /// Nobody saw it end: the log alone tells.
    Unseen,
}

/// A game that stopped unexpectedly.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Crash {
    /// When, as the log has it (UTC).
    pub at: String,
    /// When the game was last saved, the same way.
    pub saved_at: Option<String>,
    words: Words,
    /// The file the words name, if they do.
    file: Option<String>,
    /// The game's window was the one in use.
    pub in_front: bool,
    /// What goes with a report: the facts and the log's last lines, cleaned.
    pub text: String,
}

/// What a panic wrote: what it said, and where in the code.
struct Panic<'a> {
    said: String,
    place: String,
    in_front: bool,
    /// Where it begins in the log.
    from: usize,
    log: &'a str,
}

impl Crash {
    /// Why, in a sentence or two.
    pub fn why(&self) -> String {
        self.worded(&self.words.why)
    }

    /// What to do about it.
    pub fn todo(&self) -> String {
        self.worded(&self.words.todo)
    }

    fn worded(&self, key: &str) -> String {
        humanity_core::i18n::t_dyn(&format!("crash.{key}")).replace("{{file}}", self.file.as_deref().unwrap_or(""))
    }

    /// What the run whose whole log is `log` stopped of, and None when it ended as anybody would expect. `mine`: the person's own names,
    /// which stay out of the text.
    pub(crate) fn of(log: &str, end: End, reasons: &Reasons, mine: &[String]) -> Option<Crash> {
        // A panic of another thread long ago is no reason for this end: one within the last lines is.
        let panic = last_panic(log).filter(|p| p.log[p.from..].lines().filter(|l| stamp(l).is_some()).count() < LINES);
        let lost = log.lines().rev().take(LINES * 4).any(|l| l.contains("The GPU was lost ("));
        match end {
            End::Code(Some(0)) => return None,
            End::Code(Some(code)) if reasons.quiet_codes.contains(&code) && panic.is_none() => return None,
            End::Code(_) => {}
            // A log that just ends is a power cut, or a program somebody closed.
            End::Unseen if lost => {}
            End::Unseen if log.contains(CLEAN) || panic.is_none() => return None,
            End::Unseen => {}
        }
        let lines: Vec<&str> = log.lines().filter(|l| stamp(l).is_some()).collect();
        let last = &lines[lines.len().saturating_sub(LINES)..];
        let errors = last.iter().filter(|l| level(l) == "ERROR").copied();
        // One that the lost card brought with it was caught (engine/frame_ui_paint.rs).
        let panic = panic.filter(|_| !lost);
        let said: Vec<&str> = panic.iter().map(|p| p.said.as_str()).chain(errors).collect();
        let code = match end {
            End::Code(code) => code,
            End::Unseen => None,
        };
        let mut file = None;
        let reason = reasons.reasons.iter().find(|r| {
            let named = if r.names_a_file { panic.as_ref().and_then(|p| data_file(&p.said)) } else { None };
            let fits = named.is_some() || code.is_some_and(|c| r.codes.contains(&c)) || r.any.iter().any(|any| said.iter().any(|s| s.contains(any.as_str())));
            file = named.filter(|_| fits);
            fits
        });
        let words = match reason {
            Some(r) => Words { why: r.why.clone(), todo: r.todo.clone() },
            None if panic.is_some() => reasons.ours.clone(),
            None => reasons.unknown.clone(),
        };
        let mut crash = Crash {
            at: lines.last().and_then(|l| stamp(l)).unwrap_or_default().to_string(),
            saved_at: lines.iter().rev().find(|l| l.contains("World saved to ")).and_then(|l| stamp(l)).map(str::to_string),
            words,
            file,
            in_front: panic.as_ref().is_some_and(|p| p.in_front) || last.iter().any(|l| l.contains("The GPU was lost (") && l.contains(IN_FRONT)),
            text: String::new(),
        };
        crash.text = crash.report(log, last, panic.as_ref(), code, mine);
        Some(crash)
    }

    fn report(&self, log: &str, last: &[&str], panic: Option<&Panic>, code: Option<i32>, mine: &[String]) -> String {
        let after = |mark: &str| log.lines().find_map(|l| l.split_once(mark)).map(|(_, rest)| rest.trim().to_string());
        let version = after("HumanityOS v").and_then(|v| v.split_whitespace().next().map(str::to_string));
        let known: Vec<String> = version.map(|v| format!("HumanityOS {v}")).into_iter().chain(after(" os: ")).collect();
        let mut out = vec![known.join(", ")];
        out.push(format!("Stopped: {} UTC", self.at.split('.').next().unwrap_or_default().replace('T', " ")));
        out.push(format!("Why: {}", self.why()));
        if let Some(p) = panic {
            out.push(format!("It said: {}", p.said));
            out.push(format!("Where: {}", p.place));
        }
        out.push(match code {
            Some(c) => format!("Exit code: {c} (0x{c:08X})"),
            None => "Exit code: none".to_string(),
        });
        if let Some(card) = after("[Gpu] the pages draw on ") {
            out.push(format!("Graphics: {}", card.split(';').next().unwrap_or_default()));
        }
        out.push("The log's last lines:".to_string());
        out.extend(last.iter().map(|l| if matches!(level(l), "ERROR" | "WARN") { l.to_string() } else { where_from(l) }));
        clean(&out.join("\n"), mine)
    }
}

/// `text` with everything taken out that names a person, a server or a key.
pub(crate) fn clean(text: &str, mine: &[String]) -> String {
    use regex::{NoExpand, Regex, RegexBuilder};
    use std::sync::LazyLock;
    static SERVER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\b(?:wss?|https?)://[^\s"')>]+"#).expect("a pattern"));
    let mut text = SERVER.replace_all(&scrub(text), NoExpand("(server)")).into_owned();
    for name in mine.iter().map(|n| n.trim()).filter(|n| n.chars().count() > 1) {
        if let Ok(it) = RegexBuilder::new(&regex::escape(name)).case_insensitive(true).build() {
            text = it.replace_all(&text, NoExpand("(you)")).into_owned();
        }
    }
    text
}

/// When log line `l` was written; None: it is no line of the log's own (a panic's words, a backtrace).
fn stamp(l: &str) -> Option<&str> {
    let rest = l.strip_prefix('[')?;
    let at = rest.split(' ').next()?;
    (at.len() > 19 && at.as_bytes()[4] == b'-' && at.ends_with('Z')).then_some(at)
}

/// `[time LEVEL where] words`.
fn level(l: &str) -> &str {
    l.split_whitespace().nth(1).unwrap_or("")
}

/// An ordinary line without its words: when, and which part of the program wrote it.
fn where_from(l: &str) -> String {
    l.split_once("] ").map_or(String::new(), |(head, _)| format!("{head}]"))
}

fn last_panic(log: &str) -> Option<Panic<'_>> {
    let from = log.rfind(PANIC)?;
    let body = &log[from..];
    let body = body.split("--- backtrace ---").next().unwrap_or(body);
    let mut lines = body.lines().skip(1);
    let place = lines.next()?.trim_start_matches("panicked at ").trim_end_matches(':');
    let (front, said): (Vec<&str>, Vec<&str>) = lines.partition(|l| l.trim() == IN_FRONT);
    Some(Panic { said: said.join(" ").trim().to_string(), place: in_the_code(place), in_front: !front.is_empty(), from, log })
}

/// What the log says when the game's window was the one in use as it stopped.
pub(crate) const IN_FRONT: &str = "(the game was in front)";

static FRONT: AtomicBool = AtomicBool::new(false);

/// The game's window came to the front, or went from it.
pub(crate) fn in_front(now: bool) {
    FRONT.store(now, Ordering::Relaxed);
}

/// For the panic hook (log_files.rs), which can ask the game nothing.
pub(crate) fn front_line() -> String {
    if FRONT.load(Ordering::Relaxed) { format!("{IN_FRONT}\n") } else { String::new() }
}

/// The code a game ends with that saved and closed but did not end well: the graphics card stopped answering.
pub fn end_code() -> Option<i32> {
    crate::renderer::surface::gpu_lost().map(|_| CARD_LOST)
}

/// The rigs' `{"stop_badly":"panic"}`, `"card"` or an exit code: stop the way a real fault would, so that what follows can be looked at.
pub(crate) fn stop_badly(how: &str) {
    log::warn!("A rig asked for a bad end: {how}");
    match how {
        "panic" => panic!("a mistake made up by a rig"),
        "card" => crate::renderer::surface::pretend_lost(),
        code => match code.parse() {
            Ok(code) => std::process::exit(code),
            Err(_) => log::error!("stop_badly takes panic, card or an exit code"),
        },
    }
}

/// A place in the code without the folders of whoever built it: `egui-wgpu-0.38.0/src/renderer.rs:1095:17`.
fn in_the_code(place: &str) -> String {
    let place = place.replace('\\', "/");
    let of_a_crate = place.split_once("/registry/src/").and_then(|(_, rest)| rest.split_once('/')).map(|(_, rest)| rest.to_string());
    of_a_crate.unwrap_or(place)
}

/// The file of the app's own data that `said` names.
fn data_file(said: &str) -> Option<String> {
    let word = said.split(|c: char| c.is_whitespace() || "\"'`(),;".contains(c)).map(|w| w.trim_end_matches([':', '.'])).find(|w| {
        let ending = w.rsplit_once('.').map(|(_, e)| e);
        w.len() > 5 && matches!(ending, Some("ron" | "json" | "csv" | "toml" | "wgsl" | "glb" | "db" | "png" | "webp" | "ktx2"))
    })?;
    let word = word.replace('\\', "/");
    Some(word.rsplit_once("/data/").map_or_else(|| word.rsplit('/').next().unwrap_or(&word).to_string(), |(_, rest)| rest.to_string()))
}

#[cfg(test)]
#[path = "crash_tests.rs"]
mod tests;
