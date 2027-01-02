//! EVERY PAGE OF THE APP, drawn in one go for somebody who walks through them all (docs/design/page-walk-2027-01.md): as it is for
//! somebody who has just installed the app (`walk_new_<page>`), and with things in it (`walk_<page>`), with the menus round it, in the
//! window of a common laptop. `just snapshot walk`, or on GitHub: `gh workflow run pictures.yml --ref <branch> -f names="walk"`.
//! The website's are drawn in the same size by scripts/walk-web.js.

use super::dispatch::{page_id, ALL_PAGES};
use super::pages::showroom::tests::visit;
use super::{font_size, ui_snapshots, GuiPage, GuiState};

/// How many words stand in the picture: a wall of text has a number too.
fn words(out: &egui::FullOutput) -> usize {
    let mut n = 0;
    for cs in &out.shapes {
        visit(&cs.shape, &mut |t| {
            if egui::Rect::from_min_size(t.pos, t.galley.size()).intersect(cs.clip_rect).is_positive() {
                n += t.galley.text().split_whitespace().count();
            }
        });
    }
    n
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_walk() {
    for &page in ALL_PAGES.iter().filter(|p| **p != GuiPage::None) {
        for (name, fresh) in [(format!("walk_new_{}", page_id(page)), true), (format!("walk_{}", page_id(page)), false)] {
            let begun = std::cell::Cell::new(false);
            let frame = |ctx: &egui::Context, theme: &mut super::theme::Theme, state: &mut GuiState| {
                if fresh && !begun.replace(true) {
                    *state = GuiState::default();
                }
                match page {
                    GuiPage::Title => super::pages::title::draw(ctx, theme, state),
                    _ => ui_snapshots::corners_frame_on(ctx, theme, state, page, None),
                }
            };
            ui_snapshots::render_page_png_checked(&name, 1366, 768, font_size::DEFAULT_PERCENT, frame, |_, out| {
                println!("words on {name}: {}", words(out));
                Ok(())
            });
        }
    }
}
