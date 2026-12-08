//! Pictures in a text box (2026-12-05, docs/design/emoji.md rung 5): a real egui `TextEdit` drawn
//! headless with the stand-in for the pack (one solid square texture, `tests.rs`), typed into with
//! the events the phone's keyboard bridge sends (`gui::text_input`). Each test but the cost's was seen
//! failing once on purpose; the break and what it said are recorded at the test. Frames carry a clock
//! (`RawInput::time`), so two taps never read as a double tap.

use std::sync::Arc;

use egui::{Color32, Event, Key, Modifiers, Pos2, Rect};

use super::tests::{galleys_of, placeholders, stand_in};
use super::text_box;
use super::{install, EmojiPictures, EmojiSource};

/// Which box: a single-line one, a multi-line one, or either drawn by egui's own layouter.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    OneLine,
    Lines,
    PlainOneLine,
    PlainLines,
}

/// What a drawn box said about itself.
struct Seen {
    galley_pos: Pos2,
    clip: Rect,
    galley: Arc<egui::Galley>,
    /// The cursor's char index and its rectangle on screen, when the box has the focus.
    cursor: Option<(usize, Rect)>,
}

const BOX_ID: &str = "emoji_text_box_test";

/// A box `w` points wide, at the panel's top left, its text in `text`.
struct Harness {
    ctx: egui::Context,
    text: String,
    kind: Kind,
    w: f32,
    time: f64,
    focus: bool,
}

impl Harness {
    fn new(kind: Kind, text: &str, w: f32) -> Harness {
        Harness { ctx: crate::gui::headless::context(), text: text.to_string(), kind, w, time: 0.0, focus: true }
    }

    /// One frame with `events`, the clock a second on from the last frame.
    fn frame(&mut self, events: Vec<Event>) -> (egui::FullOutput, Seen) {
        self.time += 1.0;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0))),
            time: Some(self.time),
            focused: true,
            events,
            ..Default::default()
        };
        let (kind, w, focus) = (self.kind, self.w, self.focus);
        let text = &mut self.text;
        let mut seen = None;
        let out = self.ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                let id = egui::Id::unique(BOX_ID);
                if focus {
                    ui.memory_mut(|m| m.request_focus(id));
                }
                // Named, as the box borrows them past this statement.
                let (mut one, mut many) = (text_box::one_line, text_box::lines);
                let edit = match kind {
                    Kind::OneLine => egui::TextEdit::singleline(text).layouter(&mut one), // hint-exempt: a test's box
                    Kind::Lines => egui::TextEdit::multiline(text).layouter(&mut many), // hint-exempt: a test's box
                    Kind::PlainOneLine => egui::TextEdit::singleline(text), // hint-exempt: a test's box
                    Kind::PlainLines => egui::TextEdit::multiline(text), // hint-exempt: a test's box
                };
                let out = text_box::show(edit.id(id).desired_width(w), ui);
                // The cursor as the frame left it, the one egui paints and keeps (`state`). Since
                // egui 0.34 the output's `cursor_range` is taken before the frame's tap moves the
                // cursor (still so at 0.38), so it reads a tap a frame late; it is kept only as the
                // sign the box has the focus (None without it).
                let cursor = out.cursor_range.and(out.state.cursor.char_range()).map(|r| (r.primary.index.0, out.galley.pos_from_cursor(r.primary).translate(out.galley_pos.to_vec2())));
                seen = Some(Seen { galley_pos: out.galley_pos, clip: out.text_clip_rect, galley: out.galley.clone(), cursor });
            }));
        });
        (out, seen.expect("the box was drawn"))
    }

    /// Two frames (the first settles the layout and the focus), the second's output.
    fn settle(&mut self) -> (egui::FullOutput, Seen) {
        self.frame(Vec::new());
        self.frame(Vec::new())
    }

    /// Press at `pos`: one frame to move there, one to press and let go.
    fn tap(&mut self, pos: Pos2) -> (egui::FullOutput, Seen) {
        self.frame(vec![Event::PointerMoved(pos)]);
        let m = Modifiers::default();
        let out = self.frame(vec![
            Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m },
            Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m },
        ]);
        self.frame(vec![Event::PointerGone]);
        out
    }
}

fn key(key: Key, modifiers: Modifiers) -> [Event; 2] {
    let ev = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
    [ev(true), ev(false)]
}

