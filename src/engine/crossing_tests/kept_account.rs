//! A NEW ACCOUNT IS STILL THERE THE NEXT DAY (2027-01-01, docs/design/first-hour-2027-01.md row 28): the
//! first window makes it, the app closes, the app opens, and the same person is online without a word
//! typed. Through the files the app writes, this build's own start, and a real relay on loopback; only the
//! computer's key store is stood in for, since a test never writes the real one.

use crate::config::{identity_file, AppConfig};
use crate::gui::pages::title::begin;
use crate::gui::GuiState;
use humanity_core::auto_unlock::{AutoUnlockMode, KeychainSlot, SecretStore};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The computer's key store, stood in for. It outlives the app, as the real one does.
#[derive(Default)]
struct Computer {
    kept: HashMap<String, [u8; 32]>,
}

fn entry(slot: KeychainSlot, who: &str) -> String {
    format!("{slot:?}/{who}")
}

impl SecretStore for Computer {
    fn stash(&mut self, slot: KeychainSlot, who: &str, secret: &[u8; 32]) -> Result<(), String> {
        self.kept.insert(entry(slot, who), *secret);
        Ok(())
    }
    fn load(&mut self, slot: KeychainSlot, who: &str) -> Result<Option<[u8; 32]>, String> {
        Ok(self.kept.get(&entry(slot, who)).copied())
    }
    fn clear(&mut self, slot: KeychainSlot, who: &str) -> Result<(), String> {
        self.kept.remove(&entry(slot, who));
        Ok(())
    }
}

/// A whole relay on loopback; its address.
async fn relay() -> String {
    let state = Arc::new(crate::relay::relay::RelayState::new(crate::relay::storage::Storage::open_temp("kept_account")));
    let app = crate::relay::build_router(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bound = listener.local_addr().unwrap();
    // The address it answers to, which the app's sign-in names (relay/audience.rs).
    let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(bound));
    tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap() });
    format!("http://127.0.0.1:{}", bound.port())
}

