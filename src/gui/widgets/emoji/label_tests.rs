//! Names in labels and marks drawn as nothing (2026-12-05, docs/design/emoji.md "Names in labels"):
//! `emoji::Label`, `emoji::label` and `emoji::selectable_label` drawn headless with the stand-in for
//! the pack (one solid square texture, `tests.rs`), against egui's own label. Each test was seen
//! failing once on purpose; the break and what it said are recorded at the test. Frames carry a
//! clock (`RawInput::time`), a quarter second a frame: a press and its release a frame apart are a
//! click (egui stops counting a press held 0.8 s as one), and two presses four frames apart never
//! read as a double click (0.3 s).

use std::sync::Arc;

use egui::{Color32, Event, Modifiers, Pos2, Rect, RichText, Sense};

use super::tests::{galleys_of, placeholders, shipped, stand_in};
use super::{install, EmojiPictures, EmojiSource};

/// A context and its clock.
struct Frames {
    ctx: egui::Context,
    time: f64,
}

impl Frames {
    fn new() -> Frames {
        Frames { ctx: crate::gui::headless::context(), time: 0.0 }
    }

    /// One frame with `events`, `draw` in a panel `w` points wide (its content `w - 16` wide).
    fn run(&mut self, events: Vec<Event>, w: f32, mut draw: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
        self.time += 0.25;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(w, 400.0))), time: Some(self.time), events, ..Default::default() };
        self.ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui)));
        })
    }

    /// Two frames (the first settles the style), the second's output.
    fn settle(&mut self, w: f32, mut draw: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
        self.run(Vec::new(), w, &mut draw);
        self.run(Vec::new(), w, &mut draw)
    }
}

/// The pictures one frame painted with `texture`.
fn painted(out: &egui::FullOutput, texture: egui::TextureId) -> Vec<Rect> {
    crate::gui::pages::chat::inline_video::tests::pictures_of(out).into_iter().filter(|(t, _)| *t == texture).map(|(_, r)| r).collect()
}

/// The drawn galley whose text is `text`, and where.
fn drawn(out: &egui::FullOutput, text: &str) -> (Pos2, Arc<egui::Galley>) {
    galleys_of(out).into_iter().find(|(_, g)| g.job.text == text).unwrap_or_else(|| panic!("{text:?} was drawn"))
}

/// Rung 2 before it can draw anything: no picture for any emoji.
struct NoPictures;
impl EmojiPictures for NoPictures {
    fn picture(&self, _set: &str, _file: &str, _px: u32, _outline: super::outline::Outline) -> Option<egui::TextureId> {
        None
    }
}

const NAME: &str = "Ann \u{1F331} Okafor";

