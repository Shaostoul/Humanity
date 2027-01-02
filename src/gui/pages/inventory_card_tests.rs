//! The chosen item's card on the Avatar page (2027-01-01, docs/design/first-hour-2027-01.md row 30):
//! what can be done with the item stands under its name, in sight, before its facts.

use super::{draw_item_card, ItemCardActions};
use crate::gui::GuiItemSlot;
use humanity_core::i18n::t;
use humanity_systems::inventory::ItemRegistry;

/// Where a text is drawn and what of the screen it may be drawn on, for every text of a frame.
fn texts(out: &egui::FullOutput) -> Vec<(String, egui::Rect, egui::Rect)> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, into: &mut Vec<(String, egui::Rect, egui::Rect)>) {
        match shape {
            egui::Shape::Text(s) => into.push((s.galley.text().to_string(), s.galley.rect.translate(s.pos.to_vec2()), clip)),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, into)),
            _ => {}
        }
    }
    let mut into = Vec::new();
    out.shapes.iter().for_each(|s| walk(&s.shape, s.clip_rect, &mut into));
    into
}

/// A ration clicked at the bottom of a long page: Eat is on the screen, above the ration's facts.
/// The first tasks' second step is "press I, click a Basic Ration, then Eat", and Eat stood under nine
/// facts, below the edge of the screen.
///
/// Seen red 2027-01-01 with the page not scrolled to the card: "no Eat button for a ration".
#[test]
fn eat_is_in_sight_under_the_rations_name() {
    let csv = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/items.csv")).unwrap();
    let items = ItemRegistry::from_csv(&csv).expect("items.csv");
    let ration = GuiItemSlot { item_id: "ration_basic_0".into(), name: "Basic Ration".into(), quantity: 5, ..Default::default() };
    let levels = Default::default();
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 500.0));
    let mut out = egui::FullOutput::default();
    for _ in 0..30 {
        let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        out = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        // The rows over it: the chosen one is the last on the screen.
                        ui.add_space(430.0);
                        draw_item_card(ui, &theme, &ration, Some(&mut ItemCardActions::default()), &levels, &items);
                        ui.add_space(900.0);
                    })
                })
            });
        });
    }
    let drawn = texts(&out);
    let find = |what: &str| drawn.iter().find(|(s, ..)| s == what).cloned();
    let (_, eat, clip) = find(t("inventory.act_eat")).expect("no Eat button for a ration");
    assert!(screen.intersect(clip).contains_rect(eat), "Eat is out of sight: {eat:?} on {clip:?}");
    let (_, name, _) = find("Basic Ration").expect("the ration's name");
    assert!(screen.contains_rect(name), "the name scrolled away: {name:?}");
    if let Some((_, fact, _)) = find(t("inventory.weight")) {
        assert!(eat.bottom() <= fact.top(), "Eat stands under the facts");
    }
}
