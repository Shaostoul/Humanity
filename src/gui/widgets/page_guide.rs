//! EVERY PAGE'S GUIDE, ON THE PAGE (2026-12-24, docs/design/page-guides.md). The operator: "Does
//! everything have their guide/tutorial built into them? I imagine most should be always visible since
//! we have so much screen real estate."
//!
//! One shared part, so no page places or words its own. The words are the page's topics in
//! `data/help/topics.json` (what the ? button and the Menu's Help show); how much room they take, and
//! the pages that start folded, are `data/help/page_guides.json`, both read by the website too.
//!
//! WHERE IT STANDS ([`place`]):
//! - beside a one-column page, in the empty strip right of its column, which never moves for it;
//! - down the right side of a page with things side by side, while the page keeps `least_page`;
//! - folded where neither fits, and over the page's right side when the person opens it there.
//!
//! The table of pages draws it round every page: [`before`] takes the side strip before the page is
//! laid out, [`after`] draws the rest. Open or folded is kept for each page (config.json
//! `page_guides`); a guide opened OVER a page is not kept, so no page starts covered.
//!
//! COST: one small file kept until it is saved again, one place worked out and a page of words drawn,
//! on frames the page draws anyway. Nothing animates; one more frame is asked for when the guide moves or
//! the page changes, so the Guide button (drawn before the page) shows what the page has.

use egui::{pos2, Context, Frame, Id, Margin, Rect, RichText, ScrollArea, Ui};
use humanity_core::i18n::t;
use serde::Deserialize;

use super::help_modal::{strip_html, HelpTopic};
use crate::gui::kept_json::KeptJson;
use crate::gui::layers::{self, Layer};
use crate::gui::theme::Theme;
use crate::gui::{GuiPage, GuiState};

/// `data/help/page_guides.json`; the file's own comment says what each number is.
#[derive(Clone, Debug, Deserialize)]
pub struct Sizes {
    pub width: f32,
    pub gap: f32,
    pub least_page: f32,
    #[serde(default)]
    pub start_folded: Vec<String>,
}

// reuse: site: the guides' sizes, read again when the file's modified time changes; with the "turn off
// all reuse" switch off, read every frame (gui/kept_json.rs).
static SIZES: KeptJson<Sizes> = KeptJson::new("help/page_guides.json");

/// Where a page's guide stands this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// In the empty strip right of a one-column page's column.
    Strip(Rect),
    /// Down the right side of a page with things side by side, which gives it the room.
    Side,
    /// Over the page's right side, opened by hand where there is no room beside it.
    Over(Rect),
    /// Not shown.
    Folded,
}

/// What the last frame drew for a page, for [`press`].
#[derive(Clone, Copy, PartialEq)]
struct Seen {
    page: GuiPage,
    place: Place,
    /// Whether there is room beside the page.
    fits: bool,
}

const SEEN: &str = "page_guide_seen";
const OVER: &str = "page_guide_over";

/// The pages that are one column (`widgets::single_column`), as docs/PAGES.md lists them; a test
/// holds the two to each other.
pub fn one_column(page: GuiPage) -> bool {
    use GuiPage::*;
    matches!(
        page,
        BugReport | Cheats | Devlog | Donate | GameMarket | Governance | Humanity | Laws | Menu | Mission | Orgs | People | Roadmap | Rules | ServerSettings | Stuff | Testing | Wallet
    )
}

/// Where a guide stands in `room` (a page's own, `margin` inside its edges): `column` is a one-column
/// page's width, `open` the person's choice or the page's start, `over` that they opened it over the page.
pub fn place(sizes: &Sizes, room: Rect, margin: f32, column: Option<f32>, open: bool, over: bool) -> Place {
    let (top, bottom) = (room.top() + margin, room.bottom() - margin);
    if open {
        match column {
            Some(column) => {
                let left = room.center().x + column * 0.5 + sizes.gap;
                if left + sizes.width + sizes.gap <= room.right() {
                    return Place::Strip(Rect::from_min_max(pos2(left, top), pos2(left + sizes.width, bottom)));
                }
            }
            None if room.width() - sizes.width - sizes.gap >= sizes.least_page => return Place::Side,
            None => {}
        }
    }
    if over {
        let right = room.right() - margin;
        let left = (right - sizes.width).max(room.left() + margin);
        return Place::Over(Rect::from_min_max(pos2(left, top), pos2(right, bottom)));
    }
    Place::Folded
}

