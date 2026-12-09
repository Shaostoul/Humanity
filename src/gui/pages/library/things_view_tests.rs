// Child of library/things_view.rs: the catalog's views drawn headless (2026-12-08,
// docs/design/library-catalog.md). The tiles, the detailed list and the spreadsheet must show the
// same things in the same order for a search, read back from what each one DREW (not from the
// order it was handed), and a link on an entry must open the entry it names. The small catalog is
// tests/fixtures/catalog/, the one the model's and the website's tests read. Each test was seen
// failing once on purpose; what it saw red is written at the test.

use super::*;

const FIXTURE: &str = concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/catalog");

fn fixture() -> Things {
    Things::load(&|rel| std::fs::read_to_string(std::path::Path::new(FIXTURE).join(rel)).ok())
}

fn ctx_and_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

/// One frame of the catalog alone in a window `size` big.
fn frame(ctx: &egui::Context, theme: &Theme, size: Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    let time = Some(ctx.input(|i| i.time) + 0.1);
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), time, events, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| {
                draw(ui, theme, true);
            });
        });
    })
}

/// Every text drawn, with where.
fn texts(out: &egui::FullOutput) -> Vec<(String, Rect)> {
    fn visit(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(t) => {
                let rect = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
                if rect.is_positive() {
                    out.push((t.galley.text().to_string(), rect));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, clip, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, cs.clip_rect, &mut found);
    }
    found
}

/// The names among `names` a frame drew, in reading order (top to bottom, then left to right).
fn drawn_order(out: &egui::FullOutput, names: &[&str]) -> Vec<String> {
    let mut hits: Vec<(String, Rect)> = texts(out).into_iter().filter(|(t, _)| names.contains(&t.as_str())).collect();
    hits.sort_by(|a, b| {
        let (ay, by) = ((a.1.top() / 4.0).round(), (b.1.top() / 4.0).round());
        ay.partial_cmp(&by).unwrap().then(a.1.left().partial_cmp(&b.1.left()).unwrap())
    });
    hits.into_iter().map(|(t, _)| t).collect()
}

fn settle(ctx: &egui::Context, theme: &Theme, size: Vec2) -> egui::FullOutput {
    for _ in 0..3 {
        frame(ctx, theme, size, Vec::new());
    }
    frame(ctx, theme, size, Vec::new())
}

/// THE THREE VIEWS AGREE: for a search, the tiles, the detailed list and the spreadsheet each draw
/// the same names in the same order, the model's order.
/// Red, 2026-12-08, with the spreadsheet drawing its rows from the end: "the table, searching
/// \"garlic\"", left: ["Garlic Press", "Garlic Bulb", "Garlic"] right: ["Garlic", "Garlic Bulb",
/// "Garlic Press"].
#[test]
fn each_view_lists_the_same_things_in_the_same_order() {
    let (ctx, theme) = ctx_and_theme();
    use_catalog(fixture());
    let names = ["Garlic", "Garlic Bulb", "Garlic Press", "Onion", "Onion Bulb", "Basil", "The Fork", "Hanger"];
    for (search, want) in [("garlic", vec!["Garlic", "Garlic Bulb", "Garlic Press"]), ("bulb", vec!["Garlic Bulb", "Onion Bulb", "Garlic", "Onion"])] {
        set_search(search);
        for (view, label) in [(View::Cards, "the tiles"), (View::List, "the list"), (View::Table, "the table")] {
            set_view(view);
            // Wide enough for four tiles to a row, so the tiles' order is read across rows too.
            let out = settle(&ctx, &theme, Vec2::new(1200.0, 1400.0));
            assert_eq!(drawn_order(&out, &names), want, "{label}, searching {search:?}");
        }
    }
    // And with no search, in a list of its own sorted by a column: the same in the three.
    set_search("");
    let tools = with(|s| s.catalog.category("tools"));
    with(|s| {
        s.query.category = tools;
        s.query.sort = SortBy::Field("weight_kg".into());
        s.query.descending = true;
    });
    let mut seen: Vec<Vec<String>> = Vec::new();
    for view in View::ALL {
        set_view(view);
        let out = settle(&ctx, &theme, Vec2::new(1200.0, 1400.0));
        seen.push(drawn_order(&out, &names));
    }
    assert_eq!(seen[0], ["Garlic Press", "Onion Bulb", "Garlic Bulb", "The Fork", "Hanger"]);
    assert_eq!(seen[0], seen[1], "the tiles and the list");
    assert_eq!(seen[1], seen[2], "the list and the table");
}

/// A click on a link in an entry opens the entry it names; a click on a reverse link ("Where it
/// is used") opens that one; the place each names is the deep link's.
/// Red, 2026-12-08, with `links` finding no id in any list (the harvest shown as words, no chip):
/// "the harvest link is drawn".
#[test]
fn an_entry_link_opens_what_it_names() {
    let (ctx, theme) = ctx_and_theme();
    use_catalog(fixture());
    assert!(open_place("thing/herbs/garlic"));
    let size = Vec2::new(1000.0, 1400.0);
    let out = settle(&ctx, &theme, size);
    let drawn = texts(&out);
    assert!(drawn.iter().any(|(t, _)| t == "Garlic"), "the entry draws its name");
    let chip = drawn.iter().find(|(t, _)| t == "Garlic Bulb").map(|(_, r)| r.center()).expect("the harvest link is drawn");
    click(&ctx, &theme, size, chip);
    assert_eq!(place(), "thing/tools/garlic_bulb", "the harvest link opened");
    // Garlic Bulb's "Where it is used" names the press that is made from it.
    let out = settle(&ctx, &theme, size);
    let press = texts(&out).into_iter().find(|(t, _)| t == "Garlic Press").map(|(_, r)| r.center()).expect("the reverse link is drawn");
    click(&ctx, &theme, size, press);
    assert_eq!(place(), "thing/tools/garlic_press", "the reverse link opened");
    // An id no list holds is words, never a link: The Fork is made from steel, which no list has.
    assert!(open_place("thing/tools/fork"));
    let out = settle(&ctx, &theme, size);
    assert!(texts(&out).iter().any(|(t, _)| t.contains("steel")), "the unlisted id is still shown");
}

fn click(ctx: &egui::Context, theme: &Theme, size: Vec2, at: Pos2) {
    frame(ctx, theme, size, vec![egui::Event::PointerMoved(at)]);
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    frame(ctx, theme, size, vec![press(true)]);
    frame(ctx, theme, size, vec![press(false)]);
    frame(ctx, theme, size, Vec::new());
}

/// The deep links' grammar, the website's too: the list, a list, one thing.
#[test]
fn places_round_trip() {
    use_catalog(fixture());
    assert_eq!(place(), "things");
    assert!(open_place("things/tools"));
    assert_eq!(place(), "things/tools");
    assert!(open_place("thing/herbs/basil"));
    assert_eq!(place(), "thing/herbs/basil");
    assert!(open_place("things"));
    assert_eq!(place(), "things");
    assert!(!open_place("starting-seeds"), "a document's slug is not a catalog place");
}
