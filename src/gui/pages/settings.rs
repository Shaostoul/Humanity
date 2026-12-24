//! Settings panel with sidebar navigation and category content panels.
//!
//! Categories: Account, Appearance, Notifications, Wallet, Audio,
//! Graphics, Controls, Privacy, Data, Updates.

use crate::net::http::RequestExt;
use egui::{Color32, Frame, RichText, CornerRadius, ScrollArea, Stroke, Vec2};
use crate::gui::widgets::TouchField;
use crate::gui::{GuiState, SettingsCategory, WalletNetwork};
use crate::gui::theme::Theme;
use crate::gui::widgets;

/// Settings > AI (2026-11-09, docs/design/embeddable-ai.md rung 1): "No AI is installed", Your
/// computer, and what each later AI choice will need.
pub(crate) mod ai;
/// Settings > Data > "Data folder": what the last update refreshed and kept (BUG-163 part 2).
/// Crate-wide for the phone sweep, which draws it without the process-wide list of files not used.
pub(crate) mod data_folder;
pub(crate) mod data_reload;
/// Settings > Data > "Map packs" (2026-12-09, docs/design/platforms.md S8): fetch or remove the map
/// packs ahead of time; the Planet view's offer draws its download line and buttons.
pub(crate) mod map_packs;
/// Settings > Data > Storage's switch to portable or per-user storage, copying on a worker thread
/// with a progress line (BUG-489).
mod storage_switch;
/// Settings > Account > "Open HumanityOS when I sign in to this computer" (2026-12-09), under Boot
/// page: the computer's own start-up entry, read and changed in place.
mod start_at_sign_in;
/// Settings > Data > Storage > Synced folders (2026-12-10, docs/design/synced-folders.md): folders
/// kept the same on all my devices, the ones my other devices offer, and adding one.
mod synced_folders;
/// Settings > Account > "Your key's fingerprint" (2026-11-21): the groups a person reads to an
/// owner who names them, from their own screen.
pub(crate) mod own_fingerprint;
/// Settings > Audio > Instruments (2026-11-06, docs/design/music.md rung 6): the instrument packs
/// that come with the app and the ones to download, the star catalog's way.
pub(crate) mod instruments;
#[cfg(test)]
mod instruments_tests;
/// Settings > Graphics > Furniture (2026-11-09, docs/design/simready-props.md): Furniture detail
/// with its measured memory and the hardware notice, and the furniture model packs.
mod furniture;
/// Settings > Graphics > Light and sky > Mirror reflections (2026-11-21, docs/design/mirrors.md).
mod mirrors;
/// Surface reflections (2026-12-22): its own file.
mod reflections;
/// Settings > Graphics > Garment textures (2026-11-10, docs/design/character-animation.md section
/// 16): the levels as data (512, 1K, 2K) with each one's video memory and download, and the notices.
pub(crate) mod garments;
/// Settings > Graphics (2026-11-10, docs/design/graphics-settings.md): every control there, each with
/// what you will see differently and what it costs on this computer (data/gui/graphics_settings.ron).
pub(crate) mod graphics;
#[cfg(test)]
mod graphics_tests;
/// Settings > Privacy > "Calls and voice rooms" (10p, 2026-10-22): Private, Direct, or Direct
/// also asking a public service, and who can see the person's address in each.
mod calls;
/// Settings > Credits, its first section (2026-11-14, LICENSING.md): HumanityOS's own licences, and
/// buttons to the licence map, the source code and the policy for the name.
mod own_licence;
/// Settings > Credits, its second section (2026-11-20): the notices of every package the program
/// links, read from THIRD-PARTY-NOTICES.txt beside it (scripts/gen-third-party-notices.js).
mod third_party;
/// Settings > Notifications (2026-10-30, docs/design/notifications.md): this device's choices, the
/// person's synced switches and quiet hours, and the muted list. `send_synced` and the mute menu
/// items are shared with the chat's DM cog and its Mute server / Mute room menus.
pub(crate) mod notifications;
/// Settings > Account > "Recovery through trusted people" (2026-10-20, was the Platform tab's
/// Recovery page; finished 2026-10-21): choosing trusted people, helping someone back in, and
/// asking for help on a new device. `recovery_net` is the work it runs on threads.
pub mod recovery;
pub mod recovery_net;
/// Settings > Audio > "Sound levels" (2026-11-06): the person's own level for each shipped sound,
/// with Play and Reset; `play_preview` is the engine's half of Play.
pub(crate) mod sound_levels;
/// Settings > Updates (moved here 2026-11-27, when the phone app began updating itself): "Look for
/// updates", what the updater has to say in the update line's own words, and the version picker.
mod updates;
use updates::draw_updates_content;
/// Settings > Updates, "Hold back a release" (2026-11-28, src/updater/hold.rs): on the computer that
/// holds the release key only, never at a phone's layout. Crate-wide for the phone sweep, which
/// draws the form itself in a phone's width (gui/phone_path_tests.rs).
pub(crate) mod release_hold;
#[cfg(test)]
mod identity_tests;

// Full-PQ: the web "import ECDH key" flow is gone. DMs are pure Kyber768
// derived from the BIP39 seed — identical on web and native with no manual
// key import, ever (that import existed only to bridge the old random
// per-browser ECDH key, the very thing that caused the cross-client bug).

/// Styling params for inline sliders (captured before mutable theme borrows).
struct SliderStyle {
    track_color: Color32,
    track_h: f32,
    thumb_r: f32,
    accent: Color32,
    accent_hover: Color32,
    font_sm: f32,
}

impl SliderStyle {
    fn from_theme(theme: &Theme) -> Self {
        Self {
            track_color: theme.slider_track(),
            track_h: theme.slider_track_height,
            thumb_r: theme.slider_thumb_radius,
            accent: theme.accent(),
            accent_hover: theme.accent_hover(),
            font_sm: theme.font_size_small,
        }
    }
}

/// Inline slider for the Widgets section where theme fields are mutably borrowed.
/// Pre-captured styling avoids borrow conflicts with &mut theme.field.
fn styled_slider(
    ui: &mut egui::Ui,
    style: &SliderStyle,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    label_color: Color32,
) -> bool {
    let min = *range.start();
    let max = *range.end();
    let mut changed = false;
    ui.horizontal(|ui| {
        // Fixed-width label column so every slider track starts at the SAME x.
        // Width alone is not enough: without pinning min == max, egui advances
        // the cursor by only the label's TEXT width, so short labels pulled
        // their track left and long ones pushed it right - the stair-stepping
        // the operator flagged twice (second time specifically here in Widgets,
        // which had this duplicate of the settings_row bug).
        // 170 points for the label where there is room, less on a narrow window (BUG-432, 2026-11-29: on
        // a phone the fixed 170 and a 200-point track ran past the screen), and the track the rest, short
        // of the value's few characters after it.
        let label_w = 170.0_f32.min(ui.available_width() * 0.45);
        ui.allocate_ui_with_layout(
            Vec2::new(label_w, ui.spacing().interact_size.y),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(label_w);
                ui.set_max_width(label_w);
                ui.add(egui::Label::new(RichText::new(label).color(label_color)).wrap());
            },
        );
        let desired_width = (ui.available_width() - 40.0).clamp(24.0, 200.0);
        // A finger's height on a phone (widgets/touch.rs), the knob's elsewhere; drawn on the centre line.
        let widget_height = (style.thumb_r * 2.0 + 4.0).max(crate::gui::widgets::touch::min(ui).y);
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(desired_width, widget_height),
            egui::Sense::click_and_drag(),
        );
        // A hint waiting from `with_hint` (the emoji outline's width) goes on the track; any other
        // track (Settings > Widgets' sizes) says what dragging it does.
        use crate::gui::widgets::Hint;
        let response = match crate::gui::widgets::hint::pending(ui) {
            Some(key) => response.hint(key),
            None => response.hint("settings.widgets.slider_hint"),
        };
        let old_val = *value;
        if response.dragged() || response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                let t = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                *value = min + t * (max - min);
            }
        }
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let cy = rect.center().y;
            let t = if (max - min).abs() < f32::EPSILON { 0.5 } else { (*value - min) / (max - min) };
            let tx = rect.left() + t * rect.width();
            let tr = CornerRadius::same((style.track_h / 2.0) as u8);
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(rect.left(), cy - style.track_h / 2.0), egui::pos2(rect.right(), cy + style.track_h / 2.0)),
                tr, style.track_color,
            );
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(rect.left(), cy - style.track_h / 2.0), egui::pos2(tx, cy + style.track_h / 2.0)),
                tr, style.accent,
            );
            let tc = if response.hovered() || response.dragged() { style.accent_hover } else { style.accent };
            painter.circle_filled(egui::pos2(tx, cy), style.thumb_r, tc);
        }
        changed = (*value - old_val).abs() > f32::EPSILON;
        let vt = if max <= 4.0 { format!("{:.1}", *value) } else { format!("{:.0}", *value) };
        ui.label(RichText::new(vt).color(label_color).size(style.font_sm));
    });
    changed
}

/// The Settings sections, in the sidebar's order, with their English names. Also what a How-to's go
/// step may open (pages/how_to.rs `app_pages`, by the section's id in lower case: "account", "data"),
/// and what the phone sweep names its scenes by (gui/phone_path_tests.rs). The words a person reads
/// are [`section_name`]'s, from data/i18n/.
pub const SECTIONS: &[(&str, SettingsCategory)] = &[
    ("Account", SettingsCategory::Account),
    ("Appearance", SettingsCategory::Appearance),
    ("Animations", SettingsCategory::Animations),
    ("Widgets", SettingsCategory::Widgets),
    ("Notifications", SettingsCategory::Notifications),
    ("Wallet", SettingsCategory::Wallet),
    ("Audio", SettingsCategory::Audio),
    ("Music", SettingsCategory::Music),
    ("Graphics", SettingsCategory::Graphics),
    ("Gameplay", SettingsCategory::Gameplay),
    ("Controls", SettingsCategory::Controls),
    ("Privacy", SettingsCategory::Privacy),
    ("Safety", SettingsCategory::Safety),
    ("Media", SettingsCategory::Media),
    ("AI", SettingsCategory::Ai),
    ("Data", SettingsCategory::Data),
    ("Updates", SettingsCategory::Updates),
    ("Credits", SettingsCategory::Credits),
];

/// A section's name in the person's language: the sidebar's, the narrow screen's list and each
/// section's heading. Where Settings already had the same words by key, that key.
pub(crate) fn section_name(cat: SettingsCategory) -> &'static str {
    use humanity_core::i18n::t;
    match cat {
        SettingsCategory::Account => t("settings.sections.account"),
        SettingsCategory::Appearance => t("settings.sections.appearance"),
        SettingsCategory::Animations => t("settings.sections.animations"),
        SettingsCategory::Widgets => t("settings.sections.widgets"),
        SettingsCategory::Notifications => t("settings.notifications"),
        SettingsCategory::Wallet => t("settings.sections.wallet"),
        SettingsCategory::Audio => t("settings.sections.audio"),
        SettingsCategory::Music => t("settings.music.title"),
        SettingsCategory::Graphics => t("settings.sections.graphics"),
        SettingsCategory::Gameplay => t("settings.sections.gameplay"),
        SettingsCategory::Controls => t("settings.sections.controls"),
        SettingsCategory::Privacy => t("settings.privacy"),
        SettingsCategory::Safety => t("settings.sections.safety"),
        SettingsCategory::Media => t("settings.sections.media"),
        SettingsCategory::Ai => t("settings.sections.ai"),
        SettingsCategory::Data => t("settings.sections.data"),
        SettingsCategory::Updates => t("settings.sections.updates"),
        SettingsCategory::Credits => t("settings.sections.credits"),
    }
}

/// The sections on a narrow screen: their names in one box across the top, a tap jumps to one (the
/// sidebar's job on a wider screen, and a step of the history the same way).
fn draw_sections_narrow(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    use crate::gui::widgets::Hint;
    ctx.root_ui(|root| egui::Panel::top("settings_sections_narrow")
        .frame(Frame::NONE
            .fill(theme.bg_sidebar())
            .inner_margin(egui::Margin::symmetric(8, 6))
            .stroke(Stroke::new(1.0_f32, theme.border())))
        .show(root, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("settings.sections_title")).size(theme.font_size_heading).color(theme.text_primary()));
                let current = section_name(state.prefs.settings.category);
                let mut chosen = None;
                egui::ComboBox::from_id_salt("settings_section_pick")
                    .selected_text(current)
                    .width(ui.available_width() - ui.spacing().item_spacing.x)
                    .show_ui(ui, |ui| {
                        for (_, cat) in SECTIONS {
                            if ui.selectable_label(state.prefs.settings.category == *cat, section_name(*cat)).hint("settings.section_option_hint").clicked() {
                                chosen = Some(*cat);
                            }
                        }
                    })
                    .response
                    .hint("settings.section_pick_hint");
                if let Some(cat) = chosen {
                    state.go_to(crate::gui::history::Place::settings(cat), crate::gui::How::Beside);
                }
            });
        }));
}

pub fn draw(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
    // On a phone held upright, or any window narrower than widgets::window_fit::SMALL points, the
    // sections are one list at the top instead of a column beside them, so each section gets the
    // whole width (2026-11-27, docs/design/phone-tester-path.md: at 412 points the column left the
    // sections about 200, and their words ran past the right edge).
    let narrow = ctx.content_rect().width() < crate::gui::widgets::window_fit::SMALL;
    if narrow {
        draw_sections_narrow(ctx, theme, state);
    }
    // Left sidebar: Table of Contents with jump links. Shown whenever the window is wide enough: since
    // egui 0.35 a collapsible panel can be dragged shut by its edge, but its open flag here is made
    // fresh each frame from the window's width, so a drag never hides it for good.
    let mut wide = !narrow;
    ctx.root_ui(|root| egui::Panel::left("settings_sidebar")
        .default_size(180.0)
        .min_size(140.0)
        .max_size(240.0)
        .frame(Frame::NONE
            .fill(theme.bg_sidebar())
            .inner_margin(egui::Margin::symmetric(8, 12))
            .stroke(Stroke::new(1.0_f32, theme.border())))
        .show_collapsible(root, &mut wide, |ui| {
            ui.label(RichText::new(humanity_core::i18n::t("settings.sections_title")).size(theme.font_size_heading).color(theme.text_primary()));
            ui.add_space(theme.spacing_md);

            let categories = SECTIONS;

            // The nav mirrors the section tints on the right: each item wears
            // its own section colour, and the active one gets the SAME animated
            // border as the main header nav (operator, 2026-08-12), driven by
            // the shared `channeling_color` (RGB cycle / solid / pulse / off,
            // set in Animations).
            let time = ui.ctx().input(|i| i.time) as f32;
            let attack_pulse = state.acting.attack_pulse_active;
            for (_, cat) in categories {
                let is_active = state.prefs.settings.category == *cat;
                let accent = section_accent(*cat, theme);
                // Inactive items wear their section colour; the active one goes
                // bright white so the animated border is the highlight.
                let text_color = if is_active { Color32::WHITE } else { accent };
                let a = accent;
                let bg = if is_active {
                    crate::gui::theme::translucent(a, 34)
                } else {
                    Color32::TRANSPARENT
                };
                let stroke = if is_active {
                    // Keep the border animating even while the menu is idle.
                    ui.ctx().request_repaint();
                    Stroke::new(
                        theme.nav_active_border_width,
                        crate::gui::pages::escape_menu::channeling_color(theme, time, attack_pulse, accent),
                    )
                } else {
                    Stroke::NONE
                };

                use crate::gui::widgets::Hint;
                let clicked = ui.add(egui::Button::new(
                    RichText::new(section_name(*cat)).size(theme.font_size_body).color(text_color),
                )
                .fill(bg)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(4))
                .min_size(Vec2::new(ui.available_width(), 28.0)))
                .hint("settings.section_option_hint")
                .clicked();
                if clicked {
                    // A section chosen is a step of the history (Back returns to the one before;
                    // scrolling to one is not a step: gui/history.rs).
                    state.go_to(crate::gui::history::Place::settings(*cat), crate::gui::How::Beside);
                }
            }
        }));

    // Right content area: all sections in one infinite scroll
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0))
        .show(root, |ui| {
            // A finger's flick keeps the page going, off with Reduce motion (widgets/fling.rs).
            let reduce = state.prefs.settings.reduce_motion;
            crate::gui::widgets::fling::vertical(ui, "settings_scroll", reduce, ScrollArea::vertical(), |ui| {
                    let visible_top = ui.clip_rect().top();
                    let mut section_rects: Vec<(SettingsCategory, egui::Rect)> = Vec::new();
                    let categories_order = [
                        SettingsCategory::Account,
                        SettingsCategory::Appearance,
                        SettingsCategory::Animations,
                        SettingsCategory::Widgets,
                        SettingsCategory::Notifications,
                        SettingsCategory::Wallet,
                        SettingsCategory::Audio,
                        SettingsCategory::Music,
                        SettingsCategory::Graphics,
                        SettingsCategory::Gameplay,
                        SettingsCategory::Controls,
                        SettingsCategory::Privacy,
                        SettingsCategory::Safety,
                        SettingsCategory::Media,
                        SettingsCategory::Ai,
                        SettingsCategory::Data,
                        SettingsCategory::Updates,
                    ];

                    for (i, cat) in categories_order.iter().enumerate() {
                        if i > 0 {
                            ui.add_space(theme.section_gap);
                        }

                        // Section heading text
                        let heading_text = section_name(*cat);

                        // Each section sits in a faint accent-tinted band with a
                        // coloured edge and a coloured title, so a long scroll
                        // reads as distinct areas instead of one wall of dark
                        // cards (operator, 2026-08-12). Accents come from
                        // existing theme tokens (see `section_accent`), so they
                        // stay editable and adjacent sections differ at a glance.
                        let accent = section_accent(*cat, theme);
                        let tint = crate::gui::theme::translucent(accent, 12);
                        let edge = crate::gui::theme::translucent(accent, 110);
                        let mut heading_rect = egui::Rect::NOTHING;
                        Frame::NONE
                            .fill(tint)
                            .corner_radius(CornerRadius::same(theme.border_radius as u8))
                            .stroke(Stroke::new(1.0_f32, edge))
                            .inner_margin(theme.card_padding)
                            .show(ui, |ui| {
                                let hr = ui.label(
                                    RichText::new(heading_text)
                                        .size(theme.font_size_title)
                                        .color(accent)
                                        .strong(),
                                );
                                heading_rect = hr.rect;
                                ui.add_space(theme.spacing_md);

                                match cat {
                                    SettingsCategory::Account => draw_account_content(ui, theme, state),
                                    SettingsCategory::Appearance => draw_appearance_content(ui, theme, state),
                                    SettingsCategory::Animations => draw_animations_content(ui, theme, state),
                                    SettingsCategory::Widgets => draw_widgets_content(ui, theme, state),
                                    SettingsCategory::Notifications => draw_notifications_content(ui, theme, state),
                                    SettingsCategory::Wallet => draw_wallet_content(ui, theme, state),
                                    SettingsCategory::Audio => draw_audio_content(ui, theme, state),
                                    SettingsCategory::Music => crate::gui::pages::settings_music::draw(ui, theme, state, accent),
                                    SettingsCategory::Graphics => graphics::draw_graphics_content(ui, theme, state),
                                    SettingsCategory::Gameplay => draw_gameplay_content(ui, theme, state),
                                    SettingsCategory::Controls => draw_controls_content(ui, theme, state),
                                    SettingsCategory::Privacy => draw_privacy_content(ui, theme, state),
                                    SettingsCategory::Safety => crate::gui::pages::safety::draw_safety_content(ui, theme, state, accent),
                                    SettingsCategory::Media => draw_media_content(ui, theme, state),
                                    SettingsCategory::Ai => ai::draw(ui, theme, state, accent),
                                    SettingsCategory::Data => draw_data_content(ui, theme, state),
                                    SettingsCategory::Updates => draw_updates_content(ui, theme, state),
                                    SettingsCategory::Credits => draw_credits_content(ui, theme, state),
                                }
                            });
                        section_rects.push((*cat, heading_rect));
                    }

                    // Handle scroll-to-section: held at the top while the page settles (BUG-450).
                    jump_to_section(ui, state, &section_rects);

                    // Track which section is currently visible for TOC highlight
                    let mut active_section = SettingsCategory::Account;
                    for (cat, rect) in &section_rects {
                        if rect.top() <= visible_top + 60.0 {
                            active_section = *cat;
                        }
                    }
                    state.prefs.settings.category = active_section;
                });
        }));
}

/// How many frames a jump to a section holds that section at the top while the page settles.
const SECTION_HOLD_FRAMES: u8 = 30;

/// JUMP TO A SECTION AND HOLD IT THERE A MOMENT (BUG-450, 2026-12-01: on the operator's phone My
/// code's "Who can reach me" opened Settings on another section, and only a second press landed on
/// Safety). The first frame Settings is drawn, egui lays it out twice and shows only the second pass
/// (a Grid drawn for the first time asks for that), and the sections above the one asked for go on
/// settling for a few frames after. Measured headless (chat/people/tests.rs): a jump made once, as
/// before, landed on Data; made once on a pass that is shown, on Media. So the section asked for is
/// put at the top on every frame for [`SECTION_HOLD_FRAMES`] (instantly, no glide while the page
/// moves under it), with a frame asked for each time so a phone drawing only on change keeps
/// drawing, and the person's first touch or scroll lets go of it at once.
fn jump_to_section(ui: &mut egui::Ui, state: &mut GuiState, section_rects: &[(SettingsCategory, egui::Rect)]) {
    let id = egui::Id::unique("settings_section_hold");
    let fresh = if ui.ctx().will_discard() { None } else { state.prefs.settings.scroll_to_section.take() };
    if let Some(target) = fresh {
        ui.ctx().data_mut(|d| d.insert_temp(id, (target, SECTION_HOLD_FRAMES)));
    }
    let Some((target, left)) = ui.ctx().data(|d| d.get_temp::<(SettingsCategory, u8)>(id)) else { return };
    // Not on the frame the jump is asked for: the tap that chose a section (the narrow section box,
    // whose press and release a phone can hand over in one frame) is not the person scrolling away.
    let person = fresh.is_none()
        && ui.input(|i| i.pointer.any_pressed() || i.events.iter().any(|e| matches!(e, egui::Event::MouseWheel { .. })));
    if person || left == 0 {
        ui.ctx().data_mut(|d| d.remove::<(SettingsCategory, u8)>(id));
        return;
    }
    if let Some((_, rect)) = section_rects.iter().find(|(c, _)| *c == target) {
        ui.scroll_to_rect_animation(*rect, Some(egui::Align::TOP), egui::style::ScrollAnimation::none());
    }
    ui.ctx().request_repaint();
    ui.ctx().data_mut(|d| d.insert_temp(id, (target, left - 1)));
}

/// Build a scannable QR texture for a device-link payload (widgets/qr.rs, which My code's QR shares).
/// Returns None if encoding fails (payload too large for any QR version, which the ~250-char backup
/// never is).
pub(crate) fn build_link_qr_texture(ctx: &egui::Context, payload: &str) -> Option<egui::TextureHandle> {
    crate::gui::widgets::qr::texture(ctx, "link_device_qr", payload)
}

/// Restore this device's account from a recovery phrase: the path of "Restore from Recovery
/// Phrase" below, shared since 2026-10-21 with Recovery through trusted people, which rebuilds the
/// phrase from the pieces a person's trusted people send back (settings/recovery.rs). The words
/// are checked (`seed_from_phrase`), the account is put on this device, the connection starts
/// again as it, and a passphrase to lock it here is asked for.
pub(crate) fn restore_from_phrase(state: &mut GuiState, phrase: &str) -> Result<(), String> {
    let privkey_bytes = crate::net::identity::seed_from_phrase(phrase)?.to_vec();
    // The 32 bytes are the identity's root: apply_pq_identity() derives the Dilithium3 chat
    // identity, the Kyber768 key and the wallet's address from them and forces the reconnect.
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&privkey_bytes);
    if let Some(ref mut ws) = state.chat.ws_client {
        ws.disconnect();
    }
    state.apply_pq_identity();
    state.chat.ws_status = humanity_core::i18n::t("settings.account.reconnecting").to_string();
    state.identity.identity_recovered = true;
    state.chat.history_fetched = false;
    // Prompt for passphrase to encrypt the recovered key
    state.identity.passphrase_needed = true;
    state.identity.passphrase_mode = crate::gui::PassphraseMode::SetNew;
    Ok(())
}

/// Does the line under Recover Identity say it failed? It begins with the failure's own words
/// (`settings.account.recover_error` with its reason left out), in whatever language is shown.
pub(crate) fn recover_failed(status: &str) -> bool {
    let prefix = humanity_core::i18n::tf("settings.account.recover_error", &[("reason", &"")]);
    !prefix.trim().is_empty() && status.starts_with(prefix.trim_end())
}

/// The identity on this device, as Settings, Account sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdentityOnDevice {
    /// None here: Generate New Identity, or restore one.
    None,
    /// Here, encrypted with its passphrase, and not unlocked since the app opened (the app opens
    /// locked unless the person chose Remember on this device). Never "None" (BUG-213).
    Locked,
    /// In memory: the recovery phrase can be shown, behind its gate.
    Unlocked,
}

pub(crate) fn identity_on_device(state: &GuiState) -> IdentityOnDevice {
    if state.identity.identity_keys.is_some() {
        IdentityOnDevice::Unlocked
    } else if !state.identity.encrypted_private_key.is_empty() {
        IdentityOnDevice::Locked
    } else {
        IdentityOnDevice::None
    }
}

/// Settings, Account for a locked identity: the same Reveal recovery phrase gate an unlocked one
/// has, and the right passphrase also unlocks it, through the passphrase prompt's own last steps
/// (`apply_unlock_outcome`), so it is typed once. The next frame draws the unlocked section, whose
/// gate shares this one's state ("seed_phrase") and so is open: the words show (covered, as always)
/// without asking again. While the protected setup is on, its PIN comes first, as it does for an
/// unlocked identity, so the order is the same either way: PIN, then passphrase.
fn draw_locked_identity(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    ui.label(RichText::new(t("settings.identity_locked")).color(theme.text_muted()).size(theme.font_size_small));
    ui.add_space(theme.spacing_xs);
    if let Some(lock) = crate::gui::pages::safety_protected::phrase_lock(state) {
        crate::gui::pages::safety_protected::draw_phrase_lock(ui, theme, state, &lock);
        return;
    }
    let (enc, salt, iters) = (state.identity.encrypted_private_key.clone(), state.identity.key_salt.clone(), state.identity.key_iterations);
    // The gate's check is a plain Fn: the seed it decrypts comes out through a cell.
    let opened = std::cell::RefCell::new(None);
    let lock = state.chat.section_locks.entry("seed_phrase".to_string()).or_default();
    widgets::lockable_gate(ui, theme, lock, t("settings.reveal_phrase"), |pass| {
        match crate::config::decrypt_private_key(&enc, &salt, pass, iters) {
            Ok(seed) => {
                // The documented 100k-to-600k vault migration, as the prompt's unlock does it.
                let reenc = if iters < crate::config::PBKDF2_ITERATIONS_NEW {
                    crate::config::encrypt_private_key(&seed, pass).ok()
                } else {
                    None
                };
                *opened.borrow_mut() = Some((seed, reenc));
                true
            }
            Err(_) => false,
        }
    });
    if let Some(outcome) = opened.into_inner() {
        // Never remembers: this gate shows no Remember tick, so a tick left from a skipped unlock
        // dialog must not store the seed here.
        let now = ui.ctx().input(|i| i.time);
        crate::gui::widgets::passphrase_modal::apply_unlock_outcome(state, Ok(outcome), false, now);
        ui.ctx().request_repaint();
    }
}

/// A faint accent per settings section (operator, 2026-08-12: "add a variety
/// of ever so faint colored backgrounds to the sections to more easily
/// differentiate what we're looking at").
///
/// Colours are drawn from the EXISTING theme tokens rather than new literals,
/// so every one stays editable in Appearance and the whole scheme restyles
/// from `theme.ron`. They are also chosen so that adjacent sections in the
/// scroll order differ (blue, purple, amber, blue, red, green, ...).
fn section_accent(cat: SettingsCategory, theme: &Theme) -> Color32 {
    match cat {
        SettingsCategory::Account => theme.info(),
        SettingsCategory::Appearance => theme.nav_sim(),
        SettingsCategory::Animations => theme.nav_dev(),
        SettingsCategory::Widgets => theme.nav_tools(),
        SettingsCategory::Notifications => theme.danger(),
        SettingsCategory::Wallet => theme.success(),
        SettingsCategory::Audio => theme.info(),
        SettingsCategory::Music => theme.nav_dev(),
        SettingsCategory::Graphics => theme.nav_sim(),
        SettingsCategory::Gameplay => theme.success(),
        SettingsCategory::Controls => theme.nav_tools(),
        SettingsCategory::Privacy => theme.warning(),
        SettingsCategory::Safety => theme.info(),
        SettingsCategory::Media => theme.nav_sim(),
        SettingsCategory::Ai => theme.nav_dev(),
        SettingsCategory::Data => theme.nav_settings(),
        SettingsCategory::Updates => theme.accent(),
        SettingsCategory::Credits => theme.info(),
    }
}

