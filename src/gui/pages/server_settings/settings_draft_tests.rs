// Child of pages/server_settings/settings_draft.rs: the working copy, what a Save sends, and what another
// admin's change does to it.

use super::*;
use crate::net::ws_client::WsClient;

fn real() -> ServerSettings {
    let mut s = ServerSettings::default();
    s.dm_mailbox_ttl_days = 365;
    s.message_keep_minutes = 90;
    s
}

/// The page with `saved` from the server and `draft` over it.
fn state_with(saved: ServerSettings, draft: ServerSettings) -> GuiState {
    let mut state = GuiState::default();
    state.servers.server_settings = Some(saved);
    state.servers.server_settings_draft = Some(draft);
    state
}

/// Before the server's answer there is no working copy, so the page shows no form and nothing can be saved:
/// Save wrote every default back, and the relay's expiry pass then applied a lowered mailbox or retention
/// window at once. Once the settings arrive the copy is made from them.
///
/// Seen red 2026-10-04 with the page's old seeding (from the settings, or from defaults before they came):
/// "the page made its working copy from defaults before the server's settings arrived".
#[test]
fn the_page_never_edits_defaults_as_if_they_were_the_servers_settings() {
    assert_eq!(page_draft(None, None), None, "the page made its working copy from defaults before the server's settings arrived");
    assert_eq!(page_draft(Some(&ServerSettings::default()), None), None, "a working copy with no settings under it was shown");
    assert_eq!(page_draft(None, Some(&real())), Some(real()), "the working copy was not made from the server's settings");
    let mut edited = real();
    edited.server_name = "Mine".into();
    assert_eq!(page_draft(Some(&edited), Some(&real())), Some(edited), "unsaved edits were dropped");
}

/// WHEN SETTINGS ARRIVE, every field without an edit follows them and an edited one keeps its edit, so nothing
/// that is shown is older than the server's; and a topic says so when somebody else changed what is being
/// edited in it, until the edit is gone. Through the state, as the frame does it.
/// Seen red 2026-12-25 with what was typed taken for the server's once it was another's before.
#[test]
fn every_field_follows_the_server_until_it_is_edited() {
    let older = ServerSettings::default();
    let mut draft = older.clone();
    draft.server_name = "Mine".into();
    draft.dm_mailbox_ttl_days = 7;
    let mut state = state_with(older.clone(), draft);
    let arrives = |state: &mut GuiState, s: &ServerSettings| state.on_server_settings_state(&serde_json::json!({ "type": "server_settings_state", "settings": s }));
    let changed = |state: &GuiState| state.servers.server_settings_changed.iter().cloned().collect::<Vec<_>>();

    arrives(&mut state, &older);
    assert!(changed(&state).is_empty(), "a reconnect's answer changes nothing");

    // Another admin saved a mailbox time and a time for the rooms; the clock ran faster too.
    let mut now = real();
    now.world_time_scale = 24.0;
    now.updated_at = 5;
    arrives(&mut state, &now);
    let d = state.servers.server_settings_draft.clone().expect("the copy is kept");
    assert_eq!((d.server_name.as_str(), d.dm_mailbox_ttl_days), ("Mine", 7), "the edits are kept");
    assert_eq!((d.message_keep_minutes, d.world_time_scale), (90, 24.0), "the rest shows what the server has now");
    assert_eq!(changed(&state), ["dm_mailbox_ttl_days"], "only the edited one the other admin changed too is said");
    assert!(!edited(&d, &now, KEEP_ROOMS), "and what followed is no edit");

    arrives(&mut state, &now);
    assert_eq!(changed(&state), ["dm_mailbox_ttl_days"], "still said while the edit is there");
    put_back(&mut state, KEEP_MAIL);
    assert!(changed(&state).is_empty(), "and gone with it");
    assert_eq!(state.servers.server_settings_draft.as_ref().map(|d| (d.server_name.clone(), d.dm_mailbox_ttl_days)), Some(("Mine".into(), 365)), "Revert is the topic's own");

    // An edit that is what the server has now is none any more.
    now.server_name = "Mine".into();
    arrives(&mut state, &now);
    assert_eq!(state.servers.server_settings_draft, Some(now), "nothing is left to save");

    let mut none = BTreeSet::from(["server_name".to_string()]);
    assert_eq!(arrived(Some(older.clone()), None, &real(), &mut none), Some(real()), "a copy with nothing real under it is replaced");
    assert_eq!(arrived(None, Some(&older), &real(), &mut none), None, "and none stays none: the page makes it");
    assert!(none.is_empty());
}

