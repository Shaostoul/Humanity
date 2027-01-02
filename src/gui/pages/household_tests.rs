//! Tests of Home > Household (household.rs; ship homes increment 5b, lane 2B): the card drawn and
//! clicked headlessly, the way fleet_ledger_tests.rs drives its panel, over a real DM store and a
//! socket that records what is sent. Each was seen failing once on purpose; the failure text is in
//! its comment.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::net::dm_store::DmStore;
use crate::net::household::{GivenPermit, GivenState, HeldPermit, Judged, PermitKey, PermitPut};
use humanity_protocol::pq_crypto::{build_friend_cert, derive_dilithium_seed, DilithiumKeypair, FRIEND_PASS_DEFAULT_MAY};
use humanity_core::build_permission::Permit;
use serde_json::Value;
use std::sync::mpsc::Receiver;

/// The server every app here is on.
// The server these tests' apps are on, by the address passes and permits name (C8, 2026-11-21:
// a pass names the address the app opened; the DM store's identity, `set_pass_server`, takes it
// too, any text standing for the server's did:hum there).
const SERVER: &str = "relay.example";
const SERIAL: &str = "00112233445566778899aabbccddeeff";

/// The words the card must never say (plan 3.9): whole words, and the stems of the rest (so
/// "revoked" and "verified" count too).
const SECURITY_WORDS: [&str; 4] = ["key", "keys", "token", "tokens"];
const SECURITY_STEMS: [&str; 4] = ["certificat", "signatur", "revok", "verif"];

// ── An app to draw ───────────────────────────────────────────────────────────────────────────────

/// A signed-in app connected to its own store of [`SERVER`] (`tag` names it), with a socket that
/// records what is sent. `seed` and `me` are its identity (a made-up key is enough for drawing; a
/// real one is needed to send).
fn app(seed: &[u8], me: &str, tag: &str) -> (GuiState, Receiver<String>) {
    let mut gs = GuiState::default();
    gs.profile.profile_public_key = me.to_string();
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
    gs.profile.user_name = "Me".into();
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    gs.servers.server_url = format!("https://household-page-{tag}-{nanos}.example");
    let mut store = DmStore::load(&crate::net::keys::IdentityKeys::from_seed(seed).unwrap(), me, &crate::gui::pages::chat::norm_server_url(&gs.servers.server_url));
    store.set_pass_server(SERVER);
    gs.chat.dm_store = Some(store);
    gs.chat.block_list = Some(crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(seed).unwrap(), me, tag));
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.dm_fetch = crate::net::mailbox_fetch::MailboxFetch::already_read();
    (gs, sent)
}

/// [`app`] in this server's shared world on plot r0-30-0.
fn on_p2(seed: &[u8], me: &str, tag: &str) -> (GuiState, Receiver<String>) {
    let (mut gs, sent) = app(seed, me, tag);
    gs.world_people.copresence_active = true;
    gs.homes.household.my_plot = Some("r0-30-0".into());
    gs.homes.household.welcomed = true;
    (gs, sent)
}

fn tidy(gs: &GuiState) {
    if let Some(s) = gs.chat.dm_store.as_ref() {
        s.remove_file_for_test();
    }
    if let Some(l) = gs.chat.block_list.as_ref() {
        l.remove_file_for_test();
    }
}

fn store(gs: &mut GuiState) -> &mut DmStore {
    gs.chat.dm_store.as_mut().expect("a store")
}

/// `key` (called `name`) is a friend here: a mutual follow, on the member list, and, when
/// `sealable`, with a DM key known this run.
fn friend(gs: &mut GuiState, key: &str, name: &str, sealable: bool) {
    store(gs).set_following(key, true);
    store(gs).set_follower(key, true);
    named(gs, key, name);
    if sealable {
        gs.identity.peer_kyber_keys.insert(key.to_string(), "a-dm-key".into());
    }
}

/// `key` is called `name` on the member list.
fn named(gs: &mut GuiState, key: &str, name: &str) {
    gs.chat.chat_users.push(crate::gui::ChatUser { name: name.into(), public_key: key.into(), role: String::new(), status: String::new() });
}

/// I gave `to` a permit to build on `plot`, named `serial`, given at `at_s` and running out at `expiry`,
/// standing as `state`.
fn gave(gs: &mut GuiState, to: &str, plot: &str, serial: &str, at_s: u64, expiry: u64, state: GivenState) {
    let row = GivenPermit { to: to.into(), plot: plot.into(), may: PermitMay::Build, serial: serial.into(), expiry, at: at_s * 1000, state };
    store(gs).record_given(row, now_s());
}

/// `from` gave me a permit to build on `plot` running out at `expiry`; the server said `verdict` of it this
/// session.
fn held(gs: &mut GuiState, from: &str, plot: &str, expiry: u64, verdict: Option<Verdict>) {
    held_to(PermitMay::Build, gs, from, plot, expiry, verdict);
}

/// [`held`], to do `may`.
fn held_to(may: PermitMay, gs: &mut GuiState, from: &str, plot: &str, expiry: u64, verdict: Option<Verdict>) {
    let permit = Permit {
        issuer: from.into(),
        aud: SERVER.into(),
        plot: plot.into(),
        grantee: "did:hum:me".into(),
        may,
        serial: SERIAL.into(),
        expiry,
        sig: "c2ln".into(),
    };
    let h = HeldPermit { from: from.into(), permit, at: 1 };
    store(gs).keep_permit(h.clone());
    if let Some(verdict) = verdict {
        gs.homes.household.verdicts.insert(PermitKey::of(&h), Judged { verdict, at: 0.0 });
    }
}

/// A ship with these plots (only their ids matter to the card).
fn ship(ids: &[&str]) -> humanity_ship::ship_structure::ShipStructure {
    let plots = ids
        .iter()
        .map(|id| {
            let text = format!("(id: \"{id}\", kind: \"homestead\", origin: (0.0, 0.0, 0.0), size: (55.0, 3.0, 89.0), door: (zone: \"street\", lat: 0.0))");
            ron::from_str(&text).expect("a plot")
        })
        .collect();
    humanity_ship::ship_structure::ShipStructure { plots, ..Default::default() }
}

/// A hex serial from `n`.
fn serial(n: u32) -> String {
    format!("{n:032x}")
}

const DAY: u64 = 86_400;

