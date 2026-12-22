//! This person's own profile on each server they use (2026-10-11, BUG-193, BUG-194, BUG-196).
//!
//! WHICH PROFILE IS THEIRS. The server sends every profile as `profile_data`: the person's own copy
//! (on connect, as the echo of each save, which goes to every device signed in under their name,
//! and as the answer when they ask for their own) and everyone else's (to everyone when someone
//! saves theirs, and as the answer to a profile request, which is addressed to the asker, so
//! `target` alone cannot tell them apart). A frame is about this person when it names the person
//! the socket signed in as (`names_socket`); it is their own COMPLETE copy when it also carries
//! their privacy map (`own_copy`), which the server puts on their own copies only. The public copy
//! of their own save names them too, but leaves pronouns, location and website out.
//!
//! ONE COPY PER SERVER. A person has a separate profile on each server. Every socket, the active
//! one and those kept open in the background, files its own copy under its server's address
//! (`keep_copy`), so switching servers has that server's copy at once. When the server the app is on
//! has sent none yet (a server switched to without a fresh connect, or a person with no profile
//! there), the app asks for it (`profile_request` for their own name, which the server answers with
//! their complete copy, or an empty one with no profile yet).
//!
//! SAVING THE WHOLE PROFILE. The server saves a profile update whole: a field left out is saved
//! empty. So every save (the Profile page, the privacy choices, publishing "Accept files from")
//! asks for one (`want_save`) and `pump`, every frame, sends it once that server's copy is here
//! and the server's limit of one update per 30 seconds allows: this device's bio, picture,
//! pronouns, location, website and links (both sets, public and kept for friends, since 2026-11-29:
//! pages/profile_links.rs), the server's copy for every field this app does not edit (the banner),
//! and the server's privacy map with only the directory choice changed (so the
//! website's choice to keep pronouns, location or website for friends stays). Asks that come
//! close together go as one update. A waiting "Accept files from" goes with it and counts as
//! saved only when that server's copy comes back carrying it; a server that never got the choice
//! is sent it the same way (files_settings.rs, BUG-200).
//!
//! THE PROFILE PAGE'S FIELDS. When the copy for the server the app is on is new to the page, it
//! fills the bio, picture, pronouns, location, website and directory choice where the person has
//! not changed them since the last copy the page took (from whichever server), so an unsaved edit
//! stays, and switching servers shows that server's profile. (Pronouns, location and website joined
//! on 2026-11-28, BUG-427: the Identity section drew boxes for them that nothing filled or saved.)
//!
//! THE COPY OTHER SERVERS KEEP (BUG-191, 2026-10-12, docs/design/bug-191-profile-copies-plan.md
//! 3.10). A server never signs the person's profile for them. When it wants the servers it is
//! linked with to have a new copy (after a save from any of their devices, or when the copy out
//! there shows more than they now allow), their own copy comes with `sign_now: true`. The app then
//! builds the PUBLIC copy of exactly what that server stored (`profile_copy::public_copy`: the
//! fields kept for friends blank, every field blank when they are unlisted), under the name the
//! copy carries, signs it with their Dilithium3 key and sends one `profile_sign` back on the socket
//! the copy came in on (`take_own_copy`). The server rebuilds the copy itself, checks the
//! signature, keeps it and passes it on. Nothing is signed without `sign_now`, nor with the
//! identity locked. The time on it is after the clock, after the copy that server holds
//! (`signed_at`) and after the last one this app signed for that server in this run
//! (`OwnProfile::signed_here`), so a device whose clock runs fast cannot win every later edit.
//! The website's twin is web/chat/chat-profile.js `signProfileCopy`; the shared fixture
//! scripts/tests/fixtures/profile-copy-v1.json holds both to the relay's bytes.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::gui::pages::files::in_messages::ServerProfile;
use crate::gui::GuiState;
use humanity_protocol::profile_copy;

/// The least time between two profile updates to one server (the relay allows one per 30 seconds).
pub(crate) const SEND_GAP: Duration = Duration::from_secs(31);
/// How long to wait before asking a server for the person's own copy again.
const ASK_AGAIN: Duration = Duration::from_secs(30);
/// How long a sent save waits for its echo before the Profile page says it was not taken.
const ECHO_WAIT: Duration = Duration::from_secs(15);
/// The Profile page's note for a save the server did not take.
pub(crate) const NOT_TAKEN: &str = "Not saved: the server turned it down (the chat says why).";

