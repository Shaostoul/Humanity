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
//! if Button::icon_only("\u{2699}").called(t("nav.settings")).hint("nav.settings_hint").show(ui, theme) { /* clicked */ }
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
use crate::gui::theme::pointed::Pose;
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
    /// What it is called, for a button that shows only a symbol (`.called`).
    name: Option<&'a str>,
    tooltip: Option<&'a str>,
    /// The plain-language hint's key in `data/i18n/` (`.hint`), shown as the
    /// tooltip unless the person turned hints off. See `widgets/hint.rs`.
    hint: Option<&'a str>,
    /// Where the tooltip opens: `None` at the pointer (egui's own), or above a bar whose top edge
    /// is this screen y (`tooltip_above`).
    tooltip_above: Option<f32>,
    /// Override the min-height. Rare — prefer `size`.
    min_height: Option<f32>,
    /// Take the keyboard focus while nothing else holds it (`.take_focus()`), so Enter answers it.
    take_focus: bool,
    /// Drawn as the app comes, whatever the look (`.as_shipped()`).
    as_shipped: bool,
    /// Drawn as if it were pointed at or pressed (`.posed()`): a sample on the Theme page.
    pose: Option<Pose>,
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
            name: None,
            tooltip: None,
            hint: None,
            tooltip_above: None,
            min_height: None,
            take_focus: false,
            as_shipped: false,
            pose: None,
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

    /// What this button is called, for one that shows only a symbol ("+", "?", a picture): its hint
    /// opens with it in bold, and a screen reader reads it (`Hint::called`).
    pub fn called(mut self, name: &'a str) -> Self {
        self.name = Some(name);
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
    /// too, the tooltip comes first, the hint under it.
    pub fn hint(mut self, key: &'static str) -> Self {
        self.hint = Some(key);
        self
    }

    /// [`Button::hint`] for a key read at run time: a button whose words come from a data file
    /// (one_pane.rs `chosen_keys`, Inventory's columns).
    pub fn hint_dyn(mut self, key: &'a str) -> Self {
        self.hint = Some(key);
        self
    }

    /// Show a tooltip on hover ABOVE a bar whose top edge is `bar_top` (screen y), instead of at
    /// the pointer: for buttons beside a text box, such as the chat composer's, so the hint never
    /// covers what is being typed. (Operator, 2026-10-11: the Attach hint, still showing when the
    /// file picker closed, sat over the chat bar.)
    pub fn tooltip_above(self, text: &'a str, bar_top: f32) -> Self {
        self.tooltip(text).above(bar_top)
    }

    /// Open its words (`.hint`, `.tooltip`, `.called`) above a bar whose top edge is `bar_top`
    /// (screen y): [`Button::tooltip_above`] for a button hinted by key.
    pub fn above(mut self, bar_top: f32) -> Self {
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

    /// Draw it as the app comes, whatever the person made of the look: the app's own font, colours and
    /// sizes, and nothing drawn under its words or round its edge. For the way back from a look nobody can
    /// read (Theme's Back to the start).
    pub fn as_shipped(mut self) -> Self {
        self.as_shipped = true;
        self
    }

    /// Draw it as if it were pointed at or pressed, for a sample of that: a person who drags the slider that
    /// changes it has the pointer on the slider.
    pub fn posed(mut self, pose: Pose) -> Self {
        self.pose = Some(pose);
        self
    }

    /// Render the button. Returns true if clicked.
    pub fn show(self, ui: &mut Ui, theme: &Theme) -> bool {
        let theme = if self.as_shipped { Theme::as_shipped() } else { theme };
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
                theme.button_face(),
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

        // Under the pointer, the hover fill over the button's own (the hover tokens, 2026-12-17).
        // egui keeps a button's own fill whatever the pointer does, so it is chosen here: egui
        // decides what is hovered at the start of a pass from the last pass's rects, so the
        // response is known already, under the id the button is about to take.
        let pointed = self.pose.is_some() || !self.disabled && ui.ctx().read_response(ui.next_auto_id()).is_some_and(|r| r.hovered());
        let fill = if pointed { theme.hover_over(fill) } else { fill };
        let mut text = RichText::new(composed).size(font_size).color(text_color);
        let standard = egui::FontFamily::Name(crate::gui::fonts::STANDARD.into());
        if self.as_shipped && ui.fonts_mut(|f| f.definitions().families.contains_key(&standard)) {
            text = text.family(standard);
        }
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
        if self.as_shipped {
            crate::gui::theme::drawing::leave_plain(ui.ctx(), response.rect);
        }
        // And the hover outline over its edge, from the response itself.
        if let Some(pose) = self.pose {
            crate::gui::theme::drawing::pose(ui.ctx(), response.rect, pose);
        }
        if response.hovered() && response.enabled() || self.pose.is_some() {
            ui.painter().rect_stroke(response.rect, CornerRadius::same(theme.border_radius as u8), theme.hover_stroke(), egui::StrokeKind::Inside);
        }
        if self.take_focus && !self.disabled && response.enabled() && ui.memory(|m| m.focused().is_none()) {
            response.request_focus();
        }

        // The words on hover: its name when it shows only a symbol, the tooltip, and the
        // plain-language hint, the hint only while hints are on.
        let hint_key = self.hint.or_else(|| super::hint::pending(ui));
        let hint_words = hint_key.filter(|_| super::hint::shown(ui.ctx())).map(humanity_core::i18n::t_dyn);
        let tip = [self.tooltip, hint_words].into_iter().flatten().collect::<Vec<_>>().join("\n");
        let response = match self.name {
            Some(name) => super::hint::Hint::called(response, name),
            None => response,
        };
        let response = match self.tooltip_above {
            Some(bar_top) => {
                super::hint::tell_every(&response);
                show_tip_above(ui, &response, self.name, &tip, bar_top);
                response
            }
            None => super::hint::show_card(response, &tip),
        };
        super::focus_ring(ui, theme, &response);
        super::finder::note(ui, self.label, response.rect);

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
fn show_tip_above(ui: &Ui, response: &egui::Response, name: Option<&str>, text: &str, bar_top: f32) {
    use super::painted_card::{PaintedCard, Place, Words};
    #[cfg(test)]
    super::hint::audit::note(response, name, text);
    let rested = ui.input(|i| i.pointer.time_since_last_movement() >= ui.style().interaction.tooltip_delay && !i.pointer.any_down());
    if !response.hovered() || !rested || (name.is_none() && text.is_empty()) {
        return;
    }
    let style = ui.style();
    let body = egui::TextStyle::Body.resolve(style);
    let mut card = PaintedCard::new(egui::Frame::popup(style)).max_width(style.spacing.tooltip_width);
    if let Some(name) = name {
        card = card.text(Words::new(name, body.clone(), style.visuals.strong_text_color()).bold());
    }
    if !text.is_empty() {
        card = card.text(Words::new(text, body, style.visuals.text_color()));
    }
    let shown = card.paint(
        ui.ctx(),
        response.id.with("tip_above"),
        crate::gui::layers::Layer::Tooltip,
        Place::At(egui::pos2(response.rect.left(), bar_top - 4.0), egui::Align2::LEFT_BOTTOM),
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
            theme.button_face(),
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
    // Under the pointer, the hover fill over its own and the hover outline round it, as the
    // universal Button (2026-12-17): its own fill and stroke override egui's hover, so until then
    // a short button did not change at all under the pointer.
    let fill = if ui.ctx().read_response(ui.next_auto_id()).is_some_and(|r| r.hovered()) { theme.hover_over(fill) } else { fill };
    let btn = egui::Button::new(text)
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .min_size(Vec2::new(0.0, theme.compact_button_height).max(super::touch::min(ui)));
    let r = ui.add(btn);
    ui.spacing_mut().button_padding = prev;
    if r.hovered() && r.enabled() {
        ui.painter().rect_stroke(r.rect, CornerRadius::same(theme.border_radius as u8), theme.hover_stroke(), egui::StrokeKind::Inside);
    }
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
        let _ = Button::icon_only("\u{2699}").called("Settings");
        let _ = Button::success("Confirm").icon_trailing("\u{2192}");
    }

    /// UNDER THE POINTER A BUTTON IS PLAIN TO SEE (2026-12-17, the operator: "the way the buttons
    /// highlight as I mouse over them is almost imperceptible"): each kind, under the pointer, takes
    /// the hover fill over its own and the hover outline round it. Seen red before the hover tokens:
    /// egui keeps a button's own fill and stroke whatever the pointer does, so a hovered button drew
    /// as at rest, "secondary: under the pointer, its fill with the hover fill over it".
    /// Four passes of `draw` (one button with the words "Save"), the pointer on those words from
    /// the second pass when `point`, else in the screen's far corner: the last pass's rect shapes
    /// and the room the button took (a row's `min_rect` round it: a panel's own spans its width).
    fn under_pointer(ctx: &egui::Context, point: bool, draw: &dyn Fn(&mut Ui)) -> (Vec<egui::epaint::RectShape>, egui::Rect) {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(400.0, 200.0));
        let mut at: Option<egui::Pos2> = if point { None } else { Some(egui::pos2(395.0, 195.0)) };
        let took = std::cell::Cell::new(egui::Rect::NOTHING);
        let mut out = None;
        for _ in 0..4 {
            let events = at.map(|p| vec![egui::Event::PointerMoved(p)]).unwrap_or_default();
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let o = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        ui.horizontal(|ui| {
                            draw(ui);
                            took.set(ui.min_rect());
                        });
                    });
                });
            });
            // The pointer onto the button's words, once they are drawn.
            at = at.or_else(|| {
                o.shapes.iter().find_map(|c| match &c.shape {
                    egui::Shape::Text(t) if t.galley.text() == "Save" => Some(t.visual_bounding_rect().center()),
                    _ => None,
                })
            });
            out = Some(o);
        }
        let rects = out
            .expect("four passes ran")
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r) => Some(r.clone()),
                _ => None,
            })
            .collect();
        (rects, took.get())
    }

    /// The buttons the hover tests draw: the universal Button's variants and the short buttons
    /// side by side (`compact_button`), each with its colour at rest.
    fn hover_kinds(theme: &Theme) -> Vec<(&'static str, Box<dyn Fn(&mut Ui) + '_>, Color32)> {
        vec![
            ("secondary", Box::new(move |ui: &mut Ui| { Button::secondary("Save").show(ui, theme); }), theme.bg_tertiary()),
            ("primary", Box::new(move |ui: &mut Ui| { Button::primary("Save").show(ui, theme); }), theme.accent()),
            ("ghost", Box::new(move |ui: &mut Ui| { Button::ghost("Save").show(ui, theme); }), Color32::TRANSPARENT),
            ("compact secondary", Box::new(move |ui: &mut Ui| { compact_button(ui, theme, "Save", ButtonVariant::Secondary); }), theme.bg_tertiary()),
            ("compact primary", Box::new(move |ui: &mut Ui| { compact_button(ui, theme, "Save", ButtonVariant::Primary); }), theme.accent()),
        ]
    }

    #[test]
    fn a_button_under_the_pointer_takes_the_hover_fill_and_outline() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        for (name, draw, rest) in hover_kinds(&theme) {
            let (rects, _) = under_pointer(&ctx, true, &*draw);
            assert!(rects.iter().any(|r| r.fill == theme.hover_over(rest)), "{name}: under the pointer, its fill with the hover fill over it");
            assert!(rects.iter().any(|r| r.stroke == theme.hover_stroke()), "{name}: under the pointer, the hover outline round it");
        }
    }

    #[test]
    fn a_button_keeps_its_size_under_the_pointer() {
        // 2026-12-17: the hover outline, first given to egui's hovered stroke at 2 points, made each
        // button that sets its own stroke 2 points narrower under the pointer (egui takes the
        // state's stroke width out of the margin), so a row moved as the pointer crossed it and a
        // screen video's volume bar took a press 2 points off (video.rs's start-volume test).
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        for (name, draw, _) in hover_kinds(&theme) {
            let (_, rest) = under_pointer(&ctx, false, &*draw);
            let (_, under) = under_pointer(&ctx, true, &*draw);
            assert!(rest.width() > 0.0, "{name}: it took room");
            assert_eq!(under.size(), rest.size(), "{name}: the same size under the pointer as at rest");
        }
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