/// The pictures one frame painted with `texture`, as drawn (unclipped) with the clip each was drawn
/// under, in paint order with the index of their shape.
fn painted(out: &egui::FullOutput, texture: egui::TextureId) -> Vec<(usize, Rect, Rect)> {
    let mut found = Vec::new();
    for (i, c) in out.shapes.iter().enumerate() {
        let mut walk = vec![&c.shape];
        while let Some(s) = walk.pop() {
            match s {
                egui::Shape::Rect(r) if r.fill_texture_id() == texture => found.push((i, r.rect, c.clip_rect)),
                egui::Shape::Mesh(m) if m.texture_id == texture => found.push((i, m.calc_bounds(), c.clip_rect)),
                egui::Shape::Vec(v) => walk.extend(v.iter()),
                _ => {}
            }
        }
    }
    found
}

/// The index of the shape that drew the box's text, and where.
fn text_shape(out: &egui::FullOutput, text: &str) -> (usize, Pos2) {
    for (i, c) in out.shapes.iter().enumerate() {
        if let egui::Shape::Text(t) = &c.shape {
            if t.galley.job.text == text {
                return (i, t.pos);
            }
        }
    }
    panic!("{text:?} was drawn");
}

/// A TEXT BOX DRAWS ITS EMOJI AS THE PICTURE, INSIDE THE BOX, ON ITS PLACEHOLDER: a single-line box
/// holding "hi 😀 there" lays the emoji out as an invisible run the picture's room wide (1.35 em),
/// paints the stand-in over that run centred on the line, clipped to the box, and the box's text is
/// its own (the same characters: what Copy gives).
///
/// Seen red 2026-12-05, each break made on purpose and then taken out: `text_box::paint` returning
/// before it painted (placeholders with nothing over them): "one picture for the one emoji" (left:
/// 0, right: 1). Painting at the box's clip corner on the panel's painter: "painted under the box's
/// clip: [[0.0 0.0] - [800.0 600.0]] within [[12.0 10.0] - [312.0 24.4]]". `plain_job` in the
/// monospace font (not the box's): "the picture is 1.2 em square". The placeholder left as wide as
/// the glyph (`inline::placeholder` not resized): "the placeholder is the picture's room wide:
/// 13.051273 for 16.875".
#[test]
fn a_text_box_draws_its_emoji_as_a_picture_inside_the_box() {
    let mut h = Harness::new(Kind::OneLine, "hi \u{1F600} there", 300.0);
    let (handle, source) = stand_in(&h.ctx);
    install(&h.ctx, Some(source));
    let (out, seen) = h.settle();
    let pics = painted(&out, handle.id());
    assert_eq!(pics.len(), 1, "one picture for the one emoji");
    let (_, pic, clip) = pics[0];
    assert_eq!(seen.galley.job.text, "hi \u{1F600} there", "the box's text is its own");
    let holes = placeholders(seen.galley_pos, &seen.galley);
    assert_eq!(holes.len(), 1, "one placeholder");
    let (row, left, right) = holes[0];
    let em = egui::FontSelection::default().resolve(&h.ctx.global_style()).size;
    assert!((right - left - 1.35 * em).abs() <= 1.5, "the placeholder is the picture's room wide: {} for {}", right - left, 1.35 * em);
    assert!((pic.width() - 1.2 * em).abs() < 0.01, "the picture is 1.2 em square: {pic:?}");
    assert!(pic.left() >= left - 0.5 && pic.right() <= right + 0.5, "the picture {pic:?} sits on its placeholder {left}..{right}");
    let row_rect = seen.galley.rows[row].rect().translate(seen.galley_pos.to_vec2());
    assert!((pic.center().y - row_rect.center().y).abs() < 0.5, "centred on its line: {pic:?} in {row_rect:?}");
    assert!(seen.clip.expand(1.0).contains_rect(pic), "the picture {pic:?} is inside the box {:?}", seen.clip);
    assert!(seen.clip.expand(1.0).contains_rect(clip), "painted under the box's clip: {clip:?} within {:?}", seen.clip);
    // Painted over the text (the text first, then the picture).
    let (text_at, _) = text_shape(&out, &h.text);
    assert!(pics[0].0 > text_at, "the picture is painted after the box's text ({} after {text_at})", pics[0].0);
}

