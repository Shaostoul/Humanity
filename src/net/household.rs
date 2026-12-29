//! Household permits on the desktop (ship homes increment 5b, 2026-10-12;
//! docs/design/ship-homes-increment-5b-plan.md, with the orchestrator's amendments in its section
//! 8): the permit note, what is kept of permits held and given, the rules for keeping them, the
//! session's state, and the lengths a permit may be given for. No socket and no GUI, so every
//! rule has a unit test. What acts on the app is src/engine/household.rs; what is stored is the DM
//! store's (net/dm_store.rs `permits_held`, `permits_given`); the contract is
//! systems/construction/shared.rs `Permit`, and the signed words are
//! relay/core/pq_crypto.rs `plot_permit_preimage`.
//!
//! WHAT A PERMIT IS. A plot's holder lets one friend walk into their home on one server, or walk in
//! and build on their plot too, or live there with them (`PermitMay`, v4, 2026-12-25, docs/design/who-may-come-in.md), until a
//! date at most 90 days ahead. It names a random serial, so the
//! holder can take it back sooner (amendment A1: `cert_revoke {serial}`, the withdrawal list
//! friendship passes use; Block takes back every permit given to the blocked person). The relay
//! keeps no permit: the grantee keeps it, on their devices, and shows it with each build there.
//!
//! HOW ONE TRAVELS. As a sealed DM whose text is [`CTL_PERMIT`] followed by the permit's JSON
//! ([`note_text`]), so the DM's own signature covers it. A copy also goes to the giver's own
//! mailbox, so their other devices list it as given. The website has no game: it swallows the
//! note and shows nothing.
//!
//! WHO A PERMIT IS KEPT FROM ([`judge_arrival`]): only from the friend it names as its issuer, the
//! DM's checked sender (a permit forwarded by someone else is dropped), only when it names me as
//! grantee, and only when its words check out against those facts, the server address it names
//! (v3, 2026-11-21: the address the giver's app opened; whether that address is the relay's own is
//! the relay's to judge) and the clock. The relay checks it again, by its own names and facts and
//! against who holds the plot now, before any door opens (`game_permit_check`).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::dm_pq::CTL_PERMIT;
use humanity_protocol::pq_crypto::{friend_cert_serial_ok, verify_plot_permit, PlotPermitError, PLOT_PERMIT_FIELD_MAX_LEN};
use humanity_core::build_permission::{Permit, PermitMay, Why, PERMIT_MAX_DAYS};

/// Permits held (from friends) kept per server at most. Past it, the earliest-ended go first.
pub const HELD_MAX: usize = 64;
/// Permits given kept per server at most. Past it, the earliest-ended go first, and one that
/// still stands is taken back as it goes, so no permit is ever out that this device forgot.
pub const GIVEN_MAX: usize = 256;
/// The longest issuer a permit note may carry, characters: a Dilithium3 key is 3,904 in hex.
pub const ISSUER_MAX_LEN: usize = 8_192;
/// The longest signature a permit note may carry, characters: a Dilithium3 signature is about
/// 4,400 in base64.
pub const SIG_MAX_LEN: usize = 8_192;
/// The longest permit JSON a note may carry after its marker, bytes. A real one is about 8.4 KB.
pub const NOTE_BODY_MAX_LEN: usize = 16_384;
/// Where the lengths a permit may be given for live, under data/.
pub const LENGTHS_FILE: &str = "ship/household.ron";

// ── The note ──────────────────────────────────────────────────────────────

/// The text of the DM that gives `p`: the marker, then the permit's JSON in its field order
/// (issuer, server, plot, grantee, may, serial, expiry, sig), nothing between.
pub fn note_text(p: &Permit) -> String {
    format!("{CTL_PERMIT}{}", serde_json::to_string(p).unwrap_or_default())
}

/// Is `text` a permit note? Only "starts with the marker", so one that does not read is still a
/// note: it is consumed, never stored or shown as a message.
pub fn is_note(text: &str) -> bool {
    text.starts_with(CTL_PERMIT)
}

