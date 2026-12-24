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
//! FOLDED, IT LEAVES A TAB at the page's right edge, which opens it again (the operator, 2026-12-24, of a
//! button in the top bar or this: "Page's edge"). The page gives the tab a strip of its own, so it covers
//! nothing, the page's scroll bar included; a one-column page gives as much on its left, so its column
//! stays in the middle.
//!
//! The table of pages draws it round every page: [`before`] takes the side strip before the page is
//! laid out, [`after`] draws the rest. Open or folded is kept for each page (config.json
//! `page_guides`); a guide opened OVER a page is not kept, so no page starts covered.
//!
//! COST: one small file kept until it is saved again, one place worked out and a page of words drawn,
//! on frames the page draws anyway. Nothing animates, and one frame is asked for after a press.

use egui::{pos2, vec2, Align2, Context, CornerRadius, FontId, Frame, Id, Margin, Panel, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Ui};
use humanity_core::i18n::t;
use serde::Deserialize;

use super::help_modal::{strip_html, HelpTopic};
use super::hint::Hint;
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
    pub tab: f32,
    #[serde(default)]
    pub start_folded: Vec<String>,
}

// reuse: site: the guides' sizes, read again when the file's modified time changes; with the "turn off
// all reuse" switch off, read every frame (gui/kept_json.rs).
static SIZES: KeptJson<Sizes> = KeptJson::new("help/page_guides.json");

/// Where a page's guide stands this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// The page has no guide, or the screen has no room for one (a phone, the world).
    Nowhere,
    /// Folded: its tab, from its top left corner. `fits`: whether there is room beside the page to open it.
    Tab { at: Pos2, fits: bool },
    /// In the empty strip right of a one-column page's column.
    Strip(Rect),
    /// Down the right side of a page with things side by side, which gives it the room.
    Side,
    /// Over the page's right side, opened by hand where there is no room beside it.
    Over(Rect),
}

/// The page a guide is open over, this visit.
const OVER: &str = "page_guide_over";
/// The tab, by egui id.
const TAB: &str = "page_guide_tab";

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
    let (top, bottom, right) = (room.top() + margin, room.bottom() - margin, room.right() - margin);
    let beside = match column {
        Some(column) => {
            let left = room.center().x + column * 0.5 + sizes.gap;
            (left + sizes.width + sizes.gap <= room.right()).then(|| Place::Strip(Rect::from_min_max(pos2(left, top), pos2(left + sizes.width, bottom))))
        }
        None => (room.width() - sizes.width - sizes.gap >= sizes.least_page).then_some(Place::Side),
    };
    match beside {
        Some(beside) if open => beside,
        _ if over => Place::Over(Rect::from_min_max(pos2((right - sizes.width).max(room.left() + margin), top), pos2(right, bottom))),
        _ => Place::Tab { at: pos2(room.right() - sizes.tab, top), fits: beside.is_some() },
    }
}

/// Before the page is laid out: works out where its guide stands, and takes from the page the room it needs:
/// the side strip, which is drawn here, or the tab's.
pub fn before(ctx: &Context, theme: &Theme, state: &mut GuiState, page: GuiPage) -> Place {
    let over = Id::unique(OVER);
    if ctx.data(|d| d.get_temp::<GuiPage>(over)).is_some_and(|p| p != page) {
        ctx.data_mut(|d| d.remove::<GuiPage>(over)); // that visit is over
    }
    let Some(sizes) = SIZES.get() else { return Place::Nowhere };
    let name = format!("{page:?}");
    let engine_bound = matches!(page, GuiPage::None | GuiPage::Title);
    if engine_bound || humanity_core::platform::device::phone() || state.shell.help_registry.topics_for_page(&name).is_empty() {
        return Place::Nowhere;
    }
    let room = ctx.root_ui(|root| root.available_rect_before_wrap());
    let column = one_column(page).then_some(theme.column_width);
    let start = !sizes.start_folded.contains(&state.shell.help_registry.route_for_page(&name));
    let open = state.prefs.settings.page_guides.get(crate::gui::dispatch::page_id(page)).copied().unwrap_or(start);
    let over = ctx.data(|d| d.get_temp::<GuiPage>(over)) == Some(page);
    let place = place(&sizes, room, theme.card_padding, column, open, over);
    let ground = Frame::NONE.fill(theme.bg_panel());
    match place {
        Place::Nowhere | Place::Strip(_) => {}
        Place::Side => {
            let folded = ctx.root_ui(|root| {
                Panel::right("page_guide_side")
                    .exact_size(sizes.width + sizes.gap)
                    .resizable(false)
                    .show_separator_line(false)
                    .frame(ground.inner_margin(Margin::same(theme.card_padding.round().clamp(0.0, 127.0) as i8)))
                    .show(root, |ui| words(ui, theme, &state.shell.help_registry.topics_for_page(&name)))
                    .inner
            });
            if folded {
                turn(ctx, state, page, place);
            }
        }
        Place::Tab { .. } | Place::Over(_) => ctx.root_ui(|root| {
            let strip = |side: Panel| side.exact_size(sizes.tab).resizable(false).show_separator_line(false).frame(ground);
            strip(Panel::right("page_guide_tab_strip")).show(root, |_| {});
            if column.is_some() {
                strip(Panel::left("page_guide_tab_strip_left")).show(root, |_| {});
            }
        }),
    }
    place
}

