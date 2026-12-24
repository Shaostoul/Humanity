//! The Maps page's COMPARE SHIPS view: every order in data/ship/orders/ side by side, cut in half
//! along its spin axis and painted flat in its parts' zone colours (docs/design/ship-generator.md,
//! sections 6 and 7; rung 0).
//!
//! The ships come from the ship generator (`humanity_ship::ship_gen`): its plans, its figures and
//! its zone kinds. Nothing here knows a ship's numbers; a new size is a new order file. Two modes:
//! True scale (every ship to one scale bar, along one line) and Each fitted (each ship as wide as
//! the view, a row each, with its own scale bar). The legend names every kind; a click on one shows
//! that kind alone. A click on a part names it. Change opens a small form that writes the order's
//! fields into its file (GUI-first; the same file stays Notepad's).
//!
//! THE CUT. Each ship is drawn as the plane through its spin axis sees it, through the middle of
//! the first column of cells, so the floor, the layers under it, the hull, the caps or the roof
//! show in profile. Parts repeated round the axis (stringers, spokes, rail, gutters) are drawn as
//! if one lay in the cut, the way a cutaway drawing shows them. A part narrower than about two
//! pixels takes its parent's colour (the repeats are not drawn; the shells keep a one-pixel line),
//! so a far view reads as rings, hubs and heads and a near one shows ribs, paths and cores.
//!
//! COST (ship-generator.md section 8: under 1 ms a frame, nothing on the GPU beyond the page). The
//! plans are kept between frames, tagged with the files' stamp (checked once a second), and the
//! paint culls every rectangle off the canvas, so a frame paints only what is on screen.

use std::path::Path;
use std::time::{Duration, Instant};

use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};
use humanity_ship::ship_gen::{self, arch_height, CellKind, Front, GenData, Head, Order, Parking, Refusal, RingShape, RingSize, Roof, Shape, Shield, ShipPlan, Tail, Valleys, VaultLayout, VaultsRun, ZoneKinds};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::hint::Hint;
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)
use crate::gui::GuiState;

/// A rectangle narrower than this on screen is a detail too small to see: a repeated part is not
/// drawn, and a shell keeps a line this thick (ship-generator.md 6: "Small parts merge, never
/// vanish").
const MIN_PX: f32 = 2.0;
/// Below this many pixels a whole ship becomes a dot with its name.
const ICON_PX: f32 = 4.0;
/// The most copies of one repeated part a frame paints; past it the part is a detail too fine.
const MAX_REPEATS: u64 = 20_000;
/// The zone kind (data/ship/zone_kinds.ron) the herds' grass is coloured as: the parks' and commons'.
const GRASS_ZONE: &str = "open_land";
/// The width of the figures' column beside each ship in Each fitted.
const FIGURES_W: f32 = 340.0;
/// How often the order files' stamps are checked while reuse is on.
const RECHECK: Duration = Duration::from_secs(1);
/// The two widths of vault the panel offers and how high each rises, metres: one over three streets, and one over
/// each (master plan question 43). The order's file takes any other.
const WIDE_VAULTS: (VaultsRun, f64) = (VaultsRun::Round { streets_per_vault: 3, valleys: Valleys::Streets }, 36.0);
const NARROW_VAULTS: (VaultsRun, f64) = (VaultsRun::Round { streets_per_vault: 1, valleys: Valleys::Streets }, 18.5);

/// The view's own state (on `MapsState::lineup`).
pub struct LineupState {
    /// Each fitted (true) or True scale (false).
    pub fitted: bool,
    /// The kind shown alone, or None for every kind.
    pub only_kind: Option<String>,
    /// What the last click named.
    pub picked: Option<String>,
    pan: Vec2,
    zoom: f32,
    // reuse: site: the loaded orders and their plans are kept between frames, tagged with the stamp
    // of every file they come from (checked once a second); with the switch off they are read and
    // generated again every frame.
    loaded: Option<Loaded>,
    checked: Option<Instant>,
    edit: Option<OrderEdit>,
    status: Option<String>,
}

impl Default for LineupState {
    fn default() -> Self {
        Self { fitted: false, only_kind: None, picked: None, pan: Vec2::ZERO, zoom: 1.0, loaded: None, checked: None, edit: None, status: None }
    }
}

struct Loaded {
    stamp: u64,
    result: Result<(GenData, Vec<ShipPlan>), String>,
}

/// The order panel's working copy.
struct OrderEdit {
    id: String,
    order: Order,
    by_homes: bool,
    homes: u64,
    radius: f64,
    /// Fewer pairs of rows than fit (`RingSize::RadiusAndRows`).
    row_pairs: Option<u64>,
}

/// A stamp of every file the generator reads: their names, sizes and modification times.
fn files_stamp(data_dir: &Path) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut note = |p: &Path| {
        p.hash(&mut h);
        if let Ok(m) = std::fs::metadata(p) {
            m.len().hash(&mut h);
            if let Ok(t) = m.modified() {
                t.hash(&mut h);
            }
        }
    };
    for rel in [ship_gen::RULES_FILE, ship_gen::ZONE_KINDS_FILE, ship_gen::SPACE_PROGRAM_FILE] {
        note(&data_dir.join(rel));
    }
    if let Ok(entries) = std::fs::read_dir(data_dir.join(ship_gen::ORDERS_DIR)) {
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            note(&p);
        }
    }
    h.finish()
}

/// Load (or keep) the generator's data and plans.
fn refresh(lineup: &mut LineupState) {
    let reuse = humanity_core::reuse::enabled();
    let due = !reuse || lineup.loaded.is_none() || lineup.checked.is_none_or(|t| t.elapsed() >= RECHECK);
    if !due {
        return;
    }
    let dir = humanity_core::storage::data_dir();
    let stamp = files_stamp(&dir);
    lineup.checked = Some(Instant::now());
    if humanity_core::reuse::keeps(lineup.loaded.as_ref().map(|l| l.stamp), stamp, reuse) {
        return;
    }
    let result = GenData::load(&dir).map(|d| {
        let plans = d.plans();
        (d, plans)
    });
    lineup.loaded = Some(Loaded { stamp, result });
}

