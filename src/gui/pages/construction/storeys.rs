//! STOREYS in the B editor (ship homes increment 7, docs/design/ship-homes-increment-7-plan.md,
//! "Editor (C2)"): the storey selector in the left panel, the floor-slab tools beside it, and the
//! detail panel of a selected floor slab. A home's storeys are derived from its floor slabs
//! (`HomeStructure::storeys`), so making a storey means drawing a floor, and the selector lists
//! whatever the slabs make. The engine half (the floor pick on the chosen storey, placing on it,
//! the cut-away that hides the storeys above, drawing and dragging slabs in the view) is
//! engine/editor_storeys.rs. A child of the page in the 2018 directory form, like ship_tools.rs.
//!
//! The panel's choices on the GUI state live here too (since the crate split's rung 0, part B,
//! 2026-10-31; they were the engine's): the storey worked on (`choose_storey`), the slab selected
//! and removed (`select_slab`, `remove_slab_in_editor`), the slab tool (`set_slab_tool`), and the
//! cut-away the HUD and the editor's overlay follow (`editor_cut_of`). What a storey edit does to
//! the home itself is ship/storey_edits.rs.

use super::*;
use crate::gui::widgets::Hint;
use humanity_core::i18n::{t, tf, tn};
use humanity_ship::greenhouse::{Builds, GreenhouseRoof, Ridge};
use humanity_ship::home_structure::{storey_index, SlabMaterial};
use humanity_ship::storey_edits::{
    add_floor_slab, cut_away_of, left_standing_without, new_slab_top, remove_floor_slab, slab_name, storey_name, CutAway,
    EditStorey, SlabDraw,
};

/// What the storey tools remember between frames (`GuiState.build.construction_storeys`). None of it is
/// a setting: like the zone being edited, it is where the editor is looking, and it starts again
/// at the ground storey of the next editing session's home if that home has fewer storeys.
#[derive(Debug, Clone, Default)]
pub struct StoreyEditor {
    /// The storey the editor works on: an index into the edited zone's `storeys()`, bottom up (0
    /// is the ground). Kept in range when it is read (`EditStorey::of`), since adding, removing or
    /// moving a slab changes how many storeys there are.
    pub chosen: usize,
    /// Index into the edited body's `floors` of the selected slab, whose detail fills the right
    /// panel. Every pick of something else lets go of it.
    pub slab_selected: Option<usize>,
    /// The ways a greenhouse can be built (data/homes/greenhouses.ron's ids), and the selected slab
    /// they were read for: read when another slab is picked, never every frame.
    pub greenhouse_builds: Option<(usize, Vec<String>)>,
    /// The floor-slab drawing tool, while it is on. It is a shape of the drawing tool: the wall
    /// tool's `construction_wall_mode` is on with it, so the view's clicks, its corner marker and
    /// its right-click-to-stop all work as they do for walls (engine/editor_storeys.rs).
    pub draw: Option<SlabDraw>,
    /// The first corner clicked while drawing a slab (body-local x, z), until the opposite one is.
    pub draw_start: Option<(f32, f32)>,
    /// The selected slab's corner being dragged in the view: (slab index, corner 0..4 round its
    /// footprint from its smallest x and z).
    pub corner_grab: Option<(usize, u8)>,
    /// Where the cursor was pressed on a slab corner (window pixels), until it moves far enough
    /// to be a drag rather than a tap (`editor::DRAG_THRESHOLD_PX`).
    pub press: Option<(f32, f32)>,
    /// A slab whose Remove was pressed once and waits for "Remove anyway", because walls or
    /// zones stand on the storey it is the last floor of.
    pub confirm_remove: Option<usize>,
    /// The last reason a floor could not be drawn ("the home is 3.0 m tall..."), shown under the
    /// tools until the next try. Empty when there is none.
    pub note: String,
    /// Where the build-mode avatar was put when the editor seeded it at the player's feet:
    /// (zone, spot, storey), engine `seed_build_avatar`. While the avatar is still there, it was
    /// not moved, and the editor's Save leaves the home's spawn alone (`spawn_from_avatar`).
    pub avatar_seed: Option<(usize, (f32, f32), usize)>,
}

