//! In-game HUD: health bar, hotbar, crosshair, compass, FPS, weather, day/night.

use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, CornerRadius, Vec2};
use crate::gui::layers;
use glam::{Mat4, Vec3};
use humanity_core::i18n::{list_and, t, tf, tn};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::updater::UpdateState;

/// The planet card over a targeted hologram pin (painted, takes no click; 2026-11-15).
#[path = "hud_planet_card.rs"]
pub mod planet_card;
/// Which machines' cards and names show, none over another (2026-12-22).
#[path = "hud_labels.rs"]
mod labels;
/// The rings and words of what you track and what guides you (Maps increment 4, 2026-12-22).
#[path = "hud_markers.rs"]
pub mod markers;
/// The card at the top while the ship is under attack (alien invasions rung 2, 2026-12-22).
#[path = "hud_attack.rs"]
pub mod attack;
/// The crosshair, the bars, the cards and the words' edge, by the theme (the Theme page, 2026-12-23).
#[path = "hud_look.rs"]
pub(crate) mod look;
/// A thing in reach that was put down, and the ring while one is (2026-12-23).
#[path = "hud_giving.rs"]
pub(crate) mod giving;
/// The mark at the screen's edge towards where a hit came from (2026-12-23).
#[path = "hud_hit.rs"]
pub mod hit;

/// The hotbar's slots, points, and where their top edge stands: markers keep over it (hud_markers.rs).
const HOTBAR_SLOT: f32 = 44.0;
const HOTBAR_GAP: f32 = 4.0;
/// How wide one of `n` slots is in a window `width` points wide: its full size, or less where the row
/// would reach past the window's edges (BUG-NEW-22: nine slots were cut at both ends of a phone's width).
fn hotbar_slot(width: f32, n: usize) -> f32 {
    let n = n.max(1) as f32;
    HOTBAR_SLOT.min((width - 16.0 - HOTBAR_GAP * (n - 1.0)) / n).max(1.0)
}
pub(crate) fn hotbar_top(screen: Rect) -> f32 {
    screen.bottom() - HOTBAR_SLOT - 16.0
}

/// What the death screen says under the cause (2026-10-04, the Death setting, the operator's
/// decision; engine/death_pack.rs). Simplified: nothing was lost, the words it always said.
/// Realistic: what stayed behind in the pack, where it lies (and, when the player fell where
/// no one can stand, why it lies somewhere else and how far from where they fell), that what
/// they wear and have equipped stays on them, the key that takes it back and how long it
/// stays. None (no note worked out yet) reads as nothing lost. `key` is the Interact key as
/// the player has it bound.
pub(crate) fn death_screen_lines(
    note: Option<&humanity_systems::death_pack::DeathNote>,
    rules: &humanity_systems::death_pack::DeathRules,
    key: &str,
) -> Vec<String> {
    use humanity_systems::death_pack::{DeathNote, Landing};
    match note {
        None | Some(DeathNote::NothingLost) => vec![t("hud.death_nothing_lost").to_string()],
        Some(DeathNote::NothingCarried) => {
            vec![t("hud.death_nothing_carried").to_string(), t("hud.death_body_remembers").to_string()]
        }
        Some(DeathNote::Left { items, place_words, landing }) => {
            let at = match landing {
                Landing::WhereYouFell => tf("hud.death_pack_fell", &[("place", place_words)]),
                Landing::FromAir { drop_m } => tf("hud.death_pack_air", &[("distance", &markers::marker_distance(*drop_m)), ("place", place_words)]),
                Landing::FromOpenSpace { dist_m } => tf("hud.death_pack_space", &[("distance", &markers::marker_distance(*dist_m)), ("place", place_words)]),
                Landing::FromDeepWater { dist_m } => tf("hud.death_pack_water", &[("distance", &markers::marker_distance(*dist_m)), ("place", place_words)]),
                Landing::FromNoGround { dist_m } => tf("hud.death_pack_no_ground", &[("distance", &markers::marker_distance(*dist_m)), ("place", place_words)]),
            };
            // Rounded up, as `death_pack::minutes_words` is, so "gone in 0 minutes" is never said.
            let minutes = rules.keep_minutes_of_play.max(0.0).ceil().max(1.0) as i64;
            vec![
                tf("hud.death_left", &[("items", &tn("inventory.items_count", i64::from(*items), &[]))]),
                at,
                tf("hud.death_take_back", &[("key", &key), ("time", &tn("settings.time.real_minutes", minutes, &[]))]),
            ]
        }
    }
}

/// Death screen (v0.745, loop-map rung 1): a full-screen dim + the cause of
/// death + a Respawn button, drawn at ctx level OVER every page while
/// `player_death_cause` is Some. Respawn is handled by lib.rs (teleport to the
/// spawn room, reset vitals, remove Dead) via `pending_respawn`. Under the
/// cause, what the death cost in the Death mode chosen (`death_screen_lines`).
///
/// THE LORE AND WHERE TO WAKE (2026-11-21, docs/design/game-setting-and-intro.md 2.2 and 5.6,
/// rung 2): the words follow the game's story ("Your body died. You did not.", asleep on the
/// lifeline), and under them the places this player may wake (`GuiState.homes.wake`, filled by
/// engine/wake.rs), their usual place first; a press wakes them there. With no respawner theirs
/// to use, one button wakes them at their front door, as before. Words by key, each button with
/// its hint.
pub fn draw_death_screen(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::{fill, t_marked};
    // Never a gap (docs/design/game-setting-and-intro.md 2.1): the picture dims as at the edge of sleep
    // (data/effects/asleep.ron) and the shade comes over it in the same time; neither puts it out.
    let dims = ctx.animate_bool_with_time(egui::Id::unique("death_dims"), state.world.player_death_cause.is_some(), 1.6);
    let Some(cause) = state.world.player_death_cause.clone() else { return };
    let key = humanity_core::input::bindings::pretty_key_name(state.prefs.keybinds.pair(humanity_core::input::bindings::GameAction::Interact).0);
    let lines = death_screen_lines(state.world.death_pack.note.as_ref(), &state.world.death_pack.rules, &key);
    // A popup asking for a decision (gui/layers.rs): its shade dims the world so the moment reads
    // instantly, and Back and Escape leave it alone; only Respawn ends it.
    let shade = layers::shade(ctx, egui::Id::unique("death_card"), layers::Close::Decide, Color32::from_black_alpha((90.0 * dims) as u8));
    // Centered card with the cause + the one action, seated on the shade.
    let card = layers::area(ctx, egui::Id::unique("death_card"), layers::Layer::PopupWindow)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            egui::Frame::window(&ctx.global_style())
                .fill(theme.bg_card())
                .inner_margin(egui::Margin::same(24))
                .show(ui, |ui| {
                    ui.set_min_width(320.0);
                    // Realistic's lines are sentences: wrap them to a readable card.
                    ui.set_max_width(520.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(t("hud.death_title"))
                                .size(theme.font_size_heading * 1.4)
                                .strong()
                                .color(theme.danger()),
                        );
                        ui.add_space(theme.spacing_sm);
                        ui.label(
                            RichText::new(fill(t("hud.death_cause"), &[("cause", &humanity_systems::death_pack::cause_words(&cause))]))
                                .size(theme.font_size_body)
                                .color(theme.text_primary()),
                        );
                        ui.add_space(theme.spacing_xs);
                        crate::gui::widgets::glossary_words(ui, theme, t_marked("hud.death_asleep"), theme.font_size_small, theme.text_secondary());
                        for line in &lines {
                            ui.add_space(theme.spacing_xs);
                            ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_muted()));
                        }
                        ui.add_space(theme.spacing_md);
                        if state.homes.wake.places.is_empty() {
                            if crate::gui::widgets::Button::primary(t("hud.wake_up")).hint("hud.wake_up_hint").show(ui, theme) {
                                state.acting.pending_respawn = true;
                            }
                        } else {
                            ui.label(RichText::new(t("hud.wake_where")).size(theme.font_size_body).strong().color(theme.text_primary()));
                            ui.add_space(theme.spacing_xs);
                            let mut pressed = None;
                            for (i, w) in state.homes.wake.places.iter().enumerate() {
                                let label = fill(t("hud.wake_at"), &[("place", &w.name)]);
                                let button = if i == 0 {
                                    crate::gui::widgets::Button::primary(&label).hint("hud.wake_at_hint")
                                } else {
                                    crate::gui::widgets::Button::secondary(&label).hint("hud.wake_at_hint")
                                };
                                if button.show(ui, theme) {
                                    pressed = Some(w.place.clone());
                                }
                                if w.usual {
                                    ui.label(RichText::new(t("hud.wake_usual")).size(theme.font_size_small).color(theme.text_muted()));
                                }
                                ui.add_space(theme.spacing_xs);
                            }
                            ui.label(RichText::new(fill(t("hud.wake_change"), &[("key", &key)])).size(theme.font_size_small).color(theme.text_muted()));
                            if let Some(place) = pressed {
                                state.homes.wake.asked = Some(place);
                                state.acting.pending_respawn = true;
                            }
                        }
                        ui.add_space(theme.spacing_xs);
                    });
                });
        });
    layers::seat(ctx, &shade, card.response.layer_id);
}