/// The permit a note carries, or None when it does not read as one: not the JSON of a permit, a
/// body over [`NOTE_BODY_MAX_LEN`], an issuer that is not hex or over [`ISSUER_MAX_LEN`], a
/// signature empty or over [`SIG_MAX_LEN`], a server, plot or grantee id that is empty, over
/// `PLOT_PERMIT_FIELD_MAX_LEN` or holds a line break, or a serial that is not 16 bytes of
/// lowercase hex. Whether it checks out is [`judge_arrival`]'s question.
pub fn parse_note(text: &str) -> Option<Permit> {
    let body = text.strip_prefix(CTL_PERMIT)?;
    if body.len() > NOTE_BODY_MAX_LEN {
        return None;
    }
    let p: Permit = serde_json::from_str(body).ok()?;
    let id_ok = |s: &str| !s.is_empty() && s.len() <= PLOT_PERMIT_FIELD_MAX_LEN && !s.contains(['\n', '\r']);
    let issuer_ok = !p.issuer.is_empty() && p.issuer.len() <= ISSUER_MAX_LEN && p.issuer.bytes().all(|b| b.is_ascii_hexdigit());
    let fits = issuer_ok
        && !p.sig.is_empty()
        && p.sig.len() <= SIG_MAX_LEN
        && humanity_protocol::pq_crypto::pass_audience_ok(&p.aud)
        && [&p.plot, &p.grantee].into_iter().all(|s| id_ok(s))
        && friend_cert_serial_ok(&p.serial);
    fits.then_some(p)
}

// ── Who a permit is kept from ─────────────────────────────────────────────

/// Why a permit that arrived is not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    /// Its issuer is not the DM's sender: someone forwarded a permit another person gave.
    NotFromItsIssuer,
    /// It names someone else as grantee.
    NotForMe,
    /// It has run out.
    RanOut,
    /// It runs more than 90 days ahead.
    TooLong,
    /// Its signature, or its serial, does not check out.
    DoesNotCheckOut,
}

/// Keep `p`, which arrived in a DM from `sender` (the DM's checked sender, a Dilithium3 key in
/// hex)? `my_did` is my own `did:hum:` as the relay holds plots under it (`plot_owner_id` of my
/// key), and `now_s` my clock. The checks, in order: the issuer is the sender, I am the grantee,
/// and the words check out (the signature is checked against the SENDER's key, these facts and the
/// server address the permit names, never anything else it claims). Which server that address is
/// stays the relay's question (v3, 2026-11-21): a permit given at another server is refused there
/// (`permit_bad`), and the app cannot know every name a server answers to.
pub fn judge_arrival(p: &Permit, sender: &str, my_did: &str, now_s: u64) -> Result<(), Arrival> {
    if !p.issuer.eq_ignore_ascii_case(sender) {
        return Err(Arrival::NotFromItsIssuer);
    }
    if p.grantee != my_did {
        return Err(Arrival::NotForMe);
    }
    verify_plot_permit(sender, &p.aud, &p.plot, my_did, p.may.as_str(), &p.serial, p.expiry, &p.sig, now_s).map_err(|e| match e {
        PlotPermitError::Expired => Arrival::RanOut,
        PlotPermitError::TooLong => Arrival::TooLong,
        PlotPermitError::Malformed | PlotPermitError::BadSerial | PlotPermitError::BadSignature => Arrival::DoesNotCheckOut,
    })
}

// ── What is kept ──────────────────────────────────────────────────────────

/// A permit a friend gave me, as the DM store keeps it (per server).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldPermit {
    /// The giver's key, hex: the DM's checked sender, which is the permit's issuer.
    pub from: String,
    pub permit: Permit,
    /// When it was given: the DM's signed time, ms.
    pub at: u64,
}

