// Child of profile_links.rs (#[path]): the Social links editor, the sites file the desktop ships,
// and someone's links on their profile card (2026-11-29, BUG-436).

use super::*;

/// EVERY SITE THE FILE NAMES HAS A PICTURE ON THE DESKTOP, and the file the exe carries reads: an
/// icon name with no painter would draw the plain link picture for a site the file says it knows.
///
/// Seen red 2026-11-29 with the "music" arm taken out of `widgets::icons::social`: "SoundCloud's
/// icon \"music\" has no picture on the desktop" failed.
#[test]
fn every_site_has_a_picture_and_the_built_in_copy_reads() {
    let sites = load(&humanity_core::storage::data_dir());
    assert!(sites.len() >= 20, "the shipped file reads: {} sites", sites.len());
    for s in &sites {
        assert!(widgets::icons::social(&s.icon).is_some(), "{}'s icon {:?} has no picture on the desktop", s.name, s.icon);
    }
    assert!(widgets::icons::social("link").is_some(), "the plain link picture");
    let built_in = profile_links::parse_sites(humanity_core::embedded_data::SOCIAL_SITES_JSON).expect("the exe's own copy reads");
    assert_eq!(built_in.len(), sites.len(), "the exe's copy is the file");
}

/// THE ADD ROW: a name on its own with a site makes that site's link, a new link starts friends
/// only and not marked I stream here (the person ticks it, as on the website), the same link twice
/// is refused, and a refusal is said in words (never a code).
///
/// Seen red 2026-11-29 with new links added public (`friends_only: false` in `add`): "a new link
/// starts friends only" failed.
#[test]
fn the_add_row_makes_links_and_says_why_not() {
    let sites = load(&humanity_core::storage::data_dir());
    let mut e = LinksEditor { add_site: "twitch".into(), add_text: "@ann".into(), ..Default::default() };
    assert!(e.add(&sites));
    assert_eq!(e.links, vec![EditLink { url: "https://www.twitch.tv/ann".into(), friends_only: true, stream: false }], "a new link starts friends only");
    assert!(e.add_text.is_empty(), "the box empties");

    e.add_site = String::new();
    e.add_text = "https://WWW.twitch.tv/ann".into();
    assert!(!e.add(&sites), "the same link twice");
    assert_eq!(e.add_problem.as_deref(), Some(t("profile_links.already")));

    e.add_text = "ann".into();
    assert!(!e.add(&sites));
    assert_eq!(e.add_problem.as_deref(), Some(t("profile_links.why_link_needs_whole")), "no site, no whole link");

    e.add_text = "example.org/me".into();
    assert!(e.add(&sites));
    assert_eq!((e.links[1].url.as_str(), e.links[1].stream), ("https://example.org/me", false), "a plain link, not a stream");
}

/// ONE MORE LINK THAN A SET HOLDS IS NOT ADDED, AND SAYS WHY (2026-11-29, the critic's review): the
/// list never holds what no save can carry. Seven links of 249 bytes fit the 2,048 bytes a set
/// holds; the eighth is refused in words, and what was typed stays in the box.
///
/// Seen red 2026-11-29 with the size check taken out of `add`: the eighth add answered true
/// (`assert!(!e.add(&[]))` failed).
#[test]
fn a_link_past_what_a_set_holds_is_not_added() {
    let mut e = LinksEditor::default();
    let long = |i: usize| format!("https://e{i}.example/{}", "x".repeat(230));
    for i in 0..7 {
        e.add_text = long(i);
        assert!(e.add(&[]), "link {i} fits");
    }
    e.add_text = long(7);
    assert!(!e.add(&[]));
    assert_eq!(e.links.len(), 7, "the eighth long link is not added");
    assert_eq!(e.add_problem.as_deref(), Some(refusal_words("links_too_long").as_str()));
    assert_eq!(e.add_text, long(7), "what was typed stays in the box");
}

/// "I'M LIVE" GOES WITH THE STREAM: in the public set beside a public stream link, in the friends
/// set when every stream link is kept for friends, and nowhere without a stream link; `take` gives
/// the list and the time back.
#[test]
fn i_am_live_goes_with_the_stream_link() {
    let mut e = LinksEditor::default();
    e.links = vec![
        EditLink { url: "https://www.twitch.tv/ann".into(), friends_only: true, stream: true },
        EditLink { url: "https://example.org".into(), friends_only: false, stream: false },
    ];
    e.live = Some(1_764_400_000_000);
    let (public, friends) = e.texts();
    assert_eq!(public, r#"{"links":[{"url":"https://example.org"}]}"#);
    assert_eq!(friends, r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#, "with the friends-only stream");
    let mut back = LinksEditor::default();
    back.take(&public, &friends);
    assert_eq!(back.live, e.live);
    assert_eq!(back.links.len(), 2);
    e.links[0].stream = false;
    assert!(!e.texts().0.contains("live") && !e.texts().1.contains("live"), "no stream link: nothing to be live on");
}

/// SOMEONE'S CARD TAKES THE ANSWER FOR THEIR NAME ONLY, and the public copy of a later save (sent
/// to everyone, with no friends' links) keeps the friends' links this app was given; an answer
/// addressed to this app replaces them.
///
/// Seen red 2026-11-29 with `take_viewed` reading a missing `socials_for_friends` as none: "the
/// public copy of her save keeps what friends see" failed (left 0 links, right 1).
#[test]
fn the_card_takes_their_links_and_keeps_the_friends_set_on_a_public_copy() {
    let mut gs = GuiState::default();
    gs.chat_user_modal_open = true;
    gs.chat_user_modal_key = "ann_key".into();
    gs.chat_user_modal_name = "Ann".into();
    let answer = serde_json::json!({
        "type": "profile_data", "name": "ann", "target": "me",
        "socials": r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#,
        "socials_for_friends": r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#,
    });
    take_viewed(&mut gs, &serde_json::json!({ "type": "profile_data", "name": "Bob", "socials": "{}" }));
    assert!(gs.viewed_profile_links.is_none(), "someone else's profile");
    take_viewed(&mut gs, &answer);
    let v = gs.viewed_profile_links.clone().expect("hers");
    assert_eq!((v.public.links.len(), v.friends.links.len()), (1, 1));
    assert!(live_now(&gs, "ann_key", 1_764_400_000_000 + 60_000), "live a minute later, from her card");
    assert!(!live_now(&gs, "ann_key", 1_764_400_000_000 + profile_links::LIVE_SHOWN_FOR_MS), "not after 12 hours");

    let public_copy = serde_json::json!({ "type": "profile_data", "name": "Ann", "socials": r#"{"links":[{"url":"https://kick.com/ann","stream":true}]}"# });
    take_viewed(&mut gs, &public_copy);
    let v = gs.viewed_profile_links.clone().unwrap();
    assert_eq!(v.public.links[0].url, "https://kick.com/ann", "her new public links");
    assert_eq!(v.friends.links.len(), 1, "the public copy of her save keeps what friends see");

    let answer_without = serde_json::json!({ "type": "profile_data", "name": "Ann", "target": "me", "socials": "{}" });
    take_viewed(&mut gs, &answer_without);
    assert!(gs.viewed_profile_links.unwrap().friends.links.is_empty(), "an answer to this app without them: none for this app");

    let mut listed = GuiState::default();
    listed.chat_live.insert("ann_key".into(), 1_764_400_000_000);
    assert!(live_now(&listed, "ann_key", 1_764_400_000_000), "the member list's time alone");
    assert!(!live_now(&listed, "bob_key", 1_764_400_000_000));
}