/// Everything this app keeps about the person's own profile (`GuiState.profile.own_profile`).
#[derive(Default)]
pub struct OwnProfile {
    /// Each server's own complete copy, by normalised server address.
    pub(crate) copies: HashMap<String, ServerProfile>,
    /// The copy the Profile page's fields last took, and its server: the untouched rule compares
    /// against it, whatever server it came from.
    pub(crate) shown: Option<(String, ServerProfile)>,
    /// A save is wanted on this server (normalised address), sent by `pump`.
    pub(crate) wanted: Option<String>,
    /// When the last update went to each server.
    /// reuse: when the last update went to each server (the send schedule): bookkeeping, not built
    /// data.
    pub(crate) last_sent: HashMap<String, Instant>,
    /// When the app last asked each server for the person's own copy.
    pub(crate) asked: HashMap<String, Instant>,
    /// A save sent to this server, and when, whose echo has not come back yet (the Profile page's
    /// note). Unanswered after ECHO_WAIT, the server turned it down (it says why in the chat).
    pub(crate) awaiting_echo: Option<(String, Instant)>,
    /// The "Accept files from" word last asked to go to each server (normalised address), so a
    /// choice is sent once per server in a run of the app, however often the person switches
    /// servers (files_settings.rs `sync_accepts`). A server's entry goes when its copy carries the
    /// word; every entry goes when the person makes a new choice.
    pub(crate) accept_sent: HashMap<String, String>,
    /// The time on the last copy for other servers this app signed for each server (normalised
    /// address), in Unix milliseconds: the next one is dated after it (`next_copy_time`). In
    /// memory, this run only; the server's `signed_at` covers the rest.
    pub(crate) signed_here: HashMap<String, u64>,
    /// The time of the copy for other servers each server holds for this key, as its last own copy
    /// said (`signed_at`, by normalised address): an erase's withdrawal is dated after it
    /// (`erase_frame`), since an erase brings no own copy of its own.
    pub(crate) held_at: HashMap<String, u64>,
    /// Who sees pronouns, location and website (`FriendsOnly`), as the Profile page's Friends only
    /// boxes stand: filled from the server's copy (`show`), written with every save.
    pub(crate) friends_only: FriendsOnly,
    /// The fields the last save sent without, because the server would have refused them as typed
    /// (`checked_mine`), so the note its echo brings names them.
    pub(crate) left_out: Vec<&'static str>,
    /// The name the server settled this socket on, from its own entry of `peer_list`, with the
    /// server (normalised) and the name the socket offered: `(server, offered, settled)`
    /// (`socket_name`).
    pub(crate) settled: Option<(String, String, String)>,
    /// This account's OTHER devices on a server (normalised), each named by its label or the start
    /// of its key, from the server's `device_list` (`note_devices`): for the words under Unfollow
    /// and Block (`other_devices_words`, BUG-437).
    pub(crate) other_devices: Option<(String, Vec<String>)>,
}