/// The sentence Settings > Account shows before the erase button about what the server keeps
/// after it (BUG-135; the relay's storage/erased_accounts.rs `erase_memory_sentence`, the same
/// words the web and the erase receipt use), or None when the active server has not sent its
/// number of days (`GuiState.identity.erase_memory_days`): a relay too old to have the setting
/// remembers nothing, and the page must not promise that it does (review finding 6).
pub(crate) fn erase_memory_note(days: Option<i64>) -> Option<String> {
    days.filter(|d| *d > 0).map(crate::relay::storage::erased_accounts::erase_memory_sentence)
}

#[cfg(test)]
mod erase_memory_note_tests {
    use super::erase_memory_note;
    use crate::gui::GuiState;

    /// Review finding 6: the days are read from the relay's own frame, never from the parsed
    /// settings (which fill a missing field with 30). A relay that did not send the field gets
    /// no sentence at all; one that did gets its own number.
    ///
    /// Seen red 2026-10-04 with the days taken from the parsed settings instead: "an older
    /// relay was promised to remember: Some(\"After the erase this server remembers for up to
    /// 30 days ...\")".
    #[test]
    fn a_server_that_did_not_send_the_days_gets_no_sentence() {
        let mut full = serde_json::to_value(crate::relay::storage::ServerSettings::default()).unwrap();
        let mut old = full.clone();
        let o = old.as_object_mut().unwrap();
        o.remove("erased_accounts_ttl_days");
        o.remove("erased_accounts_cap");
        let mut state = GuiState::default();
        state.on_server_settings_state(&serde_json::json!({ "type": "server_settings_state", "settings": old }));
        assert!(state.servers.server_settings.is_some(), "the older relay's settings still parse");
        let note = erase_memory_note(state.identity.erase_memory_days);
        assert!(note.is_none(), "an older relay was promised to remember: {note:?}");

        full["erased_accounts_ttl_days"] = serde_json::json!(12);
        state.on_server_settings_state(&serde_json::json!({ "type": "server_settings_state", "settings": full }));
        let note = erase_memory_note(state.identity.erase_memory_days).expect("a relay that sent its days gets the sentence");
        assert!(note.contains("for up to 12 days"), "{note}");
        assert!(erase_memory_note(Some(0)).is_none());
    }

    /// Review finding 14: the request for the settings goes out once the sign-in has completed,
    /// never before (the relay drops it then), and once per signed-in socket, whether or not
    /// they are already known (final review of 085441749, findings 1 and 2: asking only while
    /// unknown left a lost answer unasked for the session, and missed changes made while this
    /// app was offline; the `known` argument is gone).
    ///
    /// Seen red 2026-10-04 with the sign-in condition taken out: "asked before the sign-in
    /// completed: the relay drops it"; and with the old "only while unknown" rule: "a new
    /// sign-in did not ask because the settings were known".
    #[test]
    fn the_settings_are_asked_for_after_the_sign_in_and_once() {
        use crate::gui::connections::should_ask_server_settings as ask;
        assert!(!ask(false, false), "asked before the sign-in completed: the relay drops it");
        assert!(ask(true, false), "a new sign-in did not ask");
        assert!(!ask(true, true), "asked twice");
    }
}

/// The words under a remembering mode in Unlock on App Launch: where its secret goes on this
/// key store (`auto_unlock::mode_words`), and, when this phone already remembers with it, where
/// Android's key store said it keeps the sealing key (Android rung A1, 2026-11-20: a phone
/// without secure hardware says so, since it gives less than the words above promise).
fn mode_words(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &GuiState,
    mode: humanity_core::auto_unlock::AutoUnlockMode,
    kind: humanity_core::auto_unlock::KeyStoreKind,
    slot: humanity_core::auto_unlock::KeychainSlot,
) {
    use humanity_core::i18n::t;
    if let Some(key) = humanity_core::auto_unlock::mode_words(mode, kind) {
        ui.label(RichText::new(t(key)).color(theme.text_muted()).size(theme.font_size_small));
    }
    if state.identity.auto_unlock_mode != mode || state.profile.profile_public_key.is_empty() {
        return;
    }
    if let Some(info) = humanity_core::auto_unlock::key_info(slot, &state.profile.profile_public_key) {
        let p = info.protection;
        let kind = if p == humanity_core::platform::key_wrap::Protection::Software { widgets::AlertKind::Warning } else { widgets::AlertKind::Info };
        widgets::alert(ui, theme, kind, t(p.words_key()));
        // Whether Android refuses this key while the phone is locked, as this phone's key store
        // answered when it made the key: said per phone, never promised (Android 8 has no such
        // rule, and a phone may refuse it; the second review's D).
        let rule = if info.unlocked_only { widgets::AlertKind::Info } else { widgets::AlertKind::Warning };
        widgets::alert(ui, theme, rule, t(info.rule_words_key()));
    }
}

/// A brand-new account in place of the one on this device: its key, no name (the old one's is never
/// offered under the new key), its recovery phrase on screen, and a passphrase asked for to lock it.
pub(crate) fn replace_identity(state: &mut GuiState) {
    use humanity_core::i18n::t;
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&crate::net::identity::generate_new_seed());
    state.profile.user_name.clear();
    state.apply_pq_identity();
    state.prefs.settings.seed_phrase_visible = true;
    state.prefs.settings.seed_phrase_recovery_status = t("settings.account.generated_above").to_string();
    state.identity.passphrase_needed = true;
    state.identity.passphrase_mode = crate::gui::PassphraseMode::SetNew;
    // Drop the cached device-link QR so it rebuilds for the NEW identity.
    state.identity.link_device_qr = None;
    state.identity.link_device_qr_show = false;
}

pub(crate) fn draw_account_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::{t, t_marked, tf};
    use crate::gui::widgets::Hint;
    let accent = section_accent(SettingsCategory::Account, theme);

    // ── Your data: export + erase (sovereignty, 2026-08-23) ──
    widgets::subsection_header(ui, theme, accent, t("settings.account.your_data"), "");
    widgets::card(ui, theme, |ui| {
        // This used to say "download everything ... or erase it all". It was not
        // true in either half: the export named two tables that do not exist and
        // silently returned empty arrays for them, and the erase list was wider
        // than the export list. Both are fixed, but the copy stays specific
        // rather than absolute, because "everything" is a promise that quietly
        // breaks every time a table is added.
        widgets::glossary_words(ui, theme, t_marked("settings.account.export_note"), theme.font_size_small, theme.text_muted());
        let connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());
        // Wrapping (BUG-432, 2026-11-29): the button and the words beside it ran past a phone's edge,
        // the first thing on the Settings page to do so, and every row after it was laid out wider.
        ui.horizontal_wrapped(|ui| {
            if connected && widgets::Button::secondary(t("settings.account.export")).hint("settings.account.export_hint").show(ui, theme) {
                // POST /api/account/export, signed, on a worker thread. This was
                // a WebSocket request until 2026-09-06; the reply came back as
                // one broadcast message that every connected client's task
                // cloned before it was filtered down to us, against a 128 KB
                // socket ceiling. An export is a file download, so it is one.
                match (state.identity.identity_keys.clone(), state.servers.server_url.clone()) {
                    (Some(seed), server) if !server.is_empty() => {
                        let key = state.profile.profile_public_key.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(fetch_account_export_blocking(&server, &key, &seed));
                        });
                        state.identity.account_export_rx = Some(rx);
                        state.identity.account_export_status = t("settings.account.export_requesting").to_string();
                    }
                    _ => {
                        state.identity.account_export_status = t("settings.account.export_unlock_first").to_string();
                    }
                }
            }
            if !connected {
                ui.label(
                    egui::RichText::new(t("settings.account.connect_first"))
                        .color(theme.text_muted())
                        .size(theme.font_size_small),
                );
            }
        });
        // Collect the worker's result. try_recv so the UI never blocks; the
        // channel is dropped either way once an answer arrives.
        if let Some(rx) = &state.identity.account_export_rx {
            match rx.try_recv() {
                Ok(result) => {
                    state.identity.account_export_status = match result {
                        Ok(path) => tf("settings.account.export_saved", &[("path", &path)]),
                        Err(e) => tf("settings.account.export_failed", &[("reason", &e)]),
                    };
                    state.identity.account_export_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    state.identity.account_export_status = t("settings.account.export_thread_stopped").to_string();
                    state.identity.account_export_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if !state.identity.account_export_status.is_empty() {
            ui.label(
                egui::RichText::new(&state.identity.account_export_status)
                    .color(theme.text_secondary())
                    .size(theme.font_size_small),
            );
        }
        ui.add_space(theme.spacing_sm);
        widgets::body_hint(ui, theme, t("settings.account.erase_note"));
        ui.add_space(theme.spacing_sm);
        // Saying what SURVIVES is the part that was missing, and it is the part a
        // person is entitled to know before they press the button. The old copy
        // said "permanently" and listed `follows`, a table dropped 2026-08-24; the
        // next said reputation stayed, which the erase no longer keeps (BUG-279,
        // 2026-11-07). One text with the website's (`privacy.erase_what_stays`).
        widgets::body_hint(ui, theme, &humanity_core::i18n::t("privacy.erase_what_stays"));
        // What the server keeps AFTER the erase, with its real number of days (BUG-135, the
        // operator's option 2), said only when this server sent the number (`erase_memory_note`).
        if let Some(note) = erase_memory_note(state.identity.erase_memory_days) {
            widgets::body_hint(ui, theme, &note);
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.identity.account_delete_confirm_input).touch(ui)
                    .hint_text(t("settings.account.erase_confirm_placeholder"))
                    .desired_width(180.0),
            )
            .hint("settings.account.erase_confirm_hint");
            let armed = connected
                && !state.identity.account_delete_confirm_input.trim().is_empty()
                && state.identity.account_delete_confirm_input.trim() == state.profile.user_name;
            if armed
                && widgets::Button::danger(t("settings.account.erase")).hint("settings.account.erase_hint").show(ui, theme)
            {
                // With the withdrawal of the copy of their profile that other servers keep,
                // signed here, so the server takes it off its linked servers first (BUG-191).
                let typed = state.identity.account_delete_confirm_input.trim().to_string();
                let frame = crate::gui::pages::own_profile::erase_frame(state, &typed);
                if let Some(ref client) = state.chat.ws_client {
                    client.send(&frame.to_string());
                }
                state.identity.account_delete_confirm_input.clear();
            }
        });
    });
    ui.add_space(theme.spacing_md);

    // ── Identity: who you are (name, key, recovery phrase, device linking) ──
    widgets::subsection_header(ui, theme, accent, t("settings.account.identity"), "");
    widgets::card(ui, theme, |ui| {
        crate::gui::pages::own_name::draw(ui, theme, state);

        // The page the app opens on: the title screen (the default, 2026-12-11) or any page of the
        // menu's rows, named by the menu's own words (navigation::Menu::boot_pages).
        widgets::form_row(ui, theme, humanity_core::i18n::t("settings.boot_page"), |ui| {
            use crate::gui::widgets::Hint;
            let menu = crate::gui::navigation::menu();
            let choices = menu.boot_pages();
            // A page written into config.json by hand that is not a choice shows its id.
            let current = choices
                .iter()
                .find(|b| b.page == state.shell.default_page)
                .map(|b| humanity_core::i18n::t_dyn(&b.label).to_string())
                .unwrap_or_else(|| crate::gui::dispatch::page_id(state.shell.default_page).to_string());
            egui::ComboBox::from_id_salt("boot_page_combo")
                .selected_text(current)
                .width(240.0)
                .show_ui(ui, |ui| {
                    for b in &choices {
                        if ui.selectable_value(&mut state.shell.default_page, b.page, humanity_core::i18n::t_dyn(&b.label)).hint("settings.boot_page_hint").changed() {
                            state.save_settings();
                        }
                    }
                })
                .response
                .hint("settings.boot_page_hint");
        });
        // When the computer opens it at all: the start-up entry (2026-12-09).
        start_at_sign_in::row(ui, theme, state);

        widgets::form_row(ui, theme, t("settings.account.public_key"), |ui| {
            let key_display = if state.profile.profile_public_key.is_empty() {
                t("settings.account.no_key").to_string()
            } else if state.profile.profile_public_key.len() > 16 {
                format!("{}…{}", humanity_core::text::prefix(&state.profile.profile_public_key, 8), humanity_core::text::suffix(&state.profile.profile_public_key, 8))
            } else {
                state.profile.profile_public_key.clone()
            };
            // Monospace: a public key is read character by character when
            // someone verifies it against another screen.
            ui.label(RichText::new(&key_display).monospace().color(theme.text_muted()).size(theme.font_size_small));
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("common.copy")).hint("settings.account.copy_key_hint").show(ui, theme) {
                ui.ctx().copy_text(state.profile.profile_public_key.clone());
            }
        });
        own_fingerprint::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);

        // Full-PQ: there is no DM-key UI. The Kyber768 DM key (and the
        // Dilithium3 identity) derive deterministically from the seed
        // phrase below — identical on every device, nothing to copy or
        // import. The old "ECDH public / Import JSON" panel was removed.

        // Account & recovery phrase
        ui.label(RichText::new(t("settings.account.phrase_heading")).color(theme.text_secondary()).strong());
        ui.add_space(theme.spacing_xs);

        // What is on this device decides what this section offers (BUG-213). An identity that is
        // here but LOCKED (encrypted, its passphrase not typed since the app opened, which is how
        // the app opens by default) used to be shown as "no identity" with Generate New Identity,
        // whose passphrase prompt then encrypted the NEW key over the real one and saved it.
        let on_device = identity_on_device(state);
        if on_device == IdentityOnDevice::Locked {
            draw_locked_identity(ui, theme, state);
        } else if on_device == IdentityOnDevice::None {
            // No identity on this device — let the user CREATE one. This
            // is the primitive native was missing entirely (web had it):
            // without it a first-time native user can never get a seed.
            widgets::glossary_words(ui, theme, t_marked("settings.account.no_identity_note"), theme.font_size_small, theme.text_muted());
            ui.add_space(theme.spacing_xs);
            if widgets::Button::primary(t("settings.account.generate")).hint("settings.account.generate_hint").show(ui, theme) {
                let seed = crate::net::identity::generate_new_seed();
                state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
                // Derive Dilithium+Kyber + reconnect to advertise it.
                state.apply_pq_identity();
                state.prefs.settings.seed_phrase_visible = true;
                state.prefs.settings.seed_phrase_recovery_status = t("settings.account.generated_below").to_string();
                // Prompt to encrypt the new seed with a passphrase.
                state.identity.passphrase_needed = true;
                state.identity.passphrase_mode = crate::gui::PassphraseMode::SetNew;
            }
            if !state.prefs.settings.seed_phrase_recovery_status.is_empty() {
                ui.add_space(theme.spacing_xs);
                ui.label(RichText::new(&state.prefs.settings.seed_phrase_recovery_status).color(theme.success()).size(theme.font_size_small));
            }
        } else {
            widgets::glossary_words(ui, theme, t_marked("settings.account.phrase_note"), theme.font_size_small, theme.text_muted());
            ui.add_space(theme.spacing_xs);

            // Passphrase-gated reveal (v0.356). The seed is your account's master
            // key, so showing it now requires RE-ENTERING the vault passphrase —
            // it can no longer be revealed from an unlocked-but-unattended screen
            // with one click. Re-locks on Lock / restart. If no passphrase vault
            // exists yet (a just-generated seed not encrypted yet), fall back to
            // the plain show/hide so the user can still write down their words.
            let enc = state.identity.encrypted_private_key.clone();
            let salt = state.identity.key_salt.clone();
            let iters = state.identity.key_iterations;
            // Step G: while the protected setup is on, showing the phrase needs its PIN first,
            // because whoever has the phrase can change the PIN (10h, "Forgot the PIN?"). The
            // locked button and its line are the preset's words (`show_phrase`, `phrase_needs_pin`).
            let phrase_lock = crate::gui::pages::safety_protected::phrase_lock(state);
            let reveal = if let Some(lock) = &phrase_lock {
                crate::gui::pages::safety_protected::draw_phrase_lock(ui, theme, state, lock);
                false
            } else if !enc.is_empty() && !salt.is_empty() {
                let lock = state.chat.section_locks.entry("seed_phrase".to_string()).or_default();
                widgets::lockable_gate(ui, theme, lock, t("settings.reveal_phrase"), |pass| {
                    crate::config::decrypt_private_key(&enc, &salt, pass, iters).is_ok()
                })
            } else {
                // No passphrase vault yet (a just-made identity): the box is shown, and the
                // words in it stay covered until the person shows them (phrase_cover).
                true
            };
            if reveal {
                ui.add_space(theme.spacing_xs);
                // Render the REAL phrase from the in-memory seed (this was
                // previously a stub that always said "not generated yet").
                let phrase = state.identity.identity_keys.as_ref()
                    .map(|keys| keys.recovery_phrase())
                    .unwrap_or_else(|| t("settings.account.no_phrase").to_string());
                // Recovery-phrase box: a warm wash of the warning token (it holds the
                // single most dangerous string in the app), derived from the token
                // via alpha rather than a hardcoded brown.
                let w = theme.warning();
                egui::Frame::NONE
                    .fill(crate::gui::theme::translucent(w, 40))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(8.0)
                    .stroke(Stroke::new(1.0_f32, theme.warning()))
                    .show(ui, |ui| {
                        // MONOSPACE and numbered in columns, by the same widget the first run
                        // uses (pages/title.rs), and that is a safety requirement rather than
                        // a style choice: these 24 words are the one string a person copies by
                        // hand, and a proportional face packs them so the eye loses its place
                        // (docs/design/typography.md).
                        // Covered until the person shows them, every time this opens
                        // (widgets/phrase_cover.rs, 2026-10-16: livestreams, public places).
                        let shown = widgets::phrase_cover::words(ui, theme, "settings_phrase", &phrase);
                        // Copy only while the words are shown (BUG-214): covered, a stray click
                        // would put them on the clipboard, which the cover's hold prevents.
                        if shown {
                            ui.add_space(theme.spacing_xs);
                            if widgets::Button::secondary(t("common.copy")).hint("settings.account.copy_phrase_hint").show(ui, theme) {
                                ui.ctx().copy_text(phrase.clone());
                            }
                        }
                    });
            }

            // ── Link a Device (v0.838) ──
            // Standalone + discoverable. In v0.837 this QR lived INSIDE the
            // seed-words reveal above, so it was invisible until you unlocked the
            // seed and nobody found it. It is now its own labelled action with its
            // OWN passphrase gate (the QR encodes your seed, so it must still be
            // gated). A phone scans it to bring this identity onto it.
            ui.add_space(theme.spacing_lg);
            ui.label(RichText::new(t("settings.account.link_heading")).color(theme.text_secondary()).strong());
            ui.add_space(theme.spacing_xs);
            // The phone app scans it on its first screen since 2026-12-08 (gui/scan/, gap C11 (c)).
            ui.label(RichText::new(humanity_core::i18n::t("settings.link_device_how")).color(theme.text_muted()).size(theme.font_size_small));
            ui.add_space(theme.spacing_xs);
            // Step G: the QR carries the seed, from which the recovery phrase follows, so while the
            // protected setup is on it needs the PIN exactly as the phrase does (the same gate and
            // the same flag; the web chat gates its device-link code the same way).
            let qr_lock = crate::gui::pages::safety_protected::phrase_lock(state);
            let qr_reveal = if let Some(lock) = &qr_lock {
                crate::gui::pages::safety_protected::draw_phrase_lock(ui, theme, state, lock);
                false
            } else if !enc.is_empty() && !salt.is_empty() {
                let lock = state.chat.section_locks.entry("link_device_qr".to_string()).or_default();
                widgets::lockable_gate(ui, theme, lock, t("settings.account.link_show_gate"), |pass| {
                    crate::config::decrypt_private_key(&enc, &salt, pass, iters).is_ok()
                })
            } else {
                let words = if state.identity.link_device_qr_show { t("settings.account.link_hide") } else { t("settings.account.link_show") };
                if widgets::Button::secondary(words).hint("settings.account.link_toggle_hint").show(ui, theme) {
                    state.identity.link_device_qr_show = !state.identity.link_device_qr_show;
                    if !state.identity.link_device_qr_show { state.identity.link_device_qr = None; }
                }
                state.identity.link_device_qr_show
            };
            if qr_reveal {
                // Encode a fragment URL (not raw JSON): a system camera then
                // NAVIGATES to the chat page instead of searching the seed. See
                // net::identity::device_link_url.
                let payload = state.identity.identity_keys.as_ref()
                    .map(|keys| keys.device_link_url(&state.profile.user_name));
                match payload {
                    Some(payload) => {
                        let stale = match &state.identity.link_device_qr {
                            Some((p, _)) => *p != payload,
                            None => true,
                        };
                        if stale {
                            state.identity.link_device_qr = build_link_qr_texture(ui.ctx(), &payload)
                                .map(|tex| (payload.clone(), tex));
                        }
                        if let Some((_, tex)) = &state.identity.link_device_qr {
                            ui.add_space(theme.spacing_xs);
                            // The code carries the account: covered until shown, like the words.
                            let side = tex.resolution_vec2().x;
                            widgets::phrase_cover::code(ui, theme, "link_device_qr", side, |ui| {
                                ui.image(egui::load::SizedTexture::from_handle(tex));
                            });
                            ui.add_space(theme.spacing_xs);
                            ui.label(RichText::new(t("settings.account.link_warning")).color(theme.warning()).size(theme.font_size_small));
                        } else {
                            ui.label(RichText::new(t("settings.account.qr_failed")).color(theme.text_muted()).size(theme.font_size_small));
                        }
                    }
                    None => {
                        ui.label(RichText::new(t("settings.account.qr_impossible")).color(theme.text_muted()).size(theme.font_size_small));
                    }
                }
            }

            // ── Replace Identity (v0.842) ──
            // Generate a fresh identity that REPLACES the current one. The
            // "Generate New Identity" button (above) only renders when the device
            // has NO identity yet, so once you have one -- which is everyone after
            // first run -- there was no in-app way to ROTATE, e.g. away from a
            // compromised/exposed key. Two-click confirm since it replaces the key.
            ui.add_space(theme.spacing_lg);
            ui.label(RichText::new(t("settings.account.replace_heading")).color(theme.text_secondary()).strong());
            ui.add_space(theme.spacing_xs);
            ui.label(RichText::new(t("settings.account.replace_note")).color(theme.text_muted()).size(theme.font_size_small));
            ui.add_space(theme.spacing_xs);
            let regen_id = egui::Id::unique("regen_identity_confirm");
            let regen_confirming = ui.ctx().data(|d| d.get_temp::<bool>(regen_id).unwrap_or(false));
            if !regen_confirming {
                if widgets::Button::secondary(t("settings.account.replace")).hint("settings.account.replace_hint").show(ui, theme) {
                    ui.ctx().data_mut(|d| d.insert_temp(regen_id, true));
                }
            } else {
                ui.label(RichText::new(t("settings.account.replace_confirm_note")).color(theme.warning()).size(theme.font_size_small));
                ui.add_space(theme.spacing_xs);
                if widgets::Button::primary(t("settings.account.replace_yes")).hint("settings.account.replace_yes_hint").show(ui, theme) {
                    replace_identity(state);
                    ui.ctx().data_mut(|d| d.insert_temp(regen_id, false));
                }
                if widgets::Button::secondary(t("common.cancel")).hint("settings.account.replace_cancel_hint").show(ui, theme) {
                    ui.ctx().data_mut(|d| d.insert_temp(regen_id, false));
                }
            }
        }

        ui.add_space(theme.spacing_lg);

        // ── Restore from Recovery Phrase ──
        ui.label(RichText::new(t("settings.account.restore_heading")).color(theme.text_secondary()).strong());
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("settings.account.restore_note")).color(theme.text_muted()).size(theme.font_size_small));
        if on_device != IdentityOnDevice::None {
            // A restore puts the phrase's identity in place of this one, locked or not.
            ui.label(RichText::new(t("settings.restore_replaces")).color(theme.warning()).size(theme.font_size_small));
        }
        ui.add_space(theme.spacing_xs);

        let words = if state.prefs.settings.seed_phrase_show_recover { t("settings.account.restore_cancel") } else { t("settings.account.restore_open") };
        if widgets::Button::secondary(words).hint("settings.account.restore_toggle_hint").show(ui, theme) {
            state.prefs.settings.seed_phrase_show_recover = !state.prefs.settings.seed_phrase_show_recover;
            state.prefs.settings.seed_phrase_recovery_status.clear();
        }

        if state.prefs.settings.seed_phrase_show_recover {
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(t("settings.account.restore_enter")).color(theme.text_secondary()).size(theme.font_size_small));
            ui.add_space(theme.spacing_xs);

            // TextEdit takes no RichText, so monospace is selected with
            // .font(). Typing 24 recovery words is the highest-stakes text
            // entry in the product and it belongs in a face where the
            // letterforms separate.
            let phrase_box = crate::gui::visible_area::add_kept(ui, egui::TextEdit::multiline(&mut state.prefs.settings.seed_phrase_input)
                .font(egui::FontId::monospace(theme.font_size_small))
                .desired_width(ui.available_width())
                .desired_rows(3)
                .hint_text(t("settings.account.restore_placeholder")))
                .hint("settings.account.restore_box_hint");
            // On a phone, a keyboard with no suggestions that learns nothing (BUG-461).
            crate::gui::text_input::mark_private(ui.ctx(), phrase_box.id);
            // Above a phone's keyboard, and the words numbered under it (2026-11-22).
            crate::gui::visible_area::keep_in_view(ui, &phrase_box);
            widgets::phrase_typed::numbered(ui, theme, "settings_restore", &state.prefs.settings.seed_phrase_input);

            ui.add_space(theme.spacing_sm);

            if widgets::Button::primary(t("settings.account.recover")).hint("settings.account.recover_hint").show(ui, theme) {
                let phrase = state.prefs.settings.seed_phrase_input.trim().to_string();
                match restore_from_phrase(state, &phrase) {
                    Ok(()) => {
                        let key = format!(
                            "{}…{}",
                            humanity_core::text::prefix(&state.profile.profile_public_key, 8),
                            humanity_core::text::suffix(&state.profile.profile_public_key, 8)
                        );
                        state.prefs.settings.seed_phrase_recovery_status = tf("settings.account.recovered", &[("key", &key)]);
                        // Clear the input
                        state.prefs.settings.seed_phrase_input.clear();
                        state.prefs.settings.seed_phrase_show_recover = false;
                    }
                    Err(e) => {
                        state.prefs.settings.seed_phrase_recovery_status = tf("settings.account.recover_error", &[("reason", &e)]);
                    }
                }
            }

            if !state.prefs.settings.seed_phrase_recovery_status.is_empty() {
                ui.add_space(theme.spacing_xs);
                let color = if recover_failed(&state.prefs.settings.seed_phrase_recovery_status) {
                    theme.danger()
                } else {
                    theme.success()
                };
                // Fixed-width: it names the key just restored, to be compared letter by letter (BUG-624).
                ui.label(RichText::new(&state.prefs.settings.seed_phrase_recovery_status).monospace().color(color).size(theme.font_size_small));
            }
        }
    });

    ui.add_space(theme.spacing_md);

    // ── Security: how the key is protected at rest and at launch ──
    widgets::subsection_header(ui, theme, accent, t("settings.account.security"), "");

    // Change Passphrase section
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("settings.account.key_heading")).color(theme.text_secondary()).strong());
        ui.add_space(theme.spacing_xs);

        if !state.identity.encrypted_private_key.is_empty() && state.identity.identity_keys.is_some() {
            // Key is encrypted AND unlocked
            widgets::glossary_words(ui, theme, t_marked("settings.account.key_unlocked"), theme.font_size_small, theme.text_muted());
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("settings.account.change_passphrase")).hint("settings.account.change_passphrase_hint").show(ui, theme) {
                state.identity.passphrase_needed = true;
                state.identity.passphrase_mode = crate::gui::PassphraseMode::Change;
                state.identity.passphrase_status.clear();
            }
        } else if !state.identity.encrypted_private_key.is_empty() && state.identity.identity_keys.is_none() {
            // Key is encrypted but NOT unlocked (limited mode)
            widgets::glossary_words(ui, theme, t_marked("settings.account.key_locked"), theme.font_size_small, theme.warning());
            ui.add_space(theme.spacing_sm);
            if widgets::Button::primary(t("settings.account.unlock_key")).hint("settings.account.unlock_key_hint").show(ui, theme) {
                state.identity.passphrase_needed = true;
                state.identity.passphrase_mode = crate::gui::PassphraseMode::Unlock;
                state.identity.passphrase_status.clear();
            }
        } else if state.identity.identity_keys.is_some() {
            // In memory and never encrypted, so never saved (from_gui_state writes no plain key,
            // and the keychain is read at launch only beside an encrypted one): say so plainly.
            ui.label(RichText::new(humanity_core::i18n::t("settings.key_not_kept"))
                .color(theme.warning()).size(theme.font_size_small));
            ui.add_space(theme.spacing_sm);
            if widgets::Button::primary(t("settings.account.set_passphrase")).hint("settings.account.set_passphrase_hint").show(ui, theme) {
                state.identity.passphrase_needed = true;
                state.identity.passphrase_mode = crate::gui::PassphraseMode::SetNew;
                state.identity.passphrase_status.clear();
            }
        } else {
            ui.label(RichText::new(t("settings.account.no_key_loaded"))
                .color(theme.text_muted()).size(theme.font_size_small));
        }
    });

    // ── v0.278.0: Auto-unlock on app launch ────────────────────────────
    // Three opt-in modes that coexist alongside the always-available
    // passphrase. UI mirrors the auto_unlock::AutoUnlockMode enum.
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("settings.account.unlock_heading")).color(theme.text_secondary()).strong());
        ui.add_space(theme.spacing_xs);
        widgets::glossary_words(ui, theme, t_marked("settings.account.unlock_note"), theme.font_size_small, theme.text_muted());
        ui.add_space(theme.spacing_sm);

        let current = state.identity.auto_unlock_mode;
        use humanity_core::auto_unlock::AutoUnlockMode;
        use crate::gui::widgets::passphrase_modal as unlock;
        // A switch or forget that did not fully happen says so below, by key (the details are in
        // the log): every switch goes through set_unlock_mode (BUG-335), which keeps the words in
        // state.unlock_alert, as start-up does for a leftover it still could not forget.

        // Mode 1: Always prompt
        let mut sel_always = current == AutoUnlockMode::AlwaysPrompt;
        if ui.radio_value(&mut sel_always, true, t("settings.account.always_ask")).hint("settings.account.always_ask_hint").clicked() {
            // Switching INTO AlwaysPrompt: forget every remembered secret and the PIN blob, so
            // nothing the person thinks they revoked stays behind; a failure is said, not dropped.
            // Clicked when already chosen, it forgets again (the retry the alert offers).
            let _ = unlock::set_unlock_mode(state, AutoUnlockMode::AlwaysPrompt, None, None);
        }
        ui.label(RichText::new(t("settings.account.always_ask_note"))
            .color(theme.text_muted()).size(theme.font_size_small));
        ui.add_space(theme.spacing_xs);

        // The key store the two modes below remember with: the computer's own, or on a phone
        // (Android rung A1, 2026-11-20) Android's key store, which seals the same secret instead
        // of keeping it (humanity_core::auto_unlock::KeyStoreKind). The words follow what the
        // pages show, so the phone preview shows a phone's.
        use humanity_core::auto_unlock::{KeyStoreKind, KeychainSlot};
        let kind = KeyStoreKind::for_view(humanity_core::platform::device::phone());

        // Mode 2: Remember on this device (Keychain)
        let sel_keychain = current == AutoUnlockMode::Keychain;
        let key_locked = state.identity.identity_keys.is_none();
        let resp = ui.add_enabled(
            !key_locked, // can only enable Keychain when seed is in memory
            egui::RadioButton::new(sel_keychain, t("settings.account.remember")),
        )
        .hint("settings.account.remember_hint");
        if resp.clicked() && !sel_keychain {
            // Switching INTO Keychain. Need the seed in memory; stash it (a Quick PIN set up
            // before is forgotten with it).
            if let Some(ref kb) = state.identity.identity_keys {
                if !state.profile.profile_public_key.is_empty() {
                    let mut seed = *kb.secret();
                    // A failure is said on the screen, not only in the log (state.unlock_alert,
                    // below): on a phone Android's key store can refuse in ways a desktop's never
                    // does. A sentence by key, never the error's own text (a phone's can be a Java
                    // stack trace).
                    let _ = unlock::set_unlock_mode(state, AutoUnlockMode::Keychain, Some(&seed), None);
                    humanity_core::platform::key_wrap::wipe(&mut seed);
                }
            }
        }
        if let Some(key) = state.identity.unlock_alert {
            widgets::alert(ui, theme, widgets::AlertKind::Warning, humanity_core::i18n::t(key));
            if key == "unlock.forget_failed" {
                // The retry: forget again what the modes not chosen still keep (no secret needed).
                let again = widgets::hint::with_hint(ui, "unlock.try_again_hint", |ui| {
                    widgets::secondary_button(ui, theme, humanity_core::i18n::t("unlock.try_again"))
                });
                if again {
                    let _ = unlock::forget_other_modes(state);
                }
            }
        }
        if key_locked && current != AutoUnlockMode::Keychain {
            ui.label(RichText::new(t("settings.account.unlock_first"))
                .color(theme.text_muted()).size(theme.font_size_small));
        } else {
            mode_words(ui, theme, state, AutoUnlockMode::Keychain, kind, KeychainSlot::Seed);
        }
        ui.add_space(theme.spacing_xs);

        // Mode 3: Quick PIN
        let sel_pin = current == AutoUnlockMode::KeychainPin;
        let resp_pin = ui.add_enabled(
            !key_locked,
            egui::RadioButton::new(sel_pin, t("settings.account.quick_pin")),
        )
        .hint("settings.account.quick_pin_hint");
        if resp_pin.clicked() && !sel_pin {
            // Switching INTO KeychainPin: open the PinSetup modal so
            // the user can pick a PIN. Mode flips only after a
            // successful setup (the modal's "Set PIN" handler).
            state.identity.passphrase_needed = true;
            state.identity.passphrase_mode = crate::gui::PassphraseMode::PinSetup;
            state.identity.pin_status.clear();
            state.identity.pin_input.clear();
            state.identity.pin_confirm.clear();
        }
        let _ = sel_pin;
        if key_locked && current != AutoUnlockMode::KeychainPin {
            ui.label(RichText::new(t("settings.account.unlock_first"))
                .color(theme.text_muted()).size(theme.font_size_small));
        } else {
            mode_words(ui, theme, state, AutoUnlockMode::KeychainPin, kind, KeychainSlot::DeviceKey);
        }

        ui.add_space(theme.spacing_sm);

        // PIN management buttons, only relevant in KeychainPin mode
        if current == AutoUnlockMode::KeychainPin {
            ui.horizontal(|ui| {
                if widgets::Button::secondary(t("settings.account.change_pin")).hint("settings.account.change_pin_hint").show(ui, theme) {
                    state.identity.passphrase_needed = true;
                    state.identity.passphrase_mode = crate::gui::PassphraseMode::PinChange;
                    state.identity.pin_status.clear();
                    state.identity.pin_old_input.clear();
                    state.identity.pin_input.clear();
                    state.identity.pin_confirm.clear();
                }
            });
        }

        // How long the base service keeps the identity unlocked once it is unlocked
        // (docs/design/base-service.md, rung 1 piece 1c; the operator's answer 4, "Default until
        // sign-out"), saved as config.json's `lock_after_minutes` and read by src/base/unlock.rs. A
        // desktop's: a phone runs no base service.
        #[cfg(not(target_os = "android"))]
        {
            /// The time first offered when the person picks "For a time I choose".
            const FIRST_MINUTES: u32 = 30;
            ui.add_space(theme.spacing_md);
            ui.label(RichText::new(t("settings.account.keep_unlocked")).color(theme.text_secondary()).strong());
            ui.add_space(theme.spacing_xs);
            widgets::glossary_words(ui, theme, t_marked("settings.account.keep_unlocked_note"), theme.font_size_small, theme.text_muted());
            ui.add_space(theme.spacing_sm);
            let mut until_sign_out = state.identity.lock_after_minutes == 0;
            if ui.radio_value(&mut until_sign_out, true, t("settings.account.keep_until_sign_out")).hint("settings.account.keep_until_sign_out_hint").clicked() {
                state.identity.lock_after_minutes = 0;
                state.prefs.settings_dirty = true;
            }
            if ui.radio_value(&mut until_sign_out, false, t("settings.account.keep_for_minutes")).hint("settings.account.keep_for_minutes_hint").clicked() && state.identity.lock_after_minutes == 0 {
                state.identity.lock_after_minutes = FIRST_MINUTES;
                state.prefs.settings_dirty = true;
            }
            if state.identity.lock_after_minutes > 0 {
                ui.horizontal(|ui| {
                    // Up to a week by dragging; config.json takes any number of minutes, which this
                    // row shows as it is until the person drags it.
                    if ui.add(egui::DragValue::new(&mut state.identity.lock_after_minutes).range(1..=10_080).clamp_existing_to_range(false).speed(1.0)).hint("settings.account.keep_minutes_hint").changed() {
                        state.prefs.settings_dirty = true;
                    }
                    ui.label(RichText::new(t("settings.account.keep_minutes_label")).color(theme.text_secondary()));
                });
            }
        }
    });

    ui.add_space(theme.spacing_md);

    // ── Recovery through trusted people (2026-10-20): the Platform tab's Recovery page, moved
    // here beside the recovery phrase when that tab was retired (settings/recovery.rs) ──
    recovery::draw(ui, theme, state, accent);

    ui.add_space(theme.spacing_md);

    // ── Addresses for tips (admin/owner): the header carries the title, so
    // the card no longer repeats it inside ──
    widgets::subsection_header(ui, theme, accent, t("settings.account.tip_addresses"), "");
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("settings.account.tip_addresses_note"))
            .color(theme.text_muted()).size(theme.font_size_small));
        ui.add_space(theme.spacing_sm);

        // The address list: any network, coin or link. (A Solana field and a Bitcoin field stood
        // above it until 2026-12-15, kept for compatibility; the list already did their job.)

        let mut remove_idx: Option<usize> = None;
        let mut swap_up_idx: Option<usize> = None;

        for (i, addr) in state.governance.donate_addresses.iter_mut().enumerate() {
            let frame = egui::Frame::NONE
                .fill(theme.bg_secondary())
                .corner_radius(egui::CornerRadius::same(4))
                .inner_margin(8.0);

            frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{}.", i + 1)).color(theme.text_muted()).size(theme.font_size_small));

                    ui.vertical(|ui| {
                        widgets::form_row(ui, theme, t("settings.account.network"), |ui| {
                            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut addr.network)
                                .desired_width(150.0)
                                .hint_text(t("settings.account.network_placeholder")))
                                .hint("settings.account.network_hint");
                        });
                        widgets::form_row(ui, theme, t("settings.account.value"), |ui| {
                            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut addr.value)
                                .desired_width(250.0)
                                .hint_text(t("settings.account.value_placeholder")))
                                .hint("settings.account.value_hint");
                        });
                        widgets::form_row(ui, theme, t("settings.account.label"), |ui| {
                            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut addr.label)
                                .desired_width(200.0)
                                .hint_text(t("settings.account.label_placeholder")))
                                .hint("settings.account.label_hint");
                        });
                        widgets::form_row(ui, theme, t("settings.account.type"), |ui| {
                            donate_type_combo(ui, format!("donate_type_{}", i), &mut addr.addr_type);
                        });
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::gui::widgets::touch::small_button(ui, "X").hint("settings.account.remove_hint").clicked() {
                            remove_idx = Some(i);
                        }
                        if i > 0 && crate::gui::widgets::touch::small_button(ui, t("settings.account.up")).hint("settings.account.up_hint").clicked() {
                            swap_up_idx = Some(i);
                        }
                    });
                });
            });
            ui.add_space(theme.section_gap);
        }

        // Process removals and reordering
        if let Some(idx) = remove_idx {
            state.governance.donate_addresses.remove(idx);
        }
        if let Some(idx) = swap_up_idx {
            state.governance.donate_addresses.swap(idx, idx - 1);
        }

        ui.add_space(theme.spacing_sm);

        // Add new address form
        ui.label(RichText::new(t("settings.account.add_address")).color(theme.text_muted()).size(theme.font_size_small));
        ui.add_space(theme.spacing_xs);
        widgets::form_row(ui, theme, t("settings.account.network"), |ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut state.governance.donate_new_network)
                .desired_width(150.0)
                .hint_text(t("settings.account.network_new_placeholder")))
                .hint("settings.account.network_hint");
        });
        widgets::form_row(ui, theme, t("settings.account.value"), |ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut state.governance.donate_new_value)
                .desired_width(250.0)
                .hint_text(t("settings.account.value_placeholder")))
                .hint("settings.account.value_hint");
        });
        widgets::form_row(ui, theme, t("settings.account.label"), |ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut state.governance.donate_new_label)
                .desired_width(200.0)
                .hint_text(t("settings.account.label_placeholder")))
                .hint("settings.account.label_hint");
        });
        widgets::form_row(ui, theme, t("settings.account.type"), |ui| {
            donate_type_combo(ui, "donate_new_type", &mut state.governance.donate_new_type);
        });

        ui.add_space(theme.spacing_xs);
        if widgets::Button::secondary(t("settings.account.add_address")).hint("settings.account.add_address_hint").show(ui, theme) && !state.governance.donate_new_network.is_empty() {
            state.governance.donate_addresses.push(crate::gui::DonateAddress {
                network: state.governance.donate_new_network.clone(),
                addr_type: state.governance.donate_new_type.clone(),
                value: state.governance.donate_new_value.clone(),
                label: state.governance.donate_new_label.clone(),
            });
            state.governance.donate_new_network.clear();
            state.governance.donate_new_value.clear();
            state.governance.donate_new_label.clear();
            state.governance.donate_new_type = DONATE_ADDRESS.to_string();
        }

        ui.add_space(theme.spacing_sm);

        if widgets::Button::secondary(t("settings.account.save_addresses")).hint("settings.account.save_addresses_hint").show(ui, theme) {
            state.save_settings();
        }
    });
}