pub fn draw(
    ctx: &egui::Context,
    theme: &Theme,
    state: &GuiState,
    camera_yaw: f32,
    view_proj: Mat4,
    cam_pos: Vec3,
) {
    let screen = ctx.content_rect();

    // In the world the HUD stands where a page's floats do (layer 40, gui/layers.rs).
    layers::area(ctx, egui::Id::unique("hud_layer"), layers::Layer::PageFloat)
        .fixed_pos([0.0, 0.0])
        // Non-interactable so this full-screen HUD layer never sits in front of an in-world
        // side panel and eats its clicks (the recurring "panel shows but won't click" bug).
        // The HUD is paint-only; it needs no input. (v0.461)
        .interactable(false)
        .show(ctx, |ui| {
            // NO `ui.allocate_rect(screen, Sense::hover())` here (BUG-076, 2026-09-18).
            // That line used to give the Area a full-screen widget rect "so it has a
            // size". egui's hit test does not care that the Area is non-interactable
            // or that the rect only senses hover: it walks widget rects top-down and
            // STOPS at the first one that covers the search area (hit_test.rs, the
            // `included_layers` loop), so every widget in a Background-order panel
            // underneath was dropped and could never be clicked. The F10 Cloud dev
            // SIDEBAR (a SidePanel, Background order, 2026-09-05) sat under this layer
            // and took no input at all; the construction editor's panels had hit the
            // same wall in v0.461, which is why lib.rs skips the HUD in build mode.
            // The HUD needs no rect: every element below paints at absolute screen
            // coordinates through the painter, whose clip rect is the whole screen
            // regardless of the Area's own (now empty) size. Pinned by
            // `cloud_dev::tests::a_sidebar_checkbox_click_flips_its_flag_under_the_hud`.
            let painter = ui.painter();

            // ── Health bar (top-left) ──
            let under = look::health(painter, theme, Pos2::new(16.0, 16.0), state.world.player_health, state.world.player_health_max, screen.width());

            // ── Survival needs + active quest (top-left, 2026-09-25) ──
            // The playable assessment's Tier A item 2: five things can kill
            // the player and the HUD showed one of them. Which rows show is
            // decided by `vital_rows` (pure, tested); drawing stacks them
            // under the health bar, then the quest, then the co-presence block.
            // How movement works now, when it is worth a line: under the compass, below.
            let moves = movement_line(
                state.world_dev.cheat_fly_mode,
                state.world_dev.cheat_hover,
                state.world_dev.cheat_fly_speed_mult,
                state.world.surface_altitude_m.is_some(),
                state.world_dev.cheat_travel_away,
            );
            let compass_y = compass_top(screen.width());
            let compass_ends = compass_y + if moves.is_some() { 36.0 } else if state.world.compass.marks().is_empty() { 0.0 } else { 20.0 };
            let mut y = words_top(screen.width(), under + 6.0, compass_ends);
            for row in vital_rows(&state.world.vitals, state.prefs.settings.hud_vitals) {
                y = draw_vital_row(painter, theme, y, &row);
            }
            // Overloaded (BUG-136): what is wrong and what it does, so a slow
            // walk or a jump that never leaves the floor is never a mystery.
            if let Some(line) = state.world.carry.hud_line() {
                text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, &line, 11.0, theme.warning());
                y += 15.0;
            }
            // Learning beside a teacher (skills rung 2): said while their help applies.
            for line in &state.player.practice.beside {
                text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, line, 11.0, theme.success());
                y += 15.0;
            }
            if let Some(q) = hud_quest(&state.player.quests) {
                y += 4.0;
                text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, &truncate_chars(&q.name, 48), 12.0, theme.accent());
                y += 15.0;
                let step = quest_line(&q.step_desc, q.step_index, q.step_total);
                text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, &truncate_chars(&step, QUEST_LINE_CHARS), 11.0, theme.text_secondary());
                y += 16.0;
            }

            // ── Shared-world co-presence (top-left, v0.774) ──
            // Only shown once we've joined the relay's shared game world (in-world
            // + connected). Makes the mission-critical co-presence legible: you can
            // see you're in the VPS shared session and watch when someone else
            // joins. The roster comes from GuiState, mirrored from the ECS each
            // frame by the multiplayer block in lib.rs.
            if let Some((whose, key)) = state.homes.look.hud_lines(&crate::gui::home_look::keys(state)) {
                // In a copy of a home (gui/home_look.rs): whose, and the way back.
                text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, &whose, 12.0, theme.accent());
                text_shadowed(painter, Pos2::new(16.0, y + 16.0), Align2::LEFT_TOP, &key, 11.0, theme.text_secondary());
            } else if state.world_people.copresence_active {
                // One shared URL-to-display-name formatter (v0.779): the launcher
                // row and chat sidebar use server_display_name; a third inline
                // trim chain here would drift on the next URL-shape change.
                let header = if state.servers.server_url.is_empty() {
                    t("hud.shared_world").to_string()
                } else {
                    let host = crate::gui::pages::chat::server_display_name(&state.servers.server_url);
                    tf("hud.shared_world_at", &[("server", &host)])
                };
                text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, &header, 12.0, theme.accent());
                let (named, more) = &state.world_people.copresence_here;
                let (roster, col) = if named.len() + more == 0 {
                    (t("hud.others_none").to_string(), theme.text_muted())
                } else {
                    (who_is_here(named, *more), theme.success())
                };
                text_shadowed(painter, Pos2::new(16.0, y + 16.0), Align2::LEFT_TOP, &roster, 11.0, col);
            } else if let Some((title, lines)) = state.world_people.line.hud_lines() {
                // Waiting for a place in it (gui/world_line.rs): where, how long, and that this is their own world.
                text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, title, 12.0, theme.accent());
                for (i, line) in lines.iter().flat_map(|l| humanity_core::text::wrap(l, 64)).enumerate() {
                    text_shadowed(painter, Pos2::new(16.0, y + 16.0 + 14.0 * i as f32), Align2::LEFT_TOP, &line, 11.0, theme.text_secondary());
                }
            } else if let Some(note) = &state.world_people.copresence_refused_note {
                // Not joining this server's shared world, and why, for as long as that holds
                // (ship homes 1b, the third review: the only word of it was a 12 s notice).
                text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, t("hud.not_in_shared_world"), 12.0, theme.warning());
                for (i, line) in humanity_core::text::wrap(note, 64).iter().enumerate() {
                    text_shadowed(painter, Pos2::new(16.0, y + 16.0 + 14.0 * i as f32), Align2::LEFT_TOP, line, 11.0, theme.text_secondary());
                }
            }

            // ── FPS counter (top-right) ──
            text_shadowed(
                painter,
                Pos2::new(screen.right() - 16.0, 16.0),
                Align2::RIGHT_TOP,
                &format!("{:.0} FPS", state.world_dev.fps),
                12.0,
                theme.text_muted(),
            );

            // ── Play-mode tag (task #50, left of the FPS corner) ──
            // Screenshot honesty: any non-Normal mode is labeled, ALWAYS --
            // including (especially) in a shared world, where other players'
            // screenshots must be able to tell a creative build from survival
            // play. In a shared world the Dev mode no longer edits the ship's
            // structure or builds outside its own plot (config::ship_editing_for,
            // ship homes increment 5) and its travel steps out of the world; the
            // free materials and local dev tools it keeps there are what this
            // tag owns up to.
            // And in a server's world where others can hurt you, that is always said too (2026-12-23).
            let mode = match state.prefs.settings.play_mode {
                crate::config::PlayMode::Normal => None,
                crate::config::PlayMode::Dev => Some(t("hud.mode_dev")),
                _ => Some(t("hud.mode_creative")),
            };
            let combat = state.prefs.settings.server_rules.as_ref().is_some_and(|r| r.harm() == humanity_systems::harm::Harm::Combat);
            let tags: Vec<&str> = combat.then(|| t("hud.mode_combat")).into_iter().chain(mode).collect();
            if !tags.is_empty() {
                let tag = tags.join("  ");
                text_shadowed(
                    painter,
                    // Sits just left of the FPS text ("999 FPS" at size 12 is
                    // ~50 px wide, right-aligned at right-16).
                    Pos2::new(screen.right() - 74.0, 16.0),
                    Align2::RIGHT_TOP,
                    &tag,
                    12.0,
                    theme.warning(),
                );
            }

            // ── Day/Night + Time indicator (below FPS) ──
            if let Some(ref gt) = state.world.game_time {
                // The clock a player READS is local solar time at their
                // site (sun-clock fix, 2026-08-18): the raw game hour is
                // lon-0 time and at Silverdale printed "20:04" beside a
                // noon sun. Off-planet falls back to the global hour.
                let wall = gt.local_hour.unwrap_or(gt.hour);
                let time_str = tf(
                    "hud.clock",
                    &[
                        ("date", &humanity_core::civil_date::day_words(gt.day)),
                        ("time", &format!("{:02}:{:02}", wall as u32, ((wall.fract()) * 60.0) as u32)),
                        ("season", &season_word(&gt.season)),
                    ],
                );
                let day_color = if gt.is_daytime { theme.warning() } else { theme.info() };
                let clock_pos = Pos2::new(screen.right() - 16.0, 32.0);
                if gt.is_daytime {
                    text_shadowed(painter, clock_pos, Align2::RIGHT_TOP, &format!("☀ {time_str}"), 11.0, day_color);
                } else {
                    // The moon is painted, left of the text: its glyph
                    // (U+263E) is in none of the UI fonts and drew as a box
                    // (2026-09-28).
                    text_shadowed(painter, clock_pos, Align2::RIGHT_TOP, &time_str, 11.0, day_color);
                    let text_w = painter.layout_no_wrap(time_str.clone(), FontId::proportional(11.0), day_color).size().x;
                    let icon = Rect::from_min_size(Pos2::new(clock_pos.x - text_w - 14.0, clock_pos.y + 1.0), egui::vec2(11.0, 11.0));
                    crate::gui::widgets::icons::paint_moon(painter, icon, day_color);
                }
            }

            // ── Weather indicator (below time) ──
            if let Some(ref w) = state.world.weather {
                // The air the player stands in (2026-09-27): `weather_line`.
                text_shadowed(
                    painter,
                    Pos2::new(screen.right() - 16.0, 46.0),
                    Align2::RIGHT_TOP,
                    &hud_weather_text(&state.world.vitals, w),
                    11.0,
                    theme.text_secondary(),
                );
                // Hazard proximity warning (v0.1038): a Vortex event's
                // core within 3x its hazard radius. Danger-colored line
                // right under the weather readout.
                if !w.warning.is_empty() {
                    text_shadowed(
                        painter,
                        Pos2::new(screen.right() - 16.0, 60.0),
                        Align2::RIGHT_TOP,
                        &w.warning,
                        12.0,
                        theme.danger(),
                    );
                }
            }

            // ── Power balance (live home electrical sim, below weather) ──
            // Generation climbs at noon, falls to zero at night; net flips green->red.
            // A guest has no home aboard to read (2026-12-27).
            if (state.world.power_generation > 0.0 || state.world.power_consumption > 0.0) && !state.home_put_away() {
                // On the ship's reactor (Station-supplied) a deficit is covered, not a fault.
                let ship = state.world.power_ship;
                let col = if state.world.power_balance >= 0.0 || ship.fed { theme.success() } else { theme.danger() };
                let (made, used, net) = (
                    format!("{:.0}", state.world.power_generation),
                    format!("{:.0}", state.world.power_consumption),
                    format!("{:+.0}", state.world.power_balance),
                );
                let line = if ship.fed {
                    tf("hud.power_reactor", &[("made", &made), ("used", &used), ("net", &net), ("reactor", &format!("{:.0}", ship.drawn_w))])
                } else {
                    tf("hud.power", &[("made", &made), ("used", &used), ("net", &net)])
                };
                text_shadowed(
                    painter,
                    Pos2::new(screen.right() - 16.0, 60.0),
                    Align2::RIGHT_TOP,
                    &line,
                    11.0,
                    col,
                );
                // Battery line (v0.473): live state of charge + hours of autonomy, drawn under
                // the power line so the day/night swing reads as a draining/refilling number.
                if state.world.power_battery_capacity_wh > 0.0 {
                    let soc = (state.world.power_battery_wh / state.world.power_battery_capacity_wh * 100.0)
                        .clamp(0.0, 100.0);
                    let bcol = if soc > 20.0 { theme.text_secondary() } else { theme.danger() };
                    text_shadowed(
                        painter,
                        Pos2::new(screen.right() - 16.0, 75.0),
                        Align2::RIGHT_TOP,
                        &tf(
                            "hud.battery",
                            &[
                                ("percent", &format!("{soc:.0}")),
                                ("kwh", &format!("{:.1}", state.world.power_battery_wh / 1000.0)),
                                ("hours", &format!("{:.1}", state.world.power_autonomy_hours)),
                            ],
                        ),
                        11.0,
                        bcol,
                    );
                }
            }

            // ── Surface flight/walk readout (v0.867): altitude above the DRAWN
            // ground + current speed gear, shown only while a planet surface is
            // engaged. Direct answer to the documented "no altitude / ground-
            // distance reference" gap (PRIORITIES surface-lock follow-ups) - the
            // operator could not judge height or scale while landing.
            if let Some(alt) = state.world.surface_altitude_m {
                let alt_text = if alt >= 1000.0 {
                    format!("{:.1} km", alt / 1000.0)
                } else {
                    format!("{:.0} m", alt)
                };
                text_shadowed(
                    painter,
                    Pos2::new(screen.right() - 16.0, 90.0),
                    Align2::RIGHT_TOP,
                    &tf("hud.altitude", &[("height", &alt_text), ("gear", &format!("{:.0}", state.world.surface_speed_mult))]),
                    11.0,
                    theme.accent(),
                );
            }

            // The crosshair dot is drawn once, by lib.rs (hud::crosshair_visible),
            // which also turns it blue over a targeted planet. A second white one
            // here stacked over it (2026-10-21).
            let center = screen.center();

            // ── Compass (top-center; its height: `compass_top`, above) ──
            let compass_width = 200.0;
            // North on a planet's ground; aboard, where north names nothing on the
            // floor, the bow and the stern (station::Compass).
            for (nth, (angle, label)) in state.world.compass.marks().iter().enumerate() {
                let diff = normalize_angle(*angle - camera_yaw);
                if diff.abs() < std::f32::consts::FRAC_PI_2 {
                    let x = center.x + diff / std::f32::consts::FRAC_PI_2 * (compass_width / 2.0);
                    let color = if nth == 0 { theme.danger() } else { theme.text_secondary() };
                    text_shadowed(painter, Pos2::new(x, compass_y), Align2::CENTER_TOP, t(label), 14.0, color);
                }
            }

            // ── Movement-mode indicator (v0.791.x, under the compass;
            // extended v0.1109) ── Gravity behaves DIFFERENTLY between the
            // surface modes, so the mode is never a guess: on a planet the
            // line always reads WALK or FLY, with what F9 does spelled out.
            // Off-planet it keeps its original job of explaining why movement
            // is odd - shown whenever fly mode is on or the speed gear is
            // above 1x. The text is decided by `movement_line` (pure, tested;
            // BUG-149: it read only the F9 hover bit, so the fly mode Land and
            // Travel leave behind read WALK).
            if let Some((label, warn)) = moves {
                // Plain walking is the NORMAL state, so it reads as secondary
                // text; anything that changes how the player moves keeps the
                // warning colour it has always had.
                let mode_color = if warn { theme.warning() } else { theme.text_secondary() };
                text_shadowed(
                    painter,
                    Pos2::new(center.x, compass_y + 20.0),
                    Align2::CENTER_TOP,
                    &label,
                    12.0,
                    mode_color,
                );
            }

            // ── A notice while playing (notifications rung 2, part 2): its banner, under the
            // compass, for a few seconds (widgets/notice_banner.rs) ──
            // Never while broadcasting (Studio's Go Live sends what the window paints): a banner
            // that was already up when the broadcast began stops at once.
            if let Some(b) = state.updates.notify.banner.as_ref().filter(|_| !state.world_dev.studio.is_live) {
                crate::gui::widgets::notice_banner::paint(painter, theme, screen, b, b.opacity());
            }
            // An attack on the ship: what is known of it, while it lasts.
            let banner = state.updates.notify.banner.is_some();
            let attack_card = state.world.attack.as_ref().map(|a| attack::paint(painter, theme, screen, a, banner));
            // Where a hit came from, near the edge of the screen, clear of the cards up there.
            let cards_end = attack_card.map(|c| c.bottom()).or(banner.then_some(screen.top() + attack::UNDER_A_BANNER));
            hit::paint(painter, theme, screen, cards_end, &state.world.hit_marks);
            // Stood outside a home that is shut to you: why, in big words (gui/home_shut.rs).
            crate::gui::home_shut::paint(painter, theme, screen, state, std::time::Instant::now());
            // A built piece in hand with its ghost standing: E BUILDS it
            // (engine/build_place.rs runs ahead of the whole E chain), so no
            // other "[E] ..." prompt may show (review of the shelter commit:
            // the machine, door and talk prompts kept promising what E would
            // not do). The placing hint below says what E does instead.
            let e_builds = state.build.build_placing.as_ref().is_some_and(|p| p.ghost.is_some());
            // And what can be done at its door or for the hurt, under the crosshair. E goes to that before
            // whatever else is in reach (engine/frame_keys.rs), a vehicle apart, so it alone says so.
            let job = state.world.attack_job.as_ref().filter(|_| !e_builds);
            if let Some(job) = job {
                attack::paint_job(painter, theme, screen, job);
            }
            let e_taken = e_builds || job.is_some();

            // ── Machine labels (world-space, distance LOD + sightline occlusion) ──
            // A dot, then its name, then its card as you come closer (Settings > Graphics, `LabelReach`).
            // A label hides when a wall stands between the camera and the machine
            // (v0.975 sightline test against gui_state.sight_blockers: solid piers and
            // closed doors block; doorways and window glass pass; each only across its
            // own heights, and a solid floor blocks while a glass one does not, so a
            // storey's cards never show through the floor: `ship::sight`). Hold Tab to reveal
            // markers through walls and from further away. v0.429 room filter retired: its
            // containment box was the whole house, so every card bled through the
            // interior partitions (homestead increment 1 field note).
            let reach = state.prefs.settings.label_reach.now(state.chat.reveal_held);
            // (The room purpose card is drawn in the bottom-left stack, standing on the chat feed:
            // below, after the feed, BUG-236.)

            // (The OpenStreetMap credit is not drawn here: the HUD switches off in the
            // construction editor and the showroom, and a licence notice must not. It has its
            // own layer, gui/map_credit.rs, since whole-Earth maps rung 1, 2026-11-09.)

            // The build editor's cut-away (engine/editor_storeys.rs `editor_cut_of`): a machine it
            // leaves out is not drawn, so its label is not either (increment 7 follow-ups,
            // 2026-10-21), by the same rule and at the same point, the machine's foot.
            let cut = crate::gui::pages::construction::storeys::editor_cut_of(state);
            // While you are guided, the guide's ring and words win: a card or a name that would touch
            // them stands elsewhere or is left out, its dot kept (BUG-661). So is one that would touch the
            // attack's card, and none covers another (hud_labels.rs).
            let guide = markers::guide_rect(painter, state, view_proj, screen);
            let mut in_view: Vec<(usize, Pos2, f32)> = Vec::new();
            // The eye in ship metres, where the labels and what stands before them are.
            let eye = state.world.home_frame.to_home(cam_pos);
            for (i, label) in state.build.machine_labels.iter().enumerate() {
                if cut.is_some_and(|c| c.hides(Vec3::new(label.pos.x, label.foot_y, label.pos.z))) {
                    continue;
                }
                // Measured in the ship's metres, where the label and the eye are, and drawn below where the scene
                // pass draws it: a label projected at the raw local position floats where the home USED to be
                // (v0.911).
                let cam_dist = (label.pos - eye).length();
                if cam_dist > reach.dot_m {
                    continue; // beyond the coarsest level of detail
                }
                // Sightline occlusion (v0.975): a wall or closed door between the
                // camera and the machine hides the label, at the height the line
                // crosses it, and so does a solid floor (in 3-D since the review of
                // ship homes increment 7, `ship::sight`). Tab still reveals all.
                if !state.chat.reveal_held && state.world.sight_blockers.blocked(eye, label.pos) {
                    continue;
                }
                let Some(sp) = world_to_screen(state.world.home_frame.to_render(label.pos), view_proj, screen) else { continue };
                in_view.push((i, sp, cam_dist));
            }
            // The machine looked at chooses its place first, then the nearest.
            let target = state.homes.targeted_machine;
            in_view.sort_by(|a, b| (target != Some(a.0)).cmp(&(target != Some(b.0))).then(a.2.total_cmp(&b.2)));
            let name_at = |sp: Pos2| sp + Vec2::new(8.0, 0.0);
            let asks: Vec<labels::Ask> = in_view
                .iter()
                .map(|&(i, sp, cam_dist)| {
                    let label = &state.build.machine_labels[i];
                    let card = cam_dist <= reach.card_m && card_at_walk_up(label, target == Some(i));
                    labels::Ask {
                        card: if card { machine_card_rects(painter, sp, label).to_vec() } else { Vec::new() },
                        name: (cam_dist <= reach.name_m).then(|| markers::text_rect(painter, name_at(sp), Align2::LEFT_CENTER, &label.name, 12.0)),
                    }
                })
                .collect();
            for (&(i, sp, _), shown) in in_view.iter().zip(labels::place(&asks, guide.into_iter().chain(attack_card))) {
                let label = &state.build.machine_labels[i];
                let is_target = target == Some(i);
                // Marker dot; the machine you are looking at gets an accent ring.
                painter.circle_filled(sp, 1.7, crate::gui::theme::translucent(egui::Color32::WHITE, 220));
                painter.circle_stroke(
                    sp,
                    if is_target { 5.0 } else { 3.0 },
                    egui::Stroke::new(
                        if is_target { 1.5 } else { 1.0_f32 },
                        if is_target { theme.accent() } else { Color32::from_black_alpha(150) },
                    ),
                );
                match shown {
                    labels::Shown::Card(card) => draw_machine_card(painter, theme, sp, card, label),
                    labels::Shown::Name => text_shadowed(painter, name_at(sp), Align2::LEFT_CENTER, &label.name, 12.0, Color32::WHITE),
                    labels::Shown::Dot => {}
                }
            }
            // ── Crew NPC nameplates (v0.667): name + live chore over each crew member ──
            // Same world_to_screen + text_shadowed path as machine labels. The name shows
            // within CREW_NAME_DIST; the activity line joins within CREW_ACTIVITY_DIST so
            // the HUD stays quiet at range. Sightline occlusion (v0.975) applies here too:
            // unlike the retired v0.429 ROOM filter (which would have blinked the plate at
            // every doorway), the segment test keeps a plate visible straight through an
            // open door or a window, and only hides it behind solid wall - matching the
            // amber figure itself, which walls also hide. No dot LOD on purpose.
            // What you track and what guides you: their rings and words (hud_markers.rs).
            markers::draw(painter, theme, state, view_proj, cam_pos, screen);
            for label in &state.world.crew_labels {
                let cam_dist = (label.pos - cam_pos).length();
                let Some((name, activity)) = crew_label_lines(&label.name, &crate::gui::talk::crew_said(&label.activity), cam_dist) else {
                    continue;
                };
                if !state.chat.reveal_held && state.world.sight_blockers.blocked(eye, state.world.home_frame.to_home(label.pos)) {
                    continue;
                }
                let Some(sp) = world_to_screen(label.pos, view_proj, screen) else { continue };
                // Name above the anchor, activity below it: the pair stays centered on the
                // head no matter how long the chore text is.
                text_shadowed(painter, sp, Align2::CENTER_BOTTOM, &name, 12.0, Color32::WHITE);
                if let Some(act) = activity {
                    // Accent while actively working at the chore site; muted while walking
                    // to it, so the state reads at a glance.
                    let col = if label.working { theme.accent() } else { theme.text_secondary() };
                    text_shadowed(painter, sp + Vec2::new(0.0, 2.0), Align2::CENTER_TOP, &act, 10.0, col);
                }
            }
            // Crew NPC talk prompt (v0.797): looking at a crew member within
            // talk range shows "[E] Talk to X". Owns the +22 crosshair slot
            // while set -- the machine/door prompts below yield to it, which
            // matches the E chain in lib.rs (a faced person outranks the
            // machine behind them).
            if !state.world_people.npc_prompt.is_empty() && !e_taken {
                text_shadowed(
                    painter,
                    Pos2::new(center.x, center.y + 22.0),
                    Align2::CENTER_TOP,
                    &state.world_people.npc_prompt,
                    13.0,
                    theme.accent(),
                );
            }
            // Walk-up interaction prompt at the crosshair (v0.431): looking at a machine
            // within reach shows [E] open/close, or what E does at a machine that is
            // used (the home's bed: "[E] sleep in the Bed", first-hour audit F5).
            if state.world_people.npc_prompt.is_empty() && !e_taken {
                if let Some(i) = state.homes.targeted_machine {
                    if let Some(label) = state.build.machine_labels.get(i) {
                        text_shadowed(
                            painter,
                            Pos2::new(center.x, center.y + 22.0),
                            Align2::CENTER_TOP,
                            &label.prompt(state.build.selected_machine == Some(i)),
                            13.0,
                            theme.accent(),
                        );
                    }
                }
            }
            // A seat in somebody else's open home (engine/shown_home.rs).
            if !state.homes.seat_prompt.is_empty() && state.world_people.npc_prompt.is_empty() && !e_taken {
                text_shadowed(painter, Pos2::new(center.x, center.y + 22.0), Align2::CENTER_TOP, &state.homes.seat_prompt, 13.0, theme.accent());
            }
            // A built piece in hand (2026-09-27, engine/build_place.rs): what
            // it is, how it is turned, and its keys. Placing owns E, so the
            // bed / chest prompt below is empty meanwhile.
            if let Some(hint) = state.build.build_placing.as_ref().map(|p| &p.hint).filter(|h| !h.is_empty()) {
                text_shadowed(painter, Pos2::new(center.x, center.y + 22.0), Align2::CENTER_TOP, hint, 13.0, theme.accent());
            }
            // Built bed / chest prompt (2026-09-27, engine/built_uses.rs): set
            // only when nothing the E chain tries first is targeted.
            if !state.build.structure_prompt.is_empty() && state.world_people.npc_prompt.is_empty() && job.is_none() {
                text_shadowed(
                    painter,
                    Pos2::new(center.x, center.y + 22.0),
                    Align2::CENTER_TOP,
                    &state.build.structure_prompt,
                    13.0,
                    theme.accent(),
                );
            }
            // A pack left where the player fell (2026-10-04, the Death setting's Realistic mode,
            // engine/death_pack.rs): "[E] Take back your pack (14 items)". Set only when nothing
            // the E chain tries first is targeted, so it never shares the slot.
            if !state.world.death_pack.prompt.is_empty() && !e_taken {
                text_shadowed(
                    painter,
                    Pos2::new(center.x, center.y + 22.0),
                    Align2::CENTER_TOP,
                    &state.world.death_pack.prompt,
                    13.0,
                    theme.accent(),
                );
            }
            // Something that was put down, and the ring while one is (engine/giving.rs, 2026-12-23).
            giving::paint(painter, theme, screen, &state.world.giving, e_taken);
            // The town square's floor map: the plot looked at, and the ring while the key is held (gui/floor_map.rs).
            if !state.homes.floor_map.words.is_empty() && !e_taken {
                crate::gui::floor_map::draw(painter, theme, center, &state.homes.floor_map, ctx.input(|i| i.time), state.prefs.settings.reduce_motion);
            }
            // A stand of the effects row (engine/effects_row.rs), after everything the E chain tries first.
            if !state.world_dev.effects_row.prompt.is_empty() && !e_builds {
                text_shadowed(painter, Pos2::new(center.x, center.y + 22.0), Align2::CENTER_TOP, &state.world_dev.effects_row.prompt, 13.0, theme.accent());
            }
            // The gate of a home that is not open to you (engine/home_door.rs), after everything the E chain tries first.
            if !state.homes.door.prompt.is_empty() && !e_builds {
                text_shadowed(painter, Pos2::new(center.x, center.y + 22.0), Align2::CENTER_TOP, &state.homes.door.prompt, 13.0, theme.accent());
            }
            // A room's door that stands open (engine/room_doors.rs).
            if !state.homes.door_to_shut_prompt.is_empty() && !e_builds {
                text_shadowed(painter, Pos2::new(center.x, center.y + 22.0), Align2::CENTER_TOP, &state.homes.door_to_shut_prompt, 13.0, theme.accent());
            }
            // Door control panel prompt at the crosshair (v0.567): looking at a panel within reach
            // shows [E] open/close (or "locked"). Precomputed in the walk-up block in lib.rs.
            if !state.homes.control_panel_prompt.is_empty() && state.world_people.npc_prompt.is_empty() && !e_taken {
                text_shadowed(
                    painter,
                    Pos2::new(center.x, center.y + 22.0),
                    Align2::CENTER_TOP,
                    &state.homes.control_panel_prompt,
                    13.0,
                    theme.accent(),
                );
            }
            // Vehicle prompt (Stage 3 take-over, v0.690): "[E] drive X" at the
            // crosshair, or "[E] exit vehicle" while driving.
            if !state.homes.vehicle_prompt.is_empty() && !e_builds {
                text_shadowed(
                    painter,
                    Pos2::new(center.x, center.y + 38.0),
                    Align2::CENTER_TOP,
                    &state.homes.vehicle_prompt,
                    13.0,
                    theme.accent(),
                );
            }
            // Livestock prompt (v0.751): "[E] collect Egg (Chicken)" when the
            // faced animal is ready, or the regrow countdown while it is not.
            if !state.world_people.livestock_prompt.is_empty() && !e_taken {
                let ready = state.world_people.livestock_prompt.starts_with("[E]");
                text_shadowed(
                    painter,
                    Pos2::new(center.x, center.y + 54.0),
                    Align2::CENTER_TOP,
                    &state.world_people.livestock_prompt,
                    13.0,
                    if ready { theme.accent() } else { theme.text_secondary() },
                );
                // How the animal is and what it needs (2026-10-12, animal_care).
                if !state.world_people.livestock_care.is_empty() {
                    text_shadowed(
                        painter,
                        Pos2::new(center.x, center.y + 70.0),
                        Align2::CENTER_TOP,
                        &state.world_people.livestock_care,
                        11.0,
                        theme.text_muted(),
                    );
                }
            }
            // Collect feedback ("+1 Egg from Chicken"); lib.rs fades it after 3 s.
            if !state.world_people.livestock_notice.is_empty() {
                text_shadowed(
                    painter,
                    Pos2::new(center.x, center.y + 88.0),
                    Align2::CENTER_TOP,
                    &state.world_people.livestock_notice,
                    13.0,
                    theme.text_primary(),
                );
            }
            // Pinned (E-opened) machine card: CENTERED on screen (upper third,
            // clear of the crosshair) — was pinned tiny at the top-left, which
            // the operator reported as invisible-in-practice (v0.730).
            if let Some(i) = state.build.selected_machine {
                if let Some(label) = state.build.machine_labels.get(i) {
                    let size = machine_card_size_in(painter, label);
                    let card = Rect::from_min_size(
                        Pos2::new(center.x - size.x * 0.5, screen.top() + screen.height() * 0.22),
                        size,
                    );
                    draw_machine_card_body(painter, theme, card, label, true);
                    text_shadowed(painter, Pos2::new(card.left() + 2.0, card.bottom() + 9.0), Align2::LEFT_CENTER, t("hud.card_close"), 10.0, theme.text_muted());
                }
            }

            // ── The ONE hotbar (v0.880) ── the first nine castable
            // abilities, bottom-center; 1-9 casts the matching slot (the
            // same order the abilities bridge sorts: castable first, by
            // name). The old second row (a display-only inventory-letter
            // strip below this) read as a duplicate set of number keys
            // (operator 2026-07-18: "we have two hotbars... only one set of
            // the 10 number keys") and is gone - carried items live on the
            // Avatar page; the HUD shows only the bar the keys drive.
            let start_y = hotbar_top(screen);
            // Where the slots begin, when any is drawn: the chat feed keeps clear of them, below.
            let mut hotbar_left: Option<f32> = None;
            {
                let castable: Vec<_> = state
                    .acting.abilities
                    .iter()
                    .filter(|a| a.castable_now)
                    .take(9)
                    .collect();
                if !castable.is_empty() {
                    // Full hotbar size at the bottom slot row (it IS the
                    // hotbar now, not a mini strip above one).
                    let a_gap = HOTBAR_GAP;
                    let a_size = hotbar_slot(screen.width(), castable.len());
                    let a_total = castable.len() as f32 * a_size
                        + (castable.len() - 1) as f32 * a_gap;
                    let ax0 = center.x - a_total / 2.0;
                    hotbar_left = Some(ax0);
                    let ay = start_y;
                    for (i, ab) in castable.iter().enumerate() {
                        let rect = Rect::from_min_size(
                            Pos2::new(ax0 + i as f32 * (a_size + a_gap), ay),
                            Vec2::splat(a_size),
                        );
                        let round = CornerRadius::same(theme.game.bar_round as u8);
                        painter.rect_filled(rect, round, Theme::c32(&theme.game.bar_ground));
                        painter.rect_stroke(rect, round, egui::Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Outside);
                        let ready = ab.cooldown_remaining <= 0.0;
                        // Cooldown sweep: a dark overlay that DRAINS downward
                        // as the ability recharges (full dark right after cast).
                        if !ready && ab.cooldown_s > 0.0 {
                            let frac = (ab.cooldown_remaining / ab.cooldown_s).clamp(0.0, 1.0);
                            let h = rect.height() * frac;
                            let overlay = Rect::from_min_max(
                                Pos2::new(rect.left(), rect.bottom() - h),
                                rect.right_bottom(),
                            );
                            painter.rect_filled(overlay, round, Color32::from_black_alpha(160));
                        }
                        // Two-word initials ("First Aid" -> FA); a name with no spaces in it (急救)
                        // gives its first two characters.
                        let initials: String = if ab.name.contains(humanity_core::text::unspaced) {
                            humanity_core::text::prefix(&ab.name, 2).to_string()
                        } else {
                            ab.name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect()
                        };
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            initials,
                            FontId::proportional(13.0),
                            if ready { theme.accent() } else { theme.text_muted() },
                        );
                        // The key that casts this slot.
                        painter.text(
                            rect.left_top() + Vec2::new(3.0, 1.0),
                            Align2::LEFT_TOP,
                            format!("{}", i + 1),
                            FontId::proportional(9.0),
                            theme.text_muted(),
                        );
                        if !ready {
                            painter.text(
                                rect.right_bottom() + Vec2::new(-3.0, -1.0),
                                Align2::RIGHT_BOTTOM,
                                format!("{:.0}", ab.cooldown_remaining.max(1.0)),
                                FontId::proportional(9.0),
                                theme.text_muted(),
                            );
                        }
                    }
                    // Cast feedback above the bar (lib.rs fades it after 4 s).
                    if !state.acting.ability_status.is_empty() {
                        text_shadowed(
                            painter,
                            Pos2::new(center.x, ay - 14.0),
                            Align2::CENTER_BOTTOM,
                            &state.acting.ability_status,
                            12.0,
                            theme.text_primary(),
                        );
                    }
                }
            }

            // ── In-game chat feed (bottom-left, v0.771; follows active channel v0.772) ──
            // the SAME relay channel you see on the Chat page and the website,
            // live while you play. The app auto-connects to your saved server
            // (united-humanity.us by default) whenever your identity seed is
            // unlocked, so this fills without opening the Chat page. Read-only
            // here; press Enter for the interactive panel to type + switch
            // channels. Suppressed while that panel is open (it shows instead).
            // Follows `chat_active_channel`, so switching channels there (or on
            // the Chat page) updates this header + messages. Paint-only.
            // `hud_chat_feed_visible` (increment 1c) is the user's off switch,
            // toggled from the in-world panel's Options tab (persisted).
            //
            // THE BOTTOM-LEFT STACK (BUG-236, 2026-11-03): the feed is laid out first, in the
            // corner, and its block (`chat_feed_rect`) is what the room card stands on, below.
            let mut feed_block: Option<Rect> = None;
            if !state.chat.chat_input_active && state.shell.hud_chat_feed_visible {
                // PRIVACY (v0.779): the always-on feed shows PUBLIC channels
                // only. A DM or group conversation left active on the Chat page
                // must never paint private text on the world overlay (visible
                // on stream, over the shoulder). Fall back to #global.
                let active_raw = state.chat.chat_active_channel.clone();
                let active = if active_raw.starts_with("dm:") || active_raw.starts_with("p2pgroup:") {
                    humanity_protocol::chat_access::MAIN_CHANNEL.to_string()
                } else {
                    active_raw
                };
                let label = crate::gui::pages::chat::channel_display_label(&active);
                let recent: Vec<&crate::gui::ChatMessage> = state
                    .chat.chat_messages
                    .iter()
                    .filter(|m| m.channel == active)
                    .rev()
                    .take(7)
                    .collect();
                let connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());
                // Status line: what the relay link is doing right now, so an
                // offline / locked-identity state is legible in-world instead
                // of a silently empty box.
                let status = if connected {
                    tf("hud.chat_connected", &[("channel", &label)])
                } else if !state.chat.ws_status.is_empty() {
                    format!("{label} - {}", state.chat.ws_status)
                } else {
                    tf("hud.chat_offline", &[("channel", &label)])
                };
                let line_h = CHAT_FEED_LINE_H;
                // Legibility backing behind the feed: the block the stack is built on.
                let bg = chat_feed_rect(screen, recent.len(), hotbar_left);
                let x0 = bg.left() + 6.0;
                let width = bg.right() - x0;
                let top = bg.top() + 4.0;
                painter.rect_filled(bg, CornerRadius::same(theme.game.bar_round as u8), look::feed_ground(&theme.game));
                feed_block = Some(bg);
                // Header / connection status at the top of the box.
                let status_col = if connected { theme.success() } else { theme.warning() };
                text_shadowed(painter, Pos2::new(x0, top), Align2::LEFT_TOP, &status, 11.0, status_col);
                let colors = theme.people_on(&[look::feed_ground(&theme.game)]); // each person's own
                // Messages oldest -> newest downward, newest just above the bottom.
                for (i, m) in recent.iter().rev().enumerate() {
                    let y = top + line_h * (i as f32 + 1.0) + 2.0;
                    let name = if m.sender_name.is_empty() { "?" } else { m.sender_name.as_str() };
                    // The app's own voice: no name, its words in the accent ink, which no frame can
                    // choose (the owner branch's seventh review, H1 (a)); a frame named "System" is
                    // drawn "System: ..." like anyone's.
                    // The words of an app line are its AppVoice's own, never `content` (the eighth review).
                    let app_voice = m.origin.is_app();
                    let own = crate::gui::pages::chat::person_color::hue_of_line(m).map(|h| colors.name(h));
                    let words = m.origin.voice().map_or(m.content.as_str(), |v| v.text());
                    // ONE line per message: the feed is a fixed 15 px grid, so
                    // a message with newlines (a list, a code block) painted
                    // its extra lines over the rows below and out past the
                    // bottom of the box. The line is the message READ the way
                    // the Chat page reads it, not its raw text: markers are
                    // styled and never shown (`__bold__`, a ```fence```), and
                    // the Chat page's own span painter draws it, so the two
                    // surfaces agree. Only blocks change shape (see
                    // `chat::one_line_formatted`). The galley elides at the
                    // box's edge with an ellipsis instead of a char count.
                    let (text, spans) = crate::gui::pages::chat::one_line_formatted(words);
                    let line_job = |ink: Option<Color32>| {
                        let mut job = egui::text::LayoutJob::default();
                        job.wrap = egui::text::TextWrapping {
                            max_width: width - 8.0,
                            max_rows: 1,
                            // egui's advice for a one-row elision: its
                            // word-break path can still cut mid-word here.
                            break_anywhere: true,
                            overflow_character: Some('\u{2026}'),
                        };
                        if !app_voice {
                            let ink = theme.text_secondary();
                            for (words, color) in [(name, own.unwrap_or(ink)), (": ", ink)] {
                                job.append(words, 0.0, egui::TextFormat { font_id: FontId::proportional(11.0), color, ..Default::default() });
                            }
                        }
                        crate::gui::widgets::row::append_formatted(
                            &mut job,
                            theme,
                            &text,
                            &[],
                            &spans,
                            11.0,
                            if app_voice { theme.accent() } else { theme.text_secondary() },
                        );
                        // The outline pass: every glyph, underline and strike
                        // in the outline ink, no code backgrounds.
                        if let Some(ink) = ink {
                            for s in &mut job.sections {
                                s.format.color = ink;
                                s.format.background = Color32::TRANSPARENT;
                                s.format.underline.color = ink;
                                s.format.strikethrough.color = ink;
                            }
                        }
                        job
                    };
                    job_shadowed(painter, Pos2::new(x0, y), line_job(None), line_job(Some(Theme::c32(&theme.game.words_edge_color))));
                }
                if recent.is_empty() {
                    let hint = if connected {
                        t("hud.chat_empty")
                    } else {
                        t("hud.chat_sign_in")
                    };
                    text_shadowed(painter, Pos2::new(x0, top + line_h + 2.0), Align2::LEFT_TOP, hint, 11.0, theme.text_muted());
                }
            }

            // ── Room purpose card (the bottom-left stack, on the chat feed): the walkable world
            // KNOWS what each room is FOR, joined from data/rooms.ron. Name + purpose + the
            // in-room actions (shown as text for now). Which room:
            // `room_card_at`, the one pick the dev IPC's storey probe also reads
            // (engine/storey_probe.rs): the elevator whose shaft holds the eye, else the room
            // `room_at` names. Not while the chat panel is open (Enter): the panel
            // (`chat::draw_ingame_chat`) covers this corner and the player is typing, not walking;
            // before BUG-236 the card's lines showed past the panel's edge.
            if !state.chat.chat_input_active {
                let current_room_info = room_card_at(&state.world.room_bounds, state.build.ship_zones(), &state.prefs.keybinds, cam_pos);
                // In a tram or on its platform, where it goes and when (engine/trams.rs).
                if let Some(room) = state.world.tram_card.as_ref().or(current_room_info.as_deref()) {
                    let (foot, wide) = room_card_place(screen, feed_block, hotbar_left);
                    paint_room_card(painter, theme, room, Pos2::new(screen.left() + ROOM_CARD_X, foot), wide);
                }
            }

            // ── Update notification toast (top-right, below weather) ──
            if let UpdateState::Available { ref version, .. } = state.updates.updater.state {
                let toast_rect = Rect::from_min_size(
                    Pos2::new(screen.right() - 260.0, 64.0),
                    Vec2::new(244.0, 44.0),
                );
                // Panel-colored toast fill. RGB comes from the theme (bg_panel);
                // only the ~90% alpha is intentional here so the toast reads over the 3D scene.
                let toast_bg = theme.bg_panel();
                painter.rect_filled(toast_rect, CornerRadius::same(6), Color32::from_rgba_premultiplied(toast_bg.r(), toast_bg.g(), toast_bg.b(), 230));
                painter.rect_stroke(toast_rect, CornerRadius::same(6), egui::Stroke::new(1.0_f32, theme.accent()), egui::StrokeKind::Outside);
                // The same words by key as the update line on the pages and Settings > Updates
                // (bottom_strip/update_offer.rs, 2026-11-27).
                painter.text(
                    toast_rect.center(),
                    Align2::CENTER_CENTER,
                    humanity_core::i18n::tf("app_update.toast", &[("version", version)]),
                    FontId::proportional(12.0),
                    theme.accent(),
                );
            }
        });
}