/// The STOREY SELECTOR and the floor-slab tools, in the left panel under the zone selector: which
/// storey of the zone the editor works on (the legacy room editor's Level stepper, its look), what
/// that storey is, and the two ways to draw a floor. The storeys come from the zone's slabs, so
/// a floor drawn above adds one, and the selector follows onto it (engine `try_place_slab_corner`).
pub(super) fn draw_storey_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // The slab tool is a shape of the drawing tool: when that stops (a right-click, the palette's
    // Wall, Close), so does it.
    if !state.build.construction_wall_mode && state.build.construction_storeys.draw.is_some() {
        state.build.construction_storeys.draw = None;
        state.build.construction_storeys.draw_start = None;
    }
    // So does the palette's Guard, the drawing tool drawing guards.
    if !state.build.construction_wall_mode {
        state.build.construction_wall_guard = false;
    }
    let Some(hs) = zone_body(&state.build.ship_structure, state.build.construction_zone) else {
        return;
    };
    let es = EditStorey::of(hs, state.build.construction_storeys.chosen);
    state.build.construction_storeys.chosen = es.index;
    let above = new_slab_top(es, SlabDraw::Above);
    // This storey's own floor, slab by slab (above the ground: the ground's floor is the home's).
    let floor_slabs: Vec<(usize, String)> = hs
        .floors
        .iter()
        .enumerate()
        .filter(|(_, s)| es.index > 0 && s.is_floor_of(&es.storey))
        .map(|(i, s)| (i, slab_name(i, s)))
        .collect();
    let draw = state.build.construction_storeys.draw;
    let mut go_to: Option<usize> = None;
    let mut tool: Option<Option<SlabDraw>> = None;
    let mut pick: Option<usize> = None;

    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.storeys.storey")).size(theme.font_size_small).color(theme.text_muted()));
        // "-" and "+" are signs, the same in every language.
        if ui.add_enabled(es.index > 0, egui::Button::new("-").small()).called(t("construction.storeys.below")).hint("construction.storeys.below_hint").clicked() {
            go_to = Some(es.index - 1);
        }
        ui.label(RichText::new(storey_name(es.index)).strong().color(theme.accent()));
        if ui.add_enabled(es.has_above(), egui::Button::new("+").small()).called(t("construction.storeys.above")).hint("construction.storeys.above_hint").clicked() {
            go_to = Some(es.index + 1);
        }
        ui.label(RichText::new(tf("construction.storeys.of_count", &[("count", &es.count)])).size(theme.font_size_small).color(theme.text_muted()));
    });
    // A whole sentence for each end, rather than "to the roof" put into one, so a translation can
    // order its words its own way.
    let (floor, height) = (format!("{:.2}", es.storey.floor), format!("{:.2}", es.storey.height()));
    let reach = if es.has_above() {
        tf("construction.storeys.floor_height_next", &[("floor", &floor), ("height", &height)])
    } else {
        tf("construction.storeys.floor_height_roof", &[("floor", &floor), ("height", &height)])
    };
    ui.label(RichText::new(reach).size(theme.font_size_small).color(theme.text_muted()));
    if es.has_above() {
        ui.label(
            RichText::new(t("construction.storeys.above_hidden"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
    }
    ui.horizontal_wrapped(|ui| {
        let on = draw == Some(SlabDraw::Above);
        let b = ui
            .add_enabled(above.is_ok(), egui::Button::new(RichText::new(t("construction.storeys.draw_above")).size(theme.font_size_small)).selected(on))
            .hint("construction.storeys.draw_above_hint");
        if b.clicked() {
            tool = Some(if on { None } else { Some(SlabDraw::Above) });
        }
        if es.index > 0 {
            let on = draw == Some(SlabDraw::Here);
            let b = ui
                .add(egui::Button::new(RichText::new(t("construction.storeys.draw_here")).size(theme.font_size_small)).selected(on))
                .hint("construction.storeys.draw_here_hint");
            if b.clicked() {
                tool = Some(if on { None } else { Some(SlabDraw::Here) });
            }
        }
    });
    if let Err(why) = &above {
        ui.label(RichText::new(why).size(theme.font_size_small).color(theme.text_muted()));
    }
    if draw.is_some() {
        let hint = if state.build.construction_storeys.draw_start.is_some() {
            t("construction.storeys.drawing_second")
        } else {
            t("construction.storeys.drawing_first")
        };
        ui.label(RichText::new(hint).size(theme.font_size_small).color(theme.accent()));
    }
    if !state.build.construction_storeys.note.is_empty() {
        ui.label(RichText::new(&state.build.construction_storeys.note).size(theme.font_size_small).color(theme.warning()));
    }
    if !floor_slabs.is_empty() {
        ui.label(
            RichText::new(tn("construction.storeys.floor_slabs", floor_slabs.len() as i64, &[]))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        for (i, name) in &floor_slabs {
            let selected = state.build.construction_storeys.slab_selected == Some(*i);
            let label = RichText::new(format!("  {name}"))
                .size(theme.font_size_small)
                .color(if selected { theme.text_on_accent() } else { theme.text_secondary() });
            if ui.selectable_label(selected, label).hint("construction.storeys.slab_pick_hint").clicked() {
                pick = Some(*i);
            }
        }
    }
    ui.add_space(theme.spacing_xs);

    if let Some(k) = go_to {
        choose_storey(state, k);
        state.build.construction_storeys.slab_selected = None;
    }
    if let Some(t) = tool {
        set_slab_tool(state, t);
    }
    if let Some(i) = pick {
        select_slab(state, i);
    }
}

/// The right panel for the SELECTED FLOOR SLAB: its name, which storey it is the floor of, its
/// label, corners (the footprint), height and thickness, solid or glass, and Remove. Every field
/// of `FloorSlab` is here, so nothing about a floor needs its file edited by hand.
pub(super) fn draw_slab_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(i) = state.build.construction_storeys.slab_selected else {
        return;
    };
    let Some(hs) = zone_body(&state.build.ship_structure, state.build.construction_zone) else {
        return;
    };
    let Some(s) = hs.floors.get(i) else {
        state.build.construction_storeys.slab_selected = None;
        return;
    };
    let (w, d, h) = (hs.width, hs.depth, hs.height);
    let name = slab_name(i, s);
    let storey = hs.storey_of_y(s.top);
    let starts = hs.storeys().iter().any(|st| s.is_floor_of(st));
    let standing = left_standing_without(hs, i);
    let editor = &mut state.build.construction_storeys;
    if editor.greenhouse_builds.as_ref().is_none_or(|(of, _)| *of != i) {
        let ids = Builds::load(&humanity_core::storage::data_dir()).builds.into_iter().map(|b| b.id).collect();
        editor.greenhouse_builds = Some((i, ids));
    }
    let builds = editor.greenhouse_builds.as_ref().map(|(_, ids)| ids.clone()).unwrap_or_default();

    ui.label(RichText::new(name).strong().size(theme.font_size_body).color(theme.text_primary()));
    let top = format!("{:.2}", s.top);
    let place = if starts {
        tf("construction.storeys.slab_floor_of", &[("storey", &storey_name(storey).to_lowercase()), ("height", &top)])
    } else {
        tf("construction.storeys.slab_starts_none", &[("height", &top)])
    };
    ui.label(RichText::new(place).size(theme.font_size_small).color(theme.text_muted()));
    ui.add_space(theme.spacing_xs);

    let mut changed = false;
    let mut moved_storey = false;
    if let Some(s) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone).and_then(|hs| hs.floors.get_mut(i)) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.storeys.label")).color(theme.text_muted()));
            let mut text = s.label.clone().unwrap_or_default();
            if ui
                .add(egui::TextEdit::singleline(&mut text).hint_text(t("construction.storeys.label_placeholder")).desired_width(140.0))
                .hint("construction.storeys.label_hint")
                .changed()
            {
                s.label = if text.trim().is_empty() { None } else { Some(text) };
                changed = true;
            }
        });
        // The footprint by its two corners (the view's corner handles drag the same fields).
        for (tag, which) in [(t("construction.storeys.corner_a"), 0usize), (t("construction.storeys.corner_b"), 1)] {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tag).color(theme.text_muted()));
                let c = if which == 0 { &mut s.a } else { &mut s.b };
                // The axis letters are the same in every language.
                ui.label("x");
                changed |= ui.add(egui::DragValue::new(&mut c.0).speed(0.1).range(0.0..=w).suffix(" m")).hint("construction.storeys.corner_x_hint").changed();
                ui.label("z");
                changed |= ui.add(egui::DragValue::new(&mut c.1).speed(0.1).range(0.0..=d).suffix(" m")).hint("construction.storeys.corner_z_hint").changed();
            });
        }
        let (x0, z0, x1, z1) = s.rect();
        ui.label(
            RichText::new(format!("{:.2} x {:.2} m, {:.1} m2", x1 - x0, z1 - z0, (x1 - x0) * (z1 - z0)))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.storeys.height")).color(theme.text_muted()));
            let r = ui
                .add(egui::DragValue::new(&mut s.top).speed(0.05).range(0.5..=(h - 0.5).max(0.5)).suffix(" m"))
                .hint("construction.storeys.height_hint");
            moved_storey |= r.changed();
            changed |= r.changed();
            ui.label(RichText::new(t("construction.storeys.thickness")).color(theme.text_muted()));
            changed |= ui
                .add(egui::DragValue::new(&mut s.thickness).speed(0.01).range(0.02..=1.0).suffix(" m"))
                .hint("construction.storeys.thickness_hint")
                .changed();
        });
        ui.label(
            RichText::new(tf("construction.storeys.slab_underside", &[("underside", &format!("{:.2}", s.underside()))]))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.storeys.material")).color(theme.text_muted()));
            changed |= ui.selectable_value(&mut s.material, SlabMaterial::Solid, t("construction.storeys.solid")).hint("construction.storeys.solid_hint").changed();
            changed |= ui.selectable_value(&mut s.material, SlabMaterial::Glass, t("construction.storeys.glass")).hint("construction.storeys.glass_hint").changed();
        });
        let what = match s.material {
            SlabMaterial::Solid => t("construction.storeys.material_solid_note"),
            SlabMaterial::Glass => t("construction.storeys.material_glass_note"),
        };
        ui.label(RichText::new(what).size(theme.font_size_small).color(theme.text_muted()));
        if s.material == SlabMaterial::Glass {
            changed |= draw_greenhouse_roof(ui, theme, &mut s.greenhouse, &builds);
        }
    }

    ui.add_space(theme.spacing_md);
    let (walls, zones, pieces) = standing;
    let armed = state.build.construction_storeys.confirm_remove == Some(i);
    let mut remove = false;
    if armed {
        // Each count says its own word ("1 wall", "3 walls"), so the warning reads right at any
        // number.
        ui.label(
            RichText::new(tf(
                "construction.storeys.last_slab_warning",
                &[
                    ("storey", &storey_name(storey).to_lowercase()),
                    ("walls", &tn("construction.storeys.walls_count", walls as i64, &[])),
                    ("zones", &tn("construction.storeys.zones_count", zones as i64, &[])),
                    ("pieces", &tn("construction.storeys.pieces_count", pieces as i64, &[])),
                ],
            ))
            .size(theme.font_size_small)
            .color(theme.warning()),
        );
        ui.horizontal(|ui| {
            remove = ui
                .button(RichText::new(t("construction.storeys.remove_anyway")).color(theme.danger()))
                .hint("construction.storeys.remove_anyway_hint")
                .clicked();
            if ui.button(t("construction.storeys.keep_it")).hint("construction.storeys.keep_it_hint").clicked() {
                state.build.construction_storeys.confirm_remove = None;
            }
        });
    } else if ui
        .button(RichText::new(t("construction.storeys.remove_slab")).color(theme.danger()))
        .hint("construction.storeys.remove_slab_hint")
        .clicked()
    {
        if walls + zones + pieces > 0 {
            state.build.construction_storeys.confirm_remove = Some(i);
        } else {
            remove = true;
        }
    }
    if crate::gui::widgets::touch::small_button(ui, t("construction.storeys.deselect")).hint("construction.storeys.deselect_hint").clicked() {
        state.build.construction_storeys.slab_selected = None;
    }
    if remove {
        remove_slab_in_editor(state, i);
        return;
    }
    if changed {
        state.build.construction_structure_dirty = true;
    }
    if moved_storey {
        // The slab's height moved it, maybe onto another storey: keep working on its storey, so it
        // stays in view.
        select_slab(state, i);
    }
}

