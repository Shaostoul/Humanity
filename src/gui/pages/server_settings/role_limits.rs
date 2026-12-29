//! Server Settings > Roles: each role's upload limits, in a table under the roles table, beside
//! the per-file upload limit (docs/design/files-showcase.md, follow-ups B1 to B5, and the
//! operator's answers of 2026-10-11, numbers 2, 3 and 10: "make it configurable in the server
//! menu? Like the file size limits?").
//!
//! - Per file (MB): `max_upload_mb`, the existing limit on one file in a room or Shared Files (the
//!   same field the roles table edits; both edit the same working copy).
//! - Media file (MB): `max_media_file_mb`, the largest single Media file; 0 means up to the
//!   person's share of the Media space.
//! - Private file (MB): `max_private_file_mb`, the largest file in a DM or a P2P group.
//! - Private held (MB): `max_private_held_mb`, how much of those one person may keep on the
//!   server at once; 0 means no limit.
//! - A day (MB) and An hour (uploads): `max_upload_mb_per_day` and `max_uploads_per_hour`, over
//!   every upload route; 0 means no limit.
//! - Forwarded a day (MB): `max_forwarded_mb_per_day`, how much of one person's big files sent
//!   straight to another device may pass through this server's call relay in a UTC day (counted
//!   there, never stored; device-to-device big files, docs/design/files-showcase.md); 0 means no
//!   limit.
//!
//! Every role save sends the whole role, these six included (the relay keeps the stored value of
//! a limit a save leaves out, and gives a new role the careful defaults). The edits
//! live in the same working copy as the roles table's (`GuiState.chat.roles_drafts`), so a Save in
//! either sends both.

use egui::RichText;

use crate::gui::theme::Theme;
use crate::gui::widgets::Hint as _;
use crate::gui::{widgets, GuiState};
use crate::relay::storage::RoleDef;
use humanity_core::i18n::{t, t_marked};

/// The relay's own range for each of the six, as (lowest, highest): read through its
/// `with_limits_in_range`, the function a save goes through, so this editor never offers a number
/// the relay would change (the module that names them is the relay's own).
pub(crate) fn ranges() -> (RoleDef, RoleDef) {
    let at = |n: i64| {
        RoleDef {
            max_media_file_mb: n,
            max_private_file_mb: n,
            max_upload_mb_per_day: n,
            max_uploads_per_hour: n,
            max_private_held_mb: n,
            max_forwarded_mb_per_day: n,
            ..Default::default()
        }
        .with_limits_in_range()
    };
    (at(i64::MIN), at(i64::MAX))
}

/// The table's columns after the role's name, each as (its words, its hint key). The words are
/// read by key each frame, so a change of language shows at once.
pub(crate) fn columns() -> [(&'static str, &'static str); 7] {
    [
        (t("server_settings.role_limits.col_per_file"), "server_settings.role_limits.col_per_file_hint"),
        (t("server_settings.role_limits.col_media"), "server_settings.role_limits.col_media_hint"),
        (t("server_settings.role_limits.col_private_file"), "server_settings.role_limits.col_private_file_hint"),
        (t("server_settings.role_limits.col_private_held"), "server_settings.role_limits.col_private_held_hint"),
        (t("server_settings.role_limits.col_day"), "server_settings.role_limits.col_day_hint"),
        (t("server_settings.role_limits.col_hour"), "server_settings.role_limits.col_hour_hint"),
        (t("server_settings.role_limits.col_forwarded"), "server_settings.role_limits.col_forwarded_hint"),
    ]
}

/// A column's width: its title goes on two or three lines, so that the whole table with its Save fits the page's column. In one
/// line each, the titles made the table wider than the page, which slid sideways under the guide (the operator, 2026-12-28).
const COLUMN_W: f32 = 92.0;