/// The room the HUD's room card names for an eye at `eye`: the first room whose box holds it, by
/// height too, so a room upstairs is named only for an eye upstairs and the room under it only for
/// an eye below (ship homes increment 7). An eye in no box (against a wall, in a doorway: the
/// room grid's gap) is in the nearest room on its storey within `ROOM_EDGE_SLACK_M`. The card
/// itself asks `room_card_at`, which names an elevator's shaft first and then asks this; the dev
/// IPC's storey probe asks that same function (engine/storey_probe.rs), so `just verify-storeys`
/// reads the name the HUD shows, not a copy of the rule. The walk-up station E opens (lib.rs, the
/// wardrobe and the mirror) asks this one: a shaft opens no page.
pub(crate) fn room_at(rooms: &[humanity_ship::room_types::RoomBounds], eye: Vec3) -> Option<&humanity_ship::room_types::RoomBounds> {
    room_among(rooms.iter(), eye)
}

/// `room_at` in the game: of the rooms near the eye, which the ship aboard knows (`BuildArea::ship_zones`).
pub(crate) fn room_here(gui: &GuiState, eye: Vec3) -> Option<&humanity_ship::room_types::RoomBounds> {
    room_aboard(&gui.world.room_bounds, gui.build.ship_zones(), eye)
}

fn room_aboard<'a>(
    rooms: &'a [humanity_ship::room_types::RoomBounds],
    ship: Option<humanity_ship::zone_finder::Zones>,
    eye: Vec3,
) -> Option<&'a humanity_ship::room_types::RoomBounds> {
    let Some(ship) = ship else { return room_at(rooms, eye) };
    let r = ROOM_EDGE_SLACK_M;
    let near: Vec<_> = ship.rooms_near(rooms, [eye.x - r, eye.z - r, eye.x + r, eye.z + r]).collect();
    room_among(near.iter().copied(), eye)
}

fn room_among<'a>(rooms: impl Iterator<Item = &'a humanity_ship::room_types::RoomBounds> + Clone, eye: Vec3) -> Option<&'a humanity_ship::room_types::RoomBounds> {
    let inside = rooms.clone().find(|r| {
        eye.x >= r.min.x && eye.x <= r.max.x && eye.y >= r.min.y && eye.y <= r.max.y && eye.z >= r.min.z && eye.z <= r.max.z
    });
    if inside.is_some() {
        return inside;
    }
    // In no box: the nearest one across the floor whose heights hold the eye (its storey), if
    // it is within the slack (the gap the room grid leaves along a wall and in a doorway).
    room_near(rooms, eye, ROOM_EDGE_SLACK_M)
}

/// The room on the storey of `eye` (a box whose heights hold it) nearest to it across the floor,
/// if that is within `reach` metres (0 inside the box).
fn room_near<'a>(rooms: impl Iterator<Item = &'a humanity_ship::room_types::RoomBounds>, eye: Vec3, reach: f32) -> Option<&'a humanity_ship::room_types::RoomBounds> {
    rooms
        .filter(|r| eye.y >= r.min.y && eye.y <= r.max.y)
        .map(|r| {
            let dx = (r.min.x - eye.x).max(eye.x - r.max.x).max(0.0);
            let dz = (r.min.z - eye.z).max(eye.z - r.max.z).max(0.0);
            (r, dx.hypot(dz))
        })
        .filter(|(_, d)| *d <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(r, _)| r)
}

/// THE ROOM CARD'S PLACE for an eye at `eye` (the HUD's card, and the dev IPC's storey probe,
/// which reports what the card shows): the elevator whose shaft holds the eye (`lift_card`), else
/// the room `room_at` names. Increment 7 follow-ups, 2026-10-21: riding the homestead's elevator
/// above 3 m, and standing in its car at the top, left the card blank, because the shaft has no
/// slab upstairs, so it is in no upstairs room, and the lift lobby's box is about a metre from the
/// middle of the car, past `ROOM_EDGE_SLACK_M`. In the car at the bottom it named the service way
/// it stands in; it names the elevator the whole ride now.
pub(crate) fn room_card_at<'a>(
    rooms: &'a [humanity_ship::room_types::RoomBounds],
    ship: Option<impl Into<humanity_ship::zone_finder::Zones<'a>>>,
    keys: &humanity_core::input::bindings::Keybinds,
    eye: Vec3,
) -> Option<std::borrow::Cow<'a, humanity_ship::room_types::RoomBounds>> {
    let ship: Option<humanity_ship::zone_finder::Zones> = ship.map(Into::into);
    if let Some(card) = ship.and_then(|s| lift_card(s, rooms, keys, eye)) {
        return Some(std::borrow::Cow::Owned(card));
    }
    room_aboard(rooms, ship, eye).map(std::borrow::Cow::Borrowed)
}

/// How far from the middle of an elevator's shaft, across the floor, the room a stop serves may
/// be (metres): half the diagonal of a 1.8 m shaft and the room grid's slack beside it.
const LIFT_STOP_ROOM_M: f32 = 2.0;

/// The card of the elevator whose shaft holds the eye at `eye` (`room_card_at`), if one does: in
/// its footprint, from its base to the top of the storey its highest stop is the floor of. Named
/// by its type ("Elevator"), its purpose the places it stops at (the room nearest each stop, of
/// `rooms`: "Stops: Service way, Lift lobby"), its actions what a rider presses, by the keys
/// `keys` binds (`footing::elevator_tick`: Jump, Space unless rebound, sends the car up a stop;
/// Sprint, Shift, down one). An elevator with one stop goes nowhere, so its card says only its
/// name. Its box is the shaft's, for the probe's floor; it opens no page.
pub(crate) fn lift_card(
    ship: humanity_ship::zone_finder::Zones,
    rooms: &[humanity_ship::room_types::RoomBounds],
    keys: &humanity_core::input::bindings::Keybinds,
    eye: Vec3,
) -> Option<humanity_ship::room_types::RoomBounds> {
    use humanity_core::input::bindings::{pretty_key_name, GameAction};
    use humanity_ship::home_structure::{storey_index, STOREY_EPS};
    for lift in humanity_ship::lifts::lifts(ship) {
        let base = (lift.base.x, lift.base.y, lift.base.z);
        if !humanity_ship::structure::in_footprint(lift.ty, base, lift.yaw, eye.x, eye.z) {
            continue;
        }
        // Keyed by the zone's id since the elevator-key follow-up (`ship::lifts::LiftKey`).
        let Some(zone) = ship.index_of(&lift.key.0).map(|zi| &ship.ship.zones[zi]) else { continue };
        let oy = zone.origin_vec().y;
        let storeys = zone.body.storeys();
        let top_stop = lift.stops.last().copied().unwrap_or(0.0);
        // Its own body's storey the top stop is on, or, for a shaft rising into another zone (the
        // home's lift from its pod to its house, 2026-12-18), its frame's top over the house floor.
        let top = (oy + storeys[storey_index(&storeys, lift.base.y - oy + top_stop)].top).max(lift.base.y + lift.ty.size.1);
        if eye.y < lift.base.y - STOREY_EPS || eye.y > top {
            continue;
        }
        // Each stop by the room at it; a lift whose stops are in different zones by each stop's zone
        // (the home's: both its rooms are "Lift", one in the home pod and one in the house; a ship
        // room's id is "<zone>:<room>", the home's own rooms' bare).
        let at_stops: Vec<(&str, &str)> = lift
            .stops
            .iter()
            .filter_map(|s| room_near(rooms.iter(), Vec3::new(lift.base.x, lift.base.y + s + 1.0, lift.base.z), LIFT_STOP_ROOM_M))
            .filter(|r| !r.display_name.is_empty())
            .map(|r| (r.id.split_once(':').map_or(humanity_ship::ship_structure::HOME_ZONE_ID, |(z, _)| z), r.display_name.as_str()))
            .collect();
        let by_zone = at_stops.iter().any(|(z, _)| Some(z) != at_stops.first().map(|(z0, _)| z0));
        let mut stops: Vec<String> = Vec::new();
        for (zone, room) in &at_stops {
            let name = if by_zone { humanity_ship::room_types::zone_words(zone, "") } else { room.to_string() };
            if !stops.contains(&name) {
                stops.push(name);
            }
        }
        let rides = lift.stops.len() > 1;
        let (w, _, d) = lift.ty.size;
        let half = 0.5 * w.hypot(d);
        return Some(humanity_ship::room_types::RoomBounds {
            id: format!("lift-{}-{}", lift.key.0, lift.key.1),
            room_type: String::new(),
            min: Vec3::new(lift.base.x - half, lift.base.y, lift.base.z - half),
            max: Vec3::new(lift.base.x + half, top, lift.base.z + half),
            display_name: lift.ty.label.clone(),
            purpose: if rides && stops.len() > 1 { tf("hud.lift_stops", &[("places", &stops.join(t("common.list_separator")))]) } else { String::new() },
            actions: if rides {
                vec![
                    tf("hud.lift_up", &[("key", &pretty_key_name(keys.pair(GameAction::Jump).0))]),
                    tf("hud.lift_down", &[("key", &pretty_key_name(keys.pair(GameAction::Sprint).0))]),
                ]
            } else {
                Vec::new()
            },
            action_pages: Vec::new(),
            access: String::new(),
            fill: None,
        });
    }
    None
}

/// How far outside every room box the eye may be and still be in the nearest room on its storey,
/// metres: 0.75 (`room_at`; review of ship homes increment 7). A room's box is the cells of a
/// 0.5 m grid its flood fill reached (`HomeStructure::detect_rooms`), and every cell whose centre
/// is within half a cell and half the wall of a wall is left out of every room, so a box can stop
/// up to half a cell plus half the wall short of the wall's face, and further either side of a
/// doorway, which lies on the wall's line: up to 0.5 m and half the wall from both boxes. A body
/// standing against a wall (its 0.3 m radius from the face) or walking through a doorway was in
/// no box and the room card went blank. 0.75 covers a doorway in a wall up to half a metre thick;
/// the nearest box is the room on the eye's own side of a wall, since the other side's is a wall's
/// thickness and more further. Riding the elevator is not covered by the slack: its shaft has no
/// slab upstairs, so it is in no room on the upper storey, and the lift lobby's box is about a
/// metre from the middle of the car. The card names the elevator there (`room_card_at`).
pub(crate) const ROOM_EDGE_SLACK_M: f32 = 0.75;

/// Whether the world view's crosshair dot is drawn (lib.rs, the in-game
/// overlay pass). Only on the bare world view, and only while the HUD is
/// shown: the movie mode's `hide_hud` (src/engine/movie.rs) turns the HUD
/// off for a recording, and a dot left in the middle of every frame of a
/// clip is HUD. (2026-10-04: it sat over the sky of the landing page's
/// night-to-sunrise clip.)
pub fn crosshair_visible(state: &GuiState) -> bool {
    // (Nor over the look editor, which a mirror opens in the world: seen 2026-12-29 on the figure's chest.)
    state.shell.active_page == crate::gui::GuiPage::None && state.world.show_hud && !state.build.showroom_active
}

fn normalize_angle(a: f32) -> f32 {
    let mut a = a % (2.0 * std::f32::consts::PI);
    if a > std::f32::consts::PI { a -= 2.0 * std::f32::consts::PI; }
    if a < -std::f32::consts::PI { a += 2.0 * std::f32::consts::PI; }
    a
}

/// Below this the wind reads "calm": it would print as 0 m/s, and the
/// direction of a wind that rounds to nothing is noise.
const CALM_M_S: f32 = 0.5;

