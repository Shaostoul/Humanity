//! Tests of the covered recovery phrase and device-link code (phrase_cover.rs). Each was seen to
//! fail once before it passed; what it saw red is in its comment.

use super::*;

/// The phrase for seed [7; 32] (identity.rs pins it), and its 24 words.
fn phrase() -> String {
    crate::net::identity::mnemonic_from_seed(&[7u8; 32]).expect("a phrase")
}

/// One headless pass drawing `draw`, with the window in front or not; its output.
fn pass(ctx: &egui::Context, focused: bool, events: Vec<egui::Event>, draw: impl FnMut(&egui::Context)) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 900.0))),
        focused,
        events,
        ..Default::default()
    };
    ctx.run_pass(input, draw)
}

/// Every text drawn, whole.
fn texts(out: &egui::FullOutput) -> Vec<String> {
    fn walk(shape: &egui::Shape, found: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => found.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, &mut found);
    }
    found
}

/// How many of the phrase's words are on screen (as a numbered cell, `NN. word`).
fn words_on_screen(out: &egui::FullOutput, phrase: &str) -> usize {
    let drawn = texts(out);
    phrase.split_whitespace().enumerate().filter(|(i, w)| drawn.iter().any(|t| t.trim() == format!("{}. {w}", i + 1))).count()
}

/// Where the text exactly `text` is drawn.
fn at(out: &egui::FullOutput, text: &str) -> egui::Pos2 {
    fn walk(shape: &egui::Shape, text: &str) -> Option<egui::Pos2> {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => Some(t.galley.rect.translate(t.pos.to_vec2()).center()),
            egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, text)),
            _ => None,
        }
    }
    out.shapes.iter().find_map(|cs| walk(&cs.shape, text)).unwrap_or_else(|| panic!("{text:?} is drawn"))
}

/// Press and release at `pos`.
fn click(pos: egui::Pos2) -> [Vec<egui::Event>; 2] {
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
    [vec![egui::Event::PointerMoved(pos), button(true)], vec![button(false)]]
}

/// Press at `pos`, keep holding for `seconds` of passes (egui's default 1/60 s each), let go.
fn hold_for(ctx: &egui::Context, pos: egui::Pos2, seconds: f32, mut draw: impl FnMut(&egui::Context)) {
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
    pass(ctx, true, vec![egui::Event::PointerMoved(pos), button(true)], &mut draw);
    for _ in 0..(seconds * 60.0).ceil() as usize {
        pass(ctx, true, vec![], &mut draw);
    }
    pass(ctx, true, vec![button(false)], &mut draw);
}

/// COVERED UNTIL SHOWN, AND COVERED AGAIN (operator, 2026-10-16: livestreamers and people signing
/// up in public must not put their recovery phrase on screen by accident). The words start
/// covered (not drawn at all: dots in their place, and the line saying when it is safe); Show the
/// words, held for 3 seconds (a click never), shows them; they cover themselves when the window is no longer in front, when their
/// screen is left and comes back, and on Hide the words.
///
/// Seen red 2026-10-16 with `lifted` ignoring the window's focus: "switching to another window
/// covers them" found all 24 words still drawn.
/// And with a plain click button in place of the 3-second hold: "a click does not show them"
/// found 24.
#[test]
fn the_words_are_covered_until_shown_and_cover_themselves_again() {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let phrase = phrase();
    let draw = |ctx: &egui::Context| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| words(ui, &theme, "test_phrase", &phrase)));
    };
    let shown_after = |ctx: &egui::Context, focused: bool, events: Vec<egui::Event>| words_on_screen(&pass(ctx, focused, events, draw), &phrase);

    pass(&ctx, true, vec![], draw);
    let out = pass(&ctx, true, vec![], draw);
    assert_eq!(words_on_screen(&out, &phrase), 0, "nothing of the phrase is drawn at first");
    assert_eq!(texts(&out).iter().filter(|t| t.ends_with(COVERED_WORD)).count(), 24, "24 covered places");
    assert!(texts(&out).iter().any(|t| t == warning()), "the line saying when it is safe");

    // A click never shows them, nor a hold let go early: only the full 3-second hold.
    let [press, release] = click(at(&out, show_words()));
    pass(&ctx, true, press, draw);
    pass(&ctx, true, release, draw);
    assert_eq!(shown_after(&ctx, true, vec![]), 0, "a click does not show them");
    hold_for(&ctx, at(&out, show_words()), 2.0, draw);
    assert_eq!(shown_after(&ctx, true, vec![]), 0, "nor two seconds of holding");
    hold_for(&ctx, at(&out, show_words()), HOLD_SECONDS + 0.2, draw);
    assert_eq!(shown_after(&ctx, true, vec![]), 24, "holding for 3 seconds shows all 24");

    assert_eq!(shown_after(&ctx, false, vec![]), 0, "switching to another window covers them");
    assert_eq!(shown_after(&ctx, true, vec![]), 0, "and they stay covered when the window comes back");

    // Shown, then the screen is left for a pass and comes back: covered.
    let out = pass(&ctx, true, vec![], draw);
    hold_for(&ctx, at(&out, show_words()), HOLD_SECONDS + 0.2, draw);
    assert_eq!(shown_after(&ctx, true, vec![]), 24);
    pass(&ctx, true, vec![], |ctx: &egui::Context| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| ui.label("another screen")));
    });
    assert_eq!(shown_after(&ctx, true, vec![]), 0, "a screen that comes back opens covered");

    // Shown, then Hide the words.
    let out = pass(&ctx, true, vec![], draw);
    hold_for(&ctx, at(&out, show_words()), HOLD_SECONDS + 0.2, draw);
    let out = pass(&ctx, true, vec![], draw);
    assert_eq!(words_on_screen(&out, &phrase), 24);
    let [press, release] = click(at(&out, hide_words()));
    pass(&ctx, true, press, draw);
    pass(&ctx, true, release, draw);
    assert_eq!(shown_after(&ctx, true, vec![]), 0, "Hide the words covers them");
}

