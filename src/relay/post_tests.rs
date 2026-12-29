//! Who is told what (post.rs).

use std::collections::HashSet;
use std::sync::Arc;

use super::{whom, For, Mail, Most, Post};
use crate::relay::flood::key_id;
use crate::relay::relay::RelayMessage;

const MOST: Most = Most { messages: 256, bytes: 10_000 };

fn all(words: impl ToString) -> RelayMessage {
    RelayMessage::System { message: words.to_string() }
}

fn to(key: &str, words: impl ToString) -> RelayMessage {
    RelayMessage::Private { to: key.into(), message: words.to_string() }
}

/// All that waits now, `missed` where some are gone.
fn read(mail: &Mail) -> Vec<String> {
    std::iter::from_fn(|| mail.mine.take())
        .map(|m| match m {
            RelayMessage::System { message } | RelayMessage::Private { message, .. } | RelayMessage::GameTo { message, .. } => message,
            RelayMessage::Resync => "missed".into(),
            other => panic!("not said here: {other:?}"),
        })
        .collect()
}

/// EACH IS TOLD WHAT IS FOR THEM, IN THE ORDER IT WAS SAID, on every connection of theirs, and nobody else's mailbox has it.
#[test]
fn each_is_told_what_is_for_them_and_nothing_else() {
    let post = Post::new(MOST);
    let (ann, ann_too, bob) = (post.open(key_id("ann")), post.open(key_id("ann")), post.open(key_id("bob")));
    post.send(all(1));
    post.send(to("ann", 2));
    post.send(RelayMessage::GameTo { to: Arc::new(HashSet::from(["bob".to_string(), "nobody here".to_string()])), message: "3".into() });
    post.send(all(4));
    assert_eq!(read(&ann), ["1", "2", "4"]);
    assert_eq!(read(&ann_too), ["1", "2", "4"], "every connection of hers");
    assert_eq!(read(&bob), ["1", "3", "4"]);
    // Its owner gone, a mailbox is too.
    drop((ann, ann_too));
    assert_eq!(post.boxes.read().unwrap().len(), 1, "a closed connection's mailbox stays");
}

/// WHAT IS SAID TO OTHERS NEVER COSTS ANYONE THEIR OWN (2026-12-26): somebody whose app is slow for a moment while thousands
/// of answers go to other people still finds their welcome. In the one queue everybody read it was gone with the rest, and the
/// world never opened (162 of 1,600 people in the load test).
#[test]
fn what_others_are_told_never_pushes_out_a_welcome() {
    let post = Post::new(MOST);
    let (ann, _bob) = (post.open(key_id("ann")), post.open(key_id("bob")));
    post.send(to("ann", "welcome"));
    (0..2_000).for_each(|n| post.send(to("bob", n)));
    assert_eq!(read(&ann), ["welcome"]);
}

/// WHOEVER DOES NOT READ HOLDS NO MORE THAN THEIR SHARE, in messages and in bytes, and is told that some are gone, before the
/// newest of them.
#[test]
fn a_connection_that_does_not_read_holds_only_so_much() {
    let post = Post::new(MOST);
    let (ann, bob) = (post.open(key_id("ann")), post.open(key_id("bob")));
    (0..300).for_each(|n| post.send(all(n)));
    assert_eq!(post.furthest_behind(), 256);
    let told = read(&ann);
    assert_eq!((told.len(), told[0].as_str(), told[1].as_str(), told[256].as_str()), (257, "missed", "44", "299"));
    assert_eq!(serde_json::to_value(RelayMessage::Resync).unwrap(), serde_json::json!({ "type": "resync" }), "a frame of its own kind (BUG-466)");
    post.send(all("still here"));
    assert_eq!(read(&ann), ["still here"], "being behind is no reason to be closed");
    read(&bob);
    // Long answers they ask for and do not fetch: 10,000 bytes of them and no more.
    (0..50).for_each(|_| post.send(to("ann", "x".repeat(1_000))));
    assert_eq!(ann.mine.waits.lock().unwrap().bytes, 10_000);
    assert_eq!(read(&ann).len(), 11, "ten, and that some are gone");
    assert_eq!(ann.mine.waits.lock().unwrap().bytes, 0);
    assert!(read(&bob).is_empty());
    // One that is longer than all of it still comes.
    post.send(to("ann", "y".repeat(20_000)));
    assert_eq!(read(&ann).len(), 1);
}

/// NOTHING IS LOST BY WAITING FOR SOMETHING ELSE TOO: the connection's loop gives up waiting for its mail whenever the crowd or the
/// person's app has something first.
#[tokio::test]
async fn waiting_can_be_given_up_and_loses_nothing() {
    let post = Post::new(MOST);
    let ann = post.open(key_id("ann"));
    for n in 0..100 {
        let soon = tokio::time::timeout(std::time::Duration::ZERO, ann.next()).await;
        assert!(soon.is_err(), "nothing waits");
        post.send(all(n));
        let RelayMessage::System { message } = tokio::time::timeout(std::time::Duration::from_secs(5), ann.next()).await.expect("it was told") else { panic!() };
        assert_eq!(message, n.to_string());
    }
}