/// The eight compass points, clockwise from north.
const COMPASS_POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// The compass point a wind blows FROM (the weather convention: a north wind
/// comes out of the north), given the wind toward the east and the north.
pub(crate) fn wind_from(east: f32, north: f32) -> &'static str {
    // Bearing the air is heading toward, clockwise from north, then turned
    // round to where it comes from.
    let from = (east.atan2(north).to_degrees() + 180.0).rem_euclid(360.0);
    COMPASS_POINTS[((from / 45.0).round() as usize) % COMPASS_POINTS.len()]
}

/// The compass point the player reads ("N", "NE") for one of `COMPASS_POINTS`.
fn compass_word(point: &str) -> &str {
    match point {
        "N" => t("hud.compass.n"),
        "NE" => t("hud.compass.ne"),
        "E" => t("hud.compass.e"),
        "SE" => t("hud.compass.se"),
        "S" => t("hud.compass.s"),
        "SW" => t("hud.compass.sw"),
        "W" => t("hud.compass.w"),
        "NW" => t("hud.compass.nw"),
        other => other,
    }
}

/// The word for a season, from the engine's own name for it (`GuiGameTime.season`).
fn season_word(season: &str) -> &str {
    match season {
        "Spring" => t("hud.season.spring"),
        "Summer" => t("hud.season.summer"),
        "Autumn" => t("hud.season.autumn"),
        "Winter" => t("hud.season.winter"),
        other => other,
    }
}

/// The word for a weather condition, from the engine's own name for it (`GuiWeather.condition`).
/// Any other name (a running event's, from data/weather/events.ron) is given back as it is.
pub(crate) fn condition_word(condition: &str) -> &str {
    match condition {
        "Clear" => t("weather.condition.clear"),
        "Cloudy" => t("weather.condition.cloudy"),
        "Rain" => t("weather.condition.rain"),
        "Storm" => t("weather.condition.storm"),
        "Snow" => t("weather.condition.snow"),
        "Fog" => t("weather.condition.fog"),
        "Sandstorm" => t("weather.condition.sandstorm"),
        other => other,
    }
}

/// THE HUD'S WEATHER LINE (2026-09-27): the air the player stands in, from the
/// at-player values the weather exports. The condition as it falls HERE (a
/// Rain system in freezing air reads Snow: `Weather::condition_at_player`), or
/// the running event's name; what is falling when that name does not already
/// say it ("rain", "snow", or "rain and snow" inside the band); the
/// temperature at the player; and the wind at the player with the point it
/// blows from. Pure, so it is tested without a window. No Settings choice
/// governs it: Settings > Gameplay's HUD survival bars (`HudVitals`) choose
/// the vitals rows, and the weather line was always shown.
/// The line under the clock (2026-09-28): the air the player breathes. In a
/// sealed space (the home aboard) that is the home's air, still and at its
/// own temperature, not the planet's weather far below, which the line used
/// to show aboard ("Clear 22C wind 4 m/s from W" in a room at 20 C); outside
/// it is [`weather_line`].
///
/// Outside, when the sun or a clear night sky makes the air feel at least
/// `FEELS_NOTE_C` warmer or colder than it is (2026-09-28, the body heat
/// model's operative temperature), the line ends with what it feels like:
/// "feels 35C" standing in the noon sun in 20 C air, so the player can see
/// why the body warms in the open and why shade helps.
pub(crate) fn hud_weather_text(v: &crate::gui::GuiVitals, w: &crate::gui::GuiWeather) -> String {
    if v.sealed {
        tf("weather.indoors", &[("temperature", &format!("{:.0}", v.air_c))])
    } else if (v.feels_c - v.air_c).abs() >= FEELS_NOTE_C {
        tf("weather.feels", &[("weather", &weather_line(w)), ("temperature", &format!("{:.0}", v.feels_c))])
    } else {
        weather_line(w)
    }
}

/// How far what the air feels like must be from its temperature before the
/// weather line says so, C: smaller differences are within what a person can
/// tell apart, and would make the line flicker.
const FEELS_NOTE_C: f32 = 2.0;

pub(crate) fn weather_line(w: &crate::gui::GuiWeather) -> String {
    let icon = match w.condition.as_str() {
        "Clear" => "☀",
        "Cloudy" => "☁",
        "Rain" => "🌧",
        "Storm" => "⛈",
        "Snow" => "❄",
        "Fog" => "🌫",
        "Sandstorm" => "🌪",
        _ => "?",
    };
    let phase = w.falling.phase_word();
    // An active extreme event names the sky ("Thunderstorm" beats "Rain",
    // v0.1035); the icon still keys off the condition.
    let base = if w.event.is_empty() { w.condition.as_str() } else { w.event.as_str() };
    let label = if phase.is_empty() {
        condition_word(base).to_string()
    } else if w.event.is_empty() && matches!(base, "Rain" | "Snow") {
        // The condition IS the phase; say the mix when it is one.
        match phase {
            "rain" => t("weather.condition.rain"),
            "snow" => t("weather.condition.snow"),
            _ => t("weather.rain_and_snow"),
        }
        .to_string()
    } else {
        let falling = match phase {
            "rain" => t("weather.falling_rain"),
            "snow" => t("weather.falling_snow"),
            _ => t("weather.falling_both"),
        };
        tf("weather.with_falling", &[("sky", &condition_word(base)), ("falling", &falling)])
    };
    let (east, north) = w.wind_at_player;
    let speed = east.hypot(north);
    let wind = if speed < CALM_M_S {
        t("weather.calm").to_string()
    } else {
        tf("weather.wind", &[("speed", &format!("{speed:.0}")), ("from", &compass_word(wind_from(east, north)))])
    };
    tf("weather.line", &[("icon", &icon), ("sky", &label), ("temperature", &format!("{:.0}", w.temperature)), ("wind", &wind)])
}

/// Crew nameplate visibility (v0.667). The NAME shows out to this range; beyond it the
/// amber figure alone marks the crew member (no dot LOD -- the figure IS the marker).
const CREW_NAME_DIST: f32 = 40.0;
/// The chore ACTIVITY line joins the name within this range, so chore text only appears
/// once you are close enough to plausibly care what they are doing.
const CREW_ACTIVITY_DIST: f32 = 15.0;
/// Longest activity line drawn before truncation, in characters. Chore labels from
/// data/npc/chores.ron run ~20-35 chars today; this only guards pathological data.
const CREW_ACTIVITY_MAX_CHARS: usize = 48;

/// Which nameplate lines a crew member shows at `cam_dist` meters.
/// `None` = nothing (out of range, or a nameless NPC). Otherwise the name plus,
/// within CREW_ACTIVITY_DIST, the (truncated) activity line.
fn crew_label_lines(name: &str, activity: &str, cam_dist: f32) -> Option<(String, Option<String>)> {
    if name.is_empty() || !cam_dist.is_finite() || cam_dist > CREW_NAME_DIST {
        return None;
    }
    let activity_line = if cam_dist <= CREW_ACTIVITY_DIST && !activity.is_empty() {
        Some(truncate_chars(activity, CREW_ACTIVITY_MAX_CHARS))
    } else {
        None
    };
    Some((name.to_string(), activity_line))
}

/// The quest the HUD shows (2026-11-20, P2, docs/design/quest-chains.md 1.5): the one marked
/// `tracked` (the Avatar page's Quests section's "Show on HUD", else the most recently accepted, as the quest
/// mirror marks it), else the last one under way. It used to be the FIRST under way, so once a
/// quest started its branches the HUD kept showing whichever began first.
pub(crate) fn hud_quest(quests: &[crate::gui::GuiQuest]) -> Option<&crate::gui::GuiQuest> {
    let under_way = |q: &&crate::gui::GuiQuest| !q.completed && !q.waits_for_home;
    quests.iter().filter(under_way).find(|q| q.tracked).or_else(|| quests.iter().rev().find(under_way))
}

/// The most characters of the quest line the HUD shows under the quest's name;
/// a longer line is cut with "..." (2026-10-04: every shipped quest step fits it
/// with its counter, `engine::crossing_tests::quests_opening`).
pub(crate) const QUEST_LINE_CHARS: usize = 64;

/// The quest line under the quest's name: the step as the player reads it and
/// where it stands, "Eat something: press I, ... (2/8)", or the text alone for a
/// quest with no steps.
pub(crate) fn quest_line(step_desc: &str, step_index: usize, step_total: usize) -> String {
    if step_total > 0 {
        format!("{} ({}/{})", step_desc, (step_index + 1).min(step_total), step_total)
    } else {
        step_desc.to_string()
    }
}

/// Who else is in the shared world: how many, the names of those who let us know them, and how many more there are.
fn who_is_here(named: &[String], more: usize) -> String {
    let n = named.len() + more;
    if named.is_empty() {
        return tf("hud.others_nameless", &[("n", &n)]);
    }
    // truncate_chars (below) is char-safe AND trims a dangling ", " before the ellipsis (v0.779 reuse fix).
    let names = truncate_chars(&named.join(t("common.list_separator")), 48);
    let more = (more > 0).then(|| tn("hud.others_more", more as i64, &[]));
    let names = more.map_or(names.clone(), |more| list_and(&[names.as_str(), more.as_str()]));
    tf("hud.others_here", &[("n", &n), ("names", &names)])
}

/// Truncate to at most `max` characters, replacing the tail with "..." when cut.
/// Counts CHARS (not bytes) so multibyte text never splits a codepoint.
fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let kept: String = s.chars().take(max.saturating_sub(3)).collect();
    format!("{}...", kept.trim_end())
}

/// Project a world point to screen pixels (wgpu NDC: x,y in [-1,1] y-up, z in [0,1]).
/// Returns None when the point is at/behind the camera or outside the depth range.
fn world_to_screen(world: Vec3, view_proj: Mat4, screen: Rect) -> Option<Pos2> {
    let clip = view_proj * world.extend(1.0);
    if clip.w <= 0.0001 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if ndc.z < 0.0 || ndc.z > 1.0 {
        return None;
    }
    let x = screen.left() + (ndc.x * 0.5 + 0.5) * screen.width();
    let y = screen.top() + (1.0 - (ndc.y * 0.5 + 0.5)) * screen.height();
    Some(Pos2::new(x, y))
}

/// The movement line under the compass: its text, and whether it is drawn in
/// the warning colour; None for no line (BUG-149, 2026-10-04).
///
/// Two dev bits decide how the player moves, and the line must read both.
/// `fly_mode` (`GuiState.world_dev.cheat_fly_mode`) is what the camera controller
/// follows: lib.rs copies it into `CameraController::fly_mode` every frame,
/// and with it on, walls and built pieces stop no one, there are no
/// footsteps, the weather does not reach the body and the speed gear is not
/// capped. `hover` (`GuiState.world_dev.cheat_hover`) is the no-gravity law on a
/// planet (`surface_move::MoveMode`). The Cheats page's Fly mode sets both. Its Land and
/// Travel, and every dev teleport, set only `fly_mode`, which leaves the
/// player under gravity but flying, and this line used to read the hover bit
/// alone and say WALK. So: FLY whenever fly mode is on, or the hover is on
/// while on a planet (off a planet the hover law does not run), and the note
/// says which. F9 ends both (engine/frame_keys.rs); without them it leaves the body
/// (engine/astral.rs), so walking says only that fly mode is off.
pub(crate) fn movement_line(
    fly_mode: bool,
    hover: bool,
    speed_mult: f32,
    on_surface: bool,
    away: bool,
) -> Option<(String, bool)> {
    use humanity_systems::surface_move::MoveMode;
    let flying = fly_mode || (on_surface && hover);
    if !(flying || on_surface || speed_mult > 1.0) {
        return None;
    }
    // One source for the two words: the surface movement model's own.
    let mode = if flying { MoveMode::DevFlight } else { MoveMode::Walk };
    let word = match mode.hud_word() {
        "FLY" => t("hud.move_fly"),
        "WALK" => t("hud.move_walk"),
        other => other,
    };
    let mut label = format!("{word} {}", humanity_core::dev_travel::format_multiplier(speed_mult));
    if !flying {
        // On a planet this is the real walking model (gravity, the ground
        // clamp, walls, footsteps). Off a planet the line only shows for a
        // raised speed gear.
        label.push(' ');
        label.push_str(t("hud.move_fly_off"));
    } else {
        if on_surface {
            label.push(' ');
            label.push_str(if hover {
                t("hud.move_hover")
            } else {
                // Land, Travel, a dev teleport: fly mode without the hover.
                // Gravity and the ground clamp still hold (MoveMode::Walk),
                // so this is not hovering.
                t("hud.move_gravity")
            });
        }
        // The ship itself flies (FTL) only on the controller's fly bit
        // (lib.rs's FTL block), above the local fly speed cap.
        if fly_mode && speed_mult > crate::renderer::camera::LOCAL_FLY_MULT_MAX {
            label.push(' ');
            label.push_str(t("hud.move_ftl"));
        }
    }
    if away {
        label.push(' ');
        label.push_str(t("hud.move_away"));
    }
    Some((label, flying || speed_mult > 1.0))
}

/// Draw text with a black OUTLINE (stroke) so it stays legible over any 3D background
/// without needing a panel behind it. Renders the text in black at 8 surrounding offsets,
/// then the colored text on top. (v0.444: was a 1px drop-shadow.)
/// One survival row on the HUD: a bar with its fill fraction, or a line of
/// text (body temperature reads as degrees, not as a bar).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct VitalRow {
    pub label: &'static str,
    /// 0..1 fill; None for a text-only row.
    pub frac: Option<f32>,
    /// Text shown after the label (the temperature, or empty).
    pub text: String,
    /// 0 = fine, 1 = attention, 2 = danger. Drives the colour.
    pub severity: u8,
}

/// Normal core body temperature, degrees C. Outside it the row shows in
/// every mode but Off; outside the outer pair it reads as danger: the same
/// thresholds the body heat model sets its conditions at (hypothermia below
/// 35 C, heat exhaustion above 39 C; `systems::body_heat`).
const BODY_TEMP_OK: (f32, f32) = (36.0, 37.8);
const BODY_TEMP_DANGER: (f32, f32) =
    (humanity_systems::body_heat::HYPOTHERMIA_C, humanity_systems::body_heat::HEAT_EXHAUSTION_C);

/// Which survival rows the HUD draws for these vitals in this mode. Pure, so
/// the choice is tested without a painter. Fill needs (food, water, energy)
/// are low when they fall; waste is the other way round, a need when it
/// fills. Air and body temperature show whenever they are out of range in
/// both non-Off modes, because those kill fastest; Air also shows, even
/// full, while the air around the player cannot be breathed (vacuum, an
/// unbreathable world), because then it only goes down. Standing in
/// breathable open air (Earth's ground) is not a warning (2026-09-28: it
/// used to show a yellow Air bar there, keyed on being outside).
/// Each wound and illness gets a row in both non-Off modes, naming it and
/// what helps in a few words ("Wound  Bleeding: a Bandage stops it",
/// 2026-10-12, `systems::wounds::CareLine`): each one needs attention.
pub(crate) fn vital_rows(v: &crate::gui::GuiVitals, mode: crate::config::HudVitals) -> Vec<VitalRow> {
    use crate::config::HudVitals;
    let mut rows = Vec::new();
    // Not synced yet (menus before the world): nothing to say.
    if mode == HudVitals::Off || v.satiation_max <= 0.0 {
        return rows;
    }
    let always = mode == HudVitals::Always;
    let sev = |f: f32| if f > 0.5 { 0 } else if f > 0.25 { 1 } else { 2 };
    for (label, value, max) in [
        (t("hud.vital.food"), v.satiation, v.satiation_max),
        (t("hud.vital.water"), v.hydration, v.hydration_max),
        (t("hud.vital.energy"), v.energy, v.energy_max),
    ] {
        let f = if max > 0.0 { (value / max).clamp(0.0, 1.0) } else { 0.0 };
        if always || f < 0.5 {
            rows.push(VitalRow { label, frac: Some(f), text: String::new(), severity: sev(f) });
        }
    }
    let air = if v.oxygen_max > 0.0 { (v.oxygen / v.oxygen_max).clamp(0.0, 1.0) } else { 1.0 };
    if always || !v.breathing || air < 0.999 {
        rows.push(VitalRow { label: t("hud.vital.air"), frac: Some(air), text: String::new(), severity: if v.breathing { sev(air) } else { sev(air).max(1) } });
    }
    let body_c = v.body_temp_c;
    let body_out = body_c < BODY_TEMP_OK.0 || body_c > BODY_TEMP_OK.1;
    if always || body_out {
        let severity = if body_c < BODY_TEMP_DANGER.0 || body_c > BODY_TEMP_DANGER.1 { 2 } else if body_out { 1 } else { 0 };
        rows.push(VitalRow { label: t("hud.vital.body"), frac: None, text: format!("{body_c:.1} °C"), severity });
    }
    // Shelter (2026-09-27): outside, under a built roof, say whether the
    // walls keep the wind off too, or how many are still missing. In the
    // open (no roof) and indoors there is nothing to say.
    if !v.sealed && !v.shelter_note.is_empty() {
        rows.push(VitalRow { label: t("hud.vital.shelter"), frac: None, text: v.shelter_note.clone(), severity: if v.sheltered { 0 } else { 1 } });
    }
    let waste = if v.waste_max > 0.0 { (v.waste / v.waste_max).clamp(0.0, 1.0) } else { 0.0 };
    if always || waste > 0.5 {
        // Shown as how full it is; the colour runs the other way.
        rows.push(VitalRow { label: t("hud.vital.waste"), frac: Some(waste), text: String::new(), severity: sev(1.0 - waste) });
    }
    for c in &v.care {
        let text = if c.short.is_empty() { c.name.clone() } else { humanity_core::i18n::labelled(&c.name, &c.short) };
        // `CareLine.kind` is the wounds model's own name for the row.
        let label = match c.kind {
            "Wound" => t("hud.vital.wound"),
            "Ill" => t("hud.vital.ill"),
            other => other,
        };
        rows.push(VitalRow { label, frac: None, text, severity: c.severity.min(2) });
    }
    rows
}

/// Draw one survival row at `y`; returns the next row's y.
fn draw_vital_row(painter: &egui::Painter, theme: &Theme, y: f32, row: &VitalRow) -> f32 {
    let color = match row.severity {
        0 => theme.success(),
        1 => theme.warning(),
        _ => theme.danger(),
    };
    text_shadowed(painter, Pos2::new(16.0, y), Align2::LEFT_TOP, row.label, 11.0, theme.text_secondary());
    match row.frac {
        Some(f) => {
            let of = look::need(&theme.game);
            let rect = Rect::from_min_size(Pos2::new(66.0, y + 3.0), Vec2::new(of.bar_length, of.bar_height));
            look::bar(painter, &of, rect, f, color);
            return y + (of.bar_height + 6.0).max(14.0);
        }
        None => {
            text_shadowed(painter, Pos2::new(66.0, y), Align2::LEFT_TOP, &row.text, 11.0, color);
        }
    }
    y + 14.0
}

pub(crate) fn text_shadowed(
    painter: &egui::Painter,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    color: Color32,
) {
    look::words(painter, pos, anchor, text, size, color);
}

/// The chat feed's line pitch, the width of its lines, and their inset from the screen's left
/// edge (points; the size of everything scales points, gui/font_size.rs).
const CHAT_FEED_LINE_H: f32 = 15.0;
const CHAT_FEED_WIDTH: f32 = 420.0;
const CHAT_FEED_X: f32 = 14.0;
/// The room card's inset from the screen's left edge, and its gap above the chat feed (points).
const ROOM_CARD_X: f32 = 16.0;
const ROOM_CARD_GAP: f32 = 8.0;

/// THE BOTTOM-LEFT STACK (BUG-236, 2026-11-03). The HUD's bottom-left corner holds two blocks:
/// the in-game chat feed and the room purpose card. Both stood at fixed offsets from the bottom of
/// the screen, so a room's name, its purpose and its "Here: ..." line were painted across the
/// feed's status line and messages, at every size of everything (both are in points). They stack now: the
/// feed is laid out first, in the corner, because its height is the one that changes (one to
/// seven lines, or switched off), and the card stands on its block.
///
/// Why this corner, and not another: each of the others is spoken for in the world. Top-left is
/// the vitals stack, which grows downward with the needs, the quest and the shared world;
/// top-right the frame rate, the clock, the weather, the power and the altitude, and the update
/// toast; top-centre the compass, the movement line and the notice banner; bottom-centre the
/// hotbar; bottom-right the OpenStreetMap credit (a licence obligation, shown with the map) and
/// the dev creature editor. Bottom-left is the "where am I, and who is talking" corner, and both
/// blocks are left-aligned text there, the way they are read.
///
/// The feed's block on `screen` with `rows` message lines (an empty feed shows its one hint
/// line): its dark backing, from the corner up. Where it would reach the hotbar, whose slots begin at
/// `hotbar_left` (None: no slot is drawn), it stands on top of the hotbar instead, and it is never
/// wider than the window (BUG-NEW-18: with nine slots they crossed in any window under 1,300 points).
pub(crate) fn chat_feed_rect(screen: Rect, rows: usize, hotbar_left: Option<f32>) -> Rect {
    let box_h = CHAT_FEED_LINE_H * (rows.max(1) as f32 + 1.0) + 10.0;
    let x0 = screen.left() + CHAT_FEED_X;
    let right = (x0 + CHAT_FEED_WIDTH).min(screen.right() - 8.0);
    let bottom = match hotbar_left {
        Some(slots) if slots < right + 8.0 => hotbar_top(screen) - 10.0,
        _ => screen.bottom() - 12.0,
    };
    Rect::from_min_max(Pos2::new(x0 - 6.0, bottom - box_h - 4.0), Pos2::new(right, bottom + 2.0))
}