/// The card in every state of section 3.9 at once: me (a made-up key) in the shared world on
/// r0-30-0, friends whose permits stand each way, and permits held each way. Also the snapshot's.
/// Returns the end dates the words are checked against: (Bo's, Hal's, Ada's r0-32-0, Cal's r0-22-0).
pub(crate) fn every_row(gs: &mut GuiState) -> (u64, u64, u64, u64) {
    let now = now_s();
    let (bo, hal, ada, cal) = (now + 29 * DAY - 3_600, now - 2 * DAY, now + 29 * DAY - 3_600, now - DAY);
    for (key, name) in [
        ("k-abe", "Abe"),
        ("k-bo", "Bo"),
        ("k-cy", "Cy"),
        ("k-di", "Di"),
        ("k-ed", "Ed"),
        ("k-fay", "Fay"),
        ("k-gil", "Gil"),
        ("k-hal", "Hal"),
        ("k-ivy", "Ivy"),
        ("k-jo", "Jo"),
        ("k-lee", "Lee"),
        ("k-max", "Max"),
    ] {
        friend(gs, key, name, true);
    }
    friend(gs, "k-kim", "Kim", false);
    named(gs, "k-ned", "Ned");
    // Abe: let in, and not to build.
    let enter = GivenPermit { to: "k-abe".into(), plot: "r0-30-0".into(), may: PermitMay::ComeIn, serial: serial(12), expiry: bo, at: (now - DAY) * 1000, state: GivenState::Taken };
    store(gs).record_given(enter, now);
    // Bo: the server took it, given a day ago for 30 days.
    gave(gs, "k-bo", "r0-30-0", &serial(1), now - DAY, bo, GivenState::Taken);
    // Cy: on its way this run.
    gave(gs, "k-cy", "r0-30-0", &serial(2), now, now + 30 * DAY, GivenState::OnItsWay { reference: "r-cy".into() });
    gs.homes.household.on_their_way.push(PermitPut {
        reference: "r-cy".into(),
        peer: "k-cy".into(),
        plot: "r0-30-0".into(),
        serial: serial(2),
        expiry: now + 30 * DAY,
        days: 30,
        self_copy: Value::Null,
        at: std::time::Instant::now(),
    });
    // Di: no answer came.
    gave(gs, "k-di", "r0-30-0", &serial(3), now, now + 30 * DAY, GivenState::Unconfirmed);
    // Ed, Fay, Gil: the server did not take it, for each reason.
    for (n, key, reason) in [(4, "k-ed", "reach"), (5, "k-fay", "rate"), (6, "k-gil", "too_large")] {
        gave(gs, key, "r0-30-0", &serial(n), now, now + 30 * DAY, GivenState::Refused { reason: reason.into() });
    }
    // Hal: it ran out.
    gave(gs, "k-hal", "r0-30-0", &serial(7), now - 9 * DAY, hal, GivenState::Taken);
    // Ivy: taken back, the server has not confirmed it yet.
    gave(gs, "k-ivy", "r0-30-0", &serial(8), now - DAY, now + 6 * DAY, GivenState::Taken);
    store(gs).take_back_permits("k-ivy", |_| false);
    // Jo: taken back and confirmed.
    gave(gs, "k-jo", "r0-30-0", &serial(9), now - DAY, now + 6 * DAY, GivenState::Taken);
    store(gs).take_back_permits("k-jo", |_| false);
    store(gs).withdrawal_confirmed(&serial(9));
    // Max: a permit for r0-38-0, a plot that is no longer mine here.
    gave(gs, "k-max", "r0-38-0", &serial(10), now - DAY, now + 20 * DAY, GivenState::Taken);
    // Ned: blocked, which took back his permit.
    gave(gs, "k-ned", "r0-30-0", &serial(11), now - DAY, now + 20 * DAY, GivenState::Taken);
    store(gs).take_back_permits("k-ned", |_| false);
    // Sue: she lives with me.
    friend(gs, "k-sue", "Sue", true);
    let live = GivenPermit { to: "k-sue".into(), plot: "r0-30-0".into(), may: PermitMay::Live, serial: serial(13), expiry: bo, at: (now - DAY) * 1000, state: GivenState::Taken };
    store(gs).record_given(live, now);
    gs.chat.block_list.as_mut().expect("a block list").block("k-ned", "Ned", now);

    // Permits friends gave me, one for each thing the server can say.
    for (key, name) in [("k-ada", "Ada"), ("k-ben", "Ben"), ("k-cal", "Cal")] {
        named(gs, key, name);
    }
    held(gs, "k-ada", "r0-32-0", ada, Some(Verdict::Works));
    held_to(PermitMay::ComeIn, gs, "k-ada", "r0-46-0", ada, Some(Verdict::Works));
    held(gs, "k-ada", "r0-38-0", ada, Some(Verdict::Checking));
    held(gs, "k-ben", "r0-28-0", ada, Some(Verdict::Refused(Why::PermitNotFromHolder)));
    held(gs, "k-ben", "r0-40-0", ada, Some(Verdict::Refused(Why::PermitBad)));
    held(gs, "k-ben", "r0-24-0", ada, Some(Verdict::Refused(Why::PermitTooLong)));
    held(gs, "k-cal", "r0-44-0", ada, Some(Verdict::Refused(Why::PermitWithdrawn)));
    held(gs, "k-cal", "r0-22-0", cal, Some(Verdict::Works));
    held(gs, "k-cal", "p99", ada, Some(Verdict::Works));
    held_to(PermitMay::Live, gs, "k-ben", "r0-52-0", ada, Some(Verdict::Works));
    gs.build.ship_structure = Some(ship(&["r0-32-0", "r0-30-0", "r0-38-0", "r0-28-0", "r0-40-0", "r0-24-0", "r0-44-0", "r0-22-0", "r0-46-0", "r0-20-0", "r0-48-0", "r0-18-0", "r0-52-0"]));
    // My own door, and the doors open without a permit.
    gs.homes.home_answer = Some(open_to(HomeGuests::Friends));
    gs.homes.household.friends_homes.insert("k-bo".into(), "r0-20-0".into());
    gs.homes.household.open_homes = ["r0-48-0", "r0-18-0"].map(String::from).into();
    (bo, hal, ada, cal)
}

/// The server's answer to somebody whose home is open to `who`.
fn open_to(who: HomeGuests) -> humanity_ship::starts::HomeAnswer {
    humanity_ship::starts::HomeAnswer { guests: Some(who), ..Default::default() }
}

/// The snapshot's app (ui_snapshots.rs `snapshot_household`): [`every_row`], with a made-up
/// identity, nothing written to disk.
pub(crate) fn snapshot_state(gs: &mut GuiState) {
    let (mut fresh, _sent) = on_p2(&[230; 32], "me-key", "snapshot");
    every_row(&mut fresh);
    // The recording socket's receiver is dropped: what a snapshot sends goes nowhere.
    *gs = fresh;
}

// ── Drawing headlessly ───────────────────────────────────────────────────────────────────────────

fn ctx_and_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

fn screen(w: f32, h: f32, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h))), events, ..Default::default() }
}

/// One frame of the card's body, uncapped, in a tall panel (so every row is on screen).
fn body_frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
    body_after(ctx, theme, state, Vec::new())
}

/// [`body_frame`], with `events`.
fn body_after(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let lengths = hh::load_lengths(std::path::Path::new("data"));
    ctx.run_pass(screen(1000.0, 4000.0, events), |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_body(ui, theme, state, &lengths)));
    })
}