/// A GLASS SLAB'S ROOF: flat glass somebody can stand on, or a greenhouse's pitched roof, by its way of
/// building (`builds`: data/homes/greenhouses.ron's ids) and which way its ridge runs. True: changed.
fn draw_greenhouse_roof(ui: &mut egui::Ui, theme: &Theme, roof: &mut Option<GreenhouseRoof>, builds: &[String]) -> bool {
    let was = roof.clone();
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.storeys.roof")).color(theme.text_muted()));
        if ui.selectable_label(roof.is_none(), t("construction.storeys.roof_flat")).hint("construction.storeys.roof_flat_hint").clicked() {
            *roof = None;
        }
        for id in builds {
            let on = roof.as_ref().is_some_and(|r| r.build == *id);
            let name = if builds.len() > 1 { format!("{} ({id})", t("construction.storeys.roof_greenhouse")) } else { t("construction.storeys.roof_greenhouse").to_string() };
            if ui.selectable_label(on, name).hint("construction.storeys.roof_greenhouse_hint").clicked() {
                *roof = Some(GreenhouseRoof { build: id.clone(), ridge: roof.as_ref().map_or(Ridge::Z, |r| r.ridge) });
            }
        }
    });
    if let Some(r) = roof {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.storeys.ridge")).color(theme.text_muted()));
            // The axis letters are the same in every language.
            ui.selectable_value(&mut r.ridge, Ridge::X, "x").hint("construction.storeys.ridge_hint");
            ui.selectable_value(&mut r.ridge, Ridge::Z, "z").hint("construction.storeys.ridge_hint");
        });
        ui.label(RichText::new(t("construction.storeys.roof_greenhouse_note")).size(theme.font_size_small).color(theme.text_muted()));
    }
    *roof != was
}