/// The narrowest window where the words at the top left (needs, the quest, who is here) and those at
/// the top right (the clock, the weather, the power) stand side by side, and where the right-hand ones
/// end (the altitude, their lowest line, starts at 90). Points.
const TOP_WORDS_BESIDE: f32 = 800.0;
const TOP_RIGHT_ENDS: f32 = 106.0;

/// The narrowest window where the compass stands between the health bar and the clock: its words reach 125
/// points to either side of the middle, and the bar ends at 216.
const COMPASS_BESIDE: f32 = 700.0;

/// Where the compass stands in a window `width` points wide: at the top, or under the words at the top
/// right where it would be written over the health bar (BUG-NEW-22).
fn compass_top(width: f32) -> f32 {
    if width < COMPASS_BESIDE { TOP_RIGHT_ENDS } else { 20.0 }
}

/// Where the words under the health bar start, in a window `width` points wide: at `y`, or under the
/// right-hand words where the two would cross (BUG-NEW-18: the quest was written over the power), and
/// under the compass and its line (`compass_ends`) where that stands there too.
fn words_top(width: f32, y: f32, compass_ends: f32) -> f32 {
    let y = if width < TOP_WORDS_BESIDE { y.max(TOP_RIGHT_ENDS) } else { y };
    if width < COMPASS_BESIDE { y.max(compass_ends) } else { y }
}

/// Where the room card's lowest line stands (the bottom of its text) and how wide its lines may be, points:
/// a gap above the chat feed's block when the feed is drawn (`feed`), else the corner, where it always
/// stood, beside the hotbar (its slots begin at `hotbar_left`) where there is room for it, over it where not.
pub(crate) fn room_card_place(screen: Rect, feed: Option<Rect>, hotbar_left: Option<f32>) -> (f32, f32) {
    let wide = screen.width() - 2.0 * ROOM_CARD_X;
    let beside = hotbar_left.map_or(wide, |slots| slots - screen.left() - 2.0 * ROOM_CARD_X);
    match feed {
        Some(f) => (f.top() - ROOM_CARD_GAP, wide),
        None if beside >= CHAT_FEED_WIDTH || hotbar_left.is_none() => (screen.bottom() - 14.0, beside),
        None => (hotbar_top(screen) - 10.0, wide),
    }
}

/// The room card: the room's name, its purpose and its "Here: ..." actions, laid upward from
/// `base` (the bottom of the lowest line) at the pitches the card always had. A line the room
/// lacks takes no room (the name no longer floats over an empty purpose), and a room with no name
/// draws nothing. A line longer than `wide` goes on below itself (BUG-NEW-22: in a narrow window it ran
/// out at the edge).
fn paint_room_card(painter: &egui::Painter, theme: &Theme, room: &humanity_ship::room_types::RoomBounds, base: Pos2, wide: f32) {
    if room.display_name.is_empty() {
        return;
    }
    let mut y = base.y;
    if !room.actions.is_empty() {
        let here = humanity_core::i18n::tf("hud.room_here", &[("actions", &room.actions.join("  /  "))]);
        y -= look::words_up(painter, Pos2::new(base.x, y), &here, 10.0, theme.text_muted(), wide).max(16.0);
    }
    if !room.purpose.is_empty() {
        y -= look::words_up(painter, Pos2::new(base.x, y), &room.purpose, 11.0, theme.text_secondary(), wide).max(18.0);
    }
    text_shadowed(painter, Pos2::new(base.x, y), Align2::LEFT_BOTTOM, &room.display_name, 15.0, theme.text_primary());
}

/// `text_shadowed` for a styled line: `outline` is the same job laid out in
/// the ink of the words' edge (see the chat feed), stamped all round, then `job`
/// on top, top-left at `pos`.
fn job_shadowed(
    painter: &egui::Painter,
    pos: Pos2,
    job: egui::text::LayoutJob,
    outline: egui::text::LayoutJob,
) {
    let outline = painter.layout_job(outline);
    let (ways, ink) = look::edge(&crate::gui::theme::game_look::GameLook::of(painter.ctx()));
    for way in ways {
        painter.galley(pos + way, outline.clone(), ink);
    }
    painter.galley(pos, painter.layout_job(job), ink);
}

//// Which of the edited body's walls the build editor's dimension overlay labels, storey by storey:
/// (the storey's floor and top, body-local metres; the indices into `hs.walls` of the walls it
/// labels there). With the editor open (`editing`) on a body of several storeys, the one storey it
/// works on (`chosen`, kept in range), with every wall standing in it (`wall_in_storey`, a wall
/// rising through it from below included): the cut-away hides the storeys above, and the labels,
/// painted over everything, must not float over what it hides, nor over the storeys below, which
/// the floor being edited covers. Otherwise (the overlay in play, or one storey) every storey, each
/// wall with the storey its base is on. Increment 7 follow-ups, 2026-10-21: every wall was
/// labelled on the ground, an upstairs wall's length and corners too, and its doors at their
/// height over the ground rather than over their own floor.
pub(crate) fn overlay_storeys(
    hs: &humanity_ship::home_structure::HomeStructure,
    editing: bool,
    chosen: usize,
) -> Vec<(humanity_ship::home_structure::Storey, Vec<usize>)> {
    use humanity_ship::home_structure::{storey_index, wall_in_storey};
    let storeys = hs.storeys();
    if editing && storeys.len() > 1 {
        let k = chosen.min(storeys.len() - 1);
        let walls = (0..hs.walls.len()).filter(|&i| wall_in_storey(&storeys, &hs.walls[i], k)).collect();
        return vec![(storeys[k], walls)];
    }
    storeys
        .iter()
        .enumerate()
        .map(|(k, s)| (*s, (0..hs.walls.len()).filter(|&i| storey_index(&storeys, hs.walls[i].base) == k).collect()))
        .collect()
}

/// Build-mode CAD dimension overlay (v0.545): each interior wall's length at its midpoint, the angle
/// where two walls meet at a corner, and -- while drawing -- a live length readout by the cursor.
/// Paint-only, reusing world_to_screen + text_shadowed. Only drawn in the construction editor.
/// Storey by storey since the increment 7 follow-ups (`overlay_storeys`): each label stands on
/// its own floor, and with the editor on one storey of several only that storey is labelled.
pub fn draw_construction_overlay(ctx: &egui::Context, theme: &Theme, state: &GuiState, view_proj: Mat4) {
    let Some(hs) = humanity_ship::ship_structure::zone_body(&state.build.ship_structure, state.build.construction_zone) else { return };
    // The ACTIVE zone's world origin (v0.754): body coords are zone-local, labels paint in world.
    let zo = humanity_ship::ship_structure::zone_origin(&state.build.ship_structure, state.build.construction_zone);
    let screen = ctx.content_rect();
    let groups = overlay_storeys(hs, state.build.construction_active, state.build.construction_storeys.chosen);
    let norm = |dx: f32, dz: f32| -> Option<(f32, f32)> {
        let l = (dx * dx + dz * dz).sqrt();
        if l > 1e-4 { Some((dx / l, dz / l)) } else { None }
    };
    // Paint-ONLY layer (v0.548): a layer_painter, NOT an interactable Area. An Area -- even
    // non-interactable -- registers a full-screen region under the pointer that makes
    // wants_pointer_input read false over the editor's side panels, so their clicks route to the
    // camera instead (the "panel shows but won't click" regression). A layer_painter only paints and
    // never participates in input routing. (`p` owns it; `painter` is a ref so the body is unchanged.)
    // Part of the world's own picture (41+, gui/layers.rs): under every panel and popup.
    let p = layers::painter(ctx, egui::Id::unique("construction_dim_overlay"), layers::Layer::Page);
    let painter = &p;
    for (storey, walls) in &groups {
        let floor = storey.floor;
        // Each interior wall's length at the BOTTOM middle of the wall (v0.559, by the floor like
        // the gizmo orb -- was mid-wall height), on its storey's floor.
        for &i in walls {
            let wall = &hs.walls[i];
            let mid = Vec3::new((wall.a.0 + wall.b.0) * 0.5, floor + 0.06, (wall.a.1 + wall.b.1) * 0.5) + zo;
            let len = ((wall.b.0 - wall.a.0).powi(2) + (wall.b.1 - wall.a.1).powi(2)).sqrt();
            let col = if state.build.construction_wall_selected == Some(i) { theme.accent() } else { theme.text_primary() };
            if let Some(sp) = world_to_screen(mid, view_proj, screen) {
                text_shadowed(painter, sp, Align2::CENTER_CENTER, &format!("{len:.2} m"), 13.0, col);
            }
        }
        // Pie-slice angles at each corner (v0.551): the angle of EACH slice between consecutive
        // walls (sorted by heading), labelled ON THE GROUND at the slice's midpoint -- so a join
        // of 2+ walls shows ALL its angles, not just one, and the number sits in the slice it
        // measures instead of on the (confusing) wall edge. Pairs with the ground angle-ring.
        // Among this storey's walls only, on its floor.
        const RING_R: f32 = 1.1;
        let mut seen: Vec<(f32, f32)> = Vec::new();
        for &wi in walls {
            let wall = &hs.walls[wi];
            for c in [wall.a, wall.b] {
                if seen.iter().any(|s| (s.0 - c.0).abs() < 0.05 && (s.1 - c.1).abs() < 0.05) {
                    continue;
                }
                seen.push(c);
                let mut headings: Vec<f32> = Vec::new();
                for &wj in walls {
                    let w = &hs.walls[wj];
                    if (w.a.0 - c.0).abs() < 0.05 && (w.a.1 - c.1).abs() < 0.05 {
                        headings.push((w.b.1 - c.1).atan2(w.b.0 - c.0));
                    }
                    if (w.b.0 - c.0).abs() < 0.05 && (w.b.1 - c.1).abs() < 0.05 {
                        headings.push((w.a.1 - c.1).atan2(w.a.0 - c.0));
                    }
                }
                // Also count the box HULL edges at this corner (v0.555): when an interior wall
                // ends ON the fixed perimeter, show the angle it makes with the hull on each side
                // (the hull was invisible to the angle math before, so hull joins showed nothing).
                let (bw, bd) = (hs.width, hs.depth);
                let he = 0.05;
                if c.1.abs() < he || (c.1 - bd).abs() < he {
                    if c.0 < bw - he { headings.push(0.0); }
                    if c.0 > he { headings.push(std::f32::consts::PI); }
                }
                if c.0.abs() < he || (c.0 - bw).abs() < he {
                    if c.1 < bd - he { headings.push(std::f32::consts::FRAC_PI_2); }
                    if c.1 > he { headings.push(-std::f32::consts::FRAC_PI_2); }
                }
                if headings.len() < 2 {
                    continue;
                }
                headings.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let nh = headings.len();
                for i in 0..nh {
                    let a0 = headings[i];
                    let a1 = if i + 1 < nh { headings[i + 1] } else { headings[0] + std::f32::consts::TAU };
                    let slice = a1 - a0;
                    if slice < 0.02 {
                        continue;
                    }
                    let mid = a0 + slice * 0.5;
                    let world = Vec3::new(c.0 + mid.cos() * RING_R * 0.62, floor + 0.12, c.1 + mid.sin() * RING_R * 0.62) + zo;
                    // Drop labels that fall outside the box footprint (e.g. the exterior slice at a
                    // hull join) so only the meaningful in-room angles show.
                    if world.x < zo.x - 0.3 || world.x > zo.x + bw + 0.3 || world.z < zo.z - 0.3 || world.z > zo.z + bd + 0.3 {
                        continue;
                    }
                    if let Some(sp) = world_to_screen(world, view_proj, screen) {
                        text_shadowed(painter, sp, Align2::CENTER_CENTER, &tf("hud.angle", &[("n", &format!("{:.0}", slice.to_degrees()))]), 12.0, theme.warning());
                    }
                }
            }
        }
        // Feature distances (v0.547): on the SELECTED wall, the clear GAP in each span between
        // the wall ends + the openings (so you can place a door exactly N m from a window / wall
        // end). Labelled near the floor at each gap's midpoint.
        if let Some(sel) = state.build.construction_wall_selected.filter(|s| walls.contains(s)) {
            let wall = &hs.walls[sel];
            if !wall.openings.is_empty() {
                let (ax, az) = wall.a;
                let (dx, dz) = (wall.b.0 - ax, wall.b.1 - az);
                let len = (dx * dx + dz * dz).sqrt();
                if let Some((ux, uz)) = norm(dx, dz).filter(|_| len > 1e-4) {
                    let mut ivals: Vec<(f32, f32)> = wall
                        .openings
                        .iter()
                        .map(|o| (o.at.clamp(0.0, len), (o.at + o.width).clamp(0.0, len)))
                        .collect();
                    ivals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                    let mut cursor = 0.0f32;
                    for (s, e) in ivals.iter().chain(std::iter::once(&(len, len))) {
                        let gap = s - cursor;
                        if gap > 0.05 {
                            let mid = cursor + gap * 0.5;
                            let world = Vec3::new(ax + ux * mid, floor + 0.35, az + uz * mid) + zo;
                            if let Some(sp) = world_to_screen(world, view_proj, screen) {
                                text_shadowed(painter, sp, Align2::CENTER_CENTER, &format!("{gap:.2} m"), 11.0, theme.text_secondary());
                            }
                        }
                        cursor = e.max(cursor);
                    }
                }
            }
        }
        // Door / window LABELS (v0.554): each opening's style + lock state, floating at the
        // opening so you can read what every door is at a glance (the operator's "text on doors").
        // An opening's sill is measured from its wall's base; only those on this storey.
        for &wi in walls {
            let wall = &hs.walls[wi];
            let (ax, az) = wall.a;
            let (wdx, wdz) = (wall.b.0 - ax, wall.b.1 - az);
            let wlen = (wdx * wdx + wdz * wdz).sqrt();
            if wlen < 1e-4 {
                continue;
            }
            let (ux, uz) = (wdx / wlen, wdz / wlen);
            for op in &wall.openings {
                let bottom = wall.base + op.sill;
                if bottom < storey.floor - humanity_ship::home_structure::STOREY_EPS || bottom >= storey.top {
                    continue;
                }
                let s = op.at + op.width * 0.5;
                let world = Vec3::new(ax + ux * s, bottom + op.height * 0.5, az + uz * s) + zo;
                if let Some(sp) = world_to_screen(world, view_proj, screen) {
                    let label = if op.locked { tf("hud.opening_locked", &[("door", &op.style)]) } else { op.style.to_string() };
                    text_shadowed(painter, sp, Align2::CENTER_CENTER, &label, 11.0, theme.text_primary());
                }
            }
        }
    }
    // Live readout while drawing: the pending segment length by the cursor, mid-way up the storey
    // being drawn on (the body's middle with one storey).
    if let (Some(s), Some(cur)) = (state.build.construction_wall_start, state.build.construction_cursor_world) {
        let len = ((cur.0 - s.0).powi(2) + (cur.1 - s.1).powi(2)).sqrt();
        let y = groups.first().filter(|_| groups.len() == 1).map_or(hs.height * 0.5, |(st, _)| (st.floor + st.top) * 0.5);
        if let Some(sp) = world_to_screen(Vec3::new(cur.0, y, cur.1) + zo, view_proj, screen) {
            text_shadowed(painter, sp + Vec2::new(22.0, -14.0), Align2::LEFT_CENTER, &format!("{len:.2} m"), 15.0, theme.accent());
        }
    }
}

// Color a stat readout by its status.
fn stat_status_color(status: &str, theme: &Theme) -> Color32 {
    match status {
        "ok" => theme.success(),
        "warn" | "low" => theme.warning(),
        "off" => theme.danger(),
        _ => theme.text_secondary(),
    }
}

/// The expanded machine info card: a name header plus clean two-column stat rows
/// (kind on the left colored by status, value on the right). v0.428; icons replace the
/// kind text in a later pass.
const CARD_ROW_H: f32 = 15.0;
const CARD_PAD: f32 = 7.0;
const CARD_W: f32 = 150.0;

/// Does a machine within card distance show its whole card? Yes when it is the one being looked at,
/// when it reports something, and when it has no lines at all (a card that is only its name, as such
/// machines always had); NOT when its only line is its model's credit ("Model: NVIDIA SimReady
/// Assets, CC BY 4.0", `engine::home_meshes::build_machine_bodies`). A kitchen of small things (a mug,
/// a bowl, a knife, a kettle) drew a card each, a wall of overlapping cards over the counter (the
/// home-kitchen-noon capture, 2026-11-09). Those show their name until looked at, and the card with
/// the credit then: where the object is met.
fn card_at_walk_up(label: &crate::gui::MachineLabel, is_target: bool) -> bool {
    is_target || label.stats.is_empty() || label.stats.iter().any(|s| s.kind != "credit")
}

fn machine_card_size(label: &crate::gui::MachineLabel) -> Vec2 {
    let h = CARD_PAD * 2.0 + CARD_ROW_H * (1.0 + label.stats.len() as f32) + 2.0;
    Vec2::new(CARD_W, h)
}

/// Where the card of a machine whose dot is at `anchor` may stand: just right of it, or just left.
fn machine_card_rects(painter: &egui::Painter, anchor: Pos2, label: &crate::gui::MachineLabel) -> [Rect; 2] {
    let size = machine_card_size_in(painter, label);
    [anchor.x + 12.0, anchor.x - 12.0 - size.x].map(|x| Rect::from_min_size(Pos2::new(x, anchor.y - size.y * 0.5), size))
}

/// The card's size as drawn: `machine_card_size`'s height, and wide enough for its name and its
/// longest stat line at the card's fonts (a SimReady credit line or a plain-box line is wider than
/// `CARD_W`, and the values are right-aligned, so a narrow card let them run off its left edge).
fn machine_card_size_in(painter: &egui::Painter, label: &crate::gui::MachineLabel) -> Vec2 {
    let base = machine_card_size(label);
    let width = |s: &str, size: f32| painter.layout_no_wrap(s.to_string(), FontId::proportional(size), Color32::WHITE).size().x;
    let name = width(&label.name, 13.0);
    let stat = label.stats.iter().map(|s| width(&s.value, 11.0) + 18.0).fold(0.0_f32, f32::max);
    Vec2::new(base.x.max(name.max(stat) + CARD_PAD * 2.0), base.y)
}

/// Draw the card body (background, name header, two-column stat rows) into `card`.
/// `pinned` gives it an accent border (the E-opened station).
fn draw_machine_card_body(painter: &egui::Painter, theme: &Theme, card: Rect, label: &crate::gui::MachineLabel, pinned: bool) {
    look::card(painter, theme, card, pinned);
    let mut y = card.top() + CARD_PAD;
    painter.text(Pos2::new(card.left() + CARD_PAD, y), Align2::LEFT_TOP, &label.name, FontId::proportional(13.0), Color32::WHITE);
    y += CARD_ROW_H + 3.0;
    for s in &label.stats {
        let color = stat_status_color(&s.status, theme);
        let icon_rect = Rect::from_min_size(Pos2::new(card.left() + CARD_PAD, y), Vec2::splat(12.0));
        paint_stat_icon(painter, icon_rect, &s.kind, color);
        painter.text(Pos2::new(card.right() - CARD_PAD, y + 0.5), Align2::RIGHT_TOP, &s.value, FontId::proportional(11.0), theme.text_secondary());
        y += CARD_ROW_H;
    }
}