/// One frame of the Home page as the app draws it, with `events`, tall enough to show what is under the house plans.
fn home_frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    ctx.run_pass(screen(1000.0, 2600.0, events), |ctx| crate::gui::pages::homes::draw(ctx, theme, state))
}

/// Every text drawn, whole (a wrapped label is one text).
fn texts(out: &egui::FullOutput) -> Vec<String> {
    fn visit(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, out)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, &mut all);
    }
    all
}

/// The sentences in `want` that `out` does not draw exactly.
fn missing(out: &egui::FullOutput, want: &[String]) -> Vec<String> {
    let drawn = texts(out);
    want.iter().filter(|w| !drawn.contains(w)).cloned().collect()
}

/// Click the text `label` on the Home page: the canonical three frames (move, press, release).
fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, label: &str) {
    click_in(home_frame, ctx, theme, state, label);
}

/// [`click`], in what `frame` draws.
fn click_in(frame: fn(&egui::Context, &Theme, &mut GuiState, Vec<egui::Event>) -> egui::FullOutput, ctx: &egui::Context, theme: &Theme, state: &mut GuiState, label: &str) {
    let out = frame(ctx, theme, state, Vec::new());
    let found = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn: {:?}", texts(&out)));
    assert_eq!(found.text, label, "{label:?} is drawn as itself");
    let pos = found.rect.center();
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// Everything sent since the last look.
fn frames(sent: &Receiver<String>) -> Vec<Value> {
    sent.try_iter().map(|f| serde_json::from_str(&f).expect("a JSON frame")).collect()
}

/// The seed and key (Dilithium3, hex) of the person whose seed is `[n; 32]`.
/// The test identity as the app holds it: the key holder (src/net/keys.rs) and its public key.
fn identity(n: u8) -> (crate::net::keys::IdentityKeys, String) {
    let (seed, key) = identity_bytes(n);
    (crate::net::keys::IdentityKeys::from_seed(&seed).expect("32 bytes"), key)
}
fn identity_bytes(n: u8) -> (Vec<u8>, String) {
    let seed = vec![n; 32];
    (seed.clone(), hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed)).public_key()))
}

/// `key` (seed `seed`) is a real friend of `me`: a mutual follow, their DM key known, the pass
/// they gave me held (so a permit can be sealed and sent to them).
fn real_friend(gs: &mut GuiState, seed: &[u8], key: &str, name: &str, me: &str) {
    friend(gs, key, name, false);
    gs.identity.peer_kyber_keys.insert(key.to_string(), crate::net::dm_pq::DmPqKeypair::from_bip39_seed(seed).unwrap().public_base64());
    let pass = build_friend_cert(seed, SERVER, key, me, SERIAL, &FRIEND_PASS_DEFAULT_MAY).unwrap();
    store(gs).store_cert_from(key, &pass);
}

// ── The tests ────────────────────────────────────────────────────────────────────────────────────

/// THE CARD IN WORDS (plan 3.9 as amended by section 8): every row the card can show, each
/// exactly as written there. In the shared world on r0-30-0: the intro (a permit can be taken back at
/// any time), "Your plot on this server: p2.", a permit that stands with Renew for its length and
/// Take back, one on its way, one never answered (Give again), refused for each reason, one that
/// ran out (Give a new one), one being taken back, one taken back, a friend not online this run,
/// a friend with the lengths and Give a permit, a permit for a plot no longer mine, and a blocked
/// person; then the permits I hold, one for each thing the server can say, and one for a plot not
/// on this ship. Outside the shared world nothing is offered for giving, but a standing permit can
/// still be taken back. Locked, not connected, a guest, and nobody to list each say so.
/// Seen red 2026-10-12 with " You can take a permit back at any time." removed from the intro: "the
/// card in the shared world draws every row of 3.9; missing:\nA household permit lets a friend
/// build on your plot on this server, ... You can take a permit back at any time." failed.
#[test]
fn the_household_card_in_words() {
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _sent) = on_p2(&[231; 32], "me-key", "words");
    let (bo, hal, ada, cal) = every_row(&mut gs);
    let date = hh::date_words;
    let out = body_frame(&ctx, &theme, &mut gs);
    let want: Vec<String> = [
        "A household permit lets a friend walk into your home on this server until the date you choose, and build there or live there with you if you allow it. Permits are kept on your devices; the server checks each one when it is used. You can take a permit back at any time.".to_string(),
        "Your plot".into(),
        "Your plot on this server: 1 Street 16.".into(),
        format!("Can walk into your home until {} (29 days left).", date(bo)),
        format!("Can walk into your home and build on your plot until {} (29 days left).", date(bo)),
        format!("Shares your home until {} (29 days left): can walk in, build on your plot and wake up here.", date(bo)),
        "Walk in".into(),
        "Walk in and build".into(),
        "Live here with me".into(),
        "Renew for 30 days".into(),
        "Take back".into(),
        "Sending the permit...".into(),
        "The server did not say whether Di got the permit. Give it again to be sure.".into(),
        "Give again".into(),
        "Ed's settings do not take messages from you right now.".into(),
        "The server is busy; try again in a moment.".into(),
        "The server did not take it; try again.".into(),
        format!("Their permit ran out on {}.", date(hal)),
        "Give a new one".into(),
        "Taking it back...".into(),
        "You took their permit back.".into(),
        "Kim has not been online on this server since you started the app, so a permit cannot be sealed for them yet.".into(),
        "7 days".into(),
        "30 days".into(),
        "90 days".into(),
        "Give a permit".into(),
        "For plot 1 Street 20, which is no longer yours here: it does not work any more.".into(),
        "You blocked Ned: that takes back every permit you gave them, and none can be given until you unblock them. What Ned built stays, or goes home with them if they lived with you; you can take it down.".into(),
        "Homes you may walk into".into(),
        "Bo lets friends in: 1 Street 11.".into(),
        "Open to everybody: 1 Street 10, 1 Street 25.".into(),
        "Your friends on this server, and anybody you sent a contact request, can walk in and look round. They can take, move and build nothing. They will know where you live.".into(),
        "The server says it works: the door of plot 1 Street 24 opens for you, and you can walk in and look round.".into(),
        format!("Ada's plot 1 Street 17, until {} (29 days left).", date(ada)),
        "The server says it works: plot 1 Street 17's door opens for you, and you can build there and take down what you build.".into(),
        "The server says it works: you share the home at 1 Street 27. Its door opens for you, and you can build there and take down what you build.".into(),
        "Wake up here".into(),
        "Take my things home".into(),
        "Checking it with the server...".into(),
        "It no longer works: Ben does not hold plot 1 Street 15 any more.".into(),
        "It does not check out. Ask Ben for a new one.".into(),
        "Cal took this permit back.".into(),
        "Cal's plot 1 Street 12.".into(),
        format!("Ran out on {}. Ask Cal for a new one.", date(cal)),
        "Plot p99 is not on this ship any more.".into(),
    ]
    .into_iter()
    .collect();
    let gone = missing(&out, &want);
    assert!(gone.is_empty(), "the card in the shared world draws every row of 3.9; missing:\n{}", gone.join("\n"));
    let drawn = texts(&out);
    let count = |t: &str| drawn.iter().filter(|d| d.as_str() == t).count();
    assert_eq!(count("Take back"), 5, "Take back beside each permit that might stand (Abe's, Bo's, Cy's, Di's, Sue's): {drawn:?}");
    assert_eq!(count("Wake up here"), 1, "only where I may live: {drawn:?}");
    assert_eq!(count("Give a permit"), 5, "Lee and Max have none, Ed, Fay and Gil were refused; Kim cannot be sealed for: {drawn:?}");

    // Outside the shared world: nothing offered for giving, a standing permit can still be taken back.
    gs.world_people.copresence_active = false;
    gs.homes.household.my_plot = None;
    gs.homes.household.verdicts.clear();
    let out = body_frame(&ctx, &theme, &mut gs);
    let want: Vec<String> = vec![
        "Step into this server's shared world to give permits: the server says which plot is yours when you arrive.".into(),
        "The server checks it when you step into its shared world.".into(),
        "Take back".into(),
    ];
    let gone = missing(&out, &want);
    assert!(gone.is_empty(), "outside the shared world; missing: {gone:?}");
    let drawn = texts(&out);
    for offered in ["Give a permit", "Renew for 30 days", "Give again", "Give a new one", "30 days"] {
        assert!(!drawn.iter().any(|d| d == offered), "outside the shared world {offered:?} is not offered");
    }
    assert!(!drawn.iter().any(|d| d == "Lee"), "a friend with nothing given is not listed outside a giving session");

    // Joining: in the shared world, the welcome not here yet. The card says so, not that the
    // player is a guest (it used to flash the guest line on every join). Seen red 2026-10-12 with
    // the joining arm taken out of draw_your_plot: "joining; missing: [Joining this server's
    // shared world...]".
    gs.world_people.copresence_active = true;
    gs.homes.household.welcomed = false;
    let out = body_frame(&ctx, &theme, &mut gs);
    let gone = missing(&out, &["Joining this server's shared world...".into()]);
    assert!(gone.is_empty(), "joining; missing: {gone:?}");
    assert!(
        !texts(&out).iter().any(|t| t.starts_with("You have no home")),
        "no guest line before the welcome"
    );

    // A guest: in the shared world with no plot of their own, the welcome in.
    gs.homes.household.welcomed = true;
    let out = body_frame(&ctx, &theme, &mut gs);
    let gone = missing(&out, &["You have no home on this ship: the server had none free. So there is nothing to give a permit for.".into()]);
    assert!(gone.is_empty(), "a guest; missing: {gone:?}");
    // On a server whose homes are closed the reason is that one (2026-12-27).
    gs.homes.household.not_open = true;
    let out = body_frame(&ctx, &theme, &mut gs);
    let gone = missing(&out, &["Homes on this server are not open yet, so there is nothing to give a permit for.".into()]);
    assert!(gone.is_empty(), "a guest while homes are closed; missing: {gone:?}");
    assert!(!texts(&out).iter().any(|t| t.contains("none free")), "not that the server had none free");
    tidy(&gs);

    // Nobody to list, nothing held.
    let (mut empty, _sent) = on_p2(&[232; 32], "me-key", "words-empty");
    let out = body_frame(&ctx, &theme, &mut empty);
    let gone = missing(
        &out,
        &[
            "No friends here yet: people you follow who follow you back on this server are listed here.".into(),
            "Nobody has given you a permit on this server.".into(),
        ],
    );
    assert!(gone.is_empty(), "nobody to list; missing: {gone:?}");
    tidy(&empty);

    // Not connected, then locked.
    empty.chat.ws_client = None;
    let out = body_frame(&ctx, &theme, &mut empty);
    assert!(missing(&out, &["Connect to a server to see its household permits.".into()]).is_empty(), "not connected");
    let mut locked = GuiState::default();
    let out = body_frame(&ctx, &theme, &mut locked);
    assert!(missing(&out, &["Unlock your identity to see your household permits.".into()]).is_empty(), "locked");
}