/// A zone kind's colour (zone colours are data: data/ship/zone_kinds.ron).
fn kind_color(kinds: &ZoneKinds, id: &str) -> Color32 {
    match kinds.get(id) {
        Some(k) => Color32::from_rgb(k.color.0, k.color.1, k.color.2), // theme-exempt: zone colours are data, data/ship/zone_kinds.ron
        None => Color32::GRAY,
    }
}

/// The darker shade of a colour for its one-pixel edge.
fn edge_of(c: Color32) -> Color32 {
    Color32::from_rgb(c.r() / 2, c.g() / 2, c.b() / 2) // theme-exempt: a zone colour's own darker edge (ship-generator.md 6)
}

/// A colour greyed out (a kind not shown alone).
fn greyed(c: Color32) -> Color32 {
    let l = ((c.r() as u16 + c.g() as u16 + c.b() as u16) / 3) as u8;
    Color32::from_rgba_unmultiplied(l, l, l, 40) // theme-exempt: a zone colour greyed, the show-one-kind cue
}

/// A length for a scale bar or a figure: metres under a kilometre, else kilometres.
fn length_words(m: f64) -> String {
    if m.abs() < 1000.0 {
        tf("ship_gen.lineup.metres", &[("n", &format!("{:.0}", m))])
    } else if m.abs() < 10_000.0 {
        tf("ship_gen.lineup.km", &[("n", &format!("{:.2}", m / 1000.0))])
    } else {
        tf("ship_gen.lineup.km", &[("n", &format!("{:.1}", m / 1000.0))])
    }
}

fn commas(n: f64) -> String {
    super::format_with_commas(n.round() as i64)
}

/// The figures of a plan, one line each (ship-generator.md section 5), and the refusals' words.
fn figure_lines(plan: &ShipPlan, data: &GenData) -> (Vec<String>, Vec<String>) {
    let f = &plan.figures;
    let mut lines = vec![
        tf("ship_gen.lineup.figures.homes", &[("n", &commas(f.homes as f64))]),
        tf("ship_gen.lineup.figures.rings", &[("n", &f.rings), ("radius", &length_words(f.radius_m)), ("length", &length_words(f.length_m))]),
        tf("ship_gen.lineup.figures.spin", &[("rpm", &format!("{:.2}", f.spin_rpm)), ("s", &format!("{:.0}", f.turn_s))]),
        tf("ship_gen.lineup.figures.length", &[("length", &length_words(f.ship_length_m)), ("width", &length_words(f.width_m))]),
    ];
    if let Some(h) = &f.hull {
        let name = t_dyn(&h.material_name_key);
        match h.wall_m {
            Some(w) => {
                let wall = if w < 1.0 { format!("{:.0} cm", w * 100.0) } else { format!("{:.1} m", w) }; // i18n-exempt: a measurement and its unit
                lines.push(tf("ship_gen.lineup.figures.hull", &[("material", &name), ("wall", &wall)]));
            }
            None => lines.push(tf("ship_gen.lineup.figures.hull_refused", &[("material", &name)])),
        }
    }
    lines.push(tf("ship_gen.lineup.figures.mass", &[("floor", &commas(f.mass.floor_and_soil_t)), ("shield", &commas(f.mass.shield_t))]));
    if f.mass.discs_water_t > 0.0 {
        lines.push(tf("ship_gen.lineup.figures.discs", &[("water", &commas(f.mass.discs_water_t)), ("frame", &commas(f.mass.discs_frame_t))]));
    } else if f.mass.discs_frame_t > 0.0 {
        // Dry discs (master plan 1.16): their frames alone.
        lines.push(tf("ship_gen.lineup.figures.discs_dry", &[("frame", &commas(f.mass.discs_frame_t))]));
    }
    if f.mass.spine_t > 0.0 {
        lines.push(tf("ship_gen.lineup.figures.spine", &[("t", &commas(f.mass.spine_t))]));
    }
    lines.push(tf("ship_gen.lineup.figures.air", &[("t", &commas(f.air_t_per_person))]));
    lines.push(tf("ship_gen.lineup.figures.power", &[("all_on", &commas(f.power.near_star_all_on_mw)), ("average", &commas(f.power.near_star_average_mw))]));
    lines.push(tf("ship_gen.lineup.figures.radiators", &[("area", &format!("{:.1}", f.radiator_m2 / 1e6))]));
    lines.push(tf("ship_gen.lineup.figures.spin_up", &[("months", &format!("{:.1}", f.spin_up_months))]));
    lines.push(tf("ship_gen.lineup.figures.floor", &[("m2", &commas(f.floor_m2_per_person))]));
    if let Some(l) = &f.locomotive {
        lines.push(tf("ship_gen.lineup.figures.locomotive", &[("length", &length_words(l.length_m)), ("craft", &commas(l.craft as f64))]));
    }
    let refusals = plan.refusals.iter().map(|r| refusal_words(r, data)).collect();
    (lines, refusals)
}

/// Why part of an order cannot be built, in words.
fn refusal_words(r: &Refusal, data: &GenData) -> String {
    match r {
        Refusal::UnknownMaterial { id } => tf("ship_gen.refusals.unknown_material", &[("id", id)]),
        Refusal::HullCannotHoldItself { material, own_mpa, working_mpa, widest_m } => {
            let name = data.rules.material(material).map(|m| t_dyn(&m.name_key)).unwrap_or(material.as_str());
            tf(
                "ship_gen.refusals.hull_cannot_hold_itself",
                &[("material", &name), ("own", &format!("{:.0}", own_mpa)), ("working", &format!("{:.0}", working_mpa)), ("widest", &format!("{:.1}", widest_m / 1000.0))],
            )
        }
        Refusal::NoRadiusHoldsHomes { homes, max_radius_m } => {
            tf("ship_gen.refusals.no_radius", &[("max", &format!("{:.0}", max_radius_m / 1000.0)), ("homes", &commas(*homes as f64))])
        }
        Refusal::NoEndCapsToBerthIn => t("ship_gen.refusals.no_end_caps").to_string(),
        Refusal::MastNeedsASpine { from_radius_m } => tf("ship_gen.refusals.mast_needs_a_spine", &[("radius", &length_words(*from_radius_m))]),
        Refusal::RoofRibsTooThin { diameter_m, mpa, working_mpa, needs_m } => tf(
            "ship_gen.refusals.roof_ribs_too_thin",
            &[("across", &format!("{:.0}", diameter_m * 100.0)), ("mpa", &format!("{:.0}", mpa)), ("working", &format!("{:.0}", working_mpa)), ("needs", &format!("{:.0}", (needs_m * 100.0).ceil()))],
        ),
    }
}