/// A permit I gave a friend, as the DM store keeps it (per server), one row per serial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GivenPermit {
    /// The friend's key, hex.
    pub to: String,
    /// My plot it is for, by its ship-file id.
    pub plot: String,
    /// What it lets them do there.
    pub may: PermitMay,
    /// Its serial: what taking it back names.
    pub serial: String,
    /// When it runs out, Unix seconds.
    pub expiry: u64,
    /// When it was given, ms.
    pub at: u64,
    /// Where it stands.
    #[serde(flatten)]
    pub state: GivenState,
}

/// Where a permit I gave stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum GivenState {
    /// Sent, under `reference` (the `ref` its `dm_put` carries); no answer yet. One read after a
    /// restart, when that send is no longer in memory, is [`GivenState::Unconfirmed`]
    /// ([`Household::given_state`]).
    OnItsWay { reference: String },
    /// The server took it (`dm_put_ok`): it waits in the friend's mailbox, or they have it.
    Taken,
    /// No answer came: the friend may or may not have it.
    Unconfirmed,
    /// The server did not take it (`dm_put_refused {reason}`): the friend never got it.
    Refused { reason: String },
    /// I took it back (`cert_revoke`), here or on another of my devices. Whether the relay has
    /// confirmed it yet is whether its serial is still among the store's waiting withdrawals.
    TakenBack,
}

impl GivenState {
    /// Might the friend hold this permit now, so that it must be taken back to end it?
    pub fn may_stand(&self) -> bool {
        matches!(self, GivenState::OnItsWay { .. } | GivenState::Taken | GivenState::Unconfirmed)
    }
}

/// What [`keep_held`] did with a permit that arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// The first from that giver for that plot.
    New,
    /// It replaced an earlier one from that giver for that plot.
    Replaced,
    /// An earlier (or the same) one: nothing changed.
    Unchanged,
}

/// Is `a` given later than `b`: the later signed time, then the later end date, then the larger
/// serial (so two devices order any pair the same way)?
fn later(a: &HeldPermit, b: &HeldPermit) -> bool {
    (a.at, a.permit.expiry, &a.permit.serial) > (b.at, b.permit.expiry, &b.permit.serial)
}

/// Keep `h` in `held`: one per (giver, plot), the one given LATER winning, so a renewal replaces
/// the permit it renews and an older note read late (from the mailbox after a live one) changes
/// nothing. Only a permit to LIVE there stays beside a later one to do less: it is what brings home the things
/// its holder built there (engine/household.rs `things_to_bring_home`). Past [`HELD_MAX`] the earliest-ended go.
pub fn keep_held(held: &mut Vec<HeldPermit>, h: HeldPermit) -> Kept {
    let same = |k: &HeldPermit| k.from.eq_ignore_ascii_case(&h.from) && k.permit.plot == h.permit.plot;
    let lives = |k: &HeldPermit| k.permit.may >= PermitMay::Live;
    let makes_needless = |a: &HeldPermit, b: &HeldPermit| !later(b, a) && (lives(a) || !lives(b));
    if held.iter().any(|k| same(k) && makes_needless(k, &h)) {
        return Kept::Unchanged;
    }
    let had = held.len();
    held.retain(|k| !(same(k) && makes_needless(&h, k)));
    let kept = if held.len() < had { Kept::Replaced } else { Kept::New };
    held.push(h);
    while held.len() > HELD_MAX {
        let Some(first) = held.iter().enumerate().min_by_key(|(_, k)| k.permit.expiry).map(|(i, _)| i) else { break };
        held.remove(first);
    }
    kept
}

