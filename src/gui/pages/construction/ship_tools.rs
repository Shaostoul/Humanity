//! The SHIP-level tools at the top of the Construction page's left panel: the zone selector, the
//! corridors, and the plots and districts. They edit the ship as a whole rather than the zone being
//! edited, most of them only in the Dev mode. Moved out of construction.rs on 2026-10-03, when
//! increment 1a's Plots and Districts panel (docs/design/ship-homes-and-logistics.md) took the page
//! past its line budget (tests/file_size_ratchet.rs); the zone selector and the corridors moved
//! unchanged. A child of the page in the 2018 directory form, like pages/chat/.

use super::*;
use crate::gui::widgets::Hint;
use humanity_core::i18n::{t, t_marked, tf};

/// The zone purposes the purpose combo offers: (the tag saved in the ship file, its name's key).
/// A purpose the ship file holds that is not here (a passage's) shows its tag as it is.
const PURPOSES: [(&str, &str); 6] = [
    ("residence", "construction.ship_tools.purpose_residence"),
    ("commons", "construction.ship_tools.purpose_commons"),
    ("street", "construction.ship_tools.purpose_street"),
    ("bay", "construction.ship_tools.purpose_bay"),
    ("agriculture", "construction.ship_tools.purpose_agriculture"),
    ("corridor", "construction.ship_tools.purpose_corridor"),
];

/// A purpose tag's name for the combo (`PURPOSES`), or the tag itself for one it does not list.
fn purpose_name(tag: &str) -> String {
    PURPOSES.iter().find(|(p, _)| *p == tag).map_or_else(|| tag.to_string(), |(_, key)| t(key).to_string())
}

