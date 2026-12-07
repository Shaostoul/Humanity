//! The updater's side of holding back a bad release (2026-11-28; the statement and its check are
//! humanity_protocol::release_hold; docs/design/platforms.md rung A2, "Holding back a bad release";
//! docs/ai/release.md, "When a bad release ships").
//!
//! READING: when the release list shows a release carrying `release-hold.json` and its signature
//! ([`listed`]), the updater fetches and checks them on a thread ([`fetch`]); until they answer, that
//! release is neither offered nor downloaded nor installed by itself (one whose hold cannot be read
//! stays waiting and is read again at the next check). The list's holds are read once an hour in every
//! step of the updater, and every release's hold is read AGAIN at its fixed address right before each
//! download, hand-off to Android and swap of the desktop's exe ([`gate`], 2026-11-29, the critic: a hold
//! published after a download used to go unseen until after the install). Holds are kept for every
//! release, older ones included, so the desktop's version picker never installs a held one (the
//! critic again: they were forgotten once the app moved past them). A statement that checks out is REMEMBERED
//! ([`remember`], kept with the settings, config.json `update_holds`): a later read of the list
//! without the file un-holds nothing, so a mirror cannot drop a hold the phone has seen; only a newer
//! signed statement about the same release (a later `issued_at`, the lift for a release held by
//! mistake) changes it. A file that does not check out holds nothing (nobody without the release keys
//! can hold back a good release) and is logged.
//!
//! OBEYING: a held release is passed over as though it were not published (the newest release not
//! held is offered instead, the fix once it is out); a held version already downloaded and waiting is
//! deleted, never installed, by itself or asked; a download of it under way is thrown away when it
//! ends; and the line says plainly that the version was held back, with the reason when one was given
//! (`app_update.held`).
//!
//! SETTING ONE: Settings > Updates, on the computer that holds the release key (the form below,
//! src/gui/pages/settings/release_hold.rs), or `just hold-release` underneath.

use humanity_protocol::release_hold::{ReleaseHold, HOLD_NAME, HOLD_SIG_NAME};

use super::{find_asset_url, ReleaseInfo};

/// The holds the release list shows: (version without `v`, the statement's address, its signature's)
/// for every release carrying both files.
pub fn listed(releases: &[ReleaseInfo]) -> Vec<(String, String, String)> {
    releases
        .iter()
        .filter_map(|r| {
            let hold = find_asset_url(&r.assets, HOLD_NAME)?;
            let sig = find_asset_url(&r.assets, HOLD_SIG_NAME)?;
            Some((r.tag_name.trim_start_matches('v').to_string(), hold, sig))
        })
        .collect()
}

/// What reading one release's hold came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read {
    /// A statement the release keys signed, about this release.
    Checked(ReleaseHold),
    /// A file that does not check out (another key, changed after signing, not a hold, about another
    /// release): it holds nothing.
    Invalid(String),
    /// It could not be fetched just now: the release keeps waiting, and it is read again later.
    Unreachable(String),
    /// The release carries no hold (its address answered 404): nothing holds it.
    NoHold,
}

/// What a gate makes of a fresh read ([`gate`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gate {
    /// No hold holds the release: go on.
    Go,
    /// Held back: stop, and remember the statement.
    Held(ReleaseHold),
    /// The hold could not be read: do not go on now; try again later.
    Wait(String),
}

/// THE GATE (2026-11-29, the critic's first finding on this branch): a hold read only when a release
/// list arrived let a phone that had downloaded a release at 10:00 install it by itself at 10:30
/// although it was held at 10:10 (the list is read hourly, and only while nothing is offered or
/// waiting), and let a desktop left at an offer for days swap a held exe in. So the release's hold is
/// read AGAIN, at its fixed address on the release ([`read_release`]), immediately before every
/// download, every hand-off to Android and every swap of the desktop's exe, on the thread that does
/// it. A statement that checks out and holds it stops the step; a release without one (or with one
/// that does not check out, which holds nothing) goes on; a hold that cannot be read stops the step
/// for now, and it is tried again later.
pub fn gate(read: &Read) -> Gate {
    match read {
        Read::Checked(h) if h.held => Gate::Held(h.clone()),
        Read::Checked(_) | Read::NoHold => Gate::Go,
        Read::Invalid(why) => {
            log::warn!("Updater: a release carries a hold that does not check out, so it holds nothing: {why}");
            Gate::Go
        }
        Read::Unreachable(why) => Gate::Wait(why.clone()),
    }
}

/// Where a release's files are on GitHub, by its tag: the hold is read there directly (not through
/// the release list, which a stale or filtered list could leave it out of).
const RELEASE_FILES: &str = "https://github.com/Shaostoul/Humanity/releases/download";

