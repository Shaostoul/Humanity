//! The Cheats page (2026-12-11, docs/design/cheats.md): every cheat in one place.
//!
//! The operator, on the top menu's new order: "Let's add a dedicated cheats button between dev and
//! settings. That way we can trim some of the stuff from dev that's mostly just cheats. Like
//! teleportation, immortality, no clipping, spawning items, whatever."
//!
//! WHAT IT HOLDS. The cheats switch (`Theme::cheats_enabled`, its one control: it was Settings >
//! Animations > Developer cheats until this page came) and the play mode the cheats need, with a
//! button to where the mode is chosen (Settings > Gameplay); then the cheats, moved here from the
//! Dev page and the pages they were scattered over: fly mode (no gravity, through walls), Travel
//! (teleport to any body of the solar system, land on its surface, Return home, the F6 location
//! bookmarks), Stock up (every material, the garden's seeds, grow every crop, every skill to
//! Master) and the creature and person spawner. The G walk-up creature editor, a cheat drawn in
//! the world, is drawn from here too (`draw_creature_editor`).
//!
//! THE GATE. A cheat works while the play mode grants it (`Capability::Cheats`: the Dev mode) AND
//! the switch is on (`GuiState::cheats_active`). While it does not, every control stays in its
//! place, greyed, opening to say why (`widgets::unavailable`): never hidden silently.
//!
//! The page only sets requests on `GuiState` (`pending_cheat_spawn`, `pending_cheat_teleport`,
//! `cheat_fly_mode`, ...); the engine applies them on the next frame, since the page has no handle
//! on the world. Every rule the engine kept before the cheats moved stays: teleporting while joined
//! to a shared world steps you out of it first (engine/frame_bridges.rs), and the page says so.
//!
//! The switch saves itself: the page asks for the theme file to be written at the frame's end
//! (`GuiState.prefs.pending_theme_save`, engine/frame_tail.rs), never from inside the page, so a test
//! that clicks it never writes the data folder.

use egui::{RichText, ScrollArea};
use humanity_core::i18n::{t, tf};

use crate::config::{Capability, PlayMode};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Hint};
use crate::gui::GuiState;

/// A play mode's name, in words.
pub fn mode_words(mode: PlayMode) -> &'static str {
    match mode {
        PlayMode::Normal => t("play_mode.normal"),
        PlayMode::Creative => t("play_mode.creative"),
        PlayMode::Dev => t("play_mode.dev"),
    }
}

/// Why the cheats cannot be used right now, in words, or `None` when they can: the play mode
/// first (the real blocker on a game not in Dev), then the switch. The same two facts as
/// `GuiState::cheats_active`, which every cheat in the engine asks.
pub fn unavailable_reason(state: &GuiState, theme: &Theme) -> Option<String> {
    if !state.prefs.settings.play_mode.allows(Capability::Cheats) {
        return Some(tf("cheats.need_dev_mode", &[("mode", &mode_words(state.prefs.settings.play_mode))]));
    }
    if !theme.cheats_enabled {
        return Some(t("cheats.switched_off").to_string());
    }
    None
}

pub fn draw(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
    // The switch is edited on a copy and written back after the panel, so the panel can read the
    // theme for its looks while the switch changes.
    let mut on = theme.cheats_enabled;
    {
        let theme: &Theme = theme;
        ctx.root_ui(|root| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.spacing_md))
                .show(root, |ui| {
                    // A finger's flick keeps the page going (widgets/fling.rs).
                    let reduce = state.prefs.settings.reduce_motion;
                    widgets::single_column::scroll(ui, theme, "cheats_page", reduce, |ui| {
                        ui.label(RichText::new(t("cheats.title")).size(theme.font_size_title).color(theme.text_primary()));
                        ui.label(RichText::new(t("cheats.intro")).size(theme.font_size_small).color(theme.text_muted()));
                        ui.add_space(theme.spacing_sm);
                        draw_switch_card(ui, theme, &mut on);
                        ui.add_space(theme.spacing_sm);
                        draw_mode_card(ui, theme, state);
                        // Why the cheats below cannot be used, read once for the whole page.
                        let why = unavailable_reason(state, theme);
                        let why = why.as_deref();
                        ui.add_space(theme.spacing_sm);
                        draw_fly_card(ui, theme, state, why);
                        ui.add_space(theme.spacing_sm);
                        draw_travel_card(ui, theme, state, why);
                        ui.add_space(theme.spacing_sm);
                        draw_stock_card(ui, theme, state, why);
                        ui.add_space(theme.spacing_sm);
                        draw_spawn_card(ui, theme, state, why);
                        draw_species_card(ui, theme, state, why);
                        ui.add_space(theme.spacing_sm);
                        draw_attack_card(ui, theme, state, why);
                    });
                });
        });
    }
    if on != theme.cheats_enabled {
        theme.cheats_enabled = on;
        state.prefs.pending_theme_save = true;
        ctx.request_repaint();
    }
}