// ─────────────────────────────── The cut ───────────────────────────────

/// One rectangle of the cut, in metres: along the axis from `x0` to `x1`, out from it from `r0`
/// to `r1` (drawn above the axis and mirrored below), with its zone kind and the part it belongs
/// to. `shell`: keep at least a line when it is thinner than a pixel (a surface, never a repeat).
struct CutRect<'a> {
    x0: f64,
    x1: f64,
    r0: f64,
    r1: f64,
    kind: &'a str,
    part: usize,
    shell: bool,
    /// For a cell of the grid: what it holds.
    cell: Option<CellKind>,
}

/// Every rectangle of one plan's cut at `m_per_px` metres a pixel, in draw order: shells and
/// volumes first, then the floor's cells, then the repeats and the cores.
fn cut_rects<'a>(plan: &'a ShipPlan, data: &'a GenData, m_per_px: f64) -> Vec<CutRect<'a>> {
    let min_m = MIN_PX as f64 * m_per_px;
    let rules = &data.rules;
    let mut layers: [Vec<CutRect<'a>>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for (i, part) in plan.parts.iter().enumerate() {
        let kind = part.kind.as_str();
        match part.shape {
            Shape::Ring { x0, x1, r_in, r_out } => layers[0].push(CutRect { x0, x1, r0: r_in, r1: r_out, kind, part: i, shell: true, cell: None }),
            Shape::Vaults { x0, x1, spring_r, rise_m, layout } => match layout.springs_along() {
                // Vaults running along the axis, cut along it: the band from the crown to the
                // gutters that their arches fill round the ring.
                None => layers[0].push(CutRect { x0, x1, r0: spring_r - rise_m, r1: spring_r, kind, part: i, shell: true, cell: None }),
                // Vaults running round the ring lie in the cut as arches: each drawn in steps, a
                // line at the glass's height over each.
                Some(springs) => {
                    const STEPS: usize = 24;
                    for w in springs.windows(2) {
                        let step = (w[1] - w[0]) / STEPS as f64;
                        for k in 0..STEPS {
                            let (a, b) = (w[0] + k as f64 * step, w[0] + (k + 1) as f64 * step);
                            let h = layout.height(spring_r, rise_m, 0.0, (a + b) / 2.0);
                            layers[0].push(CutRect { x0: a, x1: b, r0: spring_r - h - min_m, r1: spring_r - h, kind, part: i, shell: true, cell: None });
                        }
                    }
                }
            },
            // The glass front wall lies in the cut as an arch bowed toward the bow, drawn in steps
            // as the roof's are. Its bars lie along that line, so the glass shows them.
            Shape::FrontGlass { x, r_in, r_out, bow_m } => {
                const STEPS: usize = 24;
                let step = (r_out - r_in) / STEPS as f64;
                for k in 0..STEPS {
                    let (a, b) = (r_in + k as f64 * step, r_in + (k + 1) as f64 * step);
                    let at = x - arch_height((a + b) / 2.0 - (r_in + r_out) / 2.0, r_out - r_in, bow_m);
                    layers[0].push(CutRect { x0: at - min_m, x1: at, r0: a, r1: b, kind, part: i, shell: true, cell: None });
                }
            }
            Shape::FrontBars { .. } | Shape::BallBars { .. } => {}
            // The mast's cone and its ball lie in the cut as slanted and round lines, drawn in steps along.
            Shape::Cone { x0, x1, r0, r1, .. } => {
                const STEPS: usize = 12;
                let r_at = |k: usize| r0 + (r1 - r0) * k as f64 / STEPS as f64;
                for k in 0..STEPS {
                    let a = x0 + (x1 - x0) * k as f64 / STEPS as f64;
                    layers[0].push(CutRect { x0: a, x1: a + (x1 - x0) / STEPS as f64, r0: r_at(k) - min_m, r1: r_at(k + 1), kind, part: i, shell: true, cell: None });
                }
            }
            Shape::Ball { x, radius_m, from, to } => {
                const STEPS: usize = 24;
                let at = |k: usize| {
                    let (s, c) = humanity_core::det_math::sin_cos(from + (to - from) * k as f64 / STEPS as f64);
                    (x - radius_m * c, radius_m * s)
                };
                for k in 0..STEPS {
                    let ((xa, ra), (xb, rb)) = (at(k), at(k + 1));
                    layers[0].push(CutRect { x0: xa, x1: xb, r0: ra.min(rb) - min_m, r1: ra.max(rb), kind, part: i, shell: true, cell: None });
                }
            }
            // The leaning mirror and its struts, cut from the film's side, where the lean does not show.
            Shape::Leaning { x, r_in, r_out, thick_m, .. } | Shape::Struts { x, r_in, r_out, thick_m, .. } => {
                layers[0].push(CutRect { x0: x - thick_m, x1: x, r0: r_in, r1: r_out, kind, part: i, shell: true, cell: None });
            }
            // The underside's lanes lie beside the tram line the cut runs along, under other paths.
            Shape::UnderPaths { .. } => {}
            Shape::RingsAlong { x0, pitch_m, count, width_m, r_in, r_out } => {
                if width_m < min_m || count > MAX_REPEATS {
                    continue;
                }
                for k in 0..count {
                    let a = x0 + k as f64 * pitch_m;
                    layers[1].push(CutRect { x0: a, x1: a + width_m, r0: r_in, r1: r_out, kind, part: i, shell: false, cell: None });
                }
            }
            Shape::Arches { first_m, pitch_m, count, width_m, depth_m, gap_m, spring_r, rise_m, layout, .. } => {
                // Each rib seen from the side: from its top at the crown to the gutters. Arches over
                // vaults that run round the ring lie along the cut on the glass's own line, so
                // the roof's arches show them.
                if width_m < min_m || count > MAX_REPEATS || matches!(layout, VaultLayout::Round { .. }) {
                    continue;
                }
                for k in 0..count {
                    let a = first_m + k as f64 * pitch_m;
                    layers[1].push(CutRect { x0: a, x1: a + width_m, r0: spring_r - rise_m - gap_m - depth_m, r1: spring_r, kind, part: i, shell: false, cell: None });
                }
            }
            Shape::BarsAround { x0, x1, r_in, r_out, width_m, .. } => {
                // One bar as if it lay in the cut; too thin either way, a detail.
                if (r_out - r_in) < min_m && (x1 - x0) < min_m || width_m <= 0.0 {
                    continue;
                }
                layers[1].push(CutRect { x0, x1, r0: r_in, r1: r_out, kind, part: i, shell: true, cell: None });
            }
            Shape::Posts { x0, pitch_m, count_along, width_m, r_in, r_out, .. } => {
                if width_m < min_m || count_along > MAX_REPEATS {
                    continue;
                }
                for k in 0..count_along {
                    let c = x0 + k as f64 * pitch_m;
                    layers[1].push(CutRect { x0: c - width_m / 2.0, x1: c + width_m / 2.0, r0: r_in, r1: r_out, kind, part: i, shell: false, cell: None });
                }
            }
            Shape::Cells { ring, r_in, r_out } => {
                let Some(rp) = plan.rings.get(ring) else { continue };
                let g = &rp.grid;
                let along = rules.grid.cell_along_m;
                if along < min_m || g.rows > MAX_REPEATS {
                    // The rows merge into one band of the homes' colour.
                    layers[0].push(CutRect { x0: rp.x0, x1: rp.x1, r0: r_in, r1: r_out, kind, part: i, shell: true, cell: None });
                    continue;
                }
                // The cut runs through the middle of the first column of cells.
                for row in 0..g.rows {
                    let a = rp.x0 + g.row_x(rules, row);
                    let holds = g.cell_kind(rules, row, 0);
                    let k = match holds {
                        CellKind::Home => kind,
                        CellKind::Shared(s) => rules.shared_cells.get(s).map_or(kind, |s| s.zone.as_str()),
                        CellKind::Grass(_) => GRASS_ZONE,
                    };
                    layers[1].push(CutRect { x0: a, x1: a + along, r0: r_in, r1: r_out, kind: k, part: i, shell: false, cell: Some(holds) });
                }
            }
            Shape::Underside { ring, hangar_m, hangars, r_in, r_out } => {
                let Some(rp) = plan.rings.get(ring) else { continue };
                // Too fine to tell apart at this scale: the underside is one band of the works'
                // colour, and the hangars wait for a closer look.
                let fine = hangar_m < min_m || rp.grid.pairs > MAX_REPEATS;
                if fine && hangars {
                    continue;
                }
                let bands = if fine { vec![(0.0, rp.x1 - rp.x0)] } else { rp.grid.underside_bands(hangar_m, hangars) };
                for (a, b) in bands {
                    layers[0].push(CutRect { x0: rp.x0 + a, x1: rp.x0 + b, r0: r_in, r1: r_out, kind, part: i, shell: true, cell: None });
                }
            }
            Shape::CellCores { ring, r_in, r_out } => {
                let Some(rp) = plan.rings.get(ring) else { continue };
                let g = &rp.grid;
                let core = rules.grid.core_along_m;
                if core < min_m || g.rows > MAX_REPEATS {
                    continue;
                }
                // Each core stands at its cell's back, where the pair's two rows meet (judgement
                // until rung 2 places it by the home design's trunk).
                for row in 0..g.rows {
                    let a = rp.x0 + g.row_x(rules, row);
                    let (c0, c1) = if row % 2 == 0 { (a + rules.grid.cell_along_m - core, a + rules.grid.cell_along_m) } else { (a, a + core) };
                    layers[2].push(CutRect { x0: c0, x1: c1, r0: r_in, r1: r_out, kind, part: i, shell: false, cell: None });
                }
            }
        }
    }
    let [a, b, c] = layers;
    a.into_iter().chain(b).chain(c).collect()
}