/// A tip address's kind as config.json saves it (`DonateAddress::addr_type`): an address to
/// send to, or a web link. These are ids; the words shown are [`donate_type_words`]'.
const DONATE_ADDRESS: &str = "address";
const DONATE_URL: &str = "url";

/// The words for a tip address's kind. A kind written into config.json by hand shows as written.
fn donate_type_words(kind: &str) -> &str {
    match kind {
        DONATE_ADDRESS => humanity_core::i18n::t("settings.account.type_address"),
        DONATE_URL => humanity_core::i18n::t("settings.account.type_url"),
        other => other,
    }
}

/// The Type box of a tip address (each saved one, and the one being added).
fn donate_type_combo(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, kind: &mut String) {
    use humanity_core::i18n::t;
    use crate::gui::widgets::Hint;
    let shown = donate_type_words(kind).to_string();
    egui::ComboBox::from_id_salt(id)
        .selected_text(shown)
        .width(100.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(kind, DONATE_ADDRESS.to_string(), t("settings.account.type_address")).hint("settings.account.type_address_hint");
            ui.selectable_value(kind, DONATE_URL.to_string(), t("settings.account.type_url")).hint("settings.account.type_url_hint");
        })
        .response
        .hint("settings.account.type_hint");
}

pub(crate) fn draw_appearance_content(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) {
    // Read the hint-display mode ONCE up front; every `setting_hint` call below
    // uses it. Captured (Copy) so it does not re-borrow `state` per call.
    let hint = state.prefs.settings.hint_display;
    let accent = section_accent(SettingsCategory::Appearance, theme);
    // ── Basics: the everyday knobs (theme, text size, help text, timestamps) ──
    // Words by key and a hint on every control (the ELI5 mandate, 2026-10-22):
    // each control's hover hint is its own description line, so one plain
    // sentence explains it inline (Full), behind the (?) (Hover), and on hover.
    use humanity_core::i18n::t;
    use crate::gui::widgets::{with_hint, Hint};
    widgets::subsection_header(ui, theme, accent, t("settings.basics"), "");
    widgets::card(ui, theme, |ui| {
        // No Dark Mode switch (BUG-234, removed 2026-12-17): the theme has one palette
        // (data/gui/theme.ron), so a switch promising a light theme changed nothing. A light theme
        // is the theme editor's colours below, or a second palette when one is built.

        // The whole app's zoom, 100% to 200%, applied when the slider is let go (gui/font_size.rs,
        // BUG-225); its hint is the same description line.
        if crate::gui::font_size::setting_row(ui, theme, &mut state.prefs.settings.font_size) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.font_size_desc"));

        // The top menu's preview (navigation rung 2; docs/design/navigation.md section 4.1, the
        // operator 2026-11-03: "Yes with option for off"): read by pages/escape_menu.rs.
        if with_hint(ui, "settings.nav_preview_desc", |ui| widgets::toggle(ui, theme, t("settings.nav_preview"), &mut state.prefs.settings.nav_preview)) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.nav_preview_desc"));

        // How the top menu's buttons show, the breadcrumb's separator and which top bar
        // (2026-11-30, docs/design/navigation-redesign.md): the Menu page's last chapter, the same
        // radio buttons, so a computer on the two rows can choose the one-row bar from here.
        if crate::gui::pages::menu::bar_choices(ui, theme, state) {
            state.prefs.settings_dirty = true;
        }

        // The hint-display mode itself (Full / Hover / Off): how every
        // description on this page, and every control's hover hint, is shown.
        if hint_display_picker(ui, theme, &mut state.prefs.settings.hint_display) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.hints_desc"));

        // The language the app's words are shown in (2026-10-22): every
        // data/i18n/<code>.json, each with how much of it is translated so far.
        if language_picker(ui, theme, &mut state.prefs.settings.language) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.language_hint"));
        // A translation AI made says so here, whatever the hint mode, and says how to correct it
        // (2026-12-21; the language file's own `meta.made_by`).
        if humanity_core::i18n::made_by() == Some("ai") {
            ui.add(egui::Label::new(RichText::new(t("settings.language_by_ai")).size(theme.font_size_small).color(theme.text_secondary())).wrap());
            if widgets::Button::secondary(t("settings.language_correct")).hint("settings.language_correct_hint").show(ui, theme) {
                state.go(crate::gui::GuiPage::BugReport, crate::gui::How::From);
            }
            ui.add_space(theme.spacing_md);
        }

        // The first five minutes (gui/first_minutes.rs): take the guided tour again,
        // or carry on with one that was put away, from where it was left.
        widgets::settings_row(ui, theme, t("tour.settings_tour_label"), |ui| {
            let fm = &state.shell.first_minutes;
            let label = if fm.started && !fm.done { t("tour.settings_continue") } else { t("tour.settings_start") };
            if widgets::Button::secondary(label).hint("tour.settings_tour_hint").show(ui, theme) {
                state.shell.first_minutes.resume();
                state.prefs.settings_dirty = true;
            }
        });
        widgets::setting_hint(ui, theme, hint, t("tour.settings_tour_hint"));

        // Chat timestamp display format (operator request). Applies app-wide and
        // instantly, re-formatting already-shown messages too, in the zone below.
        widgets::form_row(ui, theme, t("settings.timestamp_format"), |ui| {
            let mut current = crate::gui::pages::chat::timestamp_format();
            let before = current;
            egui::ComboBox::from_id_salt("timestamp_format_combo")
                .selected_text(current.label())
                .width(320.0)
                .show_ui(ui, |ui| {
                    for fmt in crate::gui::pages::chat::TimestampFormat::ALL {
                        ui.selectable_value(&mut current, fmt, fmt.label()).hint("settings.timestamp_format_hint");
                    }
                })
                .response
                .hint("settings.timestamp_format_hint");
            if current != before {
                crate::gui::pages::chat::set_timestamp_format(current);
                state.save_settings();
                // Re-format already-rendered messages so the change is instant.
                for m in state.chat.chat_messages.iter_mut() {
                    if m.timestamp_ms > 0 {
                        m.timestamp = crate::gui::pages::chat::format_timestamp(m.timestamp_ms);
                    }
                }
            }
        });
        // The time zone those times are in: this computer's (the default, as the website shows
        // them) or UTC (2026-10-24, chat/timestamps.rs).
        widgets::form_row(ui, theme, t("settings.timestamp_zone"), |ui| {
            let mut current = crate::gui::pages::chat::timestamp_zone();
            let before = current;
            egui::ComboBox::from_id_salt("timestamp_zone_combo")
                .selected_text(current.label())
                .width(320.0)
                .show_ui(ui, |ui| {
                    for zone in crate::gui::pages::chat::TimestampZone::ALL {
                        ui.selectable_value(&mut current, zone, zone.label()).hint("settings.timestamp_zone_hint");
                    }
                })
                .response
                .hint("settings.timestamp_zone_hint");
            if current != before {
                crate::gui::pages::chat::set_timestamp_zone(current);
                state.save_settings();
                for m in state.chat.chat_messages.iter_mut() {
                    if m.timestamp_ms > 0 {
                        m.timestamp = crate::gui::pages::chat::format_timestamp(m.timestamp_ms);
                    }
                }
            }
        });
    });

    ui.add_space(theme.spacing_md);

    // ── Theme colors: live-edit every color token; saves to data/gui/theme.ron.
    // The subsection header above the frame carries the title now. ──
    widgets::subsection_header(ui, theme, accent, t("settings.appearance.theme_colors"), "");
    let mut any_color_changed = false;
    let card_bg = theme.bg_card();
    let card_border = theme.border();
    let card_radius = theme.border_radius;
    let card_padding = theme.card_padding;
    let label_color = theme.text_secondary();
    // The emoji outline's width slider (below), styled before the frame borrows the theme.
    let outline_slider = SliderStyle::from_theme(theme);

    egui::Frame::NONE
        .fill(card_bg)
        .corner_radius(CornerRadius::same(card_radius as u8))
        .inner_margin(card_padding)
        .stroke(Stroke::new(1.0_f32, card_border))
        .show(ui, |ui| {
            ui.label(
                RichText::new(t("settings.appearance.theme_colors_note"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
            );
            ui.add_space(theme.spacing_sm);

            ui.columns(2, |cols| {
                let labels_left = [
                    (t("settings.appearance.colors.bg_primary"), &mut theme.bg_primary as *mut _),
                    (t("settings.appearance.colors.bg_secondary"), &mut theme.bg_secondary as *mut _),
                    (t("settings.appearance.colors.bg_tertiary"), &mut theme.bg_tertiary as *mut _),
                    (t("settings.appearance.colors.bg_card"), &mut theme.bg_card as *mut _),
                    (t("settings.appearance.colors.row_stripe"), &mut theme.row_stripe as *mut _),
                    (t("settings.appearance.colors.bg_modal"), &mut theme.bg_modal as *mut _),
                    (t("settings.appearance.colors.accent"), &mut theme.accent as *mut _),
                    (t("settings.appearance.colors.accent_hover"), &mut theme.accent_hover as *mut _),
                    (t("settings.appearance.colors.accent_pressed"), &mut theme.accent_pressed as *mut _),
                    (t("settings.appearance.colors.text_on_accent"), &mut theme.text_on_accent as *mut _),
                    (t("settings.appearance.colors.border"), &mut theme.border as *mut _),
                    (t("settings.appearance.colors.border_focus"), &mut theme.border_focus as *mut _),
                    // Whatever is under the pointer (2026-12-17): the fill laid over it and its outline.
                    (t("settings.appearance.colors.hover_fill"), &mut theme.hover_fill as *mut _),
                    (t("settings.appearance.colors.hover_outline"), &mut theme.hover_outline as *mut _),
                ];
                for (label, ptr) in labels_left {
                    let ui_l = &mut cols[0];
                    // SAFETY: we hold &mut theme; the pointer is valid for the
                    // duration of this scope and not aliased.
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(ui_l, label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
                let labels_right = [
                    (t("settings.appearance.colors.text_primary"), &mut theme.text_primary as *mut _),
                    (t("settings.appearance.colors.text_secondary"), &mut theme.text_secondary as *mut _),
                    (t("settings.appearance.colors.text_muted"), &mut theme.text_muted as *mut _),
                    (t("settings.appearance.colors.text_strong"), &mut theme.text_strong as *mut _),
                    (t("settings.appearance.colors.success"), &mut theme.success as *mut _),
                    (t("settings.appearance.colors.warning"), &mut theme.warning as *mut _),
                    (t("settings.appearance.colors.warning_bg"), &mut theme.warning_bg as *mut _),
                    (t("settings.appearance.colors.danger"), &mut theme.danger as *mut _),
                    (t("settings.appearance.colors.danger_bg"), &mut theme.danger_bg as *mut _),
                    (t("settings.appearance.colors.info"), &mut theme.info as *mut _),
                    (t("settings.appearance.colors.orbit_line"), &mut theme.orbit_line as *mut _),
                    (t("settings.appearance.colors.constellation_line"), &mut theme.constellation_line as *mut _),
                    (t("settings.appearance.colors.badge_admin"), &mut theme.badge_admin as *mut _),
                    (t("settings.appearance.colors.badge_mod"), &mut theme.badge_mod as *mut _),
                    (t("settings.appearance.colors.badge_verified"), &mut theme.badge_verified as *mut _),
                ];
                for (label, ptr) in labels_right {
                    let ui_r = &mut cols[1];
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(ui_r, label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
            });

            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(t("settings.appearance.maps_colors"))
                    .size(theme.font_size_body)
                    .color(theme.text_primary())
                    .strong(),
            );
            ui.label(
                RichText::new(t("settings.appearance.maps_colors_note"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.add_space(theme.spacing_sm);
            ui.columns(2, |cols| {
                let labels_left = [
                    (t("settings.appearance.colors.map_space"), &mut theme.map_space as *mut _),
                    (t("settings.appearance.colors.map_orbit_planet"), &mut theme.map_orbit_planet as *mut _),
                    (t("settings.appearance.colors.map_orbit_moon"), &mut theme.map_orbit_moon as *mut _),
                    (t("settings.appearance.colors.map_orbit_minor"), &mut theme.map_orbit_minor as *mut _),
                    (t("settings.appearance.colors.map_reference"), &mut theme.map_reference as *mut _),
                ];
                for (label, ptr) in labels_left {
                    // SAFETY: as above, we hold &mut theme and each pointer is a distinct field.
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(&mut cols[0], label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
                let labels_right = [
                    (t("settings.appearance.colors.map_label"), &mut theme.map_label as *mut _),
                    (t("settings.appearance.colors.map_label_minor"), &mut theme.map_label_minor as *mut _),
                    (t("settings.appearance.colors.map_label_halo"), &mut theme.map_label_halo as *mut _),
                    (t("settings.appearance.colors.map_belt"), &mut theme.map_belt as *mut _),
                    (t("settings.appearance.colors.map_belt_outer"), &mut theme.map_belt_outer as *mut _),
                    (t("settings.appearance.colors.map_room_fill"), &mut theme.map_room_fill as *mut _),
                    (t("settings.appearance.colors.map_room_edge"), &mut theme.map_room_edge as *mut _),
                    (t("settings.appearance.colors.axis_x"), &mut theme.axis_x as *mut _),
                    (t("settings.appearance.colors.axis_y"), &mut theme.axis_y as *mut _),
                    (t("settings.appearance.colors.axis_z"), &mut theme.axis_z as *mut _),
                    (t("settings.appearance.colors.inspect_bounds"), &mut theme.inspect_bounds as *mut _),
                    (t("settings.appearance.colors.inspect_box"), &mut theme.inspect_box as *mut _),
                    (t("settings.appearance.colors.inspect_collision"), &mut theme.inspect_collision as *mut _),
                ];
                for (label, ptr) in labels_right {
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(&mut cols[1], label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
            });

            // The emoji outline (docs/design/emoji.md "The outline"): the faint light edge round each
            // emoji picture on a dark theme, its colour and its width (0 is off). A change redraws the
            // pictures (the outline is part of each kept picture's key).
            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(t("settings.emoji_outline_title")).size(theme.font_size_body).color(theme.text_primary()).strong());
            widgets::setting_hint(ui, theme, hint, t("settings.emoji_outline_desc"));
            // The colour rows' pattern above (a pointer, so the editor-coverage test sees the row).
            let outline_colour: *mut (f32, f32, f32, f32) = &mut theme.emoji_outline as *mut _;
            if with_hint(ui, "settings.emoji_outline_colour_hint", |ui| color_row(ui, t("settings.emoji_outline_colour"), unsafe { &mut *outline_colour }, label_color)) {
                any_color_changed = true;
            }
            if with_hint(ui, "settings.emoji_outline_width_hint", |ui| styled_slider(ui, &outline_slider, t("settings.emoji_outline_width"), &mut theme.emoji_outline_width, 0.0..=3.0, label_color)) {
                any_color_changed = true;
            }

            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(t("settings.appearance.panel_colors"))
                    .size(theme.font_size_body)
                    .color(theme.text_primary())
                    .strong(),
            );
            ui.label(
                RichText::new(t("settings.appearance.panel_colors_note"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.add_space(theme.spacing_sm);

            ui.columns(2, |cols| {
                let labels_left = [
                    (t("settings.appearance.colors.bg_panel"),          &mut theme.bg_panel as *mut _),
                    (t("settings.appearance.colors.bg_sidebar"),        &mut theme.bg_sidebar as *mut _),
                    (t("settings.appearance.colors.bg_sidebar_dark"),            &mut theme.bg_sidebar_dark as *mut _),
                    (t("settings.appearance.colors.dm_bg"),        &mut theme.dm_bg as *mut _),
                    (t("settings.appearance.colors.dm_row_bg"),         &mut theme.dm_row_bg as *mut _),
                    (t("settings.appearance.colors.dm_row_hover"),            &mut theme.dm_row_hover as *mut _),
                    (t("settings.appearance.colors.group_bg"),     &mut theme.group_bg as *mut _),
                    (t("settings.appearance.colors.group_row_bg"),      &mut theme.group_row_bg as *mut _),
                    (t("settings.appearance.colors.dm_accent"),  &mut theme.dm_accent as *mut _),
                ];
                for (label, ptr) in labels_left {
                    let ui_l = &mut cols[0];
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(ui_l, label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
                let labels_right = [
                    (t("settings.appearance.colors.group_row_hover"),         &mut theme.group_row_hover as *mut _),
                    (t("settings.appearance.colors.server_bg"),    &mut theme.server_bg as *mut _),
                    (t("settings.appearance.colors.server_row_bg"),     &mut theme.server_row_bg as *mut _),
                    (t("settings.appearance.colors.server_row_hover"),        &mut theme.server_row_hover as *mut _),
                    (t("settings.appearance.colors.group_accent"),     &mut theme.group_accent as *mut _),
                    (t("settings.appearance.colors.scratchpad_accent"),         &mut theme.scratchpad_accent as *mut _),
                    (t("settings.appearance.colors.slider_track"),              &mut theme.slider_track as *mut _),
                    (t("settings.appearance.colors.badge_donor"),              &mut theme.badge_donor as *mut _),
                    (t("settings.appearance.colors.badge_live"),               &mut theme.badge_live as *mut _),
                ];
                for (label, ptr) in labels_right {
                    let ui_r = &mut cols[1];
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(ui_r, label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
            });

            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(t("settings.appearance.nav_colors"))
                    .size(theme.font_size_body)
                    .color(theme.text_primary())
                    .strong(),
            );
            ui.label(
                RichText::new(t("settings.appearance.nav_colors_note"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.add_space(theme.spacing_sm);

            ui.columns(2, |cols| {
                let labels_left = [
                    (t("settings.appearance.colors.nav_reality"),   &mut theme.nav_reality as *mut _),
                    (t("settings.appearance.colors.nav_sim"),    &mut theme.nav_sim as *mut _),
                    (t("settings.appearance.colors.nav_tools"),    &mut theme.nav_tools as *mut _),
                    (t("settings.appearance.colors.nav_settings"), &mut theme.nav_settings as *mut _),
                    (t("settings.appearance.colors.nav_dev"),     &mut theme.nav_dev as *mut _),
                ];
                for (label, ptr) in labels_left {
                    let ui_l = &mut cols[0];
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(ui_l, label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
                let labels_right = [
                    (t("settings.appearance.colors.nav_legacy_red"),   &mut theme.nav_legacy_red as *mut _),
                    (t("settings.appearance.colors.nav_legacy_green"), &mut theme.nav_legacy_green as *mut _),
                    (t("settings.appearance.colors.nav_legacy_blue"),  &mut theme.nav_legacy_blue as *mut _),
                    // The Apps page's cyan, magenta and yellow parts (2026-10-19).
                    (t("settings.appearance.colors.section_cyan"),            &mut theme.section_cyan as *mut _),
                    (t("settings.appearance.colors.section_cyan_bg"), &mut theme.section_cyan_bg as *mut _),
                    (t("settings.appearance.colors.section_magenta"),         &mut theme.section_magenta as *mut _),
                    (t("settings.appearance.colors.section_magenta_bg"), &mut theme.section_magenta_bg as *mut _),
                    (t("settings.appearance.colors.section_yellow"),          &mut theme.section_yellow as *mut _),
                    (t("settings.appearance.colors.section_yellow_bg"), &mut theme.section_yellow_bg as *mut _),
                ];
                for (label, ptr) in labels_right {
                    let ui_r = &mut cols[1];
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(ui_r, label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
            });

            // The top menu's categories (navigation rung 2, 2026-11-03; Stuff the ninth, 2026-12-10; Cheats the tenth, 2026-12-11), each row named with
            // its category's own words (data/gui/navigation.json names these tokens).
            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(t("settings.theme_nav_cat_heading")).size(theme.font_size_body).color(theme.text_primary()).strong());
            ui.label(RichText::new(t("settings.theme_nav_cat_note")).size(theme.font_size_small).color(theme.text_muted()));
            ui.add_space(theme.spacing_sm);
            ui.columns(2, |cols| {
                let cats = [
                    (t("nav.humanity"), &mut theme.nav_cat_humanity as *mut _),
                    (t("nav.play"),     &mut theme.nav_cat_play as *mut _),
                    (t("nav.chat"),     &mut theme.nav_cat_chat as *mut _),
                    (t("nav.own_life"), &mut theme.nav_cat_own_life as *mut _),
                    (t("nav.stuff"),    &mut theme.nav_cat_stuff as *mut _),
                    (t("nav.apps"),     &mut theme.nav_cat_apps as *mut _),
                    (t("nav.library"),  &mut theme.nav_cat_library as *mut _),
                    (t("nav.dev"),      &mut theme.nav_cat_dev as *mut _),
                    (t("nav.cheats"),   &mut theme.nav_cat_cheats as *mut _),
                    (t("nav.settings"), &mut theme.nav_cat_settings as *mut _),
                ];
                // Half in each column, the first taking the odd one (ten since Cheats, 2026-12-11).
                let per_col = cats.len().div_ceil(2);
                for (i, (label, ptr)) in cats.into_iter().enumerate() {
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(&mut cols[i / per_col], label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
            });

            // The four corners (docs/design/navigation-redesign.md 13.8, rung 1, 2026-12-14), each row
            // named with its realm's own words (data/gui/navigation.json's `realms` names these tokens).
            ui.add_space(theme.spacing_md);
            ui.label(RichText::new(t("settings.theme_realm_heading")).size(theme.font_size_body).color(theme.text_primary()).strong());
            ui.label(RichText::new(t("settings.theme_realm_note")).size(theme.font_size_small).color(theme.text_muted()));
            ui.add_space(theme.spacing_sm);
            ui.columns(2, |cols| {
                // Each with its column: the top corners and the clock's band (at the end of Life's
                // corner, 13.14) in the first, the bottom ones and their bands (the door's at the end
                // of Play's, 13.14; the notices bell's at the end of Society's, 13.12) in the second.
                let realms = [
                    (t("realm.life"),    &mut theme.realm_life as *mut _, 0),
                    (t("realm.system"),  &mut theme.realm_system as *mut _, 0),
                    (t("settings.theme_realm_clock"), &mut theme.realm_clock as *mut _, 0),
                    (t("settings.theme_realm_ink"), &mut theme.realm_ink as *mut _, 0),
                    (t("realm.play"),    &mut theme.realm_play as *mut _, 1),
                    (t("realm.society"), &mut theme.realm_society as *mut _, 1),
                    (t("settings.theme_realm_door"), &mut theme.realm_door as *mut _, 1),
                    (t("settings.theme_realm_chat"), &mut theme.realm_chat as *mut _, 1),
                ];
                for (label, ptr, col) in realms {
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(&mut cols[col], label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
            });

            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(t("settings.appearance.studio_colors"))
                    .size(theme.font_size_body)
                    .color(theme.text_primary())
                    .strong(),
            );
            ui.label(
                RichText::new(t("settings.appearance.studio_colors_note"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.add_space(theme.spacing_sm);

            ui.columns(2, |cols| {
                let labels_left = [
                    (t("settings.appearance.colors.studio_source_camera"),     &mut theme.studio_source_camera as *mut _),
                    (t("settings.appearance.colors.studio_source_screen"),     &mut theme.studio_source_screen as *mut _),
                    (t("settings.appearance.colors.studio_source_microphone"), &mut theme.studio_source_microphone as *mut _),
                    (t("settings.appearance.colors.studio_source_chat"),      &mut theme.studio_source_chat as *mut _),
                    (t("settings.appearance.colors.studio_source_image"),      &mut theme.studio_source_image as *mut _),
                    (t("settings.appearance.colors.studio_source_text"),       &mut theme.studio_source_text as *mut _),
                ];
                for (label, ptr) in labels_left {
                    let ui_l = &mut cols[0];
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(ui_l, label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
                let labels_right = [
                    (t("settings.appearance.colors.studio_source_timer"),  &mut theme.studio_source_timer as *mut _),
                    (t("settings.appearance.colors.studio_source_border"), &mut theme.studio_source_border as *mut _),
                    (t("settings.appearance.colors.studio_source_label"),  &mut theme.studio_source_label as *mut _),
                    (t("settings.appearance.colors.studio_afk"),     &mut theme.studio_afk as *mut _),
                    (t("settings.appearance.colors.studio_meter_bg"),  &mut theme.studio_meter_bg as *mut _),
                ];
                for (label, ptr) in labels_right {
                    let ui_r = &mut cols[1];
                    let color_tuple = unsafe { &mut *ptr };
                    if color_row(ui_r, label, color_tuple, label_color) {
                        any_color_changed = true;
                    }
                }
            });

            // The Music page's part colours (docs/design/music-page.md section 9).
            ui.add_space(theme.spacing_sm);
            let music_rows: [*mut _; humanity_music::tune::ROLES] = [
                &mut theme.music_role_pad as *mut _,
                &mut theme.music_role_bass as *mut _,
                &mut theme.music_role_drone as *mut _,
                &mut theme.music_role_choir as *mut _,
                &mut theme.music_role_bells as *mut _,
                &mut theme.music_role_melody as *mut _,
                &mut theme.music_role_percussion as *mut _,
                &mut theme.music_role_texture as *mut _,
            ];
            for (k, ptr) in music_rows.into_iter().enumerate() {
                let label = humanity_core::i18n::t("music_page.theme_role").replace("{{part}}", crate::gui::pages::music::role_words(k));
                let color_tuple = unsafe { &mut *ptr };
                if color_row(ui, &label, color_tuple, label_color) {
                    any_color_changed = true;
                }
            }

            ui.add_space(theme.spacing_md);
            ui.horizontal_wrapped(|ui| {
                let now = ui.ctx().input(|i| i.time);
                if widgets::Button::primary(t("settings.appearance.save_theme")).hint("settings.appearance.save_theme_hint").show(ui, theme) {
                    theme.save();
                    state.toast(t("settings.appearance.theme_saved"), crate::gui::ToastKind::Success, now);
                }
                if widgets::Button::secondary(t("settings.appearance.reset_colors")).hint("settings.appearance.reset_colors_hint").show(ui, theme) {
                    theme.reset_color_defaults();
                    any_color_changed = true;
                    state.toast(t("settings.appearance.colors_reset"), crate::gui::ToastKind::Info, now);
                }
            });
        });

    if any_color_changed {
        // Apply visuals immediately so the rest of the UI re-renders with new colors.
        theme.apply_to_egui(ui.ctx());
    }
}

/// One row of the color-picker grid: a swatch button (left) followed by the
/// label (right). Swatches first means they all align in a clean column
/// regardless of label length. Returns true if the color changed.
fn color_row(
    ui: &mut egui::Ui,
    label: &str,
    color_tuple: &mut (f32, f32, f32, f32),
    label_color: Color32,
) -> bool {
    let mut rgba = [color_tuple.0, color_tuple.1, color_tuple.2, color_tuple.3];
    let mut changed = false;
    ui.horizontal(|ui| {
        // A hint waiting from `with_hint` (the emoji outline's row) goes on the swatch; any other
        // swatch says what clicking it does.
        use crate::gui::widgets::Hint;
        let swatch = ui.color_edit_button_rgba_unmultiplied(&mut rgba);
        let swatch = match crate::gui::widgets::hint::pending(ui) {
            Some(key) => swatch.hint(key),
            None => swatch.hint("settings.appearance.swatch_hint"),
        };
        if swatch.changed() {
            color_tuple.0 = rgba[0];
            color_tuple.1 = rgba[1];
            color_tuple.2 = rgba[2];
            color_tuple.3 = rgba[3];
            changed = true;
        }
        ui.add_space(8.0);
        // Wrapping (BUG-432, 2026-11-29): a long name ("Warning background (the unfinished-software
        // strip)") laid on one line ran past its column and widened the whole Settings page on a phone.
        ui.add(egui::Label::new(RichText::new(label).color(label_color).size(13.0)).wrap());
    });
    changed
}

/// Animation customization (v0.177.0). Master switch + per-element style
/// pickers (RGB cycle / solid / pulse / off) and speed multipliers.
/// Replaces the formerly-hardcoded RGB-cycle and red-pulse behaviors so
/// users can pick what they want — accessibility users get a "off" option
/// for reduced motion, action gamers can pick yellow-pulse over red, etc.
pub(crate) fn draw_animations_content(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) {
    use crate::gui::theme::attack as atk;
    use humanity_core::i18n::t;
    use crate::gui::widgets::with_hint;
    let mut changed = false;
    // Copy the description-display mode into a local so the per-control hints
    // below don't re-borrow `state` inside the card closures (which already
    // capture it), and so `theme` stays free of any live mutable borrow.
    let hint = state.prefs.settings.hint_display;

    // Snapshot styling values up-front so we can borrow theme mutably
    // for the field references inside the cards.
    let card_bg = theme.bg_card();
    let card_border = theme.border();
    let card_radius = theme.border_radius;
    let card_padding = theme.card_padding;
    let body_size = theme.font_size_body;
    let small_size = theme.font_size_small;
    let xs = theme.spacing_xs;
    let md = theme.spacing_md;
    let text_primary = theme.text_primary();
    let text_muted = theme.text_muted();

    let frame = || {
        egui::Frame::NONE
            .fill(card_bg)
            .corner_radius(CornerRadius::same(card_radius as u8))
            .inner_margin(card_padding)
            .stroke(Stroke::new(1.0_f32, card_border))
    };

    // Snapshot the editable token values into locals so we can pass
    // `&Theme` (immutable, for styling) and `&mut local` to widgets
    // simultaneously. Write back whatever changed at the end.
    let mut anim_enabled = theme.animations_enabled;
    let mut sep_anim = theme.nav_separator_animation;
    let mut sep_speed = theme.nav_separator_animation_speed;
    let mut border_anim = theme.nav_active_border_animation;
    let mut atk_style = theme.attack_indicator_style;
    let mut atk_speed = theme.attack_indicator_speed;
    let mut atk_glow = theme.attack_glow_alpha;
    let mut atk_glow_depth = theme.attack_glow_depth;
    let mut dev_visible = theme.nav_dev_visible;

    // ── Master switch ──
    frame().show(ui, |ui| {
        ui.label(RichText::new(t("settings.animations.master")).size(body_size).color(text_primary).strong());
        ui.label(RichText::new(t("settings.animations.master_note")).size(small_size).color(text_muted));
        if with_hint(ui, "settings.animations.enabled_hint", |ui| widgets::toggle(ui, theme, t("settings.animations.enabled"), &mut anim_enabled)) {
            changed = true;
        }
    });
    ui.add_space(md);

    // ── Nav separator style + speed ──
    frame().show(ui, |ui| {
        ui.label(RichText::new(t("settings.animations.separator"))
            .size(body_size).color(text_primary).strong());
        ui.add_space(xs);
        if anim_style_picker(ui, theme, t("settings.animations.style"), &mut sep_anim) { changed = true; }
        if widgets::labeled_slider(ui, theme, t("settings.animations.speed"), &mut sep_speed, 0.0..=3.0) {
            changed = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.animations.separator_speed_note"));
    });
    ui.add_space(md);

    // ── Active button border style ──
    frame().show(ui, |ui| {
        ui.label(RichText::new(t("settings.animations.border"))
            .size(body_size).color(text_primary).strong());
        ui.add_space(xs);
        if anim_style_picker(ui, theme, t("settings.animations.style"), &mut border_anim) { changed = true; }
    });
    ui.add_space(md);

    // ── Attack indicator style + speed + test button ──
    frame().show(ui, |ui| {
        ui.label(RichText::new(t("settings.animations.attack"))
            .size(body_size).color(text_primary).strong());
        ui.label(RichText::new(t("settings.animations.attack_note")).size(small_size).color(text_muted));
        ui.add_space(xs);
        let attack_options = [
            (atk::NONE,         t("settings.animations.attack_none"),         "settings.animations.attack_none_hint"),
            (atk::PULSE_RED,    t("settings.animations.attack_pulse_red"),    "settings.animations.attack_pulse_red_hint"),
            (atk::PULSE_YELLOW, t("settings.animations.attack_pulse_yellow"), "settings.animations.attack_pulse_yellow_hint"),
            (atk::FLASH_WHITE,  t("settings.animations.attack_flash_white"),  "settings.animations.attack_flash_white_hint"),
            (atk::BORDER_ONLY,  t("settings.animations.attack_solid"),        "settings.animations.attack_solid_hint"),
        ];
        if u8_radio_picker(ui, theme, t("settings.animations.style"), &mut atk_style, &attack_options) {
            changed = true;
        }
        if widgets::labeled_slider(ui, theme, t("settings.animations.speed"), &mut atk_speed, 0.0..=3.0) {
            changed = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.animations.attack_speed_note"));
        if widgets::labeled_slider(ui, theme, t("settings.animations.attack_glow"), &mut atk_glow, 0.0..=1.0) {
            changed = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.animations.attack_glow_note"));
        if widgets::labeled_slider(ui, theme, t("settings.animations.attack_glow_depth"), &mut atk_glow_depth, 0.0..=0.5) {
            changed = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.animations.attack_glow_depth_note"));
        // How far a hit moves the picture in the world (2026-12-23, engine/hit_feel.rs).
        if widgets::labeled_slider(ui, theme, t("settings.animations.camera_shake"), &mut state.prefs.settings.camera_shake, 0.0..=1.0) {
            changed = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.animations.camera_shake_note"));
        // The same alert a hit raises, on the same clock (gui/attack_alert.rs, BUG-569: this
        // stamped egui's clock while the frame ended it against the world's, so nothing showed).
        if widgets::Button::secondary(t("settings.animations.test_attack")).hint("settings.animations.test_attack_hint").show(ui, theme) {
            crate::gui::attack_alert::hit(&mut state.acting);
        }
    });

    // ── Developer mode (lives here for borrow-checker geometry; will
    // move to its own Settings → Developer section at v1.0). ──
    frame().show(ui, |ui| {
        ui.label(RichText::new(t("settings.animations.dev")).size(body_size).color(text_primary).strong());
        ui.label(RichText::new(t("settings.animations.dev_note")).size(small_size).color(text_muted));
        if with_hint(ui, "settings.animations.show_dev_hint", |ui| widgets::toggle(ui, theme, t("settings.animations.show_dev"), &mut dev_visible)) {
            changed = true;
        }
    });

    // (The cheats switch, `theme.cheats_enabled`, moved to the Cheats page on 2026-12-11:
    // pages/cheats.rs, one switch beside the cheats it turns on.)

    // Write back any edits.
    theme.animations_enabled = anim_enabled;
    theme.nav_separator_animation = sep_anim;
    theme.nav_separator_animation_speed = sep_speed;
    theme.nav_active_border_animation = border_anim;
    theme.attack_indicator_style = atk_style;
    theme.attack_indicator_speed = atk_speed;
    theme.attack_glow_alpha = atk_glow;
    theme.attack_glow_depth = atk_glow_depth;
    theme.nav_dev_visible = dev_visible;

    // (The test alert's own end, on egui's clock, went with BUG-569: the frame ends every alert in
    // one place, gui/attack_alert.rs `settle`, and its glow keeps the frames coming meanwhile.)

    ui.add_space(md);
    if widgets::Button::primary(t("settings.animations.save")).hint("settings.animations.save_hint").show(ui, theme) {
        theme.save();
        let now = ui.ctx().input(|i| i.time);
        state.toast(t("settings.animations.saved"), crate::gui::ToastKind::Success, now);
    }

    if changed {
        state.prefs.settings_dirty = true;
    }
}

/// Radio-button-ish picker for the standard nav animation style enum
/// (off / solid / rgb_cycle / pulse). Returns true if value changed.
fn anim_style_picker(ui: &mut egui::Ui, theme: &Theme, label: &str, value: &mut u8) -> bool {
    use crate::gui::theme::anim;
    use humanity_core::i18n::t;
    let options = [
        (anim::OFF,       t("settings.animations.style_off"),       "settings.animations.style_off_hint"),
        (anim::SOLID,     t("settings.animations.style_solid"),     "settings.animations.style_solid_hint"),
        (anim::RGB_CYCLE, t("settings.animations.style_rgb_cycle"), "settings.animations.style_rgb_cycle_hint"),
        (anim::PULSE,     t("settings.animations.style_pulse"),     "settings.animations.style_pulse_hint"),
    ];
    u8_radio_picker(ui, theme, label, value, &options)
}

/// Generic horizontal-radio picker for a u8 enum token. Each option is
/// rendered as a small toggle button; clicking sets the value. Returns
/// true if value changed. An option is (value, its words, its hint's key).
fn u8_radio_picker(
    ui: &mut egui::Ui,
    theme: &Theme,
    label: &str,
    value: &mut u8,
    options: &[(u8, &str, &'static str)],
) -> bool {
    let mut changed = false;
    widgets::settings_row(ui, theme, label, |ui| {
        for (code, name, hint_key) in options {
            let active = *value == *code;
            if widgets::Button::secondary(name).hint(*hint_key).active(active).show(ui, theme) {
                if !active {
                    *value = *code;
                    changed = true;
                }
            }
        }
    });
    changed
}

/// The language picker: every language `data/i18n/` holds, English first, each
/// other one with how many of English's words it has translated (a missing word
/// shows in English, so a part-translated language still shows every page
/// whole). Returns true when the choice changed. A new translation file appears
/// here with no code change.
fn language_picker(ui: &mut egui::Ui, theme: &Theme, value: &mut String) -> bool {
    use humanity_core::i18n;
    use crate::gui::widgets::Hint;
    let label_for = |code: &str, name: &str| -> String {
        if code == "en" {
            return name.to_string();
        }
        let (done, total) = i18n::coverage(code);
        i18n::tf("settings.language_coverage", &[("name", &name), ("done", &done), ("total", &total)])
    };
    let mut changed = false;
    widgets::settings_row(ui, theme, i18n::t("settings.language"), |ui| {
        let langs = i18n::languages();
        let shown = langs
            .iter()
            .find(|(c, _)| *c == value.as_str())
            .map(|(c, n)| label_for(c, n))
            .unwrap_or_else(|| value.clone());
        egui::ComboBox::from_id_salt("language_combo")
            .selected_text(shown)
            .width(320.0)
            .show_ui(ui, |ui| {
                for (code, name) in &langs {
                    let on = value.as_str() == *code;
                    // The first run's language step chooses the same way (title_language.rs):
                    // the language, this setting and the fonts, which follow it for Chinese,
                    // Japanese and Korean (gui/fonts/system.rs).
                    if ui.selectable_label(on, label_for(code, name)).hint("settings.language_hint").clicked()
                        && !on
                        && crate::gui::pages::title::language::apply(ui.ctx(), value, code)
                    {
                        changed = true;
                    }
                }
            })
            .response
            .hint("settings.language_hint");
    });
    changed
}

/// Segmented picker for the per-setting description mode (Full / Hover / Off).
/// Same look as `u8_radio_picker`; returns true if the value changed. Kept
/// generic over `HintDisplay::ALL` so a new mode appears here automatically.
fn hint_display_picker(
    ui: &mut egui::Ui,
    theme: &Theme,
    value: &mut crate::gui::HintDisplay,
) -> bool {
    use humanity_core::i18n::t;
    use crate::gui::HintDisplay;
    let mut changed = false;
    widgets::settings_row(ui, theme, t("settings.hints"), |ui| {
        for mode in HintDisplay::ALL {
            let active = *value == mode;
            let (label, hint) = match mode {
                HintDisplay::Full => (t("settings.hints_full"), "settings.hints_full_hint"),
                HintDisplay::Hover => (t("settings.hints_hover"), "settings.hints_hover_hint"),
                HintDisplay::Off => (t("settings.hints_off"), "settings.hints_off_hint"),
            };
            if widgets::Button::secondary(label).hint(hint).active(active).show(ui, theme) {
                if !active {
                    *value = mode;
                    changed = true;
                }
            }
        }
    });
    changed
}

pub(crate) fn draw_widgets_content(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) {
    use humanity_core::i18n::{t, tf};
    use crate::gui::widgets::{with_hint, Hint};
    // Capture card styling values before mutable borrows
    let card_bg = theme.bg_card();
    let card_border = theme.border();
    let card_radius = theme.border_radius;
    let card_padding = theme.card_padding;
    let spacing_sm = theme.spacing_sm;
    let spacing_md = theme.spacing_md;
    let heading_sz = theme.font_size_heading;

    let label_color = theme.text_muted();
    let text_color = theme.text_primary();
    // Preview-only surfaces, all read from tokens so the live preview shows the
    // user's ACTUAL theme rather than a frozen snapshot of some old palette.
    let preview_avatar = widgets::swatch_color("Alice");
    let preview_row_bg = theme.bg_card();
    let preview_row_bg_alt = theme.bg_tertiary();
    let preview_offline = theme.text_muted();
    let ss = SliderStyle::from_theme(theme);

    // Two-column layout: sliders on left, live preview on right
    widgets::columns_or_stacked(ui, 2, 300.0, |ui, col| {
        // ── LEFT COLUMN: sliders ──
        if col == 0 {
            let mut any_changed = false;

            ui.label(RichText::new(t("settings.widgets.intro"))
                .size(ss.font_sm).color(label_color));
            ui.add_space(spacing_sm);

            let make_card = |ui: &mut egui::Ui, title: &str, content: &mut dyn FnMut(&mut egui::Ui)| {
                egui::Frame::NONE
                    .fill(card_bg)
                    .corner_radius(CornerRadius::same(card_radius as u8))
                    .inner_margin(card_padding)
                    .stroke(Stroke::new(1.0_f32, card_border))
                    .show(ui, |ui| {
                        ui.label(RichText::new(title).strong().color(text_color));
                        ui.add_space(4.0);
                        content(ui);
                    });
            };

            // Sizing card
            make_card(ui, t("settings.widgets.card_sizing"), &mut |ui| {
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.icon_size"), &mut theme.icon_size, 8.0..=64.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.icon_small"), &mut theme.icon_small, 8.0..=32.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.avatar_size"), &mut theme.avatar_size, 16.0..=64.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.avatar_gap"), &mut theme.avatar_gap, 0.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.pill_radius"), &mut theme.pill_radius, 0.0..=20.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.row_height"), &mut theme.row_height, 12.0..=48.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.row_accent_width"), &mut theme.row_accent_width, 0.0..=8.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.header_height"), &mut theme.header_height, 16.0..=64.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.button_height"), &mut theme.button_height, 16.0..=48.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.input_height"), &mut theme.input_height, 16.0..=48.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.status_dot_size"), &mut theme.status_dot_size, 2.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.checkbox_size"), &mut theme.checkbox_size, 10.0..=28.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.stat_name_width"), &mut theme.stat_name_width, 40.0..=160.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.stat_value_width"), &mut theme.stat_value_width, 40.0..=160.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.status_bar_width"), &mut theme.status_bar_width, 80.0..=400.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.status_bar_height"), &mut theme.status_bar_height, 2.0..=20.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.compact_button_height"), &mut theme.compact_button_height, 12.0..=36.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.map_orbit_width"), &mut theme.map_orbit_width, 0.5..=4.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.map_label_size"), &mut theme.map_label_size, 8.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.map_room_fill_alpha"), &mut theme.map_room_fill_alpha, 0.0..=1.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.cell_narrow_width"), &mut theme.cell_narrow_width, 30.0..=120.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.cell_short_width"), &mut theme.cell_short_width, 40.0..=180.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.cell_name_width"), &mut theme.cell_name_width, 80.0..=300.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.sidebar_width"), &mut theme.sidebar_width, 150.0..=400.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.settings_label_width"), &mut theme.settings_label_width, 100.0..=300.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.modal_width"), &mut theme.modal_width, 300.0..=800.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.column_width"), &mut theme.column_width, 480.0..=1600.0, label_color);
            });
            ui.add_space(spacing_sm);

            // Spacing card
            make_card(ui, t("settings.widgets.card_spacing"), &mut |ui| {
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.row_gap"), &mut theme.row_gap, 0.0..=8.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.section_gap"), &mut theme.section_gap, 0.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.item_padding"), &mut theme.item_padding, 0.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.panel_margin"), &mut theme.panel_margin, 0.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.card_padding"), &mut theme.card_padding, 0.0..=32.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.button_padding_h"), &mut theme.button_padding_h, 0.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.button_pad_y"), &mut theme.button_pad_y, 0.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.touch_target"), &mut theme.touch_target, 24.0..=72.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.spacing_xs"), &mut theme.spacing_xs, 0.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.spacing_sm"), &mut theme.spacing_sm, 0.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.spacing_md"), &mut theme.spacing_md, 0.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.spacing_lg"), &mut theme.spacing_lg, 0.0..=32.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.spacing_xl"), &mut theme.spacing_xl, 0.0..=48.0, label_color);
            });
            ui.add_space(spacing_sm);

            // Fonts card
            make_card(ui, t("settings.widgets.card_fonts"), &mut |ui| {
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.small_size"), &mut theme.small_size, 8.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.body_size"), &mut theme.body_size, 10.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.name_size"), &mut theme.name_size, 10.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.heading_size"), &mut theme.heading_size, 12.0..=32.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.title_size"), &mut theme.title_size, 14.0..=48.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.font_size_small"), &mut theme.font_size_small, 8.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.font_size_body"), &mut theme.font_size_body, 10.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.font_size_heading"), &mut theme.font_size_heading, 12.0..=32.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.font_size_title"), &mut theme.font_size_title, 14.0..=48.0, label_color);
            });
            ui.add_space(spacing_sm);

            // Borders & Radii card
            make_card(ui, t("settings.widgets.card_borders"), &mut |ui| {
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.border_width"), &mut theme.border_width, 0.0..=4.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.border_radius"), &mut theme.border_radius, 0.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.border_radius_lg"), &mut theme.border_radius_lg, 0.0..=24.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.border_radius_widget"), &mut theme.border_radius_widget, 0.0..=12.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.badge_radius"), &mut theme.badge_radius, 0.0..=12.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.badge_padding_h"), &mut theme.badge_padding_h, 0.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.badge_padding_v"), &mut theme.badge_padding_v, 0.0..=8.0, label_color);
            });
            ui.add_space(spacing_sm);

            // Slider & Checkbox card
            make_card(ui, t("settings.widgets.card_controls"), &mut |ui| {
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.slider_track_height"), &mut theme.slider_track_height, 1.0..=12.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.slider_thumb_radius"), &mut theme.slider_thumb_radius, 3.0..=16.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.hover_outline_width"), &mut theme.hover_outline_width, 1.0..=6.0, label_color);
            });
            ui.add_space(spacing_sm);

            // Nav card (v0.176.0): RGB separator height + active/hover border
            // widths used by the two-tier and legacy nav. Editing these
            // re-styles the nav immediately.
            make_card(ui, t("settings.widgets.card_nav"), &mut |ui| {
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.nav_separator_height"), &mut theme.nav_separator_height, 1.0..=10.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.nav_active_border_width"), &mut theme.nav_active_border_width, 1.0..=5.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.widgets.nav_hover_border_width"), &mut theme.nav_hover_border_width, 1.0..=5.0, label_color);
                // The two rows' sizes (navigation rung 2), in points: the Font Size grows them further.
                any_changed |= styled_slider(ui, &ss, t("settings.theme_nav_primary_height"), &mut theme.nav_primary_height, 32.0..=80.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.theme_nav_primary_button_height"), &mut theme.nav_primary_button_height, 24.0..=72.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.theme_nav_icon_size"), &mut theme.nav_icon_size, 10.0..=36.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.theme_nav_secondary_height"), &mut theme.nav_secondary_height, 28.0..=72.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.theme_nav_secondary_button_height"), &mut theme.nav_secondary_button_height, 20.0..=64.0, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.theme_nav_secondary_font_size"), &mut theme.nav_secondary_font_size, 10.0..=28.0, label_color);
                // The four corners' triangle when their words are at 45 degrees (13.8).
                any_changed |= styled_slider(ui, &ss, t("settings.theme_realm_corner_size"), &mut theme.realm_corner_size, 64.0..=200.0, label_color);
                // The tint round the page in the colour of the realm you are in (13.12): how strong at
                // the edges, and how far in it fades.
                any_changed |= styled_slider(ui, &ss, t("settings.theme_realm_area_alpha"), &mut theme.realm_area_alpha, 0.0..=0.6, label_color);
                any_changed |= styled_slider(ui, &ss, t("settings.theme_realm_area_depth"), &mut theme.realm_area_depth, 0.0..=0.5, label_color);
                ui.label(RichText::new(t("settings.theme_realm_area_note")).size(theme.font_size_small).color(theme.text_muted()));
            });

            ui.add_space(spacing_sm);

            // Save / Reset buttons (wrapping: a phone's column has no room for both on one line)
            ui.horizontal_wrapped(|ui| {
                let now = ui.ctx().input(|i| i.time);
                if widgets::Button::primary(t("settings.appearance.save_theme")).hint("settings.widgets.save_theme_hint").show(ui, theme) {
                    theme.save();
                    state.toast(t("settings.appearance.theme_saved"), crate::gui::ToastKind::Success, now);
                }
                if widgets::Button::secondary(t("settings.widgets.reset")).hint("settings.widgets.reset_hint").show(ui, theme) {
                    theme.reset_widget_defaults();
                    any_changed = true;
                    state.toast(t("settings.widgets.reset_done"), crate::gui::ToastKind::Info, now);
                }
            });

            if any_changed {
                state.prefs.settings_dirty = true;
            }

            return;
        }
        // ── RIGHT COLUMN: live preview ──

        // In a strip that scrolls sideways (BUG-432, 2026-11-29): the preview's rows have widths of their own,
        // and on a phone they widened the whole Settings page past the screen.
        egui::ScrollArea::horizontal().id_salt("widgets_live_preview").show(ui, |ui| {
            egui::Frame::NONE
                .fill(theme.bg_panel())
                .corner_radius(CornerRadius::same(4))
                .inner_margin(8.0)
                .stroke(Stroke::new(1.0_f32, theme.border()))
                .show(ui, |ui| {
                    ui.label(RichText::new(t("settings.widgets.preview")).size(heading_sz).color(text_color));
                    ui.add_space(spacing_sm);

                    // Sample message row (uses actual widget)
                    ui.label(RichText::new(t("settings.widgets.preview_message_row")).size(theme.small_size).color(label_color).strong());
                    ui.add_space(theme.row_gap);
                    crate::gui::widgets::row::message_row(
                        ui,
                        theme,
                        'A',
                        preview_avatar,
                        "Alice", // i18n-exempt: a sample person's name
                        "12:34 PM", // i18n-exempt: a sample time
                        t("settings.widgets.preview_message"),
                        true,
                        preview_row_bg,
                        false,
                        0.0, // pill_width = 0 → preview keeps inline timestamp
                        &[], // no mention highlighting in the theme preview
                    &[], // no markdown/link spans in the theme preview
                    );
                    ui.add_space(theme.section_gap);
                    // Continuation row
                    crate::gui::widgets::row::message_row(
                        ui,
                        theme,
                        'A',
                        preview_avatar,
                        "Alice", // i18n-exempt: a sample person's name
                        "",
                        t("settings.widgets.preview_continuation"),
                        false,
                        preview_row_bg_alt,
                        false,
                        0.0, // pill_width = 0
                        &[], // no mention highlighting in the theme preview
                    &[], // no markdown/link spans in the theme preview
                    );

                    ui.add_space(spacing_md);

                    // Sample channel list item
                    ui.label(RichText::new(t("settings.widgets.preview_channel_item")).size(theme.small_size).color(label_color).strong());
                    ui.add_space(theme.row_gap);
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width(), theme.row_height),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let full_rect = ui.max_rect();
                            let hover = ui.rect_contains_pointer(full_rect);
                            // Mirrors the real chat server-lane row (chat.rs), so the
                            // preview moves when the user edits those lane tokens.
                            let fill = if hover {
                                theme.server_row_hover()
                            } else {
                                theme.server_row_bg()
                            };
                            ui.painter().rect_filled(full_rect, 0.0, fill);
                            ui.add_space(theme.item_padding * 2.0);
                            ui.label(
                                RichText::new("# global") // i18n-exempt: a sample channel's name
                                    .size(theme.body_size)
                                    .color(text_color),
                            );
                        },
                    );

                    ui.add_space(spacing_md);

                    // Sample user list items
                    ui.label(RichText::new(t("settings.widgets.preview_user_item")).size(theme.small_size).color(label_color).strong());
                    ui.add_space(theme.row_gap);
                    ui.horizontal(|ui| {
                        ui.add_space(theme.item_padding);
                        let dot_sz = theme.status_dot_size;
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(dot_sz), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), dot_sz / 2.0, theme.success());
                        ui.label(
                            RichText::new("Bob") // i18n-exempt: a sample person's name
                                .size(theme.body_size)
                                .color(text_color),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(theme.item_padding);
                        let dot_sz = theme.status_dot_size;
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(dot_sz), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), dot_sz / 2.0, preview_offline);
                        ui.label(
                            RichText::new("Charlie") // i18n-exempt: a sample person's name
                                .size(theme.body_size)
                                .color(preview_offline),
                        );
                    });
                });
        });
    });

    // ── Effects test bench (v0.1214) ───────────────────────────────────
    // A safe place to exercise the interactive widget EFFECTS - buttons,
    // toggle, the press-and-hold confirm (both the full-width bar and the
    // icon pinwheel), and the channeling animation - WITHOUT firing any real
    // action. Everything here is inert; the only feedback is a transient
    // "fired (demo)" flash. (Operator asked for a place to confirm the widget
    // effects work without triggering functional buttons.)
    ui.add_space(theme.spacing_lg);
    widgets::section_header(ui, theme, t("settings.widgets.bench"));
    widgets::body_hint(ui, theme, t("settings.widgets.bench_note"));
    ui.add_space(theme.spacing_sm);

    let now = ui.input(|i| i.time);
    let flash_t_id = egui::Id::unique("widget_bench_flash_t");
    let flash_l_id = egui::Id::unique("widget_bench_flash_l");

    // Buttons: every variant, inert.
    ui.label(RichText::new(t("settings.widgets.bench_buttons")).size(theme.body_size).strong().color(theme.text_primary()));
    let mut hit: Option<&str> = None;
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(t("settings.widgets.bench_primary")).hint("settings.widgets.bench_primary_hint").show(ui, theme) { hit = Some(t("settings.widgets.bench_primary_fired")); }
        if widgets::Button::secondary(t("settings.widgets.bench_secondary")).hint("settings.widgets.bench_secondary_hint").show(ui, theme) { hit = Some(t("settings.widgets.bench_secondary_fired")); }
        if widgets::Button::ghost(t("settings.widgets.bench_ghost")).hint("settings.widgets.bench_ghost_hint").show(ui, theme) { hit = Some(t("settings.widgets.bench_ghost_fired")); }
        if widgets::Button::danger(t("settings.widgets.bench_danger")).hint("settings.widgets.bench_danger_hint").show(ui, theme) { hit = Some(t("settings.widgets.bench_danger_fired")); }
    });
    if let Some(l) = hit {
        ui.ctx().data_mut(|d| { d.insert_temp(flash_t_id, now); d.insert_temp(flash_l_id, l.to_string()); });
    }
    ui.add_space(theme.spacing_sm);

    // Toggle: state parked in egui memory so it survives frames without a
    // GuiState field (it's a demo, not a real setting).
    ui.label(RichText::new(t("settings.widgets.bench_toggle")).size(theme.body_size).strong().color(theme.text_primary()));
    let toggle_id = egui::Id::unique("widget_bench_toggle");
    let mut demo_on = ui.ctx().data_mut(|d| d.get_temp(toggle_id).unwrap_or(false));
    if with_hint(ui, "settings.widgets.bench_sample_toggle_hint", |ui| widgets::toggle(ui, theme, t("settings.widgets.bench_sample_toggle"), &mut demo_on)) {
        ui.ctx().data_mut(|d| d.insert_temp(toggle_id, demo_on));
    }
    ui.add_space(theme.spacing_sm);

    // Press-and-hold confirm: the exact gate the destructive chat actions use.
    ui.label(RichText::new(t("settings.widgets.bench_hold")).size(theme.body_size).strong().color(theme.text_primary()));
    widgets::body_hint(ui, theme, t("settings.widgets.bench_hold_note"));
    if crate::gui::pages::chat::hold_to_confirm_button(
        ui, theme, egui::Id::unique("bench_hold_3s"),
        t("settings.widgets.bench_hold_ring_3"), t("settings.widgets.bench_hold_held"), 3.0,
        t("settings.widgets.bench_hold_tooltip"),
    ) {
        ui.ctx().data_mut(|d| { d.insert_temp(flash_t_id, now); d.insert_temp(flash_l_id, t("settings.widgets.bench_hold_3_fired").to_string()); });
    }
    ui.add_space(theme.spacing_xs);
    if crate::gui::pages::chat::hold_to_confirm_button(
        ui, theme, egui::Id::unique("bench_hold_5s"),
        t("settings.widgets.bench_hold_ring_5"), t("settings.widgets.bench_hold_held"), 5.0,
        t("settings.widgets.bench_hold_tooltip"),
    ) {
        ui.ctx().data_mut(|d| { d.insert_temp(flash_t_id, now); d.insert_temp(flash_l_id, t("settings.widgets.bench_hold_5_fired").to_string()); });
    }
    ui.add_space(theme.spacing_xs);
    // The icon-sized pinwheel variant (used e.g. on the forget-server X).
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("settings.widgets.bench_pinwheel")).size(theme.font_size_small).color(theme.text_muted()));
        // Its hint is its tooltip argument, which hold_to_confirm shows on hover.
        if widgets::hold_to_confirm(ui, theme, egui::Id::unique("bench_hold_wheel"), "\u{00B7}", 2.0, t("settings.widgets.bench_pinwheel_tooltip")) { // hint-exempt: its tooltip argument is its hint
            ui.ctx().data_mut(|d| { d.insert_temp(flash_t_id, now); d.insert_temp(flash_l_id, t("settings.widgets.bench_pinwheel_fired").to_string()); });
        }
    });
    ui.add_space(theme.spacing_sm);

    // Channeling: the cycling border on active/attacking things. Uses the real
    // channeling_color so it reflects the user's Animations setting.
    ui.label(RichText::new(t("settings.widgets.bench_channeling")).size(theme.body_size).strong().color(theme.text_primary()));
    widgets::body_hint(ui, theme, t("settings.widgets.bench_channeling_note"));
    let ch_idle = crate::gui::pages::escape_menu::channeling_color(theme, now as f32, false, theme.accent());
    let ch_attack = crate::gui::pages::escape_menu::channeling_color(theme, now as f32, true, theme.danger());
    ui.horizontal_wrapped(|ui| {
        for (label, col) in [(t("settings.widgets.bench_idle"), ch_idle), (t("settings.widgets.bench_attack"), ch_attack)] {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, egui::CornerRadius::same(6), theme.bg_card());
            ui.painter().rect_stroke(rect, egui::CornerRadius::same(6), Stroke::new(2.5_f32, col), egui::epaint::StrokeKind::Inside);
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(theme.font_size_small), theme.text_muted());
            ui.add_space(theme.spacing_xs);
        }
    });
    // Keep the channeling border (and any in-progress hold ring) animating.
    ui.ctx().request_repaint();
    ui.add_space(theme.spacing_sm);

    // Cistercian numerals (experimental) - the native twin of the web Widget
    // Playground's version. One glyph encodes 0-9999 (a digit per corner); past
    // 9999 it chains in base-10000. Marks are painted in the ACCENT colour and
    // the stave in the text colour, so retheming in Appearance recolours it
    // live - the bench doubles as a theme preview (operator 2026-08-25).
    ui.label(RichText::new(t("settings.widgets.cistercian")).size(theme.body_size).strong().color(theme.text_primary()));
    widgets::body_hint(ui, theme, t("settings.widgets.cistercian_note"));

    let cis_id = egui::Id::unique("bench_cistercian_n");
    let cis_dec_id = egui::Id::unique("bench_cistercian_dec");
    let cis_bin_id = egui::Id::unique("bench_cistercian_bin");
    let cis_key_id = egui::Id::unique("bench_cistercian_key");
    let mut cis_n: i64 = ui.ctx().data_mut(|d| d.get_temp(cis_id).unwrap_or(1988));
    let mut cis_dec: bool = ui.ctx().data_mut(|d| d.get_temp(cis_dec_id).unwrap_or(true));
    let mut cis_bin: bool = ui.ctx().data_mut(|d| d.get_temp(cis_bin_id).unwrap_or(true));
    let mut cis_key: bool = ui.ctx().data_mut(|d| d.get_temp(cis_key_id).unwrap_or(true));

    // Wrapping (BUG-432, 2026-11-29): this bench's rows ran past a phone's edge and widened Settings.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("settings.widgets.cistercian_number")).size(theme.font_size_small).color(theme.text_muted()));
        if ui.add(egui::DragValue::new(&mut cis_n).range(0..=999_999_999).speed(1.0)).hint("settings.widgets.cistercian_number_hint").changed() {
            ui.ctx().data_mut(|d| d.insert_temp(cis_id, cis_n));
        }
        ui.add_space(theme.spacing_md);
        if ui.checkbox(&mut cis_dec, t("settings.widgets.cistercian_decimal")).hint("settings.widgets.cistercian_decimal_hint").changed() { ui.ctx().data_mut(|d| d.insert_temp(cis_dec_id, cis_dec)); }
        if ui.checkbox(&mut cis_bin, t("settings.widgets.cistercian_binary")).hint("settings.widgets.cistercian_binary_hint").changed() { ui.ctx().data_mut(|d| d.insert_temp(cis_bin_id, cis_bin)); }
        if ui.checkbox(&mut cis_key, t("settings.widgets.cistercian_key")).hint("settings.widgets.cistercian_key_hint").changed() { ui.ctx().data_mut(|d| d.insert_temp(cis_key_id, cis_key)); }
    });

    let cis_n = cis_n.clamp(0, 999_999_999) as u64;
    // Base-10000 glyph chain, most-significant first.
    let mut cis_groups: Vec<u32> = Vec::new();
    {
        let mut m = cis_n;
        if m == 0 { cis_groups.push(0); } else { while m > 0 { cis_groups.insert(0, (m % 10000) as u32); m /= 10000; } }
    }
    let cis_ngroups = cis_groups.len();
    ui.horizontal_wrapped(|ui| {
        for (i, &val) in cis_groups.iter().enumerate() {
            ui.vertical(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(70.0, 90.0), egui::Sense::hover());
                draw_cistercian(ui.painter(), rect, val, theme.accent(), theme.text_primary());
                if cis_ngroups > 1 {
                    let pow = (cis_ngroups - 1 - i) as u32;
                    ui.label(RichText::new(format!("x{}", 10000u64.pow(pow))).size(theme.font_size_small).color(theme.text_muted()));
                }
            });
            ui.add_space(theme.spacing_sm);
        }
        ui.add_space(theme.spacing_md);
        ui.vertical(|ui| {
            if cis_dec {
                ui.label(RichText::new(tf("settings.widgets.cistercian_decimal_value", &[("n", &cis_n)])).size(theme.font_size_small).color(theme.text_primary()));
            }
            if cis_bin {
                ui.label(RichText::new(tf("settings.widgets.cistercian_binary_value", &[("n", &format!("{cis_n:b}"))])).size(theme.font_size_small).color(theme.text_muted()));
            }
            let low = (cis_n % 10000) as u32;
            let digits = tf("settings.widgets.cistercian_digits", &[
                ("thousands", &((low / 1000) % 10)), ("hundreds", &((low / 100) % 10)), ("tens", &((low / 10) % 10)), ("units", &(low % 10)),
            ]);
            ui.label(RichText::new(digits).size(theme.font_size_small).color(theme.text_muted()));
        });
    });
    // Symbol key: digits 0-9 as small glyphs (0 = the bare stave).
    if cis_key {
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            for d in 0..=9u32 {
                // A glyph of a known size, so the row wraps before it rather than running past a phone's
                // edge (BUG-432, 2026-11-29: a column of unknown width never wrapped).
                ui.allocate_ui_with_layout(egui::vec2(30.0, 60.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 38.0), egui::Sense::hover());
                    draw_cistercian(ui.painter(), rect, d, theme.accent(), theme.text_primary());
                    ui.label(RichText::new(d.to_string()).size(theme.font_size_small).color(theme.text_muted()));
                });
                ui.add_space(theme.spacing_xs);
            }
        });
    }
    ui.add_space(theme.spacing_sm);

    // Transient "fired" flash: visible confirmation that a click / hold
    // completed, without any real action having run.
    let last_t: f64 = ui.ctx().data(|d| d.get_temp(flash_t_id).unwrap_or(0.0));
    // last_t > 0.0 gates out the default (nothing fired yet) so the flash never
    // shows spuriously on the first frames of app life (now is near 0 then too).
    if last_t > 0.0 && now - last_t < 2.0 {
        let l: String = ui.ctx().data(|d| d.get_temp(flash_l_id).unwrap_or_default());
        ui.label(
            RichText::new(tf("settings.widgets.bench_fired", &[("what", &l)]))
                .size(theme.font_size_small)
                .color(theme.success()),
        );
        ui.ctx().request_repaint();
    }
}