/// THE CURSOR AFTER AN EMOJI IS AT THE SAME INDEX AS IN PLAIN TEXT, AND RIGHT AFTER THE PICTURE:
/// typing "a😀b" as the keyboard bridge types it (`Event::Text`) and stepping back with the arrow keys
/// gives the same cursor indices as egui's own box; the cursor after the emoji stands at the
/// picture's right, the one before it at its left; a tap on the picture's right half puts the
/// cursor after the emoji, on its left half before it (a tap's hit-test reads the same characters).
///
/// Seen red 2026-12-05 with the placeholder's font size left as the text's (a placeholder as wide
/// as the glyph, not the picture): "the cursor after the emoji stands at the picture's right edge:
/// 31 < 31.700848" (the cursor sat inside the picture). And with `text_box::paint` painting
/// nothing: "the emoji is a picture" (left: 0, right: 1).
#[test]
fn the_cursor_after_an_emoji_is_where_plain_text_puts_it_and_right_after_the_picture() {
    let typed = "a\u{1F600}b";
    let mut indices = Vec::new();
    for kind in [Kind::OneLine, Kind::PlainOneLine] {
        let mut h = Harness::new(kind, "", 300.0);
        let (handle, source) = stand_in(&h.ctx);
        install(&h.ctx, Some(source));
        h.settle();
        h.frame(vec![Event::Text(typed.to_string())]);
        let (_, end) = h.frame(Vec::new());
        assert_eq!(h.text, typed, "typed into the {} box", if kind == Kind::OneLine { "picture" } else { "plain" });
        let (out, after) = h.frame(key(Key::ArrowLeft, Modifiers::NONE).to_vec());
        let (_, before) = h.frame(key(Key::ArrowLeft, Modifiers::NONE).to_vec());
        indices.push((end.cursor.map(|c| c.0), after.cursor.map(|c| c.0), before.cursor.map(|c| c.0)));
        if kind == Kind::OneLine {
            let pics = painted(&out, handle.id());
            assert_eq!(pics.len(), 1, "the emoji is a picture");
            let pic = pics[0].1;
            let (_, at_after) = after.cursor.expect("the box has the focus");
            let (_, at_before) = before.cursor.expect("the box has the focus");
            assert!(at_after.center().x >= pic.right() - 0.5, "the cursor after the emoji stands at the picture's right edge: {} < {}", at_after.center().x, pic.right());
            assert!(at_after.center().x <= pic.right() + 0.1 * pic.width(), "and no further than its room: {} for {pic:?}", at_after.center().x);
            assert!(at_before.center().x <= pic.left() + 0.5, "the cursor before the emoji stands at the picture's left: {} > {}", at_before.center().x, pic.left());
            // A tap on the picture's right half, then on its left half.
            let right_half = egui::pos2(pic.right() - 0.2 * pic.width(), pic.center().y);
            let (_, tapped) = h.tap(right_half);
            assert_eq!(tapped.cursor.map(|c| c.0), Some(2), "a tap on the picture's right half puts the cursor after the emoji");
            let left_half = egui::pos2(pic.left() + 0.2 * pic.width(), pic.center().y);
            let (_, tapped) = h.tap(left_half);
            assert_eq!(tapped.cursor.map(|c| c.0), Some(1), "a tap on its left half puts it before the emoji");
        }
    }
    assert_eq!(indices[0], (Some(3), Some(2), Some(1)), "the picture box's cursor indices");
    assert_eq!(indices[0], indices[1], "the same indices as egui's own box");
}