/// A SAVE SENDS ITS OWN TOPIC'S FIELDS AND NO OTHERS, and the relay reads them; what was typed under another
/// heading stays, unsaved. With no connection nothing goes, what was typed stays, and the page says so.
/// Seen red 2026-12-25 with one more field in every message.
#[test]
fn a_save_sends_its_own_topics_fields_and_no_others() {
    let mut draft = real();
    draft.server_name = "Mine".into();
    draft.dm_mailbox_ttl_days = 7;
    let mut state = state_with(real(), draft.clone());

    assert!(!save(&mut state, NAME), "nothing goes without a connection");
    assert_eq!(state.servers.server_settings_draft, Some(draft), "and what was typed stays");
    assert_eq!(state.servers.server_settings_status, StatusLine::problem(t("server_settings.page.status_not_connected")));

    let (client, sent) = WsClient::recording();
    state.chat.ws_client = Some(client);
    assert!(save(&mut state, NAME));
    let frame: Value = serde_json::from_str(&sent.try_recv().expect("one message")).expect("JSON");
    assert!(sent.try_recv().is_err(), "and one only");
    let named: Vec<&str> = frame.as_object().expect("an object").keys().map(String::as_str).collect();
    let mut wanted = vec!["type", "server_name", "server_description"];
    wanted.sort_unstable();
    let mut named_sorted = named.clone();
    named_sorted.sort_unstable();
    assert_eq!(named_sorted, wanted, "its own fields and no others");
    assert_eq!(frame["server_name"], "Mine");
    assert!(!unsaved(&state, NAME) && unsaved(&state, KEEP_MAIL), "the other topic's edit is still there to save");
}

/// EVERY FORM'S FIELDS ARE SETTINGS THE SERVER HAS AND TAKES: each is a field of its record, and the update
/// that names it is read with it. (A field the relay did not know would be dropped without a word.)
/// Seen red 2026-12-25 with a field under a name the server has not.
#[test]
fn every_forms_fields_are_settings_the_server_takes() {
    let forms = [NAME, FILES_SPACE, KEEP_ROOMS, KEEP_MAIL, KEEP_ORG_MAIL, ERASED, SERVICES, MASTER, LOCAL_ROOM, MEDIA];
    let mut all = BTreeSet::new();
    for fields in forms {
        let frame = update_frame(&real(), fields);
        let read: crate::relay::relay::RelayMessage = serde_json::from_value(frame.clone()).expect("the relay reads it");
        let back = serde_json::to_value(&read).expect("and says it again");
        for f in fields {
            assert!(!frame[*f].is_null(), "{f} is a setting of the server's record");
            assert_eq!(back[*f], frame[*f], "{f} is read by the relay");
            assert!(all.insert(*f), "{f} is in one form only");
        }
    }
}

/// THE RELAY'S OWN WORDS SURVIVE: they are never read from a client, so a copy put back in part keeps them.
/// ONE STEP BACK: what is typed and not saved is dropped; with nothing typed the last Save is undone, by saving what was
/// there before it, once. A Save the server has not answered has nothing to undo yet.
/// Seen red 2026-12-25 with Undo still offered after it.
#[test]
fn a_save_is_taken_back_once() {
    let mut draft = real();
    draft.server_name = "Mine".into();
    let mut state = state_with(real(), draft.clone());
    let (client, sent) = WsClient::recording();
    state.chat.ws_client = Some(client);
    let names = || sent.try_iter().map(|f| serde_json::from_str::<Value>(&f).expect("JSON")["server_name"].clone()).collect::<Vec<_>>();

    assert!(save(&mut state, NAME) && !undoes(&state, NAME));
    assert_eq!(names(), ["Mine"]);
    state.on_server_settings_state(&serde_json::json!({ "type": "server_settings_state", "settings": draft }));
    assert!(undoes(&state, NAME) && !undoes(&state, KEEP_MAIL), "its own topic's only");

    state.servers.server_settings_draft.as_mut().expect("the copy").server_name = "Half ty".into();
    step_back(&mut state, NAME);
    assert_eq!((names(), unsaved(&state, NAME)), (vec![], false), "first what is typed goes, and nothing is sent");
    step_back(&mut state, NAME);
    assert_eq!(names(), [real().server_name], "then the Save");
    state.on_server_settings_state(&serde_json::json!({ "type": "server_settings_state", "settings": real() }));
    step_back(&mut state, NAME);
    assert!(names().is_empty() && !undoes(&state, NAME), "and that is all");
}

/// Seen red 2026-12-25 with the server's note thrown away.
#[test]
fn the_relays_own_words_stay_with_the_copy() {
    let mut saved = real();
    saved.media_members_note = "Only members see them.".into();
    let mut draft = saved.clone();
    draft.server_name = "Mine".into();
    let mut state = state_with(saved.clone(), draft);
    put_back(&mut state, NAME);
    assert_eq!(state.servers.server_settings_draft, Some(saved));
}
