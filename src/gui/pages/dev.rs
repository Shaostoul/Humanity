//! Dev page (v0.777) - operator-facing developer tools, the Dev tab's Dev section.
//! Permanent dev infrastructure (operator: "assume perpetual development; never
//! trim dev/debug tooling"), the home for inspection and instrumentation.
//!
//! What it holds: the Music card (the danger knob and what the music is doing,
//! pages/dev_music.rs), the Effects row card (every effect on a stand along the first
//! street, gui/effects_row.rs), the Simulation card (a week of the homestead with no
//! window or GPU, pages/dev_sim.rs), the AI watch card (an AI session looks at this
//! game while it builds, engine/mcp/mod.rs), the Characters card (the skeleton
//! overlay, feet on the world) and the Image card (what temporal anti-aliasing sees).
//!
//! THE CHEATS MOVED OUT (2026-12-11, docs/design/cheats.md). The creature and
//! person spawner, Travel (teleport, land on a surface, the F6 bookmarks), fly
//! mode and the walk-up creature editor (G) were this page's until the Cheats
//! page came (the operator: "That way we can trim some of the stuff from dev
//! that's mostly just cheats."): they are pages/cheats.rs now. What stays here
//! looks inside the game without changing what it allows, so it needs the Dev
//! play mode (`Capability::DevTools`) and not the cheats switch.

use egui::RichText;
use humanity_core::i18n::t;

use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets;

/// The Characters card (2026-11-09, docs/design/character-animation.md section 9's Animation tools):
/// Show skeletons draws every drawn body's joints and bones on top of everything, so a skeleton
/// reshaped by the body sliders can be seen sitting inside its body (engine::animation; a rig turns
/// it on with the `skeletons` showcase verb).
fn draw_characters_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t;
    use crate::gui::widgets::with_hint;
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("dev.characters")).size(theme.font_size_body).strong().color(theme.text_primary()));
        with_hint(ui, "dev.show_skeletons_hint", |ui| widgets::toggle(ui, theme, t("dev.show_skeletons"), &mut state.player.characters.show_skeletons));
        // Feet on the world (2026-11-09, rung 2a): off draws every body as its clips make it, the
        // A/B the rigs measure the feet against (showcase `feet`).
        with_hint(ui, "dev.feet_on_world_hint", |ui| widgets::toggle(ui, theme, t("dev.feet_on_world"), &mut state.player.characters.feet_on_world));
    });
}

/// The AI watch card (2026-12-12, engine/mcp/mod.rs, docs/ai/mcp.md): let an AI session look at
/// this game while it builds by editing the data files (the operator: "hang out in offline
/// singleplayer and watch you build the homestead around me"). Off at every start and never saved;
/// on serves look-only tools on this computer alone, the picture the world without the interface.
fn draw_watch_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use crate::gui::widgets::with_hint;
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("dev.watch")).size(theme.font_size_body).strong().color(theme.text_primary()));
        ui.label(RichText::new(t("dev.watch_desc")).size(theme.font_size_small).color(theme.text_muted()));
        with_hint(ui, "dev.watch_toggle_hint", |ui| widgets::toggle(ui, theme, t("dev.watch_toggle"), &mut state.world_people.ai_watch));
        // What the switch last did, in words the engine wrote (engine/mcp/mod.rs).
        if let Some(line) = &state.world_people.ai_watch_status {
            ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_muted()));
        }
    });
}

/// Where the ship stands (2026-12-23, docs/design/ship-lamps.md rung 1): by a star, or at a stop between two, with no sun,
/// planet or moon and the lamps under the roof's bars making the day. Until the ship can jump this card is the way
/// to see a stop. The world's save remembers it.
fn draw_ship_stands_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use crate::gui::widgets::view_toggle::{show_choices, Choice, Picture};
    use humanity_ship::ship_lamps::Stands;
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("dev.stands")).size(theme.font_size_body).strong().color(theme.text_primary()));
        ui.label(RichText::new(t("dev.stands_desc")).size(theme.font_size_small).color(theme.text_muted()));
        let choices = [
            Choice { word: t("dev.stands_by_a_star"), hint: "dev.stands_by_a_star_hint", picture: Picture::None },
            Choice { word: t("dev.stands_between_the_stars"), hint: "dev.stands_between_the_stars_hint", picture: Picture::None },
        ];
        let mut chosen = Stands::ALL.iter().position(|s| *s == state.world.ship_stands).unwrap_or(0);
        if show_choices(ui, theme, "dev_ship_stands", &choices, &mut chosen) {
            state.world.ship_stands_ask = Some(Stands::ALL[chosen]);
        }
    });
}