/// SHIP ZONE selector (v0.754, ship-superstructure increment A), at the top of the Home structure
/// panel: a combo of the ship's zones (which one the editor is EDITING -- every tool operates on
/// it), an "Add zone" button (a modest default 10 x 10 x 3 m box placed clear of existing zones),
/// per-zone label / purpose / origin fields, and a two-click confirmed Delete for non-home zones.
/// Switching zones clears zone-scoped selections (their indices point into the new body) and moves
/// the build avatar to the new zone's spawn.
pub(super) fn draw_ship_zone_selector(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(n_zones) = state.build.ship_structure.as_ref().map(|s| s.zones.len()) else {
        return;
    };
    state.build.construction_zone = state.build.construction_zone.min(n_zones.saturating_sub(1));
    // PLAY-MODE SCOPE (task #50): only the Dev play mode may touch the ship's
    // superstructure, and only offline (ship homes increment 5: in a shared world
    // the ship is the server's, `config::ship_editing_for`). Otherwise the editor
    // is PINNED to the HOME zone -- no zone dropdown, no add/delete, no
    // label/purpose/origin edits -- so the multi-zone mothership is untouchable
    // while every tool below (walls, openings, lights, machines) still works on
    // your own homestead. The line under it says why (`pinned_zone_hint`).
    let ship_scope = crate::config::ship_editing_for(state);
    // Owned display strings so the ship borrow ends before the mutations below.
    let zone_names: Vec<String> = state
        .build.ship_structure
        .as_ref()
        .map(|s| {
            s.zones
                .iter()
                .map(|z| if z.label.trim().is_empty() { z.id.clone() } else { format!("{} ({})", z.label, z.id) })
                .collect()
        })
        .unwrap_or_default();
    let home_idx = state.build.ship_structure.as_ref().map_or(0, |s| s.home_zone_index());
    let mut switch_to: Option<usize> = None;
    if !ship_scope {
        // Snap back to home if the mode changed mid-edit (or a stale selection
        // survived from an earlier Dev session). Routed through the shared
        // switch_to block below so zone-scoped selections are cleared the same
        // way a legitimate zone switch clears them.
        if state.build.construction_zone != home_idx {
            switch_to = Some(home_idx);
        }
        state.build.construction_zone_delete_arm = false; // no armed delete outside Dev
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.ship_tools.ship_zone")).size(theme.font_size_small).color(theme.text_muted()));
            ui.label(
                RichText::new(zone_names.get(home_idx).cloned().unwrap_or_default())
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            );
        });
        // Body text with glossary marks (homestead, server, the Dev mode), so drawn by
        // glossary_words, which keeps the marks as hover cards.
        crate::gui::widgets::glossary_words(
            ui,
            theme,
            pinned_zone_hint(state.prefs.settings.play_mode, state.world_people.copresence_active),
            theme.font_size_small,
            theme.text_muted(),
        );
    } else {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.ship_tools.ship_zone")).size(theme.font_size_small).color(theme.text_muted()));
        egui::ComboBox::from_id_salt("ship_zone_selector")
            .selected_text(zone_names.get(state.build.construction_zone).cloned().unwrap_or_default())
            .show_ui(ui, |ui| {
                for (i, name) in zone_names.iter().enumerate() {
                    if ui.selectable_label(i == state.build.construction_zone, name).hint("construction.ship_tools.zone_option_hint").clicked() {
                        switch_to = Some(i);
                    }
                }
            })
            .response
            .hint("construction.ship_tools.zone_combo_hint");
        if crate::gui::widgets::touch::small_button(ui, t("construction.ship_tools.add_zone")).hint("construction.ship_tools.add_zone_hint").clicked() {
            if let Some(ship) = state.build.ship_structure.as_mut() {
                // The new zone's first name, which the Label box beside the combo changes.
                let idx = ship.add_zone(t("construction.ship_tools.new_zone_label"), "commons");
                switch_to = Some(idx);
            }
            state.build.construction_structure_dirty = true; // render + collide the new box immediately
        }
    });
    // Per-zone metadata: label, purpose tag, world origin. Origin edits rebuild live (the whole
    // zone box moves). Deferred flags keep the ship borrow local to each block.
    let mut zone_edited = false;
    let home_plot_id: Option<String> = state
        .build.ship_structure
        .as_ref()
        .and_then(|s| s.home.as_ref())
        .map(|a| a.plot.clone());
    if let Some(z) = state
        .build.ship_structure
        .as_mut()
        .and_then(|s| s.zones.get_mut(state.build.construction_zone))
    {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.ship_tools.label")).size(theme.font_size_small).color(theme.text_muted()));
            ui.add(egui::TextEdit::singleline(&mut z.label).desired_width(120.0)).hint("construction.ship_tools.zone_label_hint");
            egui::ComboBox::from_id_salt("ship_zone_purpose")
                .selected_text(purpose_name(&z.purpose))
                .width(96.0)
                .show_ui(ui, |ui| {
                    for (p, key) in PURPOSES {
                        ui.selectable_value(&mut z.purpose, p.to_string(), t(key)).hint("construction.ship_tools.purpose_option_hint");
                    }
                })
                .response
                .hint("construction.ship_tools.purpose_hint");
        });
        // The home's origin is its PLOT's (increment 1a of
        // docs/design/ship-homes-and-logistics.md): it is never saved, so it is shown, not
        // edited. Move a home by moving its plot (Plots, below the corridors).
        let plot_of_home = if z.id == humanity_ship::ship_structure::HOME_ZONE_ID { home_plot_id.clone() } else { None };
        if let Some(plot) = plot_of_home {
            ui.label(
                RichText::new(tf(
                    "construction.ship_tools.origin_from_plot",
                    &[
                        ("x", &format!("{:.1}", z.origin.0)),
                        ("y", &format!("{:.1}", z.origin.1)),
                        ("z", &format!("{:.1}", z.origin.2)),
                        ("plot", &plot),
                    ],
                ))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
            );
        } else {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("construction.ship_tools.origin")).size(theme.font_size_small).color(theme.text_muted()));
                let mut o = z.origin;
                // The axis letters are the same in every language.
                let rx = ui.add(egui::DragValue::new(&mut o.0).speed(0.5).suffix(" x")).hint("construction.ship_tools.origin_x_hint");
                let ry = ui.add(egui::DragValue::new(&mut o.1).speed(0.5).suffix(" y")).hint("construction.ship_tools.origin_y_hint");
                let rz = ui.add(egui::DragValue::new(&mut o.2).speed(0.5).suffix(" z")).hint("construction.ship_tools.origin_z_hint");
                if rx.changed() || ry.changed() || rz.changed() {
                    z.origin = o;
                    zone_edited = true;
                }
            });
        }
    }
    if zone_edited {
        state.build.construction_structure_dirty = true;
        // Machine offsets are zone-local since increment 1a, so the zone's machines move with
        // it: place them again from the new origin.
        state.build.construction_machines_dirty = true;
    }
    // Delete the EDITED zone (never the home zone, never the last zone) with a 2-click confirm.
    if state.build.construction_zone != home_idx && n_zones > 1 {
        ui.horizontal(|ui| {
            if state.build.construction_zone_delete_arm {
                ui.label(RichText::new(t("construction.ship_tools.delete_zone_ask")).size(theme.font_size_small).color(theme.warning()));
                if crate::gui::widgets::touch::small_button(ui, RichText::new(t("construction.ship_tools.confirm_delete")).color(theme.danger()))
                    .hint("construction.ship_tools.confirm_delete_hint")
                    .clicked()
                {
                    let removed = state
                        .build.ship_structure
                        .as_mut()
                        .map_or(false, |s| {
                            let idx = state.build.construction_zone;
                            s.remove_zone(idx)
                        });
                    state.build.construction_zone_delete_arm = false;
                    if removed {
                        switch_to = Some(home_idx.min(state.build.construction_zone));
                        state.build.construction_structure_dirty = true;
                    }
                }
                if crate::gui::widgets::touch::small_button(ui, t("common.cancel")).hint("construction.ship_tools.cancel_delete_hint").clicked() {
                    state.build.construction_zone_delete_arm = false;
                }
            } else if crate::gui::widgets::touch::small_button(ui, RichText::new(t("construction.ship_tools.delete_zone")).color(theme.danger()))
                .hint("construction.ship_tools.delete_zone_hint")
                .clicked()
            {
                state.build.construction_zone_delete_arm = true;
            }
        });
    }
    } // end ship_scope (Dev-only zone tools)
    if let Some(mut i) = switch_to {
        // Runs unconditionally (even i == current): after a DELETE the indices shifted, so the
        // old selections must clear regardless of whether the index number happens to match.
        let count = state.build.ship_structure.as_ref().map_or(0, |s| s.zones.len());
        i = i.min(count.saturating_sub(1));
        state.build.construction_zone = i;
        state.build.construction_zone_delete_arm = false;
        // Zone-scoped selections index into the OLD body; clear them all.
        state.build.construction_wall_selected = None;
        state.build.construction_light_selected = None;
        state.build.construction_structure_selected = None;
        state.build.construction_road_node_selected = None;
        state.build.construction_zone_selected = None;
        state.build.construction_machine_selected = None;
        state.build.construction_wall_start = None;
        state.build.construction_storeys.slab_selected = None;
        state.build.construction_storeys.draw_start = None;
        // Move the build avatar to the new zone's spawn (its box centre if none saved), which is
        // on the ground floor: the avatar stands on the chosen storey (ship homes increment 7), so
        // the editor works on the new zone's ground storey.
        let spawn = zone_body(&state.build.ship_structure, i)
            .map(|b| b.spawn.unwrap_or((b.width * 0.5, b.depth * 0.5)));
        state.build.build_char_pos = spawn;
        state.build.construction_storeys.chosen = 0;
        state.build.construction_structure_dirty = true; // refresh introspection + gizmo state
    }
    ui.add_space(theme.spacing_xs);
}

/// Why the zone selector is pinned to the home, in the line under it. In a shared world even the
/// Dev mode is (ship homes increment 5, 2026-10-05, `config::ship_editing_allowed`), because the
/// ship is the server's: the line says so and where whole-ship editing still works. Otherwise only
/// the Dev mode unlocks the whole ship, offline. The words keep their glossary marks, for
/// `widgets::glossary_words`.
fn pinned_zone_hint(mode: crate::config::PlayMode, in_shared_world: bool) -> &'static str {
    if in_shared_world && crate::config::ship_editing_allowed(mode, false) {
        t_marked("construction.ship_tools.pinned_shared_world")
    } else {
        t_marked("construction.ship_tools.pinned_offline")
    }
}