/// Paint a Cistercian numeral glyph for `value` (0-9999) into `rect`: marks in
/// `mark_col`, the central stave in `stave_col`. The design space is 140x180
/// (stave cx=70 from y=30 to y=150; arm 42, quadrant depth 40), scaled into
/// `rect`. Mirrors the web /widgets glyph exactly (same digit construction:
/// units top-right, tens top-left, hundreds bottom-right, thousands bottom-left;
/// 1-9 standard, 0 = blank). Used by the Widgets "Effects test bench".
fn draw_cistercian(
    painter: &egui::Painter,
    rect: egui::Rect,
    value: u32,
    mark_col: Color32,
    stave_col: Color32,
) {
    let value = value.min(9999);
    let scale_x = rect.width() / 140.0;
    let scale_y = rect.height() / 180.0;
    let p = |x: f32, y: f32| egui::pos2(rect.left() + x * scale_x, rect.top() + y * scale_y);
    let w = (rect.width().min(rect.height()) / 24.0).max(1.5);
    // Central stave.
    painter.line_segment([p(70.0, 30.0), p(70.0, 150.0)], Stroke::new(w, stave_col));
    let a = 42.0f32;
    let b = 40.0f32;
    // (origin_x, origin_y, x-sign, y-sign) per corner, matching the web QUAD map.
    let quads = [
        (70.0f32, 30.0f32, 1.0f32, 1.0f32),  // units: top-right
        (70.0, 30.0, -1.0, 1.0),             // tens: top-left
        (70.0, 150.0, 1.0, -1.0),            // hundreds: bottom-right
        (70.0, 150.0, -1.0, -1.0),           // thousands: bottom-left
    ];
    let digits = [value % 10, (value / 10) % 10, (value / 100) % 10, (value / 1000) % 10];
    let seg = |name: &str| -> (f32, f32, f32, f32) {
        match name {
            "h_top" => (0.0, 0.0, a, 0.0),
            "h_bot" => (0.0, b, a, b),
            "v_right" => (a, 0.0, a, b),
            "d_tl_br" => (0.0, 0.0, a, b),
            "d_bl_tr" => (0.0, b, a, 0.0),
            _ => (0.0, 0.0, 0.0, 0.0),
        }
    };
    let digit_segs = |d: u32| -> Vec<&'static str> {
        match d {
            1 => vec!["h_top"],
            2 => vec!["h_bot"],
            3 => vec!["d_tl_br"],
            4 => vec!["d_bl_tr"],
            5 => vec!["h_top", "d_bl_tr"],
            6 => vec!["v_right"],
            7 => vec!["h_top", "v_right"],
            8 => vec!["h_bot", "v_right"],
            9 => vec!["h_top", "h_bot", "v_right"],
            _ => Vec::new(),
        }
    };
    for (i, &(ox, oy, sx, sy)) in quads.iter().enumerate() {
        let d = digits[i];
        if d == 0 {
            continue;
        }
        for name in digit_segs(d) {
            let (x1, y1, x2, y2) = seg(name);
            painter.line_segment(
                [p(ox + sx * x1, oy + sy * y1), p(ox + sx * x2, oy + sy * y2)],
                Stroke::new(w, mark_col),
            );
        }
    }
}