/// WHO MAY COME IN (docs/design/who-may-come-in.md, rung 2): the card says what the server says, sends a choice at
/// once, and asks before it opens the home to everybody. In the protected setup it offers nothing.
#[test]
fn who_may_come_in_is_the_servers_word_and_everybody_asks_first() {
    crate::config::keep_saves_off_disk();
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, sent) = on_p2(&[236; 32], "me-key", "who");
    gs.chat.ws_identified = true;
    let told = |sent: &Receiver<String>| frames(sent).into_iter().filter(|f| f["type"] == "game_home_guests").map(|f| f["who"].clone()).collect::<Vec<_>>();
    assert_eq!(missing(&body_frame(&ctx, &theme, &mut gs), &["Who may come in".into()]).len(), 1, "nothing before the server says that I have a home");
    assert!(frames(&sent).iter().any(|f| f["type"] == "game_home_request"), "which the card asks");

    gs.homes.home_answer = Some(open_to(HomeGuests::Nobody));
    let shut = "Your house is shut. Only friends you give a permit, and whoever you let in when they knock, can walk in. Anybody inside who has none gets a minute to leave. Everybody may walk through your garden, and nobody can take, move or build anything there.";
    let gone = missing(&body_frame(&ctx, &theme, &mut gs), &["Who may come in".into(), "Nobody".into(), "Friends".into(), "Everybody".into(), shut.into()]);
    assert!(gone.is_empty(), "missing: {gone:?}");

    let question = "People will know that this is your home. Open it to everybody?";
    click(&ctx, &theme, &mut gs, "Everybody");
    assert!(missing(&home_frame(&ctx, &theme, &mut gs, Vec::new()), &[question.into()]).is_empty(), "it asks");
    click(&ctx, &theme, &mut gs, "Cancel");
    click(&ctx, &theme, &mut gs, "Everybody");
    assert!(told(&sent).is_empty(), "and has told the server nothing yet");
    click(&ctx, &theme, &mut gs, "Open it");
    assert_eq!(told(&sent), ["everybody"]);
    assert_eq!(store(&mut gs).home_open_to(), HomeGuests::Everybody, "and it is kept that I said so");
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    assert!(missing(&out, &["Telling the server...".into(), shut.into()]).is_empty(), "shut until the server says otherwise");
    gs.homes.home_answer = Some(open_to(HomeGuests::Everybody));
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    assert!(missing(&out, &["Everybody on this server can walk in and look round. They can take, move and build nothing. A sign stands at your gate, and people will know that this is your home.".into()]).is_empty());
    assert_eq!(missing(&out, &["Telling the server...".into(), question.into()]).len(), 2, "answered");
    click(&ctx, &theme, &mut gs, "Friends");
    assert_eq!(told(&sent), ["friends"], "at once");

    gs.chat.protected.setup.on = true;
    click(&ctx, &theme, &mut gs, "Nobody");
    assert_eq!(told(&sent), ["nobody"], "a home that is open can still be shut");
    gs.homes.home_answer = Some(open_to(HomeGuests::Nobody));
    assert_eq!(missing(&home_frame(&ctx, &theme, &mut gs, Vec::new()), &["Who may come in".into()]).len(), 1, "and is not opened");
    assert!(eh::let_in(&mut gs, HomeGuests::Friends).is_err());
    tidy(&gs);
}