/// One cheat's button: the button while the cheats can be used, else the same words greyed, opening
/// to say why (never hidden). `id` keeps its open state apart from the page's other greyed
/// controls. True on a press.
fn cheat_button(ui: &mut egui::Ui, theme: &Theme, why: Option<&str>, id: &str, label: &str, hint_key: &'static str) -> bool {
    match why {
        Some(why) => {
            widgets::unavailable::show(ui, theme, id, label, why, theme.font_size_body, widgets::unavailable::Look::Button);
            false
        }
        None => widgets::Button::secondary(label).hint(hint_key).show(ui, theme),
    }
}

/// A card's heading.
fn heading(ui: &mut egui::Ui, theme: &Theme, key: &'static str) {
    ui.label(RichText::new(t(key)).size(theme.font_size_body).strong().color(theme.text_primary()));
}

/// A line of small words under a control.
fn note(ui: &mut egui::Ui, theme: &Theme, words: &str) {
    ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
}

/// The cheats switch, and whether the cheats are on now.
fn draw_switch_card(ui: &mut egui::Ui, theme: &Theme, on: &mut bool) {
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, "cheats.switch_heading");
        with_hint(ui, "cheats.switch_hint", |ui| {
            widgets::toggle(ui, theme, t("cheats.switch"), on)
        });
    });
}

/// The play mode this game plays in, what the cheats need of it, and the way to change it.
fn draw_mode_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, "cheats.mode_heading");
        let mode = state.prefs.settings.play_mode;
        ui.label(RichText::new(tf("cheats.mode_now", &[("mode", &mode_words(mode))])).size(theme.font_size_body).color(theme.text_secondary()));
        note(ui, theme, t("cheats.mode_explained"));
        if widgets::Button::secondary(t("cheats.change_mode")).hint("cheats.change_mode_hint").show(ui, theme) {
            state.go_to(crate::gui::history::Place::settings(crate::gui::SettingsCategory::Gameplay), crate::gui::How::From);
        }
        match unavailable_reason(state, theme) {
            Some(why) => ui.label(RichText::new(why).size(theme.font_size_small).color(theme.warning())),
            None => ui.label(RichText::new(t("cheats.ready")).size(theme.font_size_small).color(theme.success())),
        };
    });
}

/// Fly mode (no gravity, through walls: the operator's "no clipping") and its speed. F9 does the
/// same from inside the world (the `fly_mode` binding, data/keybinds.toml). Above x1k the SHIP
/// flies (ship_world_pos, f64), so crossing an AU takes seconds without wrecking f32 precision.
fn draw_fly_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, why: Option<&str>) {
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, "cheats.fly_heading");
        if let Some(why) = why {
            widgets::unavailable::show(ui, theme, "cheats_fly", t("cheats.fly"), why, theme.font_size_body, widgets::unavailable::Look::Button);
            return;
        }
        with_hint(ui, "cheats.fly_hint", |ui| {
            widgets::toggle(ui, theme, t("cheats.fly"), &mut state.world_dev.cheat_fly_mode)
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("cheats.fly_speed")).color(theme.text_secondary()));
            with_hint(ui, "cheats.fly_speed_hint", |ui| {
                widgets::slider(ui, theme,
                    egui::Slider::new(&mut state.world_dev.cheat_fly_speed_mult, 1.0..=1.0e9)
                        .logarithmic(true)
                        .custom_formatter(|v, _| humanity_core::dev_travel::format_multiplier(v as f32)),
                )
            });
            if widgets::touch::small_button(ui, t("cheats.fly_speed_reset")).hint("cheats.fly_speed_reset_hint").clicked() {
                state.world_dev.cheat_fly_speed_mult = 1.0;
            }
        });
        note(ui, theme, t("cheats.fly_speed_note"));
    });
}