/// Settings > Notifications: the whole set, in settings/notifications.rs (2026-10-30,
/// docs/design/notifications.md). It replaced the v0.980 card here, which edited the same synced
/// switches with its words written into the code and quiet hours typed as free text.
pub(crate) fn draw_notifications_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let accent = section_accent(SettingsCategory::Notifications, theme);
    notifications::draw(ui, theme, state, accent);
}

pub(crate) fn draw_wallet_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    use crate::gui::widgets::Hint;
    let hint = state.prefs.settings.hint_display;
    widgets::card(ui, theme, |ui| {
        // Solana address
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("settings.wallet.address")).color(theme.text_secondary()));
            let addr = if state.market.wallet_address.is_empty() {
                t("settings.wallet.not_generated").to_string()
            } else if state.market.wallet_address.len() > 12 {
                format!("{}...{}", humanity_core::text::prefix(&state.market.wallet_address, 6), humanity_core::text::suffix(&state.market.wallet_address, 6))
            } else {
                state.market.wallet_address.clone()
            };
            ui.label(RichText::new(&addr).color(theme.text_muted()).size(theme.font_size_small));
            if !state.market.wallet_address.is_empty() {
                if widgets::Button::secondary(t("common.copy")).hint("settings.wallet.copy_hint").show(ui, theme) {
                    ui.ctx().copy_text(state.market.wallet_address.clone());
                }
            }
        });

        ui.add_space(theme.spacing_md);

        // Network selector
        ui.label(RichText::new(t("settings.wallet.network")).color(theme.text_secondary()).strong());
        ui.add_space(theme.spacing_xs);

        // v0.980 (dead-fields audit): this selector used to edit a Settings
        // field nothing read; the Wallet PAGE drives its own live
        // state.wallet_network. Both selectors now edit that one live field.
        // (The dead "Custom RPC URL" row is gone outright - no code ever
        // consumed it; it returns when the native wallet actually makes RPC
        // calls.)
        ui.horizontal(|ui| {
            for n in [WalletNetwork::Mainnet, WalletNetwork::Devnet, WalletNetwork::Testnet] {
                let is_sel = state.market.wallet_network == n;
                let text_color = if is_sel { theme.text_on_accent() } else { theme.text_secondary() };
                let fill = if is_sel { theme.accent() } else { Color32::TRANSPARENT };
                let tip = match n {
                    WalletNetwork::Mainnet => "settings.wallet.mainnet_hint",
                    WalletNetwork::Devnet => "settings.wallet.devnet_hint",
                    WalletNetwork::Testnet => "settings.wallet.testnet_hint",
                };
                let clicked = ui.add(egui::Button::new(RichText::new(n.label()).color(text_color).size(theme.font_size_body))
                    .fill(fill)
                    .corner_radius(CornerRadius::same(4)))
                    .hint(tip)
                    .clicked();
                if clicked && !is_sel {
                    state.market.wallet_network = n;
                }
            }
        });
        widgets::setting_hint(ui, theme, hint, t("settings.wallet.network_note"));
    });
}

/// Settings > Audio > Videos: where a new video's volume comes from, "My last volume" or "A set
/// volume" with its slider (shown when chosen). The choice is held process-wide
/// (humanity_core::audio::start_volume), edited here; true when it changed (the caller saves).
/// Two choices and a slider, not a third "full" choice: full is the set volume at 100% (the
/// module's doc says why).
fn video_start_choices(ui: &mut egui::Ui, theme: &Theme, hint: crate::gui::HintDisplay, accent: Color32) -> bool {
    use humanity_core::audio::start_volume::{self as start, StartAt};
    use humanity_core::i18n::t;
    use crate::gui::widgets::with_hint;
    let (mut at, mut set) = start::choice();
    let mut changed = false;
    widgets::subsection_header(ui, theme, accent, t("settings.videos"), "");
    widgets::card(ui, theme, |ui| {
        widgets::settings_row(ui, theme, t("settings.video_start"), |ui| {
            for (choice, label, hint_key) in [
                (StartAt::Last, t("settings.video_start_last"), "settings.video_start_last_hint"),
                (StartAt::Set, t("settings.video_start_set"), "settings.video_start_set_hint"),
            ] {
                let active = at == choice;
                if widgets::Button::secondary(label).hint(hint_key).active(active).show(ui, theme) && !active {
                    at = choice;
                    changed = true;
                }
            }
        });
        widgets::setting_hint(ui, theme, hint, t("settings.video_start_hint"));
        if at == StartAt::Set {
            let mut pct = set * 100.0;
            if with_hint(ui, "settings.video_start_volume_hint", |ui| widgets::labeled_slider(ui, theme, t("settings.video_start_volume"), &mut pct, 0.0..=100.0)) {
                set = (pct / 100.0).clamp(0.0, 1.0);
                changed = true;
            }
            widgets::setting_hint(ui, theme, hint, t("settings.video_start_volume_hint"));
        }
        // No control: what every film passes (media/flash_limit.rs), said where people look for what videos do.
        widgets::body_hint(ui, theme, t("settings.video_flashes_note"));
    });
    if changed {
        start::set_choice(at, set);
    }
    changed
}

