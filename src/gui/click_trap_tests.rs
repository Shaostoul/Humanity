//! NO WORDS ON A CLICKABLE THING TAKE ITS CLICK (2026-12-18). The operator found the desktop Donate
//! page's questions would not open (fixed in v0.1591.0) and asked: "Let's check other buttons for a
//! similar issue on all other pages." The trap: a row, card or area made clickable (a container's
//! `response.interact(Sense::click())`, or `ui.interact(rect, ..)` with its words drawn on it) whose
//! words are ordinary labels. Labels are selectable by default (`selectable_labels`), and a selectable
//! label senses a click and a drag, for a text selection. Since egui 0.29 a container registers
//! itself when it is created and `interact` updates that entry in place, so its words sit on top of
//! it: a press on the words goes to the words and the row never sees it. `widgets::section_disclosure`
//! met the same trap on 2026-09-16.
//!
//! The sweep draws every scene of the phone sweep (every page the menu offers and the states a tester
//! meets: phone_path_tests.rs `scenes`) at a desktop's size, each from the snapshots' demo state (the
//! app's data loaded, so the recipe rows, item cards and questions are there). It looks at everything
//! that lies inside a larger clickable thing of the same layer, and asks egui which widget a press at
//! its centre would go to (`viewport.hits.click`, egui's own answer from the pass's widgets):
//!
//! - a selectable label (words): a fault when the press would go to the words, not the clickable
//!   thing they lie on (the Donate trap);
//! - a control of its own (a button, a box, a link): a fault when the press would go to another widget
//!   of its layer, the thing it lies in covering it (the same trap the other way round: a button in a
//!   clickable card that is drawn over it can never be pressed). A window over the page taking it is
//!   no fault: that is what a window is for.
//!
//! Each suspect is then pressed for real, on a fresh copy of the scene, and is a fault only when the
//! click went where the hit test said (`interact_widgets.clicked`).
//!
//! The fix for words: `ui.style_mut().interaction.selectable_labels = false` inside the clickable part,
//! or in the shared widget it uses; for words over a clickable thing they are not part of, make them
//! part of the control they belong to (a switch's words flip it, `widgets::toggle`). For a covered
//! control: make the clickable thing under it, not over it.
//!
//! Seen red 2026-12-18 with the Donate, Notes and switch fixes taken out for the run: 17 faults, the
//! Donate page's five questions (their words and their arrows: "the words \"Where does my money go?\"
//! (209 x 22) take the click meant for the clickable 225 x 22 at (13, 1349) they lie on"), the Notes
//! list's two notes (the title, date and first line of each) and the Maps page's "Open where I left
//! it". Everything else it pressed, 995 presses on 81 scenes, reached what it belongs to: the rows
//! and cards of Crafting, Inventory, How-to, Quests (`widgets::card_clickable`), Market, Roadmap, the
//! Humanity page and Settings are a `Frame`'s response, which egui registers after the words in it.

use super::phone_path_tests::{headless_as, scene_state_from, scenes, texts, PhoneHere, Scene};
use crate::gui::theme::Theme;
use crate::gui::GuiState;

/// A desktop window, in points: tall, so a long page is on the screen whole (the Donate page's
/// questions sit far below a usual window's bottom, and a press is only checked where it can land).
const SCREEN: egui::Vec2 = egui::vec2(1600.0, 4000.0);

/// Frames drawn before the widgets are read: enough for the pages that lay out over a few frames.
const SETTLE: usize = 8;

/// One headless frame of `scene` at a desktop's size, `later` seconds after the last, with `events`.
fn frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, scene: &Scene, later: f64, events: Vec<egui::Event>) -> egui::FullOutput {
    let time = Some(ctx.input(|i| i.time) + later);
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), time, events, ..Default::default() };
    ctx.run_pass(input, |ctx| (scene.draw)(ctx, theme, state))
}

/// `scene` drawn from the demo state until it settles: its context, theme, state and last frame.
fn settled(scene: &Scene) -> (egui::Context, Theme, GuiState, egui::FullOutput) {
    let (ctx, mut theme) = headless_as(false);
    let mut state = scene_state_from(crate::gui::ui_snapshots::demo_state(), scene);
    let mut out = None;
    for _ in 0..SETTLE {
        out = Some(frame(&ctx, &mut theme, &mut state, scene, 1.0 / 60.0, Vec::new()));
    }
    (ctx, theme, state, out.expect("frames ran"))
}

/// One widget of the last pass: its layer, id, where it takes the pointer (in its layer's own
/// coordinates), what it senses, and whether it is whole on the screen (`whole`: not cut by the
/// edge of the screen or of the scroll area it is in).
#[derive(Clone)]
struct Widget {
    layer: egui::LayerId,
    id: egui::Id,
    rect: egui::Rect,
    sense: egui::Sense,
    whole: bool,
}