/// A MULTI-LINE BOX WRAPS A PICTURE ONTO THE LINE ITS EMOJI WRAPS ONTO: in a narrow box the emoji
/// falls onto a later line, and its picture is painted there, inside the box, on its placeholder.
///
/// Seen red 2026-12-05 with `text_box::paint` painting nothing: "one picture" (left: 0, right: 1).
/// And with the placeholder left as wide as the glyph: "the picture [[139.7 23.5] - [154.7 38.5]]
/// sits on its placeholder 141..154.05127" (the wrapped line's run narrower than its picture).
#[test]
fn a_multi_line_box_wraps_a_picture_onto_its_line() {
    let words = "words that fill a narrow box before the picture \u{1F44D} and after it";
    let mut h = Harness::new(Kind::Lines, words, 150.0);
    let (handle, source) = stand_in(&h.ctx);
    install(&h.ctx, Some(source));
    let (out, seen) = h.settle();
    let pics = painted(&out, handle.id());
    assert_eq!(pics.len(), 1, "one picture");
    let holes = placeholders(seen.galley_pos, &seen.galley);
    assert_eq!(holes.len(), 1, "one placeholder");
    let (row, left, right) = holes[0];
    assert!(row >= 1, "the emoji wrapped onto a later line (row {row} of {})", seen.galley.rows.len());
    let pic = pics[0].1;
    let row_rect = seen.galley.rows[row].rect().translate(seen.galley_pos.to_vec2());
    assert!(pic.left() >= left - 0.5 && pic.right() <= right + 0.5, "the picture {pic:?} sits on its placeholder {left}..{right}");
    assert!((pic.center().y - row_rect.center().y).abs() < 0.5, "the picture is on the emoji's line: {pic:?} in {row_rect:?}");
    assert!(seen.clip.expand(1.0).contains_rect(pic), "inside the box: {pic:?} in {:?}", seen.clip);
    // The rows are as tall as the text's: a picture grows no line.
    // The font first: `ctx.fonts_mut` holds the context's lock, so `ctx.style()` inside it never returns.
    let font = egui::FontSelection::default().resolve(&h.ctx.global_style());
    let plain_row_h = h.ctx.fonts_mut(|f| f.row_height(&font));
    for r in &seen.galley.rows {
        assert!((r.height() - plain_row_h).abs() < 0.5, "a row {} tall for text {plain_row_h} tall", r.height());
    }
}

/// A SINGLE-LINE BOX SCROLLED SIDEWAYS KEEPS ITS PICTURES WITH THEIR TEXT AND INSIDE THE BOX: with
/// the cursor at the end of a line longer than the box, egui slides the text left; the last emoji's
/// picture moves with it and stays inside the box, and the first emoji's, slid out past the box's
/// left edge, is painted under the box's clip, so none of it shows.
///
/// Seen red 2026-12-05 with `text_box::paint` painting at the box's clip corner instead of the
/// output's `galley_pos` (the sideways scroll left out), on the panel's painter: "the last picture
/// sits on its placeholder: [[676.2 9.5] - [691.2 24.5]] on 155.21875..171.99896". With the pictures
/// painted on the panel's painter before the box drew: "painted under the box's clip". With nothing
/// painted: "both pictures are painted (under the box's clip)" (left: 0, right: 2).
#[test]
fn a_single_line_box_scrolled_sideways_keeps_its_pictures_inside() {
    let words = format!("\u{1F600} {} \u{1F44D}", "word ".repeat(20));
    let mut h = Harness::new(Kind::OneLine, &words, 160.0);
    let (handle, source) = stand_in(&h.ctx);
    install(&h.ctx, Some(source));
    h.settle();
    h.frame(key(Key::End, Modifiers::NONE).to_vec());
    let (out, seen) = h.frame(Vec::new());
    assert!(seen.galley.size().x > 2.0 * seen.clip.width(), "the line is longer than the box");
    assert!(seen.galley_pos.x < seen.clip.left() - 50.0, "the text slid left with the cursor at its end ({} vs {})", seen.galley_pos.x, seen.clip.left());
    let pics = painted(&out, handle.id());
    assert_eq!(pics.len(), 2, "both pictures are painted (under the box's clip)");
    let holes = placeholders(seen.galley_pos, &seen.galley);
    let (first, last) = (pics.iter().min_by(|a, b| a.1.left().total_cmp(&b.1.left())).unwrap(), pics.iter().max_by(|a, b| a.1.left().total_cmp(&b.1.left())).unwrap());
    let (_, l, r) = holes[1];
    assert!(last.1.left() >= l - 0.5 && last.1.right() <= r + 0.5, "the last picture sits on its placeholder: {:?} on {l}..{r}", last.1);
    assert!(seen.clip.expand(1.0).contains_rect(last.1), "the last picture is inside the box: {:?} in {:?}", last.1, seen.clip);
    assert!(!first.2.intersects(first.1), "the first picture is clipped away: {:?} under the clip {:?}", first.1, first.2);
    for (_, _, clip) in &pics {
        assert!(seen.clip.expand(1.0).contains_rect(*clip), "painted under the box's clip: {clip:?}");
    }
}

