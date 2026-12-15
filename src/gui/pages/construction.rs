//! Construction editor (v0.455+). Three columns: a LEFT room tree (the table of contents for
//! the home, the "main room"), the CENTER 3D orbit viewport (the astral camera), and a RIGHT
//! details pane for the selected room (its walls, position, size). The number panel + the 3D
//! grab edit the same `gui_state.construction_rooms` mirror; `construction_dirty` drives the
//! live rebuild; "Save layout" writes the RON. (3-column restructure v0.467.)
//!
//! The panel only edits `gui_state`; the engine owns the layout + rebuild + save + the 3D grab.

use egui::{Context, RichText};

use crate::gui::theme::Theme;
use crate::gui::widgets::Hint as _;
use crate::gui::{EditorOpening, EditorOpeningKind, GuiState};
use humanity_core::i18n::{t, t_marked, tf, tn};
use humanity_ship::fibonacci::WallKind;
use humanity_ship::home_structure::{Opening, OpeningKind};
use humanity_ship::ship_structure::{zone_body, zone_body_mut};

// The ship-level tools at the top of the left panel (zone selector, corridors, plots and
// districts), in pages/construction/ship_tools.rs.
mod ship_tools;
use ship_tools::{draw_corridor_section, draw_plots_and_districts, draw_ship_zone_selector};
// The storey selector, the floor-slab tools and the slab detail panel (ship homes increment 7),
// in pages/construction/storeys.rs.
pub(crate) mod storeys;
pub use storeys::StoreyEditor;
// A room's and a wall's finish (skirting, crown, trim material), in pages/construction/finishes.rs.
mod finishes;

/// A room's side by its wall index (0 north, 1 south, 2 west, 3 east), by key.
fn wall_side_word(i: usize) -> &'static str {
    match i {
        0 => t("construction.page.side_north"),
        1 => t("construction.page.side_south"),
        2 => t("construction.page.side_west"),
        _ => t("construction.page.side_east"),
    }
}

/// A whole-wall kind's words, by key. (`WallKind::label` in humanity-ship keeps the English that
/// logs and tools read; what a person reads comes from here.)
fn wall_kind_word(k: WallKind) -> &'static str {
    match k {
        WallKind::Auto => t("construction.page.wall_kind_auto"),
        WallKind::Solid => t("construction.page.wall_kind_solid"),
        WallKind::Door => t("construction.page.wall_kind_door"),
        WallKind::Window => t("construction.page.wall_kind_window"),
        WallKind::Open => t("construction.page.wall_kind_open"),
        WallKind::Mirror => t("construction.page.wall_kind_mirror"),
    }
}

/// A placed opening's kind (the room editor's openings), by key.
fn editor_opening_word(k: EditorOpeningKind) -> &'static str {
    match k {
        EditorOpeningKind::Door => t("construction.page.kind_door"),
        EditorOpeningKind::Window => t("construction.page.kind_window"),
        EditorOpeningKind::Airlock => t("construction.page.kind_airlock"),
    }
}

/// A door lock's state, by key (was its Debug name).
fn lock_state_word(s: humanity_ship::lock_types::LockState) -> &'static str {
    use humanity_ship::lock_types::LockState;
    match s {
        LockState::Locked => t("construction.page.lock_locked"),
        LockState::Unlocked => t("construction.page.lock_unlocked"),
        LockState::Broken => t("construction.page.lock_broken"),
    }
}

/// Door/window animation styles, loaded from `data/blueprints/opening_styles.ron` (v0.931,
/// infinite-of-x: was a hardcoded array; rows since character animation rung 2b, 2026-11-10, read
/// by `door_anim::opening_styles`). The opening stores the chosen id; door_anim animates from it.
fn opening_styles() -> impl Iterator<Item = &'static String> {
    humanity_systems::door_anim::opening_styles().iter().map(|s| &s.id)
}

pub fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    // v0.534: when the home is a HomeStructure (a FIXED box + freely-drawn interior walls), the
    // editor is the node/wall editor. The legacy room-AABB editor below stays for other structures.
    if state.build.ship_structure.is_some() {
        draw_wall_editor(ctx, theme, state);
        return;
    }
    // ── FOOTER: the placement palette (v0.527), a game-style bottom bar. Added first so it spans
    //    the full width with the side panels above it. Pick a category, click an item to place it
    //    in the selected room (viewport click-to-place is the next step). ──
    draw_palette(ctx, theme, state);

    // ── LEFT: the room tree / table of contents for the home (the "main room") ──
    ctx.root_ui(|root| egui::Panel::left("construction_rooms")
        .resizable(true)
        .default_size(190.0)
        .show(root, |ui| {
            ui.add_space(theme.spacing_md);
            // The top-level container is a STRUCTURE (a home / mall / ship / base); it contains
            // Rooms. (terminology locked with the operator, v0.468.)
            ui.label(RichText::new(t("construction.page.rooms_structure")).size(theme.font_size_body).strong().color(theme.text_primary()));
            ui.label(RichText::new(t("construction.page.rooms_home")).size(theme.font_size_small).color(theme.text_muted()));
            ui.add_space(theme.spacing_xs);
            // ── Level (storey) selector (v0.471): focus the tree on one floor at a time. New
            //    rooms are created on the active level; multistory homes + the mall stack in Y.
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("construction.page.rooms_level")).size(theme.font_size_small).color(theme.text_muted()));
                if crate::gui::widgets::touch::small_button(ui, "-").hint("construction.page.rooms_level_down_hint").clicked() { state.build.construction_level -= 1; }
                let lvl = state.build.construction_level;
                let lbl = if lvl == 0 { t("construction.page.rooms_ground").to_string() } else { format!("{lvl}") };
                ui.label(RichText::new(lbl).strong().color(theme.accent()));
                if crate::gui::widgets::touch::small_button(ui, "+").hint("construction.page.rooms_level_up_hint").clicked() { state.build.construction_level += 1; }
            });
            let active_level = state.build.construction_level;
            let here = state.build.construction_rooms.iter().filter(|r| r.level == active_level).count();
            let total = state.build.construction_rooms.len();
            ui.label(RichText::new(tn("construction.page.rooms_count", here as i64, &[("total", &total)]))
                .size(theme.font_size_small).color(theme.text_muted()));
            ui.add_space(theme.spacing_sm);
            egui::ScrollArea::vertical().id_salt("rooms_tree").show(ui, |ui| {
                let n = state.build.construction_rooms.len();
                for ri in 0..n {
                    // Filter the tree to the active storey (the room indices stay real, so a
                    // selection on another level remains valid; the level stepper reveals it).
                    if state.build.construction_rooms[ri].level != active_level { continue; }
                    let name = state.build.construction_rooms[ri].id.clone();
                    let selected = state.build.construction_selected_room == Some(ri);
                    // A selected label sits on the accent selection fill, so
                    // its text takes the on-accent ink. Accent text on the
                    // accent fill drew the selected room (and the selected
                    // palette tab, same fix below) as a blank orange bar.
                    let label = RichText::new(format!("  {name}"))
                        .color(if selected { theme.text_on_accent() } else { theme.text_secondary() });
                    if ui.selectable_label(selected, label).hint("construction.page.rooms_select_hint").clicked() {
                        state.build.construction_selected_room = Some(ri);
                    }
                }
            });
            ui.add_space(theme.spacing_sm);
            ui.separator();
            ui.label(RichText::new(t("construction.page.rooms_add_room")).strong().color(theme.text_primary()));
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("construction_add_type")
                    .selected_text(state.build.construction_add_type.clone())
                    .show_ui(ui, |ui| {
                        let opts = state.build.construction_room_types.clone();
                        for rt in opts {
                            ui.selectable_value(&mut state.build.construction_add_type, rt.clone(), rt).hint("construction.page.rooms_add_type_option_hint");
                        }
                    })
                    .response
                    .hint("construction.page.rooms_add_type_hint");
                if ui.button(RichText::new(t("construction.page.add")).strong()).hint("construction.page.rooms_add_hint").clicked()
                    && !state.build.construction_add_type.is_empty()
                {
                    let base = state.build.construction_add_type.clone();
                    let mut id = base.clone();
                    let mut k = 2;
                    while state.build.construction_rooms.iter().any(|r| r.id == id) {
                        id = format!("{base}_{k}");
                        k += 1;
                    }
                    let h = state.build.construction_height.max(2.5);
                    state.build.construction_rooms.push(crate::gui::ConstructionRoom {
                        id,
                        walls: [WallKind::Auto; 4],
                        wall_offsets: [0.0; 4],
                        openings: Vec::new(),
                        level: active_level, // new rooms land on the floor you are viewing
                        position: Some([0.0, 0.0, 0.0]),
                        dimensions: [4.0, h, 4.0],
                        material_type: 1,
                        color: [0.5, 0.5, 0.55, 1.0],
                    });
                    state.build.construction_selected_room = Some(state.build.construction_rooms.len() - 1);
                    state.build.construction_dirty = true;
                }
            });
        }));

    // ── RIGHT: details for the selected room + home-level controls ──
    ctx.root_ui(|root| egui::Panel::right("construction_details")
        .resizable(true)
        .default_size(300.0)
        .show(root, |ui| {
            ui.add_space(theme.spacing_md);
            ui.label(RichText::new(t("construction.page.rooms_title")).size(theme.font_size_body).strong().color(theme.text_primary()));
            ui.label(
                RichText::new(t("construction.page.rooms_controls"))
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            );
            ui.checkbox(&mut state.build.construction_plan_view,
                RichText::new(t("construction.page.rooms_plan_view")).size(theme.font_size_small).color(theme.text_muted()))
                .hint("construction.page.rooms_plan_view_hint");
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("construction.page.rooms_ceiling")).color(theme.text_secondary()));
                if crate::gui::widgets::slider(ui, theme, egui::Slider::new(&mut state.build.construction_height, 2.5..=12.0).suffix(" m")).hint("construction.page.rooms_ceiling_hint").changed() {
                    state.build.construction_dirty = true;
                }
            });
            ui.add_space(theme.spacing_sm);
            ui.separator();

            // Clamp a stale selection (a room may have been deleted).
            if let Some(ri) = state.build.construction_selected_room {
                if ri >= state.build.construction_rooms.len() {
                    state.build.construction_selected_room = None;
                }
            }

            egui::ScrollArea::vertical().id_salt("details_scroll").show(ui, |ui| {
                if let Some(ri) = state.build.construction_selected_room {
                    let name = state.build.construction_rooms[ri].id.clone();
                    ui.label(RichText::new(name).strong().size(theme.font_size_body).color(theme.text_primary()));
                    ui.add_space(theme.spacing_xs);
                    // ---- Storey (v0.471): move this room between floors. World Y = level * story
                    // height; adjacency is level-aware so a stacked room never cuts a door downward.
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("construction.page.rooms_storey")).size(theme.font_size_small).color(theme.text_muted()));
                        if crate::gui::widgets::touch::small_button(ui, "-").hint("construction.page.rooms_storey_down_hint").clicked() {
                            state.build.construction_rooms[ri].level -= 1;
                            state.build.construction_dirty = true;
                        }
                        let rl = state.build.construction_rooms[ri].level;
                        let rlbl = if rl == 0 { t("construction.page.rooms_ground").to_string() } else { tf("construction.page.rooms_level_n", &[("n", &rl)]) };
                        ui.label(RichText::new(rlbl).color(theme.text_secondary()));
                        if crate::gui::widgets::touch::small_button(ui, "+").hint("construction.page.rooms_storey_up_hint").clicked() {
                            state.build.construction_rooms[ri].level += 1;
                            state.build.construction_dirty = true;
                        }
                    });
                    ui.add_space(theme.spacing_xs);
                    // ---- Wall character (whole-wall): Solid / Auto / Open / Mirror. Doors and
                    // windows are now PLACED OBJECTS (the Openings list below), not wall kinds.
                    ui.label(RichText::new(t("construction.page.rooms_walls")).strong().color(theme.text_primary()));
                    const WALL_CHOICES: [WallKind; 4] =
                        [WallKind::Solid, WallKind::Auto, WallKind::Open, WallKind::Mirror];
                    for wi in 0..4 {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(wall_side_word(wi)).size(theme.font_size_small).color(theme.text_muted()));
                            let cur = state.build.construction_rooms[ri].walls[wi];
                            egui::ComboBox::from_id_salt(("wall", ri, wi))
                                .selected_text(wall_kind_word(cur))
                                .show_ui(ui, |ui| {
                                    for kd in WALL_CHOICES {
                                        if ui.selectable_value(&mut state.build.construction_rooms[ri].walls[wi], kd, wall_kind_word(kd)).hint("construction.page.rooms_wall_kind_option_hint").changed() {
                                            state.build.construction_dirty = true;
                                        }
                                    }
                                })
                                .response
                                .hint("construction.page.rooms_wall_kind_hint");
                        });
                    }
                    ui.add_space(theme.spacing_xs);
                    ui.separator();
                    // ---- Openings (placed objects cut into otherwise-solid walls) ----
                    // Re-clamp every opening to its wall first: a room resize can shrink a wall,
                    // so this keeps the stored value equal to the real on-wall placement.
                    {
                        let ceiling = state.build.construction_height.max(2.5);
                        let room = &mut state.build.construction_rooms[ri];
                        for op in room.openings.iter_mut() {
                            let len = if op.wall < 2 { room.dimensions[0] } else { room.dimensions[2] };
                            op.w = op.w.clamp(0.4, len.max(0.4));
                            op.h = op.h.clamp(0.4, ceiling.max(0.4));
                            let hw = op.w * 0.5;
                            op.u = op.u.clamp(hw, (len - hw).max(hw));
                            if op.kind.floor_pinned() {
                                op.v = op.h * 0.5;
                            } else {
                                let hh = op.h * 0.5;
                                op.v = op.v.clamp(hh, (ceiling - hh).max(hh));
                            }
                        }
                    }
                    ui.label(RichText::new(t("construction.page.openings")).strong().color(theme.text_primary()));
                    ui.label(
                        RichText::new(t("construction.page.rooms_openings_note"))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                    ui.horizontal(|ui| {
                        for kind in EditorOpeningKind::ALL {
                            if ui.button(tf("construction.page.add_kind", &[("kind", &editor_opening_word(kind))])).hint("construction.page.rooms_add_opening_hint").clicked() {
                                let (w, h) = kind.default_size();
                                let room = &state.build.construction_rooms[ri];
                                let wall = (0..4).find(|&wi| room.walls[wi] != WallKind::Open).unwrap_or(0);
                                let len = if wall < 2 { room.dimensions[0] } else { room.dimensions[2] };
                                let ceiling = state.build.construction_height.max(2.5);
                                let u = (len * 0.5).clamp(w * 0.5, (len - w * 0.5).max(w * 0.5));
                                let v = if kind.floor_pinned() {
                                    h * 0.5
                                } else {
                                    (0.9 + h * 0.5).min(ceiling - h * 0.5).max(h * 0.5)
                                };
                                state.build.construction_rooms[ri].openings.push(EditorOpening { kind, wall, u, v, w, h });
                                state.build.construction_dirty = true;
                            }
                        }
                    });
                    let mut remove_op: Option<usize> = None;
                    let n_op = state.build.construction_rooms[ri].openings.len();
                    for oi in 0..n_op {
                        let ceiling = state.build.construction_height.max(2.5);
                        ui.separator();
                        ui.horizontal(|ui| {
                            let cur = state.build.construction_rooms[ri].openings[oi].kind;
                            egui::ComboBox::from_id_salt(("op_kind", ri, oi))
                                .selected_text(editor_opening_word(cur))
                                .show_ui(ui, |ui| {
                                    for k in EditorOpeningKind::ALL {
                                        if ui.selectable_value(&mut state.build.construction_rooms[ri].openings[oi].kind, k, editor_opening_word(k)).hint("construction.page.rooms_opening_kind_option_hint").changed() {
                                            if k.floor_pinned() {
                                                let oh = state.build.construction_rooms[ri].openings[oi].h;
                                                state.build.construction_rooms[ri].openings[oi].v = oh * 0.5;
                                            }
                                            state.build.construction_dirty = true;
                                        }
                                    }
                                })
                                .response
                                .hint("construction.page.rooms_opening_kind_hint");
                            let cur_wall = state.build.construction_rooms[ri].openings[oi].wall;
                            egui::ComboBox::from_id_salt(("op_wall", ri, oi))
                                .selected_text(wall_side_word(cur_wall))
                                .show_ui(ui, |ui| {
                                    for wi in 0..4 {
                                        if ui.selectable_value(&mut state.build.construction_rooms[ri].openings[oi].wall, wi, wall_side_word(wi)).hint("construction.page.rooms_opening_wall_option_hint").changed() {
                                            state.build.construction_dirty = true;
                                        }
                                    }
                                })
                                .response
                                .hint("construction.page.rooms_opening_wall_hint");
                            if crate::gui::widgets::touch::small_button(ui, RichText::new(t("construction.page.remove")).color(theme.danger())).hint("construction.page.rooms_opening_remove_hint").clicked() {
                                remove_op = Some(oi);
                            }
                        });
                        let wall = state.build.construction_rooms[ri].openings[oi].wall;
                        let len = state.build.construction_rooms[ri].wall_len(wall);
                        let floor = state.build.construction_rooms[ri].openings[oi].kind.floor_pinned();
                        ui.horizontal(|ui| {
                            let op = &mut state.build.construction_rooms[ri].openings[oi];
                            let hw = (op.w * 0.5).min(len * 0.5);
                            ui.label(RichText::new(t("construction.page.rooms_along")).size(theme.font_size_small).color(theme.text_muted()));
                            if ui.add(egui::DragValue::new(&mut op.u).speed(0.05).suffix(" m").range(hw..=(len - hw).max(hw))).hint("construction.page.rooms_opening_along_hint").changed() {
                                state.build.construction_dirty = true;
                            }
                            if !floor {
                                let hh = (op.h * 0.5).min(ceiling * 0.5);
                                ui.label(RichText::new(t("construction.page.rooms_up")).size(theme.font_size_small).color(theme.text_muted()));
                                if ui.add(egui::DragValue::new(&mut op.v).speed(0.05).suffix(" m").range(hh..=(ceiling - hh).max(hh))).hint("construction.page.rooms_opening_up_hint").changed() {
                                    state.build.construction_dirty = true;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            let op = &mut state.build.construction_rooms[ri].openings[oi];
                            ui.label(RichText::new(t("construction.page.width_short")).size(theme.font_size_small).color(theme.text_muted()));
                            if ui.add(egui::DragValue::new(&mut op.w).speed(0.05).suffix(" m").range(0.4..=len.max(0.4))).hint("construction.page.rooms_opening_width_hint").changed() {
                                state.build.construction_dirty = true;
                            }
                            ui.label(RichText::new(t("construction.page.height_short")).size(theme.font_size_small).color(theme.text_muted()));
                            if ui.add(egui::DragValue::new(&mut op.h).speed(0.05).suffix(" m").range(0.4..=ceiling.max(0.4))).hint("construction.page.rooms_opening_height_hint").changed() {
                                state.build.construction_dirty = true;
                            }
                        });
                    }
                    if let Some(oi) = remove_op {
                        if oi < state.build.construction_rooms[ri].openings.len() {
                            state.build.construction_rooms[ri].openings.remove(oi);
                            state.build.construction_dirty = true;
                        }
                    }
                    ui.add_space(theme.spacing_xs);
                    ui.separator();
                    // Position: pin (explicit) vs computed.
                    ui.horizontal(|ui| {
                        let mut pinned = state.build.construction_rooms[ri].position.is_some();
                        if ui.checkbox(&mut pinned, RichText::new(t("construction.page.rooms_pin")).size(theme.font_size_small).color(theme.text_muted())).hint("construction.page.rooms_pin_hint").changed() {
                            state.build.construction_rooms[ri].position = if pinned { Some([0.0, 0.0, 0.0]) } else { None };
                            state.build.construction_dirty = true;
                        }
                    });
                    if state.build.construction_rooms[ri].position.is_some() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("X").size(theme.font_size_small).color(theme.text_muted()));
                            let pos = state.build.construction_rooms[ri].position.as_mut().unwrap();
                            let cx = ui.add(egui::DragValue::new(&mut pos[0]).speed(0.1).suffix(" m").range(-200.0..=200.0)).hint("construction.page.rooms_pos_x_hint").changed();
                            ui.label(RichText::new("Z").size(theme.font_size_small).color(theme.text_muted()));
                            let cz = ui.add(egui::DragValue::new(&mut pos[2]).speed(0.1).suffix(" m").range(-200.0..=200.0)).hint("construction.page.rooms_pos_z_hint").changed();
                            if cx || cz { state.build.construction_dirty = true; }
                        });
                    }
                    // Size (width x depth; height is the global ceiling slider).
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("construction.page.width_short")).size(theme.font_size_small).color(theme.text_muted()));
                        let d = &mut state.build.construction_rooms[ri].dimensions;
                        let cw = ui.add(egui::DragValue::new(&mut d[0]).speed(0.1).suffix(" m").range(0.5..=80.0)).hint("construction.page.rooms_width_hint").changed();
                        ui.label(RichText::new(t("construction.page.depth_short")).size(theme.font_size_small).color(theme.text_muted()));
                        let cd = ui.add(egui::DragValue::new(&mut d[2]).speed(0.1).suffix(" m").range(0.5..=80.0)).hint("construction.page.rooms_depth_hint").changed();
                        if cw || cd { state.build.construction_dirty = true; }
                    });
                    ui.add_space(theme.spacing_xs);
                    ui.separator();
                    // ── Machines in this room (v0.519: home-design parity -- players can
                    //    finally place machines, the same home.ron the AI edits). ──
                    ui.label(RichText::new(t("construction.page.rooms_machines")).strong().color(theme.text_primary()));
                    {
                        let room_id = state.build.construction_rooms[ri].id.clone();
                        // Offset reach is derived from THIS room's real size (v0.522): a machine
                        // can be placed anywhere from the center out to a wall, but not past it.
                        // Was a fixed +/-40 m / 0..10 m, which left big rooms (the 144 m hangar)
                        // mostly unreachable and let machines clip through low (5 m) ceilings.
                        let room_dims = state.build.construction_rooms[ri].dimensions; // [W, H, D]
                        let hx = (room_dims[0] * 0.5).max(0.5); // half-width  -> x reach
                        let hz = (room_dims[2] * 0.5).max(0.5); // half-depth  -> z reach
                        let hy = room_dims[1].max(0.5); //          ceiling height -> y reach
                        // Collect display data under an immutable borrow, then mutate after.
                        let mut catalog_types: Vec<(String, String)> = Vec::new(); // (id, label)
                        let mut in_room: Vec<(usize, String)> = Vec::new(); // (instance idx, label)
                        let mut room_machine_ids: Vec<(String, String)> = Vec::new(); // (id, label) in this room
                        let mut all_machine_ids: Vec<(String, String)> = Vec::new(); // (id, "label (room)") all machines
                        let mut conns_here: Vec<(usize, String, String, String)> = Vec::new(); // (conn idx, from-disp, to-disp, kind)
                        if let Some(home) = &state.homes.home_machines {
                            catalog_types = home
                                .catalog
                                .iter()
                                .map(|(id, d)| (id.clone(), if d.label.is_empty() { id.clone() } else { d.label.clone() }))
                                .collect();
                            catalog_types.sort_by(|a, b| a.1.cmp(&b.1));
                            // One pass over the explicit instances: the per-room list, the
                            // connection-picker pools, and an id -> "label (room)" display map.
                            let mut id_disp: std::collections::HashMap<&str, String> = std::collections::HashMap::new();
                            for (i, inst) in home.instances.iter().enumerate() {
                                let label = home
                                    .catalog
                                    .get(&inst.machine)
                                    .map(|d| if d.label.is_empty() { inst.machine.clone() } else { d.label.clone() })
                                    .unwrap_or_else(|| inst.machine.clone());
                                let disp = format!("{label} ({})", inst.room);
                                if inst.room == room_id {
                                    in_room.push((i, label.clone()));
                                    room_machine_ids.push((inst.id.clone(), label.clone()));
                                }
                                all_machine_ids.push((inst.id.clone(), disp.clone()));
                                id_disp.insert(inst.id.as_str(), disp);
                            }
                            // Connections whose source is a machine in THIS room (anchor on `from`
                            // so a connection is listed once, in its source room).
                            for (ci, c) in home.connections.iter().enumerate() {
                                if room_machine_ids.iter().any(|(id, _)| id == &c.from) {
                                    let from_d = id_disp.get(c.from.as_str()).cloned().unwrap_or_else(|| c.from.clone());
                                    let to_d = id_disp.get(c.to.as_str()).cloned().unwrap_or_else(|| c.to.clone());
                                    conns_here.push((ci, from_d, to_d, c.kind.clone()));
                                }
                            }
                        }
                        let mut remove_idx: Option<usize> = None;
                        let mut add_machine: Option<String> = None;
                        let mut remove_conn_idx: Option<usize> = None;
                        let mut add_conn: Option<(String, String, String)> = None;
                        // Any machine edit this frame -> ask the engine to refresh the live 3D view
                        // (so a move/add/remove/connect shows immediately, not on re-entry). (v0.525)
                        let mut machines_changed = false;
                        if state.homes.home_machines.is_none() {
                            ui.label(RichText::new(t("construction.page.rooms_no_layout")).size(theme.font_size_small).color(theme.text_muted()));
                        } else {
                            if in_room.is_empty() {
                                ui.label(RichText::new(t("construction.page.rooms_none_here")).size(theme.font_size_small).color(theme.text_muted()));
                            }
                            for (idx, label) in &in_room {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(label).size(theme.font_size_small).color(theme.text_secondary()));
                                    if crate::gui::widgets::touch::small_button(ui, RichText::new(t("construction.page.remove")).size(theme.font_size_small).color(theme.danger())).hint("construction.page.rooms_machine_remove_hint").clicked() {
                                        remove_idx = Some(*idx);
                                    }
                                });
                                // Offset from the room center: x/z place it on the floor, y is
                                // height off the floor. Dragging now moves the machine LIVE in the
                                // 3D view (v0.525); persists on "Save machines".
                                if let Some(inst) =
                                    state.homes.home_machines.as_mut().and_then(|h| h.instances.get_mut(*idx))
                                {
                                    ui.horizontal(|ui| {
                                        ui.add_space(theme.spacing_sm);
                                        machines_changed |= ui.add(egui::DragValue::new(&mut inst.offset.0).speed(0.05).prefix("x ").suffix(" m").range(-hx..=hx)).hint("construction.page.rooms_machine_x_hint").changed();
                                        machines_changed |= ui.add(egui::DragValue::new(&mut inst.offset.2).speed(0.05).prefix("z ").suffix(" m").range(-hz..=hz)).hint("construction.page.rooms_machine_z_hint").changed();
                                        machines_changed |= ui.add(egui::DragValue::new(&mut inst.offset.1).speed(0.05).prefix("y ").suffix(" m").range(0.0..=hy)).hint("construction.page.rooms_machine_y_hint").changed();
                                    });
                                }
                            }
                            ui.add_space(theme.spacing_xs);
                            if state.homes.home_machine_add_type.is_empty() {
                                if let Some((id, _)) = catalog_types.first() {
                                    state.homes.home_machine_add_type = id.clone();
                                }
                            }
                            ui.horizontal(|ui| {
                                let cur = catalog_types
                                    .iter()
                                    .find(|(id, _)| *id == state.homes.home_machine_add_type)
                                    .map(|(_, l)| l.clone())
                                    .unwrap_or_else(|| state.homes.home_machine_add_type.clone());
                                egui::ComboBox::from_id_salt(("add_machine", ri))
                                    .selected_text(cur)
                                    .show_ui(ui, |ui| {
                                        for (id, label) in &catalog_types {
                                            ui.selectable_value(&mut state.homes.home_machine_add_type, id.clone(), label.as_str()).hint("construction.page.rooms_machine_type_option_hint");
                                        }
                                    })
                                    .response
                                    .hint("construction.page.rooms_machine_type_hint");
                                if ui.button(t("construction.page.add")).hint("construction.page.rooms_machine_add_hint").clicked() {
                                    add_machine = Some(state.homes.home_machine_add_type.clone());
                                }
                            });
                            // ── Connections (Stage 2, v0.523): wire this room's machines to
                            //    others (power / water / nutrient / fuel / air / waste) -- the same
                            //    connections the AI authors in home.ron, now player-editable. ──
                            ui.add_space(theme.spacing_xs);
                            ui.label(RichText::new(t("construction.page.connections")).strong().color(theme.text_primary()));
                            if conns_here.is_empty() {
                                ui.label(RichText::new(t("construction.page.rooms_no_conns")).size(theme.font_size_small).color(theme.text_muted()));
                            }
                            for (ci, from_d, to_d, kind) in &conns_here {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{from_d}  ->  {to_d}  ({})", utility_word(kind))).size(theme.font_size_small).color(theme.text_secondary()));
                                    if crate::gui::widgets::touch::small_button(ui, RichText::new(t("construction.page.remove")).size(theme.font_size_small).color(theme.danger())).hint("construction.page.rooms_conn_remove_hint").clicked() {
                                        remove_conn_idx = Some(*ci);
                                    }
                                });
                            }
                            // Add a connection: from a machine in this room -> any machine, by kind.
                            if !room_machine_ids.is_empty() && !all_machine_ids.is_empty() {
                                // Keep the pickers pointing at valid ids (a placement/removal can
                                // invalidate the previous pick).
                                if !room_machine_ids.iter().any(|(id, _)| id == &state.homes.home_conn_from) {
                                    state.homes.home_conn_from = room_machine_ids[0].0.clone();
                                }
                                if !all_machine_ids.iter().any(|(id, _)| id == &state.homes.home_conn_to) {
                                    state.homes.home_conn_to = all_machine_ids[0].0.clone();
                                }
                                ui.horizontal(|ui| {
                                    let from_disp = room_machine_ids.iter().find(|(id, _)| id == &state.homes.home_conn_from).map(|(_, l)| l.clone()).unwrap_or_default();
                                    egui::ComboBox::from_id_salt(("conn_from", ri)).selected_text(from_disp).width(90.0).show_ui(ui, |ui| {
                                        for (id, label) in &room_machine_ids {
                                            ui.selectable_value(&mut state.homes.home_conn_from, id.clone(), label.as_str()).hint("construction.page.rooms_conn_from_option_hint");
                                        }
                                    }).response.hint("construction.page.rooms_conn_from_hint");
                                    ui.label(RichText::new("->").size(theme.font_size_small).color(theme.text_muted()));
                                    let to_disp = all_machine_ids.iter().find(|(id, _)| id == &state.homes.home_conn_to).map(|(_, l)| l.clone()).unwrap_or_default();
                                    egui::ComboBox::from_id_salt(("conn_to", ri)).selected_text(to_disp).width(120.0).show_ui(ui, |ui| {
                                        for (id, label) in &all_machine_ids {
                                            ui.selectable_value(&mut state.homes.home_conn_to, id.clone(), label.as_str()).hint("construction.page.rooms_conn_to_option_hint");
                                        }
                                    }).response.hint("construction.page.rooms_conn_to_hint");
                                });
                                ui.horizontal(|ui| {
                                    ui.add_space(theme.spacing_sm);
                                    egui::ComboBox::from_id_salt(("conn_kind", ri)).selected_text(utility_word(&state.homes.home_conn_kind).to_string()).width(80.0).show_ui(ui, |ui| {
                                        for k in ["power", "water", "nutrient", "fuel", "air", "waste"] {
                                            ui.selectable_value(&mut state.homes.home_conn_kind, k.to_string(), utility_word(k)).hint("construction.page.rooms_conn_kind_option_hint");
                                        }
                                    }).response.hint("construction.page.rooms_conn_kind_hint");
                                    if ui.button(t("construction.page.rooms_connect")).hint("construction.page.rooms_connect_hint").clicked() {
                                        add_conn = Some((state.homes.home_conn_from.clone(), state.homes.home_conn_to.clone(), state.homes.home_conn_kind.clone()));
                                    }
                                });
                            }
                        }
                        // Apply mutations after the display borrows are dropped.
                        if let Some(home) = state.homes.home_machines.as_mut() {
                            if let Some(i) = remove_idx {
                                if i < home.instances.len() {
                                    // Capture the id first, then remove via the helper so any
                                    // connections touching this machine are pruned too (v0.522);
                                    // a bare instances.remove would leave them dangling.
                                    let id = home.instances[i].id.clone();
                                    home.remove_instance(&id);
                                    machines_changed = true;
                                }
                            }
                            if let Some(mtype) = add_machine {
                                if home.catalog.contains_key(&mtype) {
                                    let id = home.unique_instance_id(&mtype);
                                    home.instances.push(humanity_ship::machines::MachineInstance {
                                        id,
                                        machine: mtype,
                                        room: room_id.clone(),
                                        offset: (0.0, 0.0, 0.0),
                                        rotation: 0.0,
                                        // Legacy room-editor path (no ship): the default zone.
                                        zone: humanity_ship::machines::default_machine_zone(),
                                        screen_source: None,
                                        screen_size_m: None,
                                    });
                                    machines_changed = true;
                                }
                            }
                            // Connection edits (v0.523). remove by index first (indices come from
                            // the just-collected list, valid this frame); add validates endpoints.
                            if let Some(ci) = remove_conn_idx {
                                machines_changed |= home.remove_connection(ci);
                            }
                            if let Some((from, to, kind)) = add_conn {
                                machines_changed |= home.add_connection(&from, &to, &kind);
                            }
                        }
                        // A machine edit happened -> the engine refreshes the live 3D view. (v0.525)
                        if machines_changed {
                            state.build.construction_machines_dirty = true;
                        }
                    }
                    ui.add_space(theme.spacing_xs);
                    if ui.button(RichText::new(t("construction.page.rooms_delete")).color(theme.danger())).hint("construction.page.rooms_delete_hint").clicked() {
                        state.build.construction_remove = Some(ri);
                    }
                } else {
                    ui.label(
                        RichText::new(t("construction.page.rooms_select_prompt"))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                }
            });

            // ── Buildability (Stage 3, v0.524): the whole-home real-world-validity check --
            //    power balances, the battery carries the night, wiring is intact. Shown always
            //    (not per-room); the same report an AI can call before committing a design. ──
            if let Some(home) = &state.homes.home_machines {
                // Who powers ship life support (Settings > Gameplay), so the
                // meters charge the air handlers and the scrubber to the home or
                // to the station (2026-09-27).
                // And what each machine really drew over its last game day (2026-10-22).
                let basis = humanity_ship::machines::MeterBasis {
                    life_support_on_grid: humanity_systems::life_support::Mode::from_level(state.prefs.settings.level("life_support")).unwrap_or_default().on_grid(),
                    recorded: Some(&state.build.machine_day_energy),
                };
                draw_buildability(ui, theme, home, basis, legend_mode(state));
            }

            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(RichText::new(t("construction.page.rooms_save_layout")).strong()).hint("construction.page.rooms_save_layout_hint").clicked() {
                    state.build.construction_save = true;
                }
                if state.homes.home_machines.is_some()
                    && ui.button(RichText::new(t("construction.page.rooms_save_machines")).strong()).hint("construction.page.rooms_save_machines_hint").clicked()
                {
                    state.homes.home_machines_save = true;
                }
                if ui.button(t("common.close")).hint("construction.page.rooms_close_hint").clicked() {
                    state.build.construction_active = false;
                    // Drop any held placement item so reopening doesn't drop a machine on the first
                    // click (the ghost slot itself is harmless + reused on reopen). (v0.531)
                    state.build.construction_place_type = None;
                    state.build.construction_structure_type = None; // safety, though structures need a HomeStructure
                }
            });
            // Where a save goes is the play mode's (engine/own_home.rs): only the Dev mode writes
            // the data files; this fallback layout has no home design of the player's to keep.
            let where_to = if state.prefs.settings.play_mode.allows(crate::config::Capability::DefaultHomeAuthoring) {
                t("construction.page.rooms_where_dev")
            } else {
                t("construction.page.rooms_where_not_kept")
            };
            ui.label(RichText::new(where_to).size(theme.font_size_small).color(theme.text_muted()));
        }));

    // Apply a deferred delete after both panels (the index stays valid through the closures).
    if let Some(ri) = state.build.construction_remove.take() {
        if ri < state.build.construction_rooms.len() {
            // Drop this room's machines too, so they do not become orphaned -- invisible
            // in-world AND un-removable through the GUI (you could no longer select the
            // deleted room to reach them). Capture the id BEFORE removing the room; persist
            // the cleanup so home.ron stays consistent with the layout. (v0.522)
            let dead_room = state.build.construction_rooms[ri].id.clone();
            if let Some(home) = state.homes.home_machines.as_mut() {
                if home.remove_room(&dead_room) {
                    state.homes.home_machines_save = true;
                }
            }
            state.build.construction_rooms.remove(ri);
            state.build.construction_dirty = true;
        }
        state.build.construction_selected_room = None;
    }

    // (v0.529: placement moved to the viewport. The palette now sets construction_place_type, the
    // engine renders it as a ghost on the cursor + drops it where you click the floor.)

    // ── CENTER: top-down plan overlay (optional; default OFF so the orbit cam is primary) ──
    if state.build.construction_plan_view {
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::from_black_alpha(150)))
            .show(root, |ui| {
                draw_floorplan_canvas(ui, theme, state);
            }));
    }
}