fn widgets(ctx: &egui::Context) -> Vec<Widget> {
    let mut out = Vec::new();
    ctx.viewport(|v| {
        for (layer, rects) in v.prev_pass.widgets.layers() {
            for w in rects {
                if w.enabled && w.interact_rect.is_positive() {
                    // egui's `interact_rect` is the widget's `rect` cut to its clip rectangle.
                    let whole = w.interact_rect.expand(0.5).contains_rect(w.rect);
                    out.push(Widget { layer: *layer, id: w.id, rect: w.interact_rect, sense: w.sense, whole });
                }
            }
        }
    });
    out
}

/// A selectable label: it senses a click and a drag (for a selection, at a desktop's size) but takes no
/// keyboard focus (egui's `Label::layout_in_ui` takes FOCUSABLE out of its selection sense). A button,
/// a checkbox or a row made clickable is focusable.
fn is_label(sense: egui::Sense) -> bool {
    sense.senses_click() && sense.senses_drag() && !sense.is_focusable()
}

fn is_clickable(sense: egui::Sense) -> bool {
    sense.senses_click() && sense.is_focusable()
}

/// Something lying wholly inside a larger clickable thing (`under`, the smallest such), and its
/// centre on the screen. `words`: a selectable label, whose press belongs to the clickable thing it
/// lies on; otherwise a control of its own (a button, a box, a scroll bar), whose press belongs to it.
struct Suspect {
    this: Widget,
    under: Widget,
    at: egui::Pos2,
    words: bool,
}

/// A scroll bar senses what a selectable label senses: it is told apart by its shape, a strip no
/// wider than a bar and long (the phone sweep's rule, phone_path_tests.rs `layout_faults`).
fn is_scroll_bar(ctx: &egui::Context, rect: egui::Rect) -> bool {
    let bar = ctx.global_style().spacing.scroll.bar_width + 1.0;
    rect.width().min(rect.height()) <= bar && rect.width().max(rect.height()) >= 4.0 * bar
}

/// Only what is whole on the screen is pressed at: a thing cut by the screen's bottom edge or by its
/// scroll area's shows a sliver, whose centre is no place a person presses, and egui's hit test there
/// weighs the sliver against the clickable thing's own (2026-12-18: the chat footer's line gone from
/// the bottom of every page, the window's edge cut through a Crafting card at 4,000 points down, and
/// its "Craft Hammock", 5 points of it showing, counted as covered by the card's 8).
fn suspects(ctx: &egui::Context, all: &[Widget]) -> Vec<Suspect> {
    let mut out = Vec::new();
    for this in all.iter().filter(|w| w.sense.senses_click() && w.whole) {
        let centre = this.rect.center();
        let words = is_label(this.sense) && !is_scroll_bar(ctx, this.rect);
        // The smallest clickable thing it lies inside: a row inside a card is the row.
        let under = all
            .iter()
            .filter(|w| w.layer == this.layer && w.id != this.id && is_clickable(w.sense) && w.rect.expand(1.0).contains_rect(this.rect) && w.rect.area() > this.rect.area())
            .min_by(|a, b| a.rect.area().total_cmp(&b.rect.area()));
        if let Some(under) = under {
            let at = ctx.layer_transform_to_global(this.layer).map_or(centre, |t| t * centre);
            out.push(Suspect { this: this.clone(), under: under.clone(), at, words });
        }
    }
    out
}

/// Which widget a press at `at` would go to: egui's own hit test, run at the start of the frame the
/// pointer moves there, from the widgets of the frame before, which is drawn with no pointer so no
/// hover from the last question is left. Nothing is pressed.
fn would_take(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, scene: &Scene, at: egui::Pos2) -> Option<egui::Id> {
    frame(ctx, theme, state, scene, 1.0 / 60.0, vec![egui::Event::PointerGone]);
    frame(ctx, theme, state, scene, 1.0 / 60.0, vec![egui::Event::PointerMoved(at)]);
    ctx.viewport(|v| v.hits.click.map(|w| w.id))
}

