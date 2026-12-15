// Child of chat/voice_note.rs (#[path]): voice messages in a conversation, end to end on this
// device with a stand-in microphone (net/voice_note.rs `set_stand_in`: a test build never opens a
// real one), a stand-in server (`set_test_upload`, `set_test_fetch`: a test build never uploads or
// fetches) and kira's mock mixer (no sound card, nothing heard).
//
// Measured on the file the server would have received, on what egui drew and on the state a press
// left, never on what the code was told.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::net::voice_note::{set_stand_in, StandIn};
use std::f32::consts::TAU;
use std::time::{Duration, Instant};

const SERVER: &str = "https://chat.example";
const DM: &str = "dm:pat_key";

/// `ms` of 440 Hz.
fn tone(ms: u64) -> Vec<f32> {
    (0..(ms * 48) as usize).map(|i| 0.4 * (TAU * 440.0 * i as f32 / 48_000.0).sin()).collect()
}

/// Me, signed in on the server, in a direct message with Pat.
fn in_dm() -> GuiState {
    let mut gs = GuiState::default();
    gs.servers.server_url = SERVER.into();
    gs.profile.profile_public_key = "me".into();
    gs.chat.chat_active_channel = DM.into();
    gs.chat.upload_token = Some((SERVER.into(), "tok".into()));
    gs
}