/// The home-structure editor (v0.534): a FIXED outer box + freely-drawn INTERIOR WALLS. The LEFT
/// panel lists the walls + the "Add wall" tool (click corner nodes on the floor, chaining segment
/// to segment); the RIGHT panel edits the selected wall's corners, height, and openings (doors /
/// windows, each with a data-driven animation STYLE). The footer palette still places machines.
/// Edits set `construction_structure_dirty` so the engine rebuilds the mesh live; Save persists
/// the home design (data/homes/<kind>.ron) and, in the Dev mode offline, the ship file
/// (data/blueprints/ship_structure.ron): the same files the AI edits -- one model, edited the same
/// way by both; the v0.754 multi-zone ship, with a zone selector choosing which zone the tools
/// operate on.
/// Outside the Dev mode, and in a shared world even in it (`config::ship_editing_for`), the ship's
/// own machines (the Commons stalls, its garden) are read-only, because only an offline Dev save
/// writes data/machines/ship.ron: an edit made otherwise would be dropped on the next load without
/// a word (increment 1a, the critic's review). Set the lock every frame the editor draws, and let
/// go of any selection that just became read-only (the mode or the world can change mid-edit).
pub(crate) fn sync_ship_machine_lock(state: &mut GuiState) {
    let ship_scope = crate::config::ship_editing_for(state);
    let Some(h) = state.homes.home_machines.as_mut() else { return };
    h.ship_part.locked = !ship_scope;
    if ship_scope {
        return;
    }
    let locked = h.locked_ids();
    if state.build.construction_machine_selected.as_ref().is_some_and(|id| locked.contains(id)) {
        state.build.construction_machine_selected = None;
    }
    if state
        .build.construction_connection_selected
        .as_ref()
        .is_some_and(|(a, b)| locked.contains(a) || locked.contains(b))
    {
        state.build.construction_connection_selected = None;
    }
    state
        .build.construction_multi
        .retain(|k| !k.strip_prefix("Machine:").is_some_and(|id| locked.contains(id)));
}

fn draw_wall_editor(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    sync_ship_machine_lock(state);
    // Footer: the machine palette (places into the box's single "home" room for now).
    draw_palette(ctx, theme, state);

    // ── LEFT: the fixed box, the interior-wall list, and the wall-drawing tool ──
    ctx.root_ui(|root| egui::Panel::left("home_structure_walls")
        .resizable(true)
        .default_size(238.0)
        .show(root, |ui| {
            // Pin Save/Close at the BOTTOM so they never get pushed off-screen no matter how many
            // walls/machines/connections the home has (operator, v0.569). Declared before the scroll
            // so egui reserves its space; the scrollable content fills what remains above it.
            egui::Panel::bottom("hs_left_actions")
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    ui.add_space(theme.spacing_xs);
                    ui.separator();
                    ui.add_space(theme.spacing_xs);
                    if ui.button(RichText::new(t("construction.page.walls_save_home")).color(theme.text_primary())).hint("construction.page.walls_save_home_hint").clicked() {
                        state.build.construction_save = true;
                        // "Save home" means the WHOLE home (v0.735, operator field
                        // report: a placed vehicle assembler silently vanished).
                        // The structure and the machine layout persist to two
                        // files; this button used to write only the structure —
                        // machine placements were dropped on exit.
                        if state.homes.home_machines.is_some() {
                            state.homes.home_machines_save = true;
                        }
                    }
                    if !state.build.construction_save_note.is_empty() {
                        ui.label(
                            RichText::new(&state.build.construction_save_note)
                                .size(theme.font_size_small)
                                .color(theme.success()),
                        );
                    }
                    if ui.button(RichText::new(t("common.close")).color(theme.text_muted())).hint("construction.page.walls_close_hint").clicked() {
                        state.build.construction_wall_mode = false;
                        state.build.construction_wall_start = None;
                        state.build.construction_place_type = None;
                        state.build.construction_structure_type = None;
                        state.build.construction_structure_selected = None;
                        state.build.construction_active = false;
                    }
                    ui.add_space(theme.spacing_xs);
                });

            egui::ScrollArea::vertical().id_salt("hs_left_scroll").show(ui, |ui| {
                ui.add_space(theme.spacing_md);
                ui.label(RichText::new(t("construction.page.walls_title")).size(theme.font_size_body).strong().color(theme.text_primary()));
                // SHIP ZONE selector (v0.754, ship-superstructure increment A): which zone the
                // editor is editing. Every tool below (walls, openings, lights, machines, spawn)
                // operates on the selected zone; the whole ship stays visible in the viewport.
                draw_ship_zone_selector(ui, theme, state);
                // CORRIDORS (increment B): ship-level rows connecting two zones (each row owns
                // its door mouths) -- they belong to no single zone, so they live here beside
                // the zone selector.
                draw_corridor_section(ui, theme, state);
                // PLOTS and DISTRICTS (increment 1a): ship-file records with no zone of their
                // own, so they live here too. Dev mode only, like the corridors.
                draw_plots_and_districts(ui, theme, state);
                if let Some(hs) = zone_body(&state.build.ship_structure, state.build.construction_zone) {
                    ui.label(RichText::new(tf("construction.page.walls_fixed_box", &[
                        ("w", &format!("{:.0}", hs.width)),
                        ("d", &format!("{:.0}", hs.depth)),
                        ("h", &format!("{:.0}", hs.height)),
                    ]))
                        .size(theme.font_size_small).color(theme.text_muted()));
                }
                // STOREYS (ship homes increment 7): which storey of the zone the tools work on, and
                // the floor-slab tools that make storeys (pages/construction/storeys.rs).
                storeys::draw_storey_section(ui, theme, state);
                ui.add_space(theme.spacing_sm);

                // Wall drawing + all structural pieces moved to the footer "Structure" palette
                // (v0.583, operator: a dedicated section to the left of Defense). This panel keeps the
                // live status hint so the active tool's flow is always visible. (The floor-slab
                // tool, a shape of the drawing tool, shows its own hint in the storey section.)
                if state.build.construction_storeys.draw.is_some() {
                    // Its hint is above, under the storey selector.
                } else if state.build.construction_wall_mode {
                    // A guard (the palette's Guard, increment 7) is drawn the way a wall is.
                    // Whole sentences per case (not a word slotted into one), so a translation reads right.
                    let guard = state.build.construction_wall_guard;
                    let hint = match (guard, state.build.construction_wall_start.is_some()) {
                        (false, true) => t("construction.page.walls_drawing_wall_next"),
                        (false, false) => t("construction.page.walls_drawing_wall_first"),
                        (true, true) => t("construction.page.walls_drawing_guard_next"),
                        (true, false) => t("construction.page.walls_drawing_guard_first"),
                    };
                    ui.label(RichText::new(hint).size(theme.font_size_small).color(theme.accent()));
                } else if state.build.construction_structure_type.is_some() {
                    ui.label(RichText::new(t("construction.page.walls_placing_structure"))
                        .size(theme.font_size_small).color(theme.accent()));
                    // Place-at-height (v0.588): drop the piece this far above the floor -- set it to a
                    // staircase's top so a deck lands as an upper-level landing.
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("construction.page.walls_place_height")).size(theme.font_size_small).color(theme.text_muted()));
                        ui.add(egui::DragValue::new(&mut state.build.construction_structure_place_y).speed(0.1).range(0.0..=200.0).suffix(" m")).hint("construction.page.walls_place_height_hint");
                        if crate::gui::widgets::touch::small_button(ui, t("construction.page.walls_floor")).hint("construction.page.walls_floor_hint").clicked() {
                            state.build.construction_structure_place_y = 0.0;
                        }
                    });
                } else {
                    ui.label(RichText::new(t("construction.page.walls_build_prompt"))
                        .size(theme.font_size_small).color(theme.text_muted()));
                }
                // Object SEARCH at the very top of the panel (v0.603, operator: "move the search to the
                // top of the left panel above options"). Filters the Objects browser below.
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("common.search")).size(theme.font_size_small).color(theme.text_muted()));
                    ui.add(egui::TextEdit::singleline(&mut state.build.construction_object_filter).hint_text(t("construction.page.walls_search_placeholder")).desired_width(150.0))
                        .hint("construction.page.walls_search_hint");
                    if crate::gui::widgets::touch::small_button(ui, t("construction.page.walls_clear")).hint("construction.page.walls_clear_hint").clicked() {
                        state.build.construction_object_filter.clear();
                    }
                });
                ui.add_space(theme.spacing_xs);
                // Options / Dev (v0.595): a dedicated, collapsible home for every build-mode toggle so
                // they stop cluttering the panel top (operator: "a section dedicated to the toggles").
                egui::CollapsingHeader::new(RichText::new(t("construction.page.options_title")).strong().color(theme.text_primary()))
                    .id_salt("hs_options_sec")
                    .default_open(false)
                    .show(ui, |ui| {
                        // Grid snap: endpoint + edge snapping are always on (airtight seals); this is the 0.25 m grid.
                        ui.checkbox(&mut state.build.construction_grid_snap, RichText::new(t("construction.page.options_grid_snap")).size(theme.font_size_small).color(theme.text_primary()))
                            .hint("construction.page.options_grid_snap_hint");
                        // Dimension overlay (v0.595): the floating measurement text -- toggle off to de-clutter.
                        ui.checkbox(&mut state.build.construction_dimension_overlay, RichText::new(t("construction.page.options_dimensions")).size(theme.font_size_small).color(theme.text_primary()))
                            .hint("construction.page.options_dimensions_hint");
                        // Dev overlay: keep the dimension overlay + door interaction rings visible in normal play too.
                        ui.checkbox(&mut state.build.construction_dev_overlay, RichText::new(t("construction.page.options_dev_overlay")).size(theme.font_size_small).color(theme.text_primary()))
                            .hint("construction.page.options_dev_overlay_hint");
                        // Helper gizmos: quiet the bounds/range overlays on machines/structures/roads/conduits + the wall wireframe.
                        ui.checkbox(&mut state.build.construction_show_helpers, RichText::new(t("construction.page.options_helpers")).size(theme.font_size_small).color(theme.text_primary()))
                            .hint("construction.page.options_helpers_hint");
                        // GI master switch: off = only LOCAL placed lights illuminate. Rebuilds room_lights.
                        if ui.checkbox(&mut state.world_dev.gi_enabled, RichText::new(t("construction.page.options_sun")).size(theme.font_size_small).color(theme.text_primary())).hint("construction.page.options_sun_hint").changed() {
                            state.build.construction_structure_dirty = true;
                        }
                        // Sun-position override (operator: the real astronomical sun tracks Earth's
                        // slow orbital drift only -- the ship itself has no rotation to speed up, so a
                        // bad real-world sun angle has no way to be fixed while editing). Lets the
                        // editor pick any hour-of-day lighting angle instead, independent of real time.
                        ui.checkbox(&mut state.build.construction_sun_override, RichText::new(t("construction.page.options_sun_override")).size(theme.font_size_small).color(theme.text_primary()))
                            .hint("construction.page.options_sun_override_hint");
                        if state.build.construction_sun_override {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(t("construction.page.options_hour")).size(theme.font_size_small).color(theme.text_muted()));
                                crate::gui::widgets::slider(ui, theme, egui::Slider::new(&mut state.build.construction_sun_override_hour, 0.0..=24.0).suffix("h"))
                                    .hint("construction.page.options_hour_hint");
                                if crate::gui::widgets::touch::small_button(ui, t("construction.page.options_noon")).hint("construction.page.options_noon_hint").clicked() {
                                    state.build.construction_sun_override_hour = 12.0;
                                }
                            });
                        }
                        // Undo depth (Blender-style): how many editor actions Ctrl+Z can step back.
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t("construction.page.options_undo")).size(theme.font_size_small).color(theme.text_muted()));
                            ui.add(egui::DragValue::new(&mut state.build.construction_undo_depth).speed(1.0).range(1..=4096))
                                .hint("construction.page.options_undo_hint");
                        });
                    });
                ui.add_space(theme.spacing_sm);

                // Unified object browser (v0.596): the one consistent single-line-per-object list.
                // Click a row -> edit on the right; the per-category sections below fold away (their
                // ADD controls + graph/connection editors stay) and are removed once this is confirmed.
                draw_object_browser(ui, theme, state);
                ui.add_space(theme.spacing_sm);

                // Walls + Structures lists REMOVED (v0.597): they're in the unified Objects browser
                // above now (one consistent row each; click -> edit on the right). Walls are drawn from
                // the Structure palette; structural pieces are placed from it too.

                // Machines + utility-line CONNECTIONS (v0.536): the machine list moved to the browser;
                // this keeps the utility-line connection editor (wire machine A -> B by kind).
                draw_machines_and_connections(ui, theme, state);

                // Lights: the list moved to the browser; this keeps the "Add light..." picker. (v0.597)
                draw_lights_editor(ui, theme, state);

                // Conduit node graph (v0.581): place junction nodes + branch edges; pipes auto-route.
                draw_conduit_nodes(ui, theme, state);

                // Road graph (v0.586): nodes + edges; each edge a ribbon of a fixed road-class stack.
                draw_roads_editor(ui, theme, state);

                // Zones (v0.631, superstructure M1): labelled macro VOLUMES the structure is carved into.
                draw_zones_editor(ui, theme, state);

                // Rail graph (v0.635, superstructure M2): a multi-stop rail line as nodes + edges.
                draw_rail_editor(ui, theme, state);

                // Console (v0.578): a text-command ACT surface for an AI + a human -- the same struct
                // edits the gizmos make, driven by typed verbs. `help` lists them.
                egui::CollapsingHeader::new(RichText::new(t("construction.page.console_panel_title")).strong().color(theme.text_primary()))
                    .id_salt("hs_console")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label(RichText::new(t("construction.page.console_panel_note"))
                            .size(theme.font_size_small).color(theme.text_muted()));
                        let resp = ui.add(egui::TextEdit::singleline(&mut state.build.construction_console_input)
                            .hint_text(t("construction.page.console_panel_placeholder"))
                            .desired_width(f32::INFINITY))
                            .hint("construction.page.console_panel_input_hint");
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.button(t("construction.page.console_panel_run")).hint("construction.page.console_panel_run_hint").clicked() || enter {
                            let line = state.build.construction_console_input.clone();
                            state.build.construction_console_output = exec_construction_command(state, &line);
                            state.build.construction_console_input.clear();
                        }
                        if !state.build.construction_console_output.is_empty() {
                            ui.label(RichText::new(&state.build.construction_console_output)
                                .size(theme.font_size_small).color(theme.text_secondary()));
                        }
                    });
            });
        }));

    // ── RIGHT: the selected wall's corners + openings (doors/windows with animation styles) ──
    ctx.root_ui(|root| egui::Panel::right("home_structure_wall_details")
        .resizable(true)
        .default_size(252.0)
        .show(root, |ui| {
            ui.add_space(theme.spacing_md);
            // HELD building / structure to place takes the panel (v0.602): show its details +
            // connection points BEFORE you drop it (operator: "click a building to build... bring up
            // details + pertinent connection points -- water, electricity, internet, conveyor").
            if state.build.construction_place_type.is_some() {
                draw_building_info(ui, theme, state);
                return;
            }
            if state.build.construction_structure_type.is_some() {
                draw_held_structure_info(ui, theme, state);
                return;
            }
            // A selected FLOOR SLAB takes the panel (increment 7): every pick of something else lets
            // go of it, except a wall chosen by its door or window handle, which wins.
            if state.build.construction_storeys.slab_selected.is_some() && state.build.construction_wall_selected.is_none() {
                storeys::draw_slab_detail(ui, theme, state);
                return;
            }
            // A selected ROAD / CONDUIT node takes the panel (v0.597): clicked its list row / gizmo.
            // Gate on NO other object being selected so a viewport pick of a wall/light/etc. (which
            // doesn't clear the browser's node selection) is never SHADOWED by a stale node detail --
            // node selections are only ever set by the browser, which clears the others first. (v0.597)
            let other_selected = state.build.construction_structure_selected.is_some()
                || state.build.construction_light_selected.is_some()
                || state.build.construction_machine_selected.is_some()
                || state.build.construction_wall_selected.is_some();
            if !other_selected && state.build.construction_road_node_selected.is_some() {
                draw_road_node_detail(ui, theme, state);
                return;
            }
            if !other_selected && state.build.construction_conduit_node_selected.is_some() {
                draw_conduit_node_detail(ui, theme, state);
                return;
            }
            // A selected PIPE/WIRE takes the panel (v0.626): clicked the connection in the 3D view.
            // try_pick_connection clears every other selection when it fires, so this is unambiguous.
            if !other_selected && state.build.construction_connection_selected.is_some() {
                draw_connection_detail(ui, theme, state);
                return;
            }
            // A selected ZONE takes the panel (v0.634): clicked its box in the 3D view.
            if !other_selected && state.build.construction_zone_selected.is_some() {
                draw_zone_detail(ui, theme, state);
                return;
            }
            // A selected STRUCTURE takes the panel (v0.583): clicked its gizmo or list row.
            if state.build.construction_structure_selected.is_some() {
                draw_structure_detail(ui, theme, state);
                return;
            }
            // A selected LIGHT takes the panel (v0.576): clicked its diamond gizmo in the viewport.
            if state.build.construction_light_selected.is_some() {
                draw_light_detail(ui, theme, state);
                return;
            }
            // A selected machine takes the panel (v0.553): clicked in the viewport or the list.
            if state.build.construction_machine_selected.is_some() {
                draw_machine_detail(ui, theme, state);
                return;
            }
            let sel = match state.build.construction_wall_selected {
                Some(s) => s,
                None => {
                    ui.label(RichText::new(t("construction.page.wall_detail_select_prompt"))
                        .size(theme.font_size_small).color(theme.text_muted()));
                    return;
                }
            };
            let n = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or(0, |h| h.walls.len());
            if sel >= n {
                state.build.construction_wall_selected = None;
                return;
            }
            ui.label(RichText::new(tf("construction.page.wall_detail_title", &[("n", &(sel + 1))])).strong().size(theme.font_size_body).color(theme.text_primary()));
            ui.add_space(theme.spacing_xs);

            let mut changed = false;
            let mut wall_len = 0.0f32;
            if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                let w = hs.width;
                let d = hs.depth;
                let hmax = hs.height;
                let wall = &mut hs.walls[sel];
                ui.horizontal(|ui| {
                    ui.label(RichText::new("A").color(theme.text_muted()));
                    ui.label("x");
                    changed |= ui.add(egui::DragValue::new(&mut wall.a.0).speed(0.1).range(0.0..=w)).hint("construction.page.wall_detail_a_x_hint").changed();
                    ui.label("z");
                    changed |= ui.add(egui::DragValue::new(&mut wall.a.1).speed(0.1).range(0.0..=d)).hint("construction.page.wall_detail_a_z_hint").changed();
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("B").color(theme.text_muted()));
                    ui.label("x");
                    changed |= ui.add(egui::DragValue::new(&mut wall.b.0).speed(0.1).range(0.0..=w)).hint("construction.page.wall_detail_b_x_hint").changed();
                    ui.label("z");
                    changed |= ui.add(egui::DragValue::new(&mut wall.b.1).speed(0.1).range(0.0..=d)).hint("construction.page.wall_detail_b_z_hint").changed();
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.page.wall_detail_height")).color(theme.text_muted()));
                    changed |= ui.add(egui::DragValue::new(&mut wall.height).speed(0.1).range(0.1..=hmax)).hint("construction.page.wall_detail_height_hint").changed();
                    // Where it stands (ship homes increment 7): the floor of its storey, 0 on the
                    // ground, 3.0 on a floor 3 m up. A new wall takes the storey being edited's.
                    ui.label(RichText::new(t("construction.page.wall_detail_base")).color(theme.text_muted()));
                    changed |= ui.add(egui::DragValue::new(&mut wall.base).speed(0.1).range(0.0..=(hmax - 0.1).max(0.0)).suffix(" m")).hint("construction.page.wall_detail_base_hint").changed();
                });
                // Material picker (v0.552): pick a real material; the wall re-colors to match and the
                // panel shows its real properties so the builder learns while building.
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.page.wall_detail_material")).color(theme.text_muted()));
                    let mats = humanity_ship::home_structure::wall_materials();
                    let cur_name = mats
                        .iter()
                        .find(|m| m.id == wall.material)
                        .map(|m| m.name.as_str())
                        .unwrap_or(t("construction.page.wall_detail_default_material"));
                    egui::ComboBox::from_id_salt("wall_material")
                        .selected_text(cur_name)
                        .show_ui(ui, |ui| {
                            for m in mats {
                                changed |= ui
                                    .selectable_value(&mut wall.material, m.id, format!("{} ({})", m.name, m.category))
                                    .hint("construction.page.wall_detail_material_option_hint")
                                    .changed();
                            }
                        })
                        .response
                        .hint("construction.page.wall_detail_material_hint");
                });
                if let Some(m) = humanity_ship::home_structure::wall_material(wall.material) {
                    // Its real properties, with density and tensile strength linked to their glossary cards.
                    let props = humanity_core::i18n::fill(t_marked("construction.page.wall_detail_props"), &[
                        ("density", &format!("{:.0}", m.density_kg_m3)),
                        ("tensile", &format!("{:.0}", m.tensile_mpa)),
                    ]);
                    crate::gui::widgets::glossary_words(ui, theme, &props, theme.font_size_small, theme.text_muted());
                    let cost = format!("{:.2}", m.cost_per_kg);
                    let cost_line = if m.renewable {
                        tf("construction.page.wall_detail_cost_renewable", &[("cost", &cost)])
                    } else {
                        tf("construction.page.wall_detail_cost_non_renewable", &[("cost", &cost)])
                    };
                    ui.label(RichText::new(cost_line)
                        .size(theme.font_size_small).color(theme.text_muted()));
                    ui.label(RichText::new(m.note.clone()).size(theme.font_size_small).color(theme.text_muted()));
                }
                // Thickness (v0.556): per-wall, down to a 1 mm paper screen. Drives the mesh + the
                // collider. "auto" reverts to the material's default. Shows cm for readability.
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.page.wall_detail_thickness")).color(theme.text_muted()));
                    let mut thick = wall.resolved_thickness();
                    if ui.add(egui::DragValue::new(&mut thick).speed(0.005).range(0.001..=2.0).suffix(" m").fixed_decimals(3)).hint("construction.page.wall_detail_thickness_hint").changed() {
                        wall.thickness = Some(thick.max(0.001));
                        changed = true;
                    }
                    ui.label(RichText::new(format!("({:.0} cm)", thick * 100.0)).size(theme.font_size_small).color(theme.text_muted())); // i18n-exempt: a number and the SI unit symbol cm
                    if wall.thickness.is_some() && crate::gui::widgets::touch::small_button(ui, t("construction.page.wall_detail_auto")).hint("construction.page.wall_detail_auto_hint").clicked() {
                        wall.thickness = None;
                        changed = true;
                    }
                });
                let dx = wall.b.0 - wall.a.0;
                let dz = wall.b.1 - wall.a.1;
                wall_len = (dx * dx + dz * dz).sqrt();
                ui.label(RichText::new(tf("construction.page.wall_detail_length", &[("m", &format!("{wall_len:.1}"))])).size(theme.font_size_small).color(theme.text_muted()));

                // Surface layers (v0.585): coat the wall top-to-bottom (rhino-lining, cladding, ...).
                // Layer 1 is the EXPOSED face -- it drives the rendered colour. Add/remove/reorder.
                ui.add_space(theme.spacing_sm);
                ui.label(RichText::new(tf("construction.page.wall_detail_layers", &[("n", &wall.layers.len())])).strong().color(theme.text_secondary()));
                ui.label(RichText::new(tf("construction.page.wall_detail_layers_total", &[
                        ("cm", &format!("{:.0}", wall.total_thickness() * 100.0)),
                        ("name", &humanity_ship::home_structure::wall_material(wall.exposed_material()).map(|m| m.name.clone()).unwrap_or_default()),
                    ]))
                    .size(theme.font_size_small).color(theme.text_muted()));
                let mut rm_layer: Option<usize> = None;
                let mut mv_layer: Option<(usize, usize)> = None;
                let nlayers = wall.layers.len();
                for li in 0..nlayers {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{}.", li + 1)).size(theme.font_size_small).color(theme.text_muted()));
                        let mname = humanity_ship::home_structure::wall_material(wall.layers[li].material)
                            .map(|m| m.name.clone())
                            .unwrap_or_else(|| format!("#{}", wall.layers[li].material));
                        ui.label(RichText::new(mname).size(theme.font_size_small).color(theme.text_primary()));
                        changed |= ui.add(egui::DragValue::new(&mut wall.layers[li].thickness_m)
                            .speed(0.002).range(0.001..=1.0).suffix(" m").fixed_decimals(3)).hint("construction.page.wall_detail_layer_thickness_hint").changed();
                        if li > 0 && crate::gui::widgets::touch::small_button(ui, t("construction.page.wall_detail_up")).hint("construction.page.wall_detail_layer_up_hint").clicked() { mv_layer = Some((li, li - 1)); }
                        if li + 1 < nlayers && crate::gui::widgets::touch::small_button(ui, t("construction.page.wall_detail_down")).hint("construction.page.wall_detail_layer_down_hint").clicked() { mv_layer = Some((li, li + 1)); }
                        if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.wall_detail_layer_remove_hint").clicked() { rm_layer = Some(li); }
                    });
                }
                if let Some(i) = rm_layer { wall.layers.remove(i); changed = true; }
                if let Some((i, j)) = mv_layer { wall.layers.swap(i, j); changed = true; }
                egui::ComboBox::from_id_salt("wall_add_layer")
                    .selected_text(t("construction.page.wall_detail_add_layer"))
                    .show_ui(ui, |ui| {
                        for m in humanity_ship::home_structure::wall_materials() {
                            if ui.selectable_label(false, format!("{} ({})", m.name, m.category)).hint("construction.page.wall_detail_add_layer_option_hint").clicked() {
                                // New coat goes on TOP (index 0) -> it becomes the exposed face.
                                wall.layers.insert(0, humanity_ship::home_structure::SurfaceLayer {
                                    material: m.id,
                                    thickness_m: 0.01,
                                });
                                changed = true;
                            }
                        }
                    })
                    .response
                    .hint("construction.page.wall_detail_add_layer_hint");
            }
            // The wall's own finish, per side (room finishes rung 1).
            changed |= finishes::wall_finish_controls(ui, theme, state, sel);

            ui.add_space(theme.spacing_md);
            ui.label(RichText::new(t("construction.page.openings")).strong().color(theme.text_primary()));
            ui.horizontal(|ui| {
                if ui.button(t("construction.page.wall_detail_add_door")).hint("construction.page.wall_detail_add_door_hint").clicked() {
                    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        hs.walls[sel].openings.push(Opening {
                            kind: OpeningKind::Door,
                            at: (wall_len * 0.5 - 0.5).max(0.0),
                            width: 1.0,
                            sill: 0.0,
                            height: 2.1,
                            style: "swing".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new()
                        });
                    }
                    changed = true;
                }
                if ui.button(t("construction.page.wall_detail_add_window")).hint("construction.page.wall_detail_add_window_hint").clicked() {
                    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        hs.walls[sel].openings.push(Opening {
                            kind: OpeningKind::Window,
                            at: (wall_len * 0.5 - 0.75).max(0.0),
                            width: 1.5,
                            sill: 1.0,
                            height: 1.2,
                            style: "fixed".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new()
                        });
                    }
                    changed = true;
                }
            });

            let n_op = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or(0, |h| h.walls[sel].openings.len());
            let mut remove_op: Option<usize> = None;
            for oi in 0..n_op {
                ui.add_space(theme.spacing_xs);
                ui.group(|ui| {
                    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        let op = &mut hs.walls[sel].openings[oi];
                        let kind_label = match op.kind {
                            OpeningKind::Door => t("construction.page.kind_door"),
                            OpeningKind::Window => t("construction.page.kind_window"),
                        };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(kind_label).strong().color(theme.accent()));
                            if crate::gui::widgets::touch::small_button(ui, t("construction.page.remove")).hint("construction.page.wall_detail_opening_remove_hint").clicked() {
                                remove_op = Some(oi);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(t("construction.page.wall_detail_at"));
                            changed |= ui.add(egui::DragValue::new(&mut op.at).speed(0.1).range(0.0..=wall_len)).hint("construction.page.wall_detail_at_hint").changed();
                            ui.label(t("construction.page.wall_detail_width"));
                            changed |= ui.add(egui::DragValue::new(&mut op.width).speed(0.1).range(0.1..=wall_len)).hint("construction.page.wall_detail_width_hint").changed();
                        });
                        ui.horizontal(|ui| {
                            ui.label(t("construction.page.wall_detail_sill"));
                            changed |= ui.add(egui::DragValue::new(&mut op.sill).speed(0.1).range(0.0..=3.0)).hint("construction.page.wall_detail_sill_hint").changed();
                            ui.label(t("construction.page.wall_detail_opening_height"));
                            changed |= ui.add(egui::DragValue::new(&mut op.height).speed(0.1).range(0.1..=3.0)).hint("construction.page.wall_detail_opening_height_hint").changed();
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t("construction.page.wall_detail_style")).color(theme.text_muted()));
                            egui::ComboBox::from_id_salt(("op_style", sel, oi))
                                .selected_text(op.style.clone())
                                .show_ui(ui, |ui| {
                                    for s in opening_styles() {
                                        if ui.selectable_label(op.style == *s, s).hint("construction.page.wall_detail_style_option_hint").clicked() {
                                            op.style = s.clone();
                                            changed = true;
                                        }
                                    }
                                })
                                .response
                                .hint("construction.page.wall_detail_style_hint");
                        });
                        // Door OPEN MODE (v0.564, operator's model): AUTO-open within a radius, or
                        // MANUAL (stays shut; locked/unlocked). Windows are fixed panes -- no mode.
                        if op.kind == OpeningKind::Door {
                            changed |= ui
                                .checkbox(&mut op.auto_open, RichText::new(t("construction.page.wall_detail_auto_open")).size(theme.font_size_small).color(theme.text_muted()))
                                .hint("construction.page.wall_detail_auto_open_hint")
                                .changed();
                            if op.auto_open {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(t("construction.page.wall_detail_open_dist")).color(theme.text_muted()));
                                    changed |= ui.add(egui::DragValue::new(&mut op.open_dist).speed(0.1).range(0.5..=12.0).suffix(" m")).hint("construction.page.wall_detail_open_dist_hint").changed();
                                });
                            } else {
                                changed |= ui
                                    .checkbox(&mut op.locked, RichText::new(t("construction.page.wall_detail_locked")).size(theme.font_size_small).color(theme.text_muted()))
                                    .hint("construction.page.wall_detail_locked_hint")
                                    .changed();
                                // A manual door needs a way to open it (v0.567): a wall-mounted control
                                // panel beside the door the player walks up to and presses E.
                                changed |= ui
                                    .checkbox(&mut op.control_panel, RichText::new(t("construction.page.wall_detail_panel")).size(theme.font_size_small).color(theme.text_muted()))
                                    .hint("construction.page.wall_detail_panel_hint")
                                    .changed();
                            }
                            // LOCKS (v0.570): a list of locks on this door; it is passable only when
                            // every lock is Unlocked/Broken. A locked door with a control panel is
                            // unlocked at the panel (E). Each lock is a type from lock_types.ron, so an
                            // AI or human sees every available kind in the Add picker.
                            ui.add_space(theme.spacing_xs);
                            ui.label(RichText::new(tf("construction.page.wall_detail_locks", &[("n", &op.locks.len())])).size(theme.font_size_small).color(theme.text_muted()));
                            let mut remove_lock: Option<usize> = None;
                            for li in 0..op.locks.len() {
                                ui.horizontal(|ui| {
                                    let name = humanity_ship::lock_types::lock_type(&op.locks[li].type_id)
                                        .map(|t| t.name.clone())
                                        .unwrap_or_else(|| op.locks[li].type_id.clone());
                                    ui.label(RichText::new(name).size(theme.font_size_small).color(theme.text_primary()));
                                    egui::ComboBox::from_id_salt(("lock_state", sel, oi, li))
                                        .width(80.0)
                                        .selected_text(lock_state_word(op.locks[li].state))
                                        .show_ui(ui, |ui| {
                                            for s in [
                                                humanity_ship::lock_types::LockState::Locked,
                                                humanity_ship::lock_types::LockState::Unlocked,
                                                humanity_ship::lock_types::LockState::Broken,
                                            ] {
                                                if ui.selectable_value(&mut op.locks[li].state, s, lock_state_word(s)).hint("construction.page.wall_detail_lock_state_option_hint").clicked() {
                                                    changed = true;
                                                }
                                            }
                                        })
                                        .response
                                        .hint("construction.page.wall_detail_lock_state_hint");
                                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.wall_detail_lock_remove_hint").clicked() {
                                        remove_lock = Some(li);
                                    }
                                });
                            }
                            if let Some(li) = remove_lock {
                                op.locks.remove(li);
                                changed = true;
                            }
                            egui::ComboBox::from_id_salt(("add_lock", sel, oi))
                                .selected_text(t("construction.page.wall_detail_add_lock"))
                                .show_ui(ui, |ui| {
                                    for lt in humanity_ship::lock_types::lock_types() {
                                        if ui.selectable_label(false, RichText::new(lt.name.clone()).size(theme.font_size_small)).hint("construction.page.wall_detail_add_lock_option_hint").clicked() {
                                            op.locks.push(humanity_ship::home_structure::LockInstance {
                                                type_id: lt.id.clone(),
                                                state: humanity_ship::lock_types::LockState::Locked,
                                                secret: None,
                                                offset: 0.0,
                                            });
                                            changed = true;
                                        }
                                    }
                                })
                                .response
                                .hint("construction.page.wall_detail_add_lock_hint");
                        }
                    }
                });
            }
            if let Some(oi) = remove_op {
                if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                    if oi < hs.walls[sel].openings.len() {
                        hs.walls[sel].openings.remove(oi);
                    }
                }
                changed = true;
            }

            if changed {
                state.build.construction_structure_dirty = true;
            }
        }));
}