/// A FINGER HOLD WORKS ON A PHONE (operator, 2026-12-01: holding the show button "gets about the
/// quarter of the way done and then stops and acts like I'm not pressing it"). egui turns a touch
/// held past 0.8 s into a context-menu "long touch" and stops reporting the press as on the
/// button, which reset the 3-second hold at about a quarter; `widgets::held_on` keeps the hold
/// while the finger stays down. The hold is a touch here: a touch start and a press, still.
///
/// Seen red 2026-12-01 with the hold reading `resp.is_pointer_button_down_on()` again: "a finger
/// held for 3 seconds shows all 24" found 0.
#[test]
fn a_finger_held_for_three_seconds_shows_the_words() {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let phrase = phrase();
    let draw = |ctx: &egui::Context| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| words(ui, &theme, "test_phrase_touch", &phrase)));
    };
    pass(&ctx, true, vec![], draw);
    let out = pass(&ctx, true, vec![], draw);
    let pos = at(&out, show_words());
    let touch = |phase| egui::Event::Touch { device_id: egui::TouchDeviceId(0), id: egui::TouchId(0), phase, pos, force: None };
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
    pass(&ctx, true, vec![touch(egui::TouchPhase::Start), egui::Event::PointerMoved(pos), button(true)], draw);
    for _ in 0..((HOLD_SECONDS + 0.2) * 60.0).ceil() as usize {
        pass(&ctx, true, vec![], draw);
    }
    pass(&ctx, true, vec![touch(egui::TouchPhase::End), button(false)], draw);
    assert_eq!(words_on_screen(&pass(&ctx, true, vec![], draw), &phrase), 24, "a finger held for 3 seconds shows all 24");
}

/// THE DEVICE-LINK CODE IS COVERED THE SAME WAY: it carries the account, and a QR on a stream can
/// be scanned from the recording. Covered, the code is not drawn at all.
///
/// Seen red 2026-10-16 with `code` drawing the code whatever the cover: "the code is not drawn
/// while covered" found it drawn.
#[test]
fn the_device_link_code_is_covered_until_shown() {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let drawn = std::cell::Cell::new(false);
    let draw = |ctx: &egui::Context| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            code(ui, &theme, "test_code", 200.0, |ui| {
                drawn.set(true);
                ui.label("THE CODE");
            })
        }));
    };
    pass(&ctx, true, vec![], draw);
    let out = pass(&ctx, true, vec![], draw);
    assert!(!drawn.get(), "the code is not drawn while covered");
    assert!(texts(&out).iter().any(|t| t == code_hidden()) && texts(&out).iter().any(|t| t == code_warning()));
    let [press, release] = click(at(&out, show_code()));
    pass(&ctx, true, press, draw);
    pass(&ctx, true, release, draw);
    pass(&ctx, true, vec![], draw);
    assert!(!drawn.get(), "a click does not show it");
    hold_for(&ctx, at(&out, show_code()), HOLD_SECONDS + 0.2, draw);
    let out = pass(&ctx, true, vec![], draw);
    assert!(drawn.get() && texts(&out).iter().any(|t| t == "THE CODE"), "holding for 3 seconds shows it");
    drawn.set(false);
    pass(&ctx, false, vec![], draw);
    assert!(!drawn.get(), "and switching windows covers it");
}