/// A LABEL WITH AN EMOJI PAINTS ITS PICTURE ON THE PLACEHOLDER: a name drawn with `emoji::label` (as
/// `ui.label`) and with `emoji::Label::truncate` lays the seedling out as an invisible run the
/// picture's room wide, paints the stand-in over it centred on the line, inside the label's own
/// rectangle, and the drawn text is the name's own (what selecting it copies).
///
/// Seen red 2026-12-05 with `Label::ui` painting no picture (the placeholder laid out, nothing over
/// it): "one picture for the label's emoji (truncate: false)" (left: 0, right: 1).
#[test]
fn a_label_with_an_emoji_paints_its_picture_on_the_placeholder() {
    for truncate in [false, true] {
        let mut f = Frames::new();
        let (handle, source) = stand_in(&f.ctx);
        install(&f.ctx, Some(source));
        let mut rect = Rect::NOTHING;
        let out = f.settle(400.0, |ui| {
            let text = RichText::new(NAME).size(16.0);
            rect = if truncate { ui.add(super::Label::new(text).truncate()).rect } else { super::label(ui, text).rect };
        });
        let pics = painted(&out, handle.id());
        assert_eq!(pics.len(), 1, "one picture for the label's emoji (truncate: {truncate})");
        let (pos, galley) = drawn(&out, NAME);
        let holes = placeholders(pos, &galley);
        assert_eq!(holes.len(), 1, "one placeholder");
        let (row, left, right) = holes[0];
        assert!((right - left - 1.35 * 16.0).abs() <= 1.5, "the placeholder is the picture's room wide: {}", right - left);
        let pic = pics[0];
        assert!((pic.width() - 1.2 * 16.0).abs() < 0.01, "the picture is 1.2 em square: {pic:?}");
        assert!(pic.left() >= left - 0.5 && pic.right() <= right + 0.5, "the picture {pic:?} sits on its placeholder {left}..{right}");
        let row_rect = galley.rows[row].rect().translate(pos.to_vec2());
        assert!((pic.center().y - row_rect.center().y).abs() < 0.5, "centred on its line: {pic:?} in {row_rect:?}");
        // Across, inside the label's rectangle; up and down, centred on it (a 1.2 em picture is a
        // little taller than its line, which never grows for it: rung 3, as in messages).
        assert!(pic.left() >= rect.left() - 0.5 && pic.right() <= rect.right() + 0.5, "inside the label's rectangle {rect:?}: {pic:?}");
        assert!((pic.center().y - rect.center().y).abs() < 0.5, "centred on the label's rectangle {rect:?}: {pic:?}");
    }
}

/// WITH NOTHING INSTALLED A LABEL LAYS OUT EXACTLY AS BEFORE: `emoji::label` and `emoji::Label` draw
/// the same text, at the same place, in the same rectangle as egui's `ui.label` and `egui::Label`
/// (wrapped in a narrow panel, shortened, and with a sense), with nothing installed, and also with a
/// source that has no picture for any emoji (rung 2 before it can draw).
///
/// Seen red 2026-12-05 with `Label::ui` laying every text out on one unbroken line (the wrap mode
/// dropped, `TextWrapMode::Extend` always): "the same job (wrap, nothing installed: false)", with
/// the source that has no pictures, the job's wrap width `inf` where egui's is 184.
#[test]
fn with_nothing_installed_a_label_lays_out_exactly_as_before() {
    let long = format!("{NAME} who planted the beans by the river this morning \u{1F600} and more");
    for text in [NAME.to_string(), long, "Ann Okafor".to_string()] {
        for mode in ["wrap", "truncate", "click"] {
            for installed in [false, true] {
                // (rectangle, drawn text's position and job) for egui's label, then ours.
                let mut seen = Vec::new();
                for ours in [false, true] {
                    let mut f = Frames::new();
                    if installed {
                        install(&f.ctx, Some(Arc::new(EmojiSource { index: shipped(), pictures: Box::new(NoPictures), pack: None })));
                    }
                    let mut rect = Rect::NOTHING;
                    let out = f.settle(200.0, |ui| {
                        let rt = RichText::new(text.as_str()).color(Color32::LIGHT_GRAY);
                        rect = match (mode, ours) {
                            ("wrap", false) => ui.add(egui::Label::new(rt).wrap()).rect,
                            ("wrap", true) => ui.add(super::Label::new(rt).wrap()).rect,
                            ("truncate", false) => ui.add(egui::Label::new(rt).truncate()).rect,
                            ("truncate", true) => ui.add(super::Label::new(rt).truncate()).rect,
                            (_, false) => ui.add(egui::Label::new(rt).sense(Sense::click())).rect, // hint-exempt: a test's label
                            (_, true) => ui.add(super::Label::new(rt).sense(Sense::click())).rect, // hint-exempt: a test's label
                        };
                    });
                    let (pos, galley) = drawn(&out, &text);
                    seen.push((rect, pos, (*galley.job).clone(), galley.size()));
                }
                let what = format!("({mode}, nothing installed: {})", !installed);
                assert_eq!(seen[1].0, seen[0].0, "the same rectangle as egui's label {what}");
                assert_eq!(seen[1].1, seen[0].1, "drawn at the same place {what}");
                assert_eq!(seen[1].2, seen[0].2, "the same job {what}");
                assert_eq!(seen[1].3, seen[0].3, "the same size {what}");
            }
        }
    }
}