/// A light type's kind, by key (was its Debug name).
fn light_kind_word(k: crate::renderer::light::LightKind) -> &'static str {
    use crate::renderer::light::LightKind;
    match k {
        LightKind::Point => t("construction.page.light_kind_point"),
        LightKind::Spot => t("construction.page.light_kind_spot"),
        LightKind::Bar => t("construction.page.light_kind_bar"),
        LightKind::Emissive => t("construction.page.light_kind_emissive"),
    }
}

/// Machines + connections for the wall editor (v0.536). Lists the machines placed in the box (place
/// them from the footer palette) and lets you WIRE two of them with a resource -- each connection
/// then routes as a conduit (potable water = rigid copper, power = a flexible cord, else a hose) with
/// procedural ceiling hangers + material-aware passthrough gaskets. Edits flag
/// construction_machines_dirty so the conduits rebuild live.
/// Right-panel detail for the selected machine (v0.553): its type, room, position, power role, live
/// stats, and the connections it participates in -- so clicking a machine in the viewport or the
/// list surfaces everything about it, the same way clicking a wall does.
/// Right-panel detail for the SELECTED placed light (v0.576): its type, on-state, position, and
/// intensity/range overrides -- editable, so clicking a light's diamond gizmo brings up its info the
/// same way clicking a wall does. Deselect / Remove at the bottom.
fn draw_light_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let li = match state.build.construction_light_selected {
        Some(i) => i,
        None => return,
    };
    let n = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or(0, |h| h.lights.len());
    if li >= n {
        state.build.construction_light_selected = None;
        return;
    }
    let mut changed = false;
    let mut remove = false;
    {
        let hs = match zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
            Some(h) => h,
            None => return,
        };
        // `ty`, not `t`: `t` is the words-by-key function this panel calls.
        let ty = crate::renderer::light::light_type(&hs.lights[li].type_id);
        let name = ty.map(|ty| ty.name.clone()).unwrap_or_else(|| hs.lights[li].type_id.clone());
        let (def_i, def_r) = ty.map(|ty| (ty.intensity, ty.range)).unwrap_or((4.0, 4.0));
        ui.label(RichText::new(tf("construction.page.light_detail_title", &[("name", &name)])).strong().size(theme.font_size_body).color(theme.text_primary()));
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(tf("construction.page.type_line", &[("id", &hs.lights[li].type_id)])).size(theme.font_size_small).color(theme.text_muted()));
        if let Some(ty) = ty {
            ui.label(RichText::new(tf("construction.page.light_detail_kind", &[("kind", &light_kind_word(ty.kind))])).size(theme.font_size_small).color(theme.text_muted()));
        }
        let light = &mut hs.lights[li];
        changed |= ui.checkbox(&mut light.on, RichText::new(t("construction.page.light_detail_on")).size(theme.font_size_small).color(theme.text_primary())).hint("construction.page.light_detail_on_hint").changed();
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.page.light_detail_pos")).size(theme.font_size_small).color(theme.text_muted()));
            changed |= ui.add(egui::DragValue::new(&mut light.pos.0).speed(0.2).prefix("x ").suffix(" m")).hint("construction.page.light_detail_x_hint").changed();
            changed |= ui.add(egui::DragValue::new(&mut light.pos.1).speed(0.2).prefix("y ").suffix(" m")).hint("construction.page.light_detail_y_hint").changed();
            changed |= ui.add(egui::DragValue::new(&mut light.pos.2).speed(0.2).prefix("z ").suffix(" m")).hint("construction.page.light_detail_z_hint").changed();
        });
        // NO upper caps (v0.782, operator: "we don't want to introduce
        // arbitrary limits"). Only physical floors remain (intensity >= 0,
        // range > 0); the shader has no clamp either -- the ACES tonemap
        // shoulder and GPU fill cost are the real, physical ceilings. The
        // falloff is intensity/(1+d^2) * (1 - d/range).
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.page.light_detail_intensity")).size(theme.font_size_small).color(theme.text_muted()));
            let mut v = light.intensity.unwrap_or(def_i);
            if ui.add(egui::DragValue::new(&mut v).speed(0.5).range(0.0..=f32::INFINITY)).hint("construction.page.light_detail_intensity_hint").changed() {
                light.intensity = Some(v);
                changed = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.page.light_detail_range")).size(theme.font_size_small).color(theme.text_muted()));
            let mut v = light.range.unwrap_or(def_r);
            if ui.add(egui::DragValue::new(&mut v).speed(0.2).range(0.1..=f32::INFINITY).suffix(" m")).hint("construction.page.light_detail_range_hint").changed() {
                light.range = Some(v);
                changed = true;
            }
        });
        // Aim (v0.639): only a Spot light has a cone to point, so this is invisible for
        // Point/Bar/Emissive -- the same yaw/pitch convention the free camera uses (see
        // Camera::forward), so "yaw 0, pitch -90" reads intuitively as "straight down."
        if ty.map(|ty| ty.kind) == Some(crate::renderer::light::LightKind::Spot) {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("construction.page.light_detail_aim")).size(theme.font_size_small).color(theme.text_muted()));
                let d = glam::Vec3::new(light.dir.0, light.dir.1, light.dir.2);
                let d = if d.length_squared() > 1e-6 { d.normalize() } else { glam::Vec3::new(0.0, -1.0, 0.0) };
                let mut pitch_deg = d.y.clamp(-1.0, 1.0).asin().to_degrees();
                let mut yaw_deg = d.x.atan2(-d.z).to_degrees();
                let mut aim_changed = false;
                let deg = format!(" {}", t("construction.page.degrees_short"));
                aim_changed |= ui.add(egui::DragValue::new(&mut yaw_deg).speed(1.0).prefix(format!("{} ", t("construction.page.light_detail_yaw"))).suffix(&deg)).hint("construction.page.light_detail_yaw_hint").changed();
                aim_changed |= ui.add(egui::DragValue::new(&mut pitch_deg).speed(1.0).range(-89.0..=89.0).prefix(format!("{} ", t("construction.page.light_detail_pitch"))).suffix(&deg)).hint("construction.page.light_detail_pitch_hint").changed();
                if aim_changed {
                    let yaw = yaw_deg.to_radians();
                    let pitch = pitch_deg.to_radians();
                    light.dir = (yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos());
                    changed = true;
                }
            });
        }

        // STRIP PATH editor (v0.781, Bar lights): the strip is authored like a
        // Blender path -- `pos` is the start, each row below is a further point
        // the tube runs through, and the corner subdivision picks rounded
        // (Catmull-Rom) vs sharp mitered corners. GUI-first point list; the
        // points are also draggable in the viewport (v0.790 handles).
        if ty.map(|ty| ty.kind) == Some(crate::renderer::light::LightKind::Bar) {
            ui.add_space(theme.spacing_xs);
            ui.label(
                RichText::new(t("construction.page.light_detail_strip"))
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            );
            // Corner subdivision (v0.792, replaces the v0.781 Smooth toggle --
            // operator: "can we add like a subdivision step? Like 1, 2, 3, up
            // to 100? 0 is sharp corners, everything after that is smooth").
            // The tube mesh AND the emitted line lights both follow the
            // subdivided curve, so what glows is what lights the room.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(t("construction.page.light_detail_subdivision"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
                changed |= ui
                    .add(egui::DragValue::new(&mut light.subdivision).speed(1).range(0..=100))
                    .hint("construction.page.light_detail_subdivision_hint")
                    .changed();
            });
            let mut remove_pt: Option<usize> = None;
            for (pi, p) in light.path.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tf("construction.page.light_detail_point", &[("n", &(pi + 1))]))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                    changed |= ui.add(egui::DragValue::new(&mut p.0).speed(0.1).prefix("x ").suffix(" m")).hint("construction.page.light_detail_point_x_hint").changed();
                    changed |= ui.add(egui::DragValue::new(&mut p.1).speed(0.1).prefix("y ").suffix(" m")).hint("construction.page.light_detail_point_y_hint").changed();
                    changed |= ui.add(egui::DragValue::new(&mut p.2).speed(0.1).prefix("z ").suffix(" m")).hint("construction.page.light_detail_point_z_hint").changed();
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.light_detail_point_remove_hint").clicked() {
                        remove_pt = Some(pi);
                    }
                });
            }
            if let Some(pi) = remove_pt {
                light.path.remove(pi);
                changed = true;
            }
            if ui.button(t("construction.page.light_detail_add_point")).hint("construction.page.light_detail_add_point_hint").clicked() {
                let last = light.path.last().copied().unwrap_or(light.pos);
                light.path.push((last.0 + 1.0, last.1, last.2));
                changed = true;
            }
        }
    }
    ui.add_space(theme.spacing_md);
    ui.horizontal(|ui| {
        if ui.button(RichText::new(t("construction.page.deselect")).color(theme.text_muted())).hint("construction.page.light_detail_deselect_hint").clicked() {
            state.build.construction_light_selected = None;
        }
        if ui.button(RichText::new(t("construction.page.remove")).color(theme.text_primary())).hint("construction.page.light_detail_remove_hint").clicked() {
            remove = true;
        }
    });
    if remove {
        if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
            if li < hs.lights.len() {
                hs.lights.remove(li);
            }
        }
        state.build.construction_light_selected = None;
        changed = true;
    }
    if changed {
        state.build.construction_structure_dirty = true;
    }
}

/// Right-panel info for the building (machine) currently HELD for placement (v0.602): name, category,
/// size, electrical role, stat readouts, and its CONNECTION POINTS -- the utility kinds it ties into
/// (power / water / nutrient / fuel / air / waste), each with a swatch of the pipes' marker. Derived from the
/// machine def's stats + power role (no schema change). Read-only; shown while you hold it to place.
fn draw_building_info(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(tid) = state.build.construction_place_type.clone() else { return };
    let def = state.homes.home_machines.as_ref().and_then(|h| h.catalog.get(&tid).cloned().map(|d| (d, h.stats_for(&tid))));
    let Some((def, stats)) = def else {
        ui.label(RichText::new(tf("construction.page.placing", &[("id", &tid)])).strong().color(theme.text_primary()));
        ui.label(RichText::new(t("construction.page.held_machine_click")).size(theme.font_size_small).color(theme.text_muted()));
        return;
    };
    let name = if def.label.is_empty() { tid.clone() } else { def.label.clone() };
    ui.label(RichText::new(&name).strong().size(theme.font_size_body).color(theme.text_primary()));
    ui.label(RichText::new(format!("{} -- {:.1} x {:.1} x {:.1} m", def.category, def.size.0, def.size.1, def.size.2))
        .size(theme.font_size_small).color(theme.text_muted()));
    ui.add_space(theme.spacing_xs);
    if let Some(power) = &def.power {
        use humanity_ship::machines::MachinePower::*;
        // Read with their glossary marks (a consumer's shed priority links to load shedding's card).
        let fill = humanity_core::i18n::fill;
        let s = match power {
            // What a source makes over a day, as the meter counts it (2026-09-27).
            Solar { peak_watts, average_watts: Some(a) } => fill(t_marked("construction.page.power_solar_average"), &[("peak", &format!("{peak_watts:.0}")), ("average", &format!("{a:.0}"))]),
            Solar { peak_watts, average_watts: None } => fill(t_marked("construction.page.power_solar"), &[("peak", &format!("{peak_watts:.0}"))]),
            Generator { watts, fuel_lph, .. } if *fuel_lph > 0.0 => fill(t_marked("construction.page.power_backstop"), &[("w", &format!("{watts:.0}")), ("fuel", &format!("{fuel_lph:.1}"))]),
            Generator { watts, .. } => fill(t_marked("construction.page.power_generator"), &[("w", &format!("{watts:.1}"))]),
            Consumer { watts, priority, .. } => fill(t_marked("construction.page.power_consumer"), &[("w", &format!("{watts:.0}")), ("priority", priority)]),
            Battery { capacity_wh, max_charge_w, max_discharge_w } => fill(t_marked("construction.page.power_battery"), &[
                ("wh", &format!("{capacity_wh:.0}")),
                ("charge", &format!("{max_charge_w:.0}")),
                ("discharge", &format!("{max_discharge_w:.0}")),
            ]),
        };
        crate::gui::widgets::glossary_words(ui, theme, &s, theme.font_size_small, theme.text_secondary());
    }
    if !stats.is_empty() {
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("construction.page.held_machine_readouts")).size(theme.font_size_small).strong().color(theme.text_muted()));
        for st in &stats {
            ui.label(RichText::new(format!("  {} : {}  ({})", st.kind, st.value, st.status)).size(theme.font_size_small).color(theme.text_muted()));
        }
    }
    // Connection points (v0.605): the machine's real declared PORTS -- which utility, which way it
    // flows (in/out/both), and the load (W) or flow (L/min), beside a swatch of the pipes' marker. Falls back
    // to derive_ports() so a machine that only declares an electrical `power` role still shows a port.
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(t("construction.page.held_machine_points")).strong().size(theme.font_size_small).color(theme.text_primary()));
    let ports = def.derive_ports();
    if ports.is_empty() {
        ui.label(RichText::new(format!("  {}", t("construction.page.held_machine_standalone"))).size(theme.font_size_small).color(theme.text_muted()));
    } else {
        let mode = legend_mode(state);
        for p in &ports {
            legend_label(ui, theme, p.utility.id(), mode, RichText::new(port_line(p)).size(theme.font_size_small));
        }
    }
    // What a placement takes, before the click (first-hour audit 2026-10-04, Missing stakes 1).
    if let Some(line) = held_machine_cost(state, &tid, &name) {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary()));
    }
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(t("construction.page.held_machine_click")).size(theme.font_size_small).color(theme.text_muted()));
}

