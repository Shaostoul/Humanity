//! One pane at a time where a page's columns do not fit (2026-12-07, docs/design/phone-tester-path.md).
//!
//! WHY. A page made of columns side by side (Crafting's categories, recipes and the chosen recipe;
//! Studio's scenes, preview and stream settings; the Solar System map's bodies, map and details)
//! needs a window as wide as all its columns together. A phone held upright (412 points) is not. Up
//! to egui 0.34 a side panel wider than the room left for it grew past it anyway, over its
//! neighbours and off the screen's edge; since egui 0.35 a side panel never takes more than the room
//! left (egui PR #8198, "Panel: never overflow available width"), so what a column needs beyond that
//! is cut off, and the column in the middle was left a sliver (Crafting's recipe list 46 points wide,
//! its search box and its words cut off). So where the columns do not fit, the page shows ONE of them
//! at a time across the whole width, with a row of buttons along the top naming each, the chosen one
//! lit: the way Chat shows one column at a time on a phone (pages/chat/phone.rs).
//!
//! WHEN. [`fits`]: the window's width against the sum of the columns' narrowest widths, which the
//! page gives (each its panel's least width, and the least the middle column can be read at). A
//! desktop window, and a phone turned sideways (915 points) for most pages, keeps its columns.
//!
//! WHICH PANE. Kept in egui's memory for the run, per page (not in the saved settings): a page
//! opens on the pane it names first (its main column: the recipe list, the map, the preview), and
//! comes back to the one last chosen while the app runs. A page may also move to another pane
//! itself (Crafting opens the chosen recipe when one is tapped in its list): [`show_pane`].
//!
//! The words and hints are the page's keys. The website has no twin: its pages lay out with CSS,
//! which stacks the columns by itself (docs/design/ui-system.md, "Dual-UI parity").

use crate::gui::theme::Theme;
use crate::gui::widgets::Button;
use humanity_core::i18n::t_dyn;

/// One of a page's panes: its word on the button and its hint, both keys.
#[derive(Debug, Clone, Copy)]
pub struct Pane {
    pub word: &'static str,
    pub hint: &'static str,
}

fn chosen_id(page: &str) -> egui::Id {
    egui::Id::unique(("hos_one_pane", page))
}

/// Whether columns this wide at their narrowest (in points) fit side by side in the window.
pub fn fits(ctx: &egui::Context, widths: &[f32]) -> bool {
    ctx.content_rect().width() >= widths.iter().sum::<f32>()
}

/// Make pane `pane` of the page `page` the one shown (when it shows one at a time).
pub fn show_pane(ctx: &egui::Context, page: &str, pane: usize) {
    ctx.data_mut(|d| d.insert_temp(chosen_id(page), pane));
}

/// Where the columns `widths` do not fit: draw the row of `panes` along the top (a panel of its own,
/// above whatever the page draws next) and return the pane to show, for the page to draw across the
/// whole width: the one last chosen while the app runs, else `first` (the page's main column, the
/// list or the map rather than what it is filtered by). Where they fit: `None`, and nothing is drawn.
pub fn chosen(ctx: &egui::Context, theme: &Theme, page: &str, panes: &[Pane], widths: &[f32], first: usize) -> Option<usize> {
    let keys: Vec<(&str, &str)> = panes.iter().map(|p| (p.word, p.hint)).collect();
    chosen_keys(ctx, theme, page, &keys, widths, first)
}

/// [`chosen`] for panes whose words and hints are keys read at run time, as (word, hint): a page
/// whose columns come from a data file (Inventory's, data/gui/inventory.ron, 2026-12-19).
pub fn chosen_keys(ctx: &egui::Context, theme: &Theme, page: &str, panes: &[(&str, &str)], widths: &[f32], first: usize) -> Option<usize> {
    if fits(ctx, widths) || panes.is_empty() {
        return None;
    }
    let id = chosen_id(page);
    let mut pane = ctx.data(|d| d.get_temp::<usize>(id)).unwrap_or(first).min(panes.len() - 1);
    ctx.root_ui(|root| egui::Panel::top(id.with("row"))
        .frame(egui::Frame::NONE
            .fill(theme.bg_sidebar())
            .inner_margin(egui::Margin::symmetric(theme.spacing_sm as i8, theme.spacing_xs as i8)))
        .show(root, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, (word, hint)) in panes.iter().enumerate() {
                    if Button::tab(t_dyn(word), i == pane).hint_dyn(hint).show(ui, theme) {
                        pane = i;
                    }
                }
            });
        }));
    ctx.data_mut(|d| d.insert_temp(id, pane));
    Some(pane)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANES: [Pane; 3] = [
        Pane { word: "studio.pane_scenes", hint: "studio.pane_scenes_hint" },
        Pane { word: "studio.pane_preview", hint: "studio.pane_preview_hint" },
        Pane { word: "studio.pane_stream", hint: "studio.pane_stream_hint" },
    ];

    /// The pane one headless frame `w` points wide shows.
    fn frame(ctx: &egui::Context, w: f32) -> Option<usize> {
        let theme = crate::gui::theme::load_theme();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, 800.0))),
            ..Default::default()
        };
        let mut got = None;
        let _ = ctx.run_pass(input, |ctx| {
            got = chosen(ctx, &theme, "one_pane_test", &PANES, &[160.0, 300.0, 300.0], 1);
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |_ui| {}));
        });
        got
    }

    /// Columns that fit keep the page as it was (nothing drawn, no pane); columns that do not fit
    /// show the page's first pane, a page's own choice moves it, and the choice lasts while the app runs.
    #[test]
    fn panes_show_one_at_a_time_only_where_the_columns_do_not_fit() {
        let ctx = crate::gui::headless::context();
        assert_eq!(frame(&ctx, 1280.0), None, "760 points of columns fit in 1280");
        assert_eq!(frame(&ctx, 760.0), None, "and exactly in 760");
        assert_eq!(frame(&ctx, 412.0), Some(1), "not in a phone's 412: the page's first pane");
        show_pane(&ctx, "one_pane_test", 2);
        assert_eq!(frame(&ctx, 412.0), Some(2), "the page moved it to its third");
        assert_eq!(frame(&ctx, 412.0), Some(2), "and it stays there");
        show_pane(&ctx, "one_pane_test", 9);
        assert_eq!(frame(&ctx, 412.0), Some(2), "a pane past the last is the last");
    }
}