pub(crate) fn draw_audio_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    use crate::gui::widgets::{with_hint, Hint};
    let hint = state.prefs.settings.hint_display;
    let accent = section_accent(SettingsCategory::Audio, theme);
    widgets::subsection_header(ui, theme, accent, t("settings.audio.volumes"), "");
    widgets::card(ui, theme, |ui| {
        if widgets::labeled_slider(ui, theme, t("settings.audio.master"), &mut state.prefs.settings.master_volume, 0.0..=1.0) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.audio.master_desc"));
        if widgets::labeled_slider(ui, theme, t("settings.audio.music"), &mut state.prefs.settings.music_volume, 0.0..=1.0) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.audio.music_desc"));
        if widgets::labeled_slider(ui, theme, t("settings.audio.sfx"), &mut state.prefs.settings.sfx_volume, 0.0..=1.0) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.audio.sfx_desc"));
        // Interface sounds (v0.1112): button clicks and other UI feedback ride
        // their own "ui" bus, so they can be quieted or silenced without
        // touching game SFX. The toggle is the master switch; the slider is the
        // level. Answers "clicking makes a sound even if I don't click anything
        // is fairly loud" - the click is now gentle by default and fully
        // adjustable here.
        if widgets::toggle(ui, theme, t("settings.audio.ui_sounds"), &mut state.prefs.settings.ui_sounds_enabled) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.audio.ui_sounds_desc"));
        if widgets::labeled_slider(ui, theme, t("settings.audio.ui_volume"), &mut state.prefs.settings.ui_volume, 0.0..=1.0) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.audio.ui_volume_desc"));
        // Notifications (2026-11-07, BUG-265; docs/design/loudness.md rung 4): every notice's chime
        // rides its own bus, so the clicks above can go silent without silencing a notice.
        if with_hint(ui, "settings.notifications_volume_hint", |ui| widgets::labeled_slider(ui, theme, t("settings.notifications_volume"), &mut state.prefs.settings.notifications_volume, 0.0..=1.0)) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.notifications_volume_hint"));
        // Even out loudness (2026-11-06, docs/design/loudness.md): every sound at its kind's
        // loudness (humanity_core::audio::levels). Words by key, its hint its description.
        if with_hint(ui, "settings.even_loudness_hint", |ui| widgets::toggle(ui, theme, t("settings.even_loudness"), &mut state.prefs.settings.even_loudness)) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.even_loudness_hint"));
    });
    // Sound levels (2026-11-06; settings/sound_levels.rs): each shipped sound's own level, on top
    // of Even out loudness, with Play and Reset.
    if sound_levels::draw_kept(ui, theme, hint, accent) {
        state.prefs.settings_dirty = true;
    }
    // What volume a new video starts at (2026-11-06; humanity_core::audio::start_volume): every
    // video the app plays, in chat, on the Files page and on a screen in the world.
    if video_start_choices(ui, theme, hint, accent) {
        state.prefs.settings_dirty = true;
    }
    // Instruments (2026-11-06, music.md rung 6): the recorded instruments the music plays.
    instruments::draw_instruments(ui, theme, hint, accent, &mut crate::instrument_packs::ui::shared());
    // Voice (v0.485). Device selectors + a mic loopback test (toggle) with a live
    // level meter, so you can confirm capture + playback and pick devices. The
    // full in-app voice transport is being built in phases.
    widgets::subsection_header(ui, theme, accent, t("settings.audio.voice"), "");
    widgets::card(ui, theme, |ui| {
        // Enumerate audio devices once (cpal enumeration is slow, and the active
        // test repaints at 60fps, so never enumerate per frame). Refresh on demand.
        if !state.prefs.audio_devices_loaded {
            state.prefs.audio_input_devices = crate::net::voice::list_input_devices();
            state.prefs.audio_output_devices = crate::net::voice::list_output_devices();
            state.prefs.audio_devices_loaded = true;
        }
        let in_devs = state.prefs.audio_input_devices.clone();
        let out_devs = state.prefs.audio_output_devices.clone();
        // Mark settings dirty on a device pick so the choice persists to
        // config.json (the combos alone never set the dirty flag, so a
        // device selection silently failed to save; wiring-audit fix).
        let mut dev_changed = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("settings.audio.input")).size(theme.font_size_small).color(theme.text_secondary()));
            egui::ComboBox::from_id_salt("audio_in_dev")
                .selected_text(if state.prefs.audio_input_device.is_empty() { t("settings.audio.system_default").to_string() } else { state.prefs.audio_input_device.clone() })
                .show_ui(ui, |ui| {
                    if ui.selectable_value(&mut state.prefs.audio_input_device, String::new(), t("settings.audio.system_default")).hint("settings.audio.input_default_hint").changed() {
                        dev_changed = true;
                    }
                    for d in &in_devs {
                        if ui.selectable_value(&mut state.prefs.audio_input_device, d.clone(), d).hint("settings.audio.input_device_hint").changed() {
                            dev_changed = true;
                        }
                    }
                })
                .response
                .hint("settings.audio.input_hint");
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("settings.audio.output")).size(theme.font_size_small).color(theme.text_secondary()));
            egui::ComboBox::from_id_salt("audio_out_dev")
                .selected_text(if state.prefs.audio_output_device.is_empty() { t("settings.audio.system_default").to_string() } else { state.prefs.audio_output_device.clone() })
                .show_ui(ui, |ui| {
                    if ui.selectable_value(&mut state.prefs.audio_output_device, String::new(), t("settings.audio.system_default")).hint("settings.audio.output_default_hint").changed() {
                        dev_changed = true;
                    }
                    for d in &out_devs {
                        if ui.selectable_value(&mut state.prefs.audio_output_device, d.clone(), d).hint("settings.audio.output_device_hint").changed() {
                            dev_changed = true;
                        }
                    }
                })
                .response
                .hint("settings.audio.output_hint");
        });
        if dev_changed {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.audio.devices_desc"));
        if widgets::Button::ghost(t("settings.audio.refresh")).hint("settings.audio.refresh_hint").show(ui, theme) {
            state.prefs.audio_devices_loaded = false;
        }

        // ── Input processing (v0.488): gain, noise filter, transmit mode ──
        ui.add_space(theme.spacing_sm);
        // Mic gain, 0-200% (100% = unchanged). Stored as a 0.0..=2.0 multiplier.
        let mut gain_pct = state.calls.voice_gain * 100.0;
        if widgets::labeled_slider(ui, theme, t("settings.audio.gain"), &mut gain_pct, 0.0..=200.0) {
            state.calls.voice_gain = (gain_pct / 100.0).clamp(0.0, 2.0);
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.audio.gain_desc"));

        // Noise filter mode.
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("settings.audio.noise_filter")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.horizontal_wrapped(|ui| {
            for m in crate::net::voice::VoiceFilterMode::ALL {
                let selected = state.calls.voice_filter_mode == m;
                // Each choice's words say "No AI" or "AI" (the AI rule: only RNNoise is AI).
                if ui.selectable_label(selected, t(m.label_key())).hint(m.hint_key()).clicked() && !selected {
                    state.calls.voice_filter_mode = m;
                    state.prefs.settings_dirty = true;
                }
            }
        });
        widgets::setting_hint(ui, theme, hint, humanity_core::i18n::t(state.calls.voice_filter_mode.hint_key()));

        // Echo cancelling (2026-12-02): ours on the desktop; on a phone, the phone's own.
        if crate::net::voice::OWN_ECHO_CANCELLER {
            if widgets::toggle(ui, theme, humanity_core::i18n::t("settings.voice_echo_cancel"), &mut state.calls.voice_echo_cancel) {
                state.prefs.settings_dirty = true;
            }
            widgets::setting_hint(ui, theme, hint, humanity_core::i18n::t("settings.voice_echo_cancel_hint"));
        } else {
            widgets::setting_hint(ui, theme, hint, humanity_core::i18n::t("settings.voice_echo_cancel_phone"));
        }

        // Transmit mode.
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("settings.audio.transmit")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.horizontal_wrapped(|ui| {
            use crate::net::voice::VoiceTransmitMode;
            for m in VoiceTransmitMode::ALL {
                let selected = state.calls.voice_transmit_mode == m;
                if ui.selectable_label(selected, t(m.label_key())).hint(m.hint_key()).clicked() && !selected {
                    state.calls.voice_transmit_mode = m;
                    state.prefs.settings_dirty = true;
                }
            }
        });
        widgets::setting_hint(ui, theme, hint, t(state.calls.voice_transmit_mode.hint_key()));

        // Push key binding (push-to-talk / push-to-mute only): the keymap's push_to_talk, armed
        // here as on the Controls page (the raw winit handler takes the key, so it can bind
        // CapsLock and read it in-game; settings_controls.rs).
        if state.calls.voice_transmit_mode.uses_key() {
            ui.add_space(theme.spacing_xs);
            super::settings_controls::push_key_row(ui, theme, state);
        }

        // Activation threshold (voice-activated only). Stored 0.0..=1.0, shown as %.
        if state.calls.voice_transmit_mode == crate::net::voice::VoiceTransmitMode::VoiceActivated {
            let mut vad_pct = state.calls.voice_vad_threshold * 100.0;
            if widgets::labeled_slider(ui, theme, t("settings.audio.threshold"), &mut vad_pct, 0.0..=30.0) {
                state.calls.voice_vad_threshold = (vad_pct / 100.0).clamp(0.0, 1.0);
                state.prefs.settings_dirty = true;
            }
            widgets::setting_hint(ui, theme, hint, t("settings.audio.threshold_desc"));
        }

        ui.add_space(theme.spacing_sm);
        widgets::body_hint(ui, theme, t("settings.audio.test_note"));
        ui.add_space(theme.spacing_xs);

        // Toggle button. While active it gets an animated RGB border (same channeling
        // color as the nav) so it is unmistakably live, and the section repaints so
        // the meter stays live.
        let active = state.calls.mic_test_active;
        let label = if active { t("settings.audio.test_stop") } else { t("settings.audio.test_start") };
        let btn = ui.horizontal(|ui| widgets::Button::secondary(label).hint("settings.audio.test_hint").active(active).show(ui, theme));
        if active {
            let time = ui.ctx().input(|i| i.time) as f32;
            let col = crate::gui::pages::escape_menu::channeling_color(theme, time, false, theme.accent());
            ui.painter().rect_stroke(
                btn.response.rect.expand(2.0),
                egui::CornerRadius::same(theme.border_radius as u8),
                egui::Stroke::new(2.0_f32, col),
                egui::StrokeKind::Outside,
            );
            ui.ctx().request_repaint();
        }
        if btn.inner {
            state.calls.mic_test_active = !state.calls.mic_test_active;
        }

        // Live mic level meter + status.
        ui.add_space(theme.spacing_xs);
        let lvl = state.calls.mic_meter.clamp(0.0, 1.0);
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().min(280.0), 10.0),
            egui::Sense::hover(),
        );
        ui.painter().rect_filled(rect, egui::CornerRadius::same(2), theme.bg_card());
        if lvl > 0.001 {
            let fill = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * lvl, rect.height()));
            let col = if lvl > 0.7 { theme.danger() } else { theme.success() };
            ui.painter().rect_filled(fill, egui::CornerRadius::same(2), col);
        }
        let status = crate::net::voice::mic_status();
        if !status.is_empty() {
            ui.label(RichText::new(status).size(theme.font_size_small).color(theme.text_secondary()));
        }
        // While the test runs, show whether the transmit gate is open right now,
        // so push-to-talk / voice-activated modes are visibly working.
        if state.calls.mic_test_active {
            let (txt, col) = if crate::net::voice::is_transmitting() {
                (t("settings.audio.transmitting"), theme.success())
            } else {
                (t("settings.audio.silent"), theme.text_muted())
            };
            ui.label(RichText::new(txt).size(theme.font_size_small).color(col));
        }
    });
}

/// One graphics preset from data/gui/graphics_presets.json.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct GraphicsPreset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub values: serde_json::Map<String, serde_json::Value>,
    /// A preset never listed in Settings: the rigs' "minimum" (2026-10-22, engine::low_impact, which a
    /// rig asks for while the operator uses his PC) and "simplest" (the tray's Start with the simplest
    /// settings, base service piece 1e, 2026-12-15).
    #[serde(default)]
    pub unlisted: bool,
}

#[derive(Debug, Default, serde::Deserialize)]
struct GraphicsPresetsFile {
    #[serde(default)]
    presets: Vec<GraphicsPreset>,
}

/// The presets Settings lists, read from disk each call (a click, not a frame). An `unlisted`
/// preset (engine::low_impact's two) is never among them.
pub fn graphics_presets() -> Vec<GraphicsPreset> {
    std::fs::read_to_string("data/gui/graphics_presets.json")
        .ok()
        .and_then(|t| serde_json::from_str::<GraphicsPresetsFile>(&humanity_core::data_words::text("gui/graphics_presets.json", t)).ok())
        .map(|f| f.presets.into_iter().filter(|p| !p.unlisted).collect())
        .unwrap_or_default()
}

/// Apply a preset's values to the live settings. Keys are SettingsState
/// field names; an unknown key is logged and skipped so the data file can
/// name a setting before the code learns it. Marks the settings dirty so
/// the usual save path persists them (cloud_res_div rides GuiState).
pub fn apply_graphics_preset(state: &mut GuiState, p: &GraphicsPreset) {
    let f = |v: &serde_json::Value| v.as_f64().map(|x| x as f32);
    let b = |v: &serde_json::Value| v.as_bool();
    for (k, v) in &p.values {
        let s = &mut state.prefs.settings;
        let ok = match k.as_str() {
            "cloud_quality" => { if let Some(x) = v.as_str() { s.cloud_quality = x.to_string(); true } else { false } }
            "bounced_light_detail" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::bounced_light_detail::is_detail_level(x)) { s.bounced_light_detail = x.to_string(); true } else { false } }
            "cloud_res_div" => { if let Some(x) = v.as_u64() { state.world_dev.cloud_dev_res_div = (x as u32).clamp(1, 4); true } else { false } }
            "planet_detail" => { if let Some(x) = b(v) { s.planet_detail = x; true } else { false } }
            "planet_chunked" => { if let Some(x) = b(v) { s.planet_chunked = x; true } else { false } }
            "planet_surface_detail" => { if let Some(x) = b(v) { s.planet_surface_detail = x; true } else { false } }
            "terrain_lod_fade" => { if let Some(x) = b(v) { s.terrain_lod_fade = x; true } else { false } }
            "planet_atmo_scatter" => { if let Some(x) = b(v) { s.planet_atmo_scatter = x; true } else { false } }
            "planet_clouds" => { if let Some(x) = b(v) { s.planet_clouds = x; true } else { false } }
            "live_weather" => { if let Some(x) = b(v) { s.live_weather = x; true } else { false } }
            "lightning" => { if let Some(x) = b(v) { s.lightning = x; true } else { false } }
            "sun_shadows" => { if let Some(x) = b(v) { s.sun_shadows = x; true } else { false } }
            "open_sky" => { if let Some(x) = b(v) { s.open_sky = x; true } else { false } }
            "surface_finishes" => { if let Some(x) = b(v) { s.surface_finishes = x; true } else { false } }
            "film_blur" => { if let Some(x) = b(v) { s.film_blur = x; true } else { false } }
            "far_gardens" => { if let Some(x) = b(v) { s.far_gardens = x; true } else { false } }
            "surface_reflections" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::reflect::is_level(x)) { s.surface_reflections = x.to_string(); true } else { false } }
            "local_shadows" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::local_shadows::is_level(x)) { s.local_shadows = x.to_string(); true } else { false } }
            "real_waves" => { if let Some(x) = b(v) { s.real_waves = x; true } else { false } }
            "effects" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::effect_levels::levels().iter().any(|l| l.id == **x)) { s.effects = x.to_string(); true } else { false } }
            "sky_constellations" => { if let Some(x) = b(v) { s.sky_constellations = x; true } else { false } }
            "sky_milkyway_glow" => { if let Some(x) = b(v) { s.sky_milkyway_glow = x; true } else { false } }
            "sky_star_halos" => { if let Some(x) = b(v) { s.sky_star_halos = x; true } else { false } }
            "planet_lod_px" => { if let Some(x) = f(v) { s.planet_lod_px = x; true } else { false } }
            "terrain_split_px" => { if let Some(x) = f(v) { s.terrain_split_px = x; true } else { false } }
            "terrain_patch_budget" => { if let Some(x) = f(v) { s.terrain_patch_budget = x; true } else { false } }
            "terrain_detail_distance" => { if let Some(x) = f(v) { s.terrain_detail_distance = x; true } else { false } }
            "terrain_builds_per_frame" => { if let Some(x) = f(v) { s.terrain_builds_per_frame = x; true } else { false } }
            "tree_model_distance" => { if let Some(x) = f(v) { s.tree_model_distance = x; true } else { false } }
            "near_tree_budget" => { if let Some(x) = f(v) { s.near_tree_budget = x; true } else { false } }
            "grass_far_m" => { if let Some(x) = f(v) { s.grass_far_m = x; true } else { false } }
            "grass_harvest_cap" => { if let Some(x) = f(v) { s.grass_harvest_cap = x; true } else { false } }
            "tree_density" => { if let Some(x) = f(v) { s.tree_density = x; true } else { false } }
            "grass_density" => { if let Some(x) = f(v) { s.grass_density = x; true } else { false } }
            "grass_detail" => { if let Some(x) = f(v) { s.grass_detail = x; true } else { false } }
            "veg_tree_card_m" => { if let Some(x) = f(v) { s.veg_tree_card_m = x; true } else { false } }
            "water_detail_depth" => { if let Some(x) = f(v) { s.water_detail_depth = x; true } else { false } }
            "shadow_strength" => { if let Some(x) = f(v) { s.shadow_strength = x; true } else { false } }
            "aerial_strength" => { if let Some(x) = f(v) { s.aerial_strength = x; true } else { false } }
            "godray_intensity" => { if let Some(x) = f(v) { s.godray_intensity = x; true } else { false } }
            "near_shade" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::near_shade::levels().iter().any(|l| l.id == *x)) { s.near_shade = x.to_string(); true } else { false } }
            "surface_relief" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::surface_relief::levels().iter().any(|l| l.id == *x)) { s.surface_relief = x.to_string(); true } else { false } }
            "clear_water" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::clear_water::levels().iter().any(|l| l.id == *x)) { s.clear_water = x.to_string(); true } else { false } }
            "screens_light" => { if let Some(x) = b(v) { s.screens_light = x; true } else { false } }
            "hdr_display" => { if let Some(x) = b(v) { s.hdr_display = x; true } else { false } }
            "render_scale" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::taa::render_scale::levels().iter().any(|l| l.id == *x)) { s.render_scale = x.to_string(); true } else { false } }
            "picture_look" => { if let Some(x) = v.as_str() { s.picture_look = x.to_string(); true } else { false } }
            "picture_look_strength" => { if let Some(x) = f(v) { s.picture_look_strength = x; true } else { false } }
            "depth_of_field" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::camera_blur::FOCUS_CHOICES.contains(x)) { s.depth_of_field = x.to_string(); true } else { false } }
            "motion_blur" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::camera_blur::MOTION_CHOICES.contains(x)) { s.motion_blur = x.to_string(); true } else { false } }
            "motion_blur_strength" => { if let Some(x) = f(v) { s.motion_blur_strength = x; true } else { false } }
            "lit_air" => { if let Some(x) = v.as_str().filter(|x| crate::renderer::lit_air::levels().iter().any(|l| l.id == *x)) { s.lit_air = x.to_string(); true } else { false } }
            "bloom_strength" => { if let Some(x) = f(v) { s.bloom_strength = x; true } else { false } }
            "eyes_adapt_gradually" => { if let Some(x) = b(v) { s.eyes_adapt_gradually = x; true } else { false } }
            "eyes_adapt_colour" => { if let Some(x) = b(v) { s.eyes_adapt_colour = x; true } else { false } }
            "night_sight" => { if let Some(x) = b(v) { s.night_sight = x; true } else { false } }
            "brightness_stops" => { if let Some(x) = f(v) { s.brightness_stops = x; true } else { false } }
            "planet_max_subdiv" => { if let Some(x) = f(v) { s.planet_max_subdiv = x; true } else { false } }
            "sky_milkyway_intensity" => { if let Some(x) = f(v) { s.sky_milkyway_intensity = x; true } else { false } }
            "render_distance" => { if let Some(x) = f(v) { s.render_distance = x; true } else { false } }
            _ => false,
        };
        if !ok {
            log::warn!("[GraphicsPreset] {}: key {} not applied (unknown or wrong type)", p.id, k);
        }
    }
    state.prefs.settings_dirty = true;
    log::info!("[GraphicsPreset] applied {}", p.id);
}

/// Settings > Gameplay (v0.791): survival tuning + which home design loads.
/// Born from an operator field report ("disable the wolves... extend the
/// dehydration time. I keep getting killed and its annoying").
pub(crate) fn draw_gameplay_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    use crate::gui::widgets::Hint;
    let hint = state.prefs.settings.hint_display;
    // ── Play mode (task #50): Normal | Creative | Dev ──
    // The one ladder every cheat/scope gate hangs off; see
    // crate::config::PlayMode for the full design + tested truth table.
    // Applies LIVE: the gates (construction scope, Dev page, creative flag,
    // fly/FTL) read the mode per frame, no world reload needed.
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("settings.gameplay.play_mode")).color(theme.text_secondary()).strong());
        widgets::setting_hint(ui, theme, hint, t("settings.gameplay.play_mode_desc"));
        for mode in crate::config::PlayMode::ALL {
            let selected = state.prefs.settings.play_mode == mode;
            if ui.radio(selected, RichText::new(t(mode.label_key())).color(theme.text_primary())).clicked()
                && !selected
            {
                state.prefs.settings.play_mode = mode;
                // The mode PRESETS the creative (free resources) flag right
                // now; the per-frame bridge in lib.rs keeps Normal honest even
                // if something else flips the flag later. Deliberately does
                // NOT touch the Vitals drain slider below -- vitals stay a
                // separate knob you pair with Creative if you want needs
                // paused (per the mode's own description).
                state.player.creative_mode =
                    mode.allows(crate::config::Capability::FreeResources);
                state.prefs.settings_dirty = true; // persists play_mode to config.json
            }
            widgets::setting_hint(ui, theme, hint, t(mode.hint_key()));
        }
        // Multiplayer honesty note (task #50; ship homes increment 5,
        // 2026-10-05): in a shared world the ship is the server's, so even the
        // Dev mode builds only on its own plot and leaves the ship's structure
        // alone there (`config::ship_editing_for`: the build editor's ship
        // scope, its save of the ship file, building off your plot). The HUD
        // tag is force-shown so nobody can pass off a Dev-mode screenshot as
        // survival play.
        if state.world_people.copresence_active {
            ui.label(
                RichText::new(t("settings.gameplay.shared_world_note"))
                .color(theme.warning())
                .size(theme.font_size_small),
            );
        }
    });
    ui.add_space(theme.spacing_md);
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("settings.gameplay.survival")).color(theme.text_secondary()).strong());
        ui.add_space(theme.spacing_xs);
        // The settings with levels (2026-11-11): hostile wildlife, the vitals drain, body heat,
        // illness and injury, farm animals, the walking pace, animation, carrying weight, death and
        // the mining drone, each a row of data/gameplay/levels.json (settings_gameplay.rs); its
        // "garden" group is drawn further down.
        super::settings_gameplay::draw_group(ui, theme, state, hint, crate::gui::gameplay_levels::SURVIVAL);

        // Your body in first person and Reduce motion (2026-11-10, character animation rung 2b):
        // the operator's question 4, "yes, with a Settings switch and a Reduce motion option".
        ui.add_space(theme.spacing_sm);
        if crate::gui::widgets::with_hint(ui, "settings.fp_body_hint", |ui| widgets::toggle(ui, theme, t("settings.fp_body"), &mut state.prefs.settings.fp_body)) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.fp_body_note"));
        if crate::gui::widgets::with_hint(ui, "settings.reduce_motion_hint", |ui| widgets::toggle(ui, theme, t("settings.reduce_motion"), &mut state.prefs.settings.reduce_motion)) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.reduce_motion_note"));
        ui.add_space(theme.spacing_sm);
        // Survival bars on the HUD (2026-09-25): the simple and full modes of
        // the same readout, plus the default that shows a need when it matters.
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("settings.gameplay.hud_vitals")).color(theme.text_secondary()));
        ui.horizontal(|ui| {
            for mode in crate::config::HudVitals::ALL {
                let selected = state.prefs.settings.hud_vitals == mode;
                if ui.radio(selected, RichText::new(t(mode.label_key())).color(theme.text_primary())).hint("settings.gameplay.hud_vitals_desc").clicked()
                    && !selected
                {
                    state.prefs.settings.hud_vitals = mode;
                    state.prefs.settings_dirty = true;
                }
            }
        });
        widgets::setting_hint(ui, theme, hint, t("settings.gameplay.hud_vitals_desc"));

        ui.add_space(theme.spacing_lg);
        // The garden's and the ship's levels (2026-11-12): garden pests, pollination, soil pH,
        // picking and ship life support, the rows of data/gameplay/levels.json's "garden" group
        // (settings_gameplay.rs), each level saying what it changes. They were hand-drawn
        // switches here until then (pollination and soil pH only Off / On).
        ui.label(RichText::new(t("gameplay.garden_heading")).color(theme.text_secondary()).strong());
        super::settings_gameplay::draw_group(ui, theme, state, hint, "garden");
        ui.add_space(theme.spacing_lg);
        // Time (2026-09-27): the one game clock's three settings, in their
        // own module because this file is past its size.
        super::settings_time::draw(ui, theme, state, hint);
        // Garden updates (2026-10-31, farm-clock.md rung 2): how often the farm advances.
        super::settings_garden::draw(ui, theme, state, hint);
        // Fresh world each launch (operator, 2026-09-25): every session starts
        // from the default home, so what you see is what a new player gets. Off
        // by default since 2026-10-04 (progress is kept between launches).
        ui.add_space(theme.spacing_sm);
        if widgets::toggle(ui, theme, t("settings.gameplay.fresh_world"), &mut state.prefs.settings.fresh_world_each_launch) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.gameplay.fresh_world_desc"));
        // Offline progression (operator, 2026-09-21). The companion to 1x: at
        // real agricultural time the wait happens while you are away.
        ui.add_space(theme.spacing_sm);
        if widgets::toggle(ui, theme, t("settings.gameplay.offline"), &mut state.prefs.settings.offline_progression) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.gameplay.offline_desc"));

        ui.add_space(theme.spacing_lg);
        // Where you live (ship homes increment 6, lane 1E, where_you_live.rs): the live save's
        // start and household, with the household sub-choice (a homestead's "A family of three"
        // or "Just you", which picks data/machines/home.ron or home_solo.ron). It replaced "Home
        // Design", one Family/Solo setting per install in AppConfig, which did nothing once the
        // household file followed the save (Wave 0). The household is the save's, never AppConfig's.
        super::where_you_live::draw_settings_section(ui, theme, state);
        // Pipe markings (2026-10-04, engine::pipe_markers; the dual-mode house rule). The
        // colours are the ship's scheme, ISO 14726 (data/piping/marking_schemes.ron).
        ui.add_space(theme.spacing_lg);
        ui.label(RichText::new(t("settings.gameplay.pipes")).color(theme.text_secondary()).strong());
        ui.add_space(theme.spacing_xs);
        // The explanation is built from the scheme's data (its name, the marker interval, the
        // colours), so it cannot drift from what the pipes show (2026-10-04 review).
        widgets::setting_hint(ui, theme, hint, humanity_ship::pipe_marking::settings_hint_text());
        ui.horizontal(|ui| {
            for (full, label, tip) in [
                (false, t("settings.gameplay.pipes_simplified"), "settings.gameplay.pipes_simplified_hint"),
                (true, t("settings.gameplay.pipes_full"), "settings.gameplay.pipes_full_hint"),
            ] {
                let selected = state.prefs.settings.pipe_marking_full == full;
                if ui.radio(selected, RichText::new(label).color(theme.text_primary())).hint(tip).clicked() && !selected {
                    state.prefs.settings.pipe_marking_full = full;
                    state.prefs.settings_dirty = true;
                }
            }
        });
    });
}

pub(crate) fn draw_controls_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    let hint = state.prefs.settings.hint_display;
    widgets::card(ui, theme, |ui| {
        // Range max 1.0 keeps the slider in the usable band AND selects the widget's
        // 2-decimal display (max <= 1.0), so a low value like 0.11 is visible and tunable
        // instead of rounding to "0.1". 1.0 here is a fast 0.01 rad per mouse-pixel.
        if widgets::labeled_slider(ui, theme, t("settings.controls.mouse_sensitivity"), &mut state.prefs.settings.mouse_sensitivity, 0.02..=1.0) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.controls.mouse_sensitivity_desc"));
        if widgets::toggle(ui, theme, t("settings.controls.invert_y"), &mut state.prefs.settings.invert_y) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.controls.invert_y_desc"));
        // Aim assist on in-world screens (2026-11-06, docs/design/in-world-screens.md): on by
        // default; the cone's range is data/gui/screens.json's.
        {
            if widgets::toggle(ui, theme, t("settings.screen_aim_assist"), &mut state.prefs.settings.screen_aim_assist) {
                state.prefs.settings_dirty = true;
            }
            widgets::setting_hint(ui, theme, hint, t("settings.screen_aim_assist_hint"));
            let aim = &crate::gui::screen_tuning::tuning().aim;
            if widgets::labeled_slider(ui, theme, t("settings.screen_aim_cone"), &mut state.prefs.settings.screen_aim_cone_deg, aim.cone_deg_min..=aim.cone_deg_max) {
                state.prefs.settings_dirty = true;
            }
            widgets::setting_hint(ui, theme, hint, t("settings.screen_aim_cone_hint"));
            // Crouch: held or toggled (2026-11-09, the look's small step from rung 2a's report), so
            // someone who cannot hold a key can still crouch. Hold is the default.
            use crate::gui::widgets::Hint;
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(t("settings.crouch_mode")).color(theme.text_secondary()));
            ui.horizontal(|ui| {
                for (toggle, label, tip) in [(false, "settings.crouch_hold", "settings.crouch_hold_hint"), (true, "settings.crouch_toggle", "settings.crouch_toggle_hint")] {
                    let selected = state.prefs.settings.crouch_toggle == toggle;
                    if ui.radio(selected, RichText::new(t(label)).color(theme.text_primary())).hint(tip).clicked() && !selected {
                        state.prefs.settings.crouch_toggle = toggle;
                        state.prefs.settings_dirty = true;
                    }
                }
            });
            widgets::setting_hint(ui, theme, hint, t("settings.crouch_mode_hint"));
        }

        // The keys (2026-12-08): every action by group, from data/keybinds.toml and the
        // person's own key file, which this page writes (settings_controls.rs).
        super::settings_controls::draw_keys(ui, theme, state);
    });
    // The key files are plain text a person may change by hand (operator, 2026-12-08), and the
    // keys the operating system keeps are listed with why.
    super::settings_controls::draw_file_card(ui, theme, state);
    super::settings_controls::draw_reserved_card(ui, theme, state);
}

