//! Universal button widget — single source of truth for every button in the app.
//!
//! **Use this everywhere.** Edit it once, every page updates.
//!
//! # Quick reference
//!
//! ```ignore
//! use crate::gui::widgets::button::Button;
//!
//! // Primary call-to-action
//! if Button::primary("Save").show(ui, theme) { /* clicked */ }
//!
//! // Secondary outline
//! if Button::secondary("Cancel").show(ui, theme) { /* clicked */ }
//!
//! // Destructive
//! if Button::danger("Delete").icon("\u{1F5D1}").show(ui, theme) { /* clicked */ }
//!
//! // Ghost (transparent — used in nav backs, inline links).
//! // NOTE: don't prepend "\u{2190}" — the left-arrow glyph tofus in the
//! // app font (BROKEN_GLYPHS); plain "Back" or icons::paint_arrow_left.
//! if Button::ghost("Back").show(ui, theme) { /* clicked */ }
//!
//! // Icon-only with tooltip
//! if Button::icon_only("\u{2699}").tooltip("Settings").show(ui, theme) { /* clicked */ }
//!
//! // Full-width primary with leading icon
//! if Button::primary("Sign in").icon("\u{1F511}").full_width().show(ui, theme) { /* clicked */ }
//!
//! // Disabled state
//! Button::primary("Save").disabled(invalid).show(ui, theme);
//! ```
//!
//! All styling pulls from `Theme` — no hardcoded colors, sizes, or radii. Edit
//! `data/gui/theme.ron` to restyle every button across the app.
//!
//! # Backward compatibility
//!
//! The old free functions (`primary_button`, `secondary_button`, `danger_button`,
//! `btn_primary`, …) are still exported as thin wrappers over the builder so
//! existing call sites keep working without changes. Migrate at your leisure.

use egui::{Color32, RichText, CornerRadius, Stroke, Ui, Vec2};
use crate::gui::theme::Theme;

/// Visual variant of the button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Filled accent — primary call-to-action.
    Primary,
    /// Outlined — secondary action.
    Secondary,
    /// Filled danger color — destructive action.
    Danger,
    /// Filled success color — confirm / positive.
    Success,
    /// Transparent — used for inline links, nav-back, icon-only buttons.
    Ghost,
}

/// Size preset of the button. Driven by theme tokens (font + min height).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    Medium,
    Large,
}

/// Universal button builder. Construct via `Button::new`, `Button::primary`,
/// `Button::secondary`, `Button::danger`, `Button::ghost`, or `Button::icon_only`.
///
/// **Tab / nav buttons** use `.active(bool)` to flip into Primary styling when
/// selected — this is how `tab_bar`, `sidebar_nav`, `category_filter`, and the
/// header menu all share the same button look.
#[derive(Debug, Clone)]
pub struct Button<'a> {
    label: &'a str,
    icon: Option<&'a str>,
    icon_trailing: Option<&'a str>,
    variant: ButtonVariant,
    size: ButtonSize,
    full_width: bool,
    disabled: bool,
    /// When true, the button visually represents a current/selected/active state.
    /// Overrides the variant fill: any non-Primary variant flips to filled-accent.
    active: bool,
    tooltip: Option<&'a str>,
    /// The plain-language hint's key in `data/i18n/` (`.hint`), shown as the
    /// tooltip unless the person turned hints off. See `widgets/hint.rs`.
    hint: Option<&'static str>,
    /// Where the tooltip opens: `None` at the pointer (egui's own), or above a bar whose top edge
    /// is this screen y (`tooltip_above`).
    tooltip_above: Option<f32>,
    /// Override the min-height. Rare — prefer `size`.
    min_height: Option<f32>,
    /// Take the keyboard focus while nothing else holds it (`.take_focus()`), so Enter answers it.
    take_focus: bool,
}