/// Whether a solar body has a sphere drawn in the sky: the Sun, every direct sun-orbiter and our
/// Moon (the celestial pass's filter), so the list and the sky never drift.
fn drawn_in_sky(b: &humanity_core::cosmos::SolBody) -> bool {
    b.body_type == "star" || b.parent.as_deref() == Some("sun") || b.id == "moon"
}

/// Travel (v0.791.x, moved from the Dev page 2026-12-11): teleport to any body drawn in the sky,
/// land on a surface, Return home, and the F6 location bookmarks. Pressing a body sets
/// pending_cheat_teleport; the engine moves ship_world_pos to a sunlit vantage ~4 radii out next
/// frame and aims the camera.
///
/// THE SHARED WORLD (v0.801). Teleporting while joined would fight the co-presence position sync
/// and its anti-teleport check, so the engine steps you OUT of the shared world first (the relay
/// tells the others you left; no frozen ghost stays) and Return home steps you back in; outside
/// the Dev mode it refuses outright. Both rules are the engine's (engine/frame_bridges.rs) and are
/// said here in words.
fn draw_travel_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, why: Option<&str>) {
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, "cheats.travel_heading");
        note(ui, theme, t("cheats.travel_intro"));
        note(ui, theme, t("cheats.shared_world_rule"));
        if let Some(why) = why {
            widgets::unavailable::show(ui, theme, "cheats_travel", t("cheats.travel_unavailable"), why, theme.font_size_body, widgets::unavailable::Look::Button);
            return;
        }
        if state.world_people.copresence_active {
            ui.label(RichText::new(t("cheats.shared_world")).size(theme.font_size_small).color(theme.warning()));
        }
        ui.add_space(theme.spacing_xs);

        // Teleport targets: home first, then the bodies the sky draws.
        ui.label(RichText::new(t("cheats.teleport_heading")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.horizontal_wrapped(|ui| {
            let home = ui.add_enabled(state.world_dev.cheat_travel_away, egui::Button::new(t("cheats.return_home")));
            if home.hint("cheats.return_home_hint").clicked() {
                state.acting.pending_cheat_teleport = Some("home".to_string());
            }
            for b in humanity_core::cosmos::sol_bodies() {
                if !drawn_in_sky(b) {
                    continue;
                }
                if ui.button(&b.shown).hint("cheats.teleport_hint").clicked() {
                    state.acting.pending_cheat_teleport = Some(b.id.clone());
                }
            }
        });

        // Land on surface (2026-07-12): the buttons above arrive in ORBIT, where the planet turns
        // beneath you; these drop you to low altitude in surface mode ("down" at the planet's
        // centre, a level horizon, gravity settling you to standing height, the ground held still).
        // The bodies with a surface: every one drawn in the sky but the Sun.
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("cheats.land_heading")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.horizontal_wrapped(|ui| {
            for b in humanity_core::cosmos::sol_bodies() {
                if !drawn_in_sky(b) || b.body_type == "star" {
                    continue;
                }
                if ui.button(&b.shown).hint("cheats.land_hint").clicked() {
                    state.acting.pending_cheat_surface = Some(b.id.clone());
                }
            }
        });
        if state.world_dev.cheat_travel_away {
            ui.label(RichText::new(t("cheats.away")).size(theme.font_size_small).color(theme.text_secondary()));
        }

        // Location bookmarks (v0.913, the operator: "can we add a teleport location selector for the
        // spots I've added with the F6 key?"). F6 saves the exact pose; this list restores it,
        // grouped by category; the category box tags FUTURE F6 saves.
        ui.add_space(theme.spacing_sm);
        ui.separator();
        ui.label(RichText::new(t("cheats.bookmarks_heading")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.horizontal(|ui| {
            note(ui, theme, t("cheats.bookmark_category"));
            ui.add(
                egui::TextEdit::singleline(&mut state.tools.bookmark_new_category)
                    .hint_text(t("cheats.bookmark_category_placeholder"))
                    .desired_width(160.0),
            )
            .hint("cheats.bookmark_category_hint");
            if ui.button(t("cheats.bookmarks_reload")).hint("cheats.bookmarks_reload_hint").clicked() {
                state.tools.location_bookmarks_dirty = true;
            }
        });
        if state.tools.location_bookmarks.is_empty() {
            note(ui, theme, t("cheats.bookmarks_none"));
            return;
        }
        // Stable category order: first seen wins.
        let mut cats: Vec<String> = Vec::new();
        for (_, c, _) in &state.tools.location_bookmarks {
            if !cats.contains(c) {
                cats.push(c.clone());
            }
        }
        let mut go: Option<String> = None;
        let mut del: Option<String> = None;
        let mut recat: Option<(String, String)> = None;
        for cat in cats {
            ui.label(RichText::new(&cat).size(theme.font_size_small).color(theme.accent()));
            ui.horizontal_wrapped(|ui| {
                for (id, c, body) in &state.tools.location_bookmarks {
                    if *c != cat {
                        continue;
                    }
                    if ui.button(tf("cheats.bookmark_name", &[("id", id), ("body", body)])).hint("cheats.bookmark_go_hint").clicked() {
                        go = Some(id.clone());
                    }
                    if widgets::touch::small_button(ui, t("cheats.bookmark_delete")).hint("cheats.bookmark_delete_hint").clicked() {
                        del = Some(id.clone());
                    }
                    if widgets::touch::small_button(ui, t("cheats.bookmark_move")).hint("cheats.bookmark_move_hint").clicked() {
                        let typed = state.tools.bookmark_new_category.trim();
                        let target = if typed.is_empty() { t("cheats.bookmark_uncategorized").to_string() } else { typed.to_string() };
                        recat = Some((id.clone(), target));
                    }
                }
            });
        }
        if let Some(id) = go {
            state.acting.pending_bookmark_teleport = Some(id);
        }
        if let Some(id) = del {
            state.acting.pending_bookmark_delete = Some(id);
        }
        if let Some(rc) = recat {
            state.acting.pending_bookmark_recat = Some(rc);
        }
    });
}

/// Where the Stock up card keeps the words saying what it last asked for, until the page closes.
fn said_id() -> egui::Id {
    egui::Id::unique("cheats_stock_said")
}

/// The seed item ids of the starter set: one seed of each variety the towers plant, and each bed,
/// tray or field's default crop (v0.738), so survival-mode planting can be tried at once.
fn starter_seeds(state: &GuiState) -> Vec<String> {
    let mut seeds: Vec<String> = Vec::new();
    let crops = state.build.tower_configs.iter().flat_map(|t| t.plantings.iter().map(|p| p.plant.clone()))
        .chain(state.homes.grow_media.iter().filter_map(|m| m.default_crop.clone()));
    for crop in crops {
        let sid = format!("seed_{crop}_0");
        if !seeds.contains(&sid) {
            seeds.push(sid);
        }
    }
    seeds
}

/// Stock up (moved here 2026-12-11 from Crafting, the Inventory's Garden and Profile's skills, where
/// they stood as "Dev:" buttons): every material a recipe needs, the garden's seeds, every crop
/// grown at once, every skill at Master. Each is greyed with its own reason where it has nothing to
/// work on yet (no towers or beds, nothing planted).
fn draw_stock_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, why: Option<&str>) {
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, "cheats.stock_heading");
        note(ui, theme, t("cheats.stock_intro"));
        let mut said: Option<&'static str> = None;
        if cheat_button(ui, theme, why, "cheats_stock_materials", t("cheats.stock_materials"), "cheats.stock_materials_hint") {
            state.world_dev.cheat_stock_materials = true;
            said = Some("cheats.stocking_materials");
        }
        let seeds = starter_seeds(state);
        let seeds_why = why.or(seeds.is_empty().then(|| t("cheats.stock_seeds_none")));
        if cheat_button(ui, theme, seeds_why, "cheats_stock_seeds", t("cheats.stock_seeds"), "cheats.stock_seeds_hint") {
            state.acting.pending_stock_seeds = Some(seeds);
            said = Some("cheats.stocking_seeds");
        }
        let grow_why = why.or(state.homes.crops.is_empty().then(|| t("cheats.grow_all_none")));
        if cheat_button(ui, theme, grow_why, "cheats_grow_all", t("cheats.grow_all"), "cheats.grow_all_hint") {
            state.world_dev.cheat_grow_crops = true;
            said = Some("cheats.growing");
        }
        if cheat_button(ui, theme, why, "cheats_max_skills", t("cheats.max_skills"), "cheats.max_skills_hint") {
            state.acting.pending_cheat_max_skills = true;
            said = Some("cheats.mastering");
        }
        if let Some(key) = said {
            ui.data_mut(|d| d.insert_temp(said_id(), key));
        }
        if let Some(key) = ui.data(|d| d.get_temp::<&'static str>(said_id())) {
            ui.label(RichText::new(t(key)).size(theme.font_size_small).color(theme.success()));
        }
    });
}