/// A LABEL'S CLICK STILL REGISTERS: a name with an emoji, given `Sense::click()` (as the member and
/// people lists' names are), is hovered and clicked by a press and release on its picture and on its
/// words, and so is `emoji::selectable_label`, which also paints its picture.
///
/// Seen red 2026-12-05 with `layout_in_ui` allocating the label with `Sense::hover()` in place of
/// its own sense: "a press on the picture clicks the label (selectable: false)".
#[test]
fn a_labels_click_still_registers() {
    for selectable in [false, true] {
        let mut f = Frames::new();
        let (handle, source) = stand_in(&f.ctx);
        install(&f.ctx, Some(source));
        let resp = std::cell::Cell::new(None);
        let mut draw = |ui: &mut egui::Ui| {
            let r = if selectable {
                super::selectable_label(ui, false, NAME)
            } else {
                ui.add(super::Label::new(RichText::new(NAME).size(16.0)).sense(Sense::click())) // hint-exempt: a test's label
            };
            resp.set(Some((r.clicked(), r.hovered(), r.rect)));
        };
        let out = f.settle(400.0, &mut draw);
        let pics = painted(&out, handle.id());
        assert_eq!(pics.len(), 1, "the emoji is a picture (selectable: {selectable})");
        let words_at = egui::pos2(resp.get().unwrap().2.left() + 6.0, pics[0].center().y);
        for (at, what) in [(pics[0].center(), "a press on the picture"), (words_at, "a press on its words")] {
            f.run(vec![Event::PointerMoved(at)], 400.0, &mut draw);
            assert!(resp.get().unwrap().1, "{what}: the label is hovered (selectable: {selectable})");
            let m = Modifiers::default();
            f.run(vec![Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }], 400.0, &mut draw);
            f.run(vec![Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }], 400.0, &mut draw);
            assert!(resp.get().unwrap().0, "{what} clicks the label (selectable: {selectable})");
            f.run(vec![Event::PointerGone], 400.0, &mut draw);
        }
    }
}

