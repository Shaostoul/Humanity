// Child of own_profile.rs (#[path]): which profile is this person's own, one copy per server, and
// the whole profile every save sends, held until that server's copy is here and its limit allows
// (BUG-193, BUG-194, BUG-196, 2026-10-11).

use super::*;

const ONE: &str = "https://one.example";
const TWO: &str = "https://two.example";
// Her location opened up on the website (the word "public"), against its default, friends only.
const ANN_PRIVACY: &str = r#"{"directory":"unlisted","location":"public"}"#;
// Her links (2026-11-29): a public Twitch she streams on, and a Facebook kept for friends.
const ANN_PUBLIC_LINKS: &str = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}]}"#;
const ANN_FRIENDS_LINKS: &str = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;

/// Ann's own copy as a server sends it on connect, as the echo of her save, and as the answer to
/// her own profile request: every field she has, and her privacy map.
fn anns_own_copy() -> serde_json::Value {
    serde_json::json!({
        "type": "profile_data", "name": "Ann", "bio": "Beekeeper", "socials": ANN_PUBLIC_LINKS, "socials_for_friends": ANN_FRIENDS_LINKS,
        "avatar_url": "https://a.example/ann.png", "banner_url": "https://a.example/banner.png",
        "pronouns": "she/her", "location": "Lisbon", "website": "https://ann.example",
        "accepts_files": "anyone", "privacy": ANN_PRIVACY, "target": "ann_key",
    })
}

/// Ann signed in on `server`, her socket recording what it sends.
fn ann_on(server: &str) -> (GuiState, std::sync::mpsc::Receiver<String>) {
    let mut gs = GuiState::default();
    gs.servers.server_url = server.to_string();
    let (client, sent) = crate::net::ws_client::WsClient::recording_as("Ann");
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    (gs, sent)
}

fn frames(sent: &std::sync::mpsc::Receiver<String>) -> Vec<serde_json::Value> {
    sent.try_iter().map(|t| serde_json::from_str(&t).unwrap()).collect()
}

fn updates(sent: &std::sync::mpsc::Receiver<String>) -> Vec<serde_json::Value> {
    frames(sent).into_iter().filter(|f| f["type"] == "profile_update").collect()
}

/// Seen red, 2026-10-11: with `names_socket` answering true for every frame (the handler as it
/// was), "someone else's profile" failed; with `own_copy` not asking for the privacy map, "the
/// public copy of her own save" failed.
#[test]
fn only_her_own_complete_copy_is_taken_as_the_servers() {
    assert!(names_socket(&anns_own_copy(), "Ann"));
    assert!(names_socket(&anns_own_copy(), "ann"), "whatever the case");
    let bobs = serde_json::json!({ "type": "profile_data", "name": "Bob", "bio": "his", "privacy": "{}", "target": "ann_key" });
    assert!(!names_socket(&bobs, "Ann"), "someone else's profile, even addressed to her");
    assert!(own_copy(&bobs, "Ann").is_none(), "someone else's profile");
    assert!(!names_socket(&anns_own_copy(), ""), "a socket with no name owns nothing");

    let copy = own_copy(&anns_own_copy(), "Ann").expect("her own copy");
    assert_eq!((copy.pronouns.as_str(), copy.location.as_str(), copy.privacy.as_str()), ("she/her", "Lisbon", ANN_PRIVACY));

    // The public copy of her save names her too, without pronouns, location, website or privacy.
    let public = serde_json::json!({ "type": "profile_data", "name": "Ann", "bio": "Beekeeper", "socials": "{}", "accepts_files": "anyone" });
    assert!(names_socket(&public, "Ann"));
    assert!(own_copy(&public, "Ann").is_none(), "the public copy of her own save is not the server's copy");
}

/// Every save sends the whole profile: the fields this app does not edit come from the server's
/// copy, and each per-field choice stays as the server holds it (here her location opened up on
/// the website), written as its word with the defaults for the two she never chose (2026-11-28).
///
/// Seen red, 2026-10-11: with `whole_update` sending what the Profile page's Save used to (bio,
/// "{}" links, a directory-only privacy map), "pronouns kept" failed with `Null`.
#[test]
fn a_save_sends_the_whole_profile_and_keeps_the_websites_privacy_choices() {
    let (mut gs, sent) = ann_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    pump(&mut gs);
    gs.profile.profile_network_bio = "Beekeeper and baker".into();
    gs.profile.profile_directory_listed = true;
    want_save(&mut gs);
    pump(&mut gs);
    let sent_now = updates(&sent);
    assert_eq!(sent_now.len(), 1, "one update");
    let f = &sent_now[0];
    assert_eq!(f["bio"], "Beekeeper and baker", "her edit");
    assert_eq!(f["avatar_url"], "https://a.example/ann.png");
    assert_eq!(f["pronouns"], "she/her", "pronouns kept");
    assert_eq!(f["location"], "Lisbon");
    assert_eq!(f["website"], "https://ann.example");
    assert_eq!(f["banner_url"], "https://a.example/banner.png");
    assert_eq!((f["socials"].as_str(), f["socials_for_friends"].as_str()), (Some(ANN_PUBLIC_LINKS), Some(ANN_FRIENDS_LINKS)), "her links, both sets, as the server holds them");
    let privacy: serde_json::Value = serde_json::from_str(f["privacy"].as_str().unwrap()).unwrap();
    assert_eq!(
        privacy,
        serde_json::json!({ "directory": "listed", "location": "public", "pronouns": "public", "website": "public" }),
        "listed now (the word, BUG-241), the website's choice for location kept, each field's word written"
    );
    assert!(f.get("accepts_files").is_none(), "the stored word is left to the server");
    assert_eq!(gs.profile.profile_network_saved_note, "Saving to the server...");
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    assert_eq!(gs.profile.profile_network_saved_note, "Saved to server.", "said once the server's copy comes back");
}

