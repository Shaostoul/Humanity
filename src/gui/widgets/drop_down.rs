//! A list that drops down under (or up over) the button that opens it (2026-12-06, the egui 0.32
//! step of the 0.31 to 0.38 upgrade). egui 0.32 rewrote its popups as `egui::Popup` and
//! deprecated the memory-held ones (`Memory::toggle_popup`, `popup_below_widget`) the app's
//! drop-downs used; this is the one place they are built now, laid out exactly as
//! `popup_below_widget` laid them out (at least as wide as the button, the rows stretched to the
//! list's width), so every list looks and closes as it did.

use egui::{Align, Id, Layout, Popup, PopupCloseBehavior, RectAlign, Response, Ui};

/// Show the list `id` under `button` (over it when `above`), opening and closing it when the
/// button is clicked; `close` says which clicks close it (a pick, or only a click outside). The
/// list's contents' return value while it is open. Open or close it from elsewhere with
/// `Popup::open_id`, `Popup::close_id` and `Popup::is_id_open` on the same `id`.
pub fn drop_down<R>(button: &Response, id: Id, above: bool, close: PopupCloseBehavior, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    drop_from(button, id, if above { RectAlign::TOP_START } else { RectAlign::BOTTOM_START }, close, add)
}

/// [`drop_down`], opening on the side `align` says (a button in a column at the window's side opens
/// its list beside the column).
pub fn drop_from<R>(button: &Response, id: Id, align: RectAlign, close: PopupCloseBehavior, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    Popup::from_toggle_button_response(button)
        .id(id)
        .align(align)
        .close_behavior(close)
        .layout(Layout::top_down_justified(Align::LEFT))
        .width(button.rect.width())
        .show(|ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .map(|r| r.inner)
}
