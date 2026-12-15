// Child of chat.rs: emoji pictures on the real chat page (2026-11-20, docs/design/emoji.md rung 3),
// drawn headless with a stand-in for rung 2 (one solid square texture, `widgets::emoji::tests`).
// The row-level checks (a picture on its placeholder, wrapping, nothing changes without a picture)
// are in `widgets/emoji/tests.rs`. Each test was seen failing once on purpose; the break and what it
// said are recorded at the test.

use super::*;
use crate::gui::pages::chat::inline_video::tests::{pictures_of, Chat};
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::widgets::emoji;
use crate::gui::widgets::emoji::tests::{galleys_of, placeholders, stand_in};

/// A REACTION PILL DRAWS ITS EMOJI AS A PICTURE, AND THE PILL IS AS WIDE AS WHAT IT DRAWS: the heart
/// reaction (stored bare, the matcher's one text-by-default exception) is painted as the stand-in over
/// its placeholder in the badge, and the width the row reserved for the pill (`compute_pill_width`)
/// still holds the badge, picture included.
///
/// Seen red 2026-11-20 with `paint_timestamp_pill` and `compute_pill_width` laying the badge out with
/// `layout_no_wrap` (rung 3 not wired into the pills): "one picture, the badge's" (left: 0, right: 1).
#[test]
fn a_reaction_pill_draws_its_emoji_as_a_picture() {
    let mut chat = Chat::new("chat_emoji_pill", &["a heart for this"], 1280.0, 800.0);
    chat.state.chat.chat_messages[0].reactions.insert("\u{2764}".into(), vec!["bob0".into()]);
    let (handle, source) = stand_in(&chat.ctx);
    emoji::install(&chat.ctx, Some(source));
    chat.frame(Vec::new());
    let out = chat.frame(Vec::new());
    let pics: Vec<egui::Rect> = pictures_of(&out).into_iter().filter(|(t, _)| *t == handle.id()).map(|(_, r)| r).collect();
    assert_eq!(pics.len(), 1, "one picture, the badge's");
    let (pos, label) = galleys_of(&out).into_iter().find(|(_, g)| g.job.text == "\u{2764}1").expect("the badge's label is drawn");
    let holes = placeholders(pos, &label);
    assert_eq!(holes.len(), 1, "the heart is a placeholder in the badge");
    let (_, left, right) = holes[0];
    assert!(pics[0].left() >= left - 0.5 && pics[0].right() <= right + 0.5, "the picture {:?} sits on its placeholder {left}..{right}", pics[0]);
    // The reserved width: [6 pad | time | 5 | thorn | 4 | badge: 2 label 2 | 6 pad] from the time's left.
    let (ts_pos, _) = galleys_of(&out).into_iter().find(|(_, g)| g.job.text == "09:20").expect("the time is drawn in the pill");
    let reactions = chat.state.chat.chat_messages[0].reactions.clone();
    let width = compute_pill_width(&chat.ctx, &chat.theme, "09:20", &reactions);
    let pill_right = ts_pos.x - 6.0 + width;
    let badge_right = pos.x + label.size().x + 2.0 + 6.0;
    assert!(badge_right <= pill_right + 1.0, "the pill holds its badge: badge ends at {badge_right}, the pill at {pill_right}");
    assert!(pics[0].right() <= pill_right, "the picture is inside the pill: {:?}, the pill ends at {pill_right}", pics[0]);
}

