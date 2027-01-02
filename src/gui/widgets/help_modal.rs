//! Universal help modal. Mirrors the web `window.hosHelp` system.
//!
//! Both UIs read from `data/help/topics.json` so editing that file updates
//! both the desktop and web help content in one shot.
//!
//! Typical use:
//!   - At startup: `gui_state.help_registry = load_help_registry(&data_dir);`
//!   - Anywhere you want a help affordance:
//!       `widgets::help_modal::help_button(ui, theme, "identity", &mut gui_state.active_help_topic);`
//!   - In the top-level render loop, after drawing pages:
//!       `widgets::help_modal::draw(ctx, theme, &gui_state.help_registry,
//!                                  &mut gui_state.active_help_topic);`

use egui::{Align2, Context, Frame, RichText, CornerRadius, Sense, Stroke, Ui, Vec2};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

/// A single help topic loaded from `data/help/topics.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct HelpTopic {
    pub title: String,
    #[serde(default)]
    pub body: Vec<String>,
}

/// Shape of `data/help/topics.json`.
#[derive(Debug, Clone, Deserialize)]
struct HelpTopicsFile {
    #[serde(default = "default_version")]
    #[allow(dead_code)]
    version: u32,
    topics: HashMap<String, HelpTopic>,
    /// Which topics belong to which page, keyed by WEB ROUTE ("/chat" -> ["chat-context-menu", ...]).
    /// This map already existed for the web client; native reads the same one so a
    /// page's help is written once and shows up in both UIs.
    #[serde(default)]
    pages: HashMap<String, Vec<String>>,
    /// Alias map for native screens whose name does not derive to a web route.
    /// GuiPage variant name -> a key in `pages` (e.g. "Homes" -> "/home").
    /// Data, not a match arm, so pairing a new page with existing help is a
    /// one-line edit to the JSON. The web reader ignores unknown top-level keys.
    #[serde(default)]
    native_pages: HashMap<String, String>,
}

fn default_version() -> u32 { 1 }

/// Runtime help-topic registry. Populate from JSON at startup.
#[derive(Default, Debug, Clone)]
pub struct HelpRegistry {
    topics: HashMap<String, HelpTopic>,
    /// Route -> topic ids, straight from the JSON's shared `pages` map.
    pages: HashMap<String, Vec<String>>,
    /// GuiPage name -> route alias, for screens whose name is not the route.
    native_pages: HashMap<String, String>,
}

impl HelpRegistry {
    pub fn new() -> Self { Self::default() }

    pub fn get(&self, id: &str) -> Option<&HelpTopic> {
        self.topics.get(id)
    }

    /// The prose topics that belong to a native page, in the order the content
    /// author listed them. Empty when nobody has written help for this screen,
    /// so the caller renders keys only instead of an empty prose section.
    ///
    /// `page_name` is the `GuiPage` variant name (e.g. "Market"). Resolution:
    ///   1. `native_pages["Market"]` if present, for screens whose name is not
    ///      the web route (GuiPage::Homes is the web's "/home" page);
    ///   2. otherwise the derived route "/" + lowercased name, which already
    ///      hits for most pages ("Chat" -> "/chat", "Studio" -> "/studio").
    /// Both land in the SAME `pages` map the web client uses, so a topic added
    /// for a web route immediately shows up on the matching native screen.
    pub fn topics_for_page(&self, page_name: &str) -> Vec<&HelpTopic> {
        self.pages
            .get(&self.route_for_page(page_name))
            .map(|ids| ids.iter().filter_map(|id| self.topics.get(id)).collect())
            .unwrap_or_default()
    }

    /// The address a native page has in the shared `pages` map (see [`Self::topics_for_page`]).
    pub fn route_for_page(&self, page_name: &str) -> String {
        self.native_pages.get(page_name).cloned().unwrap_or_else(|| format!("/{}", page_name.to_lowercase()))
    }

    pub fn len(&self) -> usize { self.topics.len() }
    pub fn is_empty(&self) -> bool { self.topics.is_empty() }
}

/// Load help topics from `data/help/topics.json`.
/// Returns an empty registry on any error so startup does not fail.
pub fn load_help_registry(data_dir: &Path) -> HelpRegistry {
    let path = data_dir.join("help").join("topics.json");
    let bytes = match std::fs::read_to_string(&path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("[help] Could not read {}: {}", path.display(), e);
            return HelpRegistry::new();
        }
    };
    // In the person's language where it is translated (humanity_core::i18n_texts).
    let bytes = humanity_core::i18n_texts::json("help/topics.json", bytes.as_bytes());
    let parsed: HelpTopicsFile = match serde_json::from_slice(&bytes) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[help] Could not parse topics.json: {}", e);
            return HelpRegistry::new();
        }
    };
    log::info!("Loaded {} help topics from {}", parsed.topics.len(), path.display());
    HelpRegistry {
        topics: parsed.topics,
        pages: parsed.pages,
        native_pages: parsed.native_pages,
    }
}

/// A topic's paragraph as plain words: without `<strong>`, the one tag the topics have
/// (scripts/tests/help-topics.test.js), as the website's guide reads them (web/shared/page-guide.js).
/// Every other sign stays, so "Settings > Export" keeps its arrow (BUG-763). `pub(crate)` because the
/// page guides, the Menu page and the help panel (pages/keymap.rs) show the same topics.
pub(crate) fn strip_html(s: &str) -> String {
    s.replace("<strong>", "").replace("</strong>", "")
}