/// One spawnable species for the list: a row of the creature registry.
#[derive(Debug, Clone, Default)]
pub struct GuiSpecies {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub hostility: String,
}

/// The spawnable species, sorted by name: the creature registry's own rows, the ones the spawn
/// itself reads, so the list and the spawn never drift. The list is `GuiState.world_people.creature_species`,
/// set from this by every load and reload of the registries (engine/registry_reload.rs `mirror`),
/// so a species a live edit adds is listed the moment it can be spawned. (Until 2026-12-12 the page
/// read creatures.csv itself, once a run, so such a species was spawnable but never listed.)
pub(crate) fn species_of(reg: &humanity_systems::livestock::CreatureRegistry) -> Vec<GuiSpecies> {
    let mut rows: Vec<GuiSpecies> = reg
        .defs
        .values()
        .map(|d| GuiSpecies { id: d.id.clone(), name: d.name.clone(), kind: d.kind.clone(), hostility: d.hostility.clone() })
        .collect();
    rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    rows
}

/// An attack on the ship, started now and stepped through (alien invasions rung 2, 2026-12-22): the
/// same attack that comes by itself.
fn draw_attack_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, why: Option<&str>) {
    use humanity_systems::attacks::Ask;
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, "cheats.attack_heading");
        note(ui, theme, t("cheats.attack_intro"));
        let off = state.prefs.settings.level("attacks") == "off";
        let on = state.world.attack.is_some() || state.world.out_of_use.iter().any(|o| o.theirs);
        note(ui, theme, t(if on { "cheats.attack_on" } else if off { "cheats.attack_off" } else { "cheats.attack_none" }));
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            if cheat_button(ui, theme, why, "cheats_attack_start", t("cheats.attack_start"), "cheats.attack_start_hint") {
                state.acting.pending_attack_ask = Some(Ask::Start);
            }
            if cheat_button(ui, theme, why, "cheats_attack_next", t("cheats.attack_next"), "cheats.attack_next_hint") {
                state.acting.pending_attack_ask = Some(Ask::Next);
            }
            if cheat_button(ui, theme, why, "cheats_attack_stop", t("cheats.attack_stop"), "cheats.attack_stop_hint") {
                state.acting.pending_attack_ask = Some(Ask::Stop);
            }
        });
    });
}