/// A SHORTENED LABEL CUTS BEFORE A WHOLE EMOJI AND SHOWS ITS "…": at every width from 40 to 260
/// points a name with emoji in it (`truncate`) is either whole or ends in a "…" drawn in the name's
/// own colour and size, never in a picture's invisible placeholder, no picture is painted past the
/// label's rectangle, none over the "…", and hovering a shortened name shows the whole of it.
///
/// Seen red 2026-12-05 with `lay_out` keeping egui's own cut every time: "at 54 points the \"…\" is
/// drawn in the name's colour" (left: #00_00_00_00, right: #BE_BE_BE_FF), the "…" taking the
/// seedling's transparent placeholder format.
#[test]
fn a_shortened_label_cuts_before_a_whole_emoji_and_shows_its_dots() {
    let name = "Ann \u{1F331}\u{1F331}\u{1F331} Okafor \u{1F44D}\u{1F3FD}";
    let grey = Color32::from_gray(190);
    let mut shortened_at = None;
    for w in (40..=260).step_by(2).map(|w| w as f32) {
        let mut f = Frames::new();
        let (handle, source) = stand_in(&f.ctx);
        install(&f.ctx, Some(source));
        let mut rect = Rect::NOTHING;
        let out = f.settle(w + 16.0, |ui| {
            rect = ui.add(super::Label::new(RichText::new(name).size(16.0).color(grey)).truncate()).rect;
        });
        let (pos, galley) = galleys_of(&out).into_iter().find(|(_, g)| !g.job.text.is_empty() && name.starts_with(g.job.text.trim_end_matches('\u{2026}'))).expect("the name is drawn");
        let pics = painted(&out, handle.id());
        for pic in &pics {
            assert!(pic.right() <= rect.right() + 0.5, "at {w} points a picture {pic:?} is inside the label {rect:?}");
        }
        let row = &galley.rows[0];
        let last = row.glyphs.last().expect("a glyph");
        let whole = galley.job.text == name && !galley.elided;
        if whole {
            continue;
        }
        shortened_at.get_or_insert(w);
        assert_eq!(last.chr, '\u{2026}', "at {w} points a shortened name ends in its dots");
        let last_source = *super::inline::glyph_sources(&galley)[0].last().expect("a glyph");
        let format = &galley.job.sections[last_source.section].format;
        assert_eq!(format.color, grey, "at {w} points the \"\u{2026}\" is drawn in the name's colour");
        assert_eq!(format.font_id.size, 16.0, "at {w} points the \"\u{2026}\" is the name's size");
        let dots = Rect::from_min_size(pos + egui::vec2(row.pos.x + last.pos.x, 0.0), egui::vec2(last.advance_width, galley.size().y));
        for pic in &pics {
            assert!(pic.right() <= dots.left() + 0.5, "at {w} points no picture {pic:?} lies over the dots {dots:?}");
        }
        assert!(galley.size().x <= w + 0.5, "at {w} points the shortened name fits: {}", galley.size().x);
    }
    let w = shortened_at.expect("the name was shortened at some width");
    // Hovering a shortened name shows the whole of it.
    let mut f = Frames::new();
    let (_handle, source) = stand_in(&f.ctx);
    install(&f.ctx, Some(source));
    let rect = std::cell::Cell::new(Rect::NOTHING);
    let mut draw = |ui: &mut egui::Ui| {
        rect.set(ui.add(super::Label::new(RichText::new(name).size(16.0)).truncate()).rect);
    };
    f.settle(w + 16.0, &mut draw);
    f.run(vec![Event::PointerMoved(rect.get().center())], w + 16.0, &mut draw);
    let mut out = f.run(Vec::new(), w + 16.0, &mut draw);
    for _ in 0..8 {
        // egui waits until the pointer has rested a moment (0.5 s) before it shows a hover text.
        if galleys_of(&out).iter().any(|(_, g)| g.job.text == name) {
            break;
        }
        out = f.run(Vec::new(), w + 16.0, &mut draw);
    }
    assert!(galleys_of(&out).iter().any(|(_, g)| g.job.text == name), "hovering the shortened name shows the whole of it");
}