/// Record `g` in `given`, one row per serial: a row already there with that serial takes `g`'s
/// state (an answer, or the echo from my other device), except that a permit taken back stays
/// taken back. Past [`GIVEN_MAX`] the earliest-ended go first; the serials of any that might
/// still stand at `now_s` are returned, for the caller to take back. Returns (new row, serials to
/// take back).
pub fn record_given(given: &mut Vec<GivenPermit>, g: GivenPermit, now_s: u64) -> (bool, Vec<String>) {
    if let Some(row) = given.iter_mut().find(|r| r.serial == g.serial) {
        if row.state != GivenState::TakenBack {
            *row = g;
        }
        return (false, Vec::new());
    }
    given.push(g);
    let mut gone = Vec::new();
    while given.len() > GIVEN_MAX {
        // Rows that no longer stand go before any that might, then the earliest-ended.
        let Some(first) = given.iter().enumerate().min_by_key(|(_, r)| (r.state.may_stand() && r.expiry > now_s, r.expiry)).map(|(i, _)| i) else {
            break;
        };
        let row = given.remove(first);
        if row.state.may_stand() && row.expiry > now_s {
            gone.push(row.serial);
        }
    }
    (true, gone)
}

/// Set the row with `serial` to `state`. False when there is none, or when it was taken back (a
/// late answer never brings a permit back).
pub fn set_given_state(given: &mut [GivenPermit], serial: &str, state: GivenState) -> bool {
    match given.iter_mut().find(|r| r.serial == serial) {
        Some(row) if row.state != GivenState::TakenBack || state == GivenState::TakenBack => {
            row.state = state;
            true
        }
        _ => false,
    }
}

/// Take back every permit given to `to` that might stand and that `keep` does not keep (Take
/// back: keep the other plots; Block: keep none; a renewal the server took: keep the new serial):
/// each row becomes [`GivenState::TakenBack`], and their serials are returned for the relay.
pub fn take_back(given: &mut [GivenPermit], to: &str, keep: impl Fn(&GivenPermit) -> bool) -> Vec<String> {
    let mut serials = Vec::new();
    for row in given.iter_mut().filter(|r| r.to.eq_ignore_ascii_case(to) && r.state.may_stand()) {
        if !keep(row) {
            row.state = GivenState::TakenBack;
            serials.push(row.serial.clone());
        }
    }
    serials
}

/// Drop every permit, held or given, that ended more than `kept_days` days before `now_s` (the
/// lists say "ran out on <date>" until then).
pub fn prune(held: &mut Vec<HeldPermit>, given: &mut Vec<GivenPermit>, now_s: u64, kept_days: u64) {
    let cutoff = now_s.saturating_sub(kept_days.saturating_mul(86_400));
    held.retain(|h| h.permit.expiry >= cutoff);
    given.retain(|g| g.expiry >= cutoff);
}

// ── This session ──────────────────────────────────────────────────────────

/// Which held permit a verdict is about.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PermitKey {
    pub from: String,
    pub plot: String,
    pub serial: String,
}

impl PermitKey {
    pub fn of(h: &HeldPermit) -> PermitKey {
        PermitKey { from: h.from.clone(), plot: h.permit.plot.clone(), serial: h.permit.serial.clone() }
    }
}

/// What the relay said of a held permit this session (`game_permit_status`, or a build's
/// refusal with a `permit_*` why).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Asked; no answer yet.
    Checking,
    /// It lets me into that home now, and lets me build or live there when it says so (`Permit::may`).
    Works,
    /// It does not, for this reason.
    Refused(Why),
    /// The relay could not judge it this time; asked again later.
    Later,
}

/// A verdict, and when it was given (the game's clock, seconds).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Judged {
    pub verdict: Verdict,
    pub at: f64,
}

/// A permit on its way to a friend: its `dm_put` went out under `reference`, and the self-copy
/// for my other devices waits here until the server took it (the 10l rule).
#[derive(Debug, Clone)]
pub struct PermitPut {
    pub reference: String,
    pub peer: String,
    pub plot: String,
    pub serial: String,
    pub expiry: u64,
    /// The length it was given for, days (a renewal gives the same length again).
    pub days: u64,
    /// The `dm_put` of the copy to my own mailbox, sent once the server took theirs.
    pub self_copy: serde_json::Value,
    pub at: std::time::Instant,
}