/// Wait (at most ten seconds) for `done`, ticking the voice messages as each frame does.
fn tick_until(ctx: &egui::Context, gs: &mut GuiState, what: &str, mut done: impl FnMut(&GuiState) -> bool) {
    let start = Instant::now();
    loop {
        tick(ctx, gs);
        if done(gs) {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "waited ten seconds for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// How long the recording on screen has heard.
fn heard(gs: &GuiState) -> u64 {
    gs.calls.voice_notes.active.as_ref().map_or(0, |a| a.recorder.elapsed_ms())
}

/// The button's press, held at `at` from `pos`.
fn press_at(gs: &mut GuiState, pos: egui::Pos2, now: f64) {
    press(gs, Press { pressed: true, down: true, clicked: false, pointer: Some(pos), now });
}

/// Still held, the pointer now at `pos`.
fn hold_at(gs: &mut GuiState, pos: egui::Pos2, now: f64) {
    press(gs, Press { pressed: false, down: true, clicked: false, pointer: Some(pos), now });
}

/// Let go; `clicked` as egui would say it (a short press let go on the button).
fn let_go(gs: &mut GuiState, pos: egui::Pos2, now: f64, clicked: bool) {
    press(gs, Press { pressed: false, down: false, clicked, pointer: Some(pos), now });
}

/// The sealed file and the marker a voice message went as: waits for the upload the stand-in
/// server received and the marker its worker made.
fn sent(gs: &mut GuiState, server: &mpsc::Receiver<attach_send::Upload>) -> (attach_send::Upload, String) {
    let up = server.recv_timeout(Duration::from_secs(10)).expect("the server received a file");
    let (made_for, rx) = gs.chat.clipboard_upload.take().expect("the upload is the conversation's upload");
    assert_eq!(made_for, DM, "made for the conversation it was recorded in");
    let marker = rx.recv_timeout(Duration::from_secs(10)).unwrap().expect("its marker");
    (up, marker)
}

/// HOLD, SPEAK, LET GO: IT GOES SEALED. A press on Voice records from the microphone; letting go
/// after the tap time stops it, and the file goes up exactly as any private file does (attach_send's
/// sealed path): only ciphertext under the neutral name, the key in the marker, which says it is a
/// voice message and how long. The key opens the server's copy back to an Ogg Opus file this app
/// plays at the length recorded. While it goes, the bar says so; once it has gone, that line goes.
/// Seen red 2026-12-08 with `run_voice` returning `run`'s plain file marker: "the marker says it is
/// a voice message, and how long" failed.
#[test]
fn hold_speak_and_let_go_sends_it_sealed() {
    let ctx = crate::gui::headless::context();
    let (to_server, server) = mpsc::channel();
    set_test_upload(Some(to_server));
    set_stand_in(Some(StandIn::Sound(tone(1_500))));
    let mut gs = in_dm();
    let at = egui::pos2(300.0, 600.0);
    press_at(&mut gs, at, 10.0);
    assert!(gs.calls.voice_notes.active.is_some(), "the press records");
    tick_until(&ctx, &mut gs, "1.5 s heard", |gs| heard(gs) == 1_500);
    hold_at(&mut gs, at + egui::vec2(10.0, -5.0), 11.0);
    let_go(&mut gs, at, 11.6, false);
    assert!(gs.calls.voice_notes.active.is_none(), "letting go stops it");
    tick_until(&ctx, &mut gs, "the upload", |gs| gs.chat.clipboard_upload.is_some());
    assert_eq!(gs.calls.voice_notes.line.as_ref().map(|l| l.words.as_str()), Some(t("voice_note.sending")));
    let (up, marker) = sent(&mut gs, &server);
    assert!(up.encrypted && !up.share, "sealed, never shared");
    assert_eq!((up.filename.as_str(), up.mime.as_str()), ("attachment.enc", "application/octet-stream"), "under the neutral name and type");
    assert_ne!(&up.bytes[..4], b"OggS", "the server never sees the sound");
    assert_eq!(crate::net::dm_pq::file_marker_voice_ms(&marker), Some(1_500), "the marker says it is a voice message, and how long");
    let att = crate::net::dm_pq::parse_file_marker(&marker).unwrap();
    assert_eq!((att.name.as_str(), att.mime.as_str(), att.url.as_str()), (crate::net::dm_pq::VOICE_FILE_NAME, crate::net::dm_pq::VOICE_MIME, "/uploads/voice-test.enc"));
    let plain = crate::net::dm_pq::decrypt_attachment(&up.bytes, &att.k, &att.n).expect("the marker's key opens it");
    assert_eq!(att.size, plain.len() as u64);
    let rules = vn::rules();
    let sound = vn::decode(&plain, rules.max_bytes(), rules.max_ms()).expect("an Ogg Opus file this app plays");
    assert_eq!(sound.ms, 1_500);
    tick(&ctx, &mut gs);
    assert!(gs.calls.voice_notes.line.is_none(), "once it has gone, the sending line goes");
    set_test_upload(None);
    set_stand_in(None);
}

/// A TAP RECORDS WITHOUT HOLDING; SEND SENDS AND CANCEL THROWS IT AWAY. A press let go before the
/// tap time keeps recording until the button is pressed again (or Send); the keyboard's Enter on the
/// focused button (a click with no press) starts one the same way; Cancel stops it and nothing is
/// sent or said.
/// Seen red 2026-12-08 with the tap time ignored (every release stopped): "a tap keeps recording"
/// failed.
#[test]
fn a_tap_records_without_holding_and_cancel_throws_it_away() {
    let ctx = crate::gui::headless::context();
    let (to_server, server) = mpsc::channel();
    set_test_upload(Some(to_server));
    set_stand_in(Some(StandIn::Sound(tone(1_000))));
    let mut gs = in_dm();
    let at = egui::pos2(300.0, 600.0);
    press_at(&mut gs, at, 10.0);
    let_go(&mut gs, at, 10.2, true);
    assert_eq!(gs.calls.voice_notes.active.as_ref().map(|a| a.mode), Some(Mode::Tap), "a tap keeps recording");
    tick_until(&ctx, &mut gs, "1 s heard", |gs| heard(gs) == 1_000);
    press_at(&mut gs, at, 13.0);
    assert!(gs.calls.voice_notes.active.is_some(), "the second press alone does not stop it");
    let_go(&mut gs, at, 13.1, true);
    assert!(gs.calls.voice_notes.active.is_none(), "the second tap stops it");
    tick_until(&ctx, &mut gs, "the upload", |gs| gs.chat.clipboard_upload.is_some());
    let (_, marker) = sent(&mut gs, &server);
    assert_eq!(crate::net::dm_pq::file_marker_voice_ms(&marker), Some(1_000));

    // The keyboard: Enter on the focused button, then Cancel.
    press(&mut gs, Press { pressed: false, down: false, clicked: true, pointer: None, now: 20.0 });
    assert_eq!(gs.calls.voice_notes.active.as_ref().map(|a| a.mode), Some(Mode::Tap), "Enter starts one without holding");
    tick_until(&ctx, &mut gs, "1 s heard", |gs| heard(gs) == 1_000);
    discard(&mut gs);
    tick_until(&ctx, &mut gs, "the end", |gs| gs.calls.voice_notes.finishing.is_none());
    assert!(gs.chat.clipboard_upload.is_none() && server.try_recv().is_err(), "Cancel sends nothing");
    assert!(gs.calls.voice_notes.line.is_none(), "and says nothing");
    set_test_upload(None);
    set_stand_in(None);
}

/// SLIDE AWAY BEFORE LETTING GO: NOTHING IS SENT. Held and slid further than the rules' distance,
/// the bar says letting go cancels, and letting go there throws it away; slid back, it sends again.
/// Seen red 2026-12-08 with the slid-away check taken out of letting go: "slid away, letting go
/// cancels" failed (it was sent).
#[test]
fn sliding_away_before_letting_go_throws_it_away() {
    let ctx = crate::gui::headless::context();
    let (to_server, server) = mpsc::channel();
    set_test_upload(Some(to_server));
    set_stand_in(Some(StandIn::Sound(tone(1_000))));
    let mut gs = in_dm();
    let at = egui::pos2(300.0, 600.0);
    let far = at + egui::vec2(vn::rules().slide_cancel_points + 8.0, 0.0);
    press_at(&mut gs, at, 10.0);
    tick_until(&ctx, &mut gs, "1 s heard", |gs| heard(gs) == 1_000);
    hold_at(&mut gs, far, 11.0);
    assert!(gs.calls.voice_notes.active.as_ref().unwrap().slid_away);
    let mut screen = Screen::new();
    assert!(screen.shows(&mut gs, t("voice_note.release_cancels")), "the bar says letting go cancels");
    hold_at(&mut gs, at, 11.2);
    assert!(!gs.calls.voice_notes.active.as_ref().unwrap().slid_away, "slid back: it would send");
    hold_at(&mut gs, far, 11.4);
    let_go(&mut gs, far, 11.5, false);
    tick_until(&ctx, &mut gs, "the end", |gs| gs.calls.voice_notes.active.is_none() && gs.calls.voice_notes.finishing.is_none());
    assert!(gs.chat.clipboard_upload.is_none() && server.try_recv().is_err(), "slid away, letting go cancels");
    set_test_upload(None);
    set_stand_in(None);
}

/// WHAT IS NOT SENT SAYS WHY, AND ONE WAITS ITS TURN. Shorter than the rules' least: "too short",
/// nothing sent. Bigger than the person's private-file limit on this server: its size and the limit
/// in words. While another file is still going: "will go as soon as", and it goes when that one is
/// done. A recording whose conversation is left is thrown away.
/// Seen red 2026-12-08 with `finished` sending at once whatever was going: the line said "Sending
/// your voice message…" where it should say it waits for the file before it.
#[test]
fn what_is_not_sent_says_why_and_one_waits_its_turn() {
    let ctx = crate::gui::headless::context();
    let (to_server, server) = mpsc::channel();
    set_test_upload(Some(to_server));
    let mut gs = in_dm();
    let rules = vn::rules();

    // Too short, through the button.
    set_stand_in(Some(StandIn::Sound(tone(400))));
    let at = egui::pos2(300.0, 600.0);
    press_at(&mut gs, at, 10.0);
    tick_until(&ctx, &mut gs, "0.4 s heard", |gs| heard(gs) == 400);
    let_go(&mut gs, at, 11.0, false);
    tick_until(&ctx, &mut gs, "the end", |gs| gs.calls.voice_notes.finishing.is_none());
    assert_eq!(gs.calls.voice_notes.line.as_ref().map(|l| l.words.as_str()), Some(t("voice_note.too_short")));
    assert!(server.try_recv().is_err(), "too short: nothing sent");

    // Too big for this person's private-file limit here.
    gs.chat.upload_limits = attach_send::UploadLimits { server: SERVER.into(), key: "me".into(), room: None, private: Some(500 * 1024) };
    finished(&mut gs, DM, Recording { bytes: vec![0; 600 * 1024], ms: 60_000 }, false);
    let line = gs.calls.voice_notes.line.clone().unwrap();
    assert!(line.warn && line.words.contains("600 KB") && line.words.contains("500 KB"), "its size and the limit: {}", line.words);
    assert!(gs.chat.clipboard_upload.is_none());

    // Another file still going: it waits, then goes.
    let good = vn::encode_pcm(&tone(1_200), rules.level("").bitrate_bps, 7).unwrap();
    let (_busy_tx, busy_rx) = mpsc::channel();
    gs.chat.clipboard_upload = Some((DM.to_string(), busy_rx));
    finished(&mut gs, DM, good, false);
    assert_eq!(gs.calls.voice_notes.line.as_ref().map(|l| l.words.as_str()), Some(t("voice_note.waiting")));
    tick(&ctx, &mut gs);
    assert!(server.try_recv().is_err(), "it waits its turn");
    gs.chat.clipboard_upload = None;
    tick(&ctx, &mut gs);
    let (_, marker) = sent(&mut gs, &server);
    assert_eq!(crate::net::dm_pq::file_marker_voice_ms(&marker), Some(1_200));

    // The conversation left while recording: thrown away.
    set_stand_in(Some(StandIn::Sound(tone(1_000))));
    press_at(&mut gs, at, 20.0);
    tick_until(&ctx, &mut gs, "1 s heard", |gs| heard(gs) == 1_000);
    gs.chat.chat_active_channel = "general".into();
    tick_until(&ctx, &mut gs, "the end", |gs| gs.calls.voice_notes.active.is_none() && gs.calls.voice_notes.finishing.is_none());
    assert!(server.try_recv().is_err() && gs.chat.clipboard_upload.is_none(), "left: nothing sent");
    set_test_upload(None);
    set_stand_in(None);
}

/// NO MICROPHONE: SAID IN WORDS, WITH WHAT WORKS INSTEAD. The reason the system gave, that typing
/// works, and nothing sent; the microphone held by a call says so too.
/// Seen red 2026-12-08 with `error_words` giving the bare reason: the line's check failed.
#[test]
fn no_microphone_is_said_in_words() {
    let ctx = crate::gui::headless::context();
    set_stand_in(Some(StandIn::Missing("no microphone was found".into())));
    let mut gs = in_dm();
    press_at(&mut gs, egui::pos2(300.0, 600.0), 10.0);
    tick_until(&ctx, &mut gs, "the end", |gs| gs.calls.voice_notes.line.is_some());
    let line = gs.calls.voice_notes.line.clone().unwrap();
    assert!(line.warn && line.words.contains("no microphone was found") && line.words.contains("type a message"), "{}", line.words);
    let mut screen = Screen::new();
    assert!(screen.shows(&mut gs, "no microphone was found"), "the line is drawn over the box");
    assert!(error_words(&RecordError::InUse).contains("type a message"), "a call holding it says what works instead");
    set_stand_in(None);
}

/// THE VOICE BUTTON IS OFFERED ONLY WHERE FILES ARE SEALED: a direct message and a group, on a
/// desktop's row and a phone's; never a server's room or the scratchpad.
/// Seen red 2026-12-08 with `offered_here` answering true everywhere: "never in a server's room"
/// failed.
#[test]
fn the_voice_button_is_offered_only_where_files_are_sealed() {
    let mut screen = Screen::new();
    for (channel, offered) in [(DM, true), ("p2pgroup:g1", true), ("general", false), ("scratchpad", false)] {
        let mut gs = in_dm();
        gs.chat.chat_active_channel = channel.into();
        for phone in [false, true] {
            let out = screen.draw(&mut gs, vec![], |ui, theme, gs| {
                ui.horizontal(|ui| {
                    if phone {
                        super::super::composer_tools::phone_tools(ui, theme, gs, 0.0)
                    } else {
                        super::super::composer_tools::inline(ui, theme, gs, 0.0)
                    }
                });
            });
            let drawn = find_text_in_shapes(&out.shapes, t("voice_note.button")).is_some_and(|f| f.text == t("voice_note.button"));
            assert_eq!(drawn, offered, "{channel} (phone: {phone}): never in a server's room");
        }
    }
}

/// A PHONE ASKS FOR THE MICROPHONE FIRST, IN A VOICE MESSAGE'S OWN WORDS, AND RECORDS NOTHING BY
/// ITSELF. Voice on a phone whose microphone is not allowed yet opens the call gate's card with the
/// voice message's reason; nothing records; once Android allows it the card closes and still nothing
/// records (a hold cannot outlast the question: the card said to press Voice again).
/// Seen red 2026-12-08 with `start` skipping the call gate.
#[test]
fn a_phone_asks_for_the_microphone_first_and_records_nothing_by_itself() {
    let mic = PhoneMic::needing_asking();
    let mut gs = in_dm();
    let mut screen = Screen::new();
    press_at(&mut gs, egui::pos2(300.0, 600.0), 10.0);
    assert!(gs.calls.voice_notes.active.is_none(), "nothing records before the microphone is allowed");
    assert!(gs.calls.call_gate.showing());
    assert!(screen.shows_modals(&mut gs, t("voice_note.mic_why")), "the voice message's reason");
    assert!(screen.shows_modals(&mut gs, t("voice_note.gate_title")));
    mic.0.borrow_mut().allowed = true;
    screen.modals(&mut gs);
    screen.modals(&mut gs);
    assert!(!gs.calls.call_gate.showing(), "allowed: the card closes");
    assert!(gs.calls.voice_notes.active.is_none(), "and nothing records by itself");
    PhoneMic::done();
}

/// THE PLAYER ROW: under a voice message, its sender, Play and its length, and not the file card;
/// nothing fetched until Play; Play fetches, opens and decodes the sealed file; the mixer gets it
/// and reports back; Pause pauses; one played to its end goes back to the start; a jump goes to the
/// mixer, and the bar shows a jump made while paused. A file that cannot be opened says so.
/// Seen red 2026-12-08 with `draw_player` fetching on its first draw: "nothing fetched until Play"
/// failed; and with the bar reading the mixer's place straight after a jump: "paused, the bar shows
/// the jump (it shows 0)" (the first run of this test found that bug in the code). The jump
/// reaching the mixer was NOT seen red at first: kira's mock buffer played 128 s, so the sound
/// ended whatever the jump did; with `set_mixer_buffer_seconds(1.0)` and the `seek_to` taken out it
/// failed: "the jump reached the mixer".
#[test]
fn the_player_row_plays_pauses_and_jumps() {
    let rules = vn::rules();
    let mut sound = vn::encode_pcm(&tone(2_000), rules.level("").bitrate_bps, 3).unwrap().bytes;
    let size = sound.len() as u64;
    let (k, n) = crate::net::dm_pq::encrypt_attachment_in_place(&mut sound).unwrap();
    let att = crate::net::dm_pq::DmAttachment { url: "/uploads/v.enc".into(), k, n, name: crate::net::dm_pq::VOICE_FILE_NAME.into(), mime: crate::net::dm_pq::VOICE_MIME.into(), size };
    let mut gs = in_dm();
    gs.chat.chat_messages = vec![crate::gui::ChatMessage {
        sender_name: "Pat".into(),
        sender_key: "me".into(), // my own: it plays without asking whatever the settings say
        content: crate::net::dm_pq::build_voice_marker(&att, 2_000),
        channel: DM.into(),
        timestamp_ms: 5,
        ..Default::default()
    }];
    let mut screen = Screen::new();
    let out = screen.rows(&mut gs, vec![]);
    for words in [tf("voice_note.player_label", &[("name", &"Pat")]), "0:00 / 0:02".to_string(), t("voice_note.play").to_string()] {
        assert!(find_text_in_shapes(&out.shapes, &words).is_some(), "{words:?} is drawn");
    }
    assert!(find_text_in_shapes(&out.shapes, crate::net::dm_pq::VOICE_FILE_NAME).is_none(), "a player, not the file card");
    let key = super::super::attach_view::cache_key(&att);
    assert!(matches!(gs.calls.voice_notes.players.get(&key).map(|p| &p.load), Some(Load::Idle)), "nothing fetched until Play");

    set_test_fetch(Some(sound.clone()));
    screen.tap_rows(&mut gs, t("voice_note.play"));
    assert!(gs.calls.voice_notes.players[&key].playing);
    let start = Instant::now();
    while !matches!(gs.calls.voice_notes.players[&key].load, Load::Ready(_)) {
        assert!(start.elapsed() < Duration::from_secs(10), "fetched, opened and decoded");
        screen.rows(&mut gs, vec![]);
        std::thread::sleep(Duration::from_millis(5));
    }
    let Load::Ready(frames) = &gs.calls.voice_notes.players[&key].load else { unreachable!() };
    assert_eq!(frames.len(), 2_000 * 48, "the whole sound, at its length");

    let mut audio = humanity_core::audio::AudioManager::without_device();
    audio.set_mixer_buffer_seconds(1.0); // one mixer buffer plays one second of the 2 s sound
    sync_sound(&mut gs.calls.voice_notes, &mut audio);
    assert!(gs.calls.voice_notes.players[&key].handle.is_some(), "the mixer has it");
    assert!(screen.shows_rows(&mut gs, t("voice_note.pause")), "Pause while it plays");
    screen.tap_rows(&mut gs, t("voice_note.pause"));
    assert!(!gs.calls.voice_notes.players[&key].playing);
    sync_sound(&mut gs.calls.voice_notes, &mut audio);
    audio.run_mixer_once();
    let h = gs.calls.voice_notes.players.get_mut(&key).unwrap().handle.as_mut().unwrap();
    assert_eq!(h.state(), kira::sound::PlaybackState::Paused, "Pause pauses the mixer's sound");
    // A jump while paused. The mixer reports the last frame it PLAYED, so until it plays again it
    // still says 0: the bar must show the jump anyway, not snap back. (The two checks are gathered
    // and asserted together, so each is seen on its own when the code under it breaks.)
    let mut wrong = Vec::new();
    gs.calls.voice_notes.players.get_mut(&key).unwrap().seek = Some(1.5);
    sync_sound(&mut gs.calls.voice_notes, &mut audio);
    audio.run_mixer_once();
    sync_sound(&mut gs.calls.voice_notes, &mut audio);
    let pos = gs.calls.voice_notes.players[&key].pos;
    if (pos - 1.5).abs() > 1e-9 {
        wrong.push(format!("paused, the bar shows the jump (it shows {pos})"));
    }
    gs.calls.voice_notes.players.get_mut(&key).unwrap().playing = true;
    sync_sound(&mut gs.calls.voice_notes, &mut audio);
    // One buffer plays a second. From 1.5 s the 2 s sound ends within it; had the jump not reached
    // the mixer, it would be at 1 s and still playing.
    audio.run_mixer_once();
    sync_sound(&mut gs.calls.voice_notes, &mut audio);
    let p = &gs.calls.voice_notes.players[&key];
    if !(!p.playing && p.handle.is_none() && p.pos == 0.0) {
        wrong.push(format!("the jump reached the mixer: from 1.5 s it plays to its end and goes back to the start (playing {}, at {})", p.playing, p.pos));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");

    // One that cannot be opened.
    gs.calls.voice_notes.players.clear();
    set_test_fetch(Some(vec![0; 64]));
    screen.tap_rows(&mut gs, t("voice_note.play"));
    let start = Instant::now();
    while !matches!(gs.calls.voice_notes.players[&key].load, Load::Failed) {
        assert!(start.elapsed() < Duration::from_secs(10), "it fails");
        screen.rows(&mut gs, vec![]);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(screen.shows_rows(&mut gs, t("voice_note.cannot_play")), "and says so");
    set_test_fetch(None);
}

/// A voice message from someone this person does not accept files from waits for the click that
/// accepts it, with nothing fetched; one from someone whose card says Never shows the line only.
/// Seen red 2026-12-08 with `draw_player` drawing the player whatever the person accepts.
#[test]
fn a_voice_message_from_someone_not_accepted_waits() {
    let att = crate::net::dm_pq::DmAttachment { url: "/uploads/v.enc".into(), k: "a2V5".into(), n: "bm9uY2U=".into(), name: crate::net::dm_pq::VOICE_FILE_NAME.into(), mime: crate::net::dm_pq::VOICE_MIME.into(), size: 9_000 };
    let mut gs = in_dm();
    gs.prefs.settings.files_in_messages.accept_from = crate::net::files_policy::AcceptFrom::Nobody;
    gs.chat.chat_messages = vec![crate::gui::ChatMessage {
        sender_name: "Sam".into(),
        sender_key: "sam_key".into(),
        content: crate::net::dm_pq::build_voice_marker(&att, 2_000),
        channel: DM.into(),
        timestamp_ms: 5,
        ..Default::default()
    }];
    let mut screen = Screen::new();
    assert!(screen.shows_rows(&mut gs, t("voice_note.accept")), "it asks first");
    assert!(!screen.shows_rows(&mut gs, t("voice_note.play")), "no player before it is accepted");
    assert!(gs.calls.voice_notes.players.is_empty(), "nothing fetched");
    screen.tap_rows(&mut gs, t("voice_note.accept"));
    assert!(screen.shows_rows(&mut gs, t("voice_note.play")), "accepted: the player");
}

/// A DIRECT MESSAGE CARRYING A VOICE MESSAGE SAYS SO TO THE RELAY, AND NOTHING ELSE DOES: the
/// recipient's `dm_put` carries `voice_message: true` (so the relay holds their voice-message row,
/// relay/handlers/reach.rs), my own copy and a typed line carry no flag, and the sealed words are
/// the voice marker itself.
/// Seen red 2026-12-08 with the flag set on every put: "a typed line carries no flag" failed.
#[test]
fn a_voice_message_is_flagged_to_the_relay_and_nothing_else_is() {
    use crate::engine::block::tests::{app, identity, tidy};
    let ((sa, ka), (sb, kb)) = (identity(121), identity(122));
    let mut gs = app(&ka, &sa, "voice-flag");
    gs.servers.server_url = "https://recording.invalid".to_string();
    gs.identity.peer_kyber_keys.insert(kb.clone(), crate::net::dm_pq::DmPqKeypair::from_bip39_seed(sb.secret()).unwrap().public_base64());
    gs.chat.chat_active_channel = format!("dm:{kb}");
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    gs.chat.dm_fetch = crate::net::mailbox_fetch::MailboxFetch::already_read();
    let att = crate::net::dm_pq::DmAttachment { url: "/uploads/v.enc".into(), k: "a2V5".into(), n: "bm9uY2U=".into(), name: crate::net::dm_pq::VOICE_FILE_NAME.into(), mime: crate::net::dm_pq::VOICE_MIME.into(), size: 9_000 };
    let voice = crate::net::dm_pq::build_voice_marker(&att, 2_000);
    assert!(super::super::send_composed_content(&mut gs, &voice));
    assert!(super::super::send_composed_content(&mut gs, "typed words"));
    let puts: Vec<serde_json::Value> = sent.try_iter().map(|f| serde_json::from_str::<serde_json::Value>(&f).unwrap()).filter(|v| v["type"] == "dm_put").collect();
    let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed(sb.secret()).unwrap();
    let to_ben: Vec<&serde_json::Value> = puts.iter().filter(|v| v["to"] == kb.as_str()).collect();
    assert_eq!(to_ben.len(), 2, "one put each to Ben");
    let words = |v: &serde_json::Value| crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, v["content"].as_str().unwrap()).unwrap()).unwrap().text;
    assert_eq!(words(to_ben[0]), voice, "the sealed words are the voice marker");
    assert_eq!(to_ben[0]["voice_message"], true, "the voice message is flagged");
    assert!(to_ben[1].get("voice_message").is_none(), "a typed line carries no flag");
    assert!(puts.iter().filter(|v| v["to"] == ka.as_str()).all(|v| v.get("voice_message").is_none()), "my own copy carries none");
    tidy(&gs);
}

// ── The harness ─────────────────────────────────────────────────────────────

/// A headless screen.
struct Screen {
    ctx: egui::Context,
    theme: Theme,
    time: f64,
}

impl Screen {
    fn new() -> Self {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        Self { ctx, theme: crate::gui::theme::load_theme(), time: 10.0 }
    }

    /// One frame of `paint` in a central panel.
    fn draw(&mut self, gs: &mut GuiState, events: Vec<egui::Event>, mut paint: impl FnMut(&mut egui::Ui, &Theme, &mut GuiState)) -> egui::FullOutput {
        self.time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let theme = &self.theme;
        self.ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| paint(ui, theme, gs)));
        })
    }

    /// The recording bar, settled.
    fn shows(&mut self, gs: &mut GuiState, text: &str) -> bool {
        let mut out = self.draw(gs, vec![], |ui, theme, gs| draw_bar(ui, theme, gs));
        for _ in 0..2 {
            out = self.draw(gs, vec![], |ui, theme, gs| draw_bar(ui, theme, gs));
        }
        find_text_in_shapes(&out.shapes, text).is_some()
    }

    /// The conversation's rows.
    fn rows(&mut self, gs: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let ch = gs.chat.chat_active_channel.clone();
        self.draw(gs, events, |ui, theme, gs| super::super::rows::draw(ui, theme, gs, &ch, None))
    }

    fn shows_rows(&mut self, gs: &mut GuiState, text: &str) -> bool {
        let mut out = self.rows(gs, vec![]);
        for _ in 0..2 {
            out = self.rows(gs, vec![]);
        }
        find_text_in_shapes(&out.shapes, text).is_some()
    }

    /// Press and let go on `label` in the rows.
    fn tap_rows(&mut self, gs: &mut GuiState, label: &str) {
        self.rows(gs, vec![]);
        let out = self.rows(gs, vec![]);
        let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect.center();
        let m = egui::Modifiers::default();
        self.rows(gs, vec![egui::Event::PointerMoved(pos)]);
        self.rows(gs, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        self.rows(gs, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// The modals the call bar draws (the call gate's card among them), one frame.
    fn modals(&mut self, gs: &mut GuiState) -> egui::FullOutput {
        self.time += 0.25;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(412.0, 915.0))),
            time: Some(self.time),
            ..Default::default()
        };
        let theme = &self.theme;
        self.ctx.run_pass(input, |ctx| super::super::draw_call_bar(ctx, theme, gs))
    }

    fn shows_modals(&mut self, gs: &mut GuiState, text: &str) -> bool {
        let mut out = self.modals(gs);
        for _ in 0..3 {
            out = self.modals(gs);
        }
        find_text_in_shapes(&out.shapes, text).is_some()
    }
}

/// Android's answers about the microphone, as a test sets them.
#[derive(Default)]
struct Answers {
    allowed: bool,
}

#[derive(Clone, Default)]
struct PhoneMic(std::rc::Rc<std::cell::RefCell<Answers>>);

impl super::super::mic_access::MicAccess for PhoneMic {
    fn needs_asking(&self) -> bool {
        true
    }
    fn allowed(&self) -> bool {
        self.0.borrow().allowed
    }
    fn ask(&mut self) {}
    fn can_ask_again(&self) -> bool {
        true
    }
    fn open_settings(&mut self) {}
    fn remember_refused(&mut self, _for_good: bool) {}
}

impl PhoneMic {
    /// A phone whose microphone is not allowed yet, on this thread.
    fn needing_asking() -> Self {
        let mic = PhoneMic::default();
        super::super::mic_access::set_stand_in(Some(Box::new(mic.clone())));
        humanity_core::platform::device::set_phone_preview_here(Some(true));
        humanity_core::platform::device::set_missing_here(None);
        mic
    }

    fn done() {
        super::super::mic_access::set_stand_in(None);
        humanity_core::platform::device::set_phone_preview_here(None);
        humanity_core::platform::device::set_missing_here(None);
    }
}
