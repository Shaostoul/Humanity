//! The settings a page draws, by name (2026-12-24): every row drawn with `settings_row`, `toggle` or
//! `labeled_slider`, and every [`heading`], says its name and its place here while a page listens. Settings' "Find a setting"
//! (pages/settings/find.rs) reads them, so it finds whatever the page has with no second list of
//! settings to keep in step. On a page that does not listen nothing is kept.

use egui::{Context, Id, Rect, Response, RichText, Ui};

use crate::gui::theme::Theme;

/// One row, where it was drawn in this pass (window points).
#[derive(Debug, Clone, PartialEq)]
pub struct NamedRow {
    pub name: String,
    /// The group it stands in ([`super::fold`]), empty for none.
    pub fold: &'static str,
    pub rect: Rect,
}

/// The rows said since [`listen`]; None while no page listens.
type Heard = Option<Vec<NamedRow>>;

fn id() -> Id {
    Id::unique("hos_named_rows")
}

/// Listen from here on, with nothing heard yet.
pub fn listen(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp::<Heard>(id(), Some(Vec::new())));
}

/// What was drawn since the last call, in order. Goes on listening.
pub fn take(ctx: &Context) -> Vec<NamedRow> {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Heard>(id()).as_mut().map(std::mem::take).unwrap_or_default())
}

/// Stop: the rows drawn after this belong to another page.
pub fn stop(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp::<Heard>(id(), None));
}

/// The name over a setting that is more than one row (a list to choose from, a few buttons), heard like a row's.
pub fn heading(ui: &mut Ui, theme: &Theme, name: &str) -> Response {
    let words = ui.label(RichText::new(name).color(theme.text_secondary()).strong());
    note(ui, name, words.rect);
    words
}

/// Something with no row of its own (a round button and its words) says where it stands, so that the ? of its words
/// ([`super::setting_more`]) stands beside it. It is not found by its name.
pub fn beside(ui: &Ui, name: &str, rect: Rect) {
    // Asked for before the lock: both wait for the one data_mut holds.
    let (pass, fold) = (ui.ctx().cumulative_pass_nr(), super::fold::now(ui));
    ui.data_mut(|d| d.insert_temp(last_id(), Some((pass, NamedRow { name: name.to_string(), fold, rect }))));
}

fn last_id() -> Id {
    Id::unique("hos_named_row_last")
}

/// The row drawn last in this pass, once: what the words after it belong to.
pub(super) fn take_last(ui: &Ui) -> Option<NamedRow> {
    let last = ui.data_mut(|d| d.get_temp_mut_or_default::<Option<(u64, NamedRow)>>(last_id()).take());
    last.filter(|(pass, _)| *pass == ui.ctx().cumulative_pass_nr()).map(|(_, row)| row)
}

/// A row says itself (the widgets that draw one call it, and a page that lays out its own).
pub(crate) fn note(ui: &Ui, name: &str, rect: Rect) {
    super::finder::note(ui, name, rect);
    beside(ui, name, rect);
    let fold = super::fold::now(ui);
    ui.data_mut(|d| {
        if let Some(rows) = d.get_temp_mut_or_default::<Heard>(id()) {
            rows.push(NamedRow { name: name.to_string(), fold, rect });
        }
    });
}