/// COPYING A MESSAGE GIVES THE REAL EMOJI WHILE PICTURES ARE DRAWN: with the stand-in drawing every
/// emoji, the message's drawn text is still its own text, emoji and all (what selecting it copies),
/// and its right-click "Copy text" copies the message exactly.
///
/// Seen red 2026-11-20 with `with_pictures` writing '?' over each emoji's bytes (a placeholder that
/// is not the emoji's own text): "the drawn text is the message's own".
#[test]
fn copying_a_message_gives_the_real_emoji() {
    let words = "hi \u{1F600} there \u{1F44D}\u{1F3FD} and \u{2764}\u{FE0F}\u{200D}\u{1F525}"; // glyph-exempt: a test message typed with U+FE0F, as people type it; drawn as a picture's placeholder
    let mut chat = Chat::new("chat_emoji_copy", &[words], 1280.0, 800.0);
    let (handle, source) = stand_in(&chat.ctx);
    emoji::install(&chat.ctx, Some(source));
    chat.frame(Vec::new());
    let out = chat.frame(Vec::new());
    assert_eq!(pictures_of(&out).into_iter().filter(|(t, _)| *t == handle.id()).count(), 3, "three pictures in the line");
    assert!(galleys_of(&out).iter().any(|(_, g)| g.job.text.ends_with(words)), "the drawn text is the message's own");
    // Near the line's right end: on the message row, clear of the pill at its start.
    let line = find_text_in_shapes(&out.shapes, "there").expect("the message is drawn").rect;
    let at = egui::pos2(line.right() - 4.0, line.center().y);
    let m = egui::Modifiers::default();
    chat.frame(vec![egui::Event::PointerMoved(at)]);
    chat.frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed: true, modifiers: m }]);
    chat.frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed: false, modifiers: m }]);
    let menu = chat.frame(Vec::new());
    let copy = find_text_in_shapes(&menu.shapes, &humanity_core::i18n::t("chat.copy_text")).expect("the menu offers Copy text").rect.center();
    let mut outs = vec![chat.click(copy)];
    outs.push(chat.frame(Vec::new()));
    let copied: Vec<String> = outs
        .iter()
        .flat_map(|o| o.platform_output.commands.iter())
        .filter_map(|c| if let egui::OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None })
        .collect();
    assert_eq!(copied, vec![words.to_string()], "Copy text copies the message exactly");
}

/// Hover the message's Þ (the reaction popup opens), press ∞ (every reaction), and return the frame.
fn open_all_reactions(chat: &mut Chat) -> egui::FullOutput {
    chat.frame(Vec::new());
    let out = chat.frame(Vec::new());
    let thorn = find_text_in_shapes(&out.shapes, "Þ").expect("the pill's Þ is drawn").rect.center();
    chat.frame(vec![egui::Event::PointerMoved(thorn)]);
    let out = chat.frame(Vec::new());
    let inf = find_text_in_shapes(&out.shapes, "∞").expect("the popup offers ∞").rect.center();
    chat.click(inf);
    chat.frame(Vec::new())
}

/// THE ∞ PANEL DRAWS EVERY REACTION AS THE PACK'S PICTURE AND CARRIES OPENMOJI'S CREDIT: with the
/// shipped pack installed (the real pictures, rasterised by resvg), opening every reaction paints a
/// picture for each of the quick row's and the panel's reactions, and the panel's foot shows the
/// attribution OpenMoji asks for with its link (the website's pillPopup.js twin). With a source that
/// is not the pack (the stand-in) the panel still draws pictures but owes no credit.
///
/// Seen red 2026-11-20 three ways. First on the real code: the popup's sticky hover region was only
/// the estimate made for glyph-wide reactions, the pictures' buttons are a little wider, and the
/// pointer moved onto ∞ fell outside it and closed the popup: "a picture for every reaction (53
/// wanted, 0 painted)" (fixed in `rows.rs`: the region now covers where the popup was drawn). Then
/// with `emoji::button::button` painting its galley but not its pictures: "(52 wanted, 0 painted)";
/// and with the credit's call taken out of `rows.rs`: "the credit names OpenMoji".
#[test]
fn the_all_reactions_panel_draws_pictures_and_carries_the_credit() {
    // The reactions the pack has a picture for (the matcher's answer: "∞" in the list is no emoji).
    let index = crate::gui::widgets::emoji::tests::shipped();
    let with_picture = |list: &[String]| list.iter().filter(|e| emoji::pieces(e, &index).iter().any(|p| matches!(p, emoji::Piece::Picture { .. }))).count();
    let want = with_picture(humanity_core::reactions::top()) + with_picture(humanity_core::reactions::all());
    assert!(want >= 50, "the palette has pictures to draw ({want})");
    let mut chat = Chat::new("chat_emoji_panel", &["the beans are up"], 1280.0, 800.0);
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets").join("emoji");
    let pack = emoji::pack::pack_source(&chat.ctx, &dir).expect("the shipped pack installs");
    emoji::install(&chat.ctx, Some(std::sync::Arc::new(pack)));
    let out = open_all_reactions(&mut chat);
    let pictures = pictures_of(&out).len();
    assert!(pictures >= want, "a picture for every reaction ({want} wanted, {pictures} painted)");
    let texts = crate::gui::pages::chat::inline_video::tests::texts_of(&out);
    assert!(texts.iter().any(|t| t == humanity_core::i18n::t("emoji.credit_openmoji")), "the credit names OpenMoji");
    assert!(texts.iter().any(|t| t == humanity_core::i18n::t("emoji.credit_licence")), "the credit names the licence");

    let mut chat = Chat::new("chat_emoji_panel_stand_in", &["the beans are up"], 1280.0, 800.0);
    let (_handle, source) = stand_in(&chat.ctx);
    emoji::install(&chat.ctx, Some(source));
    let out = open_all_reactions(&mut chat);
    let texts = crate::gui::pages::chat::inline_video::tests::texts_of(&out);
    assert!(!texts.iter().any(|t| t == humanity_core::i18n::t("emoji.credit_openmoji")), "pictures that are not the pack's owe OpenMoji no credit");
}