/// The line under a machine held for placing that says what placing it takes: one of the
/// machine's item from the backpack or the home's storage outside Creative and Dev
/// (`engine::editor::pay_for_machine`, which also refuses when there is none), counted from what
/// this page can see. None in Creative and Dev, where placing is free.
fn held_machine_cost(state: &GuiState, machine_type: &str, name: &str) -> Option<String> {
    if state.prefs.settings.play_mode.allows(crate::config::Capability::FreeResources) {
        return None;
    }
    let item = humanity_ship::machines::placement_item_id(machine_type);
    let carried: u32 = state.world.inventory_items.iter().flatten().filter(|s| s.item_id == item).map(|s| s.quantity).sum();
    let stored = if state.homes.home_storage_here { state.homes.home_stock.get(&item).copied().unwrap_or(0) } else { 0 };
    Some(match carried + stored {
        0 => tf("construction.page.held_machine_cost_none", &[("name", &name)]),
        n => tf("construction.page.held_machine_cost_some", &[("name", &name), ("n", &n)]),
    })
}

/// A utility's words by its id (`Utility::id`, also a connection's `kind`), by key. An id no utility
/// has (a hand-edited home.ron) shows as written. Matching the enum makes a new utility a compile
/// error here until it has its words.
fn utility_word(id: &str) -> &str {
    use humanity_core::utilities::Utility;
    match Utility::ALL.into_iter().find(|u| u.id() == id) {
        Some(Utility::Electricity) => t("construction.page.utility_power"),
        Some(Utility::Water) => t("construction.page.utility_water"),
        Some(Utility::HotWater) => t("construction.page.utility_hot_water"),
        Some(Utility::Air) => t("construction.page.utility_air"),
        Some(Utility::Data) => t("construction.page.utility_data"),
        Some(Utility::Fuel) => t("construction.page.utility_fuel"),
        Some(Utility::Nutrient) => t("construction.page.utility_nutrient"),
        Some(Utility::Waste) => t("construction.page.utility_waste"),
        None => id,
    }
}

/// One human-readable line for a machine port: direction arrow + utility + label + the load/flow.
/// ASCII direction markers: U+2190 (left) and U+2194 (both) tofu in the app
/// font (snapshot-proof 2026-07-06, BROKEN_GLYPHS). Only U+2192 renders, and
/// mixing one real arrow with ASCII fallbacks reads worse than all-ASCII.
fn port_line(p: &humanity_core::utilities::Port) -> String {
    use humanity_core::utilities::{PortDir, Utility};
    let arrow = match p.dir {
        PortDir::In => "<-",            // consumes
        PortDir::Out => "->",           // supplies
        PortDir::Bidirectional => "<->", // either way
    };
    let detail = if p.utility == Utility::Electricity {
        if p.watts > 0.0 { format!(" {:.0} W", p.watts) } else { String::new() }
    } else if p.flow_lpm > 0.0 {
        format!(" {:.1} L/min", p.flow_lpm)
    } else {
        String::new()
    };
    let label = if p.label.is_empty() { String::new() } else { format!("  ({})", p.label) };
    format!("{arrow} {}{detail}{label}", utility_word(p.utility.id()))
}

/// What the build editor's utility legend shows for a connection kind (2026-10-04 review).
#[derive(Debug, Clone, PartialEq)]
struct LegendLook {
    /// The swatch: the colours of the marker the pipes carry, in order along the pipe (sRGB).
    /// Empty for a content the scheme leaves unmarked.
    bands: Vec<egui::Color32>,
    /// The swatch's outline.
    outline: egui::Color32,
    /// The label's text colour.
    text: egui::Color32,
}

/// The legend for `kind` in pipe-marking `mode`: a swatch of the very bands the pipes carry
/// (the ship's marking scheme, data/piping/marking_schemes.ron), outlined in a theme token, beside
/// text in a theme text colour. Until this review the TEXT itself was coloured in the band
/// colour, and ISO 14726's black for waste, compost and grey water (and blue, at 3.1:1) did not
/// read on the editor's black panels; Full mode's swatch also tells apart the contents Simplified
/// groups under one main colour.
fn legend_look(theme: &Theme, kind: &str, mode: humanity_ship::pipe_marking::MarkingMode) -> LegendLook {
    let scheme = humanity_ship::pipe_marking::marking().default_scheme();
    let bands = scheme
        .and_then(|s| s.marker_colours(kind, mode))
        .unwrap_or_default()
        .into_iter()
        .map(|c| egui::Color32::from_rgb(c.srgb.0, c.srgb.1, c.srgb.2)) // theme-exempt: the marking scheme's band colours (data/piping/marking_schemes.ron)
        .collect();
    LegendLook { bands, outline: theme.text_muted(), text: theme.text_secondary() }
}

/// The pipe-marking mode the legend follows: the Settings choice, the one the pipes are drawn in.
fn legend_mode(state: &GuiState) -> humanity_ship::pipe_marking::MarkingMode {
    humanity_ship::pipe_marking::MarkingMode::from_full(state.prefs.settings.pipe_marking_full)
}

/// One legend row: the marker swatch for `kind`, then `text` in the legend's text colour.
fn legend_label(ui: &mut egui::Ui, theme: &Theme, kind: &str, mode: humanity_ship::pipe_marking::MarkingMode, text: RichText) {
    let look = legend_look(theme, kind, mode);
    ui.horizontal(|ui| {
        legend_swatch(ui, theme, &look);
        ui.label(text.color(look.text));
    });
}

/// The marker swatch: the bands side by side in their order along the pipe, outlined so a black
/// band still shows on a black panel. An unmarked content is an empty outlined box.
fn legend_swatch(ui: &mut egui::Ui, theme: &Theme, look: &LegendLook) {
    let h = theme.font_size_small;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(h * 1.8, h * 0.75), egui::Sense::hover());
    let painter = ui.painter();
    if !look.bands.is_empty() {
        let w = rect.width() / look.bands.len() as f32;
        for (i, c) in look.bands.iter().enumerate() {
            let r = egui::Rect::from_min_size(rect.min + egui::vec2(w * i as f32, 0.0), egui::vec2(w, rect.height()));
            painter.rect_filled(r, 0.0, *c);
        }
    }
    painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0_f32, look.outline), egui::StrokeKind::Outside);
}

/// Right-panel info for the STRUCTURE piece currently held for placement (v0.602): label, category,
/// size, and its note. Read-only.
fn draw_held_structure_info(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(tid) = state.build.construction_structure_type.clone() else { return };
    let Some(ty) = humanity_ship::structure::structure_type(&tid) else {
        ui.label(RichText::new(tf("construction.page.placing", &[("id", &tid)])).strong().color(theme.text_primary()));
        return;
    };
    ui.label(RichText::new(&ty.label).strong().size(theme.font_size_body).color(theme.text_primary()));
    ui.label(RichText::new(format!("{} -- {:.1} x {:.1} x {:.1} m", ty.category, ty.size.0, ty.size.1, ty.size.2))
        .size(theme.font_size_small).color(theme.text_muted()));
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(&ty.note).size(theme.font_size_small).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(t("construction.page.held_structure_click"))
        .size(theme.font_size_small).color(theme.text_muted()));
}

fn draw_machine_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let id = match &state.build.construction_machine_selected {
        Some(id) => id.clone(),
        None => return,
    };
    // Resolve the instance + its catalog def + its connections as OWNED data so the immutable
    // home_machines borrow ends before the Remove/Deselect buttons mutate state.
    let resolved = state.homes.home_machines.as_ref().and_then(|home| {
        home.all_instances().into_iter().find(|i| i.id == id).map(|inst| {
            // The shown stats carry the computed food line (MachineHome::stats_for).
            let def = home.catalog.get(&inst.machine).cloned().map(|mut d| {
                d.stats = home.stats_for(&inst.machine);
                d
            });
            let conns: Vec<(String, String, String)> = home
                .connections
                .iter()
                .filter(|c| c.from == id || c.to == id)
                .map(|c| (c.from.clone(), c.to.clone(), c.kind.clone()))
                .collect();
            // A direct instance can be removed; an array-derived one cannot (it is synthesized from
            // a MachineArray at load, so remove_instance would silently no-op).
            let is_direct = home.instances.iter().any(|i| i.id == id);
            // Its daily energy (2026-10-22): measured over its last game day, or its data's estimate.
            let day = home
                .catalog
                .get(&inst.machine)
                .map(|d| home.day_draw(&inst, d, Some(&state.build.machine_day_energy)))
                .filter(|d| d.watts > 0.0 || d.source != humanity_ship::machines::DaySource::Data)
                .map(|d| humanity_ship::machines::day_draw_line(&d));
            (inst, def, conns, is_direct, day)
        })
    });
    let (inst, def, conns, is_direct, day) = match resolved {
        Some(t) => t,
        None => {
            // The machine was removed out from under the selection.
            state.build.construction_machine_selected = None;
            return;
        }
    };

    let title = def
        .as_ref()
        .map(|d| d.label.clone())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| inst.machine.clone());
    ui.label(RichText::new(title).strong().size(theme.font_size_body).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(tf("construction.page.type_line", &[("id", &inst.machine)])).size(theme.font_size_small).color(theme.text_muted()));
    ui.label(RichText::new(tf("construction.page.machine_detail_room", &[("room", &inst.room)])).size(theme.font_size_small).color(theme.text_muted()));
    ui.label(RichText::new(tf("construction.page.machine_detail_position", &[
        ("x", &format!("{:.1}", inst.offset.0)),
        ("y", &format!("{:.1}", inst.offset.1)),
        ("z", &format!("{:.1}", inst.offset.2)),
    ]))
        .size(theme.font_size_small).color(theme.text_muted()));

    // ROTATION (v0.633): yaw the machine about its vertical axis. Direct instances only (an array
    // member has no individual offset/rotation -- it is synthesized from its MachineArray).
    if is_direct {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.page.machine_detail_rotation")).size(theme.font_size_small).color(theme.text_muted()));
            let mut rot = inst.rotation;
            let mut apply: Option<f32> = None;
            if ui.add(egui::DragValue::new(&mut rot).speed(1.0).suffix(format!(" {}", t("construction.page.degrees_short"))).range(0.0..=360.0)).hint("construction.page.machine_detail_rotation_hint").changed() {
                apply = Some(rot.rem_euclid(360.0));
            }
            if crate::gui::widgets::touch::small_button(ui, "+90").hint("construction.page.machine_detail_turn_hint").clicked() {
                apply = Some((inst.rotation + 90.0).rem_euclid(360.0));
            }
            if let Some(r) = apply {
                if let Some(home) = state.homes.home_machines.as_mut() {
                    if let Some(m) = home.instances.iter_mut().find(|m| m.id == id) {
                        m.rotation = r;
                    }
                }
                state.build.construction_machines_dirty = true;
            }
        });
    }

    if let Some(d) = &def {
        if let Some(power) = &d.power {
            ui.add_space(theme.spacing_xs);
            let role = match power {
                humanity_ship::machines::MachinePower::Solar { peak_watts, .. } => tf("construction.page.machine_role_solar", &[("w", &format!("{peak_watts:.0}"))]),
                humanity_ship::machines::MachinePower::Generator { watts, fuel_lph, .. } if *fuel_lph > 0.0 => tf("construction.page.machine_role_backstop", &[("w", &format!("{watts:.0}"))]),
                humanity_ship::machines::MachinePower::Generator { watts, .. } => tf("construction.page.machine_role_generator", &[("w", &format!("{watts:.1}"))]),
                humanity_ship::machines::MachinePower::Consumer { watts, priority, .. } => tf("construction.page.machine_role_consumer", &[("w", &format!("{watts:.0}")), ("priority", priority)]),
                humanity_ship::machines::MachinePower::Battery { capacity_wh, .. } => tf("construction.page.machine_role_battery", &[("wh", &format!("{capacity_wh:.0}"))]),
            };
            ui.label(RichText::new(role).size(theme.font_size_small).color(theme.text_primary()));
        }
        if let Some(day) = &day {
            ui.label(RichText::new(tf("construction.page.machine_detail_daily", &[("day", day)])).size(theme.font_size_small).color(theme.text_secondary()));
        }
        if !d.stats.is_empty() {
            ui.add_space(theme.spacing_xs);
            ui.label(RichText::new(t("construction.page.machine_detail_stats")).strong().color(theme.text_primary()));
            for s in &d.stats {
                ui.label(RichText::new(format!("{}  {}", s.kind, s.value)).size(theme.font_size_small).color(theme.text_muted()));
            }
        }
        // Ports (v0.605): the physical hookups this machine needs/provides, each with the pipes' marker swatch.
        let ports = d.derive_ports();
        if !ports.is_empty() {
            ui.add_space(theme.spacing_xs);
            ui.label(RichText::new(t("construction.page.machine_detail_ports")).strong().color(theme.text_primary()));
            let mode = legend_mode(state);
            for p in &ports {
                legend_label(ui, theme, p.utility.id(), mode, RichText::new(port_line(p)).size(theme.font_size_small));
            }
            // v0.625: the ports also show as coloured handles above this machine in the 3D view --
            // DRAG one onto another machine to wire them (no dropdowns needed).
            ui.label(RichText::new(t("construction.page.machine_detail_tip"))
                .size(theme.font_size_small).italics().color(theme.text_muted()));
        }
    }

    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(t("construction.page.connections")).strong().color(theme.text_primary()));
    if conns.is_empty() {
        ui.label(RichText::new(t("construction.page.machine_detail_none")).size(theme.font_size_small).color(theme.text_muted()));
    } else {
        for (from, to, kind) in &conns {
            let other = if *from == id { to } else { from };
            ui.label(RichText::new(format!("{}: {other}", utility_word(kind))).size(theme.font_size_small).color(theme.text_muted()));
        }
    }

    ui.add_space(theme.spacing_md);
    ui.horizontal(|ui| {
        if ui.button(t("construction.page.deselect")).hint("construction.page.machine_detail_deselect_hint").clicked() {
            state.build.construction_machine_selected = None;
        }
        // Only a direct instance can be removed here; an array machine would silently no-op, so we
        // hide the button and explain instead of pretending it worked.
        if is_direct && ui.button(t("construction.page.remove")).hint("construction.page.machine_detail_remove_hint").clicked() {
            if let Some(h) = state.homes.home_machines.as_mut() {
                h.remove_instance(&id);
            }
            state.build.construction_machine_selected = None;
            state.build.construction_machines_dirty = true;
        }
    });
    if !is_direct {
        ui.label(RichText::new(t("construction.page.machine_detail_array"))
            .size(theme.font_size_small).color(theme.text_muted()));
    }
}

/// Per-home LIGHTS editor (v0.571): place local lights from the light_types.ron catalog so a room is
/// lit even with the sun / global illumination off. List + on-toggle + xyz position + remove, and an
/// "Add light..." picker enumerating every type. Edits flag the structure dirty so room_lights rebuild.
/// A construction-console verb (v0.578): name + usage + description. `help` and the parser both read
/// this list, so the ACT surface is enumerable -- an AI fetches the verbs, a human sees a cheat sheet.
struct ConsoleVerb {
    /// The verb and its arguments as typed: command syntax, the same in every language.
    usage: &'static str,
    desc: VerbDesc,
}
/// A console verb's description, its words by key: a function reading them, so the list can stay a
/// const and `help` prints it with `{}` as before (each `t` call names a literal key, which the lint checks).
struct VerbDesc(fn() -> &'static str);
impl std::fmt::Display for VerbDesc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str((self.0)())
    }
}
const CONSOLE_VERBS: &[ConsoleVerb] = &[
    ConsoleVerb { usage: "help", desc: VerbDesc(|| t("construction.page.verb_help")) },
    ConsoleVerb { usage: "list", desc: VerbDesc(|| t("construction.page.verb_list")) },
    ConsoleVerb { usage: "add_wall x1 z1 x2 z2 [mat]", desc: VerbDesc(|| t("construction.page.verb_add_wall")) },
    ConsoleVerb { usage: "rm_wall <n>", desc: VerbDesc(|| t("construction.page.verb_rm_wall")) },
    ConsoleVerb { usage: "set_material <wall> <mat>", desc: VerbDesc(|| t("construction.page.verb_set_material")) },
    ConsoleVerb { usage: "add_door <wall> <at> <width>", desc: VerbDesc(|| t("construction.page.verb_add_door")) },
    ConsoleVerb { usage: "add_window <wall> <at> <width> <sill> <height>", desc: VerbDesc(|| t("construction.page.verb_add_window")) },
    ConsoleVerb { usage: "set_style <wall> <opening> <style>", desc: VerbDesc(|| t("construction.page.verb_set_style")) },
    ConsoleVerb { usage: "add_lock <wall> <opening> <type>", desc: VerbDesc(|| t("construction.page.verb_add_lock")) },
    ConsoleVerb { usage: "add_light <type> x y z", desc: VerbDesc(|| t("construction.page.verb_add_light")) },
    ConsoleVerb { usage: "rm_light <n>", desc: VerbDesc(|| t("construction.page.verb_rm_light")) },
    ConsoleVerb { usage: "add_structure <type> x y z [yaw]", desc: VerbDesc(|| t("construction.page.verb_add_structure")) },
    ConsoleVerb { usage: "rm_structure <n>", desc: VerbDesc(|| t("construction.page.verb_rm_structure")) },
    ConsoleVerb { usage: "add_layer <wall> <material> <thickness>", desc: VerbDesc(|| t("construction.page.verb_add_layer")) },
    ConsoleVerb { usage: "rm_layer <wall> <n>", desc: VerbDesc(|| t("construction.page.verb_rm_layer")) },
    ConsoleVerb { usage: "add_road_node <x> <z>", desc: VerbDesc(|| t("construction.page.verb_add_road_node")) },
    ConsoleVerb { usage: "rm_road_node <id>", desc: VerbDesc(|| t("construction.page.verb_rm_road_node")) },
    ConsoleVerb { usage: "add_road <fromN> <toN> <class> [width]", desc: VerbDesc(|| t("construction.page.verb_add_road")) },
    ConsoleVerb { usage: "rm_road <n>", desc: VerbDesc(|| t("construction.page.verb_rm_road")) },
    ConsoleVerb { usage: "storey [n]", desc: VerbDesc(|| t("construction.page.verb_storey")) },
    ConsoleVerb { usage: "add_slab <x0> <z0> <x1> <z1> [above|here]", desc: VerbDesc(|| t("construction.page.verb_add_slab")) },
    ConsoleVerb { usage: "rm_slab <n>", desc: VerbDesc(|| t("construction.page.verb_rm_slab")) },
    ConsoleVerb { usage: "slab_glass <n> <on|off>", desc: VerbDesc(|| t("construction.page.verb_slab_glass")) },
];

/// Execute a construction console command against the LIVE home (v0.578) and return a result string.
/// Mutates the ACTIVE ship zone's body (v0.754) and flags it dirty, so the SAME live rebuild the
/// gizmos use redraws -- one edit path for an AI (typed verbs) and a human (the gizmos). Verbs are
/// enumerable via `help`.
pub fn exec_construction_command(state: &mut GuiState, line: &str) -> String {
    let line = line.trim();
    if line.is_empty() {
        return String::new();
    }
    let parts: Vec<&str> = line.split_whitespace().collect();
    let f = |i: usize| -> Option<f32> { parts.get(i).and_then(|s| s.parse::<f32>().ok()) };
    let u = |i: usize| -> Option<usize> { parts.get(i).and_then(|s| s.parse::<usize>().ok()) };
    match parts[0] {
        "help" => {
            let mut s = String::from("Commands:\n");
            for v in CONSOLE_VERBS {
                s.push_str(&format!("  {} -- {}\n", v.usage, v.desc));
            }
            s.push_str("Also: drop debug/screenshot_request.json to capture the live 3D viewport -- \
                       the engine writes debug/screenshot_N.png + debug/screenshot_done.json within a frame. \
                       Give it {\"width\":3840,\"height\":2160} for a GUI-free hi-res render at that exact \
                       size (also via Testing page > Screenshots).\n");
            s
        }
        "list" => match zone_body(&state.build.ship_structure, state.build.construction_zone) {
            Some(h) => format!("{} walls, {} openings, {} lights, {} floor slabs, {} storeys. Full JSON: debug/home_snapshot.json",
                h.walls.len(), h.walls.iter().map(|w| w.openings.len()).sum::<usize>(), h.lights.len(), h.floors.len(), h.storeys().len()),
            None => "No home loaded.".into(),
        },
        // Storeys and floor slabs (increment 7), in pages/construction/storeys.rs.
        "storey" | "add_slab" | "rm_slab" | "slab_glass" => storeys::exec_storey_command(state, &parts),
        "add_wall" => {
            let (Some(x1), Some(z1), Some(x2), Some(z2)) = (f(1), f(2), f(3), f(4)) else {
                return "usage: add_wall x1 z1 x2 z2 [mat]".into();
            };
            let mat = u(5).unwrap_or(1) as u32;
            let chosen = state.build.construction_storeys.chosen;
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            // On the storey being worked on, as the wall tool places it (increment 7).
            let es = humanity_ship::storey_edits::EditStorey::of(h, chosen);
            let mut wall = humanity_ship::storey_edits::new_wall_on_storey(h, es, (x1, z1), (x2, z2));
            wall.material = mat;
            h.walls.push(wall);
            state.build.construction_structure_dirty = true;
            format!("added wall #{} ({x1},{z1})->({x2},{z2}) mat {mat} on {}", h.walls.len(), humanity_ship::storey_edits::storey_name(es.index).to_lowercase())
        }
        "rm_wall" => {
            let Some(i) = u(1) else { return "usage: rm_wall <n>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if i >= 1 && i <= h.walls.len() {
                h.walls.remove(i - 1);
                state.build.construction_structure_dirty = true;
                format!("removed wall #{i}")
            } else {
                format!("no wall #{i} (have {})", h.walls.len())
            }
        }
        "set_material" => {
            let (Some(w), Some(mat)) = (u(1), u(2)) else { return "usage: set_material <wall> <mat>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if w >= 1 && w <= h.walls.len() {
                h.walls[w - 1].material = mat as u32;
                state.build.construction_structure_dirty = true;
                format!("wall #{w} material -> {mat}")
            } else {
                format!("no wall #{w}")
            }
        }
        "add_door" => {
            let Some(w) = u(1) else { return "usage: add_door <wall> <at> <width>".into(); };
            let (Some(at), Some(width)) = (f(2), f(3)) else { return "usage: add_door <wall> <at> <width>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if w >= 1 && w <= h.walls.len() {
                h.walls[w - 1].openings.push(humanity_ship::home_structure::Opening {
                    kind: humanity_ship::home_structure::OpeningKind::Door,
                    at, width, sill: 0.0, height: 2.1, style: "swing".into(), open_dist: 2.6,
                    locked: false, auto_open: true, control_panel: false, locks: Vec::new(),
                });
                state.build.construction_structure_dirty = true;
                format!("added door to wall #{w} at {at} w {width}")
            } else {
                format!("no wall #{w}")
            }
        }
        "add_light" => {
            let Some(tid) = parts.get(1) else { return "usage: add_light <type> x y z".into(); };
            let (Some(x), Some(y), Some(z)) = (f(2), f(3), f(4)) else { return "usage: add_light <type> x y z".into(); };
            if crate::renderer::light::light_type(tid).is_none() {
                let ids: Vec<&str> = crate::renderer::light::light_types().iter().map(|t| t.id.as_str()).collect();
                return format!("unknown light type '{tid}'. types: {}", ids.join(", "));
            }
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            h.lights.push(humanity_ship::home_structure::PlacedLight {
                type_id: tid.to_string(), pos: (x, y, z), dir: (0.0, -1.0, 0.0), on: true, color: None, intensity: None, range: None, path: Vec::new(), subdivision: humanity_ship::home_structure::default_strip_subdivision(),
            });
            state.build.construction_structure_dirty = true;
            format!("added light #{} ({tid}) at ({x},{y},{z})", h.lights.len())
        }
        "rm_light" => {
            let Some(i) = u(1) else { return "usage: rm_light <n>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if i >= 1 && i <= h.lights.len() {
                h.lights.remove(i - 1);
                state.build.construction_structure_dirty = true;
                format!("removed light #{i}")
            } else {
                format!("no light #{i} (have {})", h.lights.len())
            }
        }
        "add_structure" => {
            let Some(tid) = parts.get(1) else { return "usage: add_structure <type> x y z [yaw]".into(); };
            let (Some(x), Some(y), Some(z)) = (f(2), f(3), f(4)) else { return "usage: add_structure <type> x y z [yaw]".into(); };
            if humanity_ship::structure::structure_type(tid).is_none() {
                let ids: Vec<&str> = humanity_ship::structure::structure_types().iter().map(|t| t.id.as_str()).collect();
                return format!("unknown structure type '{tid}'. types: {}", ids.join(", "));
            }
            if *tid == "wall" {
                return "wall is drawn, not placed -- use add_wall x1 z1 x2 z2 [mat].".into();
            }
            let yaw = f(5).unwrap_or(0.0);
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            h.structures.push(humanity_ship::home_structure::PlacedStructure {
                id: h.next_structure_id(tid), type_id: tid.to_string(), pos: (x, y, z), rot_deg: yaw, pair: None,
            });
            state.build.construction_structure_dirty = true;
            format!("added structure #{} ({tid}) at ({x},{y},{z}) yaw {yaw}", h.structures.len())
        }
        "rm_structure" => {
            let Some(i) = u(1) else { return "usage: rm_structure <n>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if i >= 1 && i <= h.structures.len() {
                h.remove_structure(i - 1); // and every pair naming it (increment 4: pairs name ids)
                // Keep the right-panel selection consistent (same fixup the GUI removers do), so a
                // console remove never leaves the detail panel pointed at a shifted piece. (v0.583)
                state.build.construction_structure_selected = match state.build.construction_structure_selected {
                    Some(s) if s + 1 == i => None,
                    Some(s) if s + 1 > i => Some(s - 1),
                    other => other,
                };
                state.build.construction_structure_dirty = true;
                format!("removed structure #{i}")
            } else {
                format!("no structure #{i} (have {})", h.structures.len())
            }
        }
        "add_layer" => {
            let (Some(w), Some(mat)) = (u(1), u(2)) else { return "usage: add_layer <wall> <material> <thickness>".into(); };
            let Some(th) = f(3) else { return "usage: add_layer <wall> <material> <thickness>".into(); };
            if humanity_ship::home_structure::wall_material(mat as u32).is_none() {
                return format!("unknown material {mat} (1-8).");
            }
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if w >= 1 && w <= h.walls.len() {
                // New coat goes on TOP (index 0) -> the exposed face, matching the gizmo editor.
                h.walls[w - 1].layers.insert(0, humanity_ship::home_structure::SurfaceLayer {
                    material: mat as u32, thickness_m: th.max(0.001),
                });
                state.build.construction_structure_dirty = true;
                format!("wall #{w}: added {:.0} cm layer of material {mat} on top", th * 100.0)
            } else {
                format!("no wall #{w}")
            }
        }
        "rm_layer" => {
            let (Some(w), Some(n)) = (u(1), u(2)) else { return "usage: rm_layer <wall> <n>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            match h.walls.get_mut(w.wrapping_sub(1)) {
                Some(wl) if w >= 1 && n >= 1 && n <= wl.layers.len() => {
                    wl.layers.remove(n - 1);
                    state.build.construction_structure_dirty = true;
                    format!("wall #{w}: removed layer #{n}")
                }
                _ => format!("no wall #{w} layer #{n}"),
            }
        }
        "add_window" => {
            let Some(w) = u(1) else { return "usage: add_window <wall> <at> <width> <sill> <height>".into(); };
            let (Some(at), Some(width), Some(sill), Some(height)) = (f(2), f(3), f(4), f(5)) else {
                return "usage: add_window <wall> <at> <width> <sill> <height>".into();
            };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if w >= 1 && w <= h.walls.len() {
                h.walls[w - 1].openings.push(humanity_ship::home_structure::Opening {
                    kind: humanity_ship::home_structure::OpeningKind::Window,
                    at, width, sill, height, style: "fixed".into(), open_dist: 2.6,
                    locked: false, auto_open: true, control_panel: false, locks: Vec::new(),
                });
                state.build.construction_structure_dirty = true;
                format!("added window to wall #{w}")
            } else {
                format!("no wall #{w}")
            }
        }
        "set_style" => {
            let (Some(w), Some(o)) = (u(1), u(2)) else { return "usage: set_style <wall> <opening> <style>".into(); };
            let Some(style) = parts.get(3) else { return "usage: set_style <wall> <opening> <style>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            match h.walls.get_mut(w.wrapping_sub(1)).and_then(|wl| wl.openings.get_mut(o.wrapping_sub(1))) {
                Some(op) if w >= 1 && o >= 1 => {
                    op.style = style.to_string();
                    state.build.construction_structure_dirty = true;
                    format!("wall #{w} opening #{o} style -> {style}")
                }
                _ => format!("no wall #{w} opening #{o}"),
            }
        }
        "add_lock" => {
            let (Some(w), Some(o)) = (u(1), u(2)) else { return "usage: add_lock <wall> <opening> <type>".into(); };
            let Some(tid) = parts.get(3) else { return "usage: add_lock <wall> <opening> <type>".into(); };
            if humanity_ship::lock_types::lock_type(tid).is_none() {
                let ids: Vec<&str> = humanity_ship::lock_types::lock_types().iter().map(|t| t.id.as_str()).collect();
                return format!("unknown lock type '{tid}'. types: {}", ids.join(", "));
            }
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            match h.walls.get_mut(w.wrapping_sub(1)).and_then(|wl| wl.openings.get_mut(o.wrapping_sub(1))) {
                Some(op) if w >= 1 && o >= 1 => {
                    op.locks.push(humanity_ship::home_structure::LockInstance {
                        type_id: tid.to_string(), state: humanity_ship::lock_types::LockState::Locked, secret: None, offset: 0.0,
                    });
                    state.build.construction_structure_dirty = true;
                    format!("locked wall #{w} opening #{o} with {tid}")
                }
                _ => format!("no wall #{w} opening #{o}"),
            }
        }
        "add_road_node" => {
            let (Some(x), Some(z)) = (f(1), f(2)) else { return "usage: add_road_node <x> <z>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            let id = h.unique_road_node_id();
            h.road_nodes.push(humanity_ship::home_structure::RoadNode { id, pos: (x, z) });
            state.build.construction_structure_dirty = true;
            format!("added road node N{id} at ({x},{z})")
        }
        "rm_road_node" => {
            let Some(id) = u(1).map(|v| v as u32) else { return "usage: rm_road_node <id>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if h.road_node_pos(id).is_some() {
                h.remove_road_node(id);
                state.build.construction_structure_dirty = true;
                format!("removed road node N{id} (+ its edges)")
            } else {
                format!("no road node N{id}")
            }
        }
        "add_road" => {
            let (Some(from), Some(to)) = (u(1).map(|v| v as u32), u(2).map(|v| v as u32)) else {
                return "usage: add_road <fromN> <toN> <class> [width]".into();
            };
            let Some(cls) = parts.get(3) else { return "usage: add_road <fromN> <toN> <class> [width]".into(); };
            if humanity_ship::structure::road_type(cls).is_none() {
                let ids: Vec<&str> = humanity_ship::structure::road_types().iter().map(|t| t.id.as_str()).collect();
                return format!("unknown road class '{cls}'. classes: {}", ids.join(", "));
            }
            if from == to {
                return "a road edge needs two different nodes.".into();
            }
            let width = f(4).unwrap_or(4.0).max(0.5);
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if h.road_node_pos(from).is_none() || h.road_node_pos(to).is_none() {
                return format!("need both nodes (N{from}, N{to}).");
            }
            h.road_edges.push(humanity_ship::home_structure::RoadEdge { from, to, class: cls.to_string(), width });
            state.build.construction_structure_dirty = true;
            format!("added {cls} road N{from}->N{to} ({width} m wide)")
        }
        "rm_road" => {
            let Some(i) = u(1) else { return "usage: rm_road <n>".into(); };
            let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return "No home loaded.".into(); };
            if i >= 1 && i <= h.road_edges.len() {
                h.road_edges.remove(i - 1);
                state.build.construction_structure_dirty = true;
                format!("removed road edge #{i}")
            } else {
                format!("no road edge #{i} (have {})", h.road_edges.len())
            }
        }
        other => format!("unknown command '{other}'. try: help"),
    }
}