/// The app running until its server took its sign-in, the way its frames do it: dialling by itself, then
/// acting on what arrives. False when it is not online within 30 seconds.
async fn online(state: &mut GuiState) -> bool {
    let until = Instant::now() + Duration::from_secs(30);
    let mut asked = Vec::new();
    while Instant::now() < until {
        state.auto_connect();
        let (me, heard) = match state.chat.ws_client.as_mut() {
            Some(ws) => (ws.user_name().to_string(), ws.poll_messages()),
            None => Default::default(),
        };
        for frame in heard.iter().filter_map(|m| serde_json::from_str(m).ok()) {
            crate::engine::frame_ws_poll::on_frame(state, &frame, &me, 0.0, &mut asked);
        }
        if state.chat.ws_identified {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    false
}

/// The app closed: its settings and its identity on disk, in `dir`, and nothing else left of it.
fn close(state: GuiState, dir: &std::path::Path) -> std::path::PathBuf {
    let config = dir.join("config.json");
    std::fs::write(&config, serde_json::to_string_pretty(&AppConfig::from_gui_state(&state)).unwrap()).unwrap();
    identity_file::save_at(&identity_file::path_beside(&config), &identity_file::Identity::of_state(&state), "the test").unwrap();
    config
}

/// The app opened: what it reads from its files, and what it asks the computer for.
fn open(config: &std::path::Path, computer: &mut Computer) -> GuiState {
    let mut state = GuiState::default();
    AppConfig::load_from(config).expect("the app finds its files").start_in(computer, &mut state);
    state
}

fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("hum_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// ONE NAME, ONE PRESS, THE APP CLOSED AND OPENED: the same account, online, and nothing was typed or asked.
///
/// Seen red 2027-01-01 with the key the computer's store gives back not opened at the start: "the account is locked
/// or gone the next day".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_next_day_the_same_account_is_online_without_a_word_typed() {
    crate::config::keep_saves_off_disk();
    let (server, dir, mut computer) = (relay().await, folder("next_day"), Computer::default());

    let mut first = GuiState::default();
    first.servers.server_url = server.clone();
    first.profile.user_name = "Ada".into();
    begin::join_in(&mut computer, true, &mut first);
    assert!(!first.identity.passphrase_needed, "a passphrase is asked for over a new account");
    crate::gui::pages::title::finish_onboarding(&mut first, begin::First::Look);
    let me = first.profile.profile_public_key.clone();
    assert!(online(&mut first).await, "the new account does not get online at all: {:?}", first.chat.ws_status);
    let config = close(first, &dir);

    // Nothing that opens the account lies in the files: its key, in hex or in base64.
    use base64::Engine;
    let key = computer.kept[&entry(KeychainSlot::Seed, &me)];
    for file in std::fs::read_dir(&dir).unwrap().flatten() {
        let text = std::fs::read_to_string(file.path()).unwrap();
        let held = text.contains(&hex::encode(key)) || text.contains(&base64::engine::general_purpose::STANDARD.encode(key));
        assert!(!held, "{:?} holds the account's key in plain text", file.file_name());
    }

    let mut next = open(&config, &mut computer);
    assert!(next.identity.identity_keys.is_some(), "the account is locked or gone the next day");
    assert_eq!(next.profile.profile_public_key, me, "another account the next day");
    assert!(!next.identity.passphrase_needed && next.identity.unlock_alert.is_none(), "something is asked at the start");
    assert!(next.shell.onboarding_complete, "the first window comes again");
    assert!(online(&mut next).await, "the same account does not get online the next day: {:?}", next.chat.ws_status);
    assert_eq!(next.profile.user_name, "Ada");
    let _ = std::fs::remove_dir_all(&dir);
}

/// AFTER AN UPDATE: another version of the app, the same files and the same key store. The files are written
/// out here as this version leaves them, letter for letter: a later version that reads them any other way
/// loses every account made before it, and fails here. (The entry's name in the real key store is held by
/// `the_desktop_account_name_never_panics` in humanity_core::auto_unlock.)
///
/// Seen red 2027-01-01 with that key not opened at the start: "the account is gone after an update".
#[test]
fn an_update_finds_the_account_as_the_version_before_left_it() {
    crate::config::keep_saves_off_disk();
    let (dir, mut computer) = (folder("update"), Computer::default());
    let mut made = GuiState::default();
    made.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[9; 32]);
    made.apply_pq_identity();
    let me = made.profile.profile_public_key.clone();
    computer.stash(KeychainSlot::Seed, &me, &[9; 32]).unwrap();
    let config = dir.join("config.json");
    std::fs::write(&config, r#"{"user_name":"Ada","server_url":"https://united-humanity.us","completed_onboarding":true}"#).unwrap();
    std::fs::write(dir.join("identity.json"), format!(r#"{{"public_key_hex":"{me}","auto_unlock_mode":"keychain"}}"#)).unwrap();

    let after = open(&config, &mut computer);
    assert!(after.identity.identity_keys.is_some(), "the account is gone after an update");
    assert_eq!(after.profile.profile_public_key, me);
    assert!(after.identity.kept_by_device_alone() && !after.identity.passphrase_needed, "the update asks for something");
    assert!(after.may_auto_connect(), "the account does not go online by itself after an update");
    let _ = std::fs::remove_dir_all(&dir);
}

/// WHOEVER CHOSE A PASSPHRASE KEEPS IT: the next version neither opens that account by itself nor hands its
/// key to the computer.
///
/// Seen red 2027-01-01 with the sealed key dropped at the start: "what the passphrase opens is not what it was".
#[test]
fn an_account_behind_a_passphrase_stays_behind_it() {
    crate::config::keep_saves_off_disk();
    let (dir, mut computer) = (folder("passphrase"), Computer::default());
    let config = dir.join("config.json");
    std::fs::write(&config, r#"{"user_name":"Ada","server_url":"https://united-humanity.us","completed_onboarding":true}"#).unwrap();
    let (sealed, salt, rounds) = crate::config::encrypt_private_key(&[9; 32], "three plain words").unwrap();
    let held = serde_json::json!({ "public_key_hex": "ab".repeat(40), "encrypted_private_key": sealed, "key_salt": salt, "key_iterations": rounds });
    std::fs::write(dir.join("identity.json"), held.to_string()).unwrap();

    let after = open(&config, &mut computer);
    assert!(after.identity.identity_keys.is_none(), "an account behind a passphrase opened by itself");
    assert_eq!(after.identity.auto_unlock_mode, AutoUnlockMode::AlwaysPrompt);
    assert_eq!(after.identity.encrypted_private_key, sealed, "what the passphrase opens is not what it was");
    assert!(computer.kept.is_empty(), "the computer was given the key of an account behind a passphrase");
    assert!(!after.may_auto_connect(), "a locked account goes online");
    let _ = std::fs::remove_dir_all(&dir);
}