/// One frame of the app as the engine draws it with the emoji drawn ahead (`warm::frame`, from the
/// app's main frame), timed: (the whole frame in ms, the drawing-ahead's share in ms, its step).
fn timed_frame(chat: &mut Chat, events: Vec<egui::Event>) -> (egui::FullOutput, f64, f64, emoji::warm::Step) {
    let t0 = std::time::Instant::now();
    let step = emoji::warm::frame_with(&chat.ctx, chat.theme.font_size_body, 0.0, true);
    let ahead_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let out = chat.frame(events);
    (out, t0.elapsed().as_secs_f64() * 1000.0, ahead_ms, step)
}

/// THE ∞ PANEL'S FIRST OPENING DRAWS NO PICTURE ON THE FRAME, AND DRAWING AHEAD IS GRADUAL: with the
/// shipped pack and theme (its outline), the frames after start-up hand the reaction pictures to the
/// worker, which draws them one at a time, and each frame uploads at most `UPLOADS_PER_FRAME` of
/// them; once all are ready, hovering the Þ and opening ∞ paints every reaction's picture with no
/// picture drawn on any of those frames. Prints the worst frame and the worst drawing-ahead share
/// while the worker runs, and the worst frame of the opening (the numbers in docs/design/emoji.md).
///
/// Seen red 2026-11-20 with the finished pictures never uploaded and never taken from the waiting
/// list (what the app did before: every picture drawn when first shown): "the first opening drew
/// 52 pictures on the frame (0 wanted)" (left: 52, right: 0).
#[test]
fn the_panels_first_opening_draws_no_picture_on_the_frame() {
    let mut chat = Chat::new("chat_emoji_ahead", &["the beans are up"], 1280.0, 800.0);
    chat.theme.apply_to_egui(&chat.ctx); // the theme's outline, as the engine's start-up gives it
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets").join("emoji");
    let pack = emoji::pack::pack_source(&chat.ctx, &dir).expect("the shipped pack installs");
    let pictures = pack.pictures.as_pack().expect("the pack's pictures").clone();
    let index = pack.index.clone();
    emoji::install(&chat.ctx, Some(std::sync::Arc::new(pack)));
    // The first frame lays the page out (egui's style settles); then the pictures wanted are known.
    chat.frame(Vec::new());
    let wanted = emoji::warm::reaction_pictures(&chat.ctx, &index, chat.theme.font_size_body, emoji::outline::tokens(&chat.ctx));
    assert!(wanted.len() >= 40, "the palette's pictures at the quick row's and the panel's sizes ({})", wanted.len());
    assert!(wanted.iter().all(|k| !k.outline.is_none()), "drawn with the theme's outline");

    // While the worker draws: frames go on, each uploading a few.
    let (mut worst, mut worst_ahead, mut most, mut frames) = (0f64, 0f64, 0usize, 0usize);
    let started = std::time::Instant::now();
    while !emoji::warm::all_ready(&pictures, &wanted) && started.elapsed().as_secs_f32() < 10.0 {
        let (_, ms, ahead_ms, step) = timed_frame(&mut chat, Vec::new());
        worst = worst.max(ms);
        worst_ahead = worst_ahead.max(ahead_ms);
        most = most.max(step.uploaded);
        frames += 1;
        std::thread::sleep(std::time::Duration::from_millis(8)); // about a 120 Hz frame
    }
    let ready = wanted.iter().filter(|k| pictures.is_kept(k, emoji::pack::pack_version())).count();
    let drawn_while_ahead = pictures.drawn();
    eprintln!("HALO-AHEAD while drawing ahead: {frames} frames over {:.0} ms, worst frame {worst:.1} ms, worst drawing-ahead share {worst_ahead:.2} ms, at most {most} uploads a frame, {} drawn by the worker, {ready} of {} ready", started.elapsed().as_secs_f64() * 1000.0, pictures.drawn_ahead(), wanted.len());

    // The first opening: hover the Þ (the quick row), press ∞ (the panel).
    let mut opening = Vec::new();
    let (out, ms, _, _) = timed_frame(&mut chat, Vec::new());
    opening.push(ms);
    let thorn = find_text_in_shapes(&out.shapes, "Þ").expect("the pill's Þ is drawn").rect.center();
    let (_, ms, _, _) = timed_frame(&mut chat, vec![egui::Event::PointerMoved(thorn)]);
    opening.push(ms);
    let (out, ms, _, _) = timed_frame(&mut chat, Vec::new());
    opening.push(ms);
    let inf = find_text_in_shapes(&out.shapes, "∞").expect("the popup offers ∞").rect.center();
    let (_, ms, _, _) = timed_frame(&mut chat, vec![egui::Event::PointerMoved(inf)]);
    opening.push(ms);
    let m = egui::Modifiers::default();
    let (_, ms, _, _) = timed_frame(&mut chat, vec![
        egui::Event::PointerButton { pos: inf, button: egui::PointerButton::Primary, pressed: true, modifiers: m },
        egui::Event::PointerButton { pos: inf, button: egui::PointerButton::Primary, pressed: false, modifiers: m },
    ]);
    opening.push(ms);
    let (out, ms, _, _) = timed_frame(&mut chat, Vec::new());
    opening.push(ms);
    assert_eq!(pictures.drawn(), 0, "the first opening drew {} pictures on the frame (0 wanted)", pictures.drawn());
    let painted = pictures_of(&out).len();
    assert!(painted >= wanted.len(), "every reaction is a picture ({painted} painted, {} wanted)", wanted.len());
    // And how it got there: the worker drew them all, a few uploads a frame, nothing drawn on one.
    assert_eq!(ready, wanted.len(), "the worker drew the reaction pictures ahead ({ready} of {} ready after 10 s)", wanted.len());
    assert!(most <= emoji::warm::UPLOADS_PER_FRAME, "at most {} uploads in a frame ({most})", emoji::warm::UPLOADS_PER_FRAME);
    assert!(frames >= wanted.len() / emoji::warm::UPLOADS_PER_FRAME, "spread over frames, not one burst ({frames} frames for {})", wanted.len());
    assert_eq!(drawn_while_ahead, 0, "nothing was drawn on a frame while the worker worked");
    eprintln!("HALO-AHEAD first opening frames ms {:?}, worst {:.1} ms", opening.iter().map(|t| (t * 10.0).round() / 10.0).collect::<Vec<_>>(), opening.iter().cloned().fold(0.0, f64::max));
}