impl<'a> Button<'a> {
    /// Construct with a default Secondary variant. Most callers should use the
    /// shortcut constructors instead (`primary`, `secondary`, etc.).
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            icon_trailing: None,
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Medium,
            full_width: false,
            disabled: false,
            active: false,
            tooltip: None,
            hint: None,
            tooltip_above: None,
            min_height: None,
            take_focus: false,
        }
    }

    /// Tab / nav button: starts as Ghost, flips to filled-accent when active.
    /// Used by `tab_bar`, `sidebar_nav`, `category_filter`, and the app header.
    pub fn tab(label: &'a str, is_active: bool) -> Self {
        Self::new(label).variant(ButtonVariant::Ghost).active(is_active)
    }

    /// Filled accent button — primary call-to-action.
    pub fn primary(label: &'a str) -> Self {
        Self::new(label).variant(ButtonVariant::Primary)
    }

    /// Outline button — secondary action.
    pub fn secondary(label: &'a str) -> Self {
        Self::new(label).variant(ButtonVariant::Secondary)
    }

    /// Red filled button — destructive action.
    pub fn danger(label: &'a str) -> Self {
        Self::new(label).variant(ButtonVariant::Danger)
    }

    /// Green filled button — success/confirm action.
    pub fn success(label: &'a str) -> Self {
        Self::new(label).variant(ButtonVariant::Success)
    }

    /// Transparent button — inline links, nav-back, navigation chevrons.
    pub fn ghost(label: &'a str) -> Self {
        Self::new(label).variant(ButtonVariant::Ghost)
    }

    /// Icon-only button (use a unicode glyph or emoji as the label).
    /// Renders ghost-style with small size by default.
    pub fn icon_only(glyph: &'a str) -> Self {
        Self::new(glyph)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
    }

    /// Add a leading icon (rendered before the label, separated by a thin space).
    /// For real painted icons, use `widgets::icons::paint_*` and compose your own
    /// horizontal layout — this field is for unicode glyphs only.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Add a trailing icon (rendered after the label).
    pub fn icon_trailing(mut self, glyph: &'a str) -> Self {
        self.icon_trailing = Some(glyph);
        self
    }

    pub fn variant(mut self, v: ButtonVariant) -> Self {
        self.variant = v;
        self
    }

    pub fn size(mut self, s: ButtonSize) -> Self {
        self.size = s;
        self
    }

    /// Stretch the button to fill the available width.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Disable interaction. Renders dimmed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mark this button as the current/selected/active one. Overrides the
    /// variant fill: any non-Primary variant flips to filled-accent. Used for
    /// tabs, nav items, category filters, and the app header.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Show a tooltip on hover.
    pub fn tooltip(mut self, text: &'a str) -> Self {
        self.tooltip = Some(text);
        self
    }

    /// The plain-language hint for this button, by its key in `data/i18n/`:
    /// what it does, in words a person new to computers understands. Shown on
    /// hover in the Full and Hover hint modes, hidden in Off. With a `.tooltip`
    /// (an icon-only button's name) the name comes first, the hint under it.
    pub fn hint(mut self, key: &'static str) -> Self {
        self.hint = Some(key);
        self
    }

    /// Show a tooltip on hover ABOVE a bar whose top edge is `bar_top` (screen y), instead of at
    /// the pointer: for buttons beside a text box, such as the chat composer's, so the hint never
    /// covers what is being typed. (Operator, 2026-10-11: the Attach hint, still showing when the
    /// file picker closed, sat over the chat bar.)
    pub fn tooltip_above(mut self, text: &'a str, bar_top: f32) -> Self {
        self.tooltip = Some(text);
        self.tooltip_above = Some(bar_top);
        self
    }

    /// Override min-height in pixels. Rare — prefer `size`.
    pub fn min_height(mut self, h: f32) -> Self {
        self.min_height = Some(h);
        self
    }

    /// Take the keyboard focus whenever nothing else holds it, so Enter (or Space) presses it: for
    /// the safe answer to a question, such as "Don't send" (2026-11-07, BUG-264, as the website's
    /// question focuses it). Once the person moves the focus with Tab or a click on another
    /// control, it stays where they put it.
    pub fn take_focus(mut self) -> Self {
        self.take_focus = true;
        self
    }

    /// Render the button. Returns true if clicked.
    pub fn show(self, ui: &mut Ui, theme: &Theme) -> bool {
        let font_size = match self.size {
            ButtonSize::Small => theme.font_size_small,
            ButtonSize::Medium => theme.font_size_body,
            ButtonSize::Large => theme.font_size_heading,
        };
        // Compose label: icon ' ' label ' ' trailing-icon. Each is RichText so
        // egui's layout handles them as one inline run.
        let composed = match (self.icon, self.icon_trailing) {
            (Some(i), Some(t)) => format!("{i} {} {t}", self.label),
            (Some(i), None) => format!("{i} {}", self.label),
            (None, Some(t)) => format!("{} {t}", self.label),
            (None, None) => self.label.to_string(),
        };

        // Active state overrides variant: any button that's "selected" looks
        // like Primary. This is how tabs, nav items, and category filters
        // visually mark the current page/tab/category.
        let effective_variant = if self.active {
            ButtonVariant::Primary
        } else {
            self.variant
        };

        let (text_color, fill, stroke) = match effective_variant {
            ButtonVariant::Primary => (
                theme.text_on_accent(),
                theme.accent(),
                Stroke::NONE,
            ),
            // Secondary = "raised outline". Was `fill: TRANSPARENT` +
            // a 1px `border` (#2a2a35) stroke — on the app's near-black
            // and tinted panels that border is invisible and there's no
            // fill, so every secondary button rendered as bare text
            // (operator bug 2026-05-16). A raised surface fill
            // (`bg_tertiary`, the token whose whole purpose is "raised
            // surfaces / hover states") plus a brighter `text_muted`
            // hairline gives it real presence on every background while
            // staying clearly subordinate to the solid Primary/Danger/
            // Success fills and distinct from transparent Ghost. One
            // change, app-wide (universal-button contract).
            ButtonVariant::Secondary => (
                theme.text_primary(),
                theme.bg_tertiary(),
                Stroke::new(1.0_f32, theme.text_muted()),
            ),
            ButtonVariant::Danger => (
                Theme::ink_on(theme.danger()),
                theme.danger(),
                Stroke::NONE,
            ),
            ButtonVariant::Success => (
                Theme::ink_on(theme.success()),
                theme.success(),
                Stroke::NONE,
            ),
            ButtonVariant::Ghost => (
                theme.text_secondary(),
                Color32::TRANSPARENT,
                Stroke::NONE,
            ),
        };

        let text = RichText::new(composed).size(font_size).color(text_color);
        // Slim, font-driven height: the global button_padding (theme.button_padding_h
        // / theme.button_pad_y) wraps the content, so the FONT sets the height — no
        // fixed button_height is forced (operator 2026-06-08: slim, even-padded
        // buttons). An explicit .min_height or .full_width still applies.
        let mut btn = egui::Button::new(text)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(theme.border_radius as u8));
        // On a phone at least a finger's size both ways (widgets/touch.rs); nothing on a desktop.
        let least = super::touch::min(ui);
        if self.full_width {
            btn = btn.min_size(Vec2::new(ui.available_width(), 0.0).max(least));
        } else if let Some(h) = self.min_height {
            btn = btn.min_size(Vec2::new(0.0, h).max(least));
        } else if least != Vec2::ZERO {
            btn = btn.min_size(least);
        }

        let response = if self.disabled {
            ui.add_enabled(false, btn)
        } else {
            ui.add(btn)
        };
        if self.take_focus && !self.disabled && response.enabled() && ui.memory(|m| m.focused().is_none()) {
            response.request_focus();
        }

        // The words on hover: the name (an icon-only button's `.tooltip`) and the
        // plain-language hint, the hint only while hints are on.
        let hint_key = self.hint.or_else(|| super::hint::pending(ui));
        let hint_words = hint_key.filter(|_| super::hint::shown(ui.ctx())).map(humanity_core::i18n::t_dyn);
        let composed_tip: Option<String> = match (self.tooltip, hint_words) {
            (Some(name), Some(h)) => Some(format!("{name}\n{h}")),
            (Some(name), None) => Some(name.to_string()),
            (None, Some(h)) => Some(h.to_string()),
            (None, None) => None,
        };
        let response = match (composed_tip, self.tooltip_above) {
            (Some(tip), Some(bar_top)) => {
                show_tip_above(ui, &response, &tip, bar_top);
                response
            }
            (Some(tip), None) => {
                let r = response.on_hover_text(tip.clone()).on_disabled_hover_text(tip.clone());
                // The same words when the keyboard reaches it (widgets::hint).
                super::hint::show_on_focus(&r, &tip);
                r
            }
            _ => response,
        };
        super::focus_ring(ui, theme, &response);

        response.clicked() && !self.disabled
    }
}