/// WHICH ROOMS VISITORS FIND CLOSED (rung 3): before I open my home to everybody, and while it is open, to them or to friends, the card
/// says what the server keeps of it and has a tick for each room that can be closed, the same list as in the home showcase. With another
/// home standing in the world it has none, and with a home that is shut it says nothing of it.
/// Seen red 2026-12-25 with the ticks only for a home open to everybody: "open to friends: ['Rooms visitors find closed:', ...".
#[test]
fn an_open_home_has_its_closed_rooms_ticked_on_the_card() {
    crate::config::keep_saves_off_disk();
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _sent) = on_p2(&[237; 32], "me-key", "rooms");
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    gs.build.ship_structure = Some(humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship assembles"));
    gs.homes.household.my_plot = Some("r0-32-0".into());
    let held = humanity_ship::starts::HeldHome { id: "r0-32-0".into(), kind: "homestead".into(), start: "homestead".into(), number: None };
    let open = |gs: &mut GuiState, who| {
        gs.homes.home_answer = Some(humanity_ship::starts::HomeAnswer { plot: Some(held.clone()), ..open_to(who) });
        store(gs).open_home_to(who);
    };
    let (ticks, later) = ("Rooms visitors find closed:".to_string(), "Go into the world to choose which rooms visitors find closed.".to_string());
    let kept = t("household.who_copy").to_string();

    open(&mut gs, HomeGuests::Nobody);
    assert_eq!(missing(&body_frame(&ctx, &theme, &mut gs), &[ticks.clone(), kept.clone(), later.clone()]).len(), 3, "shut");
    click_in(body_after, &ctx, &theme, &mut gs, "Everybody");
    let gone = missing(&body_frame(&ctx, &theme, &mut gs), &[ticks.clone(), kept.clone()]);
    assert!(gone.is_empty(), "before it is opened: {gone:?}");
    click_in(body_after, &ctx, &theme, &mut gs, "Cancel");

    open(&mut gs, HomeGuests::Friends);
    let gone = missing(&body_frame(&ctx, &theme, &mut gs), &[ticks.clone(), t("household.who_copy_sealed").to_string()]);
    assert!(gone.is_empty(), "open to friends: {gone:?}");
    open(&mut gs, HomeGuests::Everybody);
    let home = gs.build.ship_structure.as_ref().unwrap().home_design().unwrap();
    let room = humanity_systems::home_copy::rooms_to_shut(&home)[0].label.clone();
    click_in(body_after, &ctx, &theme, &mut gs, &room);
    assert_eq!(gs.homes.closed_to_visitors.values().collect::<Vec<_>>(), [&true], "{room}");

    gs.homes.household.my_plot = None;
    let out = body_frame(&ctx, &theme, &mut gs);
    assert!(missing(&out, &[later]).is_empty() && missing(&out, &[ticks.clone()]).len() == 1, "my home is not the one that stands");

    // Open to everybody, says the server, and I never chose that here: the card says that nothing goes from here, and one press is my word.
    gs.homes.household.my_plot = Some("r0-32-0".into());
    store(&mut gs).open_home_to(HomeGuests::Friends);
    let not_here = t("household.who_not_here").to_string();
    let out = body_frame(&ctx, &theme, &mut gs);
    assert!(missing(&out, &[not_here.clone()]).is_empty() && missing(&out, &[ticks.clone(), kept.clone()]).len() == 2, "not my choice");
    click_in(body_after, &ctx, &theme, &mut gs, t("household.who_show_from_here"));
    assert_eq!(store(&mut gs).home_open_to(), HomeGuests::Everybody);
    let out = body_frame(&ctx, &theme, &mut gs);
    assert!(missing(&out, &[ticks, kept]).is_empty() && missing(&out, &[not_here]).len() == 1);
    tidy(&gs);
}

/// WHO IS IN MY HOME, and SHOW OUT: the card asks the server while it shows, names who is there, shows one of them out at a
/// press, and offers to let that one come again. With nobody there it says nothing.
#[test]
fn whoever_is_in_my_home_can_be_shown_out_and_come_again() {
    crate::config::keep_saves_off_disk();
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, sent) = on_p2(&[235; 32], "me-key", "out");
    gs.chat.ws_identified = true;
    let told = |sent: &Receiver<String>| frames(sent).into_iter().filter(|f| f["type"] == "game_show_out").map(|f| (f["who"].clone(), f["out"].clone())).collect::<Vec<_>>();
    assert_eq!(missing(&home_frame(&ctx, &theme, &mut gs, Vec::new()), &["In your home now".into()]).len(), 1, "nobody is there");
    assert_eq!(frames(&sent).iter().filter(|f| f["type"] == "game_in_my_home").count(), 1, "asked once");

    eh::heard_in_my_home(&mut gs, &serde_json::json!({ "people": [{ "who": "k-zoe", "name": "Zoe" }, { "name": "no code" }, { "who": "k-kim" }] }));
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    assert!(missing(&out, &["In your home now".into(), "Zoe".into(), "Somebody".into()]).is_empty(), "{:?}", texts(&out));
    assert_eq!(missing(&out, &["no code".into()]).len(), 1);
    eh::heard_in_my_home(&mut gs, &serde_json::json!({ "people": [{ "who": "k-zoe", "name": "Zoe" }] }));
    click(&ctx, &theme, &mut gs, "Show out");
    assert_eq!(told(&sent), [("k-zoe".into(), true.into())]);
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    assert!(missing(&out, &["Zoe was shown out.".into()]).is_empty(), "{:?}", texts(&out));
    click(&ctx, &theme, &mut gs, "Let them come again");
    assert_eq!(told(&sent), [("k-zoe".into(), false.into())]);
    assert_eq!(missing(&home_frame(&ctx, &theme, &mut gs, Vec::new()), &["In your home now".into()]).len(), 1);
    tidy(&gs);
}