/// CORRIDORS section (ship-superstructure increment B), directly under the zone selector: lists the
/// ship's corridors (each with a delete X and, when broken, the honest reason it cannot generate)
/// and an "Add corridor" flow -- pick zone A and zone B, drag the world `lat` centreline (or hit
/// Center to snap it to the middle of the zones' shared span), size the door mouth, set the tube
/// width + glass top, Create. The corridor OWNS its door mouths since the rework (the old per-zone
/// door dropdowns indexed authored doors by ordinal, which desynced on every door edit). Creation
/// validates through `ShipStructure::corridor_geometry` (the same resolver mesh + collision use)
/// and shows the error verbatim on failure. Creating/deleting flags
/// `construction_structure_dirty`, the same live rebuild every zone edit takes.
pub(super) fn draw_corridor_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_ship::ship_structure::ShipCorridor;
    // PLAY-MODE SCOPE (task #50): corridors are whole-ship superstructure --
    // outside the Dev play mode, and in a shared world even in it
    // (`config::ship_editing_for`, ship homes increment 5), they are read-only
    // world geometry, not editable rows. The section vanishes entirely (rather
    // than disabling piecemeal) so the homestead editor stays uncluttered for
    // players; the zone selector above already says why.
    if !crate::config::ship_editing_for(state) {
        return;
    }
    let Some(ship) = state.build.ship_structure.as_ref() else {
        return;
    };
    if ship.zones.len() < 2 {
        return; // nothing to connect until a second zone exists
    }
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(t("construction.ship_tools.corridors")).size(theme.font_size_small).strong().color(theme.text_primary()));
    // Existing rows: owned display data first, so the ship borrow ends before any mutation below.
    // (label, why it cannot generate, is it the home's own corridor)
    let rows: Vec<(String, Option<String>, bool)> = ship
        .corridors
        .iter()
        .map(|c| {
            let (lat, tube) = (format!("{:.1}", c.lat), format!("{:.1}", c.width));
            let (door_w, door_h) = (format!("{:.1}", c.door_width), format!("{:.1}", c.door_height));
            let vars: [(&str, &dyn std::fmt::Display); 6] =
                [("from", &c.from_zone), ("to", &c.to_zone), ("lat", &lat), ("tube", &tube), ("door_w", &door_w), ("door_h", &door_h)];
            // A whole line for each, rather than a ", glass" piece added on, so a translation
            // can put the word where its language wants it.
            let label = if c.glass_top {
                tf("construction.ship_tools.corridor_row_glass", &vars)
            } else {
                tf("construction.ship_tools.corridor_row", &vars)
            };
            (label, ship.corridor_geometry(c).err(), ship.is_plot_door(c))
        })
        .collect();
    let zone_names: Vec<String> = ship.zones.iter().map(|z| z.id.clone()).collect();
    let n_zones = zone_names.len();
    state.build.construction_corridor_from_zone = state.build.construction_corridor_from_zone.min(n_zones - 1);
    state.build.construction_corridor_to_zone = state.build.construction_corridor_to_zone.min(n_zones - 1);
    let (from_id, to_id) = (
        zone_names[state.build.construction_corridor_from_zone].clone(),
        zone_names[state.build.construction_corridor_to_zone].clone(),
    );
    // The Center suggestion: midpoint of the two SELECTED zones' overlapping span on the axis
    // ACROSS the run. The run axis picks itself from the larger clear gap between the boxes,
    // mirroring `corridor_geometry` exactly so the button never disagrees with the validator.
    let center_lat = {
        let zf = &ship.zones[state.build.construction_corridor_from_zone];
        let zt = &ship.zones[state.build.construction_corridor_to_zone];
        let (fo, to) = (zf.origin_vec(), zt.origin_vec());
        let gap_x = (to.x - (fo.x + zf.body.width)).max(fo.x - (to.x + zt.body.width));
        let gap_z = (to.z - (fo.z + zf.body.depth)).max(fo.z - (to.z + zt.body.depth));
        if gap_x >= gap_z {
            // X run: centre the tube on the shared z span.
            (fo.z.max(to.z) + (fo.z + zf.body.depth).min(to.z + zt.body.depth)) * 0.5
        } else {
            // Z run: centre on the shared x span.
            (fo.x.max(to.x) + (fo.x + zf.body.width).min(to.x + zt.body.width)) * 0.5
        }
    };
    let mut delete: Option<usize> = None;
    for (i, (label, err, plot_door)) in rows.iter().enumerate() {
        ui.horizontal(|ui| {
            // The home's own corridor is its plot's door, rebuilt from the plot on every load
            // (increment 1a), so it is changed under Plots below, never deleted here.
            if !*plot_door && crate::gui::widgets::touch::small_button(ui, "X").hint("construction.ship_tools.corridor_delete_hint").clicked() {
                delete = Some(i);
            }
            let color = if err.is_some() { theme.warning() } else { theme.text_primary() };
            ui.label(RichText::new(label).size(theme.font_size_small).color(color));
        });
        if *plot_door {
            ui.label(RichText::new(t("construction.ship_tools.plot_door_note")).size(theme.font_size_small).color(theme.text_muted()));
        }
        if let Some(e) = err {
            // The honest reason this row currently generates nothing (e.g. its door was deleted,
            // or a zone was dragged out of alignment). Saving drops broken rows.
            ui.label(RichText::new(e).size(theme.font_size_small).color(theme.warning()));
        }
    }
    if rows.is_empty() {
        ui.label(RichText::new(t("construction.ship_tools.corridors_none"))
            .size(theme.font_size_small).color(theme.text_muted()));
    }
    // Add flow: from zone, to zone, lat centreline (+ Center helper), door mouth, width, glass
    // top, Create.
    let mut clear_error = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.ship_tools.from")).size(theme.font_size_small).color(theme.text_muted()));
        egui::ComboBox::from_id_salt("corridor_from_zone")
            .selected_text(from_id.clone())
            .width(80.0)
            .show_ui(ui, |ui| {
                for (i, name) in zone_names.iter().enumerate() {
                    if ui.selectable_label(i == state.build.construction_corridor_from_zone, name).hint("construction.ship_tools.from_option_hint").clicked() {
                        state.build.construction_corridor_from_zone = i;
                        clear_error = true;
                    }
                }
            })
            .response
            .hint("construction.ship_tools.from_hint");
        ui.label(RichText::new(t("construction.ship_tools.to")).size(theme.font_size_small).color(theme.text_muted()));
        egui::ComboBox::from_id_salt("corridor_to_zone")
            .selected_text(to_id.clone())
            .width(80.0)
            .show_ui(ui, |ui| {
                for (i, name) in zone_names.iter().enumerate() {
                    if ui.selectable_label(i == state.build.construction_corridor_to_zone, name).hint("construction.ship_tools.to_option_hint").clicked() {
                        state.build.construction_corridor_to_zone = i;
                        clear_error = true;
                    }
                }
            })
            .response
            .hint("construction.ship_tools.to_hint");
    });
    ui.horizontal(|ui| {
        // The centreline in WORLD metres (z for an X-run corridor, x for a Z-run) -- the corridor
        // owns this position; no authored door is consulted.
        ui.label(RichText::new(t("construction.ship_tools.lat")).size(theme.font_size_small).color(theme.text_muted()));
        if ui
            .add(egui::DragValue::new(&mut state.build.construction_corridor_lat).speed(0.1).suffix(" m"))
            .hint("construction.ship_tools.lat_hint")
            .changed()
        {
            clear_error = true;
        }
        if crate::gui::widgets::touch::small_button(ui, t("construction.ship_tools.center"))
            .hint("construction.ship_tools.center_hint")
            .clicked()
        {
            state.build.construction_corridor_lat = center_lat;
            clear_error = true;
        }
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.ship_tools.door")).size(theme.font_size_small).color(theme.text_muted()));
        ui.add(
            egui::DragValue::new(&mut state.build.construction_corridor_door_w)
                .speed(0.1)
                .range(0.8..=6.0)
                .suffix(" m"),
        )
        .hint("construction.ship_tools.door_w_hint");
        // "x" as in 1.2 x 2.1 m, width by height: a sign, the same in every language.
        ui.label(RichText::new("x").size(theme.font_size_small).color(theme.text_muted()));
        ui.add(
            egui::DragValue::new(&mut state.build.construction_corridor_door_h)
                .speed(0.1)
                .range(1.8..=4.0)
                .suffix(" m"),
        )
        .hint("construction.ship_tools.door_h_hint");
    });
    let mut create = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.ship_tools.width")).size(theme.font_size_small).color(theme.text_muted()));
        ui.add(
            egui::DragValue::new(&mut state.build.construction_corridor_width)
                .speed(0.1)
                .range(0.5..=20.0)
                .suffix(" m"),
        )
        .hint("construction.ship_tools.width_hint");
        ui.checkbox(&mut state.build.construction_corridor_glass, RichText::new(t("construction.ship_tools.glass_top")).size(theme.font_size_small))
            .hint("construction.ship_tools.glass_top_hint");
        create = crate::gui::widgets::touch::small_button(ui, t("construction.ship_tools.create")).hint("construction.ship_tools.create_hint").clicked();
    });
    if clear_error {
        state.build.construction_corridor_error.clear();
    }
    if create {
        let candidate = ShipCorridor {
            from_zone: from_id,
            to_zone: to_id,
            lat: state.build.construction_corridor_lat,
            width: state.build.construction_corridor_width,
            door_width: state.build.construction_corridor_door_w,
            door_height: state.build.construction_corridor_door_h,
            glass_top: state.build.construction_corridor_glass,
        };
        // Validate through the SAME resolver generation uses; show the failure verbatim. A row
        // to the home is refused first: the home's corridor comes from its plot's door
        // (increment 1a), so a second one would be left out of every save.
        let verdict = state
            .build.ship_structure
            .as_ref()
            .map(|s| {
                if s.is_plot_door(&candidate) {
                    Err(t("construction.ship_tools.error_home_corridor").to_string())
                } else {
                    s.corridor_geometry(&candidate).map(|_| ())
                }
            })
            .unwrap_or_else(|| Err(t("construction.ship_tools.error_no_ship").to_string()));
        match verdict {
            Ok(()) => {
                if let Some(s) = state.build.ship_structure.as_mut() {
                    s.corridors.push(candidate);
                }
                state.build.construction_corridor_error.clear();
                state.build.construction_structure_dirty = true; // render + collide the new tube now
            }
            Err(e) => state.build.construction_corridor_error = e,
        }
    }
    if !state.build.construction_corridor_error.is_empty() {
        ui.label(
            RichText::new(&state.build.construction_corridor_error)
                .size(theme.font_size_small)
                .color(theme.warning()),
        );
    }
    if let Some(i) = delete {
        if let Some(s) = state.build.ship_structure.as_mut() {
            if i < s.corridors.len() {
                s.corridors.remove(i);
                state.build.construction_structure_dirty = true;
            }
        }
    }
    ui.add_space(theme.spacing_xs);
}