/// A SELECTION OVER A PICTURE IS HIGHLIGHTED BENEATH IT, AND THE KEYBOARD'S PREEDIT SHOWS ITS EMOJI
/// AS THE PICTURE: Select all draws the selection's colour across the placeholder's whole run (egui
/// paints it into the text's own shape), the picture is painted after it (so the highlight shows
/// round the picture and through its clear parts); an emoji the keyboard is still composing
/// (`ImeEvent::Preedit`, which egui inserts and selects) is a picture too, and committing it leaves
/// the cursor after it.
///
/// Seen red 2026-12-05 with `text_box::show` painting the pictures into a shape added BEFORE the box
/// drew (the pictures under the text and its highlight): "the picture is painted after the highlight
/// (1 after 3)". With nothing painted: "one picture" (left: 0, right: 1). With the placeholder left
/// as wide as the glyph: "the picture [[23.7 9.5] - [38.7 24.5]] sits on its run".
#[test]
fn a_selection_is_highlighted_beneath_a_picture_and_a_preedit_emoji_is_a_picture() {
    let words = "hi \u{1F600} there";
    let mut h = Harness::new(Kind::OneLine, words, 300.0);
    let (handle, source) = stand_in(&h.ctx);
    install(&h.ctx, Some(source));
    h.settle();
    h.frame(key(Key::A, Modifiers::COMMAND).to_vec());
    let (out, seen) = h.frame(Vec::new());
    let pics = painted(&out, handle.id());
    assert_eq!(pics.len(), 1, "one picture");
    let (pic_at, pic, _) = pics[0];
    let (text_at, pos) = text_shape(&out, words);
    let selection = h.ctx.global_style().visuals.selection.bg_fill;
    let (mut l, mut r) = (f32::INFINITY, f32::NEG_INFINITY);
    let galley = galleys_of(&out).into_iter().find(|(_, g)| g.job.text == words).expect("the box's text").1;
    for row in &galley.rows {
        for v in row.visuals.mesh.vertices.iter().filter(|v| v.color == selection) {
            l = l.min(pos.x + v.pos.x);
            r = r.max(pos.x + v.pos.x);
        }
    }
    let (_, hl, hr) = placeholders(seen.galley_pos, &seen.galley)[0];
    assert!(l <= hl + 0.5 && r >= hr - 0.5, "the selection's colour spans the placeholder: {l}..{r} over {hl}..{hr}");
    assert!(pic_at > text_at, "the picture is painted after the highlight ({pic_at} after {text_at})");
    assert!(pic.left() >= hl - 0.5 && pic.right() <= hr + 0.5, "the picture {pic:?} sits on its run");

    // The keyboard composing an emoji: egui puts the preedit in the box, selected.
    let mut h = Harness::new(Kind::OneLine, "", 300.0);
    let (handle, source) = stand_in(&h.ctx);
    install(&h.ctx, Some(source));
    h.settle();
    h.frame(vec![Event::Ime(egui::ImeEvent::Preedit { text: "\u{1F44D}".into(), active_range_chars: None })]);
    let (out, _) = h.frame(Vec::new());
    assert_eq!(h.text, "\u{1F44D}", "the preedit is in the box");
    assert_eq!(painted(&out, handle.id()).len(), 1, "the emoji being composed is a picture");
    h.frame(vec![Event::Ime(egui::ImeEvent::Commit("\u{1F44D}".into()))]);
    let (out, seen) = h.frame(Vec::new());
    assert_eq!(h.text, "\u{1F44D}", "committed once");
    assert_eq!(seen.cursor.map(|c| c.0), Some(1), "the cursor after the committed emoji");
    let pic = painted(&out, handle.id())[0].1;
    assert!(seen.cursor.unwrap().1.center().x >= pic.right() - 0.5, "and after its picture");
}