/// Display string for a conduit endpoint (v0.581): "M:" a machine, "N:" a junction node.
fn conduit_end_str(e: &humanity_ship::machines::ConduitEnd) -> String {
    match e {
        humanity_ship::machines::ConduitEnd::Machine(id) => tf("construction.page.conduit_end_machine", &[("id", id)]),
        humanity_ship::machines::ConduitEnd::Node(id) => tf("construction.page.conduit_end_node", &[("id", id)]),
    }
}
/// Parse a combo key ("m:id" / "n:id") back to a ConduitEnd (v0.581).
fn conduit_parse_end(k: &str) -> Option<humanity_ship::machines::ConduitEnd> {
    if let Some(id) = k.strip_prefix("m:") {
        Some(humanity_ship::machines::ConduitEnd::Machine(id.to_string()))
    } else {
        k.strip_prefix("n:").map(|id| humanity_ship::machines::ConduitEnd::Node(id.to_string()))
    }
}

/// Human label for a zone type id (v0.631), falling back to the raw id.
fn zone_label(type_id: &str) -> String {
    humanity_ship::structure::zone_type(type_id).map(|t| t.label.clone()).unwrap_or_else(|| type_id.to_string())
}

/// The words for a utility line's kind id: the kinds the wire and pipe tools below offer, by key.
/// Any other kind a data file names shows as its id.
fn kind_word(kind: &str) -> &str {
    match kind {
        "water" => t("construction.page.kind_water"),
        "power" => t("construction.page.kind_power"),
        "data" => t("construction.page.kind_data"),
        "greywater" => t("construction.page.kind_greywater"),
        "gas" => t("construction.page.kind_gas"),
        other => other,
    }
}

/// ZONES editor (v0.631, superstructure M1): add/list/resize the macro VOLUMES the structure is carved
/// into (residential, industrial, hangar, the civic mall, ...). Render is a wireframe box per zone in
/// build mode (lib.rs). Deferred actions so it never holds a home_structure borrow across the closures.
fn draw_zones_editor(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let zones: Vec<(String, String, (f32, f32, f32), (f32, f32, f32))> = match zone_body(&state.build.ship_structure, state.build.construction_zone) {
        Some(h) => h.zones.iter().map(|z| (z.id.clone(), z.type_id.clone(), z.origin, z.size)).collect(),
        None => return,
    };
    let types = humanity_ship::structure::zone_types();
    if types.is_empty() {
        return;
    }
    let mut add_type: Option<String> = None;
    let mut remove: Option<String> = None;
    let mut set: Option<(String, (f32, f32, f32), (f32, f32, f32))> = None;
    egui::CollapsingHeader::new(RichText::new(tf("construction.page.zones_title", &[("n", &zones.len())])).strong().color(theme.text_primary()))
        .id_salt("hs_zones")
        .default_open(false)
        .show(ui, |ui| {
            crate::gui::widgets::glossary_words(ui, theme, t_marked("construction.page.zones_intro"), theme.font_size_small, theme.text_muted());
            if state.build.zone_add_type.is_empty() {
                state.build.zone_add_type = types[0].id.clone();
            }
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("zone_add").width(160.0)
                    .selected_text(zone_label(&state.build.zone_add_type))
                    .show_ui(ui, |ui| {
                        for zt in types {
                            ui.selectable_value(&mut state.build.zone_add_type, zt.id.clone(), &zt.label).hint("construction.page.zones_type_option_hint");
                        }
                    })
                    .response
                    .hint("construction.page.zones_type_hint");
                if ui.button(t("construction.page.zones_add")).hint("construction.page.zones_add_hint").clicked() {
                    add_type = Some(state.build.zone_add_type.clone());
                }
            });
            for (id, type_id, origin, size) in &zones {
                let c = humanity_ship::structure::zone_type(type_id).map(|t| t.color).unwrap_or((0.6, 0.6, 0.6));
                let col = egui::Color32::from_rgb((c.0 * 255.0) as u8, (c.1 * 255.0) as u8, (c.2 * 255.0) as u8);
                ui.add_space(theme.spacing_xs);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(zone_label(type_id)).size(theme.font_size_small).strong().color(col));
                    ui.label(RichText::new(id).size(theme.font_size_small).color(theme.text_muted()));
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.zone_remove_hint").clicked() {
                        remove = Some(id.clone());
                    }
                });
                let (mut o, mut s, mut ch) = (*origin, *size, false);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.page.corner_label")).size(theme.font_size_small).color(theme.text_muted()));
                    ch |= ui.add(egui::DragValue::new(&mut o.0).speed(0.5).prefix("x ").suffix(" m")).hint("construction.page.axis_x_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut o.1).speed(0.5).prefix("y ").suffix(" m")).hint("construction.page.axis_y_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut o.2).speed(0.5).prefix("z ").suffix(" m")).hint("construction.page.axis_z_hint").changed();
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.page.size_label")).size(theme.font_size_small).color(theme.text_muted()));
                    ch |= ui.add(egui::DragValue::new(&mut s.0).speed(0.5).prefix(t("construction.page.width_prefix")).range(1.0..=400.0)).hint("construction.page.zone_width_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut s.1).speed(0.5).prefix(t("construction.page.height_prefix")).range(1.0..=100.0)).hint("construction.page.zone_height_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut s.2).speed(0.5).prefix(t("construction.page.depth_prefix")).range(1.0..=400.0)).hint("construction.page.zone_depth_hint").changed();
                });
                if ch {
                    set = Some((id.clone(), o, s));
                }
            }
        });
    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
        if let Some(t) = add_type {
            let sz = humanity_ship::structure::zone_type(&t).map(|zt| zt.default_size).unwrap_or((20.0, 4.0, 20.0));
            // Seed the new zone centred in the structure footprint.
            let origin = ((hs.width * 0.5 - sz.0 * 0.5).max(0.0), 0.0, (hs.depth * 0.5 - sz.2 * 0.5).max(0.0));
            hs.add_zone(&t, origin, sz);
        }
        if let Some(id) = remove {
            hs.remove_zone(&id);
        }
        if let Some((id, o, s)) = set {
            if let Some(z) = hs.zones.iter_mut().find(|z| z.id == id) {
                z.origin = o;
                z.size = s;
            }
        }
    }
}

/// Conduit NODE-GRAPH editor (v0.581): place junction nodes + branch edges (machine/node -> machine/
/// node); each edge auto-routes as a real pipe (reusing route_conduit). The node-graph model the
/// operator asked for; main/sub/subsub hierarchy is a later stage. Uses deferred actions so it never
/// holds a home_machines borrow across the egui closures.
fn draw_conduit_nodes(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (bw, bd, bh) = zone_body(&state.build.ship_structure, state.build.construction_zone).map(|h| (h.width, h.depth, h.height)).unwrap_or((55.0, 89.0, 3.0));
    let machine_ids: Vec<String> = state.homes.home_machines.as_ref().map(|h| h.all_instances().into_iter().map(|i| i.id).collect()).unwrap_or_default();
    let nodes: Vec<(String, (f32, f32, f32))> = state.homes.home_machines.as_ref().map(|h| h.conduit_nodes.iter().map(|n| (n.id.clone(), n.pos)).collect()).unwrap_or_default();
    let edges: Vec<(String, String, String)> = state.homes.home_machines.as_ref().map(|h| h.conduit_edges.iter().map(|e| (conduit_end_str(&e.from), conduit_end_str(&e.to), e.kind.clone())).collect()).unwrap_or_default();
    let mut add_node = false;
    let mut remove_node: Option<String> = None;
    let mut set_pos: Option<(String, (f32, f32, f32))> = None;
    let mut add_edge: Option<(String, String, String)> = None;
    let mut remove_edge: Option<usize> = None;
    egui::CollapsingHeader::new(RichText::new(tf("construction.page.conduit_title", &[("nodes", &nodes.len()), ("edges", &edges.len())])).strong().color(theme.text_primary()))
        .id_salt("hs_conduit")
        .default_open(false)
        .show(ui, |ui| {
            crate::gui::widgets::glossary_words(ui, theme, t_marked("construction.page.conduit_intro"), theme.font_size_small, theme.text_muted());
            ui.horizontal(|ui| {
                if ui.button(t("construction.page.conduit_add_centre")).hint("construction.page.conduit_add_centre_hint").clicked() {
                    add_node = true;
                }
                // v0.629: place nodes by CLICKING the floor in the 3D view (a "main line" you then drag
                // machine ports onto). Toggles a place mode; right-click in the view cancels it.
                let placing = state.build.construction_place_conduit_node;
                let label = if placing { t("construction.page.conduit_placing") } else { t("construction.page.conduit_place_in_view") };
                if ui.button(RichText::new(label).color(if placing { theme.accent() } else { theme.text_secondary() })).hint("construction.page.conduit_place_hint").clicked() {
                    state.build.construction_place_conduit_node = !placing;
                }
            });
            for (id, pos) in &nodes {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(id).size(theme.font_size_small).color(theme.text_primary()));
                    let mut p = *pos;
                    let mut ch = false;
                    ch |= ui.add(egui::DragValue::new(&mut p.0).speed(0.2).prefix("x ").range(0.0..=bw)).hint("construction.page.axis_x_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut p.1).speed(0.1).prefix("y ").range(0.0..=bh)).hint("construction.page.axis_y_hint").changed();
                    ch |= ui.add(egui::DragValue::new(&mut p.2).speed(0.2).prefix("z ").range(0.0..=bd)).hint("construction.page.axis_z_hint").changed();
                    if ch {
                        set_pos = Some((id.clone(), p));
                    }
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.conduit_remove_node_hint").clicked() {
                        remove_node = Some(id.clone());
                    }
                });
            }
            // (combo key, shown words): the key is "m:id" / "n:id" (conduit_parse_end reads it back),
            // the words are conduit_end_str's "M:id" / "N:id".
            let endpoints: Vec<(String, String)> = machine_ids
                .iter()
                .map(|id| (format!("m:{id}"), conduit_end_str(&humanity_ship::machines::ConduitEnd::Machine(id.clone()))))
                .chain(nodes.iter().map(|(id, _)| (format!("n:{id}"), conduit_end_str(&humanity_ship::machines::ConduitEnd::Node(id.clone())))))
                .collect();
            if endpoints.len() >= 2 {
                if state.build.conduit_from.is_empty() { state.build.conduit_from = endpoints[0].0.clone(); }
                if state.build.conduit_to.is_empty() { state.build.conduit_to = endpoints[1].0.clone(); }
                // The picked end's words, not its combo key.
                let shown = |k: &str| endpoints.iter().find(|(ek, _)| ek == k).map(|(_, l)| l.clone()).unwrap_or_default();
                let (from_txt, to_txt) = (shown(&state.build.conduit_from), shown(&state.build.conduit_to));
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("cd_from").width(78.0).selected_text(from_txt).show_ui(ui, |ui| {
                        for (k, l) in &endpoints { ui.selectable_value(&mut state.build.conduit_from, k.clone(), l).hint("construction.page.conduit_end_option_hint"); }
                    }).response.hint("construction.page.conduit_from_hint");
                    ui.label("->");
                    egui::ComboBox::from_id_salt("cd_to").width(78.0).selected_text(to_txt).show_ui(ui, |ui| {
                        for (k, l) in &endpoints { ui.selectable_value(&mut state.build.conduit_to, k.clone(), l).hint("construction.page.conduit_end_option_hint"); }
                    }).response.hint("construction.page.conduit_to_hint");
                });
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("cd_kind").width(82.0).selected_text(kind_word(&state.build.conduit_kind).to_string()).show_ui(ui, |ui| {
                        for k in ["water", "power", "greywater", "gas"] { ui.selectable_value(&mut state.build.conduit_kind, k.to_string(), kind_word(k)).hint("construction.page.kind_option_hint"); }
                    }).response.hint("construction.page.conduit_kind_hint");
                    if ui.button(t("construction.page.conduit_branch")).hint("construction.page.conduit_branch_hint").clicked() {
                        add_edge = Some((state.build.conduit_from.clone(), state.build.conduit_to.clone(), state.build.conduit_kind.clone()));
                    }
                });
            } else {
                ui.label(RichText::new(t("construction.page.conduit_need_two")).size(theme.font_size_small).color(theme.text_muted()));
            }
            for (i, (fr, to, k)) in edges.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{fr} -> {to} ({})", kind_word(k))).size(theme.font_size_small).color(theme.text_muted()));
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.conduit_remove_edge_hint").clicked() {
                        remove_edge = Some(i);
                    }
                });
            }
        });
    let mut changed = false;
    if let Some(h) = state.homes.home_machines.as_mut() {
        if add_node {
            h.add_conduit_node((bw * 0.5, bh * 0.5, bd * 0.5), "water");
            changed = true;
        }
        if let Some((id, p)) = set_pos {
            h.move_conduit_node(&id, p);
            changed = true;
        }
        if let Some(id) = remove_node {
            h.remove_conduit_node(&id);
            changed = true;
        }
        if let Some((fk, tk, kind)) = add_edge {
            if let (Some(from), Some(to)) = (conduit_parse_end(&fk), conduit_parse_end(&tk)) {
                if h.add_conduit_edge(from, to, &kind) {
                    changed = true;
                }
            }
        }
        if let Some(i) = remove_edge {
            h.remove_conduit_edge(i);
            changed = true;
        }
    }
    if changed {
        state.build.construction_machines_dirty = true;
    }
}

fn draw_lights_editor(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // Adding lights MOVED to the bottom palette's Lights category (v0.784,
    // operator request): pick a light there, click the floor to place it --
    // same flow as machines/structures. This section is now just the pointer
    // (the light LIST lives in the Objects browser above; click one to edit).
    if zone_body(&state.build.ship_structure, state.build.construction_zone).is_none() {
        return;
    }
    egui::CollapsingHeader::new(RichText::new(t("construction.page.lights_title")).strong().color(theme.text_primary()))
        .id_salt("hs_lights_sec")
        .default_open(false)
        .show(ui, |ui| {
            ui.label(
                RichText::new(t("construction.page.lights_intro"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
            );
        });
}

// draw_structures_editor REMOVED (v0.597): structures are in the unified Objects browser now.

/// The selected-structure detail (v0.583): type, pose (x/y/z + yaw), teleporter pairing, remove.
/// Edits mark the home dirty so the mesh rebuilds live.
fn draw_structure_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let sel = match state.build.construction_structure_selected {
        Some(s) => s,
        None => return,
    };
    let n = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or(0, |h| h.structures.len());
    if sel >= n {
        state.build.construction_structure_selected = None;
        return;
    }
    let mut changed = false;
    let mut deselect = false;
    // Snapshot fields needed for the pairing combo (other teleporters) before the mutable borrow:
    // each piece's place in the list (shown as #n), type and id (what a pair names, increment 4).
    let pieces: Vec<(usize, String, String)> = zone_body(&state.build.ship_structure, state.build.construction_zone)
        .map(|h| {
            h.structures
                .iter()
                .enumerate()
                .map(|(i, s)| (i, s.type_id.clone(), s.id.clone()))
                .collect()
        })
        .unwrap_or_default();
    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
        let ps = &mut hs.structures[sel];
        let ty = humanity_ship::structure::structure_type(&ps.type_id);
        let label = ty.map(|t| t.label.clone()).unwrap_or_else(|| ps.type_id.clone());
        let kind = ty.map(|t| t.kind);
        ui.label(RichText::new(label).strong().size(theme.font_size_body).color(theme.text_primary()));
        if let Some(t) = ty {
            ui.label(RichText::new(&t.note).size(theme.font_size_small).color(theme.text_muted()));
        }
        ui.add_space(theme.spacing_xs);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.page.position_label")).size(theme.font_size_small).color(theme.text_muted()));
            changed |= ui.add(egui::DragValue::new(&mut ps.pos.0).speed(0.1).prefix("x ").suffix(" m")).hint("construction.page.axis_x_hint").changed();
            changed |= ui.add(egui::DragValue::new(&mut ps.pos.1).speed(0.1).prefix("y ").suffix(" m")).hint("construction.page.axis_y_hint").changed();
            changed |= ui.add(egui::DragValue::new(&mut ps.pos.2).speed(0.1).prefix("z ").suffix(" m")).hint("construction.page.axis_z_hint").changed();
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("construction.page.structure_turn")).size(theme.font_size_small).color(theme.text_muted()));
            changed |= ui.add(egui::DragValue::new(&mut ps.rot_deg).speed(5.0).range(0.0..=360.0).suffix(t("construction.page.degrees_suffix"))).hint("construction.page.structure_turn_hint").changed();
            if crate::gui::widgets::touch::small_button(ui, t("construction.page.structure_rotate")).hint("construction.page.structure_rotate_hint").clicked() {
                ps.rot_deg = (ps.rot_deg + 90.0) % 360.0;
                changed = true;
            }
        });
        // Pairing (the generic `pair` field): a TELEPORTER pairs with another teleporter (jump
        // destination, v0.584); a TRAIN platform pairs with another platform (a rail line connects
        // them, v0.592). Pick a SAME-TYPE partner. The kind decides how the pair is interpreted.
        let pairable = matches!(
            kind,
            Some(humanity_ship::structure::StructureKind::Teleporter)
                | Some(humanity_ship::structure::StructureKind::Train)
        );
        if pairable {
            ui.add_space(theme.spacing_xs);
            let cur = ps.pair.clone();
            let my_type = ps.type_id.clone();
            let is_train = kind == Some(humanity_ship::structure::StructureKind::Train);
            // The partner by its place in the list and its id (a pair names the id, increment 4).
            let cur_txt = cur
                .as_deref()
                .map(|p| match pieces.iter().find(|(_, _, id)| id == p) {
                    Some((i, _, id)) => format!("-> #{} {id}", i + 1),
                    None => tf("construction.page.pair_missing", &[("id", &p)]),
                })
                .unwrap_or_else(|| t("construction.page.pair_none").to_string());
            egui::ComboBox::from_id_salt("hs_structure_pair")
                .selected_text(cur_txt)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(cur.is_none(), t("construction.page.pair_none")).hint("construction.page.pair_none_hint").clicked() {
                        ps.pair = None;
                        changed = true;
                    }
                    for (i, tid, id) in &pieces {
                        if *i == sel || *tid != my_type {
                            continue;
                        }
                        // A platform's partner is a platform, a teleporter's a teleporter (one key each,
                        // so a language can put the noun where it belongs).
                        let words = if is_train {
                            tf("construction.page.pair_option_platform", &[("n", &(i + 1)), ("id", id)])
                        } else {
                            tf("construction.page.pair_option_teleporter", &[("n", &(i + 1)), ("id", id)])
                        };
                        if ui.selectable_label(cur.as_deref() == Some(id.as_str()), words).hint("construction.page.pair_option_hint").clicked() {
                            ps.pair = Some(id.clone());
                            changed = true;
                        }
                    }
                })
                .response
                .hint("construction.page.pair_hint");
        }
        ui.add_space(theme.spacing_sm);
        if ui.button(RichText::new(t("construction.page.remove")).color(theme.danger())).hint("construction.page.structure_remove_hint").clicked() {
            hs.remove_structure(sel); // and every pair naming it
            deselect = true;
            changed = true;
        }
    }
    if deselect {
        state.build.construction_structure_selected = None;
    }
    if changed {
        state.build.construction_structure_dirty = true;
    }
}

/// The road-graph editor (v0.586): nodes + edges. Each edge is a ribbon of a fixed road CLASS (its
/// material stack). Add nodes, wire edges between them with a class + width; the mesh rebuilds live.
/// RAIL-graph editor (v0.635, superstructure M2): drop rail stops + wire straight edges into a multi-stop
/// line. Mirrors the road editor (simpler -- no class/width). Renders as a gizmo (lib.rs); cars are M2b.
fn draw_rail_editor(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (nn, ne) = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or((0, 0), |h| (h.rail_nodes.len(), h.rail_edges.len()));
    egui::CollapsingHeader::new(RichText::new(tf("construction.page.rail_title", &[("nodes", &nn), ("edges", &ne)])).strong().color(theme.text_primary()))
        .id_salt("hs_rail_sec")
        .default_open(false)
        .show(ui, |ui| {
            crate::gui::widgets::glossary_words(ui, theme, t_marked("construction.page.rail_intro"), theme.font_size_small, theme.text_muted());
            if ui.button(t("construction.page.rail_add_node")).hint("construction.page.rail_add_node_hint").clicked() {
                if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                    let pos = (h.width * 0.5, h.depth * 0.5);
                    h.add_rail_node(pos);
                }
            }
            let mut rm_node: Option<u32> = None;
            for i in 0..nn {
                let id = zone_body(&state.build.ship_structure, state.build.construction_zone).unwrap().rail_nodes[i].id;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tf("construction.page.node_name", &[("id", &id)])).size(theme.font_size_small).color(theme.text_secondary()));
                    if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        let p = &mut h.rail_nodes[i].pos;
                        ui.add(egui::DragValue::new(&mut p.0).speed(0.25).prefix("x ").suffix(" m")).hint("construction.page.axis_x_hint");
                        ui.add(egui::DragValue::new(&mut p.1).speed(0.25).prefix("z ").suffix(" m")).hint("construction.page.axis_z_hint");
                    }
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.rail_remove_node_hint").clicked() {
                        rm_node = Some(id);
                    }
                });
            }
            if let Some(id) = rm_node {
                if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                    h.remove_rail_node(id);
                }
            }
            if nn >= 2 {
                ui.separator();
                let ids: Vec<u32> = zone_body(&state.build.ship_structure, state.build.construction_zone).unwrap().rail_nodes.iter().map(|n| n.id).collect();
                if !ids.contains(&state.build.rail_edge_from) {
                    state.build.rail_edge_from = ids[0];
                }
                if !ids.contains(&state.build.rail_edge_to) {
                    state.build.rail_edge_to = ids[1];
                }
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("rail_from").width(54.0).selected_text(tf("construction.page.node_name", &[("id", &state.build.rail_edge_from)])).show_ui(ui, |ui| {
                        for id in &ids { ui.selectable_value(&mut state.build.rail_edge_from, *id, tf("construction.page.node_name", &[("id", id)])).hint("construction.page.node_option_hint"); }
                    }).response.hint("construction.page.rail_from_hint");
                    ui.label("->");
                    egui::ComboBox::from_id_salt("rail_to").width(54.0).selected_text(tf("construction.page.node_name", &[("id", &state.build.rail_edge_to)])).show_ui(ui, |ui| {
                        for id in &ids { ui.selectable_value(&mut state.build.rail_edge_to, *id, tf("construction.page.node_name", &[("id", id)])).hint("construction.page.node_option_hint"); }
                    }).response.hint("construction.page.rail_to_hint");
                    if ui.button(t("construction.page.rail_add")).hint("construction.page.rail_add_hint").clicked() {
                        if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                            h.add_rail_edge(state.build.rail_edge_from, state.build.rail_edge_to);
                        }
                    }
                });
            }
            let mut rm_edge: Option<usize> = None;
            let ne_now = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or(0, |h| h.rail_edges.len());
            for i in 0..ne_now {
                let Some((f, t)) = zone_body(&state.build.ship_structure, state.build.construction_zone).and_then(|h| h.rail_edges.get(i)).map(|e| (e.from, e.to)) else {
                    break;
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tf("construction.page.edge_name", &[("from", &f), ("to", &t)])).size(theme.font_size_small).color(theme.text_secondary()));
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.rail_remove_edge_hint").clicked() {
                        rm_edge = Some(i);
                    }
                });
            }
            if let Some(i) = rm_edge {
                if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                    h.remove_rail_edge(i);
                }
            }
        });
}