// ─────────────────────────────── Drawing ───────────────────────────────

/// Where one ship is drawn: its fore end and its axis on screen, and its scale.
struct Placed {
    plan: usize,
    left: f32,
    axis_y: f32,
    px_per_m: f64,
    /// Where its scale bar and figures start (under the ship, or beside it in Each fitted).
    text_top: f32,
    text_left: f32,
}

/// The view's tab in the Maps page's row of views.
pub fn tab(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let maps = &mut state.tools.maps;
    let open = maps.view == super::MapView::CompareShips;
    if widgets::Button::secondary(t("maps.view_compare_ships")).active(open).hint("maps.view_compare_ships_hint").show(ui, theme) {
        maps.view = super::MapView::CompareShips;
    }
}

pub fn draw_lineup_view(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let lineup = &mut state.tools.maps.lineup;
    refresh(lineup);

    // The mode switches and the cut's explanation.
    ui.horizontal(|ui| {
        ui.add_space(theme.spacing_md);
        if widgets::Button::secondary(t("ship_gen.lineup.true_scale")).active(!lineup.fitted).hint("ship_gen.lineup.true_scale_hint").show(ui, theme) {
            lineup.fitted = false;
            lineup.pan = Vec2::ZERO;
            lineup.zoom = 1.0;
        }
        if widgets::Button::secondary(t("ship_gen.lineup.each_fitted")).active(lineup.fitted).hint("ship_gen.lineup.each_fitted_hint").show(ui, theme) {
            lineup.fitted = true;
            lineup.pan = Vec2::ZERO;
            lineup.zoom = 1.0;
        }
        ui.add_space(theme.spacing_md);
        ui.add(egui::Label::new(RichText::new(t("ship_gen.lineup.cut_hint")).size(theme.font_size_small).color(theme.text_muted())).truncate());
    });

    let Some(loaded) = lineup.loaded.as_ref() else { return };
    let (data, plans) = match &loaded.result {
        Ok((d, p)) => (d, p),
        Err(why) => {
            ui.label(RichText::new(tf("ship_gen.lineup.load_error", &[("why", why)])).color(theme.danger()));
            return;
        }
    };

    let mut open_edit: Option<String> = None;
    ui.horizontal_top(|ui| {
        // The legend: every kind, its colour, what it covers; a click shows that kind alone.
        ui.allocate_ui_with_layout(Vec2::new(250.0, ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.label(RichText::new(t("ship_gen.lineup.legend_title")).strong().color(theme.text_primary())).hint("ship_gen.lineup.legend_hint");
            for kind in &data.kinds.kinds {
                let color = kind_color(&data.kinds, &kind.id);
                let alone = lineup.only_kind.as_deref() == Some(kind.id.as_str());
                let resp = ui
                    .horizontal(|ui| {
                        let (sw, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body), Sense::hover());
                        ui.painter().rect_filled(sw, 2.0, color);
                        ui.painter().rect_stroke(sw, 2.0, Stroke::new(1.0, edge_of(color)), egui::StrokeKind::Inside);
                        let words = RichText::new(t_dyn(&kind.name_key)).color(if alone { theme.accent() } else { theme.text_primary() });
                        ui.add(egui::Label::new(words).sense(Sense::click())).hint_dyn(&kind.covers_key)
                    })
                    .inner;
                if resp.clicked() {
                    lineup.only_kind = if alone { None } else { Some(kind.id.clone()) };
                }
            }
            if lineup.only_kind.is_some() && widgets::Button::secondary(t("ship_gen.lineup.show_all")).hint("ship_gen.lineup.show_all_hint").show(ui, theme) {
                lineup.only_kind = None;
            }
            if let Some(p) = &lineup.picked {
                ui.add_space(theme.spacing_md);
                ui.label(RichText::new(p).color(theme.text_primary()));
            }
            if let Some(s) = &lineup.status {
                ui.add_space(theme.spacing_sm);
                ui.label(RichText::new(s).size(theme.font_size_small).color(theme.text_muted()));
            }
            ui.add_space(theme.spacing_md);
            // Change: one button per ship, opening the order panel.
            for plan in plans {
                let label = humanity_core::words::labelled(t("ship_gen.lineup.edit"), t_dyn(&plan.name_key));
                if widgets::Button::secondary(&label).hint("ship_gen.lineup.edit_hint").show(ui, theme) {
                    open_edit = Some(plan.order_id.clone());
                }
            }
        });

        // The canvas.
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let response = response.hint("ship_gen.lineup.canvas_hint");
        ui.painter().rect_filled(rect, 0.0, theme.bg_card());
        if response.dragged() {
            lineup.pan += response.drag_delta();
        }
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 && ui.rect_contains_pointer(rect) {
            let cursor = ui.input(|i| i.pointer.hover_pos()).unwrap_or(rect.center());
            let before = lineup.zoom;
            let after = (before * 1.0015f32.powf(scroll)).clamp(0.2, 5000.0);
            let ratio = after / before;
            let anchor = cursor - rect.left_top() - Vec2::new(0.0, 0.0);
            lineup.pan = anchor * (1.0 - ratio) + lineup.pan * ratio;
            lineup.zoom = after;
        }
        let placed = place(plans, rect, lineup.fitted, lineup.zoom, lineup.pan, theme);
        let painter = ui.painter_at(rect);
        let mut hits: Vec<(Rect, usize, usize, Option<CellKind>)> = Vec::new();
        for pl in &placed {
            paint_ship(&painter, theme, data, &plans[pl.plan], pl, rect, lineup.only_kind.as_deref(), &mut hits);
        }
        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                lineup.picked = hits.iter().rev().find(|(r, ..)| r.contains(pos)).map(|(_, p, part, cell)| picked_words(&plans[*p], data, *part, *cell));
            }
        }
        // The controls, along the canvas's foot.
        painter.text(
            rect.left_bottom() + Vec2::new(theme.spacing_md, -theme.spacing_sm),
            Align2::LEFT_BOTTOM,
            t("maps.compare_ships_controls"),
            FontId::proportional(theme.font_size_small),
            theme.text_muted(),
        );
    });

    if let Some(id) = open_edit {
        if let Some((_, order)) = data.orders.iter().find(|(i, _)| *i == id) {
            let (by_homes, homes, radius) = match order.size {
                RingSize::HomesPerRing(n) => (true, n, plans.iter().find(|p| p.order_id == id).map(|p| p.figures.radius_m).unwrap_or(1000.0)),
                RingSize::Radius(r) | RingSize::RadiusAndRows { radius_m: r, .. } => (false, plans.iter().find(|p| p.order_id == id).map(|p| p.figures.homes_per_ring).unwrap_or(1000), r),
            };
            lineup.edit = Some(OrderEdit { id, order: order.clone(), by_homes, homes, radius, row_pairs: order.size.row_pairs() });
            lineup.status = None;
        }
    }
    let materials: Vec<(String, String)> = data.rules.hull_materials.iter().map(|m| (m.id.clone(), m.name_key.clone())).collect();
    let fit = lineup.edit.as_ref().map_or(1, |e| ship_gen::sizing::row_pairs_that_fit(&data.rules, e.radius).max(1));
    order_panel(ui.ctx(), theme, lineup, &materials, fit);
}

