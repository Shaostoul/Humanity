//! MY CODE (2026-11-30; docs/design/chat-layout.md, "Finding and adding people"): the window that
//! lets someone add you. Two people standing together: one opens My code, the other points their
//! phone's camera at it (most phones' own camera apps read a QR code and open the link in it), or
//! the link is sent by any other means.
//!
//! What it shows, top to bottom: your name; one sentence on what to do; the QR code, as large as
//! the window allows; the link as text with Copy link; one line on what the code reveals (your
//! name and public key, never your messages) and that whoever opens it can only ask, you choose;
//! why there is no "new code" and what stops unwanted requests instead (Who can reach me, in
//! Settings > Safety, one button away); and, on a server with no public address, that the code
//! opens only on this computer or its home network. The link's format: people/add_link.rs.
//!
//! The QR texture is rebuilt only when the link changes, kept in egui's memory beside the link it
//! shows, and rebuilt every frame while reuse is turned off (CLAUDE.md, the reuse switch). The
//! window is a page window (`layers::window`, layer 40), fitted to a small screen. Whether it is
//! open lives in egui's memory for the run.

use egui::{Id, Vec2};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::{GuiPage, GuiState, ToastKind};

const OPEN_ID: &str = "chat_my_code_open";
const WINDOW_ID: &str = "chat_my_code";
/// The texture's name and the egui memory key holding it with the link it shows.
const QR_ID: &str = "chat_my_code_qr";
/// The largest the code is drawn, in points: about 7 cm on the operator's phone, easy to read
/// from an arm's length.
const QR_MOST: f32 = 300.0;

/// Open My code.
pub(crate) fn open(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(OPEN_ID), true));
}

/// Close My code (the phone's own Back, pages/menu/mod.rs `phone_back`). True when it was open.
pub(crate) fn close(ctx: &egui::Context) -> bool {
    let was = is_open(ctx);
    if was {
        ctx.data_mut(|d| d.insert_temp(Id::unique(OPEN_ID), false));
    }
    was
}

/// Whether My code is open.
pub(crate) fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::unique(OPEN_ID))).unwrap_or(false)
}

/// The My code button (the People list's top, the desktop's people column): opens the window.
pub(crate) fn button(ui: &mut egui::Ui, theme: &Theme) {
    if widgets::Button::primary(t("chat.people.my_code")).hint("chat.people.my_code_hint").show(ui, theme) {
        open(ui.ctx());
    }
}

/// The QR texture for `link`: the one kept in egui's memory when it shows this link (and reuse is
/// on), else a new one, kept.
fn qr_for(ctx: &egui::Context, link: &str) -> Option<egui::TextureHandle> {
    let id = Id::unique(QR_ID);
    if humanity_core::reuse::enabled() {
        if let Some((shown, tex)) = ctx.data(|d| d.get_temp::<(String, egui::TextureHandle)>(id)) {
            if shown == link {
                return Some(tex);
            }
        }
    }
    let tex = widgets::qr::texture(ctx, QR_ID, link)?;
    ctx.data_mut(|d| d.insert_temp(id, (link.to_string(), tex.clone())));
    Some(tex)
}

/// Draw My code while it is open.
pub(crate) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    use crate::gui::widgets::window_fit::Fitted;
    if !is_open(ctx) {
        return;
    }
    let mut close = false;
    let mut copy: Option<(String, bool)> = None;
    let mut to_safety = false;
    let mine = super::add_link::mine(state);
    let name = if state.profile.user_name.trim().is_empty() { t("chat.my_code.no_name").to_string() } else { state.profile.user_name.clone() };
    crate::gui::layers::window(ctx, Id::unique(WINDOW_ID), t("chat.my_code.title"), crate::gui::layers::Layer::PageFloat)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        // No title-bar X: it is 14 points, smaller than a finger (the phone sweep); Close is below.
        .show_fitted(ctx, |ui| {
            ui.set_max_width(QR_MOST + 2.0 * theme.spacing_md);
            let words = |ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32| {
                ui.add(egui::Label::new(egui::RichText::new(text).size(size).color(color)).wrap());
            };
            ui.vertical_centered(|ui| {
                crate::gui::widgets::emoji::label(ui, egui::RichText::new(&name).size(theme.font_size_heading).strong().color(theme.text_primary()));
            });
            if let Some((link, public)) = mine.clone() {
                words(ui, t("chat.my_code.how"), theme.font_size_body, theme.text_secondary());
                ui.add_space(theme.spacing_sm);
                if let Some(tex) = qr_for(ui.ctx(), &link) {
                    let side = ui.available_width().min(QR_MOST).max(120.0);
                    ui.vertical_centered(|ui| {
                        let img = ui.add(egui::Image::new(&tex).fit_to_exact_size(Vec2::splat(side)));
                        img.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, t("chat.my_code.qr_label")));
                        super::super::phone::note_drawn(ui.ctx(), "my_code_qr", img.rect);
                    });
                }
                ui.add_space(theme.spacing_sm);
                ui.add(egui::Label::new(egui::RichText::new(&link).monospace().size(theme.font_size_small).color(theme.text_secondary())).wrap());
                ui.add_space(theme.spacing_xs);
                if widgets::Button::primary(t("chat.my_code.copy")).hint("chat.my_code.copy_hint").full_width().show(ui, theme) {
                    copy = Some((link.clone(), public));
                }
                if !public {
                    ui.add_space(theme.spacing_xs);
                    words(ui, t("chat.my_code.not_public"), theme.font_size_small, theme.warning());
                }
            } else {
                words(ui, t("chat.my_code.no_link"), theme.font_size_body, theme.text_secondary());
            }
            ui.add_space(theme.spacing_sm);
            words(ui, t("chat.my_code.reveals"), theme.font_size_small, theme.text_muted());
            ui.add_space(theme.spacing_xs);
            words(ui, t("chat.my_code.no_new_code"), theme.font_size_small, theme.text_muted());
            if widgets::Button::secondary(t("chat.my_code.who_can_reach")).hint("chat.my_code.who_can_reach_hint").full_width().show(ui, theme) {
                to_safety = true;
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::ghost(t("common.close")).hint("chat.my_code.close_hint").full_width().show(ui, theme) {
                close = true;
            }
        });
    if let Some((link, public)) = copy {
        ctx.copy_text(link.clone());
        let now = ctx.input(|i| i.time);
        if public {
            state.toast(t("chat.my_code.copied"), ToastKind::Success, now);
        } else {
            state.notice(tf("chat.my_code.copied_private", &[("link", &link)]), now);
        }
    }
    if to_safety {
        state.prefs.settings.category = crate::gui::SettingsCategory::Safety;
        state.prefs.settings.scroll_to_section = Some(crate::gui::SettingsCategory::Safety);
        state.go(GuiPage::Settings, crate::gui::How::From);
        close = true;
    }
    if close {
        ctx.data_mut(|d| d.insert_temp(Id::unique(OPEN_ID), false));
    }
}