/// The console's storey and floor-slab verbs (`exec_construction_command` hands them here):
/// `storey [n]`, `add_slab x0 z0 x1 z1 [above|here]`, `rm_slab <n>`, `slab_glass <n> on|off`. The
/// same edits the selector and the slab tools make, counted from 1 like every other console verb.
pub(super) fn exec_storey_command(state: &mut GuiState, parts: &[&str]) -> String {
    let f = |i: usize| -> Option<f32> { parts.get(i).and_then(|s| s.parse::<f32>().ok()) };
    let n = |i: usize| -> Option<usize> { parts.get(i).and_then(|s| s.parse::<usize>().ok()).filter(|n| *n >= 1) };
    // The replies are read in the page's console (and by an agent through the IPC console), so
    // they are words by key too; the verbs and their arguments are the console's own syntax.
    let Some(hs) = zone_body(&state.build.ship_structure, state.build.construction_zone) else {
        return t("construction.storeys.console_no_home").into();
    };
    let es = EditStorey::of(hs, state.build.construction_storeys.chosen);
    match parts.first().copied().unwrap_or_default() {
        "storey" => {
            if let Some(k) = n(1) {
                if k > es.count {
                    return tf("construction.storeys.console_no_storey", &[("n", &k), ("count", &es.count)]);
                }
                choose_storey(state, k - 1);
                state.build.construction_storeys.slab_selected = None;
                return tf("construction.storeys.console_working_on", &[("storey", &storey_name(k - 1).to_lowercase())]);
            }
            let list: Vec<String> = hs
                .storeys()
                .iter()
                .enumerate()
                .map(|(k, s)| {
                    // "* " marks the storey being worked on.
                    let line = tf(
                        "construction.storeys.console_storey_line",
                        &[("name", &storey_name(k)), ("floor", &format!("{:.2}", s.floor)), ("top", &format!("{:.2}", s.top))],
                    );
                    if k == es.index { format!("* {line}") } else { line }
                })
                .collect();
            list.join("\n")
        }
        "add_slab" => {
            let (Some(x0), Some(z0), Some(x1), Some(z1)) = (f(1), f(2), f(3), f(4)) else {
                return t("construction.storeys.console_usage_add_slab").into();
            };
            let draw = if parts.get(5) == Some(&"here") { SlabDraw::Here } else { SlabDraw::Above };
            let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else {
                return t("construction.storeys.console_no_home").into();
            };
            match add_floor_slab(hs, es, draw, (x0, z0), (x1, z1)) {
                Ok(i) => {
                    let top = hs.floors[i].top;
                    state.build.construction_structure_dirty = true;
                    select_slab(state, i);
                    tf(
                        "construction.storeys.console_added_slab",
                        &[
                            ("n", &(i + 1)),
                            ("top", &format!("{top:.2}")),
                            ("storey", &storey_name(state.build.construction_storeys.chosen).to_lowercase()),
                        ],
                    )
                }
                Err(why) => why,
            }
        }
        "rm_slab" => {
            let Some(i) = n(1) else { return t("construction.storeys.console_usage_rm_slab").into() };
            if i > hs.floors.len() {
                return tf("construction.storeys.console_no_slab_have", &[("n", &i), ("count", &hs.floors.len())]);
            }
            remove_slab_in_editor(state, i - 1);
            tf("construction.storeys.console_removed_slab", &[("n", &i)])
        }
        "slab_glass" => {
            let (Some(i), Some(on)) = (n(1), parts.get(2)) else { return t("construction.storeys.console_usage_slab_glass").into() };
            let Some(s) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone).and_then(|hs| hs.floors.get_mut(i - 1)) else {
                return tf("construction.storeys.console_no_slab", &[("n", &i)]);
            };
            s.material = if *on == "on" { SlabMaterial::Glass } else { SlabMaterial::Solid };
            state.build.construction_structure_dirty = true;
            if *on == "on" {
                tf("construction.storeys.console_slab_is_glass", &[("n", &i)])
            } else {
                tf("construction.storeys.console_slab_is_solid", &[("n", &i)])
            }
        }
        other => tf("construction.storeys.console_unknown_verb", &[("verb", &other)]),
    }
}

