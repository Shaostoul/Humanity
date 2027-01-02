// Child of profile.rs (#[path]): the Profile page's sections, drawn headless and typed into.

use super::*;

/// Draw `section` once on a desktop-sized screen, with `events` delivered to the frame.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 2400.0))),
        events,
        ..Default::default()
    };
    let _ = ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_section_content(ui, theme, state)));
    });
}

/// Every text box the last frame laid out (egui keeps a text box's state under its id).
fn text_boxes(ctx: &egui::Context) -> Vec<egui::Id> {
    let mut ids = Vec::new();
    ctx.viewport(|v| {
        for (_layer, rects) in v.prev_pass.widgets.layers() {
            for w in rects {
                if w.enabled && w.sense.senses_click() && w.sense.is_focusable() && !ids.contains(&w.id) {
                    ids.push(w.id);
                }
            }
        }
    });
    // Asked outside `viewport`, whose lock a second read of the context inside would wait on forever.
    ids.retain(|id| egui::text_edit::TextEditState::load(ctx, *id).is_some());
    ids
}

/// THE PAGE OPENS ON THE PERSON, AS OTHERS SEE THEM (2027-01-01): their name on the card, no measurement in sight, and
/// what is kept for friends only where a friend is looking. Seen red 2027-01-01 with `seen` showing every field:
/// "a place kept for friends".
#[test]
fn the_page_opens_on_you_as_others_see_you() {
    use crate::gui::pages::profile_card::{seen, Seen};
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    state.profile.user_name = "Ada of the test".into();
    state.profile.profile_pronouns = "they/them".into();
    state.profile.profile_location = "Silverdale".into();
    state.profile.profile_website = "ftp://half".into();
    let everyone = seen(&state, false);
    assert_eq!(everyone, Seen { pronouns: Some("they/them"), ..Default::default() }, "a place kept for friends, and an address the server refuses");
    assert_eq!(seen(&state, true).location, Some("Silverdale"), "a friend sees the place");
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))), ..Default::default() };
    let mut drawn = || {
        let _ = ctx.run_pass(input(), |ctx| crate::gui::pages::profile_page::draw(ctx, &theme, &mut state));
        ctx.run_pass(input(), |ctx| crate::gui::pages::profile_page::draw(ctx, &theme, &mut state)).shapes
    };
    // The place stands in the box it is written in, and on the card only for a friend.
    let places = |shapes: &[egui::epaint::ClippedShape]| crate::gui::screen_surface::find_text_in_shapes(shapes, "Silverdale").map_or(0, |f| f.matches);
    let shapes = drawn();
    assert_eq!(places(&shapes), 1, "opened on what everyone sees");
    let at = |words: &str| crate::gui::screen_surface::find_text_in_shapes(&shapes, words);
    assert!(at("Ada of the test").is_some(), "the name");
    assert!(at(t("profile.seen_by_everyone")).is_some() && at(t("profile.height")).is_none(), "the card, and no measurement");
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("profile_seen_by"), 1_usize));
    assert_eq!(places(&drawn()), 2, "the card as a friend sees it");
}

/// EVERY BOX ON THE YOU, BODY AND NOTES SECTIONS KEEPS WHAT IS TYPED
/// (BUG-427): a word typed into each one reaches either the profile save the server gets (the
/// bio, pronouns, location, website, picture: own_profile.rs `save_frame`) or the private record
/// kept encrypted on this device (the measurements and the notes: gui/private_profile.rs), never
/// nowhere. Until 2026-11-28 (BUG-427) Identity's Display Name, Bio, Pronouns, Location and Website
/// boxes, Network Profile's Display Name box, every measurement and the notes were all typed into
/// for nothing. Seen red 2026-11-28 with the save taking pronouns, location and website from the
/// server's copy and the private record leaving the notes out: "typed into for nothing ...
/// [\"Network Profile box 1\", \"Network Profile box 2\", \"Network Profile box 3\", \"Private Notes
/// box 0\"]".
#[test]
fn every_box_keeps_what_is_typed() {
    use crate::gui::pages::files::in_messages::ServerProfile;
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    // Unlocked, so the private sections can keep what is typed.
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.profile.profile_public_key = "ab".repeat(32);
    let mut typed: Vec<(String, String)> = Vec::new();
    for (section, name) in [
        (ProfileSection::You, "You"),
        (ProfileSection::BodyMeasurements, "Body & Measurements"),
        (ProfileSection::PrivateNotes, "Private Notes"),
    ] {
        state.profile.profile_section = section;
        for _ in 0..3 {
            frame(&ctx, &theme, &mut state, Vec::new());
        }
        for (i, id) in text_boxes(&ctx).into_iter().enumerate() {
            // A link the server takes (the website and picture boxes need https://, own_profile.rs
            // `field_problem`); any other box takes it as words.
            let word = format!("https://qz{}w{i}", typed.len());
            ctx.memory_mut(|m| m.request_focus(id));
            frame(&ctx, &theme, &mut state, Vec::new());
            frame(&ctx, &theme, &mut state, vec![egui::Event::Text(word.clone())]);
            ctx.memory_mut(|m| m.surrender_focus(id));
            frame(&ctx, &theme, &mut state, Vec::new());
            typed.push((format!("{name} box {i}"), word));
        }
    }
    assert!(typed.len() >= 20, "the sections' boxes were found and typed into: {typed:?}");
    let copy = ServerProfile { privacy: "{}".into(), socials: "{}".into(), ..Default::default() };
    let saved = crate::gui::pages::own_profile::save_frame(&state, &copy).to_string();
    let kept = crate::gui::private_profile::record_text(&state);
    let lost: Vec<&String> = typed.iter().filter(|(_, w)| !saved.contains(w.as_str()) && !kept.contains(w.as_str())).map(|(box_name, _)| box_name).collect();
    assert!(lost.is_empty(), "typed into for nothing (neither saved to the server nor kept on this device): {lost:?}");
}