/// The household's state this session, never saved (`GuiState.homes.household`): which plot the
/// server gave me, what it said of each permit I hold, which plots are open to me, and the sends
/// on their way. A server switch or leaving the shared world clears it.
#[derive(Debug, Clone, Default)]
pub struct Household {
    /// The plot this session's welcome gave me; None before one, or as a guest.
    pub my_plot: Option<String>,
    /// This session's welcome has arrived, with a plot or without one (2026-10-12): until it
    /// does, the Household card says it is joining rather than that the player is a guest.
    pub welcomed: bool,
    /// The server gives nobody a home yet (the welcome's `home_not_open`): why this guest has none.
    pub not_open: bool,
    /// What the relay said of each held permit this session.
    pub verdicts: BTreeMap<PermitKey, Judged>,
    /// Plots whose homes I may walk into by a permit now: [`Household::usable_plots`].
    pub usable: BTreeSet<String>,
    /// Those among them I may build on too.
    pub building: BTreeSet<String>,
    /// Those among them I share with whoever lives there: I may wake there (docs/design/joined-homes.md, section 5).
    pub living: BTreeSet<String>,
    /// The permits to live somewhere, by serial number, whose end the server was told of this session, so that what I built
    /// there comes home; and when the next such permit is looked for (the game's clock, seconds).
    pub things_asked: BTreeSet<String>,
    pub things_next_at: Option<f64>,
    /// The homes everybody may come into (docs/design/who-may-come-in.md, rung 2), by their plots, as the server last said.
    pub open_homes: BTreeSet<String>,
    /// The friends whose homes let friends in, and where each stands, as the server last said.
    pub friends_homes: BTreeMap<String, String>,
    /// The friendship passes shown to the server this session: serial number to the friend who gave it.
    pub friends_passes: BTreeMap<String, String>,
    /// How many passes of this round were shown, and when the next are due (the game's clock, seconds).
    pub friends_shown: usize,
    pub friends_next_at: f64,
    /// The homes whose person let me in after a knock, by their plots, and until when, Unix seconds.
    pub let_in_until: BTreeMap<String, u64>,
    /// The homes I was shown out of, by their plots: shut to me, whatever else would open them.
    pub shown_out: BTreeSet<String>,
    /// The one of all those homes that is near enough to go in: it opens as those of the permits do, one at a time.
    pub near: Option<String>,
    /// When that was last looked for, Unix seconds.
    pub near_looked_s: u64,
    /// Plots I may walk on now (the usable ones, the near one, and one I still stand in).
    pub walkable: BTreeSet<String>,
    /// The open plot I stand in, whose lights are on.
    pub lit: Option<String>,
    /// Checks asked and not answered: `req_id` to the permit and when (the game's clock, seconds).
    pub asked: BTreeMap<u32, (PermitKey, f64)>,
    /// The last `req_id` used.
    pub last_req: u32,
    /// When the next round of checks is due (the game's clock, seconds).
    pub next_check_at: f64,
    /// Permits sent and not yet answered.
    pub on_their_way: Vec<PermitPut>,
    /// The page's last result, in words.
    pub line: String,
}

impl Household {
    /// What the relay said this session of `h`, if anything.
    pub fn verdict(&self, h: &HeldPermit) -> Option<Verdict> {
        self.verdicts.get(&PermitKey::of(h)).map(|j| j.verdict)
    }

    /// The plots `held` lets me do `may` on now (a permit to build lets me come in): each permit whose plot is a plot of this ship
    /// (`is_ship_plot`) and not my own, that has not run out at `now_s`, and that the relay said
    /// works this session.
    pub fn usable_plots(&self, held: &[HeldPermit], may: PermitMay, is_ship_plot: impl Fn(&str) -> bool, now_s: u64) -> BTreeSet<String> {
        held.iter()
            .filter(|h| h.permit.may >= may)
            .filter(|h| self.my_plot.as_deref() != Some(h.permit.plot.as_str()) && !self.shown_out.contains(&h.permit.plot))
            .filter(|h| is_ship_plot(&h.permit.plot) && h.permit.expiry > now_s)
            .filter(|h| self.verdict(h) == Some(Verdict::Works))
            .map(|h| h.permit.plot.clone())
            .collect()
    }