pub(crate) fn draw_privacy_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    let hint = state.prefs.settings.hint_display;
    // Privacy tiers (2026-08-23): the preset chooser + the server-enforced
    // presence switch live in pages::privacy (shared with the first-connect
    // modal). The old standalone "Show Online Status" toggle merged into it
    // — it used to be written to config and read by NOTHING; the same field
    // now drives the relay's privacy_update.
    widgets::card(ui, theme, |ui| {
        crate::gui::pages::privacy::draw_privacy_content(ui, theme, state);
    });
    ui.add_space(theme.spacing_sm);
    // Files in messages (2026-10-11): who files are taken from, pictures, the attach button.
    widgets::card(ui, theme, |ui| crate::gui::pages::files::in_messages::draw_files_in_messages(ui, theme, state));
    ui.add_space(theme.spacing_sm);
    // Calls and voice rooms (10p, 2026-10-22): how they connect, and who sees the person's address.
    widgets::card(ui, theme, |ui| calls::draw_calls(ui, theme, state));
    ui.add_space(theme.spacing_sm);
    // (A "Profile Visible to Others" toggle stood here until 2026-11-03, BUG-235: saved, loaded
    // and read by nothing, so turning it off hid nothing. Removed; the privacy card above now
    // says what each switch hides and what stays visible. A real one is a design question:
    // docs/BUGS.md BUG-235.)
    // The readable web (2026-09-16): in-app fetching of websites is an
    // explicit opt-in, OFF by default and separate from the tier presets,
    // so choosing a tier never quietly turns web access on. The hint says
    // exactly what leaves the machine, per the GUI-first rule: nobody should
    // have to read a design doc to know what a switch sends.
    widgets::card(ui, theme, |ui| {
        if widgets::toggle(ui, theme, t("settings.readable_web.toggle"), &mut state.prefs.settings.readable_web) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.readable_web.desc"));
    });
}

/// Settings > Media (2026-09-18): where ffmpeg is, for the in-world video
/// screens. A chosen video the app does not play itself (an MKV, a MOV, an
/// AVI, a disc) plays through the machine's ffmpeg as it goes (since
/// 2026-11-13; it was converted once ahead until then); this row is the one
/// place to point the app at it when auto-detection fails. The screen's
/// own error text names this section ("set its path in Settings > Media"),
/// so the label and the section name must not drift apart.
pub(crate) fn draw_media_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    use crate::gui::widgets::Hint;
    let hint = state.prefs.settings.hint_display;
    widgets::card(ui, theme, |ui| {
        widgets::form_row(ui, theme, t("settings.media.ffmpeg_path"), |ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut state.prefs.settings.ffmpeg_path).touch(ui)
                    .desired_width(320.0)
                    .hint_text(t("settings.media.ffmpeg_placeholder")),
            )
            .hint("settings.media.ffmpeg_box_hint");
            // Commit on Enter, on leaving the field, or with Save: the
            // value is read live by the next conversion, so it is written
            // to config as soon as it settles.
            let enter = resp.lost_focus();
            let save = widgets::Button::secondary(t("common.save")).hint("settings.media.save_hint").show(ui, theme);
            if widgets::Button::secondary(t("settings.media.browse")).hint("settings.media.browse_hint").show(ui, theme) {
                // The picker lists executables on Windows and everything on
                // other platforms (a Linux ffmpeg has no extension).
                let exts: &[&str] = if cfg!(target_os = "windows") { &["exe"] } else { &[] };
                let start = std::path::Path::new(state.prefs.settings.ffmpeg_path.trim())
                    .parent()
                    .filter(|p| p.is_dir())
                    .map(|p| p.to_path_buf());
                state.tools.ffmpeg_picker = Some(
                    crate::gui::widgets::file_browser::FilePickerState::new(exts, 0)
                        .starting_in(start)
                        .with_pick_verb(t("settings.media.pick_verb")),
                );
            }
            if enter || save {
                state.save_settings();
            }
        });
        // What the setting resolves to right now, so a wrong path is
        // visible here and not only on a wall screen's error page.
        let status = media_status_line(&state.prefs.settings.ffmpeg_path);
        ui.label(RichText::new(status).size(theme.font_size_small).color(theme.text_muted()));
        widgets::setting_hint(
            ui,
            theme,
            hint,
            &humanity_core::i18n::t("settings.media_ffmpeg_hint"),
        );
    });
    // The ffmpeg picker modal (take/put keeps the borrow simple).
    if let Some(mut picker) = state.tools.ffmpeg_picker.take() {
        use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult};
        match file_picker_modal(ui.ctx(), theme, &mut picker, t("settings.media.pick_title")) {
            FilePickerResult::Open => state.tools.ffmpeg_picker = Some(picker),
            FilePickerResult::Cancelled => {}
            FilePickerResult::Picked(paths) => {
                if let Some(path) = paths.first() {
                    state.prefs.settings.ffmpeg_path = path.display().to_string();
                    state.save_settings();
                }
            }
        }
    }
}

/// The "found ffmpeg at ..." line, re-resolved at most every two seconds
/// for a given setting: resolving walks every PATH directory and reads
/// data/media/ingest.json, dozens of file checks, too many to repeat on
/// every frame the Settings page is open. A reuse rebuilt on a schedule, so
/// it obeys the one reuse switch (humanity_core::reuse): with it off, the
/// line is worked out on every frame.
fn media_status_line(setting: &str) -> String {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    /// reuse: site: Settings > Media's "Found ffmpeg" line, worked out at most every two seconds,
    /// and on every frame with the switch off.
    static CACHE: OnceLock<Mutex<Option<(String, String, Instant)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    let mut g = cache.lock().unwrap();
    if let Some((for_setting, line, at)) = g.as_ref() {
        if humanity_core::reuse::enabled() && for_setting == setting && at.elapsed() < Duration::from_secs(2) {
            return line.clone();
        }
    }
    let line = crate::media::ffmpeg::ffmpeg_status_line(setting);
    *g = Some((setting.to_string(), line.clone(), Instant::now()));
    line
}

/// Open a folder (or a file's parent folder) in the OS file manager.
/// Windows explorer / macOS open / Linux xdg-open; spawn-and-forget.
pub(crate) fn open_in_file_manager(path: &std::path::Path) {
    let dir = if path.is_file() { path.parent().unwrap_or(path) } else { path };
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(dir).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(dir).spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    // A phone app may start only its own code (Android rung A1): no file manager to open yet.
    #[cfg(target_os = "android")]
    log::info!("open folder: no file manager to open on a phone yet ({})", dir.display());
}

/// One "label: path [Open]" row for the Storage section. The Open button
/// only renders when the path exists (nothing to show otherwise).
fn storage_path_row(ui: &mut egui::Ui, theme: &Theme, label: &str, path: &std::path::Path) {
    use humanity_core::i18n::{t, tf};
    use crate::gui::widgets::with_hint;
    // Wrapping (BUG-432): a long folder path ran past a phone's edge.
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(tf("settings.data.path_label", &[("label", &label)]))
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
        ui.label(
            RichText::new(path.display().to_string())
                .size(theme.font_size_small)
                .color(theme.text_primary()),
        );
        if path.exists() && with_hint(ui, "settings.data.open_hint", |ui| widgets::compact_button(ui, theme, t("settings.data.open"), widgets::ButtonVariant::Secondary)) {
            open_in_file_manager(path);
        }
    });
}

/// The snapshot listing as cached in egui temp memory: (egui time it was read,
/// every slot with its snapshots newest first).
type SnapshotListing = (f64, Vec<(String, Vec<humanity_systems::persistence::SaveSnapshot>)>);

/// "12 min ago" for a snapshot row. A snapshot stamped in the future (the
/// clock was set back since) reads as "just now" rather than a negative age.
fn snapshot_age(now_ms: u64, taken_ms: u64) -> String {
    use humanity_core::i18n::{t, tn};
    let secs = now_ms.saturating_sub(taken_ms) / 1000;
    match secs {
        0..=59 => t("settings.data.age_just_now").to_string(),
        60..=3_599 => tn("settings.data.age_minutes", (secs / 60) as i64, &[]),
        3_600..=86_399 => tn("settings.data.age_hours", (secs / 3_600) as i64, &[]),
        _ => tn("settings.data.age_days", (secs / 86_400) as i64, &[]),
    }
}

/// "545 KB" / "1.2 MB" for a snapshot row.
fn snapshot_size(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0) // i18n-exempt: a unit
    } else {
        format!("{} KB", bytes.div_ceil(1024)) // i18n-exempt: a unit
    }
}