/// THE COMPOSER SHOWS WHAT IS TYPED AS THE PICTURES THE MESSAGES SHOW (2026-12-05, rung 5): a draft
/// holding a face and a hand with a skin tone draws both as pictures, each on its placeholder in the
/// composer's own line and inside the input bar, and an emoji the keyboard types into the focused
/// box (`Event::Text`, as the phone's keyboard bridge sends it) joins them; the draft stays the exact
/// characters typed, so Send sends them.
///
/// Seen red 2026-12-05 with the composer's text box drawn by egui's own layouter (rung 5 not wired):
/// "the draft's two emoji are pictures in the composer" (left: 0, right: 2). And with the
/// placeholder left as wide as the glyph: "the picture [[281.7 770.5] - [296.7 785.5]] sits on its
/// placeholder 283..296.05127".
#[test]
fn the_composer_draws_typed_emoji_as_pictures() {
    let typed = "hello \u{1F600} and \u{1F44D}\u{1F3FD} too";
    let mut chat = Chat::new("chat_emoji_composer", &[], 1280.0, 800.0);
    chat.state.chat.chat_input = typed.into();
    let (handle, source) = stand_in(&chat.ctx);
    emoji::install(&chat.ctx, Some(source));
    for _ in 0..3 {
        chat.frame(Vec::new()); // the bar measures itself over the first frames
    }
    let out = chat.frame(Vec::new());
    let pics: Vec<egui::Rect> = pictures_of(&out).into_iter().filter(|(t, _)| *t == handle.id()).map(|(_, r)| r).collect();
    assert_eq!(pics.len(), 2, "the draft's two emoji are pictures in the composer");
    let (pos, galley) = galleys_of(&out).into_iter().find(|(_, g)| g.job.text == typed).expect("the draft is drawn");
    let holes = placeholders(pos, &galley);
    assert_eq!(holes.len(), 2, "two placeholders in the composer's line");
    for (pic, (_, left, right)) in pics.iter().zip(&holes) {
        assert!(pic.left() >= left - 0.5 && pic.right() <= right + 0.5, "the picture {pic:?} sits on its placeholder {left}..{right}");
    }
    let bar = chat.ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::unique(super::phone::INPUT_BAR_RECT_ID))).expect("the input bar was drawn");
    assert!(pics.iter().all(|p| bar.contains_rect(*p)), "the pictures are inside the input bar {bar:?}: {pics:?}");

    // The keyboard types one more into the focused box.
    chat.ctx.memory_mut(|m| m.request_focus(egui::Id::unique(super::composer::INPUT_ID)));
    chat.frame(Vec::new());
    chat.frame(vec![egui::Event::Text(" \u{1F331}".into())]);
    let out = chat.frame(Vec::new());
    assert_eq!(chat.state.chat.chat_input, format!("{typed} \u{1F331}"), "the draft holds exactly what was typed");
    assert_eq!(pictures_of(&out).into_iter().filter(|(t, _)| *t == handle.id()).count(), 3, "the typed emoji is a picture too");
}