/// Read the hold of the release `tag` at its fixed address ([`RELEASE_FILES`]), for the gate. A 404
/// is no hold ([`Read::NoHold`]).
pub fn read_release(tag: &str) -> Read {
    let tag = format!("v{}", tag.trim_start_matches('v'));
    let get = |name: &str| -> Result<Option<Vec<u8>>, String> {
        let url = format!("{RELEASE_FILES}/{tag}/{name}");
        match super::fetch::agent().get(&url).header("User-Agent", "HumanityOS-Updater").call() {
            Ok(r) => {
                let mut buf = Vec::new();
                std::io::Read::read_to_end(&mut std::io::Read::take(r.into_body().into_reader(), 64 * 1024), &mut buf).map_err(|e| format!("{url}: {e}"))?;
                Ok(Some(buf))
            }
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(e) => Err(format!("{url}: {e}")),
        }
    };
    match (get(HOLD_NAME), get(HOLD_SIG_NAME)) {
        (Ok(None), _) => Read::NoHold,
        (Ok(Some(hold)), Ok(Some(sig))) => judge(&tag, humanity_protocol::release_hold::check_release_hold(&hold, &sig)),
        (Ok(Some(_)), Ok(None)) => Read::Invalid(format!("{tag} carries a hold without its signature")),
        (Err(e), _) | (_, Err(e)) => Read::Unreachable(e),
    }
}

/// Fetch and check each listed hold (on a thread: a few kilobytes each, and normally there are none).
pub fn fetch(listed: Vec<(String, String, String)>) -> Vec<(String, Read)> {
    listed
        .into_iter()
        .map(|(version, hold_url, sig_url)| {
            let read = match (super::http_get_bytes(&hold_url), super::http_get_bytes(&sig_url)) {
                (Ok(hold), Ok(sig)) => judge(&version, humanity_protocol::release_hold::check_release_hold(&hold, &sig)),
                (Err(e), _) | (_, Err(e)) => Read::Unreachable(e),
            };
            (version, read)
        })
        .collect()
}

/// A checked statement is about the release it was found on, or it says nothing about it (another
/// release's real hold copied onto a good one must not hold that one back).
pub fn judge(version: &str, checked: Result<ReleaseHold, String>) -> Read {
    match checked {
        Ok(h) if h.version == version.trim_start_matches('v') => Read::Checked(h),
        Ok(h) => Read::Invalid(format!("the hold is about {}, not {version}", h.version)),
        Err(e) => Read::Invalid(e),
    }
}

/// Remember `new` among the `known` statements: per release, the latest `issued_at` counts. Whether
/// anything changed (the settings are then saved).
pub fn remember(known: &mut Vec<ReleaseHold>, new: ReleaseHold) -> bool {
    match known.iter_mut().find(|k| k.version == new.version) {
        Some(k) if new.issued_at > k.issued_at => {
            *k = new;
            true
        }
        Some(_) => false,
        None => {
            known.push(new);
            true
        }
    }
}

/// The statement holding `version` back, when the latest one about it holds it.
pub fn held<'a>(known: &'a [ReleaseHold], version: &str) -> Option<&'a ReleaseHold> {
    let v = version.trim_start_matches('v');
    known.iter().find(|k| k.version == v && k.held)
}

/// The form in Settings > Updates that holds a release back (src/gui/pages/settings/release_hold.rs):
/// what is typed in it, and the job under way. The passphrase is never saved: the moment the job
/// starts it is taken out of the form (the form's copy zeroed) and the box's undo history dropped
/// (the page calls `secret_field::forget`); the job zeroes its own copy when done.
#[derive(Default)]
pub struct Form {
    pub version: String,
    pub reason: String,
    pub passphrase: String,
    /// The signing and upload, on a thread: its answer (Ok: what was done, Err: why not).
    pub job: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub last: Option<Result<String, String>>,
}

impl Form {
    /// Start holding back (or, `held` false, lifting the hold on) `self.version` on a thread: the
    /// statement signed with the release key on this computer (`vault`), unlocked by the passphrase
    /// typed (wiped from the form now), then uploaded to the release by `gh`.
    pub fn start(&mut self, held: bool, vault: std::path::PathBuf) {
        if self.job.is_some() {
            return;
        }
        let passphrase = zeroizing_take(&mut self.passphrase);
        let (version, reason) = (self.version.trim().to_string(), if held { self.reason.trim().to_string() } else { String::new() });
        let (tx, rx) = std::sync::mpsc::channel();
        self.job = Some(rx);
        self.last = None;
        std::thread::spawn(move || {
            let mut passphrase = passphrase;
            let result = crate::release_update::hold_release(&version, held, &reason, &passphrase, &vault);
            wipe(&mut passphrase);
            let _ = tx.send(result);
        });
    }

    /// The job's answer, when it has one.
    pub fn poll(&mut self) {
        if let Some(rx) = &self.job {
            if let Ok(result) = rx.try_recv() {
                self.job = None;
                self.last = Some(result);
            }
        }
    }
}

/// Take the passphrase out of the form, its bytes in the form zeroed.
fn zeroizing_take(s: &mut String) -> String {
    let taken = s.clone();
    wipe(s);
    taken
}

/// A passphrase's bytes zeroed, then emptied (`key_wrap::wipe_string`, the PIN boxes' own wipe; a
/// copy the text box made while it was typed is out of reach).
pub fn wipe(s: &mut String) {
    humanity_core::platform::key_wrap::wipe_string(s);
}

#[cfg(test)]
#[path = "hold_tests.rs"]
mod tests;