/// NO SECURITY WORDS ON THE CARD (plan 3.9): in every state the card can be in, both questions
/// open included, no word it draws is certificate, signature, key, token, revoke or verify (or a
/// form of one).
/// Seen red 2026-10-12 with "certificate" added to the intro ("Permits are kept on your devices as a
/// certificate"): "the card says \"certificate\" in \"A household permit lets a friend build on
/// your plot on this server, ... Permits are kept on your devices as a certificate; ...\"" failed.
#[test]
fn no_security_words_on_the_card() {
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _sent) = on_p2(&[233; 32], "me-key", "words-security");
    every_row(&mut gs);
    let mut all = texts(&body_frame(&ctx, &theme, &mut gs));
    with_draft(|d| d.confirm = Some(Confirm::Give { key: "k-lee".into(), may: PermitMay::Build, days: 30 }));
    let asked = texts(&body_frame(&ctx, &theme, &mut gs));
    assert!(asked.iter().any(|t| t.starts_with("Give Lee a household permit")), "the give question is on the card");
    all.extend(asked);
    with_draft(|d| d.confirm = Some(Confirm::TakeBack { key: "k-bo".into(), plot: "r0-30-0".into() }));
    let asked = texts(&body_frame(&ctx, &theme, &mut gs));
    assert!(asked.iter().any(|t| t.starts_with("Take back Bo's household permit")), "the take-back question is on the card");
    all.extend(asked);
    for (confirm, starts) in [
        (Confirm::Give { key: "k-lee".into(), may: PermitMay::Live, days: 30 }, "Share your home at 1 Street 16 with Lee"),
        (Confirm::TakeBack { key: "k-sue".into(), plot: "r0-30-0".into() }, "Stop sharing your home at 1 Street 16 with Sue?"),
    ] {
        with_draft(|d| d.confirm = Some(confirm));
        let asked = texts(&body_frame(&ctx, &theme, &mut gs));
        assert!(asked.iter().any(|t| t.starts_with(starts)), "{starts}: {asked:?}");
        all.extend(asked);
    }
    with_draft(|d| d.confirm = None);
    gs.homes.wake.usual = Some("r0-52-0".into());
    all.extend(texts(&body_frame(&ctx, &theme, &mut gs)));
    let called = |who: &str, name: &str| Person { who: who.into(), name: Some(name.into()), ..Default::default() };
    gs.homes.door.inside = vec![called("k-zoe", "Zoe")];
    gs.homes.door.shown_out = vec![called("k-ned", "Ned")];
    gs.homes.door.visited = ["k-zoe".into(), "k-ned".into()].into();
    let there = texts(&body_frame(&ctx, &theme, &mut gs));
    for said in ["Ned was shown out.", "You have seen 2 visitors since you came aboard."] {
        assert!(there.iter().any(|t| t == said), "{said}: {there:?}");
    }
    all.extend(there);
    gs.world_people.copresence_active = false;
    all.extend(texts(&body_frame(&ctx, &theme, &mut gs)));
    gs.world_people.copresence_active = true;
    gs.homes.household.my_plot = None;
    all.extend(texts(&body_frame(&ctx, &theme, &mut gs)));
    gs.chat.ws_client = None;
    all.extend(texts(&body_frame(&ctx, &theme, &mut gs)));
    all.extend(texts(&body_frame(&ctx, &theme, &mut GuiState::default())));
    tidy(&gs);
    let mut said = Vec::new();
    for text in &all {
        for word in text.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase) {
            let bad = SECURITY_WORDS.contains(&word.as_str()) || SECURITY_STEMS.iter().any(|s| word.starts_with(s));
            if bad {
                said.push(format!("the card says {word:?} in {text:?}"));
            }
        }
    }
    assert!(said.is_empty(), "{}", said.join("\n"));
}

/// GIVE ASKS FIRST, AND THE QUESTION'S GIVE SENDS EXACTLY ONE PERMIT (plan 3.9, through the Home
/// page as the app draws it). Ada is on r0-30-0 with her friend Bo. A click on "Give a permit" sends
/// nothing and asks "Give Bo a household permit for your plot 1 Street 16 until <30 days from now>? ..."
/// (the default length from the data file): to walk in, and, once "Walk in and build" is picked, to build as
/// well. Its Give sends exactly one `dm_put`, to Bo, and the
/// row then says the permit is on its way. Nothing more goes on later frames.
/// Seen red 2026-10-12 with "Give a permit" giving at once (`Act::Give` instead of
/// `Act::AskGive`): "a click on Give a permit only asks: it sent [Object {\"content\":
/// String(\"{\\\"ct_b64\\\": ..." (the permit's `dm_put`) failed.
#[test]
fn give_asks_first_and_the_confirm_gives() {
    crate::config::keep_saves_off_disk();
    let (ctx, theme) = ctx_and_theme();
    let (ada_seed, ada) = identity(234);
    let (bo_seed, bo) = identity(235);
    let (mut gs, sent) = on_p2(ada_seed.secret(), &ada, "give-asks");
    real_friend(&mut gs, bo_seed.secret(), &bo, "Bo", &ada);

    click(&ctx, &theme, &mut gs, "Give a permit");
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    let early = frames(&sent);
    assert!(early.is_empty(), "a click on Give a permit only asks: it sent {early:?}");
    let now = now_s();
    let asks = |out: &egui::FullOutput, of: &str| {
        let asked = [now.saturating_sub(5), now + 5].map(|t| format!("Give Bo a household permit for your plot 1 Street 16 until {}? {of}", hh::date_words(t + 30 * DAY)));
        let drawn = texts(out);
        assert!(asked.iter().any(|q| drawn.contains(q)), "the dated question is asked: {drawn:?}");
    };
    asks(&out, "Bo can walk in and look round, and can build nothing there. You can take it back at any time.");
    click(&ctx, &theme, &mut gs, "Cancel");
    click(&ctx, &theme, &mut gs, "Walk in and build");
    click(&ctx, &theme, &mut gs, "Give a permit");
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    asks(&out, "Bo can walk in, build there, and take down only what Bo builds. You can take down anything on your plot. You can take it back at any time.");
    assert!(frames(&sent).is_empty(), "still only asking");

    click(&ctx, &theme, &mut gs, "Give");
    home_frame(&ctx, &theme, &mut gs, Vec::new());
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    let sent_now = frames(&sent);
    assert_eq!(sent_now.len(), 1, "exactly one thing sent: {sent_now:?}");
    assert_eq!((sent_now[0]["type"].as_str(), sent_now[0]["to"].as_str()), (Some("dm_put"), Some(bo.as_str())), "a permit, to Bo");
    assert_eq!(gs.chat.dm_store.as_ref().unwrap().permits_given()[0].may, PermitMay::Build, "what was picked is what goes");
    assert!(texts(&out).iter().any(|t| t == "Sending the permit..."), "the row says it is on its way");
    assert!(!texts(&out).iter().any(|t| t.starts_with("Give Bo a household permit")), "the question is closed");
    tidy(&gs);
}

