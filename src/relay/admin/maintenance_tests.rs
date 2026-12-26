//! Cleaning up: what goes, what stays, and what the answer says.

use super::*;
use crate::relay::storage::Storage;
use humanity_protocol::chat_access::PostLevel;

fn state(tag: &str) -> Arc<RelayState> {
    let st = Arc::new(RelayState::new(Storage::open_temp(&format!("maintenance_{tag}"))));
    for id in ["general", "garden"] {
        st.db.create_channel(id, id, None, "test", PostLevel::Members).unwrap();
        for ts in 1..=3 {
            let line = RelayMessage::Chat { from: "mia".into(), from_name: Some("Mia".into()), content: format!("line {ts}"), timestamp: ts, signature: None, channel: id.into(), reply_to: None, thread_count: None, message_id: None };
            st.db.store_message_in_channel(&line, id).unwrap();
        }
    }
    st.db.set_role("ada", "admin").unwrap();
    st
}

fn lines(st: &RelayState, id: &str) -> usize {
    st.db.load_channel_messages(id, 50).unwrap().len()
}

fn ada() -> Caller {
    Caller { key: "ada".into(), role: "admin".into() }
}

fn channel(id: &str) -> Inputs {
    Inputs(json!({ "channel": id }).as_object().cloned().unwrap())
}

/// EMPTYING ONE CHANNEL leaves the others alone, says how many messages went, and refuses a channel that is not
/// here instead of saying that nothing was in it.
#[tokio::test]
async fn one_channel_is_emptied_and_the_others_stay() {
    let st = state("one");
    let ran = wipe(st.clone(), ada(), channel("#garden")).await.unwrap();
    assert_eq!(ran.message, "#garden is empty now: 3 messages deleted.");
    assert_eq!((lines(&st, "garden"), lines(&st, "general")), (0, 3));
    let why = wipe(st.clone(), ada(), channel("gardn")).await.unwrap_err();
    assert_eq!(why.status, axum::http::StatusCode::NOT_FOUND, "{}", why.message);
    assert_eq!(wipe_all(st.clone(), ada(), Inputs::default()).await.unwrap().data["gone"], 3);
    assert_eq!(lines(&st, "general"), 0);
}

/// THE CHAT'S COMMANDS DO THE SAME in the channel they are typed in, for admins only, and are in the admin log.
#[tokio::test]
async fn the_chat_commands_do_the_same_and_are_logged() {
    let st = state("chat");
    assert!(command(&st, "mia", "/wipe", "garden").await.starts_with("Only admins"));
    assert_eq!(lines(&st, "garden"), 3, "a member empties nothing");
    command(&st, "ada", "/wipe", "garden").await;
    assert_eq!((lines(&st, "garden"), lines(&st, "general")), (0, 3));
    command(&st, "ada", "/wipe-all", "garden").await;
    assert_eq!(lines(&st, "general"), 0);
    let log: Vec<String> = st.db.admin_log_recent(9).unwrap().into_iter().map(|r| r.action).collect();
    assert!(log.contains(&"maintenance.wipe".to_string()) && log.contains(&"maintenance.wipe_all".to_string()), "{log:?}");
}

/// FREEING UNUSED NAMES says whose in the answer, and in the log only how many.
#[tokio::test]
async fn the_unused_names_are_freed_and_the_log_names_nobody() {
    let st = state("names");
    st.db.register_name("Mia", "mia").unwrap();
    let ran = names_cleanup(st.clone(), ada(), Inputs::default()).await.unwrap();
    assert!(ran.message.contains("Mia") && ran.data["freed"] == 1, "{}", ran.message);
    assert_eq!(ran.log.as_deref(), Some("Freed 1 unused name(s)."));
    let again = names_cleanup(st, ada(), Inputs::default()).await.unwrap();
    assert!(again.message.starts_with("Nothing to do"), "{}", again.message);
}