/// FIRST RUN COVERS THE WORDS (the case the operator named): the identity step right after
/// Generate New Identity shows its backup card with the 24 words covered, and they show only on
/// Show the words.
///
/// Seen red 2026-10-16 with the first-run card's own word grid put back: "nothing of the phrase
/// on the first-run screen" found 24.
#[test]
fn first_run_shows_the_backup_card_with_the_words_covered() {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = crate::gui::GuiState::default();
    state.shell.onboarding_complete = false;
    state.shell.onboarding_step = 2;
    state.profile.user_name = "Explorer".to_string();
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.prefs.settings.seed_phrase_visible = true;
    let phrase = phrase();
    let mut frame = |events: Vec<egui::Event>| pass(&ctx, true, events, |ctx: &egui::Context| crate::gui::pages::title::draw(ctx, &theme, &mut state));
    frame(vec![]);
    let out = frame(vec![]);
    assert!(texts(&out).iter().any(|w| w == humanity_core::i18n::t(crate::gui::pages::title::FIRST_RUN_DONE)), "the first-run backup card is up");
    assert_eq!(words_on_screen(&out, &phrase), 0, "nothing of the phrase on the first-run screen");
    let [press, release] = click(at(&out, show_words()));
    frame(press);
    frame(release);
    assert_eq!(words_on_screen(&frame(vec![]), &phrase), 0, "a click does not show them");
    let [press, release] = click(at(&out, show_words()));
    frame(press);
    for _ in 0..((HOLD_SECONDS + 0.2) * 60.0).ceil() as usize {
        frame(vec![]);
    }
    frame(release);
    assert_eq!(words_on_screen(&frame(vec![]), &phrase), 24, "until held for 3 seconds");
}

/// ON A PHONE NO WORD IS CUT OFF: in a 380-point column (the recovery phrase's card on a 412-point
/// phone) the 24 numbered places all lie inside the column, in fewer than four columns, in order.
///
/// Seen red 2026-11-23 with the four fixed columns: "\"3.\" at [[275.6 0.0] - [395.4 19.0]] runs past
/// the 380-point column" (the third column already past it, the fourth wholly off the card).
#[test]
fn no_word_is_cut_off_on_a_phone() {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let phrase = phrase();
    let column = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(380.0, 900.0));
    let draw = |ctx: &egui::Context| {
        ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE).show(root, |ui| {
            ui.set_max_width(column.width());
            ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| words(ui, &theme, "test_phrase_phone", &phrase));
        }));
    };
    pass(&ctx, true, vec![], draw);
    let out = pass(&ctx, true, vec![], draw);
    let mut found = Vec::new();
    for cs in &out.shapes {
        if let egui::Shape::Text(t) = &cs.shape {
            let text = t.galley.text().trim_start().to_string();
            if let Some((n, _)) = text.split_once(". ") {
                if let Ok(n) = n.parse::<usize>() {
                    found.push((n, t.galley.rect.translate(t.pos.to_vec2())));
                }
            }
        }
    }
    assert_eq!(found.len(), 24, "all 24 places are drawn");
    for (n, r) in &found {
        assert!(r.right() <= column.right() + 0.5, "\"{n}.\" at {r:?} runs past the {}-point column", column.width());
    }
    // In order: each place starts a row below the one before or to its right.
    found.sort_by_key(|(n, _)| *n);
    for pair in found.windows(2) {
        let ((_, a), (_, b)) = (pair[0], pair[1]);
        assert!(b.top() > a.top() + 0.5 || (b.left() > a.left() && (b.top() - a.top()).abs() < 0.5), "the places read across in order: {a:?} then {b:?}");
    }
}
