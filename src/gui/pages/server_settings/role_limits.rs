//! Server settings > Roles, under "For experts": how much one person of a role may upload
//! (docs/design/files-showcase.md, follow-ups B1 to B5, and the operator's answers of 2026-10-11, numbers 2, 3 and
//! 10: "make it configurable in the server menu? Like the file size limits?"). The biggest file is one of the role's
//! own numbers (roles.rs); these are the six besides it:
//!
//! - `max_media_file_mb`: the largest single file on the Files page; 0 means up to the person's share of its space.
//! - `max_private_file_mb`: the largest file in a private conversation.
//! - `max_private_held_mb`: how much of those one person may keep on the server at once; 0 means no limit.
//! - `max_upload_mb_per_day` and `max_uploads_per_hour`, over every upload route; 0 means no limit.
//! - `max_forwarded_mb_per_day`: how much of one person's big files sent straight to another device may pass through
//!   this server's call relay in a UTC day (counted there, never stored); 0 means no limit.
//!
//! Every role save sends the whole role, these included (the relay keeps the stored value of a limit a save leaves
//! out, and gives a new role the careful defaults).

use humanity_core::i18n::t_marked;

use super::numbers::{self, Number};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::relay::storage::RoleDef;

/// The six, each with where it stands in a role.
pub(super) const NUMBERS: [(Number, fn(&mut RoleDef) -> &mut i64); 6] = [
    (Number { field: "max_media_file_mb", label: "server_settings.role_limits.col_media", hint: "server_settings.role_limits.col_media_hint", unit: "server_settings.roles.mb", zero: "numbers.up_to_share" }, |r| &mut r.max_media_file_mb),
    (Number { field: "max_private_file_mb", label: "server_settings.role_limits.col_private_file", hint: "server_settings.role_limits.col_private_file_hint", unit: "server_settings.roles.mb", zero: "" }, |r| &mut r.max_private_file_mb),
    (Number { field: "max_private_held_mb", label: "server_settings.role_limits.col_private_held", hint: "server_settings.role_limits.col_private_held_hint", unit: "server_settings.roles.mb", zero: "numbers.no_limit" }, |r| &mut r.max_private_held_mb),
    (Number { field: "max_upload_mb_per_day", label: "server_settings.role_limits.col_day", hint: "server_settings.role_limits.col_day_hint", unit: "server_settings.roles.mb", zero: "numbers.no_limit" }, |r| &mut r.max_upload_mb_per_day),
    (Number { field: "max_uploads_per_hour", label: "server_settings.role_limits.col_hour", hint: "server_settings.role_limits.col_hour_hint", unit: "numbers.an_hour", zero: "numbers.no_limit" }, |r| &mut r.max_uploads_per_hour),
    (Number { field: "max_forwarded_mb_per_day", label: "server_settings.role_limits.col_forwarded", hint: "server_settings.role_limits.col_forwarded_hint", unit: "server_settings.roles.mb", zero: "numbers.no_limit" }, |r| &mut r.max_forwarded_mb_per_day),
];

/// The relay's own range for each of the six, as (lowest, highest): read through its
/// `with_limits_in_range`, the function a save goes through, so this editor never offers a number
/// the relay would change (the module that names them is the relay's own).
fn ranges() -> (RoleDef, RoleDef) {
    let at = |n: i64| {
        let mut role = RoleDef::default();
        for (_, of) in &NUMBERS {
            *of(&mut role) = n;
        }
        role.with_limits_in_range()
    };
    (at(i64::MIN), at(i64::MAX))
}

/// The six boxes, over a role as it is being changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, role: &mut RoleDef) {
    widgets::glossary_words(ui, theme, t_marked("server_settings.role_limits.intro"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_sm);
    let (mut least, mut most) = ranges();
    for (number, of) in &NUMBERS {
        numbers::row(ui, theme, number, (*of(&mut least), *of(&mut most)), of(role));
    }
    ui.add_space(theme.spacing_sm);
    // Why there is no switch for a private file's kind, and what is forwarded.
    for line in ["server_settings.role_limits.private_line", "server_settings.role_limits.forwarded_line"] {
        widgets::glossary_note(ui, theme, line);
    }
}

/// The `role_upsert` frame for `role`: the whole role, the six limits included.
pub(crate) fn upsert_frame(role: &RoleDef) -> serde_json::Value {
    serde_json::json!({ "type": "role_upsert", "role": role })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EACH BOX IS ITS OWN LIMIT, goes as far as the relay lets it, and is in every save under the relay's own name.
    /// Seen red 2026-12-25 with two boxes writing one limit.
    #[test]
    fn the_six_limits_are_each_their_own_and_go_in_every_save() {
        let (mut least, mut most) = ranges();
        let mut role = RoleDef::default();
        for (i, (number, of)) in NUMBERS.iter().enumerate() {
            assert!(*of(&mut least) < *of(&mut most), "{} has a range", number.field);
            let zero_is_said = *of(&mut least) == 0;
            assert_eq!(zero_is_said, !number.zero.is_empty(), "{}: a word for 0 exactly where 0 can be chosen", number.field);
            *of(&mut role) = 10 + i as i64;
        }
        let frame = upsert_frame(&role);
        assert_eq!(frame["type"], "role_upsert");
        for (i, (number, _)) in NUMBERS.iter().enumerate() {
            assert_eq!(frame["role"][number.field], 10 + i as i64, "{}", number.field);
        }
        // The relay reads them back exactly (its own RoleDef).
        let back: RoleDef = serde_json::from_value(frame["role"].clone()).unwrap();
        assert_eq!(back, role);
    }
}