/// Press and let go at `at` on a fresh copy of `scene`, as a person clicks (the Donate page's own
/// click test, donate.rs `clicking_a_question_opens_and_closes_its_answer`): which widget got the click.
fn pressed(scene: &Scene, at: egui::Pos2) -> Option<egui::Id> {
    let (ctx, mut theme, mut state, _) = settled(scene);
    let m = egui::Modifiers::default();
    frame(&ctx, &mut theme, &mut state, scene, 1.0, vec![egui::Event::PointerMoved(at)]);
    frame(&ctx, &mut theme, &mut state, scene, 0.0, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(&ctx, &mut theme, &mut state, scene, 0.0, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    ctx.viewport(|v| v.interact_widgets.clicked)
}

/// The words drawn at `at`, for the fault's line, or the nearest words and how far they are.
fn words_at(words: &[(String, egui::Rect, egui::Rect)], at: egui::Pos2) -> String {
    if let Some((w, _, _)) = words.iter().find(|(_, r, _)| r.contains(at)) {
        return w.clone();
    }
    words
        .iter()
        .map(|(w, r, _)| (w, r.distance_to_pos(at)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or_else(|| "(no words)".to_string(), |(w, d)| format!("(none here; nearest {d:.0} points away: \"{w}\")"))
}

/// What took a press, for a fault's line: its size and place, and the words in it.
fn which(all: &[Widget], words: &[(String, egui::Rect, egui::Rect)], id: egui::Id) -> String {
    match all.iter().find(|w| w.id == id) {
        Some(w) => format!("a {:.0} x {:.0} thing at ({:.0}, {:.0}), \"{}\"", w.rect.width(), w.rect.height(), w.rect.min.x, w.rect.min.y, words_at(words, w.rect.center())),
        None => "a widget of another layer".to_string(),
    }
}

/// The faults of one scene: each press that went to something other than where it belongs.
fn scene_faults(scene: &Scene, checked: &mut usize) -> Vec<String> {
    let (ctx, mut theme, mut state, out) = settled(scene);
    let words = texts(&out);
    let all = widgets(&ctx);
    let mut faults = Vec::new();
    // CLICK_TRAP_LIST=1 prints everything checked and where a press there goes (a dev aid).
    let list = std::env::var_os("CLICK_TRAP_LIST").is_some();
    for s in suspects(&ctx, &all) {
        *checked += 1;
        let taker = would_take(&ctx, &mut theme, &mut state, scene, s.at);
        let what = if s.words { "words" } else { "control" };
        if list {
            let verdict = if taker == Some(s.this.id) { "itself" } else if taker == Some(s.under.id) { "the clickable thing" } else { "another widget" };
            eprintln!("  {}: {what} \"{}\" ({:.0} x {:.0}) in a clickable {:.0} x {:.0}: a press goes to {verdict}", scene.name, words_at(&words, s.at), s.this.rect.width(), s.this.rect.height(), s.under.rect.width(), s.under.rect.height());
        }
        // Words: a fault when the press would go to the words themselves. A control: a fault when it
        // would go to another widget of the same layer (a window over the page takes it on purpose).
        let Some(taker) = taker else { continue };
        let same_layer = all.iter().any(|w| w.id == taker && w.layer == s.this.layer);
        let fault = if s.words { taker == s.this.id } else { taker != s.this.id && same_layer };
        if !fault {
            continue;
        }
        let got = pressed(scene, s.at);
        if got == Some(taker) {
            let r = s.under.rect;
            let (t, u) = (s.this.rect, s.under.rect);
            faults.push(if s.words {
                format!(
                    "{}: the words \"{}\" ({:.0} x {:.0}) take the click meant for the clickable {:.0} x {:.0} at ({:.0}, {:.0}) they lie on",
                    scene.name, words_at(&words, s.at), t.width(), t.height(), u.width(), u.height(), r.min.x, r.min.y,
                )
            } else {
                format!(
                    "{}: the control \"{}\" ({:.0} x {:.0}) in the clickable {:.0} x {:.0} at ({:.0}, {:.0}) cannot be pressed: {} takes the click",
                    scene.name, words_at(&words, s.at), t.width(), t.height(), u.width(), u.height(), r.min.x, r.min.y, which(&all, &words, taker),
                )
            });
        } else {
            eprintln!("{}: the hit test gave {taker:?} at {:?}, a real click went to {got:?}", scene.name, s.at);
        }
    }
    faults
}

#[test]
fn no_words_on_a_clickable_thing_take_its_click() {
    let _here = PhoneHere;
    let mut faults = Vec::new();
    let mut checked = 0;
    let mut scenes_drawn = 0;
    for scene in scenes() {
        scenes_drawn += 1;
        faults.extend(scene_faults(&scene, &mut checked));
    }
    eprintln!("click traps: {scenes_drawn} scenes, {checked} things inside clickable things pressed at, {} faults", faults.len());
    assert!(checked > 100, "only {checked} things inside clickable things were found to check: is the sweep drawing its pages?");
    faults.sort();
    faults.dedup();
    assert!(faults.is_empty(), "presses that do not reach what was pressed ({}):\n  {}", faults.len(), faults.join("\n  "));
}