/// Keep this account's other devices from the server's `device_list` (BUG-437): every entry but
/// this device's own, by its label or the first eight characters of its key.
pub(crate) fn note_devices(state: &mut GuiState, list: &Value) {
    let names = list
        .get("devices")
        .and_then(Value::as_array)
        .map(|devices| {
            devices
                .iter()
                .filter(|d| !d.get("is_current").and_then(Value::as_bool).unwrap_or(false))
                .filter_map(|d| {
                    let key = d.get("public_key").and_then(Value::as_str).filter(|k| !k.is_empty())?;
                    let label = d.get("label").and_then(Value::as_str).map(str::trim).filter(|l| !l.is_empty());
                    Some(label.map_or_else(|| humanity_core::text::prefix(key, 8).to_string(), str::to_string))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    state.profile.own_profile.other_devices = Some((current_server(state), names));
}

/// The words under Unfollow and Block when this account has other devices on the server the app is
/// on (BUG-437): each linked device has a key of its own and gives passes of its own, and one cannot
/// yet take back another's (the device cards of docs/design/dm-forward-secrecy.md, rung 1, are the
/// fix), so what Unfollow and Block take back here is what THIS device gave. None with no others.
pub(crate) fn other_devices_words(state: &GuiState) -> Option<String> {
    let (server, names) = state.profile.own_profile.other_devices.as_ref()?;
    if names.is_empty() || *server != current_server(state) {
        return None;
    }
    Some(humanity_core::i18n::tf("person.other_devices_note", &[("devices", &names.join(humanity_core::i18n::t("common.list_separator")))]))
}

/// Whether each of `profile_copy::FIELDS_FOR_FRIENDS` (pronouns, location, website, in that order)
/// is kept for friends: written into the privacy map as the word `"private"` (friends only) or
/// `"public"`, the keys and words the website's lock writes (web/pages/profile-app.js). Until
/// 2026-11-28 the desktop had no such choice and sent the three as the server held them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FriendsOnly(pub [bool; 3]);

/// What each field starts as when its owner never chose (no word in the privacy map): location
/// friends only, safe by default (2026-10-09: "people open up what they want"; where someone lives
/// is the one of the three a stranger could act on), pronouns and website public, as the website
/// starts them (its locks start on Public). The website starts location as friends only too.
pub(crate) const FRIENDS_ONLY_BY_DEFAULT: [bool; 3] = [false, true, false];

impl Default for FriendsOnly {
    fn default() -> Self {
        Self(FRIENDS_ONLY_BY_DEFAULT)
    }
}

impl FriendsOnly {
    /// The choices a privacy map records: each field's word, or its default where it has none.
    pub(crate) fn of_map(privacy: &str) -> Self {
        let map = serde_json::from_str::<Value>(privacy).ok();
        let mut out = FRIENDS_ONLY_BY_DEFAULT;
        for (i, field) in profile_copy::FIELDS_FOR_FRIENDS.iter().enumerate() {
            match map.as_ref().and_then(|m| m.get(*field)).and_then(Value::as_str) {
                Some("private") => out[i] = true,
                Some("public") => out[i] = false,
                _ => {}
            }
        }
        Self(out)
    }
}

/// The normalised address of the server the app is on.
pub(crate) fn current_server(state: &GuiState) -> String {
    crate::gui::pages::chat::norm_server_url(&state.servers.server_url)
}

/// Whether a `profile_data` frame names the person this socket signed in as. Names are matched
/// without regard to case, as the server holds them.
pub(crate) fn names_socket(val: &serde_json::Value, socket_name: &str) -> bool {
    !socket_name.is_empty()
        && val.get("name").and_then(|v| v.as_str()).is_some_and(|n| n.to_lowercase() == socket_name.to_lowercase())
}

/// This person's own complete copy, from a `profile_data` frame that is one: it names them and
/// carries their privacy map. A field the frame leaves out is empty (the server leaves out empty
/// fields on the own copy).
pub(crate) fn own_copy(val: &serde_json::Value, socket_name: &str) -> Option<ServerProfile> {
    if !names_socket(val, socket_name) {
        return None;
    }
    let privacy = val.get("privacy")?.as_str()?.to_string();
    let s = |k: &str| val.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let set = |k: &str| {
        let text = s(k);
        if text.trim().is_empty() { "{}".to_string() } else { text }
    };
    Some(ServerProfile {
        bio: s("bio"),
        avatar_url: s("avatar_url"),
        banner_url: s("banner_url"),
        pronouns: s("pronouns"),
        location: s("location"),
        website: s("website"),
        socials: set("socials"),
        socials_for_friends: set("socials_for_friends"),
        accepts_files: val.get("accepts_files").and_then(|x| x.as_str()).map(str::to_string),
        privacy,
        // A copy that does not say counts as stored: the server's word may then be another
        // device's choice, and the rule takes the tighter one (files_policy::accept_step).
        stored: val.get("stored").and_then(|x| x.as_bool()).unwrap_or(true),
    })
}

/// File a server's own copy (from any socket, active or in the background).
pub(crate) fn keep_copy(state: &mut GuiState, server: &str, copy: ServerProfile) {
    let server = crate::gui::pages::chat::norm_server_url(server);
    if state.profile.own_profile.awaiting_echo.as_ref().is_some_and(|(s, at)| *s == server && at.elapsed() < ECHO_WAIT) {
        state.profile.own_profile.awaiting_echo = None;
        if server == current_server(state) {
            state.profile.profile_network_saved_note = match left_out_words(&state.profile.own_profile.left_out) {
                Some(fields) => humanity_core::i18n::tf("profile.saved_without", &[("fields", &fields)]),
                None => "Saved to server.".to_string(),
            };
        }
    }
    state.profile.own_profile.copies.insert(server, copy);
}

/// A `profile_data` frame from `server`'s socket (active or in the background): when it is this
/// person's own complete copy it is filed (`own_copy`, `keep_copy`), and when that server asks for
/// the copy other servers keep (`sign_now: true`) the answer to send back on THAT socket is
/// returned, `{"type":"profile_sign","at":..,"signature":..}`, once per ask. None when the frame
/// is not their own copy, does not ask, is addressed to another of their keys (a linked device
/// signs its own), or the identity is locked.
pub(crate) fn take_own_copy(state: &mut GuiState, server: &str, val: &Value, socket_name: &str) -> Option<String> {
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    take_own_copy_at(state, server, val, socket_name, now_ms)
}

/// `take_own_copy` with the clock given (Unix milliseconds), for the tests.
pub(crate) fn take_own_copy_at(state: &mut GuiState, server: &str, val: &Value, socket_name: &str, now_ms: u64) -> Option<String> {
    let copy = own_copy(val, socket_name)?;
    keep_copy(state, server, copy.clone());
    log::info!("Received own profile from server");
    let for_this_key = val.get("target").and_then(Value::as_str).is_none_or(|t| t.eq_ignore_ascii_case(&state.profile.profile_public_key));
    if let Some(held) = val.get("signed_at").and_then(Value::as_u64).filter(|_| for_this_key) {
        state.profile.own_profile.held_at.insert(crate::gui::pages::chat::norm_server_url(server), held);
    }
    if val.get("sign_now").and_then(Value::as_bool) != Some(true) {
        return None; // the server did not ask
    }
    // Unlocked: the 32-byte seed the Dilithium3 key comes from, and that key.
    let keys = state.identity.identity_keys.clone();
    let key = state.profile.profile_public_key.clone();
    let Some(keys) = keys.filter(|_| !key.is_empty()) else {
        log::warn!("Profile: the server asked for the copy of your profile that other servers keep; not signed, the identity is locked");
        return None;
    };
    if val.get("target").and_then(Value::as_str).is_some_and(|t| !t.eq_ignore_ascii_case(&key)) {
        return None; // another of this person's keys: that device signs its own
    }
    let server = crate::gui::pages::chat::norm_server_url(server);
    // The name exactly as the copy carries it: the server's own name for this socket's person,
    // which is what it rebuilds the copy under.
    let name = val.get("name").and_then(Value::as_str).unwrap_or("");
    let signed_at = val.get("signed_at").and_then(Value::as_u64).unwrap_or(0);
    let last_here = state.profile.own_profile.signed_here.get(&server).copied().unwrap_or(0);
    let Some(frame) = sign_frame(&keys, &key, name, &copy, signed_at, last_here, now_ms) else {
        log::warn!("Profile: the copy of your profile for other servers is over the limits a save holds; not signed");
        return None;
    };
    state.profile.own_profile.signed_here.insert(server, frame["at"].as_u64().unwrap_or(0));
    Some(frame.to_string())
}

/// The signed copy for other servers of `copy` (a server's own copy of this person's profile,
/// under the name `name`), as the `profile_sign` frame: the public copy (`profile_copy::public_copy`
/// under the copy's own privacy map), dated `next_copy_time(now_ms, signed_at, last_here)` and
/// signed with the Dilithium3 key of `seed` (`key` its public key in lowercase hex). None when the
/// copy is over the limits a save holds: the server never asks for one, and would refuse it.
pub(crate) fn sign_frame(keys: &crate::net::keys::IdentityKeys, key: &str, name: &str, copy: &ServerProfile, signed_at: u64, last_here: u64, now_ms: u64) -> Option<Value> {
    let c = copy;
    let public = profile_copy::public_copy(name, &c.bio, &c.avatar_url, &c.banner_url, &c.socials, &c.pronouns, &c.location, &c.website, &c.privacy);
    if !profile_copy::within_limits(key, &public) {
        return None;
    }
    let at = profile_copy::next_copy_time(now_ms, signed_at, last_here);
    let signature = keys.lend_secret(crate::net::keys::Signing::Profile, |s| profile_copy::sign_copy(s, key, &public, at));
    Some(serde_json::json!({ "type": "profile_sign", "at": at, "signature": signature }))
}

/// The erase of this person's account on the server the app is on (Settings > Account), as the
/// `account_delete` frame: the name they typed and, with the identity unlocked, the withdrawal of
/// the copy of their profile that other servers keep, which that server passes on to the servers
/// it is linked with before it erases (BUG-191 Wave 2B; the relay's handlers/profile.rs
/// `withdraw_on_erase`). Locked, the erase goes without it, and the copy stays out there.
pub(crate) fn erase_frame(state: &mut GuiState, confirm_name: &str) -> Value {
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    erase_frame_at(state, confirm_name, now_ms)
}

/// `erase_frame` with the clock given (Unix milliseconds), for the tests.
pub(crate) fn erase_frame_at(state: &mut GuiState, confirm_name: &str, now_ms: u64) -> Value {
    let mut frame = serde_json::json!({ "type": "account_delete", "confirm_name": confirm_name });
    let keys = state.identity.identity_keys.clone();
    let key = state.profile.profile_public_key.clone();
    let Some(keys) = keys.filter(|_| !key.is_empty()) else {
        log::warn!("Profile: your erase goes without taking your profile off linked servers; the identity is locked");
        return frame;
    };
    let server = current_server(state);
    let signed_at = state.profile.own_profile.held_at.get(&server).copied().unwrap_or(0);
    let last_here = state.profile.own_profile.signed_here.get(&server).copied().unwrap_or(0);
    let withdrawal = withdrawal_frame(&keys, &key, signed_at, last_here, now_ms);
    if let Some(at) = withdrawal["at"].as_u64() {
        state.profile.own_profile.signed_here.insert(server, at);
    }
    frame["withdrawal"] = withdrawal;
    frame
}

/// The signed withdrawal an erase carries, `{"at","signature"}`: the withdrawal
/// (`profile_copy::withdrawal`, every field blank) dated `next_copy_time(now_ms, signed_at,
/// last_here)`, signed with the Dilithium3 key of `seed` (`key` its public key in hex).
pub(crate) fn withdrawal_frame(keys: &crate::net::keys::IdentityKeys, key: &str, signed_at: u64, last_here: u64, now_ms: u64) -> Value {
    let at = profile_copy::next_copy_time(now_ms, signed_at, last_here);
    let signature = keys.lend_secret(crate::net::keys::Signing::Profile, |s| profile_copy::sign_copy(s, key, &profile_copy::withdrawal(), at));
    serde_json::json!({ "at": at, "signature": signature })
}

/// The copy of the server the app is on, when it has come.
pub(crate) fn current_copy(state: &GuiState) -> Option<&ServerProfile> {
    state.profile.own_profile.copies.get(&current_server(state))
}

/// Whether the directory choice in a privacy map is "listed": only the word `"listed"` is, the
/// relay's rule (`profile_copy::listed`, storage/members.rs `MEMBER_DIR_VISIBLE`). No word (never
/// chose, or a profile saved before 2026-11-03) is not (BUG-241: until then anything but
/// `"unlisted"` was).
fn listed_in(privacy: &str) -> bool {
    profile_copy::listed(privacy)
}

/// Whether a field of the profile for this server was edited and not saved: the bio, pronouns,
/// location or website no longer says what the last copy shown said (or holds words when none was
/// shown), the same rule `show` keeps an edit by (src/gui/drafts.rs, which keeps the phone's install
/// by itself from starting over it, 2026-11-28). Named for the bio, its first field; the other three
/// joined it when the page began saving them (BUG-427).
pub(crate) fn unsent_bio(state: &GuiState) -> bool {
    let shown = state.profile.own_profile.shown.as_ref().map(|(_, p)| p);
    let edited = |field: &str, was: Option<&str>| match was {
        Some(w) => field.trim() != w.trim(),
        None => !field.trim().is_empty(),
    };
    edited(&state.profile.profile_network_bio, shown.map(|p| p.bio.as_str()))
        || edited(&state.profile.profile_pronouns, shown.map(|p| p.pronouns.as_str()))
        || edited(&state.profile.profile_location, shown.map(|p| p.location.as_str()))
        || edited(&state.profile.profile_website, shown.map(|p| p.website.as_str()))
        || links_edited(state, shown)
}

/// Whether the Social links (or the "I'm live" switch) no longer say what the last copy shown said,
/// or say anything when none was shown (2026-11-29). Compared as both apps write the two sets, so a
/// copy written by the website reads the same as the same links here.
fn links_edited(state: &GuiState, shown: Option<&ServerProfile>) -> bool {
    let was = shown.map_or_else(|| ("{}".to_string(), "{}".to_string()), |p| super::profile_links::copy_texts(&p.socials, &p.socials_for_friends));
    state.profile.profile_links.texts() != was
}

/// Show `copy` on the Profile page: its bio, picture and directory choice go into the fields that
/// still hold what the last copy shown said (or are empty when none was), so an unsaved edit stays.
fn show(state: &mut GuiState, server: &str, copy: &ServerProfile) {
    let before = state.profile.own_profile.shown.as_ref().map(|(_, p)| p.clone());
    let untouched = |field: &str, was: Option<&str>| match was {
        Some(w) => field.trim() == w.trim(),
        None => field.trim().is_empty(),
    };
    if untouched(&state.profile.profile_network_bio, before.as_ref().map(|p| p.bio.as_str())) {
        state.profile.profile_network_bio = copy.bio.clone();
    }
    if untouched(&state.profile.profile_network_avatar, before.as_ref().map(|p| p.avatar_url.as_str())) {
        state.profile.profile_network_avatar = copy.avatar_url.clone();
    }
    if untouched(&state.profile.profile_pronouns, before.as_ref().map(|p| p.pronouns.as_str())) {
        state.profile.profile_pronouns = copy.pronouns.clone();
    }
    if untouched(&state.profile.profile_location, before.as_ref().map(|p| p.location.as_str())) {
        state.profile.profile_location = copy.location.clone();
    }
    if untouched(&state.profile.profile_website, before.as_ref().map(|p| p.website.as_str())) {
        state.profile.profile_website = copy.website.clone();
    }
    // The links and "I'm live": untouched, they take this copy; edited here, the edit and this copy
    // are put together link by link (`profile_links::merge_three`, the critic's review of
    // 2026-11-29): a link this device left alone follows the copy (a link another device moved to
    // friends only stays there), and each link moved, added or removed here keeps this device's edit.
    if !links_edited(state, before.as_ref()) {
        state.profile.profile_links.take(&copy.socials, &copy.socials_for_friends);
    } else {
        let base = before.as_ref().map_or(("{}", "{}"), |b| (b.socials.as_str(), b.socials_for_friends.as_str()));
        let local = state.profile.profile_links.texts();
        let (public, friends) = humanity_protocol::profile_links::merge_three(base, (&local.0, &local.1), (&copy.socials, &copy.socials_for_friends));
        state.profile.profile_links.take(&public, &friends);
    }
    // Untouched when it still says what the last copy said, or the box's default (unticked, as a
    // server keeps someone who never chose) when none was shown.
    let listed_before = before.as_ref().map(|p| listed_in(&p.privacy)).unwrap_or(false);
    if state.profile.profile_directory_listed == listed_before {
        state.profile.profile_directory_listed = listed_in(&copy.privacy);
    }
    // Each Friends only box the same way: untouched while it says what the last copy said (or its
    // default when none was shown), then it takes this copy's word (or the default for no word).
    let was = before.as_ref().map_or_else(FriendsOnly::default, |p| FriendsOnly::of_map(&p.privacy));
    let now = FriendsOnly::of_map(&copy.privacy);
    for i in 0..3 {
        if state.profile.own_profile.friends_only.0[i] == was.0[i] {
            state.profile.own_profile.friends_only.0[i] = now.0[i];
        }
    }
    state.profile.own_profile.shown = Some((server.to_string(), copy.clone()));
}

/// `privacy_with_directory`, then each of pronouns, location and website as this device's Friends
/// only boxes say: the word `"private"` or `"public"`, always written, so the choice is kept and a
/// server and the website can tell it from never choosing (whose default is `FRIENDS_ONLY_BY_DEFAULT`).
pub(crate) fn privacy_for_save(server_privacy: &str, listed: bool, friends_only: FriendsOnly) -> String {
    let mut map: Value = serde_json::from_str(&privacy_with_directory(server_privacy, listed)).expect("an object");
    let obj = map.as_object_mut().expect("an object");
    for (i, field) in profile_copy::FIELDS_FOR_FRIENDS.iter().enumerate() {
        let word = if friends_only.0[i] { "private" } else { "public" };
        obj.insert((*field).into(), Value::String(word.into()));
    }
    map.to_string()
}

/// The server's privacy map with only the directory choice set from this device, as a word:
/// `"listed"` or `"unlisted"` (`profile_copy::DIRECTORY_LISTED`, `DIRECTORY_UNLISTED`), always
/// written, so a server can tell a choice from never choosing; only `"listed"` lists (BUG-241,
/// 2026-11-03: listed used to take the key out, which a server now reads as never chose).
/// Anything else in it (a per-field choice made on the website) stays.
pub(crate) fn privacy_with_directory(server_privacy: &str, listed: bool) -> String {
    let mut map = serde_json::from_str::<serde_json::Value>(server_privacy)
        .ok()
        .filter(|v| v.is_object())
        .unwrap_or_else(|| serde_json::json!({}));
    let obj = map.as_object_mut().expect("an object");
    let word = if listed { profile_copy::DIRECTORY_LISTED } else { profile_copy::DIRECTORY_UNLISTED };
    obj.insert("directory".into(), serde_json::Value::String(word.into()));
    map.to_string()
}

/// The fields of the profile this device edits (the Profile page's Network Profile section), and
/// who sees pronouns, location and website.
pub(crate) struct Mine<'a> {
    pub bio: &'a str,
    pub avatar: &'a str,
    pub pronouns: &'a str,
    pub location: &'a str,
    pub website: &'a str,
    pub friends_only: FriendsOnly,
    /// The Social links as the two sets a save sends, `(socials, socials_for_friends)`, with the
    /// "I'm live" time in the one holding a stream link (pages/profile_links.rs, 2026-11-29).
    pub links: (String, String),
}

impl<'a> Mine<'a> {
    /// What the Profile page's fields hold now.
    pub(crate) fn of(state: &'a GuiState) -> Self {
        Self {
            bio: &state.profile.profile_network_bio,
            avatar: &state.profile.profile_network_avatar,
            pronouns: &state.profile.profile_pronouns,
            location: &state.profile.profile_location,
            website: &state.profile.profile_website,
            friends_only: state.profile.own_profile.friends_only,
            links: state.profile.profile_links.texts(),
        }
    }
}

/// Why the server would refuse a whole save holding `value` as the field `field` ("bio",
/// "avatar", "pronouns", "location", "website"), in words for beside its box, or None. The relay's
/// own rules (handlers/profile.rs `handle_profile_update`, storage/profile.rs
/// `save_profile_extended`), with the limits both apps and both servers share
/// (`profile_copy`), checked on the trimmed value as the relay trims it: one bad field refuses the
/// WHOLE update there, the privacy choices and "Accept files from" with it (2026-11-28, the review
/// of BUG-427: a website typed without https:// silently undid a directory choice).
pub(crate) fn field_problem(field: &str, value: &str) -> Option<String> {
    use humanity_core::i18n::{t, tf};
    let v = value.trim();
    if v.is_empty() {
        return None;
    }
    if field != "bio" && v.contains('\n') {
        return Some(t("profile.check_line_break").to_string());
    }
    let chars = |max: usize| (v.chars().count() > max).then(|| tf("profile.check_too_long", &[("n", &v.chars().count()), ("max", &max)]));
    let link = |max: usize| {
        if v.len() > max {
            Some(tf("profile.check_link_too_long", &[("n", &v.len()), ("max", &max)]))
        } else if !v.starts_with("https://") {
            Some(t("profile.check_https").to_string())
        } else {
            None
        }
    };
    match field {
        "bio" => chars(profile_copy::BIO_MAX_CHARS),
        "pronouns" => chars(profile_copy::PRONOUNS_MAX_CHARS),
        "location" => chars(profile_copy::LOCATION_MAX_CHARS),
        "website" => link(profile_copy::WEBSITE_MAX_BYTES),
        "avatar" => link(profile_copy::PICTURE_LINK_MAX_BYTES),
        _ => None,
    }
}

/// The page's name for a field `field_problem` knows.
fn field_name(field: &str) -> &'static str {
    use humanity_core::i18n::t;
    match field {
        "bio" => t("profile.bio_label"),
        "avatar" => t("profile.avatar_label"),
        "pronouns" => t("profile.pronouns_label"),
        "location" => t("profile.location_label"),
        "links" => t("profile_links.title"),
        _ => t("profile.website_label"),
    }
}

/// The names of the fields a save went without, joined for a sentence, or None.
fn left_out_words(fields: &[&'static str]) -> Option<String> {
    (!fields.is_empty()).then(|| fields.iter().map(|f| field_name(f)).collect::<Vec<_>>().join(humanity_core::i18n::t("common.list_separator")))
}

/// What this device's save may send: `Mine::of(state)` with each field the server would refuse as
/// typed (`field_problem`) swapped for what `copy` holds, so the rest of the save (the directory
/// choice, the Friends only choices, a waiting "Accept files from") is never refused for it; and
/// the fields left out, for the note that says so. The words typed stay in their boxes, saying why.
pub(crate) fn checked_mine<'a>(state: &'a GuiState, copy: &'a ServerProfile) -> (Mine<'a>, Vec<&'static str>) {
    let mut mine = Mine::of(state);
    let mut left_out = Vec::new();
    for (field, typed, held) in [
        ("bio", &mut mine.bio, copy.bio.as_str()),
        ("avatar", &mut mine.avatar, copy.avatar_url.as_str()),
        ("pronouns", &mut mine.pronouns, copy.pronouns.as_str()),
        ("location", &mut mine.location, copy.location.as_str()),
        ("website", &mut mine.website, copy.website.as_str()),
    ] {
        if field_problem(field, typed).is_some() {
            *typed = held;
            left_out.push(field);
        }
    }
    // The links as one field (2026-11-29): a set the server would refuse goes as the server holds
    // it (as both apps write it, so a set in a shape from before goes as none).
    let (public, friends) = &mine.links;
    use humanity_protocol::profile_links::{both_refusal, refusal};
    if refusal(public).is_some() || refusal(friends).is_some() || both_refusal(public, friends).is_some() {
        mine.links = super::profile_links::copy_texts(&copy.socials, &copy.socials_for_friends);
        left_out.push("links");
    }
    (mine, left_out)
}

/// The whole profile update: `mine` from this device, every other field from `server`, and
/// `server`'s privacy map with the directory choice `listed` and `mine`'s Friends only choices.
/// `accepts_files` goes only while a choice made on this device waits (`accept`); left out, the
/// server keeps the stored word. The links are this device's since 2026-11-29 (the Social links
/// section saves them): both sets, public and kept for friends, with `server`'s two sets as what the
/// edit started from (`links_base`; the page's links were put together with that copy when it was
/// shown), so the server puts them together link by link with anything another device saved since
/// (the relay's storage/profile.rs `save_profile_as`, the second critic's review).
pub(crate) fn whole_update(server: &ServerProfile, mine: &Mine, listed: bool, accept: Option<&str>) -> serde_json::Value {
    let (base_public, base_friends) = super::profile_links::copy_texts(&server.socials, &server.socials_for_friends);
    let mut f = serde_json::json!({
        "type": "profile_update",
        "bio": mine.bio.trim(),
        "socials": mine.links.0,
        "socials_for_friends": mine.links.1,
        "links_base": { "socials": base_public, "socials_for_friends": base_friends },
        "avatar_url": mine.avatar.trim(),
        "banner_url": server.banner_url,
        "pronouns": mine.pronouns.trim(),
        "location": mine.location.trim(),
        "website": mine.website.trim(),
        "privacy": privacy_for_save(&server.privacy, listed, mine.friends_only),
    });
    if let Some(word) = accept {
        f["accepts_files"] = word.into();
    }
    f
}

/// The update `pump` sends for the server the app is on, from its copy: this device's bio,
/// picture, pronouns, location and website as they stand (each the server would refuse left as
/// the copy holds it, `checked_mine`), the directory and Friends only choices, and a waiting
/// "Accept files from".
pub(crate) fn save_frame(state: &GuiState, copy: &ServerProfile) -> serde_json::Value {
    let prefs = &state.prefs.settings.files_in_messages;
    let accept = prefs.accept_unsent.then(|| prefs.accept_from.word());
    let (mine, _) = checked_mine(state, copy);
    whole_update(copy, &mine, state.profile.profile_directory_listed, accept)
}

/// The name this app's socket is signed in under on the server it is on: the one the server settled
/// on (its own entry of `peer_list`, `note_settled_name`), which is the name offered unless that was
/// empty or a placeholder and the key is known by another (the relay's `live_conns::settled_name`);
/// the name offered until the list comes. Empty with no socket. (2026-11-29, the second critic's
/// review: the offered name was read, so a socket offered "DesktopUser_1234" and settled on the
/// person's own name was told it could not save, and its own copy, which names the settled name,
/// was never taken.)
pub(crate) fn socket_name(state: &GuiState) -> String {
    let Some(offered) = state.chat.ws_client.as_ref().map(|c| c.user_name()) else { return String::new() };
    match &state.profile.own_profile.settled {
        Some((server, was_offered, settled)) if was_offered == offered && *server == current_server(state) => settled.clone(),
        _ => offered.to_string(),
    }
}

/// Keep the name the server settled this socket on, from this person's own entry of `peer_list`.
/// Another entry, or none, changes nothing.
pub(crate) fn note_settled_name(state: &mut GuiState, peer_list: &Value) {
    let me = state.profile.profile_public_key.as_str();
    let settled = peer_list
        .get("peers")
        .and_then(Value::as_array)
        .and_then(|peers| peers.iter().find(|p| p.get("public_key").and_then(Value::as_str) == Some(me)))
        .and_then(|p| p.get("display_name"))
        .and_then(Value::as_str)
        .filter(|n| !n.is_empty())
        .map(str::to_string);
    if let (Some(settled), Some(offered)) = (settled, state.chat.ws_client.as_ref().map(|c| c.user_name().to_string())) {
        state.profile.own_profile.settled = Some((current_server(state), offered, settled));
    }
}

/// The name this app's socket is signed in under (`socket_name`), when it is a placeholder nobody
/// owns (the relay's `live_conns::is_placeholder_name`: "Player", "Anonymous", "DesktopUser_" and
/// digits): a server refuses a profile save under one.
pub(crate) fn placeholder_socket_name(state: &GuiState) -> Option<String> {
    let name = Some(socket_name(state)).filter(|n| !n.is_empty())?;
    crate::relay::handlers::live_conns::is_placeholder_name(&name).then_some(name)
}

/// Ask for the person's profile to be saved on the server the app is on (the Profile page, a
/// privacy choice, "Accept files from"). `pump` sends it.
pub(crate) fn want_save(state: &mut GuiState) {
    state.profile.own_profile.wanted = Some(current_server(state));
}

/// Every frame: show a copy new to the Profile page, ask a server for the person's own copy when it
/// has sent none, keep "Accept files from" in step, and send a wanted save when it may go.
pub(crate) fn pump(state: &mut GuiState) {
    let server = current_server(state);
    let connected = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) && state.chat.ws_identified;
    if server.is_empty() {
        return;
    }
    // Signed in under a placeholder name ("Player", "DesktopUser_1234"): a server keeps no profile
    // under it (2026-11-29, the critic's review: its one row was shared by everyone using the name),
    // so nothing is asked for or sent, and a save says why and what to do.
    if let Some(name) = placeholder_socket_name(state) {
        if state.profile.own_profile.wanted.take().is_some() {
            state.profile.profile_network_saved_note = humanity_core::i18n::tf("profile.placeholder_name", &[("name", &name)]);
        }
        return;
    }
    // A sent save never answered: the server turned it down.
    if state.profile.own_profile.awaiting_echo.as_ref().is_some_and(|(_, at)| at.elapsed() >= ECHO_WAIT) {
        state.profile.own_profile.awaiting_echo = None;
        state.profile.profile_network_saved_note = NOT_TAKEN.to_string();
    }
    // A wanted save for a server the app has left is dropped (the person was looking at that one).
    if state.profile.own_profile.wanted.as_ref().is_some_and(|w| *w != server) {
        state.profile.own_profile.wanted = None;
    }
    let Some(copy) = state.profile.own_profile.copies.get(&server).cloned() else {
        let due = state.profile.own_profile.asked.get(&server).is_none_or(|t| t.elapsed() >= ASK_AGAIN);
        if connected && due {
            let name = socket_name(state);
            if let Some(client) = state.chat.ws_client.as_ref() {
                if !name.is_empty() {
                    client.send(&serde_json::json!({ "type": "profile_request", "name": name }).to_string());
                    state.profile.own_profile.asked.insert(server, Instant::now());
                }
            }
        }
        return;
    };
    if state.profile.own_profile.shown.as_ref().is_none_or(|(s, p)| *s != server || *p != copy) {
        show(state, &server, &copy);
    }
    crate::gui::pages::files::in_messages::sync_accepts(state);
    if state.profile.own_profile.wanted.is_none() || !connected {
        return;
    }
    if state.profile.own_profile.last_sent.get(&server).is_some_and(|t| t.elapsed() < SEND_GAP) {
        return;
    }
    // Step F's recovery-phrase guard on the fields this sends: holding the phrase, nothing goes.
    let mut fields = vec![
        state.profile.profile_network_bio.clone(),
        state.profile.profile_network_avatar.clone(),
        state.profile.profile_pronouns.clone(),
        state.profile.profile_location.clone(),
        state.profile.profile_website.clone(),
    ];
    // Every link's address too (2026-11-29): a recovery phrase pasted into one never leaves.
    fields.extend(state.profile.profile_links.links.iter().map(|l| l.url.clone()));
    let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
    if crate::engine::warnings::guard_stops(state, &field_refs) {
        state.profile.own_profile.wanted = None;
        state.profile.profile_network_saved_note = "Not saved: a profile field holds your recovery phrase.".to_string();
        return;
    }
    let frame = save_frame(state, &copy).to_string();
    let left_out = checked_mine(state, &copy).1;
    if let Some(client) = state.chat.ws_client.as_ref() {
        client.send(&frame);
    }
    state.profile.own_profile.wanted = None;
    state.profile.own_profile.last_sent.insert(server.clone(), Instant::now());
    state.profile.own_profile.awaiting_echo = Some((server, Instant::now()));
    // Said on the Profile page and on the Privacy page, wherever the save was asked for.
    state.profile.profile_network_saved_note = match left_out_words(&left_out) {
        Some(fields) => humanity_core::i18n::tf("profile.saving_without", &[("fields", &fields)]),
        None => "Saving to the server...".to_string(),
    };
    state.profile.own_profile.left_out = left_out;
}

#[cfg(test)]
#[path = "own_profile_tests.rs"]
mod tests;