/// The Image card (2026-11-13, renderer/taa.rs, docs/design/renderer-roadmap.md section 3.9): what
/// temporal anti-aliasing sees, drawn in place of the picture: the motion target, how much of each
/// pixel is history, and the responsive mask. Inspection tooling, permanent (the forever-dev rule).
fn draw_image_card(ui: &mut egui::Ui, theme: &Theme) {
    use humanity_core::i18n::t;
    use crate::gui::widgets::Hint;
    use crate::renderer::taa;
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("dev.image")).size(theme.font_size_body).strong().color(theme.text_primary()));
        ui.horizontal_wrapped(|ui| {
            let now = taa::dev_view();
            for (v, key) in [(0, "dev.taa_view.picture"), (1, "dev.taa_view.motion"), (2, "dev.taa_view.history"), (3, "dev.taa_view.responsive")] {
                if ui.selectable_label(now == v, RichText::new(t(key)).size(theme.font_size_small)).hint("dev.taa_view_hint").clicked() {
                    taa::set_dev_view(v);
                }
            }
        });
        ui.label(RichText::new(t("dev.taa_view_note")).size(theme.font_size_small).color(theme.text_muted()));
    });
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0))
        .show(root, |ui| {
            ui.label(RichText::new(t("dev.title")).size(theme.font_size_title).color(theme.text_primary()));
            ui.label(RichText::new(t("dev.intro")).size(theme.font_size_small).color(theme.text_muted()));
            ui.add_space(theme.spacing_sm);

            // Play-mode gate (task #50): the whole page is Dev-mode tooling. Normal and Creative
            // players get an honest pointer, not a half-working page. (The cheats switch is the
            // Cheats page's: these tools look inside the game and change nothing it allows.)
            if !state.prefs.settings.play_mode.allows(crate::config::Capability::DevTools) {
                widgets::card(ui, theme, |ui| {
                    ui.label(RichText::new(t("dev.need_dev_mode")).size(theme.font_size_body).strong().color(theme.text_primary()));
                    ui.label(RichText::new(t("dev.need_dev_mode_detail")).size(theme.font_size_small).color(theme.text_muted()));
                });
                return;
            }

            // A finger's flick keeps the page going (widgets/fling.rs).
            let reduce = state.prefs.settings.reduce_motion;
            widgets::fling::vertical(ui, "dev_page", reduce, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                // ── Music (2026-11-06): the danger knob and what the music is doing ──
                crate::gui::pages::dev_music::draw_card(ui, theme, state);
                ui.add_space(theme.spacing_sm);
                // ── The effects row (2026-12-22): every effect on a stand along the first street ──
                crate::gui::effects_row::draw_card(ui, theme, state);
                ui.add_space(theme.spacing_sm);
                // ── Where the ship stands (2026-12-23): by a star or between two ──
                draw_ship_stands_card(ui, theme, state);
                ui.add_space(theme.spacing_sm);
                // ── A sky full of made-up ships (2026-12-26), off as shipped ──
                crate::gui::pages::dev_test_fleet::draw_card(ui, theme, state);
                ui.add_space(theme.spacing_sm);
                // ── Films of the ship (2026-12-26): its camera flights, to play and to film ──
                crate::gui::flights::draw_card(ui, theme, state);
                ui.add_space(theme.spacing_sm);
                // ── Simulation (2026-11-15): a week of the homestead with no window or GPU ──
                crate::gui::pages::dev_sim::draw_card(ui, theme, state);
                ui.add_space(theme.spacing_sm);
                // ── AI watch (2026-12-12): an AI session looks at this game while it builds ──
                draw_watch_card(ui, theme, state);
                ui.add_space(theme.spacing_sm);
                // ── Characters (2026-11-09): the skeleton overlay ──
                draw_characters_card(ui, theme, state);
                draw_image_card(ui, theme);
            });
        }));
}
