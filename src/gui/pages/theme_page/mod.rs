//! THEME (docs/design/theme-page.md): how the whole app looks, in one place. The operator, 2026-12-22:
//! "Do we have a location to view all of the icons in app? [...] Settings is very crowded. Maybe we should
//! just have a "Theme" page? That'd clean a lot out of the main settings area. However we want to have a
//! link to the theme page in settings."
//!
//! Its parts were Settings' Appearance, Animations and Widgets until 2026-12-23. One part shows at a time,
//! chosen from the list at the side (across the top on a narrow window), and each is a step of the history.
//! The strip at the top stays in view: a sample of the everyday controls, and Save theme, Undo and Back to
//! the start (strip.rs).
//!
//! A change shows at once everywhere and lasts until the app closes; Save theme writes it into
//! data/gui/theme.ron, which anyone may edit in Notepad instead.

mod bench;
mod charts;
mod colors;
mod controls;
mod corners;
mod game;
mod icon_rows;
mod icons;
mod lines;
mod movement;
mod panels;
mod rows;
mod strip;
mod text;
mod themes;
#[cfg(test)]
mod tests;

use egui::{Frame, RichText, ScrollArea, Stroke};
use humanity_core::i18n::{t, t_dyn};

use crate::gui::theme::eyes::Eyes;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, fling, window_fit, Button, SectionNavItem};
use crate::gui::GuiState;

/// The page's parts, by id: `theme_page.parts.<id>` is each one's name, `<id>_hint` what it holds.
pub const PARTS: [&str; 11] = ["charts", "colors", "controls", "corners", "game", "icons", "lines", "movement", "panels", "text", "themes"];

/// What the page remembers while the app runs.
pub struct ThemePage {
    /// The part on screen, one of [`PARTS`].
    pub part: String,
    /// The words typed over the icons.
    pub search: String,
    /// The icon chosen among them, by its name.
    pub icon: Option<String>,
    /// Something was changed that the theme file does not hold yet.
    pub unsaved: bool,
    /// The whole looks: the person's own, and what they typed (themes.rs).
    pub themes: themes::Themes,
    /// Whose eyes the sample of the charts is drawn for (charts.rs).
    pub eyes: Eyes,
    /// Where somebody went in the made-up price (charts.rs).
    pub price: crate::gui::widgets::candle_chart::Look,
    /// The picture being added behind the pages (panels.rs).
    pub panels: panels::Panels,
}

impl Default for ThemePage {
    fn default() -> Self {
        ThemePage { part: "icons".to_string(), search: String::new(), icon: None, unsaved: false, themes: Default::default(), eyes: Eyes::Full, price: Default::default(), panels: Default::default() }
    }
}

/// The parts as the list shows them: A to Z in the words shown.
fn list(theme: &Theme) -> Vec<SectionNavItem> {
    let mut items: Vec<SectionNavItem> = PARTS
        .iter()
        .map(|id| SectionNavItem::new(*id, t_dyn(&format!("theme_page.parts.{id}")), theme.accent()).hint(format!("theme_page.parts.{id}_hint")))
        .collect();
    items.sort_by_cached_key(|i| i.label.to_lowercase());
    items
}

pub fn draw(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
    if !PARTS.contains(&state.prefs.theme_page.part.as_str()) {
        state.prefs.theme_page.part = ThemePage::default().part;
    }
    let screen = ctx.content_rect().size();
    let narrow = screen.x < window_fit::SMALL;
    let bar = Frame::NONE.fill(theme.bg_sidebar()).stroke(Stroke::new(1.0_f32, theme.border()));
    let items = list(theme);
    let mut chosen = None;
    if narrow {
        ctx.root_ui(|root| {
            egui::Panel::top("theme_parts_narrow").frame(bar.inner_margin(egui::Margin::symmetric(8, 6))).show(root, |ui| {
                chosen = widgets::section_nav_wrapped(ui, theme, &items, &state.prefs.theme_page.part);
            })
        });
    } else {
        ctx.root_ui(|root| {
            egui::Panel::left("theme_parts").default_size(200.0).min_size(160.0).max_size(280.0).frame(bar.inner_margin(egui::Margin::symmetric(8, 12))).show(root, |ui| {
                chosen = widgets::section_nav(ui, theme, Some(t("theme_page.title")), &items, &state.prefs.theme_page.part);
            })
        });
    }
    if let Some(part) = chosen {
        state.prefs.theme_page.part = part;
    }

    let mut changed = false;
    ctx.root_ui(|root| {
        egui::Panel::top("theme_strip").frame(bar.inner_margin(12.0)).show(root, |ui| {
            changed |= strip::draw(ui, theme, state, !narrow && screen.y >= window_fit::SMALL);
        })
    });

    let part = state.prefs.theme_page.part.clone();
    let reduce = state.prefs.settings.reduce_motion;
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0)).show(root, |ui| {
            // Each part keeps its own place down the page.
            let area = format!("theme_{part}");
            fling::vertical(ui, &area, reduce, ScrollArea::vertical().auto_shrink(false), |ui| {
                ui.label(RichText::new(t_dyn(&format!("theme_page.parts.{part}"))).size(theme.font_size_title).strong().color(theme.text_primary()));
                ui.add_space(theme.spacing_sm);
                let edited = match part.as_str() {
                    "charts" => charts::draw(ui, theme, state),
                    "colors" => colors::draw(ui, theme),
                    "controls" => controls::draw(ui, theme, state),
                    "corners" => corners::draw(ui, theme, state),
                    "game" => game::draw(ui, theme),
                    "lines" => lines::draw(ui, theme),
                    "movement" => movement::draw(ui, theme, state),
                    "panels" => panels::draw(ui, theme, state),
                    "text" => text::draw(ui, theme, state),
                    "themes" => themes::draw(ui, theme, state),
                    _ => icons::draw(ui, theme, state),
                };
                if edited {
                    state.prefs.theme_page.unsaved = true;
                    changed = true;
                }
                // The themes hold no value of their own: the look the app comes with is the first of them.
                if part == "themes" {
                    return;
                }
                ui.add_space(theme.spacing_md);
                if Button::secondary(t("theme_page.start_part")).hint("theme_page.start_part_hint").show(ui, theme) {
                    theme.take_part(Theme::as_shipped(), Some(&part));
                    state.prefs.theme_page.unsaved = true;
                    changed = true;
                }
            });
        });
    });
    if themes::picker(ctx, theme, state) | panels::picker(ctx, theme, state) {
        state.prefs.theme_page.unsaved = true;
        changed = true;
    }
    if changed {
        theme.apply_to_egui(ctx);
    }
}

/// Movement alone, for the attack alert's own tests (gui/attack_alert_tests.rs).
#[cfg(test)]
pub(crate) fn draw_movement(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) {
    movement::draw(ui, theme, state);
}
