//! The Planet view without its map packs (2026-12-09, docs/design/platforms.md S8): the phone app comes
//! without them, so the Maps page offers them in plain words and the rest of the page works. Drawn
//! headless over a scratch data folder (never the app's own: memory feedback_tests_never_touch_real_data).

use std::time::Instant;

use super::super::MapView;
use super::*;
use humanity_core::i18n::tf;

fn texts(out: &egui::FullOutput) -> Vec<String> {
    fn walk(s: &egui::Shape, t: &mut Vec<String>) {
        match s {
            egui::Shape::Text(x) => t.push(x.galley.job.text.clone()),
            egui::Shape::Vec(v) => v.iter().for_each(|y| walk(y, t)),
            _ => {}
        }
    }
    let mut t = Vec::new();
    out.shapes.iter().for_each(|c| walk(&c.shape, &mut t));
    t
}

/// THE MAPS PAGE WITHOUT ITS PACKS SHOWS THE FETCH LINE AND WORKS. A phone on mobile data, its data
/// folder holding the catalog and no pack: the Planet view says what it needs (the map packs, their
/// size), that this is mobile data and what that costs, and offers Download with the size; it does not
/// start a download by itself (nothing is asked until the person taps), it does not show the
/// developer's "build them" card, and the page's view tabs are drawn. The Solar System view then draws
/// with no offer: the other views do not need the packs.
///
/// Seen red 2026-12-09 with the Planet view drawing no offer (the card the page drew before this
/// change): "the Planet view without its packs did not offer them".
/// Put back what a test of the view changed, when it ends, passed or failed: this thread's data folder
/// and the process-wide map packs state, which other tests draw too (the seam review, 2026-12-09:
/// a failed assertion left a scratch catalog and a "metered" answer there for every later test).
struct PutBack;
impl Drop for PutBack {
    fn drop(&mut self) {
        TEST_HERE.with(|h| *h.borrow_mut() = None);
        *crate::map_packs::ui::shared() = Default::default();
    }
}

#[test]
fn the_maps_page_without_its_packs_offers_them_and_works() {
    let _put_back = PutBack;
    let dir = humanity_core::test_temp::dir("maps_planet_no_packs");
    let data = dir.path();
    std::fs::create_dir_all(data.join("maps")).unwrap();
    let catalog = format!(r#"{{"sources":["http://127.0.0.1:9/{{tag}}/{{file}}"],"packs":[{{"file":"f00-000009.hmpack","bytes":42422485,"sha256":"{}"}}]}}"#, "4".repeat(64));
    std::fs::write(data.join("maps/packs.json"), catalog).unwrap();
    places::cut_now(data);
    {
        let mut packs = crate::map_packs::ui::shared();
        *packs = Default::default();
        packs.survey(data, Instant::now());
        packs.metered_asked = Some((Instant::now(), true));
    }
    TEST_HERE.with(|h| *h.borrow_mut() = Some((data.to_path_buf(), true)));
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    let mut gs = GuiState::default();
    gs.tools.maps.view = MapView::Planet;
    let drawn = texts(&ctx.run_pass(egui::RawInput::default(), |ctx| super::super::draw(ctx, &theme, &mut gs)));
    let size = crate::gui::pages::settings::map_packs::size(42_422_485);
    assert!(drawn.iter().any(|s| s == t("map_packs.offer_title")), "the Planet view without its packs did not offer them: {drawn:?}");
    assert!(drawn.iter().any(|s| *s == tf("map_packs.offer_body", &[("size", &size)])), "the offer does not say the size: {drawn:?}");
    assert!(drawn.iter().any(|s| *s == tf("map_packs.on_mobile_data", &[("size", &size)])), "the offer does not say this is mobile data: {drawn:?}");
    assert!(drawn.iter().any(|s| *s == tf("map_packs.download", &[("size", &size)])), "no Download button with the size: {drawn:?}");
    assert!(drawn.iter().any(|s| s == t("map_packs.others_work")), "the offer does not say the other views work: {drawn:?}");
    assert!(!drawn.iter().any(|s| s == t("maps_planet.no_packs_title")), "the developer's card was drawn beside the offer");
    for tab in ["Planet", "Solar System", "Galaxy", "Night Sky"] {
        assert!(drawn.iter().any(|s| s == tab), "the page's {tab} tab was not drawn: {drawn:?}");
    }
    {
        let packs = crate::map_packs::ui::shared();
        assert!(packs.wanted_by_maps && packs.shown, "the view did not tell the frame step it wants the packs");
        assert!(!packs.request_download && packs.download.is_none(), "a download started without a tap");
    }

    gs.tools.maps.view = MapView::System;
    let drawn = texts(&ctx.run_pass(egui::RawInput::default(), |ctx| super::super::draw(ctx, &theme, &mut gs)));
    assert!(!drawn.iter().any(|s| s == t("map_packs.offer_title")), "the Solar System view offered the map packs");
    assert!(drawn.iter().any(|s| s == "Solar System"), "the Solar System view did not draw: {drawn:?}");
}
