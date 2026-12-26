//! Who may join, through the registry and through the chat's commands.

use super::*;
use crate::relay::storage::Storage;

fn state(tag: &str) -> Arc<RelayState> {
    let st = Arc::new(RelayState::new(Storage::open_temp(&format!("registration_{tag}"))));
    st.db.set_role("ada", "admin").unwrap();
    st.db.set_role("mo", "mod").unwrap();
    st
}

fn by(key: &str, role: &str) -> Caller {
    Caller { key: key.into(), role: role.into() }
}

fn inputs(v: Value) -> Inputs {
    Inputs(v.as_object().cloned().unwrap())
}

/// SIGN-UPS ARE CLOSED AND OPENED BY SAYING WHICH, the answer says how it stands now, everybody is told once, and
/// it is kept for the next start. Somebody closing them by hand takes them out of the server's own hands.
#[tokio::test]
async fn sign_ups_close_and_open_and_the_answer_says_which() {
    let st = state("open");
    let mut heard = st.broadcast_tx.subscribe();
    let ada = || by("ada", "admin");
    assert_eq!(status(st.clone(), ada(), Inputs::default()).await.unwrap().data["open"], true, "a new server is open");
    *st.auto_lockdown.write().await = true;
    let ran = open(st.clone(), ada(), inputs(json!({ "open": false }))).await.unwrap();
    assert_eq!((ran.data["open"].as_bool(), ran.data["by_itself"].as_bool()), (Some(false), Some(false)));
    assert!(*st.lockdown.read().await, "nobody new gets in");
    assert_eq!(st.db.get_state("lockdown").unwrap().as_deref(), Some("true"), "and it is kept");
    open(st.clone(), ada(), inputs(json!({ "open": false }))).await.unwrap();
    let told = std::iter::from_fn(|| heard.try_recv().ok()).filter(|m| matches!(m, RelayMessage::System { message } if message.contains("can't join"))).count();
    assert_eq!(told, 1, "said once, however often it is pressed");
    assert_eq!(open(st.clone(), ada(), inputs(json!({ "open": true }))).await.unwrap().data["open"], true);
    assert!(!*st.lockdown.read().await);
}

/// THE CHAT'S COMMANDS DO THE SAME, for the same people, and are in the admin log; the log never holds a code.
#[tokio::test]
async fn the_chat_commands_do_the_same_and_are_logged() {
    let st = state("chat");
    assert!(command(&st, "ned", "/lockdown").await.starts_with("Only admins"));
    assert!(command(&st, "mo", "/lockdown").await.starts_with("Only admins"));
    assert!(command(&st, "ned", "/invite").await.starts_with("Only admins and mods"));
    assert!(st.db.admin_log_recent(9).unwrap().is_empty(), "a refused command is no admin's action");
    command(&st, "ada", "/lockdown").await;
    assert!(*st.lockdown.read().await, "typed once, it closes");
    command(&st, "ada", "/lockdown").await;
    assert!(!*st.lockdown.read().await, "typed again, it opens");
    let said = command(&st, "mo", "/invite").await;
    let code = said.trim_start_matches("Invite code: ").split('.').next().unwrap().to_string();
    assert!(st.db.redeem_invite_code(&code, "newcomer").unwrap(), "the code lets one person in: {said}");
    assert!(!st.db.redeem_invite_code(&code, "another").unwrap(), "one");
    let log = st.db.admin_log_recent(9).unwrap();
    assert_eq!(log.iter().filter(|r| r.action == "registration.open").count(), 2);
    assert!(log.iter().any(|r| r.action == "registration.invite") && !log.iter().any(|r| r.summary.contains(&code)), "the code is in no log");
}