    /// Where `g` stands as the page shows it: one on its way whose send is no longer in memory
    /// (the app was closed before the answer) is unconfirmed.
    pub fn given_state(&self, g: &GivenPermit) -> GivenState {
        match &g.state {
            GivenState::OnItsWay { reference } if !self.on_their_way.iter().any(|p| &p.reference == reference) => GivenState::Unconfirmed,
            other => other.clone(),
        }
    }
}

// ── Dates ─────────────────────────────────────────────────────────────────

/// A Unix time as the page writes a date: "10 November 2026" (UTC), in the person's language
/// (files.item_view.day, with the month's name from calendar.month_1 .. calendar.month_12).
pub fn date_words(unix_s: u64) -> String {
    let (y, m, d) = humanity_core::civil_date::epoch_days_to_ymd((unix_s / 86_400) as i64);
    let month = humanity_core::i18n::t_dyn(&format!("calendar.month_{m}"));
    humanity_core::i18n::tf("files.item_view.day", &[("day", &d), ("month", &month), ("year", &y)])
}

// ── The lengths a permit may be given for ─────────────────────────────────

/// data/ship/household.ron: the lengths the page offers, the one picked first, and how long an
/// ended permit stays listed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Lengths {
    /// The choices, days, smallest first: each 1 to 90.
    pub lengths_days: Vec<u64>,
    /// The one picked first: one of `lengths_days`.
    pub default_days: u64,
    /// How long a permit that ran out (or was taken back) stays on the lists, days.
    pub ended_kept_days: u64,
}

impl Lengths {
    /// Read the file's text, refusing one that breaks the rules ([`Lengths::check`]), so the
    /// copy built into the exe is used instead (embedded_data `load_data_or_embedded`).
    pub fn parse(bytes: &[u8]) -> Result<Lengths, String> {
        let l: Lengths = ron::de::from_bytes(bytes).map_err(|e| e.to_string())?;
        l.check()?;
        Ok(l)
    }

    /// The rules: at least one length, each 1 to [`PERMIT_MAX_DAYS`] (no permit runs longer),
    /// smallest first with none twice, the default one of them, and ended permits kept 1 to 365
    /// days.
    pub fn check(&self) -> Result<(), String> {
        if self.lengths_days.is_empty() {
            return Err("lengths_days lists no length".into());
        }
        if let Some(d) = self.lengths_days.iter().find(|d| !(1..=PERMIT_MAX_DAYS).contains(*d)) {
            return Err(format!("a length of {d} days is not 1 to {PERMIT_MAX_DAYS}: no permit runs longer than {PERMIT_MAX_DAYS} days"));
        }
        if self.lengths_days.windows(2).any(|w| w[0] >= w[1]) {
            return Err(format!("lengths_days {:?} is not smallest first with none twice", self.lengths_days));
        }
        if !self.lengths_days.contains(&self.default_days) {
            return Err(format!("default_days {} is not one of lengths_days {:?}", self.default_days, self.lengths_days));
        }
        if !(1..=365).contains(&self.ended_kept_days) {
            return Err(format!("ended_kept_days {} is not 1 to 365", self.ended_kept_days));
        }
        Ok(())
    }
}

