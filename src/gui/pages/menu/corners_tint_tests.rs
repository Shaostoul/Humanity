// Child of corners_tests.rs (#[path]): a hint of the four corners is in its button's own colours
// (docs/design/navigation-redesign.md 13.34, 2026-12-24, the operator: "Color code the tooltips to its
// button."), under the pointer and with Tab held.

use super::*;
use crate::gui::widgets::hint::{all, LINE_ID};
use crate::gui::widgets::painted_card;
use humanity_core::i18n::t;

/// The colour painted last over `at`, of filled rectangles and shapes with straight sides: what a person sees
/// there, behind words and pictures.
fn ground_at(all: &[Shape], at: Pos2) -> Option<Color32> {
    let inside = |points: &[Pos2]| {
        let side = |k: usize| {
            let (a, b) = (points[k], points[(k + 1) % points.len()]);
            (b.x - a.x) * (at.y - a.y) - (b.y - a.y) * (at.x - a.x)
        };
        (0..points.len()).all(|k| side(k) >= 0.0) || (0..points.len()).all(|k| side(k) <= 0.0)
    };
    all.iter()
        .filter_map(|s| match s {
            Shape::Rect(r) if r.rect.contains(at) => Some(r.fill),
            Shape::Path(p) if p.closed && p.points.len() > 2 && inside(&p.points) => Some(p.fill),
            _ => None,
        })
        .filter(|c| c.a() == 255)
        .last()
}

/// The ground of the control `name` drawn at `r`: clear of its picture and its word, and of a corner's triangle,
/// which narrows away from the window's edge.
fn button_ground(all: &[Shape], name: &str, r: Rect) -> Color32 {
    let y = if matches!(name, "life" | "system") { r.bottom() - 5.0 } else { r.top() + 5.0 };
    ground_at(all, Pos2::new(r.center().x, y)).unwrap_or_else(|| panic!("{name}: something is drawn at {r:?}"))
}

/// The words written on `card`, where, and in which ink: those painted after the card itself, not the page's that
/// it covers.
fn inks(all: &[Shape], card: Rect) -> Vec<(String, Rect, Color32)> {
    let fills = |r: Rect| card.expand(0.5).contains_rect(r) && r.width() > card.width() - 4.0 && r.height() > card.height() - 4.0;
    let from = all.iter().rposition(|s| matches!(s, Shape::Rect(r) if r.fill.a() == 255 && fills(r.rect))).unwrap_or_else(|| panic!("a card is painted at {card:?}"));
    all[from..]
        .iter()
        .filter_map(|s| match s {
            Shape::Text(t) if card.contains(t.visual_bounding_rect().center()) => Some((t.galley.text().to_string(), t.visual_bounding_rect(), t.galley.job.sections[0].format.color)),
            _ => None,
        })
        .collect()
}

/// Each word in `card` reads on what is drawn behind it, at 4.5 to 1 or more.
fn all_read(who: &str, all: &[Shape], card: Rect) {
    let words = inks(all, card);
    assert!(!words.is_empty(), "{who}: it says something");
    for (words, at, ink) in words {
        let behind = ground_at(all, at.center()).expect("a card behind the words");
        let reads = Theme::contrast(ink, behind);
        assert!(reads >= 4.49, "{who}: \"{words}\" is {reads:.2} to 1 on {behind:?}");
    }
}