/// THE MEMBER LIST DRAWS NAMES' EMOJI AS PICTURES, AND WHAT 50 OF THEM COST A FRAME (2026-12-05,
/// docs/design/emoji.md "Names in labels"): the chat's right rail (`draw_right_panel`) with 50
/// members whose names each hold an emoji, drawn with the shipped pack's pictures (each drawn on the
/// first frame, then kept), paints a picture for every name; and the frame's cost against the same
/// names with nothing installed (the fonts' glyphs) and 50 names with no emoji. Prints the three, the
/// numbers in emoji.md; the bound is wide (a debug build on a shared machine).
///
/// Seen red 2026-12-05 with `draw_user_row` drawing the name by egui's `painter.text` (not wired):
/// "a picture for every member's name" (left: 0, right: 50).
#[test]
fn the_member_list_draws_pictures_and_what_fifty_cost() {
    let faces = ["\u{1F600}", "\u{1F44D}\u{1F3FD}", "\u{1F331}", "\u{1F1F3}\u{1F1FF}", "\u{1F525}"];
    let user = |name: String, i: usize| crate::gui::ChatUser { name, public_key: format!("key{i:02}"), role: String::new(), status: "online".into() };
    let with_emoji: Vec<_> = (0..50).map(|i| user(format!("Member {i:02} {}", faces[i % faces.len()]), i)).collect();
    let plain: Vec<_> = (0..50).map(|i| user(format!("Member {i:02} plain"), i)).collect();
    let mut chat = Chat::new("chat_emoji_members", &[], 320.0, 1600.0);
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets").join("emoji");
    let pack = std::sync::Arc::new(emoji::pack::pack_source(&chat.ctx, &dir).expect("the shipped pack installs"));
    let n = 100;
    let (mut ms, mut textured) = ([0.0f64; 3], [0usize; 3]);
    for (k, (users, src)) in [(&with_emoji, Some(pack.clone())), (&with_emoji, None), (&plain, Some(pack.clone()))].into_iter().enumerate() {
        chat.state.chat.chat_users = users.clone();
        emoji::install(&chat.ctx, src);
        let frame = |chat: &mut Chat| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, chat.screen)), ..Default::default() };
            let (ctx, theme, state) = (&chat.ctx, &chat.theme, &mut chat.state);
            ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_right_panel(ui, theme, state)));
            })
        };
        frame(&mut chat);
        let out = frame(&mut chat);
        textured[k] = pictures_of(&out).len();
        let started = std::time::Instant::now();
        for _ in 0..n {
            frame(&mut chat);
        }
        ms[k] = started.elapsed().as_secs_f64() * 1000.0 / n as f64;
    }
    // Any other texture the rail paints is in every run; the difference is the names' pictures.
    assert_eq!(textured[0] as i64 - textured[1] as i64, 50,"a picture for every member's name");
    assert_eq!(textured[2], textured[1], "names with no emoji paint no picture");
    eprintln!("EMOJI-MEMBERS 50 members, ms a frame of the right rail: {:.3} names with emoji as the pack's pictures, {:.3} the same names with nothing installed, {:.3} names with no emoji", ms[0], ms[1], ms[2]);
    assert!(ms[0] < 100.0, "the member list with 50 pictures took {:.3} ms a frame", ms[0]);
}