/// Settings > Data > "Save snapshots" (2026-10-03). Lists the copies that
/// `persistence::save_world` keeps before it overwrites a save
/// (`backups/saves/<slot>/`), takes one on request, and puts one back with a
/// two-click confirm. Restoring the active home also loads it into the running
/// game (`restore_snapshot_into_game`, below). Native only: game saves
/// live on this device, and the website has no game save to mirror.
fn draw_save_snapshots(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_systems::persistence;
    use humanity_core::i18n::{t, tf};
    use crate::gui::widgets::with_hint;
    let hint = state.prefs.settings.hint_display;
    ui.label(RichText::new(t("settings.data.snapshots")).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    let desc = tf("settings.data.snapshots_desc", &[
        ("kept", &persistence::SNAPSHOTS_KEPT),
        ("minutes", &(persistence::SNAPSHOT_SPACING_SECS / 60)),
    ]);
    widgets::setting_hint(ui, theme, hint, &desc);
    storage_path_row(ui, theme, t("settings.data.backups"), &persistence::backups_dir());

    // The listing reads a folder per save slot plus each file's size, so it
    // is re-read every 2 seconds (and right after any action here), not on
    // every frame the page is open.
    let cache_id = egui::Id::unique("save_snapshots_listing");
    let result_id = egui::Id::unique("save_snapshots_result");
    let confirm_id = egui::Id::unique("save_snapshots_confirm");
    let now_t = ui.input(|i| i.time);
    let cached = ui.data_mut(|d| d.get_temp::<SnapshotListing>(cache_id));
    let slots = match cached {
        Some((at, slots)) if now_t - at < 2.0 => slots,
        _ => {
            let slots = persistence::list_snapshot_slots(&persistence::save_snapshots_root());
            ui.data_mut(|d| d.insert_temp(cache_id, (now_t, slots.clone())));
            slots
        }
    };

    if humanity_systems::persistence::live_save::restored_save_waiting() {
        ui.add_space(theme.spacing_xs);
        ui.label(
            RichText::new(t("settings.data.restored_waiting"))
                .size(theme.font_size_small)
                .color(theme.accent()),
        );
    }

    ui.add_space(theme.spacing_xs);
    if widgets::Button::secondary(t("settings.data.snapshot_now")).hint("settings.data.snapshot_now_hint").show(ui, theme) {
        use humanity_systems::persistence::live_save::SnapshotNow;
        // The line under the buttons, and whether it says something failed (its colour).
        let line: (String, bool) = match humanity_systems::persistence::live_save::snapshot_active_home_now() {
            Ok(SnapshotNow::Kept(_)) => (t("settings.data.snapshot_kept").to_string(), false),
            // Not an error: the newest copy already holds this save, and a
            // second identical copy would only push the oldest one out.
            Ok(SnapshotNow::AlreadyKept) => (t("settings.data.snapshot_already").to_string(), false),
            Ok(SnapshotNow::NotSavedYet) => (t("settings.data.snapshot_not_saved").to_string(), false),
            Err(e) => (tf("settings.data.snapshot_failed", &[("reason", &e)]), true),
        };
        ui.data_mut(|d| {
            d.insert_temp(result_id, line);
            d.remove::<SnapshotListing>(cache_id);
        });
    }

    if slots.is_empty() {
        ui.add_space(theme.spacing_xs);
        ui.label(
            RichText::new(t("settings.data.no_snapshots"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
    }

    let confirming: Option<std::path::PathBuf> = ui.data_mut(|d| d.get_temp(confirm_id));
    let now_ms = persistence::now_ms();
    let saves = persistence::saves_dir();
    let active = humanity_systems::persistence::live_save::active_home_path();
    // Deferred so the rows never mutate state while they are drawn.
    let mut restore: Option<(std::path::PathBuf, std::path::PathBuf)> = None;
    let mut cancel = false;
    for (slot, snaps) in &slots {
        // The save the slot's snapshots belong to: saves/<slot>.json, or a server's
        // saves/servers/<slot>.json (ship homes increment 6), so the live server save is titled
        // "Your home" and a restore puts its snapshot back where the game reads it.
        let save_path = persistence::snapshot_slot_save(&saves, slot);
        let title = if save_path == active { tf("settings.data.your_home", &[("slot", slot)]) } else { slot.clone() };
        ui.add_space(theme.spacing_sm);
        ui.label(
            RichText::new(title)
                .size(theme.font_size_small)
                .strong()
                .color(theme.text_primary()),
        );
        for snap in snaps {
            let is_confirming = confirming.as_deref() == Some(snap.path.as_path());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} · {} · {}",
                        super::chat::format_full_timestamp(snap.taken_ms),
                        snapshot_age(now_ms, snap.taken_ms),
                        snapshot_size(snap.bytes)
                    ))
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
                );
                if is_confirming {
                    if with_hint(ui, "settings.data.restore_yes_hint", |ui| widgets::compact_button(ui, theme, t("settings.data.restore_yes"), widgets::ButtonVariant::Primary)) {
                        restore = Some((snap.path.clone(), save_path.clone()));
                    }
                    if with_hint(ui, "settings.data.restore_cancel_hint", |ui| widgets::compact_button(ui, theme, t("common.cancel"), widgets::ButtonVariant::Secondary)) {
                        cancel = true;
                    }
                } else if with_hint(ui, "settings.data.restore_hint", |ui| widgets::compact_button(ui, theme, t("settings.data.restore"), widgets::ButtonVariant::Secondary)) {
                    ui.data_mut(|d| d.insert_temp(confirm_id, snap.path.clone()));
                }
            });
            if is_confirming {
                ui.label(
                    RichText::new(t("settings.data.restore_keeps"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            }
        }
    }
    if cancel {
        ui.data_mut(|d| d.remove::<std::path::PathBuf>(confirm_id));
    }
    if let Some((snapshot, save_path)) = restore {
        let line: (String, bool) = match restore_snapshot_into_game(state, &snapshot, &save_path) {
            Ok(msg) => (msg, false),
            Err(e) => (tf("settings.data.restore_failed", &[("reason", &e)]), true),
        };
        ui.data_mut(|d| {
            d.insert_temp(result_id, line);
            d.remove::<std::path::PathBuf>(confirm_id);
            d.remove::<SnapshotListing>(cache_id);
        });
    }
    if let Some((line, failed)) = ui.data_mut(|d| d.get_temp::<(String, bool)>(result_id)) {
        if !line.is_empty() {
            ui.add_space(theme.spacing_xs);
            ui.label(
                RichText::new(line)
                    .size(theme.font_size_small)
                    .color(if failed { theme.danger() } else { theme.success() }),
            );
        }
    }
}

/// Settings > Data "Restore": put `snapshot` back as the save at `save_path`
/// (persistence::restore_snapshot keeps a snapshot of what it replaces), and
/// when that save is the active home, load it into the running game. Returns
/// the line to show the player. Settings' own (it was save_load.rs's until the crate split's
/// rung 0, part B): the hold and the load it asks for are persistence/live_save.rs's, and
/// save_load.rs `take_pending_load` does the load.
pub(crate) fn restore_snapshot_into_game(
    gui: &mut crate::gui::GuiState,
    snapshot: &std::path::Path,
    save_path: &std::path::Path,
) -> Result<String, String> {
    use humanity_systems::persistence;
    // Settings names each slot's save saves/<slot>.json; a server's save lives in saves/servers/
    // (ship homes increment 6), and its snapshot goes back THERE, never beside your own home.
    let save_path = &match (save_path.parent(), save_path.file_stem().and_then(|s| s.to_str())) {
        (Some(dir), Some(slot)) if !save_path.exists() => persistence::snapshot_slot_save(dir, slot),
        _ => save_path.to_path_buf(),
    };
    let restored = persistence::restore_snapshot(snapshot, save_path, persistence::now_ms())?;
    let active = humanity_systems::persistence::live_save::active_home();
    if *save_path == active.path {
        humanity_systems::persistence::live_save::hold_saves_for_restore();
        // Loaded by its PATH (`take_pending_load`): a server's save is not among the saves the
        // picker finds by name, and two saves can carry one name.
        humanity_systems::persistence::live_save::reload_after_restore(save_path.clone());
        // Your own home is also found by its name, by the loader lib.rs has until it takes the
        // path (the same save: `take_pending_load` drops this when it takes the path).
        if !active.is_server() {
            gui.player.launcher_pending_load = Some(restored.name.clone());
        }
        // With "Start every session from the default home" on (off by default
        // since 2026-10-04) the load applies only the character, so say so:
        // the restored home is safe on disk (a character-only save leaves the
        // progress in the file untouched), it just is not what you are playing.
        // (Never for a server's save, which always loads whole.)
        if gui.prefs.settings.fresh_world_each_launch && !active.is_server() {
            Ok(humanity_core::i18n::t("settings.data.restored_fresh").to_string())
        } else {
            Ok(humanity_core::i18n::t("settings.data.restored_loading").to_string())
        }
    } else {
        let file = save_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        Ok(humanity_core::i18n::tf("settings.data.restored_other", &[("file", &file)]))
    }
}

pub(crate) fn draw_data_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::{t, tf};
    let hint = state.prefs.settings.hint_display;
    // "Send my log" (2026-12-03, pages/send_log.rs): first in this section, where a person in
    // trouble finds it without reading past the storage paths. Web: no mirror, the website has no
    // game.log to send (send_log.rs says so in full).
    widgets::card(ui, theme, |ui| crate::gui::pages::send_log::draw_block(ui, theme, state));
    ui.add_space(theme.spacing_md);
    widgets::card(ui, theme, |ui| {
        // Where your files live (v0.741, GUI-first + the v0.707 storage-chooser
        // follow-up): show the ACTIVE storage mode + every real path, each with
        // an Open button, so nobody needs a terminal (or a doc) to find their
        // saves, identity, or modding data.
        ui.label(RichText::new(t("settings.data.storage")).color(theme.text_secondary()).strong());
        ui.add_space(theme.spacing_xs);
        let (mode_name, mode_note) = match humanity_core::storage::mode() {
            humanity_core::storage::StorageMode::Portable => (t("settings.data.mode_portable"), t("settings.data.mode_portable_note")),
            humanity_core::storage::StorageMode::Installed => (t("settings.data.mode_installed"), t("settings.data.mode_installed_note")),
            humanity_core::storage::StorageMode::LegacyBesideExe => (t("settings.data.mode_legacy"), t("settings.data.mode_legacy_note")),
            humanity_core::storage::StorageMode::Undecided => (t("settings.data.mode_undecided"), t("settings.data.mode_undecided_note")),
        };
        ui.label(RichText::new(tf("settings.data.mode", &[("mode", &mode_name)])).color(theme.text_primary()));
        ui.label(
            RichText::new(mode_note)
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.add_space(theme.spacing_sm);
        if let Some(p) = humanity_core::storage::writable_data_dir() {
            storage_path_row(ui, theme, t("settings.data.game_data"), &p);
        }
        storage_path_row(ui, theme, t("settings.data.saves"), &humanity_systems::persistence::saves_dir());
        storage_path_row(ui, theme, t("settings.data.settings_identity"), &crate::config::AppConfig::config_path());

        // Move-my-files (v0.742, the second v0.707 follow-up): switch modes WITH the file migration,
        // in-app. Copy-first, commit-last, originals kept (storage.rs's migration safety contract), on a
        // worker thread with a progress line since BUG-489: settings/storage_switch.rs.
        storage_switch::draw(ui, theme, state, hint);

        data_folder::draw_data_folder(ui, theme, &state.world_dev.data_reload, hint);
        data_reload::draw(ui, theme, state, hint);
        map_packs::draw_map_packs(ui, theme, state, hint);
        synced_folders::draw(ui, theme, state, hint);

        ui.add_space(theme.spacing_lg);
        draw_save_snapshots(ui, theme, state);

        ui.add_space(theme.spacing_lg);
        crate::gui::pages::files::in_messages::draw_kept_files(ui, theme, state);
        // (Home Design moved to Settings > Gameplay in v0.791, and became Where you live, the
        // save's own household, in ship homes increment 6.)
        // (Four buttons that did nothing stood here until 2026-12-14: Export Profile Data, Export Save
        // Data, Clear Cache and Delete Account, each saying it was "not wired up yet". Removed under
        // CLAUDE.md's Keep It Stupid Simple rule: the server's copy of your data and erasing your
        // account there are Settings > Account's "Export my data" and "Erase my account on this
        // server"; copies of the save are the snapshots above; the app keeps no cache across runs
        // (CLAUDE.md's no-caches rule), so there is nothing to clear.)
    });
}

/// Third-party attributions, from `data/credits.ron`.
///
/// This exists because some of these are licence OBLIGATIONS, not thanks.
/// OpenStreetMap is the sharp one: ODbL treats a rendered view of OSM data as
/// a Produced Work that needs a visible notice wherever it is shown, so a
/// credit that lives only in the repository does not discharge it. Sources
/// whose licence requires attribution are marked, and each row names the
/// surfaces where its notice actually appears - so this page doubles as the
/// audit of whether we are honouring them.
pub(crate) fn draw_credits_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    own_licence::draw_own_licence(ui, theme);
    // The people who build HumanityOS, the contributions log among them, moved to the People page
    // on 2026-12-19 (navigation.md section 8); this section keeps the program's legal notices.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(humanity_core::i18n::t("settings.credits.people_moved")).size(theme.font_size_small).color(theme.text_secondary()));
        if widgets::Button::secondary(humanity_core::i18n::t("settings.credits.open_people")).hint("settings.credits.open_people_hint").show(ui, theme) {
            state.go(crate::gui::GuiPage::People, crate::gui::How::From);
        }
    });
    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.add_space(theme.spacing_sm);
    third_party::draw_third_party(ui, theme);
    ui.label(
        RichText::new(humanity_core::i18n::t("credits.others_heading"))
            .size(theme.font_size_heading)
            .strong()
            .color(theme.text_primary()),
    );
    ui.label(
        RichText::new(humanity_core::i18n::t("settings.credits.others_note"))
        .size(theme.font_size_small)
        .color(theme.text_secondary()),
    );
    ui.add_space(theme.spacing_md);

    if state.prefs.credits.sources.is_empty() {
        ui.label(
            RichText::new(humanity_core::i18n::t("settings.credits.read_failed"))
            .size(theme.font_size_small)
            .color(theme.warning()),
        );
        return;
    }

    for src in state.prefs.credits.sources.clone() {
        ui.add_space(theme.spacing_sm);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&src.name)
                    .strong()
                    .color(theme.accent()),
            );
            if src.attribution_required {
                ui.label(
                    RichText::new(humanity_core::i18n::t("settings.credits.credit_required"))
                        .size(theme.font_size_small)
                        .color(theme.warning()),
                );
            }
        });
        ui.label(
            RichText::new(&src.used_for)
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
        ui.label(
            RichText::new(&src.notice)
                .size(theme.font_size_small)
                .color(theme.text_primary()),
        );
        ui.label(
            RichText::new(format!("{} - {}", src.licence, src.url))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        if !src.shown_in.is_empty() {
            ui.label(
                RichText::new(humanity_core::i18n::tf("settings.credits.shown_in", &[("places", &src.shown_in.join(humanity_core::i18n::t("common.list_separator")))]))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        }
        ui.separator();
    }
}

// Vegetation LOD cost model (v0.1109).
//
// Every control in "Detail distances by item type" trades frames for view
// distance, and the operator changes them specifically to measure that trade
// (2026-08-03: "I would like to see how the game performs when I extend the
// grass to render further away"). A slider with no cost attached makes that a
// guessing game, and worse, two of these ranges run into HARD ENGINE CAPS that
// truncate silently. So the page prints an estimate and warns before the cap,
// and these are the functions behind it.
//
// The model is not a guess: it integrates the SAME piecewise-linear density
// ramp the harvest uses (terrain::grass::grass_ramp_at) over the disc, and it
// is calibrated against the two numbers the shipped code already reports.
// See `cost_model_matches_the_shipped_measurements` below.

// ── What the engine actually honours, right now ────────────────────────────
// A control that moves, saves, reloads and changes NOTHING is the worst
// outcome available here, and it is the outcome this repo keeps producing: the
// tree-model slider stopped at 300 m while the engine allowed 400, and nobody
// noticed for a year. The Settings page therefore states, in the UI, exactly
// where the engine's own limit sits, and the constants below are checked
// against `src/lib.rs` by `the_page_tells_the_truth_about_what_the_engine_reads`
// so they cannot rot the moment the engine changes.
//
// These live in settings.rs rather than config.rs on purpose: config.rs owns
// what the app WANTS to allow (the ceilings), this owns what the engine
// currently DOES. When the two agree, everything below disappears.

/// Vegetation LOD settings the engine does not read at all yet, with the UI
/// label to name in the warning. They save and reload correctly; they simply do
/// not reach the renderer until their consumer lands in `src/lib.rs` and
/// `crates/humanity-terrain/src/grass.rs`. Empty this list in the same change that wires them.
const VEG_AWAITING_WIRING: &[(&str, &str)] = &[];


/// Realised filler-class population as a fraction of the tussock population.
///
/// `GRASS_FILLER_FRACTION` (9.5/45) is the NOMINAL ratio, but the filler class
/// rides the COMPLEMENT of the clump field and that complement averages 0.615
/// over the field, so the count that actually lands is the product. Both
/// numbers are stated in the doc comments on `terrain::grass`
/// (`GRASS_FILLER_LAI_SHARE` names the 0.615; `GRASS_FILLER_FRACTION` states
/// the realised result is "near 13% of the tussock population"). This is a UI
/// estimate, so approximating the field mean by its documented constant is
/// fine; the calibration test below is what keeps it honest.
const GRASS_CLUMP_COMPLEMENT_MEAN: f32 = 0.615;

/// Peak-density-equivalent ground AREA in m^2 under a three-anchor grass
/// density ramp: full density inside `near`, falling linearly to
/// `GRASS_MID_FRACTION` of peak at `mid`, then linearly to zero at `far`.
///
/// Multiply by a peak density (tillers per m^2) to get an instance count.
/// Closed form because the ramp is piecewise linear, which makes this exact
/// rather than a sampled sum.
pub fn grass_ramp_area_m2(near: f32, mid: f32, far: f32) -> f32 {
    let frac = humanity_terrain::grass::GRASS_MID_FRACTION;
    let n = near.max(0.0);
    let m = mid.max(n + 0.001);
    let f = far.max(m + 0.001);
    let tau = std::f32::consts::TAU;
    // Inner disc, all at peak.
    let a1 = std::f32::consts::PI * n * n;
    // near..mid, density = 1 + s(d - n): integral of that times 2*pi*d.
    let s = (frac - 1.0) / (m - n);
    let a2 = tau * ((1.0 - s * n) * (m * m - n * n) / 2.0 + s * (m * m * m - n * n * n) / 3.0);
    // mid..far, density = frac + s2(d - m), reaching zero at f.
    let s2 = -frac / (f - m);
    let a3 = tau * ((frac - s2 * m) * (f * f - m * m) / 2.0 + s2 * (f * f * f - m * m * m) / 3.0);
    a1 + a2 + a3
}

/// Peak tiller density (per m^2 of ground) at a given COVERAGE setting.
///
/// Mirrors `terrain::grass::grass_peak_per_m2` but takes coverage as an
/// argument instead of reading the live atomic, so the Settings page can cost
/// a value the player is still dragging (the atomic is only written by the
/// render loop, one frame later).
pub fn grass_peak_at_cover(cover: f32) -> f32 {
    // ONE formula (2026-09-18): this used to be a copy of the terrain
    // module's arithmetic, which is exactly how an estimate and the thing it
    // estimates drift apart. The pure form now lives beside the live one.
    humanity_terrain::grass::grass_peak_per_m2_at(cover)
}

/// Estimated grass instances DRAWN at a given draw distance and coverage:
/// tussocks plus the realised filler class.
pub fn grass_drawn_estimate(far_m: f32, cover: f32) -> f32 {
    use humanity_terrain::grass::{GRASS_FILLER_FRACTION, GRASS_MID_M, GRASS_NEAR_M};
    let filler = 1.0 + GRASS_FILLER_FRACTION * GRASS_CLUMP_COMPLEMENT_MEAN;
    grass_peak_at_cover(cover) * filler * grass_ramp_area_m2(GRASS_NEAR_M, GRASS_MID_M, far_m)
}

/// Estimated grass instances the CPU HARVEST emits, which is the number the
/// instance cap actually bounds.
///
/// The harvest is a SUPERSET: it keeps every tiller that any camera within
/// `GRASS_HARVEST_MARGIN_M` of the harvest centre could want, so the ramp is
/// SHIFTED outward by the margin (all three anchors move), not stretched.
/// Getting that distinction right is worth roughly a factor of two: at the
/// shipped settings the stretched model predicts ~18k and the shifted model
/// ~31k, and the engine logs ~31k.
pub fn grass_harvest_estimate(far_m: f32, cover: f32) -> f32 {
    use humanity_terrain::grass::{
        GRASS_FILLER_FRACTION, GRASS_HARVEST_MARGIN_M, GRASS_MID_M, GRASS_NEAR_M,
    };
    let margin = GRASS_HARVEST_MARGIN_M as f32;
    let filler = 1.0 + GRASS_FILLER_FRACTION * GRASS_CLUMP_COMPLEMENT_MEAN;
    grass_peak_at_cover(cover)
        * filler
        * grass_ramp_area_m2(GRASS_NEAR_M + margin, GRASS_MID_M + margin, far_m + margin)
}

/// Relative cost of the harvest's CELL WALK against the shipped 22 m default.
///
/// The walk covers a disc of radius `far_m + margin`, so its cost is that
/// radius squared. Reported as a multiple because the absolute figure depends
/// on the machine, but the shipped one is measured (about 16 ms at Fuji), and
/// the walk runs INLINE on the frame thread once per few metres of movement,
/// which is why a big number here reads as a stutter rather than a lower FPS.
pub fn grass_harvest_walk_multiple(far_m: f32) -> f32 {
    let margin = humanity_terrain::grass::GRASS_HARVEST_MARGIN_M as f32;
    let base = humanity_terrain::grass::GRASS_FAR_M + margin;
    let r = far_m.max(0.0) + margin;
    (r * r) / (base * base).max(1.0)
}

/// The largest grass draw distance whose harvest still fits under `cap` at the
/// given coverage, in metres.
///
/// This is the number the warning actually needs: telling somebody "too far"
/// without telling them how far is fine is half an answer. Bisection rather
/// than an inverse because the ramp integral is a cubic in the far distance and
/// a closed-form root brings a branch-and-sign problem for no benefit; twenty
/// halvings of a 250 m range settle to well under a millimetre and this runs
/// only while the warning is on screen.
pub fn grass_far_within_cap(cap: f32, cover: f32) -> f32 {
    let mid_m = humanity_terrain::grass::GRASS_MID_M;
    let mut lo = mid_m + 1.0;
    let mut hi = crate::config::GRASS_FAR_MAX_M;
    if grass_harvest_estimate(lo, cover) >= cap {
        return lo;
    }
    if grass_harvest_estimate(hi, cover) < cap {
        return hi;
    }
    for _ in 0..20 {
        let mid = 0.5 * (lo + hi);
        if grass_harvest_estimate(mid, cover) < cap {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// The Body heat setting's hint (Settings > Gameplay), with its numbers read
/// from the code it describes (systems::body_heat), so the two cannot drift.
///
/// It used to say Forgiving makes cold or heat "harm you half as fast",
/// which is not what the code does (2026-10-04). Forgiving SHOWS the core
/// temperature swinging half as far from normal (`Mode::shown`) and harms
/// only while that shown temperature is past the harm lines (below 32 C,
/// above 40 C: `harm_per_s`), at half the Realistic rate for each shown
/// degree past them. So harm waits until the real heat balance would be at
/// about 27 C or 43 C, which is much later, and then comes far slower than
/// half. Pinned by `body_heat_hint_tests`.
pub(crate) fn body_heat_hint() -> String {
    use humanity_systems::body_heat::{Mode, HEAT_STROKE_C, MODERATE_HYPOTHERMIA_C};
    let (cold, heat) = (MODERATE_HYPOTHERMIA_C, HEAT_STROKE_C);
    // What a Forgiving body reads where the real balance is at the cold line,
    // and where the real balance is when the reading reaches each line.
    let cold_read = Mode::Forgiving.shown(cold as f64);
    let (cold_real, heat_real) = (Mode::Forgiving.real(cold as f64), Mode::Forgiving.real(heat as f64));
    // The numbers are written here, rounded as the words need them; the words are data/i18n/'s.
    humanity_core::i18n::tf("settings.gameplay.body_heat_desc", &[
        ("cold", &format!("{cold:.0}")),
        ("heat", &format!("{heat:.0}")),
        ("cold_read", &format!("{cold_read:.1}")),
        ("cold_real", &format!("{cold_real:.0}")),
        ("heat_real", &format!("{heat_real:.0}")),
    ])
}

/// The Death setting's hint (Settings > Gameplay, 2026-10-04): exactly what each mode does,
/// with the time a pack stays read from the rules it describes (data/world/death.ron, through
/// `systems::death_pack::DeathRules`), so the two cannot drift. `interact` is the key E is
/// bound to.
pub(crate) fn death_hint(rules: &humanity_systems::death_pack::DeathRules, interact: &str) -> String {
    let keep = humanity_systems::death_pack::minutes_words(rules.keep_minutes_of_play);
    humanity_core::i18n::tf("settings.gameplay.death_desc", &[("interact", &interact), ("keep", &keep)])
}

/// Format an instance count for a help line: 12,755 reads better than 12755
/// and much better than 1.2755e4. Also the HUD's tracked-marker distance
/// ("36,000 km", gui::pages::hud::marker_distance).
pub(crate) fn thousands(v: f32) -> String {
    let n = v.max(0.0).round() as u64;
    let s = n.to_string();
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in b.iter().enumerate() {
        if i > 0 && (b.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*c as char);
    }
    out
}

#[cfg(test)]
mod veg_lod_range_tests {
    use super::*;
    use crate::config;
    use humanity_terrain::grass;

    /// The cost model has to predict the two numbers the shipped code already
    /// reports, or every warning built on it is decoration.
    ///
    /// Both references come from the engine's own comments/logs at the shipped
    /// settings (22 m ramp, coverage 1.0): `grass.rs` states the ramp draws
    /// 12,755 TUSSOCKS, and it states the harvest superset is about 31,000
    /// INSTANCES. Those are different populations on purpose (drawn tussocks
    /// vs harvested tussocks + filler), which is exactly the pair that catches
    /// a model that got the filler class or the margin shift wrong.
    #[test]
    fn cost_model_matches_the_shipped_measurements() {
        let cover = 1.0;
        // Peak density: the file derives 27.0 per m^2 at coverage 1.0.
        let peak = grass_peak_at_cover(cover);
        assert!(
            (peak - 27.0).abs() < 0.2,
            "peak density {peak} should be the derived 27.0/m^2"
        );
        // Drawn TUSSOCKS = peak * ramp area, no filler.
        let tussocks =
            peak * grass_ramp_area_m2(grass::GRASS_NEAR_M, grass::GRASS_MID_M, grass::GRASS_FAR_M);
        assert!(
            (tussocks - 12_755.0).abs() / 12_755.0 < 0.02,
            "drawn tussock estimate {tussocks} should be within 2% of the \
             12,755 stated in terrain::grass"
        );
        // Harvested SUPERSET, tussocks + filler, ramp shifted by the margin.
        let harvest = grass_harvest_estimate(grass::GRASS_FAR_M, cover);
        assert!(
            (harvest - 31_000.0).abs() / 31_000.0 < 0.10,
            "harvest estimate {harvest} should be within 10% of the ~31,000 \
             superset terrain::grass reports at the shipped settings"
        );
    }

    /// The whole point of the increment: every new range must reach values the
    /// shipped constants cannot express. A control that can only say what the
    /// code already said is a control that does nothing.
    #[test]
    fn every_range_reaches_past_the_shipped_constant() {
        assert!(
            config::GRASS_FAR_MAX_M > grass::GRASS_FAR_M,
            "grass draw distance must reach past the shipped {} m ramp end, \
             otherwise 'extend the grass further' is unreachable",
            grass::GRASS_FAR_M
        );
        // And past it by enough to be an experiment, not a rounding error: the
        // area cost model is only interesting once the radius has doubled.
        assert!(
            config::GRASS_FAR_MAX_M >= grass::GRASS_FAR_M * 4.0,
            "grass draw distance ceiling {} m barely moves off the shipped {} m",
            config::GRASS_FAR_MAX_M,
            grass::GRASS_FAR_M
        );
        assert!(
            config::NEAR_TREE_BUDGET_MAX > config::NEAR_TREE_BUDGET_DEFAULT,
            "the near-tree draw budget ceiling must exceed the shipped 256, or \
             raising the tree distance still just packs the same models tighter"
        );
        assert!(
            config::GRASS_HARVEST_CAP_MAX > config::GRASS_HARVEST_CAP_DEFAULT,
            "the grass instance cap must be raisable past the shipped 200,000, \
             or the operator still has to ask for a code edit to lift it"
        );
        // The two PRE-EXISTING controls had ceilings below their own code
        // clamps: the tree-model slider stopped at 300 m while config and
        // lib.rs both allowed 400 m.
        assert!(
            config::TREE_MODEL_MAX_M > 400.0,
            "tree model distance ceiling must exceed the old 400 m code clamp"
        );
        assert!(
            config::TREE_CARD_MAX_M > 3000.0,
            "tree card ceiling must exceed the old 3000 m code clamp"
        );
    }

    /// A gate that cannot fire is not a gate. The instance-cap warning has to
    /// be REACHABLE inside the range the operator can actually set, and it has
    /// to be QUIET at the shipped defaults, or it is either decoration or
    /// noise. This asserts both ends.
    #[test]
    fn the_instance_cap_warning_is_reachable_and_quiet_by_default() {
        let cap = config::GRASS_HARVEST_CAP_DEFAULT;
        // Quiet where it ships.
        let shipped = grass_harvest_estimate(grass::GRASS_FAR_M, 1.0);
        assert!(
            shipped < cap * 0.5,
            "the shipped settings ({shipped} instances) must sit well under the \
             {cap} cap, or the warning cries wolf on a fresh install"
        );
        // Reachable: at deep-meadow coverage the cap binds well inside the
        // range the number box accepts. Find where.
        let mut binds_at = None;
        let mut d = grass::GRASS_FAR_M;
        while d <= config::GRASS_FAR_MAX_M {
            if grass_harvest_estimate(d, 3.0) >= cap {
                binds_at = Some(d);
                break;
            }
            d += 1.0;
        }
        let binds_at = binds_at.expect(
            "the 200,000 instance cap must be reachable by raising the grass \
             draw distance inside its range, otherwise the warning is dead code",
        );
        assert!(
            binds_at < config::GRASS_FAR_MAX_M * 0.5,
            "the cap should bind in the middle of the usable range, not at its \
             extreme; measured {binds_at} m at coverage 3.0"
        );
    }

    /// Raising a ceiling is worthless if the value cannot survive a restart:
    /// `apply_to_gui_state` used to clamp to local literals (400 m, 3000 m), which
    /// silently reverted anything typed above them on the next launch.
    #[test]
    fn values_past_the_old_clamps_survive_a_config_round_trip() {
        let mut cfg = config::AppConfig::default();
        cfg.tree_model_distance = 1200.0;
        cfg.veg_tree_card_m = 6000.0;
        cfg.grass_far_m = 120.0;
        cfg.near_tree_budget = 2048.0;
        cfg.grass_harvest_cap = 900_000.0;
        let mut state = crate::gui::GuiState::default();
        cfg.apply_to_gui_state(&mut state);
        assert_eq!(state.prefs.settings.tree_model_distance, 1200.0);
        assert_eq!(state.prefs.settings.veg_tree_card_m, 6000.0);
        assert_eq!(state.prefs.settings.grass_far_m, 120.0);
        assert_eq!(state.prefs.settings.near_tree_budget, 2048.0);
        assert_eq!(state.prefs.settings.grass_harvest_cap, 900_000.0);
        // And the ceilings still bite: nothing is unbounded.
        let mut wild = config::AppConfig::default();
        wild.grass_far_m = 1.0e9;
        wild.apply_to_gui_state(&mut state);
        assert_eq!(state.prefs.settings.grass_far_m, config::GRASS_FAR_MAX_M);
    }

    /// ZERO MEANS OFF, AND SURVIVES A RESTART (2026-09-18). The three
    /// vegetation knobs used to clamp to a 0.1 floor in `apply_to_gui_state`,
    /// so a player who typed 0 got 0.1 back at the next boot and "vegetation
    /// off" was unreachable from the GUI (the frame-cost arc's open item). A
    /// typed 0 must come back as 0; a negative must clamp to 0, not to 0.1;
    /// and the ceilings must still bite.
    #[test]
    fn zero_vegetation_survives_a_config_round_trip_and_negatives_clamp_to_zero() {
        let mut cfg = config::AppConfig::default();
        cfg.tree_density = 0.0;
        cfg.grass_density = 0.0;
        cfg.grass_detail = 0.0;
        let mut state = crate::gui::GuiState::default();
        cfg.apply_to_gui_state(&mut state);
        assert_eq!(state.prefs.settings.tree_density, 0.0, "tree_density 0 was rewritten at apply");
        assert_eq!(state.prefs.settings.grass_density, 0.0, "grass_density 0 was rewritten at apply");
        assert_eq!(state.prefs.settings.grass_detail, 0.0, "grass_detail 0 was rewritten at apply");
        // The values the config writes back are the ones the state holds, so
        // the next boot reads 0 again: a real round trip, not a one-way apply.
        let back = config::AppConfig::from_gui_state(&state);
        assert_eq!(back.tree_density, 0.0);
        assert_eq!(back.grass_density, 0.0);
        assert_eq!(back.grass_detail, 0.0);

        let mut neg = config::AppConfig::default();
        neg.tree_density = -0.5;
        neg.grass_density = -2.0;
        neg.grass_detail = -1.0;
        neg.apply_to_gui_state(&mut state);
        assert_eq!(state.prefs.settings.tree_density, 0.0, "negative tree_density must clamp to 0");
        assert_eq!(state.prefs.settings.grass_density, 0.0, "negative grass_density must clamp to 0");
        assert_eq!(state.prefs.settings.grass_detail, 0.0, "negative grass_detail must clamp to 0");

        let mut wild = config::AppConfig::default();
        wild.tree_density = 7.0;
        wild.grass_density = 7.0;
        wild.grass_detail = 7.0;
        wild.apply_to_gui_state(&mut state);
        assert_eq!(state.prefs.settings.tree_density, humanity_terrain::planet_chunks::TREE_DENSITY_MAX);
        assert_eq!(state.prefs.settings.grass_density, humanity_terrain::grass::GRASS_COVER_MAX);
        assert_eq!(state.prefs.settings.grass_detail, 1.0);

        // The Settings sliders offer the same floor the config accepts: the
        // page must not show a range the boot path would then refuse.
        assert_eq!(humanity_terrain::planet_chunks::TREE_DENSITY_MIN, 0.0);
        assert_eq!(humanity_terrain::grass::GRASS_COVER_MIN, 0.0);
        // And the cost rows on the page stay finite at 0 cover: the estimate
        // helpers are what the hint text prints while the player drags.
        for far in [13.0_f32, 22.0, 80.0, config::GRASS_FAR_MAX_M] {
            assert_eq!(grass_drawn_estimate(far, 0.0), 0.0);
            assert_eq!(grass_harvest_estimate(far, 0.0), 0.0);
        }
        let within = grass_far_within_cap(config::GRASS_HARVEST_CAP_DEFAULT, 0.0);
        assert!(within.is_finite() && within >= humanity_terrain::grass::GRASS_MID_M + 1.0);
    }

    /// The help text makes two SEPARATE cost claims and they scale
    /// differently, which is exactly the sort of thing that gets flattened
    /// into one wrong sentence:
    ///
    /// - the HARVEST WALK covers a plain disc, so it is exactly quadratic;
    /// - the INSTANCE COUNT integrates a ramp that falls to zero at the far
    ///   edge, so a doubling costs about 2.6x at 30 to 60 m and only
    ///   approaches 4x once the outer leg dominates the disc.
    ///
    /// The first draft of the help text said "square of the number" for both.
    /// This test is why it does not any more.
    #[test]
    fn grass_cost_is_quadratic_in_the_walk_and_approaches_it_in_the_count() {
        // The walk: exactly quadratic, and exactly 1.0x where it ships.
        let walk = grass_harvest_walk_multiple(grass::GRASS_FAR_M);
        assert!(
            (walk - 1.0).abs() < 1.0e-3,
            "the walk multiple must read 1.0x at the shipped distance, got {walk}"
        );
        let margin = grass::GRASS_HARVEST_MARGIN_M as f32;
        let w1 = grass_harvest_walk_multiple(60.0 - margin);
        let w2 = grass_harvest_walk_multiple(120.0 - margin);
        assert!(
            (w2 / w1 - 4.0).abs() < 0.01,
            "the harvest walk is a disc and must be exactly quadratic, got {}x",
            w2 / w1
        );
        // The count: clearly superlinear near the default, and closer to
        // quadratic further out.
        let near = grass_drawn_estimate(60.0, 1.0) / grass_drawn_estimate(30.0, 1.0);
        assert!(
            near > 2.2 && near < 3.0,
            "doubling 30 m to 60 m should cost about 2.6x, measured {near}x"
        );
        let far = grass_drawn_estimate(200.0, 1.0) / grass_drawn_estimate(100.0, 1.0);
        assert!(
            far > near && far > 3.4 && far < 4.0,
            "far out the count should approach the disc's 4x, measured {far}x"
        );
    }

    /// The warning tells the operator a distance that WILL fit. That advice has
    /// to be true on both sides: fitting at the number given, and not fitting a
    /// hair past it (otherwise it is needlessly pessimistic advice, which is
    /// how a control quietly loses range again).
    #[test]
    fn the_suggested_distance_is_the_largest_one_that_fits() {
        for cover in [0.5f32, 1.0, 2.0, 3.0] {
            let cap = config::GRASS_HARVEST_CAP_DEFAULT;
            let d = grass_far_within_cap(cap, cover);
            assert!(
                grass_harvest_estimate(d, cover) <= cap * 1.001,
                "suggested {d} m does not actually fit under the cap at cover {cover}"
            );
            if d < config::GRASS_FAR_MAX_M - 0.01 {
                assert!(
                    grass_harvest_estimate(d + 0.5, cover) > cap,
                    "suggested {d} m at cover {cover} is pessimistic: half a \
                     metre further still fits"
                );
            }
        }
    }

    /// The engine text a "does the renderer actually read this?" scan has to
    /// look at: the whole frame loop (which is several files since the v0.1320
    /// extractions -- `planet_chunks::near_trees::frame_loop_source` owns that
    /// list) plus the grass layer, which does its own reads and since
    /// 2026-09-19 owns a list of its own (`grass::coverage_path_source`).
    ///
    /// Before v0.1320 this was just `src/lib.rs` and grass.rs, and that was
    /// fine only while every vegetation read still lived in one function.
    /// Moving the near-tree block into its own file made the scan conclude the
    /// engine had STOPPED reading `near_tree_budget`: a gate reporting a wiring
    /// break that was really a file move. Each side now names its own files,
    /// so an extraction is one edit in one place instead of a silent blind
    /// spot here.
    fn engine_source() -> String {
        // The grass half is TWO files since 2026-09-19 (the pure fields moved
        // to grass_fields.rs), so it comes through the layer's own list rather
        // than a path spelled out here - the same arrangement, and the same
        // reason, as `frame_loop_source` above it.
        format!(
            "{}\n{}",
            humanity_terrain::planet_chunks::frame_loop_source(),
            humanity_terrain::grass::coverage_path_source()
        )
    }

    /// The page makes three claims about the ENGINE, and all three are the
    /// kind that rot silently:
    ///
    /// 1. that certain settings are not read by the renderer yet;
    /// 2. that `tree_model_distance` is clamped at 400 m before use;
    /// 3. that `veg_tree_card_m` is clamped at 3000 m before use.
    ///
    /// Each is checked against the actual text of the engine (see
    /// `engine_source`), in BOTH directions. Wire a setting up and forget to
    /// delete its warning, and this fails because the page is now lying the
    /// other way. That two-sided check is the point: a one-sided one would let
    /// the notice outlive its reason, which is how "known issue" comments
    /// become folklore.
    #[test]
    fn the_page_tells_the_truth_about_what_the_engine_reads() {
        let engine = engine_source();
        // The clamp checks below want the same text: the ceilings moved with
        // the code that applies them.
        let lib = &engine;

        // 1. Every setting on the "not connected" list must really be absent
        //    from the engine, and every setting NOT on it must really be there.
        for field in ["grass_far_m", "grass_harvest_cap", "near_tree_budget"] {
            let consumed = engine.contains(&format!("settings.{field}"));
            let listed = VEG_AWAITING_WIRING.iter().any(|(f, _)| *f == field);
            assert_ne!(
                consumed, listed,
                "`{field}`: the engine {} it, but the Settings page says it {}. \
                 Either wire it up or fix VEG_AWAITING_WIRING; a control that \
                 silently does nothing is the defect this list exists to prevent.",
                if consumed { "reads" } else { "does not read" },
                if listed { "is not connected" } else { "is connected" },
            );
        }

        // 2 + 3. The engine clamps used to be LOWER than what the page
        //    offered, so the page carried a warning and this test pinned the
        //    two together. v0.1108.2 wired the ceilings to one source
        //    (`config::TREE_MODEL_MAX_M` / `TREE_CARD_MAX_M`, read by both the
        //    control and `src/lib.rs`), which makes the warning unreachable by
        //    construction - so both it and its assertions are gone rather than
        //    left as text that can never fire. What replaces them is the
        //    stronger claim below: the engine must clamp against the SHARED
        //    constant, not a literal that can drift away from it again.
        for (field, konst) in [
            ("tree_model_distance", "TREE_MODEL_MAX_M"),
            ("veg_tree_card_m", "TREE_CARD_MAX_M"),
        ] {
            assert!(
                lib.contains(&format!("crate::config::{konst}")),
                "the engine (the frame loop plus crates/humanity-terrain/src/grass.rs) no longer clamps {field}                  against config::{konst}. If it went back to a literal, the control's                  ceiling and the renderer's can drift apart again - which is exactly                  how the 300-400 m band of this slider was unreachable for releases                  without anyone noticing."
            );
        }
    }

    /// The card row prints an EFFECTIVE distance; the renderer is supposed to
    /// clamp the cutoff to the same number, from the same helper, in
    /// `src/lib.rs`. Those live two files apart, so pin them together.
    ///
    /// WHAT THIS CATCHES: the half-wiring. Publishing the measurement without
    /// applying it leaves the page honest and the picture unchanged; applying
    /// it without publishing leaves the clamp reading a stale sentinel. Either
    /// one fails here.
    ///
    /// WHAT IT DOES NOT: it is both-or-NEITHER, so it cannot prove the wiring
    /// landed in the first place. It passes on a tree where `src/lib.rs` has
    /// not been touched yet, which is exactly the state this test was written
    /// in - the page then reports "not measured yet" rather than lying.
    #[test]
    fn the_measured_card_reach_is_wired_at_both_ends_or_neither() {
        // The whole frame loop, not just lib.rs: the two halves of this wiring
        // could easily end up in different files (see engine_source), and a
        // one-file scan would then report a half-wiring that is really a move.
        let lib = engine_source();
        let publishes = lib.contains("far_trees::publish_card_reach_m");
        let clamps = lib.contains("far_trees::effective_card_far_m");
        assert_eq!(
            publishes, clamps,
            "the frame loop {} the measured tree-card reach but {} it. Both halves \
             or neither: the Settings row shows what the clamp is supposed to \
             apply, so a one-sided wiring makes the page describe a cutoff the \
             renderer is not using.",
            if publishes { "publishes" } else { "does not publish" },
            if clamps { "applies" } else { "does not apply" },
        );
    }

    #[test]
    fn thousands_separates_groups_of_three() {
        assert_eq!(thousands(0.0), "0");
        assert_eq!(thousands(999.0), "999");
        assert_eq!(thousands(12_755.0), "12,755");
        assert_eq!(thousands(200_000.0), "200,000");
        assert_eq!(thousands(1_234_567.0), "1,234,567");
    }
}

/// THE BODY HEAT HINT SAYS WHAT THE CODE DOES (2026-10-04). It told players
/// Forgiving makes cold or heat "harm you half as fast". The code
/// (systems::body_heat) halves how far the SHOWN core temperature swings
/// from normal, and harms only while that shown temperature is past the
/// harm lines (below 32 C, above 40 C), at half the Realistic rate for each
/// shown degree past them. So harm starts only where the real heat balance
/// would be at about 27 C or 43 C: much later than Realistic, and far less
/// than half. The hint's numbers are computed from the same constants and
/// conversion the code uses, so the two cannot drift apart.
///
/// Seen red before the fix: "the hint no longer says harm comes half as
/// fast" (the old text was still there).
/// BUG-289: the walking pace's description fills in each mode's speeds (`i18n::fill` reads
/// `{{name}}` placeholders; the words had `{rw}`, so Settings showed "you walk at {rw} metres a
/// second"). Seen red 2026-11-09 with the words as they were: "the speeds are filled in: How fast
/// you walk and run ... at {rw} metres a second".
#[cfg(test)]
mod body_heat_hint_tests {
    use super::body_heat_hint;
    use humanity_systems::body_heat::{self, Mode};

    #[test]
    fn the_body_heat_hint_says_what_the_code_does() {
        let hint = body_heat_hint();
        assert!(!hint.contains("half as fast"), "the hint no longer says harm comes half as fast: {hint}");
        // The harm lines, and where the real heat balance is when Forgiving
        // reaches them, from the code's own constants and conversion.
        let (cold, heat) = (body_heat::MODERATE_HYPOTHERMIA_C, body_heat::HEAT_STROKE_C);
        let (cold_real, heat_real) = (Mode::Forgiving.real(cold as f64), Mode::Forgiving.real(heat as f64));
        for needle in [
            format!("below a {cold:.0} C core or above {heat:.0} C"),
            format!("you read {:.1} C", Mode::Forgiving.shown(cold as f64)),
            format!("below about {cold_real:.0} C or above about {heat_real:.0} C"),
            "half as far from normal".to_string(),
            "half the rate".to_string(),
        ] {
            assert!(hint.contains(&needle), "the hint says {needle:?}: {hint}");
        }
        // The two "half"s are the code's shares; reword the hint if they change.
        assert_eq!((body_heat::FORGIVING_SWING, body_heat::FORGIVING_HARM), (0.5, 0.5));
        // And the code does what the hint says: no harm short of the line,
        // half the Realistic rate for a shown degree past it.
        assert_eq!(body_heat::harm_per_s(cold + 0.01, Mode::Forgiving), 0.0);
        assert_eq!(body_heat::harm_per_s(heat - 0.01, Mode::Forgiving), 0.0);
        let share = body_heat::harm_per_s(cold - 1.0, Mode::Forgiving) / body_heat::harm_per_s(cold - 1.0, Mode::Realistic);
        assert!((share - 0.5).abs() < 1e-6, "{share}");
    }
}

/// The body of the signed export request: the key, the time and the signature, and nothing
/// else from this device (so nothing of this device's own settings, the protected setup's
/// included, can reach a server this way; 10h, "Per device, never synced").
pub(crate) fn account_export_request(server: &str, public_key: &str, keys: &crate::net::keys::IdentityKeys, ts: u64) -> serde_json::Value {
    let sig = keys.sign_request(server, "account_export", ts);
    serde_json::json!({
        "key": public_key,
        "timestamp": ts,
        "sig": sig,
    })
}

/// Blocking POST /api/account/export (signed). Writes the export to the app's
/// exports directory and returns the path it wrote.
///
/// Runs on a worker thread: ureq is blocking and the egui loop must not be.
/// The relay rate-limits this per key, so a 429 is a normal answer and is
/// surfaced verbatim rather than dressed up as a failure.
fn fetch_account_export_blocking(
    server_url: &str,
    public_key: &str,
    keys: &crate::net::keys::IdentityKeys,
) -> Result<String, String> {
    let base = server_url.trim_end_matches('/');
    let ts = crate::net::identity::next_request_timestamp();
    let body = account_export_request(base, public_key, keys, ts);

    let text = match crate::net::http::refusal(
        crate::net::http::post(&format!("{base}/api/account/export"))
            .keep_refusals()
            .header("Content-Type", "application/json")
            .send(&body.to_string()),
    ) {
        Ok(resp) => crate::net::http::text(resp).map_err(|e| humanity_core::i18n::tf("settings.account.export_read_failed", &[("reason", &e)]))?,
        Err(crate::net::http::Failed::Refused(code, r)) => {
            let msg = crate::net::http::text(r).unwrap_or_default();
            return Err(format!("({code}) {msg}"));
        }
        Err(e) => return Err(format!("{e}")),
    };

    // The OS folder (`storage::os_root`; a test build's stand-in folder, BUG-443).
    let dir = humanity_core::storage::os_root()
        .map(|r| r.join("exports"))
        .unwrap_or_else(|| std::path::PathBuf::from("exports"));
    std::fs::create_dir_all(&dir).map_err(|e| humanity_core::i18n::tf("settings.account.export_create_failed", &[("path", &dir.display()), ("reason", &e)]))?;
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let path = dir.join(format!("account-export-{secs}.json"));
    std::fs::write(&path, text).map_err(|e| humanity_core::i18n::tf("settings.account.export_write_failed", &[("path", &path.display()), ("reason", &e)]))?;
    Ok(path.display().to_string())
}