/// Where each ship goes on the canvas, in the mode's layout.
fn place(plans: &[ShipPlan], rect: Rect, fitted: bool, zoom: f32, pan: Vec2, theme: &Theme) -> Vec<Placed> {
    let margin = 40.0f32;
    let text_h = 13.0 * (theme.font_size_small + 4.0) + theme.font_size_body + 8.0;
    let mut out = Vec::new();
    if plans.is_empty() {
        return out;
    }
    let origin = rect.left_top() + pan;
    if fitted {
        // A row each, each as wide as the view (a drum nearly as tall as it is long would make a row
        // taller than the view, so a row is at most ROW_H pixels tall and such a ship is narrower).
        const ROW_H: f64 = 320.0;
        let mut y = margin;
        for (i, p) in plans.iter().enumerate() {
            let (x0, x1, r) = p.extent();
            let len = (x1 - x0).max(1.0);
            // The figures stand in a column on the right, beside the ship.
            let by_width = (rect.width() - 3.0 * margin - FIGURES_W).max(50.0) as f64 / len;
            let px_per_m = by_width.min(ROW_H / (2.0 * r.max(1.0))) * zoom as f64;
            let half = (r * px_per_m) as f32;
            let top = origin.y + y + theme.font_size_body + 6.0;
            let axis_y = top + half;
            let left = origin.x + margin - (x0 * px_per_m) as f32;
            let text_left = (origin.x + rect.width() - margin - FIGURES_W).max(left + (x1 * px_per_m) as f32 + margin);
            out.push(Placed { plan: i, left, axis_y, px_per_m, text_top: top + 6.0, text_left });
            y += theme.font_size_body + 6.0 + (2.0 * half).max(text_h) + margin;
        }
    } else {
        // Along one line, every ship to one scale: the whole line fits the view's width at zoom 1.
        let total: f64 = plans.iter().map(|p| { let (a, b, _) = p.extent(); (b - a).max(1.0) }).sum();
        let gaps = margin * (plans.len() as f32 + 1.0);
        let r_max = plans.iter().map(|p| p.extent().2).fold(0.0, f64::max);
        let by_width = (rect.width() - gaps).max(50.0) as f64 / total;
        let by_height = (rect.height() - text_h - 3.0 * margin).max(50.0) as f64 / (2.0 * r_max.max(1.0));
        let px_per_m = by_width.min(by_height) * zoom as f64;
        let axis_y = origin.y + margin + theme.font_size_body + 6.0 + (r_max * px_per_m) as f32;
        let column = 260.0f32;
        let mut x = origin.x + margin;
        for (i, p) in plans.iter().enumerate() {
            let (x0, x1, _) = p.extent();
            let w = ((x1 - x0) * px_per_m) as f32;
            out.push(Placed { plan: i, left: x - (x0 * px_per_m) as f32, axis_y, px_per_m, text_top: axis_y + (r_max * px_per_m) as f32 + 6.0, text_left: x });
            // The spacing is not a scale: each ship gets at least a column for its words.
            x += w.max(column) + margin;
        }
    }
    out
}