/// The creature and person spawner (v0.777, moved from the Dev page 2026-12-11): any species of
/// data/creatures.csv in front of you, despawn all, the count. Spawning sets pending_cheat_spawn;
/// the engine does the ECS spawn at the player's position next frame.
fn draw_spawn_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, why: Option<&str>) {
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, "cheats.spawn_heading");
        note(ui, theme, t("cheats.spawn_intro"));
        ui.label(RichText::new(t("cheats.spawn_editor_note")).size(theme.font_size_small).color(theme.text_secondary()));
        if let Some(why) = why {
            widgets::unavailable::show(ui, theme, "cheats_spawn", t("cheats.spawn_unavailable"), why, theme.font_size_body, widgets::unavailable::Look::Button);
            widgets::unavailable::show(ui, theme, "cheats_despawn", t("cheats.despawn_all"), why, theme.font_size_body, widgets::unavailable::Look::Button);
            return;
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tf("cheats.creature_count", &[("n", &state.world_dev.cheat_creature_count.to_string())]))
                    .size(theme.font_size_body)
                    .strong()
                    .color(theme.text_primary()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(t("cheats.despawn_all")).hint("cheats.despawn_all_hint").clicked() {
                    state.acting.pending_cheat_despawn = true;
                }
            });
        });
        ui.add_space(theme.spacing_xs);
        with_hint(ui, "cheats.spawn_attacker_hint", |ui| {
            widgets::toggle(ui, theme, t("cheats.spawn_attacker"), &mut state.world_dev.cheat_spawn_attacker)
        });
        ui.add_space(theme.spacing_xs);
        with_hint(ui, "cheats.search_hint", |ui| {
            widgets::search_bar(ui, theme, &mut state.world_dev.cheat_spawn_filter, t("cheats.search_placeholder"))
        });
        ui.add_space(theme.spacing_xs);

        let all = &state.world_people.creature_species;
        if all.is_empty() {
            ui.label(RichText::new(t("cheats.no_species")).size(theme.font_size_small).color(theme.warning()));
            return;
        }
        let filter = state.world_dev.cheat_spawn_filter.to_lowercase();
        let mut spawn: Option<String> = None;
        // The list scrolls inside the card, so the page's own scroll still reaches what is under it.
        let reduce = state.prefs.settings.reduce_motion;
        widgets::fling::vertical(ui, "cheats_species", reduce, ScrollArea::vertical().max_height(400.0).auto_shrink([false, true]), |ui| {
            let mut shown = 0usize;
            for s in all.iter() {
                if !filter.is_empty()
                    && !s.name.to_lowercase().contains(&filter)
                    && !s.id.to_lowercase().contains(&filter)
                    && !s.kind.to_lowercase().contains(&filter)
                {
                    continue;
                }
                shown += 1;
                ui.horizontal(|ui| {
                    if ui.button(t("cheats.spawn")).hint("cheats.spawn_hint").clicked() {
                        spawn = Some(s.id.clone());
                    }
                    ui.label(RichText::new(&s.name).strong().color(theme.text_primary()));
                    let meta = if s.hostility.is_empty() {
                        s.kind.clone()
                    } else {
                        tf("cheats.species_meta", &[("kind", &s.kind), ("hostility", &s.hostility)])
                    };
                    if !meta.is_empty() {
                        note(ui, theme, &meta);
                    }
                });
            }
            if shown == 0 {
                note(ui, theme, t("cheats.no_match"));
            }
        });
        if let Some(id) = spawn {
            state.acting.pending_cheat_spawn = Some(crate::gui::areas::acting::SpawnAsk { species: id, attacker: state.world_dev.cheat_spawn_attacker, ahead_m: 2.0 });
        }
    });
}