/// A VARIATION SELECTOR IN A BOX TAKES NO ROOM AND DRAWS NOTHING, AND THE CURSOR COUNTS IT: typing
/// "a", U+FE0E, "b" (as a keyboard sends a character with its text look asked for) leaves exactly
/// those three characters in the box, the cursor after "b" at index 3 and where it stands after "ab"
/// typed alone; the selector's glyph is no wider than nothing and draws nothing; stepping back, the
/// cursor at index 2 and at index 1 both stand right after "a". With nothing installed (Android
/// without the pack) and with the pictures.
///
/// Seen red 2026-12-05 with `inline::drawn_as_nothing` answering false for every character (the
/// selector laid out as before, egui's replacement box): "the cursor after b stands where it does
/// after \"ab\" (nothing installed: true): 38.28125 for 25.28125".
#[test]
fn a_selector_in_a_box_draws_nothing_and_the_cursor_counts_it() {
    for installed in [false, true] {
        let mut plain = Harness::new(Kind::OneLine, "", 300.0);
        let mut h = Harness::new(Kind::OneLine, "", 300.0);
        let _keep = installed.then(|| {
            let (handle, source) = stand_in(&h.ctx);
            install(&h.ctx, Some(source));
            handle
        });
        let what = format!("(nothing installed: {})", !installed);
        plain.settle();
        plain.frame(vec![Event::Text("ab".into())]);
        let (_, after_ab) = plain.frame(Vec::new());
        let (_, after_a) = plain.frame(key(Key::ArrowLeft, Modifiers::NONE).to_vec());
        let (end_x, a_x) = (after_ab.cursor.expect("focused").1.center().x, after_a.cursor.expect("focused").1.center().x);

        h.settle();
        h.frame(vec![Event::Text("a\u{FE0E}b".into())]);
        let (_, end) = h.frame(Vec::new());
        assert_eq!(h.text, "a\u{FE0E}b", "the box keeps the selector {what}");
        let (index, at) = end.cursor.expect("the box has the focus");
        assert_eq!(index, 3, "the cursor after b is at index 3 {what}");
        assert!((at.center().x - end_x).abs() < 0.01, "the cursor after b stands where it does after \"ab\" {what}: {} for {end_x}", at.center().x);
        let mark = end.galley.rows[0].glyphs[1];
        assert_eq!(mark.chr, '\u{FE0E}', "the selector is the box's second glyph");
        assert!(mark.advance_width < 0.001, "the selector takes no room {what}: {}", mark.advance_width);
        assert_eq!(end.galley.job.sections[super::inline::glyph_sources(&end.galley)[0][1].section].format.color, Color32::TRANSPARENT, "the selector draws nothing {what}");
        assert!(mark.uv_rect.size.max_elem() <= 1.0, "the selector's glyph is a pixel at most {what}: {:?}", mark.uv_rect.size);
        for want in [2, 1] {
            let (_, back) = h.frame(key(Key::ArrowLeft, Modifiers::NONE).to_vec());
            let (index, at) = back.cursor.expect("the box has the focus");
            assert_eq!(index, want, "stepping back {what}");
            assert!((at.center().x - a_x).abs() < 0.01, "the cursor at index {want} stands right after \"a\" {what}: {} for {a_x}", at.center().x);
        }
    }
}

/// Rung 2 before it can draw anything: no picture for any emoji.
struct NoPictures;
impl EmojiPictures for NoPictures {
    fn picture(&self, _set: &str, _file: &str, _px: u32, _outline: super::outline::Outline) -> Option<egui::TextureId> {
        None
    }
}

/// WITHOUT A PICTURE NOTHING CHANGES: with nothing installed, and with a source that has no picture
/// for any emoji, a box given the picture layouter draws exactly the text egui's own box draws (the
/// same job: one section, the font's glyph, no placeholder), single-line and multi-line, and paints
/// no picture.
///
/// Seen red 2026-12-05 with `plain_job` laying out in the style's monospace font (a box that looks
/// different from egui's own even with nothing to draw): "the same job as egui's own box
/// (installed: false)", the job's font `FontId { size: 12.0, family: Monospace }` where egui's box
/// has `FontId { size: 12.5, family: Proportional }`.
#[test]
fn without_a_picture_a_box_draws_what_egui_draws() {
    let words = "hi \u{1F600} there \u{2764}";
    for (kind, plain) in [(Kind::OneLine, Kind::PlainOneLine), (Kind::Lines, Kind::PlainLines)] {
        let mut theirs = Harness::new(plain, words, 300.0);
        let (_, want) = theirs.settle();
        for installed in [false, true] {
            let mut h = Harness::new(kind, words, 300.0);
            if installed {
                install(&h.ctx, Some(Arc::new(EmojiSource { index: super::tests::shipped(), pictures: Box::new(NoPictures), pack: None })));
            }
            let (out, seen) = h.settle();
            assert_eq!(*seen.galley.job, *want.galley.job, "the same job as egui's own box (installed: {installed})");
            assert_eq!(placeholders(seen.galley_pos, &seen.galley).len(), 0, "no placeholder");
            assert!(crate::gui::pages::chat::inline_video::tests::pictures_of(&out).is_empty(), "no picture painted");
        }
    }
}