/// MARKS DRAW NOTHING: U+FE0E (asks for the text look) and a U+FE0F that is no part of a picture take
/// no room and draw no glyph, with nothing installed and with the pictures; the text keeps them (what
/// copying gives); a U+FE0F inside a picture stays part of its placeholder. Since egui 0.33 "no room"
/// is a ten-thousandth of a point, and the glyph one transparent pixel at most.
///
/// Seen red 2026-12-05 with `drawn_as_nothing` answering false for every character (the marks laid
/// out as before): "\"a\\u{fe0e}b\" is as wide as \"ab\" (nothing installed: true): 34.375 for
/// 17.375", the selector drawn as egui's replacement box.
#[test]
fn marks_draw_nothing() {
    for installed in [false, true] {
        let mut f = Frames::new();
        let _keep = installed.then(|| {
            let (handle, source) = stand_in(&f.ctx);
            install(&f.ctx, Some(source));
            handle
        });
        // The heart with U+FE0E stays text (the matcher's rule), and its selector draws nothing.
        let pairs = [("a\u{FE0E}b", "ab"), ("x\u{FE0F}y", "xy"), ("\u{2764}\u{FE0E}!", "\u{2764}!")]; // glyph-exempt: selectors laid out as nothing
        let out = f.settle(400.0, |ui| {
            for (marked, plain) in pairs {
                super::label(ui, RichText::new(marked).size(16.0));
                ui.label(RichText::new(plain).size(16.0));
            }
        });
        for (marked, plain) in pairs {
            let (_, m) = drawn(&out, marked);
            let (_, p) = drawn(&out, plain);
            assert!((m.size().x - p.size().x).abs() < 0.01, "{marked:?} is as wide as {plain:?} (nothing installed: {}): {} for {}", !installed, m.size().x, p.size().x);
            assert_eq!(m.job.text, marked, "the text keeps its mark");
            let at = m.rows[0].glyphs.iter().position(|g| super::drawn_as_nothing(g.chr)).expect("the mark is a glyph of the text");
            let mark = &m.rows[0].glyphs[at];
            assert_eq!(m.job.sections[super::inline::glyph_sources(&m)[0][at].section].format.color, Color32::TRANSPARENT, "{marked:?}: the mark draws nothing");
            assert!(mark.advance_width < 0.001, "{marked:?}: the mark takes no room: {}", mark.advance_width);
            assert!(mark.uv_rect.size.max_elem() <= 1.0, "{marked:?}: the mark's glyph is a pixel at most: {:?}", mark.uv_rect.size);
        }
    }
    // A U+FE0F inside a picture is its placeholder's, not cut out on its own.
    let mut f = Frames::new();
    let (handle, source) = stand_in(&f.ctx);
    install(&f.ctx, Some(source));
    let heart = "a \u{2764}\u{FE0F} b"; // glyph-exempt: a heart typed with U+FE0F, drawn as a picture
    let out = f.settle(400.0, |ui| {
        super::label(ui, RichText::new(heart).size(16.0));
    });
    assert_eq!(painted(&out, handle.id()).len(), 1, "the heart is a picture");
    let (pos, galley) = drawn(&out, heart);
    assert_eq!(placeholders(pos, &galley).len(), 1, "one placeholder, the selector inside it");
    assert_eq!(galley.job.sections.len(), 3, "words, the heart with its selector, words");
}

/// WHAT A LABEL COSTS: 50 names with an emoji each drawn as `emoji::label`, laid out and painted the
/// way a frame does it, against the same names through egui's `ui.label` and names with no emoji.
/// Prints the three; the bound is wide (a debug build on a shared machine) and only catches a cost
/// gone out of hand. The member list's own cost is measured on the chat page
/// (`pages/chat/emoji_tests.rs`).
#[test]
fn what_fifty_labels_cost() {
    let faces = ["\u{1F600}", "\u{1F44D}\u{1F3FD}", "\u{1F331}", "\u{1F1F3}\u{1F1FF}", "\u{1F525}"];
    let names: Vec<String> = (0..50).map(|i| format!("Member {i} {}", faces[i % faces.len()])).collect();
    let plain: Vec<String> = (0..50).map(|i| format!("Member {i} plain")).collect();
    let mut f = Frames::new();
    let (_handle, source) = stand_in(&f.ctx);
    install(&f.ctx, Some(source));
    let n = 50;
    let mut ms = [0.0f64; 3];
    for (k, (list, ours)) in [(&names, true), (&names, false), (&plain, true)].into_iter().enumerate() {
        let mut draw = |ui: &mut egui::Ui| {
            for name in list {
                if ours {
                    super::label(ui, name.as_str());
                } else {
                    ui.label(name.as_str());
                }
            }
        };
        f.settle(400.0, &mut draw);
        let started = std::time::Instant::now();
        for _ in 0..n {
            f.run(Vec::new(), 400.0, &mut draw);
        }
        ms[k] = started.elapsed().as_secs_f64() * 1000.0 / n as f64;
    }
    println!("50 labels, ms a frame: {:.3} with emoji drawn as pictures, {:.3} the same names as egui's labels, {:.3} names with no emoji through emoji::label", ms[0], ms[1], ms[2]);
    assert!(ms[0] < 50.0, "50 labels with pictures took {:.3} ms a frame", ms[0]);
}