/// The lengths from `data_dir` (data/ship/household.ron), else the copy built into the exe.
pub fn load_lengths(data_dir: &std::path::Path) -> Lengths {
    humanity_core::embedded_data::load_data_or_embedded(data_dir, LENGTHS_FILE, Lengths::parse).unwrap_or_else(|e| {
        // Not reached: the built-in copy is held to the rules by a test. One length, the most
        // often given, rather than none.
        log::error!("Household: {e}; permits are offered for 30 days only");
        Lengths { lengths_days: vec![30], default_days: 30, ended_kept_days: 30 }
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

    /// "Now" for these tests, Unix seconds.
    pub(crate) const NOW: u64 = 1_760_000_000;
    pub(crate) const DAY: u64 = 86_400;
    /// The server address these permits name (v3, 2026-11-21: the address the giver's app opened).
    pub(crate) const SERVER: &str = "relay.example";

    /// The key (Dilithium3, hex) of the person whose seed is `[n; 32]`.
    pub(crate) fn key(n: u8) -> String {
        hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&[n; 32])).public_key())
    }

    pub(crate) const SERIAL: &str = "00112233445566778899aabbccddeeff";

    /// A given row for the keeping rules.
    pub(crate) fn given(to: &str, plot: &str, serial: &str, expiry: u64, state: GivenState) -> GivenPermit {
        GivenPermit { to: to.into(), plot: plot.into(), may: PermitMay::Build, serial: serial.into(), expiry, at: 1, state }
    }

    /// A PERMIT TAKEN BACK STAYS TAKEN BACK (amendment A1). Given rows are one per serial: an
    /// answer for a row updates it, a renewal under a new serial is a row of its own, and taking
    /// back the permits to Bo (keeping the renewal) marks the old one taken back and names its
    /// serial for the relay, leaving the refused one alone (it never reached him). Afterwards a
    /// late answer or an echo of the old one changes nothing. Past 256 rows the earliest-ended go
    /// first, ended ones before any that may stand, and one that may still stand is named for
    /// taking back as it goes.
    /// Seen red 2026-10-12 with the taken-back guard removed from `record_given`: "a late echo of
    /// the old permit" left `Taken`, right `TakenBack`.
    #[test]
    fn a_permit_taken_back_stays_taken_back() {
        let mut list = Vec::new();
        let old = "11111111111111111111111111111111";
        let renewal = "22222222222222222222222222222222";
        let refused = "33333333333333333333333333333333";
        let on_its_way = GivenState::OnItsWay { reference: "r1".into() };
        assert_eq!(record_given(&mut list, given("bo", "r0-30-0", old, NOW + DAY, on_its_way), NOW), (true, vec![]));
        assert_eq!(record_given(&mut list, given("bo", "r0-30-0", old, NOW + DAY, GivenState::Taken), NOW), (false, vec![]), "its answer");
        assert!(set_given_state(&mut list, old, GivenState::Taken));
        record_given(&mut list, given("bo", "r0-30-0", renewal, NOW + 30 * DAY, GivenState::Taken), NOW);
        record_given(&mut list, given("bo", "r0-30-0", refused, NOW + 30 * DAY, GivenState::Refused { reason: "reach".into() }), NOW);
        assert_eq!(list.len(), 3, "one row per serial");

        assert_eq!(take_back(&mut list, "bo", |g| g.serial == renewal), vec![old.to_string()], "the old one, not the refused one");
        let state = |l: &[GivenPermit], s: &str| l.iter().find(|g| g.serial == s).map(|g| g.state.clone());
        assert_eq!(state(&list, old), Some(GivenState::TakenBack));
        assert_eq!(state(&list, renewal), Some(GivenState::Taken), "the renewal is kept");
        assert!(!set_given_state(&mut list, old, GivenState::Taken), "a late answer is refused");
        record_given(&mut list, given("bo", "r0-30-0", old, NOW + DAY, GivenState::Taken), NOW);
        assert_eq!(state(&list, old), Some(GivenState::TakenBack), "a late echo of the old permit");
        assert!(take_back(&mut list, "bo", |_| false).contains(&renewal.to_string()), "Block takes back the rest");

        let mut full = Vec::new();
        let serial = |i: usize| format!("{i:032x}");
        // One ended long ago, one standing that ends soonest, then many standing.
        record_given(&mut full, given("ann", "r0-30-0", &serial(0), NOW - 5 * DAY, GivenState::Taken), NOW);
        record_given(&mut full, given("ann", "r0-30-0", &serial(1), NOW + DAY, GivenState::Taken), NOW);
        for i in 2..GIVEN_MAX {
            record_given(&mut full, given("ann", "r0-30-0", &serial(i), NOW + 10 * DAY + i as u64, GivenState::Taken), NOW);
        }
        let (_, gone) = record_given(&mut full, given("ann", "r0-30-0", &serial(GIVEN_MAX), NOW + 90 * DAY, GivenState::Taken), NOW);
        assert_eq!((full.len(), gone.clone()), (GIVEN_MAX, vec![]), "the ended one went first, nothing to take back");
        let (_, gone) = record_given(&mut full, given("ann", "r0-30-0", &serial(GIVEN_MAX + 1), NOW + 90 * DAY, GivenState::Taken), NOW);
        assert_eq!(gone, vec![serial(1)], "then the standing one that ends soonest, named for taking back");
    }

    /// THE LENGTHS ARE DATA, AND NONE RUNS PAST 90 DAYS (plan section 3.2). The data folder's
    /// data/ship/household.ron and the copy built into the exe both read, and are the same; each
    /// length is 1 to 90 days, smallest first, and the default is one of them. A copy with a
    /// 120-day length is refused, and a game whose data folder holds one offers the built-in
    /// lengths instead.
    /// Seen red 2026-10-12 with 120 added to data/ship/household.ron's lengths: "the data
    /// folder's copy: a length of 120 days is not 1 to 90: no permit runs longer than 90 days".
    #[test]
    fn the_lengths_are_data_and_none_runs_past_90_days() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let disk = Lengths::parse(&std::fs::read(data.join(LENGTHS_FILE)).expect("the data file"))
            .unwrap_or_else(|e| panic!("the data folder's copy: {e}"));
        let built_in = Lengths::parse(humanity_core::embedded_data::get_embedded(LENGTHS_FILE).expect("built in").as_bytes())
            .unwrap_or_else(|e| panic!("the built-in copy: {e}"));
        assert_eq!(disk, built_in, "the built-in copy is the data folder's");
        assert!(disk.lengths_days.iter().all(|d| (1..=PERMIT_MAX_DAYS).contains(d)), "{:?}", disk.lengths_days);
        assert!(disk.lengths_days.windows(2).all(|w| w[0] < w[1]), "smallest first: {:?}", disk.lengths_days);
        assert!(disk.lengths_days.contains(&disk.default_days), "the default is one of them");
        assert_eq!(load_lengths(&data), disk, "loaded from the data folder");

        let dir = humanity_core::test_temp::dir("household_lengths");
        let text = std::fs::read_to_string(data.join(LENGTHS_FILE)).unwrap();
        let longer = text.replacen("lengths_days: [", "lengths_days: [120, ", 1);
        assert_ne!(longer, text, "the copy really has a 120-day length");
        std::fs::create_dir_all(dir.join("ship")).unwrap();
        std::fs::write(dir.join(LENGTHS_FILE), &longer).unwrap();
        let refused = Lengths::parse(longer.as_bytes()).expect_err("a 120-day length is refused");
        assert!(refused.contains("120"), "{refused}");
        assert_eq!(load_lengths(&dir), built_in, "and the built-in lengths are offered instead");
    }

    /// A DATE AS THE PAGE WRITES IT: day, month name, year, in UTC.
    /// Seen red 2026-10-12 with the month taken one too far, in the table of English months it read then:
    /// left "1 February 1970", right "1 January 1970".
    #[test]
    fn date_words_write_the_day_the_month_and_the_year() {
        assert_eq!(date_words(0), "1 January 1970");
        assert_eq!(date_words(1_767_225_600), "1 January 2026");
        assert_eq!(date_words(1_794_268_800 + 86_399), "10 November 2026", "the last second of the day");
        assert_eq!(date_words(1_794_268_800 - 1), "9 November 2026");
    }

}
