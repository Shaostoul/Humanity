//! Open questions in the app (votes_open.rs): the shipped ready-made votes, and the whole way from the button to a
//! counted vote against a real server on loopback.

use super::super::votes::{build_question, build_vote, fetch_proposals_blocking, post_signed_object};
use super::*;

fn shipped() -> VoteWords {
    VoteWords::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
}

/// Every vote of data/governance/first_votes.json can be signed as it stands, credits who wrote it, and each picture
/// it names is there.
#[test]
fn the_votes_that_are_ready_can_be_opened() {
    let words = shipped();
    assert!(words.ready.len() >= 6, "the five first votes and the looks");
    let mut sent = Vec::new();
    for v in words.ready.iter().filter(|v| v.question.opens_after.is_empty()) {
        let votes: Vec<Ready> = to_send(&words, &v.id, &[]).into_iter().cloned().collect();
        open_all(&votes, HashMap::new(), |q| {
            sent.push(q.clone());
            Ok(format!("{:064x}", sent.len()))
        })
        .unwrap();
    }
    assert_eq!(sent.len(), words.ready.len(), "a vote that waits is opened with the one it waits for, each once");
    let looks = sent.iter().position(|q| q.ready_made == "which-look").unwrap();
    assert_eq!((sent[looks].opens_after.as_str(), sent[looks].choices.len()), (format!("{looks:064x}").as_str(), 10), "it waits for the one before it, by its id");
    for q in &sent {
        assert_eq!(q.written_by, "Claude", "{}", q.title);
        for c in q.choices.iter().filter(|c| !c.picture.is_empty()) {
            let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/governance/pictures").join(format!("{}.jpg", c.picture));
            assert!(file.exists(), "{} has no picture {}", c.id, c.picture);
        }
    }
}

/// From the button to the count, through the relay's own router: only those who run the server are offered the ready
/// votes; one press opens the first and the one that waits for it, and a second press sends nothing twice; a member
/// votes, votes again, and the server says which one is theirs; somebody who never joined is told to join.
#[tokio::test]
async fn from_the_button_to_a_counted_vote() {
    let db = crate::relay::storage::Storage::open_temp("votes_open_page");
    let keys = |seed: u8| crate::net::keys::IdentityKeys::from_seed(&[seed; 32]).unwrap();
    let hex_of = |seed: u8| {
        let object = build_vote(&keys(seed), "x", "yes").unwrap();
        hex::encode(object.author_public_key)
    };
    let (owner, member) = (hex_of(1), hex_of(2));
    db.join_server(&owner, "Ann").unwrap();
    db.set_role(&owner, "admin").unwrap();
    db.join_server(&member, "Bea").unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let _state = crate::relay::serve_relay(db, listener).await;
    tokio::task::spawn_blocking(move || {
        let feed = |key: &str| fetch_proposals_blocking(&base, key).expect("the feed loads");
        assert_eq!((feed(&owner).may_open, feed(&member).may_open, feed("").may_open), (true, false, false));

        let words = shipped();
        let press = |proposals: &[ProposalView]| {
            let votes: Vec<Ready> = to_send(&words, "plain-look", proposals).into_iter().cloned().collect();
            let count = votes.len();
            open_all(&votes, known(proposals), |q| {
                let object = build_question(&keys(1), q)?;
                post_signed_object(&base, &object)?;
                Ok(object.object_id().unwrap().to_hex())
            })
            .map(|()| count)
        };
        assert_eq!(press(&feed(&owner).proposals), Ok(2));
        let now = feed(&member).proposals;
        assert_eq!(press(&now), Ok(0), "nothing goes out twice");
        let by_name = |list: &[ProposalView], name: &str| list.iter().find(|p| p.open.as_ref().is_some_and(|o| o.question.ready_made == name)).cloned().unwrap();
        let (first, second) = (by_name(&now, "plain-look"), by_name(&now, "which-look"));
        let clock = first.opens_at + 1_000;
        assert!(window(&first, first.open.as_ref().unwrap(), clock).0);
        assert!(!window(&second, second.open.as_ref().unwrap(), clock).0, "it waits");

        for choice in ["keep", "paint"] {
            post_signed_object(&base, &build_vote(&keys(2), &first.id, choice).unwrap()).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(5)); // the next one is signed later
        }
        let s = by_name(&feed(&member).proposals, "plain-look").open.unwrap().standing;
        assert_eq!((s.vote_count, s.yours.as_str(), s.leader.as_deref(), s.lead_days, s.min_voters), (1, "paint", Some("paint"), 30, 10));
        assert_eq!(by_name(&feed(&owner).proposals, "plain-look").open.unwrap().standing.yours, "", "and nobody else's");

        let words = post_signed_object(&base, &build_vote(&keys(3), &first.id, "keep").unwrap()).unwrap_err();
        assert!(words.starts_with("Join this server first"), "{words}");
        let words = post_signed_object(&base, &build_vote(&keys(2), &second.id, "pearl").unwrap()).unwrap_err();
        assert!(words.contains("not opened yet"), "{words}");
    })
    .await
    .unwrap();
}