/// Paint one ship's cut, its scale bar, its name and its figures.
#[allow(clippy::too_many_arguments)]
fn paint_ship(painter: &egui::Painter, theme: &Theme, data: &GenData, plan: &ShipPlan, pl: &Placed, clip: Rect, only: Option<&str>, hits: &mut Vec<(Rect, usize, usize, Option<CellKind>)>) {
    let (x0, x1, r_max) = plan.extent();
    let s = pl.px_per_m;
    let sx = |x: f64| pl.left + (x * s) as f32;
    let width_px = ((x1 - x0) * s) as f32;
    let name = t_dyn(&plan.name_key);
    let name_pos = Pos2::new(sx(x0), pl.axis_y - (r_max * s) as f32 - 4.0);
    painter.text(name_pos, Align2::LEFT_BOTTOM, name, FontId::proportional(theme.font_size_body), theme.text_primary());

    if width_px < ICON_PX {
        // Too small to draw: a dot of its hull's colour, with its name.
        painter.circle_filled(Pos2::new(sx(x0), pl.axis_y), 3.0, kind_color(&data.kinds, "hull"));
    } else {
        for cr in cut_rects(plan, data, 1.0 / s) {
            let mut color = kind_color(&data.kinds, cr.kind);
            if let Some(k) = only {
                if k != cr.kind {
                    color = greyed(color);
                }
            }
            for sign in [1.0f64, -1.0] {
                let a = sx(cr.x0);
                let b = sx(cr.x1);
                let ya = pl.axis_y - (sign * cr.r0 * s) as f32;
                let yb = pl.axis_y - (sign * cr.r1 * s) as f32;
                let mut r = Rect::from_two_pos(Pos2::new(a, ya), Pos2::new(b, yb));
                if cr.shell {
                    // A surface never vanishes: at least a pixel each way.
                    if r.width() < 1.0 {
                        r = Rect::from_center_size(r.center(), Vec2::new(1.0, r.height()));
                    }
                    if r.height() < 1.0 {
                        r = Rect::from_center_size(r.center(), Vec2::new(r.width(), 1.0));
                    }
                }
                if !r.intersects(clip) {
                    continue;
                }
                painter.rect_filled(r, 0.0, color);
                if r.width() >= 4.0 && r.height() >= 4.0 {
                    painter.rect_stroke(r, 0.0, Stroke::new(1.0, edge_of(color)), egui::StrokeKind::Inside);
                }
                hits.push((r.expand(1.0), pl.plan, cr.part, cr.cell));
            }
        }
        // The axis.
        painter.line_segment([Pos2::new(sx(x0), pl.axis_y), Pos2::new(sx(x1), pl.axis_y)], Stroke::new(1.0, theme.text_muted().gamma_multiply(0.4)));
    }

    // The scale bar: a round length near a fifth of the ship.
    let target_m = ((x1 - x0) / 5.0).max(1.0);
    let mag = 10f64.powi(target_m.log10().floor() as i32);
    let bar_m = [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * mag).rfind(|v| *v <= target_m).unwrap_or(mag);
    let bar_px = (bar_m * s) as f32;
    let y = pl.text_top;
    let left = pl.text_left;
    if bar_px >= 8.0 {
        painter.line_segment([Pos2::new(left, y), Pos2::new(left + bar_px, y)], Stroke::new(2.0, theme.text_primary()));
        painter.line_segment([Pos2::new(left, y - 3.0), Pos2::new(left, y + 3.0)], Stroke::new(1.0, theme.text_primary()));
        painter.line_segment([Pos2::new(left + bar_px, y - 3.0), Pos2::new(left + bar_px, y + 3.0)], Stroke::new(1.0, theme.text_primary()));
        painter.text(Pos2::new(left + bar_px + 6.0, y), Align2::LEFT_CENTER, length_words(bar_m), FontId::proportional(theme.font_size_small), theme.text_secondary());
    }

    // The figures, under the ship; a refusal in the danger colour.
    let (lines, refusals) = figure_lines(plan, data);
    let line_h = theme.font_size_small + 4.0;
    let mut yy = y + 10.0;
    for l in lines {
        painter.text(Pos2::new(left, yy), Align2::LEFT_TOP, l, FontId::proportional(theme.font_size_small), theme.text_secondary());
        yy += line_h;
    }
    for r in refusals {
        let galley = painter.layout(r, FontId::proportional(theme.font_size_small), theme.danger(), 360.0);
        let h = galley.size().y;
        painter.galley(Pos2::new(left, yy), galley, theme.danger());
        yy += h + 2.0;
    }
}