fn draw_roads_editor(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (nn, ne) = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or((0, 0), |h| (h.road_nodes.len(), h.road_edges.len()));
    let mut changed = false;
    // Default the class picker to the first road type.
    if state.build.construction_road_class.is_empty() {
        if let Some(rt) = humanity_ship::structure::road_types().first() {
            state.build.construction_road_class = rt.id.clone();
        }
    }
    egui::CollapsingHeader::new(RichText::new(tf("construction.page.roads_title", &[("nodes", &nn), ("edges", &ne)])).strong().color(theme.text_primary()))
        .id_salt("hs_roads_sec")
        .default_open(false)
        .show(ui, |ui| {
            crate::gui::widgets::glossary_words(ui, theme, t_marked("construction.page.roads_intro"), theme.font_size_small, theme.text_muted());
            // Add a node at the home centre (drag it from there, or set x/z below).
            if ui.button(t("construction.page.roads_add_node")).hint("construction.page.roads_add_node_hint").clicked() {
                if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                    let id = h.unique_road_node_id();
                    let pos = (h.width * 0.5, h.depth * 0.5);
                    h.road_nodes.push(humanity_ship::home_structure::RoadNode { id, pos });
                    changed = true;
                }
            }
            // Node list: id + x/z drag + remove.
            let mut rm_node: Option<u32> = None;
            for i in 0..nn {
                let id = zone_body(&state.build.ship_structure, state.build.construction_zone).unwrap().road_nodes[i].id;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tf("construction.page.node_name", &[("id", &id)])).size(theme.font_size_small).color(theme.text_secondary()));
                    if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        let p = &mut h.road_nodes[i].pos;
                        changed |= ui.add(egui::DragValue::new(&mut p.0).speed(0.25).prefix("x ").suffix(" m")).hint("construction.page.axis_x_hint").changed();
                        changed |= ui.add(egui::DragValue::new(&mut p.1).speed(0.25).prefix("z ").suffix(" m")).hint("construction.page.axis_z_hint").changed();
                    }
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.road_node_remove_hint").clicked() {
                        rm_node = Some(id);
                    }
                });
            }
            if let Some(id) = rm_node {
                if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                    h.remove_road_node(id);
                }
                changed = true;
            }
            // Add-edge form: from/to node + class + width.
            if nn >= 2 {
                ui.separator();
                ui.horizontal(|ui| {
                    let ids: Vec<u32> = zone_body(&state.build.ship_structure, state.build.construction_zone).map(|h| h.road_nodes.iter().map(|n| n.id).collect()).unwrap_or_default();
                    egui::ComboBox::from_id_salt("road_from").selected_text(tf("construction.page.node_from", &[("id", &state.build.construction_road_from)]))
                        .show_ui(ui, |ui| { for id in &ids { ui.selectable_value(&mut state.build.construction_road_from, *id, tf("construction.page.node_name", &[("id", id)])).hint("construction.page.node_option_hint"); } })
                        .response.hint("construction.page.roads_from_hint");
                    egui::ComboBox::from_id_salt("road_to").selected_text(tf("construction.page.node_to", &[("id", &state.build.construction_road_to)]))
                        .show_ui(ui, |ui| { for id in &ids { ui.selectable_value(&mut state.build.construction_road_to, *id, tf("construction.page.node_name", &[("id", id)])).hint("construction.page.node_option_hint"); } })
                        .response.hint("construction.page.roads_to_hint");
                });
                ui.horizontal(|ui| {
                    // The picked class by its label (the data's words), its id when the data lacks it.
                    let class_txt = humanity_ship::structure::road_type(&state.build.construction_road_class)
                        .map_or_else(|| state.build.construction_road_class.clone(), |rt| rt.label.clone());
                    egui::ComboBox::from_id_salt("road_class").selected_text(class_txt)
                        .show_ui(ui, |ui| {
                            for rt in humanity_ship::structure::road_types() {
                                ui.selectable_value(&mut state.build.construction_road_class, rt.id.clone(), rt.label.clone()).hint("construction.page.roads_class_option_hint");
                            }
                        })
                        .response
                        .hint("construction.page.roads_class_hint");
                    ui.add(egui::DragValue::new(&mut state.build.construction_road_width).speed(0.25).range(0.5..=30.0).prefix(t("construction.page.width_prefix")).suffix(" m")).hint("construction.page.roads_width_hint");
                    if ui.button(t("construction.page.roads_add_edge")).hint("construction.page.roads_add_edge_hint").clicked() {
                        let (f, t, cls, w) = (state.build.construction_road_from, state.build.construction_road_to, state.build.construction_road_class.clone(), state.build.construction_road_width);
                        if f != t {
                            if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                                if h.road_node_pos(f).is_some() && h.road_node_pos(t).is_some() {
                                    h.road_edges.push(humanity_ship::home_structure::RoadEdge { from: f, to: t, class: cls, width: w });
                                    changed = true;
                                }
                            }
                        }
                    }
                });
            }
            // Edge list + remove. Re-read the count: a node removal above may have PRUNED edges this
            // same frame, so the captured `ne` is stale -- indexing it would panic. (v0.586 fix)
            let mut rm_edge: Option<usize> = None;
            let ne_now = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or(0, |h| h.road_edges.len());
            for i in 0..ne_now {
                let Some((f, t, cls)) = zone_body(&state.build.ship_structure, state.build.construction_zone)
                    .and_then(|h| h.road_edges.get(i))
                    .map(|e| (e.from, e.to, e.class.clone()))
                else {
                    break;
                };
                ui.horizontal(|ui| {
                    // The class by its label (the data's words), its id when the data lacks it.
                    let cls_txt = humanity_ship::structure::road_type(&cls).map_or_else(|| cls.clone(), |rt| rt.label.clone());
                    ui.label(RichText::new(format!("{}  {cls_txt}", tf("construction.page.edge_name", &[("from", &f), ("to", &t)]))).size(theme.font_size_small).color(theme.text_secondary()));
                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.roads_remove_edge_hint").clicked() {
                        rm_edge = Some(i);
                    }
                });
            }
            if let Some(i) = rm_edge {
                if let Some(h) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                    if i < h.road_edges.len() {
                        h.road_edges.remove(i);
                    }
                }
                changed = true;
            }
        });
    if changed {
        state.build.construction_structure_dirty = true;
    }
}

/// Right-panel detail for a selected ROAD-graph node (v0.597): its id, editable x/z position, how
/// many road edges connect here, and Remove. Edits flag the home dirty so the mesh rebuilds live.
fn draw_road_node_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let id = match state.build.construction_road_node_selected {
        Some(i) => i,
        None => return,
    };
    let mut changed = false;
    let mut deselect = false;
    let edges = zone_body(&state.build.ship_structure, state.build.construction_zone).map_or(0, |h| h.road_edges.iter().filter(|e| e.from == id || e.to == id).count());
    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
        if let Some(idx) = hs.road_nodes.iter().position(|n| n.id == id) {
            ui.label(RichText::new(tf("construction.page.road_node_title", &[("id", &id)])).strong().size(theme.font_size_body).color(theme.text_primary()));
            ui.label(RichText::new(tn("construction.page.road_node_edges", edges as i64, &[])).size(theme.font_size_small).color(theme.text_muted()));
            ui.add_space(theme.spacing_xs);
            let p = &mut hs.road_nodes[idx].pos;
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("construction.page.position_label")).size(theme.font_size_small).color(theme.text_muted()));
                changed |= ui.add(egui::DragValue::new(&mut p.0).speed(0.25).prefix("x ").suffix(" m")).hint("construction.page.axis_x_hint").changed();
                changed |= ui.add(egui::DragValue::new(&mut p.1).speed(0.25).prefix("z ").suffix(" m")).hint("construction.page.axis_z_hint").changed();
            });
            ui.add_space(theme.spacing_sm);
            if ui.button(RichText::new(t("construction.page.remove")).color(theme.danger())).hint("construction.page.road_node_remove_hint").clicked() {
                hs.remove_road_node(id);
                deselect = true;
                changed = true;
            }
        } else {
            deselect = true; // stale id -- the node was removed
        }
    }
    if deselect {
        state.build.construction_road_node_selected = None;
    }
    if changed {
        state.build.construction_structure_dirty = true;
    }
}

/// Right-panel detail for a ZONE selected by clicking its box in the 3D view (v0.634): type + purpose,
/// editable origin/size, Duplicate, Remove, Deselect. Zones render live, so edits show immediately.
fn draw_zone_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let id = match &state.build.construction_zone_selected {
        Some(i) => i.clone(),
        None => return,
    };
    let z = zone_body(&state.build.ship_structure, state.build.construction_zone).and_then(|hs| hs.zones.iter().find(|z| z.id == id).cloned());
    let z = match z {
        Some(z) => z,
        None => {
            state.build.construction_zone_selected = None; // the zone was removed out from under the selection
            return;
        }
    };
    let c = humanity_ship::structure::zone_type(&z.type_id).map(|t| t.color).unwrap_or((0.6, 0.6, 0.6));
    let col = egui::Color32::from_rgb((c.0 * 255.0) as u8, (c.1 * 255.0) as u8, (c.2 * 255.0) as u8);
    ui.label(RichText::new(zone_label(&z.type_id)).strong().size(theme.font_size_body).color(col));
    ui.label(RichText::new(tf("construction.page.zone_id", &[("id", &id)])).size(theme.font_size_small).color(theme.text_muted()));
    if let Some(zt) = humanity_ship::structure::zone_type(&z.type_id) {
        ui.label(RichText::new(&zt.purpose).size(theme.font_size_small).color(theme.text_muted()));
    }
    // ROOM TYPE (room-identity increment): which data/rooms.ron entry the room this zone covers
    // takes its FUNCTION from (purpose, walk-up actions, access). "(none)" = the room is named
    // after the zone but has no function. The picker lists the registry keys the editor loaded on
    // entry (GUI-first: no data file edit needed to give a room a job), and the lines under it
    // show exactly what the pick resolves to, so a typo'd key is visible here, not just in the log.
    let mut new_room_type: Option<Option<String>> = None;
    let current_rt = z.room_type.clone().unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.page.zone_room_type")).size(theme.font_size_small).color(theme.text_muted()));
        let shown = if current_rt.is_empty() { t("construction.page.zone_room_type_none").to_string() } else { state.build.room_type_registry.name(&current_rt) };
        egui::ComboBox::from_id_salt("zone_room_type").width(160.0).selected_text(shown).show_ui(ui, |ui| {
            if ui.selectable_label(current_rt.is_empty(), t("construction.page.zone_room_type_none")).hint("construction.page.zone_room_type_none_hint").clicked() {
                new_room_type = Some(None);
            }
            for k in &state.build.construction_room_types {
                if ui.selectable_label(&current_rt == k, state.build.room_type_registry.name(k)).hint("construction.page.zone_room_type_option_hint").clicked() {
                    new_room_type = Some(Some(k.clone()));
                }
            }
        }).response.hint("construction.page.zone_room_type_hint");
    });
    if !current_rt.is_empty() {
        match state.build.room_type_registry.types.get(&current_rt) {
            Some(def) => {
                ui.label(RichText::new(&def.purpose).size(theme.font_size_small).color(theme.text_muted()));
                // The same join the HUD uses, through the GUI entry point on the structure.
                let actions: Vec<String> = zone_body(&state.build.ship_structure, state.build.construction_zone)
                    .map(|hs| hs.room_actions_for(&id, &state.build.room_type_registry))
                    .unwrap_or_default()
                    .iter()
                    .map(|a| state.build.room_type_registry.action_label(a))
                    .collect();
                if !actions.is_empty() {
                    ui.label(RichText::new(tf("construction.page.zone_here", &[("actions", &actions.join("  /  "))])).size(theme.font_size_small).color(theme.text_muted()));
                }
            }
            None => {
                ui.label(
                    RichText::new(tf("construction.page.zone_room_type_unknown", &[("key", &current_rt)]))
                        .size(theme.font_size_small)
                        .color(theme.warning()),
                );
            }
        }
    }
    // The room's finish (room finishes rung 1): its skirting, crown and trim material.
    finishes::zone_finish_controls(ui, theme, state, &id);
    let (mut o, mut s, mut ch) = (z.origin, z.size, false);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.page.corner_label")).size(theme.font_size_small).color(theme.text_muted()));
        ch |= ui.add(egui::DragValue::new(&mut o.0).speed(0.5).prefix("x ").suffix(" m")).hint("construction.page.axis_x_hint").changed();
        ch |= ui.add(egui::DragValue::new(&mut o.1).speed(0.5).prefix("y ").suffix(" m")).hint("construction.page.axis_y_hint").changed();
        ch |= ui.add(egui::DragValue::new(&mut o.2).speed(0.5).prefix("z ").suffix(" m")).hint("construction.page.axis_z_hint").changed();
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.page.size_label")).size(theme.font_size_small).color(theme.text_muted()));
        ch |= ui.add(egui::DragValue::new(&mut s.0).speed(0.5).prefix(t("construction.page.width_prefix")).range(1.0..=400.0)).hint("construction.page.zone_width_hint").changed();
        ch |= ui.add(egui::DragValue::new(&mut s.1).speed(0.5).prefix(t("construction.page.height_prefix")).range(1.0..=100.0)).hint("construction.page.zone_height_hint").changed();
        ch |= ui.add(egui::DragValue::new(&mut s.2).speed(0.5).prefix(t("construction.page.depth_prefix")).range(1.0..=400.0)).hint("construction.page.zone_depth_hint").changed();
    });
    ui.add_space(theme.spacing_xs);
    let (mut dup, mut rem, mut deselect) = (false, false, false);
    ui.horizontal(|ui| {
        if crate::gui::widgets::touch::small_button(ui, t("construction.page.zone_duplicate")).hint("construction.page.zone_duplicate_hint").clicked() {
            dup = true;
        }
        if ui.button(RichText::new(t("construction.page.remove")).color(theme.danger())).hint("construction.page.zone_remove_hint").clicked() {
            rem = true;
        }
        if crate::gui::widgets::touch::small_button(ui, t("construction.page.deselect")).hint("construction.page.zone_deselect_hint").clicked() {
            deselect = true;
        }
    });
    let mut new_sel: Option<Option<String>> = None;
    let room_type_changed = new_room_type.is_some();
    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
        if ch || room_type_changed {
            if let Some(zz) = hs.zones.iter_mut().find(|z| z.id == id) {
                zz.origin = o;
                zz.size = s;
                if let Some(rt) = new_room_type.take() {
                    zz.room_type = rt;
                }
            }
        }
        if dup {
            new_sel = Some(hs.duplicate_zone(&id));
        }
        if rem {
            hs.remove_zone(&id);
            new_sel = Some(None);
        }
    }
    if let Some(sel) = new_sel {
        state.build.construction_zone_selected = sel;
    }
    if deselect {
        state.build.construction_zone_selected = None;
    }
    // A room_type change re-joins the detected rooms to rooms.ron (the HUD's "you are in" name
    // + actions), which happens in the structure rebuild; flag it so the change shows at once.
    if room_type_changed {
        state.build.construction_structure_dirty = true;
    }
}

/// Right-panel detail for a selected CONDUIT-graph (pipe) node (v0.597): id, editable x/y/z, kind,
/// connected-edge count, Remove. Edits flag the machines dirty so the routing rebuilds.
fn draw_conduit_node_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_ship::machines::ConduitEnd;
    let id = match &state.build.construction_conduit_node_selected {
        Some(i) => i.clone(),
        None => return,
    };
    let mut changed = false;
    let mut deselect = false;
    let touches = |e: &humanity_ship::machines::ConduitEdge| {
        matches!(&e.from, ConduitEnd::Node(n) if *n == id) || matches!(&e.to, ConduitEnd::Node(n) if *n == id)
    };
    let edges = state.homes.home_machines.as_ref().map_or(0, |h| h.conduit_edges.iter().filter(|e| touches(e)).count());
    if let Some(h) = state.homes.home_machines.as_mut() {
        if let Some(cn) = h.conduit_nodes.iter_mut().find(|n| n.id == id) {
            ui.label(RichText::new(tf("construction.page.pipe_node_title", &[("id", &id)])).strong().size(theme.font_size_body).color(theme.text_primary()));
            let kind_txt = if cn.kind.is_empty() { t("construction.page.pipe_node_kind_any") } else { kind_word(&cn.kind) };
            ui.label(RichText::new(tn("construction.page.pipe_node_kind", edges as i64, &[("kind", &kind_txt)]))
                .size(theme.font_size_small).color(theme.text_muted()));
            ui.add_space(theme.spacing_xs);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("construction.page.position_label")).size(theme.font_size_small).color(theme.text_muted()));
                changed |= ui.add(egui::DragValue::new(&mut cn.pos.0).speed(0.2).prefix("x ").suffix(" m")).hint("construction.page.axis_x_hint").changed();
                changed |= ui.add(egui::DragValue::new(&mut cn.pos.1).speed(0.2).prefix("y ").suffix(" m")).hint("construction.page.axis_y_hint").changed();
                changed |= ui.add(egui::DragValue::new(&mut cn.pos.2).speed(0.2).prefix("z ").suffix(" m")).hint("construction.page.axis_z_hint").changed();
            });
            // TIER (v0.632): main / sub / subsub -- the trunk hierarchy. A main line is the spine a
            // residential block ties into; subs branch off it; subsubs reach fixtures.
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("construction.page.pipe_node_tier")).size(theme.font_size_small).color(theme.text_muted()));
                // (tier, words, hint key): the tiers are the code's three, not data.
                for (tier, lbl, hint_key) in [
                    (0u8, t("construction.page.tier_main"), "construction.page.tier_main_hint"),
                    (1, t("construction.page.tier_sub"), "construction.page.tier_sub_hint"),
                    (2, t("construction.page.tier_subsub"), "construction.page.tier_subsub_hint"),
                ] {
                    if ui.selectable_label(cn.tier == tier, lbl).hint(hint_key).clicked() {
                        cn.tier = tier;
                        changed = true;
                    }
                }
            });
            // SERVICE ENTRANCE / GRID TIE (v0.632): mark this node as the home's connection to the
            // external mothership/fleet grid (rendered distinctly; foundation for the grid hierarchy).
            let mut gt = cn.grid_tie;
            if ui.checkbox(&mut gt, t("construction.page.pipe_node_grid_tie")).hint("construction.page.pipe_node_grid_tie_hint").changed() {
                cn.grid_tie = gt;
                changed = true;
            }
            ui.add_space(theme.spacing_sm);
            if ui.button(RichText::new(t("construction.page.remove")).color(theme.danger())).hint("construction.page.conduit_remove_node_hint").clicked() {
                h.remove_conduit_node(&id);
                deselect = true;
                changed = true;
            }
        } else {
            deselect = true; // stale id
        }
    }
    if deselect {
        state.build.construction_conduit_node_selected = None;
    }
    if changed {
        state.build.construction_machines_dirty = true;
    }
}