/// A species made from parts (data/species/, alien invasions rung 6a): another one drawn, or the one whose code is
/// typed, all there is to know of it, and one of them put in front of you. Its parts are the engine's, which reads the
/// code and hands back the sheet next frame (engine/species_card.rs).
fn draw_species_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, why: Option<&str>) {
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, "cheats.species.heading");
        note(ui, theme, t("cheats.species.intro"));
        let page = &mut state.world_dev;
        ui.horizontal_wrapped(|ui| {
            if ui.button(t("cheats.species.another")).hint("cheats.species.another_hint").clicked() {
                page.cheat_species_draw = true;
            }
            ui.add(egui::TextEdit::singleline(&mut page.cheat_species).desired_width(220.0).char_limit(60).hint_text(t("cheats.species.code_example")))
                .hint("cheats.species.code_hint");
        });
        let sheet = match &page.cheat_species_sheet {
            _ if page.cheat_species.trim().is_empty() => return,
            Some((named, sheet)) if *named == page.cheat_species => sheet.as_ref(),
            _ => return,
        };
        let Some(s) = sheet else {
            ui.label(RichText::new(t("cheats.species.nobody")).size(theme.font_size_small).color(theme.warning()));
            return;
        };
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(s.name(None)).size(theme.font_size_body).strong().color(theme.text_primary()));
        let numbers = [
            ("kg", format!("{:.1}", s.mass_kg)),
            ("health", format!("{:.0}", s.health)),
            ("speed", format!("{:.1}", s.speed_mps)),
            ("blow", format!("{:.0}", s.strikes.blow)),
            ("every", format!("{:.1}", s.strikes.every_s)),
        ];
        let numbers: Vec<(&str, &dyn std::fmt::Display)> = numbers.iter().map(|(k, v)| (*k, v as &dyn std::fmt::Display)).collect();
        note(ui, theme, &tf("cheats.species.numbers", &numbers));
        for had in &s.parts {
            let line = if had.says.is_empty() { had.name.clone() } else { tf("cheats.species.part", &[("part", &had.name), ("says", &had.says)]).to_string() };
            ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary()));
        }
        ui.label(RichText::new(t("cheats.species.answers")).size(theme.font_size_small).strong().color(theme.text_primary()));
        for a in s.answers() {
            ui.label(RichText::new(&a.says).size(theme.font_size_small).color(theme.text_secondary()));
        }
        let call = s.call();
        if let Some(why) = why {
            widgets::unavailable::show(ui, theme, "cheats_species_spawn", t("cheats.species.spawn"), why, theme.font_size_body, widgets::unavailable::Look::Button);
        } else if ui.button(t("cheats.species.spawn")).hint("cheats.species.spawn_hint").clicked() {
            state.acting.pending_cheat_spawn = Some(crate::gui::areas::acting::SpawnAsk { species: call, attacker: state.world_dev.cheat_spawn_attacker, ahead_m: 2.0 });
        }
    });
}