/// WHAT THE LAYOUTER COSTS: a composer-sized box holding 20 emoji among words, laid out the way a
/// frame lays it out (`text_box::lines`, the matcher, a kept picture for each, egui's galley cache),
/// against egui's own layout of the same text. Prints both; the bound is wide (a debug build on a
/// shared machine) and only catches a cost gone out of hand.
#[test]
fn what_the_layouter_costs_for_twenty_emoji() {
    let ctx = crate::gui::headless::context();
    let (_handle, source) = stand_in(&ctx);
    let faces = ["\u{1F600}", "\u{1F44D}\u{1F3FD}", "\u{2764}\u{FE0F}", "\u{1F331}", "\u{1F1F3}\u{1F1FF}"]; // glyph-exempt: emoji typed with U+FE0F, as a keyboard types them; laid out as placeholders
    let text: String = (0..20).map(|i| format!("word {i} {} ", faces[i % faces.len()])).collect();
    // The shipped pack's own pictures (resvg; each drawn once by the first layout, then kept).
    let pack_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets").join("emoji");
    let pack = Arc::new(super::pack::pack_source(&ctx, &pack_dir).expect("the shipped pack"));
    // [stand-in, shipped pack, nothing installed, egui's own layout], ms a layout.
    let mut costs = [0.0f64; 4];
    let n = 200;
    for (round, src) in [(0, Some(source)), (1, Some(pack)), (2, None)] {
        install(&ctx, src);
        let _ = ctx.run_pass(egui::RawInput::default(), |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                let _ = text_box::lines(ui, &text, 400.0); // the first layout fills egui's cache (and draws the pack's pictures)
                let started = std::time::Instant::now();
                for _ in 0..n {
                    let _ = text_box::lines(ui, &text, 400.0);
                }
                costs[round] = started.elapsed().as_secs_f64() * 1000.0 / n as f64;
                if round == 2 {
                    let job = egui::text::LayoutJob::simple(text.clone(), egui::FontSelection::default().resolve(ui.style()), Color32::WHITE, 400.0);
                    let started = std::time::Instant::now();
                    for _ in 0..n {
                        let _ = ui.fonts_mut(|f| f.layout_job(job.clone()));
                    }
                    costs[3] = started.elapsed().as_secs_f64() * 1000.0 / n as f64;
                }
            }));
        });
    }
    println!(
        "emoji text box, 20 emoji in {} chars, ms a layout: {:.4} with the stand-in's pictures, {:.4} with the shipped pack's (kept), {:.4} through the same layouter with none installed, {:.4} egui's own layout",
        text.chars().count(),
        costs[0],
        costs[1],
        costs[2],
        costs[3]
    );
    assert!(costs[1] < 5.0, "a layout with 20 of the pack's pictures took {:.3} ms", costs[1]);
}

/// MIXED LEFT-TO-RIGHT AND RIGHT-TO-LEFT TEXT NEVER CRASHES A BOX'S CARET (2026-12-06, the egui
/// 0.31 to 0.38 upgrade). egui 0.35 shapes whole runs with harfrust, which hands a right-to-left run
/// back in visual order, and epaint up to 0.38 then padded such a run to `2n - 1` glyphs for `n`
/// characters, so the box's caret could stand past the end of its text: with overflow checks (our
/// dev and test builds) End then Ctrl+Left in a box holding "Aurora بب" panicked (egui issue #8576,
/// fix PR #8698; docs/reference/research/2026-12-06-all-scripts/ section 5). A person typing Arabic
/// or Hebrew into the chat composer would have crashed a dev build. Every kind of box (our picture
/// layouters and egui's own), with the app's own fonts: one glyph per character, Ctrl+Left from the
/// end moves back inside the text, and Ctrl+Backspace takes a word off the end and leaves the first.
#[test]
fn mixed_direction_text_moves_the_caret_without_a_crash() {
    for kind in [Kind::OneLine, Kind::Lines, Kind::PlainOneLine, Kind::PlainLines] {
        for text in ["Aurora بب", "שלום 42 עולם", "a אבג b"] {
            let mut h = Harness::new(kind, text, 400.0);
            crate::gui::fonts::install_font_fallbacks(&h.ctx);
            let chars = text.chars().count();
            let (_, seen) = h.settle();
            assert_eq!(seen.galley.rows.iter().map(|r| r.glyphs.len()).sum::<usize>(), chars, "{text:?}: one glyph per character");
            h.frame(key(Key::End, Modifiers::NONE).to_vec());
            let word = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
            let (_, seen) = h.frame(key(Key::ArrowLeft, word).to_vec());
            let (at, _) = seen.cursor.expect("the box has the focus");
            assert!(at < chars, "{text:?}: Ctrl+Left from the end moved back a word (the caret is at {at} of {chars})");
            h.frame(key(Key::End, Modifiers::NONE).to_vec());
            h.frame(key(Key::Backspace, word).to_vec());
            let first = text.split(' ').next().unwrap();
            assert!(h.text.len() < text.len() && text.starts_with(h.text.as_str()), "{text:?}: Ctrl+Backspace took the end off, leaving {:?}", h.text);
            assert!(h.text.starts_with(first), "{text:?}: Ctrl+Backspace took one word, leaving {:?}", h.text);
        }
    }
}