/// TAKE BACK ASKS FIRST (amendment A1). Ada gave Bo a permit for r0-30-0 that the server took. A click on
/// the row's Take back sends nothing and changes nothing; it asks "Take back Bo's household permit
/// for plot 1 Street 16? Bo can no longer build there or walk in. What Bo built stays; you can take it
/// down.". Cancel closes the question, still sending nothing. Take back, then the question's Take
/// back, calls the engine once: exactly one `cert_revoke` naming the permit, one note to Ada's
/// own devices, the row taken back, and the row says "Taking it back..." until the server confirms.
/// Seen red 2026-10-12 with the row's Take back taking back at once (`Act::TakeBack` instead of
/// `Act::AskTakeBack`): "a click on Take back only asks: it sent [Object {\"content\":
/// String(\"{\\\"ct_b64\\\": ..." (the note to Ada's own devices, then the `cert_revoke`) failed.
#[test]
fn take_back_asks_first() {
    crate::config::keep_saves_off_disk();
    let (ctx, theme) = ctx_and_theme();
    let (ada_seed, ada) = identity(236);
    let (bo_seed, bo) = identity(237);
    let (mut gs, sent) = on_p2(ada_seed.secret(), &ada, "take-back-asks");
    real_friend(&mut gs, bo_seed.secret(), &bo, "Bo", &ada);
    let now = now_s();
    gave(&mut gs, &bo, "r0-30-0", SERIAL, now - DAY, now + 29 * DAY, GivenState::Taken);
    let state = |gs: &GuiState| gs.chat.dm_store.as_ref().unwrap().permits_given()[0].state.clone();
    let question = "Take back Bo's household permit for plot 1 Street 16? Bo can no longer build there or walk in. What Bo built stays; you can take it down.";

    click(&ctx, &theme, &mut gs, "Take back");
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    let early = frames(&sent);
    assert!(early.is_empty(), "a click on Take back only asks: it sent {early:?}");
    assert_eq!(state(&gs), GivenState::Taken, "and takes nothing back");
    assert!(texts(&out).iter().any(|t| t == question), "it asks: {:?}", texts(&out));

    click(&ctx, &theme, &mut gs, "Cancel");
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    assert!(frames(&sent).is_empty(), "Cancel sends nothing");
    assert_eq!(state(&gs), GivenState::Taken, "Cancel takes nothing back");
    assert!(!texts(&out).iter().any(|t| t == question), "Cancel closes the question");

    click(&ctx, &theme, &mut gs, "Take back");
    click(&ctx, &theme, &mut gs, "Take back");
    home_frame(&ctx, &theme, &mut gs, Vec::new());
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    let sent_now = frames(&sent);
    let revokes: Vec<&Value> = sent_now.iter().filter(|v| v["type"] == "cert_revoke").collect();
    let notes: Vec<&Value> = sent_now.iter().filter(|v| v["type"] == "dm_put" && v["to"] == ada.as_str()).collect();
    assert_eq!((revokes.len(), notes.len(), sent_now.len()), (1, 1, 2), "the engine was called once: {sent_now:?}");
    assert_eq!(revokes[0]["serial"], SERIAL, "naming the permit");
    assert_eq!(state(&gs), GivenState::TakenBack);
    assert!(texts(&out).iter().any(|t| t == "Taking it back..."), "the row says it is being taken back: {:?}", texts(&out));
    assert!(!texts(&out).iter().any(|t| t == question), "the question is closed");
    tidy(&gs);
}

/// TO SHARE MY HOME ASKS FIRST, also with somebody I let in already: the question says until when, and its Give sends one
/// permit. Once it stands, no press but Take back's ends it.
#[test]
fn sharing_my_home_asks_first() {
    crate::config::keep_saves_off_disk();
    let (ctx, theme) = ctx_and_theme();
    let ((ada_seed, ada), (bo_seed, bo)) = (identity(240), identity(241));
    let (mut gs, sent) = on_p2(ada_seed.secret(), &ada, "share-asks");
    real_friend(&mut gs, bo_seed.secret(), &bo, "Bo", &ada);
    let now = now_s();
    let row = |may: PermitMay, n: u32| GivenPermit { to: bo.clone(), plot: "r0-30-0".into(), may, serial: serial(n), expiry: now + 29 * DAY, at: (now - DAY + n as u64) * 1000, state: GivenState::Taken };
    store(&mut gs).record_given(row(PermitMay::ComeIn, 1), now);
    let press = |gs: &mut GuiState, label: &str| click_in(body_after, &ctx, &theme, gs, label);
    press(&mut gs, "Live here with me");
    let asked = texts(&body_frame(&ctx, &theme, &mut gs));
    let question = format!("Share your home at 1 Street 16 with Bo until {}?", hh::date_words(now + 29 * DAY));
    assert!(frames(&sent).is_empty() && asked.iter().any(|t| t.starts_with(&question)), "{asked:?}");
    press(&mut gs, "Give");
    assert_eq!(frames(&sent).iter().filter(|m| m["type"] == "dm_put" && m["to"] == bo.as_str()).count(), 1, "one permit");
    assert_eq!(store(&mut gs).permits_given().iter().map(|g| g.may).max(), Some(PermitMay::Live));
    tidy(&gs);

    let (mut gs, _sent) = on_p2(ada_seed.secret(), &ada, "share-stands");
    real_friend(&mut gs, bo_seed.secret(), &bo, "Bo", &ada);
    store(&mut gs).record_given(row(PermitMay::Live, 2), now);
    let drawn = texts(&body_frame(&ctx, &theme, &mut gs));
    assert!(drawn.iter().any(|t| t == "Take back") && !drawn.iter().any(|t| t == "Walk in"), "{drawn:?}");
    tidy(&gs);
}

/// A HOME I SHARE, ON ITS ROW (joined-homes.md, section 5). Ada lets me live at hers. "Wake up here" makes it my usual
/// place, for the engine to take, and the row then says so and offers my own home again; "Take my things home" asks the
/// server for them with Ada's permit, and I wake at my own home again.
#[test]
fn a_home_i_share_is_woken_at_and_left_again() {
    crate::config::keep_saves_off_disk();
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, sent) = on_p2(&[239; 32], "me-key", "shared");
    // The server knows who I am by now: only then is it asked for anything of mine.
    gs.chat.ws_identified = true;
    named(&mut gs, "k-ada", "Ada");
    held_to(PermitMay::Live, &mut gs, "k-ada", "r0-32-0", now_s() + 29 * DAY, Some(Verdict::Works));
    gs.build.ship_structure = Some(ship(&["r0-30-0", "r0-32-0"]));
    let there = || Some("r0-32-0".to_string());
    // As the engine does once a frame (engine/wake.rs `refresh_view`).
    let taken = |gs: &mut GuiState| {
        let place = gs.homes.wake.choose.take().expect("a place was chosen");
        gs.homes.wake.usual = place.clone();
        place
    };
    let press = |gs: &mut GuiState, label: &str| click_in(body_after, &ctx, &theme, gs, label);
    // What is said to the server of that home: the card asks about my own as well, whenever it is open.
    let wishes = || -> Vec<serde_json::Value> { frames(&sent).into_iter().filter(|m| m.to_string().contains("r0-32-0")).collect() };
    press(&mut gs, "Wake up here");
    assert_eq!(taken(&mut gs), there());
    let said = texts(&body_frame(&ctx, &theme, &mut gs));
    assert!(said.iter().any(|t| t == "You wake up here after a death, and come into the world here.") && !said.iter().any(|t| t == "Wake up here"), "{said:?}");
    press(&mut gs, "Wake up at my own home");
    assert_eq!(taken(&mut gs), None);
    press(&mut gs, "Wake up here");
    taken(&mut gs);
    let told = wishes();
    assert!(told.is_empty(), "where I wake is this device's to know: {told:?}");
    press(&mut gs, "Take my things home");
    assert_eq!(taken(&mut gs), None, "and I wake at my own home");
    let asked = wishes();
    assert_eq!((asked.len(), asked[0]["type"].as_str(), asked[0]["permit"]["plot"].as_str()), (1, Some("game_things_home"), Some("r0-32-0")), "{asked:?}");
    tidy(&gs);
}