/// Walk-up creature editor (v0.778, moved with the spawner 2026-12-11): a cursor-free panel
/// (bottom-right, so it clears the bottom-left chat feed) for the creature you're facing. Opened by
/// pressing G while looking at a creature with the cheats on (engine/frame_keys.rs). It edits
/// GuiState buffers that the engine snapshots on open and writes back to the entity live each
/// frame; Despawn removes it; Close or Esc returns to gameplay. Answers the operator's "I can't walk
/// up to them in FPS mode ... to edit them".
pub fn draw_creature_editor(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if state.world_dev.cheat_edit_target.is_none() {
        return;
    }
    let mut close = false;
    let mut despawn = false;
    let hmax = state.world_dev.cheat_edit_health_max.max(1.0);

    // In the world, a panel stands where a page's floats do (layer 40, gui/layers.rs).
    crate::gui::layers::area(ctx, egui::Id::unique("cheat_creature_editor"), crate::gui::layers::Layer::PageFloat)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-12.0, -12.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_width(300.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("cheats.editor.title")).strong().color(theme.accent()));
                    if !state.world_dev.cheat_edit_species.is_empty() {
                        note(ui, theme, &state.world_dev.cheat_edit_species);
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("cheats.editor.name")).color(theme.text_secondary()));
                    ui.text_edit_singleline(&mut state.world_dev.cheat_edit_name).hint("cheats.editor.name_hint");
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("cheats.editor.health")).color(theme.text_secondary()));
                    with_hint(ui, "cheats.editor.health_hint", |ui| {
                        widgets::slider(ui, theme, egui::Slider::new(&mut state.world_dev.cheat_edit_health, 0.0..=hmax))
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("cheats.editor.health_max")).color(theme.text_secondary()));
                    ui.add(egui::DragValue::new(&mut state.world_dev.cheat_edit_health_max).speed(1.0)).hint("cheats.editor.health_max_hint");
                });
                ui.checkbox(&mut state.world_dev.cheat_edit_hostile, t("cheats.editor.hostile")).hint("cheats.editor.hostile_hint");
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("cheats.editor.size")).color(theme.text_secondary()));
                    with_hint(ui, "cheats.editor.size_hint", |ui| {
                        widgets::slider(ui, theme, egui::Slider::new(&mut state.world_dev.cheat_edit_scale, 0.1..=3.0))
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("cheats.editor.tint")).color(theme.text_secondary()));
                    ui.color_edit_button_rgb(&mut state.world_dev.cheat_edit_tint).hint("cheats.editor.tint_hint");
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(t("cheats.editor.despawn")).hint("cheats.editor.despawn_hint").clicked() {
                        despawn = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(t("cheats.editor.close")).hint("cheats.editor.close_hint").clicked() {
                            close = true;
                        }
                    });
                });
            });
        });

    // Despawn KEEPS cheat_edit_target so the engine can resolve and remove the entity next frame;
    // the consumer clears it. Close just returns to gameplay.
    if despawn {
        state.acting.pending_cheat_edit_despawn = true;
    }
    if close {
        state.world_dev.cheat_edit_target = None;
    }
}

#[cfg(test)]
#[path = "cheats_click_tests.rs"]
mod click_tests;