/// The table. Returns a role whose Save was pressed, to send (`role_upsert`).
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> Option<RoleDef> {
    let roles = state.chat.chat_roles.clone();
    if roles.is_empty() {
        return None;
    }
    ui.add_space(theme.spacing_md);
    widgets::subsection_label(ui, theme, t("server_settings.role_limits.title"));
    widgets::glossary_words(ui, theme, t_marked("server_settings.role_limits.intro"), theme.font_size_small, theme.text_muted());
    let mut save = None;
    let (lo, hi) = ranges();
    let columns = columns();
    // In a window too narrow even for that, the table scrolls sideways by itself, never the page.
    egui::ScrollArea::horizontal().id_salt("server_role_upload_limits_scroll").auto_shrink([false, true]).show(ui, |ui| egui::Grid::new("server_role_upload_limits").num_columns(columns.len() + 2).spacing([theme.spacing_lg, theme.spacing_sm]).striped(true).show(ui, |ui| {
        let hdr = |ui: &mut egui::Ui, words: &str| {
            ui.vertical(|ui| {
                ui.set_max_width(COLUMN_W);
                ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary()).strong()).wrap())
            })
            .inner
        };
        hdr(ui, t("server_settings.role_limits.role"));
        // Each column's header, and each box under it, says on hover what its number limits.
        for (words, hint) in columns {
            hdr(ui, words).hint(hint);
        }
        hdr(ui, "");
        ui.end_row();
        for role in &roles {
            let draft = state.chat.roles_drafts.entry(role.id.clone()).or_insert_with(|| role.clone());
            ui.label(RichText::new(&draft.label).size(theme.font_size_body).color(theme.text_primary()));
            // int_input (server_settings.rs) takes the hint waiting from with_hint.
            widgets::with_hint(ui, "server_settings.role_limits.col_per_file_hint", |ui| super::int_input(ui, &mut draft.max_upload_mb, 1, 10_000));
            widgets::with_hint(ui, "server_settings.role_limits.col_media_hint", |ui| {
                super::int_input(ui, &mut draft.max_media_file_mb, lo.max_media_file_mb, hi.max_media_file_mb)
            });
            widgets::with_hint(ui, "server_settings.role_limits.col_private_file_hint", |ui| {
                super::int_input(ui, &mut draft.max_private_file_mb, lo.max_private_file_mb, hi.max_private_file_mb)
            });
            widgets::with_hint(ui, "server_settings.role_limits.col_private_held_hint", |ui| {
                super::int_input(ui, &mut draft.max_private_held_mb, lo.max_private_held_mb, hi.max_private_held_mb)
            });
            widgets::with_hint(ui, "server_settings.role_limits.col_day_hint", |ui| {
                super::int_input(ui, &mut draft.max_upload_mb_per_day, lo.max_upload_mb_per_day, hi.max_upload_mb_per_day)
            });
            widgets::with_hint(ui, "server_settings.role_limits.col_hour_hint", |ui| {
                super::int_input(ui, &mut draft.max_uploads_per_hour, lo.max_uploads_per_hour, hi.max_uploads_per_hour)
            });
            widgets::with_hint(ui, "server_settings.role_limits.col_forwarded_hint", |ui| {
                super::int_input(ui, &mut draft.max_forwarded_mb_per_day, lo.max_forwarded_mb_per_day, hi.max_forwarded_mb_per_day)
            });
            if widgets::Button::primary(t("common.save")).hint("server_settings.role_limits.save_hint").show(ui, theme) {
                save = Some(draft.clone());
            }
            ui.end_row();
        }
    }));
    // Why there is no switch for a private file's type, and what the forwarded day lets through.
    widgets::glossary_words(ui, theme, t_marked("server_settings.role_limits.private_line"), theme.font_size_small, theme.text_muted());
    widgets::glossary_words(ui, theme, t_marked("server_settings.role_limits.forwarded_line"), theme.font_size_small, theme.text_muted());
    save
}

/// The limits a new role starts with from a preset tier (the relay's own defaults by tier,
/// storage/mod.rs and the follow-ups' B3 and B5): Admin none; Moderator 4096 MB and 200 uploads a
/// day and hour, 120 MB held; Verified 1024 MB and 60, 60 MB held; Unverified 100 MB and 20, 30 MB
/// held. A private file is 6 MB and a Media file up to the share for all. Forwarded a day: Admin
/// none, every other tier 2048 MB.
pub(crate) fn prefill(role: &mut RoleDef, tier: &str) {
    let (day, hour, held, forwarded) = match tier {
        "admin" => (0, 0, 0, 0),
        "mod" => (4096, 200, 120, 2048),
        "verified" => (1024, 60, 60, 2048),
        _ => (100, 20, 30, 2048),
    };
    role.max_media_file_mb = 0;
    role.max_private_file_mb = 6;
    role.max_upload_mb_per_day = day;
    role.max_uploads_per_hour = hour;
    role.max_private_held_mb = held;
    role.max_forwarded_mb_per_day = forwarded;
}