/// Render a small "?" help button. Clicking it sets `active_topic` to `topic_id`.
/// Returns true if clicked this frame.
pub fn help_button(
    ui: &mut Ui,
    theme: &Theme,
    topic_id: &str,
    active_topic: &mut Option<String>,
) -> bool {
    let size = Vec2::new(18.0, 18.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let (stroke_color, text_color) = if response.hovered() {
            (theme.accent(), theme.accent())
        } else {
            (theme.border(), theme.text_muted())
        };
        painter.circle_stroke(rect.center(), 8.0, Stroke::new(1.0_f32, stroke_color));
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "?",
            egui::FontId::proportional(10.0),
            text_color,
        );
    }

    if response.called(humanity_core::i18n::t("menu.help")).hint("help.topic_hint").clicked() {
        *active_topic = Some(topic_id.to_string());
        true
    } else {
        false
    }
}

/// Draw the help modal if an active topic is set. Call this once per frame after
/// drawing the main page content, so the modal overlays everything.
pub fn draw(
    ctx: &Context,
    theme: &Theme,
    registry: &HelpRegistry,
    active_topic: &mut Option<String>,
) {
    let topic_id = match active_topic.clone() {
        Some(id) => id,
        None => return,
    };

    let topic = match registry.get(&topic_id) {
        Some(t) => t.clone(),
        None => {
            // Unknown topic — clear and bail.
            *active_topic = None;
            return;
        }
    };

    let mut should_close = false;

    // A full-screen popup (gui/layers.rs): its shade covers the menus and the warning; a click on
    // it, Back and Escape close it (Escape and Back through layers::close_nearest).
    let shade = crate::gui::layers::shade(ctx, egui::Id::unique("hos_help_modal"), crate::gui::layers::Close::Any, Theme::c32(&theme.bg_modal));
    if shade.wants_close() {
        *active_topic = None;
        return;
    }

    // Modal window
    let modal_w = theme.modal_width;
    let window = crate::gui::layers::window(ctx, egui::Id::unique("hos_help_modal"), &topic.title, crate::gui::layers::Layer::PopupWindow)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(modal_w, 0.0))
        .title_bar(true)
        .frame(
            Frame::NONE
                .fill(theme.bg_card())
                .corner_radius(CornerRadius::same(theme.border_radius_lg as u8))
                .inner_margin(theme.card_padding)
                .stroke(Stroke::new(1.0_f32, theme.border())),
        )
        .show_fitted(ctx, |ui| {
            // Body paragraphs
            for paragraph in &topic.body {
                let plain = strip_html(paragraph);
                ui.label(
                    RichText::new(plain)
                        .size(theme.font_size_body)
                        .color(theme.text_secondary()),
                );
                ui.add_space(theme.spacing_sm);
            }

            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);

            ui.horizontal(|ui| {
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        let btn = egui::Button::new(
                            RichText::new(humanity_core::i18n::t("chat.warnings.got_it"))
                                .color(theme.text_on_accent())
                                .size(theme.font_size_body),
                        )
                        .fill(theme.accent())
                        .corner_radius(CornerRadius::same(theme.border_radius as u8));
                        if ui.add(btn).clicked() {
                            should_close = true;
                        }
                    },
                );
            });
        });

    if let Some(w) = window {
        crate::gui::layers::seat(ctx, &shade, w.response.layer_id);
    }
    if should_close {
        *active_topic = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> HelpRegistry {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        load_help_registry(&dir)
    }

    /// `load_help_registry` swallows every error and returns an EMPTY registry, so a
    /// stray comma in topics.json would not crash or warn - the help panel would just
    /// quietly show no prose anywhere, on both clients. This is the gate against that.
    #[test]
    fn shipped_help_topics_parse() {
        let reg = shipped();
        assert!(!reg.is_empty(), "data/help/topics.json produced no topics (parse error?)");
    }

    /// BUG-763: the way to a button, "Settings > This computer > Advanced", lost its arrows in every guide.
    /// Seen red 2026-12-25 with the function as it was: left "Settings  Export  2 ".
    #[test]
    fn a_topic_keeps_its_arrows_and_loses_its_bold() {
        assert_eq!(strip_html("Settings > <strong>Export</strong> > 2 < 3"), "Settings > Export > 2 < 3");
        let texts: Vec<String> = shipped().topics.values().flat_map(|t| t.body.iter().map(|p| strip_html(p))).collect();
        assert!(texts.iter().any(|t| t.contains("Settings > This computer > Advanced, with Export JSON")), "the Notes guide's way to its copy");
        assert!(texts.iter().all(|t| !t.contains("strong>")), "no tag is left to read");
    }

    /// The native panel finds a page's prose by deriving a web route from the page
    /// name. If that derivation ever stops matching the shared `pages` map, every
    /// page silently loses its prose half while still looking fine (keys still show).
    #[test]
    fn a_derived_route_page_resolves_its_topics() {
        let reg = shipped();
        assert!(
            !reg.topics_for_page("Chat").is_empty(),
            "GuiPage::Chat should derive to the \"/chat\" entry of the shared pages map"
        );
    }

    /// Every alias in `native_pages` must point at a route that exists AND carries at
    /// least one real topic. A typo here is invisible at runtime (you just get no
    /// prose), which is exactly the kind of silent miss this repo keeps getting bitten
    /// by, so it is asserted instead of trusted.
    #[test]
    fn every_native_page_alias_points_at_real_topics() {
        let reg = shipped();
        for (page, route) in &reg.native_pages {
            let ids = reg
                .pages
                .get(route)
                .unwrap_or_else(|| panic!("native_pages[{page}] -> {route}, which is not a key in `pages`"));
            assert!(
                ids.iter().any(|id| reg.topics.contains_key(id)),
                "native_pages[{page}] -> {route} lists no topic that actually exists"
            );
        }
    }
}
