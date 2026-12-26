//! A role's badge: the small letter beside the name of whoever has a role on a server (O for its
//! owner, A for an admin, M, V, D, or the first letter of a role the server made itself), and what
//! it means under the pointer. The chat's member list and a person's card both draw this one
//! (docs/design/roles-system.md, "Badges"); the website's twin is `roleBadge` in
//! web/chat/chat-ui.js.
//!
//! Until 2026-12-25 each place had a list of its own, and none knew the owner: the member list
//! gave them, and everyone with a role the server made itself, a grey "?" (BUG-766).

use egui::{pos2, vec2, Color32, CornerRadius, FontId, Rect, Sense, Vec2};

use crate::gui::theme::Theme;
use crate::relay::storage::RoleDef;

/// The badge's height, and the least it is wide.
const SIDE: f32 = 14.0;

/// The roles every server has: the id, the name a fresh server gives it (its first letter is the
/// badge's) and the key of what it means. The owner is no row of the server's list
/// (src/relay/storage/owner.rs), so theirs is only here.
const KNOWN: [(&str, &str, &str); 5] = [
    ("owner", "Owner", "chat.role_badge.owner"),
    ("admin", "Admin", "chat.role_badge.admin"),
    ("mod", "Moderator", "chat.role_badge.mod"),
    ("verified", "Verified", "chat.role_badge.verified"),
    ("donor", "Donor", "chat.role_badge.donor"),
];

/// How one role is shown.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleBadge {
    pub letter: String,
    pub color: Color32,
    /// What the role is, in words.
    pub words: String,
}

/// The badge of `role`, with `roles` the server's own list (empty until it has come). None for
/// whoever has no role, and for one nobody here can say anything about: never a "?".
pub fn of(theme: &Theme, roles: &[RoleDef], role: &str) -> Option<RoleBadge> {
    let role = role.trim().to_lowercase();
    let id = match role.as_str() {
        "moderator" => "mod",
        other => other,
    };
    if matches!(id, "" | "member" | "unverified" | "muted") {
        return None;
    }
    let known = KNOWN.iter().find(|k| k.0 == id);
    let listed = roles.iter().find(|r| r.id == id);
    // An admin may give a role another name and another colour: both count here.
    let name = listed.map(|r| r.label.trim()).filter(|l| !l.is_empty()).or(known.map(|k| k.1))?;
    let words = match known {
        Some((_, first, key)) if *first == name => humanity_core::i18n::t(key).to_string(),
        _ => humanity_core::i18n::tf("chat.role_badge.own", &[("role", &name)]),
    };
    let color = listed.and_then(|r| color(&r.color)).unwrap_or_else(|| match id {
        "owner" => theme.badge_owner(),
        "admin" => theme.badge_admin(),
        "mod" => theme.badge_mod(),
        "verified" => theme.badge_verified(),
        "donor" => theme.badge_donor(),
        _ => theme.text_muted(),
    });
    Some(RoleBadge { letter: name.chars().next()?.to_uppercase().to_string(), color, words })
}

/// A role's colour as the server says it, "#RRGGBB"; None for anything else.
pub fn color(hex: &str) -> Option<Color32> {
    let h = hex.trim().trim_start_matches('#');
    // Six hex digits, read whole: the colour comes from the server, and cutting other text two
    // bytes at a time could fall inside a character and panic (BUG-340).
    if h.len() != 6 || !h.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let [_, r, g, b] = u32::from_str_radix(h, 16).ok()?.to_be_bytes();
    Some(Color32::from_rgb(r, g, b)) // theme-exempt: data-driven role color from server
}

impl RoleBadge {
    fn letter(&self, ui: &egui::Ui, theme: &Theme) -> std::sync::Arc<egui::Galley> {
        ui.painter().layout_no_wrap(self.letter.clone(), FontId::proportional(theme.font_size_small * 0.75), Theme::ink_on(self.color))
    }

    /// The room it takes.
    pub fn size(&self, ui: &egui::Ui, theme: &Theme) -> Vec2 {
        vec2((self.letter(ui, theme).size().x + 6.0).max(SIDE), SIDE)
    }

    /// Draw it with its left edge at `left` and its middle at the height `mid`; `id` is its own.
    pub fn draw(&self, ui: &egui::Ui, theme: &Theme, left: f32, mid: f32, id: egui::Id) -> Rect {
        let rect = Rect::from_min_size(pos2(left, mid - SIDE / 2.0), self.size(ui, theme));
        let letter = self.letter(ui, theme);
        ui.painter().rect_filled(rect, CornerRadius::same(3), self.color);
        ui.painter().galley(rect.center() - letter.size() / 2.0, letter, Theme::ink_on(self.color));
        let resp = ui.interact(rect, id, Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.words));
        if crate::gui::widgets::hint::shown(ui.ctx()) {
            resp.on_hover_text(&self.words);
        }
        rect
    }
}

#[cfg(test)]
#[path = "role_badge_tests.rs"]
mod tests;