/// The `role_upsert` frame for `role`: the whole role, the six limits included.
pub(crate) fn upsert_frame(role: &RoleDef) -> serde_json::Value {
    serde_json::json!({ "type": "role_upsert", "role": role })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;

    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> (egui::FullOutput, Option<RoleDef>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 900.0))),
            events,
            ..Default::default()
        };
        let mut saved = None;
        let out = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| saved = draw(ui, theme, state)));
        });
        (out, saved)
    }

    /// THE TABLE STAYS INSIDE THE PAGE'S COLUMN: with its Save in sight at the column's full width, and in a narrow window it
    /// scrolls by itself instead of making the page wider.
    ///
    /// Seen red 2026-12-28 with columns 900 points wide and no sideways scroll of its own: "at 1014 points the table is 1306.75 wide".
    #[test]
    fn the_limits_table_stays_inside_the_page() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        let mut moderator = RoleDef { id: "mod".into(), label: "Moderator".into(), ..Default::default() };
        prefill(&mut moderator, "mod");
        state.chat.chat_roles = vec![moderator];
        for width in [1014.0_f32, 640.0] {
            let mut used = 0.0;
            let mut out = None;
            // Three passes: a grid knows its columns' widths from the pass before.
            for _ in 0..3 {
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0))), ..Default::default() };
                out = Some(ctx.run_pass(input, |ctx| {
                    ctx.root_ui(|root| {
                        egui::CentralPanel::default().frame(egui::Frame::NONE).show(root, |ui| {
                            ui.vertical(|ui| {
                                ui.set_max_width(width);
                                draw(ui, &theme, &mut state);
                                used = ui.min_rect().width();
                            });
                        });
                    });
                }));
            }
            assert!(used <= width + 1.0, "at {width} points the table is {used} wide");
            if width > 1000.0 {
                let save = find_text_in_shapes(&out.expect("a pass").shapes, "Save").expect("a Save").rect;
                assert!(save.right() <= width, "Save is in sight: it ends at {}", save.right());
            }
        }
    }

    /// THE SIX LIMITS ARE EDITED BESIDE THE PER-FILE LIMIT AND GO IN EVERY ROLE SAVE: the table
    /// shows each role's limits under their column, with the lines about private files and the
    /// forwarded day; an edit lands in the role's working copy, and its Save sends the whole role
    /// with all six, in the relay's own field names.
    ///
    /// Seen red 2026-10-11 with the Media file field drawn over a copy of the role instead of its
    /// working copy: "the edited Media limit is in the save" (left: Some(0) / right: Some(2048)).
    /// The forwarded day (device-to-device big files), seen red 2026-10-11 with its field drawn
    /// over `max_uploads_per_hour` instead: "a field shows 2048" (no field showed the role's
    /// forwarded day to type into).
    #[test]
    fn the_five_upload_limits_are_edited_and_saved_with_the_role() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        let mut verified = RoleDef { id: "verified".into(), label: "Verified".into(), ..Default::default() };
        prefill(&mut verified, "verified");
        state.chat.chat_roles = vec![verified];

        let (out, _) = frame(&ctx, &theme, &mut state, Vec::new());
        // The two lines are drawn with their glossary marks, as their words alone.
        let lines = [t_marked("server_settings.role_limits.private_line"), t_marked("server_settings.role_limits.forwarded_line")].map(humanity_core::i18n::plain);
        for text in columns().iter().map(|(words, _)| words.to_string()).chain(["Verified".to_string()]).chain(lines) {
            assert!(find_text_in_shapes(&out.shapes, &text).is_some(), "the table shows {text:?}");
        }

        // Type `text` into the one field showing exactly `shows`.
        let m = egui::Modifiers::default();
        let type_into = |state: &mut GuiState, shows: &str, text: &str| {
            let (out, _) = frame(&ctx, &theme, state, Vec::new());
            let found = find_text_in_shapes(&out.shapes, shows).unwrap_or_else(|| panic!("a field shows {shows}"));
            assert_eq!(found.text, shows);
            let at = found.rect.center();
            frame(&ctx, &theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
            frame(&ctx, &theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
            let all = egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND };
            frame(&ctx, &theme, state, vec![all, egui::Event::Text(text.into())]);
        };
        // The forwarded day: the only field that shows exactly "2048" (Verified's default).
        type_into(&mut state, "2048", "512");
        // An admin types 2048 into the Media file field: the only field that shows exactly "0".
        type_into(&mut state, "0", "2048");

        // Its Save sends the whole role.
        let (out, _) = frame(&ctx, &theme, &mut state, Vec::new());
        let save_at = find_text_in_shapes(&out.shapes, "Save").expect("a Save").rect.center();
        frame(&ctx, &theme, &mut state, vec![egui::Event::PointerButton { pos: save_at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        let (_, saved) = frame(&ctx, &theme, &mut state, vec![egui::Event::PointerButton { pos: save_at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
        let saved = saved.expect("Save hands the role over");
        let f = upsert_frame(&saved);
        assert_eq!(f["type"], "role_upsert");
        assert_eq!(f["role"]["max_media_file_mb"].as_i64(), Some(2048), "the edited Media limit is in the save");
        assert_eq!(f["role"]["max_forwarded_mb_per_day"].as_i64(), Some(512), "the edited forwarded day is in the save");
        for (field, want) in [("max_private_file_mb", 6), ("max_upload_mb_per_day", 1024), ("max_uploads_per_hour", 60), ("max_private_held_mb", 60)] {
            assert_eq!(f["role"][field].as_i64(), Some(want), "{field} goes with every save");
        }
        // The relay reads them back exactly (its own RoleDef).
        let back: RoleDef = serde_json::from_value(f["role"].clone()).unwrap();
        assert_eq!((back.max_media_file_mb, back.max_private_held_mb, back.max_forwarded_mb_per_day), (2048, 60, 512));
    }
}