/// THE CARET STANDS WHERE THE LETTERS ARE IN A RIGHT-TO-LEFT WORD INSIDE LEFT-TO-RIGHT TEXT
/// (2026-12-07, the bidi patch in vendor/epaint, egui PR #8577). In "ab אבג cd" the Hebrew word is
/// drawn right to left (gimel leftmost, alef rightmost) between the two Latin words, and a caret
/// between two Hebrew letters is drawn on the edge they share: after alef (index 4) is alef's left
/// edge, after bet (index 5) is bet's left edge. A tap on the right half of bet puts the caret
/// before bet (4), on its left half after it (5). Every kind of box, with the app's own fonts.
///
/// Not run against egui 0.38 as released; its sibling for whole lines,
/// `gui::fonts::tests::right_to_left_lines_read_from_the_right`, was: red there, green with the patch.
#[test]
fn a_caret_in_a_right_to_left_word_stands_between_its_letters() {
    let text = "ab \u{05D0}\u{05D1}\u{05D2} cd";
    for kind in [Kind::OneLine, Kind::Lines, Kind::PlainOneLine, Kind::PlainLines] {
        let mut h = Harness::new(kind, text, 400.0);
        crate::gui::fonts::install_font_fallbacks(&h.ctx);
        let (_, seen) = h.settle();
        assert_eq!(seen.galley.rows.len(), 1, "one row");
        let row = &seen.galley.rows[0];
        // Each glyph's box on screen.
        let rect_of = |c: char| {
            let g = row.glyphs.iter().find(|g| g.chr == c).unwrap_or_else(|| panic!("no glyph for {c:?}"));
            g.logical_rect().translate(row.pos.to_vec2() + seen.galley_pos.to_vec2())
        };
        let (space, alef, bet, gimel, c) = (rect_of(' '), rect_of('\u{05D0}'), rect_of('\u{05D1}'), rect_of('\u{05D2}'), rect_of('c'));
        assert!(space.left() < gimel.left() && gimel.left() < bet.left() && bet.left() < alef.left() && alef.left() < c.left(), "the Hebrew word reads right to left between the Latin words: space {space:?}, gimel {gimel:?}, bet {bet:?}, alef {alef:?}, c {c:?}");
        let caret_x = |index: usize| seen.galley.pos_from_cursor(egui::text::CCursor::new(index)).left() + seen.galley_pos.x;
        assert!((caret_x(4) - alef.left()).abs() < 1.0, "after alef the caret stands on alef's left edge ({} against {})", caret_x(4), alef.left());
        assert!((caret_x(5) - bet.left()).abs() < 1.0, "after bet the caret stands on bet's left edge ({} against {})", caret_x(5), bet.left());
        let y = bet.center().y;
        let (_, seen) = h.tap(egui::pos2(bet.left() + bet.width() * 0.8, y));
        assert_eq!(seen.cursor.map(|(at, _)| at), Some(4), "a tap on bet's right half puts the caret before bet");
        let (_, seen) = h.tap(egui::pos2(bet.left() + bet.width() * 0.2, y));
        assert_eq!(seen.cursor.map(|(at, _)| at), Some(5), "a tap on bet's left half puts the caret after bet");
    }
}
