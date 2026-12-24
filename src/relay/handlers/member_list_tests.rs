//! What each person is sent of the member list (member_list.rs): whole once, then only changes.

use std::sync::Arc;

use super::{came_or_went, tell_changes, whole};
use crate::relay::relay::{Peer, RelayMessage, RelayState, UserInfo};
use crate::relay::storage::Storage;

fn fresh_state(tag: &str) -> Arc<RelayState> {
    Arc::new(RelayState::new(Storage::open_temp(&format!("member_list_{tag}"))))
}

/// What one telling said: the changed rows and the names that are gone.
type Told = (Vec<UserInfo>, Vec<String>);

fn told(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>) -> Vec<Told> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|m| match m {
            RelayMessage::MemberChanges { changed, gone } => Some((changed, gone)),
            RelayMessage::FullUserList { .. } => panic!("the whole list went to everyone"),
            _ => None,
        })
        .collect()
}

fn names(rows: &[UserInfo]) -> Vec<(&str, bool)> {
    rows.iter().map(|r| (r.name.as_str(), r.online)).collect()
}

async fn list(st: &RelayState) -> Vec<UserInfo> {
    let RelayMessage::FullUserList { users } = whole(st).await else { panic!("not the list") };
    users
}

async fn arrives(st: &Arc<RelayState>, key: &str, name: &str) {
    let peer = Peer { public_key_hex: key.into(), display_name: Some(name.into()), upload_token: None, conn_id: 1 };
    st.peers.write().await.insert(key.into(), peer);
    came_or_went(st, key, name);
}

async fn leaves(st: &Arc<RelayState>, key: &str, name: &str) {
    st.peers.write().await.remove(key);
    came_or_went(st, key, name);
}

/// The time a gathering takes, and enough over for a busy machine.
async fn a_second_and_more() {
    tokio::time::sleep(super::GATHER_FOR * 5).await;
}

/// A CROWD ARRIVING IS TOLD ONCE A SECOND, ONE ROW EACH (2026-12-23, the load test's first thing to
/// give way: every arrival sent all the members to everyone). Then someone leaves, is gone and back
/// within the second, closes one of two devices, and is given a role.
///
/// Seen red 2026-12-23: with `came_or_went` marking nobody, "back within the second" (their row was
/// not sent, and an app drops it on `peer_left`); with every row sent, "only who came".
#[tokio::test]
async fn everyone_is_sent_what_changed_and_never_the_whole_list() {
    let st = fresh_state("changes");
    for (key, name) in [("k_ann", "Ann"), ("k_bob", "Bob"), ("k_cy", "Cy"), ("k_dee", "Dee")] {
        st.db.register_name(name, key).unwrap();
    }
    arrives(&st, "k_ann", "Ann").await;
    let first = list(&st).await;
    assert_eq!(names(&first), [("Ann", true), ("Bob", false), ("Cy", false), ("Dee", false)], "whoever signs in has everyone, by name");
    a_second_and_more().await;

    let mut rx = st.broadcast_tx.subscribe();
    arrives(&st, "k_bob", "Bob").await;
    arrives(&st, "k_cy", "Cy").await;
    assert!(told(&mut rx).is_empty(), "gathered for a second first");
    a_second_and_more().await;
    let said = told(&mut rx);
    assert_eq!(said.len(), 1, "two arrivals in one second are one message");
    assert_eq!(names(&said[0].0), [("Bob", true), ("Cy", true)], "only who came");
    assert!(said[0].1.is_empty());
    assert_eq!(names(&list(&st).await), [("Ann", true), ("Bob", true), ("Cy", true), ("Dee", false)], "and the next to sign in has it all");

    leaves(&st, "k_cy", "Cy").await;
    a_second_and_more().await;
    assert_eq!(names(&told(&mut rx)[0].0), [("Cy", false)], "who left stays listed, offline");

    leaves(&st, "k_bob", "Bob").await;
    arrives(&st, "k_bob", "Bob").await;
    a_second_and_more().await;
    let said = told(&mut rx);
    assert_eq!(said.iter().map(|t| names(&t.0)).collect::<Vec<_>>(), [[("Bob", true)]], "back within the second: their row again, as apps dropped it");

    st.db.set_role("k_bob", "mod").unwrap();
    tell_changes(&st).await;
    let said = told(&mut rx);
    assert_eq!((said.len(), said[0].0.len(), said[0].0[0].role.as_str()), (1, 1, "mod"), "a role goes at once, alone");
    tell_changes(&st).await;
    assert!(told(&mut rx).is_empty(), "nothing changed: nothing said");

    st.db.release_name("Dee").unwrap();
    tell_changes(&st).await;
    let said = told(&mut rx);
    assert!(said[0].0.is_empty());
    assert_eq!(said[0].1, ["dee"], "a name that is gone is named");
}

/// SOMEONE WHO SIGNS IN BETWEEN TWO TELLINGS ENDS UP RIGHT: a member leaves, a newcomer is sent the
/// list, the member is back before anyone was told. To everyone else nothing changed; the
/// newcomer's list must not keep the moment they were away.
///
/// Seen red 2026-12-23 with `whole` reading the database: the newcomer's Bob was offline for good.
#[tokio::test]
async fn a_list_sent_between_two_tellings_is_the_one_everyone_has() {
    let st = fresh_state("between");
    st.db.register_name("Bob", "k_bob").unwrap();
    arrives(&st, "k_bob", "Bob").await;
    assert_eq!(names(&list(&st).await), [("Bob", true)]);
    a_second_and_more().await;
    st.peers.write().await.remove("k_bob"); // away, and nobody told yet
    assert_eq!(names(&list(&st).await), [("Bob", true)], "the list as last told, not as it stands");
}

/// HIDING STAYS HIDDEN (2026-08-23): in the list a newcomer gets at sign-in, which showed them
/// online until 2026-12-23, and in the changes: that they came or went is told to nobody.
///
/// Seen red 2026-12-23: with the mask left out of `rows`, "listed as offline"; with `came_or_went`
/// marking them like anyone else, "their coming is told to nobody".
#[tokio::test]
async fn someone_who_hides_their_presence_never_shows_as_online() {
    let st = fresh_state("hidden");
    for (key, name) in [("k_ann", "Ann"), ("k_hid", "Hid")] {
        st.db.register_name(name, key).unwrap();
        st.db.join_server(key, name).unwrap();
    }
    st.db.set_hide_presence("k_hid", true).unwrap();
    st.user_statuses.write().await.insert("hid".into(), ("busy".into(), "at home".into()));
    st.peers.write().await.insert("k_hid".into(), Peer { public_key_hex: "k_hid".into(), display_name: Some("Hid".into()), upload_token: None, conn_id: 1 });
    let sent = list(&st).await;
    let hid = sent.iter().find(|r| r.name == "Hid").expect("still a member");
    assert_eq!((hid.online, hid.status.as_str(), hid.status_text.as_str()), (false, "offline", ""), "listed as offline, with no status");

    let mut rx = st.broadcast_tx.subscribe();
    leaves(&st, "k_hid", "Hid").await;
    a_second_and_more().await;
    arrives(&st, "k_hid", "Hid").await;
    a_second_and_more().await;
    assert!(told(&mut rx).is_empty(), "their coming is told to nobody");
}
