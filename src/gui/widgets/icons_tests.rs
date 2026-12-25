// Child of gui/widgets/icons.rs (#[path]): the desktop's own painted pictures against the names the menu
// file gives them (their files' tests: icons/pictures_tests.rs). Each test was seen red once; what it saw is at the test.

use super::*;
use std::path::Path;

/// EVERY PAGE IN THE MENU FILE HAS ITS PICTURE: each category and each page under it that opens a
/// desktop page names an icon `named` can draw, so the title screen's table of contents, the Menu
/// page and the top menu never show a page with an empty icon column. A web-only entry has no
/// desktop page and is left out. A modder's file may still name a picture the desktop lacks (the
/// row then shows words alone); this holds the file that ships.
///
/// Seen red 2026-12-10, before the drawings: "pages in data/gui/navigation.json whose icon has no
/// desktop picture (src/gui/widgets/icons.rs `named`): laws (shield), ship_status (rocket), watch
/// (video), studio (monitor), orgs (users), maps (map), market (market), notes (edit), calendar
/// (calendar), calculator (grid), music (music), performance (search), planet_tuner (weather)".
#[test]
fn every_page_in_the_menu_file_has_its_picture() {
    let menu = crate::gui::navigation::load(Path::new("data"));
    let mut checked = 0;
    let mut missing = Vec::new();
    for cat in &menu.desktop {
        for b in std::iter::once(&cat.button).chain(cat.items.iter()) {
            checked += 1;
            if named(&b.icon).is_none() {
                missing.push(format!("{} ({})", b.id, b.icon));
            }
        }
    }
    // The menu falls back to an empty one when the file cannot be read: an empty menu is no pass.
    assert!(checked > 20, "only {checked} pages were read from data/gui/navigation.json");
    assert!(
        missing.is_empty(),
        "pages in data/gui/navigation.json whose icon has no desktop picture (src/gui/widgets/icons.rs `named`): {}",
        missing.join(", ")
    );
}

/// EVERY PICTURE DRAWS INSIDE ITS SQUARE, AT EVERY SIZE THE APP USES: each name's painter, at the
/// nav icon size and at larger ones, leaves at least one shape and reaches no more than a tenth of
/// its size past the square it was given (a point of the website's 48 grid mapped wrongly, or a
/// number typed wrong, lands well outside it). The brand H is text laid out by the font, so it is
/// left out of the bounds.
///
/// Seen red 2026-12-10 at a stricter bound (half a line's width past the square): "settings at 32:
/// a shape reaches outside the square ([[122.0 113.2] - [134.0 118.8]] past [[100.0 100.0] -
/// [132.0 132.0]])", the cog's teeth two points over, which is why the bound is a tenth.
#[test]
fn every_named_picture_draws_inside_its_square() {
    assert!(names_in_source().len() > 30, "the names of `painted` were read from icons.rs");
    let _own = pictures::without_files();
    let ctx = egui::Context::default();
    for size in [18.0_f32, 32.0, 64.0] {
        for name in names_in_source() {
            let name = name.as_str();
            let paint = Icon::from(painted(name).unwrap_or_else(|| panic!("{name} has a picture")));
            let square = Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::splat(size));
            let mut out = ctx.run_pass(egui::RawInput::default(), |ctx| {
                let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("icon_under_test"));
                paint.paint(&ctx.layer_painter(layer), square, egui::Color32::WHITE); // theme-exempt: a test's ink, never on screen
            });
            // The first frame makes the font texture and nothing here draws it: epaint refuses to drop
            // it unread, so it is cleared before any assert can fail.
            out.textures_delta.clear();
            assert!(!out.shapes.is_empty(), "{name} at {size}: draws nothing");
            // A tenth of the size of slack: a stroke is centred on its path, and the cog's teeth stand out.
            let room = square.expand(size * 0.1);
            for clipped in &out.shapes {
                let s = &clipped.shape;
                let r = s.visual_bounding_rect();
                if matches!(s, egui::Shape::Text(_)) || !r.is_positive() {
                    continue;
                }
                assert!(room.contains_rect(r), "{name} at {size}: a shape reaches outside the square ({r:?} past {square:?})");
            }
        }
    }
}