/// UNDER THE POINTER the line of every control of the corners stands on the colour the button has at that
/// moment, so an icon's goes on from it: red from Life's, gray from System's, green from Play's, blue from
/// Society's, each band's in its own step of the fade, the yellows' in theirs; and it reads.
#[test]
fn each_hint_is_the_colour_of_its_button() {
    let _pin = Pinned::at(PINNED);
    let (ctx, mut theme, _p) = app();
    let mut state = on_notes_from_apps();
    settle(&ctx, &mut theme, &mut state);
    let rects = bar_rects(&ctx, &theme);
    let mut seen = Vec::new();
    for (name, r) in &rects {
        let mut out = None;
        for _ in 0..3 {
            out = Some(frame(&ctx, &mut theme, &mut state, vec![egui::Event::PointerMoved(r.center())]));
        }
        let all = shapes(&out.expect("a frame"));
        let line = painted_card::rect(&ctx, Id::unique(LINE_ID)).unwrap_or_else(|| panic!("{name}: its line is drawn"));
        let (button, hint) = (button_ground(&all, name, *r), ground_at(&all, line.center()).expect("the line's card"));
        assert_eq!(hint, button, "{name}: its hint is the colour of its button");
        all_read(name, &all, line);
        seen.push(button);
    }
    // The check can tell them apart: the four realms, the fade and the yellows.
    seen.sort_by_key(|c| c.to_array());
    seen.dedup();
    assert!(seen.len() >= 12, "the buttons are of many colours: {seen:?}");
}

/// WITH TAB HELD each icon's line stands on its button's colour, and each row of a corner's list on its own
/// control's, so a list fades from the clock to the last tab as the bar does; and all of it reads.
#[test]
fn with_tab_held_each_line_and_each_row_is_the_colour_of_its_button() {
    let _pin = Pinned::at(PINNED);
    for size in [TV, egui::vec2(1280.0, 720.0)] {
        let (ctx, mut theme, _p) = app();
        let mut state = on_notes_from_apps();
        state.chat.reveal_held = true;
        let mut out = frame_at(&ctx, &mut theme, &mut state, size, Vec::new());
        for _ in 0..20 {
            out = frame_at(&ctx, &mut theme, &mut state, size, Vec::new());
        }
        let all = shapes(&out);
        let lines: Vec<Rect> = (0..200).map_while(|k| painted_card::rect(&ctx, all::line_id(k))).collect();
        let lists: Vec<Rect> = (0..5).filter_map(|k| painted_card::rect(&ctx, all::list_id(k))).collect();
        for card in lines.iter().chain(&lists) {
            all_read(&format!("{} wide, the card at {card:?}", size.x), &all, *card);
        }
        let menu = navigation::menu();
        let realm = |id: &str| t_dyn(&menu.realms.iter().find(|r| r.id == id).expect("a realm").label).to_string();
        let parts = || menu.realms.iter().flat_map(|r| r.items.iter()).flat_map(|b| b.parts.iter());
        let mut rows = 0;
        for (name, r) in bar_rects(&ctx, &theme) {
            let who = format!("{} wide, {name}", size.x);
            let button = button_ground(&all, &name, r);
            if name.contains(':') {
                let line = lines.iter().find(|l| (l.center().y - r.center().y).abs() < 1.5 && (l.left() - r.right()).max(r.left() - l.right()) < r.width());
                let line = *line.unwrap_or_else(|| panic!("{who}: its line"));
                assert_eq!(ground_at(&all, line.center()), Some(button), "{who}: its line is the colour of its button");
                continue;
            }
            let says = match name.as_str() {
                "clock" => t("realm.clock_name").to_string(),
                "back" => t("nav.back").to_string(),
                "forward" => t("nav.forward").to_string(),
                "bell" => crate::gui::widgets::chat_button::notices_label(state.updates.notify.list.unseen()),
                "language" => t("nav.language").to_string(),
                "wip" => t("wip.badge").to_string(),
                "door" => t("realm.door_label").to_string(),
                "society" => t("chat_box.button").to_string(),
                tab if tab.starts_with("tab ") => t_dyn(&parts().find(|p| p.id == tab[4..]).expect("a tab's page").label).to_string(),
                corner => realm(corner),
            };
            let row = lists.iter().flat_map(|l| inks(&all, *l)).find(|(words, _, _)| *words == says);
            let (_, at, _) = row.unwrap_or_else(|| panic!("{who}: its row, \"{says}\""));
            assert_eq!(ground_at(&all, at.center()), Some(button), "{who}: its row is the colour of its button");
            rows += 1;
        }
        assert!(rows >= 10 && lines.len() >= 16, "{} wide: every control was looked at: {rows} rows, {} lines", size.x, lines.len());
    }
}