/// After the page: the guide in the strip beside its column or over the page, or its tab.
pub fn after(ctx: &Context, theme: &Theme, state: &mut GuiState, page: GuiPage, place: Place) {
    let topics = state.shell.help_registry.topics_for_page(&format!("{page:?}"));
    let body = |ui: &mut Ui| {
        ui.set_width(ui.available_width());
        ui.set_height(ui.available_height());
        words(ui, theme, &topics)
    };
    let pressed = match place {
        Place::Nowhere | Place::Side => return,
        Place::Tab { at, .. } => {
            let area = layers::area(ctx, Id::unique("page_guide_tab_area"), Layer::Page).fixed_pos(at);
            let width = SIZES.get().map_or(0.0, |s| s.tab);
            area.show(ctx, |ui| tab(ui, theme, at, width)).inner
        }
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
    };
    if pressed {
        turn(ctx, state, page, place);
    }
}

/// The folded guide's tab, its word up along the page's edge. True when it was pressed.
fn tab(ui: &mut Ui, theme: &Theme, at: Pos2, width: f32) -> bool {
    let word = ui.painter().layout_no_wrap(t("page_guide.tab").to_owned(), FontId::proportional(theme.font_size_small), theme.text_secondary());
    let rect = Rect::from_min_size(at, vec2(width, word.size().x + 2.0 * theme.spacing_md));
    ui.allocate_rect(rect, Sense::hover());
    let resp = ui.interact(rect, Id::unique(TAB), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t("page_guide.tab")));
    let resp = resp.hint("page_guide.tab_hint");
    let r = theme.border_radius.round().clamp(0.0, 255.0) as u8;
    let round = CornerRadius { nw: r, sw: r, ne: 0, se: 0 };
    let (fill, edge) = match resp.hovered() {
        true => (theme.hover_over(theme.bg_card()), theme.hover_stroke()),
        false => (theme.bg_card(), Stroke::new(1.0_f32, theme.border())),
    };
    ui.painter().rect(rect, round, fill, edge, egui::StrokeKind::Inside);
    let shape = egui::epaint::TextShape::new(rect.center() - word.size() * 0.5, word, theme.text_secondary());
    ui.painter().add(shape.with_angle_and_anchor(-std::f32::consts::FRAC_PI_2, Align2::CENTER_CENTER));
    super::focus_ring(ui, theme, &resp);
    resp.clicked()
}

/// The box a guide over the page stands in: solid, so the page under it does not show through its words.
fn over_frame(theme: &Theme) -> Frame {
    Frame::NONE
        .fill(theme.bg_card())
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .corner_radius(CornerRadius::same(theme.border_radius.round().clamp(0.0, 255.0) as u8))
        .inner_margin(Margin::same(theme.card_padding.round().clamp(0.0, 127.0) as i8))
}

/// Fold's press and the tab's: folds a guide that shows; opens one that does not, beside the page where it fits
/// (kept for the page) and over it where it does not (for this visit).
pub fn turn(ctx: &Context, state: &mut GuiState, page: GuiPage, place: Place) {
    let over = Id::unique(OVER);
    match place {
        Place::Nowhere => return,
        Place::Over(_) => ctx.data_mut(|d| d.remove::<GuiPage>(over)),
        Place::Tab { fits: false, .. } => {
            ctx.data_mut(|d| d.insert_temp(over, page));
        }
        Place::Tab { .. } | Place::Strip(_) | Place::Side => {
            let open = matches!(place, Place::Tab { .. });
            state.prefs.settings.page_guides.insert(crate::gui::dispatch::page_id(page).to_string(), open);
            state.prefs.settings_dirty = true;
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