// ── The panel's choices on the GUI state (the engine and the HUD call these too) ────────────────

/// Work on storey `k` of the edited body (kept in range). Drops a half-drawn slab's or wall's
/// first corner, which was on the old storey's plan, and a selected machine that is not on the
/// new storey (`machine_on_storey`; the increment 7 follow-ups, 2026-10-22: it stayed selected,
/// its handles hidden by the cut-away when it stood over the storey chosen, so the right panel
/// worked on a machine nobody could see).
pub(crate) fn choose_storey(g: &mut GuiState, k: usize) {
    let count = zone_body(&g.build.ship_structure, g.build.construction_zone).map_or(1, |hs| hs.storeys().len());
    let k = k.min(count.saturating_sub(1));
    if k != g.build.construction_storeys.chosen {
        g.build.construction_storeys.chosen = k;
        g.build.construction_storeys.draw_start = None;
        g.build.construction_wall_start = None;
        if g.build.construction_machine_selected.as_deref().is_some_and(|id| !machine_on_storey(g, id, k)) {
            g.build.construction_machine_selected = None;
        }
    }
}

/// True when the household's machine `id` stands on storey `k` of the edited zone: it is in that
/// zone (`MachineInstance::zone`) and its foot (its placement's height over the zone's floor) is on
/// that storey, by the body's own storeys, the rule the cut-away hides it by (`CutAway::hides`: a
/// machine at or over the top of the storey being edited is taken out with the floors over it).
fn machine_on_storey(g: &GuiState, id: &str, k: usize) -> bool {
    let (Some(hs), Some(ship), Some(home)) = (zone_body(&g.build.ship_structure, g.build.construction_zone), g.build.ship_structure.as_ref(), g.homes.home_machines.as_ref()) else {
        return false;
    };
    let zone_id = ship.zones.get(g.build.construction_zone).map_or("", |z| z.id.as_str());
    home.all_instances().into_iter().find(|m| m.id == id).is_some_and(|m| m.zone == zone_id && storey_index(&hs.storeys(), m.offset.1) == k)
}