/// Right-panel detail for a PIPE/WIRE selected by clicking it in the 3D view (v0.626). Shows the wire's
/// utility + endpoints and a Remove button, so a connection is a first-class editable object like a wall.
fn draw_connection_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some((from, to)) = state.build.construction_connection_selected.clone() else {
        return;
    };
    let kind = state
        .homes.home_machines
        .as_ref()
        .and_then(|h| {
            h.connections
                .iter()
                .find(|c| (c.from == from && c.to == to) || (c.from == to && c.to == from))
                .map(|c| c.kind.clone())
        })
        .unwrap_or_default();
    if kind.is_empty() {
        // The connection vanished (e.g. an endpoint was deleted) -- drop the stale selection.
        state.build.construction_connection_selected = None;
        return;
    }
    ui.label(RichText::new(t("construction.page.connection_title")).strong().size(theme.font_size_body).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    legend_label(ui, theme, &kind, legend_mode(state), RichText::new(kind_word(&kind).to_uppercase()).strong());
    ui.label(RichText::new(format!("{from}  ->  {to}")).size(theme.font_size_small).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
    ui.horizontal(|ui| {
        if ui.button(RichText::new(t("construction.page.remove")).color(theme.danger())).hint("construction.page.connection_remove_hint").clicked() {
            if let Some(h) = state.homes.home_machines.as_mut() {
                h.remove_connection_between(&from, &to);
            }
            state.build.construction_connection_selected = None;
            state.build.construction_machines_dirty = true;
        }
        if ui.button(t("construction.page.deselect")).hint("construction.page.connection_deselect_hint").clicked() {
            state.build.construction_connection_selected = None;
        }
    });
}

/// The object browser's groups, by their row tag, in the order it lists them. The tags are code
/// (the multi-select keys and the locked and hidden sets hold them); `object_group_word` gives
/// each one's words.
const OBJECT_GROUPS: [&str; 7] = ["Wall", "Floor", "Struct", "Machine", "Light", "Road", "Pipe"];

/// The words for an object-browser group by its row tag; an unknown tag shows as itself.
fn object_group_word(tag: &str) -> &str {
    match tag {
        "Wall" => t("construction.page.group_walls"),
        "Floor" => t("construction.page.group_floors"),
        "Struct" => t("construction.page.group_structures"),
        "Machine" => t("construction.page.group_machines"),
        "Light" => t("construction.page.group_lights"),
        "Road" => t("construction.page.group_road_nodes"),
        "Pipe" => t("construction.page.group_pipe_nodes"),
        other => other,
    }
}

/// Unified single-line OBJECT BROWSER (v0.596): every placed object -- walls, structures, machines,
/// lights -- as ONE consistent row "[type] name (x,z) [x]". Click selects it (its full detail shows
/// on the RIGHT panel, where the editing lives); double-click snaps the camera to it; [x] removes it.
/// Replaces the per-category list widgets so the left panel reads consistently (operator: "single line
/// per object, unify the styling, click pulls up the detail on the right"). Snapshot-then-apply so the
/// borrow on the home ends before any mutation; egui delivers one click per frame, so the single
/// pending action is index-safe even though removes shift indices.
fn draw_object_browser(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    #[derive(Clone)]
    enum Key {
        Wall(usize),
        Structure(usize),
        Light(usize),
        Machine(String),
        RoadNode(u32),
        ConduitNode(String),
        /// A floor slab (increment 7): index into the body's `floors`.
        Slab(usize),
    }
    struct Row {
        tag: &'static str,
        key: Key,
        name: String,
        pos: (f32, f32, f32),
        selected: bool,
        /// Whether the [x] remove affordance applies -- false for ARRAY-derived machines (not a direct
        /// instance; you edit the array, mirroring draw_machine_detail's is_direct gate). (v0.596)
        removable: bool,
        /// On/off state for a LIGHT row (v0.597): Some(on) shows a checkbox that toggles power; None
        /// for everything else. Clicking the NAME selects (the buggy "click name toggles" is gone now
        /// the light gets a dedicated checkbox, per the operator).
        on: Option<bool>,
        /// Where a double-click flies the camera, in SHIP metres: `pos` is zone-local (the walls,
        /// lights and so on of the zone being edited; a machine in its own zone since increment
        /// 1a), so this adds that zone's origin. A conduit node is already in ship metres.
        at: (f32, f32, f32),
    }
    let short = |s: &str| -> String {
        let p: Vec<&str> = s.split('_').collect();
        if p.len() >= 2 { format!("{}_{}", p[p.len() - 2], p[p.len() - 1]) } else { s.to_string() }
    };
    let mut rows: Vec<Row> = Vec::new();
    // The edited zone's origin, for the rows below whose positions are local to it.
    let zo = humanity_ship::ship_structure::zone_origin(&state.build.ship_structure, state.build.construction_zone);
    let world = |p: (f32, f32, f32), o: glam::Vec3| (p.0 + o.x, p.1 + o.y, p.2 + o.z);
    if let Some(hs) = zone_body(&state.build.ship_structure, state.build.construction_zone) {
        for (i, w) in hs.walls.iter().enumerate() {
            rows.push(Row {
                tag: "Wall",
                key: Key::Wall(i),
                name: tf("construction.page.wall_name", &[("n", &(i + 1))]),
                pos: ((w.a.0 + w.b.0) * 0.5, hs.height * 0.5, (w.a.1 + w.b.1) * 0.5),
                selected: state.build.construction_wall_selected == Some(i),
                removable: true,
                on: None,
                at: world(((w.a.0 + w.b.0) * 0.5, hs.height * 0.5, (w.a.1 + w.b.1) * 0.5), zo),
            });
        }
        for (i, ps) in hs.structures.iter().enumerate() {
            let name = humanity_ship::structure::structure_type(&ps.type_id)
                .map(|t| t.label.clone())
                .unwrap_or_else(|| ps.type_id.clone());
            rows.push(Row { tag: "Struct", key: Key::Structure(i), name, pos: ps.pos, selected: state.build.construction_structure_selected == Some(i), removable: true, on: None, at: world(ps.pos, zo) });
        }
        for (i, l) in hs.lights.iter().enumerate() {
            let name = crate::renderer::light::light_type(&l.type_id)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| l.type_id.clone());
            rows.push(Row { tag: "Light", key: Key::Light(i), name, pos: l.pos, selected: state.build.construction_light_selected == Some(i), removable: true, on: Some(l.on), at: world(l.pos, zo) });
        }
        for n in &hs.road_nodes {
            rows.push(Row { tag: "Road", key: Key::RoadNode(n.id), name: tf("construction.page.road_node_name", &[("id", &n.id)]), pos: (n.pos.0, 0.0, n.pos.1), selected: state.build.construction_road_node_selected == Some(n.id), removable: true, on: None, at: world((n.pos.0, 0.0, n.pos.1), zo) });
        }
        // Floor slabs (increment 7), each named with the storey it is the floor of.
        for (i, s) in hs.floors.iter().enumerate() {
            let (x0, z0, x1, z1) = s.rect();
            let c = ((x0 + x1) * 0.5, s.top, (z0 + z1) * 0.5);
            let name = format!("{}, {}", humanity_ship::storey_edits::slab_name(i, s), humanity_ship::storey_edits::storey_name(hs.storey_of_y(s.top)).to_lowercase());
            rows.push(Row { tag: "Floor", key: Key::Slab(i), name, pos: c, selected: state.build.construction_storeys.slab_selected == Some(i), removable: true, on: None, at: world(c, zo) });
        }
    }
    if let Some(h) = state.homes.home_machines.as_ref() {
        // DIRECT instances can be removed; ARRAY-derived ones (from all_instances() but not in
        // `instances`) are edited via their array, so they get no [x] (matches draw_machine_detail).
        let direct: std::collections::HashSet<String> = h.instances.iter().map(|m| m.id.clone()).collect();
        // Outside the Dev mode the ship's machines are not listed: they are read-only there
        // (`MachineHome::is_locked`; only a Dev save writes their file).
        let locked = h.locked_ids();
        for inst in h.all_instances() {
            if locked.contains(&inst.id) {
                continue;
            }
            let selected = state.build.construction_machine_selected.as_deref() == Some(inst.id.as_str());
            let removable = direct.contains(&inst.id);
            let mo = state.build.ship_structure.as_ref().map_or(glam::Vec3::ZERO, |s| s.machine_zone_origin(&inst.zone));
            rows.push(Row { tag: "Machine", key: Key::Machine(inst.id.clone()), name: short(&inst.machine), pos: inst.offset, selected, removable, on: None, at: world(inst.offset, mo) });
        }
        for cn in &h.conduit_nodes {
            if h.ship_part.locked && h.ship_part.conduit_nodes.contains(&cn.id) {
                continue; // the ship's node, read-only outside the Dev mode
            }
            let selected = state.build.construction_conduit_node_selected.as_deref() == Some(cn.id.as_str());
            rows.push(Row { tag: "Pipe", key: Key::ConduitNode(cn.id.clone()), name: tf("construction.page.pipe_node_name", &[("id", &cn.id)]), pos: cn.pos, selected, removable: true, on: None, at: cn.pos });
        }
    }
    let total = rows.len();
    // Stable "tag:id" key for the multi-select set (v0.612). Index-based for wall/struct/light (resolved
    // at delete time, descending, to dodge shift bugs); id-based for machines + nodes.
    fn key_str(k: &Key) -> String {
        match k {
            Key::Wall(i) => format!("Wall:{i}"),
            Key::Structure(i) => format!("Struct:{i}"),
            Key::Light(i) => format!("Light:{i}"),
            Key::Machine(id) => format!("Machine:{id}"),
            Key::RoadNode(id) => format!("Road:{id}"),
            Key::ConduitNode(id) => format!("Pipe:{id}"),
            Key::Slab(i) => format!("Floor:{i}"),
        }
    }
    // Snapshot the multi-set + locked/hidden-types so the row loop can read them without borrowing state.
    let multi = state.build.construction_multi.clone();
    let locked_types = state.build.construction_locked_types.clone();
    let hidden_types = state.build.construction_hidden_types.clone();
    enum Act {
        Select(Key),
        ToggleMulti(String),
        Focus((f32, f32, f32)),
        Remove(Key),
        ToggleLight(usize),
        DeleteMulti,
        NudgeMulti(f32, f32),
        ClearMulti,
        ToggleLock(String),
        UnlockAll,
        ToggleHidden(String),
    }
    let mut act: Option<Act> = None;
    egui::CollapsingHeader::new(RichText::new(tf("construction.page.objects_title", &[("n", &total)])).strong().color(theme.text_primary()))
        .id_salt("hs_object_browser")
        .default_open(true)
        .show(ui, |ui| {
            ui.label(RichText::new(t("construction.page.objects_intro"))
                .size(theme.font_size_small).color(theme.text_muted()));
            // LOCKED-TYPES banner (v0.623): a locked type can't be picked in the viewport, which reads
            // as "I can't click my machines any more" if you forgot a lock was on. Make it loud + one
            // click to clear, so a stray lock is never an invisible footgun.
            if !locked_types.is_empty() {
                // Each locked type by its group's words (the set holds the row tags, which are code).
                let mut names: Vec<&str> = locked_types.iter().map(|s| object_group_word(s)).collect();
                names.sort_unstable();
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tf("construction.page.objects_locked", &[("types", &names.join(", "))]))
                        .size(theme.font_size_small).strong().color(theme.warning()));
                    if crate::gui::widgets::touch::small_button(ui, t("construction.page.objects_unlock_all")).hint("construction.page.objects_unlock_all_hint").clicked() {
                        act = Some(Act::UnlockAll);
                    }
                });
            }
            // Group-action bar (v0.612): appears whenever the multi-select set is non-empty.
            if !multi.is_empty() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tn("construction.page.objects_selected", multi.len() as i64, &[])).strong().color(theme.accent()));
                    if crate::gui::widgets::touch::small_button(ui, t("common.delete")).hint("construction.page.objects_delete_hint").clicked() {
                        act = Some(Act::DeleteMulti);
                    }
                    if crate::gui::widgets::touch::small_button(ui, t("construction.page.objects_clear")).hint("construction.page.objects_clear_hint").clicked() {
                        act = Some(Act::ClearMulti);
                    }
                });
                // Nudge the whole set on the floor by 0.5 m (keeps each object's height/Y). The
                // buttons name the axis and its direction, the same in every language.
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("construction.page.objects_nudge")).size(theme.font_size_small).color(theme.text_muted()));
                    if crate::gui::widgets::touch::small_button(ui, "-X").hint("construction.page.nudge_minus_x_hint").clicked() { act = Some(Act::NudgeMulti(-0.5, 0.0)); }
                    if crate::gui::widgets::touch::small_button(ui, "+X").hint("construction.page.nudge_plus_x_hint").clicked() { act = Some(Act::NudgeMulti(0.5, 0.0)); }
                    if crate::gui::widgets::touch::small_button(ui, "-Z").hint("construction.page.nudge_minus_z_hint").clicked() { act = Some(Act::NudgeMulti(0.0, -0.5)); }
                    if crate::gui::widgets::touch::small_button(ui, "+Z").hint("construction.page.nudge_plus_z_hint").clicked() { act = Some(Act::NudgeMulti(0.0, 0.5)); }
                });
            }
            // Filter comes from the box at the TOP of the left panel (v0.603). NO inner scroll area --
            // the left panel's single scrollbar handles overflow (nested scroll is confusing, operator).
            let filter = state.build.construction_object_filter.to_lowercase();
            {
                // Group rows by type into collapsible sub-headers, in a stable order. (v0.598)
                for tag in OBJECT_GROUPS {
                    let plural = object_group_word(tag);
                    let group: Vec<&Row> = rows.iter()
                        .filter(|r| r.tag == tag && (filter.is_empty() || r.name.to_lowercase().contains(filter.as_str())))
                        .collect();
                    if group.is_empty() {
                        continue;
                    }
                    // Auto-open while filtering, or when the group is small enough to not dominate.
                    let open = !filter.is_empty() || group.len() <= 12;
                    // FORCE the group open when it holds the current selection, so a selected machine's
                    // row is always reachable -- v0.623, the "I can't click objects in the list" report:
                    // a >12-row Machines group collapses by default and egui then REMEMBERS it collapsed
                    // (id_salt persists), so default_open alone can't reopen it. Some(true) overrides.
                    let force_open = if group.iter().any(|r| r.selected) { Some(true) } else { None };
                    let is_locked = locked_types.contains(tag);
                    let is_hidden = hidden_types.contains(tag);
                    let badge = match (is_locked, is_hidden) {
                        (true, true) => format!("  {}", t("construction.page.badge_locked_hidden")),
                        (true, false) => format!("  {}", t("construction.page.badge_locked")),
                        (false, true) => format!("  {}", t("construction.page.badge_hidden")),
                        (false, false) => String::new(),
                    };
                    let title = format!("{plural} ({}){badge}", group.len());
                    egui::CollapsingHeader::new(RichText::new(title)
                            .color(if is_locked || is_hidden { theme.warning() } else { theme.text_secondary() }))
                        .id_salt(tag)
                        .open(force_open)
                        .default_open(open)
                        .show(ui, |ui| {
                            // Per-type LOCK + HIDE toggles (v0.614/v0.636): a locked type can't be picked
                            // in the viewport; a hidden type's meshes + gizmos are skipped (declutter).
                            ui.horizontal(|ui| {
                                let (lock_words, lock_hint) = if is_locked {
                                    (t("construction.page.objects_unlock_type"), "construction.page.objects_unlock_type_hint")
                                } else {
                                    (t("construction.page.objects_lock_type"), "construction.page.objects_lock_type_hint")
                                };
                                if crate::gui::widgets::touch::small_button(ui, lock_words).hint(lock_hint).clicked() {
                                    act = Some(Act::ToggleLock(tag.to_string()));
                                }
                                let (hide_words, hide_hint) = if is_hidden {
                                    (t("construction.page.objects_show"), "construction.page.objects_show_hint")
                                } else {
                                    (t("construction.page.objects_hide"), "construction.page.objects_hide_hint")
                                };
                                if crate::gui::widgets::touch::small_button(ui, hide_words).hint(hide_hint).clicked() {
                                    act = Some(Act::ToggleHidden(tag.to_string()));
                                }
                            });
                            for row in &group {
                                ui.horizontal(|ui| {
                                    // A LIGHT row gets a dedicated on/off checkbox; clicking it toggles
                                    // power and ONLY that (the name no longer toggles -- operator's fix).
                                    if let (Some(on), Key::Light(i)) = (row.on, &row.key) {
                                        let mut v = on;
                                        if ui.add(egui::Checkbox::without_text(&mut v)).hint("construction.page.objects_light_on_hint").clicked() {
                                            act = Some(Act::ToggleLight(*i));
                                        }
                                    }
                                    let in_multi = multi.contains(&key_str(&row.key));
                                    let txt = format!("{}{}  ({:.0},{:.0})", if in_multi { "* " } else { "" }, row.name, row.pos.0, row.pos.2);
                                    let resp = ui.selectable_label(row.selected || in_multi, RichText::new(txt).size(theme.font_size_small)
                                        .color(if row.selected || in_multi { theme.text_on_accent() } else { theme.text_secondary() }))
                                        .hint("construction.page.objects_row_hint");
                                    if resp.clicked() {
                                        // Ctrl+click toggles multi-select membership; a plain click is the
                                        // usual single-select (which the handler also clears the set on).
                                        if ui.input(|i| i.modifiers.ctrl) {
                                            act = Some(Act::ToggleMulti(key_str(&row.key)));
                                        } else {
                                            act = Some(Act::Select(row.key.clone()));
                                        }
                                    }
                                    if resp.double_clicked() {
                                        act = Some(Act::Focus((row.at.0, row.at.1 + 0.5, row.at.2)));
                                    }
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if row.removable && !is_locked {
                                            if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.objects_remove_hint").clicked() {
                                                act = Some(Act::Remove(row.key.clone()));
                                            }
                                        }
                                    });
                                });
                            }
                        });
                }
            }
        });
    // Apply the single pending action after the borrow on `rows`/home ends.
    let clear_sel = |s: &mut GuiState| {
        s.build.construction_wall_selected = None;
        s.build.construction_structure_selected = None;
        s.build.construction_light_selected = None;
        s.build.construction_machine_selected = None;
        s.build.construction_road_node_selected = None;
        s.build.construction_conduit_node_selected = None;
        s.build.construction_connection_selected = None; // v0.626: a list select drops the pipe highlight
        s.build.construction_zone_selected = None; // v0.634: ... and the zone highlight
        s.build.construction_storeys.slab_selected = None; // increment 7: ... and the floor slab
    };
    match act {
        Some(Act::Select(k)) => {
            clear_sel(state);
            state.build.construction_multi.clear(); // a plain single-select resets the multi-set
            match k {
                Key::Wall(i) => state.build.construction_wall_selected = Some(i),
                Key::Structure(i) => state.build.construction_structure_selected = Some(i),
                Key::Light(i) => state.build.construction_light_selected = Some(i),
                Key::Machine(id) => state.build.construction_machine_selected = Some(id),
                Key::RoadNode(id) => state.build.construction_road_node_selected = Some(id),
                Key::ConduitNode(id) => state.build.construction_conduit_node_selected = Some(id),
                // And works on the storey it is the floor of, so it is in view.
                Key::Slab(i) => storeys::select_slab(state, i),
            }
        }
        Some(Act::ToggleMulti(key)) => {
            if !state.build.construction_multi.remove(&key) {
                state.build.construction_multi.insert(key);
            }
        }
        Some(Act::ClearMulti) => state.build.construction_multi.clear(),
        Some(Act::ToggleLock(tag)) => {
            if !state.build.construction_locked_types.remove(&tag) {
                state.build.construction_locked_types.insert(tag);
            }
        }
        Some(Act::ToggleHidden(tag)) => {
            if !state.build.construction_hidden_types.remove(&tag) {
                state.build.construction_hidden_types.insert(tag);
            }
        }
        Some(Act::UnlockAll) => state.build.construction_locked_types.clear(),
        Some(Act::DeleteMulti) => {
            group_delete(state);
            clear_sel(state);
            state.build.construction_multi.clear();
        }
        Some(Act::NudgeMulti(dx, dz)) => group_nudge(state, dx, dz),
        Some(Act::Focus(p)) => state.build.construction_focus_request = Some(p),
        Some(Act::ToggleLight(i)) => {
            if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                if let Some(l) = hs.lights.get_mut(i) {
                    l.on = !l.on;
                }
            }
            state.build.construction_structure_dirty = true;
        }
        Some(Act::Remove(k)) => {
            match k {
                Key::Wall(i) => {
                    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        if i < hs.walls.len() {
                            hs.walls.remove(i);
                        }
                    }
                    state.build.construction_wall_selected = None;
                    state.build.construction_structure_dirty = true;
                }
                Key::Structure(i) => {
                    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        hs.remove_structure(i); // and every pair naming it
                    }
                    state.build.construction_structure_selected = None;
                    state.build.construction_structure_dirty = true;
                }
                Key::Light(i) => {
                    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        if i < hs.lights.len() {
                            hs.lights.remove(i);
                        }
                    }
                    state.build.construction_light_selected = None;
                    state.build.construction_structure_dirty = true;
                }
                Key::Machine(id) => {
                    if let Some(h) = state.homes.home_machines.as_mut() {
                        h.remove_instance(&id); // prunes connections + conduit edges too (v0.596 fix)
                    }
                    state.build.construction_machine_selected = None;
                    state.build.construction_machines_dirty = true;
                }
                Key::RoadNode(id) => {
                    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
                        hs.remove_road_node(id); // prunes edges touching it
                    }
                    state.build.construction_road_node_selected = None;
                    state.build.construction_structure_dirty = true;
                }
                Key::ConduitNode(id) => {
                    if let Some(h) = state.homes.home_machines.as_mut() {
                        h.remove_conduit_node(&id); // prunes edges touching it
                    }
                    state.build.construction_conduit_node_selected = None;
                    state.build.construction_machines_dirty = true;
                }
                // Its storey goes with it when it was that floor's last slab.
                Key::Slab(i) => storeys::remove_slab_in_editor(state, i),
            }
        }
        None => {}
    }
}

/// Delete every object in the multi-select set (v0.612). Index-keyed types (walls/structures/lights)
/// are removed in DESCENDING index order so earlier removals don't shift later indices; id-keyed types
/// (machines, road/pipe nodes) remove via the pruning helpers (so connections/edges stay consistent).
fn group_delete(state: &mut GuiState) {
    let keys: Vec<String> = state.build.construction_multi.iter().cloned().collect();
    let (mut wall_idx, mut struct_idx, mut light_idx) = (Vec::new(), Vec::new(), Vec::new());
    let (mut machine_ids, mut road_ids, mut pipe_ids) = (Vec::new(), Vec::new(), Vec::new());
    let mut slab_idx: Vec<usize> = Vec::new();
    for k in &keys {
        let Some((tag, rest)) = k.split_once(':') else { continue };
        match tag {
            "Wall" => if let Ok(i) = rest.parse::<usize>() { wall_idx.push(i); },
            "Floor" => if let Ok(i) = rest.parse::<usize>() { slab_idx.push(i); },
            "Struct" => if let Ok(i) = rest.parse::<usize>() { struct_idx.push(i); },
            "Light" => if let Ok(i) = rest.parse::<usize>() { light_idx.push(i); },
            "Machine" => machine_ids.push(rest.to_string()),
            "Road" => if let Ok(i) = rest.parse::<u32>() { road_ids.push(i); },
            "Pipe" => pipe_ids.push(rest.to_string()),
            _ => {}
        }
    }
    let mut struct_dirty = false;
    let mut mach_dirty = false;
    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
        struct_idx.sort_unstable();
        struct_idx.dedup();
        for &i in struct_idx.iter().rev() {
            // Pairs name ids, so taking pieces out leaves every other pair as it was (increment 4).
            hs.remove_structure(i);
        }
        wall_idx.sort_unstable();
        wall_idx.dedup();
        for &i in wall_idx.iter().rev() {
            if i < hs.walls.len() { hs.walls.remove(i); }
        }
        light_idx.sort_unstable();
        light_idx.dedup();
        for &i in light_idx.iter().rev() {
            if i < hs.lights.len() { hs.lights.remove(i); }
        }
        for id in &road_ids { hs.remove_road_node(*id); }
        slab_idx.sort_unstable();
        slab_idx.dedup();
        for &i in slab_idx.iter().rev() {
            humanity_ship::storey_edits::remove_floor_slab(hs, i);
        }
        struct_dirty = !struct_idx.is_empty() || !wall_idx.is_empty() || !light_idx.is_empty() || !road_ids.is_empty() || !slab_idx.is_empty();
    }
    if !slab_idx.is_empty() {
        // The storeys may have gone with their floors: keep the chosen one in range.
        state.build.construction_storeys.slab_selected = None;
        let k = state.build.construction_storeys.chosen;
        storeys::choose_storey(state, k);
    }
    if let Some(h) = state.homes.home_machines.as_mut() {
        for id in &machine_ids { h.remove_instance(id); }
        for id in &pipe_ids { h.remove_conduit_node(id); }
        mach_dirty = !machine_ids.is_empty() || !pipe_ids.is_empty();
    }
    if struct_dirty { state.build.construction_structure_dirty = true; }
    if mach_dirty { state.build.construction_machines_dirty = true; }
}

/// Nudge every object in the multi-select set by (dx, dz) metres on the floor, keeping each object's
/// height (v0.612). Walls move both corners; array-derived machines are skipped (only direct instances
/// can move). Mirrors the per-object drag, just applied to the whole set at once.
fn group_nudge(state: &mut GuiState, dx: f32, dz: f32) {
    let keys: Vec<String> = state.build.construction_multi.iter().cloned().collect();
    let mut struct_dirty = false;
    let mut mach_dirty = false;
    if let Some(hs) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) {
        for k in &keys {
            let Some((tag, rest)) = k.split_once(':') else { continue };
            match tag {
                "Wall" => if let Ok(i) = rest.parse::<usize>() {
                    if let Some(w) = hs.walls.get_mut(i) {
                        w.a.0 += dx; w.a.1 += dz; w.b.0 += dx; w.b.1 += dz;
                        struct_dirty = true;
                    }
                },
                "Struct" => if let Ok(i) = rest.parse::<usize>() {
                    if let Some(s) = hs.structures.get_mut(i) { s.pos.0 += dx; s.pos.2 += dz; struct_dirty = true; }
                },
                "Light" => if let Ok(i) = rest.parse::<usize>() {
                    if let Some(l) = hs.lights.get_mut(i) { l.pos.0 += dx; l.pos.2 += dz; struct_dirty = true; }
                },
                "Floor" => if let Ok(i) = rest.parse::<usize>() {
                    if let Some(s) = hs.floors.get_mut(i) {
                        s.a.0 += dx; s.a.1 += dz; s.b.0 += dx; s.b.1 += dz;
                        struct_dirty = true;
                    }
                },
                "Road" => if let Ok(id) = rest.parse::<u32>() {
                    if let Some(n) = hs.road_nodes.iter_mut().find(|n| n.id == id) { n.pos.0 += dx; n.pos.1 += dz; struct_dirty = true; }
                },
                _ => {}
            }
        }
    }
    if let Some(h) = state.homes.home_machines.as_mut() {
        for k in &keys {
            let Some((tag, rest)) = k.split_once(':') else { continue };
            match tag {
                "Machine" => if let Some(m) = h.instances.iter_mut().find(|m| m.id == rest) {
                    m.offset.0 += dx; m.offset.2 += dz; mach_dirty = true;
                },
                "Pipe" => if let Some(n) = h.conduit_nodes.iter_mut().find(|n| n.id == rest) {
                    n.pos.0 += dx; n.pos.2 += dz; mach_dirty = true;
                },
                _ => {}
            }
        }
    }
    if struct_dirty { state.build.construction_structure_dirty = true; }
    if mach_dirty { state.build.construction_machines_dirty = true; }
}

fn draw_machines_and_connections(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    /// Friendly short label for a machine id: its last two underscore segments (e.g. "tower_2").
    fn label(s: &str) -> String {
        let p: Vec<&str> = s.split('_').collect();
        if p.len() >= 2 { format!("{}_{}", p[p.len() - 2], p[p.len() - 1]) } else { s.to_string() }
    }

    ui.add_space(theme.spacing_sm);

    // Snapshot the placed machines (id, type, room) for the list + the connection combos. Outside
    // the Dev mode the ship's machines are read-only (`MachineHome::is_locked`), so they are not
    // offered as wire ends, and their wires show without a cable picker or a remove button.
    let locked = state.homes.home_machines.as_ref().map(|h| h.locked_ids()).unwrap_or_default();
    let machines: Vec<(String, String, String)> = state
        .homes.home_machines
        .as_ref()
        .map(|h| h.all_instances().into_iter().filter(|i| !locked.contains(&i.id)).map(|i| (i.id, i.machine, i.room)).collect())
        .unwrap_or_default();

    // Machines list REMOVED (v0.597): machines are in the unified Objects browser above now (click
    // a row -> edit on the right). This function keeps only the utility-line connection editor below.
    let _ = &machines; // still used to build the connection-endpoint pickers

    // ── Utility lines / connections (collapsible, grouped by kind, v0.569). The operator wanted
    // "utility lines for gas, liquid, solids, electricity": each kind is its own sub-section.
    let conns: Vec<(String, String, String, Option<String>)> = state
        .homes.home_machines
        .as_ref()
        .map(|h| h.connections.iter().map(|c| (c.from.clone(), c.to.clone(), c.kind.clone(), c.spec.clone())).collect())
        .unwrap_or_default();
    // The electrical cable choices for the per-power-connection picker (v0.615): "auto" + every
    // electrical conduit in the registry (copper AWG ... the room-temp superconductor).
    let cable_choices: Vec<(String, String)> = humanity_core::utilities::conduit_types()
        .iter()
        .filter(|c| c.utility == humanity_core::utilities::Utility::Electricity)
        .map(|c| (c.id.clone(), c.label.clone()))
        .collect();
    // The data-medium choices for the per-data-connection picker (v0.621): ethernet / fibre / WiFi.
    let data_choices: Vec<(String, String)> = humanity_core::utilities::data_media()
        .map(|c| (c.id.clone(), c.label.clone()))
        .collect();
    egui::CollapsingHeader::new(RichText::new(tf("construction.page.lines_title", &[("n", &conns.len())])).strong().color(theme.text_primary()))
        .id_salt("hs_conns_sec")
        .default_open(true)
        .show(ui, |ui| {
            // The wire tool: from -> to + kind + Connect.
            if machines.len() >= 2 {
                if state.homes.home_conn_from.is_empty() {
                    state.homes.home_conn_from = machines[0].0.clone();
                }
                if state.homes.home_conn_to.is_empty() {
                    state.homes.home_conn_to = machines[1].0.clone();
                }
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("hs_conn_from").width(68.0).selected_text(label(&state.homes.home_conn_from)).show_ui(ui, |ui| {
                        for (id, _, _) in &machines {
                            ui.selectable_value(&mut state.homes.home_conn_from, id.clone(), label(id)).hint("construction.page.lines_machine_option_hint");
                        }
                    }).response.hint("construction.page.lines_from_hint");
                    ui.label("->");
                    egui::ComboBox::from_id_salt("hs_conn_to").width(68.0).selected_text(label(&state.homes.home_conn_to)).show_ui(ui, |ui| {
                        for (id, _, _) in &machines {
                            ui.selectable_value(&mut state.homes.home_conn_to, id.clone(), label(id)).hint("construction.page.lines_machine_option_hint");
                        }
                    }).response.hint("construction.page.lines_to_hint");
                });
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("hs_conn_kind").width(82.0).selected_text(kind_word(&state.homes.home_conn_kind).to_string()).show_ui(ui, |ui| {
                        for k in ["water", "power", "data", "greywater", "gas"] {
                            ui.selectable_value(&mut state.homes.home_conn_kind, k.to_string(), kind_word(k)).hint("construction.page.kind_option_hint");
                        }
                    }).response.hint("construction.page.lines_kind_hint");
                    if ui.button(t("construction.page.lines_connect")).hint("construction.page.lines_connect_hint").clicked() {
                        let (from, to, kind) = (state.homes.home_conn_from.clone(), state.homes.home_conn_to.clone(), state.homes.home_conn_kind.clone());
                        if from != to && !from.is_empty() && !to.is_empty() {
                            if let Some(h) = state.homes.home_machines.as_mut() {
                                h.add_connection(&from, &to, &kind);
                            }
                            state.build.construction_machines_dirty = true;
                        }
                    }
                });
            } else {
                ui.label(RichText::new(t("construction.page.lines_need_two")).size(theme.font_size_small).color(theme.text_muted()));
            }

            // Superconductor upgrade (v0.616): the late-game payoff -- swap every power run to the
            // room-temperature superconductor in one click (near-zero loss, huge ampacity, so the
            // Conduits check goes all-green). "Reset to auto" reverts to cheapest-copper auto-sizing.
            // (A future quest gates earning it; the action itself is here now.)
            let power_runs = conns.iter().filter(|(f, t, k, _)| k == "power" && !locked.contains(f) && !locked.contains(t)).count();
            let mut bulk_spec: Option<Option<String>> = None;
            if power_runs > 0 {
                ui.horizontal(|ui| {
                    if ui.button(tn("construction.page.lines_upgrade", power_runs as i64, &[])).hint("construction.page.lines_upgrade_hint").clicked() {
                        bulk_spec = Some(Some("sc_room_temp".to_string()));
                    }
                    if crate::gui::widgets::touch::small_button(ui, t("construction.page.lines_reset_auto")).hint("construction.page.lines_reset_auto_hint").clicked() {
                        bulk_spec = Some(None);
                    }
                });
                if let Some(sp) = bulk_spec {
                    if let Some(h) = state.homes.home_machines.as_mut() {
                        for c in h.connections.iter_mut().filter(|c| c.kind == "power" && !locked.contains(&c.from) && !locked.contains(&c.to)) {
                            c.spec = sp.clone();
                        }
                    }
                    state.build.construction_machines_dirty = true;
                }
            }

            // The existing lines, grouped under a sub-section per utility kind, each removable.
            if conns.is_empty() {
                ui.label(RichText::new(t("construction.page.lines_none")).size(theme.font_size_small).color(theme.text_muted()));
            } else {
                let mut kinds: Vec<String> = conns.iter().map(|(_, _, k, _)| k.clone()).collect();
                kinds.sort();
                kinds.dedup();
                let mut remove_conn: Option<usize> = None;
                // (connection index, new spec) when the operator picks a cable for a power run. (v0.615)
                let mut set_spec: Option<(usize, Option<String>)> = None;
                for k in &kinds {
                    let count = conns.iter().filter(|(_, _, ck, _)| ck == k).count();
                    egui::CollapsingHeader::new(RichText::new(format!("{} ({count})", kind_word(k))).color(theme.text_secondary()))
                        .id_salt(format!("hs_conn_kind_{k}"))
                        .default_open(true)
                        .show(ui, |ui| {
                            for (i, (from, to, kind, spec)) in conns.iter().enumerate() {
                                if kind != k {
                                    continue;
                                }
                                if locked.contains(from) || locked.contains(to) {
                                    // The ship's wire: shown, not edited (only a Dev save writes it).
                                    ui.label(RichText::new(tf("construction.page.lines_ship", &[("from", &label(from)), ("to", &label(to))]))
                                        .size(theme.font_size_small).color(theme.text_muted()));
                                    continue;
                                }
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{} -> {}", label(from), label(to)))
                                        .size(theme.font_size_small).color(theme.text_muted()));
                                    // Per-power-run CABLE picker (v0.615): "auto" (cheapest copper that
                                    // carries the load) or a pinned type. The Conduits buildability check
                                    // validates the choice (over-ampacity / voltage-drop -> warn/fail).
                                    if kind == "power" {
                                        let cur = spec
                                            .as_ref()
                                            .and_then(|id| cable_choices.iter().find(|(cid, _)| cid == id).map(|(_, l)| l.clone()))
                                            .unwrap_or_else(|| t("construction.page.lines_auto").to_string());
                                        egui::ComboBox::from_id_salt(format!("cable_{i}"))
                                            .width(120.0)
                                            .selected_text(cur)
                                            .show_ui(ui, |ui| {
                                                if ui.selectable_label(spec.is_none(), t("construction.page.lines_auto_copper")).hint("construction.page.lines_cable_auto_hint").clicked() {
                                                    set_spec = Some((i, None));
                                                }
                                                for (cid, clabel) in &cable_choices {
                                                    if ui.selectable_label(spec.as_deref() == Some(cid.as_str()), clabel).hint("construction.page.lines_cable_option_hint").clicked() {
                                                        set_spec = Some((i, Some(cid.clone())));
                                                    }
                                                }
                                            })
                                            .response
                                            .hint("construction.page.lines_cable_hint");
                                    } else if kind == "data" {
                                        // Per-data-run MEDIUM picker (v0.621): ethernet / fibre / WiFi.
                                        // The Data-links buildability check sizes each by bandwidth + range.
                                        let cur = spec
                                            .as_ref()
                                            .and_then(|id| data_choices.iter().find(|(cid, _)| cid == id).map(|(_, l)| l.clone()))
                                            .unwrap_or_else(|| t("construction.page.lines_auto").to_string());
                                        egui::ComboBox::from_id_salt(format!("data_{i}"))
                                            .width(120.0)
                                            .selected_text(cur)
                                            .show_ui(ui, |ui| {
                                                if ui.selectable_label(spec.is_none(), t("construction.page.lines_auto_medium")).hint("construction.page.lines_data_auto_hint").clicked() {
                                                    set_spec = Some((i, None));
                                                }
                                                for (cid, clabel) in &data_choices {
                                                    if ui.selectable_label(spec.as_deref() == Some(cid.as_str()), clabel).hint("construction.page.lines_data_option_hint").clicked() {
                                                        set_spec = Some((i, Some(cid.clone())));
                                                    }
                                                }
                                            })
                                            .response
                                            .hint("construction.page.lines_data_hint");
                                    }
                                    if crate::gui::widgets::touch::small_button(ui, "x").hint("construction.page.lines_remove_hint").clicked() {
                                        remove_conn = Some(i);
                                    }
                                });
                            }
                        });
                }
                if let Some((i, sp)) = set_spec {
                    if let Some(h) = state.homes.home_machines.as_mut() {
                        if let Some(c) = h.connections.get_mut(i) {
                            c.spec = sp;
                        }
                    }
                    state.build.construction_machines_dirty = true;
                }
                if let Some(i) = remove_conn {
                    if let Some(h) = state.homes.home_machines.as_mut() {
                        h.remove_connection(i);
                    }
                    state.build.construction_machines_dirty = true;
                }
            }
        });
}