/// Interactive auto-recipe dropdown under the pinned machine card (v0.725,
/// info-window overhaul part 2 — the assembler's infinite-of-X vehicle
/// selector). SEPARATE from the paint-only HUD layer: that Area is
/// `.interactable(false)` and takes `&GuiState`, so this selector is its own
/// interactable Area with `&mut` — the pick, like the keep target, the switch
/// and the thermostat under it, goes to the one judge
/// (`GuiState.homes.home_acts`, companion play rung 2), which applies it to the
/// machine. Options are same-station recipes.csv rows (published per frame by
/// engine/frame_cards.rs).
pub fn draw_machine_recipe_selector(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(i) = state.build.selected_machine else { return };
    // Show whenever the machine HAS an auto recipe (even a single option) —
    // seeing WHAT the machine builds matters as much as switching it, and a
    // one-option dropdown still tells you that (v0.730; was >= 2) — OR when
    // it's a container holding something (Take, v0.731) — OR when the player
    // carries something an EMPTY vessel accepts (Store, v0.733: the genset
    // drum starts empty; without this the deposit path would be unreachable).
    if state.build.machine_card_recipe_options.is_empty()
        && state.homes.home_acts.card.is_none()
        && state.build.machine_card_container.is_none()
        && state.build.machine_card_storable.is_empty()
        && state.build.machine_card_container_note.is_none()
        && state.build.machine_card_fluid_actions.is_empty()
        && !state.build.machine_card_stores
        && !state.build.machine_card_meal
    {
        return;
    }
    // Card geometry mirrors the pinned card draw (now screen-centered, upper
    // third) so the selector sits right underneath the "[E] close" footer.
    let Some(card_h) = state.build.machine_labels.get(i).map(|l| machine_card_size(l).y) else { return };
    let screen = ctx.content_rect();
    let sel_pos = Pos2::new(
        screen.center().x - CARD_W * 0.5,
        screen.top() + screen.height() * 0.22 + card_h + 20.0,
    );
    let cur_id = state.build.machine_card_recipe.clone().unwrap_or_default();
    layers::area(ctx, egui::Id::unique("machine_recipe_selector"), layers::Layer::PageFloat)
        .fixed_pos(sel_pos)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                // What the machine makes, its keep target, its switch and its thermostat: the same
                // controls as Your home's, each sent through the one judge (companion play rung 2,
                // gui/home_acts.rs), never written onto the machine here.
                use crate::gui::home_acts::{self, Surface};
                if !state.build.machine_card_recipe_options.is_empty() {
                    let options = state.build.machine_card_recipe_options.clone();
                    if let Some(picked) = home_acts::recipe_control(ui, theme, "card", &cur_id, &options) {
                        if let Some(card) = state.homes.home_acts.card.clone() {
                            let keep = card.controls.makes.as_ref().and_then(|(_, k)| *k);
                            let machines = humanity_systems::home_actions::Machines::Ids(vec![card.machine]);
                            state.homes.home_acts.send(Surface::Card, humanity_systems::home_actions::Act::Makes { machines, recipe: picked, keep }, None);
                        }
                    }
                }
                home_acts::draw_card_controls(ui, theme, state);
                // Container contents + Take (v0.731): deposits can be automatic
                // (harvest surplus routes in), this is the withdraw path.
                if let Some((id, name, qty)) = state.build.machine_card_container.clone() {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(tf("hud.vessel_holds", &[("n", &humanity_core::amount::badge(&id, qty)), ("item", &name)]))
                                .size(theme.font_size_small)
                                .color(theme.text_primary()),
                        );
                        if crate::gui::widgets::Button::secondary(t("hud.vessel_take"))
                            .tooltip(t("hud.vessel_take_hint"))
                            .show(ui, theme)
                        {
                            state.build.machine_card_take_pending = true;
                        }
                    });
                }
                // What the vessel remembers (2026-09-26): residue that must be
                // cleaned before it holds anything else, or a toxic history
                // that bars food and drinking water for good.
                if let Some(note) = state.build.machine_card_container_note.clone() {
                    ui.label(
                        RichText::new(note)
                            .size(theme.font_size_small)
                            .color(theme.warning()),
                    );
                }
                if state.build.machine_card_can_clean
                    && crate::gui::widgets::Button::secondary(t("hud.vessel_clean"))
                        .tooltip(t("hud.vessel_clean_hint"))
                        .show(ui, theme)
                {
                    state.build.machine_card_clean_pending = true;
                }
                // Fill and pour at a water tank (2026-09-26): the vessels the
                // player carries, filled from this tank or emptied into it.
                // The tank is named with the action (the frame's bridges carry it out,
                // engine/frame_sim_requests.rs, the way a soak routine's Fill goes).
                let tank = state.build.machine_labels.get(i).map(|l| l.machine_id.clone());
                for (key, label, tip) in state.build.machine_card_fluid_actions.clone() {
                    if crate::gui::widgets::Button::secondary(&label).tooltip(&tip).show(ui, theme) {
                        if let Some(tank) = &tank {
                            state.build.machine_card_fluid_pending = Some((tank.clone(), key));
                        }
                    }
                }
                // Store (v0.733): per-item deposit buttons for compatible pack
                // items — how refined fuel gets from the pack into the genset
                // drum. Only accepted classes are listed, so a wrong-class
                // deposit (and its vessel damage) can't happen from here.
                let storable = state.build.machine_card_storable.clone();
                for (id, name, qty) in storable {
                    ui.horizontal(|ui| {
                        if crate::gui::widgets::Button::secondary(&tf("hud.vessel_store", &[("n", &humanity_core::amount::badge(&id, qty)), ("item", &name)]))
                            .tooltip(t("hud.vessel_store_hint"))
                            .show(ui, theme)
                        {
                            state.build.machine_card_store_pending = Some(id.clone());
                        }
                    });
                }
                // The ship's stores (pages/ship_stores.rs): what they keep, and what they take back.
                if state.build.machine_card_stores {
                    if crate::gui::widgets::Button::primary(t("talk.stores")).hint("talk.stores_hint").show(ui, theme) {
                        state.acting.stores_open = true;
                        state.acting.stores_status.clear();
                    }
                }
                // The mess hall's serving counter (ship homes increment 6): a free crew meal
                // and drinking water; engine/mess_hall.rs carries out the ask this frame.
                if state.build.machine_card_meal {
                    draw_counter_actions(ui, theme, state);
                }
            });
        });
}

/// The counter's meal line for where the player is: in a server's shared world the server counts
/// the meal, away from one this computer does.
pub fn counter_meal_line(in_shared_world: bool) -> &'static str {
    if in_shared_world {
        t("hud.counter_meal_shared")
    } else {
        t("hud.counter_meal_here")
    }
}

/// Take a meal and Fill your bottles, each with its line, and the last result.
fn draw_counter_actions(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.vertical(|ui| {
        ui.set_max_width(300.0);
        if crate::gui::widgets::Button::primary(t("fleet.take_meal")).tooltip(t("hud.counter_meal_hint")).show(ui, theme) {
            state.homes.fleet.counter_ask = Some(crate::gui::pages::fleet_ledger::CounterAsk::Meal);
        }
        ui.label(RichText::new(counter_meal_line(state.world_people.copresence_active)).size(theme.font_size_small).color(theme.text_muted()));
        if crate::gui::widgets::Button::secondary(t("hud.counter_fill")).tooltip(t("hud.counter_fill_hint")).show(ui, theme) {
            state.homes.fleet.counter_ask = Some(crate::gui::pages::fleet_ledger::CounterAsk::Water);
        }
        ui.label(RichText::new(t("hud.counter_water")).size(theme.font_size_small).color(theme.text_muted()));
        if !state.homes.fleet.counter_status.is_empty() {
            ui.label(RichText::new(state.homes.fleet.counter_status.clone()).size(theme.font_size_small).color(theme.accent()));
        }
    });
}

/// Walk-up NPC talk card (v0.797, operator: "I can't interact with NPCs at all"; since rung 3 of
/// docs/design/embeddable-ai.md, 2026-11-12, the card the operator approved on 2026-11-11):
/// gui/talk/card.rs draws it, with the written choices of data/npc/talk.ron and, with AI installed
/// and chosen, the "Say anything" box.
pub fn draw_npc_talk_card(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    crate::gui::talk::card::draw(ctx, theme, state);
}

/// Floating card next to a machine's screen dot.
fn draw_machine_card(painter: &egui::Painter, theme: &Theme, anchor: Pos2, card: Rect, label: &crate::gui::MachineLabel) {
    draw_machine_card_body(painter, theme, card, label, false);
    // A connector tick from the dot to the card, whichever side it stands.
    let (from, to) = if card.left() > anchor.x { (4.0, card.left()) } else { (-4.0, card.right()) };
    painter.line_segment([anchor + Vec2::new(from, 0.0), Pos2::new(to, anchor.y)], egui::Stroke::new(1.0_f32, crate::gui::theme::translucent(egui::Color32::WHITE, 70)));
}

/// Map a stat kind to its painted icon, drawn in `color` (the status color).
fn paint_stat_icon(painter: &egui::Painter, rect: Rect, kind: &str, color: Color32) {
    use crate::gui::widgets::icons;
    match kind {
        "power" => icons::paint_bolt(painter, rect, color),
        "water" | "fuel" => icons::paint_droplet(painter, rect, color),
        "heat" => icons::paint_flame(painter, rect, color),
        "nutrient" => icons::paint_leaf(painter, rect, color),
        // "contents" = what's inside a typed container (v0.728) — same box
        // family as storage, reads as "the stuff in the box".
        // "model": the piece is drawn as its plain box (its model not installed or unreadable).
        "storage" | "contents" | "model" => icons::paint_box(painter, rect, color),
        "progress" => icons::paint_cog(painter, rect, color),
        _ => {
            painter.circle_filled(rect.center(), rect.width() * 0.22, color);
        }
    }
}

#[cfg(test)]
mod crosshair_tests {
    use super::crosshair_visible;
    use crate::gui::{GuiPage, GuiState};

    /// The dot follows the HUD switch, which is what movie mode turns off.
    ///
    /// Red check, run 2026-10-04 with the dot drawn on the world view
    /// whatever the HUD switch said (the lib.rs condition before this):
    /// "no crosshair while the HUD is hidden" failed. This checks the rule;
    /// that lib.rs draws the dot under it is checked by
    /// tests/engine_wiring_lint.rs (sky_and_lens_call_sites_use_their_shared_rules).
    #[test]
    fn the_crosshair_hides_with_the_hud() {
        let mut s = GuiState::default();
        s.shell.active_page = GuiPage::None;
        s.world.show_hud = true;
        assert!(crosshair_visible(&s), "the world view shows its crosshair");
        s.world.show_hud = false;
        assert!(!crosshair_visible(&s), "no crosshair while the HUD is hidden");
        s.world.show_hud = true;
        s.shell.active_page = GuiPage::Settings;
        assert!(!crosshair_visible(&s), "no crosshair over a page");
    }
}

#[cfg(test)]
mod room_card_tests {
    use super::room_at;
    use humanity_ship::room_types::RoomBounds;
    use glam::Vec3;

    /// The two-storey homestead's rooms as the HUD holds them (engine/world_load.rs builds
    /// `RoomBounds` the same way from `detect_rooms`), in the home's own coordinates. The frozen
    /// fixture (test_homes.rs) since 2026-12-18, the shipped homestead until then: its dining room
    /// under the bedroom is what these rules are read on.
    fn homestead_rooms() -> Vec<RoomBounds> {
        let design = humanity_ship::test_homes::two_storey_homestead();
        design
            .body
            .detect_rooms()
            .into_iter()
            .map(|r| RoomBounds {
                id: r.id.clone(),
                room_type: r.type_key().to_string(),
                min: r.center - r.dimensions * 0.5,
                max: r.center + r.dimensions * 0.5,
                display_name: r.label.clone(),
                purpose: String::new(),
                actions: Vec::new(),
                action_pages: Vec::new(),
                access: String::new(),
                fill: None,
            })
            .collect()
    }

    /// THE ROOM CARD NAMES THE ROOM BESIDE A WALL AND IN A DOORWAY (review of ship homes
    /// increment 7, item 3). A room's box comes from a 0.5 m grid that keeps every cell within
    /// half a cell (and half the wall) of a wall out of every room, so a body standing against a
    /// wall, as close as its 0.3 m radius lets it, or in a doorway, was in no box and the card
    /// went blank. It now names the nearest room on the eye's storey within `ROOM_EDGE_SLACK_M`:
    /// against the dining room's walls, the second bedroom's, the bedroom's upstairs, and in
    /// the doorway between the bedroom and the dressing room. Inside a room and far from every
    /// room nothing changed, and an eye over every room is still in none.
    ///
    /// Seen red first (2026-10-21) with `room_at` testing the boxes alone: "against the dining
    /// room's west wall" (left: None, right: Some("room-dining")).
    #[test]
    fn the_room_card_names_the_room_beside_a_wall_and_in_a_doorway() {
        let rooms = homestead_rooms();
        let at = |x: f32, y: f32, z: f32| room_at(&rooms, Vec3::new(x, y, z)).map(|r| r.id.as_str());
        assert_eq!(at(38.0, 1.7, 34.0), Some("room-dining"), "in the middle of the dining room");
        assert_eq!(at(38.0, 4.7, 34.0), Some("room-bedroom"), "in the middle of the bedroom over it");
        // Against the walls, as close as a body comes (0.3 m and half the wall from its line).
        assert_eq!(at(34.4, 1.7, 34.0), Some("room-dining"), "against the dining room's west wall");
        assert_eq!(at(41.6, 1.7, 34.0), Some("room-dining"), "against the dining room's east wall");
        assert_eq!(at(42.4, 1.7, 34.0), Some("room-bedroom-2"), "against the second bedroom's west wall");
        assert_eq!(at(41.6, 4.7, 32.0), Some("room-bedroom"), "against the bedroom's east wall, upstairs");
        // In the doorway between the bedroom and the dressing room (x 42, z 35.0..35.9).
        let door = at(42.0, 4.7, 35.45);
        assert!(matches!(door, Some("room-bedroom") | Some("room-dressing")), "in the bedroom's doorway: {door:?}");
        // Over every room, and outside the house, still none.
        assert_eq!(at(38.0, 9.5, 34.0), None, "over every room");
        assert_eq!(at(-5.0, 1.7, 34.0), None, "outside the house");
    }

    /// THE ROOM CARD NAMES THE ELEVATOR THE WHOLE RIDE (ship homes increment 7 follow-ups,
    /// 2026-10-21). On the shipped ship, the homestead's elevator (elevator-1 at (31, 26), its
    /// shaft 30.1 to 31.9 by 25.1 to 26.9, no slab over it upstairs): an eye in the car at every
    /// height of the ride, and anywhere in it at the top, is at the Elevator, whose card says where
    /// it stops and what a rider presses; stepping off at the top it is in the lift lobby; over
    /// the roof it is nowhere. The card was blank above 3 m: the shaft is in no upstairs room, and
    /// the lobby's box is too far from the car's middle for `ROOM_EDGE_SLACK_M`.
    ///
    /// Seen red first (2026-10-21) with the card picked by `room_at` alone, as it was: "in the car
    /// at 4.7 m" (left: None, right: Some("Elevator")); in the car at the bottom it named "Service
    /// way".
    ///
    /// Since 2026-12-18 on the frozen two-storey homestead's world (test_homes.rs), the shipped
    /// ship and homestead until then.
    #[test]
    fn the_room_card_names_the_elevator_the_whole_ride() {
        let ship = humanity_ship::test_homes::two_storey_ship();
        let o = ship.zones[ship.home_zone_index()].origin_vec();
        let rooms: Vec<RoomBounds> = ship
            .generate_meshes()
            .room_info
            .into_iter()
            .map(|r| RoomBounds {
                id: r.id.clone(),
                room_type: r.type_key().to_string(),
                min: r.center - r.dimensions * 0.5,
                max: r.center + r.dimensions * 0.5,
                display_name: r.label.clone(),
                purpose: String::new(),
                actions: Vec::new(),
                action_pages: Vec::new(),
                access: String::new(),
                fill: None,
            })
            .collect();
        let keys = humanity_core::input::bindings::Keybinds::default();
        let card = |x: f32, y: f32, z: f32| super::room_card_at(&rooms, Some(&ship), &keys, o + Vec3::new(x, y, z));
        let name = |x: f32, y: f32, z: f32| card(x, y, z).map(|r| r.display_name.clone());
        for y in [4.7, 3.2, 5.6, 1.7] {
            assert_eq!(name(31.0, y, 26.0).as_deref(), Some("Elevator"), "in the car at {y} m");
        }
        for (x, z) in [(30.3, 25.3), (31.7, 25.3), (30.3, 26.7), (31.7, 26.7)] {
            assert_eq!(name(x, 4.7, z).as_deref(), Some("Elevator"), "in the car at the top, at ({x}, {z})");
        }
        let c = card(31.0, 4.7, 26.0).expect("the elevator's card");
        assert_eq!(c.purpose, "Stops: Service way, Lift lobby", "where the elevator stops");
        assert_eq!(c.actions, vec!["Space up a floor".to_string(), "Left Shift down a floor".to_string()], "what a rider presses");
        assert_eq!(name(31.0, 4.7, 28.5).as_deref(), Some("Lift lobby"), "stepped off at the top");
        assert_eq!(name(31.0, 6.5, 26.0), None, "over the roof");
    }

    /// THE HOME'S LIFT IS NAMED AT BOTH ITS STOPS, EACH STOP BY ITS ZONE (2026-12-18): on the
    /// shipped ship with the home on r0-32-0, the lift stands in the home pod 18 m down and stops in the
    /// house, so its own body's storey ends at the pod's 3 m ceiling; in the car at the house the
    /// card still names it, and its stops read by their zones, since both their rooms are "Lift".
    ///
    /// Seen red 2026-12-18 with the card's own-storey top and its stops named by their rooms: "Stops:
    /// Lift, Warm greenhouse" (the house's stop is nearest the warm greenhouse, the pod's is its
    /// lift room); the house half holds the frame's top.
    #[test]
    fn the_home_lift_is_named_at_both_its_stops() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship on r0-32-0");
        let rooms: Vec<RoomBounds> = ship
            .generate_meshes()
            .room_info
            .into_iter()
            .map(|r| RoomBounds {
                id: r.id.clone(),
                room_type: r.type_key().to_string(),
                min: r.center - r.dimensions * 0.5,
                max: r.center + r.dimensions * 0.5,
                display_name: r.label.clone(),
                purpose: String::new(),
                actions: Vec::new(),
                action_pages: Vec::new(),
                access: String::new(),
                fill: None,
            })
            .collect();
        let lift = humanity_ship::lifts::lifts(&ship).into_iter().find(|l| l.key.0 == "pod-r0-32-0").expect("r0-32-0's pod lift");
        let keys = humanity_core::input::bindings::Keybinds::default();
        let card = |up: f32| super::room_card_at(&rooms, Some(&ship), &keys, lift.base + Vec3::new(0.0, up, 0.0));
        let pod = card(1.7).expect("in the car at the pod");
        let house = card(18.0 + 1.7).expect("in the car at the house");
        for c in [&pod, &house] {
            assert_eq!(c.display_name, "Home lift");
            assert_eq!(c.purpose, "Stops: Home pod, your home", "where the home's lift stops");
        }
    }
}

/// The build editor's storey view and the HUD's labels (ship homes increment 7 follow-ups,
/// 2026-10-21): what the cut-away hides, no label floats over.
#[cfg(test)]
mod walk_up_card_tests {
    use humanity_ship::machines::MachineStat;

    fn label(stats: &[(&str, &str)]) -> crate::gui::MachineLabel {
        crate::gui::MachineLabel {
            pos: glam::Vec3::ZERO,
            foot_y: 0.0,
            name: "Mug".into(),
            stats: stats.iter().map(|(k, v)| MachineStat { kind: k.to_string(), value: v.to_string(), status: "ok".into() }).collect(),
            room: String::new(),
            machine_id: "mug_1".into(),
            on_use: None,
        }
    }

    /// A PROP WHOSE ONLY LINE IS ITS MODEL CREDIT SHOWS ITS NAME UNTIL LOOKED AT: no card for a mug
    /// at walk-up distance, its card (with the credit) once the crosshair is on it; a machine that
    /// reports something, and one with no lines at all, keep their cards as before. Seen red
    /// 2026-11-09 with the old rule (every machine in card distance draws its card): "a credit-only
    /// prop shows only its name when not looked at".
    #[test]
    fn a_credit_only_prop_shows_its_card_only_when_looked_at() {
        let credit = [("credit", "Model: NVIDIA SimReady Assets, CC BY 4.0")];
        assert!(!super::card_at_walk_up(&label(&credit), false), "a credit-only prop shows only its name when not looked at");
        assert!(super::card_at_walk_up(&label(&credit), true), "looked at, it shows its card and the credit");
        assert!(super::card_at_walk_up(&label(&[("water", "-45 L/d"), credit[0]]), false), "a machine that reports something keeps its card");
        assert!(super::card_at_walk_up(&label(&[]), false), "a machine with no lines keeps its name card");
    }
}

#[cfg(test)]
mod cut_away_label_tests {
    use crate::gui::screen_surface::find_text_in_shapes;
    use crate::gui::GuiState;
    use glam::Vec3;

    /// The two-storey homestead's world, its home on r0-32-0 (test_homes.rs): the shipped ship until
    /// 2026-12-18, when the generated ship's one-storey home took its place; these rules need a
    /// home with an upstairs.
    fn shipped() -> humanity_ship::ship_structure::ShipStructure {
        humanity_ship::test_homes::two_storey_ship()
    }

    /// A machine's label as the world load makes it: its anchor 0.4 m over its top, its foot.
    fn label(name: &str, foot: Vec3, height: f32) -> crate::gui::MachineLabel {
        crate::gui::MachineLabel {
            pos: foot + Vec3::new(0.0, height + 0.4, 0.0),
            foot_y: foot.y,
            name: name.to_string(),
            stats: Vec::new(),
            room: String::new(),
            machine_id: name.to_string(),
            on_use: None,
        }
    }