/// The id under which the last tip shown above a bar keeps its rect, for the tests.
pub(crate) const TIP_ABOVE_LAST: &str = "tip_above_last_rect";

/// A hover tip opened above a bar (`Button::tooltip_above`): shown after egui's own tooltip
/// delay once the pointer rests on the button, its bottom-left corner just above the bar's top
/// edge at the button's left, kept on screen, and never taking the pointer: it is PAINTED
/// (`widgets::painted_card`, 2026-11-15), because an egui Area there took the click of whatever
/// stood under it for the frame the pointer left the button (the BUG-316 class).
fn show_tip_above(ui: &Ui, response: &egui::Response, text: &str, bar_top: f32) {
    let rested = ui.input(|i| i.pointer.time_since_last_movement() >= ui.style().interaction.tooltip_delay && !i.pointer.any_down());
    if !response.hovered() || !rested {
        return;
    }
    let style = ui.style();
    let body = egui::TextStyle::Body.resolve(style);
    let shown = super::painted_card::PaintedCard::new(egui::Frame::popup(style))
        .max_width(style.spacing.tooltip_width)
        .text(super::painted_card::Words::new(text, body, style.visuals.text_color()))
        .paint(
            ui.ctx(),
            response.id.with("tip_above"),
            crate::gui::layers::Layer::Tooltip,
            super::painted_card::Place::At(egui::pos2(response.rect.left(), bar_top - 4.0), egui::Align2::LEFT_BOTTOM),
        );
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(TIP_ABOVE_LAST), shown));
}