/// Before the page is laid out: works out where its guide stands, and draws the side strip, which
/// takes its room from the page.
pub fn before(ctx: &Context, theme: &Theme, state: &mut GuiState, page: GuiPage) -> Place {
    let over = Id::unique(OVER);
    if ctx.data(|d| d.get_temp::<GuiPage>(over)).is_some_and(|p| p != page) {
        ctx.data_mut(|d| d.remove::<GuiPage>(over)); // that visit is over
    }
    let Some(sizes) = SIZES.get() else { return Place::Folded };
    let name = format!("{page:?}");
    let engine_bound = matches!(page, GuiPage::None | GuiPage::Title);
    if engine_bound || humanity_core::platform::device::phone() || state.shell.help_registry.topics_for_page(&name).is_empty() {
        return Place::Folded;
    }
    let room = ctx.root_ui(|root| root.available_rect_before_wrap());
    let column = one_column(page).then_some(theme.column_width);
    let start = !sizes.start_folded.contains(&state.shell.help_registry.route_for_page(&name));
    let open = state.prefs.settings.page_guides.get(crate::gui::dispatch::page_id(page)).copied().unwrap_or(start);
    let over = ctx.data(|d| d.get_temp::<GuiPage>(over)) == Some(page);
    let at = |open, over| place(&sizes, room, theme.card_padding, column, open, over);
    let place = at(open, over);
    let seen = Seen { page, place, fits: at(true, false) != Place::Folded };
    if ctx.data(|d| d.get_temp::<Seen>(Id::unique(SEEN))) != Some(seen) {
        ctx.data_mut(|d| d.insert_temp(Id::unique(SEEN), seen));
        ctx.request_repaint();
    }
    if place == Place::Side {
        let frame = Frame::NONE.fill(theme.bg_panel()).inner_margin(Margin::same(theme.card_padding.round().clamp(0.0, 127.0) as i8));
        let folded = ctx.root_ui(|root| {
            egui::Panel::right("page_guide_side")
                .exact_size(sizes.width + sizes.gap)
                .resizable(false)
                .frame(frame)
                .show(root, |ui| words(ui, theme, &state.shell.help_registry.topics_for_page(&name)))
                .inner
        });
        if folded {
            press(ctx, state, page);
        }
    }
    place
}

/// After the page: the guide in its strip, or over the page.
pub fn after(ctx: &Context, theme: &Theme, state: &mut GuiState, page: GuiPage, place: Place) {
    let topics = state.shell.help_registry.topics_for_page(&format!("{page:?}"));
    let body = |ui: &mut Ui| {
        ui.set_width(ui.available_width());
        ui.set_height(ui.available_height());
        words(ui, theme, &topics)
    };
    let folded = match place {
        Place::Strip(rect) => {
            let area = layers::area(ctx, Id::unique("page_guide_strip"), Layer::Page).fixed_pos(rect.min);
            area.show(ctx, |ui| {
                ui.set_max_size(rect.size());
                body(ui)
            })
            .inner
        }
        Place::Over(rect) => {
            let area = layers::area(ctx, Id::unique("page_guide_over_page"), Layer::PageFloat).fixed_pos(rect.min);
            area.show(ctx, |ui| {
                ui.set_max_size(rect.size());
                over_frame(theme).show(ui, body).inner
            })
            .inner
        }
        Place::Side | Place::Folded => return,
    };
    if folded {
        press(ctx, state, page);
    }
}

/// The box a guide over the page stands in: solid, so the page under it does not show through its words.
fn over_frame(theme: &Theme) -> Frame {
    Frame::NONE
        .fill(theme.bg_card())
        .stroke(egui::Stroke::new(1.0_f32, theme.border()))
        .corner_radius(egui::CornerRadius::same(theme.border_radius.round().clamp(0.0, 255.0) as u8))
        .inner_margin(Margin::same(theme.card_padding.round().clamp(0.0, 127.0) as i8))
}

/// Whether `page` has a guide this frame could show, and whether it shows (the Guide button).
pub fn has(ctx: &Context, page: GuiPage) -> bool {
    ctx.data(|d| d.get_temp::<Seen>(Id::unique(SEEN))).is_some_and(|s| s.page == page)
}
pub fn shows(ctx: &Context, page: GuiPage) -> bool {
    ctx.data(|d| d.get_temp::<Seen>(Id::unique(SEEN))).is_some_and(|s| s.page == page && s.place != Place::Folded)
}

/// The Guide button's press: folds a guide that shows; opens one that does not, beside the page where
/// it fits (kept for the page) and over it where it does not (for this visit).
pub fn press(ctx: &Context, state: &mut GuiState, page: GuiPage) {
    let Some(seen) = ctx.data(|d| d.get_temp::<Seen>(Id::unique(SEEN))).filter(|s| s.page == page) else { return };
    let mut keep = |open: bool| {
        state.prefs.settings.page_guides.insert(crate::gui::dispatch::page_id(page).to_string(), open);
        state.prefs.settings_dirty = true;
    };
    match seen.place {
        Place::Strip(_) | Place::Side => keep(false),
        Place::Over(_) => ctx.data_mut(|d| d.remove::<GuiPage>(Id::unique(OVER))),
        Place::Folded if seen.fits => keep(true),
        Place::Folded => {
            ctx.data_mut(|d| d.insert_temp(Id::unique(OVER), page));
        }
    }
    ctx.request_repaint();
}

/// The guide: its name and Fold, then the topics, in a list of their own that scrolls when it is longer
/// than the window. True when Fold was pressed.
fn words(ui: &mut Ui, theme: &Theme, topics: &[&HelpTopic]) -> bool {
    let folded = ui
        .horizontal(|ui| {
            ui.label(RichText::new(t("page_guide.label")).size(theme.font_size_small).color(theme.text_muted()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                super::Button::secondary(t("page_guide.fold")).hint("page_guide.fold_hint").show(ui, theme)
            })
            .inner
        })
        .inner;
    ScrollArea::vertical().id_salt("page_guide_words").auto_shrink([false, false]).show(ui, |ui| {
        for topic in topics {
            ui.label(RichText::new(&topic.title).size(theme.font_size_heading).strong().color(theme.text_primary()));
            ui.add_space(theme.spacing_xs);
            for paragraph in &topic.body {
                ui.label(RichText::new(strip_html(paragraph)).size(theme.font_size_body).color(theme.text_secondary()));
                ui.add_space(theme.spacing_sm);
            }
            ui.add_space(theme.spacing_md);
        }
    });
    folded
}

#[cfg(test)]
#[path = "page_guide_tests.rs"]
mod tests;