/// The placement palette (v0.527): a game-style footer bar. Category tabs across the top, then a
/// grid of placeable machine types in the selected category -- 10 wide, one row by default,
/// Expand for more. Clicking an item asks to place it (added to the selected room for now; viewport
/// click-to-place is the next step). Data-driven: categories + items come from the catalog.
fn draw_palette(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    // STRUCTURE category first (leftmost -- the operator's "dedicated section to the left of
    // Defense"): walls + stairs/ladders/elevators/teleporters/trains/roads, from structure_types.ron.
    // Then the machine catalog's categories. One palette, two data sources. The Structure category is
    // gated to the new HomeStructure editor (placement needs a HomeStructure) so the legacy room-AABB
    // home never shows a placeable-looking ghost that can't drop. (v0.583)
    let mut categories: Vec<(String, Vec<(String, String)>)> = if state.build.ship_structure.is_some() {
        humanity_ship::structure::palette_categories()
    } else {
        Vec::new()
    };
    // Lights placed like machines (v0.784, operator: "add the lights to the
    // bottom build menu instead of the add light button on the left panel").
    // Data-driven from light_types.ron; click the floor to drop one.
    if state.build.ship_structure.is_some() {
        let lights: Vec<(String, String)> = crate::renderer::light::light_types()
            .iter()
            .map(|t| (t.id.clone(), t.name.clone()))
            .collect();
        if !lights.is_empty() {
            categories.insert(1.min(categories.len()), ("Lights".to_string(), lights));
        }
    }
    if let Some(h) = &state.homes.home_machines {
        categories.extend(h.palette_categories());
    }
    if categories.is_empty() {
        return;
    }
    // Keep the selected category valid; default to the largest one for a full first view.
    if !categories.iter().any(|(c, _)| c == &state.build.construction_palette_category) {
        state.build.construction_palette_category = categories
            .iter()
            .max_by_key(|(_, items)| items.len())
            .map(|(c, _)| c.clone())
            .unwrap_or_default();
    }
    let expanded = state.build.construction_palette_expanded;
    // When the category tabs wrap onto extra rows, the panel grows by exactly
    // that much (measured last frame, below), so the item grid keeps its rows
    // instead of being squeezed under the tabs.
    let tabs_extra_id = egui::Id::unique("construction_palette_tabs_extra");
    let tabs_extra: f32 = ctx.data(|d| d.get_temp(tabs_extra_id)).unwrap_or(0.0);
    let panel_h = if expanded { 210.0 } else { 96.0 } + tabs_extra;
    ctx.root_ui(|root| egui::Panel::bottom("construction_palette")
        .exact_size(panel_h)
        .show(root, |ui| {
            ui.add_space(theme.spacing_xs);
            // Category tabs + the expand toggle (right-aligned).
            let is_structure = state.build.construction_palette_category == "Structure";
            // The right-hand controls are laid out FIRST (right to left), then
            // the tabs fill what is left and WRAP onto a second row when there
            // are more categories than fit. Tabs first with the button after
            // them ran the last tab under the Expand button ("Water (1" cut,
            // 2026-09-27 snapshot review).
            let mut one_row_h = 0.0_f32;
            let mut tabs_h = 0.0_f32;
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (expand_words, expand_hint) = if expanded {
                        (t("construction.page.palette_collapse"), "construction.page.palette_collapse_hint")
                    } else {
                        (t("construction.page.palette_expand"), "construction.page.palette_expand_hint")
                    };
                    let expand = ui.button(expand_words).hint(expand_hint);
                    one_row_h = expand.rect.height();
                    if expand.clicked() {
                        state.build.construction_palette_expanded = !expanded;
                    }
                    if state.build.construction_selected_room.is_none() {
                        ui.label(RichText::new(t("construction.page.palette_pick_room"))
                            .size(theme.font_size_small).color(theme.text_muted()));
                    }
                    tabs_h = ui.with_layout(
                        egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true),
                        |ui| {
                            ui.label(RichText::new(t("construction.page.palette_place")).strong().color(theme.text_primary()));
                            ui.separator();
                            for (cat, items) in &categories {
                                let selected = cat == &state.build.construction_palette_category;
                                // The Lights category is this page's own (its name is also its id);
                                // every other category's name comes from the data.
                                let cat_words = if cat == "Lights" { t("construction.page.palette_lights") } else { cat.as_str() };
                                let txt = RichText::new(format!("{cat_words} ({})", items.len()))
                                    .color(if selected { theme.text_on_accent() } else { theme.text_secondary() });
                                if ui.selectable_label(selected, txt).hint("construction.page.palette_tab_hint").clicked() {
                                    state.build.construction_palette_category = cat.clone();
                                }
                            }
                        },
                    )
                    .response
                    .rect
                    .height();
                });
            });
            // Rows beyond the first, in points, for next frame's panel height.
            let extra = (tabs_h - one_row_h).max(0.0).round();
            if (extra - tabs_extra).abs() > 0.5 {
                ui.ctx().data_mut(|d| d.insert_temp(tabs_extra_id, extra));
                ui.ctx().request_repaint();
            }
            ui.separator();
            // The item grid for the selected category, 10 columns. Collapsed clips to ~1 row +
            // scrolls; expanded shows ~5 rows.
            let items: Vec<(String, String)> = categories
                .iter()
                .find(|(c, _)| c == &state.build.construction_palette_category)
                .map(|(_, its)| its.clone())
                .unwrap_or_default();
            // Whatever height the (possibly wrapped) tab rows left over, so a
            // second row of tabs shortens the grid instead of pushing it out
            // of the fixed-height panel.
            egui::ScrollArea::vertical().max_height(ui.available_height().max(0.0)).show(ui, |ui| {
                egui::Grid::new("palette_grid")
                    .num_columns(10)
                    .spacing([theme.spacing_xs, theme.spacing_xs])
                    .show(ui, |ui| {
                        for (i, (id, label)) in items.iter().enumerate() {
                            // The HELD item (the one you are placing) is filled accent + outlined,
                            // so you can see what is attached to the cursor. (v0.529) For the
                            // Structure category, "held" tracks the structure type OR -- for the
                            // Wall tool -- the wall-DRAW mode (Wall is drawn, not placed). (v0.583)
                            let is_wall_tool = is_structure && id == "wall";
                            // The Guard entry DRAWS guards with the wall tool (ship homes increment
                            // 7): a guard is a wall in a balustrade material, and a loose guard
                            // section placed on its own would stop nobody.
                            let is_guard_tool = is_structure && id == humanity_ship::storey_edits::GUARD_TYPE;
                            let is_lights = state.build.construction_palette_category == "Lights";
                            let held = if is_wall_tool || is_guard_tool {
                                // The drawing tool draws floors instead while the slab tool is on.
                                state.build.construction_wall_mode
                                    && state.build.construction_storeys.draw.is_none()
                                    && state.build.construction_wall_guard == is_guard_tool
                            } else if is_structure {
                                state.build.construction_structure_type.as_deref() == Some(id.as_str())
                            } else if is_lights {
                                state.build.construction_place_light.as_deref() == Some(id.as_str())
                            } else {
                                state.build.construction_place_type.as_deref() == Some(id.as_str())
                            };
                            // The held look, applied to the button built in the `if` below (so the
                            // button and its hint are one statement).
                            let held_look = |b: egui::Button<'static>| -> egui::Button<'static> {
                                if held { b.fill(theme.accent()).stroke(egui::Stroke::new(2.0_f32, theme.warning())) } else { b }
                            };
                            if ui
                                .add_sized(
                                    [92.0, 30.0],
                                    held_look(egui::Button::new(
                                        RichText::new(label)
                                            .size(theme.font_size_small)
                                            .color(if held { theme.bg_primary() } else { theme.text_secondary() }),
                                    )),
                                )
                                .hint("construction.page.palette_item_hint")
                                .clicked()
                            {
                                // Toggle: click the held item to cancel; click another to switch.
                                // Selecting any one tool clears the others (can't hold two at once).
                                if is_wall_tool || is_guard_tool {
                                    state.build.construction_wall_mode = !held;
                                    state.build.construction_wall_guard = !held && is_guard_tool;
                                    state.build.construction_wall_start = None;
                                    state.build.construction_storeys.draw = None; // walls, not floors
                                    state.build.construction_storeys.draw_start = None;
                                    state.build.construction_place_type = None;
                                    state.build.construction_structure_type = None;
                                    state.build.construction_place_light = None;
                                } else if is_structure {
                                    state.build.construction_structure_type = if held { None } else { Some(id.clone()) };
                                    state.build.construction_place_type = None;
                                    state.build.construction_place_light = None;
                                    state.build.construction_wall_mode = false;
                                } else if is_lights {
                                    // Hold a LIGHT for viewport placement (v0.784).
                                    state.build.construction_place_light = if held { None } else { Some(id.clone()) };
                                    state.build.construction_place_type = None;
                                    state.build.construction_structure_type = None;
                                    state.build.construction_wall_mode = false;
                                } else {
                                    state.build.construction_place_type = if held { None } else { Some(id.clone()) };
                                    state.build.construction_structure_type = None;
                                    state.build.construction_place_light = None;
                                    state.build.construction_wall_mode = false;
                                }
                            }
                            if (i + 1) % 10 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
        }));
}

/// The whole-home buildability report (v0.524, home-design Stage 3): a power source exists for
/// the load, energy balances over a representative day with the battery carrying the solar-off
/// window, and the wiring is intact. Read-only; the same MachineHome::buildability_report an AI
/// can call before committing a design. 4.5 = the self-sufficiency model's representative sun-hours.
fn draw_buildability(
    ui: &mut egui::Ui,
    theme: &Theme,
    home: &humanity_ship::machines::MachineHome,
    basis: humanity_ship::machines::MeterBasis,
    mode: humanity_ship::pipe_marking::MarkingMode,
) {
    use humanity_ship::machines::CheckStatus;
    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.label(RichText::new(t("construction.page.build_title")).strong().color(theme.text_primary()));
    let report = home.buildability_report(humanity_ship::machines::METER_SUN_HOURS, basis);
    if report.checks.is_empty() {
        ui.label(
            RichText::new(t("construction.page.build_none"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        return;
    }
    for c in &report.checks {
        // ✓ and ⚠ are confirmed-rendering glyphs; "!" (ASCII) for fail. Color carries the verdict.
        let (mark, color) = match c.status {
            CheckStatus::Pass => ("✓", theme.success()),
            CheckStatus::Warn => ("⚠", theme.warning()),
            CheckStatus::Fail => ("!", theme.danger()),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(mark).strong().color(color));
            ui.label(RichText::new(&c.name).size(theme.font_size_small).strong().color(theme.text_secondary()));
            ui.label(RichText::new(&c.detail).size(theme.font_size_small).color(theme.text_muted()));
        });
    }
    // Usage / self-sufficiency METERS (v0.630, grid S2): per-utility daily generation vs demand, framed
    // to TEACH (how much you make + use, how self-sufficient you are) -- never a penalty for consuming.
    let meters = home.utility_meters(humanity_ship::machines::METER_SUN_HOURS, basis);
    if !meters.is_empty() {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("construction.page.build_usage_title")).strong().color(theme.text_primary()));
        // What the power figure charges (2026-09-27): each machine's average
        // draw over a day, not its full draw around the clock; since 2026-10-22
        // what it really drew over its last game day once it has run one.
        let usage_words = if basis.life_support_on_grid {
            t_marked("construction.page.build_usage_grid")
        } else {
            t_marked("construction.page.build_usage_station")
        };
        crate::gui::widgets::glossary_words(ui, theme, usage_words, theme.font_size_small, theme.text_muted());
        // Whose machines these meters count (2026-11-21, home_whose.rs): the household's own.
        let whose = super::home_whose::whose(home, basis);
        ui.label(RichText::new(&whose.household).size(theme.font_size_small).color(theme.text_muted()));
        if let Some(ship) = &whose.ship {
            ui.label(RichText::new(ship).size(theme.font_size_small).color(theme.text_muted()));
        }
        for m in &meters {
            let look = legend_look(theme, &m.utility, mode);
            ui.horizontal_wrapped(|ui| {
                legend_swatch(ui, theme, &look);
                ui.label(RichText::new(format!("{}:", kind_word(&m.utility))).size(theme.font_size_small).strong().color(look.text));
                ui.label(RichText::new(&m.summary).size(theme.font_size_small).color(theme.text_muted()));
            });
            // Which figures are measured and which are estimated (2026-10-22).
            let [measured, estimated] = m.source_groups(&home.catalog);
            for (measured_line, groups) in [(true, measured), (false, estimated)] {
                if !groups.is_empty() {
                    let list = humanity_ship::machines::source_group_line(&groups);
                    let line = if measured_line {
                        tf("construction.page.build_measured", &[("list", &list)])
                    } else {
                        tf("construction.page.build_estimated", &[("list", &list)])
                    };
                    ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_muted()));
                }
            }
        }
    }
    // GROW-LIGHT POWER METER (v0.664, homestead-solo-design.md gap #5; self-sufficiency.md calls it
    // "the single most honest teaching artifact"). Only appears once at least one grow light is
    // placed: green = the lights fit inside the free solar headroom; amber = the home now eats its
    // battery reserves every day to keep them on; red = the lights ALONE outdraw everything the
    // home generates -- the visceral proof of why the garden grows under the sun, not LEDs.
    if let Some(gl) = home.grow_light_report(humanity_ship::machines::METER_SUN_HOURS, basis) {
        use humanity_ship::machines::GrowLightVerdict;
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("construction.page.build_grow_title")).strong().color(theme.text_primary()));
        // Same verdict glyphs as the checks above: ✓ / ⚠ render reliably, "!" (ASCII) for red.
        let (mark, color) = match gl.verdict {
            GrowLightVerdict::WithinHeadroom => ("✓", theme.success()),
            GrowLightVerdict::EatingReserves => ("⚠", theme.warning()),
            GrowLightVerdict::ExceedsGeneration => ("!", theme.danger()),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(mark).strong().color(color));
            ui.label(RichText::new(&gl.summary).size(theme.font_size_small).color(theme.text_muted()));
        });
        if gl.verdict == GrowLightVerdict::ExceedsGeneration {
            crate::gui::widgets::glossary_words(ui, theme, t_marked("construction.page.build_grow_over"), theme.font_size_small, theme.danger());
        }
    }
}

/// Draw the top-down floor plan: every room as a rectangle seen from above (world X -> right,
/// world Z -> down, so North is up). Click selects; dragging moves on a 0.25 m grid + rebuilds
/// live. (v0.463)
fn draw_floorplan_canvas(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let rect = ui.available_rect_before_wrap();
    if rect.width() < 40.0 || rect.height() < 40.0 {
        return;
    }
    let painter = ui.painter_at(rect);

    if state.build.construction_rooms.is_empty() {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            t("construction.page.plan_empty"),
            egui::FontId::proportional(16.0),
            theme.text_muted(),
        );
        return;
    }

    let (mut min_x, mut min_z, mut max_x, mut max_z) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for r in &state.build.construction_rooms {
        let p = r.position.unwrap_or([0.0, 0.0, 0.0]);
        min_x = min_x.min(p[0]);
        min_z = min_z.min(p[2]);
        max_x = max_x.max(p[0] + r.dimensions[0]);
        max_z = max_z.max(p[2] + r.dimensions[2]);
    }
    let world_w = (max_x - min_x).max(1.0);
    let world_d = (max_z - min_z).max(1.0);
    let scale = (rect.width() / world_w).min(rect.height() / world_d) * 0.9;
    let (cx, cz) = ((min_x + max_x) * 0.5, (min_z + max_z) * 0.5);
    let to_canvas = |wx: f32, wz: f32| -> egui::Pos2 {
        egui::pos2(rect.center().x + (wx - cx) * scale, rect.center().y + (wz - cz) * scale)
    };

    painter.text(
        rect.left_top() + egui::vec2(10.0, 8.0),
        egui::Align2::LEFT_TOP,
        t("construction.page.plan_help"),
        egui::FontId::proportional(13.0),
        theme.text_secondary(),
    );

    let mut moved: Option<(usize, f32, f32)> = None;
    let mut clicked: Option<usize> = None;
    let count = state.build.construction_rooms.len();
    for ri in 0..count {
        let r = &state.build.construction_rooms[ri];
        // Multistory (v0.471): the top-down plan shows one storey at a time (the active level).
        if r.level != state.build.construction_level { continue; }
        let p = r.position.unwrap_or([0.0, 0.0, 0.0]);
        let room_rect = egui::Rect::from_two_pos(
            to_canvas(p[0], p[2]),
            to_canvas(p[0] + r.dimensions[0], p[2] + r.dimensions[2]),
        );
        let fill = crate::gui::theme::translucent(
            egui::Color32::from_rgb((r.color[0] * 255.0) as u8, (r.color[1] * 255.0) as u8, (r.color[2] * 255.0) as u8),
            205,
        );
        painter.rect_filled(room_rect, egui::CornerRadius::same(2), fill);
        let resp = ui.interact(room_rect, egui::Id::unique(("plan_room", ri)), egui::Sense::click_and_drag()).hint("construction.page.plan_room_hint");
        let selected = state.build.construction_selected_room == Some(ri);
        let stroke = if selected {
            egui::Stroke::new(2.5_f32, theme.accent())
        } else if resp.hovered() || resp.dragged() {
            egui::Stroke::new(2.0_f32, theme.accent())
        } else {
            egui::Stroke::new(1.0_f32, theme.border())
        };
        painter.rect_stroke(room_rect, egui::CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
        painter.text(room_rect.center(), egui::Align2::CENTER_CENTER, &r.id, egui::FontId::proportional(12.0), theme.text_primary());
        if resp.clicked() || resp.drag_started() {
            clicked = Some(ri);
        }
        if resp.dragged() {
            let d = resp.drag_delta();
            moved = Some((ri, d.x / scale, d.y / scale));
        }
    }

    if let Some(ri) = clicked {
        state.build.construction_selected_room = Some(ri);
    }
    if let Some((ri, dwx, dwz)) = moved {
        let r = &mut state.build.construction_rooms[ri];
        let mut p = r.position.unwrap_or([0.0, 0.0, 0.0]);
        let snap = |v: f32| (v / 0.25).round() * 0.25;
        p[0] = snap(p[0] + dwx);
        p[2] = snap(p[2] + dwz);
        r.position = Some(p);
        state.build.construction_dirty = true;
    }
}

#[cfg(test)]
mod legend_tests {
    use super::*;
    use humanity_ship::pipe_marking::{contrast_ratio, marking, MarkingMode};

    fn linear(c: egui::Color32) -> [f32; 4] {
        use humanity_ship::pipe_materials::srgb_to_linear;
        [srgb_to_linear(c.r()), srgb_to_linear(c.g()), srgb_to_linear(c.b()), 1.0]
    }

    /// The build editor's legend (the port lists, the connection inspector's header, the meters)
    /// stays readable on the editor's black panels for every content, in both marking modes:
    /// its text at WCAG's 4.5:1, its swatch's outline at the 3:1 for graphics, and the swatch
    /// shows the very bands the pipes carry (2026-10-04 review: the text was coloured in the band
    /// colour, and ISO 14726's black for waste, compost, grey water and the first food row was
    /// 1.2:1 on the panel, effectively invisible).
    ///
    /// Seen red with the text in the band colour: "the `water` legend's text reads on the panel
    /// (Simplified): 3.13:1" (blue was the first content checked; black waste is about 1.2:1).
    #[test]
    fn the_utility_legend_reads_on_the_editor_panels() {
        let theme = crate::gui::theme::load_theme();
        let ship = marking().default_scheme().expect("the ship's scheme");
        let backgrounds = [theme.bg_panel(), theme.bg_primary(), theme.bg_card()];
        let mut kinds: Vec<&str> = ship.contents.iter().map(|r| r.content.as_str()).collect();
        kinds.push("no_such_utility");
        for kind in kinds {
            for mode in [MarkingMode::Simplified, MarkingMode::Full] {
                let l = legend_look(&theme, kind, mode);
                for bg in backgrounds {
                    let t = contrast_ratio(linear(l.text), linear(bg));
                    assert!(t >= 4.5, "the `{kind}` legend's text reads on the panel ({mode:?}): {t:.2}:1");
                    let o = contrast_ratio(linear(l.outline), linear(bg));
                    assert!(o >= 3.0, "the `{kind}` legend's swatch outline shows on the panel ({mode:?}): {o:.2}:1");
                }
                let want: Vec<egui::Color32> = ship
                    .marker_colours(kind, mode)
                    .unwrap_or_default()
                    .iter()
                    .map(|c| egui::Color32::from_rgb(c.srgb.0, c.srgb.1, c.srgb.2)) // theme-exempt: the scheme's band colours
                    .collect();
                assert_eq!(l.bands, want, "the `{kind}` swatch is the pipes' marker ({mode:?})");
            }
        }
        // Full mode tells apart the contents Simplified groups under one main colour.
        let full = |k: &str| legend_look(&theme, k, MarkingMode::Full).bands;
        assert_ne!(full("waste"), full("greywater"));
        assert_ne!(full("waste"), full("nutrient"));
    }
}

#[cfg(test)]
mod multi_select_tests {
    use super::*;
    use humanity_ship::machines::{MachineConnection, MachineDef, MachineHome, MachineInstance};
    use std::collections::BTreeMap;

    fn box_def() -> MachineDef {
        MachineDef {
            shape: "box".into(),
            size: (1.0, 1.0, 1.0),
            color: (0.5, 0.5, 0.5),
            label: String::new(),
            category: "Machines".into(),
            stats: Vec::new(),
            power: None,
            ports: Vec::new(),
            storage: Vec::new(),
            outlet_media: BTreeMap::new(),
            auto_recipe: None,
            irrigates: false,
            household_use: false,
            auto_keep: None,
            lights_crops: false,
            pollinates_crops: false,
            ventilation_m3_h: 0.0,
            co2_setpoint_ppm: 0.0,
            humidifies_l_h: 0.0,
            dehumidifies_m3_h: 0.0,
            scrubs_co2_kg_day: 0.0,
            heats_w: 0.0,
            heat_setpoint_c: 0.0,
            heat_setpoint_range_c: None,
            heat_cop: Vec::new(),
            burns_fuel: None,
            level_gauge: false,
            container_type: None,
            provides: None,
            anchors: Vec::new(),
            model: None,
            model_yaw: 0.0,
            clears_skirting: false,
            screen: None,
            camera: None,
            camera_px: humanity_ship::machines::CAMERA_PX_DEFAULT,
            mirror: None,
        }
    }

    fn home_abc() -> MachineHome {
        let mut catalog = BTreeMap::new();
        catalog.insert("box".to_string(), box_def());
        let inst = |id: &str| MachineInstance { id: id.into(), machine: "box".into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
        MachineHome {
            ship_machines: None,
            ship_part: Default::default(),
            catalog,
            overrides: BTreeMap::new(),
            instances: vec![inst("a"), inst("b"), inst("c")],
            arrays: Vec::new(),
            connections: vec![MachineConnection { from: "a".into(), to: "b".into(), kind: "power".into(), spec: None }],
            loops: Vec::new(),
            conduit_nodes: Vec::new(),
            conduit_edges: Vec::new(),
            screen_walls: Vec::new(),
            grown: Default::default(),
            paid: Default::default(),
        }
    }

    /// v0.612: group_delete removes every selected machine + prunes connections that touched them.
    #[test]
    fn group_delete_removes_selected_machines_and_prunes_connections() {
        let mut state = GuiState::default();
        state.homes.home_machines = Some(home_abc());
        state.build.construction_multi.insert("Machine:a".into());
        state.build.construction_multi.insert("Machine:b".into());
        group_delete(&mut state);
        let h = state.homes.home_machines.as_ref().unwrap();
        assert_eq!(h.instances.len(), 1, "a + b deleted, c remains");
        assert_eq!(h.instances[0].id, "c");
        assert!(h.connections.is_empty(), "the a-b connection was pruned");
        assert!(state.build.construction_machines_dirty, "machines marked dirty");
    }

    /// v0.612: group_nudge shifts only the selected machines' floor offsets, keeping the rest put.
    #[test]
    fn group_nudge_shifts_only_selected_machines() {
        let mut state = GuiState::default();
        state.homes.home_machines = Some(home_abc());
        state.build.construction_multi.insert("Machine:a".into());
        group_nudge(&mut state, 0.5, -0.5);
        let h = state.homes.home_machines.as_ref().unwrap();
        let a = h.instances.iter().find(|i| i.id == "a").unwrap();
        assert!((a.offset.0 - 0.5).abs() < 1e-6 && (a.offset.2 + 0.5).abs() < 1e-6, "selected 'a' nudged");
        let b = h.instances.iter().find(|i| i.id == "b").unwrap();
        assert!(b.offset.0.abs() < 1e-6 && b.offset.2.abs() < 1e-6, "unselected 'b' unchanged");
    }

    /// The exact descending-index removal pattern group_delete uses for index-keyed types
    /// (walls/lights/structures): removing sorted-desc indices never shifts a not-yet-removed one.
    #[test]
    fn descending_index_removal_keeps_remaining_valid() {
        let mut v = vec!['a', 'b', 'c', 'd', 'e'];
        let mut idx = vec![3usize, 1, 1];
        idx.sort_unstable();
        idx.dedup();
        for &i in idx.iter().rev() {
            if i < v.len() {
                v.remove(i);
            }
        }
        assert_eq!(v, vec!['a', 'c', 'e'], "removed b (idx 1) + d (idx 3), order preserved");
    }
}