    /// Two settle frames of the HUD alone, seen from `eye` looking at `target`; the second's shapes.
    fn hud_shapes(state: &GuiState, eye: Vec3, target: Vec3) -> Vec<egui::epaint::ClippedShape> {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let screen = egui::vec2(1280.0, 900.0);
        let view_proj = glam::camera::rh::proj::directx::perspective(60f32.to_radians(), screen.x / screen.y, 0.1, 500.0) * glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), screen)), ..Default::default() };
            shapes = ctx.run_pass(input, |ctx| super::draw(ctx, &theme, state, 0.0, view_proj, eye)).shapes;
        }
        shapes
    }

    /// THE HUD'S LABELS FOLLOW THE CUT-AWAY. On the shipped homestead, with the build editor on
    /// the ground storey (its cut-away takes the upper floor out, so a machine standing up there is
    /// not drawn), the label of a machine on the bedroom's floor is not drawn either, and one in the
    /// dining room under it is; with the editor on the upper storey (nothing is cut) and with it
    /// closed, both are. By the machine's foot, the rule the cut-away hides the machine by.
    ///
    /// Seen red first (2026-10-21) with the labels drawn whatever the cut, as they were: "the
    /// editor on the ground storey: the label of the machine upstairs floats over the cut-away".
    #[test]
    fn the_huds_labels_follow_the_cut_away() {
        let ship = shipped();
        let hz = ship.home_zone_index();
        let o = ship.zones[hz].origin_vec();
        let mut state = GuiState::default();
        state.build.machine_labels = vec![
            label("Upstairs bed", o + Vec3::new(37.0, 3.0, 34.0), 0.6),
            label("Dining table", o + Vec3::new(39.0, 0.0, 34.0), 0.8),
        ];
        state.build.ship_structure = Some(ship);
        state.build.construction_zone = hz;
        // Seen from 8 m away: this test is about the cut, not about how near a label shows.
        state.prefs.settings.label_reach = crate::gui::LabelReach { dot_m: 30.0, name_m: 20.0, card_m: 8.0 };
        let (eye, target) = (o + Vec3::new(38.0, 6.0, 40.0), o + Vec3::new(38.0, 2.5, 34.0));
        let drawn = |state: &GuiState| {
            let shapes = hud_shapes(state, eye, target);
            (find_text_in_shapes(&shapes, "Upstairs bed").is_some(), find_text_in_shapes(&shapes, "Dining table").is_some())
        };
        state.build.construction_active = true;
        state.build.construction_storeys.chosen = 0;
        let (up, down) = drawn(&state);
        assert!(!up, "the editor on the ground storey: the label of the machine upstairs floats over the cut-away");
        assert!(down, "the editor on the ground storey: the dining room's label is drawn");
        state.build.construction_storeys.chosen = 1;
        assert_eq!(drawn(&state), (true, true), "the editor on the upper storey cuts nothing");
        state.build.construction_active = false;
        assert_eq!(drawn(&state), (true, true), "the editor closed cuts nothing");
    }

    /// THE OVERLAY LABELS THE STOREY BEING EDITED, EACH WALL ON ITS FLOOR (`overlay_storeys`). On
    /// the shipped homestead's body (two storeys, its floor at 3.0): with the editor on the ground
    /// storey, no wall standing upstairs is labelled (the cut-away hides them, and the overlay's
    /// text is painted over everything); on the upper storey, no wall standing only downstairs is
    /// (the floor being edited covers them), every upstairs wall is, on the floor at 3.0; in play
    /// (the overlay with the editor closed) every wall is labelled once, on its own storey's floor.
    ///
    /// Seen red first (2026-10-21) with every wall labelled on the ground, as it was: "the editor on
    /// the ground storey labels 25 walls standing upstairs" (left: 25, right: 0).
    ///
    /// Since 2026-12-18 on the frozen two-storey homestead (test_homes.rs), the shipped one until then.
    #[test]
    fn the_overlay_labels_the_storey_being_edited() {
        let design = humanity_ship::test_homes::two_storey_homestead();
        let hs = &design.body;
        let storeys = hs.storeys();
        assert_eq!(storeys.len(), 2, "the homestead has two storeys");
        let up = storeys[1].floor;
        let upstairs: Vec<usize> = (0..hs.walls.len()).filter(|&i| hs.walls[i].base >= up - 0.01).collect();
        let below_only: Vec<usize> = (0..hs.walls.len()).filter(|&i| hs.walls[i].base + hs.walls[i].height <= up + 0.01).collect();
        assert!(upstairs.len() > 10 && below_only.len() > 10, "{} walls upstairs, {} below only", upstairs.len(), below_only.len());

        let ground = super::overlay_storeys(hs, true, 0);
        assert_eq!(ground.len(), 1, "the editor on the ground storey labels one storey");
        let wrong = upstairs.iter().filter(|i| ground[0].1.contains(i)).count();
        assert_eq!(wrong, 0, "the editor on the ground storey labels {wrong} walls standing upstairs");
        assert!(below_only.iter().all(|i| ground[0].1.contains(i)), "the editor on the ground storey labels every ground wall");

        let upper = super::overlay_storeys(hs, true, 1);
        assert_eq!(upper.len(), 1, "the editor on the upper storey labels one storey");
        assert!((upper[0].0.floor - up).abs() < 1e-5, "the upper storey's labels stand on its floor, at {}", upper[0].0.floor);
        let wrong = below_only.iter().filter(|i| upper[0].1.contains(i)).count();
        assert_eq!(wrong, 0, "the editor on the upper storey labels {wrong} walls standing only downstairs");
        assert!(upstairs.iter().all(|i| upper[0].1.contains(i)), "the editor on the upper storey labels every upstairs wall");

        let play = super::overlay_storeys(hs, false, 0);
        let mut all: Vec<usize> = play.iter().flat_map(|(_, w)| w.iter().copied()).collect();
        all.sort_unstable();
        assert_eq!(all, (0..hs.walls.len()).collect::<Vec<_>>(), "in play every wall is labelled once");
        for (storey, walls) in &play {
            for &i in walls {
                let base = hs.walls[i].base;
                assert!(base >= storey.floor - 0.01 && base < storey.top, "wall {i} (base {base}) labelled on the floor at {}", storey.floor);
            }
        }
    }
}

#[cfg(test)]
mod crew_label_tests {
    use super::*;

    #[test]
    fn close_range_shows_name_and_activity() {
        let got = crew_label_lines("Vex", "Taking reactor readings", 3.0);
        assert_eq!(
            got,
            Some(("Vex".to_string(), Some("Taking reactor readings".to_string())))
        );
    }

    #[test]
    fn mid_range_shows_name_only() {
        // Just past the activity radius: the chore line drops, the name stays.
        let got = crew_label_lines("Vex", "Taking reactor readings", CREW_ACTIVITY_DIST + 0.1);
        assert_eq!(got, Some(("Vex".to_string(), None)));
    }

    #[test]
    fn activity_boundary_is_inclusive() {
        let got = crew_label_lines("Vex", "Cleaning", CREW_ACTIVITY_DIST);
        assert_eq!(got, Some(("Vex".to_string(), Some("Cleaning".to_string()))));
    }

    #[test]
    fn beyond_name_range_shows_nothing() {
        assert_eq!(crew_label_lines("Vex", "Cleaning", CREW_NAME_DIST + 0.1), None);
        assert_eq!(crew_label_lines("Vex", "Cleaning", f32::NAN), None);
    }

    #[test]
    fn empty_name_or_activity_degrade_gracefully() {
        // Nameless NPC: no plate at all (never a floating activity with no owner).
        assert_eq!(crew_label_lines("", "Cleaning", 3.0), None);
        // Empty activity close up: name only, no blank second line.
        assert_eq!(crew_label_lines("Vex", "", 3.0), Some(("Vex".to_string(), None)));
    }

    #[test]
    fn long_activity_is_truncated_with_ellipsis() {
        let long = "Recalibrating the atmospheric scrubber intake manifold assembly unit";
        let (_, act) = crew_label_lines("Vex", long, 3.0).unwrap();
        let act = act.unwrap();
        assert!(act.ends_with("..."), "cut text must signal the cut: {act}");
        assert!(
            act.chars().count() <= CREW_ACTIVITY_MAX_CHARS,
            "stays within the cap: {} chars",
            act.chars().count()
        );
    }

    #[test]
    fn truncation_counts_chars_not_bytes() {
        // 60 multibyte chars (3 bytes each in UTF-8): byte-indexed slicing would panic
        // or split a codepoint; char-based truncation must stay well-formed.
        let s: String = std::iter::repeat('日').take(60).collect();
        let out = truncate_chars(&s, CREW_ACTIVITY_MAX_CHARS);
        assert!(out.ends_with("..."));
        assert!(out.chars().count() <= CREW_ACTIVITY_MAX_CHARS);
    }

    /// INDOORS THE LINE IS THE HOME'S AIR (2026-09-28). Sealed aboard, the
    /// line says the room's own temperature and still air, whatever the
    /// planet's weather is doing; outside, the weather line. Red check, run:
    /// returning `weather_line(w)` in both cases fails the first assertion.
    #[test]
    fn indoors_the_line_is_the_home_air_not_the_weather() {
        let w = sky("Clear", 22.0, (-4.0, 0.0), humanity_systems::precipitation::Falling::NONE, "");
        let mut v = vitals(90.0, 90.0, 90.0, 100.0, true, 36.8, 10.0);
        v.air_c = 20.0;
        assert_eq!(hud_weather_text(&v, &w), "Indoors 20C, still air");
        v.sealed = false;
        assert_eq!(hud_weather_text(&v, &w), weather_line(&w));
    }

    /// OUTSIDE, THE LINE SAYS WHAT THE AIR FEELS LIKE (2026-09-28) when the
    /// sun or a clear night sky moves it 2 C or more from the air's
    /// temperature. Red check, run: always returning `weather_line(w)`
    /// outside fails the first assertion.
    #[test]
    fn outside_the_line_says_what_the_air_feels_like() {
        let w = sky("Clear", 20.0, (0.0, 0.0), humanity_systems::precipitation::Falling::NONE, "");
        let mut v = vitals(90.0, 90.0, 90.0, 100.0, false, 36.8, 10.0);
        v.feels_c = 35.0;
        assert_eq!(hud_weather_text(&v, &w), format!("{}  feels 35C", weather_line(&w)));
        v.feels_c = 21.0;
        assert_eq!(hud_weather_text(&v, &w), weather_line(&w), "within 2 C, no note");
        v.feels_c = 14.0;
        assert!(hud_weather_text(&v, &w).ends_with("feels 14C"), "a clear night");
    }

    fn vitals(food: f32, water: f32, energy: f32, air: f32, sealed: bool, temp: f32, waste: f32) -> crate::gui::GuiVitals {
        crate::gui::GuiVitals {
            satiation: food,
            hydration: water,
            energy,
            oxygen: air,
            body_temp_c: temp,
            waste,
            satiation_max: 100.0,
            hydration_max: 100.0,
            energy_max: 100.0,
            oxygen_max: 100.0,
            waste_max: 100.0,
            sealed,
            breathing: sealed,
            air_c: 20.0,
            feels_c: 20.0,
            sheltered: false,
            shelter_note: String::new(),
            effects: Vec::new(),
            care: Vec::new(),
        }
    }

    fn labels(rows: &[VitalRow]) -> Vec<&'static str> {
        rows.iter().map(|r| r.label).collect()
    }

    /// WOUNDS AND ILLNESS ON THE HUD (2026-10-12, first-hour audit S8). A wound or an
    /// illness gets its own row in both non-Off modes, even on an otherwise healthy body,
    /// naming it and what helps in the data's few words, at its severity; Off, the simple
    /// mode, shows none. The rows come from the real effects through
    /// `wounds::care_lines`, so the shipped data's words are what the HUD says.
    ///
    /// Seen red with the care loop left out of `vital_rows`: "a bleeding player sees it
    /// on the HUD / left: [] / right: [\"Wound\"]".
    #[test]
    fn wounds_and_illness_get_a_row_naming_what_helps() {
        use crate::config::HudVitals;
        use humanity_core::ecs::components::StatusEffects;
        let reg = humanity_systems::status_effects::StatusEffectRegistry::from_csv(include_bytes!(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/status_effects.csv"
        )))
        .expect("status_effects.csv");
        let mut fine = vitals(90.0, 90.0, 90.0, 100.0, true, 36.8, 10.0);
        let mut fx = StatusEffects::default();
        fx.apply("bleeding", 300.0);
        fine.care = humanity_systems::wounds::care_lines(&fx, Some(&reg));
        let rows = vital_rows(&fine, HudVitals::WhenLow);
        assert_eq!(labels(&rows), vec!["Wound"], "a bleeding player sees it on the HUD");
        assert_eq!(rows[0].text, "Bleeding: a Bandage stops it");
        assert_eq!(rows[0].severity, 2, "bleeding is danger");
        assert!(vital_rows(&fine, HudVitals::Off).is_empty(), "Off is health only");

        fx.remove("bleeding");
        fx.apply("food_poisoning", 7_200.0);
        fine.care = humanity_systems::wounds::care_lines(&fx, Some(&reg));
        let rows = vital_rows(&fine, HudVitals::WhenLow);
        assert_eq!((labels(&rows), rows[0].text.as_str()), (vec!["Ill"], "Food Poisoning: drink while it lasts"));
    }

    /// The survival rows (2026-09-25). Always shows everything; When low
    /// shows only what needs attention (and nothing for a healthy player);
    /// Off shows nothing. Air shows whenever the player is exposed, even at
    /// full, because it runs out fastest; a cold body shows as danger.
    #[test]
    fn vital_rows_show_what_needs_attention() {
        use crate::config::HudVitals;
        let fine = vitals(90.0, 90.0, 90.0, 100.0, true, 36.8, 10.0);
        assert_eq!(labels(&vital_rows(&fine, HudVitals::Always)), vec!["Food", "Water", "Energy", "Air", "Body", "Waste"]);
        assert!(vital_rows(&fine, HudVitals::WhenLow).is_empty(), "a healthy player sees no bars");
        assert!(vital_rows(&fine, HudVitals::Off).is_empty());

        let thirsty = vitals(90.0, 20.0, 45.0, 100.0, true, 36.8, 80.0);
        let rows = vital_rows(&thirsty, HudVitals::WhenLow);
        assert_eq!(labels(&rows), vec!["Water", "Energy", "Waste"]);
        assert_eq!(rows[0].severity, 2, "20% water is danger");
        assert_eq!(rows[1].severity, 1, "45% energy is attention");
        assert_eq!(rows[2].severity, 2, "80% waste is past the 75% line where the unsanitary debuff starts");

        let exposed = vitals(90.0, 90.0, 90.0, 100.0, false, 34.5, 10.0);
        let rows = vital_rows(&exposed, HudVitals::WhenLow);
        assert_eq!(labels(&rows), vec!["Air", "Body"]);
        assert_eq!(rows[0].severity, 1, "exposed air is never shown as fine");
        assert_eq!(rows[1].severity, 2, "34.5 C is hypothermia");
        assert_eq!(rows[1].text, "34.5 °C");
        assert!(vital_rows(&exposed, HudVitals::Off).is_empty(), "Off is the simple mode: health only");

        // Outside in air that can be breathed (Earth's ground, 2026-09-28):
        // full air is not a warning. Red check, run: keying the Air row on
        // `sealed` again shows a yellow Air bar here and fails this.
        let mut on_earth = vitals(90.0, 90.0, 90.0, 100.0, false, 36.8, 10.0);
        on_earth.breathing = true;
        assert!(vital_rows(&on_earth, HudVitals::WhenLow).is_empty(), "breathable open air, full air: no bars");
        on_earth.oxygen = 40.0;
        let rows = vital_rows(&on_earth, HudVitals::WhenLow);
        assert_eq!((labels(&rows), rows[0].severity), (vec!["Air"], 1), "short of breath still shows: 40% air is attention");

        let unsynced = crate::gui::GuiVitals::default();
        assert!(vital_rows(&unsynced, HudVitals::Always).is_empty(), "no vitals yet, no rows");
    }

    /// The HUD says "Sheltered" outside under a built shelter (2026-09-27),
    /// and what is missing under a roof with too few walls; nothing in the
    /// open, nothing indoors, nothing in Off. Red check, run: without the
    /// Shelter row in `vital_rows` the first assertion fails.
    #[test]
    fn the_hud_says_sheltered_under_a_built_shelter() {
        use crate::config::HudVitals;
        let mut v = vitals(90.0, 90.0, 90.0, 100.0, false, 36.8, 10.0);
        v.sheltered = true;
        v.shelter_note = "Sheltered".into();
        let rows = vital_rows(&v, HudVitals::WhenLow);
        let row = rows.iter().find(|r| r.label == "Shelter").expect("a Shelter row outside under a roof");
        assert_eq!((row.text.as_str(), row.severity), ("Sheltered", 0));
        v.sheltered = false;
        v.shelter_note = "Out of the rain; 100% of the wind gets in".into();
        let rows = vital_rows(&v, HudVitals::WhenLow);
        assert_eq!(rows.iter().find(|r| r.label == "Shelter").map(|r| r.severity), Some(1), "the wind getting in needs attention");
        v.shelter_note.clear();
        assert!(!labels(&vital_rows(&v, HudVitals::Always)).contains(&"Shelter"), "the open: no line");
        let mut home = vitals(90.0, 90.0, 90.0, 100.0, true, 36.8, 10.0);
        home.shelter_note = "Sheltered".into();
        assert!(!labels(&vital_rows(&home, HudVitals::Always)).contains(&"Shelter"), "sealed indoors says Sealed elsewhere");
        assert!(vital_rows(&v, HudVitals::Off).is_empty());
    }

    fn sky(condition: &str, temp: f32, wind: (f32, f32), falling: humanity_systems::precipitation::Falling, event: &str) -> crate::gui::GuiWeather {
        crate::gui::GuiWeather {
            condition: condition.into(),
            intensity: falling.total(),
            temperature: temp,
            // The weather's own wind: the line must NOT read it.
            wind_speed: 2.0,
            wind_at_player: wind,
            falling,
            event: event.into(),
            warning: String::new(),
        }
    }

    /// THE HUD SAYS THE AIR THE PLAYER STANDS IN (2026-09-27): the
    /// temperature and the wind AT THE PLAYER (with the point it blows from),
    /// and whether it is raining or snowing there, including the mix inside
    /// the band, a storm's phase and an event's. Seen red: the line as it was
    /// (`{icon} {condition} {temp}C {wind_speed}m/s`, the weather's own 2 m/s
    /// and no phase) prints "❄ Snow -12C 2m/s" for the first case.
    #[test]
    fn the_weather_line_reads_the_air_at_the_player() {
        use humanity_systems::precipitation::Falling;
        let snowing = sky("Snow", -12.4, (-6.0, -6.0), Falling { rain: 0.0, snow: 0.7 }, "");
        assert_eq!(weather_line(&snowing), "❄ Snow -12C  wind 8 m/s from NE");
        let mixed = sky("Rain", 1.0, (0.0, 3.0), Falling { rain: 0.3, snow: 0.3 }, "");
        assert_eq!(weather_line(&mixed), "🌧 Rain and snow 1C  wind 3 m/s from S");
        let blizzard = sky("Storm", -3.0, (10.0, 0.0), Falling { rain: 0.05, snow: 0.9 }, "");
        assert_eq!(weather_line(&blizzard), "⛈ Storm, snow -3C  wind 10 m/s from W");
        let event = sky("Rain", 18.0, (0.2, 0.1), Falling { rain: 0.8, snow: 0.0 }, "Thunderstorm");
        assert_eq!(weather_line(&event), "🌧 Thunderstorm, rain 18C  calm");
        let trades = sky("Clear", 25.0, (-4.0, 1.0), Falling::NONE, "");
        assert_eq!(weather_line(&trades), "☀ Clear 25C  wind 4 m/s from E");
        // A Rain system over the world below, nothing falling on the player
        // (no air here): the condition's name, no phase.
        let dry_here = sky("Rain", 20.0, (2.0, 0.0), Falling::NONE, "");
        assert_eq!(weather_line(&dry_here), "🌧 Rain 20C  wind 2 m/s from W");
        assert_eq!((wind_from(0.0, -5.0), wind_from(5.0, 0.0), wind_from(-3.0, 3.0)), ("N", "W", "SE"));
    }

    /// WHO IS HERE: those whose names we may know, and how many more there are; a long list keeps the count.
    ///
    /// RED 2026-12-25 with each of: the nameless are not counted; they are not said; the count is cut off with the names.
    #[test]
    fn the_nameless_are_counted_not_named() {
        let here = |named: &[&str], more: usize| who_is_here(&named.iter().map(|n| n.to_string()).collect::<Vec<_>>(), more);
        assert_eq!([here(&["Ada"], 0), here(&["Ada", "Ben"], 1), here(&["Ada"], 12), here(&[], 1)], ["1 here: Ada", "3 here: Ada, Ben and 1 other", "13 here: Ada and 12 others", "1 here"]);
        let long = here(&["Somebody with a long name"; 9], 3);
        assert!(long.starts_with("12 here: Somebody") && long.ends_with("... and 3 others"), "{long}");
    }

    #[test]
    fn short_activity_is_untouched() {
        assert_eq!(truncate_chars("Watering the crops", 48), "Watering the crops");
    }
}

/// BUG-136: the HUD's overload line is DRAWN, not only composed. The text
/// itself is pinned in `systems::encumbrance`; this pins that the HUD paints
/// it, which a pure-function test cannot see.
#[cfg(test)]
mod carry_line_tests {
    use crate::gui::screen_surface::find_text_in_shapes;
    use crate::gui::GuiState;
    use humanity_systems::encumbrance::{evaluate, CarryInput, CarryMode, ONE_G_M_S2};

    /// Two settle frames of the HUD alone, returning the second's shapes.
    fn hud_shapes(state: &GuiState) -> Vec<egui::epaint::ClippedShape> {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 900.0))),
                ..Default::default()
            };
            let out = ctx.run_pass(input, |ctx| {
                super::draw(ctx, &theme, state, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO);
            });
            shapes = out.shapes;
        }
        shapes
    }

    /// Overloaded in the Realistic mode, the HUD says so and says why the
    /// walk is slow; under the limit it says nothing. Seen red with the
    /// HUD's draw block removed: "assertion `left == right` failed: the HUD
    /// draws the overload line; left: None, right: Some(\"Overloaded 60 / 50
    /// kg: walking at 80%, no jumping\")".
    #[test]
    fn the_hud_draws_the_overload_line_only_when_overloaded() {
        let mut state = GuiState::default();
        state.world.carry = evaluate(
            CarryInput { carried_kg: 60.0, capacity_kg: 50.0, ..CarryInput::default() },
            ONE_G_M_S2,
            CarryMode::Realistic,
        );
        let line = "Overloaded 60 / 50 kg: walking at 80%, no jumping";
        let found = find_text_in_shapes(&hud_shapes(&state), line);
        assert_eq!(found.map(|f| f.text).as_deref(), Some(line), "the HUD draws the overload line");
        state.world.carry = evaluate(
            CarryInput { carried_kg: 40.0, capacity_kg: 50.0, ..CarryInput::default() },
            ONE_G_M_S2,
            CarryMode::Realistic,
        );
        assert!(find_text_in_shapes(&hud_shapes(&state), "Overloaded").is_none(), "under the limit, no line");
    }
}