/// How many plots the list shows at a time: each one shown is checked against the whole ship every frame.
const PLOTS_SHOWN: usize = 12;

/// The plots the list shows of all the ship's (2026-12-23, when more and more of the ring's thousands came to be open): those
/// with `find` in their name, whatever its case, and with nothing typed the nearest to yours, yours first.
fn plots_shown<'a>(plots: &'a [humanity_ship::ship_structure::Plot], own: &str, find: &str) -> Vec<&'a humanity_ship::ship_structure::Plot> {
    let find = find.to_lowercase();
    let mut shown: Vec<_> = plots.iter().filter(|p| p.id.to_lowercase().contains(&find)).collect();
    if let Some(home) = plots.iter().find(|p| p.id == own).map(|p| glam::Vec3::from(p.origin)) {
        shown.sort_by(|a, b| glam::Vec3::from(a.origin).distance(home).total_cmp(&glam::Vec3::from(b.origin).distance(home)));
    }
    shown.truncate(PLOTS_SHOWN);
    shown
}

/// PLOTS and DISTRICTS (increment 1a of docs/design/ship-homes-and-logistics.md, Dev mode only,
/// and offline only since increment 5: `config::ship_editing_for`): the ship-file records that
/// have no zone of their own, so the zone tools cannot reach
/// them. Plots: move one (its door and, for your own plot, your home with its corridor,
/// machines and spawn move with it: `ShipStructure::move_plot`), resize it, point its door at
/// another shared zone and size its corridor, pick the plot offline play uses, add one beyond another, remove one
/// (never your own). Each plot shows whether it would still take the home design on the next
/// load, and the save refuses a ship where one would not (`save_assembled`). Districts: add by
/// type, move, resize, remove. Everything here edits the running ship, which is generated from
/// data/ship/ at every load and saved nowhere since 2026-12-18 (the CLI debt in
/// docs/design/in-app-ops.md, the Plots row). Deferred actions, so no ship borrow is held across the
/// egui closures.
pub(super) fn draw_plots_and_districts(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if !crate::config::ship_editing_for(state) {
        return;
    }
    let Some(ship) = state.build.ship_structure.as_ref() else { return };
    if ship.home.is_none() {
        return; // a ship that was not assembled from a plot has no plots to edit
    }
    enum Act {
        Move(String, (f32, f32, f32)),
        Resize(String, (f32, f32, f32)),
        DoorZone(String, String),
        /// (plot, tube width, door width, door height, glass top)
        DoorShape(String, f32, f32, f32, bool),
        Default(String),
        AddLike(String),
        Remove(String),
        AddDistrict(String),
        RemoveDistrict(String),
        SetDistrict(String, (f32, f32, f32), (f32, f32, f32)),
    }
    let mut act: Option<Act> = None;
    let own = ship.home.as_ref().map(|a| a.plot.clone()).unwrap_or_default();
    let default_plot = ship.default_plot_id().unwrap_or_default();
    let door_zones: Vec<String> = ship
        .zones
        .iter()
        .filter(|z| z.id != humanity_ship::ship_structure::HOME_ZONE_ID)
        .map(|z| z.id.clone())
        .collect();
    let plots: Vec<humanity_ship::ship_structure::Plot> = ship.plots.clone();
    // "Add plot" copies the last plot of your home's kind (since ship homes increment 6 the file
    // ends with the cabins, whose hall is full; a homestead's copy goes on down First Street),
    // else the last plot.
    let own_kind = ship.home.as_ref().map(|a| a.kind.clone()).unwrap_or_default();
    let add_model: Option<String> = plots.iter().rev().find(|p| p.kind == own_kind).or(plots.last()).map(|p| p.id.clone());
    // The size boxes' prefixes: width, height and depth's first letters, which are words (another
    // language has its own); the axis letters x, y and z beside them are the same everywhere.
    let (pre_w, pre_h, pre_d) = (
        format!("{} ", t("construction.ship_tools.width_short")),
        format!("{} ", t("construction.ship_tools.height_short")),
        format!("{} ", t("construction.ship_tools.depth_short")),
    );
    let pre_door = format!("{} ", t("construction.ship_tools.door_prefix"));
    let mut shown: Vec<&humanity_ship::ship_structure::Plot> = Vec::new();
    egui::CollapsingHeader::new(RichText::new(tf("construction.ship_tools.plots_title", &[("count", &plots.len())])).strong().color(theme.text_primary()))
        .id_salt("ship_plots")
        .default_open(false)
        .show(ui, |ui| {
            ui.label(
                RichText::new(tf("construction.ship_tools.plots_intro", &[("plot", &own)]))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
            );
            // The ring has thousands: a few at a time, the nearest yours, or the ones whose name you type.
            let typed = ui.scope_id().with("ship_plots_find");
            let mut find: String = ui.data_mut(|d| d.get_temp(typed)).unwrap_or_default();
            if ui.add(egui::TextEdit::singleline(&mut find).hint_text(t("construction.ship_tools.plots_find")).desired_width(160.0)).hint("construction.ship_tools.plots_find_hint").changed() {
                ui.data_mut(|d| d.insert_temp(typed, find.clone()));
            }
            shown = plots_shown(&plots, &own, find.trim());
            if shown.len() < plots.len() {
                ui.label(
                    RichText::new(tf("construction.ship_tools.plots_shown", &[("shown", &shown.len()), ("count", &plots.len())]))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            }
            for p in &shown {
                ui.add_space(theme.spacing_xs);
                ui.horizontal(|ui| {
                    // The plot's id and its kind (the home design file it takes) are the ship
                    // file's names, shown as they are.
                    let mut title = format!("{}  {}", p.id, p.kind);
                    if p.id == own {
                        title.push_str("  ");
                        title.push_str(t("construction.ship_tools.plot_yours"));
                    }
                    if p.id == default_plot {
                        title.push_str("  ");
                        title.push_str(t("construction.ship_tools.plot_offline"));
                    }
                    ui.label(RichText::new(title).size(theme.font_size_small).strong().color(theme.text_primary()));
                    if p.id != own && crate::gui::widgets::touch::small_button(ui, "x").hint("construction.ship_tools.plot_remove_hint").clicked() {
                        act = Some(Act::Remove(p.id.clone()));
                    }
                });
                let (mut o, mut s) = (p.origin, p.size);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.ship_tools.at")).size(theme.font_size_small).color(theme.text_muted()));
                    let ch = ui.add(egui::DragValue::new(&mut o.0).speed(0.5).prefix("x ").suffix(" m")).hint("construction.ship_tools.plot_x_hint").changed()
                        | ui.add(egui::DragValue::new(&mut o.1).speed(0.5).prefix("y ").suffix(" m")).hint("construction.ship_tools.plot_y_hint").changed()
                        | ui.add(egui::DragValue::new(&mut o.2).speed(0.5).prefix("z ").suffix(" m")).hint("construction.ship_tools.plot_z_hint").changed();
                    if ch {
                        act = Some(Act::Move(p.id.clone(), o));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.ship_tools.size")).size(theme.font_size_small).color(theme.text_muted()));
                    let ch = ui.add(egui::DragValue::new(&mut s.0).speed(0.5).prefix(&pre_w).range(1.0..=2000.0)).hint("construction.ship_tools.plot_w_hint").changed()
                        | ui.add(egui::DragValue::new(&mut s.1).speed(0.5).prefix(&pre_h).range(1.0..=200.0)).hint("construction.ship_tools.plot_h_hint").changed()
                        | ui.add(egui::DragValue::new(&mut s.2).speed(0.5).prefix(&pre_d).range(1.0..=2000.0)).hint("construction.ship_tools.plot_d_hint").changed();
                    if ch {
                        act = Some(Act::Resize(p.id.clone(), s));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.ship_tools.door_to")).size(theme.font_size_small).color(theme.text_muted()));
                    egui::ComboBox::from_id_salt(("plot_door_zone", p.id.as_str()))
                        .selected_text(p.door.zone.clone())
                        .width(96.0)
                        .show_ui(ui, |ui| {
                            for z in &door_zones {
                                if ui.selectable_label(&p.door.zone == z, z).hint("construction.ship_tools.door_zone_option_hint").clicked() && &p.door.zone != z {
                                    act = Some(Act::DoorZone(p.id.clone(), z.clone()));
                                }
                            }
                        })
                        .response
                        .hint("construction.ship_tools.door_zone_hint");
                    // The lat follows the home design's door point, so it is shown, not edited:
                    // a hand-set lat that missed the door would stop the plot from loading.
                    ui.label(
                        RichText::new(tf("construction.ship_tools.door_lat", &[("lat", &format!("{:.1}", p.door.lat))]))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                });
                let (mut tw, mut dw, mut dh, mut glass) = (p.door.width, p.door.door_width, p.door.door_height, p.door.glass_top);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.ship_tools.corridor_label")).size(theme.font_size_small).color(theme.text_muted()));
                    // "x" before the door's height is the "by" of width by height, a sign.
                    let ch = ui.add(egui::DragValue::new(&mut tw).speed(0.1).range(0.5..=20.0).prefix(&pre_w).suffix(" m")).hint("construction.ship_tools.plot_tube_w_hint").changed()
                        | ui.add(egui::DragValue::new(&mut dw).speed(0.1).range(0.8..=6.0).prefix(&pre_door).suffix(" m")).hint("construction.ship_tools.plot_door_w_hint").changed()
                        | ui.add(egui::DragValue::new(&mut dh).speed(0.1).range(1.8..=4.0).prefix("x ").suffix(" m")).hint("construction.ship_tools.plot_door_h_hint").changed()
                        | ui.checkbox(&mut glass, RichText::new(t("construction.ship_tools.glass")).size(theme.font_size_small)).hint("construction.ship_tools.plot_glass_hint").changed();
                    if ch {
                        act = Some(Act::DoorShape(p.id.clone(), tw, dw, dh, glass));
                    }
                });
                // Would this plot still take the home design on the next load? The same refusal
                // the load would give, so a problem shows here before the save refuses it.
                if let Some(Err(e)) = state.build.ship_structure.as_ref().and_then(|s| s.plot_check(&p.id)) {
                    ui.label(RichText::new(e).size(theme.font_size_small).color(theme.warning()));
                }
            }
            ui.add_space(theme.spacing_xs);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("construction.ship_tools.offline_plot")).size(theme.font_size_small).color(theme.text_muted()));
                egui::ComboBox::from_id_salt("ship_default_plot")
                    .selected_text(default_plot.clone())
                    .width(60.0)
                    .show_ui(ui, |ui| {
                        for id in shown.iter().map(|p| &p.id) {
                            if ui.selectable_label(id == &default_plot, id).hint("construction.ship_tools.offline_plot_option_hint").clicked() && id != &default_plot {
                                act = Some(Act::Default(id.clone()));
                            }
                        }
                    })
                    .response
                    .hint("construction.ship_tools.offline_plot_hint");
                if let Some(last) = add_model.as_ref() {
                    if crate::gui::widgets::touch::small_button(ui, t("construction.ship_tools.add_plot")).hint("construction.ship_tools.add_plot_hint").clicked() {
                        act = Some(Act::AddLike(last.clone()));
                    }
                }
            });
            if let Some(Err(e)) = state.build.ship_structure.as_ref().map(|s| s.validate()) {
                ui.label(
                    RichText::new(tf("construction.ship_tools.will_not_save", &[("reason", &e)]))
                        .size(theme.font_size_small)
                        .color(theme.warning()),
                );
            }
        })
        .header_response
        .hint("construction.ship_tools.plots_header_hint");

    // DISTRICTS: the mothership's labelled volumes, in ship metres (they were sub-zones of the
    // home body until increment 1a).
    let districts: Vec<(String, String, (f32, f32, f32), (f32, f32, f32))> = state
        .build.ship_structure
        .as_ref()
        .map(|s| s.districts.iter().map(|d| (d.id.clone(), d.type_id.clone(), d.origin, d.size)).collect())
        .unwrap_or_default();
    let types = humanity_ship::structure::zone_types();
    egui::CollapsingHeader::new(RichText::new(tf("construction.ship_tools.districts_title", &[("count", &districts.len())])).strong().color(theme.text_primary()))
        .id_salt("ship_districts")
        .default_open(false)
        .show(ui, |ui| {
            ui.label(
                RichText::new(t("construction.ship_tools.districts_intro"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            if !types.is_empty() {
                // The type to add, kept in egui's memory (it is only this combo's state).
                let id = egui::Id::unique("ship_district_add_type");
                let mut pick: String = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| types[0].id.clone());
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("ship_district_add")
                        .width(160.0)
                        .selected_text(zone_label(&pick))
                        .show_ui(ui, |ui| {
                            for ty in types {
                                ui.selectable_value(&mut pick, ty.id.clone(), &ty.label).hint("construction.ship_tools.district_type_option_hint");
                            }
                        })
                        .response
                        .hint("construction.ship_tools.district_type_hint");
                    if ui.button(t("construction.ship_tools.add_district")).hint("construction.ship_tools.add_district_hint").clicked() {
                        act = Some(Act::AddDistrict(pick.clone()));
                    }
                });
                ui.data_mut(|d| d.insert_temp(id, pick));
            }
            for (id, type_id, origin, size) in &districts {
                ui.add_space(theme.spacing_xs);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(zone_label(type_id)).size(theme.font_size_small).strong().color(theme.text_primary()));
                    ui.label(RichText::new(id).size(theme.font_size_small).color(theme.text_muted()));
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.ship_tools.district_remove_hint").clicked() {
                        act = Some(Act::RemoveDistrict(id.clone()));
                    }
                });
                let (mut o, mut s, mut ch) = (*origin, *size, false);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.ship_tools.at")).size(theme.font_size_small).color(theme.text_muted()));
                    ch |= ui.add(egui::DragValue::new(&mut o.0).speed(0.5).prefix("x ").suffix(" m")).hint("construction.ship_tools.district_x_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut o.1).speed(0.5).prefix("y ").suffix(" m")).hint("construction.ship_tools.district_y_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut o.2).speed(0.5).prefix("z ").suffix(" m")).hint("construction.ship_tools.district_z_hint").changed();
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.ship_tools.size")).size(theme.font_size_small).color(theme.text_muted()));
                    ch |= ui.add(egui::DragValue::new(&mut s.0).speed(0.5).prefix(&pre_w).range(1.0..=2000.0)).hint("construction.ship_tools.district_w_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut s.1).speed(0.5).prefix(&pre_h).range(1.0..=200.0)).hint("construction.ship_tools.district_h_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut s.2).speed(0.5).prefix(&pre_d).range(1.0..=2000.0)).hint("construction.ship_tools.district_d_hint").changed();
                });
                if ch {
                    act = Some(Act::SetDistrict(id.clone(), o, s));
                }
            }
        })
        .header_response
        .hint("construction.ship_tools.districts_header_hint");

    let Some(ship) = state.build.ship_structure.as_mut() else { return };
    match act {
        None => return,
        Some(Act::Move(id, o)) => {
            ship.move_plot(&id, o);
        }
        Some(Act::Resize(id, s)) => {
            if let Some(p) = ship.plots.iter_mut().find(|p| p.id == id) {
                p.size = s;
            }
        }
        Some(Act::DoorZone(id, z)) => {
            ship.set_plot_door_zone(&id, &z);
        }
        Some(Act::DoorShape(id, tw, dw, dh, glass)) => {
            if let Some(p) = ship.plots.iter_mut().find(|p| p.id == id) {
                p.door.width = tw;
                p.door.door_width = dw;
                p.door.door_height = dh;
                p.door.glass_top = glass;
            }
            ship.sync_home_to_plot(); // the home's corridor is rebuilt from its plot's door
        }
        Some(Act::Default(id)) => ship.default_plot = Some(id),
        Some(Act::AddLike(like)) => {
            ship.add_plot_like(&like, 10.0);
        }
        Some(Act::Remove(id)) => {
            ship.remove_plot(&id);
        }
        Some(Act::AddDistrict(t)) => {
            // A new district starts past everything else on the ship, at the type's size.
            let size = humanity_ship::structure::zone_type(&t).map(|zt| zt.default_size).unwrap_or((20.0, 4.0, 20.0));
            let origin = ship.next_free_origin(10.0);
            ship.add_district(&t, origin, size);
        }
        Some(Act::RemoveDistrict(id)) => {
            ship.remove_district(&id);
        }
        Some(Act::SetDistrict(id, o, s)) => {
            if let Some(d) = ship.districts.iter_mut().find(|d| d.id == id) {
                d.origin = o;
                d.size = s;
            }
        }
    }
    // A plot move can move the home (its machines are zone-local) and every edit here changes
    // what is drawn: rebuild both.
    state.build.construction_structure_dirty = true;
    state.build.construction_machines_dirty = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;

    /// One headless frame of the Plots and Districts panel in a plain panel, with `events`. Tall
    /// enough for the whole panel with the shipped plots open (2026-10-04: at 1400 px the
    /// "Add plot" button below them was clipped and not drawn; in the game the panel sits in the
    /// Construction page's scrolling side column, construction.rs `hs_left_scroll`). 30,000 px since the
    /// ring's 56 homes (2026-12-23).
    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 30_000.0))),
            events,
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_plots_and_districts(ui, theme, state)));
        })
    }

    /// Click the drawn text `label` (move, press, release: egui's three frames) and settle.
    fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, label: &str) {
        let out = frame(ctx, theme, state, Vec::new());
        let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} was not drawn")).rect.center();
        let m = egui::Modifiers::default();
        frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// The Plots and Districts panel is the in-app control the critic found missing in 1a, so it
    /// is proven the way a player meets it, drawn and clicked, not just built: outside the Dev
    /// mode it is not there at all; in the Dev mode "Plots (28)" opens to the shipped plots, yours
    /// marked, and "Add plot" really adds a plot (a copy of the last of your home's kind, past
    /// it) and asks for a rebuild; "Districts (13)" opens to the districts. Red check, run: the
    /// panel with its early `return` for the Dev mode removed draws "Plots (2)" in Normal mode and
    /// fails the first assertion (the ship had two plots then; twelve since 2026-10-04, and 28
    /// since ship homes increment 6 added sixteen cabins after the homesteads, which is why
    /// "Add plot" copies the last plot of your home's kind: the last plot is a cabin, whose hall is
    /// full; 50 with the room program's h1, o1 and Row Street's r1 to r20 from 2026-11-13 until the
    /// draft homes were deleted on 2026-12-11). Since 2026-12-18 the counts, r0-32-0's door lat and the
    /// copy's place are read off the generated ship (the seed ship's "Plots (28)", "Districts
    /// (13)", lat 40.0 and p13 at (0, 0, 1188) until then).
    #[test]
    fn the_plots_panel_is_dev_only_and_its_buttons_edit_the_ship() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        // No opening animation: headless frames carry no time, so a header would stay half open.
        ctx.global_style_mut(|s| s.animation_time = 0.0);
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut state = GuiState::default();
        state.build.ship_structure = Some(humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, None).expect("assembles"));

        // The words as the panel draws them, by key, and what Add plot will add.
        let ship = state.build.ship_structure.as_ref().unwrap();
        let (plots, districts) = (ship.plots.len(), ship.districts.len());
        let p1 = ship.plots.iter().find(|p| p.id == "r0-32-0").expect("the ship has r0-32-0").clone();
        let like = ship.plots.iter().rev().find(|p| p.kind == "homestead").expect("a homestead plot").clone();
        let (new_id, new_origin) = (ship.unique_plot_id(), (like.origin.0, like.origin.1, like.origin.2 + like.size.2 + 10.0));
        let first_district = ship.districts.first().map(|d| d.id.clone());
        let plots_28 = tf("construction.ship_tools.plots_title", &[("count", &plots)]);
        let yours = format!("r0-32-0  homestead  {}  {}", t("construction.ship_tools.plot_yours"), t("construction.ship_tools.plot_offline"));
        let lat_40 = tf("construction.ship_tools.door_lat", &[("lat", &format!("{:.1}", p1.door.lat))]);
        let districts_13 = tf("construction.ship_tools.districts_title", &[("count", &districts)]);

        state.prefs.settings.play_mode = crate::config::PlayMode::Normal;
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, &plots_28).is_none(), "no plot editing outside the Dev mode");

        state.prefs.settings.play_mode = crate::config::PlayMode::Dev;
        click(&ctx, &theme, &mut state, &plots_28);
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, &yours).is_some(), "your plot, marked");
        assert!(find_text_in_shapes(&out.shapes, &lat_40).is_some(), "r0-32-0's door lat, shown");
        state.build.construction_structure_dirty = false;
        click(&ctx, &theme, &mut state, t("construction.ship_tools.add_plot"));
        let ship = state.build.ship_structure.as_ref().unwrap();
        assert_eq!(ship.plots.len(), plots + 1, "Add plot added a plot");
        let added = ship.plots.last().unwrap();
        assert_eq!((added.id.as_str(), added.kind.as_str(), added.origin), (new_id.as_str(), "homestead", new_origin), "a homestead past {}", like.id);
        assert!(state.build.construction_structure_dirty && state.build.construction_machines_dirty, "and asked for a rebuild");

        click(&ctx, &theme, &mut state, &districts_13);
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        if let Some(id) = first_district {
            assert!(find_text_in_shapes(&out.shapes, &id).is_some(), "the districts are listed");
        }
    }

    /// THE LIST SHOWS A FEW PLOTS, WHATEVER THE RING HOLDS: with nothing typed yours and the nearest to it, and by its name any
    /// other, however far round.
    #[test]
    fn the_plots_list_shows_the_nearest_and_any_by_its_name() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("assembles");
        let near = plots_shown(&ship.plots, "r0-32-0", "");
        assert_eq!((near.len(), near[0].id.as_str()), (PLOTS_SHOWN, "r0-32-0"));
        let far = ship.plots.iter().max_by(|a, b| a.origin.0.total_cmp(&b.origin.0)).expect("a plot");
        assert!(!near.iter().any(|p| p.id == far.id), "{} is at the ring's far end", far.id);
        assert_eq!(plots_shown(&ship.plots, "r0-32-0", &far.id.to_uppercase())[0].id, far.id, "found by its name");
        assert!(plots_shown(&ship.plots, "r0-32-0", "no such plot").is_empty());
    }

    /// One headless frame of the zone selector in a plain panel.
    fn selector_frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 600.0))),
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_ship_zone_selector(ui, theme, state)));
        })
    }

    /// IN A SHARED WORLD THE ZONE SELECTOR IS PINNED TO THE HOME, EVEN IN DEV, AND SAYS WHY (ship
    /// homes increment 5, 2026-10-05). Offline the Dev mode gets the whole-ship tools: the zone
    /// combo and "Add zone" are drawn, and it may pick the Commons. Joined to a shared world
    /// (`copresence_active`) the same Dev session gets neither, the editor goes back to the home,
    /// and the line under it says the ship is the server's and where whole-ship editing still
    /// works (offline, Characters > Your Homes). A Normal player there still reads how the Dev
    /// mode unlocks it.
    ///
    /// Seen red 2026-10-05 on the selector as it was (its scope asking the play mode alone): "in
    /// a shared world the Dev mode was given the whole-ship zone tools".
    #[test]
    fn the_zone_selector_is_pinned_in_a_shared_world_and_says_why() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut state = GuiState::default();
        state.build.ship_structure = Some(humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, None).expect("assembles"));
        let ship = state.build.ship_structure.as_ref().unwrap();
        let home = ship.home_zone_index();
        let commons = ship.zones.iter().position(|z| z.id == "commons").expect("the Commons");
        state.prefs.settings.play_mode = crate::config::PlayMode::Dev;

        // The two lines under the selector, as drawn: their words without the glossary marks.
        let shared = humanity_core::i18n::plain(t_marked("construction.ship_tools.pinned_shared_world"));
        let offline = humanity_core::i18n::plain(t_marked("construction.ship_tools.pinned_offline"));

        let out = selector_frame(&ctx, &theme, &mut state);
        assert!(find_text_in_shapes(&out.shapes, t("construction.ship_tools.add_zone")).is_some(), "offline, the Dev mode has the whole-ship zone tools");
        state.build.construction_zone = commons; // picked offline, from the combo

        state.world_people.copresence_active = true;
        let out = selector_frame(&ctx, &theme, &mut state);
        assert!(find_text_in_shapes(&out.shapes, t("construction.ship_tools.add_zone")).is_none(), "in a shared world the Dev mode was given the whole-ship zone tools");
        assert_eq!(state.build.construction_zone, home, "in a shared world the editor goes back to the home");
        assert!(find_text_in_shapes(&out.shapes, &shared).is_some(), "the line under it says why, and where whole-ship editing still works");

        state.prefs.settings.play_mode = crate::config::PlayMode::Normal;
        let out = selector_frame(&ctx, &theme, &mut state);
        assert!(find_text_in_shapes(&out.shapes, &offline).is_some(), "a Normal player reads how the Dev mode unlocks it");
    }

    /// THE SHIP'S OWN MACHINES ARE READ-ONLY IN A SHARED WORLD, EVEN IN DEV (ship homes increment
    /// 5, 2026-10-05): the build editor's lock on them (construction.rs `sync_ship_machine_lock`)
    /// follows `config::ship_editing_for`, as the zone tools above do. Offline the Dev mode edits
    /// the Commons' fish tank; joined, it is locked, and a selection made offline is let go.
    ///
    /// Seen red 2026-10-05 with the lock still asking the play mode alone: "in a shared world the
    /// Dev mode was let edit the ship's machines".
    #[test]
    fn the_ships_machines_are_read_only_in_a_shared_world_even_in_dev() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut state = GuiState::default();
        state.prefs.settings.play_mode = crate::config::PlayMode::Dev;
        state.homes.home_machines = humanity_systems::grow_machines::load_home(&data.join("machines").join("home.ron"));
        let locked = |s: &GuiState| s.homes.home_machines.as_ref().expect("the machines load").is_locked("aqua_c1");
        super::super::sync_ship_machine_lock(&mut state);
        assert!(!locked(&state), "offline, the Dev mode edits the Commons' fish tank");
        state.build.construction_machine_selected = Some("aqua_c1".into());
        state.world_people.copresence_active = true;
        super::super::sync_ship_machine_lock(&mut state);
        assert!(locked(&state), "in a shared world the Dev mode was let edit the ship's machines");
        assert_eq!(state.build.construction_machine_selected, None, "a ship machine picked offline is let go");
    }
}