/// The words a click on a part shows: the part's name and its kind's (a cell: its own kind).
fn picked_words(plan: &ShipPlan, data: &GenData, part: usize, cell: Option<CellKind>) -> String {
    let Some(p) = plan.parts.get(part) else { return String::new() };
    let shared = cell.and_then(CellKind::shared).and_then(|s| data.rules.shared_cells.get(s));
    let grass = cell.and_then(CellKind::grass).and_then(|s| data.rules.sections.get(s));
    let (name, kind) = match (grass, shared) {
        (Some(s), _) => (t_dyn(&format!("ship_gen.sections.{}", s.id)), GRASS_ZONE),
        (_, Some(c)) => (t_dyn(&format!("ship_gen.shared.{}", c.id)), c.zone.as_str()),
        (None, None) => (t_dyn(&format!("ship_gen.parts.{}", p.role)), p.kind.as_str()),
    };
    let kind_name = data.kinds.get(kind).map(|k| t_dyn(&k.name_key)).unwrap_or(kind);
    humanity_core::words::labelled(t_dyn(&plan.name_key), tf("ship_gen.lineup.picked", &[("part", &name), ("kind", &kind_name)]))
}

// ─────────────────────────────── The order panel ───────────────────────────────

/// The small form that changes an order and saves it into its file (ship-generator.md section 7). `fit`: how many pairs of rows of
/// homes a ring as wide as the order's may have.
fn order_panel(ctx: &egui::Context, theme: &Theme, lineup: &mut LineupState, materials: &[(String, String)], fit: u64) {
    let Some(edit) = lineup.edit.as_mut() else { return };
    let mut close = false;
    let mut save = false;
    let title = tf("ship_gen.lineup.edit_title", &[("ship", &t_dyn(&edit.order.name_key))]);
    let id = egui::Id::unique("ship_gen_order_panel");
    crate::gui::layers::window(ctx, id, title, crate::gui::layers::Layer::PageFloat).collapsible(false).resizable(false).anchor(Align2::RIGHT_TOP, Vec2::new(-theme.spacing_lg, 80.0)).show_fitted(ctx, |ui| {
        ui.horizontal(|ui| {
            if widgets::Button::secondary(t("ship_gen.lineup.size_by_homes")).active(edit.by_homes).hint("ship_gen.lineup.size_by_homes_hint").show(ui, theme) {
                edit.by_homes = true;
            }
            if widgets::Button::secondary(t("ship_gen.lineup.size_by_radius")).active(!edit.by_homes).hint("ship_gen.lineup.size_by_radius_hint").show(ui, theme) {
                edit.by_homes = false;
            }
        });
        if edit.by_homes {
            ui.horizontal(|ui| {
                ui.label(t("ship_gen.lineup.homes_per_ring"));
                ui.add(egui::DragValue::new(&mut edit.homes).range(1..=10_000_000).speed(100.0)).hint("ship_gen.lineup.homes_per_ring_hint");
            });
        } else {
            ui.horizontal(|ui| {
                ui.label(t("ship_gen.lineup.radius"));
                ui.add(egui::DragValue::new(&mut edit.radius).range(50.0..=100_000.0).speed(5.0)).hint("ship_gen.lineup.radius_hint");
            });
            ui.horizontal(|ui| {
                ui.label(t("ship_gen.lineup.row_pairs"));
                let mut pairs = edit.row_pairs.map_or(fit, |n| n.min(fit));
                if ui.add(egui::DragValue::new(&mut pairs).range(1..=fit).speed(0.1)).hint("ship_gen.lineup.row_pairs_hint").changed() {
                    edit.row_pairs = (pairs < fit).then_some(pairs);
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label(t("ship_gen.lineup.shape"));
            let drum = matches!(edit.order.shape, RingShape::Drum);
            if widgets::Button::secondary(t("ship_gen.lineup.shape_drum")).active(drum).hint("ship_gen.lineup.shape_drum_hint").show(ui, theme) {
                edit.order.shape = RingShape::Drum;
            }
            if widgets::Button::secondary(t("ship_gen.lineup.shape_band")).active(!drum).hint("ship_gen.lineup.shape_band_hint").show(ui, theme) && drum {
                // Master plan 3.21.3's vaults, gutters 30 m up, rising 36 m more, turned round the
                // ring over every third street (1.21).
                edit.order.shape = RingShape::Band { roof: Roof::Vaults { runs: WIDE_VAULTS.0, rise_m: WIDE_VAULTS.1, spring_m: 30.0 }, front: Front::Glazed };
            }
        });
        // Which way a glass roof's vaults run (master plan 1.21, question 40): both built from the
        // same members, to compare by eye.
        if let RingShape::Band { roof: Roof::Vaults { runs, rise_m, .. }, front } = &mut edit.order.shape {
            ui.horizontal(|ui| {
                ui.label(t("ship_gen.lineup.vaults_run"));
                let along = matches!(runs, VaultsRun::Along { .. });
                if widgets::Button::secondary(t("ship_gen.lineup.vaults_along")).active(along).hint("ship_gen.lineup.vaults_along_hint").show(ui, theme) && !along {
                    // One vault a block round (master plan 3.21.3).
                    *runs = VaultsRun::Along { blocks_per_vault: 1 };
                }
                if widgets::Button::secondary(t("ship_gen.lineup.vaults_round")).active(!along).hint("ship_gen.lineup.vaults_round_hint").show(ui, theme) && along {
                    // Valleys over every third street (master plan 1.21).
                    (*runs, *rise_m) = WIDE_VAULTS;
                }
            });
            // How wide each is, and what its columns stand on (master plan question 43).
            if let VaultsRun::Round { streets_per_vault, valleys } = *runs {
                ui.horizontal(|ui| {
                    ui.label(t("ship_gen.lineup.vault_width"));
                    for (vaults, word, hint) in [
                        (WIDE_VAULTS, "ship_gen.lineup.vault_three_streets", "ship_gen.lineup.vault_three_streets_hint"),
                        (NARROW_VAULTS, "ship_gen.lineup.vault_one_street", "ship_gen.lineup.vault_one_street_hint"),
                    ] {
                        let VaultsRun::Round { streets_per_vault: wide, .. } = vaults.0 else { continue };
                        if widgets::Button::secondary(t(word)).active(streets_per_vault == wide).hint(hint).show(ui, theme) {
                            (*runs, *rise_m) = (VaultsRun::Round { streets_per_vault: wide, valleys }, vaults.1);
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t("ship_gen.lineup.roof_columns"));
                    for (over, word, hint) in [
                        (Valleys::Streets, "ship_gen.lineup.columns_streets", "ship_gen.lineup.columns_streets_hint"),
                        (Valleys::BackFences, "ship_gen.lineup.columns_fences", "ship_gen.lineup.columns_fences_hint"),
                    ] {
                        if widgets::Button::secondary(t(word)).active(valleys == over).hint(hint).show(ui, theme) {
                            if let VaultsRun::Round { valleys, .. } = &mut *runs {
                                *valleys = over;
                            }
                        }
                    }
                });
            }
            // What faces the open bow (master plan 1.21, question 40): glass with its promenade, or a
            // steel wall as every other end of a ring has.
            ui.horizontal(|ui| {
                ui.label(t("ship_gen.lineup.front"));
                for (kind, word, hint) in [
                    (Front::Glazed, "ship_gen.lineup.front_glazed", "ship_gen.lineup.front_glazed_hint"),
                    (Front::Steel, "ship_gen.lineup.front_steel", "ship_gen.lineup.front_steel_hint"),
                ] {
                    if widgets::Button::secondary(t(word)).active(*front == kind).hint(hint).show(ui, theme) {
                        *front = kind;
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label(t("ship_gen.lineup.shield"));
            for (shield, word, hint) in [
                (Shield::OnRing, "ship_gen.lineup.shield_on_ring", "ship_gen.lineup.shield_on_ring_hint"),
                (Shield::StillShell, "ship_gen.lineup.shield_still", "ship_gen.lineup.shield_still_hint"),
                (Shield::Bare, "ship_gen.lineup.shield_bare", "ship_gen.lineup.shield_bare_hint"),
            ] {
                if widgets::Button::secondary(t(word)).active(edit.order.shield == shield).hint(hint).show(ui, theme) {
                    edit.order.shield = shield;
                }
            }
        });
        // What leads the rings: nothing (the bow open), a mast (master plan 1.26) or a locomotive
        // (3.19.3). A locomotive chosen here starts at 800 m across, parked aboard; its file's line takes any
        // other size.
        ui.horizontal(|ui| {
            ui.label(t("ship_gen.lineup.head"));
            let is_loco = matches!(edit.order.head, Head::Locomotive { .. });
            if widgets::Button::secondary(t("ship_gen.lineup.head_none")).active(edit.order.head == Head::None).hint("ship_gen.lineup.head_none_hint").show(ui, theme) {
                edit.order.head = Head::None;
            }
            if widgets::Button::secondary(t("ship_gen.lineup.head_mast")).active(edit.order.head == Head::Mast).hint("ship_gen.lineup.head_mast_hint").show(ui, theme) {
                edit.order.head = Head::Mast;
            }
            if widgets::Button::secondary(t("ship_gen.lineup.head_locomotive")).active(is_loco).hint("ship_gen.lineup.head_locomotive_hint").show(ui, theme) && !is_loco {
                edit.order.head = Head::Locomotive { diameter_m: 800.0, parking: Parking::InLocomotive };
            }
        });
        // What ends the train: nothing, or a still disc at the stern (master plan 1.18 and 3.22.5:
        // one disc a train, the bow left open).
        ui.horizontal(|ui| {
            ui.label(t("ship_gen.lineup.tail"));
            for (tail, word, hint) in [
                (Tail::None, "ship_gen.lineup.tail_none", "ship_gen.lineup.tail_none_hint"),
                (Tail::Disc, "ship_gen.lineup.tail_disc", "ship_gen.lineup.tail_disc_hint"),
            ] {
                if widgets::Button::secondary(t(word)).active(edit.order.tail == tail).hint(hint).show(ui, theme) {
                    edit.order.tail = tail;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(t("ship_gen.lineup.material"));
            let current = materials.iter().find(|(id, _)| *id == edit.order.hull_material).map(|(_, k)| t_dyn(k)).unwrap_or(edit.order.hull_material.as_str());
            egui::ComboBox::from_id_salt("ship_gen_material")
                .selected_text(current)
                .show_ui(ui, |ui| {
                    for (id, key) in materials {
                        ui.selectable_value(&mut edit.order.hull_material, id.clone(), t_dyn(key)).hint("ship_gen.lineup.material_hint");
                    }
                })
                .response
                .hint("ship_gen.lineup.material_hint");
        });
        ui.horizontal(|ui| {
            ui.label(t("ship_gen.lineup.cars"));
            ui.add(egui::DragValue::new(&mut edit.order.cars).range(1..=50)).hint("ship_gen.lineup.cars_hint");
        });
        ui.horizontal(|ui| {
            if widgets::Button::primary(t("ship_gen.lineup.save")).hint("ship_gen.lineup.save_hint").show(ui, theme) {
                save = true;
            }
            if widgets::Button::secondary(t("ship_gen.lineup.close")).hint("ship_gen.lineup.close_hint").show(ui, theme) {
                close = true;
            }
        });
    });
    if save {
        edit.order.size = if edit.by_homes { RingSize::HomesPerRing(edit.homes) } else { edit.row_pairs.map_or(RingSize::Radius(edit.radius), |row_pairs| RingSize::RadiusAndRows { radius_m: edit.radius, row_pairs }) };
        if let (RingShape::Band { .. }, Head::Locomotive { parking: Parking::InEndCaps, .. }) = (edit.order.shape, edit.order.head) {
            // Saved as asked; the plan shows the refusal (a band has no end caps).
        }
        let path = ship_gen::order_path(&humanity_core::storage::data_dir(), &edit.id);
        let result = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| edit.order.written_into(&text))
            .and_then(|out| std::fs::write(&path, out).map_err(|e| e.to_string()));
        lineup.status = Some(match result {
            Ok(()) => tf("ship_gen.lineup.saved", &[("file", &path.display().to_string())]),
            Err(why) => tf("ship_gen.lineup.save_failed", &[("why", &why)]),
        });
        // Read the files again at once rather than at the next check.
        lineup.checked = None;
    }
    if close || save {
        lineup.edit = None;
    }
}