/// Let go of every selection in the editor but the slab's (a slab selected takes the right panel
/// alone).
fn clear_other_selections(g: &mut GuiState) {
    g.build.construction_wall_selected = None;
    g.build.construction_structure_selected = None;
    g.build.construction_light_selected = None;
    g.build.construction_machine_selected = None;
    g.build.construction_road_node_selected = None;
    g.build.construction_conduit_node_selected = None;
    g.build.construction_connection_selected = None;
    g.build.construction_zone_selected = None;
}

/// SELECT floor slab `i` of the edited body (its detail fills the right panel) and work on the
/// storey it is the floor of, so it is in view and its corners are on the plan.
pub(crate) fn select_slab(g: &mut GuiState, i: usize) {
    let Some(k) = zone_body(&g.build.ship_structure, g.build.construction_zone).and_then(|hs| hs.floors.get(i).map(|s| hs.storey_of_y(s.top))) else {
        return;
    };
    clear_other_selections(g);
    g.build.construction_storeys.slab_selected = Some(i);
    g.build.construction_storeys.confirm_remove = None;
    choose_storey(g, k);
}

/// REMOVE floor slab `i` of the edited body (the panel's Remove, the object list's x): it is gone,
/// nothing is selected, and the chosen storey stays in range (its storey may have gone with it).
pub(crate) fn remove_slab_in_editor(g: &mut GuiState, i: usize) {
    if zone_body_mut(&mut g.build.ship_structure, g.build.construction_zone).and_then(|hs| remove_floor_slab(hs, i)).is_some() {
        g.build.construction_structure_dirty = true;
    }
    g.build.construction_storeys.slab_selected = None;
    g.build.construction_storeys.confirm_remove = None;
    let k = g.build.construction_storeys.chosen;
    choose_storey(g, k);
    // `choose_storey` changes nothing when the index is still in range; the storey under it may
    // still have gone, so clamp the stored index too.
    let count = zone_body(&g.build.ship_structure, g.build.construction_zone).map_or(1, |hs| hs.storeys().len());
    g.build.construction_storeys.chosen = g.build.construction_storeys.chosen.min(count.saturating_sub(1));
}