/// THE DIRECTORY CHOICE IS A WORD, AND NEVER CHOSEN IS UNLISTED (BUG-241, 2026-11-03). A server
/// lists only a privacy map saying `"directory": "listed"` (relay storage/members.rs
/// `MEMBER_DIR_VISIBLE`, `profile_copy::listed`), so this app writes that word when the box is
/// ticked and "unlisted" when it is not, keeping the website's per-field choices; before the fix it
/// took the key out for listed, which a server can no longer tell from never choosing. The box
/// starts unticked, a server's copy with no word (never chose, or saved before the fix) leaves it
/// unticked, and a copy saying "listed" ticks it.
///
/// Seen red 2026-11-03 against the old code: "ticked writes the word \"listed\"" failed, left
/// `{"location":"friends"}`, right `{"directory":"listed","location":"friends"}`.
#[test]
fn the_directory_choice_is_written_as_a_word_and_never_chosen_is_unlisted() {
    let map = |s: &str| serde_json::from_str::<serde_json::Value>(s).unwrap();
    assert_eq!(
        map(&privacy_with_directory(r#"{"location":"friends"}"#, true)),
        serde_json::json!({ "directory": "listed", "location": "friends" }),
        "ticked writes the word \"listed\""
    );
    assert_eq!(
        map(&privacy_with_directory(r#"{"directory":"listed","location":"friends"}"#, false)),
        serde_json::json!({ "directory": "unlisted", "location": "friends" }),
        "unticked writes \"unlisted\""
    );
    assert_eq!(map(&privacy_with_directory("not a map", true)), serde_json::json!({ "directory": "listed" }), "from a map that is not one");
    assert_eq!(
        (profile_copy::DIRECTORY_LISTED, profile_copy::DIRECTORY_UNLISTED),
        ("listed", "unlisted"),
        "the words the relay reads"
    );

    // The box: unticked until a copy says listed.
    let (mut gs, _sent) = ann_on(ONE);
    assert!(!gs.profile.profile_directory_listed, "a fresh app draws the directory unticked");
    let mut never = anns_own_copy();
    never["privacy"] = r#"{"location":"friends"}"#.into();
    keep_copy(&mut gs, ONE, own_copy(&never, "Ann").unwrap());
    pump(&mut gs);
    assert!(!gs.profile.profile_directory_listed, "a copy with no word (never chose, or saved before the fix) leaves it unticked");
    let mut listed = anns_own_copy();
    listed["privacy"] = r#"{"directory":"listed"}"#.into();
    keep_copy(&mut gs, ONE, own_copy(&listed, "Ann").unwrap());
    pump(&mut gs);
    assert!(gs.profile.profile_directory_listed, "a copy saying listed ticks it");
}

/// A copy coming in fills the Profile page's fields she has not touched, and leaves an unsaved edit.
#[test]
fn a_copy_coming_in_fills_untouched_fields_and_keeps_an_unsaved_edit() {
    let (mut gs, _sent) = ann_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    pump(&mut gs);
    assert_eq!(gs.profile.profile_network_bio, "Beekeeper", "filled on connect");
    assert_eq!(gs.profile.profile_network_avatar, "https://a.example/ann.png");
    assert!(!gs.profile.profile_directory_listed, "her server says unlisted");

    gs.profile.profile_network_bio = "Half-typed".into();
    let mut newer = anns_own_copy();
    newer["bio"] = "Changed on her phone".into();
    newer["avatar_url"] = "https://a.example/new.png".into();
    keep_copy(&mut gs, ONE, own_copy(&newer, "Ann").unwrap());
    pump(&mut gs);
    assert_eq!(gs.profile.profile_network_bio, "Half-typed", "an unsaved edit stays");
    assert_eq!(gs.profile.profile_network_avatar, "https://a.example/new.png", "an untouched field follows the server");
    assert_eq!(current_copy(&gs).unwrap().bio, "Changed on her phone", "the server's copy is the newest");
}

/// BUG-196: each server has its own copy, kept from the socket kept open in the background too; a
/// switch shows that server's profile and a save there carries that server's fields. On a server
/// that has sent none, the app asks for it, and a save waits for it instead of going out empty.
///
/// Seen red, 2026-10-11, with `keep_copy` filing only the active socket's copy (as the first BUG-194
/// fix did: one copy, for the server it came from): "the second server's profile is shown" failed,
/// still "Beekeeper".
#[test]
fn each_server_has_its_own_copy_and_a_save_waits_for_it() {
    let (mut gs, sent) = ann_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    let mut on_two = anns_own_copy();
    on_two["bio"] = "Ann on two".into();
    on_two["pronouns"] = "they/them".into();
    keep_copy(&mut gs, TWO, own_copy(&on_two, "Ann").unwrap()); // from the background socket
    pump(&mut gs);
    assert_eq!(gs.profile.profile_network_bio, "Beekeeper");

    gs.servers.server_url = TWO.into(); // the switch: a parked socket, no fresh connect
    pump(&mut gs);
    assert_eq!(gs.profile.profile_network_bio, "Ann on two", "the second server's profile is shown");
    want_save(&mut gs);
    pump(&mut gs);
    let f = updates(&sent).pop().expect("a save");
    assert_eq!(f["pronouns"], "they/them", "a save on the second server carries its pronouns");
    assert_eq!(f["bio"], "Ann on two");

    // A third server has sent no copy: asked for, and the save waits.
    let three = "https://three.example";
    gs.servers.server_url = three.into();
    gs.profile.profile_network_bio = "Typed for three".into();
    want_save(&mut gs);
    pump(&mut gs);
    let sent_now = frames(&sent);
    assert!(sent_now.iter().all(|f| f["type"] != "profile_update"), "nothing is saved before that server's copy is here");
    assert!(sent_now.iter().any(|f| f["type"] == "profile_request" && f["name"] == "Ann"), "her own copy is asked for");
    pump(&mut gs);
    assert!(frames(&sent).is_empty(), "asked once, not every frame");
    keep_copy(&mut gs, three, own_copy(&serde_json::json!({ "type": "profile_data", "name": "Ann", "bio": "", "socials": "{}", "privacy": "{}" }), "Ann").unwrap());
    pump(&mut gs);
    let f = updates(&sent).pop().expect("then the save goes");
    assert_eq!(f["bio"], "Typed for three", "with what she typed");
}

/// Saves asked for close together go as one, at most one per 31 seconds per server (the relay
/// takes one update per 30 and turns the rest down).
///
/// Seen red, 2026-10-11, with the limit check taken out of `pump`: "not within 31 seconds" failed.
#[test]
fn saves_close_together_go_as_one_within_the_servers_limit() {
    let (mut gs, sent) = ann_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    want_save(&mut gs);
    pump(&mut gs);
    assert_eq!(updates(&sent).len(), 1);
    gs.profile.profile_network_bio = "Second".into();
    want_save(&mut gs);
    pump(&mut gs);
    gs.profile.profile_network_bio = "Third".into();
    want_save(&mut gs);
    pump(&mut gs);
    assert!(updates(&sent).is_empty(), "not within 31 seconds");
    gs.profile.own_profile.last_sent.insert(current_server(&gs), Instant::now() - Duration::from_secs(40));
    pump(&mut gs);
    let sent_now = updates(&sent);
    assert_eq!(sent_now.len(), 1, "then one update");
    assert_eq!(sent_now[0]["bio"], "Third", "with the latest");
}

/// A new socket's sign-in drops that server's copy (another device may have saved while the socket
/// was down), so a waiting save waits for the fresh one; a new identity drops every copy (a save
/// under the new key must never carry the old one's fields). The second review of 2026-10-11.
///
/// Seen red 2026-10-11 with `socket_signed_in` keeping the copy: "a waiting save does not go on
/// the copy from before the drop" failed.
#[test]
fn a_new_socket_or_identity_drops_the_old_copy() {
    let (mut gs, sent) = ann_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    pump(&mut gs);
    gs.chat.ws_identified = false; // the socket dropped and a new one signs in
    gs.socket_signed_in();
    want_save(&mut gs);
    pump(&mut gs);
    assert!(updates(&sent).is_empty(), "a waiting save does not go on the copy from before the drop");
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    pump(&mut gs);
    assert_eq!(updates(&sent).len(), 1, "it goes on the new socket's copy");

    let mut gs = GuiState::default();
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    gs.apply_pq_identity();
    assert!(gs.profile.own_profile.copies.is_empty(), "a new identity starts with no copy");
}

/// The Profile page's note: a save the server never answers says so, instead of "Saved" when some
/// later copy comes. Seen red 2026-10-11 with the echo wait taken out of `pump`: "not taken"
/// failed (the note stayed "Saving to the server...").
#[test]
fn a_save_the_server_does_not_take_says_so() {
    let (mut gs, _sent) = ann_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    want_save(&mut gs);
    pump(&mut gs);
    assert_eq!(gs.profile.profile_network_saved_note, "Saving to the server...");
    gs.profile.own_profile.awaiting_echo = Some((current_server(&gs), Instant::now() - Duration::from_secs(20)));
    pump(&mut gs);
    assert_eq!(gs.profile.profile_network_saved_note, NOT_TAKEN, "not taken");
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap()); // a later copy
    assert_eq!(gs.profile.profile_network_saved_note, NOT_TAKEN, "a later copy does not say Saved");
}

// ── The copy other servers keep (BUG-191, 2026-10-12, plan 3.10) ──

use humanity_protocol::profile_copy::{self, PublicCopy};

/// The shared fixture both apps read, written by the relay's own builder.
const COPY_FIXTURE: &str = "scripts/tests/fixtures/profile-copy-v1.json";
/// A clock for the tests that date copies, in Unix milliseconds.
const NOW_MS: u64 = 1_760_000_000_000;

/// WHAT THE PAGE EDITS REACHES THE SIGNED PROFILE, AND COMES BACK AFTER A RESTART (BUG-427): the
/// bio, pronouns, location and website typed on the Profile page go out in the save; the server's
/// echo asks for the copy other servers keep, and her signature covers them; a fresh app (a
/// restart) shows them again from the server's copy. Seen red 2026-11-28 with the save taking
/// pronouns, location and website from the server's copy, as it did while the Identity section's
/// boxes for them saved nowhere: "her pronouns go out, left: \"she/her\", right: \"they/them\"".
#[test]
fn what_the_page_edits_reaches_the_signed_profile_and_comes_back() {
    let (mut gs, sent, key) = ann_unlocked_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    pump(&mut gs);
    gs.profile.profile_network_bio = "Keeps bees above Lisbon".into();
    gs.profile.profile_pronouns = "they/them".into();
    gs.profile.profile_location = "Porto".into();
    gs.profile.profile_website = "https://bees.example".into();
    assert!(unsent_bio(&gs), "an edit not saved yet is unsent (the phone's install waits for it)");
    want_save(&mut gs);
    pump(&mut gs);
    let f = updates(&sent).pop().expect("a save");
    assert_eq!(f["bio"], "Keeps bees above Lisbon", "her bio goes out");
    assert_eq!(f["pronouns"], "they/them", "her pronouns go out");
    assert_eq!(f["location"], "Porto", "her location goes out");
    assert_eq!(f["website"], "https://bees.example", "her website goes out");

    // The server stores the save whole and echoes it, asking for the copy other servers keep.
    let mut echo = anns_copy_asking(&key, 0);
    for k in ["bio", "pronouns", "location", "website"] {
        echo[k] = f[k].clone();
    }
    let signed = take_own_copy(&mut gs, ONE, &echo, "Ann").expect("asked, so signed");
    let sf: serde_json::Value = serde_json::from_str(&signed).unwrap();
    let public = public_copy_of(&echo);
    assert_eq!((public.bio.as_str(), public.pronouns.as_str()), ("Keeps bees above Lisbon", "they/them"), "the public copy carries them");
    assert!(profile_copy::verify_copy(&key, &public, sf["at"].as_u64().unwrap(), sf["signature"].as_str().unwrap()), "her signature covers her bio");
    pump(&mut gs);
    assert!(!unsent_bio(&gs), "saved: nothing unsent once the server's copy says it");

    // A restart: a fresh app on the same server shows them again from the server's copy.
    let (mut again, _sent) = ann_on(ONE);
    keep_copy(&mut again, ONE, own_copy(&echo, "Ann").unwrap());
    pump(&mut again);
    let back = (again.profile.profile_network_bio.as_str(), again.profile.profile_pronouns.as_str(), again.profile.profile_location.as_str(), again.profile.profile_website.as_str());
    assert_eq!(back, ("Keeps bees above Lisbon", "they/them", "Porto", "https://bees.example"), "they come back after a restart");
}

/// A NEW LOCATION GOES AS FRIENDS ONLY (2026-11-28, the review of BUG-427: safe by default, and the
/// desktop's own Friends only choice, the website's lock on the same keys). A desktop-only person
/// on a server that holds no choice of theirs types a location: it goes as "private", pronouns and
/// website as "public" (the website's defaults). Unticked, it goes public, and the choice is kept
/// when the server's copy comes back saying so. Seen red 2026-11-28 with the save writing only the
/// directory word, as before the desktop had the choice: "a new location goes as friends only,
/// left: Null, right: \"private\"".
#[test]
fn a_new_location_goes_as_friends_only_unless_opened_up() {
    let (mut gs, sent) = ann_on(ONE);
    let fresh = serde_json::json!({ "type": "profile_data", "name": "Ann", "bio": "", "socials": "{}", "privacy": "{}" });
    keep_copy(&mut gs, ONE, own_copy(&fresh, "Ann").unwrap());
    pump(&mut gs);
    gs.profile.profile_location = "Porto".into();
    want_save(&mut gs);
    pump(&mut gs);
    let f = updates(&sent).pop().expect("a save");
    let privacy: serde_json::Value = serde_json::from_str(f["privacy"].as_str().unwrap()).unwrap();
    assert_eq!(privacy["location"], "private", "a new location goes as friends only");
    assert_eq!((privacy["pronouns"].as_str(), privacy["website"].as_str()), (Some("public"), Some("public")), "pronouns and website start public");
    assert!(profile_copy::kept_for_friends(f["privacy"].as_str().unwrap(), "location"), "the relay and the copy read it as kept for friends");

    // Opened up: the box unticked, the next save sends "public", and the copy saying so keeps it.
    gs.profile.own_profile.friends_only.0[1] = false;
    gs.profile.own_profile.last_sent.clear();
    want_save(&mut gs);
    pump(&mut gs);
    let f = updates(&sent).pop().expect("a second save");
    assert!(f["privacy"].as_str().unwrap().contains(r#""location":"public""#), "a choice made goes as made: {}", f["privacy"]);
    let mut echo = fresh.clone();
    echo["location"] = "Porto".into();
    echo["privacy"] = f["privacy"].clone();
    keep_copy(&mut gs, ONE, own_copy(&echo, "Ann").unwrap());
    pump(&mut gs);
    assert!(!gs.profile.own_profile.friends_only.0[1], "the box stays open once the server's copy says public");
}

/// A FIELD THE SERVER WOULD REFUSE NEVER TAKES THE SAVE DOWN (2026-11-28, the review of BUG-427):
/// the relay refuses a WHOLE update for a website without https://, pronouns over 64 characters
/// and the like, privacy choices and "Accept files from" with it. A website typed as
/// `united-humanity.us` and the directory switched off on the Privacy page: the save goes with the
/// server's website kept and the directory choice in it; the note says what it went without, and
/// the box says why. Seen red 2026-11-28 with the save sending the boxes as typed: "the bad website
/// stays out of the save, left: \"united-humanity.us\", right: \"https://ann.example\"".
#[test]
fn a_field_the_server_would_refuse_never_takes_the_save_down() {
    let (mut gs, sent) = ann_on(ONE);
    let mut listed = anns_own_copy();
    listed["privacy"] = r#"{"directory":"listed","location":"public"}"#.into();
    keep_copy(&mut gs, ONE, own_copy(&listed, "Ann").unwrap());
    pump(&mut gs);
    assert!(gs.profile.profile_directory_listed);
    gs.profile.profile_website = "united-humanity.us".into();
    gs.profile.profile_pronouns = "x".repeat(profile_copy::PRONOUNS_MAX_CHARS + 1);
    assert_eq!(field_problem("website", &gs.profile.profile_website).as_deref(), Some(humanity_core::i18n::t("profile.check_https")), "the box says why");
    assert!(field_problem("pronouns", &gs.profile.profile_pronouns).is_some(), "too long, said");
    assert!(field_problem("website", "https://ann.example").is_none() && field_problem("website", "").is_none(), "a good link and an empty box are fine");
    // The Privacy page's switch: off, and a save asked for.
    gs.profile.profile_directory_listed = false;
    want_save(&mut gs);
    pump(&mut gs);
    let f = updates(&sent).pop().expect("the save goes");
    assert_eq!(f["website"], "https://ann.example", "the bad website stays out of the save");
    assert_eq!(f["pronouns"], "she/her", "and the over-long pronouns");
    let privacy: serde_json::Value = serde_json::from_str(f["privacy"].as_str().unwrap()).unwrap();
    assert_eq!(privacy["directory"], "unlisted", "the directory choice goes all the same");
    let fields = format!("{}, {}", humanity_core::i18n::t("profile.pronouns_label"), humanity_core::i18n::t("profile.website_label"));
    assert_eq!(gs.profile.profile_network_saved_note, humanity_core::i18n::tf("profile.saving_without", &[("fields", &fields)]), "the note names what it went without");
    let mut echo = listed.clone();
    echo["privacy"] = f["privacy"].clone();
    keep_copy(&mut gs, ONE, own_copy(&echo, "Ann").unwrap());
    assert_eq!(gs.profile.profile_network_saved_note, humanity_core::i18n::tf("profile.saved_without", &[("fields", &fields)]), "and again once saved");
    assert_eq!(gs.profile.profile_website, "united-humanity.us", "the words typed stay in their box");
}

/// The 32-byte seed `[7; 32]` every Rust fixture signs with, and its Dilithium3 key in hex.
/// The test identity as the app holds it: the key holder (src/net/keys.rs) and its public key.
fn seed_and_key() -> (crate::net::keys::IdentityKeys, String) {
    let (seed, key) = seed_and_key_bytes();
    (crate::net::keys::IdentityKeys::from_seed(&seed).expect("32 bytes"), key)
}
fn seed_and_key_bytes() -> (Vec<u8>, String) {
    let seed = vec![7u8; 32];
    let key = hex::encode(crate::net::identity::pq_object_keypair(&seed).public_key());
    (seed, key)
}

/// Ann signed in on `server` with her identity unlocked, her socket recording what it sends.
fn ann_unlocked_on(server: &str) -> (GuiState, std::sync::mpsc::Receiver<String>, String) {
    let (mut gs, sent) = ann_on(server);
    let (seed, key) = seed_and_key();
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(seed.secret());
    gs.profile.profile_public_key = key.clone();
    (gs, sent, key)
}

/// Ann's own copy as the echo of her save sends it to her key, asking her device to sign the copy
/// for other servers: she keeps her location for friends, and the server holds a copy dated
/// `signed_at` (0: none).
fn anns_copy_asking(key: &str, signed_at: u64) -> serde_json::Value {
    let mut f = anns_own_copy();
    // Listed by the word (BUG-241: a map without it is unlisted, and its copy the withdrawal).
    f["privacy"] = r#"{"directory":"listed","location":"private"}"#.into();
    f["target"] = key.into();
    f["signed_at"] = signed_at.into();
    f["sign_now"] = true.into();
    f
}

/// The public copy of a frame's fields, built straight from the frame (an absent field is blank),
/// not through the app's own filing: what the server rebuilds and checks the signature against.
fn public_copy_of(frame: &serde_json::Value) -> PublicCopy {
    let s = |k: &str| frame[k].as_str().unwrap_or("").to_string();
    profile_copy::public_copy(
        &s("name"), &s("bio"), &s("avatar_url"), &s("banner_url"), &s("socials"),
        &s("pronouns"), &s("location"), &s("website"), &s("privacy"),
    )
}

fn at_of(signed: Option<String>) -> u64 {
    let f: serde_json::Value = serde_json::from_str(&signed.expect("asked, so signed")).unwrap();
    f["at"].as_u64().expect("a time")
}

/// A copy that asks (`sign_now: true`) is signed once, as one `profile_sign` frame carrying only
/// the time and the signature, and the signature verifies over the public copy of exactly the
/// fields the frame carries (her location, kept for friends, left out). Without `sign_now` (absent
/// or false), on the public copy of her save (no privacy map), or on a copy addressed to another
/// of her keys, nothing is signed; the copy is filed all the same. A copy from a socket kept open
/// in the background is dated and recorded under THAT server, not the one the app is on.
///
/// Seen red 2026-10-12 with the `sign_now` check taken out of `take_own_copy_at` (every own copy
/// signed): "no sign_now, nothing signed" failed.
#[test]
fn a_copy_that_asks_is_signed_once_for_its_own_server() {
    let (mut gs, sent, key) = ann_unlocked_on(ONE);
    let asking = anns_copy_asking(&key, 0);
    let signed = take_own_copy(&mut gs, ONE, &asking, "Ann").expect("asked, so signed");
    gs.chat.ws_client.as_ref().unwrap().send(&signed); // what the arrival site does with it
    pump(&mut gs);
    let out = frames(&sent);
    let signs: Vec<&serde_json::Value> = out.iter().filter(|f| f["type"] == "profile_sign").collect();
    assert_eq!(signs.len(), 1, "one profile_sign, and pump sends no other");
    let f = signs[0];
    assert_eq!(f.as_object().unwrap().len(), 3, "type, at and signature only: the server rebuilds the copy itself");
    let at = f["at"].as_u64().expect("a time");
    let sig = f["signature"].as_str().expect("a signature");
    assert!(profile_copy::is_signature_text(sig), "6,618 lowercase hex characters");
    let public = public_copy_of(&asking);
    assert_eq!((public.name.as_str(), public.location.as_str()), ("Ann", ""), "her location, kept for friends, is not in it");
    assert_eq!(public.pronouns, "she/her");
    assert!(profile_copy::verify_copy(&key, &public, at, sig), "it signs the public copy of what the server stored");
    let with_location = PublicCopy { location: "Lisbon".into(), ..public.clone() };
    assert!(!profile_copy::verify_copy(&key, &with_location, at, sig), "and not one with her location in it");
    assert!(current_copy(&gs).is_some_and(|c| c.location == "Lisbon"), "the copy is filed as ever, every field in it");

    let mut not_asked = asking.clone();
    not_asked.as_object_mut().unwrap().remove("sign_now");
    assert!(take_own_copy(&mut gs, ONE, &not_asked, "Ann").is_none(), "no sign_now, nothing signed");
    not_asked["sign_now"] = false.into();
    assert!(take_own_copy(&mut gs, ONE, &not_asked, "Ann").is_none(), "sign_now false, nothing signed");
    let mut public_frame = asking.clone();
    public_frame.as_object_mut().unwrap().remove("privacy");
    assert!(take_own_copy(&mut gs, ONE, &public_frame, "Ann").is_none(), "the public copy of her save is not hers to sign");
    let mut phones = asking.clone();
    phones["target"] = "ab".repeat(profile_copy::KEY_HEX_LEN / 2).into();
    assert!(take_own_copy(&mut gs, ONE, &phones, "Ann").is_none(), "her linked phone's copy: the phone signs its own");
    let mut bobs = asking.clone();
    bobs["name"] = "Bob".into();
    assert!(take_own_copy(&mut gs, ONE, &bobs, "Ann").is_none(), "someone else's profile");
    assert!(frames(&sent).is_empty(), "take_own_copy sends nothing itself");

    // The background socket of the second server: its own copy, its own time.
    let one = crate::gui::pages::chat::norm_server_url(ONE);
    let two = crate::gui::pages::chat::norm_server_url(TWO);
    let ahead = at + 90_000;
    let at_two = at_of(take_own_copy(&mut gs, TWO, &anns_copy_asking(&key, ahead), "Ann"));
    assert_eq!(at_two, ahead + 1, "dated after the copy the second server holds");
    assert_eq!(gs.profile.own_profile.signed_here.get(&two), Some(&at_two), "recorded under the server it came from");
    assert_eq!(gs.profile.own_profile.signed_here.get(&one), Some(&at), "the first server's time untouched");
    assert!(gs.profile.own_profile.copies.contains_key(&two), "filed under the second server");
}

/// The desktop signs each of the shared fixture's own copies to the fixture's time and signature
/// byte for byte (ML-DSA signing in RustCrypto is deterministic), through the arrival path with
/// the fixture's clock and through the pure signer, and the signature verifies over the fixture's
/// copy. The socket here signed in as "ann" while the server's copy names her "Ann" (a server keeps
/// its own spelling of a name; a link code replaces it): the app signs the name the COPY carries,
/// because that is the name the server rebuilds the copy under.
///
/// Seen red 2026-10-12 with the name taken from the socket instead of the copy (`let name =
/// socket_name;` in `take_own_copy_at`): "case 0: the signature, byte for byte" failed.
#[test]
fn the_desktop_signs_the_fixtures_copies_byte_for_byte() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(COPY_FIXTURE);
    let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("the fixture is there")).expect("JSON");
    let seed = vec![fx["signer_master_byte"].as_u64().expect("the seed byte") as u8; 32];
    let key = fx["public_key"].as_str().expect("the key").to_string();
    assert_eq!(key, hex::encode(crate::net::identity::pq_object_keypair(&seed).public_key()), "the fixture's key is its seed's");
    let cases = fx["cases"].as_array().expect("cases");
    assert_eq!(cases.len(), 5, "five cases (the fifth, never chose, since BUG-241)");
    for (i, case) in cases.iter().enumerate() {
        let frame = &case["frame"];
        let now_ms = case["now_ms"].as_u64().expect("the clock");
        let mut gs = GuiState::default();
        gs.servers.server_url = ONE.to_string();
        gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
        gs.profile.profile_public_key = key.clone();
        let signed = take_own_copy_at(&mut gs, ONE, frame, "ann", now_ms).unwrap_or_else(|| panic!("case {i}: asked, so signed"));
        let f: serde_json::Value = serde_json::from_str(&signed).unwrap();
        assert_eq!(f["type"], "profile_sign", "case {i}");
        assert_eq!(f["at"], case["at"], "case {i}: the time");
        assert_eq!(f["signature"], case["signature"], "case {i}: the signature, byte for byte");

        let copy = current_copy(&gs).unwrap_or_else(|| panic!("case {i}: filed")).clone();
        let name = frame["name"].as_str().unwrap();
        let signed_at = frame["signed_at"].as_u64().unwrap();
        let pure = sign_frame(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), &key, name, &copy, signed_at, 0, now_ms).unwrap_or_else(|| panic!("case {i}: within the limits"));
        assert_eq!(pure, f, "case {i}: the pure signer makes the same frame");

        let fixed: PublicCopy = serde_json::from_value(case["copy"].clone()).expect("a copy");
        assert_eq!(public_copy_of(frame), fixed, "case {i}: the fixture's copy is the frame's");
        assert!(
            profile_copy::verify_copy(&key, &fixed, f["at"].as_u64().unwrap(), f["signature"].as_str().unwrap()),
            "case {i}: it verifies over the fixture's copy"
        );
    }
}

/// Each copy this app signs for a server is dated after the clock, after the copy that server
/// holds (`signed_at`), and after the last one this app signed for it, so two saves in the same
/// millisecond, or a server whose word lags behind a copy signed here, never give two copies the
/// same time or an older one. Another server's times are its own.
///
/// Seen red 2026-10-12 with `signed_here` not recorded in `take_own_copy_at`: "dated after the
/// last one signed here" failed.
#[test]
fn each_edit_is_dated_after_the_newest_seen_on_that_server() {
    let (mut gs, _sent, key) = ann_unlocked_on(ONE);
    let first = at_of(take_own_copy_at(&mut gs, ONE, &anns_copy_asking(&key, 0), "Ann", NOW_MS));
    assert_eq!(first, NOW_MS, "nothing newer seen: the clock");
    let second = at_of(take_own_copy_at(&mut gs, ONE, &anns_copy_asking(&key, 0), "Ann", NOW_MS));
    assert_eq!(second, NOW_MS + 1, "dated after the last one signed here");
    let ahead = NOW_MS + 90_000; // a copy from a device whose clock runs fast
    let third = at_of(take_own_copy_at(&mut gs, ONE, &anns_copy_asking(&key, ahead), "Ann", NOW_MS));
    assert_eq!(third, ahead + 1, "dated after the copy the server holds");
    let fourth = at_of(take_own_copy_at(&mut gs, ONE, &anns_copy_asking(&key, 0), "Ann", NOW_MS + 1_000));
    assert_eq!(fourth, ahead + 2, "and after it still, while the server's word lags");
    let on_two = at_of(take_own_copy_at(&mut gs, TWO, &anns_copy_asking(&key, 0), "Ann", NOW_MS));
    assert_eq!(on_two, NOW_MS, "a server's times are its own");
}

/// With the identity locked (the seed not in memory), a seed that is not 32 bytes, or no key,
/// nothing is signed and nothing is sent; the copy is filed all the same. Unlocked, the same ask
/// is signed.
///
/// Seen red 2026-10-12 with the lock check taken out of `take_own_copy_at` (the seed read as
/// `private_key_bytes.clone().unwrap_or_default()`, the key check kept): "locked: nothing signed"
/// failed.
#[test]
fn a_locked_identity_signs_nothing() {
    let (mut gs, sent) = ann_on(ONE);
    let (seed, key) = seed_and_key();
    gs.profile.profile_public_key = key.clone(); // the app knows who she is; the seed stays locked away
    let asking = anns_copy_asking(&key, 0);
    assert!(take_own_copy(&mut gs, ONE, &asking, "Ann").is_none(), "locked: nothing signed");
    assert!(current_copy(&gs).is_some(), "the copy is filed all the same");
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed.secret()[..16]);
    assert!(gs.identity.identity_keys.is_none(), "16 bytes make no key holder, so the app stays locked");
    assert!(take_own_copy(&mut gs, ONE, &asking, "Ann").is_none(), "a seed that is not 32 bytes signs nothing");
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(seed.secret());
    gs.profile.profile_public_key = String::new();
    assert!(take_own_copy(&mut gs, ONE, &asking, "Ann").is_none(), "no key, nothing signed");
    pump(&mut gs);
    assert!(frames(&sent).iter().all(|f| f["type"] != "profile_sign"), "nothing sent");
    assert!(gs.profile.own_profile.signed_here.is_empty(), "no time recorded");
    gs.profile.profile_public_key = key;
    assert!(take_own_copy(&mut gs, ONE, &asking, "Ann").is_some(), "unlocked, the same ask is signed");
}

/// AN ERASE CARRIES HER WITHDRAWAL (BUG-191 Wave 2B): Settings > Account's erase sends the typed
/// name and the withdrawal of the copy of her profile that other servers keep, signed with her key
/// and dated after the copy the server she is on holds (its last own copy said a minute ahead,
/// without asking her to sign anything), so the server keeps it and passes it on before it erases.
/// The relay reads the frame as an erase with that withdrawal. A copy addressed to another of her
/// keys, and another server's copy, do not move the time; a second press is dated after the
/// first. Locked, the erase goes without one.
///
/// Seen red 2026-10-12 with `held_at` not recorded in `take_own_copy_at`: "dated after the copy
/// the server holds" (left 1760000000000, right 1760000060001); and with the withdrawal left out
/// of `erase_frame_at`: "the erase carries the withdrawal".
#[test]
fn an_erase_carries_her_withdrawal_dated_after_the_copy_held() {
    let (mut gs, _sent, key) = ann_unlocked_on(ONE);
    let ahead = NOW_MS + 60_000;
    let mut quiet = anns_copy_asking(&key, ahead);
    quiet["sign_now"] = false.into();
    assert!(take_own_copy_at(&mut gs, ONE, &quiet, "Ann", NOW_MS).is_none(), "test setup: nothing asked, nothing signed");
    let mut phones = quiet.clone();
    phones["target"] = "ab".repeat(profile_copy::KEY_HEX_LEN / 2).into();
    phones["signed_at"] = (ahead + 900_000).into();
    take_own_copy_at(&mut gs, ONE, &phones, "Ann", NOW_MS);
    let mut on_two = quiet.clone();
    on_two["signed_at"] = (ahead + 500_000).into();
    take_own_copy_at(&mut gs, TWO, &on_two, "Ann", NOW_MS);

    let f = erase_frame_at(&mut gs, "Ann", NOW_MS);
    assert_eq!((f["type"].as_str(), f["confirm_name"].as_str()), (Some("account_delete"), Some("Ann")));
    let w = &f["withdrawal"];
    assert!(w.is_object(), "the erase carries the withdrawal: {f}");
    assert_eq!(w.as_object().unwrap().len(), 2, "the time and the signature only: {w}");
    let at = w["at"].as_u64().expect("a time");
    assert_eq!(at, ahead + 1, "dated after the copy the server holds");
    let sig = w["signature"].as_str().expect("a signature");
    assert!(profile_copy::verify_copy(&key, &profile_copy::withdrawal(), at, sig), "her signature over the withdrawal");
    assert!(!profile_copy::verify_copy(&key, &public_copy_of(&quiet), at, sig), "and over nothing else");
    match serde_json::from_value::<crate::relay::relay::RelayMessage>(f.clone()) {
        Ok(crate::relay::relay::RelayMessage::AccountDelete { confirm_name, withdrawal: Some(w) }) => {
            assert_eq!((confirm_name.as_str(), w.at, w.signature.as_str()), ("Ann", at, sig), "the relay reads what was sent");
        }
        other => panic!("the relay reads it as an erase with its withdrawal: {other:?}"),
    }

    let again = erase_frame_at(&mut gs, "Ann", NOW_MS);
    assert_eq!(again["withdrawal"]["at"].as_u64(), Some(at + 1), "a second press is dated after the first");

    gs.identity.identity_keys = None;
    let locked = erase_frame_at(&mut gs, "Ann", NOW_MS);
    assert_eq!(locked, serde_json::json!({ "type": "account_delete", "confirm_name": "Ann" }), "locked: the erase goes without one");
}

/// THE LINKS ARE SAVED IN TWO SETS, AND AN EDIT STAYS (2026-11-29, BUG-436: until then the Social
/// links section saved nothing, and every save sent the server's links back as they were). The
/// server's copy fills the Social links; a link added here starts friends only; "I'm live" goes
/// in the public set, beside the public stream link; a copy that arrives while the links are being
/// edited leaves the edit alone; and a set in the shape from before (a fixed object of handles)
/// reads as no links, so a save never sends it back for the server to refuse the whole update.
///
/// Seen red 2026-11-29 with `whole_update` still sending `server.socials`: "I'm live beside the
/// public stream" failed (left the server's public set, without the live time); and with `show`
/// keeping the edited list whole (the critic's review): "her edits and the other device's, link by
/// link" failed (left Twitch, which the other device had removed, right Kick).
#[test]
fn the_links_are_saved_in_two_sets_and_an_edit_stays() {
    let (mut gs, sent) = ann_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    pump(&mut gs);
    let urls: Vec<(&str, bool, bool)> = gs.profile.profile_links.links.iter().map(|l| (l.url.as_str(), l.friends_only, l.stream)).collect();
    assert_eq!(urls, vec![("https://www.twitch.tv/ann", false, true), ("https://www.facebook.com/ann", true, false)], "the server's links, public first");

    gs.profile.profile_links.add_text = "example.org/ann".into();
    assert!(gs.profile.profile_links.add(&[]), "added");
    assert!(gs.profile.profile_links.links[2].friends_only, "a new link starts friends only");
    gs.profile.profile_links.live = Some(1_764_400_000_000);
    want_save(&mut gs);
    pump(&mut gs);
    let f = updates(&sent).pop().expect("an update");
    assert_eq!(f["socials"], r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#, "I'm live beside the public stream");
    assert_eq!(f["socials_for_friends"], r#"{"links":[{"url":"https://www.facebook.com/ann"},{"url":"https://example.org/ann"}]}"#, "her new link goes in the friends set");

    // A copy from another device arrives while she is still editing (it swapped her Twitch for a
    // Kick channel): the two are put together link by link (the critic's review of 2026-11-29). Her
    // edits stand (Facebook removed, example.org added, live on); what she left alone follows the
    // copy (Twitch gone, Kick there).
    gs.profile.profile_links.links.remove(1);
    let mut elsewhere = anns_own_copy();
    elsewhere["socials"] = serde_json::Value::String(r#"{"links":[{"url":"https://kick.com/ann","stream":true}]}"#.into());
    keep_copy(&mut gs, ONE, own_copy(&elsewhere, "Ann").unwrap());
    pump(&mut gs);
    let urls: Vec<(&str, bool, bool)> = gs.profile.profile_links.links.iter().map(|l| (l.url.as_str(), l.friends_only, l.stream)).collect();
    assert_eq!(urls, vec![("https://kick.com/ann", false, true), ("https://example.org/ann", true, false)], "her edits and the other device's, link by link");
    assert_eq!(gs.profile.profile_links.live, Some(1_764_400_000_000), "her live time stands");

    // A server still holding the old shape: it reads as no links, and goes back as none.
    let (mut old, sent_old) = ann_on(TWO);
    let mut copy = anns_own_copy();
    copy["socials"] = serde_json::Value::String(r#"{"github":"ann","twitter":"ann"}"#.into());
    keep_copy(&mut old, TWO, own_copy(&copy, "Ann").unwrap());
    pump(&mut old);
    assert!(old.profile.profile_links.links.iter().all(|l| l.friends_only), "only her friends' link: the old shape is no links");
    want_save(&mut old);
    pump(&mut old);
    assert_eq!(updates(&sent_old).pop().expect("an update")["socials"], "{}", "never the old shape back");
}

/// SIGNED IN UNDER A PLACEHOLDER NAME, NOTHING IS ASKED FOR OR SENT, AND A SAVE SAYS WHY (2026-11-29,
/// the critic's review): a server keeps no profile under "Player" or "DesktopUser_1234" (its one row
/// was shared by everyone using the name), so the app neither asks for its "own" copy every 30
/// seconds nor sends a save the server would refuse, and the note says to choose a name first.
///
/// Seen red 2026-11-29 with the placeholder check taken out of `pump`: "nothing is asked for under
/// Player" failed (left a profile_request, right none).
#[test]
fn under_a_placeholder_name_nothing_is_asked_for_or_sent() {
    let mut gs = GuiState::default();
    gs.servers.server_url = ONE.to_string();
    let (client, sent) = crate::net::ws_client::WsClient::recording_as("Player");
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    pump(&mut gs);
    want_save(&mut gs);
    pump(&mut gs);
    assert!(frames(&sent).is_empty(), "nothing is asked for under Player");
    assert!(gs.profile.profile_network_saved_note.starts_with("Not saved") && gs.profile.profile_network_saved_note.contains("Player"), "{}", gs.profile.profile_network_saved_note);
    assert!(gs.profile.own_profile.wanted.is_none(), "the save is dropped, not left waiting");
}

/// A LINK SET THE SERVER WOULD REFUSE GOES AS THE SERVER HOLDS IT (2026-11-29), as a refused field
/// does (`checked_mine`): one bad set would refuse the WHOLE update, the privacy choices with it,
/// so the save goes without the links and the note names them.
///
/// Seen red 2026-11-29 with the links check left out of `checked_mine` (and `whole_update` sending
/// the server's links): the list of fields left out was empty (left [], right [\"links\"]).
#[test]
fn a_link_set_the_server_would_refuse_goes_as_the_server_holds_it() {
    let (mut gs, sent) = ann_on(ONE);
    keep_copy(&mut gs, ONE, own_copy(&anns_own_copy(), "Ann").unwrap());
    pump(&mut gs);
    for i in 0..50 {
        gs.profile.profile_links.links.push(crate::gui::pages::profile_links::EditLink { url: format!("https://e{i}.example"), friends_only: false, stream: false });
    }
    assert!(crate::gui::pages::profile_links::problem(&gs.profile.profile_links).is_some(), "the page says why beside the list");
    want_save(&mut gs);
    pump(&mut gs);
    let f = updates(&sent).pop().expect("an update");
    assert_eq!(f["socials"], ANN_PUBLIC_LINKS, "the save goes without them");
    assert_eq!(gs.profile.own_profile.left_out, vec!["links"]);
    assert!(gs.profile.profile_network_saved_note.contains(humanity_core::i18n::t("profile_links.title")), "{}", gs.profile.profile_network_saved_note);
}

/// THE WORDS UNDER UNFOLLOW AND BLOCK NAME THIS ACCOUNT'S OTHER DEVICES (2026-11-29, BUG-437): each
/// device linked to the name has a key of its own and gives passes of its own, and one cannot yet
/// take back another's, so when the server's device list shows other devices, the profile card says
/// that Unfollow and Block take back only what this device gave, naming them (by label, or the start
/// of the key). This device is never one of them; no other device, or another server's list, says
/// nothing.
///
/// Seen red 2026-11-29 with `note_devices` keeping this device too: "this device is not one of the
/// others" failed.
#[test]
fn the_other_devices_are_named_under_unfollow_and_block() {
    let mut gs = GuiState::default();
    gs.servers.server_url = ONE.to_string();
    assert!(other_devices_words(&gs).is_none(), "no list yet: no words");
    let list = serde_json::json!({ "type": "device_list", "devices": [
        { "public_key": "aaaaaaaaaaaaaaaa", "label": "Laptop", "is_current": true, "registered_at": 1, "is_online": true },
        { "public_key": "bbbbbbbbbbbbbbbb", "label": " Phone ", "is_current": false, "registered_at": 2, "is_online": false },
        { "public_key": "cccccccccccccccc", "label": null, "is_current": false, "registered_at": 3, "is_online": false },
    ] });
    note_devices(&mut gs, &list);
    assert_eq!(gs.profile.own_profile.other_devices.as_ref().map(|(_, n)| n.clone()), Some(vec!["Phone".to_string(), "cccccccc".to_string()]), "this device is not one of the others");
    let words = other_devices_words(&gs).expect("words with other devices");
    assert!(words.contains("Phone, cccccccc"), "{words}");
    gs.servers.server_url = TWO.to_string();
    assert!(other_devices_words(&gs).is_none(), "another server's list says nothing here");
    gs.servers.server_url = ONE.to_string();
    note_devices(&mut gs, &serde_json::json!({ "type": "device_list", "devices": [{ "public_key": "aaaaaaaaaaaaaaaa", "is_current": true }] }));
    assert!(other_devices_words(&gs).is_none(), "only this device: no words");
}

/// THE NAME THE SERVER SETTLED ON COUNTS, NOT THE ONE OFFERED (2026-11-29, the second critic's
/// review): a socket that offered "DesktopUser_1234" and was settled by the server on the person's
/// own name ("Ann", the name her key is known by) was told it could not save, and asked for no copy
/// of her own. The settled name comes in her own entry of `peer_list`; until it comes the offered
/// name stands, and a new socket offering another name starts from its own again.
///
/// Seen red 2026-11-29 with `socket_name` answering the offered name: "settled on her own name: not
/// a placeholder" failed.
#[test]
fn the_name_the_server_settled_on_counts_not_the_one_offered() {
    let mut gs = GuiState::default();
    gs.servers.server_url = ONE.to_string();
    gs.profile.profile_public_key = "ann_key".to_string();
    let (client, sent) = crate::net::ws_client::WsClient::recording_as("DesktopUser_1234");
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    assert_eq!(placeholder_socket_name(&gs).as_deref(), Some("DesktopUser_1234"), "until the list comes, the name offered");
    let list = serde_json::json!({ "type": "peer_list", "peers": [
        { "public_key": "bob_key", "display_name": "Bob" },
        { "public_key": "ann_key", "display_name": "Ann" },
    ] });
    note_settled_name(&mut gs, &list);
    assert!(placeholder_socket_name(&gs).is_none(), "settled on her own name: not a placeholder");
    assert_eq!(socket_name(&gs), "Ann");
    pump(&mut gs);
    let asked = frames(&sent);
    assert!(asked.iter().any(|f| f["type"] == "profile_request" && f["name"] == "Ann"), "her own copy is asked for under the settled name: {asked:?}");
    let copy = own_copy(&anns_own_copy(), &socket_name(&gs)).expect("her own copy, named as settled");
    keep_copy(&mut gs, ONE, copy);
    want_save(&mut gs);
    pump(&mut gs);
    let saved = updates(&sent);
    assert_eq!(saved.len(), 1, "and her save goes");
    // With the copy its links started from, for the server to put them together with anything
    // another device saved since (the relay's storage/profile.rs `save_profile_as`).
    let base = &saved[0]["links_base"];
    assert_eq!((base["socials"].as_str(), base["socials_for_friends"].as_str()), (Some(ANN_PUBLIC_LINKS), Some(ANN_FRIENDS_LINKS)), "{base}");

    let (client, _) = crate::net::ws_client::WsClient::recording_as("Annie");
    gs.chat.ws_client = Some(client);
    assert_eq!(socket_name(&gs), "Annie", "a new socket offering another name: its own until its list comes");
}