/// NOR BETWEEN LOOKING AND LYING DOWN: what arrives just after the box was found empty, and just before the wait for it begins, wakes
/// it all the same. Two threads, each going on the moment the other has, so that some of the rounds fall into that gap.
#[tokio::test]
async fn what_arrives_just_before_the_wait_begins_wakes_it() {
    use std::sync::atomic::{AtomicU32, Ordering};
    const ROUNDS: u32 = 200_000;
    let (post, read) = (std::sync::Arc::new(Post::new(MOST)), std::sync::Arc::new(AtomicU32::new(0)));
    let ann = post.open(key_id("ann"));
    let writer = std::thread::spawn({
        let (post, read) = (post.clone(), read.clone());
        move || {
            for n in 0..ROUNDS {
                while read.load(Ordering::Acquire) != n {
                    if read.load(Ordering::Acquire) == u32::MAX {
                        return;
                    }
                    std::hint::spin_loop();
                }
                // A little later each time, so that the whole gap is met.
                (0..n % 64).for_each(|_| std::hint::spin_loop());
                post.send(all(n as usize));
            }
        }
    });
    for n in 0..ROUNDS {
        let soon = tokio::time::timeout(std::time::Duration::from_secs(5), ann.next()).await;
        // (`MAX` sends the other thread home.)
        read.store(if soon.is_ok() { n + 1 } else { u32::MAX }, Ordering::Release);
        assert!(soon.is_ok(), "round {n}: it lies there and its connection sleeps");
    }
    writer.join().unwrap();
}

/// An answer that names nobody is told to nobody.
#[test]
fn an_answer_to_nobody_is_not_for_everybody() {
    let ban_list = |target: Option<&str>| RelayMessage::BannedList { target: target.map(str::to_string), users: Vec::new() };
    assert!(matches!(whom(&ban_list(None)), For::Nobody));
    assert!(matches!(whom(&ban_list(Some("ann"))), For::One("ann")));
    let post = Post::new(MOST);
    let ann = post.open(key_id("ann"));
    post.send(ban_list(None));
    assert!(read(&ann).is_empty());
}

/// NO KIND OF MESSAGE THAT NAMES SOMEBODY IS FORGOTTEN: whatever has a `to`, a `target` or a `sender` in relay.rs stands in `whom`, or
/// it would go to everybody. The ones an app sends to the relay, which the relay never sends on, are named here.
#[test]
fn every_message_that_names_somebody_is_for_them() {
    const FROM_AN_APP: &[&str] = &["AdminErase", "DmPut", "ModAction", "SetUserRole", "Unban", "Unmute"];
    let (relay, post) = (include_str!("relay.rs").replace("\r\n", "\n"), include_str!("post.rs"));
    let kinds = relay.split("pub enum RelayMessage {").nth(1).and_then(|s| s.split("\n}\n").next()).expect("the enum");
    let (mut kind, mut named) = ("", 0);
    for line in kinds.lines() {
        if let Some(name) = line.strip_prefix("    ").filter(|l| l.starts_with(|c: char| c.is_ascii_uppercase())) {
            kind = name.split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap();
        }
        // Its fields, on lines of their own or beside its name.
        let fields = line.split(['{', ',']).map(|f| f.rsplit("] ").next().unwrap().trim());
        if fields.into_iter().any(|f| ["to: ", "target: ", "sender: "].iter().any(|n| f.starts_with(n))) && !FROM_AN_APP.contains(&kind) {
            named += 1;
            assert!(post.contains(&format!("M::{kind} {{ ")), "{kind} names somebody and goes to everybody");
        }
    }
    assert!(named >= 45, "only {named} found: does this test still read the enum?");
}

/// WHEN MEMORY IS SHORT LESS MAY WAIT FOR EACH (connections.rs): whoever has more waiting loses the oldest with the next
/// message and is told; with room again it is what the settings say, and never more. Seen red 2026-12-26 with the settings'
/// own number used throughout: 10 of 1,000 letters waited, not 3.
#[test]
fn less_waits_for_each_when_memory_is_short() {
    let post = Post::new(MOST);
    let ann = post.open(key_id("ann"));
    let long = |times: usize| (0..times).for_each(|_| post.send(to("ann", "x".repeat(1_000))));
    let waits = || ann.mine.waits.lock().unwrap().bytes;
    long(50);
    assert!((8_000..=10_000).contains(&waits()), "{}", waits());
    post.may_wait(3_500);
    long(1);
    assert!((2_000..=3_500).contains(&waits()), "{}", waits());
    assert_eq!(read(&ann)[0], "missed");
    post.may_wait(50_000);
    long(50);
    assert!((8_000..=10_000).contains(&waits()), "{}", waits());
}