/// Turn the floor-slab drawing tool on (`draw`) or off (None). It is a shape of the drawing tool,
/// so the wall tool's mode comes on and off with it, and a half-drawn wall is dropped.
pub(crate) fn set_slab_tool(g: &mut GuiState, draw: Option<SlabDraw>) {
    g.build.construction_storeys.draw = draw;
    g.build.construction_storeys.draw_start = None;
    g.build.construction_storeys.note.clear();
    g.build.construction_wall_start = None;
    g.build.construction_wall_mode = draw.is_some();
    g.build.construction_wall_guard = false;
    if draw.is_some() {
        // The drawing tool takes the click from every held placement (the press chain in lib.rs).
        g.build.construction_place_type = None;
        g.build.construction_place_light = None;
        g.build.construction_structure_type = None;
        g.build.construction_place_conduit_node = false;
        g.build.water.tool = None;
    }
}

/// `storey_cut_key` from the GUI state alone (the HUD and its overlay ask it).
pub(crate) fn storey_cut_key_of(g: &GuiState) -> Option<(usize, usize)> {
    if !g.build.construction_active {
        return None;
    }
    let es = zone_body(&g.build.ship_structure, g.build.construction_zone).map(|hs| EditStorey::of(hs, g.build.construction_storeys.chosen))?;
    es.has_above().then_some((g.build.construction_zone, es.index))
}

/// `editor_cut` from the GUI state alone: what the HUD's machine labels and the build editor's
/// overlay follow, so they hide with what the cut-away hides.
pub(crate) fn editor_cut_of(g: &GuiState) -> Option<CutAway> {
    let (zone, k) = storey_cut_key_of(g)?;
    cut_away_of(g.build.ship_structure.as_ref()?, zone, k)
}