/// BUG-148 (the tracked marker) and BUG-149 (the movement line), read back
/// from the shapes the HUD actually paints, through the game's own camera.
#[cfg(test)]
mod marker_and_mode_tests {
    use crate::gui::screen_surface::find_text_in_shapes;
    use crate::gui::GuiState;
    use crate::renderer::camera::Camera;
    use glam::Vec3;

    /// The test screen, the size the other HUD tests use.
    const SCREEN: egui::Vec2 = egui::vec2(1280.0, 900.0);

    /// The gameplay camera as a player has it on the ground: its far plane is
    /// the Render distance setting, 500 m by default (config.rs, applied at
    /// boot by lib.rs's settings block), and its aspect is the screen's.
    fn ground_camera() -> Camera {
        let mut cam = Camera::new();
        cam.far = 500.0;
        cam.aspect = SCREEN.x / SCREEN.y;
        cam
    }

    /// Two settle frames of the HUD alone, drawn through `cam` exactly as
    /// lib.rs calls it (yaw, view-projection, position); the second frame's
    /// shapes.
    fn hud_shapes(state: &GuiState, cam: &Camera) -> Vec<egui::epaint::ClippedShape> {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), SCREEN)),
                ..Default::default()
            };
            let out = ctx.run_pass(input, |ctx| {
                super::draw(ctx, &theme, state, cam.yaw, cam.view_projection_matrix(), cam.position);
            });
            shapes = out.shapes;
        }
        shapes
    }

    /// Track the UHS Kintsugi at `pos` (render space, metres), as lib.rs
    /// does from the station's orbit each frame.
    fn track(state: &mut GuiState, pos: Vec3) {
        state.world.target_markers = vec![("UHS Kintsugi".to_string(), pos, pos.length() as f64)];
    }

    /// BUG-148: the tracked UHS Kintsugi, 36,000 km straight ahead of a
    /// player standing on the ground, draws its ring and its label with the
    /// distance, at the middle of the screen. The marker was projected
    /// through the camera's depth range, whose far plane is the Render
    /// distance (500 m by default, 2,000 m at most), so anything farther,
    /// which is every tracked station, was dropped.
    ///
    /// Seen red before the fix: "the tracked station draws its label: none
    /// was drawn" (the `expect` below panicked).
    #[test]
    fn a_tracked_station_36000_km_away_draws_its_marker() {
        let cam = ground_camera();
        let mut state = GuiState::default();
        track(&mut state, cam.forward() * 3.6e7);
        let found = find_text_in_shapes(&hud_shapes(&state, &cam), "UHS Kintsugi")
            .expect("the tracked station draws its label: none was drawn");
        assert_eq!(found.text, "UHS Kintsugi · 36,000 km", "the label says how far it is");
        // The label sits just right of the ring, which is at the screen's
        // middle because the station is dead ahead.
        let mid = SCREEN * 0.5;
        assert!(
            (found.rect.center().y - mid.y).abs() < 12.0
                && found.rect.left() > mid.x
                && found.rect.left() < mid.x + 40.0,
            "the marker is at the middle of the screen: label at {:?}",
            found.rect
        );
    }

    /// GUIDE ME ON THE SCREEN (Maps increment 4, rung 3): the guide's ring stands on the next turn, named
    /// for where it leads with the metres left along the way, and under that what comes next; on the last
    /// walk nothing comes next and nothing is said of it.
    ///
    /// Seen red 2026-12-22 with the leg not drawn: "what comes next is said".
    #[test]
    fn the_guide_marks_the_next_turn_and_says_what_comes_next() {
        use crate::gui::{Guide, GuideTo, GuideWay};
        let cam = ground_camera();
        let mut state = GuiState::default();
        let turn = cam.position + cam.forward() * 6.0;
        let way = |next: Option<&str>| Some(GuideWay { line: vec![cam.position, turn], left_m: 15.0, next: next.map(String::from) });
        let mut guide = Guide::to(GuideTo::Place("bench".into()), "Workbench".into());
        guide.mark = Some((turn, 15.0));
        guide.way = way(Some("Lift down to Your home pod, 18 s"));
        state.world.guide = Some(guide.clone());
        let shapes = hud_shapes(&state, &cam);
        let name = find_text_in_shapes(&shapes, "Workbench").expect("the guide's ring is named");
        assert_eq!(name.text, "Workbench · 15 m", "with the metres left along the way");
        let next = find_text_in_shapes(&shapes, "Next: Lift down to Your home pod, 18 s").expect("what comes next is said");
        assert!(next.rect.top() >= name.rect.bottom() - 2.0 && (next.rect.left() - name.rect.left()).abs() < 2.0, "under the name: {:?} under {:?}", next.rect, name.rect);
        guide.way = way(None);
        state.world.guide = Some(guide);
        assert!(find_text_in_shapes(&hud_shapes(&state, &cam), "Next:").is_none(), "nothing comes after the last walk");
    }

    /// THE GUIDE'S WORDS CAN BE READ (BUG-661, seen in the home pod on 2026-12-22): a machine beside the
    /// next turn leaves its card out while the card would lie under the guide's words, one off to the
    /// side keeps it, and with nothing guiding you both stand.
    ///
    /// Seen red 2026-12-22 with every card drawn: "the machine under them leaves its name out".
    #[test]
    fn a_machines_card_gives_way_to_the_guides_words() {
        use crate::gui::{Guide, GuideTo, MachineLabel};
        let cam = ground_camera();
        let mut state = GuiState::default();
        let turn = cam.position + cam.forward() * 6.0;
        let machine = |name: &str, pos: Vec3| MachineLabel { pos, foot_y: pos.y, name: name.into(), stats: Vec::new(), room: String::new(), machine_id: name.into(), on_use: None };
        state.build.machine_labels = vec![machine("Smelter", turn), machine("Workbench", turn - cam.right() * 4.0)];
        state.prefs.settings.label_reach = crate::gui::LabelReach { dot_m: 30.0, name_m: 20.0, card_m: 8.0 };
        let shapes = hud_shapes(&state, &cam);
        for name in ["Smelter", "Workbench"] {
            assert!(find_text_in_shapes(&shapes, name).is_some(), "{name} is named while nothing guides you");
        }
        let mut guide = Guide::to(GuideTo::Place("mess_hall".into()), "the mess hall".into());
        guide.mark = Some((turn, 421.0));
        state.world.guide = Some(guide);
        let shapes = hud_shapes(&state, &cam);
        assert!(find_text_in_shapes(&shapes, "the mess hall").is_some(), "the guide's words are drawn");
        assert!(find_text_in_shapes(&shapes, "Smelter").is_none(), "the machine under them leaves its name out");
        assert!(find_text_in_shapes(&shapes, "Workbench").is_some(), "one off to the side keeps it");
    }

    /// A ROOM STAYS QUIET UNTIL YOU HOLD TAB (operator, 2026-12-23): a machine 10 m away says nothing,
    /// and its name shows while Tab is held; one 2 m away is named without Tab.
    #[test]
    fn a_machine_is_named_up_close_and_from_further_while_tab_is_held() {
        use crate::gui::MachineLabel;
        let cam = ground_camera();
        let mut state = GuiState::default();
        let machine = |name: &str, m: f32, right: f32| {
            let pos = cam.position + cam.forward() * m + cam.right() * right;
            MachineLabel { pos, foot_y: pos.y, name: name.into(), stats: Vec::new(), room: String::new(), machine_id: name.into(), on_use: None }
        };
        state.build.machine_labels = vec![machine("Smelter", 10.0, 3.0), machine("Workbench", 2.0, -0.6)];
        let named = |state: &GuiState, name: &str| find_text_in_shapes(&hud_shapes(state, &cam), name).is_some();
        assert!(!named(&state, "Smelter"), "10 m away it says nothing");
        assert!(named(&state, "Workbench"), "2 m away it is named");
        state.chat.reveal_held = true;
        assert!(named(&state, "Smelter"), "and Tab names the far one");
    }

    /// THE ATTACK'S CARD CAN BE READ: a machine whose name or card would lie over it leaves that out, and
    /// one lower down keeps it. In the game the gun cabinet's own card lay over how to switch the gun on.
    /// RED 2026-12-23 with every name drawn, as it was.
    #[test]
    fn a_machines_card_gives_way_to_the_attacks() {
        use crate::gui::MachineLabel;
        let cam = ground_camera();
        let mut state = GuiState::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
        let up = |m: f32| cam.position + cam.forward() * 6.0 + Vec3::Y * m;
        let high = (0..90).map(|i| up(i as f32 * 0.1)).find(|p| super::world_to_screen(*p, cam.view_projection_matrix(), screen).is_some_and(|s| s.y < 110.0)).expect("a place under the card");
        let machine = |name: &str, pos: Vec3| MachineLabel { pos, foot_y: pos.y, name: name.into(), stats: Vec::new(), room: String::new(), machine_id: name.into(), on_use: None };
        state.build.machine_labels = vec![machine("Smelter", high), machine("Workbench", up(0.0))];
        state.prefs.settings.label_reach = crate::gui::LabelReach { dot_m: 30.0, name_m: 20.0, card_m: 8.0 };
        let shapes = hud_shapes(&state, &cam);
        assert!(["Smelter", "Workbench"].iter().all(|n| find_text_in_shapes(&shapes, n).is_some()), "both are named while there is no attack");
        state.world.attack = Some(super::attack::tests::view(humanity_systems::attacks::Stage::Warning, 300.0));
        let shapes = hud_shapes(&state, &cam);
        assert!(find_text_in_shapes(&shapes, "Something is moving.").is_some(), "the card is drawn");
        assert!(find_text_in_shapes(&shapes, "Smelter").is_none(), "the machine behind the card leaves its name out");
        assert!(find_text_in_shapes(&shapes, "Workbench").is_some(), "one lower down keeps it");
    }

    /// BUG-148: behind the player the marker is not lost. It is pinned to
    /// the screen's edge on the side to turn toward (here the right: the
    /// station is behind and to the right), with its label inside the
    /// screen.
    ///
    /// Seen red before the fix: "a station behind the player still draws
    /// its marker: none was drawn" (the `expect` below panicked).
    #[test]
    fn a_tracked_station_behind_the_player_is_pinned_to_the_screen_edge() {
        let cam = ground_camera();
        let mut state = GuiState::default();
        let behind_right = (-cam.forward() * 3.0 + cam.right()).normalize();
        track(&mut state, behind_right * 3.6e7);
        let found = find_text_in_shapes(&hud_shapes(&state, &cam), "UHS Kintsugi")
            .expect("a station behind the player still draws its marker: none was drawn");
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
        assert!(screen.contains_rect(found.rect), "the label is on screen: {:?}", found.rect);
        assert!(
            found.rect.center().x > SCREEN.x * 0.75,
            "on the right, the side to turn toward: label at {:?}",
            found.rect
        );
    }

    /// The movement line under the compass, as drawn: the text of whichever
    /// line starts with WALK or FLY, if any.
    fn movement_text(state: &GuiState, cam: &Camera) -> Option<String> {
        let shapes = hud_shapes(state, cam);
        let walk = find_text_in_shapes(&shapes, "WALK").filter(|f| f.text.starts_with("WALK"));
        let fly = find_text_in_shapes(&shapes, "FLY").filter(|f| f.text.starts_with("FLY"));
        match (walk, fly) {
            (Some(w), Some(f)) => panic!("both WALK and FLY drawn: {:?} and {:?}", w.text, f.text),
            (w, f) => w.or(f).map(|f| f.text),
        }
    }

    /// BUG-149: the HUD says what is true. On the ground with fly mode on
    /// and hover off, which is what the Dev page's Land and Travel leave
    /// behind, the line reads FLY: walls do not stop the player, there are
    /// no footsteps and the weather does not reach the body, although
    /// gravity still holds them down. Walking reads WALK, and the hover of
    /// the Cheats page's Fly mode reads FLY with its own note.
    ///
    /// Seen red before the fix: "fly mode on (Land, Travel): left:
    /// Some(\"WALK x1 [F9 to fly]\"), right: Some(\"FLY x1 - gravity on [F9
    /// to hover]\")".
    #[test]
    fn the_movement_line_reads_fly_whenever_fly_mode_is_on() {
        let cam = ground_camera();
        let mut state = GuiState::default();
        state.world.surface_altitude_m = Some(0.0);
        // What Land and Travel set (lib.rs): fly mode on, hover untouched.
        state.world_dev.cheat_fly_mode = true;
        state.world_dev.cheat_hover = false;
        assert_eq!(
            movement_text(&state, &cam).as_deref(),
            Some("FLY x1 - gravity on [F9 to walk]"),
            "fly mode on (Land, Travel)"
        );
        // Both off: walking for real.
        state.world_dev.cheat_fly_mode = false;
        assert_eq!(movement_text(&state, &cam).as_deref(), Some("WALK x1 (fly mode off)"), "walking");
        // The Cheats page's Fly mode: hover, both bits on.
        state.world_dev.cheat_fly_mode = true;
        state.world_dev.cheat_hover = true;
        assert_eq!(
            movement_text(&state, &cam).as_deref(),
            Some("FLY x1 - hover, no gravity [F9 to walk]"),
            "hover"
        );
    }
}

/// The pure rule under the drawn tests above: the movement line (BUG-149). Where a tracked marker goes
/// and what its distance reads are in hud_markers.rs.
#[cfg(test)]
mod movement_line_tests {
    use super::movement_line;

    /// Every state of the two bits (BUG-149): WALK only when neither changes
    /// how the player moves; FLY with the note that is true for the state.
    /// Off a planet only the controller's fly bit counts: the hover law runs
    /// only on a planet's surface.
    #[test]
    fn the_movement_line_says_what_is_true_in_every_state() {
        let line = |fly, hover, surface| movement_line(fly, hover, 1.0, surface, false);
        // On a planet.
        assert_eq!(line(false, false, true), Some(("WALK x1 (fly mode off)".to_string(), false)));
        assert_eq!(line(true, false, true), Some(("FLY x1 - gravity on [F9 to walk]".to_string(), true)), "Land, Travel");
        assert_eq!(line(true, true, true), Some(("FLY x1 - hover, no gravity [F9 to walk]".to_string(), true)), "the Cheats page's Fly mode");
        assert_eq!(
            line(false, true, true),
            Some(("FLY x1 - hover, no gravity [F9 to walk]".to_string(), true)),
            "the hover without the fly mode: still no gravity"
        );
        // Off a planet.
        assert_eq!(line(false, false, false), None, "walking aboard needs no line");
        assert_eq!(line(true, false, false), Some(("FLY x1".to_string(), true)), "Travel's free flight in space");
        assert_eq!(line(false, true, false), None, "the hover bit does nothing off a planet");
        // The speed gear, FTL and away notes.
        assert_eq!(movement_line(false, false, 10.0, false, false), Some(("WALK x10 (fly mode off)".to_string(), true)));
        assert_eq!(
            movement_line(true, false, 1.0e6, false, true),
            Some(("FLY x1M FTL - ship flying - away from home".to_string(), true))
        );
    }
}

#[cfg(test)]
mod counter_card_tests {
    use super::*;
    use crate::gui::pages::fleet_ledger::CounterAsk;
    use crate::gui::screen_surface::find_text_in_shapes;

    /// One headless frame of the pinned card's interactive panel, with `events`.
    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))), events, ..Default::default() };
        ctx.run_pass(input, |ctx| draw_machine_recipe_selector(ctx, theme, state))
    }

    /// The serving counter's card pinned: one walk-up label, selected.
    fn at_the_counter() -> GuiState {
        let mut gs = GuiState::default();
        gs.build.machine_labels = vec![crate::gui::MachineLabel {
            pos: Vec3::new(2.0, 1.2, 0.6),
            foot_y: 0.0,
            name: "Serving counter".into(),
            stats: Vec::new(),
            room: "mess-hall".into(),
            machine_id: "mess-hall-counter".into(),
            on_use: None,
        }];
        gs.build.selected_machine = Some(0);
        gs.build.machine_card_meal = true;
        gs
    }

    /// Click the text `label`: the canonical three frames (move, press, release).
    fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, label: &str) {
        let out = frame(ctx, theme, state, Vec::new());
        let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect.center();
        let m = egui::Modifiers::default();
        frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// THE COUNTER'S CARD IN WORDS (ship homes increment 6, plan 3.8): Take a meal with its line
    /// (in a server's world each meal is a line of the fleet ledger; elsewhere it is counted on
    /// this computer), Fill your bottles with "Drinking water from the ship, free.", and the last
    /// result; each button asks for its own thing. A card that is not a counter offers neither.
    ///
    /// Seen red 2026-10-12 with the ledger line taken out of `counter_meal_line` (the shared
    /// world given the line for this computer): "in a server's world the card says \"each is a
    /// line in your fleet ledger (Avatar > The fleet)\"".
    #[test]
    fn the_counter_card_in_words() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut gs = at_the_counter();

        // An Area's first frame is egui's sizing pass, drawn invisibly: read the second.
        frame(&ctx, &theme, &mut gs, Vec::new());
        let out = frame(&ctx, &theme, &mut gs, Vec::new());
        for text in [t("fleet.take_meal"), t("hud.counter_meal_here"), t("hud.counter_fill"), t("hud.counter_water")] {
            assert!(find_text_in_shapes(&out.shapes, text).is_some(), "away from a server the card says {text:?}");
        }
        assert!(find_text_in_shapes(&out.shapes, "fleet ledger").is_none(), "no ledger line away from a server");

        gs.world_people.copresence_active = true;
        gs.homes.fleet.counter_status = "Filled 2 x Water Bottle (1 L) from the ship's water.".into();
        let out = frame(&ctx, &theme, &mut gs, Vec::new());
        let ledger_line = "each is a line in your fleet ledger (Avatar > The fleet)";
        assert!(find_text_in_shapes(&out.shapes, ledger_line).is_some(), "in a server's world the card says {ledger_line:?}");
        assert!(find_text_in_shapes(&out.shapes, "counted on this computer").is_none(), "and not that this computer counts it");
        assert!(find_text_in_shapes(&out.shapes, "Filled 2 x Water Bottle").is_some(), "the count it filled is shown");

        click(&ctx, &theme, &mut gs, "Take a meal");
        assert_eq!(gs.homes.fleet.counter_ask, Some(CounterAsk::Meal), "Take a meal asks for a meal");
        gs.homes.fleet.counter_ask = None;
        click(&ctx, &theme, &mut gs, "Fill your bottles");
        assert_eq!(gs.homes.fleet.counter_ask, Some(CounterAsk::Water), "Fill your bottles asks for water");

        gs.build.machine_card_meal = false;
        let out = frame(&ctx, &theme, &mut gs, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, "Take a meal").is_none(), "a card that is not a counter offers no meal");
    }

    /// THE CARD'S CONTROLS GO TO THE ONE JUDGE (companion play rung 2): pinned to a heater, the card
    /// shows its switch and its thermostat (gui/home_acts.rs, the controls Your home draws too), and
    /// Turn off and a degree warmer then Set queue a press for the judge naming this one machine,
    /// pressed on the machine itself, never written onto it here. Seen red 2026-11-29 with
    /// `draw_card_controls` left out of the card: "\"Turn off\" is drawn" panicked.
    #[test]
    fn the_cards_controls_send_through_the_one_judge() {
        use crate::gui::home_acts::{CardControls, Pending, Surface};
        use humanity_systems::home_actions::{Act, Controls, Machines};
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut gs = at_the_counter();
        gs.build.machine_card_meal = false;
        gs.build.machine_labels[0].machine_id = "heater_1".into();
        let controls = Controls { makes: None, on: Some(true), setpoint: Some((24.0, 10.0, 30.0)) };
        gs.homes.home_acts.card = Some(CardControls { machine: "heater_1".into(), kind: "heater".into(), controls });
        frame(&ctx, &theme, &mut gs, Vec::new());
        click(&ctx, &theme, &mut gs, humanity_core::i18n::t("home_acts.turn_off"));
        let one = || Machines::Ids(vec!["heater_1".into()]);
        let off = Pending { from: Surface::Card, act: Act::Power { machines: one(), on: false }, seen_v: None };
        assert_eq!(gs.homes.home_acts.queue, vec![off], "Turn off on the card");
        gs.homes.home_acts.queue.clear();
        click(&ctx, &theme, &mut gs, "+");
        click(&ctx, &theme, &mut gs, humanity_core::i18n::t("home_acts.set"));
        let warmer = Pending { from: Surface::Card, act: Act::Setpoint { machines: one(), celsius: 25.0 }, seen_v: None };
        assert_eq!(gs.homes.home_acts.queue, vec![warmer], "a degree warmer, then Set");
    }
}

#[cfg(test)]
#[path = "hud_corner_tests.rs"]
mod corner_tests;

#[cfg(test)]
#[path = "hud_quest_tests.rs"]
mod quest_tests;