// ─── Backward-compatibility free functions ──────────────────────────────
// Old call sites continue to work. Migrate to the Button builder over time.

/// Orange accent button. Returns true if clicked.
pub fn btn_primary(ui: &mut Ui, theme: &Theme, label: &str) -> bool {
    Button::primary(label).show(ui, theme)
}

/// Outline button with border. Returns true if clicked.
pub fn btn_secondary(ui: &mut Ui, theme: &Theme, label: &str) -> bool {
    Button::secondary(label).show(ui, theme)
}

/// Red danger button for destructive actions. Returns true if clicked.
pub fn btn_danger(ui: &mut Ui, theme: &Theme, label: &str) -> bool {
    Button::danger(label).show(ui, theme)
}

/// Small icon-only button with tooltip.
pub fn btn_icon(ui: &mut Ui, theme: &Theme, icon: &str, tooltip: &str) -> bool {
    Button::icon_only(icon).tooltip(tooltip).show(ui, theme)
}

/// A SHORT, tight inline action button for table-row clusters (e.g. a crop row's
/// Harvest / Water / Fertilize). Height = `theme.compact_button_height` with tight
/// padding + a small font, so several sit cleanly side by side without the default
/// button's bulk overlapping the row (operator 2026-06-08: "nice looking short
/// buttons right next to each other"). `variant` picks the fill/text like the full
/// `Button`. All styling is theme-driven. Returns true on click.
pub fn compact_button(ui: &mut Ui, theme: &Theme, label: &str, variant: ButtonVariant) -> bool {
    let (text_color, fill, stroke) = match variant {
        ButtonVariant::Primary => (theme.text_on_accent(), theme.accent(), Stroke::NONE),
        ButtonVariant::Secondary => (
            theme.text_primary(),
            theme.bg_tertiary(),
            Stroke::new(1.0_f32, theme.text_muted()),
        ),
        ButtonVariant::Danger => (Theme::ink_on(theme.danger()), theme.danger(), Stroke::NONE),
        ButtonVariant::Success => (Theme::ink_on(theme.success()), theme.success(), Stroke::NONE),
        ButtonVariant::Ghost => (theme.text_secondary(), Color32::TRANSPARENT, Stroke::NONE),
    };
    // Tighten the button padding for just this widget, then restore it (the rest of
    // the UI keeps the normal padding). The tight padding + the short min height is
    // what makes the button compact.
    let prev = ui.spacing().button_padding;
    ui.spacing_mut().button_padding = Vec2::new(6.0, 1.0);
    let text = RichText::new(label).size(theme.font_size_small).color(text_color);
    let btn = egui::Button::new(text)
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .min_size(Vec2::new(0.0, theme.compact_button_height).max(super::touch::min(ui)));
    let r = ui.add(btn);
    ui.spacing_mut().button_padding = prev;
    let r = super::hint::apply_pending(ui, r);
    super::focus_ring(ui, theme, &r);
    r.clicked()
}

// Legacy names used widely across pages.
pub use btn_primary as primary_button;
pub use btn_secondary as secondary_button;
pub use btn_danger as danger_button;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_enum_distinct() {
        assert_ne!(ButtonVariant::Primary, ButtonVariant::Secondary);
        assert_ne!(ButtonVariant::Danger, ButtonVariant::Success);
        assert_ne!(ButtonVariant::Ghost, ButtonVariant::Primary);
    }

    #[test]
    fn size_enum_distinct() {
        assert_ne!(ButtonSize::Small, ButtonSize::Medium);
        assert_ne!(ButtonSize::Medium, ButtonSize::Large);
    }

    #[test]
    fn builder_chains_compile() {
        // Compile-only test that the builder API is ergonomic.
        let _ = Button::primary("OK").icon("\u{2713}").full_width();
        let _ = Button::secondary("Cancel").size(ButtonSize::Small);
        let _ = Button::danger("Delete").icon("\u{1F5D1}").disabled(true);
        let _ = Button::ghost("Back");
        let _ = Button::icon_only("\u{2699}").tooltip("Settings");
        let _ = Button::success("Confirm").icon_trailing("\u{2192}");
    }

    #[test]
    fn label_composition() {
        // Verify the label composition logic (icon prefix, trailing, both).
        let b = Button::primary("Save");
        assert_eq!(b.label, "Save");
        assert_eq!(b.icon, None);

        let b = Button::primary("Save").icon("\u{1F4BE}");
        assert_eq!(b.icon, Some("\u{1F4BE}"));
    }
}