/// A FAILED WRITE IS SAID ON THE PAGE (2026-11-28, the review of BUG-427): while the private
/// record could not be written, the section says its words are not saved and why, instead of
/// "Kept only on this device". Seen red 2026-11-28 with the failure only logged: "the page says
/// the words are not saved".
#[test]
fn a_failed_write_is_said_on_the_page() {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.profile.profile_public_key = "ab".repeat(32);
    state.profile.profile_section = ProfileSection::PrivateNotes;
    let words = |ctx: &egui::Context, theme: &Theme, state: &mut GuiState| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 2400.0))), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_section_content(ui, theme, state)));
        });
        out.shapes
    };
    let _ = words(&ctx, &theme, &mut state);
    state.profile.private_profile.fail_for_tests("the disk is full");
    let shapes = words(&ctx, &theme, &mut state);
    let said = humanity_core::i18n::tf("profile.private_not_saved", &[("why", &"the disk is full")]);
    assert!(crate::gui::screen_surface::find_text_in_shapes(&shapes, &said).is_some(), "the page says the words are not saved");
    assert!(crate::gui::screen_surface::find_text_in_shapes(&shapes, humanity_core::i18n::t("profile.private_where")).is_none(), "and no longer that they are kept");
}

/// A LINK TYPED INTO SOCIAL LINKS AND ADDED REACHES THE SAVE (BUG-436, 2026-11-29): drawn headless,
/// the add box takes a link, Enter adds it, and the profile save the server gets carries it, in the
/// friends set (a new link starts friends only). Until then the section's Platform and URL boxes
/// filled a list that nothing saved. Seen red 2026-11-29 with `whole_update` still sending the
/// server's links: "the added link reaches the save" failed.
#[test]
fn a_link_typed_into_social_links_and_added_reaches_the_save() {
    use crate::gui::pages::files::in_messages::ServerProfile;
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    state.profile.profile_section = ProfileSection::SocialLinks;
    for _ in 0..3 {
        frame(&ctx, &theme, &mut state, Vec::new());
    }
    let boxes = text_boxes(&ctx);
    assert_eq!(boxes.len(), 1, "one box: the add row's");
    let enter = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    ctx.memory_mut(|m| m.request_focus(boxes[0]));
    frame(&ctx, &theme, &mut state, Vec::new());
    frame(&ctx, &theme, &mut state, vec![egui::Event::Text("example.org/ann".into())]);
    frame(&ctx, &theme, &mut state, vec![enter(true), enter(false)]);
    frame(&ctx, &theme, &mut state, Vec::new());
    assert_eq!(state.profile.profile_links.links.len(), 1, "Enter added it: {:?}", state.profile.profile_links);
    let copy = ServerProfile { privacy: "{}".into(), socials: "{}".into(), socials_for_friends: "{}".into(), ..Default::default() };
    let saved = crate::gui::pages::own_profile::save_frame(&state, &copy);
    assert_eq!(saved["socials_for_friends"], r#"{"links":[{"url":"https://example.org/ann"}]}"#, "the added link reaches the save");
    assert_eq!(saved["socials"], "{}");
}

/// Locked, the private sections draw their boxes read-only (nothing can be kept without the key)
/// and say why, rather than taking words they would lose.
#[test]
fn locked_the_private_boxes_take_no_words() {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    state.profile.profile_public_key = "ab".repeat(32);
    state.profile.profile_section = ProfileSection::PrivateNotes;
    for _ in 0..3 {
        frame(&ctx, &theme, &mut state, Vec::new());
    }
    assert!(text_boxes(&ctx).is_empty(), "no box takes words while the identity is locked");
}