/// THE LENGTHS COME FROM THE DATA FILE (plan 3.2 and 3.9): with a data folder whose
/// ship/household.ron offers 3 and 14 days, 14 picked first, the card offers exactly those two,
/// and Give a permit asks about a permit running 14 days from now.
/// Seen red 2026-10-12 with `draw_card_from` reading the lengths from `humanity_core::storage::data_dir()` instead of
/// its own folder: "the card offers the data file's lengths: missing [\"3 days\", \"14 days\"]"
/// failed.
#[test]
fn the_lengths_come_from_the_data_file() {
    let (ctx, theme) = ctx_and_theme();
    let dir = humanity_core::test_temp::dir("household_page_lengths");
    std::fs::create_dir_all(dir.join("ship")).unwrap();
    std::fs::write(dir.join(hh::LENGTHS_FILE), "(lengths_days: [3, 14], default_days: 14, ended_kept_days: 30)").unwrap();
    let (mut gs, sent) = on_p2(&[238; 32], "me-key", "lengths");
    friend(&mut gs, "k-lee", "Lee", true);
    let card = |ctx: &egui::Context, gs: &mut GuiState, events: Vec<egui::Event>| {
        ctx.run_pass(screen(1000.0, 1100.0, events), |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_card_from(ui, &theme, gs, &dir)));
        })
    };
    let out = card(&ctx, &mut gs, Vec::new());
    let gone = missing(&out, &["3 days".into(), "14 days".into()]);
    assert!(gone.is_empty(), "the card offers the data file's lengths: missing {gone:?}");
    let drawn = texts(&out);
    for not in ["7 days", "30 days", "90 days"] {
        assert!(!drawn.iter().any(|d| d == not), "and nothing else: {not:?} is offered");
    }
    let pos = find_text_in_shapes(&out.shapes, "Give a permit").expect("Give a permit").rect.center();
    let m = egui::Modifiers::default();
    card(&ctx, &mut gs, vec![egui::Event::PointerMoved(pos)]);
    card(&ctx, &mut gs, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    card(&ctx, &mut gs, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    let out = card(&ctx, &mut gs, Vec::new());
    let now = now_s();
    let starts: Vec<String> = [now.saturating_sub(5), now + 5].iter().map(|t| format!("Give Lee a household permit for your plot 1 Street 16 until {}?", hh::date_words(t + 14 * DAY))).collect();
    assert!(
        texts(&out).iter().any(|t| starts.iter().any(|s| t.starts_with(s.as_str()))),
        "the question is about 14 days, the file's default: {:?}",
        texts(&out)
    );
    assert!(frames(&sent).is_empty(), "nothing sent before the question is answered");
    tidy(&gs);
}

/// THE CARD STANDS OVER ONE'S OWN HOME, WITH OR WITHOUT A DESIGN LOADED (plan 3.9): the Household card is
/// drawn above "Your Home" both when no homestead blueprint is loaded and when one is (the houses there
/// are to choose from stand above it since 2027-01-01).
/// Seen red 2026-10-12 with the call moved below homes.rs's no-design return: "with no design
/// loaded the card is drawn: [\"Home\", \"No homestead blueprint loaded (expected
/// data/blueprints/fibonacci_homestead.ron).\"]" failed.
#[test]
fn the_card_heads_the_home_page_with_or_without_a_design() {
    let (ctx, theme) = ctx_and_theme();
    let mut gs = GuiState::default();
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    let card = find_text_in_shapes(&out.shapes, "Household");
    assert!(card.is_some(), "with no design loaded the card is drawn: {:?}", texts(&out));
    let title = find_text_in_shapes(&out.shapes, "Your Home").expect("the title of one's own home");
    assert!(card.unwrap().rect.top() < title.rect.top(), "above the title");
    assert!(texts(&out).iter().any(|t| t == "Unlock your identity to see your household permits."), "and says what it needs");

    gs.homes.homestead_design = crate::gui::load_homestead_design(std::path::Path::new("data"));
    assert!(gs.homes.homestead_design.is_some(), "the design loads");
    let out = home_frame(&ctx, &theme, &mut gs, Vec::new());
    let card = find_text_in_shapes(&out.shapes, "Household").expect("with a design loaded the card is drawn");
    let title = find_text_in_shapes(&out.shapes, "Your Home").expect("the design's title");
    assert!(card.rect.top() < title.rect.top(), "above the design");
}

/// TWO LINES FROM THE 2026-10-12 REVIEW. A permit held for the plot that is now my own here is
/// never asked about (engine/household.rs `tick` skips my own plot), so it read "Checking it with
/// the server..." for ever: it says it is my own plot now. And under the protected setup the card
/// offers no Give at all (it offered Give and refused only after the press): it says why instead,
/// and Take back stays.
/// Seen red 2026-10-12 with the own-plot arm taken out of `held_line`: "own plot; missing: [That
/// plot is your own on this ship now, so you need no permit for it.]"; and with `giving` ignoring
/// the setup: "protected: Give a permit is offered".
#[test]
fn a_permit_for_my_own_plot_and_the_protected_setup_in_words() {
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _sent) = on_p2(&[234; 32], "me-key", "own-and-protected");
    held(&mut gs, "k-ada", "r0-30-0", 4_000_000_000, None);
    named(&mut gs, "k-ada", "Ada");
    let out = body_frame(&ctx, &theme, &mut gs);
    let gone = missing(&out, &[t("household.your_own_plot").into()]);
    assert!(gone.is_empty(), "own plot; missing: {gone:?}");
    assert!(!texts(&out).iter().any(|w| w == t("household.checking")), "no Checking line for my own plot");

    friend(&mut gs, "k-lee", "Lee", true);
    assert!(texts(&body_frame(&ctx, &theme, &mut gs)).iter().any(|t| t == "Give a permit"), "Give is offered before the setup");
    gs.chat.protected.setup.on = true;
    let out = body_frame(&ctx, &theme, &mut gs);
    let drawn = texts(&out);
    assert!(!drawn.iter().any(|t| t == "Give a permit"), "protected: Give a permit is offered");
    assert!(missing(&out, &[crate::engine::household::protected().into()]).is_empty(), "protected: the reason is on the card");
    tidy(&gs);
}
